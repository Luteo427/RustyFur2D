# Записи 1996001–1997000

[По модулям](README.md) · [Предыдущий том](symbols-1996.md) · [Следующий том](symbols-1998.md)

<a id="sym-1996001"></a>

## base::sequence_manager::internal::TaskQueueImpl::immediate_work_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 203 · function

```
const WorkQueue * base::sequence_manager::internal::TaskQueueImpl::immediate_work_queue() const
```

AST · строки 203–205

```
204 Возвращает main_thread_only().immediate_work_queue.get()
```

<a id="sym-1996002"></a>

## base::sequence_manager::internal::TaskQueueImpl::task_execution_trace_logger

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 207 · function

```
TaskExecutionTraceLogger base::sequence_manager::internal::TaskQueueImpl::task_execution_trace_logger() const
```

AST · строки 207–209

```
208 Возвращает main_thread_only().task_execution_trace_logger
```

<a id="sym-1996003"></a>

## base::sequence_manager::internal::TaskQueueImpl::RemoveAllCanceledDelayedTasksFromFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 215 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::RemoveAllCanceledDelayedTasksFromFront(LazyNow * lazy_now)
```

Комментарий исходника

```
Removes all canceled tasks from the front of the delayed incoming queue.
After calling this, GetNextDesiredWakeUp() is guaranteed to return a time
for a non-canceled task, if one exists. Return true if a canceled task was
removed.
```

<a id="sym-1996004"></a>

## base::sequence_manager::internal::TaskQueueImpl::MoveReadyDelayedTasksToWorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 221 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::MoveReadyDelayedTasksToWorkQueue(LazyNow * lazy_now,EnqueueOrder enqueue_order)
```

Комментарий исходника

```
Enqueues in `delayed_work_queue` all delayed tasks which must run now
(cannot be postponed) and possibly some delayed tasks which can run now but
could be postponed (due to how tasks are stored, it is not possible to
retrieve all such tasks efficiently). Must be called from the main thread.
```

