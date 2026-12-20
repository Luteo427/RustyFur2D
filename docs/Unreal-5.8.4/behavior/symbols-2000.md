# Записи 1999001–2000000

[По модулям](README.md) · [Предыдущий том](symbols-1999.md) · [Следующий том](symbols-2001.md)

<a id="sym-1999001"></a>

## base::DelegateSimpleThread::DelegateSimpleThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 177 · prototype

```
base::DelegateSimpleThread::DelegateSimpleThread(const DelegateSimpleThread &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999002"></a>

## base::DelegateSimpleThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 178 · prototype

```
DelegateSimpleThread & base::DelegateSimpleThread::operator =(const DelegateSimpleThread &)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999003"></a>

## base::DelegateSimpleThread::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 181 · prototype

```
void base::DelegateSimpleThread::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999004"></a>

## base::DelegateSimpleThreadPool::DelegateSimpleThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 201 · prototype

```
base::DelegateSimpleThreadPool::DelegateSimpleThreadPool(const std::string & name_prefix,size_t num_threads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999005"></a>

## base::DelegateSimpleThreadPool::DelegateSimpleThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 203 · prototype

```
base::DelegateSimpleThreadPool::DelegateSimpleThreadPool(const DelegateSimpleThreadPool &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999006"></a>

## base::DelegateSimpleThreadPool::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 204 · prototype

```
DelegateSimpleThreadPool & base::DelegateSimpleThreadPool::operator =(const DelegateSimpleThreadPool &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999007"></a>

## base::DelegateSimpleThreadPool::Start

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 210 · prototype

```
void base::DelegateSimpleThreadPool::Start()
```

Комментарий исходника

```
Start up all of the underlying threads, and start processing work if we
have any.
```

<a id="sym-1999008"></a>

## base::DelegateSimpleThreadPool::JoinAll

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 214 · prototype

```
void base::DelegateSimpleThreadPool::JoinAll()
```

Комментарий исходника

```
Make sure all outstanding work is finished, and wait for and destroy all
of the underlying threads in the pool.
```

<a id="sym-1999009"></a>

## base::DelegateSimpleThreadPool::AddWork

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 218 · prototype

```
void base::DelegateSimpleThreadPool::AddWork(Delegate * work,size_t repeat_count=1)
```

Комментарий исходника

```
It is safe to AddWork() any time, before or after Start().
Delegate* should always be a valid pointer, NULL is reserved internally.
```

<a id="sym-1999010"></a>

## base::DelegateSimpleThreadPool::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/simple_thread.h, строка 221 · prototype

```
void base::DelegateSimpleThreadPool::Run()
```

Комментарий исходника

```
We implement the Delegate interface, for running our internal threads.
```

<a id="sym-1999011"></a>

## base::Thread::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 63 · function

```
base::Thread::Delegate::~Delegate()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1999012"></a>

## base::Thread::Delegate::GetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 65 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::Thread::Delegate::GetDefaultTaskRunner()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999013"></a>

## base::Thread::Delegate::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 70 · prototype

```
void base::Thread::Delegate::BindToCurrentThread(TimerSlack timer_slack)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999014"></a>

## base::Thread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 77 · prototype

```
base::Thread::Options::Options()
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается Options(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999015"></a>

## base::Thread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 78 · prototype

```
base::Thread::Options::Options(MessagePumpType type,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999016"></a>

## base::Thread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 79 · prototype

```
base::Thread::Options::Options(ThreadType thread_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999017"></a>

## base::Thread::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 80 · prototype

```
base::Thread::Options::Options(Options && other)
```

Вхождение вызова · строки 80–80

```
80 В теле другой функции вызывается Options(Options&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999018"></a>

## base::Thread::Options::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 81 · prototype

```
Options & base::Thread::Options::operator =(Options && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999019"></a>

## base::Thread::Options::~Options

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 82 · prototype

```
base::Thread::Options::~Options()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999020"></a>

## base::Thread::Options::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 118 · function

```
bool base::Thread::Options::IsValid() const
```

Возвращает результат применения оператора ! к moved_from.

AST · строки 118–118

```
118 Возвращает !moved_from
```

<a id="sym-1999021"></a>

## base::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 128 · prototype

```
base::Thread::Thread(const std::string & name)
```

Комментарий исходника

```
Constructor.
name is a display string to identify the thread.
```

<a id="sym-1999022"></a>

## base::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 130 · prototype

```
base::Thread::Thread(const Thread &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999023"></a>

## base::Thread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 131 · prototype

```
Thread & base::Thread::operator =(const Thread &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999024"></a>

## base::Thread::init_com_with_mta

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 149 · function

```
void base::Thread::init_com_with_mta(bool use_mta)
```

AST · строки 149–152

```
150 Вызывает DCHECK(!delegate_)
151 Записывает в com_status_ значение use_mta ? MTA : STA
```

<a id="sym-1999025"></a>

## base::Thread::Start

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 162 · prototype

```
bool base::Thread::Start()
```

Комментарий исходника

```
Starts the thread.  Returns true if the thread was successfully started;
otherwise, returns false.  Upon successful return, the message_loop()
getter will return non-null.

Note: This function can't be called on Windows with the loader lock held;
i.e. during a DllMain, global object construction or destruction, atexit()
callback.
```

<a id="sym-1999026"></a>

## base::Thread::StartWithOptions

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 170 · prototype

```
bool base::Thread::StartWithOptions(Options options)
```

Комментарий исходника

```
Starts the thread. Behaves exactly like Start in addition to allow to
override the default options.

Note: This function can't be called on Windows with the loader lock held;
i.e. during a DllMain, global object construction or destruction, atexit()
callback.
```

<a id="sym-1999027"></a>

## base::Thread::StartAndWaitForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 177 · prototype

```
bool base::Thread::StartAndWaitForTesting()
```

Комментарий исходника

```
Starts the thread and wait for the thread to start and run initialization
before returning. It's same as calling Start() and then
WaitUntilThreadStarted().
Note that using this (instead of Start() or StartWithOptions() causes
jank on the calling thread, should be used only in testing code.
```

<a id="sym-1999028"></a>

## base::Thread::WaitUntilThreadStarted

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 182 · prototype

```
bool base::Thread::WaitUntilThreadStarted() const
```

Комментарий исходника

```
Blocks until the thread starts running. Called within StartAndWait().
Note that calling this causes jank on the calling thread, must be used
carefully for production code.
```

<a id="sym-1999029"></a>

## base::Thread::FlushForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 185 · prototype

```
void base::Thread::FlushForTesting()
```

Комментарий исходника

```
Blocks until all tasks previously posted to this thread have been executed.
```

<a id="sym-1999030"></a>

## base::Thread::Stop

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 201 · prototype

```
void base::Thread::Stop()
```

Комментарий исходника

```
Signals the thread to exit and returns once the thread has exited. The
Thread object is completely reset and may be used as if it were newly
constructed (i.e., Start may be called again). Can only be called if
|joinable_|.

Stop may be called multiple times and is simply ignored if the thread is
already stopped or currently stopping.

Start/Stop are not thread-safe and callers that desire to invoke them from
different threads must ensure mutual exclusion.

NOTE: If you are a consumer of Thread, it is not necessary to call this
before deleting your Thread objects, as the destructor will do it.
IF YOU ARE A SUBCLASS OF Thread, YOU MUST CALL THIS IN YOUR DESTRUCTOR.
```

<a id="sym-1999031"></a>

## base::Thread::StopSoon

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 213 · prototype

```
void base::Thread::StopSoon()
```

Комментарий исходника

```
Signals the thread to exit in the near future.

WARNING: This function is not meant to be commonly used. Use at your own
risk. Calling this function will cause message_loop() to become invalid in
the near future. This function was created to workaround a specific
deadlock on Windows with printer worker thread. In any other case, Stop()
should be used.

Call Stop() to reset the thread object once it is known that the thread has
quit.
```

<a id="sym-1999032"></a>

## base::Thread::DetachFromSequence

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 220 · prototype

```
void base::Thread::DetachFromSequence()
```

Комментарий исходника

```
Detaches the owning sequence, indicating that the next call to this API
(including ~Thread()) can happen from a different sequence (to which it
will be rebound). This call itself must happen on the current owning
sequence and the caller must ensure the next API call has a happens-after
relationship with this one.
```

<a id="sym-1999033"></a>

## base::Thread::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 230 · function

```
scoped_refptr<SingleThreadTaskRunner> base::Thread::task_runner() const
```

AST · строки 230–245

```
241 Вызывает DCHECK(owning_sequence_checker_.CalledOnValidSequence() || (id_event_.IsSignaled() && id_ == PlatformThread::CurrentId()) || delegate_)
244 Возвращает delegate_ ? delegate_->GetDefaultTaskRunner() : nullptr
```

<a id="sym-1999034"></a>

## base::Thread::thread_name

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 248 · function

```
const std::string & base::Thread::thread_name() const
```

Границы Ctags · строки 248–248

```
248 Возвращает name_
```

<a id="sym-1999035"></a>

## base::Thread::GetThreadId

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 257 · prototype

```
PlatformThreadId base::Thread::GetThreadId() const
```

Комментарий исходника

```
Returns the thread ID.  Should not be called before the first Start*()
call.  Keeps on returning the same ID even after a Stop() call. The next
Start*() call renews the ID.

WARNING: This function will block if the thread hasn't started yet.

This method is thread-safe.
```

<a id="sym-1999036"></a>

## base::Thread::IsRunning

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 260 · prototype

```
bool base::Thread::IsRunning() const
```

Комментарий исходника

```
Returns true if the thread has been started, and not yet stopped.
```

<a id="sym-1999037"></a>

## base::Thread::Init

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 264 · function

```
void base::Thread::Init()
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1999038"></a>

## base::Thread::Run

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 267 · prototype

```
void base::Thread::Run(RunLoop * run_loop)
```

Комментарий исходника

```
Called to start the run loop
```

<a id="sym-1999039"></a>

## base::Thread::CleanUp

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 270 · function

```
void base::Thread::CleanUp()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1999040"></a>

## base::Thread::SetThreadWasQuitProperly

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 272 · prototype

```
void base::Thread::SetThreadWasQuitProperly(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999041"></a>

## base::Thread::GetThreadWasQuitProperly

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 273 · prototype

```
bool base::Thread::GetThreadWasQuitProperly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999042"></a>

## base::Thread::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 289 · prototype

```
void base::Thread::ThreadMain()
```

Комментарий исходника

```
PlatformThread::Delegate methods:
```

<a id="sym-1999043"></a>

## base::Thread::ThreadQuitHelper

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread.h, строка 291 · prototype

```
void base::Thread::ThreadQuitHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999044"></a>

## base::ThreadCheckerDoNothing::EnableStackLogging

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 107 · function

```
void base::ThreadCheckerDoNothing::EnableStackLogging()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1999045"></a>

## base::ThreadCheckerDoNothing::ThreadCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 109 · prototype

```
base::ThreadCheckerDoNothing::ThreadCheckerDoNothing()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999046"></a>

## base::ThreadCheckerDoNothing::ThreadCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 111 · prototype

```
base::ThreadCheckerDoNothing::ThreadCheckerDoNothing(const ThreadCheckerDoNothing &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999047"></a>

## base::ThreadCheckerDoNothing::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 112 · prototype

```
ThreadCheckerDoNothing & base::ThreadCheckerDoNothing::operator =(const ThreadCheckerDoNothing &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999048"></a>

## base::ThreadCheckerDoNothing::ThreadCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 116 · prototype

```
base::ThreadCheckerDoNothing::ThreadCheckerDoNothing(ThreadCheckerDoNothing && other)
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999049"></a>

## base::ThreadCheckerDoNothing::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 117 · prototype

```
ThreadCheckerDoNothing & base::ThreadCheckerDoNothing::operator =(ThreadCheckerDoNothing && other)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1999050"></a>

## base::ThreadCheckerDoNothing::CalledOnValidThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 119 · function

```
bool base::ThreadCheckerDoNothing::CalledOnValidThread(std::unique_ptr<void * >=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–122

```
121 Возвращает true
```

<a id="sym-1999051"></a>

## base::ThreadCheckerDoNothing::DetachFromThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 123 · function

```
void base::ThreadCheckerDoNothing::DetachFromThread()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1999052"></a>

## base::ScopedValidateThreadChecker::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 142 · prototype

```
const ThreadChecker & checker base::ScopedValidateThreadChecker::EXCLUSIVE_LOCK_FUNCTION(checker)
```

[Одноимённые определения макроса](macros.md#macro-528)

<a id="sym-1999053"></a>

## base::ScopedValidateThreadChecker::ScopedValidateThreadChecker

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 143 · prototype

```
base::ScopedValidateThreadChecker::ScopedValidateThreadChecker(const ThreadChecker & checker,const StringPiece & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999054"></a>

## base::ScopedValidateThreadChecker::ScopedValidateThreadChecker

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 147 · prototype

```
base::ScopedValidateThreadChecker::ScopedValidateThreadChecker(const ScopedValidateThreadChecker &)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999055"></a>

## base::ScopedValidateThreadChecker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 148 · prototype

```
ScopedValidateThreadChecker & base::ScopedValidateThreadChecker::operator =(const ScopedValidateThreadChecker &)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999056"></a>

## base::ScopedValidateThreadChecker::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker.h, строка 151 · prototype

```
~ScopedValidateThreadChecker () base::ScopedValidateThreadChecker::UNLOCK_FUNCTION()
```

[Одноимённые определения макроса](macros.md#macro-2003)

<a id="sym-1999057"></a>

## base::ThreadCheckerImpl::EnableStackLogging

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 31 · prototype

```
void base::ThreadCheckerImpl::EnableStackLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999058"></a>

## base::ThreadCheckerImpl::ThreadCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 33 · prototype

```
base::ThreadCheckerImpl::ThreadCheckerImpl()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается ThreadCheckerImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999059"></a>

## base::ThreadCheckerImpl::~ThreadCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 34 · prototype

```
base::ThreadCheckerImpl::~ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999060"></a>

## base::ThreadCheckerImpl::ThreadCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 42 · prototype

```
base::ThreadCheckerImpl::ThreadCheckerImpl(ThreadCheckerImpl && other)
```

Комментарий исходника

```
Allow move construct/assign. This must be called on |other|'s associated
thread and assignment can only be made into a ThreadCheckerImpl which is
detached or already associated with the current thread. This isn't
thread-safe (|this| and |other| shouldn't be in use while this move is
performed). If the assignment was legal, the resulting ThreadCheckerImpl
will be bound to the current thread and |other| will be detached.
```

<a id="sym-1999061"></a>

## base::ThreadCheckerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 43 · prototype

```
ThreadCheckerImpl & base::ThreadCheckerImpl::operator =(ThreadCheckerImpl && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999062"></a>

## base::ThreadCheckerImpl::CalledOnValidThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 49 · prototype

```
bool base::ThreadCheckerImpl::CalledOnValidThread(std::unique_ptr<debug::StackTrace> * out_bound_at=nullptr) const
```

Комментарий исходника

```
On returning false, if logging is enabled with EnableStackLogging() and
`out_bound_at` is not null, this method allocates a StackTrace and returns
it in the out-parameter, storing inside it the stack from where the failing
ThreadChecker was bound to its thread.
```

<a id="sym-1999063"></a>

## base::ThreadCheckerImpl::DetachFromThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 55 · prototype

```
void base::ThreadCheckerImpl::DetachFromThread()
```

Комментарий исходника

```
Changes the thread that is checked for in CalledOnValidThread.  This may
be useful when an object may be created on one thread and then used
exclusively on another thread.
```

<a id="sym-1999064"></a>

## base::ThreadCheckerImpl::GetBoundAt

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 60 · prototype

```
std::unique_ptr<debug::StackTrace> base::ThreadCheckerImpl::GetBoundAt() const
```

Комментарий исходника

```
Returns ownership of a pointer to StackTrace where the ThreadCheckerImpl
was bound for debug logs, or nullptr if such logging was not enabled at
the time.
```

<a id="sym-1999065"></a>

## base::ThreadCheckerImpl::EnsureAssignedLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 63 · prototype

```
void base::ThreadCheckerImpl::EnsureAssignedLockRequired() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999066"></a>

## base::ThreadCheckerImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 72 · prototype

```
std::unique_ptr<debug::StackTrace> bound_at_ base::ThreadCheckerImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
The location where the ThreadChecker was bound to the current
thread/task/sequence. Default-initialized with 0 frames until bound.
```

<a id="sym-1999067"></a>

## base::ThreadCheckerImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 75 · prototype

```
PlatformThreadRef thread_id_ base::ThreadCheckerImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Thread on which CalledOnValidThread() may return true.
```

<a id="sym-1999068"></a>

## base::ThreadCheckerImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 83 · prototype

```
TaskToken task_token_ base::ThreadCheckerImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
TaskToken for which CalledOnValidThread() always returns true. This allows
CalledOnValidThread() to return true when called multiple times from the
same task, even if it's not running in a single-threaded context itself
(allowing usage of ThreadChecker objects on the stack in the scope of one-
off tasks). Note: CalledOnValidThread() may return true even if the current
TaskToken is not equal to this.
```

<a id="sym-1999069"></a>

## base::ThreadCheckerImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_checker_impl.h, строка 89 · prototype

```
SequenceToken sequence_token_ base::ThreadCheckerImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
SequenceToken for which CalledOnValidThread() may return true. Used to
ensure that CalledOnValidThread() doesn't return true for ThreadPool
tasks that happen to run on the same thread but weren't posted to the same
SingleThreadTaskRunner.
```

<a id="sym-1999070"></a>

## base::AsserterBase::~AsserterBase

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 140 · prototype

```
base::AsserterBase::~AsserterBase()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999071"></a>

## base::AsserterBase::warn

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 141 · prototype

```
void base::AsserterBase::warn()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999072"></a>

## base::DCheckAsserter::~DCheckAsserter

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 145 · prototype

```
base::DCheckAsserter::~DCheckAsserter()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999073"></a>

## base::DCheckAsserter::warn

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 146 · prototype

```
void base::DCheckAsserter::warn()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999074"></a>

## base::ThreadCollisionWarner::ThreadCollisionWarner

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 152 · function

```
base::ThreadCollisionWarner::ThreadCollisionWarner(AsserterBase * asserter=new DCheckAsserter ())
```

AST · строки 152–155

```
153 Инициализирует — : valid_thread_id_(0), counter_(0), asserter_(asserter)
155 Пустое тело функции.
```

<a id="sym-1999075"></a>

## base::ThreadCollisionWarner::ThreadCollisionWarner

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 157 · prototype

```
base::ThreadCollisionWarner::ThreadCollisionWarner(const ThreadCollisionWarner &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999076"></a>

## base::ThreadCollisionWarner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 158 · prototype

```
ThreadCollisionWarner & base::ThreadCollisionWarner::operator =(const ThreadCollisionWarner &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999077"></a>

## base::ThreadCollisionWarner::~ThreadCollisionWarner

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 160 · function

```
base::ThreadCollisionWarner::~ThreadCollisionWarner()
```

Передаёт управление asserter_.ClearAndDelete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает asserter_.ClearAndDelete()
```

<a id="sym-1999078"></a>

## base::ThreadCollisionWarner::Check::Check

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 169 · function

```
base::ThreadCollisionWarner::Check::Check(ThreadCollisionWarner * warner)
```

AST · строки 169–172

```
170 Инициализирует — : warner_(warner)
171 Вызывает warner_->EnterSelf()
```

<a id="sym-1999079"></a>

## base::ThreadCollisionWarner::Check::Check

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 174 · prototype

```
base::ThreadCollisionWarner::Check::Check(const Check &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999080"></a>

## base::ThreadCollisionWarner::Check::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 175 · prototype

```
Check & base::ThreadCollisionWarner::Check::operator =(const Check &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999081"></a>

## base::ThreadCollisionWarner::Check::~Check

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 177 · prototype

```
base::ThreadCollisionWarner::Check::~Check()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999082"></a>

## base::ThreadCollisionWarner::ScopedCheck::ScopedCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 187 · function

```
base::ThreadCollisionWarner::ScopedCheck::ScopedCheck(ThreadCollisionWarner * warner)
```

AST · строки 187–190

```
188 Инициализирует — : warner_(warner)
189 Вызывает warner_->Enter()
```

<a id="sym-1999083"></a>

## base::ThreadCollisionWarner::ScopedCheck::ScopedCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 192 · prototype

```
base::ThreadCollisionWarner::ScopedCheck::ScopedCheck(const ScopedCheck &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999084"></a>

## base::ThreadCollisionWarner::ScopedCheck::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 193 · prototype

```
ScopedCheck & base::ThreadCollisionWarner::ScopedCheck::operator =(const ScopedCheck &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999085"></a>

## base::ThreadCollisionWarner::ScopedCheck::~ScopedCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 195 · function

```
base::ThreadCollisionWarner::ScopedCheck::~ScopedCheck()
```

Передаёт управление warner_->Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–197

```
196 Вызывает warner_->Leave()
```

<a id="sym-1999086"></a>

## base::ThreadCollisionWarner::ScopedRecursiveCheck::ScopedRecursiveCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 207 · function

```
base::ThreadCollisionWarner::ScopedRecursiveCheck::ScopedRecursiveCheck(ThreadCollisionWarner * warner)
```

AST · строки 207–210

```
208 Инициализирует — : warner_(warner)
209 Вызывает warner_->EnterSelf()
```

<a id="sym-1999087"></a>

## base::ThreadCollisionWarner::ScopedRecursiveCheck::ScopedRecursiveCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 212 · prototype

```
base::ThreadCollisionWarner::ScopedRecursiveCheck::ScopedRecursiveCheck(const ScopedRecursiveCheck &)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999088"></a>

## base::ThreadCollisionWarner::ScopedRecursiveCheck::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 213 · prototype

```
ScopedRecursiveCheck & base::ThreadCollisionWarner::ScopedRecursiveCheck::operator =(const ScopedRecursiveCheck &)
```

Явное объявление · строки 213–213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999089"></a>

## base::ThreadCollisionWarner::ScopedRecursiveCheck::~ScopedRecursiveCheck

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 215 · function

```
base::ThreadCollisionWarner::ScopedRecursiveCheck::~ScopedRecursiveCheck()
```

Передаёт управление warner_->Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–217

```
216 Вызывает warner_->Leave()
```

<a id="sym-1999090"></a>

## base::ThreadCollisionWarner::EnterSelf

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 227 · prototype

```
void base::ThreadCollisionWarner::EnterSelf()
```

Комментарий исходника

```
This method stores the current thread identifier and does a DCHECK
if a another thread has already done it, it is safe if same thread
calls this multiple time (recursion allowed).
```

<a id="sym-1999091"></a>

## base::ThreadCollisionWarner::Enter

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 230 · prototype

```
void base::ThreadCollisionWarner::Enter()
```

Комментарий исходника

```
Same as EnterSelf but recursion is not allowed.
```

<a id="sym-1999092"></a>

## base::ThreadCollisionWarner::Leave

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_collision_warner.h, строка 234 · prototype

```
void base::ThreadCollisionWarner::Leave()
```

Комментарий исходника

```
Removes the thread_id stored in order to allow other threads to
call EnterSelf or Enter.
```

<a id="sym-1999093"></a>

## base::ThreadIdNameManager::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 25 · prototype

```
ThreadIdNameManager * base::ThreadIdNameManager::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999094"></a>

## base::ThreadIdNameManager::ThreadIdNameManager

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 27 · prototype

```
base::ThreadIdNameManager::ThreadIdNameManager(const ThreadIdNameManager &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999095"></a>

## base::ThreadIdNameManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 28 · prototype

```
ThreadIdNameManager & base::ThreadIdNameManager::operator =(const ThreadIdNameManager &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999096"></a>

## base::ThreadIdNameManager::GetDefaultInternedString

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 30 · prototype

```
const char * base::ThreadIdNameManager::GetDefaultInternedString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999097"></a>

## base::ThreadIdNameManager::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 34 · prototype

```
base::ThreadIdNameManager::Observer::~Observer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999098"></a>

## base::ThreadIdNameManager::Observer::OnThreadNameChanged

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 42 · prototype

```
void base::ThreadIdNameManager::Observer::OnThreadNameChanged(const char * name)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999099"></a>

## base::ThreadIdNameManager::RegisterThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 46 · prototype

```
void base::ThreadIdNameManager::RegisterThread(PlatformThreadHandle::Handle handle,PlatformThreadId id)
```

Комментарий исходника

```
Register the mapping between a thread |id| and |handle|.
```

<a id="sym-1999100"></a>

## base::ThreadIdNameManager::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 48 · prototype

```
void base::ThreadIdNameManager::AddObserver(Observer *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999101"></a>

## base::ThreadIdNameManager::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 49 · prototype

```
void base::ThreadIdNameManager::RemoveObserver(Observer *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999102"></a>

## base::ThreadIdNameManager::SetName

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 52 · prototype

```
void base::ThreadIdNameManager::SetName(const std::string & name)
```

Комментарий исходника

```
Set the name for the current thread.
```

<a id="sym-1999103"></a>

## base::ThreadIdNameManager::GetName

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 55 · prototype

```
const char * base::ThreadIdNameManager::GetName(PlatformThreadId id)
```

Комментарий исходника

```
Get the name for the given id.
```

<a id="sym-1999104"></a>

## base::ThreadIdNameManager::GetNameForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 58 · prototype

```
const char * base::ThreadIdNameManager::GetNameForCurrentThread()
```

Комментарий исходника

```
Unlike |GetName|, this method using TLS and avoids touching |lock_|.
```

<a id="sym-1999105"></a>

## base::ThreadIdNameManager::RemoveName

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 61 · prototype

```
void base::ThreadIdNameManager::RemoveName(PlatformThreadHandle::Handle handle,PlatformThreadId id)
```

Комментарий исходника

```
Remove the name for the given id.
```

<a id="sym-1999106"></a>

## base::ThreadIdNameManager::GetIds

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 65 · prototype

```
std::vector<PlatformThreadId> base::ThreadIdNameManager::GetIds()
```

Комментарий исходника

```
Return all registered thread ids (note that this doesn't include the main
thread id).
```

<a id="sym-1999107"></a>

## base::ThreadIdNameManager::ThreadIdNameManager

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 76 · prototype

```
base::ThreadIdNameManager::ThreadIdNameManager()
```

Вхождение вызова · строки 76–76

```
76 В теле другой функции вызывается ThreadIdNameManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999108"></a>

## base::ThreadIdNameManager::~ThreadIdNameManager

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_id_name_manager.h, строка 77 · prototype

```
base::ThreadIdNameManager::~ThreadIdNameManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999109"></a>

## base::ThreadLocalPointer::ThreadLocalPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 64 · prototype

```
base::ThreadLocalPointer::ThreadLocalPointer()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999110"></a>

## base::ThreadLocalPointer::ThreadLocalPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 66 · prototype

```
base::ThreadLocalPointer::ThreadLocalPointer(const ThreadLocalPointer &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999111"></a>

## base::ThreadLocalPointer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 67 · prototype

```
ThreadLocalPointer & base::ThreadLocalPointer::operator =(const ThreadLocalPointer &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999112"></a>

## base::ThreadLocalPointer::~ThreadLocalPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 69 · prototype

```
base::ThreadLocalPointer::~ThreadLocalPointer()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999113"></a>

## base::ThreadLocalPointer::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 71 · function

```
T * base::ThreadLocalPointer::Get() const
```

AST · строки 71–71

```
71 Возвращает static_cast<T*>(slot_.Get())
```

<a id="sym-1999114"></a>

## base::ThreadLocalPointer::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 73 · function

```
void base::ThreadLocalPointer::Set(T * ptr)
```

AST · строки 73–75

```
74 Вызывает slot_.Set(const_cast<void*>(static_cast<const void*>(ptr)))
```

<a id="sym-1999115"></a>

## base::ThreadLocalOwnedPointer::ThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 97 · prototype

```
base::ThreadLocalOwnedPointer::ThreadLocalOwnedPointer()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999116"></a>

## base::ThreadLocalOwnedPointer::ThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 99 · prototype

```
base::ThreadLocalOwnedPointer::ThreadLocalOwnedPointer(const ThreadLocalOwnedPointer &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999117"></a>

## base::ThreadLocalOwnedPointer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 100 · prototype

```
ThreadLocalOwnedPointer & base::ThreadLocalOwnedPointer::operator =(const ThreadLocalOwnedPointer &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999118"></a>

## base::ThreadLocalOwnedPointer::~ThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 102 · function

```
base::ThreadLocalOwnedPointer::~ThreadLocalOwnedPointer()
```

Передаёт управление Set с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 102–106

```
105 Вызывает Set(nullptr)
```

<a id="sym-1999119"></a>

## base::ThreadLocalOwnedPointer::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 108 · function

```
T * base::ThreadLocalOwnedPointer::Get() const
```

AST · строки 108–108

```
108 Возвращает static_cast<T*>(slot_.Get())
```

<a id="sym-1999120"></a>

## base::ThreadLocalOwnedPointer::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 111 · function

```
std::unique_ptr<T> base::ThreadLocalOwnedPointer::Set(std::unique_ptr<T> ptr)
```

AST · строки 111–115

```
112 Объявляет — auto existing = WrapUnique(Get());
113 Вызывает slot_.Set(const_cast<void*>(static_cast<const void*>(ptr.release())))
114 Возвращает existing
```

<a id="sym-1999121"></a>

## base::ThreadLocalOwnedPointer::operator *

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 117 · function

```
T & base::ThreadLocalOwnedPointer::operator *()
```

Границы Ctags · строки 117–117

```
117 Возвращает *Get()
```

<a id="sym-1999122"></a>

## base::ThreadLocalOwnedPointer::DeleteTlsPtr

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 120 · function

```
void base::ThreadLocalOwnedPointer::DeleteTlsPtr(void * ptr)
```

AST · строки 120–120

```
120 Операция — delete static_cast<T*>(ptr)
```

<a id="sym-1999123"></a>

## base::ThreadLocalBoolean::ThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 128 · prototype

```
base::ThreadLocalBoolean::ThreadLocalBoolean()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999124"></a>

## base::ThreadLocalBoolean::ThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 130 · prototype

```
base::ThreadLocalBoolean::ThreadLocalBoolean(const ThreadLocalBoolean &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999125"></a>

## base::ThreadLocalBoolean::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 131 · prototype

```
ThreadLocalBoolean & base::ThreadLocalBoolean::operator =(const ThreadLocalBoolean &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999126"></a>

## base::ThreadLocalBoolean::~ThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 133 · prototype

```
base::ThreadLocalBoolean::~ThreadLocalBoolean()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999127"></a>

## base::ThreadLocalBoolean::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 135 · function

```
bool base::ThreadLocalBoolean::Get() const
```

AST · строки 135–135

```
135 Возвращает tlp_.Get() != nullptr
```

<a id="sym-1999128"></a>

## base::ThreadLocalBoolean::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local.h, строка 137 · function

```
void base::ThreadLocalBoolean::Set(bool val)
```

Передаёт управление tlp_.Set с аргументами val ? this : nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 137–137

```
137 Вызывает tlp_.Set(val ? this : nullptr)
```

<a id="sym-1999129"></a>

## base::internal::CheckedThreadLocalOwnedPointer::CheckedThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 31 · prototype

```
base::internal::CheckedThreadLocalOwnedPointer::CheckedThreadLocalOwnedPointer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999130"></a>

## base::internal::CheckedThreadLocalOwnedPointer::CheckedThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 33 · prototype

```
base::internal::CheckedThreadLocalOwnedPointer::CheckedThreadLocalOwnedPointer(const CheckedThreadLocalOwnedPointer<T> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999131"></a>

## base::internal::CheckedThreadLocalOwnedPointer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 35 · prototype

```
CheckedThreadLocalOwnedPointer<T> & base::internal::CheckedThreadLocalOwnedPointer::operator =(const CheckedThreadLocalOwnedPointer<T> &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999132"></a>

## base::internal::CheckedThreadLocalOwnedPointer::~CheckedThreadLocalOwnedPointer

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 38 · function

```
base::internal::CheckedThreadLocalOwnedPointer::~CheckedThreadLocalOwnedPointer()
```

AST · строки 38–44

```
39 Вызывает Set(nullptr)
41 Операция — DCHECK_EQ(num_assigned_threads_.load(std::memory_order_relaxed), 0) << "Memory leak: Must join all threads or release all associated " "thread-local slots before ~ThreadLocalOwnedPointer"
```

<a id="sym-1999133"></a>

## base::internal::CheckedThreadLocalOwnedPointer::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 46 · function

```
T * base::internal::CheckedThreadLocalOwnedPointer::Get() const
```

AST · строки 46–49

```
47 Объявляет — PtrTracker* const ptr_tracker = static_cast<PtrTracker*>(slot_.Get());
48 Возвращает ptr_tracker ? ptr_tracker->ptr_.get() : nullptr
```

<a id="sym-1999134"></a>

## base::internal::CheckedThreadLocalOwnedPointer::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 51 · function

```
std::unique_ptr<T> base::internal::CheckedThreadLocalOwnedPointer::Set(std::unique_ptr<T> ptr)
```

AST · строки 51–65

```
52 Объявляет — std::unique_ptr<T> existing_ptr;
53 Объявляет — auto existing_tracker = static_cast<PtrTracker*>(slot_.Get());
54 Если (existing_tracker)
55   Записывает в existing_ptr значение std::move(existing_tracker->ptr_)
56   Операция — delete existing_tracker
59 Если (ptr)
60   Вызывает slot_.Set(new PtrTracker(this, std::move(ptr)))
61 Иначе
62   Вызывает slot_.Set(nullptr)
64 Возвращает existing_ptr
```

<a id="sym-1999135"></a>

## base::internal::CheckedThreadLocalOwnedPointer::operator *

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 67 · function

```
T & base::internal::CheckedThreadLocalOwnedPointer::operator *()
```

Границы Ctags · строки 67–67

```
67 Возвращает *Get()
```

<a id="sym-1999136"></a>

## base::internal::CheckedThreadLocalOwnedPointer::PtrTracker::PtrTracker

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 72 · function

```
base::internal::CheckedThreadLocalOwnedPointer::PtrTracker::PtrTracker(CheckedThreadLocalOwnedPointer<T> * outer,std::unique_ptr<T> ptr)
```

AST · строки 72–75

```
73 Инициализирует — : outer_(outer), ptr_(std::move(ptr))
74 Вызывает outer_->num_assigned_threads_.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1999137"></a>

## base::internal::CheckedThreadLocalOwnedPointer::PtrTracker::~PtrTracker

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 77 · function

```
base::internal::CheckedThreadLocalOwnedPointer::PtrTracker::~PtrTracker()
```

Передаёт управление outer_->num_assigned_threads_.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает outer_->num_assigned_threads_.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1999138"></a>

## base::internal::CheckedThreadLocalOwnedPointer::DeleteTlsPtr

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_internal.h, строка 85 · function

```
void base::internal::CheckedThreadLocalOwnedPointer::DeleteTlsPtr(void * ptr)
```

AST · строки 85–85

```
85 Операция — delete static_cast<PtrTracker*>(ptr)
```

<a id="sym-1999139"></a>

## base::internal::PlatformThreadLocalStorage::AllocTLS

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 62 · prototype

```
bool base::internal::PlatformThreadLocalStorage::AllocTLS(TLSKey * key)
```

Комментарий исходника

```
The following methods need to be supported on each OS platform, so that
the Chromium ThreadLocalStore functionality can be constructed.
Chromium will use these methods to acquire a single OS slot, and then use
that to support a much larger number of Chromium slots (independent of the
OS restrictions).
The following returns true if it successfully is able to return an OS
key in |key|.
```

<a id="sym-1999140"></a>

## base::internal::PlatformThreadLocalStorage::FreeTLS

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 66 · prototype

```
void base::internal::PlatformThreadLocalStorage::FreeTLS(TLSKey key)
```

Комментарий исходника

```
Note: FreeTLS() doesn't have to be called, it is fine with this leak, OS
might not reuse released slot, you might just reset the TLS value with
SetTLSValue().
```

<a id="sym-1999141"></a>

## base::internal::PlatformThreadLocalStorage::SetTLSValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 67 · prototype

```
void base::internal::PlatformThreadLocalStorage::SetTLSValue(TLSKey key,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999142"></a>

## base::internal::PlatformThreadLocalStorage::GetTLSValue

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 68 · function

```
void * base::internal::PlatformThreadLocalStorage::GetTLSValue(TLSKey key)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
70   Возвращает TlsGetValue(key)
71   Ветка препроцессора — #elif BUILDFLAG(IS_POSIX) || BUILDFLAG(IS_FUCHSIA)
72     Возвращает pthread_getspecific(key)
```

<a id="sym-1999143"></a>

## base::internal::PlatformThreadLocalStorage::OnThreadExit

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 87 · prototype

```
void base::internal::PlatformThreadLocalStorage::OnThreadExit()
```

Комментарий исходника

```
Since Windows which doesn't support TLS destructor, the implementation
should use GetTLSValue() to retrieve the value of TLS slot.
```

<a id="sym-1999144"></a>

## base::internal::PlatformThreadLocalStorage::OnThreadExit

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 92 · prototype

```
void base::internal::PlatformThreadLocalStorage::OnThreadExit(void * value)
```

Комментарий исходника

```
|Value| is the data stored in TLS slot, The implementation can't use
GetTLSValue() to retrieve the value of slot as it has already been reset
in Posix.
```

<a id="sym-1999145"></a>

## base::ThreadLocalStorage::Slot::Slot

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 120 · prototype

```
base::ThreadLocalStorage::Slot::Slot(TLSDestructorFunc destructor=nullptr)
```

Комментарий исходника

```
|destructor| is a pointer to a function to perform per-thread cleanup of
this object.  If set to nullptr, no cleanup is done for this TLS slot.
```

<a id="sym-1999146"></a>

## base::ThreadLocalStorage::Slot::Slot

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 122 · prototype

```
base::ThreadLocalStorage::Slot::Slot(const Slot &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999147"></a>

## base::ThreadLocalStorage::Slot::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 123 · prototype

```
Slot & base::ThreadLocalStorage::Slot::operator =(const Slot &)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999148"></a>

## base::ThreadLocalStorage::Slot::~Slot

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 127 · prototype

```
base::ThreadLocalStorage::Slot::~Slot()
```

Комментарий исходника

```
If a destructor was set for this slot, removes the destructor so that
remaining threads exiting will not free data.
```

<a id="sym-1999149"></a>

## base::ThreadLocalStorage::Slot::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 131 · prototype

```
void * base::ThreadLocalStorage::Slot::Get() const
```

Комментарий исходника

```
Get the thread-local value stored in slot 'slot'.
Values are guaranteed to initially be zero.
```

<a id="sym-1999150"></a>

## base::ThreadLocalStorage::Slot::Set

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 135 · prototype

```
void base::ThreadLocalStorage::Slot::Set(void * value)
```

Комментарий исходника

```
Set the thread-local value stored in slot 'slot' to
value 'value'.
```

<a id="sym-1999151"></a>

## base::ThreadLocalStorage::Slot::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 138 · prototype

```
void base::ThreadLocalStorage::Slot::Initialize(TLSDestructorFunc destructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999152"></a>

## base::ThreadLocalStorage::Slot::Free

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 139 · prototype

```
void base::ThreadLocalStorage::Slot::Free()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999153"></a>

## base::ThreadLocalStorage::ThreadLocalStorage

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 146 · prototype

```
base::ThreadLocalStorage::ThreadLocalStorage(const ThreadLocalStorage &)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999154"></a>

## base::ThreadLocalStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 147 · prototype

```
ThreadLocalStorage & base::ThreadLocalStorage::operator =(const ThreadLocalStorage &)
```

Явное объявление · строки 147–147

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999155"></a>

## base::ThreadLocalStorage::HasBeenDestroyed

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_local_storage.h, строка 165 · prototype

```
bool base::ThreadLocalStorage::HasBeenDestroyed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999156"></a>

## GetLastProfileMac

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 117 · prototype

```
Profile * GetLastProfileMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999157"></a>

## ash::CameraAppUIShouldEnableLocalOverride

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 128 · prototype

```
bool ash::CameraAppUIShouldEnableLocalOverride(const std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999158"></a>

## chromeos::system::IsCoreSchedulingAvailable

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 163 · prototype

```
bool chromeos::system::IsCoreSchedulingAvailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999159"></a>

## chromeos::system::NumberOfPhysicalCores

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 164 · prototype

```
int chromeos::system::NumberOfPhysicalCores()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999160"></a>

## disk_cache::CleanupDirectorySync

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 219 · prototype

```
bool disk_cache::CleanupDirectorySync(const base::FilePath &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999161"></a>

## HasWaylandDisplay

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 364 · prototype

```
bool HasWaylandDisplay(base::Environment * env)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999162"></a>

## base::PathProviderWin

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 393 · prototype

```
bool base::PathProviderWin(int,FilePath *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999163"></a>

## base::internal::AssertBlockingAllowed

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 418 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::internal::AssertBlockingAllowed()
```

Комментарий исходника

```
Asserts that blocking calls are allowed in the current scope. This is an
internal call, external code should use ScopedBlockingCall instead, which
serves as a precise annotation of the scope that may/will block.
```

<a id="sym-1999164"></a>

## base::internal::AssertBlockingDisallowedForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 420 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::internal::AssertBlockingDisallowedForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999165"></a>

## base::DisallowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 426 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::DisallowBlocking()
```

Комментарий исходника

```
Disallows blocking on the current thread.
```

<a id="sym-1999166"></a>

## base::ScopedDisallowBlocking::ScopedDisallowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 433 · prototype

```
base::ScopedDisallowBlocking::ScopedDisallowBlocking(const ScopedDisallowBlocking &)
```

Явное объявление · строки 433–433

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999167"></a>

## base::ScopedDisallowBlocking::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 434 · prototype

```
ScopedDisallowBlocking & base::ScopedDisallowBlocking::operator =(const ScopedDisallowBlocking &)
```

Явное объявление · строки 434–434

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999168"></a>

## base::ScopedAllowBlocking::ScopedAllowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 446 · prototype

```
base::ScopedAllowBlocking::ScopedAllowBlocking(const ScopedAllowBlocking &)
```

Явное объявление · строки 446–446

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999169"></a>

## base::ScopedAllowBlocking::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 447 · prototype

```
ScopedAllowBlocking & base::ScopedAllowBlocking::operator =(const ScopedAllowBlocking &)
```

Явное объявление · строки 447–447

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999170"></a>

## base::ScopedAllowBlocking::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 450 · prototype

```
base::ScopedAllowBlocking::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,NestedAllowRestoresPreviousStack)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999171"></a>

## base::ScopedAllowBlocking::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 452 · prototype

```
base::ScopedAllowBlocking::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBlocking)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999172"></a>

## base::ScopedAllowBlocking::ScopedAllowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 512 · prototype

```
base::ScopedAllowBlocking::ScopedAllowBlocking(const Location & from_here=Location::Current ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1999173"></a>

## base::ScopedAllowBlocking::~ScopedAllowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 513 · prototype

```
base::ScopedAllowBlocking::~ScopedAllowBlocking()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999174"></a>

## base::ScopedAllowBlockingForTesting::ScopedAllowBlockingForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 522 · function

```
base::ScopedAllowBlockingForTesting::ScopedAllowBlockingForTesting()
```

AST · строки 522–522

```
522 Пустое тело функции.
```

<a id="sym-1999175"></a>

## base::ScopedAllowBlockingForTesting::ScopedAllowBlockingForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 524 · prototype

```
base::ScopedAllowBlockingForTesting::ScopedAllowBlockingForTesting(const ScopedAllowBlockingForTesting &)
```

Явное объявление · строки 524–524

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999176"></a>

## base::ScopedAllowBlockingForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 525 · prototype

```
ScopedAllowBlockingForTesting & base::ScopedAllowBlockingForTesting::operator =(const ScopedAllowBlockingForTesting &)
```

Явное объявление · строки 525–525

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999177"></a>

## base::ScopedAllowBlockingForTesting::~ScopedAllowBlockingForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 528 · function

```
base::ScopedAllowBlockingForTesting::~ScopedAllowBlockingForTesting()
```

AST · строки 528–528

```
528 Пустое тело функции.
```

<a id="sym-1999178"></a>

## base::DisallowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 536 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::DisallowBaseSyncPrimitives()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999179"></a>

## base::ScopedDisallowBaseSyncPrimitives::ScopedDisallowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 544 · prototype

```
base::ScopedDisallowBaseSyncPrimitives::ScopedDisallowBaseSyncPrimitives(const ScopedDisallowBaseSyncPrimitives &)
```

Явное объявление · строки 544–544

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999180"></a>

## base::ScopedDisallowBaseSyncPrimitives::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 546 · prototype

```
ScopedDisallowBaseSyncPrimitives & base::ScopedDisallowBaseSyncPrimitives::operator =(const ScopedDisallowBaseSyncPrimitives &)
```

Явное объявление · строки 546–546

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999181"></a>

## base::ScopedAllowBaseSyncPrimitives::ScopedAllowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 559 · prototype

```
base::ScopedAllowBaseSyncPrimitives::ScopedAllowBaseSyncPrimitives(const ScopedAllowBaseSyncPrimitives &)
```

Явное объявление · строки 559–559

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999182"></a>

## base::ScopedAllowBaseSyncPrimitives::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 560 · prototype

```
ScopedAllowBaseSyncPrimitives & base::ScopedAllowBaseSyncPrimitives::operator =(const ScopedAllowBaseSyncPrimitives &)
```

Явное объявление · строки 560–560

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999183"></a>

## base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 567 · prototype

```
base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBaseSyncPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
This can only be instantiated by friends. Use
ScopedAllowBaseSyncPrimitivesForTesting in unit tests to avoid the friend
requirement.
```

<a id="sym-1999184"></a>

## base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 569 · prototype

```
base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBaseSyncPrimitivesResetsState)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999185"></a>

## base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 571 · prototype

```
base::ScopedAllowBaseSyncPrimitives::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBaseSyncPrimitivesWithBlockingDisallowed)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999186"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 633 · prototype

```
base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope(const ScopedAllowBaseSyncPrimitivesOutsideBlockingScope &)
```

Явное объявление · строки 633–633

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999187"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 635 · prototype

```
ScopedAllowBaseSyncPrimitivesOutsideBlockingScope & base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::operator =(const ScopedAllowBaseSyncPrimitivesOutsideBlockingScope &)
```

Явное объявление · строки 635–635

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999188"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 642 · prototype

```
base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBaseSyncPrimitivesOutsideBlockingScope)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
This can only be instantiated by friends. Use
ScopedAllowBaseSyncPrimitivesForTesting in unit tests to avoid the friend
requirement.
```

<a id="sym-1999189"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 644 · prototype

```
base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::FRIEND_TEST_ALL_PREFIXES(ThreadRestrictionsTest,ScopedAllowBaseSyncPrimitivesOutsideBlockingScopeResetsState)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999190"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 717 · prototype

```
base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope(const Location & from_here=Location::Current ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1999191"></a>

## base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::~ScopedAllowBaseSyncPrimitivesOutsideBlockingScope

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 720 · prototype

```
base::ScopedAllowBaseSyncPrimitivesOutsideBlockingScope::~ScopedAllowBaseSyncPrimitivesOutsideBlockingScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999192"></a>

## base::ScopedAllowBaseSyncPrimitivesForTesting::ScopedAllowBaseSyncPrimitivesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 736 · prototype

```
base::ScopedAllowBaseSyncPrimitivesForTesting::ScopedAllowBaseSyncPrimitivesForTesting(const ScopedAllowBaseSyncPrimitivesForTesting &)
```

Явное объявление · строки 736–736

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999193"></a>

## base::ScopedAllowBaseSyncPrimitivesForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 738 · prototype

```
ScopedAllowBaseSyncPrimitivesForTesting & base::ScopedAllowBaseSyncPrimitivesForTesting::operator =(const ScopedAllowBaseSyncPrimitivesForTesting &)
```

Явное объявление · строки 738–738

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999194"></a>

## base::ScopedAllowUnresponsiveTasksForTesting::ScopedAllowUnresponsiveTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 755 · prototype

```
base::ScopedAllowUnresponsiveTasksForTesting::ScopedAllowUnresponsiveTasksForTesting(const ScopedAllowUnresponsiveTasksForTesting &)
```

Явное объявление · строки 755–755

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999195"></a>

## base::ScopedAllowUnresponsiveTasksForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 757 · prototype

```
ScopedAllowUnresponsiveTasksForTesting & base::ScopedAllowUnresponsiveTasksForTesting::operator =(const ScopedAllowUnresponsiveTasksForTesting &)
```

Явное объявление · строки 757–757

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999196"></a>

## base::internal::AssertBaseSyncPrimitivesAllowed

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 774 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::internal::AssertBaseSyncPrimitivesAllowed()
```

Комментарий исходника

```
Asserts that waiting on a //base sync primitive is allowed in the current
scope.
```

<a id="sym-1999197"></a>

## base::internal::ResetThreadRestrictionsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 778 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::internal::ResetThreadRestrictionsForTesting()
```

Комментарий исходника

```
Resets all thread restrictions on the current thread.
```

<a id="sym-1999198"></a>

## base::internal::AssertSingletonAllowed

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 783 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::internal::AssertSingletonAllowed()
```

Комментарий исходника

```
Check whether the current thread is allowed to use singletons (Singleton /
LazyInstance).  DCHECKs if not.
```

<a id="sym-1999199"></a>

## base::DisallowSingleton

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 789 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::DisallowSingleton()
```

Комментарий исходника

```
Disallow using singleton on the current thread.
```

<a id="sym-1999200"></a>

## base::ScopedDisallowSingleton::ScopedDisallowSingleton

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 796 · prototype

```
base::ScopedDisallowSingleton::ScopedDisallowSingleton(const ScopedDisallowSingleton &)
```

Явное объявление · строки 796–796

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999201"></a>

## base::ScopedDisallowSingleton::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 797 · prototype

```
ScopedDisallowSingleton & base::ScopedDisallowSingleton::operator =(const ScopedDisallowSingleton &)
```

Явное объявление · строки 797–797

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999202"></a>

## base::AssertLongCPUWorkAllowed

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 808 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::AssertLongCPUWorkAllowed()
```

Комментарий исходника

```
Asserts that running long CPU work is allowed in the current scope.
```

<a id="sym-1999203"></a>

## base::DisallowUnresponsiveTasks

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 811 · prototype

```
INLINE_OR_NOT_TAIL_CALLED void base::DisallowUnresponsiveTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999204"></a>

## base::ThreadRestrictions::ThreadRestrictions

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 816 · prototype

```
base::ThreadRestrictions::ThreadRestrictions()
```

Явное объявление · строки 816–816

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999205"></a>

## base::ThreadRestrictions::ScopedAllowIO::ScopedAllowIO

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 825 · prototype

```
base::ThreadRestrictions::ScopedAllowIO::ScopedAllowIO(const Location & from_here=Location::Current ())
```

Вхождение вызова · строки 825–825

```
825 В теле другой функции вызывается ScopedAllowIO(const Location& from_here = Location::Current()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999206"></a>

## base::ThreadRestrictions::ScopedAllowIO::ScopedAllowIO

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 827 · prototype

```
base::ThreadRestrictions::ScopedAllowIO::ScopedAllowIO(const ScopedAllowIO &)
```

Явное объявление · строки 827–827

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999207"></a>

## base::ThreadRestrictions::ScopedAllowIO::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 828 · prototype

```
ScopedAllowIO & base::ThreadRestrictions::ScopedAllowIO::operator =(const ScopedAllowIO &)
```

Явное объявление · строки 828–828

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999208"></a>

## base::ThreadRestrictions::ScopedAllowIO::~ScopedAllowIO

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 830 · prototype

```
base::ThreadRestrictions::ScopedAllowIO::~ScopedAllowIO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999209"></a>

## base::PermanentThreadAllowance::PermanentThreadAllowance

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 849 · prototype

```
base::PermanentThreadAllowance::PermanentThreadAllowance()
```

Явное объявление · строки 849–849

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999210"></a>

## base::PermanentThreadAllowance::AllowBlocking

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 857 · prototype

```
void base::PermanentThreadAllowance::AllowBlocking()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999211"></a>

## base::PermanentThreadAllowance::AllowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 858 · prototype

```
void base::PermanentThreadAllowance::AllowBaseSyncPrimitives()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999212"></a>

## base::PermanentSingletonAllowance::PermanentSingletonAllowance

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 866 · prototype

```
base::PermanentSingletonAllowance::PermanentSingletonAllowance()
```

Явное объявление · строки 866–866

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999213"></a>

## base::PermanentSingletonAllowance::AllowSingleton

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_restrictions.h, строка 873 · prototype

```
void base::PermanentSingletonAllowance::AllowSingleton()
```

Комментарий исходника

```
Re-allow singletons on this thread. Since //base APIs DisallowSingleton()
when they risk running past shutdown, this should only be called in rare
cases where the caller knows the process will be killed rather than
shutdown.
```

<a id="sym-1999214"></a>

## base::ThreadTaskRunnerHandle::Get

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 27 · prototype

```
const scoped_refptr<SingleThreadTaskRunner> & base::ThreadTaskRunnerHandle::Get()
```

Комментарий исходника

```
DEPRECATED: use SingleThreadTaskRunner::GetCurrentDefault instead
Gets the SingleThreadTaskRunner for the current thread.
```

<a id="sym-1999215"></a>

## base::ThreadTaskRunnerHandle::IsSet

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 32 · prototype

```
bool base::ThreadTaskRunnerHandle::IsSet()
```

Комментарий исходника

```
DEPRECATED: Use SingleThreadTaskRunner::HasCurrentDefault
Returns true if the SingleThreadTaskRunner is already created for
the current thread.
```

<a id="sym-1999216"></a>

## base::ThreadTaskRunnerHandle::ThreadTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 36 · function

```
base::ThreadTaskRunnerHandle::ThreadTaskRunnerHandle(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

AST · строки 36–38

```
38 Инициализирует — : contained_current_default_(std::move(task_runner))
38 Пустое тело функции.
```

<a id="sym-1999217"></a>

## base::ThreadTaskRunnerHandle::ThreadTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 40 · prototype

```
base::ThreadTaskRunnerHandle::ThreadTaskRunnerHandle(const ThreadTaskRunnerHandle &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999218"></a>

## base::ThreadTaskRunnerHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 41 · prototype

```
ThreadTaskRunnerHandle & base::ThreadTaskRunnerHandle::operator =(const ThreadTaskRunnerHandle &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999219"></a>

## base::ThreadTaskRunnerHandle::~ThreadTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 43 · prototype

```
base::ThreadTaskRunnerHandle::~ThreadTaskRunnerHandle()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999220"></a>

## base::ThreadTaskRunnerHandleOverride::ThreadTaskRunnerHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 65 · prototype

```
base::ThreadTaskRunnerHandleOverride::ThreadTaskRunnerHandleOverride(const ThreadTaskRunnerHandleOverride &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999221"></a>

## base::ThreadTaskRunnerHandleOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 67 · prototype

```
ThreadTaskRunnerHandleOverride & base::ThreadTaskRunnerHandleOverride::operator =(const ThreadTaskRunnerHandleOverride &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999222"></a>

## base::ThreadTaskRunnerHandleOverride::~ThreadTaskRunnerHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 69 · prototype

```
base::ThreadTaskRunnerHandleOverride::~ThreadTaskRunnerHandleOverride()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999223"></a>

## base::ThreadTaskRunnerHandleOverride::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 73 · prototype

```
base::ThreadTaskRunnerHandleOverride::FRIEND_TEST_ALL_PREFIXES(ThreadTaskRunnerHandleTest,NestedRunLoop)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999224"></a>

## base::ThreadTaskRunnerHandleOverride::ThreadTaskRunnerHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 88 · function

```
base::ThreadTaskRunnerHandleOverride::ThreadTaskRunnerHandleOverride(scoped_refptr<SingleThreadTaskRunner> overriding_task_runner,bool allow_nested_runloop=false)
```

AST · строки 88–92

```
91 Инициализирует — : contained_override_(std::move(overriding_task_runner), allow_nested_runloop)
92 Пустое тело функции.
```

<a id="sym-1999225"></a>

## base::ThreadTaskRunnerHandleOverrideForTesting::ThreadTaskRunnerHandleOverrideForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 104 · function

```
base::ThreadTaskRunnerHandleOverrideForTesting::ThreadTaskRunnerHandleOverrideForTesting(scoped_refptr<SingleThreadTaskRunner> overriding_task_runner)
```

AST · строки 104–106

```
106 Инициализирует — : contained_override_(std::move(overriding_task_runner))
106 Пустое тело функции.
```

<a id="sym-1999226"></a>

## base::ThreadTaskRunnerHandleOverrideForTesting::~ThreadTaskRunnerHandleOverrideForTesting

Source/ThirdParty/WebRTC/5414/Include/base/threading/thread_task_runner_handle.h, строка 108 · prototype

```
base::ThreadTaskRunnerHandleOverrideForTesting::~ThreadTaskRunnerHandleOverrideForTesting()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999227"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/threading/threading_features.h, строка 19 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kOptimizedRealtimeThreadingMac)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1999228"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/threading/threading_features.h, строка 29 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kEnableHangWatcher)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1999229"></a>

## base::Watchdog::Watchdog

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 36 · prototype

```
base::Watchdog::Watchdog(const TimeDelta & duration,const std::string & thread_watched_name,bool enabled)
```

Комментарий исходника

```
Constructor specifies how long the Watchdog will wait before alarming.
```

<a id="sym-1999230"></a>

## base::Watchdog::Watchdog

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 40 · prototype

```
base::Watchdog::Watchdog(const Watchdog &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999231"></a>

## base::Watchdog::operator =

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 41 · prototype

```
Watchdog & base::Watchdog::operator =(const Watchdog &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999232"></a>

## base::Watchdog::~Watchdog

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 43 · prototype

```
base::Watchdog::~Watchdog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999233"></a>

## base::Watchdog::Cleanup

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 46 · prototype

```
void base::Watchdog::Cleanup()
```

Комментарий исходника

```
Notify watchdog thread to finish up. Sets the state_ to SHUTDOWN.
```

<a id="sym-1999234"></a>

## base::Watchdog::IsJoinable

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 50 · prototype

```
bool base::Watchdog::IsJoinable()
```

Комментарий исходника

```
Returns true if we state_ is JOINABLE (which indicates that Watchdog has
exited).
```

<a id="sym-1999235"></a>

## base::Watchdog::Arm

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 53 · prototype

```
void base::Watchdog::Arm()
```

Комментарий исходника

```
Start timing, and alarm when time expires (unless we're disarm()ed.)
```

<a id="sym-1999236"></a>

## base::Watchdog::ArmSomeTimeDeltaAgo

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 54 · prototype

```
void base::Watchdog::ArmSomeTimeDeltaAgo(const TimeDelta & time_delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999237"></a>

## base::Watchdog::ArmAtStartTime

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 55 · prototype

```
void base::Watchdog::ArmAtStartTime(const TimeTicks start_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999238"></a>

## base::Watchdog::Disarm

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 58 · prototype

```
void base::Watchdog::Disarm()
```

Комментарий исходника

```
Reset time, and do not set off the alarm.
```

<a id="sym-1999239"></a>

## base::Watchdog::Alarm

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 62 · prototype

```
void base::Watchdog::Alarm()
```

Комментарий исходника

```
Alarm is called if the time expires after an Arm() without someone calling
Disarm().  This method can be overridden to create testable classes.
```

<a id="sym-1999240"></a>

## base::Watchdog::ResetStaticData

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 66 · prototype

```
void base::Watchdog::ResetStaticData()
```

Комментарий исходника

```
Reset static data to initial state. Useful for tests, to ensure
they are independent.
```

<a id="sym-1999241"></a>

## base::Watchdog::ThreadDelegate::ThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 71 · function

```
base::Watchdog::ThreadDelegate::ThreadDelegate(Watchdog * watchdog)
```

AST · строки 71–72

```
71 Инициализирует — : watchdog_(watchdog)
71 Пустое тело функции.
```

<a id="sym-1999242"></a>

## base::Watchdog::ThreadDelegate::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 73 · prototype

```
void base::Watchdog::ThreadDelegate::ThreadMain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999243"></a>

## base::Watchdog::ThreadDelegate::SetThreadName

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 76 · prototype

```
void base::Watchdog::ThreadDelegate::SetThreadName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999244"></a>

## base::Watchdog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/threading/watchdog.h, строка 87 · prototype

```
State state_ base::Watchdog::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1999245"></a>

## base::Clock::~Clock

Source/ThirdParty/WebRTC/5414/Include/base/time/clock.h, строка 30 · prototype

```
base::Clock::~Clock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999246"></a>

## base::Clock::Now

Source/ThirdParty/WebRTC/5414/Include/base/time/clock.h, строка 35 · prototype

```
Time base::Clock::Now() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999247"></a>

## base::DefaultClock::Now

Source/ThirdParty/WebRTC/5414/Include/base/time/default_clock.h, строка 20 · prototype

```
Time base::DefaultClock::Now() const
```

Комментарий исходника

```
Simply returns Time::Now().
```

<a id="sym-1999248"></a>

## base::DefaultClock::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/time/default_clock.h, строка 23 · prototype

```
DefaultClock * base::DefaultClock::GetInstance()
```

Комментарий исходника

```
Returns a shared instance of DefaultClock. This is thread-safe.
```

<a id="sym-1999249"></a>

## base::DefaultTickClock::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/default_tick_clock.h, строка 24 · prototype

```
TimeTicks base::DefaultTickClock::NowTicks() const
```

Комментарий исходника

```
Simply returns TimeTicks::Now().
```

<a id="sym-1999250"></a>

## base::DefaultTickClock::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/time/default_tick_clock.h, строка 27 · prototype

```
const DefaultTickClock * base::DefaultTickClock::GetInstance()
```

Комментарий исходника

```
Returns a shared instance of DefaultTickClock. This is thread-safe.
```

<a id="sym-1999251"></a>

## base::TickClock::~TickClock

Source/ThirdParty/WebRTC/5414/Include/base/time/tick_clock.h, строка 34 · prototype

```
base::TickClock::~TickClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999252"></a>

## base::TickClock::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/tick_clock.h, строка 40 · prototype

```
TimeTicks base::TickClock::NowTicks() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999253"></a>

## base::Microseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 118 · prototype

```
TimeDelta base::Microseconds(T n)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999398)

<a id="sym-1999254"></a>

## base::TimeDelta::TimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 124 · prototype

```
base::TimeDelta::TimeDelta()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999255"></a>

## base::TimeDelta::FromQPCValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 127 · prototype

```
TimeDelta base::TimeDelta::FromQPCValue(LONGLONG qpc_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999256"></a>

## base::TimeDelta::FromFileTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 130 · prototype

```
TimeDelta base::TimeDelta::FromFileTime(FILETIME ft)
```

Комментарий исходника

```
TODO(crbug.com/989694): Avoid base::TimeDelta factory functions
based on absolute time
```

<a id="sym-1999257"></a>

## base::TimeDelta::FromWinrtDateTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 131 · prototype

```
TimeDelta base::TimeDelta::FromWinrtDateTime(ABI::Windows::Foundation::DateTime dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999258"></a>

## base::TimeDelta::FromTimeSpec

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 133 · prototype

```
TimeDelta base::TimeDelta::FromTimeSpec(const timespec & ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999259"></a>

## base::TimeDelta::FromZxDuration

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 136 · prototype

```
TimeDelta base::TimeDelta::FromZxDuration(zx_duration_t nanos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999260"></a>

## base::TimeDelta::FromMachTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 139 · prototype

```
TimeDelta base::TimeDelta::FromMachTime(uint64_t mach_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999261"></a>

## base::TimeDelta::FromInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 148 · function

```
TimeDelta base::TimeDelta::FromInternalValue(int64_t delta)
```

Возвращает результат TimeDelta с аргументами delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает TimeDelta(delta)
```

<a id="sym-1999262"></a>

## base::TimeDelta::Max

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 159 · prototype

```
TimeDelta base::TimeDelta::Max()
```

[Разбор связанной реализации](symbols-2000.md#sym-1999407)

Комментарий исходника

```
Returns the maximum time delta, which should be greater than any reasonable
time delta we might compare it to. If converted to double with ToDouble()
it becomes an IEEE double infinity. Use FiniteMax() if you want a very
large number that doesn't do this. TimeDelta math saturates at the end
points so adding to TimeDelta::Max() leaves the value unchanged.
Subtracting should leave the value unchanged but currently changes it
TODO(https://crbug.com/869387).
```

<a id="sym-1999263"></a>

## base::TimeDelta::Min

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 164 · prototype

```
TimeDelta base::TimeDelta::Min()
```

[Разбор связанной реализации](symbols-2000.md#sym-1999408)

Комментарий исходника

```
Returns the minimum time delta, which should be less than than any
reasonable time delta we might compare it to. For more details see the
comments for Max().
```

<a id="sym-1999264"></a>

## base::TimeDelta::FiniteMax

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 168 · prototype

```
TimeDelta base::TimeDelta::FiniteMax()
```

[Разбор связанной реализации](symbols-2000.md#sym-1999409)

Комментарий исходника

```
Returns the maximum time delta which is not equivalent to infinity. Only
subtracting a finite time delta from this time delta has a defined result.
```

<a id="sym-1999265"></a>

## base::TimeDelta::FiniteMin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 172 · prototype

```
TimeDelta base::TimeDelta::FiniteMin()
```

[Разбор связанной реализации](symbols-2000.md#sym-1999410)

Комментарий исходника

```
Returns the minimum time delta which is not equivalent to -infinity. Only
adding a finite time delta to this time delta has a defined result.
```

<a id="sym-1999266"></a>

## base::TimeDelta::ToInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 180 · function

```
int64_t base::TimeDelta::ToInternalValue() const
```

AST · строки 180–180

```
180 Возвращает delta_
```

<a id="sym-1999267"></a>

## base::TimeDelta::magnitude

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 183 · function

```
TimeDelta base::TimeDelta::magnitude() const
```

AST · строки 183–183

```
183 Возвращает TimeDelta(delta_.Abs())
```

<a id="sym-1999268"></a>

## base::TimeDelta::is_zero

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 186 · function

```
bool base::TimeDelta::is_zero() const
```

Результат определяет оператор == для левого операнда delta_ и правого операнда 0.

AST · строки 186–186

```
186 Возвращает delta_ == 0
```

<a id="sym-1999269"></a>

## base::TimeDelta::is_positive

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 187 · function

```
bool base::TimeDelta::is_positive() const
```

Результат определяет оператор > для левого операнда delta_ и правого операнда 0.

AST · строки 187–187

```
187 Возвращает delta_ > 0
```

<a id="sym-1999270"></a>

## base::TimeDelta::is_negative

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 188 · function

```
bool base::TimeDelta::is_negative() const
```

Результат определяет оператор < для левого операнда delta_ и правого операнда 0.

AST · строки 188–188

```
188 Возвращает delta_ < 0
```

<a id="sym-1999271"></a>

## base::TimeDelta::is_max

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 191 · function

```
bool base::TimeDelta::is_max() const
```

AST · строки 191–191

```
191 Возвращает *this == Max()
```

<a id="sym-1999272"></a>

## base::TimeDelta::is_min

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 192 · function

```
bool base::TimeDelta::is_min() const
```

AST · строки 192–192

```
192 Возвращает *this == Min()
```

<a id="sym-1999273"></a>

## base::TimeDelta::is_inf

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 193 · function

```
bool base::TimeDelta::is_inf() const
```

AST · строки 193–193

```
193 Возвращает is_min() || is_max()
```

<a id="sym-1999274"></a>

## base::TimeDelta::ToTimeSpec

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 196 · prototype

```
struct:timespec base::TimeDelta::ToTimeSpec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999275"></a>

## base::TimeDelta::ToZxDuration

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 199 · prototype

```
zx_duration_t base::TimeDelta::ToZxDuration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999276"></a>

## base::TimeDelta::ToWinrtDateTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 202 · prototype

```
ABI::Windows::Foundation::DateTime base::TimeDelta::ToWinrtDateTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999277"></a>

## base::TimeDelta::ToHz

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 207 · prototype

```
double base::TimeDelta::ToHz() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999401)

Комментарий исходника

```
Returns the frequency in Hertz (cycles per second) that has a period of
*this.
```

<a id="sym-1999278"></a>

## base::TimeDelta::InDays

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 219 · prototype

```
int base::TimeDelta::InDays() const
```

Комментарий исходника

```
Returns the time delta in some unit. Minimum argument values return as
-inf for doubles and min type values otherwise. Maximum ones are treated as
+inf for doubles and max type values otherwise. Their results will produce
an is_min() or is_max() TimeDelta. The InXYZF versions return a floating
point value. The InXYZ versions return a truncated value (aka rounded
towards zero, std::trunc() behavior). The InXYZFloored() versions round to
lesser integers (std::floor() behavior). The XYZRoundedUp() versions round
up to greater integers (std::ceil() behavior). WARNING: Floating point
arithmetic is such that XXX(t.InXXXF()) may not precisely equal |t|.
Hence, floating point values should not be used for storage.
```

<a id="sym-1999279"></a>

## base::TimeDelta::InDaysFloored

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 220 · prototype

```
int base::TimeDelta::InDaysFloored() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999280"></a>

## base::TimeDelta::InHours

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 221 · prototype

```
int base::TimeDelta::InHours() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999402)

<a id="sym-1999281"></a>

## base::TimeDelta::InMinutes

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 222 · prototype

```
int base::TimeDelta::InMinutes() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999403)

<a id="sym-1999282"></a>

## base::TimeDelta::InSecondsF

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 223 · prototype

```
double base::TimeDelta::InSecondsF() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999404)

<a id="sym-1999283"></a>

## base::TimeDelta::InSeconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 224 · prototype

```
int64_t base::TimeDelta::InSeconds() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999405)

<a id="sym-1999284"></a>

## base::TimeDelta::InMillisecondsF

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 225 · prototype

```
double base::TimeDelta::InMillisecondsF() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999285"></a>

## base::TimeDelta::InMilliseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 226 · prototype

```
int64_t base::TimeDelta::InMilliseconds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999286"></a>

## base::TimeDelta::InMillisecondsRoundedUp

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 227 · prototype

```
int64_t base::TimeDelta::InMillisecondsRoundedUp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999287"></a>

## base::TimeDelta::InMicroseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 228 · function

```
int64_t base::TimeDelta::InMicroseconds() const
```

AST · строки 228–228

```
228 Возвращает delta_
```

<a id="sym-1999288"></a>

## base::TimeDelta::InMicrosecondsF

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 229 · prototype

```
double base::TimeDelta::InMicrosecondsF() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999289"></a>

## base::TimeDelta::InNanoseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 230 · prototype

```
int64_t base::TimeDelta::InNanoseconds() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999406)

<a id="sym-1999290"></a>

## base::TimeDelta::operator +

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 233 · prototype

```
TimeDelta base::TimeDelta::operator +(TimeDelta other) const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999315)

Комментарий исходника

```
Computations with other deltas.
```

<a id="sym-1999291"></a>

## base::TimeDelta::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 234 · prototype

```
TimeDelta base::TimeDelta::operator -(TimeDelta other) const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999316)

<a id="sym-1999292"></a>

## base::TimeDelta::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 236 · function

```
TimeDelta & base::TimeDelta::operator +=(TimeDelta other)
```

Границы Ctags · строки 236–238

```
237 Возвращает *this = (*this + other)
```

<a id="sym-1999293"></a>

## base::TimeDelta::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 239 · function

```
TimeDelta & base::TimeDelta::operator -=(TimeDelta other)
```

Границы Ctags · строки 239–241

```
240 Возвращает *this = (*this - other)
```

<a id="sym-1999294"></a>

## base::TimeDelta::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 242 · function

```
TimeDelta base::TimeDelta::operator -() const
```

AST · строки 242–246

```
243 Если (!is_inf())
244   Возвращает TimeDelta(-delta_)
245 Возвращает (delta_ < 0) ? Max() : Min()
```

<a id="sym-1999295"></a>

## base::TimeDelta::operator *

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 250 · function

```
TimeDelta base::TimeDelta::operator *(T a) const
```

Возвращает результат TimeDelta с аргументами int64_t{delta_ * a}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает TimeDelta(int64_t{delta_ * a})
```

<a id="sym-1999296"></a>

## base::TimeDelta::operator /

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 254 · function

```
TimeDelta base::TimeDelta::operator /(T a) const
```

Возвращает результат TimeDelta с аргументами int64_t{delta_ / a}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
255 Возвращает TimeDelta(int64_t{delta_ / a})
```

<a id="sym-1999297"></a>

## base::TimeDelta::operator *=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 258 · function

```
TimeDelta & base::TimeDelta::operator *=(T a)
```

Границы Ctags · строки 258–260

```
259 Возвращает *this = (*this * a)
```

<a id="sym-1999298"></a>

## base::TimeDelta::operator /=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 262 · function

```
TimeDelta & base::TimeDelta::operator /=(T a)
```

Границы Ctags · строки 262–264

```
263 Возвращает *this = (*this / a)
```

<a id="sym-1999299"></a>

## base::TimeDelta::operator /

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 270 · function

```
double base::TimeDelta::operator /(TimeDelta a) const
```

AST · строки 270–279

```
275 Вызывает CHECK(!is_zero() || !a.is_zero())
276 Вызывает CHECK(!is_inf() || !a.is_inf())
278 Возвращает ToDouble() / a.ToDouble()
```

<a id="sym-1999300"></a>

## base::TimeDelta::IntDiv

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 280 · function

```
int64_t base::TimeDelta::IntDiv(TimeDelta a) const
```

AST · строки 280–291

```
281 Если (!is_inf() && !a.is_zero())
282   Возвращает int64_t{delta_ / a.delta_}
286 Вызывает CHECK(!is_zero() || !a.is_zero())
287 Вызывает CHECK(!is_inf() || !a.is_inf())
288 Возвращает ((delta_ < 0) == (a.delta_ < 0)) ? std::numeric_limits<int64_t>::max() : std::numeric_limits<int64_t>::min()
```

<a id="sym-1999301"></a>

## base::TimeDelta::operator %

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 293 · function

```
TimeDelta base::TimeDelta::operator %(TimeDelta a) const
```

AST · строки 293–296

```
294 Возвращает TimeDelta( (is_inf() || a.is_zero() || a.is_inf()) ? delta_ : (delta_ % a.delta_))
```

<a id="sym-1999302"></a>

## base::TimeDelta::operator %=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 297 · function

```
TimeDelta & base::TimeDelta::operator %=(TimeDelta other)
```

Границы Ctags · строки 297–299

```
298 Возвращает *this = (*this % other)
```

<a id="sym-1999303"></a>

## base::TimeDelta::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 302 · function

```
bool base::TimeDelta::operator ==(TimeDelta other) const
```

Результат определяет оператор == для левого операнда delta_ и правого операнда other.delta_.

AST · строки 302–304

```
303 Возвращает delta_ == other.delta_
```

<a id="sym-1999304"></a>

## base::TimeDelta::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 305 · function

```
bool base::TimeDelta::operator !=(TimeDelta other) const
```

Результат определяет оператор != для левого операнда delta_ и правого операнда other.delta_.

AST · строки 305–307

```
306 Возвращает delta_ != other.delta_
```

<a id="sym-1999305"></a>

## base::TimeDelta::operator <

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 308 · function

```
bool base::TimeDelta::operator <(TimeDelta other) const
```

Результат определяет оператор < для левого операнда delta_ и правого операнда other.delta_.

AST · строки 308–310

```
309 Возвращает delta_ < other.delta_
```

<a id="sym-1999306"></a>

## base::TimeDelta::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 311 · function

```
bool base::TimeDelta::operator <=(TimeDelta other) const
```

Результат определяет оператор <= для левого операнда delta_ и правого операнда other.delta_.

AST · строки 311–313

```
312 Возвращает delta_ <= other.delta_
```

<a id="sym-1999307"></a>

## base::TimeDelta::operator >

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 314 · function

```
bool base::TimeDelta::operator >(TimeDelta other) const
```

Результат определяет оператор > для левого операнда delta_ и правого операнда other.delta_.

AST · строки 314–316

```
315 Возвращает delta_ > other.delta_
```

<a id="sym-1999308"></a>

## base::TimeDelta::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 317 · function

```
bool base::TimeDelta::operator >=(TimeDelta other) const
```

Результат определяет оператор >= для левого операнда delta_ и правого операнда other.delta_.

AST · строки 317–319

```
318 Возвращает delta_ >= other.delta_
```

<a id="sym-1999309"></a>

## base::TimeDelta::CeilToMultiple

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 323 · prototype

```
TimeDelta base::TimeDelta::CeilToMultiple(TimeDelta interval) const
```

Комментарий исходника

```
Returns this delta, ceiled/floored/rounded-away-from-zero to the nearest
multiple of |interval|.
```

<a id="sym-1999310"></a>

## base::TimeDelta::FloorToMultiple

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 324 · prototype

```
TimeDelta base::TimeDelta::FloorToMultiple(TimeDelta interval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999311"></a>

## base::TimeDelta::RoundToMultiple

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 325 · prototype

```
TimeDelta base::TimeDelta::RoundToMultiple(TimeDelta interval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999312"></a>

## base::TimeDelta::TimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 331 · function

```
base::TimeDelta::TimeDelta(int64_t delta_us)
```

AST · строки 331–331

```
331 Инициализирует — : delta_(delta_us)
331 Пустое тело функции.
```

<a id="sym-1999313"></a>

## base::TimeDelta::TimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 332 · function

```
base::TimeDelta::TimeDelta(ClampedNumeric<int64_t> delta_us)
```

AST · строки 332–333

```
333 Инициализирует — : delta_(delta_us)
333 Пустое тело функции.
```

<a id="sym-1999314"></a>

## base::TimeDelta::ToDouble

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 337 · function

```
double base::TimeDelta::ToDouble() const
```

AST · строки 337–342

```
338 Если (!is_inf())
339   Возвращает static_cast<double>(delta_)
340 Возвращает (delta_ < 0) ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity()
```

<a id="sym-1999315"></a>

## base::TimeDelta::operator +

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 348 · function

```
TimeDelta base::TimeDelta::operator +(TimeDelta other) const
```

AST · строки 348–355

```
349 Если (!other.is_inf())
350   Возвращает TimeDelta(delta_ + other.delta_)
353 Вызывает CHECK(!is_inf() || (delta_ == other.delta_))
354 Возвращает other
```

<a id="sym-1999316"></a>

## base::TimeDelta::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 357 · function

```
TimeDelta base::TimeDelta::operator -(TimeDelta other) const
```

AST · строки 357–364

```
358 Если (!other.is_inf())
359   Возвращает TimeDelta(delta_ - other.delta_)
362 Вызывает CHECK_NE(int64_t{delta_}, int64_t{other.delta_})
363 Возвращает (other.delta_ < 0) ? Max() : Min()
```

<a id="sym-1999317"></a>

## base::operator *

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 367 · function

```
TimeDelta base::operator *(T a,TimeDelta td)
```

AST · строки 367–369

```
368 Возвращает td * a
```

<a id="sym-1999318"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 372 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,TimeDelta time_delta)
```

Комментарий исходника

```
For logging use only.
```

<a id="sym-1999319"></a>

## base::time_internal::TimeBase::is_null

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 415 · function

```
bool base::time_internal::TimeBase::is_null() const
```

Результат определяет оператор == для левого операнда us_ и правого операнда 0.

AST · строки 415–415

```
415 Возвращает us_ == 0
```

<a id="sym-1999320"></a>

## base::time_internal::TimeBase::is_max

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 418 · function

```
bool base::time_internal::TimeBase::is_max() const
```

AST · строки 418–418

```
418 Возвращает *this == Max()
```

<a id="sym-1999321"></a>

## base::time_internal::TimeBase::is_min

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 419 · function

```
bool base::time_internal::TimeBase::is_min() const
```

AST · строки 419–419

```
419 Возвращает *this == Min()
```

<a id="sym-1999322"></a>

## base::time_internal::TimeBase::is_inf

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 420 · function

```
bool base::time_internal::TimeBase::is_inf() const
```

AST · строки 420–420

```
420 Возвращает is_min() || is_max()
```

<a id="sym-1999323"></a>

## base::time_internal::TimeBase::Max

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 424 · function

```
TimeClass base::time_internal::TimeBase::Max()
```

AST · строки 424–426

```
425 Возвращает TimeClass(std::numeric_limits<int64_t>::max())
```

<a id="sym-1999324"></a>

## base::time_internal::TimeBase::Min

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 428 · function

```
TimeClass base::time_internal::TimeBase::Min()
```

AST · строки 428–430

```
429 Возвращает TimeClass(std::numeric_limits<int64_t>::min())
```

<a id="sym-1999325"></a>

## base::time_internal::TimeBase::ToInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 436 · function

```
int64_t base::time_internal::TimeBase::ToInternalValue() const
```

AST · строки 436–436

```
436 Возвращает us_
```

<a id="sym-1999326"></a>

## base::time_internal::TimeBase::since_origin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 444 · prototype

```
TimeDelta base::time_internal::TimeBase::since_origin() const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999411)

Комментарий исходника

```
The amount of time since the origin (or "zero") point. This is a syntactic
convenience to aid in code readability, mainly for debugging/testing use
cases.

Warning: While the Time subclass has a fixed origin point, the origin for
the other subclasses can vary each time the application is restarted.
```

<a id="sym-1999327"></a>

## base::time_internal::TimeBase::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 450 · prototype

```
NOINLINE TimeDelta base::time_internal::TimeBase::operator -(const TimeBase<TimeClass> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999328"></a>

## base::time_internal::TimeBase::operator +

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 453 · prototype

```
TimeClass base::time_internal::TimeBase::operator +(TimeDelta delta) const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999413)

Комментарий исходника

```
Return a new time modified by some delta.
```

<a id="sym-1999329"></a>

## base::time_internal::TimeBase::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 454 · prototype

```
TimeClass base::time_internal::TimeBase::operator -(TimeDelta delta) const
```

[Разбор связанной реализации](symbols-2000.md#sym-1999414)

<a id="sym-1999330"></a>

## base::time_internal::TimeBase::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 457 · function

```
TimeClass & base::time_internal::TimeBase::operator +=(TimeDelta delta)
```

Границы Ctags · строки 457–459

```
458 Возвращает static_cast<TimeClass&>(*this = (*this + delta))
```

<a id="sym-1999331"></a>

## base::time_internal::TimeBase::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 460 · function

```
TimeClass & base::time_internal::TimeBase::operator -=(TimeDelta delta)
```

Границы Ctags · строки 460–462

```
461 Возвращает static_cast<TimeClass&>(*this = (*this - delta))
```

<a id="sym-1999332"></a>

## base::time_internal::TimeBase::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 465 · function

```
bool base::time_internal::TimeBase::operator ==(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор == для левого операнда us_ и правого операнда other.us_.

AST · строки 465–467

```
466 Возвращает us_ == other.us_
```

<a id="sym-1999333"></a>

## base::time_internal::TimeBase::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 468 · function

```
bool base::time_internal::TimeBase::operator !=(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор != для левого операнда us_ и правого операнда other.us_.

AST · строки 468–470

```
469 Возвращает us_ != other.us_
```

<a id="sym-1999334"></a>

## base::time_internal::TimeBase::operator <

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 471 · function

```
bool base::time_internal::TimeBase::operator <(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор < для левого операнда us_ и правого операнда other.us_.

AST · строки 471–473

```
472 Возвращает us_ < other.us_
```

<a id="sym-1999335"></a>

## base::time_internal::TimeBase::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 474 · function

```
bool base::time_internal::TimeBase::operator <=(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор <= для левого операнда us_ и правого операнда other.us_.

AST · строки 474–476

```
475 Возвращает us_ <= other.us_
```

<a id="sym-1999336"></a>

## base::time_internal::TimeBase::operator >

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 477 · function

```
bool base::time_internal::TimeBase::operator >(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор > для левого операнда us_ и правого операнда other.us_.

AST · строки 477–479

```
478 Возвращает us_ > other.us_
```

<a id="sym-1999337"></a>

## base::time_internal::TimeBase::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 480 · function

```
bool base::time_internal::TimeBase::operator >=(const TimeBase<TimeClass> & other) const
```

Результат определяет оператор >= для левого операнда us_ и правого операнда other.us_.

AST · строки 480–482

```
481 Возвращает us_ >= other.us_
```

<a id="sym-1999338"></a>

## base::time_internal::TimeBase::TimeBase

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 485 · function

```
base::time_internal::TimeBase::TimeBase(int64_t us)
```

AST · строки 485–485

```
485 Инициализирует — : us_(us)
485 Пустое тело функции.
```

<a id="sym-1999339"></a>

## base::time_internal::HasConstantRateTSC

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 498 · prototype

```
BASE_EXPORT bool base::time_internal::HasConstantRateTSC()
```

Комментарий исходника

```
Returns true if the CPU support constant rate TSC.
```

<a id="sym-1999340"></a>

## base::time_internal::TSCTicksPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 502 · prototype

```
BASE_EXPORT double base::time_internal::TSCTicksPerSecond()
```

Комментарий исходника

```
Returns the frequency of the TSC in ticks per second, or 0 if it hasn't
been measured yet. Needs to be guarded with a call to HasConstantRateTSC().
```

<a id="sym-1999341"></a>

## base::operator +

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 509 · function

```
TimeClass base::operator +(TimeDelta delta,TimeClass t)
```

AST · строки 509–511

```
510 Возвращает t + delta
```

<a id="sym-1999342"></a>

## base::Time::Exploded::HasValidValues

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 587 · prototype

```
bool base::Time::Exploded::HasValidValues() const
```

Комментарий исходника

```
A cursory test for whether the data members are within their
respective ranges. A 'true' return value does not guarantee the
Exploded value can be successfully converted to a Time value.
```

<a id="sym-1999343"></a>

## base::Time::Time

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 591 · function

```
base::Time::Time()
```

AST · строки 591–591

```
591 Инициализирует — : TimeBase(0)
591 Пустое тело функции.
```

<a id="sym-1999344"></a>

## base::Time::UnixEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 594 · function

```
Time base::Time::UnixEpoch()
```

Возвращает результат Time с аргументами kTimeTToMicrosecondsOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает Time(kTimeTToMicrosecondsOffset)
```

<a id="sym-1999345"></a>

## base::Time::Now

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 599 · prototype

```
Time base::Time::Now()
```

Комментарий исходника

```
Returns the current time. Watch out, the system might adjust its clock
in which case time will actually go backwards. We don't guarantee that
times are increasing, or that two calls to Now() won't be the same.
```

<a id="sym-1999346"></a>

## base::Time::NowFromSystemTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 605 · prototype

```
Time base::Time::NowFromSystemTime()
```

Комментарий исходника

```
Returns the current time. Same as Now() except that this function always
uses system time so that there are no discrepancies between the returned
time and system time even on virtual environments including our test bot.
For timing sensitive unittests, this function should be used.
```

<a id="sym-1999347"></a>

## base::Time::FromDeltaSinceWindowsEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 623 · function

```
Time base::Time::FromDeltaSinceWindowsEpoch(TimeDelta delta)
```

AST · строки 623–625

```
624 Возвращает Time(delta.InMicroseconds())
```

<a id="sym-1999348"></a>

## base::Time::ToDeltaSinceWindowsEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 627 · function

```
TimeDelta base::Time::ToDeltaSinceWindowsEpoch() const
```

Возвращает результат Microseconds с аргументами us_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–629

```
628 Возвращает Microseconds(us_)
```

<a id="sym-1999349"></a>

## base::Time::FromTimeT

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 632 · prototype

```
Time base::Time::FromTimeT(time_t tt)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999415)

Комментарий исходника

```
Converts to/from time_t in UTC and a Time class.
```

<a id="sym-1999350"></a>

## base::Time::ToTimeT

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 633 · prototype

```
time_t base::Time::ToTimeT() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999351"></a>

## base::Time::FromDoubleT

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 640 · prototype

```
Time base::Time::FromDoubleT(double dt)
```

Комментарий исходника

```
Converts time to/from a double which is the number of seconds since epoch
(Jan 1, 1970).  Webkit uses this format to represent time.
Because WebKit initializes double time value to 0 to indicate "not
initialized", we map it to empty Time object that also means "not
initialized".
```

<a id="sym-1999352"></a>

## base::Time::ToDoubleT

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 641 · prototype

```
double base::Time::ToDoubleT() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999353"></a>

## base::Time::FromTimeSpec

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 648 · prototype

```
Time base::Time::FromTimeSpec(const timespec & ts)
```

Комментарий исходника

```
Converts the timespec structure to time. MacOS X 10.8.3 (and tentatively,
earlier versions) will have the |ts|'s tv_nsec component zeroed out,
having a 1 second resolution, which agrees with
https://developer.apple.com/legacy/library/#technotes/tn/tn1150.html#HFSPlusDates.
```

<a id="sym-1999354"></a>

## base::Time::FromJsTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 659 · prototype

```
Time base::Time::FromJsTime(double ms_since_epoch)
```

Комментарий исходника

```
Converts to/from the Javascript convention for times, a number of
milliseconds since the epoch:
https://developer.mozilla.org/en/JavaScript/Reference/Global_Objects/Date/getTime.

Don't use ToJsTime() in new code, since it contains a subtle hack (only
exactly 1601-01-01 00:00 UTC is represented as 1970-01-01 00:00 UTC), and
that is not appropriate for general use. Try to use ToJsTimeIgnoringNull()
unless you have a very good reason to use ToJsTime().
```

<a id="sym-1999355"></a>

## base::Time::ToJsTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 660 · prototype

```
double base::Time::ToJsTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999356"></a>

## base::Time::ToJsTimeIgnoringNull

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 661 · prototype

```
double base::Time::ToJsTimeIgnoringNull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999357"></a>

## base::Time::FromJavaTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 666 · prototype

```
Time base::Time::FromJavaTime(int64_t ms_since_epoch)
```

Комментарий исходника

```
Converts to/from Java convention for times, a number of milliseconds since
the epoch. Because the Java format has less resolution, converting to Java
time is a lossy operation.
```

<a id="sym-1999358"></a>

## base::Time::ToJavaTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 667 · prototype

```
int64_t base::Time::ToJavaTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999359"></a>

## base::Time::FromTimeVal

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 670 · prototype

```
Time base::Time::FromTimeVal(struct timeval t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999360"></a>

## base::Time::ToTimeVal

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 671 · prototype

```
struct:timeval base::Time::ToTimeVal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999361"></a>

## base::Time::FromZxTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 675 · prototype

```
Time base::Time::FromZxTime(zx_time_t time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999362"></a>

## base::Time::ToZxTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 676 · prototype

```
zx_time_t base::Time::ToZxTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999363"></a>

## base::Time::FromCFAbsoluteTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 680 · prototype

```
Time base::Time::FromCFAbsoluteTime(CFAbsoluteTime t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999364"></a>

## base::Time::ToCFAbsoluteTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 681 · prototype

```
CFAbsoluteTime base::Time::ToCFAbsoluteTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999365"></a>

## base::Time::FromNSDate

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 683 · prototype

```
Time base::Time::FromNSDate(NSDate * date)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999366"></a>

## base::Time::ToNSDate

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 684 · prototype

```
NSDate * base::Time::ToNSDate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999367"></a>

## base::Time::FromFileTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 689 · prototype

```
Time base::Time::FromFileTime(FILETIME ft)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999368"></a>

## base::Time::ToFileTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 690 · prototype

```
FILETIME base::Time::ToFileTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999369"></a>

## base::Time::EnableHighResolutionTimer

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 698 · prototype

```
void base::Time::EnableHighResolutionTimer(bool enable)
```

Комментарий исходника

```
Enable or disable Windows high resolution timer.
```

<a id="sym-1999370"></a>

## base::Time::ActivateHighResolutionTimer

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 707 · prototype

```
bool base::Time::ActivateHighResolutionTimer(bool activate)
```

Комментарий исходника

```
Activates or deactivates the high resolution timer based on the |activate|
flag.  If the HighResolutionTimer is not Enabled (see
EnableHighResolutionTimer), this function will return false.  Otherwise
returns true.  Each successful activate call must be paired with a
subsequent deactivate call.
All callers to activate the high resolution timer must eventually call
this function to deactivate the high resolution timer.
```

<a id="sym-1999371"></a>

## base::Time::IsHighResolutionTimerInUse

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 712 · prototype

```
bool base::Time::IsHighResolutionTimerInUse()
```

Комментарий исходника

```
Returns true if the high resolution timer is both enabled and activated.
This is provided for testing only, and is not tracked in a thread-safe
way.
```

<a id="sym-1999372"></a>

## base::Time::ResetHighResolutionTimerUsage

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 723 · prototype

```
void base::Time::ResetHighResolutionTimerUsage()
```

Комментарий исходника

```
The following two functions are used to report the fraction of elapsed time
that the high resolution timer is activated.
ResetHighResolutionTimerUsage() resets the cumulative usage and starts the
measurement interval and GetHighResolutionTimerUsage() returns the
percentage of time since the reset that the high resolution timer was
activated.
ResetHighResolutionTimerUsage() must be called at least once before calling
GetHighResolutionTimerUsage(); otherwise the usage result would be
undefined.
```

<a id="sym-1999373"></a>

## base::Time::GetHighResolutionTimerUsage

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 724 · prototype

```
double base::Time::GetHighResolutionTimerUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999374"></a>

## base::Time::FromUTCExploded

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 733 · function

```
bool base::Time::FromUTCExploded(const Exploded & exploded,Time * time)
```

Возвращает результат FromExploded с аргументами false, exploded, time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает FromExploded(false, exploded, time)
```

<a id="sym-1999375"></a>

## base::Time::FromLocalExploded

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 737 · function

```
bool base::Time::FromLocalExploded(const Exploded & exploded,Time * time)
```

Возвращает результат FromExploded с аргументами true, exploded, time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает FromExploded(true, exploded, time)
```

<a id="sym-1999376"></a>

## base::Time::FromString

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 756 · function

```
bool base::Time::FromString(const char * time_string,Time * parsed_time)
```

Возвращает результат FromStringInternal с аргументами time_string, true, parsed_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает FromStringInternal(time_string, true, parsed_time)
```

<a id="sym-1999377"></a>

## base::Time::FromUTCString

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 760 · function

```
bool base::Time::FromUTCString(const char * time_string,Time * parsed_time)
```

Возвращает результат FromStringInternal с аргументами time_string, false, parsed_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает FromStringInternal(time_string, false, parsed_time)
```

<a id="sym-1999378"></a>

## base::Time::UTCExplode

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 776 · function

```
void base::Time::UTCExplode(Exploded * exploded) const
```

Передаёт управление Explode с аргументами false, exploded. Сам вызов записан как отдельная инструкция.

AST · строки 776–776

```
776 Вызывает Explode(false, exploded)
```

<a id="sym-1999379"></a>

## base::Time::LocalExplode

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 777 · function

```
void base::Time::LocalExplode(Exploded * exploded) const
```

Передаёт управление Explode с аргументами true, exploded. Сам вызов записан как отдельная инструкция.

AST · строки 777–777

```
777 Вызывает Explode(true, exploded)
```

<a id="sym-1999380"></a>

## base::Time::UTCMidnight

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 781 · function

```
Time base::Time::UTCMidnight() const
```

Возвращает результат Midnight с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает Midnight(false)
```

<a id="sym-1999381"></a>

## base::Time::LocalMidnight

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 782 · function

```
Time base::Time::LocalMidnight() const
```

Возвращает результат Midnight с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–782

```
782 Возвращает Midnight(true)
```

<a id="sym-1999382"></a>

## base::Time::FromInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 793 · function

```
Time base::Time::FromInternalValue(int64_t us)
```

Возвращает результат Time с аргументами us. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–793

```
793 Возвращает Time(us)
```

<a id="sym-1999383"></a>

## base::Time::Time

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 798 · function

```
base::Time::Time(int64_t microseconds_since_win_epoch)
```

AST · строки 798–799

```
799 Инициализирует — : TimeBase(microseconds_since_win_epoch)
799 Пустое тело функции.
```

<a id="sym-1999384"></a>

## base::Time::Explode

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 803 · prototype

```
void base::Time::Explode(bool is_local,Exploded * exploded) const
```

Комментарий исходника

```
Explodes the given time to either local time |is_local = true| or UTC
|is_local = false|.
```

<a id="sym-1999385"></a>

## base::Time::FromExploded

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 809 · prototype

```
bool base::Time::FromExploded(bool is_local,const Exploded & exploded,Time * time)
```

Комментарий исходника

```
Unexplodes a given time assuming the source is either local time
|is_local = true| or UTC |is_local = false|. Function returns false on
failure and sets |time| to Time(0). Otherwise returns true and sets |time|
to non-exploded time.
```

<a id="sym-1999386"></a>

## base::Time::ExplodeUsingIcu

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 815 · prototype

```
void base::Time::ExplodeUsingIcu(int64_t millis_since_unix_epoch,bool is_local,Exploded * exploded)
```

Комментарий исходника

```
Some platforms use the ICU library to provide To/FromExploded, when their
native library implementations are insufficient in some way.
```

<a id="sym-1999387"></a>

## base::Time::FromExplodedUsingIcu

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 818 · prototype

```
bool base::Time::FromExplodedUsingIcu(bool is_local,const Exploded & exploded,int64_t * millis_since_unix_epoch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999388"></a>

## base::Time::Midnight

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 825 · prototype

```
Time base::Time::Midnight(bool is_local) const
```

Комментарий исходника

```
Rounds down the time to the nearest day in either local time
|is_local = true| or UTC |is_local = false|.
```

<a id="sym-1999389"></a>

## base::Time::FromStringInternal

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 834 · prototype

```
bool base::Time::FromStringInternal(const char * time_string,bool is_local,Time * parsed_time)
```

Комментарий исходника

```
Converts a string representation of time to a Time object.
An example of a time string which is converted is as below:-
"Tue, 15 Nov 1994 12:45:26 GMT". If the timezone is not specified
in the input string, local time |is_local = true| or
UTC |is_local = false| is assumed. A timezone that cannot be parsed
(e.g. "UTC" which is not specified in RFC822) is treated as if the
timezone is not specified.
```

<a id="sym-1999390"></a>

## base::Time::ExplodedMostlyEquals

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 839 · prototype

```
bool base::Time::ExplodedMostlyEquals(const Exploded & lhs,const Exploded & rhs)
```

Комментарий исходника

```
Comparison does not consider |day_of_week| when doing the operation.
```

<a id="sym-1999391"></a>

## base::Time::FromMillisecondsSinceUnixEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 844 · prototype

```
bool base::Time::FromMillisecondsSinceUnixEpoch(int64_t unix_milliseconds,Time * time)
```

Комментарий исходника

```
Converts the provided time in milliseconds since the Unix epoch (1970) to a
Time object, avoiding overflows.
```

<a id="sym-1999392"></a>

## base::Time::ToRoundedDownMillisecondsSinceUnixEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 850 · prototype

```
int64_t base::Time::ToRoundedDownMillisecondsSinceUnixEpoch() const
```

Комментарий исходника

```
Returns the milliseconds since the Unix epoch (1970), rounding the
microseconds towards -infinity.
```

<a id="sym-1999393"></a>

## base::Days

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 859 · function

```
TimeDelta base::Days(T n)
```

AST · строки 859–862

```
860 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) * Time::kMicrosecondsPerDay)
```

<a id="sym-1999394"></a>

## base::Hours

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 864 · function

```
TimeDelta base::Hours(T n)
```

AST · строки 864–867

```
865 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) * Time::kMicrosecondsPerHour)
```

<a id="sym-1999395"></a>

## base::Minutes

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 869 · function

```
TimeDelta base::Minutes(T n)
```

AST · строки 869–872

```
870 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) * Time::kMicrosecondsPerMinute)
```

<a id="sym-1999396"></a>

## base::Seconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 874 · function

```
TimeDelta base::Seconds(T n)
```

AST · строки 874–877

```
875 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) * Time::kMicrosecondsPerSecond)
```

<a id="sym-1999397"></a>

## base::Milliseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 879 · function

```
TimeDelta base::Milliseconds(T n)
```

AST · строки 879–882

```
880 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) * Time::kMicrosecondsPerMillisecond)
```

<a id="sym-1999398"></a>

## base::Microseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 884 · function

```
TimeDelta base::Microseconds(T n)
```

AST · строки 884–886

```
885 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n))
```

<a id="sym-1999399"></a>

## base::Nanoseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 888 · function

```
TimeDelta base::Nanoseconds(T n)
```

AST · строки 888–891

```
889 Возвращает TimeDelta::FromInternalValue(MakeClampedNum(n) / Time::kNanosecondsPerMicrosecond)
```

<a id="sym-1999400"></a>

## base::Hertz

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 893 · function

```
TimeDelta base::Hertz(T n)
```

AST · строки 893–897

```
894 Возвращает n ? TimeDelta::FromInternalValue(Time::kMicrosecondsPerSecond / MakeClampedNum(n)) : TimeDelta::Max()
```

<a id="sym-1999401"></a>

## base::TimeDelta::ToHz

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 901 · function

```
double base::TimeDelta::ToHz() const
```

AST · строки 901–903

```
902 Возвращает Seconds(1) / *this
```

<a id="sym-1999402"></a>

## base::TimeDelta::InHours

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 905 · function

```
int base::TimeDelta::InHours() const
```

AST · строки 905–909

```
908 Возвращает saturated_cast<int>(delta_ / Time::kMicrosecondsPerHour)
```

<a id="sym-1999403"></a>

## base::TimeDelta::InMinutes

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 911 · function

```
int base::TimeDelta::InMinutes() const
```

AST · строки 911–915

```
914 Возвращает saturated_cast<int>(delta_ / Time::kMicrosecondsPerMinute)
```

<a id="sym-1999404"></a>

## base::TimeDelta::InSecondsF

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 917 · function

```
double base::TimeDelta::InSecondsF() const
```

AST · строки 917–922

```
918 Если (!is_inf())
919   Возвращает static_cast<double>(delta_) / Time::kMicrosecondsPerSecond
920 Возвращает (delta_ < 0) ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity()
```

<a id="sym-1999405"></a>

## base::TimeDelta::InSeconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 924 · function

```
int64_t base::TimeDelta::InSeconds() const
```

AST · строки 924–926

```
925 Возвращает is_inf() ? delta_ : (delta_ / Time::kMicrosecondsPerSecond)
```

<a id="sym-1999406"></a>

## base::TimeDelta::InNanoseconds

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 928 · function

```
int64_t base::TimeDelta::InNanoseconds() const
```

Возвращает результат base::ClampMul с аргументами delta_, Time::kNanosecondsPerMicrosecond. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–930

```
929 Возвращает base::ClampMul(delta_, Time::kNanosecondsPerMicrosecond)
```

<a id="sym-1999407"></a>

## base::TimeDelta::Max

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 933 · function

```
TimeDelta base::TimeDelta::Max()
```

AST · строки 933–935

```
934 Возвращает TimeDelta(std::numeric_limits<int64_t>::max())
```

<a id="sym-1999408"></a>

## base::TimeDelta::Min

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 938 · function

```
TimeDelta base::TimeDelta::Min()
```

AST · строки 938–940

```
939 Возвращает TimeDelta(std::numeric_limits<int64_t>::min())
```

<a id="sym-1999409"></a>

## base::TimeDelta::FiniteMax

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 943 · function

```
TimeDelta base::TimeDelta::FiniteMax()
```

AST · строки 943–945

```
944 Возвращает TimeDelta(std::numeric_limits<int64_t>::max() - 1)
```

<a id="sym-1999410"></a>

## base::TimeDelta::FiniteMin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 948 · function

```
TimeDelta base::TimeDelta::FiniteMin()
```

AST · строки 948–950

```
949 Возвращает TimeDelta(std::numeric_limits<int64_t>::min() + 1)
```

<a id="sym-1999411"></a>

## base::time_internal::TimeBase::since_origin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 956 · function

```
TimeDelta base::time_internal::TimeBase::since_origin() const
```

Возвращает результат Microseconds с аргументами us_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–958

```
957 Возвращает Microseconds(us_)
```

<a id="sym-1999412"></a>

## base::time_internal::TimeBase::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 961 · function

```
TimeDelta base::time_internal::TimeBase::operator -(const TimeBase<TimeClass> & other) const
```

Возвращает результат Microseconds с аргументами us_ - other.us_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает Microseconds(us_ - other.us_)
```

<a id="sym-1999413"></a>

## base::time_internal::TimeBase::operator +

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 967 · function

```
TimeClass base::time_internal::TimeBase::operator +(TimeDelta delta) const
```

AST · строки 967–969

```
968 Возвращает TimeClass((Microseconds(us_) + delta).InMicroseconds())
```

<a id="sym-1999414"></a>

## base::time_internal::TimeBase::operator -

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 972 · function

```
TimeClass base::time_internal::TimeBase::operator -(TimeDelta delta) const
```

AST · строки 972–974

```
973 Возвращает TimeClass((Microseconds(us_) - delta).InMicroseconds())
```

<a id="sym-1999415"></a>

## base::Time::FromTimeT

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 981 · function

```
Time base::Time::FromTimeT(time_t tt)
```

AST · строки 981–987

```
982 Если (tt == 0)
983   Возвращает Time()
984 Возвращает (tt == std::numeric_limits<time_t>::max()) ? Max() : (UnixEpoch() + Seconds(tt))
```

<a id="sym-1999416"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 990 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,Time time)
```

Комментарий исходника

```
For logging use only.
```

<a id="sym-1999417"></a>

## base::TimeTicks::TimeTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1007 · function

```
base::TimeTicks::TimeTicks()
```

AST · строки 1007–1007

```
1007 Инициализирует — : TimeBase(0)
1007 Пустое тело функции.
```

<a id="sym-1999418"></a>

## base::TimeTicks::Now

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1013 · prototype

```
TimeTicks base::TimeTicks::Now()
```

Комментарий исходника

```
Platform-dependent tick count representing "right now." When
IsHighResolution() returns false, the resolution of the clock could be
as coarse as ~15.6ms. Otherwise, the resolution should be no worse than one
microsecond.
```

<a id="sym-1999419"></a>

## base::TimeTicks::IsHighResolution

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1019 · prototype

```
bool base::TimeTicks::IsHighResolution()
```

Комментарий исходника

```
Returns true if the high resolution clock is working on this system and
Now() will return high resolution values. Note that, on systems where the
high resolution clock works but is deemed inefficient, the low resolution
clock will be used instead.
```

<a id="sym-1999420"></a>

## base::TimeTicks::IsConsistentAcrossProcesses

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1026 · prototype

```
bool base::TimeTicks::IsConsistentAcrossProcesses()
```

Комментарий исходника

```
Returns true if TimeTicks is consistent across processes, meaning that
timestamps taken on different processes can be safely compared with one
another. (Note that, even on platforms where this returns true, time values
from different threads that are within one tick of each other must be
considered to have an ambiguous ordering.)
```

<a id="sym-1999421"></a>

## base::TimeTicks::FromZxTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1030 · prototype

```
TimeTicks base::TimeTicks::FromZxTime(zx_time_t nanos_since_boot)
```

Комментарий исходника

```
Converts between TimeTicks and an ZX_CLOCK_MONOTONIC zx_time_t value.
```

<a id="sym-1999422"></a>

## base::TimeTicks::ToZxTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1031 · prototype

```
zx_time_t base::TimeTicks::ToZxTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999423"></a>

## base::TimeTicks::FromQPCValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1038 · prototype

```
TimeTicks base::TimeTicks::FromQPCValue(LONGLONG qpc_value)
```

Комментарий исходника

```
Translates an absolute QPC timestamp into a TimeTicks value. The returned
value has the same origin as Now(). Do NOT attempt to use this if
IsHighResolution() returns false.
```

<a id="sym-1999424"></a>

## base::TimeTicks::FromMachAbsoluteTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1042 · prototype

```
TimeTicks base::TimeTicks::FromMachAbsoluteTime(uint64_t mach_absolute_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999425"></a>

## base::TimeTicks::SetMachTimebaseInfoForTesting

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1045 · prototype

```
mach_timebase_info_data_t base::TimeTicks::SetMachTimebaseInfoForTesting(mach_timebase_info_data_t timebase)
```

Комментарий исходника

```
Sets the current Mach timebase to `timebase`. Returns the old timebase.
```

<a id="sym-1999426"></a>

## base::TimeTicks::FromUptimeMillis

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1055 · prototype

```
TimeTicks base::TimeTicks::FromUptimeMillis(int64_t uptime_millis_value)
```

Комментарий исходника

```
Converts to TimeTicks the value obtained from SystemClock.uptimeMillis().
Note: this conversion may be non-monotonic in relation to previously
obtained TimeTicks::Now() values because of the truncation (to
milliseconds) performed by uptimeMillis().
```

<a id="sym-1999427"></a>

## base::TimeTicks::FromJavaNanoTime

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1064 · prototype

```
TimeTicks base::TimeTicks::FromJavaNanoTime(int64_t nano_time_value)
```

Комментарий исходника

```
Converts to TimeTicks the value obtained from System.nanoTime(). This
conversion will be monotonic in relation to previously obtained
TimeTicks::Now() values as the clocks are based on the same posix monotonic
clock, with nanoTime() potentially providing higher resolution.
```

<a id="sym-1999428"></a>

## base::TimeTicks::ToUptimeMillis

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1068 · prototype

```
jlong base::TimeTicks::ToUptimeMillis() const
```

Комментарий исходника

```
Truncates the TimeTicks value to the precision of SystemClock#uptimeMillis.
Note that the clocks already share the same monotonic clock source.
```

<a id="sym-1999429"></a>

## base::TimeTicks::ToUptimeMicros

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1077 · prototype

```
jlong base::TimeTicks::ToUptimeMicros() const
```

Комментарий исходника

```
Returns the TimeTicks value as microseconds in the timebase of
SystemClock#uptimeMillis.
Note that the clocks already share the same monotonic clock source.

System.nanoTime() may be used to get sub-millisecond precision in Java code
and may be compared against this value as the two share the same clock
source (though be sure to convert nanos to micros).
```

<a id="sym-1999430"></a>

## base::TimeTicks::UnixEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1089 · prototype

```
TimeTicks base::TimeTicks::UnixEpoch()
```

Комментарий исходника

```
Get an estimate of the TimeTick value at the time of the UnixEpoch. Because
Time and TimeTicks respond differently to user-set time and NTP
adjustments, this number is only an estimate. Nevertheless, this can be
useful when you need to relate the value of TimeTicks to a real time and
date. Note: Upon first invocation, this function takes a snapshot of the
realtime clock to establish a reference point.  This function will return
the same value for the duration of the application, but will be different
in future application runs.
```

<a id="sym-1999431"></a>

## base::TimeTicks::SetSharedUnixEpoch

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1091 · prototype

```
void base::TimeTicks::SetSharedUnixEpoch(TimeTicks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999432"></a>

## base::TimeTicks::SnappedToNextTick

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1096 · prototype

```
TimeTicks base::TimeTicks::SnappedToNextTick(TimeTicks tick_phase,TimeDelta tick_interval) const
```

Комментарий исходника

```
Returns |this| snapped to the next tick, given a |tick_phase| and
repeating |tick_interval| in both directions. |this| may be before,
after, or equal to the |tick_phase|.
```

<a id="sym-1999433"></a>

## base::TimeTicks::GetClock

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1102 · prototype

```
Clock base::TimeTicks::GetClock()
```

Комментарий исходника

```
Returns an enum indicating the underlying clock being used to generate
TimeTicks timestamps. This function should only be used for debugging and
logging purposes.
```

<a id="sym-1999434"></a>

## base::TimeTicks::FromInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1113 · function

```
TimeTicks base::TimeTicks::FromInternalValue(int64_t us)
```

Возвращает результат TimeTicks с аргументами us. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1113–1115

```
1114 Возвращает TimeTicks(us)
```

<a id="sym-1999435"></a>

## base::TimeTicks::SetMockTickFunction

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1120 · prototype

```
TickFunctionType base::TimeTicks::SetMockTickFunction(TickFunctionType ticker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999436"></a>

## base::TimeTicks::TimeTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1128 · function

```
base::TimeTicks::TimeTicks(int64_t us)
```

AST · строки 1128–1128

```
1128 Инициализирует — : TimeBase(us)
1128 Пустое тело функции.
```

<a id="sym-1999437"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1132 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,TimeTicks time_ticks)
```

Комментарий исходника

```
For logging use only.
```

<a id="sym-1999438"></a>

## base::ThreadTicks::ThreadTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1140 · function

```
base::ThreadTicks::ThreadTicks()
```

AST · строки 1140–1140

```
1140 Инициализирует — : TimeBase(0)
1140 Пустое тело функции.
```

<a id="sym-1999439"></a>

## base::ThreadTicks::IsSupported

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1143 · function

```
bool base::ThreadTicks::IsSupported()
```

AST · строки 1143–1152

```
1144 Ветка препроцессора — #if (defined(_POSIX_THREAD_CPUTIME) && (_POSIX_THREAD_CPUTIME >= 0)) || \
1146   Возвращает true
1147   Ветка препроцессора — #elif BUILDFLAG(IS_WIN)
1148     Возвращает IsSupportedWin()
1149     Ветка препроцессора — #else
1150       Возвращает false
```

<a id="sym-1999440"></a>

## base::ThreadTicks::WaitUntilInitialized

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1156 · function

```
void base::ThreadTicks::WaitUntilInitialized()
```

AST · строки 1156–1160

```
1157 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
1158   Вызывает WaitUntilInitializedWin()
```

<a id="sym-1999441"></a>

## base::ThreadTicks::Now

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1169 · prototype

```
ThreadTicks base::ThreadTicks::Now()
```

Комментарий исходника

```
Returns thread-specific CPU-time on systems that support this feature.
Needs to be guarded with a call to IsSupported(). Use this timer
to (approximately) measure how much time the calling thread spent doing
actual work vs. being de-scheduled. May return bogus results if the thread
migrates to another CPU between two calls. Returns an empty ThreadTicks
object until the initialization is completed. If a clock reading is
absolutely needed, call WaitUntilInitialized() before this method.
```

<a id="sym-1999442"></a>

## base::ThreadTicks::GetForThread

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1175 · prototype

```
ThreadTicks base::ThreadTicks::GetForThread(const PlatformThreadHandle & thread_handle)
```

Комментарий исходника

```
Similar to Now() above except this returns thread-specific CPU time for an
arbitrary thread. All comments for Now() method above apply apply to this
method as well.
```

<a id="sym-1999443"></a>

## base::ThreadTicks::FromInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1187 · function

```
ThreadTicks base::ThreadTicks::FromInternalValue(int64_t us)
```

Возвращает результат ThreadTicks с аргументами us. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1189

```
1188 Возвращает ThreadTicks(us)
```

<a id="sym-1999444"></a>

## base::ThreadTicks::ThreadTicks

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1196 · function

```
base::ThreadTicks::ThreadTicks(int64_t us)
```

AST · строки 1196–1196

```
1196 Инициализирует — : TimeBase(us)
1196 Пустое тело функции.
```

<a id="sym-1999445"></a>

## base::ThreadTicks::IsSupportedWin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1199 · prototype

```
bool base::ThreadTicks::IsSupportedWin()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1148](symbols-2000.md#sym-1999439)

<a id="sym-1999446"></a>

## base::ThreadTicks::WaitUntilInitializedWin

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1200 · prototype

```
void base::ThreadTicks::WaitUntilInitializedWin()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1158](symbols-2000.md#sym-1999440)

<a id="sym-1999447"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1205 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,ThreadTicks time_ticks)
```

Комментарий исходника

```
For logging use only.
```

<a id="sym-1999448"></a>

## base::TimeFormatHTTP

Source/ThirdParty/WebRTC/5414/Include/base/time/time.h, строка 1209 · prototype

```
BASE_EXPORT std::string base::TimeFormatHTTP(base::Time time)
```

Комментарий исходника

```
Returns a string representation of the given time in the IMF-fixdate format
defined by RFC 7231 (satisfying its HTTP-date format).
```

<a id="sym-1999449"></a>

## base::TimeDeltaFromString

Source/ThirdParty/WebRTC/5414/Include/base/time/time_delta_from_string.h, строка 33 · prototype

```
BASE_EXPORT absl::optional<TimeDelta> base::TimeDeltaFromString(StringPiece duration_string)
```

Комментарий исходника

```
Helper function for TimeDelta.
This is not part of TimeDelta to avoid dragging the includes above into
base/time/time.h.

From Go's doc at https://golang.org/pkg/time/#ParseDuration
[ParseDuration] parses a duration string. A duration string is
a possibly signed sequence of decimal numbers, each with optional
fraction and a unit suffix, such as "300ms", "-1.5h" or "2h45m".
Valid time units are "ns", "us" "ms", "s", "m", "h".

Special values that are allowed without specifying units:
"0", "+0", "-0" -> TimeDelta()
"inf", "+inf"   -> TimeDelta::Max()
"-inf"          -> TimeDelta::Min()
Returns `absl::nullopt` when parsing fails. Numbers larger than 2^63-1
will fail parsing. Overflowing `number * unit` will return +/-inf, as
appropriate.
```

<a id="sym-1999450"></a>

## base::subtle::ScopedTimeClockOverrides::ScopedTimeClockOverrides

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 38 · prototype

```
base::subtle::ScopedTimeClockOverrides::ScopedTimeClockOverrides(TimeNowFunction time_override,TimeTicksNowFunction time_ticks_override,ThreadTicksNowFunction thread_ticks_override)
```

Комментарий исходника

```
Pass |nullptr| for any override if it shouldn't be overriden.
```

<a id="sym-1999451"></a>

## base::subtle::ScopedTimeClockOverrides::ScopedTimeClockOverrides

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 42 · prototype

```
base::subtle::ScopedTimeClockOverrides::ScopedTimeClockOverrides(const ScopedTimeClockOverrides &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999452"></a>

## base::subtle::ScopedTimeClockOverrides::operator =

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 43 · prototype

```
ScopedTimeClockOverrides & base::subtle::ScopedTimeClockOverrides::operator =(const ScopedTimeClockOverrides &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999453"></a>

## base::subtle::ScopedTimeClockOverrides::~ScopedTimeClockOverrides

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 46 · prototype

```
base::subtle::ScopedTimeClockOverrides::~ScopedTimeClockOverrides()
```

Комментарий исходника

```
Restores the platform default Now() functions.
```

<a id="sym-1999454"></a>

## base::subtle::ScopedTimeClockOverrides::overrides_active

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 48 · function

```
bool base::subtle::ScopedTimeClockOverrides::overrides_active()
```

AST · строки 48–48

```
48 Возвращает overrides_active_
```

<a id="sym-1999455"></a>

## base::subtle::TimeNowIgnoringOverride

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 59 · prototype

```
BASE_EXPORT Time base::subtle::TimeNowIgnoringOverride()
```

Комментарий исходника

```
These methods return the platform default Time::Now / TimeTicks::Now /
ThreadTicks::Now values even while an override is in place. These methods
should only be used in places where emulated time should be disregarded. For
example, they can be used to implement test timeouts for tests that may
override time.
```

<a id="sym-1999456"></a>

## base::subtle::TimeNowFromSystemTimeIgnoringOverride

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 60 · prototype

```
BASE_EXPORT Time base::subtle::TimeNowFromSystemTimeIgnoringOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999457"></a>

## base::subtle::TimeTicksNowIgnoringOverride

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 61 · prototype

```
BASE_EXPORT TimeTicks base::subtle::TimeTicksNowIgnoringOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999458"></a>

## base::subtle::ThreadTicksNowIgnoringOverride

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 62 · prototype

```
BASE_EXPORT ThreadTicks base::subtle::ThreadTicksNowIgnoringOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999459"></a>

## base::subtle::MaybeTimeTicksNowIgnoringOverride

Source/ThirdParty/WebRTC/5414/Include/base/time/time_override.h, строка 67 · prototype

```
BASE_EXPORT absl::optional<TimeTicks> base::subtle::MaybeTimeTicksNowIgnoringOverride()
```

Комментарий исходника

```
Equivalent to TimeTicksNowIgnoringOverride(), but is allowed to fail and
return absl::nullopt. This may safely be used in a signal handler.
```

<a id="sym-1999460"></a>

## base::TimeToISO8601

Source/ThirdParty/WebRTC/5414/Include/base/time/time_to_iso8601.h, строка 16 · prototype

```
BASE_EXPORT std::string base::TimeToISO8601(const base::Time & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999461"></a>

## base::ElapsedTimer::ElapsedTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 16 · prototype

```
base::ElapsedTimer::ElapsedTimer()
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается ElapsedTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999462"></a>

## base::ElapsedTimer::ElapsedTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 18 · prototype

```
base::ElapsedTimer::ElapsedTimer(const ElapsedTimer &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999463"></a>

## base::ElapsedTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 19 · prototype

```
ElapsedTimer & base::ElapsedTimer::operator =(const ElapsedTimer &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999464"></a>

## base::ElapsedTimer::ElapsedTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 21 · prototype

```
base::ElapsedTimer::ElapsedTimer(ElapsedTimer && other)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается ElapsedTimer(ElapsedTimer&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999465"></a>

## base::ElapsedTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 23 · prototype

```
void base::ElapsedTimer::operator =(ElapsedTimer && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999466"></a>

## base::ElapsedTimer::Elapsed

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 26 · prototype

```
TimeDelta base::ElapsedTimer::Elapsed() const
```

Комментарий исходника

```
Returns the time elapsed since object construction.
```

<a id="sym-1999467"></a>

## base::ElapsedTimer::Begin

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 29 · function

```
TimeTicks base::ElapsedTimer::Begin() const
```

AST · строки 29–29

```
29 Возвращает begin_
```

<a id="sym-1999468"></a>

## base::ElapsedThreadTimer::ElapsedThreadTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 38 · prototype

```
base::ElapsedThreadTimer::ElapsedThreadTimer()
```

Вхождение вызова · строки 38–38

```
38 В теле другой функции вызывается ElapsedThreadTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999469"></a>

## base::ElapsedThreadTimer::ElapsedThreadTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 40 · prototype

```
base::ElapsedThreadTimer::ElapsedThreadTimer(const ElapsedThreadTimer &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999470"></a>

## base::ElapsedThreadTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 41 · prototype

```
ElapsedThreadTimer & base::ElapsedThreadTimer::operator =(const ElapsedThreadTimer &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999471"></a>

## base::ElapsedThreadTimer::Elapsed

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 45 · prototype

```
TimeDelta base::ElapsedThreadTimer::Elapsed() const
```

Комментарий исходника

```
Returns the ThreadTicks time elapsed since object construction.
Only valid if |is_supported()| returns true, otherwise returns TimeDelta().
```

<a id="sym-1999472"></a>

## base::ElapsedThreadTimer::is_supported

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 47 · function

```
bool base::ElapsedThreadTimer::is_supported() const
```

AST · строки 47–47

```
47 Возвращает is_supported_
```

<a id="sym-1999473"></a>

## base::ScopedMockElapsedTimersForTest::ScopedMockElapsedTimersForTest

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 65 · prototype

```
base::ScopedMockElapsedTimersForTest::ScopedMockElapsedTimersForTest()
```

Комментарий исходника

```
ScopedMockElapsedTimersForTest is not thread-safe (it must be instantiated
in a test before other threads begin using ElapsedTimers; and it must
conversely outlive any usage of ElapsedTimer in that test).
```

<a id="sym-1999474"></a>

## base::ScopedMockElapsedTimersForTest::ScopedMockElapsedTimersForTest

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 67 · prototype

```
base::ScopedMockElapsedTimersForTest::ScopedMockElapsedTimersForTest(const ScopedMockElapsedTimersForTest &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999475"></a>

## base::ScopedMockElapsedTimersForTest::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 69 · prototype

```
ScopedMockElapsedTimersForTest & base::ScopedMockElapsedTimersForTest::operator =(const ScopedMockElapsedTimersForTest &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999476"></a>

## base::ScopedMockElapsedTimersForTest::~ScopedMockElapsedTimersForTest

Source/ThirdParty/WebRTC/5414/Include/base/timer/elapsed_timer.h, строка 72 · prototype

```
base::ScopedMockElapsedTimersForTest::~ScopedMockElapsedTimersForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999477"></a>

## base::HighResolutionTimerManager::HighResolutionTimerManager

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 21 · prototype

```
base::HighResolutionTimerManager::HighResolutionTimerManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999478"></a>

## base::HighResolutionTimerManager::HighResolutionTimerManager

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 23 · prototype

```
base::HighResolutionTimerManager::HighResolutionTimerManager(const HighResolutionTimerManager &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999479"></a>

## base::HighResolutionTimerManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 24 · prototype

```
HighResolutionTimerManager & base::HighResolutionTimerManager::operator =(const HighResolutionTimerManager &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999480"></a>

## base::HighResolutionTimerManager::OnPowerStateChange

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 30 · prototype

```
void base::HighResolutionTimerManager::OnPowerStateChange(bool on_battery_power)
```

Комментарий исходника

```
base::PowerStateObserver methods.
```

<a id="sym-1999481"></a>

## base::HighResolutionTimerManager::OnSuspend

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 32 · prototype

```
void base::HighResolutionTimerManager::OnSuspend()
```

Комментарий исходника

```
base::PowerSuspendObserver methods.
```

<a id="sym-1999482"></a>

## base::HighResolutionTimerManager::OnResume

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 33 · prototype

```
void base::HighResolutionTimerManager::OnResume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999483"></a>

## base::HighResolutionTimerManager::hi_res_clock_available

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 36 · function

```
bool base::HighResolutionTimerManager::hi_res_clock_available() const
```

AST · строки 36–36

```
36 Возвращает hi_res_clock_available_
```

<a id="sym-1999484"></a>

## base::HighResolutionTimerManager::UseHiResClock

Source/ThirdParty/WebRTC/5414/Include/base/timer/hi_res_timer_manager.h, строка 40 · prototype

```
void base::HighResolutionTimerManager::UseHiResClock(bool use)
```

Комментарий исходника

```
Enable or disable the faster multimedia timer.
```

<a id="sym-1999485"></a>

## base::LapTimer::LapTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 33 · prototype

```
base::LapTimer::LapTimer(int warmup_laps,TimeDelta time_limit,int check_interval,TimerMethod timing_method=TimerMethod::kUseTimeTicks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999486"></a>

## base::LapTimer::LapTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 38 · prototype

```
base::LapTimer::LapTimer(TimerMethod timing_method=TimerMethod::kUseTimeTicks)
```

Комментарий исходника

```
Create LapTimer with sensible default values.
```

<a id="sym-1999487"></a>

## base::LapTimer::LapTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 40 · prototype

```
base::LapTimer::LapTimer(const LapTimer &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999488"></a>

## base::LapTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 41 · prototype

```
LapTimer & base::LapTimer::operator =(const LapTimer &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999489"></a>

## base::LapTimer::Reset

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 44 · prototype

```
void base::LapTimer::Reset()
```

Комментарий исходника

```
Sets the timer back to its starting state.
```

<a id="sym-1999490"></a>

## base::LapTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 46 · prototype

```
void base::LapTimer::Start()
```

Комментарий исходника

```
Sets the start point to now.
```

<a id="sym-1999491"></a>

## base::LapTimer::IsWarmedUp

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 48 · prototype

```
bool base::LapTimer::IsWarmedUp() const
```

Комментарий исходника

```
Returns true if there are no more warmup laps to do.
```

<a id="sym-1999492"></a>

## base::LapTimer::NextLap

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 52 · prototype

```
void base::LapTimer::NextLap()
```

Комментарий исходника

```
Advance the lap counter and update the accumulated time.
The accumulated time is only updated every check_interval laps.
If accumulating then the start point will also be updated.
```

<a id="sym-1999493"></a>

## base::LapTimer::HasTimeLimitExpired

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 55 · prototype

```
bool base::LapTimer::HasTimeLimitExpired() const
```

Комментарий исходника

```
Returns true if the stored time has exceeded the time limit specified.
May cause a call to Store().
```

<a id="sym-1999494"></a>

## base::LapTimer::TimePerLap

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 57 · prototype

```
TimeDelta base::LapTimer::TimePerLap() const
```

Комментарий исходника

```
The average time taken per lap.
```

<a id="sym-1999495"></a>

## base::LapTimer::LapsPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 59 · prototype

```
float base::LapTimer::LapsPerSecond() const
```

Комментарий исходника

```
The number of laps per second.
```

<a id="sym-1999496"></a>

## base::LapTimer::NumLaps

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 61 · prototype

```
int base::LapTimer::NumLaps() const
```

Комментарий исходника

```
The number of laps recorded.
```

<a id="sym-1999497"></a>

## base::LapTimer::HasTimedAllLaps

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 66 · prototype

```
bool base::LapTimer::HasTimedAllLaps() const
```

Комментарий исходника

```
Returns true if all lap times have been timed. Only true every n'th
lap, where n = check_interval.
```

<a id="sym-1999498"></a>

## base::LapTimer::GetAccumulatedTime

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 68 · prototype

```
TimeDelta base::LapTimer::GetAccumulatedTime() const
```

Комментарий исходника

```
Returns the current accumulated time.
```

<a id="sym-1999499"></a>

## base::LapTimer::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/timer/lap_timer.h, строка 85 · prototype

```
base::LapTimer::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1999500"></a>

## base::MockOneShotTimer::MockOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 21 · prototype

```
base::MockOneShotTimer::MockOneShotTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999501"></a>

## base::MockOneShotTimer::Fire

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 25 · prototype

```
void base::MockOneShotTimer::Fire()
```

Комментарий исходника

```
Testing method.
```

<a id="sym-1999502"></a>

## base::MockOneShotTimer::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 30 · prototype

```
void base::MockOneShotTimer::SetTaskRunner(scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Timer implementation.
MockOneShotTimer doesn't support SetTaskRunner. Do not use this.
```

<a id="sym-1999503"></a>

## base::MockRepeatingTimer::MockRepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 40 · prototype

```
base::MockRepeatingTimer::MockRepeatingTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999504"></a>

## base::MockRepeatingTimer::Fire

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 44 · prototype

```
void base::MockRepeatingTimer::Fire()
```

Комментарий исходника

```
Testing method.
```

<a id="sym-1999505"></a>

## base::MockRepeatingTimer::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 49 · prototype

```
void base::MockRepeatingTimer::SetTaskRunner(scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Timer implementation.
MockRepeatingTimer doesn't support SetTaskRunner. Do not use this.
```

<a id="sym-1999506"></a>

## base::MockRetainingOneShotTimer::MockRetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 59 · prototype

```
base::MockRetainingOneShotTimer::MockRetainingOneShotTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999507"></a>

## base::MockRetainingOneShotTimer::Fire

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 63 · prototype

```
void base::MockRetainingOneShotTimer::Fire()
```

Комментарий исходника

```
Testing method.
```

<a id="sym-1999508"></a>

## base::MockRetainingOneShotTimer::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/timer/mock_timer.h, строка 68 · prototype

```
void base::MockRetainingOneShotTimer::SetTaskRunner(scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Timer implementation.
MockRetainingOneShotTimer doesn't support SetTaskRunner. Do not use this.
```

<a id="sym-1999509"></a>

## base::internal::TimerBase::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 95 · prototype

```
void base::internal::TimerBase::InitializeFeatures()
```

Комментарий исходника

```
Initializes the state of all the timer features. Must be invoked after
FeatureList initialization and while Chrome is still single-threaded.
```

<a id="sym-1999510"></a>

## base::internal::TimerBase::TimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 97 · prototype

```
base::internal::TimerBase::TimerBase(const TimerBase &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999511"></a>

## base::internal::TimerBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 98 · prototype

```
TimerBase & base::internal::TimerBase::operator =(const TimerBase &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999512"></a>

## base::internal::TimerBase::~TimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 100 · prototype

```
base::internal::TimerBase::~TimerBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999513"></a>

## base::internal::TimerBase::IsRunning

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 103 · prototype

```
bool base::internal::TimerBase::IsRunning() const
```

Комментарий исходника

```
Returns true if the timer is running (i.e., not stopped).
```

<a id="sym-1999514"></a>

## base::internal::TimerBase::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 113 · prototype

```
void base::internal::TimerBase::SetTaskRunner(scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Sets the task runner on which the delayed task should be scheduled when
this Timer is running. This method can only be called while this Timer
isn't running. If this is used to mock time in tests, the modern and
preferred approach is to use TaskEnvironment::TimeSource::MOCK_TIME. To
avoid racy usage of Timer, |task_runner| must run tasks on the same
sequence which this Timer is bound to (started from). TODO(gab): Migrate
callers using this as a test seam to
TaskEnvironment::TimeSource::MOCK_TIME.
```

<a id="sym-1999515"></a>

## base::internal::TimerBase::Stop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 117 · prototype

```
void base::internal::TimerBase::Stop()
```

Комментарий исходника

```
Call this method to stop the timer and cancel all previously scheduled
tasks. It is a no-op if the timer is not running.
```

<a id="sym-1999516"></a>

## base::internal::TimerBase::TimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 121 · prototype

```
base::internal::TimerBase::TimerBase(const Location & posted_from=Location ())
```

Комментарий исходника

```
Constructs a timer. Start must be called later to set task info.
```

<a id="sym-1999517"></a>

## base::internal::TimerBase::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 123 · prototype

```
void base::internal::TimerBase::OnStop()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999518"></a>

## base::internal::TimerBase::AbandonScheduledTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 127 · prototype

```
void base::internal::TimerBase::AbandonScheduledTask()
```

Комментарий исходника

```
Disables the scheduled task and abandons it so that it no longer refers
back to this object.
```

<a id="sym-1999519"></a>

## base::internal::TimerBase::GetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 132 · prototype

```
scoped_refptr<SequencedTaskRunner> base::internal::TimerBase::GetTaskRunner()
```

Комментарий исходника

```
Returns the task runner on which the task should be scheduled. If the
corresponding |task_runner_| field is null, the task runner for the current
sequence is returned.
```

<a id="sym-1999520"></a>

## base::internal::TimerBase::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 141 · prototype

```
base::internal::TimerBase::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

Комментарий исходника

```
Timer isn't thread-safe and while it is running, it must only be used on
the same sequence until fully Stop()'ed. Once stopped, it may be destroyed
or restarted on another sequence.
```

<a id="sym-1999521"></a>

## base::internal::TimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 144 · prototype

```
Location posted_from_ base::internal::TimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
Location in user code.
```

<a id="sym-1999522"></a>

## base::internal::TimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 148 · prototype

```
bool is_running_ base::internal::TimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
If true, |user_task_| is scheduled to run sometime in the future.
TODO(1262205): Remove once kAlwaysAbandonScheduledTask is gone.
```

<a id="sym-1999523"></a>

## base::internal::TimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 151 · prototype

```
DelayedTaskHandle delayed_task_handle_ base::internal::TimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
The handle to the posted delayed task.
```

<a id="sym-1999524"></a>

## base::internal::DelayTimerBase::DelayTimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 163 · prototype

```
base::internal::DelayTimerBase::DelayTimerBase(const DelayTimerBase &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999525"></a>

## base::internal::DelayTimerBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 164 · prototype

```
DelayTimerBase & base::internal::DelayTimerBase::operator =(const DelayTimerBase &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999526"></a>

## base::internal::DelayTimerBase::GetCurrentDelay

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 169 · prototype

```
TimeDelta base::internal::DelayTimerBase::GetCurrentDelay() const
```

Комментарий исходника

```
Returns the current delay for this timer.
```

<a id="sym-1999527"></a>

## base::internal::DelayTimerBase::Reset

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 173 · prototype

```
void base::internal::DelayTimerBase::Reset()
```

Комментарий исходника

```
Call this method to reset the timer delay. The user task must be set. If
the timer is not running, this will start it by posting a task.
```

<a id="sym-1999528"></a>

## base::internal::DelayTimerBase::Stop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 175 · prototype

```
void base::internal::DelayTimerBase::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999529"></a>

## base::internal::DelayTimerBase::AbandonAndStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 181 · prototype

```
void base::internal::DelayTimerBase::AbandonAndStop()
```

Комментарий исходника

```
Abandons the scheduled task (if any) and stops the timer (if running). Use
this instead of Stop() only if the timer will need to be used or destroyed
on another sequence.
TODO(1262205): Remove once kAlwaysAbandonScheduledTask is gone.
```

<a id="sym-1999530"></a>

## base::internal::DelayTimerBase::desired_run_time

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 183 · function

```
TimeTicks base::internal::DelayTimerBase::desired_run_time() const
```

AST · строки 183–186

```
184 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
185 Возвращает desired_run_time_
```

<a id="sym-1999531"></a>

## base::internal::DelayTimerBase::DelayTimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 192 · prototype

```
base::internal::DelayTimerBase::DelayTimerBase(const TickClock * tick_clock=nullptr)
```

Комментарий исходника

```
Constructs a timer. Start must be called later to set task info.
If |tick_clock| is provided, it is used instead of TimeTicks::Now() to get
TimeTicks when scheduling tasks.
```

<a id="sym-1999532"></a>

## base::internal::DelayTimerBase::DelayTimerBase

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 197 · prototype

```
base::internal::DelayTimerBase::DelayTimerBase(const Location & posted_from,TimeDelta delay,const TickClock * tick_clock=nullptr)
```

Комментарий исходника

```
Construct a timer with task info.
If |tick_clock| is provided, it is used instead of TimeTicks::Now() to get
TimeTicks when scheduling tasks.
```

<a id="sym-1999533"></a>

## base::internal::DelayTimerBase::RunUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 201 · prototype

```
void base::internal::DelayTimerBase::RunUserTask()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999534"></a>

## base::internal::DelayTimerBase::ScheduleNewTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 206 · prototype

```
void base::internal::DelayTimerBase::ScheduleNewTask(TimeDelta delay)
```

Комментарий исходника

```
Schedules |OnScheduledTaskInvoked()| to run on the current sequence with
the given |delay|. |scheduled_run_time_| and |desired_run_time_| are reset
to Now() + delay.
```

<a id="sym-1999535"></a>

## base::internal::DelayTimerBase::StartInternal

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 208 · prototype

```
void base::internal::DelayTimerBase::StartInternal(const Location & posted_from,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999536"></a>

## base::internal::DelayTimerBase::EnsureNonNullUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 213 · prototype

```
void base::internal::DelayTimerBase::EnsureNonNullUserTask()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999537"></a>

## base::internal::DelayTimerBase::Now

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 216 · prototype

```
TimeTicks base::internal::DelayTimerBase::Now() const
```

Комментарий исходника

```
Returns the current tick count.
```

<a id="sym-1999538"></a>

## base::internal::DelayTimerBase::OnScheduledTaskInvoked

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 220 · prototype

```
void base::internal::DelayTimerBase::OnScheduledTaskInvoked()
```

Комментарий исходника

```
Called when the scheduled task is invoked. Will run the  |user_task| if the
timer is still running and |desired_run_time_| was reached.
```

<a id="sym-1999539"></a>

## base::internal::DelayTimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 223 · prototype

```
TimeDelta delay_ base::internal::DelayTimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
Delay requested by user.
```

<a id="sym-1999540"></a>

## base::internal::DelayTimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 227 · prototype

```
TimeTicks scheduled_run_time_ base::internal::DelayTimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
The time at which the scheduled task is expected to fire. This time can be
null if the task must be run immediately.
```

<a id="sym-1999541"></a>

## base::internal::DelayTimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 236 · prototype

```
TimeTicks desired_run_time_ base::internal::DelayTimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
The desired run time of |user_task_|. The user may update this at any time,
even if their previous request has not run yet. If |desired_run_time_| is
greater than |scheduled_run_time_|, a continuation task will be posted to
wait for the remaining time. This allows us to reuse the pending task so as
not to flood the delayed queues with orphaned tasks when the user code
excessively Stops and Starts the timer. This time can be a "zero" TimeTicks
if the task must be run immediately.
```

<a id="sym-1999542"></a>

## base::internal::DelayTimerBase::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 240 · prototype

```
const raw_ptr<const TickClock> tick_clock_ base::internal::DelayTimerBase::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1999543"></a>

## base::OneShotTimer::OneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 249 · prototype

```
base::OneShotTimer::OneShotTimer()
```

Вхождение вызова · строки 249–249

```
249 В теле другой функции вызывается OneShotTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999544"></a>

## base::OneShotTimer::OneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 250 · prototype

```
base::OneShotTimer::OneShotTimer(const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999545"></a>

## base::OneShotTimer::OneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 252 · prototype

```
base::OneShotTimer::OneShotTimer(const OneShotTimer &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999546"></a>

## base::OneShotTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 253 · prototype

```
OneShotTimer & base::OneShotTimer::operator =(const OneShotTimer &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999547"></a>

## base::OneShotTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 259 · prototype

```
void base::OneShotTimer::Start(const Location & posted_from,TimeDelta delay,OnceClosure user_task)
```

Комментарий исходника

```
Start the timer to run at the given |delay| from now. If the timer is
already running, it will be replaced to call the given |user_task|.
```

<a id="sym-1999548"></a>

## base::OneShotTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 267 · function

```
void base::OneShotTimer::Start(const Location & posted_from,TimeDelta delay,Receiver * receiver,void (Receiver::* method)())
```

AST · строки 267–272

```
271 Вызывает Start(posted_from, delay, BindOnce(method, Unretained(receiver)))
```

<a id="sym-1999549"></a>

## base::OneShotTimer::FireNow

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 276 · prototype

```
void base::OneShotTimer::FireNow()
```

Комментарий исходника

```
Run the scheduled task immediately, and stop the timer. The timer needs to
be running.
```

<a id="sym-1999550"></a>

## base::OneShotTimer::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 279 · prototype

```
void base::OneShotTimer::OnStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999551"></a>

## base::OneShotTimer::RunUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 280 · prototype

```
void base::OneShotTimer::RunUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999552"></a>

## base::OneShotTimer::EnsureNonNullUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 281 · prototype

```
void base::OneShotTimer::EnsureNonNullUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999553"></a>

## base::RepeatingTimer::RepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 290 · prototype

```
base::RepeatingTimer::RepeatingTimer()
```

Вхождение вызова · строки 290–290

```
290 В теле другой функции вызывается RepeatingTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999554"></a>

## base::RepeatingTimer::RepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 291 · prototype

```
base::RepeatingTimer::RepeatingTimer(const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999555"></a>

## base::RepeatingTimer::RepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 293 · prototype

```
base::RepeatingTimer::RepeatingTimer(const RepeatingTimer &)
```

Явное объявление · строки 293–293

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999556"></a>

## base::RepeatingTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 294 · prototype

```
RepeatingTimer & base::RepeatingTimer::operator =(const RepeatingTimer &)
```

Явное объявление · строки 294–294

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999557"></a>

## base::RepeatingTimer::RepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 298 · prototype

```
base::RepeatingTimer::RepeatingTimer(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999558"></a>

## base::RepeatingTimer::RepeatingTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 301 · prototype

```
base::RepeatingTimer::RepeatingTimer(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task,const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999559"></a>

## base::RepeatingTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 308 · prototype

```
void base::RepeatingTimer::Start(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task)
```

Комментарий исходника

```
Start the timer to run at the given |delay| from now. If the timer is
already running, it will be replaced to call the given |user_task|.
```

<a id="sym-1999560"></a>

## base::RepeatingTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 316 · function

```
void base::RepeatingTimer::Start(const Location & posted_from,TimeDelta delay,Receiver * receiver,void (Receiver::* method)())
```

AST · строки 316–321

```
320 Вызывает Start(posted_from, delay, BindRepeating(method, Unretained(receiver)))
```

<a id="sym-1999561"></a>

## base::RepeatingTimer::user_task

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 323 · function

```
const RepeatingClosure & base::RepeatingTimer::user_task() const
```

Границы Ctags · строки 323–323

```
323 Возвращает user_task_
```

<a id="sym-1999562"></a>

## base::RepeatingTimer::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 327 · prototype

```
void base::RepeatingTimer::OnStop()
```

Комментарий исходника

```
Mark this final, so that the destructor can call this safely.
```

<a id="sym-1999563"></a>

## base::RepeatingTimer::RunUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 328 · prototype

```
void base::RepeatingTimer::RunUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999564"></a>

## base::RepeatingTimer::EnsureNonNullUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 329 · prototype

```
void base::RepeatingTimer::EnsureNonNullUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999565"></a>

## base::RetainingOneShotTimer::RetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 339 · prototype

```
base::RetainingOneShotTimer::RetainingOneShotTimer()
```

Вхождение вызова · строки 339–339

```
339 В теле другой функции вызывается RetainingOneShotTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999566"></a>

## base::RetainingOneShotTimer::RetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 340 · prototype

```
base::RetainingOneShotTimer::RetainingOneShotTimer(const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999567"></a>

## base::RetainingOneShotTimer::RetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 342 · prototype

```
base::RetainingOneShotTimer::RetainingOneShotTimer(const RetainingOneShotTimer &)
```

Явное объявление · строки 342–342

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999568"></a>

## base::RetainingOneShotTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 343 · prototype

```
RetainingOneShotTimer & base::RetainingOneShotTimer::operator =(const RetainingOneShotTimer &)
```

Явное объявление · строки 343–343

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999569"></a>

## base::RetainingOneShotTimer::RetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 347 · prototype

```
base::RetainingOneShotTimer::RetainingOneShotTimer(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999570"></a>

## base::RetainingOneShotTimer::RetainingOneShotTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 350 · prototype

```
base::RetainingOneShotTimer::RetainingOneShotTimer(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task,const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999571"></a>

## base::RetainingOneShotTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 357 · prototype

```
void base::RetainingOneShotTimer::Start(const Location & posted_from,TimeDelta delay,RepeatingClosure user_task)
```

Комментарий исходника

```
Start the timer to run at the given |delay| from now. If the timer is
already running, it will be replaced to call the given |user_task|.
```

<a id="sym-1999572"></a>

## base::RetainingOneShotTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 365 · function

```
void base::RetainingOneShotTimer::Start(const Location & posted_from,TimeDelta delay,Receiver * receiver,void (Receiver::* method)())
```

AST · строки 365–370

```
369 Вызывает Start(posted_from, delay, BindRepeating(method, Unretained(receiver)))
```

<a id="sym-1999573"></a>

## base::RetainingOneShotTimer::user_task

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 372 · function

```
const RepeatingClosure & base::RetainingOneShotTimer::user_task() const
```

Границы Ctags · строки 372–372

```
372 Возвращает user_task_
```

<a id="sym-1999574"></a>

## base::RetainingOneShotTimer::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 376 · prototype

```
void base::RetainingOneShotTimer::OnStop()
```

Комментарий исходника

```
Mark this final, so that the destructor can call this safely.
```

<a id="sym-1999575"></a>

## base::RetainingOneShotTimer::RunUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 377 · prototype

```
void base::RetainingOneShotTimer::RunUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999576"></a>

## base::RetainingOneShotTimer::EnsureNonNullUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 378 · prototype

```
void base::RetainingOneShotTimer::EnsureNonNullUserTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999577"></a>

## base::DelayTimer::DelayTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 397 · function

```
base::DelayTimer::DelayTimer(const Location & posted_from,TimeDelta delay,Receiver * receiver,void (Receiver::* method)())
```

AST · строки 397–401

```
401 Инициализирует — : DelayTimer(posted_from, delay, receiver, method, nullptr)
401 Пустое тело функции.
```

<a id="sym-1999578"></a>

## base::DelayTimer::DelayTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 404 · function

```
base::DelayTimer::DelayTimer(const Location & posted_from,TimeDelta delay,Receiver * receiver,void (Receiver::* method)(),const TickClock * tick_clock)
```

AST · строки 404–412

```
409 Инициализирует — : timer_(posted_from, delay, BindRepeating(method, Unretained(receiver)), tick_clock)
412 Пустое тело функции.
```

<a id="sym-1999579"></a>

## base::DelayTimer::DelayTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 414 · prototype

```
base::DelayTimer::DelayTimer(const DelayTimer &)
```

Явное объявление · строки 414–414

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999580"></a>

## base::DelayTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 415 · prototype

```
DelayTimer & base::DelayTimer::operator =(const DelayTimer &)
```

Явное объявление · строки 415–415

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999581"></a>

## base::DelayTimer::Reset

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 417 · function

```
void base::DelayTimer::Reset()
```

Передаёт управление timer_.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–417

```
417 Вызывает timer_.Reset()
```

<a id="sym-1999582"></a>

## base::DeadlineTimer::DeadlineTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 428 · prototype

```
base::DeadlineTimer::DeadlineTimer()
```

Вхождение вызова · строки 428–428

```
428 В теле другой функции вызывается DeadlineTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999583"></a>

## base::DeadlineTimer::DeadlineTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 431 · prototype

```
base::DeadlineTimer::DeadlineTimer(const DeadlineTimer &)
```

Явное объявление · строки 431–431

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999584"></a>

## base::DeadlineTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 432 · prototype

```
DeadlineTimer & base::DeadlineTimer::operator =(const DeadlineTimer &)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999585"></a>

## base::DeadlineTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 438 · prototype

```
void base::DeadlineTimer::Start(const Location & posted_from,TimeTicks deadline,OnceClosure user_task,ExactDeadline exact=ExactDeadline (false))
```

Комментарий исходника

```
Start the timer to run |user_task| near the specified |deadline|;
preferably as close as possible to the specified time if |exact|, or
preferably a little bit before than after otherwise. If the timer is
already running, it will be replaced to call the given |user_task|.
```

<a id="sym-1999586"></a>

## base::DeadlineTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 447 · function

```
void base::DeadlineTimer::Start(const Location & posted_from,TimeTicks deadline,Receiver * receiver,void (Receiver::* method)(),ExactDeadline exact=ExactDeadline (false))
```

AST · строки 447–453

```
452 Вызывает Start(posted_from, deadline, BindOnce(method, Unretained(receiver)), exact)
```

<a id="sym-1999587"></a>

## base::DeadlineTimer::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 456 · prototype

```
void base::DeadlineTimer::OnStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999588"></a>

## base::DeadlineTimer::ScheduleNewTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 460 · prototype

```
void base::DeadlineTimer::ScheduleNewTask(TimeTicks deadline,subtle::DelayPolicy delay_policy)
```

Комментарий исходника

```
Schedules |OnScheduledTaskInvoked()| to run on the current sequence at
the given |deadline|.
```

<a id="sym-1999589"></a>

## base::DeadlineTimer::OnScheduledTaskInvoked

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 464 · prototype

```
void base::DeadlineTimer::OnScheduledTaskInvoked()
```

Комментарий исходника

```
Called when the scheduled task is invoked to run the |user_task|.
```

<a id="sym-1999590"></a>

## base::MetronomeTimer::MetronomeTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 474 · prototype

```
base::MetronomeTimer::MetronomeTimer()
```

Вхождение вызова · строки 474–474

```
474 В теле другой функции вызывается MetronomeTimer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999591"></a>

## base::MetronomeTimer::MetronomeTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 477 · prototype

```
base::MetronomeTimer::MetronomeTimer(const MetronomeTimer &)
```

Явное объявление · строки 477–477

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999592"></a>

## base::MetronomeTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 478 · prototype

```
MetronomeTimer & base::MetronomeTimer::operator =(const MetronomeTimer &)
```

Явное объявление · строки 478–478

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999593"></a>

## base::MetronomeTimer::MetronomeTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 480 · prototype

```
base::MetronomeTimer::MetronomeTimer(const Location & posted_from,TimeDelta interval,RepeatingClosure user_task,TimeTicks phase=TimeTicks ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1999594"></a>

## base::MetronomeTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 490 · prototype

```
void base::MetronomeTimer::Start(const Location & posted_from,TimeDelta interval,RepeatingClosure user_task,TimeTicks phase=TimeTicks ())
```

Комментарий исходника

```
Start the timer to repeatedly run |user_task| at the specified |interval|;
If not specified, the phase is up to the scheduler, otherwise each
invocation starts as close as possible to `phase + n * delay` for some
integer n. If the timer is already running, it will be replaced to call the
given |user_task|.
```

<a id="sym-1999595"></a>

## base::MetronomeTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 498 · function

```
void base::MetronomeTimer::Start(const Location & posted_from,TimeDelta interval,Receiver * receiver,void (Receiver::* method)(),TimeTicks phase=TimeTicks ())
```

AST · строки 498–504

```
503 Вызывает Start(posted_from, interval, BindOnce(method, Unretained(receiver)), phase)
```

<a id="sym-1999596"></a>

## base::MetronomeTimer::Reset

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 508 · prototype

```
void base::MetronomeTimer::Reset()
```

Комментарий исходника

```
Call this method to reset the timer delay. The user task must be set. If
the timer is not running, this will start it by posting a task.
```

<a id="sym-1999597"></a>

## base::MetronomeTimer::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 511 · prototype

```
void base::MetronomeTimer::OnStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999598"></a>

## base::MetronomeTimer::ScheduleNewTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 515 · prototype

```
void base::MetronomeTimer::ScheduleNewTask()
```

Комментарий исходника

```
Schedules |OnScheduledTaskInvoked()| to run on the current sequence at
the next tick.
```

<a id="sym-1999599"></a>

## base::MetronomeTimer::OnScheduledTaskInvoked

Source/ThirdParty/WebRTC/5414/Include/base/timer/timer.h, строка 519 · prototype

```
void base::MetronomeTimer::OnScheduledTaskInvoked()
```

Комментарий исходника

```
Called when the scheduled task is invoked to run the |user_task|.
```

<a id="sym-1999600"></a>

## base::WallClockTimer::WallClockTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 45 · prototype

```
base::WallClockTimer::WallClockTimer()
```

Комментарий исходника

```
Constructs a timer. Start() must be called later to start the timer.
If |clock| is provided, it's used instead of
DefaultClock::GetInstance() to calulate timer's delay. If |tick_clock|
is provided, it's used instead of TimeTicks::Now() to get TimeTicks when
scheduling tasks.
```

<a id="sym-1999601"></a>

## base::WallClockTimer::WallClockTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 46 · prototype

```
base::WallClockTimer::WallClockTimer(const Clock * clock,const TickClock * tick_clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999602"></a>

## base::WallClockTimer::WallClockTimer

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 47 · prototype

```
base::WallClockTimer::WallClockTimer(const WallClockTimer &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999603"></a>

## base::WallClockTimer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 48 · prototype

```
WallClockTimer & base::WallClockTimer::operator =(const WallClockTimer &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999604"></a>

## base::WallClockTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 54 · prototype

```
void base::WallClockTimer::Start(const Location & posted_from,Time desired_run_time,OnceClosure user_task)
```

Комментарий исходника

```
Starts the timer to run at the given |desired_run_time|. If the timer is
already running, it will be replaced to call the given |user_task|.
```

<a id="sym-1999605"></a>

## base::WallClockTimer::Start

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 62 · function

```
void base::WallClockTimer::Start(const Location & posted_from,Time desired_run_time,Receiver * receiver,void (Receiver::* method)())
```

AST · строки 62–68

```
66 Вызывает Start(posted_from, desired_run_time, BindOnce(method, Unretained(receiver)))
```

<a id="sym-1999606"></a>

## base::WallClockTimer::Stop

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 71 · prototype

```
void base::WallClockTimer::Stop()
```

Комментарий исходника

```
Stops the timer. It is a no-op if the timer is not running.
```

<a id="sym-1999607"></a>

## base::WallClockTimer::IsRunning

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 74 · prototype

```
bool base::WallClockTimer::IsRunning() const
```

Комментарий исходника

```
Returns true if the timer is running.
```

<a id="sym-1999608"></a>

## base::WallClockTimer::OnResume

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 77 · prototype

```
void base::WallClockTimer::OnResume()
```

Комментарий исходника

```
PowerSuspendObserver:
```

<a id="sym-1999609"></a>

## base::WallClockTimer::desired_run_time

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 79 · function

```
Time base::WallClockTimer::desired_run_time() const
```

AST · строки 79–79

```
79 Возвращает desired_run_time_
```

<a id="sym-1999610"></a>

## base::WallClockTimer::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 82 · prototype

```
void base::WallClockTimer::AddObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999611"></a>

## base::WallClockTimer::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 84 · prototype

```
void base::WallClockTimer::RemoveObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999612"></a>

## base::WallClockTimer::RunUserTask

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 87 · prototype

```
void base::WallClockTimer::RunUserTask()
```

Комментарий исходника

```
Actually run scheduled task
```

<a id="sym-1999613"></a>

## base::WallClockTimer::Now

Source/ThirdParty/WebRTC/5414/Include/base/timer/wall_clock_timer.h, строка 90 · prototype

```
Time base::WallClockTimer::Now() const
```

Комментарий исходника

```
Returns the current time count.
```

<a id="sym-1999614"></a>

## base::Token::Token

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 29 · prototype

```
base::Token::Token()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999615"></a>

## base::Token::Token

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 32 · function

```
base::Token::Token(uint64_t high,uint64_t low)
```

AST · строки 32–32

```
32 Инициализирует — : words_{high, low}
32 Пустое тело функции.
```

<a id="sym-1999616"></a>

## base::Token::Token

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 34 · prototype

```
base::Token::Token(const Token &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999617"></a>

## base::Token::operator =

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 35 · prototype

```
Token & base::Token::operator =(const Token &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1999618"></a>

## base::Token::Token

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 36 · prototype

```
base::Token::Token(Token &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999619"></a>

## base::Token::operator =

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 37 · prototype

```
Token & base::Token::operator =(Token &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1999620"></a>

## base::Token::CreateRandom

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 41 · prototype

```
Token base::Token::CreateRandom()
```

Комментарий исходника

```
Constructs a new Token with random |high| and |low| values taken from a
cryptographically strong random source.
```

<a id="sym-1999621"></a>

## base::Token::high

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 44 · function

```
uint64_t base::Token::high() const
```

Возвращает результат индексирования words_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа words_.

AST · строки 44–44

```
44 Возвращает words_[0]
```

<a id="sym-1999622"></a>

## base::Token::low

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 45 · function

```
uint64_t base::Token::low() const
```

Возвращает результат индексирования words_ значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа words_.

AST · строки 45–45

```
45 Возвращает words_[1]
```

<a id="sym-1999623"></a>

## base::Token::is_zero

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 47 · function

```
bool base::Token::is_zero() const
```

AST · строки 47–47

```
47 Возвращает words_[0] == 0 && words_[1] == 0
```

<a id="sym-1999624"></a>

## base::Token::AsBytes

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 49 · function

```
span<const uint8_t,16> base::Token::AsBytes() const
```

AST · строки 49–51

```
50 Возвращает as_bytes(make_span(words_))
```

<a id="sym-1999625"></a>

## base::Token::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 53 · function

```
bool base::Token::operator ==(const Token & other) const
```

AST · строки 53–55

```
54 Возвращает words_[0] == other.words_[0] && words_[1] == other.words_[1]
```

<a id="sym-1999626"></a>

## base::Token::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 57 · function

```
bool base::Token::operator !=(const Token & other) const
```

AST · строки 57–59

```
58 Возвращает !(*this == other)
```

<a id="sym-1999627"></a>

## base::Token::operator <

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 61 · function

```
bool base::Token::operator <(const Token & other) const
```

AST · строки 61–64

```
62 Возвращает std::tie(words_[0], words_[1]) < std::tie(other.words_[0], other.words_[1])
```

<a id="sym-1999628"></a>

## base::Token::ToString

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 67 · prototype

```
std::string base::Token::ToString() const
```

Комментарий исходника

```
Generates a string representation of this Token useful for e.g. logging.
```

<a id="sym-1999629"></a>

## base::Token::FromString

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 71 · prototype

```
absl::optional<Token> base::Token::FromString(StringPiece string_representation)
```

Комментарий исходника

```
FromString is the opposite of ToString. It returns absl::nullopt if the
|string_representation| is invalid.
```

<a id="sym-1999630"></a>

## base::TokenHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 83 · function

```
size_t base::TokenHash::operator ()(const base::Token & token) const
```

AST · строки 83–85

```
84 Возвращает base::HashInts64(token.high(), token.low())
```

<a id="sym-1999631"></a>

## base::WriteTokenToPickle

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 92 · prototype

```
BASE_EXPORT void base::WriteTokenToPickle(Pickle * pickle,const Token & token)
```

Комментарий исходника

```
For serializing and deserializing Token values.
```

<a id="sym-1999632"></a>

## base::ReadTokenFromPickle

Source/ThirdParty/WebRTC/5414/Include/base/token.h, строка 93 · prototype

```
BASE_EXPORT absl::optional<Token> base::ReadTokenFromPickle(PickleIterator * pickle_iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999633"></a>

## base::trace_event::AddressSpaceDumpProvider::AddressSpaceDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/address_space_dump_provider.h, строка 18 · prototype

```
base::trace_event::AddressSpaceDumpProvider::AddressSpaceDumpProvider(const AddressSpaceDumpProvider &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999634"></a>

## base::trace_event::AddressSpaceDumpProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/address_space_dump_provider.h, строка 19 · prototype

```
AddressSpaceDumpProvider & base::trace_event::AddressSpaceDumpProvider::operator =(const AddressSpaceDumpProvider &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999635"></a>

## base::trace_event::AddressSpaceDumpProvider::AddressSpaceDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/address_space_dump_provider.h, строка 21 · prototype

```
base::trace_event::AddressSpaceDumpProvider::AddressSpaceDumpProvider()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается AddressSpaceDumpProvider(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999636"></a>

## base::trace_event::AddressSpaceDumpProvider::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/address_space_dump_provider.h, строка 24 · prototype

```
AddressSpaceDumpProvider * base::trace_event::AddressSpaceDumpProvider::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999637"></a>

## base::trace_event::AddressSpaceDumpProvider::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/address_space_dump_provider.h, строка 27 · prototype

```
bool base::trace_event::AddressSpaceDumpProvider::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Комментарий исходника

```
MemoryDumpProvider implementation.
```

<a id="sym-1999638"></a>

## base::trace_event::ApplicationStateToTraceEnum

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/application_state_proto_android.h, строка 27 · prototype

```
BASE_EXPORT perfetto::protos::pbzero::ChromeApplicationStateInfo::ChromeApplicationState base::trace_event::ApplicationStateToTraceEnum(base::android::ApplicationState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999639"></a>

## base::trace_event::AutoOpenCloseEvent::AutoOpenCloseEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 36 · function

```
base::trace_event::AutoOpenCloseEvent::AutoOpenCloseEvent(Type type,const char * event_name)
```

AST · строки 36–40

```
37 Инициализирует — : event_name_(event_name)
38 Вызывает base::trace_event::TraceLog::GetInstance()->AddAsyncEnabledStateObserver( weak_factory_.GetWeakPtr())
```

<a id="sym-1999640"></a>

## base::trace_event::AutoOpenCloseEvent::AutoOpenCloseEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 41 · prototype

```
base::trace_event::AutoOpenCloseEvent::AutoOpenCloseEvent(const AutoOpenCloseEvent &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999641"></a>

## base::trace_event::AutoOpenCloseEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 42 · prototype

```
AutoOpenCloseEvent & base::trace_event::AutoOpenCloseEvent::operator =(const AutoOpenCloseEvent &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999642"></a>

## base::trace_event::AutoOpenCloseEvent::~AutoOpenCloseEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 43 · function

```
base::trace_event::AutoOpenCloseEvent::~AutoOpenCloseEvent()
```

AST · строки 43–47

```
44 Вызывает DCHECK(thread_checker_.CalledOnValidThread())
45 Вызывает base::trace_event::TraceLog::GetInstance()->RemoveAsyncEnabledStateObserver( this)
```

<a id="sym-1999643"></a>

## base::trace_event::AutoOpenCloseEvent::Begin

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 49 · function

```
void base::trace_event::AutoOpenCloseEvent::Begin()
```

AST · строки 49–54

```
50 Вызывает DCHECK(thread_checker_.CalledOnValidThread())
51 Записывает в start_time_ значение TRACE_TIME_TICKS_NOW()
52 Вызывает TRACE_EVENT_ASYNC_BEGIN_WITH_TIMESTAMP0( category, event_name_, static_cast<void*>(this), start_time_)
```

<a id="sym-1999644"></a>

## base::trace_event::AutoOpenCloseEvent::End

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 55 · function

```
void base::trace_event::AutoOpenCloseEvent::End()
```

AST · строки 55–59

```
56 Вызывает DCHECK(thread_checker_.CalledOnValidThread())
57 Вызывает TRACE_EVENT_ASYNC_END0(category, event_name_, static_cast<void*>(this))
58 Записывает в start_time_ значение base::TimeTicks()
```

<a id="sym-1999645"></a>

## base::trace_event::AutoOpenCloseEvent::OnTraceLogEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 62 · function

```
void base::trace_event::AutoOpenCloseEvent::OnTraceLogEnabled()
```

AST · строки 62–68

```
63 Вызывает DCHECK(thread_checker_.CalledOnValidThread())
64 Если (!start_time_.is_null())
65   Вызывает TRACE_EVENT_ASYNC_BEGIN_WITH_TIMESTAMP0( category, event_name_, static_cast<void*>(this), start_time_)
```

<a id="sym-1999646"></a>

## base::trace_event::AutoOpenCloseEvent::OnTraceLogDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/auto_open_close_event.h, строка 69 · function

```
void base::trace_event::AutoOpenCloseEvent::OnTraceLogDisabled()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1999647"></a>

## perfetto::WriteIntoTracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/base_tracing_forward.h, строка 22 · prototype

```
void perfetto::WriteIntoTracedValue(TracedValue context,T && value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000471)

<a id="sym-1999648"></a>

## PERFETTO_DEFINE_CATEGORIES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 389 · prototype

```
PERFETTO_DEFINE_CATEGORIES(INTERNAL_TRACE_LIST_BUILTIN_CATEGORIES (INTERNAL_CATEGORY)INTERNAL_TRACE_LIST_BUILTIN_CATEGORY_GROUPS (INTERNAL_CATEGORY_GROUP))
```

Комментарий исходника

```
Define a Perfetto TrackEvent data source using the list of categories defined
above. See https://perfetto.dev/docs/instrumentation/track-events.
```

<a id="sym-1999649"></a>

## base::trace_event::StrEqConstexpr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 402 · function

```
bool base::trace_event::StrEqConstexpr(const char * a,const char * b)
```

AST · строки 402–408

```
403 Цикл — for (; *a != '\0' && *b != '\0'; ++a, ++b)
404   Если (*a != *b)
405     Возвращает false
407 Возвращает *a == *b
```

<a id="sym-1999650"></a>

## base::trace_event::BuiltinCategories::BuiltinCategories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 426 · prototype

```
base::trace_event::BuiltinCategories::BuiltinCategories()
```

Явное объявление · строки 426–426

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999651"></a>

## base::trace_event::BuiltinCategories::BuiltinCategories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 427 · prototype

```
base::trace_event::BuiltinCategories::BuiltinCategories(const BuiltinCategories &)
```

Явное объявление · строки 427–427

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999652"></a>

## base::trace_event::BuiltinCategories::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 428 · prototype

```
BuiltinCategories & base::trace_event::BuiltinCategories::operator =(const BuiltinCategories &)
```

Явное объявление · строки 428–428

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999653"></a>

## base::trace_event::BuiltinCategories::At

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 431 · function

```
const char * base::trace_event::BuiltinCategories::At(size_t index)
```

Возвращает результат индексирования kBuiltinCategories значением index. Проверка допустимости индекса внутри оператора [] зависит от типа kBuiltinCategories.

AST · строки 431–433

```
432 Возвращает kBuiltinCategories[index]
```

<a id="sym-1999654"></a>

## base::trace_event::BuiltinCategories::Size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 436 · function

```
size_t base::trace_event::BuiltinCategories::Size()
```

Возвращает результат std::size с аргументами kBuiltinCategories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает std::size(kBuiltinCategories)
```

<a id="sym-1999655"></a>

## base::trace_event::BuiltinCategories::IsAllowedCategory

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 448 · function

```
bool base::trace_event::BuiltinCategories::IsAllowedCategory(const char * category)
```

AST · строки 448–456

```
449 Ветка препроцессора — #if BUILDFLAG(IS_WIN) && defined(COMPONENT_BUILD)
450   Возвращает true
451   Ветка препроцессора — #else
452     Возвращает IsBuiltinCategory(category) || IsCommaSeparatedCategoryGroup(category) || IsCategoryForTesting(category)
```

<a id="sym-1999656"></a>

## base::trace_event::BuiltinCategories::IsStringInArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 515 · function

```
bool base::trace_event::BuiltinCategories::IsStringInArray(const char * str,const char * const array[],size_t array_len)
```

AST · строки 515–523

```
518 Цикл — for (size_t i = 0; i < array_len; ++i)
519   Если (StrEqConstexpr(str, array[i]))
520     Возвращает true
522 Возвращает false
```

<a id="sym-1999657"></a>

## base::trace_event::BuiltinCategories::IsCommaSeparatedCategoryGroup

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 528 · function

```
bool base::trace_event::BuiltinCategories::IsCommaSeparatedCategoryGroup(const char * category_group)
```

AST · строки 528–535

```
530 Цикл — for (; *category_group != '\0'; ++category_group)
531   Если (*category_group == ',')
532     Возвращает true
534 Возвращает false
```

<a id="sym-1999658"></a>

## base::trace_event::BuiltinCategories::IsCategoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 538 · function

```
bool base::trace_event::BuiltinCategories::IsCategoryForTesting(const char * category)
```

AST · строки 538–541

```
539 Возвращает IsStringInArray(category, kCategoriesForTesting, std::size(kCategoriesForTesting))
```

<a id="sym-1999659"></a>

## base::trace_event::BuiltinCategories::IsBuiltinCategory

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/builtin_categories.h, строка 544 · function

```
bool base::trace_event::BuiltinCategories::IsBuiltinCategory(const char * category)
```

AST · строки 544–547

```
545 Возвращает IsStringInArray(category, kBuiltinCategories, std::size(kBuiltinCategories))
```

<a id="sym-1999660"></a>

## base::trace_event::CategoryRegistry::Range::Range

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 38 · function

```
base::trace_event::CategoryRegistry::Range::Range(TraceCategory * begin,TraceCategory * end)
```

AST · строки 38–40

```
38 Инициализирует — : begin_(begin), end_(end)
39 Вызывает DCHECK_LE(begin, end)
```

<a id="sym-1999661"></a>

## base::trace_event::CategoryRegistry::Range::begin

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 41 · function

```
TraceCategory * base::trace_event::CategoryRegistry::Range::begin() const
```

AST · строки 41–41

```
41 Возвращает begin_
```

<a id="sym-1999662"></a>

## base::trace_event::CategoryRegistry::Range::end

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 42 · function

```
TraceCategory * base::trace_event::CategoryRegistry::Range::end() const
```

AST · строки 42–42

```
42 Возвращает end_
```

<a id="sym-1999663"></a>

## base::trace_event::CategoryRegistry::GetCategoryByStatePtr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 60 · prototype

```
const TraceCategory * base::trace_event::CategoryRegistry::GetCategoryByStatePtr(const uint8_t * category_state)
```

Комментарий исходника

```
Returns a category entry from the Category.state_ptr() pointer.
TODO(primiano): trace macros should just keep a pointer to the entire
TraceCategory, not just the enabled state pointer. That would remove the
need for this function and make everything cleaner at no extra cost (as
long as the |state_| is the first field of the struct, which can be
guaranteed via static_assert, see TraceCategory ctor).
```

<a id="sym-1999664"></a>

## base::trace_event::CategoryRegistry::GetCategoryByName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 67 · prototype

```
TraceCategory * base::trace_event::CategoryRegistry::GetCategoryByName(const char * category_name)
```

Комментарий исходника

```
Returns a category from its name or nullptr if not found.
The output |category| argument is an undefinitely lived pointer to the
TraceCategory owned by the registry. TRACE_EVENTx macros will cache this
pointer and use it for checks in their fast-paths.
```

<a id="sym-1999665"></a>

## base::trace_event::CategoryRegistry::GetBuiltinCategoryByName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 72 · function

```
TraceCategory * base::trace_event::CategoryRegistry::GetBuiltinCategoryByName(const char * category_group)
```

AST · строки 72–85

```
74 Ветка препроцессора — #if BUILDFLAG(IS_WIN) && defined(COMPONENT_BUILD)
77   Возвращает nullptr
78   Ветка препроцессора — #else
79     Цикл — for (size_t i = 0; i < BuiltinCategories::Size(); ++i)
80       Если (StrEqConstexpr(category_group, BuiltinCategories::At(i)))
81         Возвращает &categories_[i]
83     Возвращает nullptr
```

<a id="sym-1999666"></a>

## base::trace_event::CategoryRegistry::IsMetaCategory

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 89 · prototype

```
bool base::trace_event::CategoryRegistry::IsMetaCategory(const TraceCategory * category)
```

Комментарий исходника

```
Returns whether |category| points at one of the meta categories that
shouldn't be displayed in the tracing UI.
```

<a id="sym-1999667"></a>

## base::trace_event::CategoryRegistry::BuiltinCategories::Size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 100 · prototype

```
static_assert (<=kMaxCategories,"kMaxCategories must be greater than kNumBuiltinCategories") base::trace_event::CategoryRegistry::BuiltinCategories::Size()
```

Комментарий исходника

```
Checks that there is enough space for all builtin categories.
```

<a id="sym-1999668"></a>

## base::trace_event::CategoryRegistry::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 104 · prototype

```
void base::trace_event::CategoryRegistry::Initialize()
```

Комментарий исходника

```
Only for debugging/testing purposes, is a no-op on release builds.
```

<a id="sym-1999669"></a>

## base::trace_event::CategoryRegistry::ResetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 107 · prototype

```
void base::trace_event::CategoryRegistry::ResetForTesting()
```

Комментарий исходника

```
Resets the state of all categories, to clear up the state between tests.
```

<a id="sym-1999670"></a>

## base::trace_event::CategoryRegistry::GetOrCreateCategoryLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 114 · prototype

```
bool base::trace_event::CategoryRegistry::GetOrCreateCategoryLocked(const char * category_name,CategoryInitializerFn,TraceCategory **)
```

Комментарий исходника

```
Used to get/create a category in the slow-path. If the category exists
already, this has the same effect of GetCategoryByName and returns false.
If not, a new category is created and the CategoryInitializerFn is invoked
before retuning true. The caller must guarantee serialization: either call
this method from a single thread or hold a lock when calling this.
```

<a id="sym-1999671"></a>

## base::trace_event::CategoryRegistry::GetAllCategories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 120 · prototype

```
Range base::trace_event::CategoryRegistry::GetAllCategories()
```

Комментарий исходника

```
Allows to iterate over the valid categories in a for-each loop.
This includes builtin categories such as __metadata.
```

<a id="sym-1999672"></a>

## base::trace_event::CategoryRegistry::IsValidCategoryPtr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/category_registry.h, строка 123 · prototype

```
bool base::trace_event::CategoryRegistry::IsValidCategoryPtr(const TraceCategory * category)
```

Комментарий исходника

```
Returns whether |category| correctly points at |categories_| array entry.
```

<a id="sym-1999673"></a>

## base::trace_event::CFIBacktraceAndroid::GetInitializedInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 37 · prototype

```
CFIBacktraceAndroid * base::trace_event::CFIBacktraceAndroid::GetInitializedInstance()
```

Комментарий исходника

```
Creates and initializes by memory mapping the unwind tables from apk assets
on first call.
```

<a id="sym-1999674"></a>

## base::trace_event::CFIBacktraceAndroid::is_chrome_address

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 40 · prototype

```
bool base::trace_event::CFIBacktraceAndroid::is_chrome_address(uintptr_t pc)
```

Комментарий исходника

```
Returns true if the given program counter |pc| is mapped in chrome library.
```

<a id="sym-1999675"></a>

## base::trace_event::CFIBacktraceAndroid::executable_start_addr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 43 · prototype

```
uintptr_t base::trace_event::CFIBacktraceAndroid::executable_start_addr()
```

Комментарий исходника

```
Returns the start and end address of the current library.
```

<a id="sym-1999676"></a>

## base::trace_event::CFIBacktraceAndroid::executable_end_addr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 44 · prototype

```
uintptr_t base::trace_event::CFIBacktraceAndroid::executable_end_addr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999677"></a>

## base::trace_event::CFIBacktraceAndroid::can_unwind_stack_frames

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 49 · function

```
bool base::trace_event::CFIBacktraceAndroid::can_unwind_stack_frames() const
```

AST · строки 49–49

```
49 Возвращает can_unwind_stack_frames_
```

<a id="sym-1999678"></a>

## base::trace_event::CFIBacktraceAndroid::Unwind

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 62 · prototype

```
size_t base::trace_event::CFIBacktraceAndroid::Unwind(const void ** out_trace,size_t max_depth)
```

Комментарий исходника

```
Returns the program counters by unwinding stack in the current thread in
order of latest call frame first. Unwinding works only if
can_unwind_stack_frames() returns true. This function allocates memory from
heap for cache on the first call of the calling thread, unless
AllocateCacheForCurrentThread() is called from the thread. For each stack
frame, this method searches through the unwind table mapped in memory to
find the unwind information for function and walks the stack to find all
the return address. This only works until the last function call from the
chrome.so. We do not have unwind information to unwind beyond any frame
outside of chrome.so. Calls to Unwind() are thread safe and lock free, once
Initialize() returns success.
```

<a id="sym-1999679"></a>

## base::trace_event::CFIBacktraceAndroid::Unwind

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 68 · prototype

```
size_t base::trace_event::CFIBacktraceAndroid::Unwind(uintptr_t pc,uintptr_t sp,uintptr_t lr,const void ** out_trace,size_t max_depth)
```

Комментарий исходника

```
Same as above function, but starts from a given program counter |pc|,
stack pointer |sp| and link register |lr|. This can be from current thread
or any other thread. But the caller must make sure that the thread's stack
segment is not racy to read.
```

<a id="sym-1999680"></a>

## base::trace_event::CFIBacktraceAndroid::AllocateCacheForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 76 · prototype

```
void base::trace_event::CFIBacktraceAndroid::AllocateCacheForCurrentThread()
```

Комментарий исходника

```
Allocates memory for CFI cache for the current thread so that Unwind()
calls are safe for signal handlers.
```

<a id="sym-1999681"></a>

## base::trace_event::CFIBacktraceAndroid::CFIRow::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 80 · function

```
bool base::trace_event::CFIBacktraceAndroid::CFIRow::operator ==(const CFIBacktraceAndroid::CFIRow & o) const
```

AST · строки 80–82

```
81 Возвращает cfa_offset == o.cfa_offset && ra_offset == o.ra_offset
```

<a id="sym-1999682"></a>

## base::trace_event::CFIBacktraceAndroid::FindCFIRowForPC

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 95 · prototype

```
bool base::trace_event::CFIBacktraceAndroid::FindCFIRowForPC(uintptr_t func_addr,CFIRow * out)
```

Комментарий исходника

```
Finds the CFI row for the given |func_addr| in terms of offset from
the start of the current binary. Concurrent calls are thread safe.
```

<a id="sym-1999683"></a>

## base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 98 · prototype

```
base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES(CFIBacktraceAndroidTest,TestCFICache)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999684"></a>

## base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 99 · prototype

```
base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES(CFIBacktraceAndroidTest,TestFindCFIRow)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999685"></a>

## base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 100 · prototype

```
base::trace_event::CFIBacktraceAndroid::FRIEND_TEST_ALL_PREFIXES(CFIBacktraceAndroidTest,TestUnwinding)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999686"></a>

## base::trace_event::CFIBacktraceAndroid::CFICache::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 110 · prototype

```
void base::trace_event::CFIBacktraceAndroid::CFICache::Add(uintptr_t address,CFIRow cfi)
```

Комментарий исходника

```
Add new item to the cache. It replaces an existing item with same hash.
Constant time operation.
```

<a id="sym-1999687"></a>

## base::trace_event::CFIBacktraceAndroid::CFICache::Find

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 114 · prototype

```
bool base::trace_event::CFIBacktraceAndroid::CFICache::Find(uintptr_t address,CFIRow * cfi)
```

Комментарий исходника

```
Finds the given address and fills |cfi| with the info for the address.
returns true if found, otherwise false. Assumes |address| is never 0.
```

<a id="sym-1999688"></a>

## base::trace_event::CFIBacktraceAndroid::CFICache::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 117 · prototype

```
base::trace_event::CFIBacktraceAndroid::CFICache::FRIEND_TEST_ALL_PREFIXES(CFIBacktraceAndroidTest,TestCFICache)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999689"></a>

## base::trace_event::CFIBacktraceAndroid::CFIBacktraceAndroid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 133 · prototype

```
base::trace_event::CFIBacktraceAndroid::CFIBacktraceAndroid()
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается CFIBacktraceAndroid(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999690"></a>

## base::trace_event::CFIBacktraceAndroid::~CFIBacktraceAndroid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 134 · prototype

```
base::trace_event::CFIBacktraceAndroid::~CFIBacktraceAndroid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999691"></a>

## base::trace_event::CFIBacktraceAndroid::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 144 · prototype

```
void base::trace_event::CFIBacktraceAndroid::Initialize()
```

Комментарий исходника

```
Initializes unwind tables using the CFI asset file in the apk if present.
Also stores the limits of mapped region of the lib[mono]chrome.so binary,
since the unwind is only feasible for addresses within the .so file. Once
initialized, the memory map of the unwind table is never cleared since we
cannot guarantee that all the threads are done using the memory map when
heap profiling is turned off. But since we keep the memory map is clean,
the system can choose to evict the unused pages when needed. This would
still reduce the total amount of address space available in process.
```

<a id="sym-1999692"></a>

## base::trace_event::CFIBacktraceAndroid::ParseCFITables

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 147 · prototype

```
void base::trace_event::CFIBacktraceAndroid::ParseCFITables()
```

Комментарий исходника

```
Finds the UNW_INDEX and UNW_DATA tables in from the CFI file memory map.
```

<a id="sym-1999693"></a>

## base::trace_event::CFIBacktraceAndroid::GetThreadLocalCFICache

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cfi_backtrace_android.h, строка 149 · prototype

```
CFICache * base::trace_event::CFIBacktraceAndroid::GetThreadLocalCFICache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999694"></a>

## perfetto::internal::WriteDebugAnnotation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/common/trace_event_common.h, строка 244 · prototype

```
void BASE_EXPORT perfetto::internal::WriteDebugAnnotation(protos::pbzero::DebugAnnotation * annotation,::base::TimeTicks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999695"></a>

## perfetto::internal::WriteDebugAnnotation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/common/trace_event_common.h, строка 247 · prototype

```
void BASE_EXPORT perfetto::internal::WriteDebugAnnotation(protos::pbzero::DebugAnnotation * annotation,::base::Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999696"></a>

## perfetto::legacy::ConvertThreadId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/common/trace_event_common.h, строка 260 · prototype

```
perfetto::ThreadTrack BASE_EXPORT perfetto::legacy::ConvertThreadId(const::base::PlatformThreadId & thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999697"></a>

## perfetto::legacy::ConvertThreadId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/common/trace_event_common.h, строка 264 · prototype

```
perfetto::ThreadTrack BASE_EXPORT perfetto::legacy::ConvertThreadId(const int & thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999698"></a>

## perfetto::TraceTimestampTraits::ConvertTimestampToTraceTimeNs

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/common/trace_event_common.h, строка 271 · prototype

```
TraceTimestamp perfetto::TraceTimestampTraits::ConvertTimestampToTraceTimeNs(const::base::TimeTicks & ticks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999699"></a>

## base::trace_event::CPUFreqMonitorDelegate::CPUFreqMonitorDelegate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 24 · prototype

```
base::trace_event::CPUFreqMonitorDelegate::CPUFreqMonitorDelegate()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается CPUFreqMonitorDelegate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999700"></a>

## base::trace_event::CPUFreqMonitorDelegate::CPUFreqMonitorDelegate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 26 · prototype

```
base::trace_event::CPUFreqMonitorDelegate::CPUFreqMonitorDelegate(const CPUFreqMonitorDelegate &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999701"></a>

## base::trace_event::CPUFreqMonitorDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 27 · prototype

```
CPUFreqMonitorDelegate & base::trace_event::CPUFreqMonitorDelegate::operator =(const CPUFreqMonitorDelegate &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999702"></a>

## base::trace_event::CPUFreqMonitorDelegate::~CPUFreqMonitorDelegate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 29 · prototype

```
base::trace_event::CPUFreqMonitorDelegate::~CPUFreqMonitorDelegate()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999703"></a>

## base::trace_event::CPUFreqMonitorDelegate::GetCPUIds

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 34 · prototype

```
void base::trace_event::CPUFreqMonitorDelegate::GetCPUIds(std::vector<unsigned int> * ids) const
```

Комментарий исходника

```
Returns a vector of the minimal set of CPU IDs that we need to monitor to
get CPU frequency information. For CPUs that operate cores in a cluster,
i.e. modern Qualcomm 8 cores, this is CPU0 and CPU4.
```

<a id="sym-1999704"></a>

## base::trace_event::CPUFreqMonitorDelegate::GetKernelMaxCPUs

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 38 · prototype

```
unsigned int base::trace_event::CPUFreqMonitorDelegate::GetKernelMaxCPUs() const
```

Комментарий исходника

```
Reads the kernel_max_cpu file to determine the max CPU ID, i.e. 7 on an
8-core CPU.
```

<a id="sym-1999705"></a>

## base::trace_event::CPUFreqMonitorDelegate::RecordFrequency

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 41 · prototype

```
void base::trace_event::CPUFreqMonitorDelegate::RecordFrequency(unsigned int cpu_id,unsigned int freq)
```

Комментарий исходника

```
Reads the frequency from the CPUs being monitored and records them.
```

<a id="sym-1999706"></a>

## base::trace_event::CPUFreqMonitorDelegate::IsTraceCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 45 · prototype

```
bool base::trace_event::CPUFreqMonitorDelegate::IsTraceCategoryEnabled() const
```

Комментарий исходника

```
Returns whether or not the tracing category our CPU Frequency counters are
in is enabled to determine if we should record.
```

<a id="sym-1999707"></a>

## base::trace_event::CPUFreqMonitorDelegate::GetScalingCurFreqPathString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 48 · prototype

```
std::string base::trace_event::CPUFreqMonitorDelegate::GetScalingCurFreqPathString(unsigned int cpu_id) const
```

Комментарий исходника

```
Gets the path to CPU frequency related files for a particular CPU ID.
```

<a id="sym-1999708"></a>

## base::trace_event::CPUFreqMonitorDelegate::GetRelatedCPUsPathString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 49 · prototype

```
std::string base::trace_event::CPUFreqMonitorDelegate::GetRelatedCPUsPathString(unsigned int cpu_id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999709"></a>

## base::trace_event::CPUFreqMonitorDelegate::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 53 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::trace_event::CPUFreqMonitorDelegate::CreateTaskRunner()
```

Комментарий исходника

```
Allows us to delay creating a task runner, necessary because many tests
don't like us creating one outside of a TaskEnvironment.
```

<a id="sym-1999710"></a>

## base::trace_event::CPUFreqMonitor::CPUFreqMonitor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 63 · prototype

```
base::trace_event::CPUFreqMonitor::CPUFreqMonitor()
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается CPUFreqMonitor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999711"></a>

## base::trace_event::CPUFreqMonitor::CPUFreqMonitor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 65 · prototype

```
base::trace_event::CPUFreqMonitor::CPUFreqMonitor(const CPUFreqMonitor &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999712"></a>

## base::trace_event::CPUFreqMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 66 · prototype

```
CPUFreqMonitor & base::trace_event::CPUFreqMonitor::operator =(const CPUFreqMonitor &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999713"></a>

## base::trace_event::CPUFreqMonitor::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 70 · prototype

```
CPUFreqMonitor * base::trace_event::CPUFreqMonitor::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999714"></a>

## base::trace_event::CPUFreqMonitor::Start

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 72 · prototype

```
void base::trace_event::CPUFreqMonitor::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999715"></a>

## base::trace_event::CPUFreqMonitor::Stop

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 73 · prototype

```
void base::trace_event::CPUFreqMonitor::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999716"></a>

## base::trace_event::CPUFreqMonitor::OnTraceLogEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 76 · prototype

```
void base::trace_event::CPUFreqMonitor::OnTraceLogEnabled()
```

Комментарий исходника

```
TraceLog::EnabledStateObserver.
```

<a id="sym-1999717"></a>

## base::trace_event::CPUFreqMonitor::OnTraceLogDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 77 · prototype

```
void base::trace_event::CPUFreqMonitor::OnTraceLogDisabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999718"></a>

## base::trace_event::CPUFreqMonitor::IsEnabledForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 79 · prototype

```
bool base::trace_event::CPUFreqMonitor::IsEnabledForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999719"></a>

## base::trace_event::CPUFreqMonitor::CPUFreqMonitor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 84 · prototype

```
base::trace_event::CPUFreqMonitor::CPUFreqMonitor(std::unique_ptr<CPUFreqMonitorDelegate> delegate)
```

Вхождение вызова · строки 84–84

```
84 В теле другой функции вызывается CPUFreqMonitor(std::unique_ptr<CPUFreqMonitorDelegate> delegate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999720"></a>

## base::trace_event::CPUFreqMonitor::Sample

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 86 · prototype

```
void base::trace_event::CPUFreqMonitor::Sample(std::vector<std::pair<unsigned int,base::ScopedFD>> fds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999721"></a>

## base::trace_event::CPUFreqMonitor::GetOrCreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/cpufreq_monitor_android.h, строка 91 · prototype

```
const scoped_refptr<SingleThreadTaskRunner> & base::trace_event::CPUFreqMonitor::GetOrCreateTaskRunner()
```

Комментарий исходника

```
Uses the delegate's CreateTaskRunner function to lazily create a task
runner so we don't illegally create a task runner on Chrome startup for
various tests.
```

<a id="sym-1999722"></a>

## base::trace_event::EventNameFilter::EventNameFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/event_name_filter.h, строка 30 · prototype

```
base::trace_event::EventNameFilter::EventNameFilter(std::unique_ptr<EventNamesAllowlist>)
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается EventNameFilter(std::unique_ptr<EventNamesAllowlist>). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999723"></a>

## base::trace_event::EventNameFilter::EventNameFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/event_name_filter.h, строка 32 · prototype

```
base::trace_event::EventNameFilter::EventNameFilter(const EventNameFilter &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999724"></a>

## base::trace_event::EventNameFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/event_name_filter.h, строка 33 · prototype

```
EventNameFilter & base::trace_event::EventNameFilter::operator =(const EventNameFilter &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999725"></a>

## base::trace_event::EventNameFilter::FilterTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/event_name_filter.h, строка 38 · prototype

```
bool base::trace_event::EventNameFilter::FilterTraceEvent(const TraceEvent &) const
```

Комментарий исходника

```
TraceEventFilter implementation.
```

<a id="sym-1999726"></a>

## trace_event_internal::HeapProfilerScopedTaskExecutionTracker::HeapProfilerScopedTaskExecutionTracker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler.h, строка 51 · function

```
trace_event_internal::HeapProfilerScopedTaskExecutionTracker::HeapProfilerScopedTaskExecutionTracker(const char * task_context)
```

AST · строки 51–60

```
53 Инициализирует — : context_(task_context)
54 Объявляет — using base::trace_event::AllocationContextTracker;
55 Если (UNLIKELY(AllocationContextTracker::capture_mode() != AllocationContextTracker::CaptureMode::DISABLED))
57   Вызывает AllocationContextTracker::GetInstanceForCurrentThread() ->PushCurrentTaskContext(context_)
```

<a id="sym-1999727"></a>

## trace_event_internal::HeapProfilerScopedTaskExecutionTracker::~HeapProfilerScopedTaskExecutionTracker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler.h, строка 62 · function

```
trace_event_internal::HeapProfilerScopedTaskExecutionTracker::~HeapProfilerScopedTaskExecutionTracker()
```

AST · строки 62–69

```
63 Объявляет — using base::trace_event::AllocationContextTracker;
64 Если (UNLIKELY(AllocationContextTracker::capture_mode() != AllocationContextTracker::CaptureMode::DISABLED))
66   Вызывает AllocationContextTracker::GetInstanceForCurrentThread() ->PopCurrentTaskContext(context_)
```

<a id="sym-1999728"></a>

## trace_event_internal::HeapProfilerCurrentTaskContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler.h, строка 75 · function

```
const char * trace_event_internal::HeapProfilerCurrentTaskContext()
```

AST · строки 75–79

```
76 Возвращает base::trace_event::AllocationContextTracker:: GetInstanceForCurrentThread() ->TaskContext()
```

<a id="sym-1999729"></a>

## trace_event_internal::HeapProfilerScopedIgnore::HeapProfilerScopedIgnore

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler.h, строка 83 · function

```
trace_event_internal::HeapProfilerScopedIgnore::HeapProfilerScopedIgnore()
```

AST · строки 83–91

```
84 Объявляет — using base::trace_event::AllocationContextTracker;
85 Если (UNLIKELY( AllocationContextTracker::capture_mode() != AllocationContextTracker::CaptureMode::DISABLED))
88   Вызывает AllocationContextTracker::GetInstanceForCurrentThread() ->begin_ignore_scope()
```

<a id="sym-1999730"></a>

## trace_event_internal::HeapProfilerScopedIgnore::~HeapProfilerScopedIgnore

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler.h, строка 92 · function

```
trace_event_internal::HeapProfilerScopedIgnore::~HeapProfilerScopedIgnore()
```

AST · строки 92–100

```
93 Объявляет — using base::trace_event::AllocationContextTracker;
94 Если (UNLIKELY( AllocationContextTracker::capture_mode() != AllocationContextTracker::CaptureMode::DISABLED))
97   Вызывает AllocationContextTracker::GetInstanceForCurrentThread() ->end_ignore_scope()
```

<a id="sym-1999731"></a>

## base::trace_event::StackFrame::FromThreadName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 37 · function

```
StackFrame base::trace_event::StackFrame::FromThreadName(const char * name)
```

AST · строки 37–39

```
38 Возвращает {Type::THREAD_NAME, name}
```

<a id="sym-1999732"></a>

## base::trace_event::StackFrame::FromProgramCounter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 40 · function

```
StackFrame base::trace_event::StackFrame::FromProgramCounter(const void * pc)
```

AST · строки 40–42

```
41 Возвращает {Type::PROGRAM_COUNTER, pc}
```

<a id="sym-1999733"></a>

## base::trace_event::operator <

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 48 · prototype

```
bool BASE_EXPORT base::trace_event::operator <(const StackFrame & lhs,const StackFrame & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999734"></a>

## base::trace_event::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 49 · prototype

```
bool BASE_EXPORT base::trace_event::operator ==(const StackFrame & lhs,const StackFrame & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999735"></a>

## base::trace_event::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 50 · prototype

```
bool BASE_EXPORT base::trace_event::operator !=(const StackFrame & lhs,const StackFrame & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999736"></a>

## base::trace_event::Backtrace::Backtrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 53 · prototype

```
base::trace_event::Backtrace::Backtrace()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается Backtrace(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999737"></a>

## base::trace_event::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 63 · prototype

```
bool BASE_EXPORT base::trace_event::operator ==(const Backtrace & lhs,const Backtrace & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999738"></a>

## base::trace_event::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 64 · prototype

```
bool BASE_EXPORT base::trace_event::operator !=(const Backtrace & lhs,const Backtrace & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999739"></a>

## base::trace_event::AllocationContext::AllocationContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 70 · prototype

```
base::trace_event::AllocationContext::AllocationContext()
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается AllocationContext(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999740"></a>

## base::trace_event::AllocationContext::AllocationContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 71 · prototype

```
base::trace_event::AllocationContext::AllocationContext(const Backtrace & backtrace,const char * type_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999741"></a>

## base::trace_event::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 82 · prototype

```
bool BASE_EXPORT base::trace_event::operator ==(const AllocationContext & lhs,const AllocationContext & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999742"></a>

## base::trace_event::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 84 · prototype

```
bool BASE_EXPORT base::trace_event::operator !=(const AllocationContext & lhs,const AllocationContext & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999743"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 100 · prototype

```
size_t std::hash::operator ()(const base::trace_event::StackFrame & frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999744"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 105 · prototype

```
size_t std::hash::operator ()(const base::trace_event::Backtrace & backtrace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999745"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context.h, строка 110 · prototype

```
size_t std::hash::operator ()(const base::trace_event::AllocationContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999746"></a>

## base::trace_event::AllocationContextTracker::SetCaptureMode

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 33 · prototype

```
void base::trace_event::AllocationContextTracker::SetCaptureMode(CaptureMode mode)
```

Комментарий исходника

```
Globally sets capturing mode.
TODO(primiano): How to guard against *_STACK -> DISABLED -> *_STACK?
```

<a id="sym-1999747"></a>

## base::trace_event::AllocationContextTracker::capture_mode

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 36 · function

```
CaptureMode base::trace_event::AllocationContextTracker::capture_mode()
```

AST · строки 36–48

```
40 Если (capture_mode_.load(std::memory_order_relaxed) == CaptureMode::DISABLED)
41   Возвращает CaptureMode::DISABLED
47 Возвращает capture_mode_.load(std::memory_order_acquire)
```

<a id="sym-1999748"></a>

## base::trace_event::AllocationContextTracker::GetInstanceForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 53 · prototype

```
AllocationContextTracker * base::trace_event::AllocationContextTracker::GetInstanceForCurrentThread()
```

Комментарий исходника

```
Returns the thread-local instance, creating one if necessary. Returns
always a valid instance, unless it is called re-entrantly, in which case
returns nullptr in the nested calls.
```

<a id="sym-1999749"></a>

## base::trace_event::AllocationContextTracker::SetCurrentThreadName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 57 · prototype

```
void base::trace_event::AllocationContextTracker::SetCurrentThreadName(const char * name)
```

Комментарий исходника

```
Set the thread name in the AllocationContextTracker of the current thread
if capture is enabled.
```

<a id="sym-1999750"></a>

## base::trace_event::AllocationContextTracker::AllocationContextTracker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 59 · prototype

```
base::trace_event::AllocationContextTracker::AllocationContextTracker(const AllocationContextTracker &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999751"></a>

## base::trace_event::AllocationContextTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 60 · prototype

```
AllocationContextTracker & base::trace_event::AllocationContextTracker::operator =(const AllocationContextTracker &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999752"></a>

## base::trace_event::AllocationContextTracker::begin_ignore_scope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 65 · function

```
void base::trace_event::AllocationContextTracker::begin_ignore_scope()
```

AST · строки 65–65

```
65 Операция — ignore_scope_depth_++
```

<a id="sym-1999753"></a>

## base::trace_event::AllocationContextTracker::end_ignore_scope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 66 · function

```
void base::trace_event::AllocationContextTracker::end_ignore_scope()
```

AST · строки 66–69

```
67 Если (ignore_scope_depth_)
68   Операция — ignore_scope_depth_--
```

<a id="sym-1999754"></a>

## base::trace_event::AllocationContextTracker::PushNativeStackFrame

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 72 · prototype

```
void base::trace_event::AllocationContextTracker::PushNativeStackFrame(const void * pc)
```

Комментарий исходника

```
Pushes and pops a native stack frame onto thread local tracked stack.
```

<a id="sym-1999755"></a>

## base::trace_event::AllocationContextTracker::PopNativeStackFrame

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 73 · prototype

```
void base::trace_event::AllocationContextTracker::PopNativeStackFrame(const void * pc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999756"></a>

## base::trace_event::AllocationContextTracker::PushCurrentTaskContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 77 · prototype

```
void base::trace_event::AllocationContextTracker::PushCurrentTaskContext(const char * context)
```

Комментарий исходника

```
Push and pop current task's context. A stack is used to support nested
tasks and the top of the stack will be used in allocation context.
```

<a id="sym-1999757"></a>

## base::trace_event::AllocationContextTracker::PopCurrentTaskContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 78 · prototype

```
void base::trace_event::AllocationContextTracker::PopCurrentTaskContext(const char * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999758"></a>

## base::trace_event::AllocationContextTracker::TaskContext

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 81 · function

```
const char * base::trace_event::AllocationContextTracker::TaskContext() const
```

AST · строки 81–83

```
82 Возвращает task_contexts_.empty() ? nullptr : task_contexts_.back()
```

<a id="sym-1999759"></a>

## base::trace_event::AllocationContextTracker::GetContextSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 87 · prototype

```
bool base::trace_event::AllocationContextTracker::GetContextSnapshot(AllocationContext * snapshot)
```

Комментарий исходника

```
Fills a snapshot of the current thread-local context. Doesn't fill and
returns false if allocations are being ignored.
```

<a id="sym-1999760"></a>

## base::trace_event::AllocationContextTracker::~AllocationContextTracker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 89 · prototype

```
base::trace_event::AllocationContextTracker::~AllocationContextTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999761"></a>

## base::trace_event::AllocationContextTracker::AllocationContextTracker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/heap_profiler_allocation_context_tracker.h, строка 92 · prototype

```
base::trace_event::AllocationContextTracker::AllocationContextTracker()
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается AllocationContextTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999762"></a>

## base::trace_event::TraceSourceLocation::TraceSourceLocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 30 · prototype

```
base::trace_event::TraceSourceLocation::TraceSourceLocation()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999763"></a>

## base::trace_event::TraceSourceLocation::TraceSourceLocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 31 · function

```
base::trace_event::TraceSourceLocation::TraceSourceLocation(const char * function_name,const char * file_name,int line_number)
```

AST · строки 31–36

```
34 Инициализирует — : function_name(function_name), file_name(file_name), line_number(line_number)
36 Пустое тело функции.
```

<a id="sym-1999764"></a>

## base::trace_event::TraceSourceLocation::TraceSourceLocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 40 · function

```
base::trace_event::TraceSourceLocation::TraceSourceLocation(const base::Location & location)
```

AST · строки 40–43

```
41 Инициализирует — : function_name(location.function_name()), file_name(location.file_name()), line_number(location.line_number())
43 Пустое тело функции.
```

<a id="sym-1999765"></a>

## base::trace_event::TraceSourceLocation::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 45 · function

```
bool base::trace_event::TraceSourceLocation::operator ==(const TraceSourceLocation & other) const
```

AST · строки 45–49

```
46 Возвращает file_name == other.file_name && function_name == other.function_name && line_number == other.line_number
```

<a id="sym-1999766"></a>

## base::trace_event::UnsymbolizedSourceLocation::UnsymbolizedSourceLocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 58 · prototype

```
base::trace_event::UnsymbolizedSourceLocation::UnsymbolizedSourceLocation()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999767"></a>

## base::trace_event::UnsymbolizedSourceLocation::UnsymbolizedSourceLocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 59 · function

```
base::trace_event::UnsymbolizedSourceLocation::UnsymbolizedSourceLocation(uint64_t mapping_id,uint64_t rel_pc)
```

AST · строки 59–60

```
60 Инициализирует — : mapping_id(mapping_id), rel_pc(rel_pc)
60 Пустое тело функции.
```

<a id="sym-1999768"></a>

## base::trace_event::UnsymbolizedSourceLocation::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 62 · function

```
bool base::trace_event::UnsymbolizedSourceLocation::operator ==(const UnsymbolizedSourceLocation & other) const
```

AST · строки 62–64

```
63 Возвращает mapping_id == other.mapping_id && rel_pc == other.rel_pc
```

<a id="sym-1999769"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 74 · function

```
std::size_t std::hash::operator ()(const base::trace_event::TraceSourceLocation & loc) const
```

AST · строки 74–80

```
76 Возвращает base::HashInts( base::HashInts(reinterpret_cast<uintptr_t>(loc.file_name), reinterpret_cast<uintptr_t>(loc.function_name)), static_cast<size_t>(loc.line_number))
```

<a id="sym-1999770"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 85 · function

```
std::size_t std::hash::operator ()(const base::trace_event::UnsymbolizedSourceLocation & module) const
```

Возвращает результат base::HashInts с аргументами module.mapping_id, module.rel_pc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает base::HashInts(module.mapping_id, module.rel_pc)
```

<a id="sym-1999771"></a>

## base::trace_event::InternedSourceLocation::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 101 · prototype

```
void base::trace_event::InternedSourceLocation::Add(perfetto::protos::pbzero::InternedData * interned_data,size_t iid,const TraceSourceLocation & location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999772"></a>

## base::trace_event::InternedSourceLocation::Get

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 108 · function

```
size_t base::trace_event::InternedSourceLocation::Get(perfetto::EventContext * ctx,const Location & location)
```

AST · строки 108–113

```
109 Возвращает perfetto::TrackEventInternedDataIndex< InternedSourceLocation, perfetto::protos::pbzero::InternedData::kSourceLocationsFieldNumber, TraceSourceLocation>::Get(ctx, TraceSourceLocation(location))
```

<a id="sym-1999773"></a>

## base::trace_event::InternedLogMessage::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 121 · prototype

```
void base::trace_event::InternedLogMessage::Add(perfetto::protos::pbzero::InternedData * interned_data,size_t iid,const std::string & log_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999774"></a>

## base::trace_event::InternedBuildId::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 131 · prototype

```
void base::trace_event::InternedBuildId::Add(perfetto::protos::pbzero::InternedData * interned_data,size_t iid,const std::string & build_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999775"></a>

## base::trace_event::InternedMappingPath::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 141 · prototype

```
void base::trace_event::InternedMappingPath::Add(perfetto::protos::pbzero::InternedData * interned_data,size_t iid,const std::string & mapping_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999776"></a>

## base::trace_event::InternedMapping::Get

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 152 · prototype

```
size_t base::trace_event::InternedMapping::Get(perfetto::EventContext * ctx,const base::ModuleCache::Module * module)
```

Комментарий исходника

```
We need a custom implementation here to plumb EventContext to Add.
```

<a id="sym-1999777"></a>

## base::trace_event::InternedMapping::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 154 · prototype

```
void base::trace_event::InternedMapping::Add(perfetto::EventContext * ctx,size_t iid,const base::ModuleCache::Module * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999778"></a>

## base::trace_event::InternedUnsymbolizedSourceLocation::Get

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 169 · prototype

```
absl::optional<size_t> base::trace_event::InternedUnsymbolizedSourceLocation::Get(perfetto::EventContext * ctx,uintptr_t address)
```

Комментарий исходника

```
We need a custom Get implementation to use ModuleCache, and to return
a nullopt if a module for the given address cannot be found.
```

<a id="sym-1999779"></a>

## base::trace_event::InternedUnsymbolizedSourceLocation::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/interned_args_helper.h, строка 171 · prototype

```
void base::trace_event::InternedUnsymbolizedSourceLocation::Add(perfetto::protos::pbzero::InternedData * interned_data,size_t iid,const UnsymbolizedSourceLocation & location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999780"></a>

## base::trace_event::JavaHeapDumpProvider::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 17 · prototype

```
JavaHeapDumpProvider * base::trace_event::JavaHeapDumpProvider::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999781"></a>

## base::trace_event::JavaHeapDumpProvider::JavaHeapDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 19 · prototype

```
base::trace_event::JavaHeapDumpProvider::JavaHeapDumpProvider(const JavaHeapDumpProvider &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999782"></a>

## base::trace_event::JavaHeapDumpProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 20 · prototype

```
JavaHeapDumpProvider & base::trace_event::JavaHeapDumpProvider::operator =(const JavaHeapDumpProvider &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999783"></a>

## base::trace_event::JavaHeapDumpProvider::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 23 · prototype

```
bool base::trace_event::JavaHeapDumpProvider::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Комментарий исходника

```
MemoryDumpProvider implementation.
```

<a id="sym-1999784"></a>

## base::trace_event::JavaHeapDumpProvider::JavaHeapDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 29 · prototype

```
base::trace_event::JavaHeapDumpProvider::JavaHeapDumpProvider()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999785"></a>

## base::trace_event::JavaHeapDumpProvider::~JavaHeapDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/java_heap_dump_provider_android.h, строка 30 · prototype

```
base::trace_event::JavaHeapDumpProvider::~JavaHeapDumpProvider()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999786"></a>

## base::trace_event::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 22 · prototype

```
base::trace_event::LogMessage::LogMessage(const char * file,base::StringPiece message,int line)
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается LogMessage(const char* file, base::StringPiece message, int line). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999787"></a>

## base::trace_event::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 23 · prototype

```
base::trace_event::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999788"></a>

## base::trace_event::LogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 24 · prototype

```
LogMessage & base::trace_event::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999789"></a>

## base::trace_event::LogMessage::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 28 · prototype

```
void base::trace_event::LogMessage::AppendAsTraceFormat(std::string * out) const
```

Комментарий исходника

```
ConvertableToTraceFormat class implementation.
```

<a id="sym-1999790"></a>

## base::trace_event::LogMessage::AppendToProto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 29 · prototype

```
bool base::trace_event::LogMessage::AppendToProto(ProtoAppender * appender)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999791"></a>

## base::trace_event::LogMessage::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 31 · prototype

```
void base::trace_event::LogMessage::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999792"></a>

## base::trace_event::LogMessage::file

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 33 · function

```
const char * base::trace_event::LogMessage::file() const
```

AST · строки 33–33

```
33 Возвращает file_
```

<a id="sym-1999793"></a>

## base::trace_event::LogMessage::message

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 34 · function

```
const std::string & base::trace_event::LogMessage::message() const
```

Границы Ctags · строки 34–34

```
34 Возвращает message_
```

<a id="sym-1999794"></a>

## base::trace_event::LogMessage::line_number

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/log_message.h, строка 35 · function

```
int base::trace_event::LogMessage::line_number() const
```

AST · строки 35–35

```
35 Возвращает line_number_
```

<a id="sym-1999795"></a>

## base::trace_event::MallocDumpProvider::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 38 · prototype

```
MallocDumpProvider * base::trace_event::MallocDumpProvider::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999796"></a>

## base::trace_event::MallocDumpProvider::MallocDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 40 · prototype

```
base::trace_event::MallocDumpProvider::MallocDumpProvider(const MallocDumpProvider &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999797"></a>

## base::trace_event::MallocDumpProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 41 · prototype

```
MallocDumpProvider & base::trace_event::MallocDumpProvider::operator =(const MallocDumpProvider &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999798"></a>

## base::trace_event::MallocDumpProvider::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 44 · prototype

```
bool base::trace_event::MallocDumpProvider::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Комментарий исходника

```
MemoryDumpProvider implementation.
```

<a id="sym-1999799"></a>

## base::trace_event::MallocDumpProvider::MallocDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 50 · prototype

```
base::trace_event::MallocDumpProvider::MallocDumpProvider()
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается MallocDumpProvider(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999800"></a>

## base::trace_event::MallocDumpProvider::ReportPerMinuteStats

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 53 · prototype

```
void base::trace_event::MallocDumpProvider::ReportPerMinuteStats(uint64_t syscall_count,size_t cumulative_brp_quarantined_bytes,size_t cumulative_brp_quarantined_count,MemoryAllocatorDump * malloc_dump,MemoryAllocatorDump * partition_alloc_dump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999801"></a>

## base::trace_event::MallocDumpProvider::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 60 · prototype

```
bool emit_metrics_on_memory_dump_ base::trace_event::MallocDumpProvider::GUARDED_BY(emit_metrics_on_memory_dump_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1999802"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::MemoryDumpPartitionStatsDumper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 81 · prototype

```
base::trace_event::MemoryDumpPartitionStatsDumper::MemoryDumpPartitionStatsDumper(const char * root_name,ProcessMemoryDump * memory_dump,MemoryDumpLevelOfDetail level_of_detail)
```

Вхождение вызова · строки 81–83

```
81 В теле другой функции вызывается MemoryDumpPartitionStatsDumper(const char* root_name, ProcessMemoryDump* memory_dump, MemoryDumpLevelOfDetail level_of_detail). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999803"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::PartitionDumpTotals

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 88 · prototype

```
void base::trace_event::MemoryDumpPartitionStatsDumper::PartitionDumpTotals(const char * partition_name,const partition_alloc::PartitionMemoryStats *)
```

Комментарий исходника

```
PartitionStatsDumper implementation.
```

<a id="sym-1999804"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::PartitionsDumpBucketStats

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 91 · prototype

```
void base::trace_event::MemoryDumpPartitionStatsDumper::PartitionsDumpBucketStats(const char * partition_name,const partition_alloc::PartitionBucketMemoryStats *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999805"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::total_mmapped_bytes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 95 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::total_mmapped_bytes() const
```

AST · строки 95–95

```
95 Возвращает total_mmapped_bytes_
```

<a id="sym-1999806"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::total_resident_bytes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 96 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::total_resident_bytes() const
```

AST · строки 96–96

```
96 Возвращает total_resident_bytes_
```

<a id="sym-1999807"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::total_active_bytes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 97 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::total_active_bytes() const
```

AST · строки 97–97

```
97 Возвращает total_active_bytes_
```

<a id="sym-1999808"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::total_active_count

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 98 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::total_active_count() const
```

AST · строки 98–98

```
98 Возвращает total_active_count_
```

<a id="sym-1999809"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::syscall_count

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 99 · function

```
uint64_t base::trace_event::MemoryDumpPartitionStatsDumper::syscall_count() const
```

AST · строки 99–99

```
99 Возвращает syscall_count_
```

<a id="sym-1999810"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::cumulative_brp_quarantined_bytes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 100 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::cumulative_brp_quarantined_bytes() const
```

AST · строки 100–102

```
101 Возвращает cumulative_brp_quarantined_bytes_
```

<a id="sym-1999811"></a>

## base::trace_event::MemoryDumpPartitionStatsDumper::cumulative_brp_quarantined_count

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/malloc_dump_provider.h, строка 103 · function

```
size_t base::trace_event::MemoryDumpPartitionStatsDumper::cumulative_brp_quarantined_count() const
```

AST · строки 103–105

```
104 Возвращает cumulative_brp_quarantined_count_
```

<a id="sym-1999812"></a>

## base::trace_event::MemoryAllocatorDump::Entry::Entry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 58 · prototype

```
base::trace_event::MemoryAllocatorDump::Entry::Entry()
```

Комментарий исходника

```
By design name, units and value_string are  always coming from
indefinitely lived const char* strings, the only reason we copy
them into a std::string is to handle Mojo (de)serialization.
TODO(hjd): Investigate optimization (e.g. using StringPiece).
```

<a id="sym-1999813"></a>

## base::trace_event::MemoryAllocatorDump::Entry::Entry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 59 · prototype

```
base::trace_event::MemoryAllocatorDump::Entry::Entry(std::string name,std::string units,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999814"></a>

## base::trace_event::MemoryAllocatorDump::Entry::Entry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 60 · prototype

```
base::trace_event::MemoryAllocatorDump::Entry::Entry(std::string name,std::string units,std::string value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999815"></a>

## base::trace_event::MemoryAllocatorDump::Entry::Entry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 61 · prototype

```
base::trace_event::MemoryAllocatorDump::Entry::Entry(Entry && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999816"></a>

## base::trace_event::MemoryAllocatorDump::Entry::Entry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 62 · prototype

```
base::trace_event::MemoryAllocatorDump::Entry::Entry(const Entry &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999817"></a>

## base::trace_event::MemoryAllocatorDump::Entry::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 63 · prototype

```
Entry & base::trace_event::MemoryAllocatorDump::Entry::operator =(const Entry &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999818"></a>

## base::trace_event::MemoryAllocatorDump::Entry::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 64 · prototype

```
Entry & base::trace_event::MemoryAllocatorDump::Entry::operator =(Entry && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999819"></a>

## base::trace_event::MemoryAllocatorDump::Entry::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 65 · prototype

```
bool base::trace_event::MemoryAllocatorDump::Entry::operator ==(const Entry & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999820"></a>

## base::trace_event::MemoryAllocatorDump::MemoryAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 76 · prototype

```
base::trace_event::MemoryAllocatorDump::MemoryAllocatorDump(const std::string & absolute_name,MemoryDumpLevelOfDetail,const MemoryAllocatorDumpGuid &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999821"></a>

## base::trace_event::MemoryAllocatorDump::MemoryAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 79 · prototype

```
base::trace_event::MemoryAllocatorDump::MemoryAllocatorDump(const MemoryAllocatorDump &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999822"></a>

## base::trace_event::MemoryAllocatorDump::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 80 · prototype

```
MemoryAllocatorDump & base::trace_event::MemoryAllocatorDump::operator =(const MemoryAllocatorDump &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999823"></a>

## base::trace_event::MemoryAllocatorDump::~MemoryAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 81 · prototype

```
base::trace_event::MemoryAllocatorDump::~MemoryAllocatorDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999824"></a>

## base::trace_event::MemoryAllocatorDump::AddScalar

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 102 · prototype

```
void base::trace_event::MemoryAllocatorDump::AddScalar(const char * name,const char * units,uint64_t value)
```

Комментарий исходника

```
Setters for scalar attributes. Some examples:
- "size" column (all dumps are expected to have at least this one):
AddScalar(kNameSize, kUnitsBytes, 1234);
- Some extra-column reporting internal details of the subsystem:
AddScalar("number_of_freelist_entries", kUnitsObjects, 42)
- Other informational column:
AddString("kitten", "name", "shadow");
```

<a id="sym-1999825"></a>

## base::trace_event::MemoryAllocatorDump::AddString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 103 · prototype

```
void base::trace_event::MemoryAllocatorDump::AddString(const char * name,const char * units,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999826"></a>

## base::trace_event::MemoryAllocatorDump::absolute_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 106 · function

```
const std::string & base::trace_event::MemoryAllocatorDump::absolute_name() const
```

Границы Ctags · строки 106–106

```
106 Возвращает absolute_name_
```

<a id="sym-1999827"></a>

## base::trace_event::MemoryAllocatorDump::AsValueInto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 109 · prototype

```
void base::trace_event::MemoryAllocatorDump::AsValueInto(TracedValue * value) const
```

Комментарий исходника

```
Called at trace generation time to populate the TracedValue.
```

<a id="sym-1999828"></a>

## base::trace_event::MemoryAllocatorDump::AsProtoInto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 111 · prototype

```
void base::trace_event::MemoryAllocatorDump::AsProtoInto(perfetto::protos::pbzero::MemoryTrackerSnapshot_ProcessSnapshot_MemoryNode * memory_node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999829"></a>

## base::trace_event::MemoryAllocatorDump::GetSizeInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 118 · prototype

```
uint64_t base::trace_event::MemoryAllocatorDump::GetSizeInternal() const
```

Комментарий исходника

```
Get the size for this dump.
The size is the value set with AddScalar(kNameSize, kUnitsBytes, size);
TODO(hjd): this should return an optional<uint64_t>.
```

<a id="sym-1999830"></a>

## base::trace_event::MemoryAllocatorDump::level_of_detail

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 120 · function

```
MemoryDumpLevelOfDetail base::trace_event::MemoryAllocatorDump::level_of_detail() const
```

AST · строки 120–120

```
120 Возвращает level_of_detail_
```

<a id="sym-1999831"></a>

## base::trace_event::MemoryAllocatorDump::set_flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 123 · function

```
void base::trace_event::MemoryAllocatorDump::set_flags(int flags)
```

AST · строки 123–123

```
123 Обновляет flags_ операцией |= с flags
```

<a id="sym-1999832"></a>

## base::trace_event::MemoryAllocatorDump::clear_flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 124 · function

```
void base::trace_event::MemoryAllocatorDump::clear_flags(int flags)
```

AST · строки 124–124

```
124 Обновляет flags_ операцией &= с ~flags
```

<a id="sym-1999833"></a>

## base::trace_event::MemoryAllocatorDump::flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 125 · function

```
int base::trace_event::MemoryAllocatorDump::flags() const
```

AST · строки 125–125

```
125 Возвращает flags_
```

<a id="sym-1999834"></a>

## base::trace_event::MemoryAllocatorDump::guid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 133 · function

```
const MemoryAllocatorDumpGuid & base::trace_event::MemoryAllocatorDump::guid() const
```

Границы Ctags · строки 133–133

```
133 Возвращает guid_
```

<a id="sym-1999835"></a>

## base::trace_event::MemoryAllocatorDump::entries

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 135 · function

```
const std::vector<Entry> & base::trace_event::MemoryAllocatorDump::entries() const
```

Границы Ctags · строки 135–135

```
135 Возвращает entries_
```

<a id="sym-1999836"></a>

## base::trace_event::MemoryAllocatorDump::mutable_entries_for_serialization

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 138 · function

```
std::vector<Entry> * base::trace_event::MemoryAllocatorDump::mutable_entries_for_serialization() const
```

AST · строки 138–144

```
139 Вызывает cached_size_.reset()
143 Возвращает const_cast<std::vector<Entry>*>(&entries_)
```

<a id="sym-1999837"></a>

## base::trace_event::PrintTo

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump.h, строка 157 · prototype

```
void BASE_EXPORT base::trace_event::PrintTo(const MemoryAllocatorDump::Entry &,std::ostream *)
```

Комментарий исходника

```
This is required by gtest to print a readable output on test failures.
```

<a id="sym-1999838"></a>

## base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 19 · prototype

```
base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid()
```

Вхождение вызова · строки 19–19

```
19 В теле другой функции вызывается MemoryAllocatorDumpGuid(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999839"></a>

## base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 20 · prototype

```
base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid(uint64_t guid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999840"></a>

## base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 25 · prototype

```
base::trace_event::MemoryAllocatorDumpGuid::MemoryAllocatorDumpGuid(const std::string & guid_str)
```

Комментарий исходника

```
Utility ctor to hash a GUID if the caller prefers a string. The caller
still has to ensure that |guid_str| is unique, per snapshot, within the
global scope of all the traced processes.
```

<a id="sym-1999841"></a>

## base::trace_event::MemoryAllocatorDumpGuid::ToUint64

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 27 · function

```
uint64_t base::trace_event::MemoryAllocatorDumpGuid::ToUint64() const
```

AST · строки 27–27

```
27 Возвращает guid_
```

<a id="sym-1999842"></a>

## base::trace_event::MemoryAllocatorDumpGuid::ToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 30 · prototype

```
std::string base::trace_event::MemoryAllocatorDumpGuid::ToString() const
```

Комментарий исходника

```
Returns a (hex-encoded) string representation of the guid.
```

<a id="sym-1999843"></a>

## base::trace_event::MemoryAllocatorDumpGuid::empty

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 32 · function

```
bool base::trace_event::MemoryAllocatorDumpGuid::empty() const
```

Результат определяет оператор == для левого операнда guid_ и правого операнда 0u.

AST · строки 32–32

```
32 Возвращает guid_ == 0u
```

<a id="sym-1999844"></a>

## base::trace_event::MemoryAllocatorDumpGuid::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 34 · function

```
bool base::trace_event::MemoryAllocatorDumpGuid::operator ==(const MemoryAllocatorDumpGuid & other) const
```

Результат определяет оператор == для левого операнда guid_ и правого операнда other.guid_.

AST · строки 34–36

```
35 Возвращает guid_ == other.guid_
```

<a id="sym-1999845"></a>

## base::trace_event::MemoryAllocatorDumpGuid::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 38 · function

```
bool base::trace_event::MemoryAllocatorDumpGuid::operator !=(const MemoryAllocatorDumpGuid & other) const
```

AST · строки 38–40

```
39 Возвращает !(*this == other)
```

<a id="sym-1999846"></a>

## base::trace_event::MemoryAllocatorDumpGuid::operator <

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_allocator_dump_guid.h, строка 42 · function

```
bool base::trace_event::MemoryAllocatorDumpGuid::operator <(const MemoryAllocatorDumpGuid & other) const
```

Результат определяет оператор < для левого операнда guid_ и правого операнда other.guid_.

AST · строки 42–44

```
43 Возвращает guid_ < other.guid_
```

<a id="sym-1999847"></a>

## base::trace_event::MemoryDumpManager::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 50 · prototype

```
MemoryDumpManager * base::trace_event::MemoryDumpManager::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999848"></a>

## base::trace_event::MemoryDumpManager::CreateInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 51 · prototype

```
std::unique_ptr<MemoryDumpManager> base::trace_event::MemoryDumpManager::CreateInstanceForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999849"></a>

## base::trace_event::MemoryDumpManager::MemoryDumpManager

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 53 · prototype

```
base::trace_event::MemoryDumpManager::MemoryDumpManager(const MemoryDumpManager &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999850"></a>

## base::trace_event::MemoryDumpManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 54 · prototype

```
MemoryDumpManager & base::trace_event::MemoryDumpManager::operator =(const MemoryDumpManager &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999851"></a>

## base::trace_event::MemoryDumpManager::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 68 · prototype

```
void base::trace_event::MemoryDumpManager::Initialize(RequestGlobalDumpFunction request_dump_function,bool is_coordinator)
```

Комментарий исходника

```
Invoked once per process to listen to trace begin / end events.
Initialization can happen after (Un)RegisterMemoryDumpProvider() calls
and the MemoryDumpManager guarantees to support this.
On the other side, the MemoryDumpManager will not be fully operational
(any CreateProcessDump() will return a failure) until initialized.
Arguments:
is_coordinator: True when current process coordinates the periodic dump
triggering.
request_dump_function: Function to invoke a global dump. Global dump
involves embedder-specific behaviors like multiprocess handshaking.
TODO(primiano): this is only required to trigger global dumps from
the scheduler. Should be removed once they are both moved out of base.
```

<a id="sym-1999852"></a>

## base::trace_event::MemoryDumpManager::RegisterDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 83 · prototype

```
void base::trace_event::MemoryDumpManager::RegisterDumpProvider(MemoryDumpProvider * mdp,const char * name,scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Комментарий исходника

```
(Un)Registers a MemoryDumpProvider instance.
Args:
- mdp: the MemoryDumpProvider instance to be registered. MemoryDumpManager
does NOT take memory ownership of |mdp|, which is expected to either
be a singleton or unregister itself.
- name: a friendly name (duplicates allowed). Used for debugging and
run-time profiling of memory-infra internals. Must be a long-lived
C string.
- task_runner: either a SingleThreadTaskRunner or SequencedTaskRunner. All
the calls to |mdp| will be run on the given |task_runner|. If passed
null |mdp| should be able to handle calls on arbitrary threads.
- options: extra optional arguments. See memory_dump_provider.h.
```

<a id="sym-1999853"></a>

## base::trace_event::MemoryDumpManager::RegisterDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 86 · prototype

```
void base::trace_event::MemoryDumpManager::RegisterDumpProvider(MemoryDumpProvider * mdp,const char * name,scoped_refptr<SingleThreadTaskRunner> task_runner,MemoryDumpProvider::Options options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999854"></a>

## base::trace_event::MemoryDumpManager::RegisterDumpProviderWithSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 90 · prototype

```
void base::trace_event::MemoryDumpManager::RegisterDumpProviderWithSequencedTaskRunner(MemoryDumpProvider * mdp,const char * name,scoped_refptr<SequencedTaskRunner> task_runner,MemoryDumpProvider::Options options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999855"></a>

## base::trace_event::MemoryDumpManager::UnregisterDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 95 · prototype

```
void base::trace_event::MemoryDumpManager::UnregisterDumpProvider(MemoryDumpProvider * mdp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999856"></a>

## base::trace_event::MemoryDumpManager::UnregisterAndDeleteDumpProviderSoon

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 104 · prototype

```
void base::trace_event::MemoryDumpManager::UnregisterAndDeleteDumpProviderSoon(std::unique_ptr<MemoryDumpProvider> mdp)
```

Комментарий исходника

```
Unregisters an unbound dump provider and takes care about its deletion
asynchronously. Can be used only for for dump providers with no
task-runner affinity.
This method takes ownership of the dump provider and guarantees that:
- The |mdp| will be deleted at some point in the near future.
- Its deletion will not happen concurrently with the OnMemoryDump() call.
Note that OnMemoryDump() calls can still happen after this method returns.
```

<a id="sym-1999857"></a>

## base::trace_event::MemoryDumpManager::SetupForTracing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 110 · prototype

```
void base::trace_event::MemoryDumpManager::SetupForTracing(const TraceConfig::MemoryDumpConfig &)
```

Комментарий исходника

```
Prepare MemoryDumpManager for CreateProcessDump() calls for tracing-related
modes (i.e. |level_of_detail| != SUMMARY_ONLY).
Also initializes the scheduler with the given config.
```

<a id="sym-1999858"></a>

## base::trace_event::MemoryDumpManager::TeardownForTracing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 114 · prototype

```
void base::trace_event::MemoryDumpManager::TeardownForTracing()
```

Комментарий исходника

```
Tear-down tracing related state.
Non-tracing modes (e.g. SUMMARY_ONLY) will continue to work.
```

<a id="sym-1999859"></a>

## base::trace_event::MemoryDumpManager::CreateProcessDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 120 · prototype

```
void base::trace_event::MemoryDumpManager::CreateProcessDump(const MemoryDumpRequestArgs & args,ProcessMemoryDumpCallback callback)
```

Комментарий исходника

```
Creates a memory dump for the current process and appends it to the trace.
|callback| will be invoked asynchronously upon completion on the same
thread on which CreateProcessDump() was called. This method should only be
used by the memory-infra service while creating a global memory dump.
```

<a id="sym-1999860"></a>

## base::trace_event::MemoryDumpManager::IsDumpProviderRegisteredForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 124 · prototype

```
bool base::trace_event::MemoryDumpManager::IsDumpProviderRegisteredForTesting(MemoryDumpProvider *)
```

Комментарий исходника

```
Lets tests see if a dump provider is registered.
```

<a id="sym-1999861"></a>

## base::trace_event::MemoryDumpManager::GetTracingProcessId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 130 · function

```
uint64_t base::trace_event::MemoryDumpManager::GetTracingProcessId() const
```

AST · строки 130–130

```
130 Возвращает tracing_process_id_
```

<a id="sym-1999862"></a>

## base::trace_event::MemoryDumpManager::set_tracing_process_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 131 · function

```
void base::trace_event::MemoryDumpManager::set_tracing_process_id(uint64_t tracing_process_id)
```

Выполняет присваивание tracing_process_id_ из tracing_process_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–133

```
132 Записывает в tracing_process_id_ значение tracing_process_id
```

<a id="sym-1999863"></a>

## base::trace_event::MemoryDumpManager::system_allocator_pool_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 139 · function

```
const char * base::trace_event::MemoryDumpManager::system_allocator_pool_name() const
```

AST · строки 139–141

```
140 Возвращает kSystemAllocatorPoolName
```

<a id="sym-1999864"></a>

## base::trace_event::MemoryDumpManager::set_dumper_registrations_ignored_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 144 · function

```
void base::trace_event::MemoryDumpManager::set_dumper_registrations_ignored_for_testing(bool ignored)
```

Выполняет присваивание dumper_registrations_ignored_for_testing_ из ignored. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–146

```
145 Записывает в dumper_registrations_ignored_for_testing_ значение ignored
```

<a id="sym-1999865"></a>

## base::trace_event::MemoryDumpManager::GetDumpThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 148 · prototype

```
scoped_refptr<SequencedTaskRunner> base::trace_event::MemoryDumpManager::GetDumpThreadTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999866"></a>

## base::trace_event::MemoryDumpManager::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 154 · prototype

```
base::trace_event::MemoryDumpManager::FRIEND_TEST_ALL_PREFIXES(MemoryDumpManagerTest,NoStackOverflowWithTooManyMDPs)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1999867"></a>

## base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::ProcessMemoryDumpAsyncState

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 162 · prototype

```
base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::ProcessMemoryDumpAsyncState(MemoryDumpRequestArgs req_args,const MemoryDumpProviderInfo::OrderedSet & dump_providers,ProcessMemoryDumpCallback callback,scoped_refptr<SequencedTaskRunner> dump_thread_task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999868"></a>

## base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::ProcessMemoryDumpAsyncState

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 167 · prototype

```
base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::ProcessMemoryDumpAsyncState(const ProcessMemoryDumpAsyncState &)
```

Явное объявление · строки 167–167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999869"></a>

## base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 168 · prototype

```
ProcessMemoryDumpAsyncState & base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::operator =(const ProcessMemoryDumpAsyncState &)
```

Явное объявление · строки 168–168

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999870"></a>

## base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::~ProcessMemoryDumpAsyncState

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 170 · prototype

```
base::trace_event::MemoryDumpManager::ProcessMemoryDumpAsyncState::~ProcessMemoryDumpAsyncState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999871"></a>

## base::trace_event::MemoryDumpManager::MemoryDumpManager

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 202 · prototype

```
base::trace_event::MemoryDumpManager::MemoryDumpManager()
```

Вхождение вызова · строки 202–202

```
202 В теле другой функции вызывается MemoryDumpManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999872"></a>

## base::trace_event::MemoryDumpManager::~MemoryDumpManager

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 203 · prototype

```
base::trace_event::MemoryDumpManager::~MemoryDumpManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999873"></a>

## base::trace_event::MemoryDumpManager::SetInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 205 · prototype

```
void base::trace_event::MemoryDumpManager::SetInstanceForTesting(MemoryDumpManager * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999874"></a>

## base::trace_event::MemoryDumpManager::GetOrCreateBgTaskRunnerLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 208 · prototype

```
scoped_refptr<base::SequencedTaskRunner> base::trace_event::MemoryDumpManager::GetOrCreateBgTaskRunnerLocked()
```

Комментарий исходника

```
Lazily initializes dump_thread_ and returns its TaskRunner.
```

<a id="sym-1999875"></a>

## base::trace_event::MemoryDumpManager::ContinueAsyncProcessDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 215 · prototype

```
void base::trace_event::MemoryDumpManager::ContinueAsyncProcessDump(ProcessMemoryDumpAsyncState * owned_pmd_async_state)
```

Комментарий исходника

```
Calls InvokeOnMemoryDump() for the each MDP that belongs to the current
task runner and switches to the task runner of the next MDP. Handles
failures in MDP and thread hops, and always calls FinishAsyncProcessDump()
at the end.
```

<a id="sym-1999876"></a>

## base::trace_event::MemoryDumpManager::InvokeOnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 220 · prototype

```
void base::trace_event::MemoryDumpManager::InvokeOnMemoryDump(MemoryDumpProviderInfo * mdpinfo,ProcessMemoryDump * pmd)
```

Комментарий исходника

```
Invokes OnMemoryDump() of the given MDP. Should be called on the MDP task
runner.
```

<a id="sym-1999877"></a>

## base::trace_event::MemoryDumpManager::FinishAsyncProcessDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 223 · prototype

```
void base::trace_event::MemoryDumpManager::FinishAsyncProcessDump(std::unique_ptr<ProcessMemoryDumpAsyncState> pmd_async_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999878"></a>

## base::trace_event::MemoryDumpManager::RegisterDumpProviderInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 227 · prototype

```
void base::trace_event::MemoryDumpManager::RegisterDumpProviderInternal(MemoryDumpProvider * mdp,const char * name,scoped_refptr<SequencedTaskRunner> task_runner,const MemoryDumpProvider::Options & options)
```

Комментарий исходника

```
Helper for RegierDumpProvider* functions.
```

<a id="sym-1999879"></a>

## base::trace_event::MemoryDumpManager::UnregisterDumpProviderInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 234 · prototype

```
void base::trace_event::MemoryDumpManager::UnregisterDumpProviderInternal(MemoryDumpProvider * mdp,bool take_mdp_ownership_and_delete_async)
```

Комментарий исходника

```
Helper for the public UnregisterDumpProvider* functions.
```

<a id="sym-1999880"></a>

## base::trace_event::MemoryDumpManager::can_request_global_dumps

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 237 · function

```
bool base::trace_event::MemoryDumpManager::can_request_global_dumps() const
```

AST · строки 237–239

```
238 Возвращает !request_dump_function_.is_null()
```

<a id="sym-1999881"></a>

## base::trace_event::MemoryDumpManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 243 · prototype

```
MemoryDumpProviderInfo::OrderedSet dump_providers_ base::trace_event::MemoryDumpManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
An ordered set of registered MemoryDumpProviderInfo(s), sorted by task
runner affinity (MDPs belonging to the same task runners are adjacent).
```

<a id="sym-1999882"></a>

## base::trace_event::MemoryDumpManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 249 · prototype

```
bool is_coordinator_ base::trace_event::MemoryDumpManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
True when current process coordinates the periodic dump triggering.
```

<a id="sym-1999883"></a>

## base::trace_event::MemoryDumpManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager.h, строка 257 · prototype

```
std::unique_ptr<Thread> dump_thread_ base::trace_event::MemoryDumpManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Thread used for MemoryDumpProviders which don't specify a task runner
affinity.
```

<a id="sym-1999884"></a>

## base::trace_event::RequestGlobalDumpForInProcessTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager_test_utils.h, строка 15 · function

```
void base::trace_event::RequestGlobalDumpForInProcessTesting(base::trace_event::MemoryDumpType dump_type,base::trace_event::MemoryDumpLevelOfDetail level_of_detail)
```

AST · строки 15–22

```
18 Объявляет — MemoryDumpRequestArgs local_args = {0 /* dump_guid */, dump_type, level_of_detail};
20 Вызывает MemoryDumpManager::GetInstance()->CreateProcessDump( local_args, ProcessMemoryDumpCallback())
```

<a id="sym-1999885"></a>

## base::trace_event::InitializeMemoryDumpManagerForInProcessTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_manager_test_utils.h, строка 28 · function

```
void base::trace_event::InitializeMemoryDumpManagerForInProcessTesting(bool is_coordinator)
```

AST · строки 28–33

```
29 Объявляет — MemoryDumpManager* instance = MemoryDumpManager::GetInstance();
30 Вызывает instance->set_dumper_registrations_ignored_for_testing(true)
31 Вызывает instance->Initialize(BindRepeating(&RequestGlobalDumpForInProcessTesting), is_coordinator)
```

<a id="sym-1999886"></a>

## base::trace_event::MemoryDumpProvider::Options::Options

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 22 · function

```
base::trace_event::MemoryDumpProvider::Options::Options()
```

AST · строки 22–22

```
22 Инициализирует — : dumps_on_single_thread_task_runner(false)
22 Пустое тело функции.
```

<a id="sym-1999887"></a>

## base::trace_event::MemoryDumpProvider::MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 30 · prototype

```
base::trace_event::MemoryDumpProvider::MemoryDumpProvider(const MemoryDumpProvider &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999888"></a>

## base::trace_event::MemoryDumpProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 31 · prototype

```
MemoryDumpProvider & base::trace_event::MemoryDumpProvider::operator =(const MemoryDumpProvider &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999889"></a>

## base::trace_event::MemoryDumpProvider::~MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 32 · prototype

```
base::trace_event::MemoryDumpProvider::~MemoryDumpProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999890"></a>

## base::trace_event::MemoryDumpProvider::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 41 · prototype

```
bool base::trace_event::MemoryDumpProvider::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1999891"></a>

## base::trace_event::MemoryDumpProvider::MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider.h, строка 45 · prototype

```
base::trace_event::MemoryDumpProvider::MemoryDumpProvider()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1999892"></a>

## base::trace_event::MemoryDumpProviderInfo::Comparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider_info.h, строка 52 · prototype

```
bool base::trace_event::MemoryDumpProviderInfo::Comparator::operator ()(const scoped_refptr<MemoryDumpProviderInfo> & a,const scoped_refptr<MemoryDumpProviderInfo> & b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999893"></a>

## base::trace_event::MemoryDumpProviderInfo::MemoryDumpProviderInfo

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider_info.h, строка 58 · prototype

```
base::trace_event::MemoryDumpProviderInfo::MemoryDumpProviderInfo(MemoryDumpProvider * dump_provider,const char * name,scoped_refptr<SequencedTaskRunner> task_runner,const MemoryDumpProvider::Options & options,bool allowed_in_background_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999894"></a>

## base::trace_event::MemoryDumpProviderInfo::MemoryDumpProviderInfo

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider_info.h, строка 64 · prototype

```
base::trace_event::MemoryDumpProviderInfo::MemoryDumpProviderInfo(const MemoryDumpProviderInfo &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999895"></a>

## base::trace_event::MemoryDumpProviderInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider_info.h, строка 65 · prototype

```
MemoryDumpProviderInfo & base::trace_event::MemoryDumpProviderInfo::operator =(const MemoryDumpProviderInfo &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999896"></a>

## base::trace_event::MemoryDumpProviderInfo::~MemoryDumpProviderInfo

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_provider_info.h, строка 107 · prototype

```
base::trace_event::MemoryDumpProviderInfo::~MemoryDumpProviderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999897"></a>

## base::trace_event::MemoryDumpTypeToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_request_args.h, строка 96 · prototype

```
BASE_EXPORT const char * base::trace_event::MemoryDumpTypeToString(const MemoryDumpType & dump_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999898"></a>

## base::trace_event::StringToMemoryDumpType

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_request_args.h, строка 98 · prototype

```
BASE_EXPORT MemoryDumpType base::trace_event::StringToMemoryDumpType(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999899"></a>

## base::trace_event::MemoryDumpLevelOfDetailToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_request_args.h, строка 100 · prototype

```
BASE_EXPORT const char * base::trace_event::MemoryDumpLevelOfDetailToString(const MemoryDumpLevelOfDetail & level_of_detail)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999900"></a>

## base::trace_event::StringToMemoryDumpLevelOfDetail

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_request_args.h, строка 104 · prototype

```
BASE_EXPORT MemoryDumpLevelOfDetail base::trace_event::StringToMemoryDumpLevelOfDetail(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999901"></a>

## base::trace_event::MemoryDumpScheduler::Config::Config

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 35 · prototype

```
base::trace_event::MemoryDumpScheduler::Config::Config()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается Config(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999902"></a>

## base::trace_event::MemoryDumpScheduler::Config::Config

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 36 · prototype

```
base::trace_event::MemoryDumpScheduler::Config::Config(const Config &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999903"></a>

## base::trace_event::MemoryDumpScheduler::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 37 · prototype

```
base::trace_event::MemoryDumpScheduler::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999904"></a>

## base::trace_event::MemoryDumpScheduler::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 43 · prototype

```
MemoryDumpScheduler * base::trace_event::MemoryDumpScheduler::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999905"></a>

## base::trace_event::MemoryDumpScheduler::MemoryDumpScheduler

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 45 · prototype

```
base::trace_event::MemoryDumpScheduler::MemoryDumpScheduler(const MemoryDumpScheduler &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1999906"></a>

## base::trace_event::MemoryDumpScheduler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 46 · prototype

```
MemoryDumpScheduler & base::trace_event::MemoryDumpScheduler::operator =(const MemoryDumpScheduler &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1999907"></a>

## base::trace_event::MemoryDumpScheduler::Start

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 48 · prototype

```
void base::trace_event::MemoryDumpScheduler::Start(Config,scoped_refptr<SequencedTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999908"></a>

## base::trace_event::MemoryDumpScheduler::Stop

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 49 · prototype

```
void base::trace_event::MemoryDumpScheduler::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999909"></a>

## base::trace_event::MemoryDumpScheduler::is_enabled_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 50 · function

```
bool base::trace_event::MemoryDumpScheduler::is_enabled_for_testing() const
```

Возвращает результат bool с аргументами task_runner_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает bool(task_runner_)
```

<a id="sym-1999910"></a>

## base::trace_event::MemoryDumpScheduler::MemoryDumpScheduler

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 54 · prototype

```
base::trace_event::MemoryDumpScheduler::MemoryDumpScheduler()
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается MemoryDumpScheduler(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1999911"></a>

## base::trace_event::MemoryDumpScheduler::~MemoryDumpScheduler

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 55 · prototype

```
base::trace_event::MemoryDumpScheduler::~MemoryDumpScheduler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999912"></a>

## base::trace_event::MemoryDumpScheduler::StartInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 57 · prototype

```
void base::trace_event::MemoryDumpScheduler::StartInternal(Config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999913"></a>

## base::trace_event::MemoryDumpScheduler::StopInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 58 · prototype

```
void base::trace_event::MemoryDumpScheduler::StopInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1999914"></a>

## base::trace_event::MemoryDumpScheduler::Tick

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_dump_scheduler.h, строка 59 · prototype

```
void base::trace_event::MemoryDumpScheduler::Tick(uint32_t expected_generation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999915"></a>

## base::trace_event::IsMemoryDumpProviderInAllowlist

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_infra_background_allowlist.h, строка 19 · prototype

```
bool BASE_EXPORT base::trace_event::IsMemoryDumpProviderInAllowlist(const char * mdp_name)
```

Комментарий исходника

```
Checks if the given |mdp_name| is in the allow list.
```

<a id="sym-1999916"></a>

## base::trace_event::IsMemoryAllocatorDumpNameInAllowlist

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_infra_background_allowlist.h, строка 22 · prototype

```
bool BASE_EXPORT base::trace_event::IsMemoryAllocatorDumpNameInAllowlist(const std::string & name)
```

Комментарий исходника

```
Checks if the given |name| matches any of the allowed patterns.
```

<a id="sym-1999917"></a>

## base::trace_event::SetDumpProviderAllowlistForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_infra_background_allowlist.h, строка 26 · prototype

```
void BASE_EXPORT base::trace_event::SetDumpProviderAllowlistForTesting(const char * const * list)
```

Комментарий исходника

```
The allow list is replaced with the given list for tests. The last element
of the list must be nullptr.
```

<a id="sym-1999918"></a>

## base::trace_event::SetAllocatorDumpNameAllowlistForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_infra_background_allowlist.h, строка 28 · prototype

```
void BASE_EXPORT base::trace_event::SetAllocatorDumpNameAllowlistForTesting(const char * const * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999919"></a>

## base::trace_event::MemoryPressureLevelToTraceEnum

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_pressure_level_proto.h, строка 21 · prototype

```
BASE_EXPORT perfetto::protos::pbzero::MemoryPressureLevel base::trace_event::MemoryPressureLevelToTraceEnum(MemoryPressureListener::MemoryPressureLevel memory_pressure_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999920"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 89 · prototype

```
decltype(object.EstimateMemoryUsage ()) base::trace_event::EstimateMemoryUsage(const T & object)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999958)

Комментарий исходника

```
If T declares 'EstimateMemoryUsage() const' member function, then
global function EstimateMemoryUsage(T) is available, and just calls
the member function.
```

<a id="sym-1999921"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 95 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::basic_string<C,T,A> & string)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999959)

<a id="sym-1999922"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 100 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::array<T,N> & array)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999960)

<a id="sym-1999923"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 103 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(T (& array)[N])
```

[Разбор связанной реализации](symbols-2000.md#sym-1999961)

<a id="sym-1999924"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 106 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const T * array,size_t array_length)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999962)

<a id="sym-1999925"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 111 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unique_ptr<T,D> & ptr)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999963)

<a id="sym-1999926"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 114 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unique_ptr<T[],D> & array,size_t array_length)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999964)

<a id="sym-1999927"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 120 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::shared_ptr<T> & ptr)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999965)

<a id="sym-1999928"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 125 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::pair<F,S> & pair)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999966)

<a id="sym-1999929"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 128 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::vector<T,A> & vector)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999967)

<a id="sym-1999930"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 131 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::list<T,A> & list)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999968)

<a id="sym-1999931"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 134 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::LinkedList<T> & list)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999969)

<a id="sym-1999932"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 137 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::set<T,C,A> & set)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999971)

<a id="sym-1999933"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 140 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::multiset<T,C,A> & set)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999972)

<a id="sym-1999934"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 143 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::map<K,V,C,A> & map)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999973)

<a id="sym-1999935"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 146 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::multimap<K,V,C,A> & map)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999974)

<a id="sym-1999936"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 149 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_set<T,H,KE,A> & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999937"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 152 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_multiset<T,H,KE,A> & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999938"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 155 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_map<K,V,H,KE,A> & map)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999980)

<a id="sym-1999939"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 158 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_multimap<K,V,H,KE,A> & map)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999981)

<a id="sym-1999940"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 161 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::deque<T,A> & deque)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999982)

<a id="sym-1999941"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 164 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::queue<T,C> & queue)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999983)

<a id="sym-1999942"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 167 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::priority_queue<T,C> & queue)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999984)

<a id="sym-1999943"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 170 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const std::stack<T,C> & stack)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999985)

<a id="sym-1999944"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 173 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::circular_deque<T> & deque)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999986)

<a id="sym-1999945"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 176 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::flat_set<T,C> & set)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999987)

<a id="sym-1999946"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 179 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::flat_map<K,V,C> & map)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999988)

<a id="sym-1999947"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 182 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::LRUCache<K,V,C> & lru)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999948"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 185 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::HashingLRUCache<K,V,C> & lru)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999949"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 188 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::LRUCacheSet<V,C> & lru)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999950"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 191 · prototype

```
size_t base::trace_event::EstimateMemoryUsage(const base::HashingLRUCacheSet<V,C> & lru)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999951"></a>

## base::trace_event::internal::EMUCaller::Call

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 237 · function

```
size_t base::trace_event::internal::EMUCaller::Call(const T &)
```

AST · строки 237–237

```
237 Возвращает 0
```

<a id="sym-1999952"></a>

## base::trace_event::internal::EMUCaller::Call

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 242 · function

```
size_t base::trace_event::internal::EMUCaller::Call(const T & value)
```

Возвращает результат EstimateMemoryUsage с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает EstimateMemoryUsage(value)
```

<a id="sym-1999953"></a>

## base::trace_event::internal::OneOfContainersComplexIterators

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 271 · function

```
bool base::trace_event::internal::OneOfContainersComplexIterators()
```

AST · строки 271–280

```
274 Объявляет — const bool all_tests[] = { IsComplexIteratorForContainer<Containers, I>::value...};
276 Перебор — for (bool test : all_tests)
277   Если (test)
278     Возвращает true
279 Возвращает false
```

<a id="sym-1999954"></a>

## base::trace_event::internal::IsStandardContainerComplexIterator

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 287 · function

```
bool base::trace_event::internal::IsStandardContainerComplexIterator()
```

AST · строки 287–295

```
292 Возвращает OneOfContainersComplexIterators< I, array_test_helper, std::vector, std::deque, /*std::forward_list,*/ std::list, std::set, std::multiset>()
```

<a id="sym-1999955"></a>

## base::trace_event::internal::EMUCaller::Call

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 308 · function

```
size_t base::trace_event::internal::EMUCaller::Call(const T & value)
```

AST · строки 308–308

```
308 Возвращает 0
```

<a id="sym-1999956"></a>

## base::trace_event::EstimateItemMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 316 · function

```
size_t base::trace_event::EstimateItemMemoryUsage(const T & value)
```

AST · строки 316–318

```
317 Возвращает internal::EMUCaller<T>::Call(value)
```

<a id="sym-1999957"></a>

## base::trace_event::EstimateIterableMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 321 · function

```
size_t base::trace_event::EstimateIterableMemoryUsage(const I & iterable)
```

AST · строки 321–327

```
322 Объявляет — size_t memory_usage = 0;
323 Перебор — for (const auto& item : iterable)
324   Обновляет memory_usage операцией += с EstimateItemMemoryUsage(item)
326 Возвращает memory_usage
```

<a id="sym-1999958"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 331 · function

```
decltype(object.EstimateMemoryUsage ()) base::trace_event::EstimateMemoryUsage(const T & object)
```

AST · строки 331–337

```
333 Операция — static_assert( std::is_same<decltype(object.EstimateMemoryUsage()), size_t>::value, "'T::EstimateMemoryUsage() const' must return size_t.");
336 Возвращает object.EstimateMemoryUsage()
```

<a id="sym-1999959"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 342 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::basic_string<C,T,A> & string)
```

AST · строки 342–355

```
343 Операция — using string_type = std::basic_string<C, T, A>;
344 Операция — using value_type = typename string_type::value_type;
348 Объявляет — const uint8_t* cstr = reinterpret_cast<const uint8_t*>(string.c_str());
349 Объявляет — const uint8_t* inline_cstr = reinterpret_cast<const uint8_t*>(&string);
350 Если (cstr >= inline_cstr && cstr < inline_cstr + sizeof(string))
352   Возвращает 0
354 Возвращает (string.capacity() + 1) * sizeof(value_type)
```

<a id="sym-1999960"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 364 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::array<T,N> & array)
```

Возвращает результат EstimateIterableMemoryUsage с аргументами array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–366

```
365 Возвращает EstimateIterableMemoryUsage(array)
```

<a id="sym-1999961"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 369 · function

```
size_t base::trace_event::EstimateMemoryUsage(T (& array)[N])
```

Возвращает результат EstimateIterableMemoryUsage с аргументами array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–371

```
370 Возвращает EstimateIterableMemoryUsage(array)
```

<a id="sym-1999962"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 374 · function

```
size_t base::trace_event::EstimateMemoryUsage(const T * array,size_t array_length)
```

AST · строки 374–380

```
375 Объявляет — size_t memory_usage = sizeof(T) * array_length;
376 Цикл — for (size_t i = 0; i != array_length; ++i)
377   Обновляет memory_usage операцией += с EstimateItemMemoryUsage(array[i])
379 Возвращает memory_usage
```

<a id="sym-1999963"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 385 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unique_ptr<T,D> & ptr)
```

AST · строки 385–387

```
386 Возвращает ptr ? (sizeof(T) + EstimateItemMemoryUsage(*ptr)) : 0
```

<a id="sym-1999964"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 390 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unique_ptr<T[],D> & array,size_t array_length)
```

AST · строки 390–393

```
392 Возвращает EstimateMemoryUsage(array.get(), array_length)
```

<a id="sym-1999965"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 398 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::shared_ptr<T> & ptr)
```

AST · строки 398–415

```
399 Объявляет — auto use_count = ptr.use_count();
400 Если (use_count == 0)
401   Возвращает 0
405 Операция — struct SharedPointer { raw_ptr<void> vtbl; long shared_owners; long shared_weak_owners; raw_ptr<T> value; }
413 Возвращает sizeof(SharedPointer) + (EstimateItemMemoryUsage(*ptr) + (use_count - 1)) / use_count
```

<a id="sym-1999966"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 420 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::pair<F,S> & pair)
```

AST · строки 420–423

```
421 Возвращает EstimateItemMemoryUsage(pair.first) + EstimateItemMemoryUsage(pair.second)
```

<a id="sym-1999967"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 428 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::vector<T,A> & vector)
```

AST · строки 428–430

```
429 Возвращает sizeof(T) * vector.capacity() + EstimateIterableMemoryUsage(vector)
```

<a id="sym-1999968"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 435 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::list<T,A> & list)
```

AST · строки 435–444

```
436 Операция — using value_type = typename std::list<T, A>::value_type;
437 Операция — struct Node { raw_ptr<Node> prev; raw_ptr<Node> next; value_type value; }
442 Возвращает sizeof(Node) * list.size() + EstimateIterableMemoryUsage(list)
```

<a id="sym-1999969"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 447 · function

```
size_t base::trace_event::EstimateMemoryUsage(const base::LinkedList<T> & list)
```

AST · строки 447–456

```
448 Объявляет — size_t memory_usage = 0u;
449 Цикл — for (base::LinkNode<T>* node = list.head(); node != list.end(); node = node->next())
453   Обновляет memory_usage операцией += с EstimateMemoryUsage(*node->value()) + sizeof(T)
455 Возвращает memory_usage
```

<a id="sym-1999970"></a>

## base::trace_event::EstimateTreeMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 461 · function

```
size_t base::trace_event::EstimateTreeMemoryUsage(size_t size)
```

AST · строки 461–472

```
464 Операция — struct Node { raw_ptr<Node> left; raw_ptr<Node> right; raw_ptr<Node> parent; bool is_black; V value; }
471 Возвращает sizeof(Node) * size
```

<a id="sym-1999971"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 475 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::set<T,C,A> & set)
```

AST · строки 475–479

```
476 Операция — using value_type = typename std::set<T, C, A>::value_type;
477 Возвращает EstimateTreeMemoryUsage<value_type>(set.size()) + EstimateIterableMemoryUsage(set)
```

<a id="sym-1999972"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 482 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::multiset<T,C,A> & set)
```

AST · строки 482–486

```
483 Операция — using value_type = typename std::multiset<T, C, A>::value_type;
484 Возвращает EstimateTreeMemoryUsage<value_type>(set.size()) + EstimateIterableMemoryUsage(set)
```

<a id="sym-1999973"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 489 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::map<K,V,C,A> & map)
```

AST · строки 489–493

```
490 Операция — using value_type = typename std::map<K, V, C, A>::value_type;
491 Возвращает EstimateTreeMemoryUsage<value_type>(map.size()) + EstimateIterableMemoryUsage(map)
```

<a id="sym-1999974"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 496 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::multimap<K,V,C,A> & map)
```

AST · строки 496–500

```
497 Операция — using value_type = typename std::multimap<K, V, C, A>::value_type;
498 Возвращает EstimateTreeMemoryUsage<value_type>(map.size()) + EstimateIterableMemoryUsage(map)
```

<a id="sym-1999975"></a>

## base::trace_event::internal::HashMapBucketCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 512 · function

```
size_t base::trace_event::internal::HashMapBucketCountForTesting(size_t bucket_count)
```

AST · строки 512–514

```
513 Возвращает bucket_count
```

<a id="sym-1999976"></a>

## base::trace_event::internal::DoEstimateMemoryUsageForLruCache

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 517 · function

```
size_t base::trace_event::internal::DoEstimateMemoryUsageForLruCache(const LruCacheType & lru_cache)
```

AST · строки 517–520

```
518 Возвращает EstimateMemoryUsage(lru_cache.ordering_) + EstimateMemoryUsage(lru_cache.index_)
```

<a id="sym-1999977"></a>

## base::trace_event::EstimateHashMapMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 525 · function

```
size_t base::trace_event::EstimateHashMapMemoryUsage(size_t bucket_count,size_t size)
```

AST · строки 525–536

```
528 Операция — struct Node { raw_ptr<void> next; size_t hash; V value; }
533 Операция — using Bucket = void*;
534 Записывает в bucket_count значение internal::HashMapBucketCountForTesting<V>(bucket_count)
535 Возвращает sizeof(Bucket) * bucket_count + sizeof(Node) * size
```

<a id="sym-1999978"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 539 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_set<K,H,KE,A> & set)
```

AST · строки 539–544

```
540 Операция — using value_type = typename std::unordered_set<K, H, KE, A>::value_type;
541 Возвращает EstimateHashMapMemoryUsage<value_type>(set.bucket_count(), set.size()) + EstimateIterableMemoryUsage(set)
```

<a id="sym-1999979"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 547 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_multiset<K,H,KE,A> & set)
```

AST · строки 547–552

```
548 Операция — using value_type = typename std::unordered_multiset<K, H, KE, A>::value_type;
549 Возвращает EstimateHashMapMemoryUsage<value_type>(set.bucket_count(), set.size()) + EstimateIterableMemoryUsage(set)
```

<a id="sym-1999980"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 555 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_map<K,V,H,KE,A> & map)
```

AST · строки 555–560

```
556 Операция — using value_type = typename std::unordered_map<K, V, H, KE, A>::value_type;
557 Возвращает EstimateHashMapMemoryUsage<value_type>(map.bucket_count(), map.size()) + EstimateIterableMemoryUsage(map)
```

<a id="sym-1999981"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 563 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::unordered_multimap<K,V,H,KE,A> & map)
```

AST · строки 563–569

```
564 Операция — using value_type = typename std::unordered_multimap<K, V, H, KE, A>::value_type;
566 Возвращает EstimateHashMapMemoryUsage<value_type>(map.bucket_count(), map.size()) + EstimateIterableMemoryUsage(map)
```

<a id="sym-1999982"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 574 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::deque<T,A> & deque)
```

AST с фрагментами · строки 574–620

```
582 Ветка препроцессора — #if defined(_LIBCPP_VERSION)
583   Объявляет — size_t kBlockSize = 4096;
584   Объявляет — size_t kMinBlockLength = 16;
585   Ветка препроцессора — #elif defined(__GLIBCXX__)
586     Объявляет — size_t kBlockSize = 512;
587     Объявляет — size_t kMinBlockLength = 1;
588     Ветка препроцессора — #elif defined(_MSC_VER)
589       Объявляет — size_t kBlockSize = 16;
590       Объявляет — size_t kMinBlockLength = 1;
591       Ветка препроцессора — #else
592         Объявляет — size_t kBlockSize = 0;
593         Объявляет — size_t kMinBlockLength = 1;
596 Объявляет — size_t block_length = (sizeof(T) > kBlockSize) ? kMinBlockLength : kBlockSize / sizeof(T);
599 Объявляет — size_t blocks = (deque.size() + block_length - 1) / block_length;
601 Ветка препроцессора — #if defined(__GLIBCXX__)
603   Если (!blocks)
604     Записывает в blocks значение 1
607 Ветка препроцессора — #if defined(_LIBCPP_VERSION)
614   Если (!blocks && deque.begin().operator->())
615     Записывает в blocks значение 1
618 Возвращает (blocks * block_length * sizeof(T)) + EstimateIterableMemoryUsage(deque)
```

<a id="sym-1999983"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 625 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::queue<T,C> & queue)
```

AST · строки 625–627

```
626 Возвращает EstimateMemoryUsage(GetUnderlyingContainer(queue))
```

<a id="sym-1999984"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 630 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::priority_queue<T,C> & queue)
```

AST · строки 630–632

```
631 Возвращает EstimateMemoryUsage(GetUnderlyingContainer(queue))
```

<a id="sym-1999985"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 635 · function

```
size_t base::trace_event::EstimateMemoryUsage(const std::stack<T,C> & stack)
```

AST · строки 635–637

```
636 Возвращает EstimateMemoryUsage(GetUnderlyingContainer(stack))
```

<a id="sym-1999986"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 642 · function

```
size_t base::trace_event::EstimateMemoryUsage(const base::circular_deque<T> & deque)
```

AST · строки 642–644

```
643 Возвращает sizeof(T) * deque.capacity() + EstimateIterableMemoryUsage(deque)
```

<a id="sym-1999987"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 649 · function

```
size_t base::trace_event::EstimateMemoryUsage(const base::flat_set<T,C> & set)
```

AST · строки 649–652

```
650 Операция — using value_type = typename base::flat_set<T, C>::value_type;
651 Возвращает sizeof(value_type) * set.capacity() + EstimateIterableMemoryUsage(set)
```

<a id="sym-1999988"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 655 · function

```
size_t base::trace_event::EstimateMemoryUsage(const base::flat_map<K,V,C> & map)
```

AST · строки 655–658

```
656 Операция — using value_type = typename base::flat_map<K, V, C>::value_type;
657 Возвращает sizeof(value_type) * map.capacity() + EstimateIterableMemoryUsage(map)
```

<a id="sym-1999989"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 661 · function

```
size_t base::trace_event::EstimateMemoryUsage(const LRUCache<K,V,C> & lru_cache)
```

Возвращает результат internal::DoEstimateMemoryUsageForLruCache с аргументами lru_cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–663

```
662 Возвращает internal::DoEstimateMemoryUsageForLruCache(lru_cache)
```

<a id="sym-1999990"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 666 · function

```
size_t base::trace_event::EstimateMemoryUsage(const HashingLRUCache<K,V,C> & lru_cache)
```

Возвращает результат internal::DoEstimateMemoryUsageForLruCache с аргументами lru_cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–668

```
667 Возвращает internal::DoEstimateMemoryUsageForLruCache(lru_cache)
```

<a id="sym-1999991"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 671 · function

```
size_t base::trace_event::EstimateMemoryUsage(const LRUCacheSet<V,C> & lru_cache)
```

Возвращает результат internal::DoEstimateMemoryUsageForLruCache с аргументами lru_cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–673

```
672 Возвращает internal::DoEstimateMemoryUsageForLruCache(lru_cache)
```

<a id="sym-1999992"></a>

## base::trace_event::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/memory_usage_estimator.h, строка 676 · function

```
size_t base::trace_event::EstimateMemoryUsage(const HashingLRUCacheSet<V,C> & lru_cache)
```

Возвращает результат internal::DoEstimateMemoryUsageForLruCache с аргументами lru_cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает internal::DoEstimateMemoryUsageForLruCache(lru_cache)
```

<a id="sym-1999993"></a>

## base::trace_event::ProcessMemoryDump::MemoryAllocatorDumpEdge::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 51 · prototype

```
bool base::trace_event::ProcessMemoryDump::MemoryAllocatorDumpEdge::operator ==(const MemoryAllocatorDumpEdge &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999994"></a>

## base::trace_event::ProcessMemoryDump::MemoryAllocatorDumpEdge::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 52 · prototype

```
bool base::trace_event::ProcessMemoryDump::MemoryAllocatorDumpEdge::operator !=(const MemoryAllocatorDumpEdge &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1999995"></a>

## base::trace_event::ProcessMemoryDump::GetSystemPageSize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 74 · prototype

```
size_t base::trace_event::ProcessMemoryDump::GetSystemPageSize()
```

Комментарий исходника

```
Returns the number of bytes in a kernel memory page. Some platforms may
have a different value for kernel page sizes from user page sizes. It is
important to use kernel memory page sizes for resident bytes calculation.
In most cases, the two are the same.
```

<a id="sym-1999996"></a>

## base::trace_event::ProcessMemoryDump::CountResidentBytes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 80 · prototype

```
absl::optional<size_t> base::trace_event::ProcessMemoryDump::CountResidentBytes(void * start_address,size_t mapped_size)
```

Комментарий исходника

```
Returns the total bytes resident for a virtual address range, with given
|start_address| and |mapped_size|. |mapped_size| is specified in bytes. The
value returned is valid only if the given range is currently mmapped by the
process. The |start_address| must be page-aligned.
```

<a id="sym-1999997"></a>

## base::trace_event::ProcessMemoryDump::CountResidentBytesInSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 85 · prototype

```
absl::optional<size_t> base::trace_event::ProcessMemoryDump::CountResidentBytesInSharedMemory(void * start_address,size_t mapped_size)
```

Комментарий исходника

```
The same as above, but the given mapped range should belong to the
shared_memory's mapped region.
```

<a id="sym-1999998"></a>

## base::trace_event::ProcessMemoryDump::ProcessMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 90 · prototype

```
base::trace_event::ProcessMemoryDump::ProcessMemoryDump(const MemoryDumpArgs & dump_args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1999999"></a>

## base::trace_event::ProcessMemoryDump::ProcessMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 91 · prototype

```
base::trace_event::ProcessMemoryDump::ProcessMemoryDump(ProcessMemoryDump &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000000"></a>

## base::trace_event::ProcessMemoryDump::ProcessMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 93 · prototype

```
base::trace_event::ProcessMemoryDump::ProcessMemoryDump(const ProcessMemoryDump &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

