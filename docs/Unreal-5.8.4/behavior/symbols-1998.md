# Записи 1997001–1998000

[По модулям](README.md) · [Предыдущий том](symbols-1997.md) · [Следующий том](symbols-1999.md)

<a id="sym-1997001"></a>

## base::internal::test::QueueAndRunTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 156 · prototype

```
RegisteredTaskSource base::internal::test::QueueAndRunTaskSource(TaskTracker * task_tracker,scoped_refptr<TaskSource> task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997002"></a>

## base::internal::test::ShutdownTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 161 · prototype

```
void base::internal::test::ShutdownTaskTracker(TaskTracker * task_tracker)
```

Комментарий исходника

```
Calls StartShutdown() and CompleteShutdown() on |task_tracker|.
```

<a id="sym-1997003"></a>

## base::internal::ThreadGroup::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 38 · prototype

```
base::internal::ThreadGroup::Delegate::~Delegate()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997004"></a>

## base::internal::ThreadGroup::Delegate::GetThreadGroupForTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 43 · prototype

```
ThreadGroup * base::internal::ThreadGroup::Delegate::GetThreadGroupForTraits(const TaskTraits & traits)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997005"></a>

## base::internal::ThreadGroup::ThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 55 · prototype

```
base::internal::ThreadGroup::ThreadGroup(const ThreadGroup &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997006"></a>

## base::internal::ThreadGroup::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 56 · prototype

```
ThreadGroup & base::internal::ThreadGroup::operator =(const ThreadGroup &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997007"></a>

## base::internal::ThreadGroup::~ThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 57 · prototype

```
base::internal::ThreadGroup::~ThreadGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997008"></a>

## base::internal::ThreadGroup::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 60 · prototype

```
void base::internal::ThreadGroup::BindToCurrentThread()
```

Комментарий исходника

```
Registers the thread group in TLS.
```

<a id="sym-1997009"></a>

## base::internal::ThreadGroup::UnbindFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 63 · prototype

```
void base::internal::ThreadGroup::UnbindFromCurrentThread()
```

Комментарий исходника

```
Resets the thread group in TLS.
```

<a id="sym-1997010"></a>

## base::internal::ThreadGroup::IsBoundToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 66 · prototype

```
bool base::internal::ThreadGroup::IsBoundToCurrentThread() const
```

Комментарий исходника

```
Returns true if the thread group is registered in TLS.
```

<a id="sym-1997011"></a>

## base::internal::ThreadGroup::RemoveTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 72 · prototype

```
RegisteredTaskSource base::internal::ThreadGroup::RemoveTaskSource(const TaskSource & task_source)
```

Комментарий исходника

```
Removes |task_source| from |priority_queue_|. Returns a
RegisteredTaskSource that evaluats to true if successful, or false if
|task_source| is not currently in |priority_queue_|, such as when a worker
is running a task from it.
```

<a id="sym-1997012"></a>

## base::internal::ThreadGroup::UpdateSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 79 · prototype

```
void base::internal::ThreadGroup::UpdateSortKey(TaskSource::Transaction transaction)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997013"></a>

## base::internal::ThreadGroup::PushTaskSourceAndWakeUpWorkers

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 86 · prototype

```
void base::internal::ThreadGroup::PushTaskSourceAndWakeUpWorkers(TransactionWithRegisteredTaskSource transaction_with_task_source)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997014"></a>

## base::internal::ThreadGroup::InvalidateAndHandoffAllTaskSourcesToOtherThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 96 · prototype

```
void base::internal::ThreadGroup::InvalidateAndHandoffAllTaskSourcesToOtherThreadGroup(ThreadGroup * destination_thread_group)
```

Комментарий исходника

```
Removes all task sources from this ThreadGroup's PriorityQueue and enqueues
them in another |destination_thread_group|. After this method is called,
any task sources posted to this ThreadGroup will be forwarded to
|destination_thread_group|.

TODO(crbug.com/756547): Remove this method once the UseNativeThreadPool
experiment is complete.
```

<a id="sym-1997015"></a>

## base::internal::ThreadGroup::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 104 · prototype

```
bool base::internal::ThreadGroup::ShouldYield(TaskSourceSortKey sort_key)
```

Комментарий исходника

```
Returns true if a task with |sort_key| running in this thread group should
return ASAP, either because its priority is not allowed to run or because
work of higher priority is pending. Thread-safe but may return an outdated
result (if a task unnecessarily yields due to this, it will simply be
re-scheduled).
```

<a id="sym-1997016"></a>

## base::internal::ThreadGroup::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 112 · prototype

```
void base::internal::ThreadGroup::JoinForTesting()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997017"></a>

## base::internal::ThreadGroup::GetMaxConcurrentNonBlockedTasksDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 118 · prototype

```
size_t base::internal::ThreadGroup::GetMaxConcurrentNonBlockedTasksDeprecated() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997018"></a>

## base::internal::ThreadGroup::DidUpdateCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 122 · prototype

```
void base::internal::ThreadGroup::DidUpdateCanRunPolicy()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997019"></a>

## base::internal::ThreadGroup::OnShutdownStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 124 · prototype

```
void base::internal::ThreadGroup::OnShutdownStarted()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997020"></a>

## base::internal::ThreadGroup::CurrentThreadHasGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 128 · prototype

```
bool base::internal::ThreadGroup::CurrentThreadHasGroup()
```

Комментарий исходника

```
Returns true if a thread group is registered in TLS. Used by diagnostic
code to check whether it's inside a ThreadPool task.
```

<a id="sym-1997021"></a>

## base::internal::ThreadGroup::BaseScopedCommandsExecutor::BaseScopedCommandsExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 136 · prototype

```
base::internal::ThreadGroup::BaseScopedCommandsExecutor::BaseScopedCommandsExecutor(const BaseScopedCommandsExecutor &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997022"></a>

## base::internal::ThreadGroup::BaseScopedCommandsExecutor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 137 · prototype

```
BaseScopedCommandsExecutor & base::internal::ThreadGroup::BaseScopedCommandsExecutor::operator =(const BaseScopedCommandsExecutor &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997023"></a>

## base::internal::ThreadGroup::BaseScopedCommandsExecutor::ScheduleReleaseTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 140 · prototype

```
void base::internal::ThreadGroup::BaseScopedCommandsExecutor::ScheduleReleaseTaskSource(RegisteredTaskSource task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997024"></a>

## base::internal::ThreadGroup::BaseScopedCommandsExecutor::BaseScopedCommandsExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 143 · prototype

```
base::internal::ThreadGroup::BaseScopedCommandsExecutor::BaseScopedCommandsExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997025"></a>

## base::internal::ThreadGroup::BaseScopedCommandsExecutor::~BaseScopedCommandsExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 144 · prototype

```
base::internal::ThreadGroup::BaseScopedCommandsExecutor::~BaseScopedCommandsExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997026"></a>

## base::internal::ThreadGroup::ScopedReenqueueExecutor::ScopedReenqueueExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 154 · prototype

```
base::internal::ThreadGroup::ScopedReenqueueExecutor::ScopedReenqueueExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997027"></a>

## base::internal::ThreadGroup::ScopedReenqueueExecutor::ScopedReenqueueExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 155 · prototype

```
base::internal::ThreadGroup::ScopedReenqueueExecutor::ScopedReenqueueExecutor(const ScopedReenqueueExecutor &)
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997028"></a>

## base::internal::ThreadGroup::ScopedReenqueueExecutor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 156 · prototype

```
ScopedReenqueueExecutor & base::internal::ThreadGroup::ScopedReenqueueExecutor::operator =(const ScopedReenqueueExecutor &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997029"></a>

## base::internal::ThreadGroup::ScopedReenqueueExecutor::~ScopedReenqueueExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 157 · prototype

```
base::internal::ThreadGroup::ScopedReenqueueExecutor::~ScopedReenqueueExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997030"></a>

## base::internal::ThreadGroup::ScopedReenqueueExecutor::SchedulePushTaskSourceAndWakeUpWorkers

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 161 · prototype

```
void base::internal::ThreadGroup::ScopedReenqueueExecutor::SchedulePushTaskSourceAndWakeUpWorkers(TransactionWithRegisteredTaskSource transaction_with_task_source,ThreadGroup * destination_thread_group)
```

Комментарий исходника

```
A TransactionWithRegisteredTaskSource and the ThreadGroup in which it
should be enqueued.
```

<a id="sym-1997031"></a>

## base::internal::ThreadGroup::ThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 180 · prototype

```
base::internal::ThreadGroup::ThreadGroup(TrackedRef<TaskTracker> task_tracker,TrackedRef<Delegate> delegate,ThreadGroup * predecessor_thread_group=nullptr)
```

Комментарий исходника

```
|predecessor_thread_group| is a ThreadGroup whose lock can be acquired
before the constructed ThreadGroup's lock. This is necessary to move all
task sources from |predecessor_thread_group| to the constructed ThreadGroup
and support the UseNativeThreadPool experiment.

TODO(crbug.com/756547): Remove |predecessor_thread_group| once the
experiment is complete.
```

<a id="sym-1997032"></a>

## base::internal::ThreadGroup::GetScopedWindowsThreadEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 186 · prototype

```
std::unique_ptr<win::ScopedWindowsThreadEnvironment> base::internal::ThreadGroup::GetScopedWindowsThreadEnvironment(WorkerEnvironment environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997033"></a>

## base::internal::ThreadGroup::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 192 · prototype

```
void base::internal::ThreadGroup::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997034"></a>

## base::internal::ThreadGroup::GetNumAdditionalWorkersForBestEffortTaskSourcesLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 196 · prototype

```
size_t base::internal::ThreadGroup::GetNumAdditionalWorkersForBestEffortTaskSourcesLockRequired() const
```

Комментарий исходника

```
Returns the number of workers required of workers to run all queued
BEST_EFFORT task sources allowed to run by the current CanRunPolicy.
```

<a id="sym-1997035"></a>

## base::internal::ThreadGroup::GetNumAdditionalWorkersForForegroundTaskSourcesLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 202 · prototype

```
size_t base::internal::ThreadGroup::GetNumAdditionalWorkersForForegroundTaskSourcesLockRequired() const
```

Комментарий исходника

```
Returns the number of workers required to run all queued
USER_VISIBLE/USER_BLOCKING task sources allowed to run by the current
CanRunPolicy.
```

<a id="sym-1997036"></a>

## base::internal::ThreadGroup::EnsureEnoughWorkersLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 208 · prototype

```
void base::internal::ThreadGroup::EnsureEnoughWorkersLockRequired(BaseScopedCommandsExecutor * executor)
```

Комментарий исходника

```
Ensures that there are enough workers to run queued task sources.
|executor| is forwarded from the one received in
PushTaskSourceAndWakeUpWorkersImpl()
```

<a id="sym-1997037"></a>

## base::internal::ThreadGroup::ReEnqueueTaskSourceLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 213 · prototype

```
void base::internal::ThreadGroup::ReEnqueueTaskSourceLockRequired(BaseScopedCommandsExecutor * workers_executor,ScopedReenqueueExecutor * reenqueue_executor,TransactionWithRegisteredTaskSource transaction_with_task_source)
```

Комментарий исходника

```
Reenqueues a |transaction_with_task_source| from which a Task just ran in
the current ThreadGroup into the appropriate ThreadGroup.
```

<a id="sym-1997038"></a>

## base::internal::ThreadGroup::TakeRegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 223 · prototype

```
RegisteredTaskSource base::internal::ThreadGroup::TakeRegisteredTaskSource(BaseScopedCommandsExecutor * executor)
```

Комментарий исходника

```
Returns the next task source from |priority_queue_| if permitted to run and
pops |priority_queue_| if the task source returned no longer needs to be
queued (reached its maximum concurrency). Otherwise returns nullptr and
pops |priority_queue_| so this can be called again.
```

<a id="sym-1997039"></a>

## base::internal::ThreadGroup::UpdateSortKeyImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 227 · prototype

```
void base::internal::ThreadGroup::UpdateSortKeyImpl(BaseScopedCommandsExecutor * executor,TaskSource::Transaction transaction)
```

Комментарий исходника

```
Must be invoked by implementations of the corresponding non-Impl() methods.
```

<a id="sym-1997040"></a>

## base::internal::ThreadGroup::PushTaskSourceAndWakeUpWorkersImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 229 · prototype

```
void base::internal::ThreadGroup::PushTaskSourceAndWakeUpWorkersImpl(BaseScopedCommandsExecutor * executor,TransactionWithRegisteredTaskSource transaction_with_task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997041"></a>

## base::internal::ThreadGroup::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 239 · function

```
bool disable_fair_scheduling_ base::internal::ThreadGroup::GUARDED_BY(lock_)
```

Текст тела в диапазоне Ctags · строки 239–239

```
239 Строка реализации — false
```

<a id="sym-1997042"></a>

## base::internal::ThreadGroup::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 242 · prototype

```
PriorityQueue priority_queue_ base::internal::ThreadGroup::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
PriorityQueue from which all threads of this ThreadGroup get work.
```

<a id="sym-1997043"></a>

## base::internal::ThreadGroup::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group.h, строка 261 · function

```
std::atomic<YieldSortKey> max_allowed_sort_key_ base::internal::ThreadGroup::GUARDED_BY(lock_)
```

Текст тела в диапазоне Ctags · строки 261–262

```
262 Строка реализации — kMaxYieldSortKey
```

<a id="sym-1997044"></a>

## base::internal::ThreadGroupImpl::ThreadGroupImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 58 · prototype

```
base::internal::ThreadGroupImpl::ThreadGroupImpl(StringPiece histogram_label,StringPiece thread_group_label,ThreadType thread_type_hint,TrackedRef<TaskTracker> task_tracker,TrackedRef<Delegate> delegate)
```

Комментарий исходника

```
Constructs a group without workers.

|histogram_label| is used to label the thread group's histograms as
"ThreadPool." + histogram_name + "." + |histogram_label| + extra suffixes.
It must not be empty. |thread group_label| is used to label the thread
group's threads, it must not be empty. |thread_type_hint| is the preferred
thread type; the actual thread type depends on shutdown state and platform
capabilities. |task_tracker| keeps track of tasks.
```

<a id="sym-1997045"></a>

## base::internal::ThreadGroupImpl::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 80 · prototype

```
void base::internal::ThreadGroupImpl::Start(size_t max_tasks,size_t max_best_effort_tasks,TimeDelta suggested_reclaim_time,scoped_refptr<SingleThreadTaskRunner> service_thread_task_runner,WorkerThreadObserver * worker_thread_observer,WorkerEnvironment worker_environment,bool synchronous_thread_start_for_testing=false,absl::optional<TimeDelta> may_block_threshold=absl::optional<TimeDelta> ())
```

Комментарий исходника

```
Creates threads, allowing existing and future tasks to run. The thread
group runs at most |max_tasks| / `max_best_effort_tasks` unblocked task
with any / BEST_EFFORT priority concurrently. It reclaims unused threads
after `suggested_reclaim_time`. It uses `service_thread_task_runner` to
monitor for blocked tasks, `service_thread_task_runner` is used to setup
FileDescriptorWatcher on worker threads. It must refer to a Thread with
MessagePumpType::IO. If specified, it notifies |worker_thread_observer|
when a worker enters and exits its main function (the observer must not be
destroyed before JoinForTesting() has returned). |worker_environment|
specifies the environment in which tasks are executed.
|may_block_threshold| is the timeout after which a task in a MAY_BLOCK
ScopedBlockingCall is considered blocked (the thread group will choose an
appropriate value if none is specified).
`synchronous_thread_start_for_testing` is true if this ThreadGroupImpl
should synchronously wait for OnMainEntry() after starting each worker. Can
only be called once. CHECKs on failure.
```

<a id="sym-1997046"></a>

## base::internal::ThreadGroupImpl::ThreadGroupImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 90 · prototype

```
base::internal::ThreadGroupImpl::ThreadGroupImpl(const ThreadGroupImpl &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997047"></a>

## base::internal::ThreadGroupImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 91 · prototype

```
ThreadGroupImpl & base::internal::ThreadGroupImpl::operator =(const ThreadGroupImpl &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997048"></a>

## base::internal::ThreadGroupImpl::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 98 · prototype

```
void base::internal::ThreadGroupImpl::JoinForTesting()
```

Комментарий исходника

```
ThreadGroup:
```

<a id="sym-1997049"></a>

## base::internal::ThreadGroupImpl::GetMaxConcurrentNonBlockedTasksDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 99 · prototype

```
size_t base::internal::ThreadGroupImpl::GetMaxConcurrentNonBlockedTasksDeprecated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997050"></a>

## base::internal::ThreadGroupImpl::DidUpdateCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 100 · prototype

```
void base::internal::ThreadGroupImpl::DidUpdateCanRunPolicy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997051"></a>

## base::internal::ThreadGroupImpl::OnShutdownStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 101 · prototype

```
void base::internal::ThreadGroupImpl::OnShutdownStarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997052"></a>

## base::internal::ThreadGroupImpl::WaitForWorkersIdleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 109 · prototype

```
void base::internal::ThreadGroupImpl::WaitForWorkersIdleForTesting(size_t n)
```

Комментарий исходника

```
Waits until at least |n| workers are idle. Note that while workers are
disallowed from cleaning up during this call: tests using a custom
|suggested_reclaim_time_| need to be careful to invoke this swiftly after
unblocking the waited upon workers as: if a worker is already detached by
the time this is invoked, it will never make it onto the idle stack and
this call will hang.
```

<a id="sym-1997053"></a>

## base::internal::ThreadGroupImpl::WaitForWorkersIdleLockRequiredForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 112 · prototype

```
void base::internal::ThreadGroupImpl::WaitForWorkersIdleLockRequiredForTesting(size_t n)
```

Комментарий исходника

```
Waits until at least |n| workers are idle.
```

<a id="sym-1997054"></a>

## base::internal::ThreadGroupImpl::WaitForAllWorkersIdleForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 116 · prototype

```
void base::internal::ThreadGroupImpl::WaitForAllWorkersIdleForTesting()
```

Комментарий исходника

```
Waits until all workers are idle.
```

<a id="sym-1997055"></a>

## base::internal::ThreadGroupImpl::WaitForWorkersCleanedUpForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 121 · prototype

```
void base::internal::ThreadGroupImpl::WaitForWorkersCleanedUpForTesting(size_t n)
```

Комментарий исходника

```
Waits until |n| workers have cleaned up (went through
WorkerThreadDelegateImpl::OnMainExit()) since the last call to
WaitForWorkersCleanedUpForTesting() (or Start() if that wasn't called yet).
```

<a id="sym-1997056"></a>

## base::internal::ThreadGroupImpl::NumberOfWorkersForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 124 · prototype

```
size_t base::internal::ThreadGroupImpl::NumberOfWorkersForTesting() const
```

Комментарий исходника

```
Returns the number of workers in this thread group.
```

<a id="sym-1997057"></a>

## base::internal::ThreadGroupImpl::GetMaxTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 127 · prototype

```
size_t base::internal::ThreadGroupImpl::GetMaxTasksForTesting() const
```

Комментарий исходника

```
Returns |max_tasks_|/|max_best_effort_tasks_|.
```

<a id="sym-1997058"></a>

## base::internal::ThreadGroupImpl::GetMaxBestEffortTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 128 · prototype

```
size_t base::internal::ThreadGroupImpl::GetMaxBestEffortTasksForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997059"></a>

## base::internal::ThreadGroupImpl::NumberOfIdleWorkersForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 131 · prototype

```
size_t base::internal::ThreadGroupImpl::NumberOfIdleWorkersForTesting() const
```

Комментарий исходника

```
Returns the number of workers that are idle (i.e. not running tasks).
```

<a id="sym-1997060"></a>

## base::internal::ThreadGroupImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 141 · prototype

```
base::internal::ThreadGroupImpl::FRIEND_TEST_ALL_PREFIXES(ThreadGroupImplBlockingTest,ThreadBlockUnblockPremature)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997061"></a>

## base::internal::ThreadGroupImpl::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 143 · prototype

```
base::internal::ThreadGroupImpl::FRIEND_TEST_ALL_PREFIXES(ThreadGroupImplBlockingTest,ThreadBlockUnblockPrematureBestEffort)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997062"></a>

## base::internal::ThreadGroupImpl::UpdateSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 147 · prototype

```
void base::internal::ThreadGroupImpl::UpdateSortKey(TaskSource::Transaction transaction)
```

Комментарий исходника

```
ThreadGroup:
```

<a id="sym-1997063"></a>

## base::internal::ThreadGroupImpl::PushTaskSourceAndWakeUpWorkers

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 148 · prototype

```
void base::internal::ThreadGroupImpl::PushTaskSourceAndWakeUpWorkers(TransactionWithRegisteredTaskSource transaction_with_task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997064"></a>

## base::internal::ThreadGroupImpl::EnsureEnoughWorkersLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 151 · prototype

```
void base::internal::ThreadGroupImpl::EnsureEnoughWorkersLockRequired(BaseScopedCommandsExecutor * executor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997065"></a>

## base::internal::ThreadGroupImpl::MaintainAtLeastOneIdleWorkerLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 156 · prototype

```
void base::internal::ThreadGroupImpl::MaintainAtLeastOneIdleWorkerLockRequired(ScopedCommandsExecutor * executor)
```

Комментарий исходника

```
Creates a worker and schedules its start, if needed, to maintain one idle
worker, |max_tasks_| permitting.
```

<a id="sym-1997066"></a>

## base::internal::ThreadGroupImpl::CanWorkerCleanupForTestingLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 160 · prototype

```
bool base::internal::ThreadGroupImpl::CanWorkerCleanupForTestingLockRequired()
```

Комментарий исходника

```
Returns true if worker cleanup is permitted.
```

<a id="sym-1997067"></a>

## base::internal::ThreadGroupImpl::CreateAndRegisterWorkerLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 164 · prototype

```
scoped_refptr<WorkerThread> base::internal::ThreadGroupImpl::CreateAndRegisterWorkerLockRequired(ScopedCommandsExecutor * executor)
```

Комментарий исходника

```
Creates a worker, adds it to the thread group, schedules its start and
returns it. Cannot be called before Start().
```

<a id="sym-1997068"></a>

## base::internal::ThreadGroupImpl::GetNumAwakeWorkersLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 168 · prototype

```
size_t base::internal::ThreadGroupImpl::GetNumAwakeWorkersLockRequired() const
```

Комментарий исходника

```
Returns the number of workers that are awake (i.e. not on the idle stack).
```

<a id="sym-1997069"></a>

## base::internal::ThreadGroupImpl::GetDesiredNumAwakeWorkersLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 172 · prototype

```
size_t base::internal::ThreadGroupImpl::GetDesiredNumAwakeWorkersLockRequired() const
```

Комментарий исходника

```
Returns the desired number of awake workers, given current workload and
concurrency limits.
```

<a id="sym-1997070"></a>

## base::internal::ThreadGroupImpl::AdjustMaxTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 178 · prototype

```
void base::internal::ThreadGroupImpl::AdjustMaxTasks()
```

Комментарий исходника

```
Examines the list of WorkerThreads and increments |max_tasks_| for each
worker that has been within the scope of a MAY_BLOCK ScopedBlockingCall for
more than BlockedThreshold(). Reschedules a call if necessary.
```

<a id="sym-1997071"></a>

## base::internal::ThreadGroupImpl::may_block_threshold_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 182 · function

```
TimeDelta base::internal::ThreadGroupImpl::may_block_threshold_for_testing() const
```

AST · строки 182–184

```
183 Возвращает after_start().may_block_threshold
```

<a id="sym-1997072"></a>

## base::internal::ThreadGroupImpl::blocked_workers_poll_period_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 189 · function

```
TimeDelta base::internal::ThreadGroupImpl::blocked_workers_poll_period_for_testing() const
```

AST · строки 189–191

```
190 Возвращает after_start().blocked_workers_poll_period
```

<a id="sym-1997073"></a>

## base::internal::ThreadGroupImpl::ScheduleAdjustMaxTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 195 · prototype

```
void base::internal::ThreadGroupImpl::ScheduleAdjustMaxTasks()
```

Комментарий исходника

```
Starts calling AdjustMaxTasks() periodically on
|service_thread_task_runner_|.
```

<a id="sym-1997074"></a>

## base::internal::ThreadGroupImpl::MaybeScheduleAdjustMaxTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 198 · prototype

```
void base::internal::ThreadGroupImpl::MaybeScheduleAdjustMaxTasksLockRequired(ScopedCommandsExecutor * executor)
```

Комментарий исходника

```
Schedules AdjustMaxTasks() through |executor| if required.
```

<a id="sym-1997075"></a>

## base::internal::ThreadGroupImpl::ShouldPeriodicallyAdjustMaxTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 203 · prototype

```
bool base::internal::ThreadGroupImpl::ShouldPeriodicallyAdjustMaxTasksLockRequired()
```

Комментарий исходника

```
Returns true if AdjustMaxTasks() should periodically be called on
|service_thread_task_runner_|.
```

<a id="sym-1997076"></a>

## base::internal::ThreadGroupImpl::UpdateMinAllowedPriorityLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 209 · prototype

```
void base::internal::ThreadGroupImpl::UpdateMinAllowedPriorityLockRequired()
```

Комментарий исходника

```
Updates the minimum priority allowed to run below which tasks should yield.
This should be called whenever |num_running_tasks_| or |max_tasks| changes,
or when a new task is added to |priority_queue_|.
```

<a id="sym-1997077"></a>

## base::internal::ThreadGroupImpl::IsOnIdleStackLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 211 · prototype

```
bool base::internal::ThreadGroupImpl::IsOnIdleStackLockRequired(WorkerThread * worker) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997078"></a>

## base::internal::ThreadGroupImpl::DecrementTasksRunningLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 216 · prototype

```
void base::internal::ThreadGroupImpl::DecrementTasksRunningLockRequired(TaskPriority priority)
```

Комментарий исходника

```
Increments/decrements the number of tasks of |priority| that are currently
running in this thread group. Must be invoked before/after running a task.
```

<a id="sym-1997079"></a>

## base::internal::ThreadGroupImpl::IncrementTasksRunningLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 218 · prototype

```
void base::internal::ThreadGroupImpl::IncrementTasksRunningLockRequired(TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997080"></a>

## base::internal::ThreadGroupImpl::DecrementMaxTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 223 · prototype

```
void base::internal::ThreadGroupImpl::DecrementMaxTasksLockRequired()
```

Комментарий исходника

```
Increments/decrements the number of [best effort] tasks that can run in
this thread group.
```

<a id="sym-1997081"></a>

## base::internal::ThreadGroupImpl::IncrementMaxTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 224 · prototype

```
void base::internal::ThreadGroupImpl::IncrementMaxTasksLockRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997082"></a>

## base::internal::ThreadGroupImpl::DecrementMaxBestEffortTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 225 · prototype

```
void base::internal::ThreadGroupImpl::DecrementMaxBestEffortTasksLockRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997083"></a>

## base::internal::ThreadGroupImpl::IncrementMaxBestEffortTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 227 · prototype

```
void base::internal::ThreadGroupImpl::IncrementMaxBestEffortTasksLockRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997084"></a>

## base::internal::ThreadGroupImpl::InitializedInStart::InitializedInStart

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 232 · prototype

```
base::internal::ThreadGroupImpl::InitializedInStart::InitializedInStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997085"></a>

## base::internal::ThreadGroupImpl::InitializedInStart::~InitializedInStart

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 233 · prototype

```
base::internal::ThreadGroupImpl::InitializedInStart::~InitializedInStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997086"></a>

## base::internal::ThreadGroupImpl::in_start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 264 · function

```
InitializedInStart & base::internal::ThreadGroupImpl::in_start()
```

Границы Ctags · строки 264–269

```
265 Ветка препроцессора — #if DCHECK_IS_ON()
266   Вызывает DCHECK(!initialized_in_start_.initialized)
268 Возвращает initialized_in_start_
```

<a id="sym-1997087"></a>

## base::internal::ThreadGroupImpl::after_start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 270 · function

```
const InitializedInStart & base::internal::ThreadGroupImpl::after_start() const
```

Границы Ctags · строки 270–275

```
271 Ветка препроцессора — #if DCHECK_IS_ON()
272   Вызывает DCHECK(initialized_in_start_.initialized)
274 Возвращает initialized_in_start_
```

<a id="sym-1997088"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 281 · prototype

```
std::vector<scoped_refptr<WorkerThread>> workers_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
All workers owned by this thread group.
```

<a id="sym-1997089"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 283 · prototype

```
bool shutdown_started_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1997090"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 287 · prototype

```
size_t max_tasks_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997091"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 288 · prototype

```
size_t max_best_effort_tasks_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997092"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 292 · prototype

```
size_t num_running_tasks_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997093"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 293 · prototype

```
size_t num_running_best_effort_tasks_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997094"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 298 · prototype

```
int num_unresolved_may_block_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997095"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 299 · prototype

```
int num_unresolved_best_effort_may_block_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997096"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 306 · prototype

```
WorkerThreadStack idle_workers_stack_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Stack of idle workers. Initially, all workers are on this stack. A worker
is removed from the stack before its WakeUp() function is called and when
it receives work from GetWork() (a worker calls GetWork() when its sleep
timeout expires, even if its WakeUp() method hasn't been called). A worker
is pushed on this stack when it receives nullptr from GetWork().
```

<a id="sym-1997097"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 310 · prototype

```
std::unique_ptr<ConditionVariable> idle_workers_stack_cv_for_testing_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1997098"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 313 · prototype

```
bool adjust_max_tasks_posted_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Whether an AdjustMaxTasks() task was posted to the service thread.
```

<a id="sym-1997099"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 316 · prototype

```
bool worker_cleanup_disallowed_for_testing_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Indicates to the delegates that workers are not permitted to cleanup.
```

<a id="sym-1997100"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 325 · prototype

```
size_t num_workers_cleaned_up_for_testing_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997101"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 327 · prototype

```
bool some_workers_cleaned_up_for_testing_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1997102"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 333 · prototype

```
std::unique_ptr<ConditionVariable> num_workers_cleaned_up_for_testing_cv_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1997103"></a>

## base::internal::ThreadGroupImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_impl.h, строка 336 · prototype

```
bool join_for_testing_started_ base::internal::ThreadGroupImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Set at the start of JoinForTesting().
```

<a id="sym-1997104"></a>

## base::internal::ThreadGroupNative::ThreadGroupNative

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 18 · prototype

```
base::internal::ThreadGroupNative::ThreadGroupNative(const ThreadGroupNative &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997105"></a>

## base::internal::ThreadGroupNative::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 19 · prototype

```
ThreadGroupNative & base::internal::ThreadGroupNative::operator =(const ThreadGroupNative &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997106"></a>

## base::internal::ThreadGroupNative::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 27 · prototype

```
void base::internal::ThreadGroupNative::Start(WorkerEnvironment worker_environment=WorkerEnvironment::NONE)
```

Комментарий исходника

```
Starts the thread group and allows tasks to begin running.
```

<a id="sym-1997107"></a>

## base::internal::ThreadGroupNative::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 30 · prototype

```
void base::internal::ThreadGroupNative::JoinForTesting()
```

Комментарий исходника

```
ThreadGroup:
```

<a id="sym-1997108"></a>

## base::internal::ThreadGroupNative::GetMaxConcurrentNonBlockedTasksDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 31 · prototype

```
size_t base::internal::ThreadGroupNative::GetMaxConcurrentNonBlockedTasksDeprecated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997109"></a>

## base::internal::ThreadGroupNative::DidUpdateCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 32 · prototype

```
void base::internal::ThreadGroupNative::DidUpdateCanRunPolicy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997110"></a>

## base::internal::ThreadGroupNative::OnShutdownStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 33 · prototype

```
void base::internal::ThreadGroupNative::OnShutdownStarted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997111"></a>

## base::internal::ThreadGroupNative::ThreadGroupNative

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 36 · prototype

```
base::internal::ThreadGroupNative::ThreadGroupNative(TrackedRef<TaskTracker> task_tracker,TrackedRef<Delegate> delegate,ThreadGroup * predecessor_thread_group)
```

Вхождение вызова · строки 36–38

```
36 В теле другой функции вызывается ThreadGroupNative(TrackedRef<TaskTracker> task_tracker, TrackedRef<Delegate> delegate, ThreadGroup* predecessor_thread_group). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997112"></a>

## base::internal::ThreadGroupNative::RunNextTaskSourceImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 42 · prototype

```
void base::internal::ThreadGroupNative::RunNextTaskSourceImpl()
```

Комментарий исходника

```
Runs a task off the next task source on the |priority_queue_|. Called by
callbacks posted to platform native thread pools.
```

<a id="sym-1997113"></a>

## base::internal::ThreadGroupNative::JoinImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 44 · prototype

```
void base::internal::ThreadGroupNative::JoinImpl()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997114"></a>

## base::internal::ThreadGroupNative::StartImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 45 · prototype

```
void base::internal::ThreadGroupNative::StartImpl()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997115"></a>

## base::internal::ThreadGroupNative::SubmitWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 46 · prototype

```
void base::internal::ThreadGroupNative::SubmitWork()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997116"></a>

## base::internal::ThreadGroupNative::UpdateSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 55 · prototype

```
void base::internal::ThreadGroupNative::UpdateSortKey(TaskSource::Transaction transaction)
```

Комментарий исходника

```
ThreadGroup:
```

<a id="sym-1997117"></a>

## base::internal::ThreadGroupNative::PushTaskSourceAndWakeUpWorkers

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 56 · prototype

```
void base::internal::ThreadGroupNative::PushTaskSourceAndWakeUpWorkers(TransactionWithRegisteredTaskSource transaction_with_task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997118"></a>

## base::internal::ThreadGroupNative::EnsureEnoughWorkersLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 59 · prototype

```
void base::internal::ThreadGroupNative::EnsureEnoughWorkersLockRequired(BaseScopedCommandsExecutor * executor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997119"></a>

## base::internal::ThreadGroupNative::UpdateMinAllowedPriorityLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 64 · prototype

```
void base::internal::ThreadGroupNative::UpdateMinAllowedPriorityLockRequired()
```

Комментарий исходника

```
Updates the minimum priority allowed to run below which tasks should yield,
based on task sources in |priority_queue_|.
```

<a id="sym-1997120"></a>

## base::internal::ThreadGroupNative::GetWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 68 · prototype

```
RegisteredTaskSource base::internal::ThreadGroupNative::GetWork()
```

Комментарий исходника

```
Returns the top TaskSource off the |priority_queue_|. Returns nullptr
if the |priority_queue_| is empty.
```

<a id="sym-1997121"></a>

## base::internal::ThreadGroupNative::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 71 · prototype

```
bool started_ base::internal::ThreadGroupNative::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Indicates whether the thread group has been started yet.
```

<a id="sym-1997122"></a>

## base::internal::ThreadGroupNative::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native.h, строка 75 · prototype

```
size_t num_pending_threadpool_work_ base::internal::ThreadGroupNative::GUARDED_BY(lock_)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997123"></a>

## base::internal::ThreadGroupNativeMac::ThreadGroupNativeMac

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 31 · prototype

```
base::internal::ThreadGroupNativeMac::ThreadGroupNativeMac(ThreadType thread_type_hint,scoped_refptr<SingleThreadTaskRunner> io_thread_task_runner,TrackedRef<TaskTracker> task_tracker,TrackedRef<Delegate> delegate,ThreadGroup * predecessor_thread_group=nullptr)
```

Комментарий исходника

```
`io_thread_task_runner` is used to setup FileDescriptorWatcher on worker
threads. `io_thread_task_runner` must refer to a Thread with
MessgaePumpType::IO
```

<a id="sym-1997124"></a>

## base::internal::ThreadGroupNativeMac::ThreadGroupNativeMac

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 38 · prototype

```
base::internal::ThreadGroupNativeMac::ThreadGroupNativeMac(const ThreadGroupNativeMac &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997125"></a>

## base::internal::ThreadGroupNativeMac::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 39 · prototype

```
ThreadGroupNativeMac & base::internal::ThreadGroupNativeMac::operator =(const ThreadGroupNativeMac &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997126"></a>

## base::internal::ThreadGroupNativeMac::JoinImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 44 · prototype

```
void base::internal::ThreadGroupNativeMac::JoinImpl()
```

Комментарий исходника

```
ThreadGroupNative:
```

<a id="sym-1997127"></a>

## base::internal::ThreadGroupNativeMac::StartImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 45 · prototype

```
void base::internal::ThreadGroupNativeMac::StartImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997128"></a>

## base::internal::ThreadGroupNativeMac::SubmitWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_mac.h, строка 46 · prototype

```
void base::internal::ThreadGroupNativeMac::SubmitWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997129"></a>

## base::internal::ThreadGroupNativeWin::ThreadGroupNativeWin

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 29 · prototype

```
base::internal::ThreadGroupNativeWin::ThreadGroupNativeWin(TrackedRef<TaskTracker> task_tracker,TrackedRef<Delegate> delegate,ThreadGroup * predecessor_thread_group=nullptr)
```

Вхождение вызова · строки 29–31

```
29 В теле другой функции вызывается ThreadGroupNativeWin(TrackedRef<TaskTracker> task_tracker, TrackedRef<Delegate> delegate, ThreadGroup* predecessor_thread_group = nullptr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997130"></a>

## base::internal::ThreadGroupNativeWin::ThreadGroupNativeWin

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 33 · prototype

```
base::internal::ThreadGroupNativeWin::ThreadGroupNativeWin(const ThreadGroupNativeWin &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997131"></a>

## base::internal::ThreadGroupNativeWin::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 34 · prototype

```
ThreadGroupNativeWin & base::internal::ThreadGroupNativeWin::operator =(const ThreadGroupNativeWin &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997132"></a>

## base::internal::ThreadGroupNativeWin::RunNextTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 43 · prototype

```
void CALLBACK base::internal::ThreadGroupNativeWin::RunNextTaskSource(PTP_CALLBACK_INSTANCE callback_instance,void * thread_group_windows_impl,PTP_WORK)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997133"></a>

## base::internal::ThreadGroupNativeWin::JoinImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 48 · prototype

```
void base::internal::ThreadGroupNativeWin::JoinImpl()
```

Комментарий исходника

```
ThreadGroupNative:
```

<a id="sym-1997134"></a>

## base::internal::ThreadGroupNativeWin::StartImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 49 · prototype

```
void base::internal::ThreadGroupNativeWin::StartImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997135"></a>

## base::internal::ThreadGroupNativeWin::SubmitWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_group_native_win.h, строка 50 · prototype

```
void base::internal::ThreadGroupNativeWin::SubmitWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997136"></a>

## base::internal::ThreadPoolImpl::ThreadPoolImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 54 · prototype

```
base::internal::ThreadPoolImpl::ThreadPoolImpl(StringPiece histogram_label)
```

Комментарий исходника

```
Creates a ThreadPoolImpl with a production TaskTracker. |histogram_label|
is used to label histograms. No histograms are recorded if it is empty.
```

<a id="sym-1997137"></a>

## base::internal::ThreadPoolImpl::ThreadPoolImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 57 · prototype

```
base::internal::ThreadPoolImpl::ThreadPoolImpl(StringPiece histogram_label,std::unique_ptr<TaskTrackerImpl> task_tracker)
```

Комментарий исходника

```
For testing only. Creates a ThreadPoolImpl with a custom TaskTracker.
```

<a id="sym-1997138"></a>

## base::internal::ThreadPoolImpl::ThreadPoolImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 60 · prototype

```
base::internal::ThreadPoolImpl::ThreadPoolImpl(const ThreadPoolImpl &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997139"></a>

## base::internal::ThreadPoolImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 61 · prototype

```
ThreadPoolImpl & base::internal::ThreadPoolImpl::operator =(const ThreadPoolImpl &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997140"></a>

## base::internal::ThreadPoolImpl::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 65 · prototype

```
void base::internal::ThreadPoolImpl::Start(const ThreadPoolInstance::InitParams & init_params,WorkerThreadObserver * worker_thread_observer)
```

Комментарий исходника

```
ThreadPoolInstance:
```

<a id="sym-1997141"></a>

## base::internal::ThreadPoolImpl::WasStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 67 · prototype

```
bool base::internal::ThreadPoolImpl::WasStarted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997142"></a>

## base::internal::ThreadPoolImpl::WasStartedUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 68 · prototype

```
bool base::internal::ThreadPoolImpl::WasStartedUnsafe() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997143"></a>

## base::internal::ThreadPoolImpl::GetMaxConcurrentNonBlockedTasksWithTraitsDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 69 · prototype

```
size_t base::internal::ThreadPoolImpl::GetMaxConcurrentNonBlockedTasksWithTraitsDeprecated(const TaskTraits & traits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997144"></a>

## base::internal::ThreadPoolImpl::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 71 · prototype

```
void base::internal::ThreadPoolImpl::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997145"></a>

## base::internal::ThreadPoolImpl::FlushForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 72 · prototype

```
void base::internal::ThreadPoolImpl::FlushForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997146"></a>

## base::internal::ThreadPoolImpl::FlushAsyncForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 73 · prototype

```
void base::internal::ThreadPoolImpl::FlushAsyncForTesting(OnceClosure flush_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997147"></a>

## base::internal::ThreadPoolImpl::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 74 · prototype

```
void base::internal::ThreadPoolImpl::JoinForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997148"></a>

## base::internal::ThreadPoolImpl::BeginFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 75 · prototype

```
void base::internal::ThreadPoolImpl::BeginFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997149"></a>

## base::internal::ThreadPoolImpl::EndFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 76 · prototype

```
void base::internal::ThreadPoolImpl::EndFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997150"></a>

## base::internal::ThreadPoolImpl::BeginBestEffortFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 77 · prototype

```
void base::internal::ThreadPoolImpl::BeginBestEffortFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997151"></a>

## base::internal::ThreadPoolImpl::EndBestEffortFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 78 · prototype

```
void base::internal::ThreadPoolImpl::EndBestEffortFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997152"></a>

## base::internal::ThreadPoolImpl::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 81 · prototype

```
bool base::internal::ThreadPoolImpl::PostDelayedTask(const Location & from_here,const TaskTraits & traits,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
TaskExecutor:
```

<a id="sym-1997153"></a>

## base::internal::ThreadPoolImpl::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 85 · prototype

```
scoped_refptr<TaskRunner> base::internal::ThreadPoolImpl::CreateTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997154"></a>

## base::internal::ThreadPoolImpl::CreateSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 86 · prototype

```
scoped_refptr<SequencedTaskRunner> base::internal::ThreadPoolImpl::CreateSequencedTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997155"></a>

## base::internal::ThreadPoolImpl::CreateSingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 88 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::internal::ThreadPoolImpl::CreateSingleThreadTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997156"></a>

## base::internal::ThreadPoolImpl::CreateCOMSTATaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 92 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::internal::ThreadPoolImpl::CreateCOMSTATaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997157"></a>

## base::internal::ThreadPoolImpl::CreateUpdateableSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 97 · prototype

```
scoped_refptr<UpdateableSequencedTaskRunner> base::internal::ThreadPoolImpl::CreateUpdateableSequencedTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997158"></a>

## base::internal::ThreadPoolImpl::EnqueueJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 100 · prototype

```
bool base::internal::ThreadPoolImpl::EnqueueJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Комментарий исходника

```
PooledTaskRunnerDelegate:
```

<a id="sym-1997159"></a>

## base::internal::ThreadPoolImpl::RemoveJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 101 · prototype

```
void base::internal::ThreadPoolImpl::RemoveJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997160"></a>

## base::internal::ThreadPoolImpl::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 102 · prototype

```
void base::internal::ThreadPoolImpl::UpdatePriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997161"></a>

## base::internal::ThreadPoolImpl::UpdateJobPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 104 · prototype

```
void base::internal::ThreadPoolImpl::UpdateJobPriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997162"></a>

## base::internal::ThreadPoolImpl::NextScheduledRunTimeForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 111 · prototype

```
absl::optional<TimeTicks> base::internal::ThreadPoolImpl::NextScheduledRunTimeForTesting() const
```

Комментарий исходника

```
Returns the TimeTicks of the next task scheduled on ThreadPool (Now() if
immediate, nullopt if none). This is thread-safe, i.e., it's safe if tasks
are being posted in parallel with this call but such a situation obviously
results in a race as to whether this call will see the new tasks in time.
```

<a id="sym-1997163"></a>

## base::internal::ThreadPoolImpl::ProcessRipeDelayedTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 115 · prototype

```
void base::internal::ThreadPoolImpl::ProcessRipeDelayedTasksForTesting()
```

Комментарий исходника

```
Forces ripe delayed tasks to be posted (e.g. when time is mocked and
advances faster than the real-time delay on ServiceThread).
```

<a id="sym-1997164"></a>

## base::internal::ThreadPoolImpl::SetSynchronousThreadStartForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 122 · prototype

```
void base::internal::ThreadPoolImpl::SetSynchronousThreadStartForTesting(bool enabled)
```

Комментарий исходника

```
Requests that all threads started by future ThreadPoolImpls in this process
have a synchronous start (if |enabled|; cancels this behavior otherwise).
Must be called while no ThreadPoolImpls are alive in this process. This is
exposed here on this internal API rather than as a ThreadPoolInstance
configuration param because only one internal test truly needs this.
```

<a id="sym-1997165"></a>

## base::internal::ThreadPoolImpl::UpdateCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 127 · prototype

```
void base::internal::ThreadPoolImpl::UpdateCanRunPolicy()
```

Комментарий исходника

```
Invoked after |num_fences_| or |num_best_effort_fences_| is updated. Sets
the CanRunPolicy in TaskTracker and wakes up workers as appropriate.
```

<a id="sym-1997166"></a>

## base::internal::ThreadPoolImpl::GetThreadGroupForTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 129 · prototype

```
const ThreadGroup * base::internal::ThreadPoolImpl::GetThreadGroupForTraits(const TaskTraits & traits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997167"></a>

## base::internal::ThreadPoolImpl::GetThreadGroupForTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 132 · prototype

```
ThreadGroup * base::internal::ThreadPoolImpl::GetThreadGroupForTraits(const TaskTraits & traits)
```

Комментарий исходника

```
ThreadGroup::Delegate:
```

<a id="sym-1997168"></a>

## base::internal::ThreadPoolImpl::PostTaskWithSequenceNow

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 137 · prototype

```
bool base::internal::ThreadPoolImpl::PostTaskWithSequenceNow(Task task,scoped_refptr<Sequence> sequence)
```

Комментарий исходника

```
Posts |task| to be executed by the appropriate thread group as part of
|sequence|. This must only be called after |task| has gone through
TaskTracker::WillPostTask() and after |task|'s delayed run time.
```

<a id="sym-1997169"></a>

## base::internal::ThreadPoolImpl::PostTaskWithSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 140 · prototype

```
bool base::internal::ThreadPoolImpl::PostTaskWithSequence(Task task,scoped_refptr<Sequence> sequence)
```

Комментарий исходника

```
PooledTaskRunnerDelegate:
```

<a id="sym-1997170"></a>

## base::internal::ThreadPoolImpl::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 142 · prototype

```
bool base::internal::ThreadPoolImpl::ShouldYield(const TaskSource * task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997171"></a>

## base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 153 · prototype

```
bool started_ base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
Whether this TaskScheduler was started.
```

<a id="sym-1997172"></a>

## base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 160 · prototype

```
int num_fences_ base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT(sequence_checker_)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997173"></a>

## base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 161 · prototype

```
int num_best_effort_fences_ base::internal::ThreadPoolImpl::GUARDED_BY_CONTEXT(sequence_checker_)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997174"></a>

## base::internal::ThreadPoolImpl::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_impl.h, строка 174 · prototype

```
base::internal::ThreadPoolImpl::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

Комментарий исходника

```
Asserts that operations occur in sequence with Start().
```

<a id="sym-1997175"></a>

## base::ThreadPoolInstance::InitParams::InitParams

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 60 · prototype

```
base::ThreadPoolInstance::InitParams::InitParams(size_t max_num_foreground_threads_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997176"></a>

## base::ThreadPoolInstance::InitParams::~InitParams

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 61 · prototype

```
base::ThreadPoolInstance::InitParams::~InitParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997177"></a>

## base::ThreadPoolInstance::ScopedExecutionFence::ScopedExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 104 · prototype

```
base::ThreadPoolInstance::ScopedExecutionFence::ScopedExecutionFence()
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается ScopedExecutionFence(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997178"></a>

## base::ThreadPoolInstance::ScopedExecutionFence::ScopedExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 105 · prototype

```
base::ThreadPoolInstance::ScopedExecutionFence::ScopedExecutionFence(const ScopedExecutionFence &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997179"></a>

## base::ThreadPoolInstance::ScopedExecutionFence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 106 · prototype

```
ScopedExecutionFence & base::ThreadPoolInstance::ScopedExecutionFence::operator =(const ScopedExecutionFence &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997180"></a>

## base::ThreadPoolInstance::ScopedExecutionFence::~ScopedExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 107 · prototype

```
base::ThreadPoolInstance::ScopedExecutionFence::~ScopedExecutionFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997181"></a>

## base::ThreadPoolInstance::ScopedBestEffortExecutionFence::ScopedBestEffortExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 112 · prototype

```
base::ThreadPoolInstance::ScopedBestEffortExecutionFence::ScopedBestEffortExecutionFence()
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается ScopedBestEffortExecutionFence(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997182"></a>

## base::ThreadPoolInstance::ScopedBestEffortExecutionFence::ScopedBestEffortExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 113 · prototype

```
base::ThreadPoolInstance::ScopedBestEffortExecutionFence::ScopedBestEffortExecutionFence(const ScopedBestEffortExecutionFence &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997183"></a>

## base::ThreadPoolInstance::ScopedBestEffortExecutionFence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 115 · prototype

```
ScopedBestEffortExecutionFence & base::ThreadPoolInstance::ScopedBestEffortExecutionFence::operator =(const ScopedBestEffortExecutionFence &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997184"></a>

## base::ThreadPoolInstance::ScopedBestEffortExecutionFence::~ScopedBestEffortExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 117 · prototype

```
base::ThreadPoolInstance::ScopedBestEffortExecutionFence::~ScopedBestEffortExecutionFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997185"></a>

## base::ThreadPoolInstance::~ThreadPoolInstance

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 123 · prototype

```
base::ThreadPoolInstance::~ThreadPoolInstance()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997186"></a>

## base::ThreadPoolInstance::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 133 · prototype

```
void base::ThreadPoolInstance::Start(const InitParams & init_params,WorkerThreadObserver * worker_thread_observer=nullptr)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997187"></a>

## base::ThreadPoolInstance::WasStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 139 · prototype

```
bool base::ThreadPoolInstance::WasStarted() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997188"></a>

## base::ThreadPoolInstance::WasStartedUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 144 · prototype

```
bool base::ThreadPoolInstance::WasStartedUnsafe() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997189"></a>

## base::ThreadPoolInstance::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 155 · prototype

```
void base::ThreadPoolInstance::Shutdown()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997190"></a>

## base::ThreadPoolInstance::FlushForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 162 · prototype

```
void base::ThreadPoolInstance::FlushForTesting()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997191"></a>

## base::ThreadPoolInstance::FlushAsyncForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 169 · prototype

```
void base::ThreadPoolInstance::FlushAsyncForTesting(OnceClosure flush_callback)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997192"></a>

## base::ThreadPoolInstance::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 175 · prototype

```
void base::ThreadPoolInstance::JoinForTesting()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997193"></a>

## base::ThreadPoolInstance::CreateAndStartWithDefaultParams

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 199 · prototype

```
void base::ThreadPoolInstance::CreateAndStartWithDefaultParams(StringPiece name)
```

Комментарий исходника

```
Creates and starts a thread pool using default params. |name| is used to
label histograms, it must not be empty. It should identify the component
that calls this. Start() is called by this method; it is invalid to call it
again afterwards. CHECKs on failure. For tests, prefer
base::test::TaskEnvironment (ensures isolation).
```

<a id="sym-1997194"></a>

## base::ThreadPoolInstance::StartWithDefaultParams

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 204 · prototype

```
void base::ThreadPoolInstance::StartWithDefaultParams()
```

Комментарий исходника

```
Same as CreateAndStartWithDefaultParams() but allows callers to split the
Create() and StartWithDefaultParams() calls. Start() is called by this
method; it is invalid to call it again afterwards.
```

<a id="sym-1997195"></a>

## base::ThreadPoolInstance::Create

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 213 · prototype

```
void base::ThreadPoolInstance::Create(StringPiece name)
```

Комментарий исходника

```
Creates a ready to start thread pool. |name| is used to label histograms,
it must not be empty. It should identify the component that creates the
ThreadPoolInstance. The thread pool doesn't create threads until Start() is
called. Tasks can be posted at any time but will not run until after
Start() is called. For tests, prefer base::test::TaskEnvironment
(ensures isolation).
```

<a id="sym-1997196"></a>

## base::ThreadPoolInstance::Set

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 218 · prototype

```
void base::ThreadPoolInstance::Set(std::unique_ptr<ThreadPoolInstance> thread_pool)
```

Комментарий исходника

```
Registers |thread_pool| to handle tasks posted through the thread_pool.h
API for this process. For tests, prefer base::test::TaskEnvironment
(ensures isolation).
```

<a id="sym-1997197"></a>

## base::ThreadPoolInstance::Get

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 230 · prototype

```
ThreadPoolInstance * base::ThreadPoolInstance::Get()
```

Комментарий исходника

```
Retrieve the ThreadPoolInstance set via SetInstance() or Create(). This
should be used very rarely; most users of the thread pool should use the
thread_pool.h API. In particular, refrain from doing
if (!ThreadPoolInstance::Get()) {
ThreadPoolInstance::Set(...);
base::ThreadPool::PostTask(...);
}
instead make sure to SetInstance() early in one determinstic place in the
process' initialization phase.
In doubt, consult with //base/task/thread_pool/OWNERS.
```

<a id="sym-1997198"></a>

## base::ThreadPoolInstance::GetMaxConcurrentNonBlockedTasksWithTraitsDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 247 · prototype

```
size_t base::ThreadPoolInstance::GetMaxConcurrentNonBlockedTasksWithTraitsDeprecated(const TaskTraits & traits) const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997199"></a>

## base::ThreadPoolInstance::BeginFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 261 · prototype

```
void base::ThreadPoolInstance::BeginFence()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997200"></a>

## base::ThreadPoolInstance::EndFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 262 · prototype

```
void base::ThreadPoolInstance::EndFence()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997201"></a>

## base::ThreadPoolInstance::BeginBestEffortFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 263 · prototype

```
void base::ThreadPoolInstance::BeginBestEffortFence()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997202"></a>

## base::ThreadPoolInstance::EndBestEffortFence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/thread_pool_instance.h, строка 264 · prototype

```
void base::ThreadPoolInstance::EndBestEffortFence()
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997203"></a>

## base::internal::TrackedRef::TrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 74 · function

```
base::internal::TrackedRef::TrackedRef(TrackedRef<T> && other)
```

AST · строки 74–79

```
75 Инициализирует — : ptr_(other.ptr_), factory_(other.factory_)
78 Записывает в other.factory_ значение nullptr
```

<a id="sym-1997204"></a>

## base::internal::TrackedRef::TrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 80 · function

```
base::internal::TrackedRef::TrackedRef(const TrackedRef<T> & other)
```

AST · строки 80–83

```
81 Инициализирует — : ptr_(other.ptr_), factory_(other.factory_)
82 Вызывает factory_->live_tracked_refs_.Increment()
```

<a id="sym-1997205"></a>

## base::internal::TrackedRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 88 · prototype

```
TrackedRef & base::internal::TrackedRef::operator =(TrackedRef<T> && other)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997206"></a>

## base::internal::TrackedRef::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 89 · prototype

```
TrackedRef & base::internal::TrackedRef::operator =(const TrackedRef<T> & other)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997207"></a>

## base::internal::TrackedRef::~TrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 91 · function

```
base::internal::TrackedRef::~TrackedRef()
```

AST · строки 91–97

```
92 Если (factory_ && !factory_->live_tracked_refs_.Decrement())
93   Вызывает DCHECK(factory_->ready_to_destroy_)
94   Вызывает DCHECK(!factory_->ready_to_destroy_->IsSignaled())
95   Вызывает factory_->ready_to_destroy_->Signal()
```

<a id="sym-1997208"></a>

## base::internal::TrackedRef::operator *

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 99 · function

```
T & base::internal::TrackedRef::operator *() const
```

Границы Ctags · строки 99–99

```
99 Возвращает *ptr_
```

<a id="sym-1997209"></a>

## base::internal::TrackedRef::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 101 · function

```
T * base::internal::TrackedRef::operator ->() const
```

AST · строки 101–101

```
101 Возвращает ptr_
```

<a id="sym-1997210"></a>

## base::internal::TrackedRef::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 103 · function

```
base::internal::TrackedRef::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 103–103

```
103 Возвращает ptr_ != nullptr
```

<a id="sym-1997211"></a>

## base::internal::TrackedRef::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 105 · function

```
bool base::internal::TrackedRef::operator ==(const void * compared_ptr) const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда compared_ptr.

AST · строки 105–107

```
106 Возвращает ptr_ == compared_ptr
```

<a id="sym-1997212"></a>

## base::internal::TrackedRef::get

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 112 · function

```
T * base::internal::TrackedRef::get() const
```

AST · строки 112–112

```
112 Возвращает ptr_
```

<a id="sym-1997213"></a>

## base::internal::TrackedRef::TrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 117 · function

```
base::internal::TrackedRef::TrackedRef(T * ptr,TrackedRefFactory<T> * factory)
```

AST · строки 117–120

```
118 Инициализирует — : ptr_(ptr), factory_(factory)
119 Вызывает factory_->live_tracked_refs_.Increment()
```

<a id="sym-1997214"></a>

## base::internal::TrackedRefFactory::TrackedRefFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 130 · function

```
base::internal::TrackedRefFactory::TrackedRefFactory(T * ptr)
```

AST · строки 130–133

```
131 Инициализирует — : ptr_(ptr), self_ref_(TrackedRef<T>(ptr_.get(), this))
132 Вызывает DCHECK(ptr_)
```

<a id="sym-1997215"></a>

## base::internal::TrackedRefFactory::TrackedRefFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 135 · prototype

```
base::internal::TrackedRefFactory::TrackedRefFactory(const TrackedRefFactory &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997216"></a>

## base::internal::TrackedRefFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 136 · prototype

```
TrackedRefFactory & base::internal::TrackedRefFactory::operator =(const TrackedRefFactory &)
```

Явное объявление · строки 136–136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997217"></a>

## base::internal::TrackedRefFactory::~TrackedRefFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 138 · function

```
base::internal::TrackedRefFactory::~TrackedRefFactory()
```

AST · строки 138–149

```
140 Вызывает ready_to_destroy_.emplace()
146 Вызывает self_ref_.reset()
148 Вызывает ready_to_destroy_->Wait()
```

<a id="sym-1997218"></a>

## base::internal::TrackedRefFactory::GetTrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 151 · function

```
TrackedRef<T> base::internal::TrackedRefFactory::GetTrackedRef()
```

AST · строки 151–158

```
156 Вызывает DCHECK(!live_tracked_refs_.IsZero())
157 Возвращает TrackedRef<T>(ptr_.get(), this)
```

<a id="sym-1997219"></a>

## base::internal::TrackedRefFactory::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/tracked_ref.h, строка 162 · prototype

```
base::internal::TrackedRefFactory::FRIEND_TEST_ALL_PREFIXES(TrackedRefTest,CopyAndMoveSemantics)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997220"></a>

## base::internal::WorkerThread::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 62 · prototype

```
base::internal::WorkerThread::Delegate::~Delegate()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997221"></a>

## base::internal::WorkerThread::Delegate::GetThreadLabel

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 66 · prototype

```
ThreadLabel base::internal::WorkerThread::Delegate::GetThreadLabel() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997222"></a>

## base::internal::WorkerThread::Delegate::OnMainEntry

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 69 · prototype

```
void base::internal::WorkerThread::Delegate::OnMainEntry(WorkerThread * worker)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997223"></a>

## base::internal::WorkerThread::Delegate::GetWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 72 · prototype

```
RegisteredTaskSource base::internal::WorkerThread::Delegate::GetWork(WorkerThread * worker)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997224"></a>

## base::internal::WorkerThread::Delegate::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 77 · prototype

```
void base::internal::WorkerThread::Delegate::DidProcessTask(RegisteredTaskSource task_source)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997225"></a>

## base::internal::WorkerThread::Delegate::GetSleepTimeout

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 82 · prototype

```
TimeDelta base::internal::WorkerThread::Delegate::GetSleepTimeout()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997226"></a>

## base::internal::WorkerThread::Delegate::WaitForWork

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 88 · prototype

```
void base::internal::WorkerThread::Delegate::WaitForWork(WaitableEvent * wake_up_event)
```

Комментарий исходника

```
Called by the WorkerThread's thread to wait for work. Override this
method if the thread in question needs special handling to go to sleep.
|wake_up_event| is a manually resettable event and is signaled on
WorkerThread::WakeUp()
```

<a id="sym-1997227"></a>

## base::internal::WorkerThread::Delegate::OnMainExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 94 · function

```
void base::internal::WorkerThread::Delegate::OnMainExit(WorkerThread * worker)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1997228"></a>

## base::internal::WorkerThread::WorkerThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 108 · prototype

```
base::internal::WorkerThread::WorkerThread(ThreadType thread_type_hint,std::unique_ptr<Delegate> delegate,TrackedRef<TaskTracker> task_tracker,const CheckedLock * predecessor_lock=nullptr)
```

Комментарий исходника

```
Creates a WorkerThread that runs Tasks from TaskSources returned by
|delegate|. No actual thread will be created for this WorkerThread
before Start() is called. |thread_type_hint| is the preferred thread type;
the actual thread type depends on shutdown state and platform
capabilities. |task_tracker| is used to handle shutdown behavior of Tasks.
|predecessor_lock| is a lock that is allowed to be held when calling
methods on this WorkerThread. |backward_compatibility| indicates
whether backward compatibility is enabled. Either JoinForTesting() or
Cleanup() must be called before releasing the last external reference.
```

<a id="sym-1997229"></a>

## base::internal::WorkerThread::WorkerThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 113 · prototype

```
base::internal::WorkerThread::WorkerThread(const WorkerThread &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997230"></a>

## base::internal::WorkerThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 114 · prototype

```
WorkerThread & base::internal::WorkerThread::operator =(const WorkerThread &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997231"></a>

## base::internal::WorkerThread::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 124 · prototype

```
bool base::internal::WorkerThread::Start(scoped_refptr<SingleThreadTaskRunner> io_thread_task_runner_,WorkerThreadObserver * worker_thread_observer=nullptr)
```

Комментарий исходника

```
Creates a thread to back the WorkerThread. The thread will be in a wait
state pending a WakeUp() call. No thread will be created if Cleanup() was
called. `io_thread_task_runner` is used to setup FileDescriptorWatcher on
worker threads. `io_thread_task_runner` must refer to a Thread with
MessgaePumpType::IO. If specified, |worker_thread_observer| will be
notified when the worker enters and exits its main function. It must not be
destroyed before JoinForTesting() has returned (must never be destroyed in
production). Returns true on success.
```

<a id="sym-1997232"></a>

## base::internal::WorkerThread::WakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 132 · prototype

```
void base::internal::WorkerThread::WakeUp()
```

Комментарий исходника

```
Wakes up this WorkerThread if it wasn't already awake. After this is
called, this WorkerThread will run Tasks from TaskSources returned by
the GetWork() method of its delegate until it returns nullptr. No-op if
Start() wasn't called. DCHECKs if called after Start() has failed or after
Cleanup() has been called.
```

<a id="sym-1997233"></a>

## base::internal::WorkerThread::delegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 134 · function

```
WorkerThread::Delegate * base::internal::WorkerThread::delegate()
```

Возвращает результат delegate_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает delegate_.get()
```

<a id="sym-1997234"></a>

## base::internal::WorkerThread::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 142 · prototype

```
void base::internal::WorkerThread::JoinForTesting()
```

Комментарий исходника

```
Joins this WorkerThread. If a Task is already running, it will be
allowed to complete its execution. This can only be called once.

Note: A thread that detaches before JoinForTesting() is called may still be
running after JoinForTesting() returns. However, it can't run tasks after
JoinForTesting() returns.
```

<a id="sym-1997235"></a>

## base::internal::WorkerThread::ThreadAliveForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 145 · prototype

```
bool base::internal::WorkerThread::ThreadAliveForTesting() const
```

Комментарий исходника

```
Returns true if the worker is alive.
```

<a id="sym-1997236"></a>

## base::internal::WorkerThread::Cleanup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 156 · prototype

```
void base::internal::WorkerThread::Cleanup()
```

Комментарий исходника

```
Makes a request to cleanup the worker. This may be called from any thread.
The caller is expected to release its reference to this object after
calling Cleanup(). Further method calls after Cleanup() returns are
undefined.

Expected Usage:
scoped_refptr<WorkerThread> worker_ = /* Existing Worker */
worker_->Cleanup();
worker_ = nullptr;
```

<a id="sym-1997237"></a>

## base::internal::WorkerThread::MaybeUpdateThreadType

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 161 · prototype

```
void base::internal::WorkerThread::MaybeUpdateThreadType()
```

Комментарий исходника

```
Possibly updates the thread type to the appropriate type based on the
thread type hint, current shutdown state, and platform capabilities.
Must be called on the thread managed by |this|.
```

<a id="sym-1997238"></a>

## base::internal::WorkerThread::BeginUnusedPeriod

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 165 · prototype

```
void base::internal::WorkerThread::BeginUnusedPeriod()
```

Комментарий исходника

```
Informs this WorkerThread about periods during which it is not being
used. Thread-safe.
```

<a id="sym-1997239"></a>

## base::internal::WorkerThread::EndUnusedPeriod

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 166 · prototype

```
void base::internal::WorkerThread::EndUnusedPeriod()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997240"></a>

## base::internal::WorkerThread::GetLastUsedTime

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 169 · prototype

```
TimeTicks base::internal::WorkerThread::GetLastUsedTime() const
```

Комментарий исходника

```
Returns the last time this WorkerThread was used. Returns a null time if
this WorkerThread is currently in-use. Thread-safe.
```

<a id="sym-1997241"></a>

## base::internal::WorkerThread::ShouldExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 177 · prototype

```
bool base::internal::WorkerThread::ShouldExit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997242"></a>

## base::internal::WorkerThread::GetDesiredThreadType

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 181 · prototype

```
ThreadType base::internal::WorkerThread::GetDesiredThreadType() const
```

Комментарий исходника

```
Returns the thread type to use based on the thread type hint, current
shutdown state, and platform capabilities.
```

<a id="sym-1997243"></a>

## base::internal::WorkerThread::UpdateThreadType

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 185 · prototype

```
void base::internal::WorkerThread::UpdateThreadType(ThreadType desired_thread_type)
```

Комментарий исходника

```
Changes the thread type to |desired_thread_type|. Must be called on the
thread managed by |this|.
```

<a id="sym-1997244"></a>

## base::internal::WorkerThread::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 188 · prototype

```
void base::internal::WorkerThread::ThreadMain()
```

Комментарий исходника

```
PlatformThread::Delegate:
```

<a id="sym-1997245"></a>

## base::internal::WorkerThread::RunPooledWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 192 · prototype

```
void base::internal::WorkerThread::RunPooledWorker()
```

Комментарий исходника

```
Dummy frames to act as "RunLabeledWorker()" (see RunMain() below). Their
impl is aliased to prevent compiler/linker from optimizing them out.
```

<a id="sym-1997246"></a>

## base::internal::WorkerThread::RunBackgroundPooledWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 193 · prototype

```
void base::internal::WorkerThread::RunBackgroundPooledWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997247"></a>

## base::internal::WorkerThread::RunSharedWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 194 · prototype

```
void base::internal::WorkerThread::RunSharedWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997248"></a>

## base::internal::WorkerThread::RunBackgroundSharedWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 195 · prototype

```
void base::internal::WorkerThread::RunBackgroundSharedWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997249"></a>

## base::internal::WorkerThread::RunDedicatedWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 196 · prototype

```
void base::internal::WorkerThread::RunDedicatedWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997250"></a>

## base::internal::WorkerThread::RunBackgroundDedicatedWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 197 · prototype

```
void base::internal::WorkerThread::RunBackgroundDedicatedWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997251"></a>

## base::internal::WorkerThread::RunSharedCOMWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 199 · prototype

```
void base::internal::WorkerThread::RunSharedCOMWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997252"></a>

## base::internal::WorkerThread::RunBackgroundSharedCOMWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 200 · prototype

```
void base::internal::WorkerThread::RunBackgroundSharedCOMWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997253"></a>

## base::internal::WorkerThread::RunDedicatedCOMWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 201 · prototype

```
void base::internal::WorkerThread::RunDedicatedCOMWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997254"></a>

## base::internal::WorkerThread::RunBackgroundDedicatedCOMWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 202 · prototype

```
void base::internal::WorkerThread::RunBackgroundDedicatedCOMWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997255"></a>

## base::internal::WorkerThread::RunWorker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 209 · prototype

```
void NOT_TAIL_CALLED base::internal::WorkerThread::RunWorker()
```

Комментарий исходника

```
The real main, invoked through :
ThreadMain() -> RunLabeledWorker() -> RunWorker().
"RunLabeledWorker()" is a dummy frame based on ThreadLabel+ThreadType
and used to easily identify threads in stack traces.
```

<a id="sym-1997256"></a>

## base::internal::WorkerThread::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 220 · prototype

```
PlatformThreadHandle thread_handle_ base::internal::WorkerThread::GUARDED_BY(thread_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Handle for the thread managed by |this|.
```

<a id="sym-1997257"></a>

## base::internal::WorkerThread::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread.h, строка 224 · prototype

```
TimeTicks last_used_time_ base::internal::WorkerThread::GUARDED_BY(thread_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
The last time this worker was used by its owner (e.g. to process work or
stand as a required idle thread).
```

<a id="sym-1997258"></a>

## base::WorkerThreadObserver::~WorkerThreadObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_observer.h, строка 14 · prototype

```
base::WorkerThreadObserver::~WorkerThreadObserver()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997259"></a>

## base::WorkerThreadObserver::OnWorkerThreadMainEntry

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_observer.h, строка 18 · prototype

```
void base::WorkerThreadObserver::OnWorkerThreadMainEntry()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997260"></a>

## base::WorkerThreadObserver::OnWorkerThreadMainExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_observer.h, строка 22 · prototype

```
void base::WorkerThreadObserver::OnWorkerThreadMainExit()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997261"></a>

## base::internal::WorkerThreadStack::WorkerThreadStack

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 28 · prototype

```
base::internal::WorkerThreadStack::WorkerThreadStack()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается WorkerThreadStack(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997262"></a>

## base::internal::WorkerThreadStack::WorkerThreadStack

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 29 · prototype

```
base::internal::WorkerThreadStack::WorkerThreadStack(const WorkerThreadStack &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997263"></a>

## base::internal::WorkerThreadStack::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 30 · prototype

```
WorkerThreadStack & base::internal::WorkerThreadStack::operator =(const WorkerThreadStack &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997264"></a>

## base::internal::WorkerThreadStack::~WorkerThreadStack

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 31 · prototype

```
base::internal::WorkerThreadStack::~WorkerThreadStack()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997265"></a>

## base::internal::WorkerThreadStack::Push

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 36 · prototype

```
void base::internal::WorkerThreadStack::Push(WorkerThread * worker)
```

Комментарий исходника

```
Inserts |worker| at the top of the stack. |worker| must not already be on
the stack. Flags the WorkerThread previously on top of the stack, if
any, as unused.
```

<a id="sym-1997266"></a>

## base::internal::WorkerThreadStack::Pop

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 41 · prototype

```
WorkerThread * base::internal::WorkerThreadStack::Pop()
```

Комментарий исходника

```
Removes the top WorkerThread from the stack and returns it. Returns
nullptr if the stack is empty. Flags the WorkerThread now on top of the
stack, if any, as being in-use.
```

<a id="sym-1997267"></a>

## base::internal::WorkerThreadStack::Peek

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 44 · prototype

```
WorkerThread * base::internal::WorkerThreadStack::Peek() const
```

Комментарий исходника

```
Returns the top WorkerThread from the stack, nullptr if empty.
```

<a id="sym-1997268"></a>

## base::internal::WorkerThreadStack::Contains

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 47 · prototype

```
bool base::internal::WorkerThreadStack::Contains(const WorkerThread * worker) const
```

Комментарий исходника

```
Returns true if |worker| is already on the stack.
```

<a id="sym-1997269"></a>

## base::internal::WorkerThreadStack::Remove

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 51 · prototype

```
void base::internal::WorkerThreadStack::Remove(const WorkerThread * worker)
```

Комментарий исходника

```
Removes |worker| from the stack. Must not be invoked for the first worker
on the stack.
```

<a id="sym-1997270"></a>

## base::internal::WorkerThreadStack::Size

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 54 · function

```
size_t base::internal::WorkerThreadStack::Size() const
```

Возвращает результат stack_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает stack_.size()
```

<a id="sym-1997271"></a>

## base::internal::WorkerThreadStack::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/worker_thread_stack.h, строка 57 · function

```
bool base::internal::WorkerThreadStack::IsEmpty() const
```

Возвращает результат stack_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает stack_.empty()
```

<a id="sym-1997272"></a>

## base::UpdateableSequencedTaskRunner::UpdateableSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/updateable_sequenced_task_runner.h, строка 17 · prototype

```
base::UpdateableSequencedTaskRunner::UpdateableSequencedTaskRunner(const UpdateableSequencedTaskRunner &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997273"></a>

## base::UpdateableSequencedTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/updateable_sequenced_task_runner.h, строка 18 · prototype

```
UpdateableSequencedTaskRunner & base::UpdateableSequencedTaskRunner::operator =(const UpdateableSequencedTaskRunner &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997274"></a>

## base::UpdateableSequencedTaskRunner::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/updateable_sequenced_task_runner.h, строка 22 · prototype

```
void base::UpdateableSequencedTaskRunner::UpdatePriority(TaskPriority priority)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997275"></a>

## base::UpdateableSequencedTaskRunner::UpdateableSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/updateable_sequenced_task_runner.h, строка 25 · prototype

```
base::UpdateableSequencedTaskRunner::UpdateableSequencedTaskRunner()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997276"></a>

## base::UpdateableSequencedTaskRunner::~UpdateableSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/updateable_sequenced_task_runner.h, строка 26 · prototype

```
base::UpdateableSequencedTaskRunner::~UpdateableSequencedTaskRunner()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997277"></a>

## base::projected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/template_util.h, строка 156 · prototype

```
IndirectResultT base::projected::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997278"></a>

## base::test::AllowCheckIsTestForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/allow_check_is_test_for_testing.h, строка 16 · prototype

```
void base::test::AllowCheckIsTestForTesting()
```

Комментарий исходника

```
This is to be called exactly once when starting unit or browser tests to
allow test-only code paths that contain `CHECK_IS_TEST()`. It must be called
before we have other threads to avoid races with calls to `CHECK_IS_TEST()`.

Note: This function must not be called in production code, but only in
tests.
```

<a id="sym-1997279"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 94 · prototype

```
T base::test::AsyncResultsTestValues::GetDefaultValue_T()
```

Комментарий исходника

```
Returns a value equal to a variable of type T constructed with an
empty initializer.

This value will be equal between all instances of the same type.
AsyncResultsTestValues<T> instance1;
AsyncResultsTestValues<T> instance2;
instance1.GetDefaultValue_T() == instance2.GetDefaultValue_T();
```

<a id="sym-1997280"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 101 · prototype

```
AsyncResultsT base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT()
```

Комментарий исходника

```
Returns the same value as GetDefaultValue_T(), but in the format expected
for the results of an IAsyncOperation<T>.
AsyncResultsTestValues<T> instance;
AsyncResultsT<T> converted_value = instance.GetDefaultValue_T();
converted_value == instance.GetDefaultValue_AsyncResultsT();
```

<a id="sym-1997281"></a>

## base::test::AsyncResultsTestValues::GetTestValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 112 · prototype

```
T base::test::AsyncResultsTestValues::GetTestValue_T()
```

Комментарий исходника

```
Returns an arbitrary value NOT equal to GetDefaultValue_T().

Multiple calls to this function on a single instance will return values
equal to one another. Calls made on different instances may produce
equal or non-equal values.
AsyncResultsTestValues<T> instance1;
AsyncResultsTestValues<T> instance2;
instance1.GetTestValue_T() == instance1.GetTestValue_T();
instance1.GetTestValue_T() == OR != instance2.GetTestValue_T();
```

<a id="sym-1997282"></a>

## base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 119 · prototype

```
AsyncResultsT base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT()
```

Комментарий исходника

```
Returns the same value as GetTestValue_T(), but in the format expected for
the results of an IAsyncOperation<T>.
AsyncResultsTestValues<T> instance;
AsyncResultsT<T> converted_value = instance.GetTestValue_T();
converted_value == instance.GetTestValue_AsyncResultsT();
```

<a id="sym-1997283"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 128 · function

```
int base::test::AsyncResultsTestValues::GetDefaultValue_T()
```

AST · строки 128–128

```
128 Возвращает 0
```

<a id="sym-1997284"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 129 · function

```
int base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT()
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-1997285"></a>

## base::test::AsyncResultsTestValues::GetTestValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 131 · function

```
int base::test::AsyncResultsTestValues::GetTestValue_T()
```

AST · строки 131–131

```
131 Возвращает 4
```

<a id="sym-1997286"></a>

## base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 132 · function

```
int base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT()
```

AST · строки 132–132

```
132 Возвращает 4
```

<a id="sym-1997287"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 138 · function

```
int * base::test::AsyncResultsTestValues::GetDefaultValue_T()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-1997288"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 139 · function

```
int * base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 139–139

```
139 Возвращает nullptr
```

<a id="sym-1997289"></a>

## base::test::AsyncResultsTestValues::GetTestValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 141 · function

```
int * base::test::AsyncResultsTestValues::GetTestValue_T()
```

Применяет унарный оператор & к test_value_ и возвращает результат.

AST · строки 141–141

```
141 Возвращает &test_value_
```

<a id="sym-1997290"></a>

## base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 142 · function

```
int * base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT()
```

Применяет унарный оператор & к test_value_ и возвращает результат.

AST · строки 142–142

```
142 Возвращает &test_value_
```

<a id="sym-1997291"></a>

## base::test::AsyncResultsTestValues::AsyncResultsTestValues

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 151 · function

```
base::test::AsyncResultsTestValues::AsyncResultsTestValues()
```

AST · строки 151–154

```
152 Объявляет — auto class_instance = Microsoft::WRL::Make<TestClassImplementingIUnknown>();
153 Вызывает class_instance.As(&test_value_)
```

<a id="sym-1997292"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 156 · function

```
IUnknown * base::test::AsyncResultsTestValues::GetDefaultValue_T()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 156–156

```
156 Возвращает nullptr
```

<a id="sym-1997293"></a>

## base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 157 · function

```
Microsoft::WRL::ComPtr<IUnknown> base::test::AsyncResultsTestValues::GetDefaultValue_AsyncResultsT()
```

AST · строки 157–159

```
158 Возвращает Microsoft::WRL::ComPtr<IUnknown>()
```

<a id="sym-1997294"></a>

## base::test::AsyncResultsTestValues::GetTestValue_T

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 161 · function

```
IUnknown * base::test::AsyncResultsTestValues::GetTestValue_T()
```

Возвращает результат test_value_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает test_value_.Get()
```

<a id="sym-1997295"></a>

## base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/test/async_results_test_values_win.h, строка 162 · function

```
Microsoft::WRL::ComPtr<IUnknown> base::test::AsyncResultsTestValues::GetTestValue_AsyncResultsT()
```

AST · строки 162–164

```
163 Возвращает test_value_
```

<a id="sym-1997296"></a>

## base::internal::BindLambdaHelper::Run

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 37 · function

```
R base::internal::BindLambdaHelper::Run(const std::decay_t<F> & f,Args...args)
```

AST · строки 37–39

```
38 Возвращает f(std::forward<Args>(args)...)
```

<a id="sym-1997297"></a>

## base::internal::BindLambdaHelper::RunOnce

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 41 · function

```
R base::internal::BindLambdaHelper::RunOnce(std::decay_t<F> && f,Args...args)
```

AST · строки 41–43

```
42 Возвращает f(std::forward<Args>(args)...)
```

<a id="sym-1997298"></a>

## base::BindLambdaForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 52 · function

```
decltype(auto) base::BindLambdaForTesting(Lambda && lambda)
```

AST · строки 52–59

```
53 Операция — using Signature = internal::ExtractCallableRunType<std::decay_t<Lambda>>;
56 Возвращает ::base::BindRepeating( &internal::BindLambdaHelper<Lambda, Signature>::Run, std::forward<Lambda>(lambda))
```

<a id="sym-1997299"></a>

## base::BindLambdaForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 68 · function

```
decltype(auto) base::BindLambdaForTesting(Lambda && lambda)
```

AST · строки 68–77

```
69 Операция — static_assert( std::is_rvalue_reference<Lambda&&>() && !std::is_const<std::remove_reference_t<Lambda>>(), "BindLambdaForTesting requires non-const rvalue for mutable lambda " "binding. I.e.: base::BindLambdaForTesting(std::move(lambda)).");
74 Операция — using Signature = internal::ExtractCallableRunType<std::decay_t<Lambda>>;
75 Возвращает BindOnce(&internal::BindLambdaHelper<Lambda, Signature>::RunOnce, std::move(lambda))
```

<a id="sym-1997300"></a>

## base::MakeExpectedRunClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 80 · prototype

```
OnceClosure base::MakeExpectedRunClosure(const Location & location,StringPiece message=StringPiece ())
```

Комментарий исходника

```
Returns a closure that fails on destruction if it hasn't been run.
```

<a id="sym-1997301"></a>

## base::MakeExpectedRunAtLeastOnceClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 82 · prototype

```
RepeatingClosure base::MakeExpectedRunAtLeastOnceClosure(const Location & location,StringPiece message=StringPiece ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1997302"></a>

## base::MakeExpectedNotRunClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/bind.h, строка 87 · prototype

```
RepeatingClosure base::MakeExpectedNotRunClosure(const Location & location,StringPiece message=StringPiece ())
```

Комментарий исходника

```
Returns a closure that fails the test if run.
```

<a id="sym-1997303"></a>

## base::WriteClangProfilingProfile

Source/ThirdParty/WebRTC/5414/Include/base/test/clang_profiling.h, строка 24 · prototype

```
BASE_EXPORT void base::WriteClangProfilingProfile()
```

Комментарий исходника

```
Write out the accumulated code profiling profile to the configured file.
This is used internally by e.g. base::Process and FATAL logging, to cause
profiling information to be stored even when performing an "immediate" exit
(or triggering a debug crash), where the automatic at-exit writer will not
be invoked.
This call is thread-safe, and will write profiling data at-most-once.
```

<a id="sym-1997304"></a>

## base::CopyOnlyInt::CopyOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 15 · function

```
base::CopyOnlyInt::CopyOnlyInt(int data=1)
```

AST · строки 15–15

```
15 Инициализирует — : data_(data)
15 Пустое тело функции.
```

<a id="sym-1997305"></a>

## base::CopyOnlyInt::CopyOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 16 · function

```
base::CopyOnlyInt::CopyOnlyInt(const CopyOnlyInt & other)
```

AST · строки 16–16

```
16 Инициализирует — : data_(other.data_)
16 Операция — ++num_copies_
```

<a id="sym-1997306"></a>

## base::CopyOnlyInt::~CopyOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 17 · function

```
base::CopyOnlyInt::~CopyOnlyInt()
```

Выполняет присваивание data_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–17

```
17 Записывает в data_ значение 0
```

<a id="sym-1997307"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 19 · function

```
bool base::operator ==(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

Результат определяет оператор == для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 19–21

```
20 Возвращает lhs.data_ == rhs.data_
```

<a id="sym-1997308"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 23 · function

```
bool base::operator !=(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

AST · строки 23–25

```
24 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1997309"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 27 · function

```
bool base::operator <(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 27–29

```
28 Возвращает lhs.data_ < rhs.data_
```

<a id="sym-1997310"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 31 · function

```
bool base::operator >(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 31–33

```
32 Возвращает rhs < lhs
```

<a id="sym-1997311"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 35 · function

```
bool base::operator <=(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

AST · строки 35–37

```
36 Возвращает !(rhs < lhs)
```

<a id="sym-1997312"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 39 · function

```
bool base::operator >=(const CopyOnlyInt & lhs,const CopyOnlyInt & rhs)
```

AST · строки 39–41

```
40 Возвращает !(lhs < rhs)
```

<a id="sym-1997313"></a>

## base::CopyOnlyInt::data

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 43 · function

```
int base::CopyOnlyInt::data() const
```

AST · строки 43–43

```
43 Возвращает data_
```

<a id="sym-1997314"></a>

## base::CopyOnlyInt::reset_num_copies

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 45 · function

```
void base::CopyOnlyInt::reset_num_copies()
```

Выполняет присваивание num_copies_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в num_copies_ значение 0
```

<a id="sym-1997315"></a>

## base::CopyOnlyInt::num_copies

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 47 · function

```
int base::CopyOnlyInt::num_copies()
```

AST · строки 47–47

```
47 Возвращает num_copies_
```

<a id="sym-1997316"></a>

## base::CopyOnlyInt::CopyOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 54 · prototype

```
base::CopyOnlyInt::CopyOnlyInt(CopyOnlyInt &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997317"></a>

## base::CopyOnlyInt::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/copy_only_int.h, строка 55 · prototype

```
CopyOnlyInt & base::CopyOnlyInt::operator =(CopyOnlyInt &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997318"></a>

## base::win::FakeIAsyncOperation::FakeIAsyncOperation

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 48 · prototype

```
base::win::FakeIAsyncOperation::FakeIAsyncOperation()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997319"></a>

## base::win::FakeIAsyncOperation::FakeIAsyncOperation

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 49 · prototype

```
base::win::FakeIAsyncOperation::FakeIAsyncOperation(const FakeIAsyncOperation &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997320"></a>

## base::win::FakeIAsyncOperation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 50 · prototype

```
FakeIAsyncOperation & base::win::FakeIAsyncOperation::operator =(const FakeIAsyncOperation &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997321"></a>

## base::win::FakeIAsyncOperation::put_Completed

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 53 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::put_Completed(ABI::Windows::Foundation::IAsyncOperationCompletedHandler<T> * handler)
```

AST · строки 53–61

```
56 Операция — EXPECT_EQ(nullptr, handler_) << "put_Completed called on IAsyncOperation with a CompletedHandler " "already defined."
59 Записывает в handler_ значение handler
60 Возвращает S_OK
```

<a id="sym-1997322"></a>

## base::win::FakeIAsyncOperation::get_Completed

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 62 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::get_Completed(ABI::Windows::Foundation::IAsyncOperationCompletedHandler<T> ** handler)
```

AST · строки 62–67

```
65 Вызывает NOTREACHED()
66 Возвращает E_NOTIMPL
```

<a id="sym-1997323"></a>

## base::win::FakeIAsyncOperation::GetResults

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 68 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::GetResults(internal::AsyncOperationAbi<T> * results)
```

AST · строки 68–76

```
69 Если (!is_complete_)
70   Операция — ADD_FAILURE() << "GetResults called on incomplete IAsyncOperation."
71   Возвращает E_PENDING
73 Если (status_ != AsyncStatus::Completed && !results_includes_failure_)
74   Возвращает E_UNEXPECTED
75 Возвращает base::win::internal::CopyTo(results_, results)
```

<a id="sym-1997324"></a>

## base::win::FakeIAsyncOperation::get_Id

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 79 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::get_Id(uint32_t * id)
```

AST · строки 79–82

```
80 Вызывает NOTREACHED()
81 Возвращает E_NOTIMPL
```

<a id="sym-1997325"></a>

## base::win::FakeIAsyncOperation::get_Status

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 83 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::get_Status(AsyncStatus * status)
```

AST · строки 83–86

```
84 Записывает в *status значение status_
85 Возвращает S_OK
```

<a id="sym-1997326"></a>

## base::win::FakeIAsyncOperation::get_ErrorCode

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 87 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::get_ErrorCode(HRESULT * error_code)
```

AST · строки 87–97

```
88 Операция — EXPECT_FALSE(results_includes_failure_) << "get_ErrorCode called on IAsyncOperation whose failure is expected " "to be expressed through the results instead. If a case arises " "where this is actually intended this check can be removed, but is " "most likely an indication of incorrectly assuming the error_code " "can be used in place of get_Status or GetResults for this kind of " "IAsyncOperation."
95 Записывает в *error_code значение error_code_
96 Возвращает S_OK
```

<a id="sym-1997327"></a>

## base::win::FakeIAsyncOperation::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 98 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::Cancel()
```

AST · строки 98–101

```
99 Вызывает NOTREACHED()
100 Возвращает E_NOTIMPL
```

<a id="sym-1997328"></a>

## base::win::FakeIAsyncOperation::Close

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 102 · function

```
IFACEMETHODIMP base::win::FakeIAsyncOperation::Close()
```

AST · строки 102–105

```
103 Вызывает NOTREACHED()
104 Возвращает E_NOTIMPL
```

<a id="sym-1997329"></a>

## base::win::FakeIAsyncOperation::CompleteWithError

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 112 · function

```
void base::win::FakeIAsyncOperation::CompleteWithError(HRESULT error_code)
```

AST · строки 112–116

```
113 Записывает в error_code_ значение error_code
114 Записывает в status_ значение AsyncStatus::Error
115 Вызывает InvokeCompletedHandler()
```

<a id="sym-1997330"></a>

## base::win::FakeIAsyncOperation::CompleteWithErrorResult

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 126 · function

```
void base::win::FakeIAsyncOperation::CompleteWithErrorResult(internal::AsyncOperationStorage<T> results)
```

AST · строки 126–132

```
127 Записывает в error_code_ значение S_OK
128 Записывает в results_ значение std::move(results)
129 Записывает в results_includes_failure_ значение true
130 Записывает в status_ значение AsyncStatus::Error
131 Вызывает InvokeCompletedHandler()
```

<a id="sym-1997331"></a>

## base::win::FakeIAsyncOperation::CompleteWithResults

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 139 · function

```
void base::win::FakeIAsyncOperation::CompleteWithResults(internal::AsyncOperationStorage<T> results)
```

AST · строки 139–144

```
140 Записывает в error_code_ значение S_OK
141 Записывает в results_ значение std::move(results)
142 Записывает в status_ значение AsyncStatus::Completed
143 Вызывает InvokeCompletedHandler()
```

<a id="sym-1997332"></a>

## base::win::FakeIAsyncOperation::InvokeCompletedHandler

Source/ThirdParty/WebRTC/5414/Include/base/test/fake_iasync_operation_win.h, строка 147 · function

```
void base::win::FakeIAsyncOperation::InvokeCompletedHandler()
```

AST · строки 147–154

```
148 Операция — ASSERT_FALSE(is_complete_) << "Attempted to invoke completion on an already " "completed IAsyncOperation."
151 Записывает в is_complete_ значение true
152 Если (handler_)
153   Вызывает handler_->Invoke(this, status_)
```

<a id="sym-1997333"></a>

## base::gmock_callback_support_internal::get

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 24 · function

```
decltype(auto) base::gmock_callback_support_internal::get(Args &&...args)
```

AST · строки 24–26

```
25 Возвращает std::get<I>(std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-1997334"></a>

## base::gmock_callback_support_internal::RunImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 32 · function

```
decltype(auto) base::gmock_callback_support_internal::RunImpl(Callback && cb,Tuple && tuple,std::index_sequence<Is...>)
```

AST · строки 32–37

```
35 Возвращает std::forward<Callback>(cb).Run( std::get<Is>(std::forward<Tuple>(tuple))...)
```

<a id="sym-1997335"></a>

## base::gmock_callback_support_internal::RunImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 44 · function

```
decltype(auto) base::gmock_callback_support_internal::RunImpl(Callback && cb,Tuple && tuple)
```

AST · строки 44–48

```
45 Возвращает RunImpl(std::forward<Callback>(cb), std::forward<Tuple>(tuple), std::make_index_sequence< std::tuple_size<std::remove_reference_t<Tuple>>::value>())
```

<a id="sym-1997336"></a>

## base::gmock_callback_support_internal::RunOnceCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 56 · function

```
auto base::gmock_callback_support_internal::RunOnceCallbackImpl(Tuple && tuple)
```

AST · строки 56–63

```
57 Возвращает [tuple = std::forward<Tuple>(tuple)](auto&&... args) -> decltype(auto) { return RunImpl( std::move(::base::gmock_callback_support_internal::get<I>(args...)), tuple); }
```

<a id="sym-1997337"></a>

## base::gmock_callback_support_internal::RunOnceCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 71 · function

```
auto base::gmock_callback_support_internal::RunOnceCallbackImpl(Tuple && tuple)
```

AST · строки 71–85

```
74 Объявляет — auto tuple_ptr = base::MakeRefCounted<base::RefCountedData<Tuple>>( std::forward<Tuple>(tuple));
76 Возвращает [tuple_ptr = std::move(tuple_ptr)](auto&&... args) mutable -> decltype(auto) { // Since running the action will move out of the arguments, `tuple_ptr` is // nulled out, so that attempting to run it twice will result in a run-time // crash. return RunImpl( std::move(::base::gmock_callback_support_internal::get<I>(args...)), std::move(std::exchange(tuple_ptr, nullptr)->data)); }
```

<a id="sym-1997338"></a>

## base::gmock_callback_support_internal::RunRepeatingCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 91 · function

```
auto base::gmock_callback_support_internal::RunRepeatingCallbackImpl(Tuple && tuple)
```

AST · строки 91–97

```
92 Возвращает [tuple = std::forward<Tuple>(tuple)](auto&&... args) -> decltype(auto) { return RunImpl(::base::gmock_callback_support_internal::get<I>(args...), tuple); }
```

<a id="sym-1997339"></a>

## base::test::ACTION_P

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 116 · function

```
base::test::ACTION_P(RunClosure,closure)
```

Передаёт управление closure.Run без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает closure.Run()
```

<a id="sym-1997340"></a>

## base::test::RunOnceClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 122 · function

```
auto base::test::RunOnceClosure(base::OnceClosure cb)
```

AST · строки 122–132

```
125 Операция — using RefCountedOnceClosure = base::RefCountedData<base::OnceClosure>;
126 Объявляет — scoped_refptr<RefCountedOnceClosure> copyable_cb = base::MakeRefCounted<RefCountedOnceClosure>(std::move(cb));
128 Возвращает [copyable_cb](auto&&...) { CHECK(copyable_cb->data); std::move(copyable_cb->data).Run(); }
```

<a id="sym-1997341"></a>

## base::test::RunOnceClosure::__anone91a910d0102

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 128 · function

```
base::test::RunOnceClosure::__anone91a910d0102(auto&&...)
```

Лямбда AST · строки 128–131

```
128 Захват лямбды — [copyable_cb]
129 Вызывает CHECK(copyable_cb->data)
130 Вызывает std::move(copyable_cb->data).Run()
```

<a id="sym-1997342"></a>

## base::test::RunClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 137 · function

```
auto base::test::RunClosure()
```

AST · строки 137–141

```
138 Возвращает [](auto&&... args) -> decltype(auto) { return ::base::gmock_callback_support_internal::get<I>(args...).Run(); }
```

<a id="sym-1997343"></a>

## base::test::RunOnceClosure

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 144 · function

```
auto base::test::RunOnceClosure()
```

AST · строки 144–149

```
145 Возвращает [](auto&&... args) -> decltype(auto) { return std::move(::base::gmock_callback_support_internal::get<I>(args...)) .Run(); }
```

<a id="sym-1997344"></a>

## base::test::RunOnceCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 184 · function

```
auto base::test::RunOnceCallback(RunArgs &&...run_args)
```

AST · строки 184–187

```
185 Возвращает ::base::gmock_callback_support_internal::RunOnceCallbackImpl<I>( std::make_tuple(std::forward<RunArgs>(run_args)...))
```

<a id="sym-1997345"></a>

## base::test::RunCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_callback_support.h, строка 190 · function

```
auto base::test::RunCallback(RunArgs &&...run_args)
```

AST · строки 190–193

```
191 Возвращает ::base::gmock_callback_support_internal::RunRepeatingCallbackImpl<I>( std::make_tuple(std::forward<RunArgs>(run_args)...))
```

<a id="sym-1997346"></a>

## MoveArg

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_move_support.h, строка 15 · function

```
auto MoveArg(T * out)
```

AST · строки 15–19

```
16 Возвращает [out](auto&&... args) { *out = std::move(std::get<I>(std::tie(args...))); }
```

<a id="sym-1997347"></a>

## MoveArg::__anon75954a370102

Source/ThirdParty/WebRTC/5414/Include/base/test/gmock_move_support.h, строка 16 · function

```
MoveArg::__anon75954a370102(auto&&... args)
```

Лямбда AST · строки 16–18

```
16 Захват лямбды — [out]
17 Записывает в *out значение std::move(std::get<I>(std::tie(args...)))
```

<a id="sym-1997348"></a>

## base::AddLinkToTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_links.h, строка 24 · prototype

```
void base::AddLinkToTestResult(const std::string & name,const std::string & url)
```

Комментарий исходника

```
Add a link in the gtest xml output.
Only call this from a gtest test body with the same thread as the test.
Only works on desktop.
A test can call this function when the test generates a link and save it
as part of the test result.
Example: AddLinkToTestResult("image_link",
"https://example_googlestorage/test.png") can mean a test generates an image
with the url.
|name| is the link name. It should be unique in one test case. Name will
be displayed on test result page(Milo). |name| should only contains
ascii-letters, ascii-digits, '/' and '_'.
|url| the actual url.
```

<a id="sym-1997349"></a>

## base::TestIdentifier::TestIdentifier

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 97 · prototype

```
base::TestIdentifier::TestIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997350"></a>

## base::TestIdentifier::TestIdentifier

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 98 · prototype

```
base::TestIdentifier::TestIdentifier(const TestIdentifier & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997351"></a>

## base::TestIdentifier::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 99 · prototype

```
TestIdentifier & base::TestIdentifier::operator =(const TestIdentifier & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997352"></a>

## base::FormatFullTestName

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 109 · prototype

```
std::string base::FormatFullTestName(const std::string & test_case_name,const std::string & test_name)
```

Комментарий исходника

```
Constructs a full test name given a test case name and a test name,
e.g. for test case "A" and test name "B" returns "A.B".
```

<a id="sym-1997353"></a>

## base::TestNameWithoutDisabledPrefix

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 115 · prototype

```
std::string base::TestNameWithoutDisabledPrefix(const std::string & full_test_name)
```

Комментарий исходника

```
Returns the full test name with the "DISABLED_" prefix stripped out.
e.g. for the full test names "A.DISABLED_B", "DISABLED_A.B", and
"DISABLED_A.DISABLED_B", returns "A.B".
```

<a id="sym-1997354"></a>

## base::GetCompiledInTests

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 119 · prototype

```
std::vector<TestIdentifier> base::GetCompiledInTests()
```

Комментарий исходника

```
Returns a vector of gtest-based tests compiled into
current executable.
```

<a id="sym-1997355"></a>

## base::WriteCompiledInTestsToFile

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 123 · prototype

```
bool base::WriteCompiledInTestsToFile(const FilePath & path)
```

Комментарий исходника

```
Writes the list of gtest-based tests compiled into
current executable as a JSON file. Returns true on success.
```

<a id="sym-1997356"></a>

## base::ReadTestNamesFromFile

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_util.h, строка 127 · prototype

```
bool base::ReadTestNamesFromFile(const FilePath & path,std::vector<TestIdentifier> * output)
```

Комментарий исходника

```
Reads the list of gtest-based tests from |path| into |output|.
Returns true on success.
```

<a id="sym-1997357"></a>

## base::XmlUnitTestResultPrinter::XmlUnitTestResultPrinter

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 22 · prototype

```
base::XmlUnitTestResultPrinter::XmlUnitTestResultPrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997358"></a>

## base::XmlUnitTestResultPrinter::XmlUnitTestResultPrinter

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 24 · prototype

```
base::XmlUnitTestResultPrinter::XmlUnitTestResultPrinter(const XmlUnitTestResultPrinter &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997359"></a>

## base::XmlUnitTestResultPrinter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 25 · prototype

```
XmlUnitTestResultPrinter & base::XmlUnitTestResultPrinter::operator =(const XmlUnitTestResultPrinter &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997360"></a>

## base::XmlUnitTestResultPrinter::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 29 · prototype

```
XmlUnitTestResultPrinter * base::XmlUnitTestResultPrinter::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997361"></a>

## base::XmlUnitTestResultPrinter::AddLink

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 34 · prototype

```
void base::XmlUnitTestResultPrinter::AddLink(const std::string & name,const std::string & url)
```

Комментарий исходника

```
Add link in the gtest xml output.
Please see AddLinkToTestResult in gtest_links.h for detailed
explanation and usage.
```

<a id="sym-1997362"></a>

## base::XmlUnitTestResultPrinter::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 37 · prototype

```
bool base::XmlUnitTestResultPrinter::Initialize(const FilePath & output_file_path)
```

Комментарий исходника

```
Must be called before adding as a listener. Returns true on success.
```

<a id="sym-1997363"></a>

## base::XmlUnitTestResultPrinter::OnAssert

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 40 · prototype

```
void base::XmlUnitTestResultPrinter::OnAssert(const char * file,int line,const std::string & summary,const std::string & message)
```

Комментарий исходника

```
CHECK/DCHECK failed. Print file/line and message to the xml.
```

<a id="sym-1997364"></a>

## base::XmlUnitTestResultPrinter::OnTestCaseStart

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 47 · prototype

```
void base::XmlUnitTestResultPrinter::OnTestCaseStart(const testing::TestCase & test_case)
```

Комментарий исходника

```
testing::EmptyTestEventListener:
```

<a id="sym-1997365"></a>

## base::XmlUnitTestResultPrinter::OnTestStart

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 48 · prototype

```
void base::XmlUnitTestResultPrinter::OnTestStart(const testing::TestInfo & test_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997366"></a>

## base::XmlUnitTestResultPrinter::OnTestEnd

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 49 · prototype

```
void base::XmlUnitTestResultPrinter::OnTestEnd(const testing::TestInfo & test_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997367"></a>

## base::XmlUnitTestResultPrinter::OnTestCaseEnd

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 50 · prototype

```
void base::XmlUnitTestResultPrinter::OnTestCaseEnd(const testing::TestCase & test_case)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997368"></a>

## base::XmlUnitTestResultPrinter::WriteTestPartResult

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_unittest_result_printer.h, строка 52 · prototype

```
void base::XmlUnitTestResultPrinter::WriteTestPartResult(const char * file,int line,testing::TestPartResult::Type type,const std::string & summary,const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997369"></a>

## base::ProcessGTestOutput

Source/ThirdParty/WebRTC/5414/Include/base/test/gtest_xml_util.h, строка 19 · prototype

```
bool base::ProcessGTestOutput(const base::FilePath & output_file,std::vector<TestResult> * results,bool * crashed)
```

Комментарий исходника

```
Produces a vector of test results based on GTest output file.
Returns true iff the output file exists and has been successfully parsed.
On successful return and if non-null, |crashed| is set to true if the test
results are valid but incomplete.
```

<a id="sym-1997370"></a>

## base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 25 · prototype

```
base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997371"></a>

## base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 26 · prototype

```
base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale(const std::string & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997372"></a>

## base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 27 · prototype

```
base::test::ScopedRestoreICUDefaultLocale::ScopedRestoreICUDefaultLocale(const ScopedRestoreICUDefaultLocale &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997373"></a>

## base::test::ScopedRestoreICUDefaultLocale::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 28 · prototype

```
ScopedRestoreICUDefaultLocale & base::test::ScopedRestoreICUDefaultLocale::operator =(const ScopedRestoreICUDefaultLocale &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997374"></a>

## base::test::ScopedRestoreICUDefaultLocale::~ScopedRestoreICUDefaultLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 30 · prototype

```
base::test::ScopedRestoreICUDefaultLocale::~ScopedRestoreICUDefaultLocale()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997375"></a>

## base::test::ScopedRestoreDefaultTimezone::ScopedRestoreDefaultTimezone

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 41 · prototype

```
base::test::ScopedRestoreDefaultTimezone::ScopedRestoreDefaultTimezone(const char * zoneid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997376"></a>

## base::test::ScopedRestoreDefaultTimezone::~ScopedRestoreDefaultTimezone

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 42 · prototype

```
base::test::ScopedRestoreDefaultTimezone::~ScopedRestoreDefaultTimezone()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997377"></a>

## base::test::ScopedRestoreDefaultTimezone::ScopedRestoreDefaultTimezone

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 44 · prototype

```
base::test::ScopedRestoreDefaultTimezone::ScopedRestoreDefaultTimezone(const ScopedRestoreDefaultTimezone &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997378"></a>

## base::test::ScopedRestoreDefaultTimezone::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 45 · prototype

```
ScopedRestoreDefaultTimezone & base::test::ScopedRestoreDefaultTimezone::operator =(const ScopedRestoreDefaultTimezone &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997379"></a>

## base::test::InitializeICUForTesting

Source/ThirdParty/WebRTC/5414/Include/base/test/icu_test_util.h, строка 52 · prototype

```
void base::test::InitializeICUForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997380"></a>

## base::TestLauncherDelegate::GetTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 51 · prototype

```
bool base::TestLauncherDelegate::GetTests(std::vector<TestIdentifier> * output)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997381"></a>

## base::TestLauncherDelegate::ProcessTestResults

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 54 · function

```
void base::TestLauncherDelegate::ProcessTestResults(std::vector<TestResult> & test_results,TimeDelta elapsed_time)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1997382"></a>

## base::TestLauncherDelegate::GetCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 60 · prototype

```
CommandLine base::TestLauncherDelegate::GetCommandLine(const std::vector<std::string> & test_names,const FilePath & temp_dir,FilePath * output_file)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997383"></a>

## base::TestLauncherDelegate::OnTestTimedOut

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 67 · function

```
void base::TestLauncherDelegate::OnTestTimedOut(const CommandLine & cmd_line)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1997384"></a>

## base::TestLauncherDelegate::GetWrapper

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 71 · prototype

```
std::string base::TestLauncherDelegate::GetWrapper()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997385"></a>

## base::TestLauncherDelegate::GetLaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 75 · prototype

```
int base::TestLauncherDelegate::GetLaunchOptions()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997386"></a>

## base::TestLauncherDelegate::GetTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 78 · prototype

```
TimeDelta base::TestLauncherDelegate::GetTimeout()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997387"></a>

## base::TestLauncherDelegate::GetBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 81 · prototype

```
size_t base::TestLauncherDelegate::GetBatchSize()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997388"></a>

## base::TestLauncherDelegate::ShouldRunTest

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 84 · prototype

```
bool base::TestLauncherDelegate::ShouldRunTest(const TestIdentifier & test)
```

Комментарий исходника

```
Returns true if test should run.
```

<a id="sym-1997389"></a>

## base::TestLauncherDelegate::~TestLauncherDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 87 · prototype

```
base::TestLauncherDelegate::~TestLauncherDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997390"></a>

## base::TestLauncher::LaunchOptions::LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 109 · prototype

```
base::TestLauncher::LaunchOptions::LaunchOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997391"></a>

## base::TestLauncher::LaunchOptions::LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 110 · prototype

```
base::TestLauncher::LaunchOptions::LaunchOptions(const LaunchOptions & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997392"></a>

## base::TestLauncher::LaunchOptions::~LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 111 · prototype

```
base::TestLauncher::LaunchOptions::~LaunchOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997393"></a>

## base::TestLauncher::TestLauncher

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 126 · prototype

```
base::TestLauncher::TestLauncher(TestLauncherDelegate * launcher_delegate,size_t parallel_jobs,size_t retry_limit=1U)
```

Комментарий исходника

```
Constructor. |parallel_jobs| is the limit of simultaneous parallel test
jobs. |retry_limit| is the default limit of retries for bots or all tests.
```

<a id="sym-1997394"></a>

## base::TestLauncher::TestLauncher

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 130 · prototype

```
base::TestLauncher::TestLauncher(const TestLauncher &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997395"></a>

## base::TestLauncher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 131 · prototype

```
TestLauncher & base::TestLauncher::operator =(const TestLauncher &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997396"></a>

## base::TestLauncher::~TestLauncher

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 134 · prototype

```
base::TestLauncher::~TestLauncher()
```

Комментарий исходника

```
virtual to mock in testing.
```

<a id="sym-1997397"></a>

## base::TestLauncher::Run

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 139 · prototype

```
bool base::TestLauncher::Run(CommandLine * command_line=nullptr)
```

Комментарий исходника

```
Runs the launcher. Must be called at most once.
command_line is null by default.
if null, uses command line for current process.
```

<a id="sym-1997398"></a>

## base::TestLauncher::LaunchChildGTestProcess

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 149 · prototype

```
void base::TestLauncher::LaunchChildGTestProcess(scoped_refptr<TaskRunner> task_runner,const std::vector<std::string> & test_names,const FilePath & task_temp_dir,const FilePath & child_temp_dir)
```

Комментарий исходника

```
Launches a child process (assumed to be gtest-based binary) which runs
tests indicated by |test_names|.
|task_runner| is used to post results back to the launcher on the main
thread. |task_temp_dir| is used for child process files such as user data,
result file, and flag_file. |child_temp_dir|, if not empty, specifies a
directory (within task_temp_dir) that the child process will use as its
process-wide temporary directory.
virtual to mock in testing.
```

<a id="sym-1997399"></a>

## base::TestLauncher::OnTestFinished

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 156 · prototype

```
void base::TestLauncher::OnTestFinished(const TestResult & result)
```

Комментарий исходника

```
Called when a test has finished running.
```

<a id="sym-1997400"></a>

## base::TestLauncher::SupportsPerChildTempDirs

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 160 · function

```
bool base::TestLauncher::SupportsPerChildTempDirs()
```

AST · строки 160–167

```
161 Ветка препроцессора — #if BUILDFLAG(IS_WIN)
162   Возвращает true
163   Ветка препроцессора — #else
165     Возвращает false
```

<a id="sym-1997401"></a>

## base::TestLauncher::Init

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 170 · prototype

```
bool base::TestLauncher::Init(CommandLine * command_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997402"></a>

## base::TestLauncher::InitTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 175 · prototype

```
bool base::TestLauncher::InitTests()
```

Комментарий исходника

```
Gets tests from the delegate, and converts to TestInfo objects.
Catches and logs uninstantiated parameterized tests.
Returns false if delegate fails to return tests.
```

<a id="sym-1997403"></a>

## base::TestLauncher::ShuffleTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 182 · prototype

```
bool base::TestLauncher::ShuffleTests(CommandLine * command_line)
```

Комментарий исходника

```
Some of the TestLauncherDelegate implementations don't call into gtest
until they've already split into test-specific processes. This results
in gtest's native shuffle implementation attempting to shuffle one test.
Shuffling the list of tests in the test launcher (before the delegate
gets involved) ensures that the entire shard is shuffled.
```

<a id="sym-1997404"></a>

## base::TestLauncher::ProcessAndValidateTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 190 · prototype

```
bool base::TestLauncher::ProcessAndValidateTests()
```

Комментарий исходника

```
Move all PRE_ tests prior to the final test in order.
Validate tests names. This includes no name conflict between tests
without DISABLED_ prefix, and orphaned PRE_ tests.
Add all tests and disabled tests names to result tracker.
Filter Disabled tests if not flagged to run.
Returns false if any violation is found.
```

<a id="sym-1997405"></a>

## base::TestLauncher::RunTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 193 · prototype

```
void base::TestLauncher::RunTests()
```

Комментарий исходника

```
Runs all tests in current iteration.
```

<a id="sym-1997406"></a>

## base::TestLauncher::PrintFuzzyMatchingTestNames

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 196 · prototype

```
void base::TestLauncher::PrintFuzzyMatchingTestNames()
```

Комментарий исходника

```
Print test names that almost match a filter (matches *<filter>*).
```

<a id="sym-1997407"></a>

## base::TestLauncher::RunRetryTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 200 · prototype

```
bool base::TestLauncher::RunRetryTests()
```

Комментарий исходника

```
Retry to run tests that failed during RunTests.
Returns false if retry still fails or unable to start.
```

<a id="sym-1997408"></a>

## base::TestLauncher::CombinePositiveTestFilters

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 202 · prototype

```
void base::TestLauncher::CombinePositiveTestFilters(std::vector<std::string> filter_a,std::vector<std::string> filter_b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997409"></a>

## base::TestLauncher::OnTestIterationStart

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 206 · prototype

```
void base::TestLauncher::OnTestIterationStart()
```

Комментарий исходника

```
Rest counters, retry tests list, and test result tracker.
```

<a id="sym-1997410"></a>

## base::TestLauncher::OnShutdownPipeReadable

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 209 · prototype

```
void base::TestLauncher::OnShutdownPipeReadable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997411"></a>

## base::TestLauncher::MaybeSaveSummaryAsJSON

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 213 · prototype

```
void base::TestLauncher::MaybeSaveSummaryAsJSON(const std::vector<std::string> & additional_tags)
```

Комментарий исходника

```
Saves test results summary as JSON if requested from command line.
```

<a id="sym-1997412"></a>

## base::TestLauncher::OnTestIterationFinished

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 216 · prototype

```
void base::TestLauncher::OnTestIterationFinished()
```

Комментарий исходника

```
Called when a test iteration is finished.
```

<a id="sym-1997413"></a>

## base::TestLauncher::OnOutputTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 219 · prototype

```
void base::TestLauncher::OnOutputTimeout()
```

Комментарий исходника

```
Called by the delay timer when no output was made for a while.
```

<a id="sym-1997414"></a>

## base::TestLauncher::CreateAndStartThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 224 · prototype

```
void base::TestLauncher::CreateAndStartThreadPool(size_t num_parallel_jobs)
```

Комментарий исходника

```
Creates and starts a ThreadPoolInstance with |num_parallel_jobs| dedicated
to foreground blocking tasks (corresponds to the traits used to launch and
wait for child processes). virtual to mock in testing.
```

<a id="sym-1997415"></a>

## base::TestLauncher::ProcessTestResults

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 236 · prototype

```
void base::TestLauncher::ProcessTestResults(const std::vector<std::string> & test_names,const FilePath & result_file,const std::string & output,TimeDelta elapsed_time,int exit_code,bool was_timeout,PlatformThreadId thread_id,int process_num,int leaked_items)
```

Комментарий исходника

```
Callback to receive result of a test.
|result_file| is a path to xml file written by child process.
It contains information about test and failed
EXPECT/ASSERT/DCHECK statements. Test launcher parses that
file to get additional information about test run (status,
error-messages, stack-traces and file/line for failures).
|thread_id| is the actual worker thread that launching the child process.
|process_num| is a sequence number of the process executed in the run.
|leaked_items| is the number of files and/or directories remaining in the
child process's temporary directory upon its termination.
```

<a id="sym-1997416"></a>

## base::TestLauncher::CollectTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 246 · prototype

```
std::vector<std::string> base::TestLauncher::CollectTests()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997417"></a>

## base::ResultWatcher::ResultWatcher

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 340 · prototype

```
base::ResultWatcher::ResultWatcher(FilePath result_file,size_t num_tests)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997418"></a>

## base::ResultWatcher::PollUntilDone

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 344 · prototype

```
bool base::ResultWatcher::PollUntilDone(TimeDelta timeout_per_test)
```

Комментарий исходника

```
Poll the incomplete result file, blocking until the batch completes or a
test timed out. Returns true iff no tests timed out.
```

<a id="sym-1997419"></a>

## base::ResultWatcher::WaitWithTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 348 · prototype

```
bool base::ResultWatcher::WaitWithTimeout(TimeDelta timeout)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997420"></a>

## base::ResultWatcher::PollOnce

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 357 · prototype

```
TimeDelta base::ResultWatcher::PollOnce(TimeDelta timeout_per_test)
```

Комментарий исходника

```
Read the results, check if a timeout occurred, and then return how long
the polling loop should wait for. A nonpositive return value indicates a
timeout (i.e., the next check is overdue).

If a timeout did not occur, this method tries to schedule the next check
for `timeout_per_test` since the last test completed.
```

<a id="sym-1997421"></a>

## base::ResultWatcher::LatestCompletionTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 361 · prototype

```
Time base::ResultWatcher::LatestCompletionTimestamp(const std::vector<TestResult> & test_results)
```

Комментарий исходника

```
Get the timestamp of the test that completed most recently. If no tests
have completed, return the null time.
```

<a id="sym-1997422"></a>

## base::NumParallelJobs

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 375 · prototype

```
size_t base::NumParallelJobs(unsigned int cores_per_job)
```

Комментарий исходника

```
Return the number of parallel jobs to use, or 0U in case of error.
```

<a id="sym-1997423"></a>

## base::GetTestOutputSnippet

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 378 · prototype

```
std::string base::GetTestOutputSnippet(const TestResult & result,const std::string & full_output)
```

Комментарий исходника

```
Extract part from |full_output| that applies to |result|.
```

<a id="sym-1997424"></a>

## base::TruncateSnippetFocused

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher.h, строка 383 · prototype

```
std::string base::TruncateSnippetFocused(const base::StringPiece snippet,size_t byte_limit)
```

Комментарий исходника

```
Truncates a snippet to approximately the allowed length, while trying to
retain fatal messages. Exposed for testing only.
```

<a id="sym-1997425"></a>

## base::test_launcher_utils::ValidateKeyValue

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 23 · prototype

```
bool base::test_launcher_utils::ValidateKeyValue(const Value::Dict & dict,const std::string & key,const std::string & expected_value)
```

Комментарий исходника

```
Validate |dict_value| value in |key| is equal to |expected_value|
```

<a id="sym-1997426"></a>

## base::test_launcher_utils::ValidateKeyValue

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 28 · prototype

```
bool base::test_launcher_utils::ValidateKeyValue(const Value::Dict & dict,const std::string & key,int64_t expected_value)
```

Комментарий исходника

```
Validate |dict_value| value in |key| is equal to |expected_value|
```

<a id="sym-1997427"></a>

## base::test_launcher_utils::ValidateTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 35 · prototype

```
bool base::test_launcher_utils::ValidateTestResult(const Value::Dict & iteration_data,const std::string & test_name,const std::string & status,size_t result_part_count,bool have_running_info=true)
```

Комментарий исходника

```
Validate |iteration_data| contains one test result under |test_name|
with |status|, |result_part_count| number of result parts and additional
fields that only generated after execution when |have_running_info|.
```

<a id="sym-1997428"></a>

## base::test_launcher_utils::ValidateTestLocations

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 42 · prototype

```
bool base::test_launcher_utils::ValidateTestLocations(const Value::Dict & test_locations,const std::string & test_case_name)
```

Комментарий исходника

```
Validate test_locations contains all tests in |test_case_name|.
```

<a id="sym-1997429"></a>

## base::test_launcher_utils::ValidateTestLocation

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 46 · prototype

```
bool base::test_launcher_utils::ValidateTestLocation(const Value::Dict & test_locations,const std::string & test_name,const std::string & file,int line)
```

Комментарий исходника

```
Validate test_locations contains the correct file name and line number.
```

<a id="sym-1997430"></a>

## base::test_launcher_utils::ReadSummary

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_test_utils.h, строка 52 · prototype

```
absl::optional<Value::Dict> base::test_launcher_utils::ReadSummary(const FilePath & path)
```

Комментарий исходника

```
Read json output file of test launcher.
```

<a id="sym-1997431"></a>

## base::TestLauncherTracer::TestLauncherTracer

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 23 · prototype

```
base::TestLauncherTracer::TestLauncherTracer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997432"></a>

## base::TestLauncherTracer::TestLauncherTracer

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 25 · prototype

```
base::TestLauncherTracer::TestLauncherTracer(const TestLauncherTracer &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997433"></a>

## base::TestLauncherTracer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 26 · prototype

```
TestLauncherTracer & base::TestLauncherTracer::operator =(const TestLauncherTracer &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997434"></a>

## base::TestLauncherTracer::~TestLauncherTracer

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 28 · prototype

```
base::TestLauncherTracer::~TestLauncherTracer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997435"></a>

## base::TestLauncherTracer::RecordProcessExecution

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 33 · prototype

```
int base::TestLauncherTracer::RecordProcessExecution(TimeTicks start_time,TimeDelta duration)
```

Комментарий исходника

```
Records an event corresponding to test process execution.
Return the sequence num of the process executed. The sequence num is also
used as part of the event name been recorded.
```

<a id="sym-1997436"></a>

## base::TestLauncherTracer::Dump

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_launcher_tracer.h, строка 36 · prototype

```
bool base::TestLauncherTracer::Dump(const FilePath & path)
```

Комментарий исходника

```
Dumps trace data as JSON. Returns true on success.
```

<a id="sym-1997437"></a>

## base::TestResultPart::TestResultPart

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 28 · prototype

```
base::TestResultPart::TestResultPart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997438"></a>

## base::TestResultPart::~TestResultPart

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 29 · prototype

```
base::TestResultPart::~TestResultPart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997439"></a>

## base::TestResultPart::TestResultPart

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 31 · prototype

```
base::TestResultPart::TestResultPart(const TestResultPart & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997440"></a>

## base::TestResultPart::TestResultPart

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 32 · prototype

```
base::TestResultPart::TestResultPart(TestResultPart && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997441"></a>

## base::TestResultPart::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 33 · prototype

```
TestResultPart & base::TestResultPart::operator =(const TestResultPart & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997442"></a>

## base::TestResultPart::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 34 · prototype

```
TestResultPart & base::TestResultPart::operator =(TestResultPart && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997443"></a>

## base::TestResultPart::TypeFromString

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 37 · prototype

```
bool base::TestResultPart::TypeFromString(const std::string & str,Type * type)
```

Комментарий исходника

```
Convert type to string and back.
```

<a id="sym-1997444"></a>

## base::TestResultPart::TypeAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 38 · prototype

```
std::string base::TestResultPart::TypeAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997445"></a>

## base::TestResult::TestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 65 · prototype

```
base::TestResult::TestResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997446"></a>

## base::TestResult::~TestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 66 · prototype

```
base::TestResult::~TestResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997447"></a>

## base::TestResult::TestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 68 · prototype

```
base::TestResult::TestResult(const TestResult & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997448"></a>

## base::TestResult::TestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 69 · prototype

```
base::TestResult::TestResult(TestResult && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997449"></a>

## base::TestResult::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 70 · prototype

```
TestResult & base::TestResult::operator =(const TestResult & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997450"></a>

## base::TestResult::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 71 · prototype

```
TestResult & base::TestResult::operator =(TestResult && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997451"></a>

## base::TestResult::StatusAsString

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 74 · prototype

```
std::string base::TestResult::StatusAsString() const
```

Комментарий исходника

```
Returns the test status as string (e.g. for display).
```

<a id="sym-1997452"></a>

## base::TestResult::GetTestName

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 77 · prototype

```
std::string base::TestResult::GetTestName() const
```

Комментарий исходника

```
Returns the test name (e.g. "B" for "A.B").
```

<a id="sym-1997453"></a>

## base::TestResult::GetTestCaseName

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 80 · prototype

```
std::string base::TestResult::GetTestCaseName() const
```

Комментарий исходника

```
Returns the test case name (e.g. "A" for "A.B").
```

<a id="sym-1997454"></a>

## base::TestResult::AddLink

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 84 · prototype

```
void base::TestResult::AddLink(const std::string & name,const std::string & url)
```

Комментарий исходника

```
Add link in the xml output.
See more in gtest_links.h.
```

<a id="sym-1997455"></a>

## base::TestResult::AddProperty

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 87 · prototype

```
void base::TestResult::AddProperty(const std::string & name,const std::string & value)
```

Комментарий исходника

```
Add property in the xml output.
```

<a id="sym-1997456"></a>

## base::TestResult::completed

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_result.h, строка 92 · function

```
bool base::TestResult::completed() const
```

AST · строки 92–97

```
93 Возвращает status == TEST_SUCCESS || status == TEST_FAILURE || status == TEST_FAILURE_ON_EXIT || status == TEST_EXCESSIVE_OUTPUT
```

<a id="sym-1997457"></a>

## base::TestResultsTracker::TestResultsTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 36 · prototype

```
base::TestResultsTracker::TestResultsTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997458"></a>

## base::TestResultsTracker::TestResultsTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 38 · prototype

```
base::TestResultsTracker::TestResultsTracker(const TestResultsTracker &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997459"></a>

## base::TestResultsTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 39 · prototype

```
TestResultsTracker & base::TestResultsTracker::operator =(const TestResultsTracker &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997460"></a>

## base::TestResultsTracker::~TestResultsTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 41 · prototype

```
base::TestResultsTracker::~TestResultsTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997461"></a>

## base::TestResultsTracker::Init

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 45 · prototype

```
bool base::TestResultsTracker::Init(const CommandLine & command_line)
```

Комментарий исходника

```
Initialize the result tracker. Must be called exactly once before
calling any other methods. Returns true on success.
```

<a id="sym-1997462"></a>

## base::TestResultsTracker::OnTestIterationStarting

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 48 · prototype

```
void base::TestResultsTracker::OnTestIterationStarting()
```

Комментарий исходника

```
Called when a test iteration is starting.
```

<a id="sym-1997463"></a>

## base::TestResultsTracker::AddTest

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 52 · prototype

```
void base::TestResultsTracker::AddTest(const std::string & test_name)
```

Комментарий исходника

```
Adds |test_name| to the set of discovered tests (this includes all tests
present in the executable, not necessarily run).
```

<a id="sym-1997464"></a>

## base::TestResultsTracker::AddDisabledTest

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 55 · prototype

```
void base::TestResultsTracker::AddDisabledTest(const std::string & test_name)
```

Комментарий исходника

```
Adds |test_name| to the set of disabled tests.
```

<a id="sym-1997465"></a>

## base::TestResultsTracker::AddTestLocation

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 59 · prototype

```
void base::TestResultsTracker::AddTestLocation(const std::string & test_name,const std::string & file,int line)
```

Комментарий исходника

```
Adds location for the |test_name|. Locations are required for all tests run
in a given shard, by both the TestLauncher and its delegate.
```

<a id="sym-1997466"></a>

## base::TestResultsTracker::AddTestPlaceholder

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 65 · prototype

```
void base::TestResultsTracker::AddTestPlaceholder(const std::string & test_name)
```

Комментарий исходника

```
Adds placeholder for the |test_name|. Placeholders are required for all
tests that are expected to produce results in a given shard.
```

<a id="sym-1997467"></a>

## base::TestResultsTracker::AddTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 68 · prototype

```
void base::TestResultsTracker::AddTestResult(const TestResult & result)
```

Комментарий исходника

```
Adds |result| to the stored test results.
```

<a id="sym-1997468"></a>

## base::TestResultsTracker::AddLeakedItems

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 72 · prototype

```
void base::TestResultsTracker::AddLeakedItems(int count,const std::vector<std::string> & test_names)
```

Комментарий исходника

```
Adds to the current iteration the fact that |count| items were leaked by
one or more tests in |test_names| in its temporary directory.
```

<a id="sym-1997469"></a>

## base::TestResultsTracker::GeneratePlaceholderIteration

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 78 · prototype

```
void base::TestResultsTracker::GeneratePlaceholderIteration()
```

Комментарий исходника

```
Even when no iterations have occurred, we still want to generate output
data with "NOTRUN" status for each test. This method generates a
placeholder iteration. The first iteration will overwrite the data in the
placeholder iteration.
```

<a id="sym-1997470"></a>

## base::TestResultsTracker::PrintSummaryOfCurrentIteration

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 81 · prototype

```
void base::TestResultsTracker::PrintSummaryOfCurrentIteration() const
```

Комментарий исходника

```
Prints a summary of current test iteration to stdout.
```

<a id="sym-1997471"></a>

## base::TestResultsTracker::PrintSummaryOfAllIterations

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 84 · prototype

```
void base::TestResultsTracker::PrintSummaryOfAllIterations() const
```

Комментарий исходника

```
Prints a summary of all test iterations (not just the last one) to stdout.
```

<a id="sym-1997472"></a>

## base::TestResultsTracker::AddGlobalTag

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 88 · prototype

```
void base::TestResultsTracker::AddGlobalTag(const std::string & tag)
```

Комментарий исходника

```
Adds a string tag to the JSON summary. This is intended to indicate
conditions that affect the entire test run, as opposed to individual tests.
```

<a id="sym-1997473"></a>

## base::TestResultsTracker::SaveSummaryAsJSON

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 93 · prototype

```
bool base::TestResultsTracker::SaveSummaryAsJSON(const FilePath & path,const std::vector<std::string> & additional_tags) const
```

Комментарий исходника

```
Saves a JSON summary of all test iterations results to |path|. Adds
|additional_tags| to the summary (just for this invocation). Returns
true on success.
```

<a id="sym-1997474"></a>

## base::TestResultsTracker::GetTestStatusMapForCurrentIteration

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 102 · prototype

```
TestStatusMap base::TestResultsTracker::GetTestStatusMapForCurrentIteration() const
```

Комментарий исходника

```
Returns a test status map (see above) for current test iteration.
```

<a id="sym-1997475"></a>

## base::TestResultsTracker::GetTestStatusMapForAllIterations

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 105 · prototype

```
TestStatusMap base::TestResultsTracker::GetTestStatusMapForAllIterations() const
```

Комментарий исходника

```
Returns a test status map (see above) for all test iterations.
```

<a id="sym-1997476"></a>

## base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 108 · prototype

```
base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES(TestResultsTrackerTest,SaveSummaryAsJSONWithLinkInResult)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997477"></a>

## base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 110 · prototype

```
base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES(TestResultsTrackerTest,SaveSummaryAsJSONWithPropertyInResult)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997478"></a>

## base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 112 · prototype

```
base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES(TestResultsTrackerTest,SaveSummaryAsJSONWithOutTimestampInResult)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997479"></a>

## base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 114 · prototype

```
base::TestResultsTracker::FRIEND_TEST_ALL_PREFIXES(TestResultsTrackerTest,SaveSummaryAsJSONWithTimestampInResult)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997480"></a>

## base::TestResultsTracker::GetTestStatusForIteration

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 116 · prototype

```
void base::TestResultsTracker::GetTestStatusForIteration(int iteration,TestStatusMap * map) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997481"></a>

## base::TestResultsTracker::PrintTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 119 · prototype

```
void base::TestResultsTracker::PrintTests(InputIterator first,InputIterator last,const std::string & description) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997482"></a>

## base::TestResultsTracker::PrintLeaks

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 122 · prototype

```
void base::TestResultsTracker::PrintLeaks(int count,const std::vector<std::string> & test_names) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997483"></a>

## base::TestResultsTracker::AggregateTestResult::AggregateTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 125 · prototype

```
base::TestResultsTracker::AggregateTestResult::AggregateTestResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997484"></a>

## base::TestResultsTracker::AggregateTestResult::AggregateTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 126 · prototype

```
base::TestResultsTracker::AggregateTestResult::AggregateTestResult(const AggregateTestResult & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997485"></a>

## base::TestResultsTracker::AggregateTestResult::~AggregateTestResult

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 127 · prototype

```
base::TestResultsTracker::AggregateTestResult::~AggregateTestResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997486"></a>

## base::TestResultsTracker::PerIterationData::PerIterationData

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 133 · prototype

```
base::TestResultsTracker::PerIterationData::PerIterationData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997487"></a>

## base::TestResultsTracker::PerIterationData::PerIterationData

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 134 · prototype

```
base::TestResultsTracker::PerIterationData::PerIterationData(const PerIterationData & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997488"></a>

## base::TestResultsTracker::PerIterationData::~PerIterationData

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 135 · prototype

```
base::TestResultsTracker::PerIterationData::~PerIterationData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997489"></a>

## base::TestResultsTracker::CodeLocation::CodeLocation

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/test_results_tracker.h, строка 146 · function

```
base::TestResultsTracker::CodeLocation::CodeLocation(const std::string & f,int l)
```

AST · строки 146–147

```
146 Инициализирует — : file(f), line(l)
146 Пустое тело функции.
```

<a id="sym-1997490"></a>

## base::LaunchUnitTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 28 · prototype

```
int base::LaunchUnitTests(int argc,char ** argv,RunTestSuiteCallback run_test_suite,size_t retry_limit=1U)
```

Комментарий исходника

```
Launches unit tests in given test suite. Returns exit code.
```

<a id="sym-1997491"></a>

## base::LaunchUnitTestsSerially

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 34 · prototype

```
int base::LaunchUnitTestsSerially(int argc,char ** argv,RunTestSuiteCallback run_test_suite)
```

Комментарий исходника

```
Same as above, but always runs tests serially.
```

<a id="sym-1997492"></a>

## base::LaunchUnitTestsWithOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 46 · prototype

```
int base::LaunchUnitTestsWithOptions(int argc,char ** argv,size_t parallel_jobs,int default_batch_limit,bool use_job_objects,RepeatingClosure timeout_callback,RunTestSuiteCallback run_test_suite)
```

Комментарий исходника

```
Launches unit tests in given test suite. Returns exit code.
|parallel_jobs| is the number of parallel test jobs.
|default_batch_limit| is the default size of test batch
(use 0 to disable batching).
|use_job_objects| determines whether to use job objects.
|timeout_callback| is called each time a test batch times out. It can be used
as a cue to print additional debugging information about the test system,
such as log files or the names of running processes.
```

<a id="sym-1997493"></a>

## base::LaunchUnitTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 57 · prototype

```
int base::LaunchUnitTests(int argc,wchar_t ** argv,bool use_job_objects,RunTestSuiteCallback run_test_suite)
```

Комментарий исходника

```
Launches unit tests in given test suite. Returns exit code.
|use_job_objects| determines whether to use job objects.
```

<a id="sym-1997494"></a>

## base::UnitTestPlatformDelegate::GetTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 68 · prototype

```
bool base::UnitTestPlatformDelegate::GetTests(std::vector<TestIdentifier> * output)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997495"></a>

## base::UnitTestPlatformDelegate::CreateResultsFile

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 72 · prototype

```
bool base::UnitTestPlatformDelegate::CreateResultsFile(const base::FilePath & temp_dir,base::FilePath * path)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997496"></a>

## base::UnitTestPlatformDelegate::CreateTemporaryFile

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 77 · prototype

```
bool base::UnitTestPlatformDelegate::CreateTemporaryFile(const base::FilePath & temp_dir,base::FilePath * path)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997497"></a>

## base::UnitTestPlatformDelegate::GetCommandLineForChildGTestProcess

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 83 · prototype

```
CommandLine base::UnitTestPlatformDelegate::GetCommandLineForChildGTestProcess(const std::vector<std::string> & test_names,const base::FilePath & output_file,const base::FilePath & flag_file)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997498"></a>

## base::UnitTestPlatformDelegate::GetWrapperForChildGTestProcess

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 90 · prototype

```
std::string base::UnitTestPlatformDelegate::GetWrapperForChildGTestProcess()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997499"></a>

## base::UnitTestPlatformDelegate::~UnitTestPlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 93 · prototype

```
base::UnitTestPlatformDelegate::~UnitTestPlatformDelegate()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997500"></a>

## base::DefaultUnitTestPlatformDelegate::DefaultUnitTestPlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 102 · prototype

```
base::DefaultUnitTestPlatformDelegate::DefaultUnitTestPlatformDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997501"></a>

## base::DefaultUnitTestPlatformDelegate::DefaultUnitTestPlatformDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 104 · prototype

```
base::DefaultUnitTestPlatformDelegate::DefaultUnitTestPlatformDelegate(const DefaultUnitTestPlatformDelegate &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997502"></a>

## base::DefaultUnitTestPlatformDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 106 · prototype

```
DefaultUnitTestPlatformDelegate & base::DefaultUnitTestPlatformDelegate::operator =(const DefaultUnitTestPlatformDelegate &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997503"></a>

## base::DefaultUnitTestPlatformDelegate::GetTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 112 · prototype

```
bool base::DefaultUnitTestPlatformDelegate::GetTests(std::vector<TestIdentifier> * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997504"></a>

## base::DefaultUnitTestPlatformDelegate::CreateResultsFile

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 114 · prototype

```
bool base::DefaultUnitTestPlatformDelegate::CreateResultsFile(const base::FilePath & temp_dir,base::FilePath * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997505"></a>

## base::DefaultUnitTestPlatformDelegate::CreateTemporaryFile

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 117 · prototype

```
bool base::DefaultUnitTestPlatformDelegate::CreateTemporaryFile(const base::FilePath & temp_dir,base::FilePath * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997506"></a>

## base::DefaultUnitTestPlatformDelegate::GetCommandLineForChildGTestProcess

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 120 · prototype

```
CommandLine base::DefaultUnitTestPlatformDelegate::GetCommandLineForChildGTestProcess(const std::vector<std::string> & test_names,const base::FilePath & output_file,const base::FilePath & flag_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997507"></a>

## base::DefaultUnitTestPlatformDelegate::GetWrapperForChildGTestProcess

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 125 · prototype

```
std::string base::DefaultUnitTestPlatformDelegate::GetWrapperForChildGTestProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997508"></a>

## base::UnitTestLauncherDelegate::UnitTestLauncherDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 133 · prototype

```
base::UnitTestLauncherDelegate::UnitTestLauncherDelegate(UnitTestPlatformDelegate * delegate,size_t batch_limit,bool use_job_objects,RepeatingClosure timeout_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997509"></a>

## base::UnitTestLauncherDelegate::UnitTestLauncherDelegate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 138 · prototype

```
base::UnitTestLauncherDelegate::UnitTestLauncherDelegate(const UnitTestLauncherDelegate &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997510"></a>

## base::UnitTestLauncherDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 139 · prototype

```
UnitTestLauncherDelegate & base::UnitTestLauncherDelegate::operator =(const UnitTestLauncherDelegate &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997511"></a>

## base::UnitTestLauncherDelegate::GetTests

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 145 · prototype

```
bool base::UnitTestLauncherDelegate::GetTests(std::vector<TestIdentifier> * output)
```

Комментарий исходника

```
TestLauncherDelegate:
```

<a id="sym-1997512"></a>

## base::UnitTestLauncherDelegate::GetCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 147 · prototype

```
CommandLine base::UnitTestLauncherDelegate::GetCommandLine(const std::vector<std::string> & test_names,const FilePath & temp_dir,FilePath * output_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997513"></a>

## base::UnitTestLauncherDelegate::GetWrapper

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 151 · prototype

```
std::string base::UnitTestLauncherDelegate::GetWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997514"></a>

## base::UnitTestLauncherDelegate::GetLaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 153 · prototype

```
int base::UnitTestLauncherDelegate::GetLaunchOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997515"></a>

## base::UnitTestLauncherDelegate::GetTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 155 · prototype

```
TimeDelta base::UnitTestLauncherDelegate::GetTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997516"></a>

## base::UnitTestLauncherDelegate::GetBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 157 · prototype

```
size_t base::UnitTestLauncherDelegate::GetBatchSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997517"></a>

## base::UnitTestLauncherDelegate::OnTestTimedOut

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 159 · prototype

```
void base::UnitTestLauncherDelegate::OnTestTimedOut(const CommandLine & cmd_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997518"></a>

## base::MergeTestFilterSwitchHandler::ResolveDuplicate

Source/ThirdParty/WebRTC/5414/Include/base/test/launcher/unit_test_launcher.h, строка 187 · prototype

```
void base::MergeTestFilterSwitchHandler::ResolveDuplicate(base::StringPiece key,CommandLine::StringPieceType new_value,CommandLine::StringType & out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997519"></a>

## MallocWrapper

Source/ThirdParty/WebRTC/5414/Include/base/test/malloc_wrapper.h, строка 20 · prototype

```
MALLOC_WRAPPER_EXPORT void * MallocWrapper(size_t size)
```

Комментарий исходника

```
Calls malloc directly. Defined as a C function so that the function can be
easily referenced by dlsym() without complications from C++ name mangling.
```

<a id="sym-1997520"></a>

## base::ReadEnumFromEnumsXml

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_enum_reader.h, строка 26 · prototype

```
absl::optional<HistogramEnumEntryMap> base::ReadEnumFromEnumsXml(const std::string & enum_name)
```

Комментарий исходника

```
Find and read the enum with the given |enum_name| (with integer values) from
tools/metrics/histograms/enums.xml.

Returns map { value => label } so that:
<int value="9" label="enable-pinch-virtual-viewport"/>
becomes:
{ 9 => "enable-pinch-virtual-viewport" }
Returns empty absl::nullopt on failure.
```

<a id="sym-1997521"></a>

## base::HistogramTester::HistogramTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 43 · prototype

```
base::HistogramTester::HistogramTester()
```

Комментарий исходника

```
Takes a snapshot of all current histograms counts.
```

<a id="sym-1997522"></a>

## base::HistogramTester::HistogramTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 45 · prototype

```
base::HistogramTester::HistogramTester(const HistogramTester &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997523"></a>

## base::HistogramTester::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 46 · prototype

```
HistogramTester & base::HistogramTester::operator =(const HistogramTester &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997524"></a>

## base::HistogramTester::~HistogramTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 48 · prototype

```
base::HistogramTester::~HistogramTester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997525"></a>

## base::HistogramTester::ExpectUniqueSample

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 53 · prototype

```
void base::HistogramTester::ExpectUniqueSample(StringPiece name,HistogramBase::Sample sample,HistogramBase::Count expected_bucket_count) const
```

Комментарий исходника

```
We know the exact number of samples in a bucket, and that no other bucket
should have samples. Measures the diff from the snapshot taken when this
object was constructed.
```

<a id="sym-1997526"></a>

## base::HistogramTester::ExpectUniqueSample

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 57 · function

```
void base::HistogramTester::ExpectUniqueSample(StringPiece name,T sample,HistogramBase::Count expected_bucket_count) const
```

AST · строки 57–62

```
60 Вызывает ExpectUniqueSample(name, static_cast<HistogramBase::Sample>(sample), expected_bucket_count)
```

<a id="sym-1997527"></a>

## base::HistogramTester::ExpectUniqueTimeSample

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 63 · prototype

```
void base::HistogramTester::ExpectUniqueTimeSample(StringPiece name,TimeDelta sample,HistogramBase::Count expected_bucket_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997528"></a>

## base::HistogramTester::ExpectBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 70 · prototype

```
void base::HistogramTester::ExpectBucketCount(StringPiece name,HistogramBase::Sample sample,HistogramBase::Count expected_count) const
```

Комментарий исходника

```
We know the exact number of samples in a bucket, but other buckets may
have samples as well. Measures the diff from the snapshot taken when this
object was constructed.
```

<a id="sym-1997529"></a>

## base::HistogramTester::ExpectBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 74 · function

```
void base::HistogramTester::ExpectBucketCount(StringPiece name,T sample,HistogramBase::Count expected_count) const
```

AST · строки 74–79

```
77 Вызывает ExpectBucketCount(name, static_cast<HistogramBase::Sample>(sample), expected_count)
```

<a id="sym-1997530"></a>

## base::HistogramTester::ExpectTotalCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 84 · prototype

```
void base::HistogramTester::ExpectTotalCount(StringPiece name,HistogramBase::Count count) const
```

Комментарий исходника

```
We don't know the values of the samples, but we know how many there are.
This measures the diff from the snapshot taken when this object was
constructed.
```

<a id="sym-1997531"></a>

## base::HistogramTester::ExpectTimeBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 88 · prototype

```
void base::HistogramTester::ExpectTimeBucketCount(StringPiece name,TimeDelta sample,HistogramBase::Count count) const
```

Комментарий исходника

```
We know exact number of samples for buckets corresponding to a time
interval. Other intervals may have samples too.
```

<a id="sym-1997532"></a>

## base::HistogramTester::GetTotalSum

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 95 · prototype

```
int64_t base::HistogramTester::GetTotalSum(StringPiece name) const
```

Комментарий исходника

```
We don't know the values of the samples, but we know their sum.
This returns the diff from the snapshot taken when this object was
constructed.
```

<a id="sym-1997533"></a>

## base::HistogramTester::GetAllSamples

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 124 · prototype

```
std::vector<Bucket> base::HistogramTester::GetAllSamples(StringPiece name) const
```

Комментарий исходника

```
Returns a list of all of the buckets recorded since creation of this
object, as vector<Bucket>, where the Bucket represents the min boundary of
the bucket and the count of samples recorded to that bucket since creation.

Example usage, using gMock:
EXPECT_THAT(histogram_tester.GetAllSamples("HistogramName"),
ElementsAre(Bucket(1, 5), Bucket(2, 10), Bucket(3, 5)));

If you want make empty bucket explicit, use the BucketsAre() matcher
defined below:
EXPECT_THAT(histogram_tester.GetAllSamples("HistogramName"),
BucketsAre(Bucket(1, 0), Bucket(2, 10), Bucket(3, 5)));

If you want to test a superset relation, prefer BucketsInclude() over
IsSupersetOf() because the former handles empty buckets as expected:
EXPECT_THAT(histogram_tester.GetAllSamples("HistogramName"),
BucketsInclude(Bucket(1, 0), Bucket(2, 10), Bucket(3, 5)));
With IsSupersetOf(), this expectation would always fail because
GetAllSamples() does not contain empty buckets.

If you build the expected list programmatically, you can use the matchers
ElementsAreArray(), BucketsAreArray(), BucketsIncludeArray().

If you prefer not to depend on gMock at the expense of a slightly less
helpful failure message, use EXPECT_EQ:
EXPECT_EQ(expected_buckets,
histogram_tester.GetAllSamples("HistogramName"));
```

<a id="sym-1997534"></a>

## base::HistogramTester::GetBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 127 · prototype

```
HistogramBase::Count base::HistogramTester::GetBucketCount(StringPiece name,HistogramBase::Sample sample) const
```

Комментарий исходника

```
Returns the value of the |sample| bucket for ths histogram |name|.
```

<a id="sym-1997535"></a>

## base::HistogramTester::GetBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 130 · function

```
HistogramBase::Count base::HistogramTester::GetBucketCount(StringPiece name,T sample) const
```

AST · строки 130–132

```
131 Возвращает GetBucketCount(name, static_cast<HistogramBase::Sample>(sample))
```

<a id="sym-1997536"></a>

## base::HistogramTester::GetTotalCountsForPrefix

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 152 · prototype

```
CountsMap base::HistogramTester::GetTotalCountsForPrefix(StringPiece prefix) const
```

Комментарий исходника

```
Finds histograms whose names start with |prefix|, and returns them along
with the counts of any samples added since the creation of this object.
Histograms that are unchanged are omitted from the result. The return value
is a map whose keys are the histogram name, and whose values are the sample
count.

This is useful for cases where the code under test is choosing among a
family of related histograms and incrementing one of them. Typically you
should pass the result of this function directly to EXPECT_THAT.

Example usage, using gmock (which produces better failure messages):
#include "testing/gmock/include/gmock/gmock.h"
...
base::HistogramTester::CountsMap expected_counts;
expected_counts["MyMetric.A"] = 1;
expected_counts["MyMetric.B"] = 1;
EXPECT_THAT(histogram_tester.GetTotalCountsForPrefix("MyMetric."),
testing::ContainerEq(expected_counts));
```

<a id="sym-1997537"></a>

## base::HistogramTester::GetHistogramSamplesSinceCreation

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 156 · prototype

```
std::unique_ptr<HistogramSamples> base::HistogramTester::GetHistogramSamplesSinceCreation(StringPiece histogram_name) const
```

Комментарий исходника

```
Access a modified HistogramSamples containing only what has been logged
to the histogram since the creation of this object.
```

<a id="sym-1997538"></a>

## base::HistogramTester::GetAllHistogramsRecorded

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 162 · prototype

```
std::string base::HistogramTester::GetAllHistogramsRecorded() const
```

Комментарий исходника

```
Dumps all histograms that have had new samples added to them into a string,
for debugging purposes. Note: this will dump the entire contents of any
modified histograms and not just the modified buckets.
```

<a id="sym-1997539"></a>

## base::HistogramTester::CheckBucketCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 168 · prototype

```
void base::HistogramTester::CheckBucketCount(StringPiece name,HistogramBase::Sample sample,Histogram::Count expected_count,const HistogramSamples & samples) const
```

Комментарий исходника

```
Verifies and asserts that value in the |sample| bucket matches the
|expected_count|. The bucket's current value is determined from |samples|
and is modified based on the snapshot stored for histogram |name|.
```

<a id="sym-1997540"></a>

## base::HistogramTester::GetTotalCountForSamples

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 176 · prototype

```
int base::HistogramTester::GetTotalCountForSamples(StringPiece name,const HistogramSamples & samples) const
```

Комментарий исходника

```
Returns the total number of values recorded for histogram |name|. This
is calculated as the number from |samples| minus the snapshot that was
taken for |name|.
```

<a id="sym-1997541"></a>

## base::HistogramTester::CheckTotalCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 182 · prototype

```
void base::HistogramTester::CheckTotalCount(StringPiece name,Histogram::Count expected_count,const HistogramSamples & samples) const
```

Комментарий исходника

```
Verifies that the total number of values recorded for the histogram |name|
is |expected_count|. This is checked against |samples| minus the snapshot
that was taken for |name|.
```

<a id="sym-1997542"></a>

## base::HistogramTester::GetBucketCountForSamples

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 189 · prototype

```
void base::HistogramTester::GetBucketCountForSamples(StringPiece name,HistogramBase::Sample sample,const HistogramSamples & samples,HistogramBase::Count * count) const
```

Комментарий исходника

```
Sets the value for |count| to be the value in the |sample| bucket. The
bucket's current value is determined from |samples| and is modified based
on the snapshot stored for histogram |name|.
```

<a id="sym-1997543"></a>

## base::Bucket::Bucket

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 201 · function

```
base::Bucket::Bucket(HistogramBase::Sample min,HistogramBase::Count count)
```

AST · строки 201–202

```
202 Инициализирует — : min(min), count(count)
202 Пустое тело функции.
```

<a id="sym-1997544"></a>

## base::Bucket::Bucket

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 212 · function

```
base::Bucket::Bucket(MetricEnum min,HistogramBase::Count count)
```

AST · строки 212–213

```
213 Инициализирует — : Bucket(static_cast<std::underlying_type_t<MetricEnum>>(min), count)
213 Пустое тело функции.
```

<a id="sym-1997545"></a>

## base::Bucket::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 215 · prototype

```
bool base::Bucket::operator ==(const Bucket & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997546"></a>

## base::PrintTo

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 221 · prototype

```
void base::PrintTo(const Bucket & value,std::ostream * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997547"></a>

## base::BucketsAreArray

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 242 · function

```
auto base::BucketsAreArray(BucketArray buckets)
```

AST · строки 242–246

```
243 Объявляет — auto non_empty_buckets = buckets;
244 Вызывает EraseIf(non_empty_buckets, [](Bucket b) { return b.count == 0; })
245 Возвращает ::testing::UnorderedElementsAreArray(non_empty_buckets)
```

<a id="sym-1997548"></a>

## base::BucketsAreArray::__anoncd8728fe0102

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 244 · function

```
base::BucketsAreArray::__anoncd8728fe0102(Bucket b)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Возвращает b.count == 0
```

<a id="sym-1997549"></a>

## base::BucketsAre

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 249 · function

```
auto base::BucketsAre(BucketTypes...buckets)
```

Возвращает результат BucketsAreArray с аргументами std::vector<Bucket>{buckets...}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает BucketsAreArray(std::vector<Bucket>{buckets...})
```

<a id="sym-1997550"></a>

## base::BucketsIncludeArray

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 266 · function

```
auto base::BucketsIncludeArray(const BucketArray & buckets)
```

AST · строки 266–287

```
269 Объявляет — std::vector<HistogramBase::Sample> empty_buckets;
270 Объявляет — std::vector<Bucket> non_empty_buckets;
271 Перебор — for (const Bucket& b : buckets)
272   Если (b.count == 0)
273     Вызывает empty_buckets.push_back(b.min)
274   Иначе
275     Вызывает non_empty_buckets.push_back(b)
278 Объявляет — using ::testing::AllOf;
279 Объявляет — using ::testing::AnyOfArray;
280 Объявляет — using ::testing::Each;
281 Объявляет — using ::testing::Field;
282 Объявляет — using ::testing::IsSupersetOf;
283 Объявляет — using ::testing::Not;
284 Возвращает AllOf( IsSupersetOf(non_empty_buckets), Each(Field("Bucket::min", &Bucket::min, Not(AnyOfArray(empty_buckets)))))
```

<a id="sym-1997551"></a>

## base::BucketsInclude

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/histogram_tester.h, строка 290 · function

```
auto base::BucketsInclude(BucketTypes...buckets)
```

Возвращает результат BucketsIncludeArray с аргументами std::vector<Bucket>{buckets...}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–292

```
291 Возвращает BucketsIncludeArray(std::vector<Bucket>{buckets...})
```

<a id="sym-1997552"></a>

## base::UserActionTester::UserActionTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 26 · prototype

```
base::UserActionTester::UserActionTester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997553"></a>

## base::UserActionTester::UserActionTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 28 · prototype

```
base::UserActionTester::UserActionTester(const UserActionTester &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997554"></a>

## base::UserActionTester::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 29 · prototype

```
UserActionTester & base::UserActionTester::operator =(const UserActionTester &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997555"></a>

## base::UserActionTester::~UserActionTester

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 31 · prototype

```
base::UserActionTester::~UserActionTester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997556"></a>

## base::UserActionTester::GetActionCount

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 34 · prototype

```
int base::UserActionTester::GetActionCount(const std::string & user_action) const
```

Комментарий исходника

```
Returns the number of times the given |user_action| occurred.
```

<a id="sym-1997557"></a>

## base::UserActionTester::GetActionTimes

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 38 · prototype

```
std::vector<TimeTicks> base::UserActionTester::GetActionTimes(const std::string & user_action) const
```

Комментарий исходника

```
Returns the time values at which the given |user_action| has occurred.
The order of returned values is unspecified.
```

<a id="sym-1997558"></a>

## base::UserActionTester::ResetCounts

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 41 · prototype

```
void base::UserActionTester::ResetCounts()
```

Комментарий исходника

```
Resets all user action counts to 0.
```

<a id="sym-1997559"></a>

## base::UserActionTester::OnUserAction

Source/ThirdParty/WebRTC/5414/Include/base/test/metrics/user_action_tester.h, строка 47 · prototype

```
void base::UserActionTester::OnUserAction(const std::string & user_action,TimeTicks action_time)
```

Комментарий исходника

```
The callback that is notified when a user actions occurs.
```

<a id="sym-1997560"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 61 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997561"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 63 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997562"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 64 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997563"></a>

## base::MockCallback::MOCK_METHOD0_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 66 · prototype

```
base::MockCallback::MOCK_METHOD0_T(Run,R ())
```

[Одноимённые определения макроса](macros.md#macro-1550)

<a id="sym-1997564"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 68 · function

```
RepeatingCallback<R ()> base::MockCallback::Get()
```

AST · строки 68–70

```
69 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997565"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 76 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997566"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 78 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997567"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 79 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997568"></a>

## base::MockCallback::MOCK_METHOD0_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 81 · prototype

```
base::MockCallback::MOCK_METHOD0_T(Run,R ())
```

[Одноимённые определения макроса](macros.md#macro-1550)

<a id="sym-1997569"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 83 · function

```
OnceCallback<R ()> base::MockCallback::Get()
```

AST · строки 83–85

```
84 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997570"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 91 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997571"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 93 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997572"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 94 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997573"></a>

## base::MockCallback::MOCK_METHOD1_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 96 · prototype

```
base::MockCallback::MOCK_METHOD1_T(Run,R (A1))
```

[Одноимённые определения макроса](macros.md#macro-1553)

<a id="sym-1997574"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 98 · function

```
RepeatingCallback<R (A1)> base::MockCallback::Get()
```

AST · строки 98–100

```
99 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997575"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 106 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997576"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 108 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997577"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 109 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997578"></a>

## base::MockCallback::MOCK_METHOD1_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 111 · prototype

```
base::MockCallback::MOCK_METHOD1_T(Run,R (A1))
```

[Одноимённые определения макроса](macros.md#macro-1553)

<a id="sym-1997579"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 113 · function

```
OnceCallback<R (A1)> base::MockCallback::Get()
```

AST · строки 113–115

```
114 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997580"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 121 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997581"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 123 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997582"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 124 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997583"></a>

## base::MockCallback::MOCK_METHOD2_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 126 · prototype

```
base::MockCallback::MOCK_METHOD2_T(Run,R (A1,A2))
```

[Одноимённые определения макроса](macros.md#macro-1554)

<a id="sym-1997584"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 128 · function

```
RepeatingCallback<R (A1,A2)> base::MockCallback::Get()
```

AST · строки 128–130

```
129 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997585"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 136 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997586"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 138 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997587"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 139 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 139–139

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997588"></a>

## base::MockCallback::MOCK_METHOD2_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 141 · prototype

```
base::MockCallback::MOCK_METHOD2_T(Run,R (A1,A2))
```

[Одноимённые определения макроса](macros.md#macro-1554)

<a id="sym-1997589"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 143 · function

```
OnceCallback<R (A1,A2)> base::MockCallback::Get()
```

AST · строки 143–145

```
144 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997590"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 151 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997591"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 153 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997592"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 154 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997593"></a>

## base::MockCallback::MOCK_METHOD3_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 156 · prototype

```
base::MockCallback::MOCK_METHOD3_T(Run,R (A1,A2,A3))
```

[Одноимённые определения макроса](macros.md#macro-1555)

<a id="sym-1997594"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 158 · function

```
RepeatingCallback<R (A1,A2,A3)> base::MockCallback::Get()
```

AST · строки 158–160

```
159 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997595"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 166 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997596"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 168 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 168–168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997597"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 169 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997598"></a>

## base::MockCallback::MOCK_METHOD3_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 171 · prototype

```
base::MockCallback::MOCK_METHOD3_T(Run,R (A1,A2,A3))
```

[Одноимённые определения макроса](macros.md#macro-1555)

<a id="sym-1997599"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 173 · function

```
OnceCallback<R (A1,A2,A3)> base::MockCallback::Get()
```

AST · строки 173–175

```
174 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997600"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 181 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997601"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 183 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997602"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 184 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997603"></a>

## base::MockCallback::MOCK_METHOD4_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 186 · prototype

```
base::MockCallback::MOCK_METHOD4_T(Run,R (A1,A2,A3,A4))
```

[Одноимённые определения макроса](macros.md#macro-1556)

<a id="sym-1997604"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 188 · function

```
RepeatingCallback<R (A1,A2,A3,A4)> base::MockCallback::Get()
```

AST · строки 188–190

```
189 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997605"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 196 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997606"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 198 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997607"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 199 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997608"></a>

## base::MockCallback::MOCK_METHOD4_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 201 · prototype

```
base::MockCallback::MOCK_METHOD4_T(Run,R (A1,A2,A3,A4))
```

[Одноимённые определения макроса](macros.md#macro-1556)

<a id="sym-1997609"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 203 · function

```
OnceCallback<R (A1,A2,A3,A4)> base::MockCallback::Get()
```

AST · строки 203–205

```
204 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997610"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 212 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997611"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 214 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997612"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 215 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 215–215

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997613"></a>

## base::MockCallback::MOCK_METHOD5_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 217 · prototype

```
base::MockCallback::MOCK_METHOD5_T(Run,R (A1,A2,A3,A4,A5))
```

[Одноимённые определения макроса](macros.md#macro-1558)

<a id="sym-1997614"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 219 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5)> base::MockCallback::Get()
```

AST · строки 219–221

```
220 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997615"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 228 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997616"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 230 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997617"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 231 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 231–231

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997618"></a>

## base::MockCallback::MOCK_METHOD5_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 233 · prototype

```
base::MockCallback::MOCK_METHOD5_T(Run,R (A1,A2,A3,A4,A5))
```

[Одноимённые определения макроса](macros.md#macro-1558)

<a id="sym-1997619"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 235 · function

```
OnceCallback<R (A1,A2,A3,A4,A5)> base::MockCallback::Get()
```

AST · строки 235–237

```
236 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997620"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 244 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997621"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 246 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 246–246

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997622"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 247 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 247–247

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997623"></a>

## base::MockCallback::MOCK_METHOD6_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 249 · prototype

```
base::MockCallback::MOCK_METHOD6_T(Run,R (A1,A2,A3,A4,A5,A6))
```

[Одноимённые определения макроса](macros.md#macro-1559)

<a id="sym-1997624"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 251 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5,A6)> base::MockCallback::Get()
```

AST · строки 251–253

```
252 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997625"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 260 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997626"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 262 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997627"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 263 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 263–263

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997628"></a>

## base::MockCallback::MOCK_METHOD6_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 265 · prototype

```
base::MockCallback::MOCK_METHOD6_T(Run,R (A1,A2,A3,A4,A5,A6))
```

[Одноимённые определения макроса](macros.md#macro-1559)

<a id="sym-1997629"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 267 · function

```
OnceCallback<R (A1,A2,A3,A4,A5,A6)> base::MockCallback::Get()
```

AST · строки 267–269

```
268 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997630"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 276 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997631"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 278 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 278–278

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997632"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 279 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997633"></a>

## base::MockCallback::MOCK_METHOD7_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 281 · prototype

```
base::MockCallback::MOCK_METHOD7_T(Run,R (A1,A2,A3,A4,A5,A6,A7))
```

[Одноимённые определения макроса](macros.md#macro-1560)

<a id="sym-1997634"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 283 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5,A6,A7)> base::MockCallback::Get()
```

AST · строки 283–285

```
284 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997635"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 292 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997636"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 294 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 294–294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997637"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 295 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 295–295

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997638"></a>

## base::MockCallback::MOCK_METHOD7_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 297 · prototype

```
base::MockCallback::MOCK_METHOD7_T(Run,R (A1,A2,A3,A4,A5,A6,A7))
```

[Одноимённые определения макроса](macros.md#macro-1560)

<a id="sym-1997639"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 299 · function

```
OnceCallback<R (A1,A2,A3,A4,A5,A6,A7)> base::MockCallback::Get()
```

AST · строки 299–301

```
300 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997640"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 308 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997641"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 310 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 310–310

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997642"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 311 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 311–311

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997643"></a>

## base::MockCallback::MOCK_METHOD8_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 313 · prototype

```
base::MockCallback::MOCK_METHOD8_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8))
```

[Одноимённые определения макроса](macros.md#macro-1561)

<a id="sym-1997644"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 315 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5,A6,A7,A8)> base::MockCallback::Get()
```

AST · строки 315–317

```
316 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997645"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 324 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 324–324

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997646"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 326 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 326–326

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997647"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 327 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 327–327

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997648"></a>

## base::MockCallback::MOCK_METHOD8_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 329 · prototype

```
base::MockCallback::MOCK_METHOD8_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8))
```

[Одноимённые определения макроса](macros.md#macro-1561)

<a id="sym-1997649"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 331 · function

```
OnceCallback<R (A1,A2,A3,A4,A5,A6,A7,A8)> base::MockCallback::Get()
```

AST · строки 331–333

```
332 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997650"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 340 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997651"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 342 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 342–342

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997652"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 343 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 343–343

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997653"></a>

## base::MockCallback::MOCK_METHOD9_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 345 · prototype

```
base::MockCallback::MOCK_METHOD9_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8,A9))
```

[Одноимённые определения макроса](macros.md#macro-1562)

<a id="sym-1997654"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 347 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5,A6,A7,A8,A9)> base::MockCallback::Get()
```

AST · строки 347–349

```
348 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997655"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 356 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997656"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 358 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 358–358

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997657"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 359 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 359–359

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997658"></a>

## base::MockCallback::MOCK_METHOD9_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 361 · prototype

```
base::MockCallback::MOCK_METHOD9_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8,A9))
```

[Одноимённые определения макроса](macros.md#macro-1562)

<a id="sym-1997659"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 363 · function

```
OnceCallback<R (A1,A2,A3,A4,A5,A6,A7,A8,A9)> base::MockCallback::Get()
```

AST · строки 363–365

```
364 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997660"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 374 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997661"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 376 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 376–376

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997662"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 377 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 377–377

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997663"></a>

## base::MockCallback::MOCK_METHOD10_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 379 · prototype

```
base::MockCallback::MOCK_METHOD10_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8,A9,A10))
```

[Одноимённые определения макроса](macros.md#macro-1552)

<a id="sym-1997664"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 381 · function

```
RepeatingCallback<R (A1,A2,A3,A4,A5,A6,A7,A8,A9,A10)> base::MockCallback::Get()
```

AST · строки 381–383

```
382 Возвращает ::base::BindRepeating(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997665"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 391 · prototype

```
base::MockCallback::MockCallback()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997666"></a>

## base::MockCallback::MockCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 393 · prototype

```
base::MockCallback::MockCallback(const MockCallback &)
```

Явное объявление · строки 393–393

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997667"></a>

## base::MockCallback::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 394 · prototype

```
MockCallback & base::MockCallback::operator =(const MockCallback &)
```

Явное объявление · строки 394–394

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997668"></a>

## base::MockCallback::MOCK_METHOD10_T

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 396 · prototype

```
base::MockCallback::MOCK_METHOD10_T(Run,R (A1,A2,A3,A4,A5,A6,A7,A8,A9,A10))
```

[Одноимённые определения макроса](macros.md#macro-1552)

<a id="sym-1997669"></a>

## base::MockCallback::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_callback.h, строка 398 · function

```
OnceCallback<R (A1,A2,A3,A4,A5,A6,A7,A8,A9,A10)> base::MockCallback::Get()
```

AST · строки 398–400

```
399 Возвращает ::base::BindOnce(&MockCallback::Run, ::base::Unretained(this))
```

<a id="sym-1997670"></a>

## mock_cr_app::RegisterMockCrApp

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_chrome_application_mac.h, строка 30 · prototype

```
void mock_cr_app::RegisterMockCrApp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997671"></a>

## base::MockDevicesChangedObserver::MockDevicesChangedObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_devices_changed_observer.h, строка 16 · prototype

```
base::MockDevicesChangedObserver::MockDevicesChangedObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997672"></a>

## base::MockDevicesChangedObserver::MockDevicesChangedObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_devices_changed_observer.h, строка 18 · prototype

```
base::MockDevicesChangedObserver::MockDevicesChangedObserver(const MockDevicesChangedObserver &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997673"></a>

## base::MockDevicesChangedObserver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_devices_changed_observer.h, строка 19 · prototype

```
MockDevicesChangedObserver & base::MockDevicesChangedObserver::operator =(const MockDevicesChangedObserver &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997674"></a>

## base::MockDevicesChangedObserver::MOCK_METHOD1

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_devices_changed_observer.h, строка 24 · prototype

```
base::MockDevicesChangedObserver::MOCK_METHOD1(OnDevicesChanged,void (base::SystemMonitor::DeviceType device_type))
```

[Одноимённые определения макроса](macros.md#macro-1551)

<a id="sym-1997675"></a>

## base::MockEntropyProvider::MockEntropyProvider

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_entropy_provider.h, строка 16 · prototype

```
base::MockEntropyProvider::MockEntropyProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997676"></a>

## base::MockEntropyProvider::MockEntropyProvider

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_entropy_provider.h, строка 17 · prototype

```
base::MockEntropyProvider::MockEntropyProvider(double entropy_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997677"></a>

## base::MockEntropyProvider::MockEntropyProvider

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_entropy_provider.h, строка 19 · prototype

```
base::MockEntropyProvider::MockEntropyProvider(const MockEntropyProvider &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997678"></a>

## base::MockEntropyProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_entropy_provider.h, строка 20 · prototype

```
MockEntropyProvider & base::MockEntropyProvider::operator =(const MockEntropyProvider &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997679"></a>

## base::MockEntropyProvider::GetEntropyForTrial

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_entropy_provider.h, строка 25 · prototype

```
double base::MockEntropyProvider::GetEntropyForTrial(StringPiece trial_name,uint32_t randomization_seed) const
```

Комментарий исходника

```
base::FieldTrial::EntropyProvider:
```

<a id="sym-1997680"></a>

## base::test::MockLog::MockLog

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 49 · prototype

```
base::test::MockLog::MockLog()
```

Комментарий исходника

```
Creates a MockLog object that is not capturing logs.  If it were to start
to capture logs, it could be a problem if some other threads already exist
and are logging, as the user hasn't had a chance to set up expectation on
this object yet (calling a mock method before setting the expectation is
UNDEFINED behavior).
```

<a id="sym-1997681"></a>

## base::test::MockLog::MockLog

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 51 · prototype

```
base::test::MockLog::MockLog(const MockLog &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997682"></a>

## base::test::MockLog::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 52 · prototype

```
MockLog & base::test::MockLog::operator =(const MockLog &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997683"></a>

## base::test::MockLog::~MockLog

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 55 · prototype

```
base::test::MockLog::~MockLog()
```

Комментарий исходника

```
When the object is destructed, it stops intercepting logs.
```

<a id="sym-1997684"></a>

## base::test::MockLog::StartCapturingLogs

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 59 · prototype

```
void base::test::MockLog::StartCapturingLogs()
```

Комментарий исходника

```
Starts log capturing if the object isn't already doing so.
Otherwise crashes.
```

<a id="sym-1997685"></a>

## base::test::MockLog::StopCapturingLogs

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 62 · prototype

```
void base::test::MockLog::StopCapturingLogs()
```

Комментарий исходника

```
Stops log capturing if the object is capturing logs.  Otherwise crashes.
```

<a id="sym-1997686"></a>

## base::test::MockLog::MOCK_METHOD5

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 68 · prototype

```
base::test::MockLog::MOCK_METHOD5(Log,bool (int severity,const char * file,int line,size_t message_start,const std::string & str))
```

[Одноимённые определения макроса](macros.md#macro-1557)

Комментарий исходника

```
Log method is invoked for every log message before it's sent to other log
destinations (if any).  The method should return true to signal that it
handled the message and the message should not be sent to other log
destinations.
```

<a id="sym-1997687"></a>

## base::test::MockLog::LogMessageHandler

Source/ThirdParty/WebRTC/5414/Include/base/test/mock_log.h, строка 84 · prototype

```
bool base::test::MockLog::LogMessageHandler(int severity,const char * file,int line,size_t message_start,const std::string & str)
```

Комментарий исходника

```
Static function which is set as the logging message handler.
Called once for each message.
```

<a id="sym-1997688"></a>

## base::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 14 · function

```
base::MoveOnlyInt::MoveOnlyInt(int data=1)
```

AST · строки 14–14

```
14 Инициализирует — : data_(data)
14 Пустое тело функции.
```

<a id="sym-1997689"></a>

## base::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 15 · function

```
base::MoveOnlyInt::MoveOnlyInt(MoveOnlyInt && other)
```

AST · строки 15–15

```
15 Инициализирует — : data_(other.data_)
15 Записывает в other.data_ значение 0
```

<a id="sym-1997690"></a>

## base::MoveOnlyInt::MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 17 · prototype

```
base::MoveOnlyInt::MoveOnlyInt(const MoveOnlyInt &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997691"></a>

## base::MoveOnlyInt::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 18 · prototype

```
MoveOnlyInt & base::MoveOnlyInt::operator =(const MoveOnlyInt &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997692"></a>

## base::MoveOnlyInt::~MoveOnlyInt

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 20 · function

```
base::MoveOnlyInt::~MoveOnlyInt()
```

Выполняет присваивание data_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в data_ значение 0
```

<a id="sym-1997693"></a>

## base::MoveOnlyInt::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 22 · function

```
MoveOnlyInt & base::MoveOnlyInt::operator =(MoveOnlyInt && other)
```

Границы Ctags · строки 22–26

```
23 Записывает в data_ значение other.data_
24 Записывает в other.data_ значение 0
25 Возвращает *this
```

<a id="sym-1997694"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 28 · function

```
bool base::operator ==(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор == для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 28–30

```
29 Возвращает lhs.data_ == rhs.data_
```

<a id="sym-1997695"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 32 · function

```
bool base::operator !=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 32–34

```
33 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1997696"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 36 · function

```
bool base::operator <(const MoveOnlyInt & lhs,int rhs)
```

Результат определяет оператор < для левого операнда lhs.data_ и правого операнда rhs.

AST · строки 36–38

```
37 Возвращает lhs.data_ < rhs
```

<a id="sym-1997697"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 40 · function

```
bool base::operator <(int lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.data_.

AST · строки 40–42

```
41 Возвращает lhs < rhs.data_
```

<a id="sym-1997698"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 44 · function

```
bool base::operator <(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда lhs.data_ и правого операнда rhs.data_.

AST · строки 44–46

```
45 Возвращает lhs.data_ < rhs.data_
```

<a id="sym-1997699"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 48 · function

```
bool base::operator >(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 48–50

```
49 Возвращает rhs < lhs
```

<a id="sym-1997700"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 52 · function

```
bool base::operator <=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 52–54

```
53 Возвращает !(rhs < lhs)
```

<a id="sym-1997701"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 56 · function

```
bool base::operator >=(const MoveOnlyInt & lhs,const MoveOnlyInt & rhs)
```

AST · строки 56–58

```
57 Возвращает !(lhs < rhs)
```

<a id="sym-1997702"></a>

## base::MoveOnlyInt::data

Source/ThirdParty/WebRTC/5414/Include/base/test/move_only_int.h, строка 60 · function

```
int base::MoveOnlyInt::data() const
```

AST · строки 60–60

```
60 Возвращает data_
```

<a id="sym-1997703"></a>

## base::SpawnMultiProcessTestChild

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 63 · prototype

```
Process base::SpawnMultiProcessTestChild(const std::string & procname,const CommandLine & command_line,const LaunchOptions & options)
```

Комментарий исходника

```
Spawns a child process and executes the function |procname| declared using
|MULTIPROCESS_TEST_MAIN()| or |MULTIPROCESS_TEST_MAIN_WITH_SETUP()|.
|command_line| should be as provided by
|GetMultiProcessTestChildBaseCommandLine()| (below), possibly with arguments
added. Note: On Windows, you probably want to set |options.start_hidden|.
```

<a id="sym-1997704"></a>

## base::GetMultiProcessTestChildBaseCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 69 · prototype

```
CommandLine base::GetMultiProcessTestChildBaseCommandLine()
```

Комментарий исходника

```
Gets the base command line for |SpawnMultiProcessTestChild()|. To this, you
may add any flags needed for your child process.
```

<a id="sym-1997705"></a>

## base::WaitForMultiprocessTestChildExit

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 73 · prototype

```
bool base::WaitForMultiprocessTestChildExit(const Process & process,TimeDelta timeout,int * exit_code)
```

Комментарий исходника

```
Waits for the child process to exit. Returns true if the process exited
within |timeout| and sets |exit_code| if non null.
```

<a id="sym-1997706"></a>

## base::TerminateMultiProcessTestChild

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 79 · prototype

```
bool base::TerminateMultiProcessTestChild(const Process & process,int exit_code,bool wait)
```

Комментарий исходника

```
Terminates |process| with |exit_code|. If |wait| is true, this call blocks
until the process actually terminates.
```

<a id="sym-1997707"></a>

## base::MultiProcessTestChildHasCleanExit

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 85 · prototype

```
bool base::MultiProcessTestChildHasCleanExit(const Process & process)
```

Комментарий исходника

```
Returns whether the child process exited cleanly from the main runloop.
```

<a id="sym-1997708"></a>

## base::MultiProcessTest::MultiProcessTest

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 113 · prototype

```
base::MultiProcessTest::MultiProcessTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997709"></a>

## base::MultiProcessTest::MultiProcessTest

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 115 · prototype

```
base::MultiProcessTest::MultiProcessTest(const MultiProcessTest &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997710"></a>

## base::MultiProcessTest::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 116 · prototype

```
MultiProcessTest & base::MultiProcessTest::operator =(const MultiProcessTest &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997711"></a>

## base::MultiProcessTest::SpawnChild

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 130 · prototype

```
Process base::MultiProcessTest::SpawnChild(const std::string & procname)
```

Комментарий исходника

```
Run a child process.
'procname' is the name of a function which the child will
execute.  It must be exported from this library in order to
run.

Example signature:
extern "C" int __declspec(dllexport) FooBar() {
// do client work here
}

Returns the child process.
```

<a id="sym-1997712"></a>

## base::MultiProcessTest::SpawnChildWithOptions

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 135 · prototype

```
Process base::MultiProcessTest::SpawnChildWithOptions(const std::string & procname,const LaunchOptions & options)
```

Комментарий исходника

```
Run a child process using the given launch options.

Note: On Windows, you probably want to set |options.start_hidden|.
```

<a id="sym-1997713"></a>

## base::MultiProcessTest::MakeCmdLine

Source/ThirdParty/WebRTC/5414/Include/base/test/multiprocess_test.h, строка 145 · prototype

```
CommandLine base::MultiProcessTest::MakeCmdLine(const std::string & procname)
```

Комментарий исходника

```
Set up the command line used to spawn the child process.
Override this to add things to the command line (calling this first in the
override).
Note that currently some tests rely on this providing a full command line,
which they then use directly with |LaunchProcess()|.
TODO(viettrungluu): Remove this and add a virtual
|ModifyChildCommandLine()|; make the two divergent uses more sane.
```

<a id="sym-1997714"></a>

## NativeLibraryTestIncrement

Source/ThirdParty/WebRTC/5414/Include/base/test/native_library_test_utils.h, строка 22 · prototype

```
NATIVE_LIBRARY_TEST_ALWAYS_EXPORT int NativeLibraryTestIncrement()
```

Комментарий исходника

```
A function which increments an internal counter value and returns its value.
The first call returns 1, then 2, etc.
```

<a id="sym-1997715"></a>

## base::NullTaskRunner::NullTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 24 · prototype

```
base::NullTaskRunner::NullTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997716"></a>

## base::NullTaskRunner::NullTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 26 · prototype

```
base::NullTaskRunner::NullTaskRunner(const NullTaskRunner &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997717"></a>

## base::NullTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 27 · prototype

```
NullTaskRunner & base::NullTaskRunner::operator =(const NullTaskRunner &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997718"></a>

## base::NullTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 29 · prototype

```
bool base::NullTaskRunner::PostDelayedTask(const Location & from_here,base::OnceClosure task,base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997719"></a>

## base::NullTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 32 · prototype

```
bool base::NullTaskRunner::PostNonNestableDelayedTask(const Location & from_here,base::OnceClosure task,base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997720"></a>

## base::NullTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/test/null_task_runner.h, строка 36 · prototype

```
bool base::NullTaskRunner::RunsTasksInCurrentSequence() const
```

Комментарий исходника

```
Always returns true to avoid triggering DCHECKs.
```

<a id="sym-1997721"></a>

## base::InitPerfLog

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_log.h, строка 15 · prototype

```
bool base::InitPerfLog(const FilePath & log_path)
```

Комментарий исходника

```
Initializes and finalizes the perf log. These functions should be
called at the beginning and end (respectively) of running all the
performance tests. The init function returns true on success.
```

<a id="sym-1997722"></a>

## base::FinalizePerfLog

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_log.h, строка 16 · prototype

```
void base::FinalizePerfLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997723"></a>

## base::LogPerfResult

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_log.h, строка 20 · prototype

```
void base::LogPerfResult(const char * test_name,double value,const char * units)
```

Комментарий исходника

```
Writes to the perf result log the given 'value' resulting from the
named 'test'. The units are to aid in reading the log by people.
```

<a id="sym-1997724"></a>

## base::PerfTestSuite::PerfTestSuite

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_test_suite.h, строка 14 · prototype

```
base::PerfTestSuite::PerfTestSuite(int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997725"></a>

## base::PerfTestSuite::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_test_suite.h, строка 16 · prototype

```
void base::PerfTestSuite::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997726"></a>

## base::PerfTestSuite::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_test_suite.h, строка 17 · prototype

```
void base::PerfTestSuite::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997727"></a>

## base::PerfTimeLogger::PerfTimeLogger

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_time_logger.h, строка 21 · prototype

```
base::PerfTimeLogger::PerfTimeLogger(const char * test_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997728"></a>

## base::PerfTimeLogger::PerfTimeLogger

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_time_logger.h, строка 23 · prototype

```
base::PerfTimeLogger::PerfTimeLogger(const PerfTimeLogger &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997729"></a>

## base::PerfTimeLogger::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_time_logger.h, строка 24 · prototype

```
PerfTimeLogger & base::PerfTimeLogger::operator =(const PerfTimeLogger &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997730"></a>

## base::PerfTimeLogger::~PerfTimeLogger

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_time_logger.h, строка 26 · prototype

```
base::PerfTimeLogger::~PerfTimeLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997731"></a>

## base::PerfTimeLogger::Done

Source/ThirdParty/WebRTC/5414/Include/base/test/perf_time_logger.h, строка 28 · prototype

```
void base::PerfTimeLogger::Done()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997732"></a>

## base::test::ScopedPowerMonitorTestSource::ScopedPowerMonitorTestSource

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 31 · prototype

```
base::test::ScopedPowerMonitorTestSource::ScopedPowerMonitorTestSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997733"></a>

## base::test::ScopedPowerMonitorTestSource::~ScopedPowerMonitorTestSource

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 32 · prototype

```
base::test::ScopedPowerMonitorTestSource::~ScopedPowerMonitorTestSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997734"></a>

## base::test::ScopedPowerMonitorTestSource::ScopedPowerMonitorTestSource

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 34 · prototype

```
base::test::ScopedPowerMonitorTestSource::ScopedPowerMonitorTestSource(const ScopedPowerMonitorTestSource &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997735"></a>

## base::test::ScopedPowerMonitorTestSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 35 · prototype

```
ScopedPowerMonitorTestSource & base::test::ScopedPowerMonitorTestSource::operator =(const ScopedPowerMonitorTestSource &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997736"></a>

## base::test::ScopedPowerMonitorTestSource::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 39 · prototype

```
PowerThermalObserver::DeviceThermalState base::test::ScopedPowerMonitorTestSource::GetCurrentThermalState()
```

Комментарий исходника

```
Retrieve current states.
```

<a id="sym-1997737"></a>

## base::test::ScopedPowerMonitorTestSource::IsOnBatteryPower

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 40 · prototype

```
bool base::test::ScopedPowerMonitorTestSource::IsOnBatteryPower()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997738"></a>

## base::test::ScopedPowerMonitorTestSource::Suspend

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 43 · prototype

```
void base::test::ScopedPowerMonitorTestSource::Suspend()
```

Комментарий исходника

```
Sends asynchronous notifications to registered observers.
```

<a id="sym-1997739"></a>

## base::test::ScopedPowerMonitorTestSource::Resume

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 44 · prototype

```
void base::test::ScopedPowerMonitorTestSource::Resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997740"></a>

## base::test::ScopedPowerMonitorTestSource::SetOnBatteryPower

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 45 · prototype

```
void base::test::ScopedPowerMonitorTestSource::SetOnBatteryPower(bool on_battery_power)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997741"></a>

## base::test::ScopedPowerMonitorTestSource::GenerateSuspendEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 47 · prototype

```
void base::test::ScopedPowerMonitorTestSource::GenerateSuspendEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997742"></a>

## base::test::ScopedPowerMonitorTestSource::GenerateResumeEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 48 · prototype

```
void base::test::ScopedPowerMonitorTestSource::GenerateResumeEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997743"></a>

## base::test::ScopedPowerMonitorTestSource::GeneratePowerStateEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 49 · prototype

```
void base::test::ScopedPowerMonitorTestSource::GeneratePowerStateEvent(bool on_battery_power)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997744"></a>

## base::test::ScopedPowerMonitorTestSource::GenerateThermalThrottlingEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 50 · prototype

```
void base::test::ScopedPowerMonitorTestSource::GenerateThermalThrottlingEvent(PowerThermalObserver::DeviceThermalState new_thermal_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997745"></a>

## base::test::ScopedPowerMonitorTestSource::GenerateSpeedLimitEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 52 · prototype

```
void base::test::ScopedPowerMonitorTestSource::GenerateSpeedLimitEvent(int speed_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997746"></a>

## base::test::PowerMonitorTestObserver::PowerMonitorTestObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 63 · prototype

```
base::test::PowerMonitorTestObserver::PowerMonitorTestObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997747"></a>

## base::test::PowerMonitorTestObserver::OnPowerStateChange

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 67 · prototype

```
void base::test::PowerMonitorTestObserver::OnPowerStateChange(bool on_battery_power)
```

Комментарий исходника

```
PowerStateObserver overrides.
```

<a id="sym-1997748"></a>

## base::test::PowerMonitorTestObserver::OnSuspend

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 69 · prototype

```
void base::test::PowerMonitorTestObserver::OnSuspend()
```

Комментарий исходника

```
PowerSuspendObserver overrides.
```

<a id="sym-1997749"></a>

## base::test::PowerMonitorTestObserver::OnResume

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 70 · prototype

```
void base::test::PowerMonitorTestObserver::OnResume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997750"></a>

## base::test::PowerMonitorTestObserver::OnThermalStateChange

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 72 · prototype

```
void base::test::PowerMonitorTestObserver::OnThermalStateChange(PowerThermalObserver::DeviceThermalState new_state)
```

Комментарий исходника

```
PowerThermalObserver overrides.
```

<a id="sym-1997751"></a>

## base::test::PowerMonitorTestObserver::OnSpeedLimitChange

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 74 · prototype

```
void base::test::PowerMonitorTestObserver::OnSpeedLimitChange(int speed_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997752"></a>

## base::test::PowerMonitorTestObserver::power_state_changes

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 77 · function

```
int base::test::PowerMonitorTestObserver::power_state_changes() const
```

AST · строки 77–77

```
77 Возвращает power_state_changes_
```

<a id="sym-1997753"></a>

## base::test::PowerMonitorTestObserver::suspends

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 78 · function

```
int base::test::PowerMonitorTestObserver::suspends() const
```

AST · строки 78–78

```
78 Возвращает suspends_
```

<a id="sym-1997754"></a>

## base::test::PowerMonitorTestObserver::resumes

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 79 · function

```
int base::test::PowerMonitorTestObserver::resumes() const
```

AST · строки 79–79

```
79 Возвращает resumes_
```

<a id="sym-1997755"></a>

## base::test::PowerMonitorTestObserver::thermal_state_changes

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 80 · function

```
int base::test::PowerMonitorTestObserver::thermal_state_changes() const
```

AST · строки 80–80

```
80 Возвращает thermal_state_changes_
```

<a id="sym-1997756"></a>

## base::test::PowerMonitorTestObserver::speed_limit_changes

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 81 · function

```
int base::test::PowerMonitorTestObserver::speed_limit_changes() const
```

AST · строки 81–81

```
81 Возвращает speed_limit_changes_
```

<a id="sym-1997757"></a>

## base::test::PowerMonitorTestObserver::last_power_state

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 83 · function

```
bool base::test::PowerMonitorTestObserver::last_power_state() const
```

AST · строки 83–83

```
83 Возвращает last_power_state_
```

<a id="sym-1997758"></a>

## base::test::PowerMonitorTestObserver::last_thermal_state

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 84 · function

```
PowerThermalObserver::DeviceThermalState base::test::PowerMonitorTestObserver::last_thermal_state() const
```

AST · строки 84–86

```
85 Возвращает last_thermal_state_
```

<a id="sym-1997759"></a>

## base::test::PowerMonitorTestObserver::last_speed_limit

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test.h, строка 87 · function

```
int base::test::PowerMonitorTestObserver::last_speed_limit() const
```

AST · строки 87–87

```
87 Возвращает last_speed_limit_
```

<a id="sym-1997760"></a>

## base::test::TestSamplingEventSource::TestSamplingEventSource

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 17 · prototype

```
base::test::TestSamplingEventSource::TestSamplingEventSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997761"></a>

## base::test::TestSamplingEventSource::Start

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 20 · prototype

```
bool base::test::TestSamplingEventSource::Start(SamplingEventCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997762"></a>

## base::test::TestSamplingEventSource::SimulateEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 22 · prototype

```
void base::test::TestSamplingEventSource::SimulateEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997763"></a>

## base::test::TestBatteryLevelProvider::TestBatteryLevelProvider

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 30 · prototype

```
base::test::TestBatteryLevelProvider::TestBatteryLevelProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997764"></a>

## base::test::TestBatteryLevelProvider::GetBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 31 · prototype

```
void base::test::TestBatteryLevelProvider::GetBatteryState(base::OnceCallback<void (const absl::optional<base::BatteryLevelProvider::BatteryState> &)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997765"></a>

## base::test::TestBatteryLevelProvider::SetBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 36 · prototype

```
void base::test::TestBatteryLevelProvider::SetBatteryState(absl::optional<base::BatteryLevelProvider::BatteryState> battery_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997766"></a>

## base::test::TestBatteryLevelProvider::CreateBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/test/power_monitor_test_utils.h, строка 39 · prototype

```
base::BatteryLevelProvider::BatteryState base::test::TestBatteryLevelProvider::CreateBatteryState(int battery_count=1,bool is_external_power_connected=false,int charge_percent=100)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997767"></a>

## base::RectifyCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/rectify_callback.h, строка 51 · function

```
auto base::RectifyCallback(Actual && callback)
```

AST · строки 51–54

```
52 Операция — using Impl = internal::RectifyCallbackImpl<Desired, std::decay_t<Actual>>;
53 Возвращает Impl::Rectify(std::move(callback))
```

<a id="sym-1997768"></a>

## base::internal::RectifyCallbackWrapper::Rectify

Source/ThirdParty/WebRTC/5414/Include/base/test/rectify_callback_internal.h, строка 33 · function

```
CallbackType<R (IgnoredArgs...,PartialArgs...)> base::internal::RectifyCallbackWrapper::Rectify(Actual && callback)
```

AST · строки 33–50

```
35 Если (IsOnceCallback<CallbackType<void()>>::value)
36   Возвращает BindOnce( [](OnceCallback<R(PartialArgs...)> callback, IgnoredArgs..., PartialArgs... args) { return std::move(callback).Run(std::forward<PartialArgs>(args)...); }, std::forward<Actual>(callback))
42 Иначе
43   Возвращает BindRepeating( [](const RepeatingCallback<R(PartialArgs...)> callback, IgnoredArgs..., PartialArgs... args) { return callback.Run(std::forward<PartialArgs>(args)...); }, std::forward<Actual>(callback))
```

<a id="sym-1997769"></a>

## base::internal::RectifyCallbackWrapper::Rectify::__anona06ed1f20102

Source/ThirdParty/WebRTC/5414/Include/base/test/rectify_callback_internal.h, строка 38 · function

```
base::internal::RectifyCallbackWrapper::Rectify::__anona06ed1f20102(OnceCallback<R(PartialArgs...)> callback, IgnoredArgs..., PartialArgs... args)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает std::move(callback).Run(std::forward<PartialArgs>(args)...)
```

<a id="sym-1997770"></a>

## base::internal::RectifyCallbackWrapper::Rectify::__anona06ed1f20202

Source/ThirdParty/WebRTC/5414/Include/base/test/rectify_callback_internal.h, строка 45 · function

```
base::internal::RectifyCallbackWrapper::Rectify::__anona06ed1f20202(const RepeatingCallback<R(PartialArgs...)> callback, IgnoredArgs..., PartialArgs... args)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — []
46 Возвращает callback.Run(std::forward<PartialArgs>(args)...)
```

<a id="sym-1997771"></a>

## base::internal::RectifyCallbackImpl::Rectify

Source/ThirdParty/WebRTC/5414/Include/base/test/rectify_callback_internal.h, строка 93 · function

```
DesiredCallbackType<R (DesiredArgs...)> base::internal::RectifyCallbackImpl::Rectify(ActualCallbackType<R (ActualArgs...)> callback)
```

AST · строки 93–113

```
95 Если (std::is_same_v<R(DesiredArgs...), R(ActualArgs...)>)
97   Возвращает callback
102 Если (!callback)
103   Возвращает NullCallback()
106 Операция — using IgnoreSignature = typename RectifyCallbackSplitter<sizeof...(DesiredArgs) - sizeof...(ActualArgs), void(DesiredArgs...)>::type;
110 Возвращает RectifyCallbackWrapper< DesiredCallbackType, R(ActualArgs...), IgnoreSignature>::Rectify(std::move(callback))
```

<a id="sym-1997772"></a>

## base::test::RepeatingTestFuture::RepeatingTestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 83 · prototype

```
base::test::RepeatingTestFuture::RepeatingTestFuture()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997773"></a>

## base::test::RepeatingTestFuture::RepeatingTestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 84 · prototype

```
base::test::RepeatingTestFuture::RepeatingTestFuture(const RepeatingTestFuture &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997774"></a>

## base::test::RepeatingTestFuture::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 85 · prototype

```
RepeatingTestFuture & base::test::RepeatingTestFuture::operator =(const RepeatingTestFuture &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997775"></a>

## base::test::RepeatingTestFuture::RepeatingTestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 86 · prototype

```
base::test::RepeatingTestFuture::RepeatingTestFuture(RepeatingTestFuture &&)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997776"></a>

## base::test::RepeatingTestFuture::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 87 · prototype

```
RepeatingTestFuture & base::test::RepeatingTestFuture::operator =(RepeatingTestFuture &&)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997777"></a>

## base::test::RepeatingTestFuture::~RepeatingTestFuture

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 88 · prototype

```
base::test::RepeatingTestFuture::~RepeatingTestFuture()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997778"></a>

## base::test::RepeatingTestFuture::AddValue

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 90 · function

```
void base::test::RepeatingTestFuture::AddValue(Types...values)
```

AST · строки 90–95

```
91 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
93 Вызывает elements_.push(std::make_tuple(std::forward<Types>(values)...))
94 Вызывает SignalElementIsAvailable()
```

<a id="sym-1997779"></a>

## base::test::RepeatingTestFuture::Wait

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 108 · function

```
bool base::test::RepeatingTestFuture::Wait()
```

AST · строки 108–115

```
109 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
111 Если (IsEmpty())
112   Вызывает WaitForANewElement()
114 Возвращает !IsEmpty()
```

<a id="sym-1997780"></a>

## base::test::RepeatingTestFuture::GetCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 134 · function

```
base::RepeatingCallback<void (CallbackArgumentsTypes...)> base::test::RepeatingTestFuture::GetCallback()
```

AST · строки 134–143

```
135 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
136 Возвращает base::BindRepeating( [](WeakPtr<RepeatingTestFuture<Types...>> future, CallbackArgumentsTypes... values) { if (future) future->AddValue(std::forward<CallbackArgumentsTypes>(values)...); }, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1997781"></a>

## base::test::RepeatingTestFuture::GetCallback::__anon2fbd9aac0102

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 138 · function

```
base::test::RepeatingTestFuture::GetCallback::__anon2fbd9aac0102(WeakPtr<RepeatingTestFuture<Types...>> future, CallbackArgumentsTypes... values)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — []
139 Если (future)
140   Вызывает future->AddValue(std::forward<CallbackArgumentsTypes>(values)...)
```

<a id="sym-1997782"></a>

## base::test::RepeatingTestFuture::GetCallback

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 145 · function

```
base::RepeatingCallback<void (Types...)> base::test::RepeatingTestFuture::GetCallback()
```

AST · строки 145–147

```
146 Возвращает GetCallback<Types...>()
```

<a id="sym-1997783"></a>

## base::test::RepeatingTestFuture::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 152 · function

```
bool base::test::RepeatingTestFuture::IsEmpty() const
```

AST · строки 152–156

```
153 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
155 Возвращает elements_.empty()
```

<a id="sym-1997784"></a>

## base::test::RepeatingTestFuture::Take

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 167 · function

```
FirstType base::test::RepeatingTestFuture::Take()
```

AST · строки 167–169

```
168 Возвращает std::get<0>(TakeTuple())
```

<a id="sym-1997785"></a>

## base::test::RepeatingTestFuture::Take

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 180 · function

```
TupleType base::test::RepeatingTestFuture::Take()
```

Возвращает результат TakeTuple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает TakeTuple()
```

<a id="sym-1997786"></a>

## base::test::RepeatingTestFuture::WaitForANewElement

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 186 · function

```
void base::test::RepeatingTestFuture::WaitForANewElement()
```

Границы Ctags · строки 186–194

```
187 Вызывает DCHECK(!run_loop_.has_value())
190 Вызывает run_loop_.emplace()
192 Вызывает run_loop_->Run()
193 Вызывает run_loop_.reset()
```

<a id="sym-1997787"></a>

## base::test::RepeatingTestFuture::SignalElementIsAvailable

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 196 · function

```
void base::test::RepeatingTestFuture::SignalElementIsAvailable()
```

Границы Ctags · строки 196–199

```
197 Если (run_loop_.has_value())
198   Вызывает run_loop_->Quit()
```

<a id="sym-1997788"></a>

## base::test::RepeatingTestFuture::TakeTuple

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 201 · function

```
TupleType base::test::RepeatingTestFuture::TakeTuple()
```

AST · строки 201–211

```
202 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
205 Объявляет — bool success = Wait();
206 Операция — DCHECK(success) << "Waiting for an element timed out."
208 Объявляет — auto result = std::move(elements_.front());
209 Вызывает elements_.pop()
210 Возвращает result
```

<a id="sym-1997789"></a>

## base::test::RepeatingTestFuture::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 213 · prototype

```
base::queue<TupleType> elements_ base::test::RepeatingTestFuture::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1997790"></a>

## base::test::RepeatingTestFuture::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 216 · prototype

```
absl::optional<base::RunLoop> run_loop_ base::test::RepeatingTestFuture::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
Used by Wait() to know when AddValue() is called.
```

<a id="sym-1997791"></a>

## base::test::RepeatingTestFuture::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/test/repeating_test_future.h, строка 218 · prototype

```
base::test::RepeatingTestFuture::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1997792"></a>

## base::test::ScopedChromeOSVersionInfo::ScopedChromeOSVersionInfo

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_chromeos_version_info.h, строка 23 · prototype

```
base::test::ScopedChromeOSVersionInfo::ScopedChromeOSVersionInfo(StringPiece lsb_release,Time lsb_release_time)
```

Комментарий исходника

```
Overrides |lsb_release| and |lsb_release_time|. For example, can be used to
simulate a specific OS version. Note that |lsb_release| must contain
CHROMEOS_RELEASE_NAME to make base::SysInfo::IsRunningOnChromeOS() return
true.
```

<a id="sym-1997793"></a>

## base::test::ScopedChromeOSVersionInfo::ScopedChromeOSVersionInfo

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_chromeos_version_info.h, строка 24 · prototype

```
base::test::ScopedChromeOSVersionInfo::ScopedChromeOSVersionInfo(const ScopedChromeOSVersionInfo &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997794"></a>

## base::test::ScopedChromeOSVersionInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_chromeos_version_info.h, строка 25 · prototype

```
ScopedChromeOSVersionInfo & base::test::ScopedChromeOSVersionInfo::operator =(const ScopedChromeOSVersionInfo &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997795"></a>

## base::test::ScopedChromeOSVersionInfo::~ScopedChromeOSVersionInfo

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_chromeos_version_info.h, строка 27 · prototype

```
base::test::ScopedChromeOSVersionInfo::~ScopedChromeOSVersionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997796"></a>

## base::test::ScopedCommandLine::ScopedCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_command_line.h, строка 19 · prototype

```
base::test::ScopedCommandLine::ScopedCommandLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997797"></a>

## base::test::ScopedCommandLine::~ScopedCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_command_line.h, строка 20 · prototype

```
base::test::ScopedCommandLine::~ScopedCommandLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997798"></a>

## base::test::ScopedCommandLine::GetProcessCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_command_line.h, строка 25 · prototype

```
CommandLine * base::test::ScopedCommandLine::GetProcessCommandLine()
```

Комментарий исходника

```
Gets the command line for the current process.
NOTE: Do not name this GetCommandLine as this will conflict with Windows's
GetCommandLine and get renamed to GetCommandLineW.
```

<a id="sym-1997799"></a>

## base::ScopedDevZero::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 22 · prototype

```
base::ScopedDevZero::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE()
```

[Одноимённые определения макроса](macros.md#macro-1730)

<a id="sym-1997800"></a>

## base::ScopedDevZero::Get

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 28 · prototype

```
scoped_refptr<ScopedDevZero> base::ScopedDevZero::Get()
```

Комментарий исходника

```
Returns a reference to the process-global /dev/zero. This must only be
called, and the returned reference released, on the main thread. Returns
null in case of failure to create the instance. It is good practice for
tests to ASSERT the returned pointer.
```

<a id="sym-1997801"></a>

## base::ScopedDevZero::ScopedDevZero

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 30 · prototype

```
base::ScopedDevZero::ScopedDevZero(const ScopedDevZero &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997802"></a>

## base::ScopedDevZero::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 31 · prototype

```
ScopedDevZero base::ScopedDevZero::operator =(const ScopedDevZero &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997803"></a>

## base::ScopedDevZero::ScopedDevZero

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 37 · prototype

```
base::ScopedDevZero::ScopedDevZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997804"></a>

## base::ScopedDevZero::~ScopedDevZero

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 38 · prototype

```
base::ScopedDevZero::~ScopedDevZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997805"></a>

## base::ScopedDevZero::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_dev_zero_fuchsia.h, строка 42 · prototype

```
bool base::ScopedDevZero::Initialize()
```

Комментарий исходника

```
Spins off the server thread and binds its pesudo-dir to /dev, returning
true if all goes well, or false in case of any error.
```

<a id="sym-1997806"></a>

## base::test::FeatureRefAndParams::FeatureRefAndParams

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 27 · prototype

```
base::test::FeatureRefAndParams::FeatureRefAndParams(const Feature & feature ABSL_ATTRIBUTE_LIFETIME_BOUND,const FieldTrialParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997807"></a>

## base::test::FeatureRefAndParams::FeatureRefAndParams

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 30 · prototype

```
base::test::FeatureRefAndParams::FeatureRefAndParams(const FeatureRefAndParams & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997808"></a>

## base::test::FeatureRefAndParams::~FeatureRefAndParams

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 32 · prototype

```
base::test::FeatureRefAndParams::~FeatureRefAndParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997809"></a>

## base::test::FeatureRef::FeatureRef

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 45 · function

```
base::test::FeatureRef::FeatureRef(const Feature & feature ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 45–46

```
46 Инициализирует — : feature_(feature)
46 Пустое тело функции.
```

<a id="sym-1997810"></a>

## base::test::FeatureRef::operator *

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 48 · function

```
const Feature & base::test::FeatureRef::operator *() const
```

Границы Ctags · строки 48–48

```
48 Возвращает *feature_
```

<a id="sym-1997811"></a>

## base::test::FeatureRef::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 49 · function

```
const Feature * base::test::FeatureRef::operator ->() const
```

AST · строки 49–49

```
49 Возвращает &*feature_
```

<a id="sym-1997812"></a>

## base::test::operator <

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 52 · function

```
bool base::test::operator <(const FeatureRef & lhs,const FeatureRef & rhs)
```

AST · строки 52–54

```
53 Возвращает &*lhs < &*rhs
```

<a id="sym-1997813"></a>

## base::test::ScopedFeatureList::ScopedFeatureList

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 85 · prototype

```
base::test::ScopedFeatureList::ScopedFeatureList()
```

Комментарий исходника

```
Constructs the instance in a non-initialized state.
```

<a id="sym-1997814"></a>

## base::test::ScopedFeatureList::ScopedFeatureList

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 88 · prototype

```
base::test::ScopedFeatureList::ScopedFeatureList(const Feature & enable_feature)
```

Комментарий исходника

```
Shorthand for immediately initializing with InitAndEnableFeature().
```

<a id="sym-1997815"></a>

## base::test::ScopedFeatureList::ScopedFeatureList

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 90 · prototype

```
base::test::ScopedFeatureList::ScopedFeatureList(const ScopedFeatureList &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997816"></a>

## base::test::ScopedFeatureList::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 91 · prototype

```
ScopedFeatureList & base::test::ScopedFeatureList::operator =(const ScopedFeatureList &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997817"></a>

## base::test::ScopedFeatureList::~ScopedFeatureList

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 93 · prototype

```
base::test::ScopedFeatureList::~ScopedFeatureList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997818"></a>

## base::test::ScopedFeatureList::Reset

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 96 · prototype

```
void base::test::ScopedFeatureList::Reset()
```

Комментарий исходника

```
Resets the instance to a non-initialized state.
```

<a id="sym-1997819"></a>

## base::test::ScopedFeatureList::Init

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 101 · prototype

```
void base::test::ScopedFeatureList::Init()
```

Комментарий исходника

```
Initializes and registers a FeatureList instance without any additional
enabled or disabled features. Existing state, if any, will be kept.
This is equivalent to calling InitWithFeatures({}, {}).
```

<a id="sym-1997820"></a>

## base::test::ScopedFeatureList::InitWithEmptyFeatureAndFieldTrialLists

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 108 · prototype

```
void base::test::ScopedFeatureList::InitWithEmptyFeatureAndFieldTrialLists()
```

Комментарий исходника

```
Initializes a FeatureList instance without any additional enabled or
disabled features. Existing state, if any, will be discarded.
Using this function is not generally recommended, as doing so in a test
removes the ability to run the test while passing additional
--enable-features flags from the command line.
```

<a id="sym-1997821"></a>

## base::test::ScopedFeatureList::InitWithNullFeatureAndFieldTrialLists

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 115 · prototype

```
void base::test::ScopedFeatureList::InitWithNullFeatureAndFieldTrialLists()
```

Комментарий исходника

```
Initializes a FeatureList instance and FieldTrialLists to be null and
clear all field trial parameters.
WARNING: This should not be generally used except for tests that require
manually instantiating objects like FieldTrialList, for example when
mocking an EntropyProvider.
```

<a id="sym-1997822"></a>

## base::test::ScopedFeatureList::InitWithFeatureList

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 121 · prototype

```
void base::test::ScopedFeatureList::InitWithFeatureList(std::unique_ptr<FeatureList> feature_list)
```

Комментарий исходника

```
WARNING: This method will reset any globally configured features to their
default values, which can hide feature interaction bugs. Please use
sparingly.  https://crbug.com/713390
Initializes and registers the given FeatureList instance.
```

<a id="sym-1997823"></a>

## base::test::ScopedFeatureList::InitFromCommandLine

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 129 · prototype

```
void base::test::ScopedFeatureList::InitFromCommandLine(const std::string & enable_features,const std::string & disable_features)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with the given enabled features and the
specified field trial parameters, and the given disabled features
with the given enabled and disabled features (comma-separated names).
Note: This creates a scoped global field trial list if there is not
currently one.
```

<a id="sym-1997824"></a>

## base::test::ScopedFeatureList::InitWithFeatures

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 138 · prototype

```
void base::test::ScopedFeatureList::InitWithFeatures(const std::vector<FeatureRef> & enabled_features,const std::vector<FeatureRef> & disabled_features)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with the given enabled and disabled features.
Any feature overrides already present in the global FeatureList will
continue to apply, unless they conflict with the overrides passed into this
method. This is important for testing potentially unexpected feature
interactions.
```

<a id="sym-1997825"></a>

## base::test::ScopedFeatureList::InitAndEnableFeature

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 143 · prototype

```
void base::test::ScopedFeatureList::InitAndEnableFeature(const Feature & feature)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with single enabled feature.
```

<a id="sym-1997826"></a>

## base::test::ScopedFeatureList::InitAndEnableFeatureWithParameters

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 150 · prototype

```
void base::test::ScopedFeatureList::InitAndEnableFeatureWithParameters(const Feature & feature,const FieldTrialParams & feature_parameters)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with single enabled feature and associated field
trial parameters.
Note: this creates a scoped global field trial list if there is not
currently one.
```

<a id="sym-1997827"></a>

## base::test::ScopedFeatureList::InitWithFeaturesAndParameters

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 159 · prototype

```
void base::test::ScopedFeatureList::InitWithFeaturesAndParameters(const std::vector<FeatureRefAndParams> & enabled_features,const std::vector<FeatureRef> & disabled_features)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with the given enabled features and the
specified field trial parameters, and the given disabled features.
Note: This creates a scoped global field trial list if there is not
currently one.
```

<a id="sym-1997828"></a>

## base::test::ScopedFeatureList::InitAndDisableFeature

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 165 · prototype

```
void base::test::ScopedFeatureList::InitAndDisableFeature(const Feature & feature)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with single disabled feature.
```

<a id="sym-1997829"></a>

## base::test::ScopedFeatureList::InitWithFeatureState

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 170 · prototype

```
void base::test::ScopedFeatureList::InitWithFeatureState(const Feature & feature,bool enabled)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with a single feature either enabled or
disabled depending on |enabled|.
```

<a id="sym-1997830"></a>

## base::test::ScopedFeatureList::InitWithFeaturesImpl

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 183 · prototype

```
void base::test::ScopedFeatureList::InitWithFeaturesImpl(const std::vector<FeatureRef> & enabled_features,const std::vector<FeatureRefAndParams> & enabled_features_and_params,const std::vector<FeatureRef> & disabled_features,bool keep_existing_states=true)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with the given enabled and disabled features.
Any feature overrides already present in the global FeatureList will
continue to apply, unless they conflict with the overrides passed into this
method.
Features to enable may be specified through either |enabled_features| or
|enabled_feature_and_params|, but not both (i.e. one of these must be
empty).
```

<a id="sym-1997831"></a>

## base::test::ScopedFeatureList::InitWithMergedFeatures

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_feature_list.h, строка 200 · prototype

```
void base::test::ScopedFeatureList::InitWithMergedFeatures(Features && merged_features,bool create_associated_field_trials,bool keep_existing_states)
```

Комментарий исходника

```
Initializes and registers a FeatureList instance based on the current
FeatureList and overridden with the given enabled and disabled features.
Any feature overrides already present in the global FeatureList will
continue to apply, unless they conflict with the overrides passed into this
method.
If |create_associated_field_trials| is true, associated field trials are
always created independent of feature parameters. If false, field trials
for features whose parameters are specified will be created.
If |keep_existing_states| is true, keep all states and override them
according to the |merged_features|. Otherwise, clear all states and
newly initialize all states with |merged_features|.
```

<a id="sym-1997832"></a>

## base::ScopedLocale::ScopedLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_locale.h, строка 16 · prototype

```
base::ScopedLocale::ScopedLocale(const std::string & locale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997833"></a>

## base::ScopedLocale::ScopedLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_locale.h, строка 18 · prototype

```
base::ScopedLocale::ScopedLocale(const ScopedLocale &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997834"></a>

## base::ScopedLocale::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_locale.h, строка 19 · prototype

```
ScopedLocale & base::ScopedLocale::operator =(const ScopedLocale &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997835"></a>

## base::ScopedLocale::~ScopedLocale

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_locale.h, строка 21 · prototype

```
base::ScopedLocale::~ScopedLocale()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997836"></a>

## logging::ScopedLoggingSettings::ScopedLoggingSettings

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 27 · prototype

```
logging::ScopedLoggingSettings::ScopedLoggingSettings()
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается ScopedLoggingSettings(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1997837"></a>

## logging::ScopedLoggingSettings::~ScopedLoggingSettings

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 28 · prototype

```
logging::ScopedLoggingSettings::~ScopedLoggingSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997838"></a>

## logging::ScopedLoggingSettings::ScopedLoggingSettings

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 30 · prototype

```
logging::ScopedLoggingSettings::ScopedLoggingSettings(const ScopedLoggingSettings &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997839"></a>

## logging::ScopedLoggingSettings::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 31 · prototype

```
ScopedLoggingSettings & logging::ScopedLoggingSettings::operator =(const ScopedLoggingSettings &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997840"></a>

## logging::ScopedLoggingSettings::SetLogFormat

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 34 · prototype

```
void logging::ScopedLoggingSettings::SetLogFormat(LogFormat) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997841"></a>

## logging::ScopedVmoduleSwitches::ScopedVmoduleSwitches

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 78 · prototype

```
logging::ScopedVmoduleSwitches::ScopedVmoduleSwitches()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997842"></a>

## logging::ScopedVmoduleSwitches::InitWithSwitches

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 81 · prototype

```
void logging::ScopedVmoduleSwitches::InitWithSwitches(const std::string & vmodule_switch)
```

Комментарий исходника

```
Specify which modules and levels to enable. This uses the same syntax as
the commandline flag, e.g. "file=1,dir/other_file=2".
```

<a id="sym-1997843"></a>

## logging::ScopedVmoduleSwitches::~ScopedVmoduleSwitches

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 82 · prototype

```
logging::ScopedVmoduleSwitches::~ScopedVmoduleSwitches()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997844"></a>

## logging::ScopedVmoduleSwitches::CreateVlogInfoWithSwitches

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_logging_settings.h, строка 87 · prototype

```
VlogInfo * logging::ScopedVmoduleSwitches::CreateVlogInfoWithSwitches(const std::string & vmodule_switch)
```

Комментарий исходника

```
Creates a new instance of |VlogInfo| adding |vmodule_switch|.
```

<a id="sym-1997845"></a>

## base::ScopedMockClockOverride::ScopedMockClockOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 34 · prototype

```
base::ScopedMockClockOverride::ScopedMockClockOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997846"></a>

## base::ScopedMockClockOverride::ScopedMockClockOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 36 · prototype

```
base::ScopedMockClockOverride::ScopedMockClockOverride(const ScopedMockClockOverride &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997847"></a>

## base::ScopedMockClockOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 37 · prototype

```
ScopedMockClockOverride & base::ScopedMockClockOverride::operator =(const ScopedMockClockOverride &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997848"></a>

## base::ScopedMockClockOverride::~ScopedMockClockOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 39 · prototype

```
base::ScopedMockClockOverride::~ScopedMockClockOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997849"></a>

## base::ScopedMockClockOverride::Now

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 41 · prototype

```
Time base::ScopedMockClockOverride::Now()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997850"></a>

## base::ScopedMockClockOverride::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 42 · prototype

```
TimeTicks base::ScopedMockClockOverride::NowTicks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997851"></a>

## base::ScopedMockClockOverride::NowThreadTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 43 · prototype

```
ThreadTicks base::ScopedMockClockOverride::NowThreadTicks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997852"></a>

## base::ScopedMockClockOverride::Advance

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_clock_override.h, строка 45 · prototype

```
void base::ScopedMockClockOverride::Advance(TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997853"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::ScopedMockTimeMessageLoopTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 29 · prototype

```
base::ScopedMockTimeMessageLoopTaskRunner::ScopedMockTimeMessageLoopTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997854"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::ScopedMockTimeMessageLoopTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 31 · prototype

```
base::ScopedMockTimeMessageLoopTaskRunner::ScopedMockTimeMessageLoopTaskRunner(const ScopedMockTimeMessageLoopTaskRunner &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997855"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 33 · prototype

```
ScopedMockTimeMessageLoopTaskRunner & base::ScopedMockTimeMessageLoopTaskRunner::operator =(const ScopedMockTimeMessageLoopTaskRunner &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997856"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::~ScopedMockTimeMessageLoopTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 36 · prototype

```
base::ScopedMockTimeMessageLoopTaskRunner::~ScopedMockTimeMessageLoopTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997857"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 38 · function

```
TestMockTimeTaskRunner * base::ScopedMockTimeMessageLoopTaskRunner::task_runner()
```

Возвращает результат task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает task_runner_.get()
```

<a id="sym-1997858"></a>

## base::ScopedMockTimeMessageLoopTaskRunner::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_mock_time_message_loop_task_runner.h, строка 39 · function

```
TestMockTimeTaskRunner * base::ScopedMockTimeMessageLoopTaskRunner::operator ->()
```

Возвращает результат task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает task_runner_.get()
```

<a id="sym-1997859"></a>

## base::test::ScopedOSInfoOverride::ScopedOSInfoOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 41 · prototype

```
base::test::ScopedOSInfoOverride::ScopedOSInfoOverride(Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997860"></a>

## base::test::ScopedOSInfoOverride::ScopedOSInfoOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 43 · prototype

```
base::test::ScopedOSInfoOverride::ScopedOSInfoOverride(const ScopedOSInfoOverride &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997861"></a>

## base::test::ScopedOSInfoOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 44 · prototype

```
ScopedOSInfoOverride & base::test::ScopedOSInfoOverride::operator =(const ScopedOSInfoOverride &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997862"></a>

## base::test::ScopedOSInfoOverride::~ScopedOSInfoOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 46 · prototype

```
base::test::ScopedOSInfoOverride::~ScopedOSInfoOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997863"></a>

## base::test::ScopedOSInfoOverride::CreateInfoOfType

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 52 · prototype

```
UniqueOsInfo base::test::ScopedOSInfoOverride::CreateInfoOfType(Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997864"></a>

## base::test::ScopedOSInfoOverride::deleter

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_os_info_override_win.h, строка 64 · prototype

```
void base::test::ScopedOSInfoOverride::deleter(base::win::OSInfo * info)
```

Комментарий исходника

```
Because the dtor of OSInfo is private, a custom deleter is needed to use
unique_ptr.
```

<a id="sym-1997865"></a>

## base::ScopedPathOverride::ScopedPathOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 22 · prototype

```
base::ScopedPathOverride::ScopedPathOverride(int key)
```

Комментарий исходника

```
Contructor that initializes the override to a scoped temp directory.
```

<a id="sym-1997866"></a>

## base::ScopedPathOverride::ScopedPathOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 25 · prototype

```
base::ScopedPathOverride::ScopedPathOverride(int key,const FilePath & dir)
```

Комментарий исходника

```
Constructor that would use a path provided by the user.
```

<a id="sym-1997867"></a>

## base::ScopedPathOverride::ScopedPathOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 28 · prototype

```
base::ScopedPathOverride::ScopedPathOverride(int key,const FilePath & path,bool is_absolute,bool create)
```

Комментарий исходника

```
See PathService::OverrideAndCreateIfNeeded.
```

<a id="sym-1997868"></a>

## base::ScopedPathOverride::ScopedPathOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 33 · prototype

```
base::ScopedPathOverride::ScopedPathOverride(const ScopedPathOverride &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997869"></a>

## base::ScopedPathOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 34 · prototype

```
ScopedPathOverride & base::ScopedPathOverride::operator =(const ScopedPathOverride &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997870"></a>

## base::ScopedPathOverride::~ScopedPathOverride

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 36 · prototype

```
base::ScopedPathOverride::~ScopedPathOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997871"></a>

## base::ScopedPathOverride::SaveOriginal

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_path_override.h, строка 40 · prototype

```
void base::ScopedPathOverride::SaveOriginal()
```

Комментарий исходника

```
Used for saving original_override_ when an override already exists.
```

<a id="sym-1997872"></a>

## content::FORWARD_DECLARE_TEST

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 18 · prototype

```
content::FORWARD_DECLARE_TEST(ContentBrowserTest,RunTimeoutInstalled)
```

[Одноимённые определения макроса](macros.md#macro-558)

<a id="sym-1997873"></a>

## base::test::FORWARD_DECLARE_TEST

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 24 · prototype

```
base::test::FORWARD_DECLARE_TEST(TaskEnvironmentTest,SetsDefaultRunTimeout)
```

[Одноимённые определения макроса](macros.md#macro-558)

<a id="sym-1997874"></a>

## base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 63 · prototype

```
base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout(const Location & timeout_enabled_from_here,TimeDelta timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997875"></a>

## base::test::ScopedRunLoopTimeout::~ScopedRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 65 · prototype

```
base::test::ScopedRunLoopTimeout::~ScopedRunLoopTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997876"></a>

## base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 69 · prototype

```
base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout(const Location & timeout_enabled_from_here,TimeDelta timeout,RepeatingCallback<std::string ()> on_timeout_log)
```

Комментарий исходника

```
Invokes |on_timeout_log| if |timeout| expires, and appends it to the
logged error message.
```

<a id="sym-1997877"></a>

## base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 73 · prototype

```
base::test::ScopedRunLoopTimeout::ScopedRunLoopTimeout(const ScopedRunLoopTimeout &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997878"></a>

## base::test::ScopedRunLoopTimeout::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 74 · prototype

```
ScopedRunLoopTimeout & base::test::ScopedRunLoopTimeout::operator =(const ScopedRunLoopTimeout &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997879"></a>

## base::test::ScopedRunLoopTimeout::ExistsForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 77 · prototype

```
bool base::test::ScopedRunLoopTimeout::ExistsForCurrentThread()
```

Комментарий исходника

```
Returns true if there is a Run() timeout configured on the current thread.
```

<a id="sym-1997880"></a>

## base::test::ScopedRunLoopTimeout::SetAddGTestFailureOnTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 79 · prototype

```
void base::test::ScopedRunLoopTimeout::SetAddGTestFailureOnTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997881"></a>

## base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 82 · prototype

```
base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES(ScopedRunLoopRunTimeoutTest,TimesOut)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997882"></a>

## base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 83 · prototype

```
base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES(ScopedRunLoopRunTimeoutTest,RunTasksUntilTimeout)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997883"></a>

## base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 84 · prototype

```
base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES(TaskEnvironmentTest,SetsDefaultRunTimeout)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997884"></a>

## base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 85 · prototype

```
base::test::ScopedRunLoopTimeout::FRIEND_TEST_ALL_PREFIXES(content::ContentBrowserTest,RunTimeoutInstalled)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1997885"></a>

## base::test::ScopedRunLoopTimeout::GetTimeoutForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 88 · prototype

```
const RunLoop::RunLoopTimeout * base::test::ScopedRunLoopTimeout::GetTimeoutForCurrentThread()
```

Комментарий исходника

```
Exposes the RunLoopTimeout to the friend tests (see above).
```

<a id="sym-1997886"></a>

## base::test::ScopedDisableRunLoopTimeout::ScopedDisableRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 96 · prototype

```
base::test::ScopedDisableRunLoopTimeout::ScopedDisableRunLoopTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997887"></a>

## base::test::ScopedDisableRunLoopTimeout::~ScopedDisableRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 97 · prototype

```
base::test::ScopedDisableRunLoopTimeout::~ScopedDisableRunLoopTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997888"></a>

## base::test::ScopedDisableRunLoopTimeout::ScopedDisableRunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 99 · prototype

```
base::test::ScopedDisableRunLoopTimeout::ScopedDisableRunLoopTimeout(const ScopedDisableRunLoopTimeout &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997889"></a>

## base::test::ScopedDisableRunLoopTimeout::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_run_loop_timeout.h, строка 100 · prototype

```
ScopedDisableRunLoopTimeout & base::test::ScopedDisableRunLoopTimeout::operator =(const ScopedDisableRunLoopTimeout &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997890"></a>

## base::test::ScopedRunningOnChromeOS::ScopedRunningOnChromeOS

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_running_on_chromeos.h, строка 16 · prototype

```
base::test::ScopedRunningOnChromeOS::ScopedRunningOnChromeOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997891"></a>

## base::test::ScopedRunningOnChromeOS::ScopedRunningOnChromeOS

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_running_on_chromeos.h, строка 17 · prototype

```
base::test::ScopedRunningOnChromeOS::ScopedRunningOnChromeOS(const ScopedRunningOnChromeOS &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997892"></a>

## base::test::ScopedRunningOnChromeOS::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_running_on_chromeos.h, строка 18 · prototype

```
ScopedRunningOnChromeOS & base::test::ScopedRunningOnChromeOS::operator =(const ScopedRunningOnChromeOS &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997893"></a>

## base::test::ScopedRunningOnChromeOS::~ScopedRunningOnChromeOS

Source/ThirdParty/WebRTC/5414/Include/base/test/scoped_running_on_chromeos.h, строка 19 · prototype

```
base::test::ScopedRunningOnChromeOS::~ScopedRunningOnChromeOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997894"></a>

## base::internal::TaskEvent::TaskEvent

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 33 · prototype

```
base::internal::TaskEvent::TaskEvent(int i,Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997895"></a>

## base::internal::SequencedTaskTracker::SequencedTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 41 · prototype

```
base::internal::SequencedTaskTracker::SequencedTaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997896"></a>

## base::internal::SequencedTaskTracker::SequencedTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 43 · prototype

```
base::internal::SequencedTaskTracker::SequencedTaskTracker(const SequencedTaskTracker &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997897"></a>

## base::internal::SequencedTaskTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 44 · prototype

```
SequencedTaskTracker & base::internal::SequencedTaskTracker::operator =(const SequencedTaskTracker &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997898"></a>

## base::internal::SequencedTaskTracker::PostWrappedNonNestableTask

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 47 · prototype

```
void base::internal::SequencedTaskTracker::PostWrappedNonNestableTask(SequencedTaskRunner * task_runner,OnceClosure task)
```

Комментарий исходника

```
Posts the non-nestable task |task|, and records its post event.
```

<a id="sym-1997899"></a>

## base::internal::SequencedTaskTracker::PostWrappedNestableTask

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 51 · prototype

```
void base::internal::SequencedTaskTracker::PostWrappedNestableTask(SequencedTaskRunner * task_runner,OnceClosure task)
```

Комментарий исходника

```
Posts the nestable task |task|, and records its post event.
```

<a id="sym-1997900"></a>

## base::internal::SequencedTaskTracker::PostWrappedDelayedNonNestableTask

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 55 · prototype

```
void base::internal::SequencedTaskTracker::PostWrappedDelayedNonNestableTask(SequencedTaskRunner * task_runner,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
Posts the delayed non-nestable task |task|, and records its post event.
```

<a id="sym-1997901"></a>

## base::internal::SequencedTaskTracker::PostNonNestableTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 60 · prototype

```
void base::internal::SequencedTaskTracker::PostNonNestableTasks(SequencedTaskRunner * task_runner,int task_count)
```

Комментарий исходника

```
Posts |task_count| non-nestable tasks.
```

<a id="sym-1997902"></a>

## base::internal::SequencedTaskTracker::GetTaskEvents

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 62 · prototype

```
const std::vector<TaskEvent> & base::internal::SequencedTaskTracker::GetTaskEvents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997903"></a>

## base::internal::SequencedTaskTracker::WaitForCompletedTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 65 · prototype

```
void base::internal::SequencedTaskTracker::WaitForCompletedTasks(int count)
```

Комментарий исходника

```
Returns after the tracker observes a total of |count| task completions.
```

<a id="sym-1997904"></a>

## base::internal::SequencedTaskTracker::~SequencedTaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 70 · prototype

```
base::internal::SequencedTaskTracker::~SequencedTaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997905"></a>

## base::internal::SequencedTaskTracker::RunTask

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 73 · prototype

```
void base::internal::SequencedTaskTracker::RunTask(OnceClosure task,int task_i)
```

Комментарий исходника

```
A task which runs |task|, recording the start and end events.
```

<a id="sym-1997906"></a>

## base::internal::SequencedTaskTracker::TaskPosted

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 77 · prototype

```
void base::internal::SequencedTaskTracker::TaskPosted(int i)
```

Комментарий исходника

```
Records a post event for task |i|. The owner is expected to be holding
|lock_| (unlike |TaskStarted| and |TaskEnded|).
```

<a id="sym-1997907"></a>

## base::internal::SequencedTaskTracker::TaskStarted

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 80 · prototype

```
void base::internal::SequencedTaskTracker::TaskStarted(int i)
```

Комментарий исходника

```
Records a start event for task |i|.
```

<a id="sym-1997908"></a>

## base::internal::SequencedTaskTracker::TaskEnded

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 83 · prototype

```
void base::internal::SequencedTaskTracker::TaskEnded(int i)
```

Комментарий исходника

```
Records a end event for task |i|.
```

<a id="sym-1997909"></a>

## base::internal::PrintTo

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 100 · prototype

```
void base::internal::PrintTo(const TaskEvent & event,std::ostream * os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997910"></a>

## base::internal::CheckNonNestableInvariants

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 110 · prototype

```
::testing::AssertionResult base::internal::CheckNonNestableInvariants(const std::vector<TaskEvent> & events,int task_count)
```

Комментарий исходника

```
Checks the non-nestable task invariants for all tasks in |events|.

The invariants are:
1) Events started and ended in the same order that they were posted.
2) Events for an individual tasks occur in the order {POST, START, END},
and there is only one instance of each event type for a task.
3) The only events between a task's START and END events are the POSTs of
other tasks. I.e. tasks were run sequentially, not interleaved.
```

<a id="sym-1997911"></a>

## base::SequencedTaskRunnerTest::SequencedTaskRunnerTest

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 119 · function

```
base::SequencedTaskRunnerTest::SequencedTaskRunnerTest()
```

AST · строки 119–120

```
120 Инициализирует — : task_tracker_(new internal::SequencedTaskTracker())
120 Пустое тело функции.
```

<a id="sym-1997912"></a>

## base::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 126 · prototype

```
base::TYPED_TEST_SUITE_P(SequencedTaskRunnerTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-1997913"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 132 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,SequentialNonNestable)
```

AST · строки 132–150

```
133 Объявляет — const int kTaskCount = 1000;
135 Вызывает this->delegate_.StartTaskRunner()
136 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
139 Вызывает this->task_tracker_->PostWrappedNonNestableTask( task_runner.get(), BindOnce(&PlatformThread::Sleep, Seconds(1)))
141 Цикл — for (int i = 1; i < kTaskCount; ++i)
142   Вызывает this->task_tracker_->PostWrappedNonNestableTask(task_runner.get(), OnceClosure())
146 Вызывает this->delegate_.StopTaskRunner()
148 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997914"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 155 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,SequentialNestable)
```

AST · строки 155–173

```
156 Объявляет — const int kTaskCount = 1000;
158 Вызывает this->delegate_.StartTaskRunner()
159 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
162 Вызывает this->task_tracker_->PostWrappedNestableTask( task_runner.get(), BindOnce(&PlatformThread::Sleep, Seconds(1)))
164 Цикл — for (int i = 1; i < kTaskCount; ++i)
165   Вызывает this->task_tracker_->PostWrappedNestableTask(task_runner.get(), OnceClosure())
169 Вызывает this->delegate_.StopTaskRunner()
171 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997915"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 178 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,SequentialDelayedNonNestable)
```

AST · строки 178–196

```
179 Объявляет — const int kTaskCount = 20;
180 Объявляет — const int kDelayIncrementMs = 50;
182 Вызывает this->delegate_.StartTaskRunner()
183 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
186 Цикл — for (int i = 0; i < kTaskCount; ++i)
187   Вызывает this->task_tracker_->PostWrappedDelayedNonNestableTask( task_runner.get(), OnceClosure(), Milliseconds(kDelayIncrementMs * i))
191 Вызывает this->task_tracker_->WaitForCompletedTasks(kTaskCount)
192 Вызывает this->delegate_.StopTaskRunner()
194 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997916"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 201 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,NonNestablePostFromNonNestableTask)
```

AST · строки 201–222

```
202 Объявляет — const int kParentCount = 10;
203 Объявляет — const int kChildrenPerParent = 10;
205 Вызывает this->delegate_.StartTaskRunner()
206 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
209 Цикл — for (int i = 0; i < kParentCount; ++i)
210   Объявляет — auto task = BindOnce(&internal::SequencedTaskTracker::PostNonNestableTasks, this->task_tracker_, RetainedRef(task_runner), kChildrenPerParent);
213   Вызывает this->task_tracker_->PostWrappedNonNestableTask(task_runner.get(), std::move(task))
217 Вызывает this->delegate_.StopTaskRunner()
219 Вызывает EXPECT_TRUE(CheckNonNestableInvariants( this->task_tracker_->GetTaskEvents(), kParentCount * (kChildrenPerParent + 1)))
```

<a id="sym-1997917"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 231 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,DelayedTasksSameDelay)
```

AST · строки 231–248

```
232 Объявляет — const int kTaskCount = 2;
233 Объявляет — const TimeDelta kDelay = Milliseconds(100);
235 Вызывает this->delegate_.StartTaskRunner()
236 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
239 Вызывает this->task_tracker_->PostWrappedDelayedNonNestableTask(task_runner.get(), OnceClosure(), kDelay)
241 Вызывает this->task_tracker_->PostWrappedDelayedNonNestableTask(task_runner.get(), OnceClosure(), kDelay)
243 Вызывает this->task_tracker_->WaitForCompletedTasks(kTaskCount)
244 Вызывает this->delegate_.StopTaskRunner()
246 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997918"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 253 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,DelayedTaskAfterLongTask)
```

AST · строки 253–270

```
254 Объявляет — const int kTaskCount = 2;
256 Вызывает this->delegate_.StartTaskRunner()
257 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
260 Вызывает this->task_tracker_->PostWrappedNonNestableTask( task_runner.get(), base::BindOnce(&PlatformThread::Sleep, Milliseconds(50)))
263 Вызывает this->task_tracker_->PostWrappedDelayedNonNestableTask( task_runner.get(), OnceClosure(), Milliseconds(10))
265 Вызывает this->task_tracker_->WaitForCompletedTasks(kTaskCount)
266 Вызывает this->delegate_.StopTaskRunner()
268 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997919"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 274 · function

```
base::TYPED_TEST_P(SequencedTaskRunnerTest,DelayedTaskAfterManyLongTasks)
```

AST · строки 274–293

```
275 Объявляет — const int kTaskCount = 11;
277 Вызывает this->delegate_.StartTaskRunner()
278 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = this->delegate_.GetTaskRunner();
281 Цикл — for (int i = 0; i < kTaskCount - 1; i++)
282   Вызывает this->task_tracker_->PostWrappedNonNestableTask( task_runner.get(), base::BindOnce(&PlatformThread::Sleep, Milliseconds(50)))
286 Вызывает this->task_tracker_->PostWrappedDelayedNonNestableTask( task_runner.get(), OnceClosure(), Milliseconds(10))
288 Вызывает this->task_tracker_->WaitForCompletedTasks(kTaskCount)
289 Вызывает this->delegate_.StopTaskRunner()
291 Вызывает EXPECT_TRUE(CheckNonNestableInvariants(this->task_tracker_->GetTaskEvents(), kTaskCount))
```

<a id="sym-1997920"></a>

## base::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/base/test/sequenced_task_runner_test_template.h, строка 303 · prototype

```
base::REGISTER_TYPED_TEST_SUITE_P(SequencedTaskRunnerTest,SequentialNonNestable,SequentialNestable,SequentialDelayedNonNestable,NonNestablePostFromNonNestableTask,DelayedTasksSameDelay,DelayedTaskAfterLongTask,DelayedTaskAfterManyLongTasks)
```

[Одноимённые определения макроса](macros.md#macro-1724)

Комментарий исходника

```
The SequencedTaskRunnerTest test case verifies behaviour that is expected
from a sequenced task runner in order to be conformant.
```

<a id="sym-1997921"></a>

## base::SimpleTestClock::SimpleTestClock

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_clock.h, строка 21 · prototype

```
base::SimpleTestClock::SimpleTestClock()
```

Комментарий исходника

```
Starts off with a clock set to Time().
```

<a id="sym-1997922"></a>

## base::SimpleTestClock::Now

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_clock.h, строка 24 · prototype

```
Time base::SimpleTestClock::Now() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997923"></a>

## base::SimpleTestClock::Advance

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_clock.h, строка 27 · prototype

```
void base::SimpleTestClock::Advance(TimeDelta delta)
```

Комментарий исходника

```
Advances the clock by |delta|.
```

<a id="sym-1997924"></a>

## base::SimpleTestClock::SetNow

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_clock.h, строка 30 · prototype

```
void base::SimpleTestClock::SetNow(Time now)
```

Комментарий исходника

```
Sets the clock to the given time.
```

<a id="sym-1997925"></a>

## base::SimpleTestTickClock::SimpleTestTickClock

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_tick_clock.h, строка 21 · prototype

```
base::SimpleTestTickClock::SimpleTestTickClock()
```

Комментарий исходника

```
Starts off with a clock set to TimeTicks().
```

<a id="sym-1997926"></a>

## base::SimpleTestTickClock::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_tick_clock.h, строка 24 · prototype

```
TimeTicks base::SimpleTestTickClock::NowTicks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997927"></a>

## base::SimpleTestTickClock::Advance

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_tick_clock.h, строка 27 · prototype

```
void base::SimpleTestTickClock::Advance(TimeDelta delta)
```

Комментарий исходника

```
Advances the clock by |delta|, which must not be negative.
```

<a id="sym-1997928"></a>

## base::SimpleTestTickClock::SetNowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/simple_test_tick_clock.h, строка 30 · prototype

```
void base::SimpleTestTickClock::SetNowTicks(TimeTicks ticks)
```

Комментарий исходника

```
Sets the clock to the given time.
```

<a id="sym-1997929"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 187 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(TimeSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997930"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 188 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(MainThreadType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997931"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 189 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(ThreadPoolExecutionMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997932"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 190 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(SubclassCreatesDefaultTaskRunner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997933"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 191 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(ThreadingMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997934"></a>

## base::test::TaskEnvironment::ValidTraits::ValidTraits

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 192 · prototype

```
base::test::TaskEnvironment::ValidTraits::ValidTraits(ThreadPoolCOMEnvironment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997935"></a>

## base::test::TaskEnvironment::TaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 201 · function

```
NOINLINE base::test::TaskEnvironment::TaskEnvironment(TaskEnvironmentTraits...traits)
```

AST · строки 201–215

```
215 Пустое тело функции.
```

<a id="sym-1997936"></a>

## base::test::TaskEnvironment::TaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 217 · prototype

```
base::test::TaskEnvironment::TaskEnvironment(const TaskEnvironment &)
```

Явное объявление · строки 217–217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997937"></a>

## base::test::TaskEnvironment::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 218 · prototype

```
TaskEnvironment & base::test::TaskEnvironment::operator =(const TaskEnvironment &)
```

Явное объявление · строки 218–218

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997938"></a>

## base::test::TaskEnvironment::~TaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 222 · prototype

```
base::test::TaskEnvironment::~TaskEnvironment()
```

Комментарий исходника

```
Waits until no undelayed ThreadPool tasks remain. Then, unregisters the
ThreadPoolInstance and the (Thread|Sequenced)TaskRunnerHandle.
```

<a id="sym-1997939"></a>

## base::test::TaskEnvironment::GetMainThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 225 · prototype

```
scoped_refptr<base::SingleThreadTaskRunner> base::test::TaskEnvironment::GetMainThreadTaskRunner()
```

Комментарий исходника

```
Returns a TaskRunner that schedules tasks on the main thread.
```

<a id="sym-1997940"></a>

## base::test::TaskEnvironment::MainThreadIsIdle

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 229 · prototype

```
bool base::test::TaskEnvironment::MainThreadIsIdle() const
```

Комментарий исходника

```
Returns whether the main thread's TaskRunner has pending tasks. This will
always return true if called right after RunUntilIdle.
```

<a id="sym-1997941"></a>

## base::test::TaskEnvironment::RunUntilIdle

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 247 · prototype

```
void base::test::TaskEnvironment::RunUntilIdle()
```

Комментарий исходника

```
Runs tasks until both the (Thread|Sequenced)TaskRunnerHandle and the
ThreadPool's non-delayed queues are empty.
While RunUntilIdle() is quite practical and sometimes even necessary -- for
example, to flush all tasks bound to Unretained() state before destroying
test members -- it should be used with caution per the following warnings:

WARNING #1: This may run long (flakily timeout) and even never return! Do
not use this when repeating tasks such as animated web pages
are present.
WARNING #2: This may return too early! For example, if used to run until an
incoming event has occurred but that event depends on a task in
a different queue -- e.g. a standalone base::Thread or a system
event.

As such, prefer RunLoop::Run() with an explicit RunLoop::QuitClosure() when
possible.
```

<a id="sym-1997942"></a>

## base::test::TaskEnvironment::FastForwardBy

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 256 · prototype

```
void base::test::TaskEnvironment::FastForwardBy(TimeDelta delta)
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Fast-forwards
virtual time by |delta|, causing all tasks on the main thread and thread
pool with a remaining delay less than or equal to |delta| to be executed in
their natural order before this returns. |delta| must be non-negative. Upon
returning from this method, NowTicks() will be >= the initial |NowTicks() +
delta|. It is guaranteed to be == iff tasks executed in this
FastForwardBy() didn't result in nested calls to time-advancing-methods.
```

<a id="sym-1997943"></a>

## base::test::TaskEnvironment::FastForwardUntilNoTasksRemain

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 263 · prototype

```
void base::test::TaskEnvironment::FastForwardUntilNoTasksRemain()
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME.
Short for FastForwardBy(TimeDelta::Max()).

WARNING: This has the same caveat as RunUntilIdle() and is even more likely
to spin forever (any RepeatingTimer will cause this).
```

<a id="sym-1997944"></a>

## base::test::TaskEnvironment::AdvanceClock

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 278 · prototype

```
void base::test::TaskEnvironment::AdvanceClock(TimeDelta delta)
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Advances virtual time
by |delta|. Unlike FastForwardBy, this does not run tasks. Prefer
FastForwardBy() when possible but this can be useful when testing blocked
pending tasks where being idle (required to fast-forward) is not possible.

Delayed tasks that are ripe as a result of this will be scheduled.
RunUntilIdle() can be used after this call to ensure those tasks have run.
Note: AdvanceClock(delta) + RunUntilIdle() is slightly different from
FastForwardBy(delta) in that time passes instantly before running any task
(whereas FastForwardBy() will advance the clock in the smallest increments
possible at a time). Hence FastForwardBy() is more realistic but
AdvanceClock() can be useful when testing edge case scenarios that
specifically handle more time than expected to have passed.
```

<a id="sym-1997945"></a>

## base::test::TaskEnvironment::GetMockTickClock

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 282 · prototype

```
const TickClock * base::test::TaskEnvironment::GetMockTickClock() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Returns a
TickClock whose time is updated by FastForward(By|UntilNoTasksRemain).
```

<a id="sym-1997946"></a>

## base::test::TaskEnvironment::GetMockClock

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 290 · prototype

```
const Clock * base::test::TaskEnvironment::GetMockClock() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Returns a
Clock whose time is updated by FastForward(By|UntilNoTasksRemain). The
initial value is implementation defined and should be queried by tests that
depend on it.
TickClock should be used instead of Clock to measure elapsed time in a
process. See time.h.
```

<a id="sym-1997947"></a>

## base::test::TaskEnvironment::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 297 · prototype

```
base::TimeTicks base::test::TaskEnvironment::NowTicks() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Returns the current
virtual tick time (based on a realistic Now(), sampled when this
TaskEnvironment was created, and manually advanced from that point on).
This is always equivalent to base::TimeTicks::Now() under
TimeSource::MOCK_TIME.
```

<a id="sym-1997948"></a>

## base::test::TaskEnvironment::GetPendingMainThreadTaskCount

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 302 · prototype

```
size_t base::test::TaskEnvironment::GetPendingMainThreadTaskCount() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME. Returns the number of
pending tasks (delayed and non-delayed) of the main thread's TaskRunner.
When debugging, you can use DescribeCurrentTasks() to see what those are.
```

<a id="sym-1997949"></a>

## base::test::TaskEnvironment::NextMainThreadPendingTaskDelay

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 307 · prototype

```
TimeDelta base::test::TaskEnvironment::NextMainThreadPendingTaskDelay() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME.
Returns the delay until the next pending task of the main thread's
TaskRunner if there is one, otherwise it returns TimeDelta::Max().
```

<a id="sym-1997950"></a>

## base::test::TaskEnvironment::NextTaskIsDelayed

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 312 · prototype

```
bool base::test::TaskEnvironment::NextTaskIsDelayed() const
```

Комментарий исходника

```
Only valid for instances using TimeSource::MOCK_TIME.
Returns true iff the next task is delayed. Returns false if the next task
is immediate or if there is no next task.
```

<a id="sym-1997951"></a>

## base::test::TaskEnvironment::DescribeCurrentTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 316 · prototype

```
void base::test::TaskEnvironment::DescribeCurrentTasks() const
```

Комментарий исходника

```
For debugging purposes: Dumps information about pending tasks on the main
thread, and currently running tasks on the thread pool.
```

<a id="sym-1997952"></a>

## base::test::TaskEnvironment::DetachFromThread

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 321 · prototype

```
void base::test::TaskEnvironment::DetachFromThread()
```

Комментарий исходника

```
Detach ThreadCheckers (will rebind on next usage), useful for the odd test
suite which doesn't run on the main thread but still has exclusive access
to driving this TaskEnvironment (e.g. WaylandClientTestSuiteServer).
```

<a id="sym-1997953"></a>

## base::test::TaskEnvironment::CreateThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 326 · prototype

```
TestTaskTracker * base::test::TaskEnvironment::CreateThreadPool()
```

Комментарий исходника

```
Callers outside of TaskEnvironment may not use the returned pointer. They
should just use base::ThreadPoolInstance::Get().
```

<a id="sym-1997954"></a>

## base::test::TaskEnvironment::DestructionObserver::DestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 330 · prototype

```
base::test::TaskEnvironment::DestructionObserver::DestructionObserver()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997955"></a>

## base::test::TaskEnvironment::DestructionObserver::~DestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 331 · prototype

```
base::test::TaskEnvironment::DestructionObserver::~DestructionObserver()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997956"></a>

## base::test::TaskEnvironment::DestructionObserver::DestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 333 · prototype

```
base::test::TaskEnvironment::DestructionObserver::DestructionObserver(const DestructionObserver &)
```

Явное объявление · строки 333–333

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997957"></a>

## base::test::TaskEnvironment::DestructionObserver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 334 · prototype

```
DestructionObserver & base::test::TaskEnvironment::DestructionObserver::operator =(const DestructionObserver &)
```

Явное объявление · строки 334–334

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997958"></a>

## base::test::TaskEnvironment::DestructionObserver::WillDestroyCurrentTaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 336 · prototype

```
void base::test::TaskEnvironment::DestructionObserver::WillDestroyCurrentTaskEnvironment()
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1997959"></a>

## base::test::TaskEnvironment::AddDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 342 · prototype

```
void base::test::TaskEnvironment::AddDestructionObserver(DestructionObserver * observer)
```

Комментарий исходника

```
Adds/removes a DestructionObserver to any TaskEnvironment. Observers are
notified when any TaskEnvironment goes out of scope (other than with a move
operation). Must be called on the main thread.
```

<a id="sym-1997960"></a>

## base::test::TaskEnvironment::RemoveDestructionObserver

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 343 · prototype

```
void base::test::TaskEnvironment::RemoveDestructionObserver(DestructionObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997961"></a>

## base::test::TaskEnvironment::ParallelExecutionFence::ParallelExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 354 · prototype

```
base::test::TaskEnvironment::ParallelExecutionFence::ParallelExecutionFence(const char * error_message="")
```

Комментарий исходника

```
Instantiates a ParallelExecutionFence, crashes with an optional
|error_message| if not invoked from test main thread.
```

<a id="sym-1997962"></a>

## base::test::TaskEnvironment::ParallelExecutionFence::~ParallelExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 355 · prototype

```
base::test::TaskEnvironment::ParallelExecutionFence::~ParallelExecutionFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997963"></a>

## base::test::TaskEnvironment::ParallelExecutionFence::ParallelExecutionFence

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 357 · prototype

```
base::test::TaskEnvironment::ParallelExecutionFence::ParallelExecutionFence(const ParallelExecutionFence &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997964"></a>

## base::test::TaskEnvironment::ParallelExecutionFence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 358 · prototype

```
ParallelExecutionFence & base::test::TaskEnvironment::ParallelExecutionFence::operator =(const ParallelExecutionFence & other)
```

Явное объявление · строки 358–358

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997965"></a>

## base::test::TaskEnvironment::TaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 374 · prototype

```
base::test::TaskEnvironment::TaskEnvironment(TaskEnvironment && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997966"></a>

## base::test::TaskEnvironment::main_thread_type

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 376 · function

```
MainThreadType base::test::TaskEnvironment::main_thread_type() const
```

AST · строки 376–378

```
377 Возвращает main_thread_type_
```

<a id="sym-1997967"></a>

## base::test::TaskEnvironment::thread_pool_execution_mode

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 380 · function

```
ThreadPoolExecutionMode base::test::TaskEnvironment::thread_pool_execution_mode() const
```

AST · строки 380–382

```
381 Возвращает thread_pool_execution_mode_
```

<a id="sym-1997968"></a>

## base::test::TaskEnvironment::GetMockTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 386 · prototype

```
sequence_manager::TimeDomain * base::test::TaskEnvironment::GetMockTimeDomain() const
```

Комментарий исходника

```
Returns the MockTimeDomain driving this TaskEnvironment if this instance is
using TimeSource::MOCK_TIME, nullptr otherwise.
```

<a id="sym-1997969"></a>

## base::test::TaskEnvironment::sequence_manager

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 388 · prototype

```
sequence_manager::SequenceManager * base::test::TaskEnvironment::sequence_manager() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997970"></a>

## base::test::TaskEnvironment::DeferredInitFromSubclass

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 390 · prototype

```
void base::test::TaskEnvironment::DeferredInitFromSubclass(scoped_refptr<base::SingleThreadTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997971"></a>

## base::test::TaskEnvironment::DestroyTaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 396 · prototype

```
void base::test::TaskEnvironment::DestroyTaskEnvironment()
```

Комментарий исходника

```
Derived classes may need to control when the task environment goes away
(e.g. ~FooTaskEnvironment() may want to effectively trigger
~TaskEnvironment() before its members are destroyed).
```

<a id="sym-1997972"></a>

## base::test::TaskEnvironment::InitializeThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 401 · prototype

```
void base::test::TaskEnvironment::InitializeThreadPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997973"></a>

## base::test::TaskEnvironment::DestroyThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 402 · prototype

```
void base::test::TaskEnvironment::DestroyThreadPool()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997974"></a>

## base::test::TaskEnvironment::CompleteInitialization

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 404 · prototype

```
void base::test::TaskEnvironment::CompleteInitialization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997975"></a>

## base::test::TaskEnvironment::TaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 408 · prototype

```
base::test::TaskEnvironment::TaskEnvironment(TimeSource time_source,MainThreadType main_thread_type,ThreadPoolExecutionMode thread_pool_execution_mode,ThreadingMode threading_mode,ThreadPoolCOMEnvironment thread_pool_com_environment,bool subclass_creates_default_taskrunner,trait_helpers::NotATraitTag tag)
```

Комментарий исходника

```
The template constructor has to be in the header but it delegates to this
constructor to initialize all other members out-of-line.
```

<a id="sym-1997976"></a>

## base::test::TaskEnvironment::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 461 · prototype

```
base::test::TaskEnvironment::THREAD_CHECKER(main_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
Used to verify thread-affinity of operations that must occur on the main
thread. This is the case for anything that modifies or drives the
|sequence_manager_|.
```

<a id="sym-1997977"></a>

## base::test::SingleThreadTaskEnvironment::SingleThreadTaskEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/test/task_environment.h, строка 470 · function

```
base::test::SingleThreadTaskEnvironment::SingleThreadTaskEnvironment(ArgTypes...args)
```

AST · строки 470–471

```
471 Инициализирует — : TaskEnvironment(ThreadingMode::MAIN_THREAD_ONLY, args...)
471 Пустое тело функции.
```

<a id="sym-1997978"></a>

## base::test::TaskTracker::TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 72 · prototype

```
base::test::TaskTracker::TaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997979"></a>

## base::test::TaskTracker::TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 74 · prototype

```
base::test::TaskTracker::TaskTracker(const TaskTracker &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997980"></a>

## base::test::TaskTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 75 · prototype

```
TaskTracker & base::test::TaskTracker::operator =(const TaskTracker &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997981"></a>

## base::test::TaskTracker::WrapTask

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 80 · prototype

```
RepeatingClosure base::test::TaskTracker::WrapTask(RepeatingClosure task,int i)
```

Комментарий исходника

```
Returns a closure that runs the given task and increments the run
count of |i| by one.  |task| may be null.  It is guaranteed that
only one task wrapped by a given tracker will be run at a time.
```

<a id="sym-1997982"></a>

## base::test::TaskTracker::GetTaskRunCounts

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 82 · prototype

```
std::map<int,int> base::test::TaskTracker::GetTaskRunCounts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997983"></a>

## base::test::TaskTracker::WaitForCompletedTasks

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 85 · prototype

```
void base::test::TaskTracker::WaitForCompletedTasks(int count)
```

Комментарий исходника

```
Returns after the tracker observes a total of |count| task completions.
```

<a id="sym-1997984"></a>

## base::test::TaskTracker::~TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 90 · prototype

```
base::test::TaskTracker::~TaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1997985"></a>

## base::test::TaskTracker::RunTask

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 92 · prototype

```
void base::test::TaskTracker::RunTask(RepeatingClosure task,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997986"></a>

## base::TaskRunnerTest::TaskRunnerTest

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 105 · function

```
base::TaskRunnerTest::TaskRunnerTest()
```

AST · строки 105–105

```
105 Инициализирует — : task_tracker_(base::MakeRefCounted<test::TaskTracker>())
105 Пустое тело функции.
```

<a id="sym-1997987"></a>

## base::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 111 · prototype

```
base::TYPED_TEST_SUITE_P(TaskRunnerTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-1997988"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 118 · function

```
base::TYPED_TEST_P(TaskRunnerTest,Basic)
```

AST · строки 118–136

```
119 Объявляет — std::map<int, int> expected_task_run_counts;
121 Вызывает this->delegate_.StartTaskRunner()
122 Объявляет — scoped_refptr<TaskRunner> task_runner = this->delegate_.GetTaskRunner();
124 Цикл — for (int i = 0; i < 20; ++i)
125   Объявляет — RepeatingClosure ith_task = this->task_tracker_->WrapTask(RepeatingClosure(), i);
127   Цикл — for (int j = 0; j < i + 1; ++j)
128     Вызывает task_runner->PostTask(FROM_HERE, ith_task)
129     Операция — ++expected_task_run_counts[i]
132 Вызывает this->delegate_.StopTaskRunner()
134 Вызывает EXPECT_EQ(expected_task_run_counts, this->task_tracker_->GetTaskRunCounts())
```

<a id="sym-1997989"></a>

## base::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 140 · function

```
base::TYPED_TEST_P(TaskRunnerTest,Delayed)
```

AST · строки 140–161

```
141 Объявляет — std::map<int, int> expected_task_run_counts;
142 Объявляет — int expected_total_tasks = 0;
144 Вызывает this->delegate_.StartTaskRunner()
145 Объявляет — scoped_refptr<TaskRunner> task_runner = this->delegate_.GetTaskRunner();
147 Цикл — for (int i = 0; i < 20; ++i)
148   Объявляет — RepeatingClosure ith_task = this->task_tracker_->WrapTask(RepeatingClosure(), i);
150   Цикл — for (int j = 0; j < i + 1; ++j)
151     Вызывает task_runner->PostDelayedTask(FROM_HERE, ith_task, base::Milliseconds(j))
152     Операция — ++expected_task_run_counts[i]
153     Операция — ++expected_total_tasks
156 Вызывает this->task_tracker_->WaitForCompletedTasks(expected_total_tasks)
157 Вызывает this->delegate_.StopTaskRunner()
159 Вызывает EXPECT_EQ(expected_task_run_counts, this->task_tracker_->GetTaskRunCounts())
```

<a id="sym-1997990"></a>

## base::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/base/test/task_runner_test_template.h, строка 165 · prototype

```
base::REGISTER_TYPED_TEST_SUITE_P(TaskRunnerTest,Basic,Delayed)
```

[Одноимённые определения макроса](macros.md#macro-1724)

Комментарий исходника

```
The TaskRunnerTest test case verifies behaviour that is expected from a
task runner in order to be conformant.
```

<a id="sym-1997991"></a>

## base::TestDiscardableMemoryAllocator::TestDiscardableMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 19 · prototype

```
base::TestDiscardableMemoryAllocator::TestDiscardableMemoryAllocator()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1997992"></a>

## base::TestDiscardableMemoryAllocator::TestDiscardableMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 21 · prototype

```
base::TestDiscardableMemoryAllocator::TestDiscardableMemoryAllocator(const TestDiscardableMemoryAllocator &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1997993"></a>

## base::TestDiscardableMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 23 · prototype

```
TestDiscardableMemoryAllocator & base::TestDiscardableMemoryAllocator::operator =(const TestDiscardableMemoryAllocator &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1997994"></a>

## base::TestDiscardableMemoryAllocator::AllocateLockedDiscardableMemory

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 27 · prototype

```
std::unique_ptr<DiscardableMemory> base::TestDiscardableMemoryAllocator::AllocateLockedDiscardableMemory(size_t size)
```

Комментарий исходника

```
Overridden from DiscardableMemoryAllocator:
```

<a id="sym-1997995"></a>

## base::TestDiscardableMemoryAllocator::GetBytesAllocated

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 30 · prototype

```
size_t base::TestDiscardableMemoryAllocator::GetBytesAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1997996"></a>

## base::TestDiscardableMemoryAllocator::ReleaseFreeMemory

Source/ThirdParty/WebRTC/5414/Include/base/test/test_discardable_memory_allocator.h, строка 32 · function

```
void base::TestDiscardableMemoryAllocator::ReleaseFreeMemory()
```

AST · строки 32–34

```
32 Пустое тело функции.
```

<a id="sym-1997997"></a>

## base::EvictFileFromSystemCacheWithRetry

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 30 · prototype

```
bool base::EvictFileFromSystemCacheWithRetry(const FilePath & file)
```

Комментарий исходника

```
Clear a specific file from the system cache like EvictFileFromSystemCache,
but on failure it will sleep and retry. On the Windows buildbots, eviction
can fail if the file is marked in use, and this will throw off timings that
rely on uncached files.
```

<a id="sym-1997998"></a>

## base::DieFileDie

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 35 · prototype

```
bool base::DieFileDie(const FilePath & file,bool recurse)
```

Комментарий исходника

```
Wrapper over base::Delete. On Windows repeatedly invokes Delete in case
of failure to workaround Windows file locking semantics. Returns true on
success.
```

<a id="sym-1997999"></a>

## base::CreateUniqueTempDirectoryScopedToTest

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 40 · prototype

```
FilePath base::CreateUniqueTempDirectoryScopedToTest()
```

Комментарий исходника

```
Creates a a new unique directory and returns the generated path. The
directory will be automatically deleted when the test completes. Failure
upon creation or deletion will cause a test failure.
```

<a id="sym-1998000"></a>

## base::SyncPageCacheToDisk

Source/ThirdParty/WebRTC/5414/Include/base/test/test_file_util.h, строка 45 · prototype

```
void base::SyncPageCacheToDisk()
```

Комментарий исходника

```
Synchronize all the dirty pages from the page cache to disk (on POSIX
systems). The Windows analogy for this operation is to 'Flush file buffers'.
Note: This is currently implemented as a no-op on Windows.
```