<a id="sym-1996005"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 224 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::OnWakeUp(LazyNow * lazy_now,EnqueueOrder enqueue_order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996006"></a>

## base::sequence_manager::internal::TaskQueueImpl::wake_up_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 226 · function

```
const WakeUpQueue * base::sequence_manager::internal::TaskQueueImpl::wake_up_queue() const
```

AST · строки 226–228

```
227 Возвращает main_thread_only().wake_up_queue
```

<a id="sym-1996007"></a>

## base::sequence_manager::internal::TaskQueueImpl::heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 230 · function

```
HeapHandle base::sequence_manager::internal::TaskQueueImpl::heap_handle() const
```

AST · строки 230–230

```
230 Возвращает main_thread_only().heap_handle
```

<a id="sym-1996008"></a>

## base::sequence_manager::internal::TaskQueueImpl::set_heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 232 · function

```
void base::sequence_manager::internal::TaskQueueImpl::set_heap_handle(HeapHandle heap_handle)
```

AST · строки 232–234

```
233 Записывает в main_thread_only().heap_handle значение heap_handle
```

<a id="sym-1996009"></a>

## base::sequence_manager::internal::TaskQueueImpl::RequeueDeferredNonNestableTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 239 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RequeueDeferredNonNestableTask(DeferredNonNestableTask task)
```

Комментарий исходника

```
Pushes |task| onto the front of the specified work queue. Caution must be
taken with this API because you could easily starve out other work.
TODO(kraynov): Simplify non-nestable task logic https://crbug.com/845437.
```

<a id="sym-1996010"></a>

## base::sequence_manager::internal::TaskQueueImpl::PushImmediateIncomingTaskForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 241 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PushImmediateIncomingTaskForTest(Task task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996011"></a>

## base::sequence_manager::internal::TaskQueueImpl::ReclaimMemory

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 245 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ReclaimMemory(TimeTicks now)
```

Комментарий исходника

```
Iterates over |delayed_incoming_queue| removing canceled tasks. In
addition MaybeShrinkQueue is called on all internal queues.
```

<a id="sym-1996012"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetOnTaskStartedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 249 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetOnTaskStartedHandler(OnTaskStartedHandler handler)
```

Комментарий исходника

```
Allows wrapping TaskQueue to set a handler to subscribe for notifications
about started and completed tasks.
```

<a id="sym-1996013"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnTaskStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 250 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::OnTaskStarted(const Task & task,const TaskQueue::TaskTiming & task_timing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996014"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetOnTaskCompletedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 258 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetOnTaskCompletedHandler(OnTaskCompletedHandler handler)
```

Комментарий исходника

```
|task_timing| may be passed in Running state and may not have the end time,
so that the handler can run an additional task that is counted as a part of
the main task.
The handler can call TaskTiming::RecordTaskEnd, which is optional, to
finalize the task, and use the resulting timing.
```

<a id="sym-1996015"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnTaskCompleted

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 259 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::OnTaskCompleted(const Task & task,TaskQueue::TaskTiming * task_timing,LazyNow * lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996016"></a>

## base::sequence_manager::internal::TaskQueueImpl::RequiresTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 262 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::RequiresTaskTiming() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996017"></a>

## base::sequence_manager::internal::TaskQueueImpl::AddOnTaskPostedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 271 · prototype

```
std::unique_ptr<TaskQueue::OnTaskPostedCallbackHandle> base::sequence_manager::internal::TaskQueueImpl::AddOnTaskPostedHandler(OnTaskPostedHandler handler)
```

Комментарий исходника

```
Add a callback for adding custom functionality for processing posted task.
Callback will be dispatched while holding a scheduler lock. As a result,
callback should not call scheduler APIs directly, as this can lead to
deadlocks. For example, PostTask should not be called directly and
ScopedDeferTaskPosting::PostOrDefer should be used instead. `handler` must
not be a null callback.
```

<a id="sym-1996018"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetTaskExecutionTraceLogger

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 275 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetTaskExecutionTraceLogger(TaskExecutionTraceLogger logger)
```

Комментарий исходника

```
Set a callback to fill trace event arguments associated with the task
execution.
```

<a id="sym-1996019"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetSequenceManagerWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 277 · prototype

```
WeakPtr<SequenceManagerImpl> base::sequence_manager::internal::TaskQueueImpl::GetSequenceManagerWeakPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996020"></a>

## base::sequence_manager::internal::TaskQueueImpl::sequence_manager

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 279 · function

```
SequenceManagerImpl * base::sequence_manager::internal::TaskQueueImpl::sequence_manager() const
```

AST · строки 279–279

```
279 Возвращает sequence_manager_
```

<a id="sym-1996021"></a>

## base::sequence_manager::internal::TaskQueueImpl::IsUnregistered

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 283 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::IsUnregistered() const
```

Комментарий исходника

```
Returns true if this queue is unregistered or task queue manager is deleted
and this queue can be safely deleted on any thread.
```

<a id="sym-1996022"></a>

## base::sequence_manager::internal::TaskQueueImpl::UpdateWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 288 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::UpdateWakeUp(LazyNow * lazy_now)
```

Комментарий исходника

```
Updates this queue's next wake up time in the time domain,
taking into account the desired run time of queued tasks and
policies enforced by the Throttler.
```

<a id="sym-1996023"></a>

## base::sequence_manager::internal::TaskQueueImpl::SetNextWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 292 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::SetNextWakeUp(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Комментарий исходника

```
Sets this queue's next wake up time to |wake_up| in the time domain.
```

<a id="sym-1996024"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::GuardedTaskPoster

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 310 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::GuardedTaskPoster(TaskQueueImpl * outer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996025"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 312 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::PostTask(PostedTask task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996026"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::PostCancelableTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 313 · prototype

```
DelayedTaskHandle base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::PostCancelableTask(PostedTask task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996027"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::StartAcceptingOperations

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 315 · function

```
void base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::StartAcceptingOperations()
```

Передаёт управление operations_controller_.StartAcceptingOperations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–317

```
316 Вызывает operations_controller_.StartAcceptingOperations()
```

<a id="sym-1996028"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::ShutdownAndWaitForZeroOperations

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 319 · function

```
void base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::ShutdownAndWaitForZeroOperations()
```

AST · строки 319–325

```
320 Вызывает operations_controller_.ShutdownAndWaitForZeroOperations()
324 Записывает в outer_ значение nullptr
```

<a id="sym-1996029"></a>

## base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::~GuardedTaskPoster

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 330 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::GuardedTaskPoster::~GuardedTaskPoster()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996030"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::TaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 339 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::TaskRunner::TaskRunner(scoped_refptr<GuardedTaskPoster> task_poster,scoped_refptr<const AssociatedThreadId> associated_thread,TaskType task_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996031"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 344 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostDelayedTask(const Location & location,OnceClosure callback,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996032"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 347 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & location,OnceClosure callback,TimeTicks delayed_run_time,base::subtle::DelayPolicy delay_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996033"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostCancelableDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 352 · prototype

```
DelayedTaskHandle base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostCancelableDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & location,OnceClosure callback,TimeTicks delayed_run_time,base::subtle::DelayPolicy delay_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996034"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostCancelableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 358 · prototype

```
DelayedTaskHandle base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostCancelableDelayedTask(subtle::PostDelayedTaskPassKey,const Location & location,OnceClosure callback,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996035"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 362 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::TaskRunner::PostNonNestableDelayedTask(const Location & location,OnceClosure callback,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996036"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 365 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::TaskRunner::RunsTasksInCurrentSequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996037"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnTaskPostedCallbackHandleImpl::OnTaskPostedCallbackHandleImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 378 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::OnTaskPostedCallbackHandleImpl::OnTaskPostedCallbackHandleImpl(TaskQueueImpl * task_queue_impl,scoped_refptr<const AssociatedThreadId> associated_thread_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996038"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnTaskPostedCallbackHandleImpl::UnregisterTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 385 · function

```
void base::sequence_manager::internal::TaskQueueImpl::OnTaskPostedCallbackHandleImpl::UnregisterTaskQueue()
```

Выполняет присваивание task_queue_impl_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 385–385

```
385 Записывает в task_queue_impl_ значение nullptr
```

<a id="sym-1996039"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::DelayedIncomingQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 395 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::DelayedIncomingQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996040"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::DelayedIncomingQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 396 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::DelayedIncomingQueue(const DelayedIncomingQueue &)
```

Явное объявление · строки 396–396

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996041"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 397 · prototype

```
DelayedIncomingQueue & base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::operator =(const DelayedIncomingQueue &)
```

Явное объявление · строки 397–397

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996042"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::~DelayedIncomingQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 398 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::~DelayedIncomingQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996043"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::push

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 400 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::push(Task task)
```

[Одноимённые определения макроса](macros.md#macro-2337)

<a id="sym-1996044"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::remove

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 401 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::remove(HeapHandle heap_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996045"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::take_top

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 402 · prototype

```
Task base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::take_top()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996046"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::empty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 403 · function

```
bool base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::empty() const
```

Возвращает результат queue_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает queue_.empty()
```

<a id="sym-1996047"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::size

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 404 · function

```
size_t base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::size() const
```

Возвращает результат queue_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает queue_.size()
```

<a id="sym-1996048"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::top

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 405 · function

```
const Task & base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::top() const
```

Возвращает результат queue_.top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 405–405

```
405 Возвращает queue_.top()
```

<a id="sym-1996049"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::swap

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 406 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::swap(DelayedIncomingQueue * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996050"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::has_pending_high_resolution_tasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 408 · function

```
bool base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::has_pending_high_resolution_tasks() const
```

AST · строки 408–410

```
409 Возвращает pending_high_res_tasks_
```

<a id="sym-1996051"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::SweepCancelledTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 414 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::SweepCancelledTasks(SequenceManagerImpl * sequence_manager)
```

Комментарий исходника

```
TODO(crbug.com/1155905): we pass SequenceManager to be able to record
crash keys. Remove this parameter after chasing down this crash.
```

<a id="sym-1996052"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 415 · prototype

```
Value::List base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::AsValue(TimeTicks now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996053"></a>

## base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::Compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 419 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::DelayedIncomingQueue::Compare::operator ()(const Task & lhs,const Task & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996054"></a>

## base::sequence_manager::internal::TaskQueueImpl::MainThreadOnly::MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 428 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::MainThreadOnly::MainThreadOnly(TaskQueueImpl * task_queue,WakeUpQueue * wake_up_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996055"></a>

## base::sequence_manager::internal::TaskQueueImpl::MainThreadOnly::~MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 429 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::MainThreadOnly::~MainThreadOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996056"></a>

## base::sequence_manager::internal::TaskQueueImpl::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 484 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PostTask(PostedTask task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996057"></a>

## base::sequence_manager::internal::TaskQueueImpl::RemoveCancelableTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 485 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RemoveCancelableTask(HeapHandle heap_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996058"></a>

## base::sequence_manager::internal::TaskQueueImpl::PostImmediateTaskImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 487 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PostImmediateTaskImpl(PostedTask task,CurrentThread current_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996059"></a>

## base::sequence_manager::internal::TaskQueueImpl::PostDelayedTaskImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 488 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PostDelayedTaskImpl(PostedTask task,CurrentThread current_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996060"></a>

## base::sequence_manager::internal::TaskQueueImpl::PushOntoDelayedIncomingQueueFromMainThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 492 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PushOntoDelayedIncomingQueueFromMainThread(Task pending_task,LazyNow * lazy_now,bool notify_task_annotator)
```

Комментарий исходника

```
Push the task onto the |delayed_incoming_queue|. Lock-free main thread
only fast path.
```

<a id="sym-1996061"></a>

## base::sequence_manager::internal::TaskQueueImpl::PushOntoDelayedIncomingQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 498 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::PushOntoDelayedIncomingQueue(Task pending_task)
```

Комментарий исходника

```
Push the task onto the |delayed_incoming_queue|.  Slow path from other
threads.
```

<a id="sym-1996062"></a>

## base::sequence_manager::internal::TaskQueueImpl::ScheduleDelayedWorkTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 500 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ScheduleDelayedWorkTask(Task pending_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996063"></a>

## base::sequence_manager::internal::TaskQueueImpl::MoveReadyImmediateTasksToImmediateWorkQueueLocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 502 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::MoveReadyImmediateTasksToImmediateWorkQueueLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996064"></a>

## base::sequence_manager::internal::TaskQueueImpl::RecordQueuingDelayedTaskMetrics

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 507 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RecordQueuingDelayedTaskMetrics(const Task & pending_task,LazyNow * lazy_now)
```

Комментарий исходника

```
Records the delay for some tasks in the main thread and the size of the
|delayed_incoming_queue| pseudorandomly in a histogram.
```

<a id="sym-1996065"></a>

## base::sequence_manager::internal::TaskQueueImpl::TakeImmediateIncomingQueueTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 518 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::TakeImmediateIncomingQueueTasks(TaskDeque * queue)
```

Комментарий исходника

```
Extracts all the tasks from the immediate incoming queue and swaps it with
|queue| which must be empty.
Can be called from any thread.
```

<a id="sym-1996066"></a>

## base::sequence_manager::internal::TaskQueueImpl::TraceQueueSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 520 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::TraceQueueSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996067"></a>

## base::sequence_manager::internal::TaskQueueImpl::QueueAsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 521 · prototype

```
Value::List base::sequence_manager::internal::TaskQueueImpl::QueueAsValue(const TaskDeque & queue,TimeTicks now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996068"></a>

## base::sequence_manager::internal::TaskQueueImpl::TaskAsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 522 · prototype

```
Value::Dict base::sequence_manager::internal::TaskQueueImpl::TaskAsValue(const Task & task,TimeTicks now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996069"></a>

## base::sequence_manager::internal::TaskQueueImpl::MakeDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 525 · prototype

```
Task base::sequence_manager::internal::TaskQueueImpl::MakeDelayedTask(PostedTask delayed_task,LazyNow * lazy_now) const
```

Комментарий исходника

```
Returns a Task representation for `delayed_task`.
```

<a id="sym-1996070"></a>

## base::sequence_manager::internal::TaskQueueImpl::ActivateDelayedFenceIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 529 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ActivateDelayedFenceIfNeeded(const Task & task)
```

Комментарий исходника

```
Activate a delayed fence if a time has come based on `task`'s delayed run
time.
```

<a id="sym-1996071"></a>

## base::sequence_manager::internal::TaskQueueImpl::UpdateCrossThreadQueueStateLocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 532 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::UpdateCrossThreadQueueStateLocked()
```

Комментарий исходника

```
Updates state protected by any_thread_lock_.
```

<a id="sym-1996072"></a>

## base::sequence_manager::internal::TaskQueueImpl::GetTaskDelayAdjustment

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 535 · prototype

```
TimeDelta base::sequence_manager::internal::TaskQueueImpl::GetTaskDelayAdjustment(CurrentThread current_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996073"></a>

## base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromMainThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 539 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromMainThread(const Task & pending_task)
```

Комментарий исходника

```
Reports the task if it was due to IPC and was posted to a disabled queue.
This should be called after WillQueueTask has been called for the task.
```

<a id="sym-1996074"></a>

## base::sequence_manager::internal::TaskQueueImpl::ShouldReportIpcTaskQueuedFromAnyThreadLocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 540 · prototype

```
bool base::sequence_manager::internal::TaskQueueImpl::ShouldReportIpcTaskQueuedFromAnyThreadLocked(base::TimeDelta * time_since_disabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996075"></a>

## base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromAnyThreadLocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 543 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromAnyThreadLocked(const Task & pending_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996076"></a>

## base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromAnyThreadUnlocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 545 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::MaybeReportIpcTaskQueuedFromAnyThreadUnlocked(const Task & pending_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996077"></a>

## base::sequence_manager::internal::TaskQueueImpl::ReportIpcTaskQueued

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 546 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::ReportIpcTaskQueued(const Task & pending_task,const base::TimeDelta & time_since_disabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996078"></a>

## base::sequence_manager::internal::TaskQueueImpl::OnQueueUnblocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 550 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::OnQueueUnblocked()
```

Комментарий исходника

```
Invoked when the queue becomes enabled and not blocked by a fence.
```

<a id="sym-1996079"></a>

## base::sequence_manager::internal::TaskQueueImpl::InsertFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 552 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::InsertFence(Fence fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996080"></a>

## base::sequence_manager::internal::TaskQueueImpl::RemoveOnTaskPostedHandler

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 554 · prototype

```
void base::sequence_manager::internal::TaskQueueImpl::RemoveOnTaskPostedHandler(OnTaskPostedCallbackHandleImpl * on_task_posted_callback_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996081"></a>

## base::sequence_manager::internal::TaskQueueImpl::AnyThread::TracingOnly::TracingOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 569 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::AnyThread::TracingOnly::TracingOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996082"></a>

## base::sequence_manager::internal::TaskQueueImpl::AnyThread::TracingOnly::~TracingOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 570 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::AnyThread::TracingOnly::~TracingOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996083"></a>

## base::sequence_manager::internal::TaskQueueImpl::AnyThread::AnyThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 577 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::AnyThread::AnyThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996084"></a>

## base::sequence_manager::internal::TaskQueueImpl::AnyThread::~AnyThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 578 · prototype

```
base::sequence_manager::internal::TaskQueueImpl::AnyThread::~AnyThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996085"></a>

## base::sequence_manager::internal::TaskQueueImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 603 · prototype

```
AnyThread any_thread_ base::sequence_manager::internal::TaskQueueImpl::GUARDED_BY(any_thread_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996086"></a>

## base::sequence_manager::internal::TaskQueueImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 606 · function

```
MainThreadOnly & base::sequence_manager::internal::TaskQueueImpl::main_thread_only()
```

Границы Ctags · строки 606–609

```
607 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
608 Возвращает main_thread_only_
```

<a id="sym-1996087"></a>

## base::sequence_manager::internal::TaskQueueImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_impl.h, строка 610 · function

```
const MainThreadOnly & base::sequence_manager::internal::TaskQueueImpl::main_thread_only() const
```

Границы Ctags · строки 610–613

```
611 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
612 Возвращает main_thread_only_
```

<a id="sym-1996088"></a>

## base::sequence_manager::internal::TaskQueueSelector::TaskQueueSelector

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 35 · prototype

```
base::sequence_manager::internal::TaskQueueSelector::TaskQueueSelector(scoped_refptr<const AssociatedThreadId> associated_thread,const SequenceManager::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996089"></a>

## base::sequence_manager::internal::TaskQueueSelector::TaskQueueSelector

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 38 · prototype

```
base::sequence_manager::internal::TaskQueueSelector::TaskQueueSelector(const TaskQueueSelector &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996090"></a>

## base::sequence_manager::internal::TaskQueueSelector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 39 · prototype

```
TaskQueueSelector & base::sequence_manager::internal::TaskQueueSelector::operator =(const TaskQueueSelector &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996091"></a>

## base::sequence_manager::internal::TaskQueueSelector::AddQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 44 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::AddQueue(internal::TaskQueueImpl * queue)
```

Комментарий исходника

```
Called to register a queue that can be selected. This function is called
on the main thread.
```

<a id="sym-1996092"></a>

## base::sequence_manager::internal::TaskQueueSelector::RemoveQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 48 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::RemoveQueue(internal::TaskQueueImpl * queue)
```

Комментарий исходника

```
The specified work will no longer be considered for selection. This
function is called on the main thread.
```

<a id="sym-1996093"></a>

## base::sequence_manager::internal::TaskQueueSelector::EnableQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 52 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::EnableQueue(internal::TaskQueueImpl * queue)
```

Комментарий исходника

```
Make |queue| eligible for selection. This function is called on the main
thread. Must only be called if |queue| is disabled.
```

<a id="sym-1996094"></a>

## base::sequence_manager::internal::TaskQueueSelector::DisableQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 55 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::DisableQueue(internal::TaskQueueImpl * queue)
```

Комментарий исходника

```
Disable selection from |queue|. Must only be called if |queue| is enabled.
```

<a id="sym-1996095"></a>

## base::sequence_manager::internal::TaskQueueSelector::SetQueuePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 58 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::SetQueuePriority(internal::TaskQueueImpl * queue,TaskQueue::QueuePriority priority)
```

Комментарий исходника

```
Called get or set the priority of |queue|.
```

<a id="sym-1996096"></a>

## base::sequence_manager::internal::TaskQueueSelector::SelectWorkQueueToService

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 64 · prototype

```
WorkQueue * base::sequence_manager::internal::TaskQueueSelector::SelectWorkQueueToService(SelectTaskOption option=SelectTaskOption::kDefault)
```

Комментарий исходника

```
Called to choose the work queue from which the next task should be taken
and run. Return the queue to service if there is one or null otherwise.
This function is called on the main thread.
```

<a id="sym-1996097"></a>

## base::sequence_manager::internal::TaskQueueSelector::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 68 · prototype

```
Value::Dict base::sequence_manager::internal::TaskQueueSelector::AsValue() const
```

Комментарий исходника

```
Serialize the selector state for tracing/debugging.
```

<a id="sym-1996098"></a>

## base::sequence_manager::internal::TaskQueueSelector::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 72 · prototype

```
base::sequence_manager::internal::TaskQueueSelector::Observer::~Observer()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996099"></a>

## base::sequence_manager::internal::TaskQueueSelector::Observer::OnTaskQueueEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 75 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::Observer::OnTaskQueueEnabled(internal::TaskQueueImpl * queue)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996100"></a>

## base::sequence_manager::internal::TaskQueueSelector::SetTaskQueueSelectorObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 80 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::SetTaskQueueSelectorObserver(Observer * observer)
```

Комментарий исходника

```
Called once to set the Observer. This function is called
on the main thread. If |observer| is null, then no callbacks will occur.
```

<a id="sym-1996101"></a>

## base::sequence_manager::internal::TaskQueueSelector::GetHighestPendingPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 84 · prototype

```
absl::optional<TaskQueue::QueuePriority> base::sequence_manager::internal::TaskQueueSelector::GetHighestPendingPriority(SelectTaskOption option=SelectTaskOption::kDefault) const
```

Комментарий исходника

```
Returns the priority of the most important pending task if one exists.
O(1).
```

<a id="sym-1996102"></a>

## base::sequence_manager::internal::TaskQueueSelector::WorkQueueSetBecameEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 88 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::WorkQueueSetBecameEmpty(size_t set_index)
```

Комментарий исходника

```
WorkQueueSets::Observer implementation:
```

<a id="sym-1996103"></a>

## base::sequence_manager::internal::TaskQueueSelector::WorkQueueSetBecameNonEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 89 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::WorkQueueSetBecameNonEmpty(size_t set_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996104"></a>

## base::sequence_manager::internal::TaskQueueSelector::CollectSkippedOverLowerPriorityTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 93 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::CollectSkippedOverLowerPriorityTasks(const internal::WorkQueue * selected_work_queue,std::vector<const Task * > * result) const
```

Комментарий исходника

```
Populates |result| with tasks with lower priority than the first task from
|selected_work_queue| which could otherwise run now.
```

<a id="sym-1996105"></a>

## base::sequence_manager::internal::TaskQueueSelector::delayed_work_queue_sets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 98 · function

```
WorkQueueSets * base::sequence_manager::internal::TaskQueueSelector::delayed_work_queue_sets()
```

Применяет унарный оператор & к delayed_work_queue_sets_ и возвращает результат.

AST · строки 98–98

```
98 Возвращает &delayed_work_queue_sets_
```

<a id="sym-1996106"></a>

## base::sequence_manager::internal::TaskQueueSelector::immediate_work_queue_sets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 100 · function

```
WorkQueueSets * base::sequence_manager::internal::TaskQueueSelector::immediate_work_queue_sets()
```

Применяет унарный оператор & к immediate_work_queue_sets_ и возвращает результат.

AST · строки 100–102

```
101 Возвращает &immediate_work_queue_sets_
```

<a id="sym-1996107"></a>

## base::sequence_manager::internal::TaskQueueSelector::SetImmediateStarvationCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 106 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::SetImmediateStarvationCountForTest(int immediate_starvation_count)
```

Комментарий исходника

```
This method will force select an immediate task if those are being
starved by delayed tasks.
```

<a id="sym-1996108"></a>

## base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::ActivePriorityTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 119 · prototype

```
base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::ActivePriorityTracker()
```

Вхождение вызова · строки 119–119

```
119 В теле другой функции вызывается ActivePriorityTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996109"></a>

## base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::HasActivePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 121 · function

```
bool base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::HasActivePriority() const
```

Результат определяет оператор != для левого операнда active_priorities_ и правого операнда 0.

AST · строки 121–121

```
121 Возвращает active_priorities_ != 0
```

<a id="sym-1996110"></a>

## base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::IsActive

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 123 · function

```
bool base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::IsActive(TaskQueue::QueuePriority priority) const
```

AST · строки 123–125

```
124 Возвращает active_priorities_ & (1u << static_cast<size_t>(priority))
```

<a id="sym-1996111"></a>

## base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::SetActive

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 127 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::SetActive(TaskQueue::QueuePriority priority,bool is_active)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996112"></a>

## base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::HighestActivePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 129 · prototype

```
TaskQueue::QueuePriority base::sequence_manager::internal::TaskQueueSelector::ActivePriorityTracker::HighestActivePriority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996113"></a>

## base::sequence_manager::internal::TaskQueueSelector::SetOperationOldest::GetWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 149 · function

```
absl::optional<WorkQueueAndTaskOrder> base::sequence_manager::internal::TaskQueueSelector::SetOperationOldest::GetWithPriority(const WorkQueueSets & sets,TaskQueue::QueuePriority priority)
```

Возвращает результат sets.GetOldestQueueAndTaskOrderInSet с аргументами priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–153

```
152 Возвращает sets.GetOldestQueueAndTaskOrderInSet(priority)
```

<a id="sym-1996114"></a>

## base::sequence_manager::internal::TaskQueueSelector::SetOperationRandom::GetWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 158 · function

```
absl::optional<WorkQueueAndTaskOrder> base::sequence_manager::internal::TaskQueueSelector::SetOperationRandom::GetWithPriority(const WorkQueueSets & sets,TaskQueue::QueuePriority priority)
```

Возвращает результат sets.GetRandomQueueAndTaskOrderInSet с аргументами priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–162

```
161 Возвращает sets.GetRandomQueueAndTaskOrderInSet(priority)
```

<a id="sym-1996115"></a>

## base::sequence_manager::internal::TaskQueueSelector::ChooseWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 167 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueSelector::ChooseWithPriority(TaskQueue::QueuePriority priority) const
```

AST · строки 167–177

```
169 Если (immediate_starvation_count_ >= kMaxDelayedStarvationTasks)
170   Объявляет — WorkQueue* queue = ChooseImmediateOnlyWithPriority<SetOperation>(priority);
172   Если (queue)
173     Возвращает queue
174   Возвращает ChooseDelayedOnlyWithPriority<SetOperation>(priority)
176 Возвращает ChooseImmediateOrDelayedTaskWithPriority<SetOperation>(priority)
```

<a id="sym-1996116"></a>

## base::sequence_manager::internal::TaskQueueSelector::ChooseImmediateOnlyWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 180 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueSelector::ChooseImmediateOnlyWithPriority(TaskQueue::QueuePriority priority) const
```

AST · строки 180–187

```
182 Если (auto queue_and_order = SetOperation::GetWithPriority( immediate_work_queue_sets_, priority))
184   Возвращает queue_and_order->queue
186 Возвращает nullptr
```

<a id="sym-1996117"></a>

## base::sequence_manager::internal::TaskQueueSelector::ChooseDelayedOnlyWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 190 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueSelector::ChooseDelayedOnlyWithPriority(TaskQueue::QueuePriority priority) const
```

AST · строки 190–197

```
192 Если (auto queue_and_order = SetOperation::GetWithPriority(delayed_work_queue_sets_, priority))
194   Возвращает queue_and_order->queue
196 Возвращает nullptr
```

<a id="sym-1996118"></a>

## base::sequence_manager::internal::TaskQueueSelector::ChangeSetIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 200 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::ChangeSetIndex(internal::TaskQueueImpl * queue,TaskQueue::QueuePriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996119"></a>

## base::sequence_manager::internal::TaskQueueSelector::AddQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 202 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::AddQueueImpl(internal::TaskQueueImpl * queue,TaskQueue::QueuePriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996120"></a>

## base::sequence_manager::internal::TaskQueueSelector::RemoveQueueImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 204 · prototype

```
void base::sequence_manager::internal::TaskQueueSelector::RemoveQueueImpl(internal::TaskQueueImpl * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996121"></a>

## base::sequence_manager::internal::TaskQueueSelector::CheckContainsQueueForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 207 · prototype

```
bool base::sequence_manager::internal::TaskQueueSelector::CheckContainsQueueForTest(const internal::TaskQueueImpl * queue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996122"></a>

## base::sequence_manager::internal::TaskQueueSelector::ChooseImmediateOrDelayedTaskWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 211 · function

```
WorkQueue * base::sequence_manager::internal::TaskQueueSelector::ChooseImmediateOrDelayedTaskWithPriority(TaskQueue::QueuePriority priority) const
```

AST · строки 211–224

```
213 Если (auto immediate_queue_and_order = SetOperation::GetWithPriority( immediate_work_queue_sets_, priority))
215   Если (auto delayed_queue_and_order = SetOperation::GetWithPriority( delayed_work_queue_sets_, priority))
217     Возвращает immediate_queue_and_order->order < delayed_queue_and_order->order ? immediate_queue_and_order->queue : delayed_queue_and_order->queue
221   Возвращает immediate_queue_and_order->queue
223 Возвращает ChooseDelayedOnlyWithPriority<SetOperation>(priority)
```

<a id="sym-1996123"></a>

## base::sequence_manager::internal::TaskQueueSelector::NextPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 227 · prototype

```
TaskQueue::QueuePriority base::sequence_manager::internal::TaskQueueSelector::NextPriority(TaskQueue::QueuePriority priority)
```

Комментарий исходника

```
Returns the priority which is next after |priority|.
```

<a id="sym-1996124"></a>

## base::sequence_manager::internal::TaskQueueSelector::HasTasksWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_queue_selector.h, строка 231 · prototype

```
bool base::sequence_manager::internal::TaskQueueSelector::HasTasksWithPriority(TaskQueue::QueuePriority priority) const
```

Комментарий исходника

```
Returns true if there are pending tasks with priority |priority|.
```

<a id="sym-1996125"></a>

## base::sequence_manager::TaskTimeObserver::TaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 16 · prototype

```
base::sequence_manager::TaskTimeObserver::TaskTimeObserver()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996126"></a>

## base::sequence_manager::TaskTimeObserver::TaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 17 · prototype

```
base::sequence_manager::TaskTimeObserver::TaskTimeObserver(const TaskTimeObserver &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996127"></a>

## base::sequence_manager::TaskTimeObserver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 18 · prototype

```
TaskTimeObserver & base::sequence_manager::TaskTimeObserver::operator =(const TaskTimeObserver &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996128"></a>

## base::sequence_manager::TaskTimeObserver::~TaskTimeObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 19 · prototype

```
base::sequence_manager::TaskTimeObserver::~TaskTimeObserver()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996129"></a>

## base::sequence_manager::TaskTimeObserver::WillProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 22 · prototype

```
void base::sequence_manager::TaskTimeObserver::WillProcessTask(TimeTicks start_time)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996130"></a>

## base::sequence_manager::TaskTimeObserver::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/task_time_observer.h, строка 25 · prototype

```
void base::sequence_manager::TaskTimeObserver::DidProcessTask(TimeTicks start_time,TimeTicks end_time)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996131"></a>

## base::sequence_manager::internal::PostedTask::PostedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 33 · prototype

```
base::sequence_manager::internal::PostedTask::PostedTask(scoped_refptr<SequencedTaskRunner> task_runner,OnceClosure callback,Location location,TimeDelta delay=base::TimeDelta (),Nestable nestable=Nestable::kNestable,TaskType task_type=kTaskTypeNone,WeakPtr<DelayedTaskHandleDelegate> delayed_task_handle_delegate=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996132"></a>

## base::sequence_manager::internal::PostedTask::PostedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 41 · prototype

```
base::sequence_manager::internal::PostedTask::PostedTask(scoped_refptr<SequencedTaskRunner> task_runner,OnceClosure callback,Location location,TimeTicks delayed_run_time,subtle::DelayPolicy delay_policy,Nestable nestable=Nestable::kNestable,TaskType task_type=kTaskTypeNone,WeakPtr<DelayedTaskHandleDelegate> delayed_task_handle_delegate=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996133"></a>

## base::sequence_manager::internal::PostedTask::PostedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 50 · prototype

```
base::sequence_manager::internal::PostedTask::PostedTask(PostedTask && move_from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996134"></a>

## base::sequence_manager::internal::PostedTask::PostedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 51 · prototype

```
base::sequence_manager::internal::PostedTask::PostedTask(const PostedTask &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996135"></a>

## base::sequence_manager::internal::PostedTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 52 · prototype

```
PostedTask & base::sequence_manager::internal::PostedTask::operator =(const PostedTask &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996136"></a>

## base::sequence_manager::internal::PostedTask::~PostedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 53 · prototype

```
base::sequence_manager::internal::PostedTask::~PostedTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996137"></a>

## base::sequence_manager::internal::PostedTask::is_delayed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 55 · function

```
bool base::sequence_manager::internal::PostedTask::is_delayed() const
```

AST · строки 55–59

```
56 Возвращает absl::holds_alternative<TimeTicks>(delay_or_delayed_run_time) ? !absl::get<TimeTicks>(delay_or_delayed_run_time).is_null() : !absl::get<TimeDelta>(delay_or_delayed_run_time).is_zero()
```

<a id="sym-1996138"></a>

## base::sequence_manager::WakeUp::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 88 · function

```
bool base::sequence_manager::WakeUp::operator !=(const WakeUp & other) const
```

AST · строки 88–91

```
89 Возвращает time != other.time || leeway != other.leeway || resolution != other.resolution || delay_policy != other.delay_policy
```

<a id="sym-1996139"></a>

## base::sequence_manager::WakeUp::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 93 · function

```
bool base::sequence_manager::WakeUp::operator ==(const WakeUp & other) const
```

AST · строки 93–93

```
93 Возвращает !(*this != other)
```

<a id="sym-1996140"></a>

## base::sequence_manager::WakeUp::is_immediate

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 95 · function

```
bool base::sequence_manager::WakeUp::is_immediate() const
```

Возвращает результат time.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает time.is_null()
```

<a id="sym-1996141"></a>

## base::sequence_manager::WakeUp::earliest_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 97 · prototype

```
TimeTicks base::sequence_manager::WakeUp::earliest_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996142"></a>

## base::sequence_manager::WakeUp::latest_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 98 · prototype

```
TimeTicks base::sequence_manager::WakeUp::latest_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996143"></a>

## base::sequence_manager::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 108 · prototype

```
base::sequence_manager::Task::Task(internal::PostedTask posted_task,EnqueueOrder sequence_order,EnqueueOrder enqueue_order=EnqueueOrder (),TimeTicks queue_time=TimeTicks (),WakeUpResolution wake_up_resolution=WakeUpResolution::kLow,TimeDelta leeway=TimeDelta ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1996144"></a>

## base::sequence_manager::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 114 · prototype

```
base::sequence_manager::Task::Task(Task && move_from)
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается Task(Task&& move_from). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996145"></a>

## base::sequence_manager::Task::~Task

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 115 · prototype

```
base::sequence_manager::Task::~Task()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996146"></a>

## base::sequence_manager::Task::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 116 · prototype

```
Task & base::sequence_manager::Task::operator =(Task && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996147"></a>

## base::sequence_manager::Task::enqueue_order

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 120 · function

```
EnqueueOrder base::sequence_manager::Task::enqueue_order() const
```

AST · строки 120–123

```
121 Вызывает DCHECK(enqueue_order_)
122 Возвращает enqueue_order_
```

<a id="sym-1996148"></a>

## base::sequence_manager::Task::set_enqueue_order

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 125 · function

```
void base::sequence_manager::Task::set_enqueue_order(EnqueueOrder enqueue_order)
```

AST · строки 125–128

```
126 Вызывает DCHECK(!enqueue_order_)
127 Записывает в enqueue_order_ значение enqueue_order
```

<a id="sym-1996149"></a>

## base::sequence_manager::Task::enqueue_order_set

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 130 · function

```
bool base::sequence_manager::Task::enqueue_order_set() const
```

AST · строки 130–130

```
130 Возвращает enqueue_order_
```

<a id="sym-1996150"></a>

## base::sequence_manager::Task::task_order

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 132 · prototype

```
TaskOrder base::sequence_manager::Task::task_order() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996151"></a>

## base::sequence_manager::Task::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 151 · prototype

```
void base::sequence_manager::Task::SetHeapHandle(HeapHandle heap_handle)
```

Комментарий исходника

```
Implement the intrusive heap contract.
```

<a id="sym-1996152"></a>

## base::sequence_manager::Task::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 152 · prototype

```
void base::sequence_manager::Task::ClearHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996153"></a>

## base::sequence_manager::Task::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 153 · prototype

```
HeapHandle base::sequence_manager::Task::GetHeapHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996154"></a>

## base::sequence_manager::Task::IsCanceled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 157 · prototype

```
bool base::sequence_manager::Task::IsCanceled() const
```

Комментарий исходника

```
Returns true if this task was canceled, either through weak pointer
invalidation or through |delayed_task_handle_delegate_|.
```

<a id="sym-1996155"></a>

## base::sequence_manager::Task::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/tasks.h, строка 161 · prototype

```
void base::sequence_manager::Task::WillRunTask()
```

Комментарий исходника

```
Indicates that this task will be executed. Used to invalidate
|delayed_task_handle_delegate_|, if any, just before task execution.
```

<a id="sym-1996156"></a>

## base::sequence_manager::FakeTask::FakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/fake_task.h, строка 16 · prototype

```
base::sequence_manager::FakeTask::FakeTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996157"></a>

## base::sequence_manager::FakeTask::FakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/fake_task.h, строка 17 · prototype

```
base::sequence_manager::FakeTask::FakeTask(TaskType task_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996158"></a>

## base::sequence_manager::FakeTaskTiming::FakeTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/fake_task.h, строка 22 · prototype

```
base::sequence_manager::FakeTaskTiming::FakeTaskTiming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996159"></a>

## base::sequence_manager::FakeTaskTiming::FakeTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/fake_task.h, строка 23 · prototype

```
base::sequence_manager::FakeTaskTiming::FakeTaskTiming(TimeTicks start,TimeTicks end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996160"></a>

## base::sequence_manager::FakeTaskTiming::FakeTaskTiming

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/fake_task.h, строка 24 · prototype

```
base::sequence_manager::FakeTaskTiming::FakeTaskTiming(TimeTicks start,TimeTicks end,ThreadTicks thread_start,ThreadTicks thread_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996161"></a>

## base::sequence_manager::MockTimeDomain::MockTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 19 · prototype

```
base::sequence_manager::MockTimeDomain::MockTimeDomain(TimeTicks initial_now_ticks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996162"></a>

## base::sequence_manager::MockTimeDomain::MockTimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 20 · prototype

```
base::sequence_manager::MockTimeDomain::MockTimeDomain(const MockTimeDomain &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996163"></a>

## base::sequence_manager::MockTimeDomain::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 21 · prototype

```
MockTimeDomain & base::sequence_manager::MockTimeDomain::operator =(const MockTimeDomain &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996164"></a>

## base::sequence_manager::MockTimeDomain::SetNowTicks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 24 · prototype

```
void base::sequence_manager::MockTimeDomain::SetNowTicks(TimeTicks now_ticks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996165"></a>

## base::sequence_manager::MockTimeDomain::NowTicks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 27 · prototype

```
TimeTicks base::sequence_manager::MockTimeDomain::NowTicks() const
```

Комментарий исходника

```
TickClock implementation:
```

<a id="sym-1996166"></a>

## base::sequence_manager::MockTimeDomain::MaybeFastForwardToWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 30 · prototype

```
bool base::sequence_manager::MockTimeDomain::MaybeFastForwardToWakeUp(absl::optional<WakeUp> next_wake_up,bool quit_when_idle_requested)
```

Комментарий исходника

```
TimeDomain implementation:
```

<a id="sym-1996167"></a>

## base::sequence_manager::MockTimeDomain::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_domain.h, строка 32 · prototype

```
const char * base::sequence_manager::MockTimeDomain::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996168"></a>

## base::sequence_manager::MockTimeMessagePump::MockTimeMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 30 · prototype

```
base::sequence_manager::MockTimeMessagePump::MockTimeMessagePump(SimpleTestTickClock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996169"></a>

## base::sequence_manager::MockTimeMessagePump::Run

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 34 · prototype

```
void base::sequence_manager::MockTimeMessagePump::Run(Delegate * delegate)
```

Комментарий исходника

```
MessagePump implementation
```

<a id="sym-1996170"></a>

## base::sequence_manager::MockTimeMessagePump::Quit

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 35 · prototype

```
void base::sequence_manager::MockTimeMessagePump::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996171"></a>

## base::sequence_manager::MockTimeMessagePump::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 36 · prototype

```
void base::sequence_manager::MockTimeMessagePump::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996172"></a>

## base::sequence_manager::MockTimeMessagePump::ScheduleDelayedWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 37 · prototype

```
void base::sequence_manager::MockTimeMessagePump::ScheduleDelayedWork(const Delegate::NextWorkInfo & next_work_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996173"></a>

## base::sequence_manager::MockTimeMessagePump::next_wake_up_time

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 42 · function

```
TimeTicks base::sequence_manager::MockTimeMessagePump::next_wake_up_time() const
```

AST · строки 42–42

```
42 Возвращает next_wake_up_time_
```

<a id="sym-1996174"></a>

## base::sequence_manager::MockTimeMessagePump::SetQuitAfterDoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 47 · function

```
void base::sequence_manager::MockTimeMessagePump::SetQuitAfterDoWork(bool quit_after_do_some_work)
```

Выполняет присваивание quit_after_do_some_work_ из quit_after_do_some_work. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–49

```
48 Записывает в quit_after_do_some_work_ значение quit_after_do_some_work
```

<a id="sym-1996175"></a>

## base::sequence_manager::MockTimeMessagePump::SetAllowTimeToAutoAdvanceUntil

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 57 · function

```
void base::sequence_manager::MockTimeMessagePump::SetAllowTimeToAutoAdvanceUntil(TimeTicks advance_until)
```

Выполняет присваивание allow_advance_until_ из advance_until. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в allow_advance_until_ значение advance_until
```

<a id="sym-1996176"></a>

## base::sequence_manager::MockTimeMessagePump::SetStopWhenMessagePumpIsIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 63 · function

```
void base::sequence_manager::MockTimeMessagePump::SetStopWhenMessagePumpIsIdle(bool stop_when_message_pump_is_idle)
```

Выполняет присваивание stop_when_message_pump_is_idle_ из stop_when_message_pump_is_idle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–65

```
64 Записывает в stop_when_message_pump_is_idle_ значение stop_when_message_pump_is_idle
```

<a id="sym-1996177"></a>

## base::sequence_manager::MockTimeMessagePump::MaybeAdvanceTime

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/mock_time_message_pump.h, строка 70 · prototype

```
bool base::sequence_manager::MockTimeMessagePump::MaybeAdvanceTime(TimeTicks target_time)
```

Комментарий исходника

```
Returns true if the clock was indeed advanced and thus we should attempt
another iteration of the DoWork-DoIdleWork-loop.
```

<a id="sym-1996178"></a>

## base::sequence_manager::SequenceManagerForTest::~SequenceManagerForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 21 · prototype

```
base::sequence_manager::SequenceManagerForTest::~SequenceManagerForTest()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996179"></a>

## base::sequence_manager::SequenceManagerForTest::Create

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 26 · prototype

```
std::unique_ptr<SequenceManagerForTest> base::sequence_manager::SequenceManagerForTest::Create(SequenceManagerImpl * funneled_sequence_manager,scoped_refptr<SingleThreadTaskRunner> task_runner,const TickClock * clock,SequenceManager::Settings settings=SequenceManager::Settings::Builder ().SetRandomisedSamplingEnabled (true).Build ())
```

Комментарий исходника

```
Creates SequenceManagerForTest using ThreadControllerImpl constructed with
the given arguments. ThreadControllerImpl is slightly overridden to skip
nesting observers registration if message loop is absent.
```

<a id="sym-1996180"></a>

## base::sequence_manager::SequenceManagerForTest::Create

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 38 · prototype

```
std::unique_ptr<SequenceManagerForTest> base::sequence_manager::SequenceManagerForTest::Create(std::unique_ptr<internal::ThreadController> thread_controller,SequenceManager::Settings settings=SequenceManager::Settings::Builder ().SetRandomisedSamplingEnabled (true).Build ())
```

Комментарий исходника

```
Creates SequenceManagerForTest using the provided ThreadController.
```

<a id="sym-1996181"></a>

## base::sequence_manager::SequenceManagerForTest::CreateOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 45 · prototype

```
std::unique_ptr<SequenceManagerForTest> base::sequence_manager::SequenceManagerForTest::CreateOnCurrentThread(SequenceManager::Settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996182"></a>

## base::sequence_manager::SequenceManagerForTest::ActiveQueuesCount

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 48 · prototype

```
size_t base::sequence_manager::SequenceManagerForTest::ActiveQueuesCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996183"></a>

## base::sequence_manager::SequenceManagerForTest::HasImmediateWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 49 · prototype

```
bool base::sequence_manager::SequenceManagerForTest::HasImmediateWork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996184"></a>

## base::sequence_manager::SequenceManagerForTest::PendingTasksCount

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 50 · prototype

```
size_t base::sequence_manager::SequenceManagerForTest::PendingTasksCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996185"></a>

## base::sequence_manager::SequenceManagerForTest::QueuesToDeleteCount

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 51 · prototype

```
size_t base::sequence_manager::SequenceManagerForTest::QueuesToDeleteCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996186"></a>

## base::sequence_manager::SequenceManagerForTest::QueuesToShutdownCount

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 52 · prototype

```
size_t base::sequence_manager::SequenceManagerForTest::QueuesToShutdownCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996187"></a>

## base::sequence_manager::SequenceManagerForTest::SequenceManagerForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/sequence_manager_for_test.h, строка 61 · prototype

```
base::sequence_manager::SequenceManagerForTest::SequenceManagerForTest(std::unique_ptr<internal::ThreadController> thread_controller,SequenceManager::Settings settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996188"></a>

## base::sequence_manager::TestTaskQueue::TestTaskQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/test_task_queue.h, строка 16 · prototype

```
base::sequence_manager::TestTaskQueue::TestTaskQueue(std::unique_ptr<internal::TaskQueueImpl> impl,const TaskQueue::Spec & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996189"></a>

## base::sequence_manager::TestTaskQueue::GetWeakPtr

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/test_task_queue.h, строка 21 · prototype

```
WeakPtr<TestTaskQueue> base::sequence_manager::TestTaskQueue::GetWeakPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996190"></a>

## base::sequence_manager::TestTaskTimeObserver::WillProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/test_task_time_observer.h, строка 16 · function

```
void base::sequence_manager::TestTaskTimeObserver::WillProcessTask(TimeTicks start_time)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1996191"></a>

## base::sequence_manager::TestTaskTimeObserver::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/test/test_task_time_observer.h, строка 17 · function

```
void base::sequence_manager::TestTaskTimeObserver::DidProcessTask(TimeTicks start_time,TimeTicks end_time)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1996192"></a>

## base::sequence_manager::internal::ThreadController::ThreadController

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 74 · prototype

```
base::sequence_manager::internal::ThreadController::ThreadController(const TickClock * time_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996193"></a>

## base::sequence_manager::internal::ThreadController::~ThreadController

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 75 · prototype

```
base::sequence_manager::internal::ThreadController::~ThreadController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996194"></a>

## base::sequence_manager::internal::ThreadController::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 80 · prototype

```
void base::sequence_manager::internal::ThreadController::SetWorkBatchSize(int work_batch_size=1)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996195"></a>

## base::sequence_manager::internal::ThreadController::WillQueueTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 85 · prototype

```
void base::sequence_manager::internal::ThreadController::WillQueueTask(PendingTask * pending_task)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996196"></a>

## base::sequence_manager::internal::ThreadController::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 96 · prototype

```
void base::sequence_manager::internal::ThreadController::ScheduleWork()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996197"></a>

## base::sequence_manager::internal::ThreadController::SetNextDelayedDoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 104 · prototype

```
void base::sequence_manager::internal::ThreadController::SetNextDelayedDoWork(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996198"></a>

## base::sequence_manager::internal::ThreadController::SetSequencedTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 110 · prototype

```
void base::sequence_manager::internal::ThreadController::SetSequencedTaskSource(SequencedTaskSource *)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996199"></a>

## base::sequence_manager::internal::ThreadController::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 114 · prototype

```
void base::sequence_manager::internal::ThreadController::SetTimerSlack(TimerSlack timer_slack)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996200"></a>

## base::sequence_manager::internal::ThreadController::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 119 · prototype

```
void base::sequence_manager::internal::ThreadController::BindToCurrentThread(std::unique_ptr<MessagePump> message_pump)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996201"></a>

## base::sequence_manager::internal::ThreadController::SetTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 124 · prototype

```
void base::sequence_manager::internal::ThreadController::SetTaskExecutionAllowed(bool allowed)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996202"></a>

## base::sequence_manager::internal::ThreadController::IsTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 127 · prototype

```
bool base::sequence_manager::internal::ThreadController::IsTaskExecutionAllowed() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996203"></a>

## base::sequence_manager::internal::ThreadController::GetBoundMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 130 · prototype

```
MessagePump * base::sequence_manager::internal::ThreadController::GetBoundMessagePump() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996204"></a>

## base::sequence_manager::internal::ThreadController::ShouldQuitRunLoopWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 133 · prototype

```
bool base::sequence_manager::internal::ThreadController::ShouldQuitRunLoopWhenIdle()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996205"></a>

## base::sequence_manager::internal::ThreadController::AttachToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 139 · prototype

```
void base::sequence_manager::internal::ThreadController::AttachToMessagePump()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996206"></a>

## base::sequence_manager::internal::ThreadController::DetachFromMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 145 · prototype

```
void base::sequence_manager::internal::ThreadController::DetachFromMessagePump()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996207"></a>

## base::sequence_manager::internal::ThreadController::EnableMessagePumpTimeKeeperMetrics

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 149 · prototype

```
void base::sequence_manager::internal::ThreadController::EnableMessagePumpTimeKeeperMetrics(const char * thread_name)
```

Комментарий исходника

```
Enables TimeKeeper metrics. `thread_name` will be used as a suffix.
```

<a id="sym-1996208"></a>

## base::sequence_manager::internal::ThreadController::PrioritizeYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 157 · prototype

```
void base::sequence_manager::internal::ThreadController::PrioritizeYieldingToNative(base::TimeTicks prioritize_until)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996209"></a>

## base::sequence_manager::internal::ThreadController::EnablePeriodicYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 164 · prototype

```
void base::sequence_manager::internal::ThreadController::EnablePeriodicYieldingToNative(base::TimeDelta delta)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996210"></a>

## base::sequence_manager::internal::ThreadController::SetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 169 · prototype

```
void base::sequence_manager::internal::ThreadController::SetDefaultTaskRunner(scoped_refptr<SingleThreadTaskRunner>)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996211"></a>

## base::sequence_manager::internal::ThreadController::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 175 · prototype

```
bool base::sequence_manager::internal::ThreadController::RunsTasksInCurrentSequence()
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996212"></a>

## base::sequence_manager::internal::ThreadController::SetTickClock

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 176 · prototype

```
void base::sequence_manager::internal::ThreadController::SetTickClock(const TickClock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996213"></a>

## base::sequence_manager::internal::ThreadController::GetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 177 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::internal::ThreadController::GetDefaultTaskRunner()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996214"></a>

## base::sequence_manager::internal::ThreadController::RestoreDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 178 · prototype

```
void base::sequence_manager::internal::ThreadController::RestoreDefaultTaskRunner()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996215"></a>

## base::sequence_manager::internal::ThreadController::AddNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 179 · prototype

```
void base::sequence_manager::internal::ThreadController::AddNestingObserver(RunLoop::NestingObserver * observer)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996216"></a>

## base::sequence_manager::internal::ThreadController::RemoveNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 180 · prototype

```
void base::sequence_manager::internal::ThreadController::RemoveNestingObserver(RunLoop::NestingObserver * observer)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996217"></a>

## base::sequence_manager::internal::ThreadController::GetAssociatedThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 182 · function

```
const scoped_refptr<AssociatedThreadId> & base::sequence_manager::internal::ThreadController::GetAssociatedThread() const
```

Границы Ctags · строки 182–184

```
183 Возвращает associated_thread_
```

<a id="sym-1996218"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevelTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 260 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevelTracker(const ThreadController & outer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996219"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::~RunLevelTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 261 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::~RunLevelTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996220"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnRunLoopStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 263 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnRunLoopStarted(State initial_state,LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996221"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnRunLoopEnded

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 264 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnRunLoopEnded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996222"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnWorkStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 265 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnWorkStarted(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996223"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnApplicationTaskSelected

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 266 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnApplicationTaskSelected(TimeTicks queue_time,LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996224"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnWorkEnded

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 267 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnWorkEnded(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996225"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::OnIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 268 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::OnIdle(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996226"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::num_run_levels

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 270 · function

```
size_t base::sequence_manager::internal::ThreadController::RunLevelTracker::num_run_levels() const
```

AST · строки 270–273

```
271 Вызывает DCHECK_CALLED_ON_VALID_THREAD(outer_.associated_thread_->thread_checker)
272 Возвращает run_levels_.size()
```

<a id="sym-1996227"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::EnableTimeKeeperMetrics

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 275 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::EnableTimeKeeperMetrics(const char * thread_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996228"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::~TraceObserverForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 280 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::~TraceObserverForTesting()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996229"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnThreadControllerActiveBegin

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 282 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnThreadControllerActiveBegin()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996230"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnThreadControllerActiveEnd

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 283 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnThreadControllerActiveEnd()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996231"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnPhaseRecorded

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 284 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TraceObserverForTesting::OnPhaseRecorded(Phase phase)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996232"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::SetTraceObserverForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 287 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::SetTraceObserverForTesting(TraceObserverForTesting * trace_observer_for_testing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996233"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::TimeKeeper

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 299 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::TimeKeeper(const RunLevelTracker & outer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996234"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::EnableRecording

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 301 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::EnableRecording(const char * thread_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996235"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 306 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordWakeUp(LazyNow & lazy_now)
```

Комментарий исходника

```
Records the start time of the first phase out-of-idle. The kScheduled
phase will be attributed the time before this point once its
`queue_time` is known.
```

<a id="sym-1996236"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::OnApplicationTaskSelected

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 314 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::OnApplicationTaskSelected(TimeTicks queue_time,LazyNow & lazy_now)
```

Комментарий исходника

```
Accounts the time since OnWorkStarted() towards
kSelectingApplicationTask. Accounts `queue_time - last_wakeup_` towards
kScheduled (iff `queue_time` is not null nor later than
`last_wakeup_`). And flags the current kWorkItem as a kApplicationTask,
to be accounted from OnWorkEnded(). Emits a trace event for the
kScheduled phase if applicable.
```

<a id="sym-1996237"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordEndOfPhase

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 319 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordEndOfPhase(Phase phase,LazyNow & lazy_now)
```

Комментарий исходника

```
If recording is enabled: Records the end of a phase, attributing it the
delta between `lazy_now` and `last_phase_end` and emit a trace event
for it.
```

<a id="sym-1996238"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::ShouldRecordNow

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 333 · prototype

```
bool base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::ShouldRecordNow(ShouldRecordReqs reqs=ShouldRecordReqs::kRegular)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996239"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordTimeInPhase

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 337 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::RecordTimeInPhase(Phase phase,TimeTicks phase_begin,TimeTicks phase_end)
```

Комментарий исходника

```
Common helper to actually record time in a phase and emitt histograms
as needed.
```

<a id="sym-1996240"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::PhaseToEventName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 341 · prototype

```
const char * base::sequence_manager::internal::ThreadController::RunLevelTracker::TimeKeeper::PhaseToEventName(Phase phase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996241"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::RunLevel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 372 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::RunLevel(State initial_state,bool is_nested,TimeKeeper & time_keeper,LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996242"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::~RunLevel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 376 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::~RunLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996243"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::RunLevel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 381 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::RunLevel(RunLevel && other)
```

Комментарий исходника

```
Move-constructible for STL compat. Flags `other.was_moved_` so it noops
on destruction after handing off its responsibility. Move-assignment
is not necessary nor possible as not all members are assignable.
```

<a id="sym-1996244"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 382 · prototype

```
RunLevel & base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::operator =(RunLevel &&)
```

Явное объявление · строки 382–382

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996245"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::UpdateState

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 384 · prototype

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::UpdateState(State new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996246"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::state

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 386 · function

```
State base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::state() const
```

AST · строки 386–386

```
386 Возвращает state_
```

<a id="sym-1996247"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::set_exit_lazy_now

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 388 · function

```
void base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::set_exit_lazy_now(LazyNow * exit_lazy_now)
```

AST · строки 388–392

```
389 Вызывает DCHECK(exit_lazy_now)
390 Вызывает DCHECK(!exit_lazy_now_)
391 Записывает в exit_lazy_now_ значение exit_lazy_now
```

<a id="sym-1996248"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::TruePostMove

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 409 · prototype

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::TruePostMove()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996249"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::TruePostMove

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 410 · function

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::TruePostMove(TruePostMove && other)
```

Выполняет присваивание other.was_moved_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–410

```
410 Записывает в other.was_moved_ значение true
```

<a id="sym-1996250"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 412 · prototype

```
TruePostMove & base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::operator =(TruePostMove &&)
```

Явное объявление · строки 412–412

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996251"></a>

## base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller.h, строка 414 · function

```
base::sequence_manager::internal::ThreadController::RunLevelTracker::RunLevel::TruePostMove::operator bool()
```

Границы Ctags · строки 414–414

```
414 Возвращает was_moved_
```

<a id="sym-1996252"></a>

## base::sequence_manager::internal::ThreadControllerImpl::ThreadControllerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 36 · prototype

```
base::sequence_manager::internal::ThreadControllerImpl::ThreadControllerImpl(const ThreadControllerImpl &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996253"></a>

## base::sequence_manager::internal::ThreadControllerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 37 · prototype

```
ThreadControllerImpl & base::sequence_manager::internal::ThreadControllerImpl::operator =(const ThreadControllerImpl &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996254"></a>

## base::sequence_manager::internal::ThreadControllerImpl::Create

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 42 · prototype

```
std::unique_ptr<ThreadControllerImpl> base::sequence_manager::internal::ThreadControllerImpl::Create(SequenceManagerImpl * funneled_sequence_manager,const TickClock * time_source)
```

Комментарий исходника

```
TODO(https://crbug.com/948051): replace |funneled_sequence_manager| with
|funneled_task_runner| when we sort out the workers
```

<a id="sym-1996255"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 47 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetWorkBatchSize(int work_batch_size)
```

Комментарий исходника

```
ThreadController:
```

<a id="sym-1996256"></a>

## base::sequence_manager::internal::ThreadControllerImpl::WillQueueTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 48 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::WillQueueTask(PendingTask * pending_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996257"></a>

## base::sequence_manager::internal::ThreadControllerImpl::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 49 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996258"></a>

## base::sequence_manager::internal::ThreadControllerImpl::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 50 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::BindToCurrentThread(std::unique_ptr<MessagePump> message_pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996259"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetNextDelayedDoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 51 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetNextDelayedDoWork(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996260"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetSequencedTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 53 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetSequencedTaskSource(SequencedTaskSource * sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996261"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 54 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetTimerSlack(TimerSlack timer_slack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996262"></a>

## base::sequence_manager::internal::ThreadControllerImpl::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 55 · prototype

```
bool base::sequence_manager::internal::ThreadControllerImpl::RunsTasksInCurrentSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996263"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 56 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetDefaultTaskRunner(scoped_refptr<SingleThreadTaskRunner>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996264"></a>

## base::sequence_manager::internal::ThreadControllerImpl::GetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 57 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::internal::ThreadControllerImpl::GetDefaultTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996265"></a>

## base::sequence_manager::internal::ThreadControllerImpl::RestoreDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 58 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::RestoreDefaultTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996266"></a>

## base::sequence_manager::internal::ThreadControllerImpl::AddNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 59 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::AddNestingObserver(RunLoop::NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996267"></a>

## base::sequence_manager::internal::ThreadControllerImpl::RemoveNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 60 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::RemoveNestingObserver(RunLoop::NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996268"></a>

## base::sequence_manager::internal::ThreadControllerImpl::SetTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 61 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::SetTaskExecutionAllowed(bool allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996269"></a>

## base::sequence_manager::internal::ThreadControllerImpl::IsTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 62 · prototype

```
bool base::sequence_manager::internal::ThreadControllerImpl::IsTaskExecutionAllowed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996270"></a>

## base::sequence_manager::internal::ThreadControllerImpl::GetBoundMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 63 · prototype

```
MessagePump * base::sequence_manager::internal::ThreadControllerImpl::GetBoundMessagePump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996271"></a>

## base::sequence_manager::internal::ThreadControllerImpl::AttachToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 65 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::AttachToMessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996272"></a>

## base::sequence_manager::internal::ThreadControllerImpl::DetachFromMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 68 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::DetachFromMessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996273"></a>

## base::sequence_manager::internal::ThreadControllerImpl::PrioritizeYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 70 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::PrioritizeYieldingToNative(base::TimeTicks prioritize_until)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996274"></a>

## base::sequence_manager::internal::ThreadControllerImpl::EnablePeriodicYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 71 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::EnablePeriodicYieldingToNative(base::TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996275"></a>

## base::sequence_manager::internal::ThreadControllerImpl::ShouldQuitRunLoopWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 72 · prototype

```
bool base::sequence_manager::internal::ThreadControllerImpl::ShouldQuitRunLoopWhenIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996276"></a>

## base::sequence_manager::internal::ThreadControllerImpl::OnBeginNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 75 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::OnBeginNestedRunLoop()
```

Комментарий исходника

```
RunLoop::NestingObserver:
```

<a id="sym-1996277"></a>

## base::sequence_manager::internal::ThreadControllerImpl::OnExitNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 76 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::OnExitNestedRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996278"></a>

## base::sequence_manager::internal::ThreadControllerImpl::ThreadControllerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 79 · prototype

```
base::sequence_manager::internal::ThreadControllerImpl::ThreadControllerImpl(SequenceManagerImpl * sequence_manager,scoped_refptr<SingleThreadTaskRunner> task_runner,const TickClock * time_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996279"></a>

## base::sequence_manager::internal::ThreadControllerImpl::DoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 93 · prototype

```
void base::sequence_manager::internal::ThreadControllerImpl::DoWork(WorkType work_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996280"></a>

## base::sequence_manager::internal::ThreadControllerImpl::MainSequenceOnly::MainSequenceOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 98 · prototype

```
base::sequence_manager::internal::ThreadControllerImpl::MainSequenceOnly::MainSequenceOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996281"></a>

## base::sequence_manager::internal::ThreadControllerImpl::MainSequenceOnly::~MainSequenceOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 99 · prototype

```
base::sequence_manager::internal::ThreadControllerImpl::MainSequenceOnly::~MainSequenceOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996282"></a>

## base::sequence_manager::internal::ThreadControllerImpl::main_sequence_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 107 · function

```
MainSequenceOnly & base::sequence_manager::internal::ThreadControllerImpl::main_sequence_only()
```

Границы Ctags · строки 107–110

```
108 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(associated_thread_->sequence_checker)
109 Возвращает main_sequence_only_
```

<a id="sym-1996283"></a>

## base::sequence_manager::internal::ThreadControllerImpl::main_sequence_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_impl.h, строка 111 · function

```
const MainSequenceOnly & base::sequence_manager::internal::ThreadControllerImpl::main_sequence_only() const
```

Границы Ctags · строки 111–114

```
112 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(associated_thread_->sequence_checker)
113 Возвращает main_sequence_only_
```

<a id="sym-1996284"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::ThreadControllerPowerMonitor

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 20 · prototype

```
base::sequence_manager::internal::ThreadControllerPowerMonitor::ThreadControllerPowerMonitor()
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается ThreadControllerPowerMonitor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996285"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::ThreadControllerPowerMonitor

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 22 · prototype

```
base::sequence_manager::internal::ThreadControllerPowerMonitor::ThreadControllerPowerMonitor(const ThreadControllerPowerMonitor &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996286"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 23 · prototype

```
ThreadControllerPowerMonitor & base::sequence_manager::internal::ThreadControllerPowerMonitor::operator =(const ThreadControllerPowerMonitor &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996287"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 28 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::BindToCurrentThread()
```

Комментарий исходника

```
Register this class to the power monitor to receive notifications on this
thread. It is safe to call this before PowerMonitor is initialized.
```

<a id="sym-1996288"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::IsProcessInPowerSuspendState

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 32 · prototype

```
bool base::sequence_manager::internal::ThreadControllerPowerMonitor::IsProcessInPowerSuspendState()
```

Комментарий исходника

```
Returns whether the process is between power suspend and resume
notifications.
```

<a id="sym-1996289"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::InitializeOnMainThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 36 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::InitializeOnMainThread()
```

Комментарий исходника

```
Initialize the ThreadControllerPowerMonitor. Must be called once on the
main thread during startup while single-threaded.
```

<a id="sym-1996290"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::OverrideUsePowerMonitorForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 38 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::OverrideUsePowerMonitorForTesting(bool use_power_monitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996291"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::ResetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 39 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::ResetForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996292"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::OnSuspend

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 42 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::OnSuspend()
```

Комментарий исходника

```
base::PowerSuspendObserver:
```

<a id="sym-1996293"></a>

## base::sequence_manager::internal::ThreadControllerPowerMonitor::OnResume

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_power_monitor.h, строка 43 · prototype

```
void base::sequence_manager::internal::ThreadControllerPowerMonitor::OnResume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996294"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::InitializeFeatures

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 42 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::InitializeFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996295"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ResetFeatures

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 43 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ResetFeatures()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996296"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 45 · prototype

```
base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl(std::unique_ptr<MessagePump> message_pump,const SequenceManager::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996297"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 48 · prototype

```
base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl(const ThreadControllerWithMessagePumpImpl &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996298"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 50 · prototype

```
ThreadControllerWithMessagePumpImpl & base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::operator =(const ThreadControllerWithMessagePumpImpl &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996299"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::CreateUnbound

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 56 · prototype

```
std::unique_ptr<ThreadControllerWithMessagePumpImpl> base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::CreateUnbound(const SequenceManager::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996300"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetSequencedTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 60 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetSequencedTaskSource(SequencedTaskSource * task_source)
```

Комментарий исходника

```
ThreadController implementation:
```

<a id="sym-1996301"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 61 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::BindToCurrentThread(std::unique_ptr<MessagePump> message_pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996302"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 62 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetWorkBatchSize(int work_batch_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996303"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::WillQueueTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 63 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::WillQueueTask(PendingTask * pending_task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996304"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ScheduleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 64 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ScheduleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996305"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetNextDelayedDoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 65 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetNextDelayedDoWork(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996306"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetTimerSlack

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 67 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetTimerSlack(TimerSlack timer_slack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996307"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 68 · prototype

```
bool base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RunsTasksInCurrentSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996308"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 69 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetDefaultTaskRunner(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996309"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 71 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetDefaultTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996310"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RestoreDefaultTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 72 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RestoreDefaultTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996311"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::AddNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 73 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::AddNestingObserver(RunLoop::NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996312"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RemoveNestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 74 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::RemoveNestingObserver(RunLoop::NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996313"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 75 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::SetTaskExecutionAllowed(bool allowed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996314"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::IsTaskExecutionAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 76 · prototype

```
bool base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::IsTaskExecutionAllowed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996315"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetBoundMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 77 · prototype

```
MessagePump * base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetBoundMessagePump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996316"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::PrioritizeYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 78 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::PrioritizeYieldingToNative(base::TimeTicks prioritize_until)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996317"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::EnablePeriodicYieldingToNative

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 79 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::EnablePeriodicYieldingToNative(base::TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996318"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::AttachToMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 81 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::AttachToMessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996319"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DetachFromMessagePump

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 84 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DetachFromMessagePump()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996320"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ShouldQuitRunLoopWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 86 · prototype

```
bool base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ShouldQuitRunLoopWhenIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996321"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 89 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginNestedRunLoop()
```

Комментарий исходника

```
RunLoop::NestingObserver:
```

<a id="sym-1996322"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnExitNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 90 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnExitNestedRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996323"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 93 · prototype

```
base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerWithMessagePumpImpl(const SequenceManager::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996324"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 97 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginWorkItem()
```

Комментарий исходника

```
MessagePump::Delegate implementation.
```

<a id="sym-1996325"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnEndWorkItem

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 98 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnEndWorkItem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996326"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::BeforeWait

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 99 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::BeforeWait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996327"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 100 · prototype

```
MessagePump::Delegate::NextWorkInfo base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996328"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoIdleWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 101 · prototype

```
bool base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoIdleWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996329"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginWorkItemImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 103 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnBeginWorkItemImpl(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996330"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnEndWorkItemImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 104 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::OnEndWorkItemImpl(LazyNow & lazy_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996331"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::Run

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 107 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::Run(bool application_tasks_allowed,TimeDelta timeout)
```

Комментарий исходника

```
RunLoop::Delegate implementation.
```

<a id="sym-1996332"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::Quit

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 108 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::Quit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996333"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::EnsureWorkScheduled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 109 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::EnsureWorkScheduled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996334"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnly::MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 112 · prototype

```
base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnly::MainThreadOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996335"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnly::~MainThreadOnly

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 113 · prototype

```
base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnly::~MainThreadOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996336"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnlyForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 142 · function

```
const MainThreadOnly & base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::MainThreadOnlyForTesting() const
```

Границы Ctags · строки 142–144

```
143 Возвращает main_thread_only_
```

<a id="sym-1996337"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerPowerMonitorForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 146 · function

```
ThreadControllerPowerMonitor * base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::ThreadControllerPowerMonitorForTesting()
```

Применяет унарный оператор & к power_monitor_ и возвращает результат.

AST · строки 146–148

```
147 Возвращает &power_monitor_
```

<a id="sym-1996338"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoWorkImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 158 · prototype

```
WorkDetails base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::DoWorkImpl(LazyNow * continuation_lazy_now)
```

Комментарий исходника

```
Returns a WorkDetails which has WakeUp for the next pending task,
is_immediate() if the next task can run immediately, or nullopt if there
are no more immediate tasks or delayed, also has |work_interval| which
represents the time it took to execute the current batch in the looper.
```

<a id="sym-1996339"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::InitializeThreadTaskRunnerHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 160 · prototype

```
void base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::InitializeThreadTaskRunnerHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996340"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetAlternationInterval

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 165 · prototype

```
base::TimeDelta base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GetAlternationInterval()
```

Комментарий исходника

```
Returns the rate at which the thread controller should alternate between
work batches and yielding to the MessagePump.
```

<a id="sym-1996341"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 167 · function

```
MainThreadOnly & base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::main_thread_only()
```

Границы Ctags · строки 167–170

```
168 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
169 Возвращает main_thread_only_
```

<a id="sym-1996342"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::main_thread_only

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 172 · function

```
const MainThreadOnly & base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::main_thread_only() const
```

Границы Ctags · строки 172–175

```
173 Вызывает DCHECK_CALLED_ON_VALID_THREAD(associated_thread_->thread_checker)
174 Возвращает main_thread_only_
```

<a id="sym-1996343"></a>

## base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/thread_controller_with_message_pump_impl.h, строка 181 · prototype

```
scoped_refptr<SingleThreadTaskRunner> task_runner_ base::sequence_manager::internal::ThreadControllerWithMessagePumpImpl::GUARDED_BY(task_runner_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996344"></a>

## base::sequence_manager::TimeDomain::TimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 29 · prototype

```
base::sequence_manager::TimeDomain::TimeDomain(const TimeDomain &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996345"></a>

## base::sequence_manager::TimeDomain::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 30 · prototype

```
TimeDomain & base::sequence_manager::TimeDomain::operator =(const TimeDomain &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996346"></a>

## base::sequence_manager::TimeDomain::~TimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 31 · prototype

```
base::sequence_manager::TimeDomain::~TimeDomain()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996347"></a>

## base::sequence_manager::TimeDomain::MaybeFastForwardToWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 37 · prototype

```
bool base::sequence_manager::TimeDomain::MaybeFastForwardToWakeUp(absl::optional<WakeUp> next_wake_up,bool quit_when_idle_requested)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996348"></a>

## base::sequence_manager::TimeDomain::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 41 · prototype

```
Value::Dict base::sequence_manager::TimeDomain::AsValue() const
```

Комментарий исходника

```
Debug info.
```

<a id="sym-1996349"></a>

## base::sequence_manager::TimeDomain::TimeDomain

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 44 · prototype

```
base::sequence_manager::TimeDomain::TimeDomain()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996350"></a>

## base::sequence_manager::TimeDomain::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 46 · prototype

```
const char * base::sequence_manager::TimeDomain::GetName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996351"></a>

## base::sequence_manager::TimeDomain::NotifyPolicyChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 50 · prototype

```
void base::sequence_manager::TimeDomain::NotifyPolicyChanged()
```

Комментарий исходника

```
Tells SequenceManager that internal policy might have changed to
re-evaluate MaybeFastForwardToWakeUp().
```

<a id="sym-1996352"></a>

## base::sequence_manager::TimeDomain::OnAssignedToSequenceManager

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/time_domain.h, строка 55 · prototype

```
void base::sequence_manager::TimeDomain::OnAssignedToSequenceManager(internal::SequenceManagerImpl * sequence_manager)
```

Комментарий исходника

```
Called when the TimeDomain is assigned to a SequenceManagerImpl.
`sequence_manager` is expected to be valid for the duration of TimeDomain's
existence. TODO(scheduler-dev): Pass SequenceManager in the constructor.
```

<a id="sym-1996353"></a>

## base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 28 · prototype

```
base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996354"></a>

## base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 30 · prototype

```
base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle(const TimingWheelHandle & other)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996355"></a>

## base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 31 · prototype

```
base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle(TimingWheelHandle && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996356"></a>

## base::sequence_manager::internal::TimingWheelHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 33 · prototype

```
TimingWheelHandle & base::sequence_manager::internal::TimingWheelHandle::operator =(const TimingWheelHandle & other)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1996357"></a>

## base::sequence_manager::internal::TimingWheelHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 34 · prototype

```
TimingWheelHandle & base::sequence_manager::internal::TimingWheelHandle::operator =(TimingWheelHandle && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996358"></a>

## base::sequence_manager::internal::TimingWheelHandle::~TimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 36 · prototype

```
base::sequence_manager::internal::TimingWheelHandle::~TimingWheelHandle()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996359"></a>

## base::sequence_manager::internal::TimingWheelHandle::Invalid

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 39 · prototype

```
TimingWheelHandle base::sequence_manager::internal::TimingWheelHandle::Invalid()
```

Комментарий исходника

```
Returns an invalid TimingWheelHandle.
```

<a id="sym-1996360"></a>

## base::sequence_manager::internal::TimingWheelHandle::Reset

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 42 · prototype

```
void base::sequence_manager::internal::TimingWheelHandle::Reset()
```

Комментарий исходника

```
Resets this handle back to an invalid state.
```

<a id="sym-1996361"></a>

## base::sequence_manager::internal::TimingWheelHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 44 · prototype

```
bool base::sequence_manager::internal::TimingWheelHandle::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996362"></a>

## base::sequence_manager::internal::TimingWheelHandle::bucket_index

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 47 · prototype

```
size_t base::sequence_manager::internal::TimingWheelHandle::bucket_index() const
```

Комментарий исходника

```
Accessors.
```

<a id="sym-1996363"></a>

## base::sequence_manager::internal::TimingWheelHandle::element_index

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 48 · prototype

```
size_t base::sequence_manager::internal::TimingWheelHandle::element_index() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996364"></a>

## base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 58 · prototype

```
base::sequence_manager::internal::TimingWheelHandle::TimingWheelHandle(size_t bucket_index,size_t element_index)
```

Комментарий исходника

```
Only TimingWheels can create valid TimingWheelHandles.
```

<a id="sym-1996365"></a>

## base::sequence_manager::internal::TimingWheel::TimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 87 · function

```
base::sequence_manager::internal::TimingWheel::TimingWheel(TimeDelta time_delta_per_bucket,const GetDelayedRunTime & get_delayed_run_time=GetDelayedRunTime ())
```

AST · строки 87–93

```
90 Инициализирует — : time_delta_per_bucket_(time_delta_per_bucket), last_updated_bucket_index_(0), time_passed_(Microseconds(0)), get_delayed_run_time_(get_delayed_run_time)
93 Пустое тело функции.
```

<a id="sym-1996366"></a>

## base::sequence_manager::internal::TimingWheel::TimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 95 · prototype

```
base::sequence_manager::internal::TimingWheel::TimingWheel(TimingWheel &&)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996367"></a>

## base::sequence_manager::internal::TimingWheel::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 96 · prototype

```
TimingWheel & base::sequence_manager::internal::TimingWheel::operator =(TimingWheel &&)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996368"></a>

## base::sequence_manager::internal::TimingWheel::TimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 98 · prototype

```
base::sequence_manager::internal::TimingWheel::TimingWheel(const TimingWheel &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996369"></a>

## base::sequence_manager::internal::TimingWheel::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 99 · prototype

```
TimingWheel & base::sequence_manager::internal::TimingWheel::operator =(const TimingWheel &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996370"></a>

## base::sequence_manager::internal::TimingWheel::~TimingWheel

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 101 · prototype

```
base::sequence_manager::internal::TimingWheel::~TimingWheel()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996371"></a>

## base::sequence_manager::internal::TimingWheel::Insert

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 106 · function

```
std::vector<T>::const_iterator base::sequence_manager::internal::TimingWheel::Insert(T element,const TimeDelta delay)
```

AST · строки 106–123

```
108 Вызывает DCHECK_GE(delay, time_delta_per_bucket_)
109 Вызывает DCHECK_LT(delay, time_delta_per_bucket_ * WheelSize)
111 Объявляет — const size_t bucket_index = CalculateBucketIndex(delay);
112 Объявляет — auto& bucket = buckets_[bucket_index];
113 Вызывает bucket.push_back(std::move(element))
114 Объявляет — const size_t element_index = bucket.size() - 1;
117 Вызывает timing_wheel_handle_accessor.SetTimingWheelHandle( &buckets_[bucket_index][element_index], TimingWheelHandle(bucket_index, element_index))
121 Обновляет total_elements_ операцией += с 1
122 Возвращает bucket.cend() - 1
```

<a id="sym-1996372"></a>

## base::sequence_manager::internal::TimingWheel::Remove

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 126 · function

```
void base::sequence_manager::internal::TimingWheel::Remove(TimingWheelHandle handle)
```

AST · строки 126–149

```
127 Вызывает DCHECK(handle.IsValid())
129 Объявляет — const size_t bucket_index = handle.bucket_index();
130 Объявляет — const size_t element_index = handle.element_index();
131 Вызывает DCHECK(IsBounded(bucket_index, element_index))
133 Объявляет — auto& bucket = buckets_[bucket_index];
134 Объявляет — const size_t last_index_of_bucket = bucket.size() - 1;
138 Если (element_index != last_index_of_bucket)
139   Вызывает timing_wheel_handle_accessor.SetTimingWheelHandle( &bucket[last_index_of_bucket], TimingWheelHandle(bucket_index, element_index))
142   Вызывает std::swap(bucket[element_index], bucket[last_index_of_bucket])
147 Вызывает bucket.pop_back()
148 Обновляет total_elements_ операцией -= с 1
```

<a id="sym-1996373"></a>

## base::sequence_manager::internal::TimingWheel::AdvanceTimeAndRemoveExpiredElements

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 154 · function

```
void base::sequence_manager::internal::TimingWheel::AdvanceTimeAndRemoveExpiredElements(const TimeDelta time_delta,std::vector<T> & expired_elements)
```

AST · строки 154–174

```
156 Объявляет — const size_t nb_buckets_passed = (time_passed_ + time_delta) / time_delta_per_bucket_ + 1;
158 Объявляет — const size_t new_bucket_index = (last_updated_bucket_index_ + nb_buckets_passed) % WheelSize;
160 Объявляет — const TimeDelta new_time_passed = (time_passed_ + time_delta) % time_delta_per_bucket_;
165 Объявляет — const size_t nb_buckets_to_traverse = std::min(nb_buckets_passed, WheelSize);
167 Цикл — for (size_t i = 0; i < nb_buckets_to_traverse; i++)
168   Записывает в last_updated_bucket_index_ значение (last_updated_bucket_index_ + 1) % WheelSize
169   Вызывает ExtractElementsFromBucket(last_updated_bucket_index_, expired_elements)
172 Записывает в last_updated_bucket_index_ значение new_bucket_index
173 Записывает в time_passed_ значение new_time_passed
```

<a id="sym-1996374"></a>

## base::sequence_manager::internal::TimingWheel::Top

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 177 · function

```
std::vector<T>::const_reference base::sequence_manager::internal::TimingWheel::Top()
```

AST · строки 177–195

```
178 Вызывает DCHECK(total_elements_ != 0)
179 Цикл — for (size_t i = 0; i < WheelSize; i++)
180   Объявляет — const size_t bucket_index = (i + last_updated_bucket_index_) % WheelSize;
181   Объявляет — auto& bucket = buckets_[bucket_index];
182   Если (bucket.size() == 0)
183     Переходит к следующей итерации — continue;
186   Объявляет — auto it = std::min_element( bucket.begin(), bucket.end(), [this](const T& a, const T& b) { return get_delayed_run_time_(a) > get_delayed_run_time_(b); });
190   Возвращает *it
193 Вызывает NOTREACHED()
194 Возвращает buckets_[0].back()
```

<a id="sym-1996375"></a>

## base::sequence_manager::internal::TimingWheel::Top::__anon43428e450202

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 187 · function

```
base::sequence_manager::internal::TimingWheel::Top::__anon43428e450202(const T& a, const T& b)
```

Лямбда AST · строки 187–189

```
187 Захват лямбды — [this]
188 Возвращает get_delayed_run_time_(a) > get_delayed_run_time_(b)
```

<a id="sym-1996376"></a>

## base::sequence_manager::internal::TimingWheel::time_delta_per_bucket

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 197 · function

```
TimeDelta base::sequence_manager::internal::TimingWheel::time_delta_per_bucket()
```

AST · строки 197–197

```
197 Возвращает time_delta_per_bucket_
```

<a id="sym-1996377"></a>

## base::sequence_manager::internal::TimingWheel::total_elements

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 198 · function

```
size_t base::sequence_manager::internal::TimingWheel::total_elements()
```

AST · строки 198–198

```
198 Возвращает total_elements_
```

<a id="sym-1996378"></a>

## base::sequence_manager::internal::TimingWheel::IsBounded

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 202 · function

```
bool base::sequence_manager::internal::TimingWheel::IsBounded(const size_t bucket_index,const size_t element_index) const
```

AST · строки 202–205

```
203 Возвращает bucket_index < WheelSize && element_index < buckets_[bucket_index].size()
```

<a id="sym-1996379"></a>

## base::sequence_manager::internal::TimingWheel::CalculateBucketIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 208 · function

```
size_t base::sequence_manager::internal::TimingWheel::CalculateBucketIndex(const TimeDelta delay) const
```

AST · строки 208–215

```
209 Объявляет — const size_t nb_buckets_passed = (delay + time_passed_) / time_delta_per_bucket_;
211 Объявляет — const size_t bucket_index = last_updated_bucket_index_ + nb_buckets_passed;
214 Возвращает bucket_index % WheelSize
```

<a id="sym-1996380"></a>

## base::sequence_manager::internal::TimingWheel::ExtractElementsFromBucket

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/timing_wheel.h, строка 219 · function

```
void base::sequence_manager::internal::TimingWheel::ExtractElementsFromBucket(const size_t bucket_index,std::vector<T> & expired_elements)
```

AST · строки 219–231

```
221 Объявляет — std::vector<T>& bucket = buckets_[bucket_index];
222 Вызывает expired_elements.reserve(expired_elements.size() + bucket.size())
224 Перебор — for (auto& element : bucket)
225   Вызывает timing_wheel_handle_accessor.ClearTimingWheelHandle(&element)
226   Вызывает expired_elements.push_back(std::move(element))
229 Обновляет total_elements_ операцией -= с bucket.size()
230 Вызывает bucket.clear()
```

<a id="sym-1996381"></a>

## base::sequence_manager::internal::WakeUpQueue::WakeUpQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 34 · prototype

```
base::sequence_manager::internal::WakeUpQueue::WakeUpQueue(const WakeUpQueue &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996382"></a>

## base::sequence_manager::internal::WakeUpQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 35 · prototype

```
WakeUpQueue & base::sequence_manager::internal::WakeUpQueue::operator =(const WakeUpQueue &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996383"></a>

## base::sequence_manager::internal::WakeUpQueue::~WakeUpQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 36 · prototype

```
base::sequence_manager::internal::WakeUpQueue::~WakeUpQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996384"></a>

## base::sequence_manager::internal::WakeUpQueue::GetNextDelayedWakeUp

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 41 · prototype

```
absl::optional<WakeUp> base::sequence_manager::internal::WakeUpQueue::GetNextDelayedWakeUp() const
```

Комментарий исходника

```
Returns a wake-up for the next pending delayed task (pending delayed tasks
that are ripe may be ignored). If there are no such tasks (immediate tasks
don't count) or queues are disabled it returns nullopt.
```

<a id="sym-1996385"></a>

## base::sequence_manager::internal::WakeUpQueue::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 44 · prototype

```
Value::Dict base::sequence_manager::internal::WakeUpQueue::AsValue(TimeTicks now) const
```

Комментарий исходника

```
Debug info.
```

<a id="sym-1996386"></a>

## base::sequence_manager::internal::WakeUpQueue::has_pending_high_resolution_tasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 46 · function

```
bool base::sequence_manager::internal::WakeUpQueue::has_pending_high_resolution_tasks() const
```

AST · строки 46–48

```
47 Возвращает pending_high_res_wake_up_count_
```

<a id="sym-1996387"></a>

## base::sequence_manager::internal::WakeUpQueue::empty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 51 · function

```
bool base::sequence_manager::internal::WakeUpQueue::empty() const
```

Возвращает результат wake_up_queue_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает wake_up_queue_.empty()
```

<a id="sym-1996388"></a>

## base::sequence_manager::internal::WakeUpQueue::MoveReadyDelayedTasksToWorkQueues

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 55 · prototype

```
void base::sequence_manager::internal::WakeUpQueue::MoveReadyDelayedTasksToWorkQueues(LazyNow * lazy_now,EnqueueOrder enqueue_order)
```

Комментарий исходника

```
Moves ready delayed tasks in TaskQueues to delayed WorkQueues, consuming
expired wake-ups in the process.
```

<a id="sym-1996389"></a>

## base::sequence_manager::internal::WakeUpQueue::SetNextWakeUpForQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 61 · prototype

```
void base::sequence_manager::internal::WakeUpQueue::SetNextWakeUpForQueue(internal::TaskQueueImpl * queue,LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Комментарий исходника

```
Schedule `queue` to wake up at certain time. Repeating calls with the same
`queue` invalidate previous requests. Nullopt `wake_up` cancels a
previously set wake up for `queue`.
```

<a id="sym-1996390"></a>

## base::sequence_manager::internal::WakeUpQueue::UnregisterQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 66 · prototype

```
void base::sequence_manager::internal::WakeUpQueue::UnregisterQueue(internal::TaskQueueImpl * queue)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996391"></a>

## base::sequence_manager::internal::WakeUpQueue::RemoveAllCanceledDelayedTasksFromFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 71 · prototype

```
void base::sequence_manager::internal::WakeUpQueue::RemoveAllCanceledDelayedTasksFromFront(LazyNow * lazy_now)
```

Комментарий исходника

```
Removes all canceled delayed tasks from the front of the queue. After
calling this, GetNextDelayedWakeUp() is guaranteed to return a wake up time
for a non-canceled task.
```

<a id="sym-1996392"></a>

## base::sequence_manager::internal::WakeUpQueue::WakeUpQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 74 · prototype

```
base::sequence_manager::internal::WakeUpQueue::WakeUpQueue(scoped_refptr<const internal::AssociatedThreadId> associated_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996393"></a>

## base::sequence_manager::internal::WakeUpQueue::OnNextWakeUpChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 80 · prototype

```
void base::sequence_manager::internal::WakeUpQueue::OnNextWakeUpChanged(LazyNow * lazy_now,absl::optional<WakeUp> next_wake_up)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996394"></a>

## base::sequence_manager::internal::WakeUpQueue::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 83 · prototype

```
const char * base::sequence_manager::internal::WakeUpQueue::GetName() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996395"></a>

## base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::operator >

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 92 · function

```
bool base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::operator >(const ScheduledWakeUp & other) const
```

AST · строки 92–94

```
93 Возвращает wake_up.latest_time() > other.wake_up.latest_time()
```

<a id="sym-1996396"></a>

## base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 96 · function

```
void base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::SetHeapHandle(HeapHandle handle)
```

AST · строки 96–99

```
97 Вызывает DCHECK(handle.IsValid())
98 Вызывает queue->set_heap_handle(handle)
```

<a id="sym-1996397"></a>

## base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 101 · function

```
void base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::ClearHeapHandle()
```

AST · строки 101–104

```
102 Вызывает DCHECK(queue->heap_handle().IsValid())
103 Вызывает queue->set_heap_handle(HeapHandle())
```

<a id="sym-1996398"></a>

## base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 106 · function

```
HeapHandle base::sequence_manager::internal::WakeUpQueue::ScheduledWakeUp::GetHeapHandle() const
```

Возвращает результат queue->heap_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает queue->heap_handle()
```

<a id="sym-1996399"></a>

## base::sequence_manager::internal::DefaultWakeUpQueue::DefaultWakeUpQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 119 · prototype

```
base::sequence_manager::internal::DefaultWakeUpQueue::DefaultWakeUpQueue(scoped_refptr<internal::AssociatedThreadId> associated_thread,internal::SequenceManagerImpl * sequence_manager)
```

Вхождение вызова · строки 119–121

```
119 В теле другой функции вызывается DefaultWakeUpQueue( scoped_refptr<internal::AssociatedThreadId> associated_thread, internal::SequenceManagerImpl* sequence_manager). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996400"></a>

## base::sequence_manager::internal::DefaultWakeUpQueue::OnNextWakeUpChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 126 · prototype

```
void base::sequence_manager::internal::DefaultWakeUpQueue::OnNextWakeUpChanged(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Комментарий исходника

```
WakeUpQueue implementation:
```

<a id="sym-1996401"></a>

## base::sequence_manager::internal::DefaultWakeUpQueue::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 128 · prototype

```
const char * base::sequence_manager::internal::DefaultWakeUpQueue::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996402"></a>

## base::sequence_manager::internal::DefaultWakeUpQueue::UnregisterQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 129 · prototype

```
void base::sequence_manager::internal::DefaultWakeUpQueue::UnregisterQueue(internal::TaskQueueImpl * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996403"></a>

## base::sequence_manager::internal::NonWakingWakeUpQueue::NonWakingWakeUpQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 138 · prototype

```
base::sequence_manager::internal::NonWakingWakeUpQueue::NonWakingWakeUpQueue(scoped_refptr<internal::AssociatedThreadId> associated_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996404"></a>

## base::sequence_manager::internal::NonWakingWakeUpQueue::OnNextWakeUpChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 144 · prototype

```
void base::sequence_manager::internal::NonWakingWakeUpQueue::OnNextWakeUpChanged(LazyNow * lazy_now,absl::optional<WakeUp> wake_up)
```

Комментарий исходника

```
WakeUpQueue implementation:
```

<a id="sym-1996405"></a>

## base::sequence_manager::internal::NonWakingWakeUpQueue::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 146 · prototype

```
const char * base::sequence_manager::internal::NonWakingWakeUpQueue::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996406"></a>

## base::sequence_manager::internal::NonWakingWakeUpQueue::UnregisterQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/wake_up_queue.h, строка 147 · prototype

```
void base::sequence_manager::internal::NonWakingWakeUpQueue::UnregisterQueue(internal::TaskQueueImpl * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996407"></a>

## base::sequence_manager::internal::WorkDeduplicator::WorkDeduplicator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 37 · prototype

```
base::sequence_manager::internal::WorkDeduplicator::WorkDeduplicator(scoped_refptr<const AssociatedThreadId> associated_thread)
```

Комментарий исходника

```
Creates an unbound WorkDeduplicator. BindToCurrentThread must be called
before work can be scheduled.
```

<a id="sym-1996408"></a>

## base::sequence_manager::internal::WorkDeduplicator::~WorkDeduplicator

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 40 · prototype

```
base::sequence_manager::internal::WorkDeduplicator::~WorkDeduplicator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996409"></a>

## base::sequence_manager::internal::WorkDeduplicator::BindToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 49 · prototype

```
ShouldScheduleWork base::sequence_manager::internal::WorkDeduplicator::BindToCurrentThread()
```

Комментарий исходника

```
Returns ShouldScheduleWork::kSchedule if OnWorkRequested was called while
unbound. Must be called on the associated thread.
```

<a id="sym-1996410"></a>

## base::sequence_manager::internal::WorkDeduplicator::OnWorkRequested

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 81 · prototype

```
ShouldScheduleWork base::sequence_manager::internal::WorkDeduplicator::OnWorkRequested()
```

Комментарий исходника

```
Returns true if it's OK to schedule a DoWork without risk of task
duplication. Returns false if:
* We are unbound
* We are in a DoWork
* There is a pending DoWork

Otherwise sets the pending DoWork flag and returns true.
Can be called on any thread.

DoWork
---------------------------------------------------------------------
| <- OnWorkStarted                       |                          |
|                WillCheckForMoreWork -> |                          |
|                                        |   DidCheckForMoreWork -> |
---------------------------------------------------------------------
^                            ^                           ^               ^
|                            |                           |               |
A                            B                           C               D

Consider a DoWork and calls to OnWorkRequested at various times:
A: return ShouldScheduleWork::kNotNeeded because there's a pending DoWork.
B: return ShouldScheduleWork::kNotNeeded because we're in a DoWork.
C: return ShouldScheduleWork::kNotNeeded because we're in a DoWork, however
DidCheckForMoreWork should subsequently return
ShouldScheduleWork::kScheduleImmediate.
D: If DidCheckForMoreWork(NextTask::kIsImmediate) was called then it
should ShouldScheduleWork::kNotNeeded because there's a pending DoWork.
Otherwise it should return ShouldScheduleWork::kScheduleImmediate, but a
subsequent call to OnWorkRequested should return
ShouldScheduleWork::kNotNeeded because there's now a pending DoWork.
```

<a id="sym-1996411"></a>

## base::sequence_manager::internal::WorkDeduplicator::OnDelayedWorkRequested

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 95 · prototype

```
ShouldScheduleWork base::sequence_manager::internal::WorkDeduplicator::OnDelayedWorkRequested() const
```

Комментарий исходника

```
Returns ShouldScheduleWork::kScheduleImmediate if it's OK to schedule a
DoDelayedWork without risk of redundancy. Deduplication of delayed work is
assumed to have been done by the caller, the purpose of this method it to
check if there's a pending DoWork which would schedule a delayed
continuation as needed.

Returns ShouldScheduleWork::kNotNeeded if:
* We are unbound
* We are in a DoWork
* There is a pending DoWork

Must be called on the associated thread.
```

<a id="sym-1996412"></a>

## base::sequence_manager::internal::WorkDeduplicator::OnWorkStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 99 · prototype

```
void base::sequence_manager::internal::WorkDeduplicator::OnWorkStarted()
```

Комментарий исходника

```
Marks us as having entered a DoWork, clearing the pending DoWork flag.
Must be called on the associated thread.
```

<a id="sym-1996413"></a>

## base::sequence_manager::internal::WorkDeduplicator::WillCheckForMoreWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 108 · prototype

```
void base::sequence_manager::internal::WorkDeduplicator::WillCheckForMoreWork()
```

Комментарий исходника

```
Marks us as being about to check if we have more work. This notification
helps prevent DoWork duplication in two scenarios:
* A cross-thread immediate task is posted while we are running a task. If
the TaskQueue is disabled we can avoid a potentially spurious DoWork.
* A task is run which posts an immediate task but the ThreadControllerImpl
work batch size is 2, and there's no further work. The immediate task ran
in the work batch so we don't need another DoWork.
```

<a id="sym-1996414"></a>

## base::sequence_manager::internal::WorkDeduplicator::DidCheckForMoreWork

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_deduplicator.h, строка 120 · prototype

```
ShouldScheduleWork base::sequence_manager::internal::WorkDeduplicator::DidCheckForMoreWork(NextTask next_task)
```

Комментарий исходника

```
Marks us as exiting DoWork. Returns ShouldScheduleWork::kScheduleImmediate
if an immediate DoWork continuation should be posted. This method
atomically takes into account any OnWorkRequested's called between
gathering information about |next_task| and this call. Must be called on
the associated thread.
```

<a id="sym-1996415"></a>

## base::sequence_manager::internal::WorkQueue::WorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 39 · prototype

```
base::sequence_manager::internal::WorkQueue::WorkQueue(TaskQueueImpl * task_queue,const char * name,QueueType queue_type)
```

Комментарий исходника

```
Note |task_queue| can be null if queue_type is kNonNestable.
```

<a id="sym-1996416"></a>

## base::sequence_manager::internal::WorkQueue::WorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 40 · prototype

```
base::sequence_manager::internal::WorkQueue::WorkQueue(const WorkQueue &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996417"></a>

## base::sequence_manager::internal::WorkQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 41 · prototype

```
WorkQueue & base::sequence_manager::internal::WorkQueue::operator =(const WorkQueue &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996418"></a>

## base::sequence_manager::internal::WorkQueue::~WorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 42 · prototype

```
base::sequence_manager::internal::WorkQueue::~WorkQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996419"></a>

## base::sequence_manager::internal::WorkQueue::AssignToWorkQueueSets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 46 · prototype

```
void base::sequence_manager::internal::WorkQueue::AssignToWorkQueueSets(WorkQueueSets * work_queue_sets)
```

Комментарий исходника

```
Associates this work queue with the given work queue sets. This must be
called before any tasks can be inserted into this work queue.
```

<a id="sym-1996420"></a>

## base::sequence_manager::internal::WorkQueue::AssignSetIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 49 · prototype

```
void base::sequence_manager::internal::WorkQueue::AssignSetIndex(size_t work_queue_set_index)
```

Комментарий исходника

```
Assigns the current set index.
```

<a id="sym-1996421"></a>

## base::sequence_manager::internal::WorkQueue::AsValue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 51 · prototype

```
Value::List base::sequence_manager::internal::WorkQueue::AsValue(TimeTicks now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996422"></a>

## base::sequence_manager::internal::WorkQueue::Empty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 54 · function

```
bool base::sequence_manager::internal::WorkQueue::Empty() const
```

Возвращает результат tasks_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает tasks_.empty()
```

<a id="sym-1996423"></a>

## base::sequence_manager::internal::WorkQueue::GetFrontTaskOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 58 · prototype

```
absl::optional<TaskOrder> base::sequence_manager::internal::WorkQueue::GetFrontTaskOrder() const
```

Комментарий исходника

```
Returns the front task's TaskOrder if `tasks_` is non-empty and a fence
hasn't been reached, otherwise returns nullopt.
```

<a id="sym-1996424"></a>

## base::sequence_manager::internal::WorkQueue::GetFrontTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 62 · prototype

```
const Task * base::sequence_manager::internal::WorkQueue::GetFrontTask() const
```

Комментарий исходника

```
Returns the first task in this queue or null if the queue is empty. This
method ignores any fences.
```

<a id="sym-1996425"></a>

## base::sequence_manager::internal::WorkQueue::GetBackTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 66 · prototype

```
const Task * base::sequence_manager::internal::WorkQueue::GetBackTask() const
```

Комментарий исходника

```
Returns the last task in this queue or null if the queue is empty. This
method ignores any fences.
```

<a id="sym-1996426"></a>

## base::sequence_manager::internal::WorkQueue::Push

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 70 · prototype

```
void base::sequence_manager::internal::WorkQueue::Push(Task task)
```

Комментарий исходника

```
Pushes the task onto the |tasks_| and if a fence hasn't been reached
it informs the WorkQueueSets if the head changed.
```

<a id="sym-1996427"></a>

## base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 75 · prototype

```
base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher(const TaskPusher &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996428"></a>

## base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 76 · prototype

```
base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher(TaskPusher && other)
```

Вхождение вызова · строки 76–76

```
76 В теле другой функции вызывается TaskPusher(TaskPusher&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996429"></a>

## base::sequence_manager::internal::WorkQueue::TaskPusher::~TaskPusher

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 77 · prototype

```
base::sequence_manager::internal::WorkQueue::TaskPusher::~TaskPusher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996430"></a>

## base::sequence_manager::internal::WorkQueue::TaskPusher::Push

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 79 · prototype

```
void base::sequence_manager::internal::WorkQueue::TaskPusher::Push(Task task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996431"></a>

## base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 84 · prototype

```
base::sequence_manager::internal::WorkQueue::TaskPusher::TaskPusher(WorkQueue * work_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996432"></a>

## base::sequence_manager::internal::WorkQueue::CreateTaskPusher

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 94 · prototype

```
TaskPusher base::sequence_manager::internal::WorkQueue::CreateTaskPusher()
```

Комментарий исходника

```
Returns an RAII helper to efficiently push multiple tasks.
```

<a id="sym-1996433"></a>

## base::sequence_manager::internal::WorkQueue::PushNonNestableTaskToFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 99 · prototype

```
void base::sequence_manager::internal::WorkQueue::PushNonNestableTaskToFront(Task task)
```

Комментарий исходника

```
Pushes the task onto the front of the |tasks_| and if it's before any
fence it informs the WorkQueueSets the head changed. Use with caution this
API can easily lead to task starvation if misused.
```

<a id="sym-1996434"></a>

## base::sequence_manager::internal::WorkQueue::TakeImmediateIncomingQueueTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 104 · prototype

```
void base::sequence_manager::internal::WorkQueue::TakeImmediateIncomingQueueTasks()
```

Комментарий исходника

```
Reloads the empty |tasks_| with
|task_queue_->TakeImmediateIncomingQueue| and if a fence hasn't been
reached it informs the WorkQueueSets if the head changed.
```

<a id="sym-1996435"></a>

## base::sequence_manager::internal::WorkQueue::Size

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 106 · function

```
size_t base::sequence_manager::internal::WorkQueue::Size() const
```

Возвращает результат tasks_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает tasks_.size()
```

<a id="sym-1996436"></a>

## base::sequence_manager::internal::WorkQueue::Capacity

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 108 · function

```
size_t base::sequence_manager::internal::WorkQueue::Capacity() const
```

Возвращает результат tasks_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает tasks_.capacity()
```

<a id="sym-1996437"></a>

## base::sequence_manager::internal::WorkQueue::TakeTaskFromWorkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 113 · prototype

```
Task base::sequence_manager::internal::WorkQueue::TakeTaskFromWorkQueue()
```

Комментарий исходника

```
Pulls a task off the |tasks_| and informs the WorkQueueSets.  If the
task removed had an enqueue order >= the current fence then WorkQueue
pretends to be empty as far as the WorkQueueSets is concerned.
```

<a id="sym-1996438"></a>

## base::sequence_manager::internal::WorkQueue::RemoveAllCanceledTasksFromFront

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 117 · prototype

```
bool base::sequence_manager::internal::WorkQueue::RemoveAllCanceledTasksFromFront()
```

Комментарий исходника

```
Removes all canceled tasks from the head of the list. Returns true if any
tasks were removed.
```

<a id="sym-1996439"></a>

## base::sequence_manager::internal::WorkQueue::name

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 119 · function

```
const char * base::sequence_manager::internal::WorkQueue::name() const
```

AST · строки 119–119

```
119 Возвращает name_
```

<a id="sym-1996440"></a>

## base::sequence_manager::internal::WorkQueue::task_queue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 121 · function

```
TaskQueueImpl * base::sequence_manager::internal::WorkQueue::task_queue() const
```

AST · строки 121–121

```
121 Возвращает task_queue_
```

<a id="sym-1996441"></a>

## base::sequence_manager::internal::WorkQueue::work_queue_sets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 123 · function

```
WorkQueueSets * base::sequence_manager::internal::WorkQueue::work_queue_sets() const
```

AST · строки 123–123

```
123 Возвращает work_queue_sets_
```

<a id="sym-1996442"></a>

## base::sequence_manager::internal::WorkQueue::work_queue_set_index

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 125 · function

```
size_t base::sequence_manager::internal::WorkQueue::work_queue_set_index() const
```

AST · строки 125–125

```
125 Возвращает work_queue_set_index_
```

<a id="sym-1996443"></a>

## base::sequence_manager::internal::WorkQueue::heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 127 · function

```
HeapHandle base::sequence_manager::internal::WorkQueue::heap_handle() const
```

AST · строки 127–127

```
127 Возвращает heap_handle_
```

<a id="sym-1996444"></a>

## base::sequence_manager::internal::WorkQueue::set_heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 129 · function

```
void base::sequence_manager::internal::WorkQueue::set_heap_handle(HeapHandle handle)
```

Выполняет присваивание heap_handle_ из handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в heap_handle_ значение handle
```

<a id="sym-1996445"></a>

## base::sequence_manager::internal::WorkQueue::queue_type

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 131 · function

```
QueueType base::sequence_manager::internal::WorkQueue::queue_type() const
```

AST · строки 131–131

```
131 Возвращает queue_type_
```

<a id="sym-1996446"></a>

## base::sequence_manager::internal::WorkQueue::InsertFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 138 · prototype

```
bool base::sequence_manager::internal::WorkQueue::InsertFence(Fence fence)
```

Комментарий исходника

```
Submit a fence. When TakeTaskFromWorkQueue encounters a task whose
enqueue_order is >= |fence| then the WorkQueue will start pretending to be.
empty.
Inserting a fence may supersede a previous one and unblock some tasks.
Returns true if any tasks where unblocked, returns false otherwise.
```

<a id="sym-1996447"></a>

## base::sequence_manager::internal::WorkQueue::InsertFenceSilently

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 143 · prototype

```
void base::sequence_manager::internal::WorkQueue::InsertFenceSilently(Fence fence)
```

Комментарий исходника

```
Submit a fence without triggering a WorkQueueSets notification.
Caller must ensure that WorkQueueSets are properly updated.
This method should not be called when a fence is already present.
```

<a id="sym-1996448"></a>

## base::sequence_manager::internal::WorkQueue::RemoveFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 148 · prototype

```
bool base::sequence_manager::internal::WorkQueue::RemoveFence()
```

Комментарий исходника

```
Removes any fences that where added and if WorkQueue was pretending to be
empty, then the real value is reported to WorkQueueSets. Returns true if
any tasks where unblocked.
```

<a id="sym-1996449"></a>

## base::sequence_manager::internal::WorkQueue::BlockedByFence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 153 · prototype

```
bool base::sequence_manager::internal::WorkQueue::BlockedByFence() const
```

Комментарий исходника

```
Returns true if any tasks are blocked by the fence. Returns true if the
queue is empty and fence has been set (i.e. future tasks would be blocked).
Otherwise returns false.
```

<a id="sym-1996450"></a>

## base::sequence_manager::internal::WorkQueue::MaybeShrinkQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 156 · prototype

```
void base::sequence_manager::internal::WorkQueue::MaybeShrinkQueue()
```

Комментарий исходника

```
Shrinks |tasks_| if it's wasting memory.
```

<a id="sym-1996451"></a>

## base::sequence_manager::internal::WorkQueue::PopTaskForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 159 · prototype

```
void base::sequence_manager::internal::WorkQueue::PopTaskForTesting()
```

Комментарий исходника

```
Test support function. This should not be used in production code.
```

<a id="sym-1996452"></a>

## base::sequence_manager::internal::WorkQueue::CollectTasksOlderThan

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 163 · prototype

```
void base::sequence_manager::internal::WorkQueue::CollectTasksOlderThan(TaskOrder reference,std::vector<const Task * > * result) const
```

Комментарий исходника

```
Iterates through |tasks_| adding any that are older than |reference| to
|result|.
```

<a id="sym-1996453"></a>

## base::sequence_manager::internal::WorkQueue::ConfigureCapacityFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 173 · prototype

```
void base::sequence_manager::internal::WorkQueue::ConfigureCapacityFieldTrial()
```

Комментарий исходника

```
This is for an experiment where we try different WorkQueue capacities
when deleting tasks in RemoveAllCanceledTasksFromFront() (see
crbug.com/1347892). Tests spawn threads around the time FeatureList is
initialized, which creates race conditions as WorkQueue is trying to read
the Feature while threads spawn. To solve this, we store the value of the
Feature in a std::atomic<bool> and initialize it once in SetInstance(), and
read this atomic value instead of calling IsEnabled().
```

<a id="sym-1996454"></a>

## base::sequence_manager::internal::WorkQueue::IsDifferentWorkQueueCapacitiesEnabled

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 174 · prototype

```
bool base::sequence_manager::internal::WorkQueue::IsDifferentWorkQueueCapacitiesEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996455"></a>

## base::sequence_manager::internal::WorkQueue::GetStackCapacityChoice

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 184 · prototype

```
size_t base::sequence_manager::internal::WorkQueue::GetStackCapacityChoice()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996456"></a>

## base::sequence_manager::internal::WorkQueue::RemoveAllCancelledTasksFromFrontImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 187 · prototype

```
bool base::sequence_manager::internal::WorkQueue::RemoveAllCancelledTasksFromFrontImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996457"></a>

## base::sequence_manager::internal::WorkQueue::InsertFenceImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue.h, строка 189 · prototype

```
bool base::sequence_manager::internal::WorkQueue::InsertFenceImpl(Fence fence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996458"></a>

## base::sequence_manager::internal::WorkQueueAndTaskOrder::WorkQueueAndTaskOrder

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 27 · function

```
base::sequence_manager::internal::WorkQueueAndTaskOrder::WorkQueueAndTaskOrder(WorkQueue & work_queue,const TaskOrder & task_order)
```

AST · строки 27–28

```
28 Инициализирует — : queue(&work_queue), order(task_order)
28 Пустое тело функции.
```

<a id="sym-1996459"></a>

## base::sequence_manager::internal::WorkQueueSets::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 41 · function

```
base::sequence_manager::internal::WorkQueueSets::Observer::~Observer()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1996460"></a>

## base::sequence_manager::internal::WorkQueueSets::Observer::WorkQueueSetBecameEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 43 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::Observer::WorkQueueSetBecameEmpty(size_t set_index)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996461"></a>

## base::sequence_manager::internal::WorkQueueSets::Observer::WorkQueueSetBecameNonEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 45 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::Observer::WorkQueueSetBecameNonEmpty(size_t set_index)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996462"></a>

## base::sequence_manager::internal::WorkQueueSets::WorkQueueSets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 48 · prototype

```
base::sequence_manager::internal::WorkQueueSets::WorkQueueSets(const char * name,Observer * observer,const SequenceManager::Settings & settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996463"></a>

## base::sequence_manager::internal::WorkQueueSets::WorkQueueSets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 51 · prototype

```
base::sequence_manager::internal::WorkQueueSets::WorkQueueSets(const WorkQueueSets &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996464"></a>

## base::sequence_manager::internal::WorkQueueSets::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 52 · prototype

```
WorkQueueSets & base::sequence_manager::internal::WorkQueueSets::operator =(const WorkQueueSets &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996465"></a>

## base::sequence_manager::internal::WorkQueueSets::~WorkQueueSets

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 53 · prototype

```
base::sequence_manager::internal::WorkQueueSets::~WorkQueueSets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996466"></a>

## base::sequence_manager::internal::WorkQueueSets::AddQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 56 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::AddQueue(WorkQueue * queue,size_t set_index)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996467"></a>

## base::sequence_manager::internal::WorkQueueSets::RemoveQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 59 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::RemoveQueue(WorkQueue * work_queue)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996468"></a>

## base::sequence_manager::internal::WorkQueueSets::ChangeSetIndex

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 62 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::ChangeSetIndex(WorkQueue * queue,size_t set_index)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996469"></a>

## base::sequence_manager::internal::WorkQueueSets::OnQueuesFrontTaskChanged

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 65 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::OnQueuesFrontTaskChanged(WorkQueue * queue)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996470"></a>

## base::sequence_manager::internal::WorkQueueSets::OnTaskPushedToEmptyQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 68 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::OnTaskPushedToEmptyQueue(WorkQueue * work_queue)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996471"></a>

## base::sequence_manager::internal::WorkQueueSets::OnPopMinQueueInSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 73 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::OnPopMinQueueInSet(WorkQueue * work_queue)
```

Комментарий исходника

```
If empty it's O(1) amortized, otherwise it's O(log num queues). Slightly
faster on average than OnQueuesFrontTaskChanged.
Assumes |work_queue| contains the lowest enqueue order in the set.
```

<a id="sym-1996472"></a>

## base::sequence_manager::internal::WorkQueueSets::OnQueueBlocked

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 76 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::OnQueueBlocked(WorkQueue * work_queue)
```

Комментарий исходника

```
O(log num queues)
```

<a id="sym-1996473"></a>

## base::sequence_manager::internal::WorkQueueSets::GetOldestQueueAndTaskOrderInSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 79 · prototype

```
absl::optional<WorkQueueAndTaskOrder> base::sequence_manager::internal::WorkQueueSets::GetOldestQueueAndTaskOrderInSet(size_t set_index) const
```

Комментарий исходника

```
O(1)
```

<a id="sym-1996474"></a>

## base::sequence_manager::internal::WorkQueueSets::GetRandomQueueAndTaskOrderInSet

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 84 · prototype

```
absl::optional<WorkQueueAndTaskOrder> base::sequence_manager::internal::WorkQueueSets::GetRandomQueueAndTaskOrderInSet(size_t set_index) const
```

Комментарий исходника

```
O(1)
```

<a id="sym-1996475"></a>

## base::sequence_manager::internal::WorkQueueSets::IsSetEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 89 · prototype

```
bool base::sequence_manager::internal::WorkQueueSets::IsSetEmpty(size_t set_index) const
```

Комментарий исходника

```
O(1)
```

<a id="sym-1996476"></a>

## base::sequence_manager::internal::WorkQueueSets::ContainsWorkQueueForTest

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 94 · prototype

```
bool base::sequence_manager::internal::WorkQueueSets::ContainsWorkQueueForTest(const WorkQueue * queue) const
```

Комментарий исходника

```
Note this iterates over everything in |work_queue_heaps_|.
It's intended for use with DCHECKS and for testing
```

<a id="sym-1996477"></a>

## base::sequence_manager::internal::WorkQueueSets::GetName

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 97 · function

```
const char * base::sequence_manager::internal::WorkQueueSets::GetName() const
```

AST · строки 97–97

```
97 Возвращает name_
```

<a id="sym-1996478"></a>

## base::sequence_manager::internal::WorkQueueSets::CollectSkippedOverLowerPriorityTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 101 · prototype

```
void base::sequence_manager::internal::WorkQueueSets::CollectSkippedOverLowerPriorityTasks(const internal::WorkQueue * selected_work_queue,std::vector<const Task * > * result) const
```

Комментарий исходника

```
Collects ready tasks which where skipped over when |selected_work_queue|
was selected. Note this is somewhat expensive.
```

<a id="sym-1996479"></a>

## base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::operator >

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 111 · function

```
bool base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::operator >(const OldestTaskOrder & other) const
```

Результат определяет оператор > для левого операнда key и правого операнда other.key.

AST · строки 111–113

```
112 Возвращает key > other.key
```

<a id="sym-1996480"></a>

## base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 115 · function

```
void base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::SetHeapHandle(HeapHandle handle)
```

Передаёт управление value->set_heap_handle с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает value->set_heap_handle(handle)
```

<a id="sym-1996481"></a>

## base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 117 · function

```
void base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::ClearHeapHandle()
```

AST · строки 117–117

```
117 Вызывает value->set_heap_handle(HeapHandle())
```

<a id="sym-1996482"></a>

## base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 119 · function

```
HeapHandle base::sequence_manager::internal::WorkQueueSets::OldestTaskOrder::GetHeapHandle() const
```

Возвращает результат value->heap_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает value->heap_handle()
```

<a id="sym-1996483"></a>

## base::sequence_manager::internal::WorkQueueSets::MurmurHash3

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 131 · function

```
uint64_t base::sequence_manager::internal::WorkQueueSets::MurmurHash3(uint64_t value)
```

AST · строки 131–138

```
132 Обновляет value операцией ^= с value >> 33
133 Обновляет value операцией *= с uint64_t{0xFF51AFD7ED558CCD}
134 Обновляет value операцией ^= с value >> 33
135 Обновляет value операцией *= с uint64_t{0xC4CEB9FE1A85EC53}
136 Обновляет value операцией ^= с value >> 33
137 Возвращает value
```

<a id="sym-1996484"></a>

## base::sequence_manager::internal::WorkQueueSets::Random

Source/ThirdParty/WebRTC/5414/Include/base/task/sequence_manager/work_queue_sets.h, строка 143 · function

```
uint64_t base::sequence_manager::internal::WorkQueueSets::Random() const
```

AST · строки 143–146

```
144 Записывает в last_rand_ значение MurmurHash3(last_rand_)
145 Возвращает last_rand_
```

<a id="sym-1996485"></a>

## base::subtle::PostDelayedTaskPassKey::PostDelayedTaskPassKey

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 51 · function

```
base::subtle::PostDelayedTaskPassKey::PostDelayedTaskPassKey()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1996486"></a>

## base::SequencedTaskRunner::PostNonNestableTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 173 · prototype

```
bool base::SequencedTaskRunner::PostNonNestableTask(const Location & from_here,OnceClosure task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996487"></a>

## base::SequencedTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 175 · prototype

```
bool base::SequencedTaskRunner::PostNonNestableDelayedTask(const Location & from_here,OnceClosure task,base::TimeDelta delay)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996488"></a>

## base::SequencedTaskRunner::PostCancelableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 191 · prototype

```
DelayedTaskHandle base::SequencedTaskRunner::PostCancelableDelayedTask(subtle::PostDelayedTaskPassKey,const Location & from_here,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
Posts the given |task| to be run only after |delay| has passed. Returns a
handle that can be used to cancel the task. This should not be used
directly. Consider using higher level timer primitives in
base/timer/timer.h.

The handle is only valid while the task is pending execution. This means
that it will be invalid if the posting failed, and will be invalid while
the task is executing. Calling CancelTask() on an invalid handle is a
no-op.

This method and the handle it returns are not thread-safe and can only be
used from the sequence this task runner runs its tasks on.
```

<a id="sym-1996489"></a>

## base::SequencedTaskRunner::PostCancelableDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 201 · prototype

```
DelayedTaskHandle base::SequencedTaskRunner::PostCancelableDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & from_here,OnceClosure task,TimeTicks delayed_run_time,subtle::DelayPolicy delay_policy)
```

Комментарий исходника

```
Posts the given |task| to be run at |delayed_run_time| (or immediately if
in the past), following |delay_policy|. Returns a handle that can be used
to cancel the task. This should not be used directly. Consider using higher
level timer primitives in base/timer/timer.h.
```

<a id="sym-1996490"></a>

## base::SequencedTaskRunner::PostDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 215 · prototype

```
bool base::SequencedTaskRunner::PostDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & from_here,OnceClosure task,TimeTicks delayed_run_time,subtle::DelayPolicy delay_policy)
```

Комментарий исходника

```
Posts the given |task| to be run at |delayed_run_time| (or immediately if
in the past), following |delay_policy|. This is used by the default
implementation of PostCancelableDelayedTaskAt(). The default behavior
subtracts TimeTicks::Now() from |delayed_run_time| to get a delay. See
base::Timer to post precise/repeating timeouts.
TODO(1153139): Make pure virtual once all SequencedTaskRunners implement
this.
```

<a id="sym-1996491"></a>

## base::SequencedTaskRunner::DeleteSoon

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 225 · function

```
bool base::SequencedTaskRunner::DeleteSoon(const Location & from_here,const T * object)
```

Возвращает результат DeleteOrReleaseSoonInternal с аргументами from_here, &DeleteHelper<T>::DoDelete, object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
226 Возвращает DeleteOrReleaseSoonInternal(from_here, &DeleteHelper<T>::DoDelete, object)
```

<a id="sym-1996492"></a>

## base::SequencedTaskRunner::DeleteSoon

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 231 · function

```
bool base::SequencedTaskRunner::DeleteSoon(const Location & from_here,std::unique_ptr<T> object)
```

AST · строки 231–234

```
232 Возвращает DeleteOrReleaseSoonInternal( from_here, &DeleteUniquePtrHelper<T>::DoDelete, object.release())
```

<a id="sym-1996493"></a>

## base::SequencedTaskRunner::ReleaseSoon

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 249 · function

```
void base::SequencedTaskRunner::ReleaseSoon(const Location & from_here,scoped_refptr<T> && object)
```

AST · строки 249–255

```
250 Если (!object)
251   Завершает вызов без значения
253 Вызывает DeleteOrReleaseSoonInternal(from_here, &ReleaseHelper<T>::DoRelease, object.release())
```

<a id="sym-1996494"></a>

## base::SequencedTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 268 · prototype

```
bool base::SequencedTaskRunner::RunsTasksInCurrentSequence() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996495"></a>

## base::SequencedTaskRunner::GetCurrentDefault

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 283 · prototype

```
const scoped_refptr<SequencedTaskRunner> & base::SequencedTaskRunner::GetCurrentDefault()
```

Комментарий исходника

```
Returns the default SequencedThreadTaskRunner for the current task. It
should only be called if HasCurrentDefault() returns true (see the comment
there for the requirements).

It is "default" in the sense that if the current sequence multiplexes
multiple task queues (e.g. BrowserThread::UI), this will return the default
task queue. A caller that wants a specific task queue should obtain it
directly instead of going through this API.

See
https://chromium.googlesource.com/chromium/src/+/main/docs/threading_and_tasks.md#Posting-to-the-Current-Virtual_Thread
for details
```

<a id="sym-1996496"></a>

## base::SequencedTaskRunner::HasCurrentDefault

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 290 · prototype

```
bool base::SequencedTaskRunner::HasCurrentDefault()
```

Комментарий исходника

```
Returns true if one of the following conditions is fulfilled:
a) A SequencedTaskRunner has been assigned to the current thread by
instantiating a SequencedTaskRunner::CurrentDefaultHandle.
b) The current thread has a SingleThreadTaskRunner::CurrentDefaultHandle
(which includes any thread that runs a MessagePump).
```

<a id="sym-1996497"></a>

## base::SequencedTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 297 · prototype

```
base::SequencedTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle(scoped_refptr<SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Binds `task_runner` to the current thread so that it is returned by
GetCurrentDefault() in the scope of the constructed
`CurrentDefaultHandle`.
```

<a id="sym-1996498"></a>

## base::SequencedTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 300 · prototype

```
base::SequencedTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle(const CurrentDefaultHandle &)
```

Явное объявление · строки 300–300

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996499"></a>

## base::SequencedTaskRunner::CurrentDefaultHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 301 · prototype

```
CurrentDefaultHandle & base::SequencedTaskRunner::CurrentDefaultHandle::operator =(const CurrentDefaultHandle &)
```

Явное объявление · строки 301–301

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996500"></a>

## base::SequencedTaskRunner::CurrentDefaultHandle::~CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 303 · prototype

```
base::SequencedTaskRunner::CurrentDefaultHandle::~CurrentDefaultHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996501"></a>

## base::SequencedTaskRunner::~SequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 313 · prototype

```
base::SequencedTaskRunner::~SequencedTaskRunner()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996502"></a>

## base::SequencedTaskRunner::SetCurrentDefaultHandleTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 317 · function

```
void base::SequencedTaskRunner::SetCurrentDefaultHandleTaskRunner(CurrentDefaultHandle & current_default,scoped_refptr<SequencedTaskRunner> task_runner)
```

Выполняет присваивание current_default.task_runner_ из task_runner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–321

```
320 Записывает в current_default.task_runner_ значение task_runner
```

<a id="sym-1996503"></a>

## base::SequencedTaskRunner::DeleteOrReleaseSoonInternal

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 324 · prototype

```
bool base::SequencedTaskRunner::DeleteOrReleaseSoonInternal(const Location & from_here,void (* deleter)(const void *),const void * object)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 226](symbols-1997.md#sym-1996491) · [строка 232](symbols-1997.md#sym-1996492) · [строка 253](symbols-1997.md#sym-1996493)

<a id="sym-1996504"></a>

## base::OnTaskRunnerDeleter::OnTaskRunnerDeleter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 335 · prototype

```
base::OnTaskRunnerDeleter::OnTaskRunnerDeleter(scoped_refptr<SequencedTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996505"></a>

## base::OnTaskRunnerDeleter::~OnTaskRunnerDeleter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 336 · prototype

```
base::OnTaskRunnerDeleter::~OnTaskRunnerDeleter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996506"></a>

## base::OnTaskRunnerDeleter::OnTaskRunnerDeleter

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 338 · prototype

```
base::OnTaskRunnerDeleter::OnTaskRunnerDeleter(OnTaskRunnerDeleter &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996507"></a>

## base::OnTaskRunnerDeleter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 339 · prototype

```
OnTaskRunnerDeleter & base::OnTaskRunnerDeleter::operator =(OnTaskRunnerDeleter &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996508"></a>

## base::OnTaskRunnerDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner.h, строка 343 · function

```
void base::OnTaskRunnerDeleter::operator ()(const T * ptr)
```

AST · строки 343–346

```
344 Если (ptr)
345   Вызывает task_runner_->DeleteSoon(FROM_HERE, ptr)
```

<a id="sym-1996509"></a>

## base::DeleteHelper::DoDelete

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner_helpers.h, строка 25 · function

```
void base::DeleteHelper::DoDelete(const void * object)
```

AST · строки 25–27

```
26 Операция — delete static_cast<const T*>(object)
```

<a id="sym-1996510"></a>

## base::DeleteUniquePtrHelper::DoDelete

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner_helpers.h, строка 35 · function

```
void base::DeleteUniquePtrHelper::DoDelete(const void * object)
```

AST · строки 35–40

```
39 Объявляет — std::unique_ptr<T> destroyer(const_cast<T*>(static_cast<const T*>(object)));
```

<a id="sym-1996511"></a>

## base::ReleaseHelper::DoRelease

Source/ThirdParty/WebRTC/5414/Include/base/task/sequenced_task_runner_helpers.h, строка 48 · function

```
void base::ReleaseHelper::DoRelease(const void * object)
```

AST · строки 48–50

```
49 Вызывает static_cast<const T*>(object)->Release()
```

<a id="sym-1996512"></a>

## base::SimpleTaskExecutor::SimpleTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 19 · prototype

```
base::SimpleTaskExecutor::SimpleTaskExecutor(scoped_refptr<SingleThreadTaskRunner> task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996513"></a>

## base::SimpleTaskExecutor::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 23 · prototype

```
bool base::SimpleTaskExecutor::PostDelayedTask(const Location & from_here,const TaskTraits & traits,OnceClosure task,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996514"></a>

## base::SimpleTaskExecutor::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 28 · prototype

```
scoped_refptr<TaskRunner> base::SimpleTaskExecutor::CreateTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996515"></a>

## base::SimpleTaskExecutor::CreateSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 30 · prototype

```
scoped_refptr<SequencedTaskRunner> base::SimpleTaskExecutor::CreateSequencedTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996516"></a>

## base::SimpleTaskExecutor::CreateSingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 33 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::SimpleTaskExecutor::CreateSingleThreadTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996517"></a>

## base::SimpleTaskExecutor::CreateCOMSTATaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/simple_task_executor.h, строка 38 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::SimpleTaskExecutor::CreateCOMSTATaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996518"></a>

## base::SingleThreadTaskExecutor::SingleThreadTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 31 · prototype

```
base::SingleThreadTaskExecutor::SingleThreadTaskExecutor(MessagePumpType type=MessagePumpType::DEFAULT)
```

Комментарий исходника

```
For MessagePumpType::CUSTOM use the constructor that takes a pump.
```

<a id="sym-1996519"></a>

## base::SingleThreadTaskExecutor::SingleThreadTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 36 · prototype

```
base::SingleThreadTaskExecutor::SingleThreadTaskExecutor(std::unique_ptr<MessagePump> pump)
```

Комментарий исходника

```
Creates a SingleThreadTaskExecutor pumping from a custom |pump|.
The above constructor using MessagePumpType is generally preferred.
```

<a id="sym-1996520"></a>

## base::SingleThreadTaskExecutor::SingleThreadTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 38 · prototype

```
base::SingleThreadTaskExecutor::SingleThreadTaskExecutor(const SingleThreadTaskExecutor &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996521"></a>

## base::SingleThreadTaskExecutor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 39 · prototype

```
SingleThreadTaskExecutor & base::SingleThreadTaskExecutor::operator =(const SingleThreadTaskExecutor &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996522"></a>

## base::SingleThreadTaskExecutor::~SingleThreadTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 44 · prototype

```
base::SingleThreadTaskExecutor::~SingleThreadTaskExecutor()
```

Комментарий исходника

```
Shuts down the SingleThreadTaskExecutor, after this no tasks can be
executed and the base::TaskExecutor APIs are non-functional but won't crash
if called.
```

<a id="sym-1996523"></a>

## base::SingleThreadTaskExecutor::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 46 · prototype

```
const scoped_refptr<SingleThreadTaskRunner> & base::SingleThreadTaskExecutor::task_runner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996524"></a>

## base::SingleThreadTaskExecutor::type

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 48 · function

```
MessagePumpType base::SingleThreadTaskExecutor::type() const
```

AST · строки 48–48

```
48 Возвращает type_
```

<a id="sym-1996525"></a>

## base::SingleThreadTaskExecutor::SetWorkBatchSize

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 54 · prototype

```
void base::SingleThreadTaskExecutor::SetWorkBatchSize(int work_batch_size)
```

Комментарий исходника

```
Sets the number of application tasks executed every time the MessagePump
asks its delegate to DoWork(). Defaults to 1. Can be increased in some
scenarios where the native pump (i.e. not MessagePumpType::DEFAULT) has
high overhead and yielding to native isn't critical.
```

<a id="sym-1996526"></a>

## base::SingleThreadTaskExecutor::SingleThreadTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_executor.h, строка 57 · prototype

```
base::SingleThreadTaskExecutor::SingleThreadTaskExecutor(MessagePumpType type,std::unique_ptr<MessagePump> pump)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996527"></a>

## base::SingleThreadTaskRunner::BelongsToCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 36 · function

```
bool base::SingleThreadTaskRunner::BelongsToCurrentThread() const
```

Возвращает результат RunsTasksInCurrentSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает RunsTasksInCurrentSequence()
```

<a id="sym-1996528"></a>

## base::SingleThreadTaskRunner::GetCurrentDefault

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 54 · prototype

```
const scoped_refptr<SingleThreadTaskRunner> & base::SingleThreadTaskRunner::GetCurrentDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996529"></a>

## base::SingleThreadTaskRunner::HasCurrentDefault

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 58 · prototype

```
bool base::SingleThreadTaskRunner::HasCurrentDefault()
```

Комментарий исходника

```
Returns true if the SingleThreadTaskRunner is already created for
the current thread.
```

<a id="sym-1996530"></a>

## base::SingleThreadTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 67 · prototype

```
base::SingleThreadTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle(scoped_refptr<SingleThreadTaskRunner> task_runner)
```

Комментарий исходника

```
Binds |task_runner| to the current thread. |task_runner| must belong
to the current thread.
```

<a id="sym-1996531"></a>

## base::SingleThreadTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 70 · prototype

```
base::SingleThreadTaskRunner::CurrentDefaultHandle::CurrentDefaultHandle(const CurrentDefaultHandle &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996532"></a>

## base::SingleThreadTaskRunner::CurrentDefaultHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 71 · prototype

```
CurrentDefaultHandle & base::SingleThreadTaskRunner::CurrentDefaultHandle::operator =(const CurrentDefaultHandle &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996533"></a>

## base::SingleThreadTaskRunner::CurrentDefaultHandle::~CurrentDefaultHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 73 · prototype

```
base::SingleThreadTaskRunner::CurrentDefaultHandle::~CurrentDefaultHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996534"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverride::CurrentHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 101 · prototype

```
base::SingleThreadTaskRunner::CurrentHandleOverride::CurrentHandleOverride(const CurrentHandleOverride &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996535"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 102 · prototype

```
CurrentHandleOverride & base::SingleThreadTaskRunner::CurrentHandleOverride::operator =(const CurrentHandleOverride &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996536"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverride::~CurrentHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 103 · prototype

```
base::SingleThreadTaskRunner::CurrentHandleOverride::~CurrentHandleOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996537"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverride::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 107 · prototype

```
base::SingleThreadTaskRunner::CurrentHandleOverride::FRIEND_TEST_ALL_PREFIXES(SingleThreadTaskRunnerCurrentDefaultHandleTest,NestedRunLoop)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1996538"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverride::CurrentHandleOverride

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 129 · prototype

```
base::SingleThreadTaskRunner::CurrentHandleOverride::CurrentHandleOverride(scoped_refptr<SingleThreadTaskRunner> overriding_task_runner,bool allow_nested_runloop=false)
```

Комментарий исходника

```
Constructs a SingleThreadTaskRunner::CurrentHandleOverride which will
make SingleThreadTaskRunner::GetCurrentDefault() return
|overriding_task_runner| for its lifetime. |allow_nested_loop| specifies
whether RunLoop::Run() is allowed during this override's lifetime. It's
not recommended to allow this unless the current thread's scheduler
guarantees that only tasks which pertain to |overriding_task_runner|'s
context will be run by nested RunLoops.
```

<a id="sym-1996539"></a>

## base::SingleThreadTaskRunner::CurrentHandleOverrideForTesting::CurrentHandleOverrideForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 152 · function

```
base::SingleThreadTaskRunner::CurrentHandleOverrideForTesting::CurrentHandleOverrideForTesting(scoped_refptr<SingleThreadTaskRunner> overriding_task_runner)
```

AST · строки 152–155

```
154 Инициализирует — : thread_task_runner_current_override_( std::move(overriding_task_runner))
155 Пустое тело функции.
```

<a id="sym-1996540"></a>

## base::SingleThreadTaskRunner::~SingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/single_thread_task_runner.h, строка 162 · prototype

```
base::SingleThreadTaskRunner::~SingleThreadTaskRunner()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996541"></a>

## base::TaskExecutor::~TaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 28 · prototype

```
base::TaskExecutor::~TaskExecutor()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996542"></a>

## base::TaskExecutor::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 33 · prototype

```
bool base::TaskExecutor::PostDelayedTask(const Location & from_here,const TaskTraits & traits,OnceClosure task,TimeDelta delay)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996543"></a>

## base::TaskExecutor::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 40 · prototype

```
scoped_refptr<TaskRunner> base::TaskExecutor::CreateTaskRunner(const TaskTraits & traits)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996544"></a>

## base::TaskExecutor::CreateSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 45 · prototype

```
scoped_refptr<SequencedTaskRunner> base::TaskExecutor::CreateSequencedTaskRunner(const TaskTraits & traits)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996545"></a>

## base::TaskExecutor::CreateSingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 52 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::TaskExecutor::CreateSingleThreadTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996546"></a>

## base::TaskExecutor::CreateCOMSTATaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 62 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::TaskExecutor::CreateCOMSTATaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996547"></a>

## base::RegisterTaskExecutor

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 73 · prototype

```
void BASE_EXPORT base::RegisterTaskExecutor(uint8_t extension_id,TaskExecutor * task_executor)
```

Комментарий исходника

```
Register a TaskExecutor with the //base/task/post_task.h API in the current
process for tasks subsequently posted with a TaskTraits extension with the
given |extension_id|. All executors need to be registered before any tasks
are posted with |extension_id|. Only one executor per |extension_id| is
supported.
```

<a id="sym-1996548"></a>

## base::UnregisterTaskExecutorForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 75 · prototype

```
void BASE_EXPORT base::UnregisterTaskExecutorForTesting(uint8_t extension_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996549"></a>

## base::SetTaskExecutorForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 79 · prototype

```
void BASE_EXPORT base::SetTaskExecutorForCurrentThread(TaskExecutor * task_executor)
```

Комментарий исходника

```
Stores the provided TaskExecutor in TLS for the current thread, to be used by
tasks with the CurrentThread() trait.
```

<a id="sym-1996550"></a>

## base::GetTaskExecutorForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 82 · prototype

```
BASE_EXPORT TaskExecutor * base::GetTaskExecutorForCurrentThread()
```

Комментарий исходника

```
Returns the task executor registered for the current thread.
```

<a id="sym-1996551"></a>

## base::GetRegisteredTaskExecutorForTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/task_executor.h, строка 86 · prototype

```
TaskExecutor * base::GetRegisteredTaskExecutorForTraits(const TaskTraits & traits)
```

Комментарий исходника

```
Determines whether a registered TaskExecutor will handle tasks with the given
|traits| and, if so, returns a pointer to it. Otherwise, returns |nullptr|.
```

<a id="sym-1996552"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 25 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kUseNativeThreadPool)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, ThreadPoolImpl will use a foreground ThreadGroup backed
by a native thread pool implementation. The Windows Thread Pool API and
libdispatch are used on Windows and macOS/iOS respectively.
```

<a id="sym-1996553"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 28 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kUseBackgroundNativeThreadPool)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, ThreadPoolImpl will use a background ThreadGroup backed
by a native thread pool implementation.
```

<a id="sym-1996554"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 33 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kNoWorkerThreadReclaim)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, worker threads are not reclaimed after a timeout. Rather,
only excess workers are cleaned up immediately after finishing a task.
```

<a id="sym-1996555"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 36 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kNoWakeUpsForCanceledTasks)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
This feature controls whether wake ups are possible for canceled tasks.
```

<a id="sym-1996556"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 39 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kRemoveCanceledTasksInTaskQueue)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Controls whether or not canceled delayed tasks are removed from task queues.
```

<a id="sym-1996557"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 46 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kAlwaysAbandonScheduledTask)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
This feature controls whether or not the scheduled task is always abandoned
when a timer is stopped or reset. The re-use of the scheduled task is an
optimization that ensures a timer can not leave multiple canceled tasks in
the task queue. Meant to be used in conjunction with
kRemoveCanceledTasksInTaskQueue.
```

<a id="sym-1996558"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 51 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kDelayFirstWorkerWake)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
This feature controls whether ThreadPool WorkerThreads should hold off waking
up to purge partition alloc within the first minute of their lifetime. See
base::internal::GetSleepTimeBeforePurge.
```

<a id="sym-1996559"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 55 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kAddTaskLeewayFeature)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, a non-zero leeway is added to delayed tasks. Along with
DelayPolicy, this affects the time at which a delayed task runs.
```

<a id="sym-1996560"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 61 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kAlignWakeUps)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, wake ups are aligned at a 8ms boundary when allowed per
DelayPolicy.
```

<a id="sym-1996561"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 65 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kExplicitHighResolutionTimerWin)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, tasks that need high resolution timer are determined
based on explicit DelayPolicy rather than based on a threshold.
```

<a id="sym-1996562"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 68 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kRunTasksByBatches)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Feature to run tasks by batches before pumping out messages.
```

<a id="sym-1996563"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 71 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kBrowserPeriodicYieldingToNative)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Feature to run tasks by batches before pumping out messages.
```

<a id="sym-1996564"></a>

## base::InitializeTaskLeeway

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 81 · prototype

```
BASE_EXPORT void base::InitializeTaskLeeway()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996565"></a>

## base::GetTaskLeeway

Source/ThirdParty/WebRTC/5414/Include/base/task/task_features.h, строка 82 · prototype

```
BASE_EXPORT TimeDelta base::GetTaskLeeway()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996566"></a>

## base::TaskObserver::WillProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/task_observer.h, строка 23 · prototype

```
void base::TaskObserver::WillProcessTask(const PendingTask & pending_task,bool was_blocked_or_low_priority)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996567"></a>

## base::TaskObserver::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/task_observer.h, строка 27 · prototype

```
void base::TaskObserver::DidProcessTask(const PendingTask & pending_task)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996568"></a>

## base::TaskObserver::~TaskObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/task_observer.h, строка 30 · prototype

```
base::TaskObserver::~TaskObserver()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996569"></a>

## base::TaskRunner::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 68 · prototype

```
bool base::TaskRunner::PostTask(const Location & from_here,OnceClosure task)
```

Комментарий исходника

```
Posts the given task to be run.  Returns true if the task may be
run at some point in the future, and false if the task definitely
will not be run.

Equivalent to PostDelayedTask(from_here, task, 0).
```

<a id="sym-1996570"></a>

## base::TaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 73 · prototype

```
bool base::TaskRunner::PostDelayedTask(const Location & from_here,OnceClosure task,base::TimeDelta delay)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996571"></a>

## base::TaskRunner::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 121 · prototype

```
bool base::TaskRunner::PostTaskAndReply(const Location & from_here,OnceClosure task,OnceClosure reply)
```

Комментарий исходника

```
Posts |task| on the current TaskRunner.  On completion, |reply| is posted
to the sequence that called PostTaskAndReply().  On the success case,
|task| is destroyed on the target sequence and |reply| is destroyed on the
originating sequence immediately after their invocation.  If an error
happened on the onward PostTask, both |task| and |reply| are destroyed on
the originating sequence, and on an error on the backward PostTask, |reply|
is leaked rather than being destroyed on the wrong sequence.  This allows
objects that must be deleted on the originating sequence to be bound into
the |reply| Closures.  In particular, it can be useful to use WeakPtr<> in
the |reply| Closure so that the reply operation can be canceled. See the
following pseudo-code:

class DataBuffer : public RefCountedThreadSafe<DataBuffer> {
public:
// Called to add data into a buffer.
void AddData(void* buf, size_t length);
...
};


class DataLoader : public SupportsWeakPtr<DataLoader> {
public:
void GetData() {
scoped_refptr<DataBuffer> buffer = new DataBuffer();
target_thread_.task_runner()->PostTaskAndReply(
FROM_HERE,
base::BindOnce(&DataBuffer::AddData, buffer),
base::BindOnce(&DataLoader::OnDataReceived, AsWeakPtr(), buffer));
}

private:
void OnDataReceived(scoped_refptr<DataBuffer> buffer) {
// Do something with buffer.
}
};


Things to notice:
* Results of |task| are shared with |reply| by binding a shared argument
(a DataBuffer instance).
* The DataLoader object has no special thread safety.
* The DataLoader object can be deleted while |task| is still running,
and the reply will cancel itself safely because it is bound to a
WeakPtr<>.
```

<a id="sym-1996572"></a>

## base::TaskRunner::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 150 · function

```
bool base::TaskRunner::PostTaskAndReplyWithResult(const Location & from_here,TaskCallbackType<TaskReturnType ()> task,ReplyCallbackType<void (ReplyArgType)> reply)
```

AST · строки 150–163

```
153 Вызывает DCHECK(task)
154 Вызывает DCHECK(reply)
156 Объявляет — auto* result = new std::unique_ptr<TaskReturnType>();
157 Возвращает PostTaskAndReply( from_here, BindOnce(&internal::ReturnAsParamAdapter<TaskReturnType>, std::move(task), result), BindOnce(&internal::ReplyAdapter<TaskReturnType, ReplyArgType>, std::move(reply), Owned(result)))
```

<a id="sym-1996573"></a>

## base::TaskRunner::TaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 168 · prototype

```
base::TaskRunner::TaskRunner()
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается TaskRunner(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996574"></a>

## base::TaskRunner::~TaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 169 · prototype

```
base::TaskRunner::~TaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996575"></a>

## base::TaskRunner::OnDestruct

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 174 · prototype

```
void base::TaskRunner::OnDestruct() const
```

Комментарий исходника

```
Called when this object should be destroyed.  By default simply
deletes |this|, but can be overridden to do something else, like
delete on a certain thread.
```

<a id="sym-1996576"></a>

## base::TaskRunnerTraits::Destruct

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner.h, строка 178 · prototype

```
void base::TaskRunnerTraits::Destruct(const TaskRunner * task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996577"></a>

## base::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/task/task_runner_util.h, строка 38 · function

```
bool base::PostTaskAndReplyWithResult(TaskRunner * task_runner,const Location & from_here,OnceCallback<TaskReturnType ()> task,OnceCallback<void (ReplyArgType)> reply)
```

AST · строки 38–52

```
42 Вызывает DCHECK(task)
43 Вызывает DCHECK(reply)
45 Объявляет — auto* result = new std::unique_ptr<TaskReturnType>();
46 Возвращает task_runner->PostTaskAndReply( from_here, BindOnce(&internal::ReturnAsParamAdapter<TaskReturnType>, std::move(task), result), BindOnce(&internal::ReplyAdapter<TaskReturnType, ReplyArgType>, std::move(reply), Owned(result)))
```

<a id="sym-1996578"></a>

## base::TaskTraits::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 203 · prototype

```
base::TaskTraits::ValidTrait::ValidTrait(TaskPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996579"></a>

## base::TaskTraits::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 204 · prototype

```
base::TaskTraits::ValidTrait::ValidTrait(TaskShutdownBehavior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996580"></a>

## base::TaskTraits::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 205 · prototype

```
base::TaskTraits::ValidTrait::ValidTrait(ThreadPolicy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996581"></a>

## base::TaskTraits::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 206 · prototype

```
base::TaskTraits::ValidTrait::ValidTrait(MayBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996582"></a>

## base::TaskTraits::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 207 · prototype

```
base::TaskTraits::ValidTrait::ValidTrait(WithBaseSyncPrimitives)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996583"></a>

## base::TaskTraits::TaskTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 241 · function

```
base::TaskTraits::TaskTraits(ArgTypes...args)
```

AST · строки 241–266

```
242 Инициализирует — : extension_(trait_helpers::GetTaskTraitsExtension( trait_helpers::AreValidTraits<ValidTrait, ArgTypes...>{}, args...)), priority_( trait_helpers::GetEnum<TaskPriority, TaskPriority::USER_BLOCKING>( args...)), shutdown_behavior_( static_cast<uint8_t>( trait_helpers::GetEnum<TaskShutdownBehavior, TaskShutdownBehavior::SKIP_ON_SHUTDOWN>( args...)) | (trait_helpers::HasTrait<TaskShutdownBehavior, ArgTypes...>() ? kIsExplicitFlag : 0)), thread_policy_( static_cast<uint8_t>( trait_helpers::GetEnum<ThreadPolicy, ThreadPolicy::PREFER_BACKGROUND>( args...)) | (trait_helpers::HasTrait<ThreadPolicy, ArgTypes...>() ? kIsExplicitFlag : 0)), may_block_(trait_helpers::HasTrait<MayBlock, ArgTypes...>()), with_base_sync_primitives_( trait_helpers::HasTrait<WithBaseSyncPrimitives, ArgTypes...>())
266 Пустое тело функции.
```

<a id="sym-1996584"></a>

## base::TaskTraits::TaskTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 268 · prototype

```
base::TaskTraits::TaskTraits(const TaskTraits & other)
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996585"></a>

## base::TaskTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 269 · prototype

```
TaskTraits & base::TaskTraits::operator =(const TaskTraits & other)
```

Явное объявление · строки 269–269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1996586"></a>

## base::TaskTraits::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 272 · function

```
bool base::TaskTraits::operator ==(const TaskTraits & other) const
```

AST · строки 272–280

```
273 Операция — static_assert(sizeof(TaskTraits) == 14, "Update comparison operator when TaskTraits change");
275 Возвращает extension_ == other.extension_ && priority_ == other.priority_ && shutdown_behavior_ == other.shutdown_behavior_ && thread_policy_ == other.thread_policy_ && may_block_ == other.may_block_ && with_base_sync_primitives_ == other.with_base_sync_primitives_
```

<a id="sym-1996587"></a>

## base::TaskTraits::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 283 · function

```
void base::TaskTraits::UpdatePriority(TaskPriority priority)
```

Выполняет присваивание priority_ из priority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–283

```
283 Записывает в priority_ значение priority
```

<a id="sym-1996588"></a>

## base::TaskTraits::priority

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 286 · function

```
TaskPriority base::TaskTraits::priority() const
```

AST · строки 286–286

```
286 Возвращает priority_
```

<a id="sym-1996589"></a>

## base::TaskTraits::shutdown_behavior_set_explicitly

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 289 · function

```
bool base::TaskTraits::shutdown_behavior_set_explicitly() const
```

AST · строки 289–291

```
290 Возвращает shutdown_behavior_ & kIsExplicitFlag
```

<a id="sym-1996590"></a>

## base::TaskTraits::shutdown_behavior

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 294 · function

```
TaskShutdownBehavior base::TaskTraits::shutdown_behavior() const
```

AST · строки 294–297

```
295 Возвращает static_cast<TaskShutdownBehavior>(shutdown_behavior_ & ~kIsExplicitFlag)
```

<a id="sym-1996591"></a>

## base::TaskTraits::thread_policy_set_explicitly

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 300 · function

```
bool base::TaskTraits::thread_policy_set_explicitly() const
```

AST · строки 300–302

```
301 Возвращает thread_policy_ & kIsExplicitFlag
```

<a id="sym-1996592"></a>

## base::TaskTraits::thread_policy

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 305 · function

```
ThreadPolicy base::TaskTraits::thread_policy() const
```

AST · строки 305–307

```
306 Возвращает static_cast<ThreadPolicy>(thread_policy_ & ~kIsExplicitFlag)
```

<a id="sym-1996593"></a>

## base::TaskTraits::may_block

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 310 · function

```
bool base::TaskTraits::may_block() const
```

AST · строки 310–310

```
310 Возвращает may_block_
```

<a id="sym-1996594"></a>

## base::TaskTraits::with_base_sync_primitives

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 313 · function

```
bool base::TaskTraits::with_base_sync_primitives() const
```

AST · строки 313–315

```
314 Возвращает with_base_sync_primitives_
```

<a id="sym-1996595"></a>

## base::TaskTraits::extension_id

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 317 · function

```
uint8_t base::TaskTraits::extension_id() const
```

AST · строки 317–317

```
317 Возвращает extension_.extension_id
```

<a id="sym-1996596"></a>

## base::TaskTraits::GetExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 322 · function

```
const TaskTraitsExtension base::TaskTraits::GetExtension() const
```

AST · строки 322–325

```
323 Вызывает DCHECK_EQ(TaskTraitsExtension::kExtensionId, extension_.extension_id)
324 Возвращает TaskTraitsExtension::Parse(extension_)
```

<a id="sym-1996597"></a>

## base::TaskTraits::TaskTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 331 · function

```
base::TaskTraits::TaskTraits(TaskPriority priority,bool may_block,TaskTraitsExtensionStorage extension)
```

AST · строки 331–342

```
334 Инициализирует — : extension_(extension), priority_(priority), shutdown_behavior_( static_cast<uint8_t>(TaskShutdownBehavior::SKIP_ON_SHUTDOWN)), thread_policy_(static_cast<uint8_t>(ThreadPolicy::PREFER_BACKGROUND)), may_block_(may_block), with_base_sync_primitives_(false)
341 Операция — static_assert(sizeof(TaskTraits) == 14, "Keep this constructor up to date");
```

<a id="sym-1996598"></a>

## base::TaskPriorityToString

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 359 · prototype

```
BASE_EXPORT const char * base::TaskPriorityToString(TaskPriority task_priority)
```

Комментарий исходника

```
Returns string literals for the enums defined in this file. These methods
should only be used for tracing and debugging.
```

<a id="sym-1996599"></a>

## base::TaskShutdownBehaviorToString

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 360 · prototype

```
BASE_EXPORT const char * base::TaskShutdownBehaviorToString(TaskShutdownBehavior task_priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996600"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 365 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,const TaskPriority & shutdown_behavior)
```

Комментарий исходника

```
Stream operators so that the enums defined in this file can be used in
DCHECK and EXPECT statements.
```

<a id="sym-1996601"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits.h, строка 367 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & os,const TaskShutdownBehavior & shutdown_behavior)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996602"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 135 · prototype

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage()
```

[Разбор связанной реализации](symbols-1997.md#sym-1996608)

<a id="sym-1996603"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 136 · prototype

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(uint8_t extension_id_in,const std::array<uint8_t,kStorageSize> & data_in)
```

[Разбор связанной реализации](symbols-1997.md#sym-1996609)

<a id="sym-1996604"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 139 · prototype

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(uint8_t extension_id_in,std::array<uint8_t,kStorageSize> && data_in)
```

[Разбор связанной реализации](symbols-1997.md#sym-1996610)

<a id="sym-1996605"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 143 · prototype

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(const TaskTraitsExtensionStorage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996606"></a>

## base::TaskTraitsExtensionStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 145 · prototype

```
TaskTraitsExtensionStorage & base::TaskTraitsExtensionStorage::operator =(const TaskTraitsExtensionStorage & other)
```

Явное объявление · строки 145–145

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1996607"></a>

## base::TaskTraitsExtensionStorage::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 148 · prototype

```
bool base::TaskTraitsExtensionStorage::operator ==(const TaskTraitsExtensionStorage & other) const
```

[Разбор связанной реализации](symbols-1997.md#sym-1996615)

<a id="sym-1996608"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 171 · function

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage()
```

AST · строки 171–172

```
172 Инициализирует — : extension_id(kInvalidExtensionId), data{}
172 Пустое тело функции.
```

<a id="sym-1996609"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 174 · function

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(uint8_t extension_id_in,const std::array<uint8_t,kStorageSize> & data_in)
```

AST · строки 174–177

```
177 Инициализирует — : extension_id(extension_id_in), data(data_in)
177 Пустое тело функции.
```

<a id="sym-1996610"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 179 · function

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(uint8_t extension_id_in,std::array<uint8_t,kStorageSize> && data_in)
```

AST · строки 179–182

```
182 Инициализирует — : extension_id(extension_id_in), data(std::move(data_in))
182 Пустое тело функции.
```

<a id="sym-1996611"></a>

## base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 184 · prototype

```
base::TaskTraitsExtensionStorage::TaskTraitsExtensionStorage(const TaskTraitsExtensionStorage & other)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996612"></a>

## base::trait_helpers::TaskTraitsExtension::TaskTraitsExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 195 · function

```
base::trait_helpers::TaskTraitsExtension::TaskTraitsExtension(ArgTypes...args)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1996613"></a>

## base::trait_helpers::GetTaskTraitsExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 208 · function

```
TaskTraitsExtensionStorage base::trait_helpers::GetTaskTraitsExtension(std::true_type base_traits,ArgTypes...args)
```

Возвращает результат TaskTraitsExtensionStorage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–212

```
211 Возвращает TaskTraitsExtensionStorage()
```

<a id="sym-1996614"></a>

## base::trait_helpers::GetTaskTraitsExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 215 · function

```
TaskTraitsExtensionStorage base::trait_helpers::GetTaskTraitsExtension(std::false_type base_traits,ArgTypes...args)
```

Возвращает результат MakeTaskTraitsExtension с аргументами args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–219

```
218 Возвращает MakeTaskTraitsExtension(args...)
```

<a id="sym-1996615"></a>

## base::TaskTraitsExtensionStorage::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/task_traits_extension.h, строка 224 · function

```
bool base::TaskTraitsExtensionStorage::operator ==(const TaskTraitsExtensionStorage & other) const
```

AST · строки 224–230

```
226 Операция — static_assert( 9 == sizeof(TaskTraitsExtensionStorage), "Update comparison operator when TaskTraitsExtensionStorage changes");
229 Возвращает extension_id == other.extension_id && data == other.data
```

<a id="sym-1996616"></a>

## base::TestTaskTraitsExtension::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 26 · prototype

```
base::TestTaskTraitsExtension::ValidTrait::ValidTrait(TestExtensionEnumTrait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996617"></a>

## base::TestTaskTraitsExtension::ValidTrait::ValidTrait

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 27 · prototype

```
base::TestTaskTraitsExtension::ValidTrait::ValidTrait(TestExtensionBoolTrait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996618"></a>

## base::TestTaskTraitsExtension::TestTaskTraitsExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 33 · function

```
base::TestTaskTraitsExtension::TestTaskTraitsExtension(ArgTypes...args)
```

AST · строки 33–38

```
34 Инициализирует — : enum_trait_( trait_helpers::GetEnum<TestExtensionEnumTrait, TestExtensionEnumTrait::kA>(args...)), bool_trait_( trait_helpers::HasTrait<TestExtensionBoolTrait, ArgTypes...>())
38 Пустое тело функции.
```

<a id="sym-1996619"></a>

## base::TestTaskTraitsExtension::Serialize

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 40 · function

```
TaskTraitsExtensionStorage base::TestTaskTraitsExtension::Serialize() const
```

AST · строки 40–42

```
41 Возвращает {kExtensionId, {{static_cast<uint8_t>(enum_trait_), bool_trait_}}}
```

<a id="sym-1996620"></a>

## base::TestTaskTraitsExtension::Parse

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 44 · function

```
const TestTaskTraitsExtension base::TestTaskTraitsExtension::Parse(const TaskTraitsExtensionStorage & extension)
```

AST · строки 44–54

```
46 Если (extension.data[1])
47   Возвращает TestTaskTraitsExtension( static_cast<TestExtensionEnumTrait>(extension.data[0]), TestExtensionBoolTrait())
50 Иначе
51   Возвращает TestTaskTraitsExtension( static_cast<TestExtensionEnumTrait>(extension.data[0]))
```

<a id="sym-1996621"></a>

## base::TestTaskTraitsExtension::enum_trait

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 56 · function

```
TestExtensionEnumTrait base::TestTaskTraitsExtension::enum_trait() const
```

AST · строки 56–56

```
56 Возвращает enum_trait_
```

<a id="sym-1996622"></a>

## base::TestTaskTraitsExtension::bool_trait

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 57 · function

```
bool base::TestTaskTraitsExtension::bool_trait() const
```

AST · строки 57–57

```
57 Возвращает bool_trait_
```

<a id="sym-1996623"></a>

## base::MakeTaskTraitsExtension

Source/ThirdParty/WebRTC/5414/Include/base/task/test_task_traits_extension.h, строка 68 · function

```
TaskTraitsExtensionStorage base::MakeTaskTraitsExtension(ArgTypes...args)
```

AST · строки 68–70

```
69 Возвращает TestTaskTraitsExtension(std::forward<ArgTypes>(args)...).Serialize()
```

<a id="sym-1996624"></a>

## base::ThreadPool::ThreadPool

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 72 · prototype

```
base::ThreadPool::ThreadPool()
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996625"></a>

## base::ThreadPool::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 75 · prototype

```
bool base::ThreadPool::PostTask(const Location & from_here,OnceClosure task)
```

Комментарий исходника

```
Equivalent to calling PostTask with default TaskTraits.
```

<a id="sym-1996626"></a>

## base::ThreadPool::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 76 · function

```
bool base::ThreadPool::PostTask(OnceClosure task,const Location & from_here=Location::Current ())
```

AST · строки 76–79

```
78 Возвращает PostTask(from_here, std::move(task))
```

<a id="sym-1996627"></a>

## base::ThreadPool::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 85 · prototype

```
bool base::ThreadPool::PostDelayedTask(const Location & from_here,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
Equivalent to calling PostDelayedTask with default TaskTraits.

Use PostDelayedTask to specify a BEST_EFFORT priority if the task doesn't
have to run as soon as |delay| expires.
```

<a id="sym-1996628"></a>

## base::ThreadPool::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 90 · prototype

```
bool base::ThreadPool::PostTaskAndReply(const Location & from_here,OnceClosure task,OnceClosure reply)
```

Комментарий исходника

```
Equivalent to calling PostTaskAndReply with default TaskTraits.
```

<a id="sym-1996629"></a>

## base::ThreadPool::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 105 · function

```
bool base::ThreadPool::PostTaskAndReplyWithResult(const Location & from_here,CallbackType<TaskReturnType ()> task,CallbackType<void (ReplyArgType)> reply)
```

AST · строки 105–111

```
109 Возвращает ThreadPool::PostTaskAndReplyWithResult( from_here, {}, std::move(task), std::move(reply))
```

<a id="sym-1996630"></a>

## base::ThreadPool::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 115 · prototype

```
bool base::ThreadPool::PostTask(const Location & from_here,const TaskTraits & traits,OnceClosure task)
```

Комментарий исходника

```
Posts |task| with specific |traits|. Returns false if the task definitely
won't run because of current shutdown state.
```

<a id="sym-1996631"></a>

## base::ThreadPool::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 125 · prototype

```
bool base::ThreadPool::PostDelayedTask(const Location & from_here,const TaskTraits & traits,OnceClosure task,TimeDelta delay)
```

Комментарий исходника

```
Posts |task| with specific |traits|. |task| will not run before |delay|
expires. Returns false if the task definitely won't run because of current
shutdown state.

Specify a BEST_EFFORT priority via |traits| if the task doesn't have to run
as soon as |delay| expires.
```

<a id="sym-1996632"></a>

## base::ThreadPool::PostTaskAndReply

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 135 · prototype

```
bool base::ThreadPool::PostTaskAndReply(const Location & from_here,const TaskTraits & traits,OnceClosure task,OnceClosure reply)
```

Комментарий исходника

```
Posts |task| with specific |traits| and posts |reply| on the caller's
execution context (i.e. same sequence or thread and same TaskTraits if
applicable) when |task| completes. Returns false if the task definitely
won't run because of current shutdown state. Can only be called when
SequencedTaskRunnerHandle::IsSet().
```

<a id="sym-1996633"></a>

## base::ThreadPool::PostTaskAndReplyWithResult

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 155 · function

```
bool base::ThreadPool::PostTaskAndReplyWithResult(const Location & from_here,const TaskTraits & traits,CallbackType<TaskReturnType ()> task,CallbackType<void (ReplyArgType)> reply)
```

AST · строки 155–167

```
160 Объявляет — auto* result = new std::unique_ptr<TaskReturnType>();
161 Возвращает PostTaskAndReply( from_here, traits, BindOnce(&internal::ReturnAsParamAdapter<TaskReturnType>, std::move(task), result), BindOnce(&internal::ReplyAdapter<TaskReturnType, ReplyArgType>, std::move(reply), Owned(result)))
```

<a id="sym-1996634"></a>

## base::ThreadPool::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 171 · prototype

```
scoped_refptr<TaskRunner> base::ThreadPool::CreateTaskRunner(const TaskTraits & traits)
```

Комментарий исходника

```
Returns a TaskRunner whose PostTask invocations result in scheduling tasks
using |traits|. Tasks may run in any order and in parallel.
```

<a id="sym-1996635"></a>

## base::ThreadPool::CreateSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 175 · prototype

```
scoped_refptr<SequencedTaskRunner> base::ThreadPool::CreateSequencedTaskRunner(const TaskTraits & traits)
```

Комментарий исходника

```
Returns a SequencedTaskRunner whose PostTask invocations result in
scheduling tasks using |traits|. Tasks run one at a time in posting order.
```

<a id="sym-1996636"></a>

## base::ThreadPool::CreateUpdateableSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 188 · prototype

```
scoped_refptr<UpdateableSequencedTaskRunner> base::ThreadPool::CreateUpdateableSequencedTaskRunner(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996637"></a>

## base::ThreadPool::CreateSingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 203 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::ThreadPool::CreateSingleThreadTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode=SingleThreadTaskRunnerThreadMode::SHARED)
```

Комментарий исходника

```
Returns a SingleThreadTaskRunner whose PostTask invocations result in
scheduling tasks using |traits| on a thread determined by |thread_mode|.
See base/task/single_thread_task_runner_thread_mode.h for |thread_mode|
details. If |traits| identifies an existing thread,
SingleThreadTaskRunnerThreadMode::SHARED must be used. Tasks run on a
single thread in posting order.

If all you need is to make sure that tasks don't run concurrently (e.g.
because they access a data structure which is not thread-safe), use
CreateSequencedTaskRunner(). Only use this if you rely on a thread-affine
API (it might be safer to assume thread-affinity when dealing with
under-documented third-party APIs, e.g. other OS') or share data across
tasks using thread-local storage.
```

<a id="sym-1996638"></a>

## base::ThreadPool::CreateCOMSTATaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool.h, строка 221 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::ThreadPool::CreateCOMSTATaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode=SingleThreadTaskRunnerThreadMode::SHARED)
```

Комментарий исходника

```
Returns a SingleThreadTaskRunner whose PostTask invocations result in
scheduling tasks using |traits| in a COM Single-Threaded Apartment on a
thread determined by |thread_mode|. See
base/task/single_thread_task_runner_thread_mode.h for |thread_mode|
details. If |traits| identifies an existing thread,
SingleThreadTaskRunnerThreadMode::SHARED must be used. Tasks run in the
same Single-Threaded Apartment in posting order for the returned
SingleThreadTaskRunner. There is not necessarily a one-to-one
correspondence between SingleThreadTaskRunners and Single-Threaded
Apartments. The implementation is free to share apartments or create new
apartments as necessary. In either case, care should be taken to make sure
COM pointers are not smuggled across apartments.
```

<a id="sym-1996639"></a>

## base::internal::test::TestCanRunPolicyBasic

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 28 · function

```
void base::internal::test::TestCanRunPolicyBasic(Target * target,CreateTaskRunner create_task_runner,TaskTracker * task_tracker)
```

AST · строки 28–65

```
31 Объявляет — AtomicFlag foreground_can_run;
32 Объявляет — TestWaitableEvent foreground_did_run;
33 Объявляет — AtomicFlag best_effort_can_run;
34 Объявляет — TestWaitableEvent best_effort_did_run;
36 Вызывает task_tracker->SetCanRunPolicy(CanRunPolicy::kNone)
37 Вызывает target->DidUpdateCanRunPolicy()
39 Объявляет — const auto user_visible_task_runner = create_task_runner(TaskPriority::USER_VISIBLE);
41 Вызывает user_visible_task_runner->PostTask(FROM_HERE, BindLambdaForTesting([&]() { EXPECT_TRUE(foreground_can_run.IsSet()); foreground_did_run.Signal(); }))
45 Объявляет — const auto best_effort_task_runner = create_task_runner(TaskPriority::BEST_EFFORT);
47 Вызывает best_effort_task_runner->PostTask(FROM_HERE, BindLambdaForTesting([&]() { EXPECT_TRUE(best_effort_can_run.IsSet()); best_effort_did_run.Signal(); }))
52 Вызывает PlatformThread::Sleep(TestTimeouts::tiny_timeout())
54 Вызывает foreground_can_run.Set()
55 Вызывает task_tracker->SetCanRunPolicy(CanRunPolicy::kForegroundOnly)
56 Вызывает target->DidUpdateCanRunPolicy()
57 Вызывает foreground_did_run.Wait()
59 Вызывает PlatformThread::Sleep(TestTimeouts::tiny_timeout())
61 Вызывает best_effort_can_run.Set()
62 Вызывает task_tracker->SetCanRunPolicy(CanRunPolicy::kAll)
63 Вызывает target->DidUpdateCanRunPolicy()
64 Вызывает best_effort_did_run.Wait()
```

<a id="sym-1996640"></a>

## base::internal::test::TestCanRunPolicyBasic::__anon787c5adb0102

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 41 · function

```
base::internal::test::TestCanRunPolicyBasic::__anon787c5adb0102()
```

Лямбда AST · строки 41–44

```
41 Захват лямбды — [&]
42 Вызывает EXPECT_TRUE(foreground_can_run.IsSet())
43 Вызывает foreground_did_run.Signal()
```

<a id="sym-1996641"></a>

## base::internal::test::TestCanRunPolicyBasic::__anon787c5adb0202

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 47 · function

```
base::internal::test::TestCanRunPolicyBasic::__anon787c5adb0202()
```

Лямбда AST · строки 47–50

```
47 Захват лямбды — [&]
48 Вызывает EXPECT_TRUE(best_effort_can_run.IsSet())
49 Вызывает best_effort_did_run.Signal()
```

<a id="sym-1996642"></a>

## base::internal::test::TestCanRunPolicyChangedBeforeRun

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 75 · function

```
void base::internal::test::TestCanRunPolicyChangedBeforeRun(Target * target,CreateTaskRunner create_task_runner,TaskTracker * task_tracker)
```

AST · строки 75–129

```
78 Объявляет — constexpr struct { // Descriptor for the test case. const char* descriptor; // Task priority being tested. TaskPriority priority; // Policy that disallows running tasks with |priority|. CanRunPolicy disallow_policy; // Policy that allows running tasks with |priority|. CanRunPolicy allow_policy; } kTestCases[] = { {"BestEffort/kNone/kAll", TaskPriority::BEST_EFFORT, CanRunPolicy::kNone, CanRunPolicy::kAll}, {"BestEffort/kForegroundOnly/kAll", TaskPriority::BEST_EFFORT, CanRunPolicy::kForegroundOnly, CanRunPolicy::kAll}, {"UserVisible/kNone/kForegroundOnly", TaskPriority::USER_VISIBLE, CanRunPolicy::kNone, CanRunPolicy::kForegroundOnly}, {"UserVisible/kNone/kAll", TaskPriority::USER_VISIBLE, CanRunPolicy::kNone, CanRunPolicy::kAll}};
97 Перебор — for (auto& test_case : kTestCases)
98   Вызывает SCOPED_TRACE(test_case.descriptor)
100   Объявляет — TestWaitableEvent first_task_started;
101   Объявляет — TestWaitableEvent first_task_blocked;
102   Объявляет — AtomicFlag second_task_can_run;
104   Вызывает task_tracker->SetCanRunPolicy(test_case.allow_policy)
105   Вызывает target->DidUpdateCanRunPolicy()
107   Объявляет — const auto task_runner = create_task_runner(test_case.priority);
108   Вызывает task_runner->PostTask( FROM_HERE, BindLambdaForTesting([&]() { first_task_started.Signal(); first_task_blocked.Wait(); }))
113   Вызывает task_runner->PostTask(FROM_HERE, BindLambdaForTesting([&]() { EXPECT_TRUE(second_task_can_run.IsSet()); }))
117   Вызывает first_task_started.Wait()
118   Вызывает task_tracker->SetCanRunPolicy(test_case.disallow_policy)
119   Вызывает target->DidUpdateCanRunPolicy()
120   Вызывает first_task_blocked.Signal()
122   Вызывает PlatformThread::Sleep(TestTimeouts::tiny_timeout())
124   Вызывает second_task_can_run.Set()
125   Вызывает task_tracker->SetCanRunPolicy(test_case.allow_policy)
126   Вызывает target->DidUpdateCanRunPolicy()
127   Вызывает task_tracker->FlushForTesting()
```

<a id="sym-1996643"></a>

## base::internal::test::TestCanRunPolicyChangedBeforeRun::__anon787c5adb0402

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 109 · function

```
base::internal::test::TestCanRunPolicyChangedBeforeRun::__anon787c5adb0402()
```

Лямбда AST · строки 109–112

```
109 Захват лямбды — [&]
110 Вызывает first_task_started.Signal()
111 Вызывает first_task_blocked.Wait()
```

<a id="sym-1996644"></a>

## base::internal::test::TestCanRunPolicyChangedBeforeRun::__anon787c5adb0502

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 113 · function

```
base::internal::test::TestCanRunPolicyChangedBeforeRun::__anon787c5adb0502()
```

Лямбда AST · строки 113–115

```
113 Захват лямбды — [&]
114 Вызывает EXPECT_TRUE(second_task_can_run.IsSet())
```

<a id="sym-1996645"></a>

## base::internal::test::TestCanRunPolicyLoad

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/can_run_policy_test.h, строка 133 · function

```
void base::internal::test::TestCanRunPolicyLoad(Target * target,CreateTaskRunner create_task_runner,TaskTracker * task_tracker)
```

AST с фрагментами · строки 133–185

```
136 Объявляет — constexpr struct { // Descriptor for the test case. const char* descriptor; // Task priority being tested. TaskPriority priority; // Policy that allows running tasks with |priority|. CanRunPolicy allow_policy; // Policy that disallows running tasks with |priority|. CanRunPolicy disallow_policy; } kTestCases[] = { {"BestEffort/kAll/kNone", TaskPriority::BEST_EFFORT, CanRunPolicy::kAll, CanRunPolicy::kNone}, {"BestEffort/kAll/kForegroundOnly", TaskPriority::BEST_EFFORT, CanRunPolicy::kAll, CanRunPolicy::kForegroundOnly}, {"UserVisible/kForegroundOnly/kNone", TaskPriority::USER_VISIBLE, CanRunPolicy::kForegroundOnly, CanRunPolicy::kNone}, {"UserVisible/kAll/kNone", TaskPriority::USER_VISIBLE, CanRunPolicy::kAll, CanRunPolicy::kNone}};
155 Перебор — for (auto& test_case : kTestCases)
156   Вызывает SCOPED_TRACE(test_case.descriptor)
158   Вызывает task_tracker->SetCanRunPolicy(test_case.allow_policy)
159   Вызывает target->DidUpdateCanRunPolicy()
161   Объявляет — const auto task_runner = create_task_runner(test_case.priority);
164   Объявляет — const size_t kLargeNumber = #if BUILDFLAG(IS_IOS) 16;
167   Операция — #else
168   Операция — 256
169   Операция — #endif
170   Цикл — for (size_t i = 0; i < kLargeNumber; ++i)
171     Вызывает task_runner->PostTask(FROM_HERE, DoNothing())
175   Цикл — for (size_t i = 0; i < kLargeNumber; ++i)
176     Вызывает task_tracker->SetCanRunPolicy(test_case.disallow_policy)
177     Вызывает target->DidUpdateCanRunPolicy()
179     Вызывает task_tracker->SetCanRunPolicy(test_case.allow_policy)
180     Вызывает target->DidUpdateCanRunPolicy()
183   Вызывает task_tracker->FlushForTesting()
```

<a id="sym-1996646"></a>

## base::internal::DelayedPriorityQueue::DelayedPriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 21 · prototype

```
base::internal::DelayedPriorityQueue::DelayedPriorityQueue()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается DelayedPriorityQueue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996647"></a>

## base::internal::DelayedPriorityQueue::DelayedPriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 22 · prototype

```
base::internal::DelayedPriorityQueue::DelayedPriorityQueue(const DelayedPriorityQueue &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996648"></a>

## base::internal::DelayedPriorityQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 23 · prototype

```
DelayedPriorityQueue & base::internal::DelayedPriorityQueue::operator =(const DelayedPriorityQueue &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996649"></a>

## base::internal::DelayedPriorityQueue::~DelayedPriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 24 · prototype

```
base::internal::DelayedPriorityQueue::~DelayedPriorityQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996650"></a>

## base::internal::DelayedPriorityQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 26 · prototype

```
DelayedPriorityQueue & base::internal::DelayedPriorityQueue::operator =(DelayedPriorityQueue && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996651"></a>

## base::internal::DelayedPriorityQueue::Push

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 29 · prototype

```
void base::internal::DelayedPriorityQueue::Push(scoped_refptr<TaskSource> task_source,TimeTicks delayed_sort_key)
```

Комментарий исходника

```
Inserts |task_source| in the DelayedPriorityQueue with |delayed_sort_key|.
```

<a id="sym-1996652"></a>

## base::internal::DelayedPriorityQueue::PeekDelayedSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 34 · prototype

```
const TimeTicks base::internal::DelayedPriorityQueue::PeekDelayedSortKey() const
```

Комментарий исходника

```
Returns a delayed sort key representing the priority of the highest pending
task in this DelayedPriorityQueue. Cannot be called on an empty
DelayedPriorityQueue.
```

<a id="sym-1996653"></a>

## base::internal::DelayedPriorityQueue::PeekTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 38 · prototype

```
scoped_refptr<TaskSource> base::internal::DelayedPriorityQueue::PeekTaskSource() const
```

Комментарий исходника

```
Returns a pointer to the earliest-to-run TaskSource in this
DelayedPriorityQueue. Cannot be called on an empty DelayedPriorityQueue.
```

<a id="sym-1996654"></a>

## base::internal::DelayedPriorityQueue::PopTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 42 · prototype

```
scoped_refptr<TaskSource> base::internal::DelayedPriorityQueue::PopTaskSource()
```

Комментарий исходника

```
Removes and returns the highest priority TaskSource in this
DelayedPriorityQueue. Cannot be called on an empty DelayedPriorityQueue.
```

<a id="sym-1996655"></a>

## base::internal::DelayedPriorityQueue::RemoveTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 47 · prototype

```
scoped_refptr<TaskSource> base::internal::DelayedPriorityQueue::RemoveTaskSource(scoped_refptr<TaskSource> task_source)
```

Комментарий исходника

```
Removes |task_source| from the DelayedPriorityQueue. Returns a TaskSource
which evaluates to true if successful, or false if |task_source| is not
currently in the DelayedPriorityQueue or the DelayedPriorityQueue is empty.
```

<a id="sym-1996656"></a>

## base::internal::DelayedPriorityQueue::UpdateDelayedSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 54 · prototype

```
void base::internal::DelayedPriorityQueue::UpdateDelayedSortKey(scoped_refptr<TaskSource> task_source)
```

Комментарий исходника

```
Updates the delayed sort key of |task_source| to |delayed_sort_key|,
reordering |task_source| in the queue if necessary. No-ops if the
TaskSource is not in the DelayedPriorityQueue or the DelayedPriorityQueue
is empty.
```

<a id="sym-1996657"></a>

## base::internal::DelayedPriorityQueue::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 57 · prototype

```
bool base::internal::DelayedPriorityQueue::IsEmpty() const
```

Комментарий исходника

```
Returns true if the DelayedPriorityQueue is empty.
```

<a id="sym-1996658"></a>

## base::internal::DelayedPriorityQueue::Size

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 60 · prototype

```
size_t base::internal::DelayedPriorityQueue::Size() const
```

Комментарий исходника

```
Returns the number of TaskSources in the DelayedPriorityQueue.
```

<a id="sym-1996659"></a>

## base::internal::DelayedPriorityQueue::EnableFlushTaskSourcesOnDestroyForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 65 · prototype

```
void base::internal::DelayedPriorityQueue::EnableFlushTaskSourcesOnDestroyForTesting()
```

Комментарий исходника

```
Set the DelayedPriorityQueue to empty all its TaskSources of Tasks when it
is destroyed; needed to prevent memory leaks caused by a reference cycle
(TaskSource -> Task -> TaskRunner -> TaskSource...) during test teardown.
```

<a id="sym-1996660"></a>

## base::internal::DelayedPriorityQueue::DelayedPriorityQueueComparisonOperator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_priority_queue.h, строка 73 · prototype

```
bool base::internal::DelayedPriorityQueue::DelayedPriorityQueueComparisonOperator::operator ()(const TaskSourceAndDelayedSortKey & lhs,const TaskSourceAndDelayedSortKey & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996661"></a>

## base::internal::DelayedTaskManager::DelayedTaskManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 39 · prototype

```
base::internal::DelayedTaskManager::DelayedTaskManager(const TickClock * tick_clock=DefaultTickClock::GetInstance ())
```

Комментарий исходника

```
|tick_clock| can be specified for testing.
```

<a id="sym-1996662"></a>

## base::internal::DelayedTaskManager::DelayedTaskManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 41 · prototype

```
base::internal::DelayedTaskManager::DelayedTaskManager(const DelayedTaskManager &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996663"></a>

## base::internal::DelayedTaskManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 42 · prototype

```
DelayedTaskManager & base::internal::DelayedTaskManager::operator =(const DelayedTaskManager &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996664"></a>

## base::internal::DelayedTaskManager::~DelayedTaskManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 43 · prototype

```
base::internal::DelayedTaskManager::~DelayedTaskManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996665"></a>

## base::internal::DelayedTaskManager::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 49 · prototype

```
void base::internal::DelayedTaskManager::Start(scoped_refptr<SequencedTaskRunner> service_thread_task_runner)
```

Комментарий исходника

```
Starts the delayed task manager, allowing past and future tasks to be
forwarded to their callbacks as they become ripe for execution.
|service_thread_task_runner| posts tasks to the ThreadPool service
thread.
```

<a id="sym-1996666"></a>

## base::internal::DelayedTaskManager::AddDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 54 · prototype

```
void base::internal::DelayedTaskManager::AddDelayedTask(Task task,PostTaskNowCallback post_task_now_callback,scoped_refptr<TaskRunner> task_runner)
```

Комментарий исходника

```
Schedules a call to |post_task_now_callback| with |task| as argument when
|task| is ripe for execution. |task_runner| is passed to retain a
reference until |task| is ripe.
```

<a id="sym-1996667"></a>

## base::internal::DelayedTaskManager::ProcessRipeTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 59 · prototype

```
void base::internal::DelayedTaskManager::ProcessRipeTasks()
```

Комментарий исходника

```
Pop and post all the ripe tasks in the delayed task queue.
```

<a id="sym-1996668"></a>

## base::internal::DelayedTaskManager::NextScheduledRunTime

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 62 · prototype

```
absl::optional<TimeTicks> base::internal::DelayedTaskManager::NextScheduledRunTime() const
```

Комментарий исходника

```
Returns the |delayed_run_time| of the next scheduled task, if any.
```

<a id="sym-1996669"></a>

## base::internal::DelayedTaskManager::HasPendingHighResolutionTasksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 66 · prototype

```
bool base::internal::DelayedTaskManager::HasPendingHighResolutionTasksForTesting() const
```

Комментарий исходника

```
Returns true if there are any pending tasks in the task source which
require high resolution timing.
```

<a id="sym-1996670"></a>

## base::internal::DelayedTaskManager::DelayedTask::DelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 70 · prototype

```
base::internal::DelayedTaskManager::DelayedTask::DelayedTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996671"></a>

## base::internal::DelayedTaskManager::DelayedTask::DelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 71 · prototype

```
base::internal::DelayedTaskManager::DelayedTask::DelayedTask(Task task,PostTaskNowCallback callback,scoped_refptr<TaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996672"></a>

## base::internal::DelayedTaskManager::DelayedTask::DelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 74 · prototype

```
base::internal::DelayedTaskManager::DelayedTask::DelayedTask(DelayedTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996673"></a>

## base::internal::DelayedTaskManager::DelayedTask::DelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 75 · prototype

```
base::internal::DelayedTaskManager::DelayedTask::DelayedTask(const DelayedTask &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996674"></a>

## base::internal::DelayedTaskManager::DelayedTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 76 · prototype

```
DelayedTask & base::internal::DelayedTaskManager::DelayedTask::operator =(const DelayedTask &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996675"></a>

## base::internal::DelayedTaskManager::DelayedTask::~DelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 77 · prototype

```
base::internal::DelayedTaskManager::DelayedTask::~DelayedTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996676"></a>

## base::internal::DelayedTaskManager::DelayedTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 80 · prototype

```
DelayedTask & base::internal::DelayedTaskManager::DelayedTask::operator =(DelayedTask && other)
```

Комментарий исходника

```
Required by IntrusiveHeap::insert().
```

<a id="sym-1996677"></a>

## base::internal::DelayedTaskManager::DelayedTask::operator >

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 83 · prototype

```
bool base::internal::DelayedTaskManager::DelayedTask::operator >(const DelayedTask & other) const
```

Комментарий исходника

```
Used for a min-heap.
```

<a id="sym-1996678"></a>

## base::internal::DelayedTaskManager::DelayedTask::SetScheduled

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 91 · prototype

```
void base::internal::DelayedTaskManager::DelayedTask::SetScheduled()
```

Комментарий исходника

```
Mark the delayed task as scheduled. Since the sort key is
|task.delayed_run_time|, it does not alter sort order when it is called.
```

<a id="sym-1996679"></a>

## base::internal::DelayedTaskManager::DelayedTask::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 94 · function

```
void base::internal::DelayedTaskManager::DelayedTask::SetHeapHandle(const HeapHandle & handle)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1996680"></a>

## base::internal::DelayedTaskManager::DelayedTask::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 97 · function

```
void base::internal::DelayedTaskManager::DelayedTask::ClearHeapHandle()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1996681"></a>

## base::internal::DelayedTaskManager::DelayedTask::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 100 · function

```
HeapHandle base::internal::DelayedTaskManager::DelayedTask::GetHeapHandle() const
```

Возвращает результат HeapHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает HeapHandle::Invalid()
```

<a id="sym-1996682"></a>

## base::internal::DelayedTaskManager::GetTimeAndDelayPolicyToScheduleProcessRipeTasksLockRequired

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 107 · prototype

```
std::pair<TimeTicks,subtle::DelayPolicy> base::internal::DelayedTaskManager::GetTimeAndDelayPolicyToScheduleProcessRipeTasksLockRequired()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996683"></a>

## base::internal::DelayedTaskManager::ScheduleProcessRipeTasksOnServiceThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 112 · prototype

```
void base::internal::DelayedTaskManager::ScheduleProcessRipeTasksOnServiceThread()
```

Комментарий исходника

```
Schedule |ProcessRipeTasks()| on the service thread to be executed when
the next task is ripe.
```

<a id="sym-1996684"></a>

## base::internal::DelayedTaskManager::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 128 · prototype

```
DelayedTaskHandle delayed_task_handle_ base::internal::DelayedTaskManager::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1996685"></a>

## base::internal::DelayedTaskManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 131 · prototype

```
IntrusiveHeap<DelayedTask,std::greater<>> delayed_task_queue_ base::internal::DelayedTaskManager::GUARDED_BY(queue_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996686"></a>

## base::internal::DelayedTaskManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 132 · function

```
int pending_high_res_task_count_ base::internal::DelayedTaskManager::GUARDED_BY(queue_lock_)
```

Текст тела в диапазоне Ctags · строки 132–132

```
132 Строка реализации — 0
```

<a id="sym-1996687"></a>

## base::internal::DelayedTaskManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 134 · prototype

```
bool align_wake_ups_ base::internal::DelayedTaskManager::GUARDED_BY(queue_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996688"></a>

## base::internal::DelayedTaskManager::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/delayed_task_manager.h, строка 136 · prototype

```
base::internal::DelayedTaskManager::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1996689"></a>

## base::internal::CanUseBackgroundThreadTypeForWorkerThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/environment_config.h, строка 47 · prototype

```
bool BASE_EXPORT base::internal::CanUseBackgroundThreadTypeForWorkerThread()
```

Комментарий исходника

```
Returns true if this platform supports having WorkerThreads running with a
background priority.
```

<a id="sym-1996690"></a>

## base::RecommendedMaxNumberOfThreadsInThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/initialization_util.h, строка 17 · prototype

```
BASE_EXPORT size_t base::RecommendedMaxNumberOfThreadsInThreadGroup(size_t min,size_t max,double cores_multiplier,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996691"></a>

## base::internal::JobTaskSource::JobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 36 · prototype

```
base::internal::JobTaskSource::JobTaskSource(const Location & from_here,const TaskTraits & traits,RepeatingCallback<void (JobDelegate *)> worker_task,MaxConcurrencyCallback max_concurrency_callback,PooledTaskRunnerDelegate * delegate)
```

Вхождение вызова · строки 36–40

```
36 В теле другой функции вызывается JobTaskSource(const Location& from_here, const TaskTraits& traits, RepeatingCallback<void(JobDelegate*)> worker_task, MaxConcurrencyCallback max_concurrency_callback, PooledTaskRunnerDelegate* delegate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996692"></a>

## base::internal::JobTaskSource::JobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 41 · prototype

```
base::internal::JobTaskSource::JobTaskSource(const JobTaskSource &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996693"></a>

## base::internal::JobTaskSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 42 · prototype

```
JobTaskSource & base::internal::JobTaskSource::operator =(const JobTaskSource &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996694"></a>

## base::internal::JobTaskSource::CreateJobHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 44 · function

```
JobHandle base::internal::JobTaskSource::CreateJobHandle(scoped_refptr<internal::JobTaskSource> task_source)
```

AST · строки 44–47

```
46 Возвращает JobHandle(std::move(task_source))
```

<a id="sym-1996695"></a>

## base::internal::JobTaskSource::NotifyConcurrencyIncrease

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 51 · prototype

```
void base::internal::JobTaskSource::NotifyConcurrencyIncrease()
```

Комментарий исходника

```
Notifies this task source that max concurrency was increased, and the
number of worker should be adjusted.
```

<a id="sym-1996696"></a>

## base::internal::JobTaskSource::WillJoin

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 58 · prototype

```
bool base::internal::JobTaskSource::WillJoin()
```

Комментарий исходника

```
Informs this JobTaskSource that the current thread would like to join and
contribute to running |worker_task|. Returns true if the joining thread can
contribute (RunJoinTask() can be called), or false if joining was completed
and all other workers returned because either there's no work remaining or
Job was cancelled.
```

<a id="sym-1996697"></a>

## base::internal::JobTaskSource::RunJoinTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 65 · prototype

```
bool base::internal::JobTaskSource::RunJoinTask()
```

Комментарий исходника

```
Contributes to running |worker_task| and returns true if the joining thread
can contribute again (RunJoinTask() can be called again), or false if
joining was completed and all other workers returned because either there's
no work remaining or Job was cancelled. This should be called only after
WillJoin() or RunJoinTask() previously returned true.
```

<a id="sym-1996698"></a>

## base::internal::JobTaskSource::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 69 · prototype

```
void base::internal::JobTaskSource::Cancel(TaskSource::Transaction * transaction=nullptr)
```

Комментарий исходника

```
Cancels this JobTaskSource, causing all workers to yield and WillRunTask()
to return RunStatus::kDisallowed.
```

<a id="sym-1996699"></a>

## base::internal::JobTaskSource::GetExecutionEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 72 · prototype

```
ExecutionEnvironment base::internal::JobTaskSource::GetExecutionEnvironment()
```

Комментарий исходника

```
TaskSource:
```

<a id="sym-1996700"></a>

## base::internal::JobTaskSource::GetRemainingConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 73 · prototype

```
size_t base::internal::JobTaskSource::GetRemainingConcurrency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996701"></a>

## base::internal::JobTaskSource::GetSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 74 · prototype

```
TaskSourceSortKey base::internal::JobTaskSource::GetSortKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996702"></a>

## base::internal::JobTaskSource::GetDelayedSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 75 · prototype

```
TimeTicks base::internal::JobTaskSource::GetDelayedSortKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996703"></a>

## base::internal::JobTaskSource::IsActive

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 77 · prototype

```
bool base::internal::JobTaskSource::IsActive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996704"></a>

## base::internal::JobTaskSource::GetWorkerCount

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 78 · prototype

```
size_t base::internal::JobTaskSource::GetWorkerCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996705"></a>

## base::internal::JobTaskSource::GetMaxConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 82 · prototype

```
size_t base::internal::JobTaskSource::GetMaxConcurrency() const
```

Комментарий исходника

```
Returns the maximum number of tasks from this TaskSource that can run
concurrently.
```

<a id="sym-1996706"></a>

## base::internal::JobTaskSource::AcquireTaskId

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 84 · prototype

```
uint8_t base::internal::JobTaskSource::AcquireTaskId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996707"></a>

## base::internal::JobTaskSource::ReleaseTaskId

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 85 · prototype

```
void base::internal::JobTaskSource::ReleaseTaskId(uint8_t task_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996708"></a>

## base::internal::JobTaskSource::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 89 · prototype

```
bool base::internal::JobTaskSource::ShouldYield()
```

Комментарий исходника

```
Returns true if a worker should return from the worker task on the current
thread ASAP.
```

<a id="sym-1996709"></a>

## base::internal::JobTaskSource::delegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 91 · function

```
PooledTaskRunnerDelegate * base::internal::JobTaskSource::delegate() const
```

AST · строки 91–91

```
91 Возвращает delegate_
```

<a id="sym-1996710"></a>

## base::internal::JobTaskSource::State::Value::worker_count

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 106 · function

```
uint8_t base::internal::JobTaskSource::State::Value::worker_count() const
```

AST · строки 106–108

```
107 Возвращает static_cast<uint8_t>(value >> kWorkerCountBitOffset)
```

<a id="sym-1996711"></a>

## base::internal::JobTaskSource::State::Value::is_canceled

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 110 · function

```
bool base::internal::JobTaskSource::State::Value::is_canceled() const
```

AST · строки 110–110

```
110 Возвращает value & kCanceledMask
```

<a id="sym-1996712"></a>

## base::internal::JobTaskSource::State::State

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 115 · prototype

```
base::internal::JobTaskSource::State::State()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996713"></a>

## base::internal::JobTaskSource::State::~State

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 116 · prototype

```
base::internal::JobTaskSource::State::~State()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996714"></a>

## base::internal::JobTaskSource::State::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 120 · prototype

```
Value base::internal::JobTaskSource::State::Cancel()
```

Комментарий исходника

```
Sets as canceled. Returns the state
before the operation.
```

<a id="sym-1996715"></a>

## base::internal::JobTaskSource::State::IncrementWorkerCount

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 123 · prototype

```
Value base::internal::JobTaskSource::State::IncrementWorkerCount()
```

Комментарий исходника

```
Increments the worker count by 1. Returns the state before the operation.
```

<a id="sym-1996716"></a>

## base::internal::JobTaskSource::State::DecrementWorkerCount

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 126 · prototype

```
Value base::internal::JobTaskSource::State::DecrementWorkerCount()
```

Комментарий исходника

```
Decrements the worker count by 1. Returns the state before the operation.
```

<a id="sym-1996717"></a>

## base::internal::JobTaskSource::State::Load

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 129 · prototype

```
Value base::internal::JobTaskSource::State::Load() const
```

Комментарий исходника

```
Loads and returns the state.
```

<a id="sym-1996718"></a>

## base::internal::JobTaskSource::JoinFlag::JoinFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 148 · prototype

```
base::internal::JobTaskSource::JoinFlag::JoinFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996719"></a>

## base::internal::JobTaskSource::JoinFlag::~JoinFlag

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 149 · prototype

```
base::internal::JobTaskSource::JoinFlag::~JoinFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996720"></a>

## base::internal::JobTaskSource::JoinFlag::IsWaiting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 153 · function

```
bool base::internal::JobTaskSource::JoinFlag::IsWaiting()
```

AST · строки 153–155

```
154 Возвращает value_.load(std::memory_order_relaxed) != kNotWaiting
```

<a id="sym-1996721"></a>

## base::internal::JobTaskSource::JoinFlag::Reset

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 158 · prototype

```
void base::internal::JobTaskSource::JoinFlag::Reset()
```

Комментарий исходника

```
Resets the status as kNotWaiting  using std::memory_order_relaxed.
```

<a id="sym-1996722"></a>

## base::internal::JobTaskSource::JoinFlag::SetWaiting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 162 · prototype

```
void base::internal::JobTaskSource::JoinFlag::SetWaiting()
```

Комментарий исходника

```
Sets the status as kWaitingForWorkerToYield using
std::memory_order_relaxed.
```

<a id="sym-1996723"></a>

## base::internal::JobTaskSource::JoinFlag::ShouldWorkerYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 168 · prototype

```
bool base::internal::JobTaskSource::JoinFlag::ShouldWorkerYield()
```

Комментарий исходника

```
If the flag is kWaitingForWorkerToYield, returns true indicating that the
worker should yield, and atomically updates to kWaitingForWorkerToSignal
(using std::memory_order_relaxed) to ensure that a single worker yields
in response to SetWaiting().
```

<a id="sym-1996724"></a>

## base::internal::JobTaskSource::JoinFlag::ShouldWorkerSignal

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 174 · prototype

```
bool base::internal::JobTaskSource::JoinFlag::ShouldWorkerSignal()
```

Комментарий исходника

```
If the flag is kWaiting*, returns true indicating that the worker should
signal, and atomically updates to kNotWaiting (using
std::memory_order_relaxed) to ensure that a single worker signals in
response to SetWaiting().
```

<a id="sym-1996725"></a>

## base::internal::JobTaskSource::WaitForParticipationOpportunity

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 187 · prototype

```
bool base::internal::JobTaskSource::WaitForParticipationOpportunity()
```

Комментарий исходника

```
Called from the joining thread. Waits for the worker count to be below or
equal to max concurrency (will happen when a worker calls
DidProcessTask()). Returns true if the joining thread should run a task, or
false if joining was completed and all other workers returned because
either there's no work remaining or Job was cancelled.
```

<a id="sym-1996726"></a>

## base::internal::JobTaskSource::GetMaxConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 189 · prototype

```
size_t base::internal::JobTaskSource::GetMaxConcurrency(size_t worker_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996727"></a>

## base::internal::JobTaskSource::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 192 · prototype

```
RunStatus base::internal::JobTaskSource::WillRunTask()
```

Комментарий исходника

```
TaskSource:
```

<a id="sym-1996728"></a>

## base::internal::JobTaskSource::TakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 193 · prototype

```
Task base::internal::JobTaskSource::TakeTask(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996729"></a>

## base::internal::JobTaskSource::Clear

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 194 · prototype

```
Task base::internal::JobTaskSource::Clear(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996730"></a>

## base::internal::JobTaskSource::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 195 · prototype

```
bool base::internal::JobTaskSource::DidProcessTask(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996731"></a>

## base::internal::JobTaskSource::WillReEnqueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 196 · prototype

```
bool base::internal::JobTaskSource::WillReEnqueue(TimeTicks now,TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996732"></a>

## base::internal::JobTaskSource::OnBecomeReady

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 198 · prototype

```
void base::internal::JobTaskSource::OnBecomeReady()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996733"></a>

## base::internal::JobTaskSource::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 205 · prototype

```
State state_ base::internal::JobTaskSource::GUARDED_BY(worker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Current atomic state (atomic despite the lock to allow optimistic reads
and cancellation without the lock).
```

<a id="sym-1996734"></a>

## base::internal::JobTaskSource::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 208 · prototype

```
JoinFlag join_flag_ base::internal::JobTaskSource::GUARDED_BY(worker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Normally, |join_flag_| is protected by |lock_|, except in ShouldYield()
hence the use of atomics.
```

<a id="sym-1996735"></a>

## base::internal::JobTaskSource::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/job_task_source.h, строка 211 · prototype

```
std::unique_ptr<ConditionVariable> worker_released_condition_ base::internal::JobTaskSource::GUARDED_BY(worker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996736"></a>

## base::internal::PooledParallelTaskRunner::PooledParallelTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_parallel_task_runner.h, строка 25 · prototype

```
base::internal::PooledParallelTaskRunner::PooledParallelTaskRunner(const TaskTraits & traits,PooledTaskRunnerDelegate * pooled_task_runner_delegate)
```

Комментарий исходника

```
Constructs a PooledParallelTaskRunner which can be used to post tasks.
```

<a id="sym-1996737"></a>

## base::internal::PooledParallelTaskRunner::PooledParallelTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_parallel_task_runner.h, строка 28 · prototype

```
base::internal::PooledParallelTaskRunner::PooledParallelTaskRunner(const PooledParallelTaskRunner &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996738"></a>

## base::internal::PooledParallelTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_parallel_task_runner.h, строка 29 · prototype

```
PooledParallelTaskRunner & base::internal::PooledParallelTaskRunner::operator =(const PooledParallelTaskRunner &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996739"></a>

## base::internal::PooledParallelTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_parallel_task_runner.h, строка 32 · prototype

```
bool base::internal::PooledParallelTaskRunner::PostDelayedTask(const Location & from_here,OnceClosure closure,TimeDelta delay)
```

Комментарий исходника

```
TaskRunner:
```

<a id="sym-1996740"></a>

## base::internal::PooledSequencedTaskRunner::PooledSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 26 · prototype

```
base::internal::PooledSequencedTaskRunner::PooledSequencedTaskRunner(const TaskTraits & traits,PooledTaskRunnerDelegate * pooled_task_runner_delegate)
```

Комментарий исходника

```
Constructs a PooledSequencedTaskRunner which can be used to post tasks.
```

<a id="sym-1996741"></a>

## base::internal::PooledSequencedTaskRunner::PooledSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 29 · prototype

```
base::internal::PooledSequencedTaskRunner::PooledSequencedTaskRunner(const PooledSequencedTaskRunner &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996742"></a>

## base::internal::PooledSequencedTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 30 · prototype

```
PooledSequencedTaskRunner & base::internal::PooledSequencedTaskRunner::operator =(const PooledSequencedTaskRunner &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996743"></a>

## base::internal::PooledSequencedTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 34 · prototype

```
bool base::internal::PooledSequencedTaskRunner::PostDelayedTask(const Location & from_here,OnceClosure closure,TimeDelta delay)
```

Комментарий исходника

```
UpdateableSequencedTaskRunner:
```

<a id="sym-1996744"></a>

## base::internal::PooledSequencedTaskRunner::PostDelayedTaskAt

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 38 · prototype

```
bool base::internal::PooledSequencedTaskRunner::PostDelayedTaskAt(subtle::PostDelayedTaskPassKey,const Location & from_here,OnceClosure closure,TimeTicks delayed_run_time,subtle::DelayPolicy delay_policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996745"></a>

## base::internal::PooledSequencedTaskRunner::PostNonNestableDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 44 · prototype

```
bool base::internal::PooledSequencedTaskRunner::PostNonNestableDelayedTask(const Location & from_here,OnceClosure closure,TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996746"></a>

## base::internal::PooledSequencedTaskRunner::RunsTasksInCurrentSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 48 · prototype

```
bool base::internal::PooledSequencedTaskRunner::RunsTasksInCurrentSequence() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996747"></a>

## base::internal::PooledSequencedTaskRunner::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_sequenced_task_runner.h, строка 50 · prototype

```
void base::internal::PooledSequencedTaskRunner::UpdatePriority(TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996748"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::PooledSingleThreadTaskRunnerManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 53 · prototype

```
base::internal::PooledSingleThreadTaskRunnerManager::PooledSingleThreadTaskRunnerManager(TrackedRef<TaskTracker> task_tracker,DelayedTaskManager * delayed_task_manager)
```

Вхождение вызова · строки 53–54

```
53 В теле другой функции вызывается PooledSingleThreadTaskRunnerManager(TrackedRef<TaskTracker> task_tracker, DelayedTaskManager* delayed_task_manager). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996749"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::PooledSingleThreadTaskRunnerManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 55 · prototype

```
base::internal::PooledSingleThreadTaskRunnerManager::PooledSingleThreadTaskRunnerManager(const PooledSingleThreadTaskRunnerManager &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996750"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 57 · prototype

```
PooledSingleThreadTaskRunnerManager & base::internal::PooledSingleThreadTaskRunnerManager::operator =(const PooledSingleThreadTaskRunnerManager &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996751"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::~PooledSingleThreadTaskRunnerManager

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 59 · prototype

```
base::internal::PooledSingleThreadTaskRunnerManager::~PooledSingleThreadTaskRunnerManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996752"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::Start

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 69 · prototype

```
void base::internal::PooledSingleThreadTaskRunnerManager::Start(scoped_refptr<SingleThreadTaskRunner> io_thread_task_runner,WorkerThreadObserver * worker_thread_observer=nullptr)
```

Комментарий исходника

```
Starts threads for existing SingleThreadTaskRunners and allows threads to
be started when SingleThreadTaskRunners are created in the future.
`io_thread_task_runner` is used to setup FileDescriptorWatcher on worker
threads. `io_thread_task_runner` must refer to a Thread with
MessgaePumpType::IO. If specified, |worker_thread_observer| will be
notified when a worker enters and exits its main function. It must not be
destroyed before JoinForTesting() has returned (must never be destroyed in
production).
```

<a id="sym-1996753"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::DidUpdateCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 74 · prototype

```
void base::internal::PooledSingleThreadTaskRunnerManager::DidUpdateCanRunPolicy()
```

Комментарий исходника

```
Wakes up workers as appropriate for the new CanRunPolicy policy. Must be
called after an update to CanRunPolicy in TaskTracker.
```

<a id="sym-1996754"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::CreateSingleThreadTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 80 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::internal::PooledSingleThreadTaskRunnerManager::CreateSingleThreadTaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Комментарий исходника

```
Creates a SingleThreadTaskRunner which runs tasks with |traits| on a thread
named "ThreadPoolSingleThread[Shared]" +
kEnvironmentParams[GetEnvironmentIndexForTraits(traits)].name_suffix +
index.
```

<a id="sym-1996755"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::CreateCOMSTATaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 89 · prototype

```
scoped_refptr<SingleThreadTaskRunner> base::internal::PooledSingleThreadTaskRunnerManager::CreateCOMSTATaskRunner(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Комментарий исходника

```
Creates a SingleThreadTaskRunner which runs tasks with |traits| on a COM
STA thread named "ThreadPoolSingleThreadCOMSTA[Shared]" +
kEnvironmentParams[GetEnvironmentIndexForTraits(traits)].name_suffix +
index.
```

<a id="sym-1996756"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::JoinForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 94 · prototype

```
void base::internal::PooledSingleThreadTaskRunnerManager::JoinForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996757"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::TraitsToContinueOnShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 105 · prototype

```
ContinueOnShutdown base::internal::PooledSingleThreadTaskRunnerManager::TraitsToContinueOnShutdown(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996758"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::CreateTaskRunnerImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 109 · prototype

```
scoped_refptr<PooledSingleThreadTaskRunner> base::internal::PooledSingleThreadTaskRunnerManager::CreateTaskRunnerImpl(const TaskTraits & traits,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996759"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::CreateWorkerThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 114 · prototype

```
std::unique_ptr<WorkerThreadDelegate> base::internal::PooledSingleThreadTaskRunnerManager::CreateWorkerThreadDelegate(const std::string & name,int id,SingleThreadTaskRunnerThreadMode thread_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996760"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::CreateAndRegisterWorkerThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 120 · prototype

```
WorkerThread * base::internal::PooledSingleThreadTaskRunnerManager::CreateAndRegisterWorkerThread(const std::string & name,SingleThreadTaskRunnerThreadMode thread_mode,ThreadType thread_type_hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996761"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GetSharedWorkerThreadForTraits

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 126 · prototype

```
WorkerThread * & base::internal::PooledSingleThreadTaskRunnerManager::GetSharedWorkerThreadForTraits(const TaskTraits & traits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996762"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::UnregisterWorkerThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 128 · prototype

```
void base::internal::PooledSingleThreadTaskRunnerManager::UnregisterWorkerThread(WorkerThread * worker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996763"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::ReleaseSharedWorkerThreads

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 130 · prototype

```
void base::internal::PooledSingleThreadTaskRunnerManager::ReleaseSharedWorkerThreads()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996764"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 142 · prototype

```
std::vector<scoped_refptr<WorkerThread>> workers_ base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996765"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 143 · prototype

```
int next_worker_id_ base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY(lock_)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996766"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 151 · prototype

```
WorkerThread * shared_worker_threads_[ENVIRONMENT_COUNT][CONTINUE_ON_SHUTDOWN_COUNT] base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996767"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 155 · prototype

```
WorkerThread * shared_com_worker_threads_[ENVIRONMENT_COUNT][CONTINUE_ON_SHUTDOWN_COUNT] base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996768"></a>

## base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_single_thread_task_runner_manager.h, строка 159 · prototype

```
bool started_ base::internal::PooledSingleThreadTaskRunnerManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Set to true when Start() is called.
```

<a id="sym-1996769"></a>

## base::internal::PooledTaskRunnerDelegate::PooledTaskRunnerDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 22 · prototype

```
base::internal::PooledTaskRunnerDelegate::PooledTaskRunnerDelegate()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается PooledTaskRunnerDelegate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996770"></a>

## base::internal::PooledTaskRunnerDelegate::~PooledTaskRunnerDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 23 · prototype

```
base::internal::PooledTaskRunnerDelegate::~PooledTaskRunnerDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996771"></a>

## base::internal::PooledTaskRunnerDelegate::MatchesCurrentDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 30 · prototype

```
bool base::internal::PooledTaskRunnerDelegate::MatchesCurrentDelegate(PooledTaskRunnerDelegate * delegate)
```

Комментарий исходника

```
Returns true if the current PooledTaskRunnerDelegate instance in the
process matches `delegate`. This is needed in case of unit tests wherein
a TaskRunner outlives the ThreadPoolInstance that created it, in which case
the current delegate would be null (and not match) or even have been
re-initialized to a new delegate in a following test.
```

<a id="sym-1996772"></a>

## base::internal::PooledTaskRunnerDelegate::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 35 · prototype

```
bool base::internal::PooledTaskRunnerDelegate::ShouldYield(const TaskSource * task_source)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996773"></a>

## base::internal::PooledTaskRunnerDelegate::PostTaskWithSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 41 · prototype

```
bool base::internal::PooledTaskRunnerDelegate::PostTaskWithSequence(Task task,scoped_refptr<Sequence> sequence)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996774"></a>

## base::internal::PooledTaskRunnerDelegate::EnqueueJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 48 · prototype

```
bool base::internal::PooledTaskRunnerDelegate::EnqueueJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996775"></a>

## base::internal::PooledTaskRunnerDelegate::RemoveJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 52 · prototype

```
void base::internal::PooledTaskRunnerDelegate::RemoveJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996776"></a>

## base::internal::PooledTaskRunnerDelegate::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 59 · prototype

```
void base::internal::PooledTaskRunnerDelegate::UpdatePriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996777"></a>

## base::internal::PooledTaskRunnerDelegate::UpdateJobPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/pooled_task_runner_delegate.h, строка 61 · prototype

```
void base::internal::PooledTaskRunnerDelegate::UpdateJobPriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996778"></a>

## base::internal::PriorityQueue::PriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 25 · prototype

```
base::internal::PriorityQueue::PriorityQueue()
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается PriorityQueue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996779"></a>

## base::internal::PriorityQueue::PriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 26 · prototype

```
base::internal::PriorityQueue::PriorityQueue(const PriorityQueue &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996780"></a>

## base::internal::PriorityQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 27 · prototype

```
PriorityQueue & base::internal::PriorityQueue::operator =(const PriorityQueue &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996781"></a>

## base::internal::PriorityQueue::~PriorityQueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 28 · prototype

```
base::internal::PriorityQueue::~PriorityQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996782"></a>

## base::internal::PriorityQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 30 · prototype

```
PriorityQueue & base::internal::PriorityQueue::operator =(PriorityQueue && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996783"></a>

## base::internal::PriorityQueue::Push

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 33 · prototype

```
void base::internal::PriorityQueue::Push(RegisteredTaskSource task_source,TaskSourceSortKey task_source_sort_key)
```

Комментарий исходника

```
Inserts |task_source| in the PriorityQueue with |task_source_sort_key|.
```

<a id="sym-1996784"></a>

## base::internal::PriorityQueue::PeekSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 40 · prototype

```
const TaskSourceSortKey & base::internal::PriorityQueue::PeekSortKey() const
```

Комментарий исходника

```
Returns a reference to the TaskSourceSortKey representing the priority of
the highest pending task in this PriorityQueue. The reference becomes
invalid the next time that this PriorityQueue is modified.
Cannot be called on an empty PriorityQueue.
```

<a id="sym-1996785"></a>

## base::internal::PriorityQueue::PeekTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 45 · prototype

```
RegisteredTaskSource & base::internal::PriorityQueue::PeekTaskSource() const
```

Комментарий исходника

```
Returns a reference to the highest priority TaskSource in this
PriorityQueue. Cannot be called on an empty PriorityQueue. The returned
task source may be modified as long as its sort key isn't affected.
```

<a id="sym-1996786"></a>

## base::internal::PriorityQueue::PopTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 49 · prototype

```
RegisteredTaskSource base::internal::PriorityQueue::PopTaskSource()
```

Комментарий исходника

```
Removes and returns the highest priority TaskSource in this PriorityQueue.
Cannot be called on an empty PriorityQueue.
```

<a id="sym-1996787"></a>

## base::internal::PriorityQueue::RemoveTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 55 · prototype

```
RegisteredTaskSource base::internal::PriorityQueue::RemoveTaskSource(const TaskSource & task_source)
```

Комментарий исходника

```
Removes |task_source| from the PriorityQueue. Returns a
RegisteredTaskSource which evaluates to true if successful, or false if
|task_source| is not currently in the PriorityQueue or the PriorityQueue is
empty.
```

<a id="sym-1996788"></a>

## base::internal::PriorityQueue::UpdateSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 60 · prototype

```
void base::internal::PriorityQueue::UpdateSortKey(const TaskSource & task_source,TaskSourceSortKey sort_key)
```

Комментарий исходника

```
Updates the sort key of |task_source| to |sort_key|, reordering
|task_source| in the queue if necessary. No-ops if the TaskSource is not in
the PriorityQueue or the PriorityQueue is empty.
```

<a id="sym-1996789"></a>

## base::internal::PriorityQueue::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 63 · prototype

```
bool base::internal::PriorityQueue::IsEmpty() const
```

Комментарий исходника

```
Returns true if the PriorityQueue is empty.
```

<a id="sym-1996790"></a>

## base::internal::PriorityQueue::Size

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 66 · prototype

```
size_t base::internal::PriorityQueue::Size() const
```

Комментарий исходника

```
Returns the number of TaskSources in the PriorityQueue.
```

<a id="sym-1996791"></a>

## base::internal::PriorityQueue::GetNumTaskSourcesWithPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 69 · function

```
size_t base::internal::PriorityQueue::GetNumTaskSourcesWithPriority(TaskPriority priority) const
```

AST · строки 69–71

```
70 Возвращает num_task_sources_per_priority_[base::to_underlying(priority)]
```

<a id="sym-1996792"></a>

## base::internal::PriorityQueue::EnableFlushTaskSourcesOnDestroyForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 76 · prototype

```
void base::internal::PriorityQueue::EnableFlushTaskSourcesOnDestroyForTesting()
```

Комментарий исходника

```
Set the PriorityQueue to empty all its TaskSources of Tasks when it is
destroyed; needed to prevent memory leaks caused by a reference cycle
(TaskSource -> Task -> TaskRunner -> TaskSource...) during test teardown.
```

<a id="sym-1996793"></a>

## base::internal::PriorityQueue::DecrementNumTaskSourcesForPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 85 · prototype

```
void base::internal::PriorityQueue::DecrementNumTaskSourcesForPriority(TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996794"></a>

## base::internal::PriorityQueue::IncrementNumTaskSourcesForPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/priority_queue.h, строка 86 · prototype

```
void base::internal::PriorityQueue::IncrementNumTaskSourcesForPriority(TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996795"></a>

## base::internal::Sequence::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 56 · prototype

```
base::internal::Sequence::Transaction::Transaction(Transaction && other)
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается Transaction(Transaction&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996796"></a>

## base::internal::Sequence::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 57 · prototype

```
base::internal::Sequence::Transaction::Transaction(const Transaction &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996797"></a>

## base::internal::Sequence::Transaction::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 58 · prototype

```
Transaction & base::internal::Sequence::Transaction::operator =(const Transaction &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996798"></a>

## base::internal::Sequence::Transaction::~Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 59 · prototype

```
base::internal::Sequence::Transaction::~Transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996799"></a>

## base::internal::Sequence::Transaction::ShouldBeQueued

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 67 · prototype

```
bool base::internal::Sequence::Transaction::ShouldBeQueued() const
```

Комментарий исходника

```
Returns true if the sequence would need to be queued in the
immediate/delayed queue after receiving a new immediate/delayed Task.
Thread-safe but the returned value may immediately be obsolete when
pushing a delayed task since a sequence can become ready at any time;
therefore it must be externally synchronized to prevent races against
OnBecomeReady().
```

<a id="sym-1996800"></a>

## base::internal::Sequence::Transaction::TopDelayedTaskWillChange

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 71 · prototype

```
bool base::internal::Sequence::Transaction::TopDelayedTaskWillChange(Task & delayed_task) const
```

Комментарий исходника

```
Returns true if the task to be posted will change the sequence
delayed_queue top.
```

<a id="sym-1996801"></a>

## base::internal::Sequence::Transaction::PushImmediateTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 75 · prototype

```
void base::internal::Sequence::Transaction::PushImmediateTask(Task task)
```

Комментарий исходника

```
Adds immediate |task| to the end of this sequence. This must only
be called after invoking ShouldBeQueued().
```

<a id="sym-1996802"></a>

## base::internal::Sequence::Transaction::PushDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 80 · prototype

```
void base::internal::Sequence::Transaction::PushDelayedTask(Task task)
```

Комментарий исходника

```
Adds a delayed |task| in this sequence to be prioritized based on it's
delayed run time. This must only be called after invoking
TopDelayedTaskWillChange()/ShouldBeQueued().
```

<a id="sym-1996803"></a>

## base::internal::Sequence::Transaction::sequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 82 · function

```
Sequence * base::internal::Sequence::Transaction::sequence() const
```

AST · строки 82–82

```
82 Возвращает static_cast<Sequence*>(task_source())
```

<a id="sym-1996804"></a>

## base::internal::Sequence::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 87 · prototype

```
base::internal::Sequence::Transaction::Transaction(Sequence * sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996805"></a>

## base::internal::Sequence::Sequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 108 · prototype

```
base::internal::Sequence::Sequence(const TaskTraits & traits,TaskRunner * task_runner,TaskSourceExecutionMode execution_mode)
```

Комментарий исходника

```
|traits| is metadata that applies to all Tasks in the Sequence.
|task_runner| is a reference to the TaskRunner feeding this TaskSource.
|task_runner| can be nullptr only for tasks with no TaskRunner, in which
case |execution_mode| must be kParallel. Otherwise, |execution_mode| is the
execution mode of |task_runner|.
```

<a id="sym-1996806"></a>

## base::internal::Sequence::Sequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 111 · prototype

```
base::internal::Sequence::Sequence(const Sequence &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996807"></a>

## base::internal::Sequence::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 112 · prototype

```
Sequence & base::internal::Sequence::operator =(const Sequence &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996808"></a>

## base::internal::Sequence::BeginTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 116 · prototype

```
Transaction base::internal::Sequence::BeginTransaction()
```

Комментарий исходника

```
Begins a Transaction. This method cannot be called on a thread which has an
active Sequence::Transaction.
```

<a id="sym-1996809"></a>

## base::internal::Sequence::GetExecutionEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 119 · prototype

```
ExecutionEnvironment base::internal::Sequence::GetExecutionEnvironment()
```

Комментарий исходника

```
TaskSource:
```

<a id="sym-1996810"></a>

## base::internal::Sequence::GetRemainingConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 120 · prototype

```
size_t base::internal::Sequence::GetRemainingConcurrency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996811"></a>

## base::internal::Sequence::GetSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 121 · prototype

```
TaskSourceSortKey base::internal::Sequence::GetSortKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996812"></a>

## base::internal::Sequence::GetDelayedSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 122 · prototype

```
TimeTicks base::internal::Sequence::GetDelayedSortKey() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996813"></a>

## base::internal::Sequence::token

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 125 · function

```
const SequenceToken & base::internal::Sequence::token() const
```

Границы Ctags · строки 125–125

```
125 Возвращает token_
```

<a id="sym-1996814"></a>

## base::internal::Sequence::sequence_local_storage

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 127 · function

```
SequenceLocalStorageMap * base::internal::Sequence::sequence_local_storage()
```

Применяет унарный оператор & к sequence_local_storage_ и возвращает результат.

AST · строки 127–129

```
128 Возвращает &sequence_local_storage_
```

<a id="sym-1996815"></a>

## base::internal::Sequence::GetCurrentLocationForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 131 · prototype

```
SequenceLocation base::internal::Sequence::GetCurrentLocationForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996816"></a>

## base::internal::Sequence::OnBecomeReady

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 133 · prototype

```
void base::internal::Sequence::OnBecomeReady()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996817"></a>

## base::internal::Sequence::DelayedTaskGreater::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 139 · prototype

```
bool base::internal::Sequence::DelayedTaskGreater::operator ()(const Task & lhs,const Task & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996818"></a>

## base::internal::Sequence::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 143 · prototype

```
RunStatus base::internal::Sequence::WillRunTask()
```

Комментарий исходника

```
TaskSource:
```

<a id="sym-1996819"></a>

## base::internal::Sequence::TakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 144 · prototype

```
Task base::internal::Sequence::TakeTask(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996820"></a>

## base::internal::Sequence::Clear

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 145 · prototype

```
Task base::internal::Sequence::Clear(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996821"></a>

## base::internal::Sequence::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 146 · prototype

```
bool base::internal::Sequence::DidProcessTask(TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996822"></a>

## base::internal::Sequence::WillReEnqueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 147 · prototype

```
bool base::internal::Sequence::WillReEnqueue(TimeTicks now,TaskSource::Transaction * transaction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996823"></a>

## base::internal::Sequence::TakeEarliestTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 154 · prototype

```
Task base::internal::Sequence::TakeEarliestTask()
```

Комментарий исходника

```
Selects the earliest task to run, either from immediate or
delayed queue and return it.
Expects this sequence to have at least one task that can run
immediately.
```

<a id="sym-1996824"></a>

## base::internal::Sequence::TakeNextImmediateTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 157 · prototype

```
Task base::internal::Sequence::TakeNextImmediateTask()
```

Комментарий исходника

```
Get and return next task from immediate queue
```

<a id="sym-1996825"></a>

## base::internal::Sequence::GetNextReadyTime

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 160 · prototype

```
TimeTicks base::internal::Sequence::GetNextReadyTime()
```

Комментарий исходника

```
Determine next ready time and set ready time to it
```

<a id="sym-1996826"></a>

## base::internal::Sequence::HasImmediateTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 163 · prototype

```
bool base::internal::Sequence::HasImmediateTasks() const
```

Комментарий исходника

```
Returns true if there are immediate tasks
```

<a id="sym-1996827"></a>

## base::internal::Sequence::HasRipeDelayedTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 166 · prototype

```
bool base::internal::Sequence::HasRipeDelayedTasks(TimeTicks now) const
```

Комментарий исходника

```
Returns true if there are tasks ripe for execution in the delayed queue
```

<a id="sym-1996828"></a>

## base::internal::Sequence::HasReadyTasks

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 169 · prototype

```
bool base::internal::Sequence::HasReadyTasks(TimeTicks now) const
```

Комментарий исходника

```
Returns true if tasks ready to be executed
```

<a id="sym-1996829"></a>

## base::internal::Sequence::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 171 · prototype

```
bool base::internal::Sequence::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996830"></a>

## base::internal::Sequence::GetReadyTime

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 173 · prototype

```
TimeTicks base::internal::Sequence::GetReadyTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996831"></a>

## base::internal::Sequence::ReleaseTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/sequence.h, строка 176 · prototype

```
void base::internal::Sequence::ReleaseTaskRunner()
```

Комментарий исходника

```
Releases reference to TaskRunner.
```

<a id="sym-1996832"></a>

## base::internal::ServiceThread::ServiceThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/service_thread.h, строка 22 · prototype

```
base::internal::ServiceThread::ServiceThread()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается ServiceThread(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996833"></a>

## base::internal::ServiceThread::ServiceThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/service_thread.h, строка 24 · prototype

```
base::internal::ServiceThread::ServiceThread(const ServiceThread &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996834"></a>

## base::internal::ServiceThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/service_thread.h, строка 25 · prototype

```
ServiceThread & base::internal::ServiceThread::operator =(const ServiceThread &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996835"></a>

## base::internal::ServiceThread::~ServiceThread

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/service_thread.h, строка 26 · prototype

```
base::internal::ServiceThread::~ServiceThread()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996836"></a>

## base::internal::ServiceThread::Run

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/service_thread.h, строка 30 · prototype

```
void base::internal::ServiceThread::Run(RunLoop * run_loop)
```

Комментарий исходника

```
Thread:
```

<a id="sym-1996837"></a>

## base::internal::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 24 · prototype

```
base::internal::Task::Task()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996838"></a>

## base::internal::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 28 · prototype

```
base::internal::Task::Task(const Location & posted_from,OnceClosure task,TimeTicks queue_time,TimeDelta delay,TimeDelta leeway=TimeDelta ())
```

Комментарий исходника

```
|posted_from| is the site the task was posted from. |task| is the closure
to run. |delay| is a delay that must expire before the Task runs.
```

<a id="sym-1996839"></a>

## base::internal::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 34 · prototype

```
base::internal::Task::Task(const Location & posted_from,OnceClosure task,TimeTicks queue_time,TimeTicks delayed_run_time,TimeDelta leeway=TimeDelta (),subtle::DelayPolicy delay_policy=subtle::DelayPolicy::kFlexibleNoSooner)
```

Комментарий исходника

```
|delayed_run_time| is the time when the task should be run.
```

<a id="sym-1996840"></a>

## base::internal::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 44 · prototype

```
base::internal::Task::Task(Task && other)
```

Комментарий исходника

```
Task is move-only to avoid mistakes that cause reference counts to be
accidentally bumped.
```

<a id="sym-1996841"></a>

## base::internal::Task::Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 46 · prototype

```
base::internal::Task::Task(const Task &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996842"></a>

## base::internal::Task::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 47 · prototype

```
Task & base::internal::Task::operator =(const Task &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996843"></a>

## base::internal::Task::~Task

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 49 · prototype

```
base::internal::Task::~Task()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996844"></a>

## base::internal::Task::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 51 · prototype

```
Task & base::internal::Task::operator =(Task && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996845"></a>

## base::internal::Task::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 54 · function

```
void base::internal::Task::SetHeapHandle(const HeapHandle & handle)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1996846"></a>

## base::internal::Task::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 57 · function

```
void base::internal::Task::ClearHeapHandle()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1996847"></a>

## base::internal::Task::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task.h, строка 60 · function

```
HeapHandle base::internal::Task::GetHeapHandle() const
```

Возвращает результат HeapHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает HeapHandle::Invalid()
```

<a id="sym-1996848"></a>

## base::internal::TaskSource::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 104 · prototype

```
base::internal::TaskSource::Transaction::Transaction(Transaction && other)
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается Transaction(Transaction&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996849"></a>

## base::internal::TaskSource::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 105 · prototype

```
base::internal::TaskSource::Transaction::Transaction(const Transaction &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996850"></a>

## base::internal::TaskSource::Transaction::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 106 · prototype

```
Transaction & base::internal::TaskSource::Transaction::operator =(const Transaction &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996851"></a>

## base::internal::TaskSource::Transaction::~Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 107 · prototype

```
base::internal::TaskSource::Transaction::~Transaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996852"></a>

## base::internal::TaskSource::Transaction::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 109 · function

```
base::internal::TaskSource::Transaction::operator bool() const
```

Границы Ctags · строки 109–109

```
109 Возвращает !!task_source_
```

<a id="sym-1996853"></a>

## base::internal::TaskSource::Transaction::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 112 · prototype

```
void base::internal::TaskSource::Transaction::UpdatePriority(TaskPriority priority)
```

Комментарий исходника

```
Sets TaskSource priority to |priority|.
```

<a id="sym-1996854"></a>

## base::internal::TaskSource::Transaction::traits

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 115 · function

```
TaskTraits base::internal::TaskSource::Transaction::traits() const
```

AST · строки 115–115

```
115 Возвращает task_source_->traits_
```

<a id="sym-1996855"></a>

## base::internal::TaskSource::Transaction::task_source

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 117 · function

```
TaskSource * base::internal::TaskSource::Transaction::task_source() const
```

AST · строки 117–117

```
117 Возвращает task_source_
```

<a id="sym-1996856"></a>

## base::internal::TaskSource::Transaction::Transaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 120 · prototype

```
base::internal::TaskSource::Transaction::Transaction(TaskSource * task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996857"></a>

## base::internal::TaskSource::TaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 133 · prototype

```
base::internal::TaskSource::TaskSource(const TaskTraits & traits,TaskRunner * task_runner,TaskSourceExecutionMode execution_mode)
```

Комментарий исходника

```
|traits| is metadata that applies to all Tasks in the TaskSource.
|task_runner| is a reference to the TaskRunner feeding this TaskSource.
|task_runner| can be nullptr only for tasks with no TaskRunner, in which
case |execution_mode| must be kParallel. Otherwise, |execution_mode| is the
execution mode of |task_runner|.
```

<a id="sym-1996858"></a>

## base::internal::TaskSource::TaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 136 · prototype

```
base::internal::TaskSource::TaskSource(const TaskSource &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996859"></a>

## base::internal::TaskSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 137 · prototype

```
TaskSource & base::internal::TaskSource::operator =(const TaskSource &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996860"></a>

## base::internal::TaskSource::BeginTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 141 · prototype

```
Transaction base::internal::TaskSource::BeginTransaction()
```

Комментарий исходника

```
Begins a Transaction. This method cannot be called on a thread which has an
active TaskSource::Transaction.
```

<a id="sym-1996861"></a>

## base::internal::TaskSource::GetExecutionEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 143 · prototype

```
ExecutionEnvironment base::internal::TaskSource::GetExecutionEnvironment()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996862"></a>

## base::internal::TaskSource::GetRemainingConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 148 · prototype

```
size_t base::internal::TaskSource::GetRemainingConcurrency() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996863"></a>

## base::internal::TaskSource::GetSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 151 · prototype

```
TaskSourceSortKey base::internal::TaskSource::GetSortKey() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996864"></a>

## base::internal::TaskSource::GetDelayedSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 154 · prototype

```
TimeTicks base::internal::TaskSource::GetDelayedSortKey() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996865"></a>

## base::internal::TaskSource::SetImmediateHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 157 · prototype

```
void base::internal::TaskSource::SetImmediateHeapHandle(const HeapHandle & handle)
```

Комментарий исходника

```
Support for IntrusiveHeap in ThreadGroup::PriorityQueue.
```

<a id="sym-1996866"></a>

## base::internal::TaskSource::ClearImmediateHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 158 · prototype

```
void base::internal::TaskSource::ClearImmediateHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996867"></a>

## base::internal::TaskSource::GetImmediateHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 159 · function

```
HeapHandle base::internal::TaskSource::GetImmediateHeapHandle() const
```

AST · строки 159–161

```
160 Возвращает immediate_pq_heap_handle_
```

<a id="sym-1996868"></a>

## base::internal::TaskSource::immediate_heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 163 · function

```
HeapHandle base::internal::TaskSource::immediate_heap_handle() const
```

AST · строки 163–163

```
163 Возвращает immediate_pq_heap_handle_
```

<a id="sym-1996869"></a>

## base::internal::TaskSource::SetDelayedHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 166 · prototype

```
void base::internal::TaskSource::SetDelayedHeapHandle(const HeapHandle & handle)
```

Комментарий исходника

```
Support for IntrusiveHeap in ThreadGroup::DelayedPriorityQueue.
```

<a id="sym-1996870"></a>

## base::internal::TaskSource::ClearDelayedHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 167 · prototype

```
void base::internal::TaskSource::ClearDelayedHeapHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996871"></a>

## base::internal::TaskSource::GetDelayedHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 168 · function

```
HeapHandle base::internal::TaskSource::GetDelayedHeapHandle() const
```

AST · строки 168–168

```
168 Возвращает delayed_pq_heap_handle_
```

<a id="sym-1996872"></a>

## base::internal::TaskSource::delayed_heap_handle

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 170 · function

```
HeapHandle base::internal::TaskSource::delayed_heap_handle() const
```

AST · строки 170–170

```
170 Возвращает delayed_pq_heap_handle_
```

<a id="sym-1996873"></a>

## base::internal::TaskSource::shutdown_behavior

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 174 · function

```
TaskShutdownBehavior base::internal::TaskSource::shutdown_behavior() const
```

Возвращает результат traits_.shutdown_behavior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает traits_.shutdown_behavior()
```

<a id="sym-1996874"></a>

## base::internal::TaskSource::priority_racy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 179 · function

```
TaskPriority base::internal::TaskSource::priority_racy() const
```

Возвращает результат priority_racy_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает priority_racy_.load(std::memory_order_relaxed)
```

<a id="sym-1996875"></a>

## base::internal::TaskSource::thread_policy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 184 · function

```
ThreadPolicy base::internal::TaskSource::thread_policy() const
```

Возвращает результат traits_.thread_policy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает traits_.thread_policy()
```

<a id="sym-1996876"></a>

## base::internal::TaskSource::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 190 · function

```
TaskRunner * base::internal::TaskSource::task_runner() const
```

AST · строки 190–190

```
190 Возвращает task_runner_
```

<a id="sym-1996877"></a>

## base::internal::TaskSource::execution_mode

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 192 · function

```
TaskSourceExecutionMode base::internal::TaskSource::execution_mode() const
```

AST · строки 192–192

```
192 Возвращает execution_mode_
```

<a id="sym-1996878"></a>

## base::internal::TaskSource::ClearForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 194 · prototype

```
void base::internal::TaskSource::ClearForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996879"></a>

## base::internal::TaskSource::~TaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 197 · prototype

```
base::internal::TaskSource::~TaskSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996880"></a>

## base::internal::TaskSource::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 199 · prototype

```
RunStatus base::internal::TaskSource::WillRunTask()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996881"></a>

## base::internal::TaskSource::TakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 203 · prototype

```
Task base::internal::TaskSource::TakeTask(TaskSource::Transaction * transaction)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996882"></a>

## base::internal::TaskSource::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 204 · prototype

```
bool base::internal::TaskSource::DidProcessTask(TaskSource::Transaction * transaction)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996883"></a>

## base::internal::TaskSource::WillReEnqueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 205 · prototype

```
bool base::internal::TaskSource::WillReEnqueue(TimeTicks now,TaskSource::Transaction * transaction)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996884"></a>

## base::internal::TaskSource::Clear

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 212 · prototype

```
Task base::internal::TaskSource::Clear(TaskSource::Transaction * transaction)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996885"></a>

## base::internal::TaskSource::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 215 · prototype

```
void base::internal::TaskSource::UpdatePriority(TaskPriority priority)
```

Комментарий исходника

```
Sets TaskSource priority to |priority|.
```

<a id="sym-1996886"></a>

## base::internal::TaskSource::OnBecomeReady

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 227 · prototype

```
void base::internal::TaskSource::OnBecomeReady()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996887"></a>

## base::internal::RegisteredTaskSource::RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 259 · prototype

```
base::internal::RegisteredTaskSource::RegisteredTaskSource()
```

Вхождение вызова · строки 259–259

```
259 В теле другой функции вызывается RegisteredTaskSource(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996888"></a>

## base::internal::RegisteredTaskSource::RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 260 · prototype

```
base::internal::RegisteredTaskSource::RegisteredTaskSource(std::nullptr_t)
```

Вхождение вызова · строки 260–260

```
260 В теле другой функции вызывается RegisteredTaskSource(std::nullptr_t). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996889"></a>

## base::internal::RegisteredTaskSource::RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 261 · prototype

```
base::internal::RegisteredTaskSource::RegisteredTaskSource(RegisteredTaskSource && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996890"></a>

## base::internal::RegisteredTaskSource::RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 262 · prototype

```
base::internal::RegisteredTaskSource::RegisteredTaskSource(const RegisteredTaskSource &)
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996891"></a>

## base::internal::RegisteredTaskSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 263 · prototype

```
RegisteredTaskSource & base::internal::RegisteredTaskSource::operator =(const RegisteredTaskSource &)
```

Явное объявление · строки 263–263

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996892"></a>

## base::internal::RegisteredTaskSource::~RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 264 · prototype

```
base::internal::RegisteredTaskSource::~RegisteredTaskSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996893"></a>

## base::internal::RegisteredTaskSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 266 · prototype

```
RegisteredTaskSource & base::internal::RegisteredTaskSource::operator =(RegisteredTaskSource && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996894"></a>

## base::internal::RegisteredTaskSource::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 268 · function

```
base::internal::RegisteredTaskSource::operator bool() const
```

Результат определяет оператор != для левого операнда task_source_ и правого операнда nullptr.

Границы Ctags · строки 268–268

```
268 Возвращает task_source_ != nullptr
```

<a id="sym-1996895"></a>

## base::internal::RegisteredTaskSource::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 269 · function

```
TaskSource * base::internal::RegisteredTaskSource::operator ->() const
```

Возвращает результат task_source_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает task_source_.get()
```

<a id="sym-1996896"></a>

## base::internal::RegisteredTaskSource::get

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 270 · function

```
TaskSource * base::internal::RegisteredTaskSource::get() const
```

Возвращает результат task_source_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает task_source_.get()
```

<a id="sym-1996897"></a>

## base::internal::RegisteredTaskSource::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 272 · prototype

```
RegisteredTaskSource base::internal::RegisteredTaskSource::CreateForTesting(scoped_refptr<TaskSource> task_source,TaskTracker * task_tracker=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996898"></a>

## base::internal::RegisteredTaskSource::Unregister

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 280 · prototype

```
scoped_refptr<TaskSource> base::internal::RegisteredTaskSource::Unregister()
```

Комментарий исходника

```
Can only be called if this RegisteredTaskSource is in its initial state.
Returns the underlying task source. An Optional is used in preparation for
the merge between ThreadPool and TaskQueueManager (in Blink).
https://crbug.com/783309
```

<a id="sym-1996899"></a>

## base::internal::RegisteredTaskSource::WillRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 285 · prototype

```
TaskSource::RunStatus base::internal::RegisteredTaskSource::WillRunTask()
```

Комментарий исходника

```
Informs this TaskSource that the current worker would like to run a Task
from it. Can only be called if in its initial state. Returns a RunStatus
that indicates if the operation is allowed (TakeTask() can be called).
```

<a id="sym-1996900"></a>

## base::internal::RegisteredTaskSource::OnBecomeReady

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 289 · prototype

```
void base::internal::RegisteredTaskSource::OnBecomeReady()
```

Комментарий исходника

```
Informs this TaskSource that it has become ready to run and is being moved
from delayed to immediate queue.
```

<a id="sym-1996901"></a>

## base::internal::RegisteredTaskSource::TakeTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 295 · prototype

```
Task base::internal::RegisteredTaskSource::TakeTask(TaskSource::Transaction * transaction=nullptr)
```

Комментарий исходника

```
Returns the next task to run from this TaskSource. This should be called
only after WillRunTask() returned RunStatus::kAllowed*. |transaction| is
optional and should only be provided if this operation is already part of
a transaction.
```

<a id="sym-1996902"></a>

## base::internal::RegisteredTaskSource::DidProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 302 · prototype

```
bool base::internal::RegisteredTaskSource::DidProcessTask(TaskSource::Transaction * transaction=nullptr)
```

Комментарий исходника

```
Must be called after WillRunTask() or once the task was run if TakeTask()
was called. This resets this RegisteredTaskSource to its initial state so
that WillRunTask() may be called again. |transaction| is optional and
should only be provided if this operation is already part of a transaction.
Returns true if the TaskSource should be queued after this operation.
```

<a id="sym-1996903"></a>

## base::internal::RegisteredTaskSource::WillReEnqueue

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 308 · prototype

```
bool base::internal::RegisteredTaskSource::WillReEnqueue(TimeTicks now,TaskSource::Transaction * transaction=nullptr)
```

Комментарий исходника

```
Must be called iff DidProcessTask() previously returns true .
|transaction| is optional and should only be provided if this
operation is already part of a transaction. Returns true if the
TaskSource is ready to run immediately.
```

<a id="sym-1996904"></a>

## base::internal::RegisteredTaskSource::Clear

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 314 · prototype

```
Task base::internal::RegisteredTaskSource::Clear(TaskSource::Transaction * transaction=nullptr)
```

Комментарий исходника

```
Returns a task that clears this TaskSource to make it empty. |transaction|
is optional and should only be provided if this operation is already part
of a transaction.
```

<a id="sym-1996905"></a>

## base::internal::RegisteredTaskSource::RegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 318 · prototype

```
base::internal::RegisteredTaskSource::RegisteredTaskSource(scoped_refptr<TaskSource> task_source,TaskTracker * task_tracker)
```

Вхождение вызова · строки 318–319

```
318 В теле другой функции вызывается RegisteredTaskSource(scoped_refptr<TaskSource> task_source, TaskTracker* task_tracker). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996906"></a>

## base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 340 · prototype

```
base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource(RegisteredTaskSource task_source_in,TaskSource::Transaction transaction_in)
```

Вхождение вызова · строки 340–341

```
340 В теле другой функции вызывается TransactionWithRegisteredTaskSource(RegisteredTaskSource task_source_in, TaskSource::Transaction transaction_in). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996907"></a>

## base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 343 · prototype

```
base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource(TransactionWithRegisteredTaskSource && other)
```

Явное объявление · строки 343–343

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996908"></a>

## base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 345 · prototype

```
base::internal::TransactionWithRegisteredTaskSource::TransactionWithRegisteredTaskSource(const TransactionWithRegisteredTaskSource &)
```

Явное объявление · строки 345–345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996909"></a>

## base::internal::TransactionWithRegisteredTaskSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 347 · prototype

```
TransactionWithRegisteredTaskSource & base::internal::TransactionWithRegisteredTaskSource::operator =(const TransactionWithRegisteredTaskSource &)
```

Явное объявление · строки 347–347

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996910"></a>

## base::internal::TransactionWithRegisteredTaskSource::~TransactionWithRegisteredTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 349 · prototype

```
base::internal::TransactionWithRegisteredTaskSource::~TransactionWithRegisteredTaskSource()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996911"></a>

## base::internal::TransactionWithRegisteredTaskSource::FromTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 351 · prototype

```
TransactionWithRegisteredTaskSource base::internal::TransactionWithRegisteredTaskSource::FromTaskSource(RegisteredTaskSource task_source_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996912"></a>

## base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 360 · prototype

```
base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction(scoped_refptr<TaskSource> task_source_in,TaskSource::Transaction transaction_in)
```

Вхождение вызова · строки 360–361

```
360 В теле другой функции вызывается TaskSourceAndTransaction(scoped_refptr<TaskSource> task_source_in, TaskSource::Transaction transaction_in). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996913"></a>

## base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 363 · prototype

```
base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction(TaskSourceAndTransaction && other)
```

Вхождение вызова · строки 363–363

```
363 В теле другой функции вызывается TaskSourceAndTransaction(TaskSourceAndTransaction&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996914"></a>

## base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 364 · prototype

```
base::internal::TaskSourceAndTransaction::TaskSourceAndTransaction(const TaskSourceAndTransaction &)
```

Явное объявление · строки 364–364

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996915"></a>

## base::internal::TaskSourceAndTransaction::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 365 · prototype

```
TaskSourceAndTransaction & base::internal::TaskSourceAndTransaction::operator =(const TaskSourceAndTransaction &)
```

Явное объявление · строки 365–365

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996916"></a>

## base::internal::TaskSourceAndTransaction::~TaskSourceAndTransaction

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 366 · prototype

```
base::internal::TaskSourceAndTransaction::~TaskSourceAndTransaction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996917"></a>

## base::internal::TaskSourceAndTransaction::FromTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source.h, строка 368 · prototype

```
TaskSourceAndTransaction base::internal::TaskSourceAndTransaction::FromTaskSource(scoped_refptr<TaskSource> task_source_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996918"></a>

## base::internal::TaskSourceSortKey::TaskSourceSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 18 · prototype

```
base::internal::TaskSourceSortKey::TaskSourceSortKey()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1996919"></a>

## base::internal::TaskSourceSortKey::TaskSourceSortKey

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 19 · prototype

```
base::internal::TaskSourceSortKey::TaskSourceSortKey(TaskPriority priority,TimeTicks ready_time,uint8_t worker_count=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996920"></a>

## base::internal::TaskSourceSortKey::priority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 23 · function

```
TaskPriority base::internal::TaskSourceSortKey::priority() const
```

AST · строки 23–23

```
23 Возвращает priority_
```

<a id="sym-1996921"></a>

## base::internal::TaskSourceSortKey::worker_count

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 24 · function

```
uint8_t base::internal::TaskSourceSortKey::worker_count() const
```

AST · строки 24–24

```
24 Возвращает worker_count_
```

<a id="sym-1996922"></a>

## base::internal::TaskSourceSortKey::ready_time

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 25 · function

```
TimeTicks base::internal::TaskSourceSortKey::ready_time() const
```

AST · строки 25–25

```
25 Возвращает ready_time_
```

<a id="sym-1996923"></a>

## base::internal::TaskSourceSortKey::operator <

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 28 · prototype

```
bool base::internal::TaskSourceSortKey::operator <(const TaskSourceSortKey & other) const
```

Комментарий исходника

```
Used for a max-heap.
```

<a id="sym-1996924"></a>

## base::internal::TaskSourceSortKey::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 30 · function

```
bool base::internal::TaskSourceSortKey::operator ==(const TaskSourceSortKey & other) const
```

AST · строки 30–34

```
31 Возвращает priority_ == other.priority_ && worker_count_ == other.worker_count_ && ready_time_ == other.ready_time_
```

<a id="sym-1996925"></a>

## base::internal::TaskSourceSortKey::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_source_sort_key.h, строка 35 · function

```
bool base::internal::TaskSourceSortKey::operator !=(const TaskSourceSortKey & other) const
```

AST · строки 35–37

```
36 Возвращает !(other == *this)
```

<a id="sym-1996926"></a>

## base::internal::TaskTracker::TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 55 · prototype

```
base::internal::TaskTracker::TaskTracker()
```

Вхождение вызова · строки 55–55

```
55 В теле другой функции вызывается TaskTracker(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1996927"></a>

## base::internal::TaskTracker::TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 56 · prototype

```
base::internal::TaskTracker::TaskTracker(const TaskTracker &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996928"></a>

## base::internal::TaskTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 57 · prototype

```
TaskTracker & base::internal::TaskTracker::operator =(const TaskTracker &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996929"></a>

## base::internal::TaskTracker::~TaskTracker

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 58 · prototype

```
base::internal::TaskTracker::~TaskTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996930"></a>

## base::internal::TaskTracker::StartShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 63 · prototype

```
void base::internal::TaskTracker::StartShutdown()
```

Комментарий исходника

```
Initiates shutdown. Once this is called, only BLOCK_SHUTDOWN tasks will
start running (doesn't affect tasks that are already running). This can
only be called once.
```

<a id="sym-1996931"></a>

## base::internal::TaskTracker::CompleteShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 72 · prototype

```
void base::internal::TaskTracker::CompleteShutdown()
```

Комментарий исходника

```
Synchronously completes shutdown. StartShutdown() must be called first.
Returns when:
- All SKIP_ON_SHUTDOWN tasks that were already running have completed their
execution.
- All posted BLOCK_SHUTDOWN tasks have completed their execution.
CONTINUE_ON_SHUTDOWN tasks still may be running after Shutdown returns.
This can only be called once.
```

<a id="sym-1996932"></a>

## base::internal::TaskTracker::FlushForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 79 · prototype

```
void base::internal::TaskTracker::FlushForTesting()
```

Комментарий исходника

```
Waits until there are no incomplete task sources. May be called in tests
to validate that a condition is met after all task sources have run.

Does not wait for delayed tasks. Waits for task sources posted from
other threads during the call. Returns immediately when shutdown completes.
```

<a id="sym-1996933"></a>

## base::internal::TaskTracker::FlushAsyncForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 86 · prototype

```
void base::internal::TaskTracker::FlushAsyncForTesting(OnceClosure flush_callback)
```

Комментарий исходника

```
Returns and calls |flush_callback| when there are no incomplete undelayed
tasks. |flush_callback| may be called back on any thread and should not
perform a lot of work. May be used when additional work on the current
thread needs to be performed during a flush. Only one
FlushAsyncForTesting() may be pending at any given time.
```

<a id="sym-1996934"></a>

## base::internal::TaskTracker::SetCanRunPolicy

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 91 · prototype

```
void base::internal::TaskTracker::SetCanRunPolicy(CanRunPolicy can_run_policy)
```

Комментарий исходника

```
Sets the new CanRunPolicy policy, possibly affecting result of
CanRunPriority(). The caller must wake up worker as appropriate so that
tasks that are allowed to run by the new policy can be scheduled.
```

<a id="sym-1996935"></a>

## base::internal::TaskTracker::WillPostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 98 · prototype

```
bool base::internal::TaskTracker::WillPostTask(Task * task,TaskShutdownBehavior shutdown_behavior)
```

Комментарий исходника

```
Informs this TaskTracker that |task| with |shutdown_behavior| is about to
be pushed to a task source (if non-delayed) or be added to the
DelayedTaskManager (if delayed). Returns true if this operation is allowed
(the operation should be performed if-and-only-if it is). This method may
also modify metadata on |task| if desired.
```

<a id="sym-1996936"></a>

## base::internal::TaskTracker::WillPostTaskNow

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 103 · prototype

```
bool base::internal::TaskTracker::WillPostTaskNow(const Task & task,TaskPriority priority)
```

Комментарий исходника

```
Informs this TaskTracker that |task| that is about to be pushed to a task
source with |priority|. Returns true if this operation is allowed (the
operation should be performed if-and-only-if it is).
```

<a id="sym-1996937"></a>

## base::internal::TaskTracker::RegisterTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 108 · prototype

```
RegisteredTaskSource base::internal::TaskTracker::RegisterTaskSource(scoped_refptr<TaskSource> task_source)
```

Комментарий исходника

```
Informs this TaskTracker that |task_source| is about to be queued. Returns
a RegisteredTaskSource that should be queued if-and-only-if it evaluates to
true.
```

<a id="sym-1996938"></a>

## base::internal::TaskTracker::CanRunPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 112 · prototype

```
bool base::internal::TaskTracker::CanRunPriority(TaskPriority priority) const
```

Комментарий исходника

```
Returns true if a task with |priority| can run under to the current policy.
```

<a id="sym-1996939"></a>

## base::internal::TaskTracker::RunAndPopNextTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 120 · prototype

```
RegisteredTaskSource base::internal::TaskTracker::RunAndPopNextTask(RegisteredTaskSource task_source)
```

Комментарий исходника

```
Runs the next task in |task_source| unless the current shutdown state
prevents that. Then, pops the task from |task_source| (even if it didn't
run). Returns |task_source| if non-empty after popping a task from it
(which indicates that it should be reenqueued). WillPostTask() must have
allowed the task in front of |task_source| to be posted before this is
called.
```

<a id="sym-1996940"></a>

## base::internal::TaskTracker::HasShutdownStarted

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 125 · prototype

```
bool base::internal::TaskTracker::HasShutdownStarted() const
```

Комментарий исходника

```
Returns true once shutdown has started (StartShutdown() was called).
Note: sequential consistency with the thread calling StartShutdown() isn't
guaranteed by this call.
```

<a id="sym-1996941"></a>

## base::internal::TaskTracker::IsShutdownComplete

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 129 · prototype

```
bool base::internal::TaskTracker::IsShutdownComplete() const
```

Комментарий исходника

```
Returns true if shutdown has completed (StartShutdown() was called and
no tasks are blocking shutdown).
```

<a id="sym-1996942"></a>

## base::internal::TaskTracker::GetTrackedRef

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 131 · function

```
TrackedRef<TaskTracker> base::internal::TaskTracker::GetTrackedRef()
```

Возвращает результат tracked_ref_factory_.GetTrackedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает tracked_ref_factory_.GetTrackedRef()
```

<a id="sym-1996943"></a>

## base::internal::TaskTracker::HasIncompleteTaskSourcesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 138 · prototype

```
bool base::internal::TaskTracker::HasIncompleteTaskSourcesForTesting() const
```

Комментарий исходника

```
Returns true if there are task sources that haven't completed their
execution (still queued or in progress). If it returns false: the side-
effects of all completed tasks are guaranteed to be visible to the caller.
```

<a id="sym-1996944"></a>

## base::internal::TaskTracker::RunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 146 · prototype

```
void base::internal::TaskTracker::RunTask(Task task,TaskSource * task_source,const TaskTraits & traits)
```

Комментарий исходника

```
Runs and deletes |task|. |task| is deleted in the environment where it
runs. |task_source| is the task source from which |task| was extracted.
|traits| are the traits of |task_source|. An override is expected to call
its parent's implementation but is free to perform extra work before and
after doing so.
```

<a id="sym-1996945"></a>

## base::internal::TaskTracker::BeginCompleteShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 152 · prototype

```
void base::internal::TaskTracker::BeginCompleteShutdown(base::WaitableEvent & shutdown_event)
```

Комментарий исходника

```
Allow a subclass to wait more interactively for any running shutdown tasks
before blocking the thread.
```

<a id="sym-1996946"></a>

## base::internal::TaskTracker::AssertFlushForTestingAllowed

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 156 · function

```
void base::internal::TaskTracker::AssertFlushForTestingAllowed()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1996947"></a>

## base::internal::TaskTracker::PerformShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 162 · prototype

```
void base::internal::TaskTracker::PerformShutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996948"></a>

## base::internal::TaskTracker::BeforeQueueTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 167 · prototype

```
bool base::internal::TaskTracker::BeforeQueueTaskSource(TaskShutdownBehavior shutdown_behavior)
```

Комментарий исходника

```
Called before WillPostTask() informs the tracing system that a task has
been posted. Updates |num_items_blocking_shutdown_| if necessary and
returns true if the current shutdown state allows the task to be posted.
```

<a id="sym-1996949"></a>

## base::internal::TaskTracker::BeforeRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 172 · prototype

```
bool base::internal::TaskTracker::BeforeRunTask(TaskShutdownBehavior shutdown_behavior)
```

Комментарий исходника

```
Called before a task with |effective_shutdown_behavior| is run by
RunTask(). Updates |num_items_blocking_shutdown_| if necessary and returns
true if the current shutdown state allows the task to be run.
```

<a id="sym-1996950"></a>

## base::internal::TaskTracker::AfterRunTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 176 · prototype

```
void base::internal::TaskTracker::AfterRunTask(TaskShutdownBehavior shutdown_behavior)
```

Комментарий исходника

```
Called after a task with |effective_shutdown_behavior| has been run by
RunTask(). Updates |num_items_blocking_shutdown_| if necessary.
```

<a id="sym-1996951"></a>

## base::internal::TaskTracker::UnregisterTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 181 · prototype

```
scoped_refptr<TaskSource> base::internal::TaskTracker::UnregisterTaskSource(scoped_refptr<TaskSource> task_source)
```

Комментарий исходника

```
Informs this TaskTracker that |task_source| won't be reenqueued and returns
the underlying TaskSource. This is called before destroying a valid
RegisteredTaskSource. Updates |num_items_blocking_shutdown_| if necessary.
```

<a id="sym-1996952"></a>

## base::internal::TaskTracker::DecrementNumItemsBlockingShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 185 · prototype

```
void base::internal::TaskTracker::DecrementNumItemsBlockingShutdown()
```

Комментарий исходника

```
Called when an item blocking shutdown finishes after shutdown has started.
```

<a id="sym-1996953"></a>

## base::internal::TaskTracker::DecrementNumIncompleteTaskSources

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 189 · prototype

```
void base::internal::TaskTracker::DecrementNumIncompleteTaskSources()
```

Комментарий исходника

```
Decrements the number of incomplete task sources and signals |flush_cv_|
if it reaches zero.
```

<a id="sym-1996954"></a>

## base::internal::TaskTracker::InvokeFlushCallbacksForTesting

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 192 · prototype

```
void base::internal::TaskTracker::InvokeFlushCallbacksForTesting()
```

Комментарий исходника

```
Invokes all |flush_callbacks_for_testing_| if any in a lock-safe manner.
```

<a id="sym-1996955"></a>

## base::internal::TaskTracker::RunContinueOnShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 195 · prototype

```
void base::internal::TaskTracker::RunContinueOnShutdown(Task & task,const TaskTraits & traits,TaskSource * task_source,const SequenceToken & token)
```

Комментарий исходника

```
Dummy frames to allow identification of shutdown behavior in a stack trace.
```

<a id="sym-1996956"></a>

## base::internal::TaskTracker::RunSkipOnShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 199 · prototype

```
void base::internal::TaskTracker::RunSkipOnShutdown(Task & task,const TaskTraits & traits,TaskSource * task_source,const SequenceToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996957"></a>

## base::internal::TaskTracker::RunBlockShutdown

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 203 · prototype

```
void base::internal::TaskTracker::RunBlockShutdown(Task & task,const TaskTraits & traits,TaskSource * task_source,const SequenceToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996958"></a>

## base::internal::TaskTracker::RunTaskWithShutdownBehavior

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 207 · prototype

```
void base::internal::TaskTracker::RunTaskWithShutdownBehavior(Task & task,const TaskTraits & traits,TaskSource * task_source,const SequenceToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996959"></a>

## base::internal::TaskTracker::RunTaskImpl

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 212 · prototype

```
void NOT_TAIL_CALLED base::internal::TaskTracker::RunTaskImpl(Task & task,const TaskTraits & traits,TaskSource * task_source,const SequenceToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996960"></a>

## base::internal::TaskTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 257 · prototype

```
base::circular_deque<OnceClosure> flush_callbacks_for_testing_ base::internal::TaskTracker::GUARDED_BY(flush_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996961"></a>

## base::internal::TaskTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/task_tracker.h, строка 264 · prototype

```
std::unique_ptr<WaitableEvent> shutdown_event_ base::internal::TaskTracker::GUARDED_BY(shutdown_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Event instantiated when shutdown starts and signaled when shutdown
completes.
```

<a id="sym-1996962"></a>

## base::internal::test::TestTaskFactory::TestTaskFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 46 · prototype

```
base::internal::test::TestTaskFactory::TestTaskFactory(scoped_refptr<TaskRunner> task_runner,TaskSourceExecutionMode execution_mode)
```

Комментарий исходника

```
Constructs a TestTaskFactory that posts tasks to |task_runner|.
|execution_mode| is the TaskSourceExecutionMode of |task_runner|.
```

<a id="sym-1996963"></a>

## base::internal::test::TestTaskFactory::TestTaskFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 49 · prototype

```
base::internal::test::TestTaskFactory::TestTaskFactory(const TestTaskFactory &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996964"></a>

## base::internal::test::TestTaskFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 50 · prototype

```
TestTaskFactory & base::internal::test::TestTaskFactory::operator =(const TestTaskFactory &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996965"></a>

## base::internal::test::TestTaskFactory::~TestTaskFactory

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 51 · prototype

```
base::internal::test::TestTaskFactory::~TestTaskFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996966"></a>

## base::internal::test::TestTaskFactory::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 58 · prototype

```
bool base::internal::test::TestTaskFactory::PostTask(PostNestedTask post_nested_task,OnceClosure after_task_closure)
```

Комментарий исходника

```
Posts a task. The posted task will:
- Post a new task if |post_nested_task| is YES. The nested task won't run
|after_task_closure|.
- Verify conditions in which the task runs (see potential failures above).
- Run |after_task_closure| if it is not null.
```

<a id="sym-1996967"></a>

## base::internal::test::TestTaskFactory::WaitForAllTasksToRun

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 63 · prototype

```
void base::internal::test::TestTaskFactory::WaitForAllTasksToRun() const
```

Комментарий исходника

```
Waits for all tasks posted by PostTask() to start running. It is not
guaranteed that the tasks have completed their execution when this returns.
```

<a id="sym-1996968"></a>

## base::internal::test::TestTaskFactory::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 65 · function

```
const TaskRunner * base::internal::test::TestTaskFactory::task_runner() const
```

Возвращает результат task_runner_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает task_runner_.get()
```

<a id="sym-1996969"></a>

## base::internal::test::TestTaskFactory::RunTaskCallback

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_task_factory.h, строка 68 · prototype

```
void base::internal::test::TestTaskFactory::RunTaskCallback(size_t task_index,PostNestedTask post_nested_task,OnceClosure after_task_closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996970"></a>

## base::internal::test::MockWorkerThreadObserver::MockWorkerThreadObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 37 · prototype

```
base::internal::test::MockWorkerThreadObserver::MockWorkerThreadObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996971"></a>

## base::internal::test::MockWorkerThreadObserver::MockWorkerThreadObserver

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 38 · prototype

```
base::internal::test::MockWorkerThreadObserver::MockWorkerThreadObserver(const MockWorkerThreadObserver &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996972"></a>

## base::internal::test::MockWorkerThreadObserver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 39 · prototype

```
MockWorkerThreadObserver & base::internal::test::MockWorkerThreadObserver::operator =(const MockWorkerThreadObserver &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996973"></a>

## base::internal::test::MockWorkerThreadObserver::AllowCallsOnMainExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 42 · prototype

```
void base::internal::test::MockWorkerThreadObserver::AllowCallsOnMainExit(int num_calls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996974"></a>

## base::internal::test::MockWorkerThreadObserver::WaitCallsOnMainExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 43 · prototype

```
void base::internal::test::MockWorkerThreadObserver::WaitCallsOnMainExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996975"></a>

## base::internal::test::MockWorkerThreadObserver::MOCK_METHOD0

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 46 · prototype

```
base::internal::test::MockWorkerThreadObserver::MOCK_METHOD0(OnWorkerThreadMainEntry,void ())
```

[Одноимённые определения макроса](macros.md#macro-1549)

Комментарий исходника

```
WorkerThreadObserver:
```

<a id="sym-1996976"></a>

## base::internal::test::MockWorkerThreadObserver::OnWorkerThreadMainExit

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 49 · prototype

```
void base::internal::test::MockWorkerThreadObserver::OnWorkerThreadMainExit()
```

Комментарий исходника

```
This doesn't use MOCK_METHOD0 because some tests need to wait for all calls
to happen, which isn't possible with gmock.
```

<a id="sym-1996977"></a>

## base::internal::test::MockWorkerThreadObserver::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 53 · prototype

```
std::unique_ptr<ConditionVariable> on_main_exit_cv_ base::internal::test::MockWorkerThreadObserver::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1996978"></a>

## base::internal::test::MockWorkerThreadObserver::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 54 · prototype

```
int allowed_calls_on_main_exit_ base::internal::test::MockWorkerThreadObserver::GUARDED_BY(lock_)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1996979"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::MockPooledTaskRunnerDelegate

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 59 · prototype

```
base::internal::test::MockPooledTaskRunnerDelegate::MockPooledTaskRunnerDelegate(TrackedRef<TaskTracker> task_tracker,DelayedTaskManager * delayed_task_manager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996980"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::PostTaskWithSequence

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 64 · prototype

```
bool base::internal::test::MockPooledTaskRunnerDelegate::PostTaskWithSequence(Task task,scoped_refptr<Sequence> sequence)
```

Комментарий исходника

```
PooledTaskRunnerDelegate:
```

<a id="sym-1996981"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::EnqueueJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 66 · prototype

```
bool base::internal::test::MockPooledTaskRunnerDelegate::EnqueueJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996982"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::RemoveJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 67 · prototype

```
void base::internal::test::MockPooledTaskRunnerDelegate::RemoveJobTaskSource(scoped_refptr<JobTaskSource> task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996983"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::ShouldYield

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 68 · prototype

```
bool base::internal::test::MockPooledTaskRunnerDelegate::ShouldYield(const TaskSource * task_source)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996984"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::UpdatePriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 69 · prototype

```
void base::internal::test::MockPooledTaskRunnerDelegate::UpdatePriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996985"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::UpdateJobPriority

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 71 · prototype

```
void base::internal::test::MockPooledTaskRunnerDelegate::UpdateJobPriority(scoped_refptr<TaskSource> task_source,TaskPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996986"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::SetThreadGroup

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 74 · prototype

```
void base::internal::test::MockPooledTaskRunnerDelegate::SetThreadGroup(ThreadGroup * thread_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996987"></a>

## base::internal::test::MockPooledTaskRunnerDelegate::PostTaskWithSequenceNow

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 76 · prototype

```
void base::internal::test::MockPooledTaskRunnerDelegate::PostTaskWithSequenceNow(Task task,scoped_refptr<Sequence> sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996988"></a>

## base::internal::test::MockJobTask::MockJobTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 89 · prototype

```
base::internal::test::MockJobTask::MockJobTask(base::RepeatingCallback<void (JobDelegate *)> worker_task,size_t num_tasks_to_run)
```

Комментарий исходника

```
Gives |worker_task| to requesting workers |num_tasks_to_run| times.
```

<a id="sym-1996989"></a>

## base::internal::test::MockJobTask::MockJobTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 93 · prototype

```
base::internal::test::MockJobTask::MockJobTask(base::OnceClosure worker_task)
```

Комментарий исходника

```
Gives |worker_task| to a single requesting worker.
```

<a id="sym-1996990"></a>

## base::internal::test::MockJobTask::MockJobTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 95 · prototype

```
base::internal::test::MockJobTask::MockJobTask(const MockJobTask &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1996991"></a>

## base::internal::test::MockJobTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 96 · prototype

```
MockJobTask & base::internal::test::MockJobTask::operator =(const MockJobTask &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1996992"></a>

## base::internal::test::MockJobTask::SetNumTasksToRun

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 100 · function

```
void base::internal::test::MockJobTask::SetNumTasksToRun(size_t num_tasks_to_run)
```

Выполняет присваивание remaining_num_tasks_to_run_ из num_tasks_to_run. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–102

```
101 Записывает в remaining_num_tasks_to_run_ значение num_tasks_to_run
```

<a id="sym-1996993"></a>

## base::internal::test::MockJobTask::GetMaxConcurrency

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 104 · prototype

```
size_t base::internal::test::MockJobTask::GetMaxConcurrency(size_t worker_count) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1996994"></a>

## base::internal::test::MockJobTask::Run

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 105 · prototype

```
void base::internal::test::MockJobTask::Run(JobDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996995"></a>

## base::internal::test::MockJobTask::GetJobTaskSource

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 107 · prototype

```
scoped_refptr<JobTaskSource> base::internal::test::MockJobTask::GetJobTaskSource(const Location & from_here,const TaskTraits & traits,PooledTaskRunnerDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1996996"></a>

## base::internal::test::MockJobTask::~MockJobTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 115 · prototype

```
base::internal::test::MockJobTask::~MockJobTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1996997"></a>

## base::internal::test::CreateSequenceWithTask

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 133 · prototype

```
scoped_refptr<Sequence> base::internal::test::CreateSequenceWithTask(Task task,const TaskTraits & traits,scoped_refptr<TaskRunner> task_runner=nullptr,TaskSourceExecutionMode execution_mode=TaskSourceExecutionMode::kParallel)
```

Комментарий исходника

```
Creates a Sequence with given |traits| and pushes |task| to it. If a
TaskRunner is associated with |task|, it should be be passed as |task_runner|
along with its |execution_mode|. Returns the created Sequence.
```

<a id="sym-1996998"></a>

## base::internal::test::CreatePooledTaskRunnerWithExecutionMode

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 143 · prototype

```
scoped_refptr<TaskRunner> base::internal::test::CreatePooledTaskRunnerWithExecutionMode(TaskSourceExecutionMode execution_mode,MockPooledTaskRunnerDelegate * mock_pooled_task_runner_delegate,const TaskTraits & traits={})
```

Комментарий исходника

```
Creates a TaskRunner that posts tasks to the thread group owned by
|pooled_task_runner_delegate| with the |execution_mode|.
Caveat: this does not support TaskSourceExecutionMode::kSingleThread.
```

<a id="sym-1996999"></a>

## base::internal::test::CreatePooledTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 148 · prototype

```
scoped_refptr<TaskRunner> base::internal::test::CreatePooledTaskRunner(const TaskTraits & traits,MockPooledTaskRunnerDelegate * mock_pooled_task_runner_delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1997000"></a>

## base::internal::test::CreatePooledSequencedTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/task/thread_pool/test_utils.h, строка 152 · prototype

```
scoped_refptr<SequencedTaskRunner> base::internal::test::CreatePooledSequencedTaskRunner(const TaskTraits & traits,MockPooledTaskRunnerDelegate * mock_pooled_task_runner_delegate)
```

Реализация для этой записи пока не установлена.

