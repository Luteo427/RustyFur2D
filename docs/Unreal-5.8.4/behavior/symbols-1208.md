# Записи 1207001–1208000

[По модулям](README.md) · [Предыдущий том](symbols-1207.md) · [Следующий том](symbols-1209.md)

<a id="sym-1207001"></a>

## FTaskGraphInterface::GetNumWorkerThreads

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 318 · prototype

```
int32 FTaskGraphInterface::GetNumWorkerThreads()
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207002"></a>

## FTaskGraphInterface::GetNumForegroundThreads

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 324 · prototype

```
int32 FTaskGraphInterface::GetNumForegroundThreads()
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207003"></a>

## FTaskGraphInterface::GetNumBackgroundThreads

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 330 · prototype

```
int32 FTaskGraphInterface::GetNumBackgroundThreads()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207004"></a>

## FTaskGraphInterface::IsThreadProcessingTasks

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 333 · prototype

```
bool FTaskGraphInterface::IsThreadProcessingTasks(ENamedThreads::Type ThreadToCheck)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207005"></a>

## FTaskGraphInterface::AttachToThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 341 · prototype

```
void FTaskGraphInterface::AttachToThread(ENamedThreads::Type CurrentThread)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207006"></a>

## FTaskGraphInterface::ProcessThreadUntilIdle

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 347 · prototype

```
uint64 FTaskGraphInterface::ProcessThreadUntilIdle(ENamedThreads::Type CurrentThread)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207007"></a>

## FTaskGraphInterface::ProcessThreadUntilRequestReturn

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 353 · prototype

```
void FTaskGraphInterface::ProcessThreadUntilRequestReturn(ENamedThreads::Type CurrentThread)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207008"></a>

## FTaskGraphInterface::RequestReturn

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 358 · prototype

```
void FTaskGraphInterface::RequestReturn(ENamedThreads::Type CurrentThread)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207009"></a>

## FTaskGraphInterface::WaitUntilTasksComplete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 366 · prototype

```
void FTaskGraphInterface::WaitUntilTasksComplete(const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207010"></a>

## FTaskGraphInterface::ProcessUntilTasksComplete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 399 · prototype

```
bool FTaskGraphInterface::ProcessUntilTasksComplete(const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown,const FProcessTasksUpdateCallback & IdleWorkUpdate={})
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207011"></a>

## FTaskGraphInterface::TriggerEventWhenTasksComplete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 407 · prototype

```
void FTaskGraphInterface::TriggerEventWhenTasksComplete(FEvent * InEvent,const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread,ENamedThreads::Type TriggerThread=ENamedThreads::AnyHiPriThreadHiPriTask)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207012"></a>

## FTaskGraphInterface::WaitUntilTaskCompletes

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 414 · function

```
void FTaskGraphInterface::WaitUntilTaskCompletes(const FGraphEventRef & Task,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

Передаёт управление WaitUntilTasksComplete с аргументами { Task }, CurrentThreadIfKnown. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает WaitUntilTasksComplete({ Task }, CurrentThreadIfKnown)
```

<a id="sym-1207013"></a>

## FTaskGraphInterface::WaitUntilTaskCompletes

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 419 · function

```
void FTaskGraphInterface::WaitUntilTaskCompletes(FGraphEventRef && Task,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

AST · строки 419–422

```
421 Вызывает WaitUntilTasksComplete({ MoveTemp(Task) }, CurrentThreadIfKnown)
```

<a id="sym-1207014"></a>

## FTaskGraphInterface::TriggerEventWhenTaskCompletes

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 430 · function

```
void FTaskGraphInterface::TriggerEventWhenTaskCompletes(FEvent * InEvent,const FGraphEventRef & Task,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread,ENamedThreads::Type TriggerThread=ENamedThreads::AnyHiPriThreadHiPriTask)
```

AST · строки 430–435

```
432 Объявляет — FGraphEventArray Prerequistes;
433 Вызывает Prerequistes.Add(Task)
434 Вызывает TriggerEventWhenTasksComplete(InEvent, Prerequistes, CurrentThreadIfKnown, TriggerThread)
```

<a id="sym-1207015"></a>

## FTaskGraphInterface::FindWork

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 437 · prototype

```
FBaseGraphTask * FTaskGraphInterface::FindWork(ENamedThreads::Type ThreadInNeed)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207016"></a>

## FTaskGraphInterface::StallForTuning

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 439 · prototype

```
void FTaskGraphInterface::StallForTuning(int32 Index,bool Stall)
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207017"></a>

## FTaskGraphInterface::AddShutdownCallback

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 445 · prototype

```
void FTaskGraphInterface::AddShutdownCallback(TFunction<void ()> & Callback)
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207018"></a>

## FTaskGraphInterface::WakeNamedThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 447 · prototype

```
void FTaskGraphInterface::WakeNamedThread(ENamedThreads::Type ThreadToWake)
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1207019"></a>

## FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 453 · prototype

```
void FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes(bool bDoTaskThreads,bool bDoBackgroundThreads,TFunction<void (ENamedThreads::Type CurrentThread)> & Callback)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188665)

Комментарий исходника

```
A (slow) function to call a function on every known thread, both named and workers
@param	Callback - function to call prior to shutting down the taskgraph
```

<a id="sym-1207020"></a>

## FBaseGraphTask::FBaseGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 472 · function

```
FBaseGraphTask::FBaseGraphTask(const FGraphEventArray * InPrerequisites)
```

AST · строки 472–481

```
473 Инициализирует — : FTaskBase(/*InitRefCount=*/ 1, false /* bUnlockPrerequisites */)
475 Если (InPrerequisites != nullptr)
477   Вызывает AddPrerequisites(*InPrerequisites, false /* bLockPrerequisite */)
480 Вызывает UnlockPrerequisites()
```

<a id="sym-1207021"></a>

## FBaseGraphTask::Init

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 483 · function

```
void FBaseGraphTask::Init(const TCHAR * InDebugName,UE::Tasks::ETaskPriority InPriority,UE::Tasks::EExtendedTaskPriority InExtendedPriority,UE::Tasks::ETaskFlags InTaskFlags=UE::Tasks::ETaskFlags::None)
```

Передаёт управление FTaskBase::Init с аргументами InDebugName, InPriority, InExtendedPriority, InTaskFlags. Сам вызов записан как отдельная инструкция.

AST · строки 483–486

```
485 Вызывает FTaskBase::Init(InDebugName, InPriority, InExtendedPriority, InTaskFlags)
```

<a id="sym-1207022"></a>

## FBaseGraphTask::Execute

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 488 · function

```
void FBaseGraphTask::Execute(TArray<FBaseGraphTask * > & NewTasks,ENamedThreads::Type CurrentThread,bool bDeleteOnCompletion)
```

AST · строки 488–495

```
490 Вызывает checkSlow(NewTasks.Num() == 0)
491 Вызывает checkSlow(bDeleteOnCompletion)
492 Вызывает checkSlow(IsNamedThreadTask())
493 Вызывает TryExecuteTask()
494 Вызывает ReleaseInternalReference()
```

<a id="sym-1207023"></a>

## FBaseGraphTask::GetCompletionEvent

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 499 · function

```
FGraphEventRef FBaseGraphTask::GetCompletionEvent()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 499–502

```
501 Возвращает this
```

<a id="sym-1207024"></a>

## FBaseGraphTask::DontCompleteUntil

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 508 · function

```
void FBaseGraphTask::DontCompleteUntil(FGraphEventRef NestedTask)
```

AST · строки 508–524

```
510 Если (!NestedTask)
512   Завершает вызов без значения
515 Если (IsTaskEvent())
517   Вызывает AddPrerequisites(*NestedTask)
519 Иначе
521   Вызывает checkSlow(UE::Tasks::Private::GetCurrentTask() == this)
522   Вызывает AddNested(*NestedTask)
```

<a id="sym-1207025"></a>

## FBaseGraphTask::IsComplete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 527 · function

```
bool FBaseGraphTask::IsComplete() const
```

Возвращает результат IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает IsCompleted()
```

<a id="sym-1207026"></a>

## FBaseGraphTask::CreateGraphEvent

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 533 · prototype

```
FGraphEventRef FBaseGraphTask::CreateGraphEvent()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207051)

Комментарий исходника

```
Create a simple task event that can be used as a prerequisite for other tasks, and then manually triggered with DispatchSubsequents
```

<a id="sym-1207027"></a>

## FBaseGraphTask::IsTaskEvent

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 536 · function

```
bool FBaseGraphTask::IsTaskEvent() const
```

AST · строки 536–539

```
538 Возвращает GetExtendedPriority() == UE::Tasks::EExtendedTaskPriority::TaskEvent
```

<a id="sym-1207028"></a>

## FBaseGraphTask::Unlock

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 545 · function

```
void FBaseGraphTask::Unlock(ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

AST · строки 545–554

```
547 Если (IsTaskEvent())
551   Вызывает AddRef()
553 Вызывает TryLaunch(0)
```

<a id="sym-1207029"></a>

## FBaseGraphTask::DispatchSubsequents

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 557 · function

```
void FBaseGraphTask::DispatchSubsequents(ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

Передаёт управление Unlock с аргументами CurrentThreadIfKnown. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает Unlock(CurrentThreadIfKnown)
```

<a id="sym-1207030"></a>

## FBaseGraphTask::SetDebugName

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 562 · function

```
void FBaseGraphTask::SetDebugName(const TCHAR * InDebugName)
```

AST · строки 562–565

```
563 Пустое тело функции.
```

<a id="sym-1207031"></a>

## FBaseGraphTask::Wait

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 568 · function

```
void FBaseGraphTask::Wait(ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

AST · строки 568–577

```
571 Если (ENamedThreads::GetQueueIndex(CurrentThreadIfKnown) != ENamedThreads::MainQueue)
573   Возвращает FTaskGraphInterface::Get().WaitUntilTaskCompletes(this, CurrentThreadIfKnown)
576 Вызывает FTaskBase::WaitWithNamedThreadsSupport()
```

<a id="sym-1207032"></a>

## FBaseGraphTask::GetThreadToExecuteOn

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 580 · function

```
ENamedThreads::Type FBaseGraphTask::GetThreadToExecuteOn() const
```

AST · строки 580–583

```
582 Возвращает UE::Tasks::Private::TranslatePriority(GetPriority(), GetExtendedPriority())
```

<a id="sym-1207033"></a>

## TGraphTask::FConstructor::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 598 · prototype

```
TGraphTask::FConstructor::UE_NONCOPYABLE(FConstructor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1207034"></a>

## TGraphTask::FConstructor::ConstructAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 605 · function

```
FGraphEventRef TGraphTask::FConstructor::ConstructAndDispatchWhenReady(T &&...Args)
```

AST · строки 605–610

```
607 Объявляет — FGraphEventRef Ref{ ConstructAndHoldImpl(Forward<T>(Args)...) };
608 Вызывает Ref->TryLaunch(sizeof(TGraphTask))
609 Возвращает Ref
```

<a id="sym-1207035"></a>

## TGraphTask::FConstructor::ConstructAndHold

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 617 · function

```
TGraphTask * TGraphTask::FConstructor::ConstructAndHold(T &&...Args)
```

AST · строки 617–622

```
619 Объявляет — TGraphTask* Task = ConstructAndHoldImpl(Forward<T>(Args)...);
620 Вызывает TaskTrace::Created(Task->GetTraceId(), sizeof(*Task))
621 Возвращает Task
```

<a id="sym-1207036"></a>

## TGraphTask::FConstructor::FConstructor

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 624 · function

```
TGraphTask::FConstructor::FConstructor(const FGraphEventArray * InPrerequisites)
```

AST · строки 624–627

```
625 Инициализирует — : Prerequisites(InPrerequisites)
626 Пустое тело функции.
```

<a id="sym-1207037"></a>

## TGraphTask::FConstructor::CGetTaskFlagsProvider::Requires

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 633 · prototype

```
decltype(Task.GetTaskFlags ()) TGraphTask::FConstructor::CGetTaskFlagsProvider::Requires(TaskType & Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207038"></a>

## TGraphTask::FConstructor::ConstructAndHoldImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 639 · function

```
TGraphTask * TGraphTask::FConstructor::ConstructAndHoldImpl(T &&...Args)
```

AST · строки 639–659

```
641 Объявляет — TGraphTask* Task = new TGraphTask(Prerequisites);
642 Объявляет — TTask* TaskObject = new(&Task->TaskStorage) TTask(Forward<T>(Args)...);
644 Объявляет — UE::Tasks::ETaskPriority Pri;
645 Объявляет — UE::Tasks::EExtendedTaskPriority ExtPri;
646 Вызывает UE::Tasks::Private::TranslatePriority(TaskObject->GetDesiredThread(), Pri, ExtPri)
649 Если (TModels_V<CGetTaskFlagsProvider, TTask>)
651   Вызывает Task->Init(Pri, ExtPri, TaskObject->GetTaskFlags())
653 Иначе
655   Вызывает Task->Init(Pri, ExtPri)
658 Возвращает Task
```

<a id="sym-1207039"></a>

## TGraphTask::CreateTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 671 · function

```
FConstructor TGraphTask::CreateTask(const FGraphEventArray * Prerequisites=nullptr,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

Возвращает результат FConstructor с аргументами Prerequisites. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает FConstructor(Prerequisites)
```

<a id="sym-1207040"></a>

## TGraphTask::TGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 677 · function

```
TGraphTask::TGraphTask(const FGraphEventArray * InPrerequisites)
```

AST · строки 677–680

```
678 Инициализирует — : FBaseGraphTask(InPrerequisites)
679 Пустое тело функции.
```

<a id="sym-1207041"></a>

## TGraphTask::Init

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 682 · function

```
void TGraphTask::Init(UE::Tasks::ETaskPriority InPriority,UE::Tasks::EExtendedTaskPriority InExtendedPriority,UE::Tasks::ETaskFlags InTaskFlags=UE::Tasks::ETaskFlags::None)
```

AST · строки 682–685

```
684 Вызывает FBaseGraphTask::Init(TEXT("GraphTask"), InPriority, InExtendedPriority, InTaskFlags)
```

<a id="sym-1207042"></a>

## TGraphTask::CGetStatIdProvider::Requires

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 690 · prototype

```
decltype(Task.GetStatId ()) TGraphTask::CGetStatIdProvider::Requires(TaskType & Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207043"></a>

## TGraphTask::ExecuteTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 695 · function

```
void TGraphTask::ExecuteTask()
```

AST · строки 695–710

```
697 Объявляет — FGraphEventRef GraphEventRef{ this };
698 Объявляет — TTask* TaskObject = TaskStorage.GetTypedPtr();
700 Если (TModels_V<CGetStatIdProvider, TTask>)
702   Вызывает SCOPE_CYCLE_COUNTER_STATID(TaskObject->GetStatId())
703   Вызывает TaskObject->DoTask(TaskObject->GetDesiredThread(), GraphEventRef)
705 Иначе
707   Вызывает TaskObject->DoTask(TaskObject->GetDesiredThread(), GraphEventRef)
709 Вызывает DestructItem(TaskObject)
```

<a id="sym-1207044"></a>

## FGraphEventImpl::FGraphEventImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 720 · function

```
FGraphEventImpl::FGraphEventImpl()
```

AST · строки 720–725

```
721 Инициализирует — : FBaseGraphTask(nullptr)
723 Вызывает TaskTrace::Created(GetTraceId(), sizeof(*this))
724 Вызывает Init(TEXT("GraphEvent"), UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::TaskEvent)
```

<a id="sym-1207045"></a>

## FGraphEventImpl::operator new

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 727 · prototype

```
void * FGraphEventImpl::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207049)

<a id="sym-1207046"></a>

## FGraphEventImpl::operator delete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 728 · prototype

```
void FGraphEventImpl::operator delete(void * Ptr)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207050)

<a id="sym-1207047"></a>

## FGraphEventImpl::ExecuteTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 731 · function

```
void FGraphEventImpl::ExecuteTask()
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает checkNoEntry()
```

<a id="sym-1207048"></a>

## GetGraphEventImplAllocator

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 738 · prototype

```
FGraphEventImplAllocator & GetGraphEventImplAllocator()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188658)

<a id="sym-1207049"></a>

## FGraphEventImpl::operator new

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 740 · function

```
void * FGraphEventImpl::operator new(size_t Size)
```

AST · строки 740–743

```
742 Возвращает GetGraphEventImplAllocator().Allocate()
```

<a id="sym-1207050"></a>

## FGraphEventImpl::operator delete

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 745 · function

```
void FGraphEventImpl::operator delete(void * Ptr)
```

AST · строки 745–748

```
747 Вызывает GetGraphEventImplAllocator().Free(Ptr)
```

<a id="sym-1207051"></a>

## FBaseGraphTask::CreateGraphEvent

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 750 · function

```
FGraphEventRef FBaseGraphTask::CreateGraphEvent()
```

AST · строки 750–754

```
752 Объявляет — FGraphEventImpl* GraphEvent = new FGraphEventImpl;
753 Возвращает FGraphEventRef{ GraphEvent, /*bAddRef = */ false }
```

<a id="sym-1207052"></a>

## WaitForAnyTaskCompleted

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 759 · prototype

```
int32 WaitForAnyTaskCompleted(const FGraphEventArray & GraphEvents,FTimespan Timeout=FTimespan::MaxValue ())
```

[Разбор связанной реализации](symbols-1189.md#sym-1188668)

Комментарий исходника

```
Blocks the current thread until any of the given tasks is completed.
Is slightly more efficient than `AnyTaskCompleted()->Wait()` and supports timeout while `FGraphEvent::Wait()` doesn't.
Returns the index of the first completed task, or `INDEX_NONE` on timeout.
```

<a id="sym-1207053"></a>

## AnyTaskCompleted

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 762 · prototype

```
FGraphEventRef AnyTaskCompleted(const FGraphEventArray & GraphEvents)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188669)

Комментарий исходника

```
Returns a graph event that gets completed as soon as any of the given tasks gets completed
```

<a id="sym-1207054"></a>

## FReturnGraphTask::FReturnGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 775 · function

```
FReturnGraphTask::FReturnGraphTask(ENamedThreads::Type InThreadToReturnFrom)
```

AST · строки 775–779

```
776 Инициализирует — : ThreadToReturnFrom(InThreadToReturnFrom)
778 Вызывает checkThreadGraph(ThreadToReturnFrom != ENamedThreads::AnyThread)
```

<a id="sym-1207055"></a>

## FReturnGraphTask::GetStatId

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 781 · function

```
UE_FORCEINLINE_HINT TStatId FReturnGraphTask::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_FReturnGraphTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–784

```
783 Возвращает GET_STATID(STAT_FReturnGraphTask)
```

<a id="sym-1207056"></a>

## FReturnGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 790 · function

```
ENamedThreads::Type FReturnGraphTask::GetDesiredThread()
```

AST · строки 790–793

```
792 Возвращает ThreadToReturnFrom
```

<a id="sym-1207057"></a>

## FReturnGraphTask::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 795 · function

```
ESubsequentsMode::Type FReturnGraphTask::GetSubsequentsMode()
```

AST · строки 795–795

```
795 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1207058"></a>

## FReturnGraphTask::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 803 · function

```
void FReturnGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 803–807

```
805 Вызывает checkThreadGraph(ENamedThreads::GetThreadIndex(ThreadToReturnFrom) == ENamedThreads::GetThreadIndex(CurrentThread))
806 Вызывает FTaskGraphInterface::Get().RequestReturn(ThreadToReturnFrom)
```

<a id="sym-1207059"></a>

## FCustomStatIDGraphTaskBase::FCustomStatIDGraphTaskBase

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 826 · function

```
FCustomStatIDGraphTaskBase::FCustomStatIDGraphTaskBase(const TStatId & StatId)
```

AST · строки 826–831

```
828 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
829   Записывает в StatID значение StatId
```

<a id="sym-1207060"></a>

## FCustomStatIDGraphTaskBase::GetStatId

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 838 · function

```
TStatId FCustomStatIDGraphTaskBase::GetStatId() const
```

AST · строки 838–845

```
840 Ветка препроцессора — #if STATS|| ENABLE_STATNAMEDEVENTS
841   Возвращает StatID
842   Ветка препроцессора — #else
843     Возвращает TStatId()
```

<a id="sym-1207061"></a>

## FNullGraphTask::FNullGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 866 · function

```
FNullGraphTask::FNullGraphTask(const TStatId & StatId,ENamedThreads::Type InDesiredThread)
```

AST · строки 866–870

```
867 Инициализирует — : FCustomStatIDGraphTaskBase(StatId) , DesiredThread(InDesiredThread)
869 Пустое тело функции.
```

<a id="sym-1207062"></a>

## FNullGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 876 · function

```
ENamedThreads::Type FNullGraphTask::GetDesiredThread()
```

AST · строки 876–879

```
878 Возвращает DesiredThread
```

<a id="sym-1207063"></a>

## FNullGraphTask::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 881 · function

```
ESubsequentsMode::Type FNullGraphTask::GetSubsequentsMode()
```

AST · строки 881–881

```
881 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1207064"></a>

## FNullGraphTask::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 889 · function

```
void FNullGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 889–891

```
890 Пустое тело функции.
```

<a id="sym-1207065"></a>

## FTriggerEventGraphTask::FTriggerEventGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 907 · function

```
FTriggerEventGraphTask::FTriggerEventGraphTask(FEvent * InEvent,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyHiPriThreadHiPriTask)
```

AST · строки 907–912

```
908 Инициализирует — : Event(InEvent) , DesiredThread(InDesiredThread)
911 Вызывает check(Event)
```

<a id="sym-1207066"></a>

## FTriggerEventGraphTask::GetStatId

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 914 · function

```
UE_FORCEINLINE_HINT TStatId FTriggerEventGraphTask::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_FTriggerEventGraphTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает GET_STATID(STAT_FTriggerEventGraphTask)
```

<a id="sym-1207067"></a>

## FTriggerEventGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 919 · function

```
ENamedThreads::Type FTriggerEventGraphTask::GetDesiredThread()
```

AST · строки 919–922

```
921 Возвращает DesiredThread
```

<a id="sym-1207068"></a>

## FTriggerEventGraphTask::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 924 · function

```
ESubsequentsMode::Type FTriggerEventGraphTask::GetSubsequentsMode()
```

AST · строки 924–924

```
924 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1207069"></a>

## FTriggerEventGraphTask::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 926 · function

```
void FTriggerEventGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает Event->Trigger()
```

<a id="sym-1207070"></a>

## FSimpleDelegateGraphTask::DECLARE_DELEGATE

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 940 · prototype

```
FSimpleDelegateGraphTask::DECLARE_DELEGATE(FDelegate)
```

Явное объявление · строки 940–940

```
Объявляет одноадресный делегат. Аргументы объявления — (FDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1207071"></a>

## FSimpleDelegateGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 947 · function

```
ENamedThreads::Type FSimpleDelegateGraphTask::GetDesiredThread()
```

AST · строки 947–950

```
949 Возвращает DesiredThread
```

<a id="sym-1207072"></a>

## FSimpleDelegateGraphTask::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 951 · function

```
ESubsequentsMode::Type FSimpleDelegateGraphTask::GetSubsequentsMode()
```

AST · строки 951–951

```
951 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1207073"></a>

## FSimpleDelegateGraphTask::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 953 · function

```
void FSimpleDelegateGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление TaskDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 953–956

```
955 Вызывает TaskDelegate.ExecuteIfBound()
```

<a id="sym-1207074"></a>

## FSimpleDelegateGraphTask::FSimpleDelegateGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 963 · function

```
FSimpleDelegateGraphTask::FSimpleDelegateGraphTask(const FDelegate & InTaskDeletegate,const TStatId StatId,ENamedThreads::Type InDesiredThread)
```

AST · строки 963–968

```
964 Инициализирует — : FCustomStatIDGraphTaskBase(StatId) , TaskDelegate(InTaskDeletegate) , DesiredThread(InDesiredThread)
967 Пустое тело функции.
```

<a id="sym-1207075"></a>

## FSimpleDelegateGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 978 · function

```
FGraphEventRef FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(const FDelegate & InTaskDeletegate,const TStatId InStatId,const FGraphEventArray * InPrerequisites=NULL,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 978–981

```
980 Возвращает TGraphTask<FSimpleDelegateGraphTask>::CreateTask(InPrerequisites).ConstructAndDispatchWhenReady<const FDelegate&>(InTaskDeletegate, InStatId, InDesiredThread)
```

<a id="sym-1207076"></a>

## FSimpleDelegateGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 990 · function

```
FGraphEventRef FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(const FDelegate & InTaskDeletegate,const TStatId && InStatId,const FGraphEventRef & InPrerequisite,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 990–996

```
992 Объявляет — FGraphEventArray Prerequisites;
993 Вызывает check(InPrerequisite.GetReference())
994 Вызывает Prerequisites.Add(InPrerequisite)
995 Возвращает CreateAndDispatchWhenReady(InTaskDeletegate, InStatId, &Prerequisites, InDesiredThread)
```

<a id="sym-1207077"></a>

## FDelegateGraphTask::DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1003 · prototype

```
FDelegateGraphTask::DECLARE_DELEGATE_TwoParams(FDelegate,ENamedThreads::Type,const FGraphEventRef &)
```

Явное объявление · строки 1003–1003

```
Объявляет одноадресный делегат. Аргументы объявления — (FDelegate,ENamedThreads::Type,const FGraphEventRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1207078"></a>

## FDelegateGraphTask::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1010 · function

```
ENamedThreads::Type FDelegateGraphTask::GetDesiredThread()
```

AST · строки 1010–1013

```
1012 Возвращает DesiredThread
```

<a id="sym-1207079"></a>

## FDelegateGraphTask::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1014 · function

```
ESubsequentsMode::Type FDelegateGraphTask::GetSubsequentsMode()
```

AST · строки 1014–1017

```
1016 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1207080"></a>

## FDelegateGraphTask::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1018 · function

```
void FDelegateGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление TaskDelegate.ExecuteIfBound с аргументами CurrentThread, MyCompletionGraphEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1018–1021

```
1020 Вызывает TaskDelegate.ExecuteIfBound(CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1207081"></a>

## FDelegateGraphTask::FDelegateGraphTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1028 · function

```
FDelegateGraphTask::FDelegateGraphTask(const FDelegate & InTaskDeletegate,const TStatId InStatId,ENamedThreads::Type InDesiredThread)
```

AST · строки 1028–1033

```
1029 Инициализирует — : FCustomStatIDGraphTaskBase(InStatId) , TaskDelegate(InTaskDeletegate) , DesiredThread(InDesiredThread)
1032 Пустое тело функции.
```

<a id="sym-1207082"></a>

## FDelegateGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1044 · function

```
FGraphEventRef FDelegateGraphTask::CreateAndDispatchWhenReady(const FDelegate & InTaskDeletegate,const TStatId InStatId,const FGraphEventArray * InPrerequisites=NULL,ENamedThreads::Type InCurrentThreadIfKnown=ENamedThreads::AnyThread,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1044–1047

```
1046 Возвращает TGraphTask<FDelegateGraphTask>::CreateTask(InPrerequisites, InCurrentThreadIfKnown).ConstructAndDispatchWhenReady<const FDelegate&>(InTaskDeletegate, InStatId, InDesiredThread)
```

<a id="sym-1207083"></a>

## FDelegateGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1057 · function

```
FGraphEventRef FDelegateGraphTask::CreateAndDispatchWhenReady(const FDelegate & InTaskDeletegate,const TStatId InStatId,const FGraphEventRef & InPrerequisite,ENamedThreads::Type InCurrentThreadIfKnown=ENamedThreads::AnyThread,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1057–1063

```
1059 Объявляет — FGraphEventArray Prerequisites;
1060 Вызывает check(InPrerequisite.GetReference())
1061 Вызывает Prerequisites.Add(InPrerequisite)
1062 Возвращает CreateAndDispatchWhenReady(InTaskDeletegate, InStatId, &Prerequisites, InCurrentThreadIfKnown, InDesiredThread)
```

<a id="sym-1207084"></a>

## TFunctionGraphTaskImpl::TFunctionGraphTaskImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1083 · function

```
TFunctionGraphTaskImpl::TFunctionGraphTaskImpl(TUniqueFunction<Signature> && InFunction,TStatId StatId,ENamedThreads::Type InDesiredThread)
```

AST · строки 1083–1087

```
1084 Инициализирует — : FCustomStatIDGraphTaskBase(StatId), Function(MoveTemp(InFunction)), DesiredThread(InDesiredThread)
1087 Пустое тело функции.
```

<a id="sym-1207085"></a>

## TFunctionGraphTaskImpl::GetDesiredThread

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1089 · function

```
ENamedThreads::Type TFunctionGraphTaskImpl::GetDesiredThread() const
```

AST · строки 1089–1092

```
1091 Возвращает DesiredThread
```

<a id="sym-1207086"></a>

## TFunctionGraphTaskImpl::GetSubsequentsMode

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1094 · function

```
ESubsequentsMode::Type TFunctionGraphTaskImpl::GetSubsequentsMode()
```

AST · строки 1094–1097

```
1096 Возвращает SubsequentsMode
```

<a id="sym-1207087"></a>

## TFunctionGraphTaskImpl::DoTask

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1099 · function

```
UE_FORCEINLINE_HINT void TFunctionGraphTaskImpl::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление DoTaskImpl с аргументами Function, CurrentThread, MyCompletionGraphEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1099–1102

```
1101 Вызывает DoTaskImpl(Function, CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1207088"></a>

## TFunctionGraphTaskImpl::DoTaskImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1105 · function

```
UE_FORCEINLINE_HINT void TFunctionGraphTaskImpl::DoTaskImpl(TUniqueFunction<void ()> & Function,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Function без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1105–1109

```
1108 Вызывает Function()
```

<a id="sym-1207089"></a>

## TFunctionGraphTaskImpl::DoTaskImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1111 · function

```
UE_FORCEINLINE_HINT void TFunctionGraphTaskImpl::DoTaskImpl(TUniqueFunction<void (const FGraphEventRef &)> & Function,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Function с аргументами MyCompletionGraphEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1115

```
1114 Вызывает Function(MyCompletionGraphEvent)
```

<a id="sym-1207090"></a>

## TFunctionGraphTaskImpl::DoTaskImpl

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1117 · function

```
UE_FORCEINLINE_HINT void TFunctionGraphTaskImpl::DoTaskImpl(TUniqueFunction<void (ENamedThreads::Type,const FGraphEventRef &)> & Function,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Function с аргументами CurrentThread, MyCompletionGraphEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1117–1121

```
1120 Вызывает Function(CurrentThread, MyCompletionGraphEvent)
```

<a id="sym-1207091"></a>

## FFunctionGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1135 · function

```
FGraphEventRef FFunctionGraphTask::CreateAndDispatchWhenReady(TUniqueFunction<void ()> InFunction,TStatId InStatId=TStatId{},const FGraphEventArray * InPrerequisites=nullptr,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1135–1138

```
1137 Возвращает TGraphTask<TFunctionGraphTaskImpl<void(), ESubsequentsMode::TrackSubsequents>>::CreateTask(InPrerequisites).ConstructAndDispatchWhenReady(MoveTemp(InFunction), InStatId, InDesiredThread)
```

<a id="sym-1207092"></a>

## FFunctionGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1140 · function

```
FGraphEventRef FFunctionGraphTask::CreateAndDispatchWhenReady(TUniqueFunction<void (ENamedThreads::Type,const FGraphEventRef &)> InFunction,TStatId InStatId=TStatId{},const FGraphEventArray * InPrerequisites=nullptr,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1140–1143

```
1142 Возвращает TGraphTask<TFunctionGraphTaskImpl<void(ENamedThreads::Type, const FGraphEventRef&), ESubsequentsMode::TrackSubsequents>>::CreateTask(InPrerequisites).ConstructAndDispatchWhenReady(MoveTemp(InFunction), InStatId, InDesiredThread)
```

<a id="sym-1207093"></a>

## FFunctionGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1153 · function

```
FGraphEventRef FFunctionGraphTask::CreateAndDispatchWhenReady(TUniqueFunction<void ()> InFunction,TStatId InStatId,const FGraphEventRef & InPrerequisite,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1153–1159

```
1155 Объявляет — FGraphEventArray Prerequisites;
1156 Вызывает check(InPrerequisite.GetReference())
1157 Вызывает Prerequisites.Add(InPrerequisite)
1158 Возвращает CreateAndDispatchWhenReady(MoveTemp(InFunction), InStatId, &Prerequisites, InDesiredThread)
```

<a id="sym-1207094"></a>

## FFunctionGraphTask::CreateAndDispatchWhenReady

Source/Runtime/Core/Public/Async/TaskGraphInterfaces.h, строка 1161 · function

```
FGraphEventRef FFunctionGraphTask::CreateAndDispatchWhenReady(TUniqueFunction<void (ENamedThreads::Type,const FGraphEventRef &)> InFunction,TStatId InStatId,const FGraphEventRef & InPrerequisite,ENamedThreads::Type InDesiredThread=ENamedThreads::AnyThread)
```

AST · строки 1161–1167

```
1163 Объявляет — FGraphEventArray Prerequisites;
1164 Вызывает check(InPrerequisite.GetReference())
1165 Вызывает Prerequisites.Add(InPrerequisite)
1166 Возвращает CreateAndDispatchWhenReady(MoveTemp(InFunction), InStatId, &Prerequisites, InDesiredThread)
```

<a id="sym-1207095"></a>

## TaskTrace::GenerateTaskId

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 43 · prototype

```
FId TASK_CORE_API TaskTrace::GenerateTaskId()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207110)

<a id="sym-1207096"></a>

## TaskTrace::Init

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 45 · prototype

```
void TASK_CORE_API TaskTrace::Init()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188673)

<a id="sym-1207097"></a>

## TaskTrace::Created

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 46 · prototype

```
void TASK_CORE_API TaskTrace::Created(FId TaskId,uint64 TaskSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188674)

<a id="sym-1207098"></a>

## TaskTrace::Launched

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 47 · prototype

```
void TASK_CORE_API TaskTrace::Launched(FId TaskId,const TCHAR * DebugName,bool bTracked,ENamedThreads::Type ThreadToExecuteOn,uint64 TaskSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188675)

<a id="sym-1207099"></a>

## TaskTrace::Scheduled

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 48 · prototype

```
void TASK_CORE_API TaskTrace::Scheduled(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188676)

<a id="sym-1207100"></a>

## TaskTrace::SubsequentAdded

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 49 · prototype

```
void TASK_CORE_API TaskTrace::SubsequentAdded(FId TaskId,FId SubsequentId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188677)

<a id="sym-1207101"></a>

## TaskTrace::Started

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 50 · prototype

```
void TASK_CORE_API TaskTrace::Started(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188678)

<a id="sym-1207102"></a>

## TaskTrace::Finished

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 51 · prototype

```
void TASK_CORE_API TaskTrace::Finished(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188679)

<a id="sym-1207103"></a>

## TaskTrace::Completed

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 52 · prototype

```
void TASK_CORE_API TaskTrace::Completed(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188680)

<a id="sym-1207104"></a>

## TaskTrace::Destroyed

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 53 · prototype

```
void TASK_CORE_API TaskTrace::Destroyed(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188681)

<a id="sym-1207105"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 57 · prototype

```
TASK_CORE_API TaskTrace::FWaitingScope::FWaitingScope(const TArray<FId> & Tasks)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188682)

<a id="sym-1207106"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 58 · prototype

```
TASK_CORE_API TaskTrace::FWaitingScope::FWaitingScope(FId TaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188683)

<a id="sym-1207107"></a>

## TaskTrace::FWaitingScope::~FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 59 · prototype

```
TASK_CORE_API TaskTrace::FWaitingScope::~FWaitingScope()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188684)

<a id="sym-1207108"></a>

## TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 64 · prototype

```
TASK_CORE_API TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope(TaskTrace::FId InTaskId)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188685)

<a id="sym-1207109"></a>

## TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 65 · prototype

```
TASK_CORE_API TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188686)

<a id="sym-1207110"></a>

## TaskTrace::GenerateTaskId

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 74 · function

```
FId TaskTrace::GenerateTaskId()
```

AST · строки 74–74

```
74 Возвращает InvalidId
```

<a id="sym-1207111"></a>

## TaskTrace::Init

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 75 · function

```
void TaskTrace::Init()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1207112"></a>

## TaskTrace::Created

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 76 · function

```
void TaskTrace::Created(FId TaskId,uint64 TaskSize)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1207113"></a>

## TaskTrace::Launched

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 77 · function

```
void TaskTrace::Launched(FId TaskId,const TCHAR * DebugName,bool bTracked,ENamedThreads::Type ThreadToExecuteOn,uint64 TaskSize)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1207114"></a>

## TaskTrace::Scheduled

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 78 · function

```
void TaskTrace::Scheduled(FId TaskId)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1207115"></a>

## TaskTrace::SubsequentAdded

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 79 · function

```
void TaskTrace::SubsequentAdded(FId TaskId,FId SubsequentId)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1207116"></a>

## TaskTrace::Started

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 80 · function

```
void TaskTrace::Started(FId TaskId)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1207117"></a>

## TaskTrace::Finished

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 81 · function

```
void TaskTrace::Finished(FId TaskId)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1207118"></a>

## TaskTrace::Completed

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 82 · function

```
void TaskTrace::Completed(FId TaskId)
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1207119"></a>

## TaskTrace::Destroyed

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 83 · function

```
void TaskTrace::Destroyed(FId TaskId)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1207120"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 84 · function

```
TaskTrace::FWaitingScope::FWaitingScope(const TArray<FId> & Tasks)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1207121"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 85 · function

```
TaskTrace::FWaitingScope::FWaitingScope(FId TaskId)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1207122"></a>

## TaskTrace::FWaitingScope::~FWaitingScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 86 · function

```
TaskTrace::FWaitingScope::~FWaitingScope()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1207123"></a>

## TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 87 · function

```
TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope(TaskTrace::FId InTaskId)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1207124"></a>

## TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope

Source/Runtime/Core/Public/Async/TaskTrace.h, строка 88 · function

```
TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1207125"></a>

## UE::FTransactionallySafeMutex::FTransactionallySafeMutex

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 41 · function

```
UE::FTransactionallySafeMutex::FTransactionallySafeMutex()
```

AST · строки 41–43

```
41 Инициализирует — : State(MakeShared<FState>())
42 Пустое тело функции.
```

<a id="sym-1207126"></a>

## UE::FTransactionallySafeMutex::FTransactionallySafeMutex

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 46 · function

```
UE::FTransactionallySafeMutex::FTransactionallySafeMutex(UE::FAcquireLock Tag)
```

AST · строки 46–48

```
46 Инициализирует — : State(MakeShared<FState>(Tag))
47 Пустое тело функции.
```

<a id="sym-1207127"></a>

## UE::FTransactionallySafeMutex::Lock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 50 · function

```
void UE::FTransactionallySafeMutex::Lock()
```

AST · строки 50–65

```
52 Если (AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
54   Вызывает LockTransactionally()
56 Иначе
56   Если (AutoRTFM::IsTransactional())
58     Вызывает InTheClosed<&FTransactionallySafeMutex::LockTransactionally>()
60   Иначе
63     Вызывает State->MutexLock()
```

<a id="sym-1207128"></a>

## UE::FTransactionallySafeMutex::TryLock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 67 · function

```
bool UE::FTransactionallySafeMutex::TryLock()
```

AST · строки 67–82

```
69 Если (AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
71   Возвращает TryLockTransactionally()
73 Иначе
73   Если (AutoRTFM::IsTransactional())
75     Возвращает InTheClosed<&FTransactionallySafeMutex::TryLockTransactionally>()
77   Иначе
80     Возвращает State->Mutex.TryLock()
```

<a id="sym-1207129"></a>

## UE::FTransactionallySafeMutex::Unlock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 84 · function

```
void UE::FTransactionallySafeMutex::Unlock()
```

AST · строки 84–98

```
86 Если (AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
88   Вызывает UnlockTransactionally()
90 Иначе
90   Если (AutoRTFM::IsTransactional())
92     Вызывает InTheClosed<&FTransactionallySafeMutex::UnlockTransactionally>()
94   Иначе
96     Вызывает State->MutexUnlock()
```

<a id="sym-1207130"></a>

## UE::FTransactionallySafeMutex::IsLocked

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 110 · function

```
bool UE::FTransactionallySafeMutex::IsLocked() const
```

Возвращает результат State->MutexIsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает State->MutexIsLocked()
```

<a id="sym-1207131"></a>

## UE::FTransactionallySafeMutex::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 116 · function

```
UE::FTransactionallySafeMutex::UE_NONCOPYABLE(FTransactionallySafeMutex)
```

Границы Ctags с фрагментами · строки 116–128

```
121 Объявляет — bool Result;
122 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([this, &Result] { Result = (this->*Functor)(); });
126 Вызывает check(Status == AutoRTFM::ETransactionStatus::Executing)
127 Возвращает Result
```

<a id="sym-1207132"></a>

## UE::FTransactionallySafeMutex::UE_NONCOPYABLE::__anon19c741eb0102

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 123 · function

```
UE::FTransactionallySafeMutex::UE_NONCOPYABLE::__anon19c741eb0102
```

Лямбда AST с фрагментами · строки 123–125

```
122 Захват лямбды — [this, &Result]
124 Записывает в Result значение (this->*Functor)()
```

<a id="sym-1207133"></a>

## UE::FTransactionallySafeMutex::TryLockTransactionally

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 130 · function

```
bool UE::FTransactionallySafeMutex::TryLockTransactionally()
```

AST · строки 130–167

```
132 Вызывает check(AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
133 Вызывает ensure(State->TransactionalLockCount >= -1 && State->TransactionalLockCount <= 1)
135 Если (State->TransactionalLockCount > 0)
137   Возвращает false
140 Если (State->bTransactionallyLocked)
143   Операция — State->TransactionalLockCount++
144   Возвращает true
147 Если (State->TransactionalLockCount < 0)
151   Операция — State->TransactionalLockCount++
152   Возвращает true
156 Если (!State->MutexTryLock())
158   Возвращает false
164 Операция — State->TransactionalLockCount++
165 Вызывает SetTransactionallyLockedAndRegisterHandlers()
166 Возвращает true
```

<a id="sym-1207134"></a>

## UE::FTransactionallySafeMutex::LockTransactionally

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 171 · function

```
bool UE::FTransactionallySafeMutex::LockTransactionally()
```

AST · строки 171–195

```
173 Вызывает check(AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
174 Вызывает ensure(State->TransactionalLockCount >= -1 && State->TransactionalLockCount <= 0)
176 Операция — State->TransactionalLockCount++
178 Если (State->bTransactionallyLocked)
181   Возвращает true
184 Если (State->TransactionalLockCount == 0)
187   Возвращает true
192 Вызывает State->MutexLock()
193 Вызывает SetTransactionallyLockedAndRegisterHandlers()
194 Возвращает true
```

<a id="sym-1207135"></a>

## UE::FTransactionallySafeMutex::UnlockTransactionally

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 199 · function

```
bool UE::FTransactionallySafeMutex::UnlockTransactionally()
```

AST · строки 199–209

```
201 Вызывает check(AutoRTFM::IsClosed() || AutoRTFM::IsCommittingOrAborting())
202 Вызывает ensure(State->TransactionalLockCount >= 0 && State->TransactionalLockCount <= 1)
204 Операция — State->TransactionalLockCount--
207 Вызывает MaybeRegisterCommitHandler()
208 Возвращает true
```

<a id="sym-1207136"></a>

## UE::FTransactionallySafeMutex::SetTransactionallyLockedAndRegisterHandlers

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 214 · function

```
void UE::FTransactionallySafeMutex::SetTransactionallyLockedAndRegisterHandlers()
```

AST · строки 214–228

```
216 Вызывает ensure(!State->bTransactionallyLocked)
217 Записывает в State->bTransactionallyLocked значение true
219 Вызывает MaybeRegisterCommitHandler()
223 Вызывает AutoRTFM::OnAbort([State = AutoRTFM::TOpenWrapper{this->State}] { State.Object->MutexUnlock(); State.Object->ResetTransactionState(); })
```

<a id="sym-1207137"></a>

## UE::FTransactionallySafeMutex::SetTransactionallyLockedAndRegisterHandlers::__anon19c741eb0202

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 224 · function

```
UE::FTransactionallySafeMutex::SetTransactionallyLockedAndRegisterHandlers::__anon19c741eb0202
```

Лямбда AST · строки 224–227

```
223 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
225 Вызывает State.Object->MutexUnlock()
226 Вызывает State.Object->ResetTransactionState()
```

<a id="sym-1207138"></a>

## UE::FTransactionallySafeMutex::MaybeRegisterCommitHandler

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 232 · function

```
void UE::FTransactionallySafeMutex::MaybeRegisterCommitHandler()
```

AST · строки 232–253

```
234 Если (!State->bRegisteredCommitHandler)
236   Записывает в State->bRegisteredCommitHandler значение true
240   Вызывает AutoRTFM::OnCommit([State = AutoRTFM::TOpenWrapper{this->State}] { // If the transaction's lock count is negative (more unlocks than locks), or the // underlying mutex was locked and then re-balanced to an unlocked state, unlock // the underlying mutex. if (State.Object->TransactionalLockCount < 0 || (State.Object->bTransactionallyLocked && State.Object->TransactionalLockCount == 0)) { State.Object->MutexUnlock(); } State.Object->ResetTransactionState(); })
```

<a id="sym-1207139"></a>

## UE::FTransactionallySafeMutex::MaybeRegisterCommitHandler::__anon19c741eb0302

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 241 · function

```
UE::FTransactionallySafeMutex::MaybeRegisterCommitHandler::__anon19c741eb0302
```

Лямбда AST · строки 241–251

```
240 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
245 Если (State.Object->TransactionalLockCount < 0 || (State.Object->bTransactionallyLocked && State.Object->TransactionalLockCount == 0))
248   Вызывает State.Object->MutexUnlock()
250 Вызывает State.Object->ResetTransactionState()
```

<a id="sym-1207140"></a>

## UE::FTransactionallySafeMutex::FState::FState

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 257 · function

```
UE::FTransactionallySafeMutex::FState::FState()
```

AST · строки 257–257

```
257 Инициализирует — : bTransactionallyLocked(false), bRegisteredCommitHandler(false)
257 Пустое тело функции.
```

<a id="sym-1207141"></a>

## UE::FTransactionallySafeMutex::FState::FState

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 259 · function

```
UE::FTransactionallySafeMutex::FState::FState(UE::FAcquireLock Tag)
```

AST · строки 259–259

```
259 Инициализирует — : Mutex(Tag), bTransactionallyLocked(false), bRegisteredCommitHandler(false)
259 Пустое тело функции.
```

<a id="sym-1207142"></a>

## UE::FTransactionallySafeMutex::FState::~FState

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 262 · function

```
AUTORTFM_DISABLE UE::FTransactionallySafeMutex::FState::~FState()
```

AST · строки 262–267

```
264 Вызывает ensure(TransactionalLockCount == 0)
265 Вызывает ensure(bTransactionallyLocked == false)
266 Вызывает ensure(bRegisteredCommitHandler == false)
```

<a id="sym-1207143"></a>

## UE::FTransactionallySafeMutex::FState::ResetTransactionState

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 270 · function

```
AUTORTFM_DISABLE void UE::FTransactionallySafeMutex::FState::ResetTransactionState()
```

AST · строки 270–275

```
272 Записывает в TransactionalLockCount значение 0
273 Записывает в bTransactionallyLocked значение false
274 Записывает в bRegisteredCommitHandler значение false
```

<a id="sym-1207144"></a>

## UE::FTransactionallySafeMutex::FState::MutexLock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 278 · function

```
AUTORTFM_OPEN void UE::FTransactionallySafeMutex::FState::MutexLock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Mutex.Lock()
```

<a id="sym-1207145"></a>

## UE::FTransactionallySafeMutex::FState::MutexTryLock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 284 · function

```
AUTORTFM_OPEN bool UE::FTransactionallySafeMutex::FState::MutexTryLock()
```

Возвращает результат Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает Mutex.TryLock()
```

<a id="sym-1207146"></a>

## UE::FTransactionallySafeMutex::FState::MutexUnlock

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 290 · function

```
AUTORTFM_OPEN void UE::FTransactionallySafeMutex::FState::MutexUnlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Mutex.Unlock()
```

<a id="sym-1207147"></a>

## UE::FTransactionallySafeMutex::FState::MutexIsLocked

Source/Runtime/Core/Public/Async/TransactionallySafeMutex.h, строка 296 · function

```
AUTORTFM_OPEN bool UE::FTransactionallySafeMutex::FState::MutexIsLocked()
```

Возвращает результат Mutex.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Mutex.IsLocked()
```

<a id="sym-1207148"></a>

## UE::Private::TransactionallySafeMutexPool::Allocate

Source/Runtime/Core/Public/Async/TransactionallySafeMutexPool.h, строка 18 · prototype

```
UE_API void * UE::Private::TransactionallySafeMutexPool::Allocate()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188688)

Комментарий исходника

```
Takes `PooledObjectSize` raw bytes from our mutex pool.
```

<a id="sym-1207149"></a>

## UE::Private::TransactionallySafeMutexPool::New

Source/Runtime/Core/Public/Async/TransactionallySafeMutexPool.h, строка 23 · function

```
requires (sizeof (T)<=PooledObjectSize)UE_REWRITE T * UE::Private::TransactionallySafeMutexPool::New()
```

AST · строки 23–26

```
25 Возвращает new (UE::Private::TransactionallySafeMutexPool::Allocate()) T
```

<a id="sym-1207150"></a>

## UE::Private::TransactionallySafeMutexPool::Free

Source/Runtime/Core/Public/Async/TransactionallySafeMutexPool.h, строка 29 · prototype

```
UE_API void UE::Private::TransactionallySafeMutexPool::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188689)

Комментарий исходника

```
Returns `PooledObjectSize` raw bytes to the mutex pool.
```

<a id="sym-1207151"></a>

## UE::Private::TransactionallySafeMutexPool::Delete

Source/Runtime/Core/Public/Async/TransactionallySafeMutexPool.h, строка 34 · function

```
requires (sizeof (T)<=PooledObjectSize)UE_REWRITE void UE::Private::TransactionallySafeMutexPool::Delete(T * Ptr)
```

AST · строки 34–38

```
36 Вызывает Ptr->~T()
37 Вызывает UE::Private::TransactionallySafeMutexPool::Free(Ptr)
```

<a id="sym-1207152"></a>

## UE::Private::TransactionallySafeMutexPool::GetNumUsed

Source/Runtime/Core/Public/Async/TransactionallySafeMutexPool.h, строка 42 · prototype

```
UE_API int UE::Private::TransactionallySafeMutexPool::GetNumUsed()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188690)

Комментарий исходника

```
Returns the number of objects currently allocated from the pool. Intended for testing.
```

<a id="sym-1207153"></a>

## UE::Private::LockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 24 · prototype

```
M. UE::Private::LockShared(std::forward<ArgsType> (Args)...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207154"></a>

## UE::Private::UnlockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 30 · prototype

```
M. UE::Private::UnlockShared(std::forward<ArgsType> (Args)...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207155"></a>

## UE::TTransactionallySafeMutex::TTransactionallySafeMutex

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 84 · function

```
UE::TTransactionallySafeMutex::TTransactionallySafeMutex()
```

AST · строки 84–86

```
84 Инициализирует — : State(UE::Private::TransactionallySafeMutexPool::New<FState>())
85 Пустое тело функции.
```

<a id="sym-1207156"></a>

## UE::TTransactionallySafeMutex::~TTransactionallySafeMutex

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 88 · function

```
UE::TTransactionallySafeMutex::~TTransactionallySafeMutex()
```

AST · строки 88–97

```
92 Если (State)
94   Вызывает State->ReleaseOnCommit()
95   Записывает в State значение nullptr
```

<a id="sym-1207157"></a>

## UE::TTransactionallySafeMutex::LockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 102 · function

```
requires UE::Private::CAllowsLockShared<LockType,ArgsType &&...> void UE::TTransactionallySafeMutex::LockShared(ArgsType &&...Args)
```

AST · строки 102–114

```
104 Если (!AutoRTFM::IsIdle())
107   Вызывает LockWithinTransaction()
109 Иначе
111   Вызывает State->Mutex.LockShared(std::forward<ArgsType>(Args)...)
112   Вызывает ensure(0 == State->TransactionalLockCount)
```

<a id="sym-1207158"></a>

## UE::TTransactionallySafeMutex::UnlockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 118 · function

```
requires UE::Private::CAllowsUnlockShared<LockType,ArgsType &&...> void UE::TTransactionallySafeMutex::UnlockShared(ArgsType &&...Args)
```

AST · строки 118–130

```
120 Если (!AutoRTFM::IsIdle())
123   Вызывает UnlockWithinTransaction()
125 Иначе
127   Вызывает ensure(0 == State->TransactionalLockCount)
128   Вызывает State->Mutex.UnlockShared(std::forward<ArgsType>(Args)...)
```

<a id="sym-1207159"></a>

## UE::TTransactionallySafeMutex::Lock

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 132 · function

```
void UE::TTransactionallySafeMutex::Lock()
```

AST · строки 132–143

```
134 Если (!AutoRTFM::IsIdle())
136   Вызывает LockWithinTransaction()
138 Иначе
140   Вызывает State->Mutex.Lock()
141   Вызывает ensure(0 == State->TransactionalLockCount)
```

<a id="sym-1207160"></a>

## UE::TTransactionallySafeMutex::Unlock

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 145 · function

```
void UE::TTransactionallySafeMutex::Unlock()
```

AST · строки 145–156

```
147 Если (!AutoRTFM::IsIdle())
149   Вызывает UnlockWithinTransaction()
151 Иначе
153   Вызывает ensure(0 == State->TransactionalLockCount)
154   Вызывает State->Mutex.Unlock()
```

<a id="sym-1207161"></a>

## UE::TTransactionallySafeMutex::TryLock

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 158 · function

```
bool UE::TTransactionallySafeMutex::TryLock()
```

AST · строки 158–167

```
160 Если (!AutoRTFM::IsIdle())
162   Возвращает TryLockWithinTransaction()
165 Вызывает checkSlow(0 == State->TransactionalLockCount)
166 Возвращает State->Mutex.TryLock()
```

<a id="sym-1207162"></a>

## UE::TTransactionallySafeMutex::TryLockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 171 · function

```
requires UE::Private::CAllowsTryLockShared<LockType,ArgsType &&...> bool UE::TTransactionallySafeMutex::TryLockShared(ArgsType &&...Args)
```

AST · строки 171–180

```
173 Если (!AutoRTFM::IsIdle())
175   Возвращает TryLockWithinTransaction()
178 Вызывает checkSlow(0 == State->TransactionalLockCount)
179 Возвращает State->Mutex.TryLockShared(std::forward<ArgsType>(Args)...)
```

<a id="sym-1207163"></a>

## UE::TTransactionallySafeMutex::IsLocked

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 192 · function

```
AUTORTFM_OPEN bool UE::TTransactionallySafeMutex::IsLocked() const
```

Возвращает результат State->Mutex.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–196

```
195 Возвращает State->Mutex.IsLocked()
```

<a id="sym-1207164"></a>

## UE::TTransactionallySafeMutex::IsLockShared

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 208 · function

```
AUTORTFM_OPEN bool UE::TTransactionallySafeMutex::IsLockShared() const
```

Возвращает результат State->Mutex.IsLockShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–212

```
211 Возвращает State->Mutex.IsLockShared()
```

<a id="sym-1207165"></a>

## UE::TTransactionallySafeMutex::UE_NONCOPYABLE

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 215 · function

```
UE::TTransactionallySafeMutex::UE_NONCOPYABLE(TTransactionallySafeMutex)
```

Границы Ctags с фрагментами · строки 215–241

```
219 Если (AutoRTFM::IsClosed())
223   Вызывает State->Acquire()
225   Операция — UE_AUTORTFM_OPEN { State->LockTransactionalLock(); }
230   Вложенное определение — UE_AUTORTFM_ONABORT(State = this->State)
233   Операция — ;
235   Вызывает State->ReleaseOnCommit()
237 Иначе
239   Вызывает State->LockTransactionalLock()
```

<a id="sym-1207166"></a>

## UE::TTransactionallySafeMutex::UnlockWithinTransaction

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 243 · function

```
void UE::TTransactionallySafeMutex::UnlockWithinTransaction()
```

AST · строки 243–261

```
245 Если (AutoRTFM::IsClosed())
249   Вызывает State->Acquire()
251   Вложенное определение — UE_AUTORTFM_ONCOMMIT(State = this->State)
255   Операция — ;
257 Иначе
259   Вызывает State->UnlockTransactionalLock()
```

<a id="sym-1207167"></a>

## UE::TTransactionallySafeMutex::TryLockWithinTransaction

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 263 · function

```
bool UE::TTransactionallySafeMutex::TryLockWithinTransaction()
```

AST с фрагментами · строки 263–299

```
265 Вызывает checkSlow(!AutoRTFM::IsIdle())
270 Объявляет — bool LockTaken = false;
272 Если (State->TransactionalLockCount == 0)
274   Операция — UE_AUTORTFM_OPEN { if (State->Mutex.TryLock()) { LockTaken = true; State->TransactionalLockCount = 1; } }
285   Если (LockTaken)
287     Вызывает State->Acquire()
289     Вложенное определение — UE_AUTORTFM_ONABORT(State = this->State)
292     Операция — ;
294     Вызывает State->ReleaseOnCommit()
298 Возвращает LockTaken
```

<a id="sym-1207168"></a>

## UE::TTransactionallySafeMutex::FState::FState

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 307 · prototype

```
UE::TTransactionallySafeMutex::FState::FState()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207169"></a>

## UE::TTransactionallySafeMutex::FState::~FState

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 308 · function

```
UE::TTransactionallySafeMutex::FState::~FState()
```

AST · строки 308–312

```
310 Вызывает checkSlow(RefCount == 0)
311 Вызывает ensure(0 == TransactionalLockCount)
```

<a id="sym-1207170"></a>

## UE::TTransactionallySafeMutex::FState::LockTransactionalLock

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 314 · function

```
AUTORTFM_DISABLE void UE::TTransactionallySafeMutex::FState::LockTransactionalLock()
```

AST · строки 314–324

```
318 Если (0 == TransactionalLockCount)
320   Вызывает Mutex.Lock()
323 Обновляет TransactionalLockCount операцией += с 1
```

<a id="sym-1207171"></a>

## UE::TTransactionallySafeMutex::FState::UnlockTransactionalLock

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 326 · function

```
AUTORTFM_DISABLE void UE::TTransactionallySafeMutex::FState::UnlockTransactionalLock()
```

AST · строки 326–335

```
328 Вызывает ensure(TransactionalLockCount > 0)
330 Обновляет TransactionalLockCount операцией -= с 1
331 Если (TransactionalLockCount == 0)
333   Вызывает Mutex.Unlock()
```

<a id="sym-1207172"></a>

## UE::TTransactionallySafeMutex::FState::Acquire

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 337 · function

```
AUTORTFM_ENABLE void UE::TTransactionallySafeMutex::FState::Acquire()
```

AST · строки 337–340

```
339 Обновляет RefCount операцией += с 1
```

<a id="sym-1207173"></a>

## UE::TTransactionallySafeMutex::FState::ReleaseOnCommit

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 342 · function

```
AUTORTFM_ENABLE void UE::TTransactionallySafeMutex::FState::ReleaseOnCommit()
```

AST · строки 342–350

```
344 Вызывает checkSlow(RefCount > 0)
346 Вызывает AutoRTFM::OnCommit([this] { ReleaseImmediately(); })
```

<a id="sym-1207174"></a>

## UE::TTransactionallySafeMutex::FState::ReleaseOnCommit::__anon75b7e7c30102

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 347 · function

```
UE::TTransactionallySafeMutex::FState::ReleaseOnCommit::__anon75b7e7c30102
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Вызывает ReleaseImmediately()
```

<a id="sym-1207175"></a>

## UE::TTransactionallySafeMutex::FState::ReleaseImmediately

Source/Runtime/Core/Public/Async/TransactionallySafeRecursiveMutex.h, строка 352 · function

```
AUTORTFM_DISABLE void UE::TTransactionallySafeMutex::FState::ReleaseImmediately()
```

AST · строки 352–361

```
354 Вызывает checkSlow(RefCount > 0)
356 Обновляет RefCount операцией -= с 1
357 Если (RefCount == 0)
359   Вызывает UE::Private::TransactionallySafeMutexPool::Delete(this)
```

<a id="sym-1207176"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/TransactionallySafeSharedRecursiveMutex.h, строка 23 · prototype

```
UE::TSharedLock::TSharedLock(const TSharedLock &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207177"></a>

## UE::TSharedLock::operator =

Source/Runtime/Core/Public/Async/TransactionallySafeSharedRecursiveMutex.h, строка 24 · prototype

```
TSharedLock & UE::TSharedLock::operator =(const TSharedLock &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1207178"></a>

## UE::TSharedLock::TSharedLock

Source/Runtime/Core/Public/Async/TransactionallySafeSharedRecursiveMutex.h, строка 26 · function

```
UE::TSharedLock::TSharedLock(FTransactionallySafeSharedRecursiveMutex & Lock)
```

AST · строки 26–30

```
27 Инициализирует — : Mutex(Lock)
29 Вызывает Mutex.LockShared(Link)
```

<a id="sym-1207179"></a>

## UE::TSharedLock::~TSharedLock

Source/Runtime/Core/Public/Async/TransactionallySafeSharedRecursiveMutex.h, строка 32 · function

```
UE::TSharedLock::~TSharedLock()
```

Передаёт управление Mutex.UnlockShared с аргументами Link. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Mutex.UnlockShared(Link)
```

<a id="sym-1207180"></a>

## UE::TUniqueLock::TUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 22 · prototype

```
UE::TUniqueLock::TUniqueLock(const TUniqueLock &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207181"></a>

## UE::TUniqueLock::operator =

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 23 · prototype

```
TUniqueLock & UE::TUniqueLock::operator =(const TUniqueLock &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1207182"></a>

## UE::TUniqueLock::TUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 25 · function

```
UE::TUniqueLock::TUniqueLock(LockType & Lock)
```

AST · строки 25–29

```
26 Инициализирует — : Mutex(Lock)
28 Вызывает Mutex.Lock()
```

<a id="sym-1207183"></a>

## UE::TUniqueLock::~TUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 31 · function

```
UE::TUniqueLock::~TUniqueLock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Mutex.Unlock()
```

<a id="sym-1207184"></a>

## UE::TDynamicUniqueLock::TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 51 · prototype

```
UE::TDynamicUniqueLock::TDynamicUniqueLock()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207185"></a>

## UE::TDynamicUniqueLock::TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 53 · prototype

```
UE::TDynamicUniqueLock::TDynamicUniqueLock(const TDynamicUniqueLock &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207186"></a>

## UE::TDynamicUniqueLock::operator =

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 54 · prototype

```
TDynamicUniqueLock & UE::TDynamicUniqueLock::operator =(const TDynamicUniqueLock &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1207187"></a>

## UE::TDynamicUniqueLock::TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 57 · function

```
UE::TDynamicUniqueLock::TDynamicUniqueLock(LockType & Lock)
```

AST · строки 57–62

```
58 Инициализирует — : Mutex(&Lock)
60 Вызывает Mutex->Lock()
61 Записывает в bLocked значение true
```

<a id="sym-1207188"></a>

## UE::TDynamicUniqueLock::TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 65 · function

```
UE::TDynamicUniqueLock::TDynamicUniqueLock(LockType & Lock,FDeferLock)
```

AST · строки 65–68

```
66 Инициализирует — : Mutex(&Lock)
67 Пустое тело функции.
```

<a id="sym-1207189"></a>

## UE::TDynamicUniqueLock::TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 71 · function

```
UE::TDynamicUniqueLock::TDynamicUniqueLock(TDynamicUniqueLock && Other)
```

AST · строки 71–77

```
72 Инициализирует — : Mutex(Other.Mutex) , bLocked(Other.bLocked)
75 Записывает в Other.Mutex значение nullptr
76 Записывает в Other.bLocked значение false
```

<a id="sym-1207190"></a>

## UE::TDynamicUniqueLock::operator =

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 80 · function

```
TDynamicUniqueLock & UE::TDynamicUniqueLock::operator =(TDynamicUniqueLock && Other)
```

Границы Ctags · строки 80–91

```
82 Если (bLocked)
84   Вызывает Mutex->Unlock()
86 Записывает в Mutex значение Other.Mutex
87 Записывает в bLocked значение Other.bLocked
88 Записывает в Other.Mutex значение nullptr
89 Записывает в Other.bLocked значение false
90 Возвращает *this
```

<a id="sym-1207191"></a>

## UE::TDynamicUniqueLock::~TDynamicUniqueLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 94 · function

```
UE::TDynamicUniqueLock::~TDynamicUniqueLock()
```

AST · строки 94–100

```
96 Если (bLocked)
98   Вызывает Mutex->Unlock()
```

<a id="sym-1207192"></a>

## UE::TDynamicUniqueLock::Lock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 103 · function

```
void UE::TDynamicUniqueLock::Lock()
```

AST · строки 103–109

```
105 Вызывает check(!bLocked)
106 Вызывает check(Mutex)
107 Вызывает Mutex->Lock()
108 Записывает в bLocked значение true
```

<a id="sym-1207193"></a>

## UE::TDynamicUniqueLock::Unlock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 112 · function

```
void UE::TDynamicUniqueLock::Unlock()
```

AST · строки 112–117

```
114 Вызывает check(bLocked)
115 Записывает в bLocked значение false
116 Вызывает Mutex->Unlock()
```

<a id="sym-1207194"></a>

## UE::TDynamicUniqueLock::OwnsLock

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 120 · function

```
bool UE::TDynamicUniqueLock::OwnsLock() const
```

AST · строки 120–123

```
122 Возвращает bLocked
```

<a id="sym-1207195"></a>

## UE::TDynamicUniqueLock::operator bool

Source/Runtime/Core/Public/Async/UniqueLock.h, строка 126 · function

```
UE::TDynamicUniqueLock::operator bool() const
```

Возвращает результат OwnsLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–129

```
128 Возвращает OwnsLock()
```

<a id="sym-1207196"></a>

## UE::FWordMutex::FWordMutex

Source/Runtime/Core/Public/Async/WordMutex.h, строка 23 · prototype

```
UE::FWordMutex::FWordMutex()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207197"></a>

## UE::FWordMutex::FWordMutex

Source/Runtime/Core/Public/Async/WordMutex.h, строка 25 · prototype

```
UE::FWordMutex::FWordMutex(const FWordMutex &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207198"></a>

## UE::FWordMutex::operator =

Source/Runtime/Core/Public/Async/WordMutex.h, строка 26 · prototype

```
FWordMutex & UE::FWordMutex::operator =(const FWordMutex &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1207199"></a>

## UE::FWordMutex::IsLocked

Source/Runtime/Core/Public/Async/WordMutex.h, строка 28 · function

```
bool UE::FWordMutex::IsLocked() const
```

AST · строки 28–31

```
30 Возвращает !!(State.load(std::memory_order_relaxed) & IsLockedFlag)
```

<a id="sym-1207200"></a>

## UE::FWordMutex::TryLock

Source/Runtime/Core/Public/Async/WordMutex.h, строка 33 · function

```
bool UE::FWordMutex::TryLock()
```

AST · строки 33–37

```
35 Объявляет — UPTRINT Expected = 0;
36 Возвращает State.compare_exchange_strong(Expected, IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1207201"></a>

## UE::FWordMutex::Lock

Source/Runtime/Core/Public/Async/WordMutex.h, строка 39 · function

```
void UE::FWordMutex::Lock()
```

AST · строки 39–48

```
41 Объявляет — UPTRINT Expected = 0;
42 Если (LIKELY(State.compare_exchange_weak(Expected, IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed)))
44   Завершает вызов без значения
47 Вызывает LockSlow()
```

<a id="sym-1207202"></a>

## UE::FWordMutex::Unlock

Source/Runtime/Core/Public/Async/WordMutex.h, строка 50 · function

```
void UE::FWordMutex::Unlock()
```

AST · строки 50–67

```
53 Объявляет — UPTRINT CurrentState = State.fetch_sub(IsLockedFlag, std::memory_order_release);
54 Вызывает checkSlow(CurrentState & IsLockedFlag)
57 Объявляет — const bool bQueueEmpty = !(CurrentState & QueueMask);
59 Объявляет — const bool bQueueLocked = (CurrentState & IsQueueLockedFlag);
61 Если (LIKELY(bQueueEmpty || bQueueLocked))
63   Завершает вызов без значения
66 Вызывает UnlockSlow(CurrentState)
```

<a id="sym-1207203"></a>

## UE::FWordMutex::LockSlow

Source/Runtime/Core/Public/Async/WordMutex.h, строка 70 · prototype

```
UE_API void UE::FWordMutex::LockSlow()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188691)

<a id="sym-1207204"></a>

## UE::FWordMutex::UnlockSlow

Source/Runtime/Core/Public/Async/WordMutex.h, строка 71 · prototype

```
UE_API void UE::FWordMutex::UnlockSlow(UPTRINT CurrentState)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188692)

<a id="sym-1207205"></a>

## Audio::FSimpleWaveReader::FSimpleWaveReader

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 21 · prototype

```
Audio::FSimpleWaveReader::FSimpleWaveReader(TUniquePtr<FArchive> && InOutputStream)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188694)

<a id="sym-1207206"></a>

## Audio::FSimpleWaveReader::~FSimpleWaveReader

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 22 · prototype

```
Audio::FSimpleWaveReader::~FSimpleWaveReader()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188695)

<a id="sym-1207207"></a>

## Audio::FSimpleWaveReader::SeekToFrame

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 24 · prototype

```
void Audio::FSimpleWaveReader::SeekToFrame(uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188696)

<a id="sym-1207208"></a>

## Audio::FSimpleWaveReader::Read

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 27 · prototype

```
bool Audio::FSimpleWaveReader::Read(TArrayView<const float> OutBuffer,int64 & OutNumSamplesRead) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188697)

Комментарий исходника

```
returns true if the end of the file was reached
```

<a id="sym-1207209"></a>

## Audio::FSimpleWaveReader::IsDataValid

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 29 · prototype

```
bool Audio::FSimpleWaveReader::IsDataValid() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188698)

<a id="sym-1207210"></a>

## Audio::FSimpleWaveReader::GetSampleRate

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 31 · prototype

```
uint32 Audio::FSimpleWaveReader::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188699)

<a id="sym-1207211"></a>

## Audio::FSimpleWaveReader::GetNumChannels

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 33 · prototype

```
uint16 Audio::FSimpleWaveReader::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188700)

<a id="sym-1207212"></a>

## Audio::FSimpleWaveReader::GetNumSamples

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 35 · prototype

```
uint32 Audio::FSimpleWaveReader::GetNumSamples() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188701)

<a id="sym-1207213"></a>

## Audio::FSimpleWaveReader::ReadHeader

Source/Runtime/Core/Public/Audio/SimpleWaveReader.h, строка 39 · prototype

```
bool Audio::FSimpleWaveReader::ReadHeader(uint32 & OutSampleRate,uint16 & OutNumChannels,uint32 & OutDataSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188702)

<a id="sym-1207214"></a>

## Audio::FSimpleWaveWriter::FSimpleWaveWriter

Source/Runtime/Core/Public/Audio/SimpleWaveWriter.h, строка 10 · prototype

```
Audio::FSimpleWaveWriter::FSimpleWaveWriter(TUniquePtr<FArchive> && InOutputStream,int32 InSampleRate,int32 InNumChannels,bool bInUpdateHeaderAfterEveryWrite)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188703)

<a id="sym-1207215"></a>

## Audio::FSimpleWaveWriter::~FSimpleWaveWriter

Source/Runtime/Core/Public/Audio/SimpleWaveWriter.h, строка 11 · prototype

```
Audio::FSimpleWaveWriter::~FSimpleWaveWriter()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188704)

<a id="sym-1207216"></a>

## Audio::FSimpleWaveWriter::Write

Source/Runtime/Core/Public/Audio/SimpleWaveWriter.h, строка 13 · prototype

```
void Audio::FSimpleWaveWriter::Write(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188705)

<a id="sym-1207217"></a>

## Audio::FSimpleWaveWriter::WriteHeader

Source/Runtime/Core/Public/Audio/SimpleWaveWriter.h, строка 16 · prototype

```
void Audio::FSimpleWaveWriter::WriteHeader(int32 InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188707)

<a id="sym-1207218"></a>

## Audio::FSimpleWaveWriter::UpdateHeader

Source/Runtime/Core/Public/Audio/SimpleWaveWriter.h, строка 17 · prototype

```
void Audio::FSimpleWaveWriter::UpdateHeader()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188706)

<a id="sym-1207219"></a>

## AutoRTFM::Testing::InterceptExternAPIs

Source/Runtime/Core/Public/AutoRTFM/AutoRTFMTestingUE.h, строка 17 · prototype

```
AUTORTFM_DISABLE void AutoRTFM::Testing::InterceptExternAPIs(TFunction<void (autortfm_extern_api &)> Intercept)
```

Комментарий исходника

```
Calls Intercept to modify the autortfm_extern_api before calling
autortfm_initialize(), so that tests can intercept or customize the extern
APIs.
```

<a id="sym-1207220"></a>

## AutoRTFM::Testing::PrintCallstackOnCrash

Source/Runtime/Core/Public/AutoRTFM/AutoRTFMTestingUE.h, строка 21 · prototype

```
AUTORTFM_DISABLE void AutoRTFM::Testing::PrintCallstackOnCrash()
```

Комментарий исходника

```
Installs a crash handler to print the callstack if the process crashes.
Can only be called once for the process.
```

<a id="sym-1207221"></a>

## AutoRTFM::InitializeForUE

Source/Runtime/Core/Public/AutoRTFM/AutoRTFMUE.h, строка 20 · prototype

```
void AutoRTFM::InitializeForUE(RollbackWriteFn RollbackWrite=nullptr)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207222)

Комментарий исходника

```
Initializes AutoRTFM for use by the Unreal Engine.
RollbackWrite is an optional function pointer used to rollback writes written
with the AutoRTFM::EWriteFlags::CustomRollback flag.
```

<a id="sym-1207222"></a>

## AutoRTFM::InitializeForUE

Source/Runtime/Core/Public/AutoRTFM/AutoRTFMUE.h, строка 24 · function

```
void AutoRTFM::InitializeForUE(RollbackWriteFn RollbackWrite=nullptr)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1207223"></a>

## FClangPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 21 · function

```
int8 FClangPlatformAtomics::InterlockedIncrement(volatile int8 * Value)
```

AST · строки 21–24

```
23 Возвращает __atomic_fetch_add(Value, 1, __ATOMIC_SEQ_CST) + 1
```

<a id="sym-1207224"></a>

## FClangPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 26 · function

```
int16 FClangPlatformAtomics::InterlockedIncrement(volatile int16 * Value)
```

AST · строки 26–29

```
28 Возвращает __atomic_fetch_add(Value, 1, __ATOMIC_SEQ_CST) + 1
```

<a id="sym-1207225"></a>

## FClangPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 31 · function

```
int32 FClangPlatformAtomics::InterlockedIncrement(volatile int32 * Value)
```

AST · строки 31–34

```
33 Возвращает __atomic_fetch_add(Value, 1, __ATOMIC_SEQ_CST) + 1
```

<a id="sym-1207226"></a>

## FClangPlatformAtomics::InterlockedIncrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 36 · function

```
int64 FClangPlatformAtomics::InterlockedIncrement(volatile int64 * Value)
```

AST · строки 36–39

```
38 Возвращает __atomic_fetch_add(Value, 1, __ATOMIC_SEQ_CST) + 1
```

<a id="sym-1207227"></a>

## FClangPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 41 · function

```
int8 FClangPlatformAtomics::InterlockedDecrement(volatile int8 * Value)
```

AST · строки 41–44

```
43 Возвращает __atomic_fetch_sub(Value, 1, __ATOMIC_SEQ_CST) - 1
```

<a id="sym-1207228"></a>

## FClangPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 46 · function

```
int16 FClangPlatformAtomics::InterlockedDecrement(volatile int16 * Value)
```

AST · строки 46–49

```
48 Возвращает __atomic_fetch_sub(Value, 1, __ATOMIC_SEQ_CST) - 1
```

<a id="sym-1207229"></a>

## FClangPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 51 · function

```
int32 FClangPlatformAtomics::InterlockedDecrement(volatile int32 * Value)
```

AST · строки 51–54

```
53 Возвращает __atomic_fetch_sub(Value, 1, __ATOMIC_SEQ_CST) - 1
```

<a id="sym-1207230"></a>

## FClangPlatformAtomics::InterlockedDecrement

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 56 · function

```
int64 FClangPlatformAtomics::InterlockedDecrement(volatile int64 * Value)
```

AST · строки 56–59

```
58 Возвращает __atomic_fetch_sub(Value, 1, __ATOMIC_SEQ_CST) - 1
```

<a id="sym-1207231"></a>

## FClangPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 61 · function

```
int8 FClangPlatformAtomics::InterlockedAdd(volatile int8 * Value,int8 Amount)
```

Возвращает результат __atomic_fetch_add с аргументами Value, Amount, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает __atomic_fetch_add(Value, Amount, __ATOMIC_SEQ_CST)
```

<a id="sym-1207232"></a>

## FClangPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 66 · function

```
int16 FClangPlatformAtomics::InterlockedAdd(volatile int16 * Value,int16 Amount)
```

Возвращает результат __atomic_fetch_add с аргументами Value, Amount, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает __atomic_fetch_add(Value, Amount, __ATOMIC_SEQ_CST)
```

<a id="sym-1207233"></a>

## FClangPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 71 · function

```
int32 FClangPlatformAtomics::InterlockedAdd(volatile int32 * Value,int32 Amount)
```

Возвращает результат __atomic_fetch_add с аргументами Value, Amount, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает __atomic_fetch_add(Value, Amount, __ATOMIC_SEQ_CST)
```

<a id="sym-1207234"></a>

## FClangPlatformAtomics::InterlockedAdd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 76 · function

```
int64 FClangPlatformAtomics::InterlockedAdd(volatile int64 * Value,int64 Amount)
```

Возвращает результат __atomic_fetch_add с аргументами Value, Amount, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает __atomic_fetch_add(Value, Amount, __ATOMIC_SEQ_CST)
```

<a id="sym-1207235"></a>

## FClangPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 81 · function

```
int8 FClangPlatformAtomics::InterlockedExchange(volatile int8 * Value,int8 Exchange)
```

Возвращает результат __atomic_exchange_n с аргументами Value, Exchange, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает __atomic_exchange_n(Value, Exchange, __ATOMIC_SEQ_CST)
```

<a id="sym-1207236"></a>

## FClangPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 86 · function

```
int16 FClangPlatformAtomics::InterlockedExchange(volatile int16 * Value,int16 Exchange)
```

Возвращает результат __atomic_exchange_n с аргументами Value, Exchange, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает __atomic_exchange_n(Value, Exchange, __ATOMIC_SEQ_CST)
```

<a id="sym-1207237"></a>

## FClangPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 91 · function

```
int32 FClangPlatformAtomics::InterlockedExchange(volatile int32 * Value,int32 Exchange)
```

Возвращает результат __atomic_exchange_n с аргументами Value, Exchange, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает __atomic_exchange_n(Value, Exchange, __ATOMIC_SEQ_CST)
```

<a id="sym-1207238"></a>

## FClangPlatformAtomics::InterlockedExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 96 · function

```
int64 FClangPlatformAtomics::InterlockedExchange(volatile int64 * Value,int64 Exchange)
```

Возвращает результат __atomic_exchange_n с аргументами Value, Exchange, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает __atomic_exchange_n(Value, Exchange, __ATOMIC_SEQ_CST)
```

<a id="sym-1207239"></a>

## FClangPlatformAtomics::InterlockedExchangePtr

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 101 · function

```
void * FClangPlatformAtomics::InterlockedExchangePtr(void * volatile * Dest,void * Exchange)
```

Возвращает результат __atomic_exchange_n с аргументами Dest, Exchange, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает __atomic_exchange_n(Dest, Exchange, __ATOMIC_SEQ_CST)
```

<a id="sym-1207240"></a>

## FClangPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 106 · function

```
int8 FClangPlatformAtomics::InterlockedCompareExchange(volatile int8 * Dest,int8 Exchange,int8 Comparand)
```

AST · строки 106–110

```
108 Вызывает __atomic_compare_exchange_n(Dest, &Comparand, Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
109 Возвращает Comparand
```

<a id="sym-1207241"></a>

## FClangPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 112 · function

```
int16 FClangPlatformAtomics::InterlockedCompareExchange(volatile int16 * Dest,int16 Exchange,int16 Comparand)
```

AST · строки 112–116

```
114 Вызывает __atomic_compare_exchange_n(Dest, &Comparand, Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
115 Возвращает Comparand
```

<a id="sym-1207242"></a>

## FClangPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 118 · function

```
int32 FClangPlatformAtomics::InterlockedCompareExchange(volatile int32 * Dest,int32 Exchange,int32 Comparand)
```

AST · строки 118–122

```
120 Вызывает __atomic_compare_exchange_n(Dest, &Comparand, Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
121 Возвращает Comparand
```

<a id="sym-1207243"></a>

## FClangPlatformAtomics::InterlockedCompareExchange

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 124 · function

```
int64 FClangPlatformAtomics::InterlockedCompareExchange(volatile int64 * Dest,int64 Exchange,int64 Comparand)
```

AST · строки 124–128

```
126 Вызывает __atomic_compare_exchange_n(Dest, &Comparand, Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
127 Возвращает Comparand
```

<a id="sym-1207244"></a>

## FClangPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 130 · function

```
int8 FClangPlatformAtomics::InterlockedAnd(volatile int8 * Value,const int8 AndValue)
```

Возвращает результат __atomic_fetch_and с аргументами Value, AndValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает __atomic_fetch_and(Value, AndValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207245"></a>

## FClangPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 135 · function

```
int16 FClangPlatformAtomics::InterlockedAnd(volatile int16 * Value,const int16 AndValue)
```

Возвращает результат __atomic_fetch_and с аргументами Value, AndValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает __atomic_fetch_and(Value, AndValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207246"></a>

## FClangPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 140 · function

```
int32 FClangPlatformAtomics::InterlockedAnd(volatile int32 * Value,const int32 AndValue)
```

Возвращает результат __atomic_fetch_and с аргументами Value, AndValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает __atomic_fetch_and(Value, AndValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207247"></a>

## FClangPlatformAtomics::InterlockedAnd

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 145 · function

```
int64 FClangPlatformAtomics::InterlockedAnd(volatile int64 * Value,const int64 AndValue)
```

Возвращает результат __atomic_fetch_and с аргументами Value, AndValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает __atomic_fetch_and(Value, AndValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207248"></a>

## FClangPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 150 · function

```
int8 FClangPlatformAtomics::InterlockedOr(volatile int8 * Value,const int8 OrValue)
```

Возвращает результат __atomic_fetch_or с аргументами Value, OrValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает __atomic_fetch_or(Value, OrValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207249"></a>

## FClangPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 155 · function

```
int16 FClangPlatformAtomics::InterlockedOr(volatile int16 * Value,const int16 OrValue)
```

Возвращает результат __atomic_fetch_or с аргументами Value, OrValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает __atomic_fetch_or(Value, OrValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207250"></a>

## FClangPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 160 · function

```
int32 FClangPlatformAtomics::InterlockedOr(volatile int32 * Value,const int32 OrValue)
```

Возвращает результат __atomic_fetch_or с аргументами Value, OrValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает __atomic_fetch_or(Value, OrValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207251"></a>

## FClangPlatformAtomics::InterlockedOr

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 165 · function

```
int64 FClangPlatformAtomics::InterlockedOr(volatile int64 * Value,const int64 OrValue)
```

Возвращает результат __atomic_fetch_or с аргументами Value, OrValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает __atomic_fetch_or(Value, OrValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207252"></a>

## FClangPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 170 · function

```
int8 FClangPlatformAtomics::InterlockedXor(volatile int8 * Value,const int8 XorValue)
```

Возвращает результат __atomic_fetch_xor с аргументами Value, XorValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает __atomic_fetch_xor(Value, XorValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207253"></a>

## FClangPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 175 · function

```
int16 FClangPlatformAtomics::InterlockedXor(volatile int16 * Value,const int16 XorValue)
```

Возвращает результат __atomic_fetch_xor с аргументами Value, XorValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает __atomic_fetch_xor(Value, XorValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207254"></a>

## FClangPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 180 · function

```
int32 FClangPlatformAtomics::InterlockedXor(volatile int32 * Value,const int32 XorValue)
```

Возвращает результат __atomic_fetch_xor с аргументами Value, XorValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает __atomic_fetch_xor(Value, XorValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207255"></a>

## FClangPlatformAtomics::InterlockedXor

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 185 · function

```
int64 FClangPlatformAtomics::InterlockedXor(volatile int64 * Value,const int64 XorValue)
```

Возвращает результат __atomic_fetch_xor с аргументами Value, XorValue, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает __atomic_fetch_xor(Value, XorValue, __ATOMIC_SEQ_CST)
```

<a id="sym-1207256"></a>

## FClangPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 190 · function

```
int8 FClangPlatformAtomics::AtomicRead(volatile const int8 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает __atomic_load_n(Src, __ATOMIC_SEQ_CST)
```

<a id="sym-1207257"></a>

## FClangPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 195 · function

```
int16 FClangPlatformAtomics::AtomicRead(volatile const int16 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает __atomic_load_n(Src, __ATOMIC_SEQ_CST)
```

<a id="sym-1207258"></a>

## FClangPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 200 · function

```
int32 FClangPlatformAtomics::AtomicRead(volatile const int32 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает __atomic_load_n(Src, __ATOMIC_SEQ_CST)
```

<a id="sym-1207259"></a>

## FClangPlatformAtomics::AtomicRead

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 205 · function

```
int64 FClangPlatformAtomics::AtomicRead(volatile const int64 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает __atomic_load_n(Src, __ATOMIC_SEQ_CST)
```

<a id="sym-1207260"></a>

## FClangPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 210 · function

```
int8 FClangPlatformAtomics::AtomicRead_Relaxed(volatile const int8 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_RELAXED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает __atomic_load_n(Src, __ATOMIC_RELAXED)
```

<a id="sym-1207261"></a>

## FClangPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 215 · function

```
int16 FClangPlatformAtomics::AtomicRead_Relaxed(volatile const int16 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_RELAXED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает __atomic_load_n(Src, __ATOMIC_RELAXED)
```

<a id="sym-1207262"></a>

## FClangPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 220 · function

```
int32 FClangPlatformAtomics::AtomicRead_Relaxed(volatile const int32 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_RELAXED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает __atomic_load_n(Src, __ATOMIC_RELAXED)
```

<a id="sym-1207263"></a>

## FClangPlatformAtomics::AtomicRead_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 225 · function

```
int64 FClangPlatformAtomics::AtomicRead_Relaxed(volatile const int64 * Src)
```

Возвращает результат __atomic_load_n с аргументами Src, __ATOMIC_RELAXED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает __atomic_load_n(Src, __ATOMIC_RELAXED)
```

<a id="sym-1207264"></a>

## FClangPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 230 · function

```
void FClangPlatformAtomics::AtomicStore(volatile int8 * Src,int8 Val)
```

AST · строки 230–233

```
232 Вызывает __atomic_store_n((volatile int8*)Src, Val, __ATOMIC_SEQ_CST)
```

<a id="sym-1207265"></a>

## FClangPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 235 · function

```
void FClangPlatformAtomics::AtomicStore(volatile int16 * Src,int16 Val)
```

AST · строки 235–238

```
237 Вызывает __atomic_store_n((volatile int16*)Src, Val, __ATOMIC_SEQ_CST)
```

<a id="sym-1207266"></a>

## FClangPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 240 · function

```
void FClangPlatformAtomics::AtomicStore(volatile int32 * Src,int32 Val)
```

AST · строки 240–243

```
242 Вызывает __atomic_store_n((volatile int32*)Src, Val, __ATOMIC_SEQ_CST)
```

<a id="sym-1207267"></a>

## FClangPlatformAtomics::AtomicStore

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 245 · function

```
void FClangPlatformAtomics::AtomicStore(volatile int64 * Src,int64 Val)
```

AST · строки 245–248

```
247 Вызывает __atomic_store_n((volatile int64*)Src, Val, __ATOMIC_SEQ_CST)
```

<a id="sym-1207268"></a>

## FClangPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 250 · function

```
void FClangPlatformAtomics::AtomicStore_Relaxed(volatile int8 * Src,int8 Val)
```

AST · строки 250–253

```
252 Вызывает __atomic_store_n((volatile int8*)Src, Val, __ATOMIC_RELAXED)
```

<a id="sym-1207269"></a>

## FClangPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 255 · function

```
void FClangPlatformAtomics::AtomicStore_Relaxed(volatile int16 * Src,int16 Val)
```

AST · строки 255–258

```
257 Вызывает __atomic_store_n((volatile int16*)Src, Val, __ATOMIC_RELAXED)
```

<a id="sym-1207270"></a>

## FClangPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 260 · function

```
void FClangPlatformAtomics::AtomicStore_Relaxed(volatile int32 * Src,int32 Val)
```

AST · строки 260–263

```
262 Вызывает __atomic_store_n((volatile int32*)Src, Val, __ATOMIC_RELAXED)
```

<a id="sym-1207271"></a>

## FClangPlatformAtomics::AtomicStore_Relaxed

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 265 · function

```
void FClangPlatformAtomics::AtomicStore_Relaxed(volatile int64 * Src,int64 Val)
```

AST · строки 265–268

```
267 Вызывает __atomic_store_n((volatile int64*)Src, Val, __ATOMIC_RELAXED)
```

<a id="sym-1207272"></a>

## FClangPlatformAtomics::InterlockedCompareExchangePointer

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 270 · function

```
void * FClangPlatformAtomics::InterlockedCompareExchangePointer(void * volatile * Dest,void * Exchange,void * Comparand)
```

AST · строки 270–274

```
272 Вызывает __atomic_compare_exchange_n(Dest, &Comparand, Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
273 Возвращает Comparand
```

<a id="sym-1207273"></a>

## FClangPlatformAtomics::InterlockedCompareExchange128

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 287 · function

```
bool FClangPlatformAtomics::InterlockedCompareExchange128(volatile FInt128 * Dest,const FInt128 & Exchange,FInt128 * Comparand)
```

AST · строки 287–290

```
289 Возвращает __atomic_compare_exchange_n((volatile __int128*)Dest, (__int128*)Comparand, *(__int128*)&Exchange, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST)
```

<a id="sym-1207274"></a>

## FClangPlatformAtomics::AtomicRead128

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 292 · function

```
void FClangPlatformAtomics::AtomicRead128(const FInt128 * Src,FInt128 * OutResult)
```

Передаёт управление __atomic_load с аргументами Src, OutResult, __ATOMIC_SEQ_CST. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает __atomic_load(Src, OutResult, __ATOMIC_SEQ_CST)
```

<a id="sym-1207275"></a>

## FClangPlatformAtomics::CanUseCompareExchange128

Source/Runtime/Core/Public/Clang/ClangPlatformAtomics.h, строка 298 · function

```
bool FClangPlatformAtomics::CanUseCompareExchange128()
```

AST · строки 298–301

```
300 Возвращает !!PLATFORM_HAS_128BIT_ATOMICS
```

<a id="sym-1207276"></a>

## CA_AssumeNoReturn

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 48 · prototype

```
void CA_AssumeNoReturn()
```

Комментарий исходника

```
A fake function marked with noreturn that acts as a marker for CA_ASSUME to ensure the
static analyzer doesn't take an analysis path that is assumed not to be navigable.
```

<a id="sym-1207277"></a>

## AnnotateHappensBefore

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 163 · prototype

```
ANNOTATE_FUNC_ATTRIBUTES void AnnotateHappensBefore(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207278"></a>

## AnnotateHappensAfter

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 164 · prototype

```
ANNOTATE_FUNC_ATTRIBUTES void AnnotateHappensAfter(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207279"></a>

## TTSANSafeValue::TTSANSafeValue

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 188 · prototype

```
TTSANSafeValue::TTSANSafeValue()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207280"></a>

## TTSANSafeValue::TTSANSafeValue

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 189 · function

```
TTSANSafeValue::TTSANSafeValue(T InValue)
```

AST · строки 189–189

```
189 Инициализирует — : Value(InValue)
189 Пустое тело функции.
```

<a id="sym-1207281"></a>

## TTSANSafeValue::operator T

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 190 · function

```
TTSANSafeValue::operator T() const
```

Возвращает результат Value.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–190

```
190 Возвращает Value.load(std::memory_order_relaxed)
```

<a id="sym-1207282"></a>

## TTSANSafeValue::operator =

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 191 · function

```
void TTSANSafeValue::operator =(T InValue)
```

Передаёт управление Value.store с аргументами InValue, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает Value.store(InValue, std::memory_order_relaxed)
```

<a id="sym-1207283"></a>

## TTSANSafeValue::operator ++

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 192 · function

```
T TTSANSafeValue::operator ++()
```

AST · строки 192–192

```
192 Возвращает Value.fetch_add(1, std::memory_order_relaxed) + 1
```

<a id="sym-1207284"></a>

## TTSANSafeValue::operator ++

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 193 · function

```
T TTSANSafeValue::operator ++(int)
```

Возвращает результат Value.fetch_add с аргументами 1, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает Value.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1207285"></a>

## TTSANSafeValue::operator --

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 194 · function

```
T TTSANSafeValue::operator --()
```

AST · строки 194–194

```
194 Возвращает Value.fetch_sub(1, std::memory_order_relaxed) - 1
```

<a id="sym-1207286"></a>

## TTSANSafeValue::operator --

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 195 · function

```
T TTSANSafeValue::operator --(int)
```

Возвращает результат Value.fetch_sub с аргументами 1, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает Value.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1207287"></a>

## TTSANSafeValue::operator ->

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 197 · function

```
T TTSANSafeValue::operator ->()
```

Возвращает результат Value.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает Value.load(std::memory_order_relaxed)
```

<a id="sym-1207288"></a>

## TTSANSafeValue::TTSANSafeValue

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 199 · function

```
TTSANSafeValue::TTSANSafeValue(const TTSANSafeValue & Other)
```

AST · строки 199–202

```
201 Вызывает Value.store((T)Other, std::memory_order_relaxed)
```

<a id="sym-1207289"></a>

## TTSANSafeValue::operator =

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 204 · function

```
TTSANSafeValue & TTSANSafeValue::operator =(const TTSANSafeValue & Other)
```

Границы Ctags · строки 204–208

```
206 Вызывает Value.store((T)Other, std::memory_order_relaxed)
207 Возвращает *this
```

<a id="sym-1207290"></a>

## TTSANSafeValue::operator +=

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 211 · function

```
T TTSANSafeValue::operator +=(OtherType InValue)
```

AST · строки 211–211

```
211 Возвращает Value.fetch_add(InValue, std::memory_order_relaxed) + InValue
```

<a id="sym-1207291"></a>

## TTSANSafeValue::operator -=

Source/Runtime/Core/Public/Clang/ClangPlatformCodeAnalysis.h, строка 214 · function

```
T TTSANSafeValue::operator -=(OtherType InValue)
```

AST · строки 214–214

```
214 Возвращает Value.fetch_sub(InValue, std::memory_order_relaxed) - InValue
```

<a id="sym-1207292"></a>

## FClangPlatformMath::CountLeadingZeros8

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 28 · function

```
UE_FORCEINLINE_HINT uint8 FClangPlatformMath::CountLeadingZeros8(uint8 Value)
```

AST · строки 28–31

```
30 Возвращает uint8(__builtin_clz((uint32(Value) << 1) | 1) - 23)
```

<a id="sym-1207293"></a>

## FClangPlatformMath::CountLeadingZeros

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 40 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::CountLeadingZeros(uint32 Value)
```

AST · строки 40–43

```
42 Возвращает __builtin_clzll((uint64(Value) << 1) | 1) - 31
```

<a id="sym-1207294"></a>

## FClangPlatformMath::CountLeadingZeros64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 52 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::CountLeadingZeros64(uint64 Value)
```

AST · строки 52–60

```
54 Если (Value == 0)
56   Возвращает 64
59 Возвращает __builtin_clzll(Value)
```

<a id="sym-1207295"></a>

## FClangPlatformMath::CountTrailingZeros

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 69 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::CountTrailingZeros(uint32 Value)
```

AST · строки 69–77

```
71 Если (Value == 0)
73   Возвращает 32
76 Возвращает (uint32)__builtin_ctz(Value)
```

<a id="sym-1207296"></a>

## FClangPlatformMath::CountTrailingZeros64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 86 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::CountTrailingZeros64(uint64 Value)
```

AST · строки 86–94

```
88 Если (Value == 0)
90   Возвращает 64
93 Возвращает (uint64)__builtin_ctzll(Value)
```

<a id="sym-1207297"></a>

## FClangPlatformMath::FloorLog2

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 96 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::FloorLog2(uint32 Value)
```

AST · строки 96–99

```
98 Возвращает 31 - __builtin_clz(Value | 1)
```

<a id="sym-1207298"></a>

## FClangPlatformMath::FloorLog2NonZero

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 101 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::FloorLog2NonZero(uint32 Value)
```

AST · строки 101–104

```
103 Возвращает 31 - __builtin_clz(Value)
```

<a id="sym-1207299"></a>

## FClangPlatformMath::FloorLog2_64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 106 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::FloorLog2_64(uint64 Value)
```

AST · строки 106–109

```
108 Возвращает 63 - __builtin_clzll(Value | 1)
```

<a id="sym-1207300"></a>

## FClangPlatformMath::FloorLog2NonZero_64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 111 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::FloorLog2NonZero_64(uint64 Value)
```

AST · строки 111–114

```
113 Возвращает 63 - __builtin_clzll(Value)
```

<a id="sym-1207301"></a>

## FClangPlatformMath::CeilLogTwo

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 116 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::CeilLogTwo(uint32 Arg)
```

AST · строки 116–121

```
119 Записывает в Arg значение Arg ? Arg : 1
120 Возвращает 32 - CountLeadingZeros(Arg - 1)
```

<a id="sym-1207302"></a>

## FClangPlatformMath::CeilLogTwo64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 123 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::CeilLogTwo64(uint64 Arg)
```

AST · строки 123–128

```
126 Записывает в Arg значение Arg ? Arg : 1
127 Возвращает 64 - CountLeadingZeros64(Arg - 1)
```

<a id="sym-1207303"></a>

## FClangPlatformMath::RoundUpToPowerOfTwo

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 130 · function

```
UE_FORCEINLINE_HINT uint32 FClangPlatformMath::RoundUpToPowerOfTwo(uint32 Arg)
```

AST · строки 130–133

```
132 Возвращает uint32(1) << CeilLogTwo(Arg)
```

<a id="sym-1207304"></a>

## FClangPlatformMath::RoundUpToPowerOfTwo64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 135 · function

```
UE_FORCEINLINE_HINT uint64 FClangPlatformMath::RoundUpToPowerOfTwo64(uint64 Arg)
```

AST · строки 135–138

```
137 Возвращает uint64(1) << CeilLogTwo64(Arg)
```

<a id="sym-1207305"></a>

## FClangPlatformMath::CountBits

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 140 · function

```
UE_FORCEINLINE_HINT int32 FClangPlatformMath::CountBits(uint32 Bits)
```

Возвращает результат __builtin_popcount с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает __builtin_popcount(Bits)
```

<a id="sym-1207306"></a>

## FClangPlatformMath::CountBits64

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 145 · function

```
UE_FORCEINLINE_HINT int32 FClangPlatformMath::CountBits64(uint64 Bits)
```

Возвращает результат __builtin_popcountll с аргументами Bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает __builtin_popcountll(Bits)
```

<a id="sym-1207307"></a>

## FClangPlatformMath::CountBits

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 152 · function

```
requires (sizeof (T)>4)UE_REWRITE int32 FClangPlatformMath::CountBits(T Bits)
```

AST · строки 152–156

```
154 Вызывает UE_STATIC_DEPRECATE(5.8, sizeof(T) > 4, "CountBits for 64-bit values has been deprecated, please use CountBits64 instead.")
155 Возвращает CountBits64(Bits)
```

<a id="sym-1207308"></a>

## FClangPlatformMath::AddAndCheckForOverflow

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 164 · function

```
UE_FORCEINLINE_HINT bool FClangPlatformMath::AddAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 164–167

```
166 Возвращает !__builtin_add_overflow(A, B, &OutResult)
```

<a id="sym-1207309"></a>

## FClangPlatformMath::SubtractAndCheckForOverflow

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 175 · function

```
UE_FORCEINLINE_HINT bool FClangPlatformMath::SubtractAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 175–178

```
177 Возвращает !__builtin_sub_overflow(A, B, &OutResult)
```

<a id="sym-1207310"></a>

## FClangPlatformMath::MultiplyAndCheckForOverflow

Source/Runtime/Core/Public/Clang/ClangPlatformMath.h, строка 186 · function

```
UE_FORCEINLINE_HINT bool FClangPlatformMath::MultiplyAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 186–189

```
188 Возвращает !__builtin_mul_overflow(A, B, &OutResult)
```

<a id="sym-1207311"></a>

## UE::Color::xyYToXYZ

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 23 · function

```
FVector3d UE::Color::xyYToXYZ(const FVector3d & xyY)
```

AST · строки 23–32

```
25 Объявляет — double Divisor = FMath::Max(xyY[1], 1e-10);
27 Возвращает FVector3d( xyY[0] * xyY[2] / Divisor, xyY[2], (1.0 - xyY[0] - xyY[1]) * xyY[2] / Divisor )
```

<a id="sym-1207312"></a>

## UE::Color::XYZToxyY

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 39 · function

```
FVector3d UE::Color::XYZToxyY(const FVector3d & XYZ)
```

AST · строки 39–52

```
41 Объявляет — double Divisor = XYZ[0] + XYZ[1] + XYZ[2];
42 Если (Divisor == 0.0)
44   Записывает в Divisor значение 1e-10
47 Возвращает FVector3d( XYZ[0] / Divisor, XYZ[1] / Divisor, XYZ[1] )
```

<a id="sym-1207313"></a>

## UE::Color::Transpose

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 60 · function

```
UE::Math::TMatrix<T> UE::Color::Transpose(const FMatrix44d & Transform)
```

AST · строки 60–70

```
62 Если (std::is_same_v<T, double>)
64   Возвращает Transform.GetTransposed()
66 Иначе
68   Возвращает UE::Math::TMatrix<T>(Transform).GetTransposed()
```

<a id="sym-1207314"></a>

## UE::Color::GetWhitePoint

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 78 · function

```
FVector2d UE::Color::GetWhitePoint(EWhitePoint InWhitePoint)
```

AST · строки 78–93

```
80 Выбор ветви — switch (InWhitePoint)
82   Ветка UE::Color::EWhitePoint::CIE1931_D65
83     Возвращает FVector2d(0.3127, 0.3290)
84   Ветка UE::Color::EWhitePoint::ACES_D60
85     Возвращает FVector2d(0.32168, 0.33767)
86   Ветка UE::Color::EWhitePoint::DCI_CalibrationWhite
87     Возвращает FVector2d(0.314, 0.351)
89   Ветка default
90     Вызывает checkNoEntry()
91     Возвращает FVector2d()
```

<a id="sym-1207315"></a>

## UE::Color::FColorSpace::GetWorking

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 105 · prototype

```
const FColorSpace & UE::Color::FColorSpace::GetWorking()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188739)

Комментарий исходника

```
Get the global engine working color space (as a singleton).

@return FColorSpace working color space
```

<a id="sym-1207316"></a>

## UE::Color::FColorSpace::SetWorking

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 112 · prototype

```
void UE::Color::FColorSpace::SetWorking(FColorSpace ColorSpace)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188740)

Комментарий исходника

```
Set the global engine working color space (as a singleton).

@param ColorSpace working color space
```

<a id="sym-1207317"></a>

## UE::Color::FColorSpace::GetSRGB

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 119 · prototype

```
const FColorSpace & UE::Color::FColorSpace::GetSRGB()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188741)

Комментарий исходника

```
Get a (statically cached) sRGB color space.

@return FColorSpace sRGB color space
```

<a id="sym-1207318"></a>

## UE::Color::FColorSpace::GetRec2020

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 126 · prototype

```
const FColorSpace & UE::Color::FColorSpace::GetRec2020()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188742)

Комментарий исходника

```
Get a (statically cached) Rec2020 color space.

@return FColorSpace Rec2020 color space
```

<a id="sym-1207319"></a>

## UE::Color::FColorSpace::GetP3D65

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 133 · prototype

```
const FColorSpace & UE::Color::FColorSpace::GetP3D65()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188743)

Комментарий исходника

```
Get a (statically cached) P3-D65 color space.

@return FColorSpace P3-D65 color space
```

<a id="sym-1207320"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 136 · function

```
UE::Color::FColorSpace::FColorSpace()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1207321"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 146 · prototype

```
UE::Color::FColorSpace::FColorSpace(const FVector2d & InRed,const FVector2d & InGreen,const FVector2d & InBlue,const FVector2d & InWhite)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188745)

Комментарий исходника

```
Constructor

@param InRed Chromaticity 2D coordinates for the red color.
@param InGreen Chromaticity 2D coordinates for the green color.
@param InBlue Chromaticity 2D coordinates for the blue color.
@param InWhite Chromaticity 2D coordinates for the white point.
```

<a id="sym-1207322"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 153 · prototype

```
UE::Color::FColorSpace::FColorSpace(UE::Color::EColorSpace ColorSpaceType)
```

Комментарий исходника

```
Constructor

@param ColorSpaceType Color space type.
```

<a id="sym-1207323"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 155 · prototype

```
UE::Color::FColorSpace::FColorSpace(FColorSpace &&)
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207324"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 156 · prototype

```
UE::Color::FColorSpace::FColorSpace(const FColorSpace &)
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207325"></a>

## UE::Color::FColorSpace::operator =

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 157 · prototype

```
FColorSpace & UE::Color::FColorSpace::operator =(FColorSpace &&)
```

Явное объявление · строки 157–157

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1207326"></a>

## UE::Color::FColorSpace::operator =

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 158 · prototype

```
FColorSpace & UE::Color::FColorSpace::operator =(const FColorSpace &)
```

Явное объявление · строки 158–158

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1207327"></a>

## UE::Color::FColorSpace::MakeChromaticities

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 165 · prototype

```
TStaticArray<FVector2d,4> UE::Color::FColorSpace::MakeChromaticities(UE::Color::EColorSpace ColorSpaceType)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188747)

Комментарий исходника

```
Make the chromaticities of the color space type.

@return TStaticArray of four chromaticities
```

<a id="sym-1207328"></a>

## UE::Color::FColorSpace::GetChromaticities

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 176 · function

```
void UE::Color::FColorSpace::GetChromaticities(UE::Math::TVector2<T> & OutRed,UE::Math::TVector2<T> & OutGreen,UE::Math::TVector2<T> & OutBlue,UE::Math::TVector2<T> & OutWhite) const
```

AST · строки 176–182

```
178 Записывает в OutRed значение Chromaticities[0]
179 Записывает в OutGreen значение Chromaticities[1]
180 Записывает в OutBlue значение Chromaticities[2]
181 Записывает в OutWhite значение Chromaticities[3]
```

<a id="sym-1207329"></a>

## UE::Color::FColorSpace::GetRedChromaticity

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 189 · function

```
const FVector2d & UE::Color::FColorSpace::GetRedChromaticity() const
```

Возвращает результат индексирования Chromaticities значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Chromaticities.

Границы Ctags · строки 189–192

```
191 Возвращает Chromaticities[0]
```

<a id="sym-1207330"></a>

## UE::Color::FColorSpace::GetGreenChromaticity

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 199 · function

```
const FVector2d & UE::Color::FColorSpace::GetGreenChromaticity() const
```

Возвращает результат индексирования Chromaticities значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Chromaticities.

Границы Ctags · строки 199–202

```
201 Возвращает Chromaticities[1]
```

<a id="sym-1207331"></a>

## UE::Color::FColorSpace::GetBlueChromaticity

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 209 · function

```
const FVector2d & UE::Color::FColorSpace::GetBlueChromaticity() const
```

Возвращает результат индексирования Chromaticities значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Chromaticities.

Границы Ctags · строки 209–212

```
211 Возвращает Chromaticities[2]
```

<a id="sym-1207332"></a>

## UE::Color::FColorSpace::GetWhiteChromaticity

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 219 · function

```
const FVector2d & UE::Color::FColorSpace::GetWhiteChromaticity() const
```

Возвращает результат индексирования Chromaticities значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа Chromaticities.

Границы Ctags · строки 219–222

```
221 Возвращает Chromaticities[3]
```

<a id="sym-1207333"></a>

## UE::Color::FColorSpace::GetRgbToXYZ

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 229 · function

```
const FMatrix44d & UE::Color::FColorSpace::GetRgbToXYZ() const
```

Границы Ctags · строки 229–232

```
231 Возвращает RgbToXYZ
```

<a id="sym-1207334"></a>

## UE::Color::FColorSpace::GetXYZToRgb

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 239 · function

```
const FMatrix44d & UE::Color::FColorSpace::GetXYZToRgb() const
```

Границы Ctags · строки 239–242

```
241 Возвращает XYZToRgb
```

<a id="sym-1207335"></a>

## UE::Color::FColorSpace::operator ==

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 250 · function

```
bool UE::Color::FColorSpace::operator ==(const FColorSpace & ColorSpace) const
```

Результат определяет оператор == для левого операнда Chromaticities и правого операнда ColorSpace.Chromaticities.

AST · строки 250–253

```
252 Возвращает Chromaticities == ColorSpace.Chromaticities
```

<a id="sym-1207336"></a>

## UE::Color::FColorSpace::operator !=

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 261 · function

```
bool UE::Color::FColorSpace::operator !=(const FColorSpace & ColorSpace) const
```

Результат определяет оператор != для левого операнда Chromaticities и правого операнда ColorSpace.Chromaticities.

AST · строки 261–264

```
263 Возвращает Chromaticities != ColorSpace.Chromaticities
```

<a id="sym-1207337"></a>

## UE::Color::FColorSpace::Equals

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 273 · prototype

```
bool UE::Color::FColorSpace::Equals(const FColorSpace & ColorSpace,double Tolerance=1.e-7) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188749)

Комментарий исходника

```
Check against another color space for equality, within specified error limits.

@param ColorSpace The color space to check against.
@param Tolerance Error tolerance.
@return true if the color spaces are equal within tolerance limits, false otherwise.
```

<a id="sym-1207338"></a>

## UE::Color::FColorSpace::Equals

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 283 · prototype

```
bool UE::Color::FColorSpace::Equals(const TStaticArray<FVector2d,4> & InChromaticities,double Tolerance=1.e-7) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188750)

Комментарий исходника

```
Check against color space chromaticities for equality, within specified error limits.

@param InChromaticities The color space chromaticities to check against.
@param Tolerance Error tolerance.
@return true if the color spaces are equal within tolerance limits, false otherwise.
```

<a id="sym-1207339"></a>

## UE::Color::FColorSpace::IsSRGB

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 290 · prototype

```
bool UE::Color::FColorSpace::IsSRGB() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188751)

Комментарий исходника

```
Convenience function to verify if the color space matches the engine's default sRGB chromaticities.

@return true if sRGB.
```

<a id="sym-1207340"></a>

## UE::Color::FColorSpace::MakeFromColorTemperature

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 295 · prototype

```
FLinearColor UE::Color::FColorSpace::MakeFromColorTemperature(float Temp) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188752)

Комментарий исходника

```
Converts temperature in Kelvins of a black body radiator to an RGB color in the current space.
```

<a id="sym-1207341"></a>

## UE::Color::FColorSpace::GetLuminance

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 303 · prototype

```
float UE::Color::FColorSpace::GetLuminance(const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188753)

Комментарий исходника

```
Calculate the color's luminance value in the current space.

@param Color The sampled color.
@return float Luminance value.
```

<a id="sym-1207342"></a>

## UE::Color::FColorSpace::GetLuminanceFactors

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 310 · prototype

```
FLinearColor UE::Color::FColorSpace::GetLuminanceFactors() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188754)

Комментарий исходника

```
Get the luminance factors in the current space.

@return FLinearColor Luminance factors.
```

<a id="sym-1207343"></a>

## UE::Color::FColorSpace::CalcRgbToXYZ

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 314 · prototype

```
FMatrix44d UE::Color::FColorSpace::CalcRgbToXYZ() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188748)

<a id="sym-1207344"></a>

## UE::Color::operator <<

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 333 · function

```
FArchive & UE::Color::operator <<(FArchive & Ar,FColorSpace & CS)
```

Границы Ctags · строки 333–336

```
335 Возвращает Ar << CS.Chromaticities
```

<a id="sym-1207345"></a>

## UE::Color::FColorSpace::Serialize

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 338 · function

```
bool UE::Color::FColorSpace::Serialize(FArchive & Ar)
```

AST · строки 338–342

```
340 Операция — Ar << *this
341 Возвращает true
```

<a id="sym-1207346"></a>

## UE::Color::FColorSpaceTransform::FColorSpaceTransform

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 355 · prototype

```
UE::Color::FColorSpaceTransform::FColorSpaceTransform(const FColorSpace & Src,const FColorSpace & Dst,EChromaticAdaptationMethod Method=DEFAULT_CHROMATIC_ADAPTATION_METHOD)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188759)

Комментарий исходника

```
Constructor: create a color space transformation matrix from a source to a target color space using the RGB-XYZ-RGB conversions.

@param Source Source color space.
@param Target Target color space.
@param Method Chromatic adapation method.
```

<a id="sym-1207347"></a>

## UE::Color::FColorSpaceTransform::FColorSpaceTransform

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 362 · prototype

```
UE::Color::FColorSpaceTransform::FColorSpaceTransform(FMatrix44d Matrix)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188760)

Комментарий исходника

```
Constructor: create a color space transformation matrix from a raw matrix.

@param Matrix Color space transformation matrix.
```

<a id="sym-1207348"></a>

## UE::Color::FColorSpaceTransform::Apply

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 369 · prototype

```
FLinearColor UE::Color::FColorSpaceTransform::Apply(const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188761)

Комментарий исходника

```
Apply color space transform to FLinearColor.

@param Color Color to transform.
```

<a id="sym-1207349"></a>

## UE::Color::FColorSpaceTransform::CalcChromaticAdaptionMatrix

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 378 · prototype

```
FMatrix44d UE::Color::FColorSpaceTransform::CalcChromaticAdaptionMatrix(FVector3d SourceXYZ,FVector3d TargetXYZ,EChromaticAdaptationMethod Method=DEFAULT_CHROMATIC_ADAPTATION_METHOD)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188755)

Комментарий исходника

```
Calculate the chromatic adaptation matrix using the specific method.

@param SourceXYZ Source color in XYZ space.
@param TargetXYZ Target color in XYZ space.
@param Method Adaptation method (None, Bradford, CAT02).
```

<a id="sym-1207350"></a>

## UE::Color::FColorSpaceTransform::GetSRGBToWorkingColorSpace

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 383 · prototype

```
const FColorSpaceTransform & UE::Color::FColorSpaceTransform::GetSRGBToWorkingColorSpace()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188756)

Комментарий исходника

```
Convenience function to get a (statically cached) conversion from sRGB/Rec709 to the working color space.
```

<a id="sym-1207351"></a>

## UE::Color::FColorSpaceTransform::GetWorkingColorSpaceToSRGB

Source/Runtime/Core/Public/ColorManagement/ColorSpace.h, строка 388 · prototype

```
const FColorSpaceTransform & UE::Color::FColorSpaceTransform::GetWorkingColorSpaceToSRGB()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188757)

Комментарий исходника

```
Convenience function to get a (statically cached) conversion from the working color space to sRGB/Rec709.
```

<a id="sym-1207352"></a>

## UE::Color::Linear

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 14 · function

```
float UE::Color::Linear(float Value)
```

AST · строки 14–17

```
16 Возвращает Value
```

<a id="sym-1207353"></a>

## UE::Color::EncodeSRGB

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 24 · function

```
float UE::Color::EncodeSRGB(float Value)
```

AST · строки 24–34

```
26 Если (Value <= 0.04045f / 12.92f)
28   Возвращает Value * 12.92f
30 Иначе
32   Возвращает FGenericPlatformMath::Pow(Value, (1.0f / 2.4f)) * 1.055f - 0.055f
```

<a id="sym-1207354"></a>

## UE::Color::DecodeSRGB

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 41 · function

```
float UE::Color::DecodeSRGB(float Value)
```

AST · строки 41–51

```
43 Если (Value <= 0.04045f)
45   Возвращает Value / 12.92f
47 Иначе
49   Возвращает FGenericPlatformMath::Pow((Value + 0.055f) / 1.055f, 2.4f)
```

<a id="sym-1207355"></a>

## UE::Color::EncodeNormalizedToST2084

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 58 · function

```
float UE::Color::EncodeNormalizedToST2084(float ZeroToOne)
```

AST · строки 58–68

```
60 Объявляет — constexpr float m1 = 2610 / 4096.0f * (1.0f / 4.0f);
61 Объявляет — constexpr float m2 = 2523 / 4096.0f * 128.0f;
62 Объявляет — constexpr float c1 = 3424 / 4096.0f;
63 Объявляет — constexpr float c2 = 2413 / 4096.0f * 32.f;
64 Объявляет — constexpr float c3 = 2392 / 4096.0f * 32.f;
66 Объявляет — float Value = FGenericPlatformMath::Pow(ZeroToOne, m1);
67 Возвращает FGenericPlatformMath::Pow((c1 + c2 * Value) / (c3 * Value + 1), m2)
```

<a id="sym-1207356"></a>

## UE::Color::EncodeST2084

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 75 · function

```
float UE::Color::EncodeST2084(float Nits)
```

AST · строки 75–79

```
77 Объявляет — constexpr float Lp = 10000.f;
78 Возвращает EncodeNormalizedToST2084(Nits / Lp)
```

<a id="sym-1207357"></a>

## UE::Color::DecodeNormalizedFromST2084

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 86 · function

```
float UE::Color::DecodeNormalizedFromST2084(float Value)
```

AST · строки 86–97

```
88 Объявляет — constexpr float m1 = 2610 / 4096.0f * (1.0f / 4.0f);
89 Объявляет — constexpr float m2 = 2523 / 4096.0f * 128.0f;
90 Объявляет — constexpr float c1 = 3424 / 4096.0f;
91 Объявляет — constexpr float c2 = 2413 / 4096.0f * 32.f;
92 Объявляет — constexpr float c3 = 2392 / 4096.0f * 32.f;
94 Объявляет — const float Vp = FGenericPlatformMath::Pow(Value, 1.0f / m2);
95 Записывает в Value значение FGenericPlatformMath::Max(0.0f, Vp - c1)
96 Возвращает FGenericPlatformMath::Pow((Value / (c2 - c3 * Vp)), 1.0f / m1)
```

<a id="sym-1207358"></a>

## UE::Color::DecodeST2084

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 104 · function

```
float UE::Color::DecodeST2084(float Value)
```

AST · строки 104–108

```
106 Объявляет — constexpr float Lp = 10000.f;
107 Возвращает DecodeNormalizedFromST2084(Value) * Lp
```

<a id="sym-1207359"></a>

## UE::Color::EncodeGamma22

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 115 · function

```
float UE::Color::EncodeGamma22(float Value)
```

Возвращает результат FGenericPlatformMath::Pow с аргументами Value, 1.0f / 2.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FGenericPlatformMath::Pow(Value, 1.0f / 2.2f)
```

<a id="sym-1207360"></a>

## UE::Color::DecodeGamma22

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 126 · function

```
float UE::Color::DecodeGamma22(float Value)
```

Возвращает результат FGenericPlatformMath::Pow с аргументами Value, 2.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FGenericPlatformMath::Pow(Value, 2.2f)
```

<a id="sym-1207361"></a>

## UE::Color::EncodeBT1886

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 136 · function

```
float UE::Color::EncodeBT1886(float Value)
```

AST · строки 136–146

```
138 Объявляет — constexpr float L_B = 0;
139 Объявляет — constexpr float L_W = 1;
140 Объявляет — constexpr float Gamma = 2.40f;
141 Объявляет — constexpr float GammaInv = 1.0f / Gamma;
142 Объявляет — float N = FGenericPlatformMath::Pow(L_W, GammaInv) - FGenericPlatformMath::Pow(L_B, GammaInv);
143 Объявляет — float A = FGenericPlatformMath::Pow(N, Gamma);
144 Объявляет — float B = FGenericPlatformMath::Pow(L_B, GammaInv) / N;
145 Возвращает FGenericPlatformMath::Pow(Value / A, GammaInv) - B
```

<a id="sym-1207362"></a>

## UE::Color::EncodeGamma26

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 153 · function

```
float UE::Color::EncodeGamma26(float Value)
```

Возвращает результат FGenericPlatformMath::Pow с аргументами Value, 1.0f / 2.6f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FGenericPlatformMath::Pow(Value, 1.0f / 2.6f)
```

<a id="sym-1207363"></a>

## UE::Color::DecodeGamma26

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 164 · function

```
float UE::Color::DecodeGamma26(float Value)
```

Возвращает результат FGenericPlatformMath::Pow с аргументами Value, 2.6f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FGenericPlatformMath::Pow(Value, 2.6f)
```

<a id="sym-1207364"></a>

## UE::Color::DecodeBT1886

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 174 · function

```
float UE::Color::DecodeBT1886(float Value)
```

AST · строки 174–184

```
176 Объявляет — constexpr float L_B = 0;
177 Объявляет — constexpr float L_W = 1;
178 Объявляет — constexpr float Gamma = 2.40f;
179 Объявляет — constexpr float GammaInv = 1.0f / Gamma;
180 Объявляет — float N = FGenericPlatformMath::Pow(L_W, GammaInv) - FGenericPlatformMath::Pow(L_B, GammaInv);
181 Объявляет — float A = FGenericPlatformMath::Pow(N, Gamma);
182 Объявляет — float B = FGenericPlatformMath::Pow(L_B, GammaInv) / N;
183 Возвращает A * FGenericPlatformMath::Pow(FGenericPlatformMath::Max(Value + B, 0.0f), Gamma)
```

<a id="sym-1207365"></a>

## UE::Color::EncodeCineon

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 191 · function

```
float UE::Color::EncodeCineon(float Value)
```

AST · строки 191–195

```
193 Объявляет — const float BlackOffset = FGenericPlatformMath::Pow(10.0f, (95.0f - 685.0f) / 300.0f);
194 Возвращает (685.0f + 300.0f * FGenericPlatformMath::LogX(10.0f, Value * (1.0f - BlackOffset) + BlackOffset)) / 1023.0f
```

<a id="sym-1207366"></a>

## UE::Color::DecodeCineon

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 202 · function

```
float UE::Color::DecodeCineon(float Value)
```

AST · строки 202–206

```
204 Объявляет — const float BlackOffset = FGenericPlatformMath::Pow(10.0f, (95.0f - 685.0f) / 300.0f);
205 Возвращает (FGenericPlatformMath::Pow(10.0f, (1023.0f * Value - 685.0f) / 300.0f) - BlackOffset) / (1.0f - BlackOffset)
```

<a id="sym-1207367"></a>

## UE::Color::EncodeREDLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 213 · function

```
float UE::Color::EncodeREDLog(float Value)
```

AST · строки 213–217

```
215 Объявляет — const float BlackOffset = FGenericPlatformMath::Pow(10.0f, (0.0f - 1023.0f) / 511.0f);
216 Возвращает (1023.0f + 511.0f * FGenericPlatformMath::LogX(10.0f, Value * (1.0f - BlackOffset) + BlackOffset)) / 1023.0f
```

<a id="sym-1207368"></a>

## UE::Color::DecodeREDLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 224 · function

```
float UE::Color::DecodeREDLog(float Value)
```

AST · строки 224–228

```
226 Объявляет — const float BlackOffset = FGenericPlatformMath::Pow(10.0f, (0.0f - 1023.0f) / 511.0f);
227 Возвращает (FGenericPlatformMath::Pow(10.0f, (1023.0f * Value - 1023.0f) / 511.0f) - BlackOffset) / (1.0f - BlackOffset)
```

<a id="sym-1207369"></a>

## UE::Color::EncodeREDLog3G10

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 235 · function

```
float UE::Color::EncodeREDLog3G10(float Value)
```

AST · строки 235–252

```
237 Объявляет — constexpr float A = 0.224282f;
238 Объявляет — constexpr float B = 155.975327f;
239 Объявляет — constexpr float C = 0.01f;
240 Объявляет — constexpr float G = 15.1927f;
242 Обновляет Value операцией += с C
244 Если (Value < 0.0f)
246   Возвращает Value * G
248 Иначе
250   Возвращает FGenericPlatformMath::Sign(Value) * A * FGenericPlatformMath::LogX(10.0f, B * FGenericPlatformMath::Abs(Value) + 1.0f)
```

<a id="sym-1207370"></a>

## UE::Color::DecodeREDLog3G10

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 259 · function

```
float UE::Color::DecodeREDLog3G10(float Value)
```

AST · строки 259–276

```
261 Объявляет — constexpr float A = 0.224282f;
262 Объявляет — constexpr float B = 155.975327f;
263 Объявляет — constexpr float C = 0.01f;
264 Объявляет — constexpr float G = 15.1927f;
266 Если (Value < 0.0f)
268   Обновляет Value операцией /= с G
270 Иначе
272   Записывает в Value значение FGenericPlatformMath::Sign(Value) * (FGenericPlatformMath::Pow(10.0f, FGenericPlatformMath::Abs(Value) / A ) - 1.0f) / B
275 Возвращает Value - C
```

<a id="sym-1207371"></a>

## UE::Color::EncodeSLog1

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 283 · function

```
float UE::Color::EncodeSLog1(float Value)
```

AST · строки 283–288

```
285 Обновляет Value операцией /= с 0.9f
286 Записывает в Value значение 0.432699f * FGenericPlatformMath::LogX(10.0f, Value + 0.037584f) + 0.616596f + 0.03f
287 Возвращает (Value * 219.0f + 16.0f) * 4.0f / 1023.0f
```

<a id="sym-1207372"></a>

## UE::Color::DecodeSLog1

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 295 · function

```
float UE::Color::DecodeSLog1(float Value)
```

AST · строки 295–300

```
297 Записывает в Value значение ((Value * 1023.f) / 4.0f - 16.0f) / 219.0f
298 Записывает в Value значение FGenericPlatformMath::Pow(10.0f, (Value - 0.616596f - 0.03f) / 0.432699f) - 0.037584f
299 Возвращает Value * 0.9f
```

<a id="sym-1207373"></a>

## UE::Color::EncodeSLog2

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 307 · function

```
float UE::Color::EncodeSLog2(float Value)
```

AST · строки 307–317

```
309 Если (Value >= 0.0f)
311   Возвращает (64.0f + 876.0f * (0.432699f * FGenericPlatformMath::LogX(10.0f, 155.0f * Value / 197.1f + 0.037584f) + 0.646596f)) / 1023.f
313 Иначе
315   Возвращает (64.0f +876.0f * (Value * 3.53881278538813f / 0.9f) + 0.646596f + 0.030001222851889303f) / 1023.f
```

<a id="sym-1207374"></a>

## UE::Color::DecodeSLog2

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 324 · function

```
float UE::Color::DecodeSLog2(float Value)
```

AST · строки 324–334

```
326 Если (Value >= (64.f + 0.030001222851889303f * 876.f) / 1023.f)
328   Возвращает 197.1f * (FGenericPlatformMath::Pow(10.0f, ((Value * 1023.f - 64.f) / 876.f - 0.646596f) / 0.432699f) - 0.037584f) / 155.f
330 Иначе
332   Возвращает 0.9f * ((Value * 1023.f - 64.f) / 876.f - 0.030001222851889303f) / 3.53881278538813f
```

<a id="sym-1207375"></a>

## UE::Color::EncodeSLog3

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 341 · function

```
float UE::Color::EncodeSLog3(float Value)
```

AST · строки 341–351

```
343 Если (Value >= 0.01125000f)
345   Возвращает (420.0f + FGenericPlatformMath::LogX(10.0f, (Value + 0.01f) / 0.19f) * 261.5f) / 1023.0f
347 Иначе
349   Возвращает (Value * 76.2102946929f / 0.01125f + 95.0f) / 1023.0f
```

<a id="sym-1207376"></a>

## UE::Color::DecodeSLog3

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 358 · function

```
float UE::Color::DecodeSLog3(float Value)
```

AST · строки 358–368

```
360 Если (Value >= 171.2102946929f / 1023.0f)
362   Возвращает (FGenericPlatformMath::Pow(10.0f, (Value * 1023.0f - 420.f) / 261.5f)) * 0.19f - 0.01f
364 Иначе
366   Возвращает (Value * 1023.0f - 95.0f) * 0.01125000f / (171.2102946929f - 95.0f)
```

<a id="sym-1207377"></a>

## UE::Color::EncodeArriAlexaV3LogC

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 375 · function

```
float UE::Color::EncodeArriAlexaV3LogC(float Value)
```

AST · строки 375–393

```
377 Объявляет — constexpr float cut = 0.010591f;
378 Объявляет — constexpr float a = 5.555556f;
379 Объявляет — constexpr float b = 0.052272f;
380 Объявляет — constexpr float c = 0.247190f;
381 Объявляет — constexpr float d = 0.385537f;
382 Объявляет — constexpr float e = 5.367655f;
383 Объявляет — constexpr float f = 0.092809f;
385 Если (Value > cut)
387   Возвращает c * FGenericPlatformMath::LogX(10.0f, a * Value + b) + d
389 Иначе
391   Возвращает e * Value + f
```

<a id="sym-1207378"></a>

## UE::Color::DecodeArriAlexaV3LogC

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 400 · function

```
float UE::Color::DecodeArriAlexaV3LogC(float Value)
```

AST · строки 400–418

```
402 Объявляет — constexpr float cut = 0.010591f;
403 Объявляет — constexpr float a = 5.555556f;
404 Объявляет — constexpr float b = 0.052272f;
405 Объявляет — constexpr float c = 0.247190f;
406 Объявляет — constexpr float d = 0.385537f;
407 Объявляет — constexpr float e = 5.367655f;
408 Объявляет — constexpr float f = 0.092809f;
410 Если (Value > e * cut + f)
412   Возвращает (FGenericPlatformMath::Pow(10.0f, (Value - d) / c) - b) / a
414 Иначе
416   Возвращает (Value - f) / e
```

<a id="sym-1207379"></a>

## UE::Color::EncodeCanonLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 425 · function

```
float UE::Color::EncodeCanonLog(float Value)
```

AST · строки 425–435

```
427 Если (Value < 0.0f)
429   Возвращает -(0.529136f * (FGenericPlatformMath::LogX(10.0f, -Value * 10.1596f + 1.0f)) - 0.0730597f)
431 Иначе
433   Возвращает 0.529136f * FGenericPlatformMath::LogX(10.0f, 10.1596f * Value + 1.0f) + 0.0730597f
```

<a id="sym-1207380"></a>

## UE::Color::DecodeCanonLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 443 · function

```
float UE::Color::DecodeCanonLog(float Value)
```

AST · строки 443–453

```
445 Если (Value < 0.0730597f)
447   Возвращает -(FGenericPlatformMath::Pow(10.0f, (0.0730597f - Value) / 0.529136f) - 1.0f) / 10.1596f
449 Иначе
451   Возвращает (FGenericPlatformMath::Pow(10.0f, (Value - 0.0730597f) / 0.529136f) - 1.0f) / 10.1596f
```

<a id="sym-1207381"></a>

## UE::Color::EncodeGoProProTune

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 460 · function

```
float UE::Color::EncodeGoProProTune(float Value)
```

AST · строки 460–463

```
462 Возвращает FGenericPlatformMath::Loge(Value * 112.f + 1.0f) / FGenericPlatformMath::Loge(113.0f)
```

<a id="sym-1207382"></a>

## UE::Color::DecodeGoProProTune

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 470 · function

```
float UE::Color::DecodeGoProProTune(float Value)
```

AST · строки 470–473

```
472 Возвращает (FGenericPlatformMath::Pow(113.f, Value) - 1.0f) / 112.f
```

<a id="sym-1207383"></a>

## UE::Color::EncodePanasonicVLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 480 · function

```
float UE::Color::EncodePanasonicVLog(float Value)
```

AST · строки 480–494

```
482 Объявляет — constexpr float b = 0.00873f;
483 Объявляет — constexpr float c = 0.241514f;
484 Объявляет — constexpr float d = 0.598206f;
486 Если ( Value < 0.01f)
488   Возвращает 5.6f * Value + 0.125f
490 Иначе
492   Возвращает c * FGenericPlatformMath::LogX(10.0f, Value + b) + d
```

<a id="sym-1207384"></a>

## UE::Color::DecodePanasonicVLog

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 501 · function

```
float UE::Color::DecodePanasonicVLog(float Value)
```

AST · строки 501–515

```
503 Объявляет — constexpr float b = 0.00873f;
504 Объявляет — constexpr float c = 0.241514f;
505 Объявляет — constexpr float d = 0.598206f;
507 Если (Value < 0.181f)
509   Возвращает (Value - 0.125f) / 5.6f
511 Иначе
513   Возвращает FGenericPlatformMath::Pow(10.0f, (Value - d) / c) - b
```

<a id="sym-1207385"></a>

## UE::Color::EncodeHLG

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 538 · function

```
float UE::Color::EncodeHLG(float Value)
```

AST · строки 538–553

```
540 Объявляет — const float E = FMath::Abs(Value);
541 Объявляет — float Out = 0.0f;
543 Если (E <= 1.0f / 12.0f)
545   Записывает в Out значение FMath::Sqrt(3.0f * E)
547 Иначе
549   Записывает в Out значение HLG::a * FMath::Loge(12.0f * E - HLG::b) + HLG::c
552 Возвращает FMath::CopySign(Out, Value)
```

<a id="sym-1207386"></a>

## UE::Color::DecodeHLG

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 568 · function

```
float UE::Color::DecodeHLG(float Value)
```

AST · строки 568–584

```
570 Объявляет — const float Eprime = FMath::Abs(Value);
571 Объявляет — float Out = 0.0f;
573 Если (Eprime <= 0.5f)
575   Записывает в Out значение Eprime * Eprime / 3.0f
577 Иначе
579   Записывает в Out значение FMath::Exp((Eprime - HLG::c) / HLG::a) + HLG::b
580   Обновляет Out операцией /= с 12.0f
583 Возвращает FMath::CopySign(Out, Value)
```

<a id="sym-1207387"></a>

## UE::Color::EncodeHLG_2100

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 595 · prototype

```
FLinearColor UE::Color::EncodeHLG_2100(const FLinearColor & LinearDisplayReferred,const float PeakLuminance=1000.0f,const float BlackLuminance=0.0f)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188779)

Комментарий исходника

```
Full BT.2100-3 HLG encoding: inverse OOTF followed by OETF, with optional black lift.
Converts display-referred linear light (cd/m2) to a non-linear HLG signal.

@param LinearDisplayReferred Display-referred linear color in cd/m2.
@param PeakLuminance Display peak luminance in cd/m2 (default 1000).
@param BlackLuminance Display black luminance in cd/m2 (default 0).
@return Encoded HLG signal.
```

<a id="sym-1207388"></a>

## UE::Color::DecodeHLG_2100

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 609 · prototype

```
FLinearColor UE::Color::DecodeHLG_2100(const FLinearColor & EncodedSceneReferred,const float PeakLuminance=1000.0f,const float BlackLuminance=0.0f)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188780)

Комментарий исходника

```
Full BT.2100-3 HLG decoding (EOTF): black lift, inverse OETF, then OOTF.
Converts a non-linear HLG signal to display-referred linear light (cd/m2).
The shader equivalent (HLGToLinearWithOOTF in GammaCorrectionCommon.ush) is a
reference-display specialization of this function with PeakLuminance=1000 and
no black lift.

@param EncodedSceneReferred Encoded HLG signal.
@param PeakLuminance Display peak luminance in cd/m2 (default 1000).
@param BlackLuminance Display black luminance in cd/m2 (default 0).
@return Display-referred linear color in cd/m2.
```

<a id="sym-1207389"></a>

## UE::Color::GetReferenceWhiteLinearScale

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 633 · prototype

```
float UE::Color::GetReferenceWhiteLinearScale(EEncoding Encoding,EReferenceWhite ReferenceWhite,EReferenceWhiteDirection Direction=EReferenceWhiteDirection::Decode)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188791)

Комментарий исходника

```
Resolve an (EEncoding, EReferenceWhite, Direction) triple to the linear-side scalar
that normalizes between UE scene-linear (diffuse white = 1.0) and the transfer
function's native linear space.

Reference-white normalization only applies to the HDR transfer functions (ST2084, HLG);
any other encoding returns 1.0 regardless of direction.
```

<a id="sym-1207390"></a>

## UE::Color::GetEncodeFunction

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 636 · prototype

```
TFunction<float (float)> UE::Color::GetEncodeFunction(EEncoding Encoding)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188781)

Комментарий исходника

```
Get the encode function that matches the encoding type.
```

<a id="sym-1207391"></a>

## UE::Color::GetDecodeFunction

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 639 · prototype

```
TFunction<float (float)> UE::Color::GetDecodeFunction(EEncoding Encoding)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188782)

Комментарий исходника

```
Get the decode function that matches the encoding type.
```

<a id="sym-1207392"></a>

## UE::Color::Encode

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 642 · prototype

```
float UE::Color::Encode(EEncoding Encoding,float Value)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188783)

Комментарий исходника

```
Encode a value based on the specified encoding type. Note: Less optimal due to function pointer call.
```

<a id="sym-1207393"></a>

## UE::Color::Decode

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 645 · prototype

```
float UE::Color::Decode(EEncoding Encoding,float Value)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188784)

Комментарий исходника

```
Decode a value based on the specified encoding type. Note: Less optimal due to function pointer call.
```

<a id="sym-1207394"></a>

## UE::Color::GetColorEncodeFunction

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 648 · prototype

```
TFunction<FLinearColor (const FLinearColor &)> UE::Color::GetColorEncodeFunction(EEncoding Encoding)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188785)

Комментарий исходника

```
Get the encode function that matches the encoding type.
```

<a id="sym-1207395"></a>

## UE::Color::GetColorDecodeFunction

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 651 · prototype

```
TFunction<FLinearColor (const FLinearColor &)> UE::Color::GetColorDecodeFunction(EEncoding Encoding)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188787)

Комментарий исходника

```
Get the decode function that matches the encoding type.
```

<a id="sym-1207396"></a>

## UE::Color::Encode

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 654 · prototype

```
FLinearColor UE::Color::Encode(EEncoding Encoding,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188789)

Комментарий исходника

```
Encode a color based on the specified encoding type. Note: Less optimal due to function pointer call.
```

<a id="sym-1207397"></a>

## UE::Color::Decode

Source/Runtime/Core/Public/ColorManagement/TransferFunctions.h, строка 657 · prototype

```
FLinearColor UE::Color::Decode(EEncoding Encoding,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188790)

Комментарий исходника

```
Decode a color based on the specified encoding type. Note: Less optimal due to function pointer call.
```

<a id="sym-1207398"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(ECompressedBufferDecompressFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1207399"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 57 · prototype

```
FCompressedBuffer FCompressedBuffer::Compress(const FCompositeBuffer & RawData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188868)

Комментарий исходника

```
Compress the buffer using a balanced level of compression.

@return An owned compressed buffer, or null on error.
```

<a id="sym-1207400"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 58 · prototype

```
FCompressedBuffer FCompressedBuffer::Compress(const FSharedBuffer & RawData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188869)

Комментарий исходника

```
Compress the buffer using a balanced level of compression.

@return An owned compressed buffer, or null on error.
```

<a id="sym-1207401"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 73 · prototype

```
FCompressedBuffer FCompressedBuffer::Compress(const FCompositeBuffer & RawData,ECompressedBufferCompressor Compressor,ECompressedBufferCompressionLevel CompressionLevel,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188870)

Комментарий исходника

```
Compress the buffer using the specified compressor and compression level.

Data that does not compress will be return uncompressed, as if with level None.

@note Using a level of None will return a buffer that references owned raw data.

@param RawData            The raw data to be compressed.
@param Compressor         The compressor to encode with. May use NotSet if level is None.
@param CompressionLevel   The compression level to encode with.
@param BlockSize          The power-of-two block size to encode raw data in. 0 is default.
@return An owned compressed buffer, or null on error.
```

<a id="sym-1207402"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 78 · prototype

```
FCompressedBuffer FCompressedBuffer::Compress(const FSharedBuffer & RawData,ECompressedBufferCompressor Compressor,ECompressedBufferCompressionLevel CompressionLevel,uint64 BlockSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188871)

<a id="sym-1207403"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 89 · prototype

```
FCompressedBuffer FCompressedBuffer::FromCompressed(const FCompositeBuffer & CompressedData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188872)

Комментарий исходника

```
Construct from a compressed buffer previously created by Compress().

@return A compressed buffer, or null on error, such as an invalid format or corrupt header.
```

<a id="sym-1207404"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 90 · prototype

```
FCompressedBuffer FCompressedBuffer::FromCompressed(FCompositeBuffer && CompressedData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188873)

Комментарий исходника

```
Construct from a compressed buffer previously created by Compress().

@return A compressed buffer, or null on error, such as an invalid format or corrupt header.
```

<a id="sym-1207405"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 91 · prototype

```
FCompressedBuffer FCompressedBuffer::FromCompressed(const FSharedBuffer & CompressedData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188874)

Комментарий исходника

```
Construct from a compressed buffer previously created by Compress().

@return A compressed buffer, or null on error, such as an invalid format or corrupt header.
```

<a id="sym-1207406"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 92 · prototype

```
FCompressedBuffer FCompressedBuffer::FromCompressed(FSharedBuffer && CompressedData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188875)

Комментарий исходника

```
Construct from a compressed buffer previously created by Compress().

@return A compressed buffer, or null on error, such as an invalid format or corrupt header.
```

<a id="sym-1207407"></a>

## FCompressedBuffer::Load

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 103 · prototype

```
FCompressedBuffer FCompressedBuffer::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188876)

Комментарий исходника

```
Load a compressed buffer from an archive, as saved by Save().

The entire compressed buffer will be loaded from the archive before this function returns.
Prefer to use FCompressedBufferReader to stream from an archive when the compressed buffer
does not need to be fully loaded into memory.

@return A compressed buffer, or null on error. Ar.IsError() will be true on error.
```

<a id="sym-1207408"></a>

## FCompressedBuffer::Save

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 106 · prototype

```
void FCompressedBuffer::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188877)

Комментарий исходника

```
Save the compressed buffer to an archive.
```

<a id="sym-1207409"></a>

## FCompressedBuffer::Reset

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 109 · function

```
void FCompressedBuffer::Reset()
```

Передаёт управление CompressedData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает CompressedData.Reset()
```

<a id="sym-1207410"></a>

## FCompressedBuffer::operator bool

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 112 · function

```
FCompressedBuffer::operator bool() const
```

Границы Ctags · строки 112–112

```
112 Возвращает !IsNull()
```

<a id="sym-1207411"></a>

## FCompressedBuffer::IsNull

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 115 · function

```
bool FCompressedBuffer::IsNull() const
```

Возвращает результат CompressedData.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает CompressedData.IsNull()
```

<a id="sym-1207412"></a>

## FCompressedBuffer::IsOwned

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 118 · function

```
bool FCompressedBuffer::IsOwned() const
```

Возвращает результат CompressedData.IsOwned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает CompressedData.IsOwned()
```

<a id="sym-1207413"></a>

## FCompressedBuffer::MakeOwned

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 121 · function

```
FCompressedBuffer FCompressedBuffer::MakeOwned() const
```

AST · строки 121–121

```
121 Возвращает FromCompressed(CompressedData.MakeOwned())
```

<a id="sym-1207414"></a>

## FCompressedBuffer::MakeOwned

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 122 · function

```
FCompressedBuffer FCompressedBuffer::MakeOwned()
```

AST · строки 122–122

```
122 Возвращает FromCompressed(MoveTemp(CompressedData).MakeOwned())
```

<a id="sym-1207415"></a>

## FCompressedBuffer::GetCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 125 · function

```
const FCompositeBuffer & FCompressedBuffer::GetCompressed() const
```

Границы Ctags · строки 125–125

```
125 Возвращает CompressedData
```

<a id="sym-1207416"></a>

## FCompressedBuffer::GetCompressed

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 126 · function

```
FCompositeBuffer FCompressedBuffer::GetCompressed()
```

Возвращает результат MoveTemp с аргументами CompressedData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает MoveTemp(CompressedData)
```

<a id="sym-1207417"></a>

## FCompressedBuffer::GetCompressedSize

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 129 · prototype

```
uint64 FCompressedBuffer::GetCompressedSize() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188878)

Комментарий исходника

```
Returns the size of the compressed data. Zero on error or if this is null.
```

<a id="sym-1207418"></a>

## FCompressedBuffer::GetRawSize

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 132 · prototype

```
uint64 FCompressedBuffer::GetRawSize() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188879)

Комментарий исходника

```
Returns the size of the raw data. Zero on error or if this is empty or null.
```

<a id="sym-1207419"></a>

## FCompressedBuffer::GetRawHash

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 135 · prototype

```
FIoHash FCompressedBuffer::GetRawHash() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188880)

Комментарий исходника

```
Returns the hash of the raw data. Zero on error or if this is null.
```

<a id="sym-1207420"></a>

## FCompressedBuffer::TryGetCompressParameters

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 146 · prototype

```
bool FCompressedBuffer::TryGetCompressParameters(ECompressedBufferCompressor & OutCompressor,ECompressedBufferCompressionLevel & OutCompressionLevel,uint64 & OutBlockSize) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188881)

Комментарий исходника

```
Returns the compressor and compression level used by this buffer.

The compressor and compression level may differ from those specified when creating the buffer
because an incompressible buffer is stored with no compression. Parameters cannot be accessed
if this is null or uses a method other than Oodle, in which case this returns false.

@return True if parameters were written, otherwise false.
```

<a id="sym-1207421"></a>

## FCompressedBuffer::TryDecompressTo

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 156 · prototype

```
bool FCompressedBuffer::TryDecompressTo(FMutableMemoryView RawView,ECompressedBufferDecompressFlags Flags=ECompressedBufferDecompressFlags::None) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188882)

Комментарий исходника

```
Decompress into a memory view that is exactly equal to the raw size.

@return True if the requested range was decompressed, otherwise false.
```

<a id="sym-1207422"></a>

## FCompressedBuffer::Decompress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 164 · prototype

```
FSharedBuffer FCompressedBuffer::Decompress() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188883)

Комментарий исходника

```
Decompress into an owned buffer.

@return An owned buffer containing the raw data, or null on error.
```

<a id="sym-1207423"></a>

## FCompressedBuffer::DecompressToComposite

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 165 · prototype

```
FCompositeBuffer FCompressedBuffer::DecompressToComposite() const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188884)

Комментарий исходника

```
Decompress into an owned buffer.

@return An owned buffer containing the raw data, or null on error.
```

<a id="sym-1207424"></a>

## operator <<

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 174 · prototype

```
FArchive & operator <<(FArchive & Ar,FCompressedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188885)

<a id="sym-1207425"></a>

## FCompressedBufferReader::FCompressedBufferReader

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 217 · prototype

```
FCompressedBufferReader::FCompressedBufferReader()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207426"></a>

## FCompressedBufferReader::FCompressedBufferReader

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 220 · prototype

```
FCompressedBufferReader::FCompressedBufferReader(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188886)

Комментарий исходника

```
Construct a reader that will read from an archive as needed.
```

<a id="sym-1207427"></a>

## FCompressedBufferReader::FCompressedBufferReader

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 223 · prototype

```
FCompressedBufferReader::FCompressedBufferReader(const FCompressedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188887)

Комментарий исходника

```
Construct a reader from an in-memory compressed buffer.
```

<a id="sym-1207428"></a>

## FCompressedBufferReader::ResetBuffers

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 226 · prototype

```
void FCompressedBufferReader::ResetBuffers()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188888)

Комментарий исходника

```
Release any temporary buffers that have been allocated by the reader.
```

<a id="sym-1207429"></a>

## FCompressedBufferReader::ResetSource

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 229 · prototype

```
void FCompressedBufferReader::ResetSource()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188889)

Комментарий исходника

```
Clears the reference to the source without releasing temporary buffers.
```

<a id="sym-1207430"></a>

## FCompressedBufferReader::SetSource

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 231 · prototype

```
void FCompressedBufferReader::SetSource(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188890)

<a id="sym-1207431"></a>

## FCompressedBufferReader::SetSource

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 232 · prototype

```
void FCompressedBufferReader::SetSource(const FCompressedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188891)

<a id="sym-1207432"></a>

## FCompressedBufferReader::HasSource

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 234 · function

```
bool FCompressedBufferReader::HasSource() const
```

AST · строки 234–234

```
234 Возвращает SourceArchive || SourceBuffer
```

<a id="sym-1207433"></a>

## FCompressedBufferReader::GetCompressedSize

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 237 · prototype

```
uint64 FCompressedBufferReader::GetCompressedSize()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188892)

Комментарий исходника

```
Returns the size of the compressed data. Zero on error.
```

<a id="sym-1207434"></a>

## FCompressedBufferReader::GetRawSize

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 240 · prototype

```
uint64 FCompressedBufferReader::GetRawSize()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188893)

Комментарий исходника

```
Returns the size of the raw data. Zero on error.
```

<a id="sym-1207435"></a>

## FCompressedBufferReader::GetRawHash

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 243 · prototype

```
FIoHash FCompressedBufferReader::GetRawHash()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188894)

Комментарий исходника

```
Returns the hash of the raw data. Zero on error.
```

<a id="sym-1207436"></a>

## FCompressedBufferReader::TryGetCompressParameters

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 254 · prototype

```
bool FCompressedBufferReader::TryGetCompressParameters(ECompressedBufferCompressor & OutCompressor,ECompressedBufferCompressionLevel & OutCompressionLevel,uint64 & OutBlockSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188895)

Комментарий исходника

```
Returns the compressor and compression level used by this buffer.

The compressor and compression level may differ from those specified when creating the buffer
because an incompressible buffer is stored with no compression. Parameters cannot be accessed
if this is null or uses a method other than Oodle, in which case this returns false.

@return True if parameters were written, otherwise false.
```

<a id="sym-1207437"></a>

## FCompressedBufferReader::TryDecompressTo

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 266 · prototype

```
bool FCompressedBufferReader::TryDecompressTo(FMutableMemoryView RawView,uint64 RawOffset=0,ECompressedBufferDecompressFlags Flags=ECompressedBufferDecompressFlags::None)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188896)

Комментарий исходника

```
Decompress into a memory view that is less than or equal to the available raw size.

@param RawView     The view to write to. The size to read is equal to the view size.
@param RawOffset   The offset into the raw data from which to decompress.
@return True if the requested range was decompressed, otherwise false.
```

<a id="sym-1207438"></a>

## FCompressedBufferReader::Decompress

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 279 · prototype

```
FSharedBuffer FCompressedBufferReader::Decompress(uint64 RawOffset=0,uint64 RawSize=MAX_uint64)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188897)

Комментарий исходника

```
Decompress into an owned buffer.

RawOffset must be at most the raw buffer size. RawSize may be MAX_uint64 to read the whole
buffer from RawOffset, and must otherwise fit within the bounds of the buffer.

@param RawOffset   The offset into the raw data from which to decompress.
@param RawSize     The size of the raw data to read from the offset.
@return An owned buffer containing the raw data, or null on error.
```

<a id="sym-1207439"></a>

## FCompressedBufferReader::DecompressToComposite

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 280 · prototype

```
FCompositeBuffer FCompressedBufferReader::DecompressToComposite(uint64 RawOffset=0,uint64 RawSize=MAX_uint64)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188898)

Комментарий исходника

```
Decompress into an owned buffer.

RawOffset must be at most the raw buffer size. RawSize may be MAX_uint64 to read the whole
buffer from RawOffset, and must otherwise fit within the bounds of the buffer.

@param RawOffset   The offset into the raw data from which to decompress.
@param RawSize     The size of the raw data to read from the offset.
@return An owned buffer containing the raw data, or null on error.
```

<a id="sym-1207440"></a>

## FCompressedBufferReader::TryReadHeader

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 283 · prototype

```
bool FCompressedBufferReader::TryReadHeader(UE::CompressedBuffer::Private::FHeader & OutHeader,FMemoryView & OutHeaderView)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188899)

<a id="sym-1207441"></a>

## FCompressedBufferReaderSourceScope::FCompressedBufferReaderSourceScope

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 294 · function

```
FCompressedBufferReaderSourceScope::FCompressedBufferReaderSourceScope(FCompressedBufferReader & InReader,FArchive & InArchive)
```

AST · строки 294–298

```
295 Инициализирует — : Reader(InReader)
297 Вызывает Reader.SetSource(InArchive)
```

<a id="sym-1207442"></a>

## FCompressedBufferReaderSourceScope::FCompressedBufferReaderSourceScope

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 300 · function

```
FCompressedBufferReaderSourceScope::FCompressedBufferReaderSourceScope(FCompressedBufferReader & InReader,const FCompressedBuffer & InBuffer)
```

AST · строки 300–304

```
301 Инициализирует — : Reader(InReader)
303 Вызывает Reader.SetSource(InBuffer)
```

<a id="sym-1207443"></a>

## FCompressedBufferReaderSourceScope::~FCompressedBufferReaderSourceScope

Source/Runtime/Core/Public/Compression/CompressedBuffer.h, строка 306 · function

```
FCompressedBufferReaderSourceScope::~FCompressedBufferReaderSourceScope()
```

Передаёт управление Reader.ResetSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает Reader.ResetSource()
```

<a id="sym-1207444"></a>

## FCompressionUtil::SerializeCompressorName

Source/Runtime/Core/Public/Compression/CompressionUtil.h, строка 18 · prototype

```
void FCompressionUtil::SerializeCompressorName(FArchive & Archive,FName & Compressor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188900)

<a id="sym-1207445"></a>

## FCompressionUtil::HexDumpLines

Source/Runtime/Core/Public/Compression/CompressionUtil.h, строка 32 · prototype

```
TArray<FString> FCompressionUtil::HexDumpLines(const uint8 * Bytes,int64 BytesNum,int64 OffsetStart,int64 OffsetEnd,int32 BytesPerLine=32)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188901)

Комментарий исходника

```
Logs or writes to an array of strings a memory region as a hex dump
For logging, log category: LogCore, level: Display.
 Bytes, BytesNum are used to designate the overall memory region of interest (e.g. a file in memory), but only bytes from OffsetStart to OffsetEnd will be logged out,
and current offset will be printed at each line's start.

@param Bytes memory location of the data 
@param BytesNum total size of the data
@param OffsetStart offset to first byte to be logged out (pass 0 if you want to log out whole region)
@param OffsetEnd offset to the end of log window (pass BytesNum if you want to log out whole region)
@param BytesPerLine how many bytes to print per line of hex dump
```

<a id="sym-1207446"></a>

## FCompressionUtil::LogHexDump

Source/Runtime/Core/Public/Compression/CompressionUtil.h, строка 33 · prototype

```
void FCompressionUtil::LogHexDump(const uint8 * Bytes,int64 BytesNum,int64 OffsetStart,int64 OffsetEnd,int32 BytesPerLine=32)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188902)

<a id="sym-1207447"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(OodleDataCompression,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1207448"></a>

## FOodleDataCompression::ECompressorToString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 58 · prototype

```
bool FOodleDataCompression::ECompressorToString(ECompressor InCompressor,const TCHAR ** OutName)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188906)

Комментарий исходника

```
If the input is invalid, returns false, and doesn't touch output.
```

<a id="sym-1207449"></a>

## FOodleDataCompression::ECompressorFromString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 59 · prototype

```
bool FOodleDataCompression::ECompressorFromString(const class FString & InName,ECompressor & OutCompressor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188908)

<a id="sym-1207450"></a>

## FOodleDataCompression::ECompressorToString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 60 · prototype

```
const TCHAR * FOodleDataCompression::ECompressorToString(ECompressor InCompressor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188907)

<a id="sym-1207451"></a>

## FOodleDataCompression::ECompressionLevelFromValue

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 112 · prototype

```
bool FOodleDataCompression::ECompressionLevelFromValue(int8 InValue,ECompressionLevel & OutLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188912)

Комментарий исходника

```
If the input is invalid, returns false, and doesn't touch output.
```

<a id="sym-1207452"></a>

## FOodleDataCompression::ECompressionLevelToString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 113 · prototype

```
bool FOodleDataCompression::ECompressionLevelToString(ECompressionLevel InLevel,const TCHAR ** OutName)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188910)

<a id="sym-1207453"></a>

## FOodleDataCompression::ECompressionLevelToString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 114 · prototype

```
const TCHAR * FOodleDataCompression::ECompressionLevelToString(ECompressionLevel InLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188911)

<a id="sym-1207454"></a>

## FOodleDataCompression::ECompressionLevelFromString

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 115 · prototype

```
bool FOodleDataCompression::ECompressionLevelFromString(const TCHAR * InName,ECompressionLevel & OutLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188909)

<a id="sym-1207455"></a>

## FOodleDataCompression::GetCommonUsageFromLegacyCompressionFlags

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 132 · prototype

```
ECompressionCommonUsage FOodleDataCompression::GetCommonUsageFromLegacyCompressionFlags(ECompressionFlags Flags)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188915)

Комментарий исходника

```
Translate legacy CompressionFlags to an ECompressionCommonUsage
  CompressionFlags is not encouraged for new code; prefer directly calling to Oodle

@param	Flags				ECompressionFlags (BiasSpeed,BiasSize,ForPackaging)
@return						ECompressionCommonUsage
```

<a id="sym-1207456"></a>

## FOodleDataCompression::GetCompressorAndLevelForCommonUsage

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 143 · prototype

```
void FOodleDataCompression::GetCompressorAndLevelForCommonUsage(ECompressionCommonUsage Usage,ECompressor & OutCompressor,ECompressionLevel & OutLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188916)

Комментарий исходника

```
Translate CompressionCommonUsage to a Compressor & Level selection
  usually prefer the more expressive choice of {Compressor,Level}

@param	Usage				Your intended compression use case
@param	OutCompressor		Output reference
@param	OutLevel			Output reference
@return
```

<a id="sym-1207457"></a>

## FOodleDataCompression::CompressedBufferSizeNeeded

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 152 · prototype

```
int64 FOodleDataCompression::CompressedBufferSizeNeeded(int64 UncompressedSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188917)

Комментарий исходника

```
What size of compressed output buffer is needed to encode into for Compress()

@param	UncompressedSize			Length of uncompressed data that will fit in this output buffer
@return								Minimum size to allocate compressed output buffer
```

<a id="sym-1207458"></a>

## FOodleDataCompression::GetMaximumCompressedSize

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 163 · prototype

```
int64 FOodleDataCompression::GetMaximumCompressedSize(int64 UncompressedSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188918)

Комментарий исходника

```
What is the maximum size of compressed data made after encoding
 For pre-allocating buffers at decode time or to check the length of compressed data at load time
 NOTE : CompressedBufferSizeNeeded() >= GetMaximumCompressedSize()
this is not the size to allocate compressed buffers at encode time; see CompressedBufferSizeNeeded

@param	UncompressedSize			Length of uncompressed data that could have been encoded
@return								Maximum size of compressed data that Compress() could have made
```

<a id="sym-1207459"></a>

## FOodleDataCompression::Compress

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 180 · prototype

```
int64 FOodleDataCompression::Compress(void * OutCompressedData,int64 CompressedBufferSize,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks=false,int64 DictionaryBackup=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188925)

Комментарий исходника

```
Encode provided data with chosen Compressor and Level
CompressedBufferSize must be >= CompressedBufferSizeNeeded(UncompressedSize)
use CompressParallel instead if buffer can ever be large

@param	OutCompressedData			output buffer where compressed data is written
@param	CompressedBufferSize		bytes available to write in OutCompressedData
@param	InUncompressedData			input buffer containing data to compress
@param	UncompressedSize			number of bytes in InUncompressedData to read
@param	Compressor					ECompressor to encode with (this is saved in the stream)
@param	Level						ECompressionLevel to encode with (this is not saved in the stream)
@param	CompressIndependentChunks	(optional) should chunks be made independent (allows for parallel decode)
@param	DictionaryBackup			(optional) number of bytes preceding InUncompressedData which should be used for dictionary preload
@return								Compressed size written or zero for failure
```

<a id="sym-1207460"></a>

## FOodleDataCompression::CompressParallel

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 213 · prototype

```
int64 FOodleDataCompression::CompressParallel(void * OutCompressedData,int64 CompressedBufferSize,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks=false,int64 MinChunkSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188933)

Комментарий исходника

```
Encode provided data with chosen Compressor and Level, using multiple threads for large buffers
CompressedBufferSize must be >= CompressedBufferSizeNeeded(UncompressedSize)
CompressParallel can be used in all cases instead of Compress
it is fast even on small buffers (will just run synchronously on the calling thread)
The output made by this function is a single compressed stream of the same format as Compress()
can be decoded with either Decompress or DecompressParallel
DecompressParallel can only parallelize if CompressIndependentChunks is true at encode time
NOTE: CompressIndependentChunks and small MinChunkSize do hurt compression ratio (compared to non-parallel Compress)

@param	OutCompressedData			output buffer where compressed data is written
@param	CompressedBufferSize		bytes available to write in OutCompressedData
@param	InUncompressedData			input buffer containing data to compress
@param	UncompressedSize			number of bytes in InUncompressedData to read
@param	Compressor					ECompressor to encode with (this is saved in the stream)
@param	Level						ECompressionLevel to encode with (this is not saved in the stream)
@param	CompressIndependentChunks	(optional) should chunks be made independent (allows for parallel decode)
@param	MinChunkSize				minimum chunk size; making this larger (eg. 16 MB) increases compression ratio but hurts parallelism; only used if CompressIndependentChunks is false
@return								Compressed size written or zero for failure

Calling Compress() or CompressParallel() does not affect whether or not the data can be decoded parallel.
That is controlled by CompressIndependentChunks.
The choice of Compress vs CompressParallel affects encode speed and compression ratio.
CompressParallel lets you sacrifice some compression ratio for faster encodes.
```

<a id="sym-1207461"></a>

## FOodleDataCompression::CompressParallel

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 244 · prototype

```
int64 FOodleDataCompression::CompressParallel(TArray64<uint8> & OutCompressedData,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks=false,int64 MinChunkSize=0)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188934)

Комментарий исходника

```
Encode provided data with chosen Compressor and Level, using multiple threads for large buffers
CompressedBufferSize must be >= CompressedBufferSizeNeeded(UncompressedSize)
CompressParallel can be used in all cases instead of Compress
it is fast even on small buffers (will just run synchronously on the calling thread)
The output made by this function is a single compressed stream of the same format as Compress()
can be decoded with either Decompress or DecompressParallel
DecompressParallel can only parallelize if CompressIndependentChunks is true at encode time
NOTE: CompressIndependentChunks and small MinChunkSize do hurt compression ratio (compared to non-parallel Compress)

@param	OutCompressedData			output buffer where compressed data is written; array is appended to
@param	InUncompressedData			input buffer containing data to compress
@param	UncompressedSize			number of bytes in InUncompressedData to read
@param	Compressor					ECompressor to encode with (this is saved in the stream)
@param	Level						ECompressionLevel to encode with (this is not saved in the stream)
@param	CompressIndependentChunks	should chunks be made independent (allows for parallel decode)
@param	MinChunkSize				minimum chunk size; making this larger (eg. 16 MB) increases compression ratio but hurts parallelism; only used if CompressIndependentChunks is false
@return								Compressed size written or zero for failure

Calling Compress() or CompressParallel() does not affect whether or not the data can be decoded parallel.
That is controlled by CompressIndependentChunks.
The choice of Compress vs CompressParallel affects encode speed and compression ratio.
CompressParallel lets you sacrifice some compression ratio for faster encodes.
```

<a id="sym-1207462"></a>

## FOodleDataCompression::Decompress

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 264 · prototype

```
bool FOodleDataCompression::Decompress(void * OutUncompressedData,int64 UncompressedSize,const void * InCompressedData,int64 CompressedSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188926)

Комментарий исходника

```
Decode compressed data that was made by Compress

UncompressedSize must match exactly the uncompressed size that was used at encode time.  No partial decodes.

If buffer can ever be large, use DecompressParallel instead

@param	OutUncompressedData		output buffer where uncompressed data is written
@param	UncompressedSize		number of bytes to decompress
@param	InCompressedData		input buffer containing compressed data
@param	CompressedSize			size of the input buffer, must be greater or equal to the number of compressed bytes needed
@return							boolean success
```

<a id="sym-1207463"></a>

## FOodleDataCompression::DecompressParallel

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 286 · prototype

```
bool FOodleDataCompression::DecompressParallel(void * OutUncompressedData,int64 UncompressedSize,const void * InCompressedData,int64 CompressedSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188935)

Комментарий исходника

```
Decode compressed data that was made by Compress, using multiple threads when possible.

UncompressedSize must match exactly the uncompressed size that was used at encode time.  No partial decodes.

There's no penalty to using this on small buffers, it will just decode synchronously on the calling thread in that case.
DecompressParallel can be used to decode data written by Compress or CompressParallel.
DecompressParallel can be used in all places you would call Decompress.

DecompressParallel can only use more than 1 thread if the encoding was done with CompressIndependentChunks = true

@param	OutUncompressedData		output buffer where uncompressed data is written
@param	UncompressedSize		number of bytes to decompress
@param	InCompressedData		input buffer containing compressed data
@param	CompressedSize			size of the input buffer, must be greater or equal to the number of compressed bytes needed
@return							boolean success
```

<a id="sym-1207464"></a>

## FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 292 · prototype

```
void FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188924)

Комментарий исходника

```
from Compression.cpp :
```

<a id="sym-1207465"></a>

## FOodleDataCompression::StartupPreInit

Source/Runtime/Core/Public/Compression/OodleDataCompression.h, строка 295 · prototype

```
void FOodleDataCompression::StartupPreInit()
```

Комментарий исходника

```
from LaunchEngineLoop :
```

<a id="sym-1207466"></a>

## FOodleCompressedArray::CompressData

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 53 · prototype

```
bool FOodleCompressedArray::CompressData(TArray<uint8> & OutCompressed,const void * InData,int32 InDataSize,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188952)

Комментарий исходника

```
Compress an arbitrary data pointer, replacing existing data.

@param OutCompressed		The destination TArray.
@param InData				The memory to compress.
@param InDataSize			The number of bytes in the InData buffer.
@param InCompressor		The Oodle compressor to use. See discussion.
@param InLevel			The compression level to use. See discussion.
@return					Success or failure. Failure is usually bad parameter or out-of-memory.

Oodle exposes two knobs for compression - the compression _type_ and the compression _level_. Type
more or less trades _decompression_ speed for compression ratio, and level more or less trades
_compression_ speed for ratio.

This makes selection very usage case specific, and it's tough to just recommend a one-size-fits-all
parameter set. If you have access to Epic Slack, ask in #oodle-dev. Some more detailed explanation
exists adjacent to the EOodleDataCompressor and EOodleDataCompressionLevel declarations.

For common use cases, reference GetCompressorAndLevelForCommonUsage()

**NOTE** any data that will be staged to a pak/iostore should NOT be compressed, as that system will
compress for you in a manner appropriate for the platform!
```

<a id="sym-1207467"></a>

## FOodleCompressedArray::CompressData64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 54 · prototype

```
bool FOodleCompressedArray::CompressData64(TArray64<uint8> & OutCompressed,const void * InData,int64 InDataSize,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188953)

<a id="sym-1207468"></a>

## FOodleCompressedArray::PeekSizes

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 65 · function

```
int32 FOodleCompressedArray::PeekSizes(TArray<uint8> const & InCompressed,int32 & OutCompressedSize,int32 & OutDecompressedSize)
```

AST · строки 65–90

```
68 Если (InCompressed.Num() < sizeof(int32)*2)
70   Возвращает 0
73 Объявляет — const int32* Sizes = (const int32*)InCompressed.GetData();
74 Записывает в OutDecompressedSize значение Sizes[0]
75 Записывает в OutCompressedSize значение Sizes[1]
77 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
78   Записывает в OutDecompressedSize значение BYTESWAP_ORDER32(OutDecompressedSize)
79   Записывает в OutCompressedSize значение BYTESWAP_ORDER32(OutCompressedSize)
84 Если (OutCompressedSize & 0x80000000)
86   Возвращает 0
89 Возвращает sizeof(int32) * 2
```

<a id="sym-1207469"></a>

## FOodleCompressedArray::PeekSizes64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 91 · function

```
int32 FOodleCompressedArray::PeekSizes64(TArray64<uint8> const & InCompressed,int64 & OutCompressedSize,int64 & OutDecompressedSize)
```

AST · строки 91–140

```
93 Если (InCompressed.Num() < sizeof(int32)*2)
95   Возвращает 0
98 Объявляет — const int32* Sizes = (const int32*)InCompressed.GetData();
99 Объявляет — int32 DecompressedSize32 = Sizes[0];
100 Объявляет — int32 CompressedSize32 = Sizes[1];
102 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
103   Записывает в DecompressedSize32 значение BYTESWAP_ORDER32(DecompressedSize32)
104   Записывает в CompressedSize32 значение BYTESWAP_ORDER32(CompressedSize32)
107 Записывает в OutCompressedSize значение CompressedSize32
108 Записывает в OutDecompressedSize значение DecompressedSize32
112 Если (CompressedSize32 & 0x80000000)
115   Если (InCompressed.Num() < sizeof(int64)*2)
117     Возвращает 0
121   Объявляет — const int64* Sizes64 = (const int64*)InCompressed.GetData();
122   Объявляет — int64 DecompressedSize64 = Sizes64[0];
123   Объявляет — int64 CompressedSize64 = Sizes64[1];
125   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
126     Записывает в DecompressedSize64 значение BYTESWAP_ORDER64(DecompressedSize64)
127     Записывает в CompressedSize64 значение BYTESWAP_ORDER64(CompressedSize64)
131   Обновляет DecompressedSize64 операцией &= с ~0x8000000000000000ULL
133   Записывает в OutDecompressedSize значение DecompressedSize64
134   Записывает в OutCompressedSize значение CompressedSize64
136   Возвращает sizeof(int64) * 2
139 Возвращает sizeof(int32) * 2
```

<a id="sym-1207470"></a>

## FOodleCompressedArray::DecompressToExistingBuffer

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 152 · prototype

```
bool FOodleCompressedArray::DecompressToExistingBuffer(void * InDestinationBuffer,int64 InDestinationBufferSize,TArray<uint8> const & InCompressed)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188954)

Комментарий исходника

```
Decompresses a compressed TArray to a buffer that has already been allocated.

@param InDestinationBuffer		The buffer to contain the decompressed data.
@param InDestinationBufferSize	Allocated size of InDestinationBuffer; if it is not large enough to hold the decompressed data
								(as reported by PeekSizes), this function will return false.
@param InCompressed				A TArray created by one of the FOodleCompressedArray compression functions.
@return							Success or failure. Failure is usually because the FCompressedArray doesn't
								actually contain any data, but might fail because 64 bit is needed.
```

<a id="sym-1207471"></a>

## FOodleCompressedArray::DecompressToExistingBuffer64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 153 · prototype

```
bool FOodleCompressedArray::DecompressToExistingBuffer64(void * InDestinationBuffer,int64 InDestinationBufferSize,TArray64<uint8> const & InCompressed)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188955)

<a id="sym-1207472"></a>

## FOodleCompressedArray::DecompressToAllocatedBuffer

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 165 · prototype

```
bool FOodleCompressedArray::DecompressToAllocatedBuffer(void * & OutDestinationBuffer,int32 & OutDestinationBufferSize,TArray<uint8> const & InCompressed)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188956)

Комментарий исходника

```
Decompresses a compressed TArray to a buffer that will be allocated by this function.

@param OutDestinationBuffer		The pointer to contain the allocated buffer that contains the decompressed
								data.
@param OutDestinationBufferSize	Will recieve the size of the buffer allocated.
@param InCompressed				A TArray created by one of the FOodleCompressedArray compression functions.
@return							Success or failure. Failure is usually because the TArray doesn't
								actually contain any data, but might fail because 64 bit is needed.
```

<a id="sym-1207473"></a>

## FOodleCompressedArray::DecompressToAllocatedBuffer64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 166 · prototype

```
bool FOodleCompressedArray::DecompressToAllocatedBuffer64(void * & OutDestinationBuffer,int64 & OutDestinationBufferSize,TArray64<uint8> const & InCompressed)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188957)

<a id="sym-1207474"></a>

## FOodleCompressedArray::CompressTArray

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 178 · function

```
bool FOodleCompressedArray::CompressTArray(TArray<uint8> & OutCompressed,const TArray<T> & InBuffer,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

AST · строки 178–181

```
180 Возвращает CompressData(OutCompressed, (const void*)InBuffer.GetData(), InBuffer.Num() * sizeof(T), InCompressor, InLevel)
```

<a id="sym-1207475"></a>

## FOodleCompressedArray::CompressTArray64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 183 · function

```
bool FOodleCompressedArray::CompressTArray64(TArray64<uint8> & OutCompressed,const TArray64<T> & InBuffer,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

AST · строки 183–186

```
185 Возвращает CompressData64(OutCompressed, (const void*)InBuffer.GetData(), InBuffer.Num() * sizeof(T), InCompressor, InLevel)
```

<a id="sym-1207476"></a>

## FOodleCompressedArray::DecompressToTArray

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 198 · function

```
bool FOodleCompressedArray::DecompressToTArray(TArray<T> & OutDecompressed,TArray<uint8> const & InCompressed)
```

AST · строки 198–214

```
200 Объявляет — int32 DecompressedSize, CompressedSize;
201 Если (PeekSizes(InCompressed, CompressedSize, DecompressedSize) == 0)
203   Возвращает false
206 Если ((DecompressedSize % sizeof(T)) != 0)
209   Возвращает false
212 Вызывает OutDecompressed.SetNum(DecompressedSize / sizeof(T))
213 Возвращает DecompressToExistingBuffer(OutDecompressed.GetData(),DecompressedSize, InCompressed)
```

<a id="sym-1207477"></a>

## FOodleCompressedArray::DecompressToTArray64

Source/Runtime/Core/Public/Compression/OodleDataCompressionUtil.h, строка 216 · function

```
bool FOodleCompressedArray::DecompressToTArray64(TArray64<T> & OutDecompressed,TArray64<uint8> const & InCompressed)
```

AST · строки 216–232

```
218 Объявляет — int64 DecompressedSize, CompressedSize;
219 Если (PeekSizes64(InCompressed, CompressedSize, DecompressedSize) == 0)
221   Возвращает false
224 Если ((DecompressedSize % sizeof(T)) != 0)
227   Возвращает false
230 Вызывает OutDecompressed.SetNum(DecompressedSize / sizeof(T))
231 Возвращает DecompressToExistingBuffer64(OutDecompressed.GetData(),DecompressedSize, InCompressed)
```

<a id="sym-1207478"></a>

## LZ4_versionNumber

Source/Runtime/Core/Public/Compression/lz4.h, строка 128 · prototype

```
LZ4LIB_API int LZ4_versionNumber(void)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188986)

<a id="sym-1207479"></a>

## LZ4_versionString

Source/Runtime/Core/Public/Compression/lz4.h, строка 129 · prototype

```
LZ4LIB_API const char * LZ4_versionString(void)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188987)

<a id="sym-1207480"></a>

## LZ4_compress_default

Source/Runtime/Core/Public/Compression/lz4.h, строка 175 · prototype

```
LZ4LIB_API int LZ4_compress_default(const char * src,char * dst,int srcSize,int dstCapacity)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189009)

Комментарий исходника

```
! LZ4_compress_default() :
 Compresses 'srcSize' bytes from buffer 'src'
 into already allocated 'dst' buffer of size 'dstCapacity'.
 Compression is guaranteed to succeed if 'dstCapacity' >= LZ4_compressBound(srcSize).
 It also runs faster, so it's a recommended setting.
 If the function cannot compress 'src' into a more limited 'dst' budget,
 compression stops *immediately*, and the function result is zero.
 In which case, 'dst' content is undefined (invalid).
     srcSize : max supported value is LZ4_MAX_INPUT_SIZE.
     dstCapacity : size of buffer 'dst' (which must be already allocated)
    @return  : the number of bytes written into buffer 'dst' (necessarily <= dstCapacity)
               or 0 if compression fails
Note : This function is protected against buffer overflow scenarios (never writes outside 'dst' buffer, nor read outside 'source' buffer).
```

<a id="sym-1207481"></a>

## LZ4_decompress_safe

Source/Runtime/Core/Public/Compression/lz4.h, строка 191 · prototype

```
LZ4LIB_API int LZ4_decompress_safe(const char * src,char * dst,int compressedSize,int dstCapacity)
```

Комментарий исходника

```
! LZ4_decompress_safe() :
 compressedSize : is the exact complete size of the compressed block.
 dstCapacity : is the size of destination buffer (which must be already allocated), presumed an upper bound of decompressed size.
@return : the number of bytes decompressed into destination buffer (necessarily <= dstCapacity)
          If destination buffer is not large enough, decoding will stop and output an error code (negative value).
          If the source stream is detected malformed, the function will stop decoding and return a negative result.
Note 1 : This function is protected against malicious data packets :
         it will never writes outside 'dst' buffer, nor read outside 'source' buffer,
         even if the compressed block is maliciously modified to order the decoder to do these actions.
         In such case, the decoder stops immediately, and considers the compressed block malformed.
Note 2 : compressedSize and dstCapacity must be provided to the function, the compressed block does not contain them.
         The implementation is free to send / store / derive this information in whichever way is most beneficial.
         If there is a need for a different format which bundles together both compressed data and its metadata, consider looking at lz4frame.h instead.
```

<a id="sym-1207482"></a>

## LZ4_compressBound

Source/Runtime/Core/Public/Compression/lz4.h, строка 209 · prototype

```
LZ4LIB_API int LZ4_compressBound(int inputSize)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188988)

Комментарий исходника

```
! LZ4_compressBound() :
Provides the maximum size that LZ4 compression may output in a "worst case" scenario (input data not compressible)
This function is primarily useful for memory allocation purposes (destination buffer size).
Macro LZ4_COMPRESSBOUND() is also provided for compilation-time evaluation (stack memory allocation for example).
Note that LZ4_compress_default() compresses faster when dstCapacity is >= LZ4_compressBound(srcSize)
inputSize  : max supported value is LZ4_MAX_INPUT_SIZE
return : maximum output size in a "worst case" scenario
or 0, if input size is incorrect (too large or negative)
```

<a id="sym-1207483"></a>

## LZ4_compress_fast

Source/Runtime/Core/Public/Compression/lz4.h, строка 219 · prototype

```
LZ4LIB_API int LZ4_compress_fast(const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189008)

Комментарий исходника

```
! LZ4_compress_fast() :
Same as LZ4_compress_default(), but allows selection of "acceleration" factor.
The larger the acceleration value, the faster the algorithm, but also the lesser the compression.
It's a trade-off. It can be fine tuned, with each successive value providing roughly +~3% to speed.
An acceleration value of "1" is the same as regular LZ4_compress_default()
Values <= 0 will be replaced by LZ4_ACCELERATION_DEFAULT (currently == 1, see lz4.c).
Values > LZ4_ACCELERATION_MAX will be replaced by LZ4_ACCELERATION_MAX (currently == 65537, see lz4.c).
```

<a id="sym-1207484"></a>

## LZ4_sizeofState

Source/Runtime/Core/Public/Compression/lz4.h, строка 228 · prototype

```
LZ4LIB_API int LZ4_sizeofState(void)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188989)

Комментарий исходника

```
! LZ4_compress_fast_extState() :
 Same as LZ4_compress_fast(), using an externally allocated memory space for its state.
 Use LZ4_sizeofState() to know how much memory must be allocated,
 and allocate it on 8-bytes boundaries (using `malloc()` typically).
 Then, provide this buffer as `void* state` to compression function.
```

<a id="sym-1207485"></a>

## LZ4_compress_fast_extState

Source/Runtime/Core/Public/Compression/lz4.h, строка 229 · prototype

```
LZ4LIB_API int LZ4_compress_fast_extState(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189006)

<a id="sym-1207486"></a>

## LZ4_compress_destSize

Source/Runtime/Core/Public/Compression/lz4.h, строка 255 · prototype

```
LZ4LIB_API int LZ4_compress_destSize(const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189011)

Комментарий исходника

```
! LZ4_compress_destSize() :
 Reverse the logic : compresses as much data as possible from 'src' buffer
 into already allocated buffer 'dst', of size >= 'targetDestSize'.
 This function either compresses the entire 'src' content into 'dst' if it's large enough,
 or fill 'dst' buffer completely with as much data as possible from 'src'.
 note: acceleration parameter is fixed to "default".

*srcSizePtr : will be modified to indicate how many bytes where read from 'src' to fill 'dst'.
              New value is necessarily <= input value.
@return : Nb bytes written into 'dst' (necessarily <= targetDestSize)
          or 0 if compression fails.

Note : from v1.8.2 to v1.9.1, this function had a bug (fixed un v1.9.2+):
       the produced compressed content could, in specific circumstances,
       require to be decompressed into a destination buffer larger
       by at least 1 byte than the content to decompress.
       If an application uses `LZ4_compress_destSize()`,
       it's highly recommended to update liblz4 to v1.9.2 or better.
       If this can't be done or ensured,
       the receiving decompression function should provide
       a dstCapacity which is > decompressedSize, by at least 1 byte.
       See https://github.com/lz4/lz4/issues/859 for details
```

<a id="sym-1207487"></a>

## LZ4_decompress_safe_partial

Source/Runtime/Core/Public/Compression/lz4.h, строка 292 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_partial(const char * src,char * dst,int srcSize,int targetOutputSize,int dstCapacity)
```

Комментарий исходника

```
! LZ4_decompress_safe_partial() :
 Decompress an LZ4 compressed block, of size 'srcSize' at position 'src',
 into destination buffer 'dst' of size 'dstCapacity'.
 Up to 'targetOutputSize' bytes will be decoded.
 The function stops decoding on reaching this objective.
 This can be useful to boost performance
 whenever only the beginning of a block is required.

@return : the number of bytes decoded in `dst` (necessarily <= targetOutputSize)
          If source stream is detected malformed, function returns a negative result.

 Note 1 : @return can be < targetOutputSize, if compressed block contains less data.

 Note 2 : targetOutputSize must be <= dstCapacity

 Note 3 : this function effectively stops decoding on reaching targetOutputSize,
          so dstCapacity is kind of redundant.
          This is because in older versions of this function,
          decoding operation would still write complete sequences.
          Therefore, there was no guarantee that it would stop writing at exactly targetOutputSize,
          it could write more bytes, though only up to dstCapacity.
          Some "margin" used to be required for this operation to work properly.
          Thankfully, this is no longer necessary.
          The function nonetheless keeps the same signature, in an effort to preserve API compatibility.

 Note 4 : If srcSize is the exact size of the block,
          then targetOutputSize can be any value,
          including larger than the block's decompressed size.
          The function will, at most, generate block's decompressed size.

 Note 5 : If srcSize is _larger_ than block's compressed size,
          then targetOutputSize **MUST** be <= block's decompressed size.
          Otherwise, *silent corruption will occur*.
```

<a id="sym-1207488"></a>

## LZ4_createStream

Source/Runtime/Core/Public/Compression/lz4.h, строка 315 · prototype

```
LZ4LIB_API LZ4_stream_t * LZ4_createStream(void)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189012)

<a id="sym-1207489"></a>

## LZ4_freeStream

Source/Runtime/Core/Public/Compression/lz4.h, строка 316 · prototype

```
LZ4LIB_API int LZ4_freeStream(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189017)

<a id="sym-1207490"></a>

## LZ4_resetStream_fast

Source/Runtime/Core/Public/Compression/lz4.h, строка 342 · prototype

```
LZ4LIB_API void LZ4_resetStream_fast(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189016)

Комментарий исходника

```
! LZ4_resetStream_fast() : v1.9.0+
 Use this to prepare an LZ4_stream_t for a new chain of dependent blocks
 (e.g., LZ4_compress_fast_continue()).

 An LZ4_stream_t must be initialized once before usage.
 This is automatically done when created by LZ4_createStream().
 However, should the LZ4_stream_t be simply declared on stack (for example),
 it's necessary to initialize it first, using LZ4_initStream().

 After init, start any new stream with LZ4_resetStream_fast().
 A same LZ4_stream_t can be re-used multiple times consecutively
 and compress multiple streams,
 provided that it starts each new stream with LZ4_resetStream_fast().

 LZ4_resetStream_fast() is much faster than LZ4_initStream(),
 but is not compatible with memory regions containing garbage data.

 Note: it's only useful to call LZ4_resetStream_fast()
       in the context of streaming compression.
       The *extState* functions perform their own resets.
       Invoking LZ4_resetStream_fast() before is redundant, and even counterproductive.
```

<a id="sym-1207491"></a>

## LZ4_loadDict

Source/Runtime/Core/Public/Compression/lz4.h, строка 355 · prototype

```
LZ4LIB_API int LZ4_loadDict(LZ4_stream_t * streamPtr,const char * dictionary,int dictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189018)

Комментарий исходника

```
! LZ4_loadDict() :
 Use this function to reference a static dictionary into LZ4_stream_t.
 The dictionary must remain available during compression.
 LZ4_loadDict() triggers a reset, so any previous data will be forgotten.
 The same dictionary will have to be loaded on decompression side for successful decoding.
 Dictionary are useful for better compression of small data (KB range).
 While LZ4 accept any input as dictionary,
 results are generally better when using Zstandard's Dictionary Builder.
 Loading a size of 0 is allowed, and is the same as reset.
@return : loaded dictionary size, in bytes (necessarily <= 64 KB)
```

<a id="sym-1207492"></a>

## LZ4_compress_fast_continue

Source/Runtime/Core/Public/Compression/lz4.h, строка 380 · prototype

```
LZ4LIB_API int LZ4_compress_fast_continue(LZ4_stream_t * streamPtr,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189021)

Комментарий исходника

```
! LZ4_compress_fast_continue() :
 Compress 'src' content using data from previously compressed blocks, for better compression ratio.
'dst' buffer must be already allocated.
 If dstCapacity >= LZ4_compressBound(srcSize), compression is guaranteed to succeed, and runs faster.

@return : size of compressed block
          or 0 if there is an error (typically, cannot fit into 'dst').

 Note 1 : Each invocation to LZ4_compress_fast_continue() generates a new block.
          Each block has precise boundaries.
          Each block must be decompressed separately, calling LZ4_decompress_*() with relevant metadata.
          It's not possible to append blocks together and expect a single invocation of LZ4_decompress_*() to decompress them together.

 Note 2 : The previous 64KB of source data is __assumed__ to remain present, unmodified, at same address in memory !

 Note 3 : When input is structured as a double-buffer, each buffer can have any size, including < 64 KB.
          Make sure that buffers are separated, by at least one byte.
          This construction ensures that each block only depends on previous block.

 Note 4 : If input buffer is a ring-buffer, it can have any size, including < 64 KB.

 Note 5 : After an error, the stream status is undefined (invalid), it can only be reset or freed.
```

<a id="sym-1207493"></a>

## LZ4_saveDict

Source/Runtime/Core/Public/Compression/lz4.h, строка 389 · prototype

```
LZ4LIB_API int LZ4_saveDict(LZ4_stream_t * streamPtr,char * safeBuffer,int maxDictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189023)

Комментарий исходника

```
! LZ4_saveDict() :
 If last 64KB data cannot be guaranteed to remain available at its current memory location,
 save it into a safer place (char* safeBuffer).
 This is schematically equivalent to a memcpy() followed by LZ4_loadDict(),
 but is much faster, because LZ4_saveDict() doesn't need to rebuild tables.
@return : saved dictionary size in bytes (necessarily <= maxDictSize), or 0 if error.
```

<a id="sym-1207494"></a>

## LZ4_createStreamDecode

Source/Runtime/Core/Public/Compression/lz4.h, строка 404 · prototype

```
LZ4LIB_API LZ4_streamDecode_t * LZ4_createStreamDecode(void)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189040)

<a id="sym-1207495"></a>

## LZ4_freeStreamDecode

Source/Runtime/Core/Public/Compression/lz4.h, строка 405 · prototype

```
LZ4LIB_API int LZ4_freeStreamDecode(LZ4_streamDecode_t * LZ4_stream)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189041)

<a id="sym-1207496"></a>

## LZ4_setStreamDecode

Source/Runtime/Core/Public/Compression/lz4.h, строка 416 · prototype

```
LZ4LIB_API int LZ4_setStreamDecode(LZ4_streamDecode_t * LZ4_streamDecode,const char * dictionary,int dictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189042)

Комментарий исходника

```
! LZ4_setStreamDecode() :
 An LZ4_streamDecode_t context can be allocated once and re-used multiple times.
 Use this function to start decompression of a new stream of blocks.
 A dictionary can optionally be set. Use NULL or size 0 for a reset order.
 Dictionary is presumed stable : it must remain accessible and unmodified during next decompression.
@return : 1 if OK, 0 if error
```

<a id="sym-1207497"></a>

## LZ4_decoderRingBufferSize

Source/Runtime/Core/Public/Compression/lz4.h, строка 429 · prototype

```
LZ4LIB_API int LZ4_decoderRingBufferSize(int maxBlockSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189043)

Комментарий исходника

```
! LZ4_decoderRingBufferSize() : v1.8.2+
 Note : in a ring buffer scenario (optional),
 blocks are presumed decompressed next to each other
 up to the moment there is not enough remaining space for next block (remainingSize < maxBlockSize),
 at which stage it resumes from beginning of ring buffer.
 When setting such a ring buffer for streaming decompression,
 provides the minimum size of this ring buffer
 to be compatible with any source respecting maxBlockSize condition.
@return : minimum ring buffer size,
          or 0 if there is an error (invalid maxBlockSize).
```

<a id="sym-1207498"></a>

## LZ4_decompress_safe_continue

Source/Runtime/Core/Public/Compression/lz4.h, строка 458 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * src,char * dst,int srcSize,int dstCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207499"></a>

## LZ4_decompress_safe_usingDict

Source/Runtime/Core/Public/Compression/lz4.h, строка 472 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_usingDict(const char * src,char * dst,int srcSize,int dstCapacity,const char * dictStart,int dictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189046)

<a id="sym-1207500"></a>

## LZ4_decompress_safe_partial_usingDict

Source/Runtime/Core/Public/Compression/lz4.h, строка 477 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_partial_usingDict(const char * src,char * dst,int compressedSize,int targetOutputSize,int maxOutputSize,const char * dictStart,int dictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189047)

<a id="sym-1207501"></a>

## LZ4_compress_fast_extState_fastReset

Source/Runtime/Core/Public/Compression/lz4.h, строка 531 · prototype

```
LZ4LIB_STATIC_API int LZ4_compress_fast_extState_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189007)

Комментарий исходника

```
! LZ4_compress_fast_extState_fastReset() :
 A variant of LZ4_compress_fast_extState().

 Using this variant avoids an expensive initialization step.
 It is only safe to call if the state buffer is known to be correctly initialized already
 (see above comment on LZ4_resetStream_fast() for a definition of "correctly initialized").
 From a high level, the difference is that
 this function initializes the provided state with a call to something like LZ4_resetStream_fast()
 while LZ4_compress_fast_extState() starts with a call to LZ4_resetStream().
```

<a id="sym-1207502"></a>

## LZ4_attach_dictionary

Source/Runtime/Core/Public/Compression/lz4.h, строка 560 · prototype

```
LZ4LIB_STATIC_API void LZ4_attach_dictionary(LZ4_stream_t * workingStream,const LZ4_stream_t * dictionaryStream)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189019)

<a id="sym-1207503"></a>

## LZ4_initStream

Source/Runtime/Core/Public/Compression/lz4.h, строка 694 · prototype

```
LZ4LIB_API LZ4_stream_t * LZ4_initStream(void * buffer,size_t size)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189014)

Комментарий исходника

```
! LZ4_initStream() : v1.9.0+
 An LZ4_stream_t structure must be initialized at least once.
 This is automatically done when invoking LZ4_createStream(),
 but it's not when the structure is simply declared on stack (for example).

 Use LZ4_initStream() to properly initialize a newly declared LZ4_stream_t.
 It can also initialize any arbitrary buffer of sufficient size,
 and will @return a pointer of proper type upon initialization.

 Note : initialization fails if size and alignment conditions are not respected.
        In which case, the function will @return NULL.
 Note2: An LZ4_stream_t structure guarantees correct alignment and size.
 Note3: Before v1.9.0, use LZ4_resetStream() instead
```

<a id="sym-1207504"></a>

## LZ4_resetStream

Source/Runtime/Core/Public/Compression/lz4.h, строка 721 · prototype

```
LZ4LIB_API void LZ4_resetStream(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189015)

Комментарий исходника

```
! LZ4_resetStream() :
 An LZ4_stream_t structure must be initialized at least once.
 This is done with LZ4_initStream(), or LZ4_resetStream().
 Consider switching to LZ4_initStream(),
 invoking LZ4_resetStream() will trigger deprecation warnings in the future.
```

<a id="sym-1207505"></a>

## LZ4_compress_HC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 69 · prototype

```
LZ4LIB_API int LZ4_compress_HC(const char * src,char * dst,int srcSize,int dstCapacity,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189086)

Комментарий исходника

```
! LZ4_compress_HC() :
 Compress data from `src` into `dst`, using the powerful but slower "HC" algorithm.
`dst` must be already allocated.
 Compression is guaranteed to succeed if `dstCapacity >= LZ4_compressBound(srcSize)` (see "lz4.h")
 Max supported `srcSize` value is LZ4_MAX_INPUT_SIZE (see "lz4.h")
`compressionLevel` : any value between 1 and LZ4HC_CLEVEL_MAX will work.
                     Values > LZ4HC_CLEVEL_MAX behave the same as LZ4HC_CLEVEL_MAX.
@return : the number of bytes written into 'dst'
          or 0 if compression fails.
```

<a id="sym-1207506"></a>

## LZ4_sizeofStateHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 82 · prototype

```
LZ4LIB_API int LZ4_sizeofStateHC(void)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189082)

Комментарий исходника

```
! LZ4_compress_HC_extStateHC() :
 Same as LZ4_compress_HC(), but using an externally allocated memory segment for `state`.
`state` size is provided by LZ4_sizeofStateHC().
 Memory segment must be aligned on 8-bytes boundaries (which a normal malloc() should do properly).
```

<a id="sym-1207507"></a>

## LZ4_compress_HC_extStateHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 83 · prototype

```
LZ4LIB_API int LZ4_compress_HC_extStateHC(void * stateHC,const char * src,char * dst,int srcSize,int maxDstSize,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189085)

<a id="sym-1207508"></a>

## LZ4_compress_HC_destSize

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 94 · prototype

```
LZ4LIB_API int LZ4_compress_HC_destSize(void * stateHC,const char * src,char * dst,int * srcSizePtr,int targetDstSize,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189087)

Комментарий исходника

```
! LZ4_compress_HC_destSize() : v1.9.0+
 Will compress as much data as possible from `src`
 to fit into `targetDstSize` budget.
 Result is provided in 2 parts :
@return : the number of bytes written into 'dst' (necessarily <= targetDstSize)
          or 0 if compression fails.
`srcSizePtr` : on success, *srcSizePtr is updated to indicate how much bytes were read from `src`
```

<a id="sym-1207509"></a>

## LZ4_createStreamHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 112 · prototype

```
LZ4LIB_API LZ4_streamHC_t * LZ4_createStreamHC(void)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189088)

Комментарий исходника

```
! LZ4_createStreamHC() and LZ4_freeStreamHC() :
 These functions create and release memory for LZ4 HC streaming state.
 Newly created states are automatically initialized.
 A same state can be used multiple times consecutively,
 starting with LZ4_resetStreamHC_fast() to start a new stream of blocks.
```

<a id="sym-1207510"></a>

## LZ4_freeStreamHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 113 · prototype

```
LZ4LIB_API int LZ4_freeStreamHC(LZ4_streamHC_t * streamHCPtr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189089)

<a id="sym-1207511"></a>

## LZ4_resetStreamHC_fast

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 158 · prototype

```
LZ4LIB_API void LZ4_resetStreamHC_fast(LZ4_streamHC_t * streamHCPtr,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189092)

<a id="sym-1207512"></a>

## LZ4_loadDictHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 159 · prototype

```
LZ4LIB_API int LZ4_loadDictHC(LZ4_streamHC_t * streamHCPtr,const char * dictionary,int dictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189095)

<a id="sym-1207513"></a>

## LZ4_compress_HC_continue

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 161 · prototype

```
LZ4LIB_API int LZ4_compress_HC_continue(LZ4_streamHC_t * streamHCPtr,const char * src,char * dst,int srcSize,int maxDstSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189099)

<a id="sym-1207514"></a>

## LZ4_compress_HC_continue_destSize

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 175 · prototype

```
LZ4LIB_API int LZ4_compress_HC_continue_destSize(LZ4_streamHC_t * LZ4_streamHCPtr,const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189100)

Комментарий исходника

```
! LZ4_compress_HC_continue_destSize() : v1.9.0+
 Similar to LZ4_compress_HC_continue(),
 but will read as much data as possible from `src`
 to fit into `targetDstSize` budget.
 Result is provided into 2 parts :
@return : the number of bytes written into 'dst' (necessarily <= targetDstSize)
          or 0 if compression fails.
`srcSizePtr` : on success, *srcSizePtr will be updated to indicate how much bytes were read from `src`.
          Note that this function may not consume the entire input.
```

<a id="sym-1207515"></a>

## LZ4_saveDictHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 179 · prototype

```
LZ4LIB_API int LZ4_saveDictHC(LZ4_streamHC_t * streamHCPtr,char * safeBuffer,int maxDictSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189101)

<a id="sym-1207516"></a>

## LZ4_initStreamHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 248 · prototype

```
LZ4LIB_API LZ4_streamHC_t * LZ4_initStreamHC(void * buffer,size_t size)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189090)

Комментарий исходника

```
LZ4_initStreamHC() : v1.9.0+
Required before first use of a statically allocated LZ4_streamHC_t.
Before v1.9.0 : use LZ4_resetStreamHC() instead
```

<a id="sym-1207517"></a>

## LZ4_resetStreamHC

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 258 · prototype

```
LZ4LIB_API void LZ4_resetStreamHC(LZ4_streamHC_t * streamHCPtr,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189091)

Комментарий исходника

```
LZ4_resetStreamHC() is now replaced by LZ4_initStreamHC().
The intention is to emphasize the difference with LZ4_resetStreamHC_fast(),
which is now the recommended function to start a new stream of blocks,
but cannot be used to initialize a memory segment containing arbitrary garbage data.

It is recommended to switch to LZ4_initStreamHC().
LZ4_resetStreamHC() will generate deprecation warnings in a future version.
```

<a id="sym-1207518"></a>

## LZ4_setCompressionLevel

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 292 · prototype

```
LZ4LIB_STATIC_API void LZ4_setCompressionLevel(LZ4_streamHC_t * LZ4_streamHCPtr,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189093)

Комментарий исходника

```
! LZ4_setCompressionLevel() : v1.8.0+ (experimental)
 It's possible to change compression level
 between successive invocations of LZ4_compress_HC_continue*()
 for dynamic adaptation.
```

<a id="sym-1207519"></a>

## LZ4_favorDecompressionSpeed

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 299 · prototype

```
LZ4LIB_STATIC_API void LZ4_favorDecompressionSpeed(LZ4_streamHC_t * LZ4_streamHCPtr,int favor)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189094)

Комментарий исходника

```
! LZ4_favorDecompressionSpeed() : v1.8.2+ (experimental)
 Opt. Parser will favor decompression speed over compression ratio.
 Only applicable to levels >= LZ4HC_CLEVEL_OPT_MIN.
```

<a id="sym-1207520"></a>

## LZ4_resetStreamHC_fast

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 325 · prototype

```
LZ4LIB_STATIC_API void LZ4_resetStreamHC_fast(LZ4_streamHC_t * LZ4_streamHCPtr,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189092)

Комментарий исходника

```
! LZ4_resetStreamHC_fast() : v1.9.0+
 When an LZ4_streamHC_t is known to be in a internally coherent state,
 it can often be prepared for a new compression with almost no work, only
 sometimes falling back to the full, expensive reset that is always required
 when the stream is in an indeterminate state (i.e., the reset performed by
 LZ4_resetStreamHC()).

 LZ4_streamHCs are guaranteed to be in a valid state when:
 - returned from LZ4_createStreamHC()
 - reset by LZ4_resetStreamHC()
 - memset(stream, 0, sizeof(LZ4_streamHC_t))
 - the stream was in a valid state and was reset by LZ4_resetStreamHC_fast()
 - the stream was in a valid state and was then used in any compression call
   that returned success
 - the stream was in an indeterminate state and was used in a compression
   call that fully reset the state (LZ4_compress_HC_extStateHC()) and that
   returned success

 Note:
 A stream that was last used in a compression call that returned an error
 may be passed to this function. However, it will be fully reset, which will
 clear any existing history and settings from the context.
```

<a id="sym-1207521"></a>

## LZ4_compress_HC_extStateHC_fastReset

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 339 · prototype

```
LZ4LIB_STATIC_API int LZ4_compress_HC_extStateHC_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int compressionLevel)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189084)

Комментарий исходника

```
! LZ4_compress_HC_extStateHC_fastReset() :
 A variant of LZ4_compress_HC_extStateHC().

 Using this variant avoids an expensive initialization step. It is only safe
 to call if the state buffer is known to be correctly initialized already
 (see above comment on LZ4_resetStreamHC_fast() for a definition of
 "correctly initialized"). From a high level, the difference is that this
 function initializes the provided state with a call to
 LZ4_resetStreamHC_fast() while LZ4_compress_HC_extStateHC() starts with a
 call to LZ4_resetStreamHC().
```

<a id="sym-1207522"></a>

## LZ4_attach_HC_dictionary

Source/Runtime/Core/Public/Compression/lz4hc.h, строка 370 · prototype

```
LZ4LIB_STATIC_API void LZ4_attach_HC_dictionary(LZ4_streamHC_t * working_stream,const LZ4_streamHC_t * dictionary_stream)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189096)

Комментарий исходника

```
! LZ4_attach_HC_dictionary() :
 This is an experimental API that allows for the efficient use of a
 static dictionary many times.

 Rather than re-loading the dictionary buffer into a working context before
 each compression, or copying a pre-loaded dictionary's LZ4_streamHC_t into a
 working LZ4_streamHC_t, this function introduces a no-copy setup mechanism,
 in which the working stream references the dictionary stream in-place.

 Several assumptions are made about the state of the dictionary stream.
 Currently, only streams which have been prepared by LZ4_loadDictHC() should
 be expected to work.

 Alternatively, the provided dictionary stream pointer may be NULL, in which
 case any existing dictionary stream is unset.

 A dictionary should only be attached to a stream without any history (i.e.,
 a stream that has just been reset).

 The dictionary will remain attached to the working stream only for the
 current stream session. Calls to LZ4_resetStreamHC(_fast) will remove the
 dictionary context association from the working stream. The dictionary
 stream (and source buffer) must remain in-place / accessible / unchanged
 through the lifetime of the stream session.
```

<a id="sym-1207523"></a>

## UE::Private::CompleteType::CheckCompleteType

Source/Runtime/Core/Public/Concepts/CompleteType.h, строка 10 · function

```
bool UE::Private::CompleteType::CheckCompleteType()
```

AST · строки 10–14

```
12 Вызывает UE_STATIC_ASSERT_COMPLETE_TYPE(T, "Expected a complete type")
13 Возвращает true
```

<a id="sym-1207524"></a>

## UE::Private::ConvertibleTo::IsConvertibleToComplete

Source/Runtime/Core/Public/Concepts/ConvertibleTo.h, строка 25 · function

```
bool UE::Private::ConvertibleTo::IsConvertibleToComplete()
```

AST с фрагментами · строки 25–33

```
29 Фрагмент с неоднозначным синтаксисом — UE_STATIC_ASSERT_COMPLETE_TYPE(typename TRemoveAllCVPtrRef<From>::Type,
29 Операция — "Trying to test convertibility against a type that's incomplete"
30 Фрагмент с неоднозначным синтаксисом — UE_STATIC_ASSERT_COMPLETE_TYPE(typename TRemoveAllCVPtrRef<To >::Type,
30 Операция — "Trying to test convertibility against a type that's incomplete"
32 Возвращает std::is_convertible_v<From, To>
```

<a id="sym-1207525"></a>

## UE::Private::ConvertibleTo::IsConvertibleTo

Source/Runtime/Core/Public/Concepts/ConvertibleTo.h, строка 39 · function

```
bool UE::Private::ConvertibleTo::IsConvertibleTo()
```

AST · строки 39–95

```
42 Если (std::is_pointer_v<From> && std::is_pointer_v<To>)
44   Операция — using FromType = std::remove_pointer_t<From>;
45   Операция — using ToType = std::remove_pointer_t<To>;
48   Если ((std::is_const_v<FromType> && !std::is_const_v<ToType>) || (std::is_volatile_v<FromType> && !std::is_volatile_v<ToType>))
50     Возвращает false
53   Иначе
53     Если (std::is_same_v<const volatile FromType, const volatile ToType>)
55       Возвращает true
58     Иначе
58       Если (std::is_void_v<ToType>)
60         Возвращает !std::is_function_v<FromType>
63       Иначе
65         Возвращает IsConvertibleToComplete<From, To>()
69 Иначе
69   Если (std::is_lvalue_reference_v<From> && std::is_lvalue_reference_v<To>)
71     Операция — using FromType = std::remove_reference_t<From>;
72     Операция — using ToType = std::remove_reference_t<To>;
75     Если ((std::is_const_v<FromType> && !std::is_const_v<ToType>) || (std::is_volatile_v<FromType> && !std::is_volatile_v<ToType>))
77       Возвращает false
80     Иначе
80       Если (std::is_same_v<const volatile FromType, const volatile ToType>)
82         Возвращает true
85       Иначе
87         Возвращает IsConvertibleToComplete<From, To>()
91   Иначе
93     Возвращает IsConvertibleToComplete<From, To>()
```

<a id="sym-1207526"></a>

## UE::Private::DynamicDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicDelegate.h, строка 14 · prototype

```
void UE::Private::DynamicDelegate::Resolve(const volatile TDynamicDelegate<FuncType,ThreadSafetyMode> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207527"></a>

## UE::Private::DynamicDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicDelegate.h, строка 16 · prototype

```
void UE::Private::DynamicDelegate::Resolve(...)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207528"></a>

## UE::UE::Private::DynamicDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicDelegate.h, строка 28 · prototype

```
UE::UE::Private::DynamicDelegate::Resolve(Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207529"></a>

## UE::Private::DynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicMulticastDelegate.h, строка 14 · prototype

```
void UE::Private::DynamicMulticastDelegate::Resolve(const volatile TDynamicMulticastDelegate<FuncType,ThreadSafetyMode> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207530"></a>

## UE::Private::DynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicMulticastDelegate.h, строка 16 · prototype

```
void UE::Private::DynamicMulticastDelegate::Resolve(...)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207531"></a>

## UE::UE::Private::DynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/DynamicMulticastDelegate.h, строка 28 · prototype

```
UE::UE::Private::DynamicMulticastDelegate::Resolve(Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207532"></a>

## CEqualityComparableWith::Requires

Source/Runtime/Core/Public/Concepts/EqualityComparable.h, строка 12 · prototype

```
decltype(Result=A==B,Result=B==A,Result=A!=B,Result=B!=A) CEqualityComparableWith::Requires(bool & Result,const T & A,const U & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207533"></a>

## CEqualityComparable::Requires

Source/Runtime/Core/Public/Concepts/EqualityComparable.h, строка 25 · prototype

```
decltype(Refines<CEqualityComparableWith,T,T> ()) CEqualityComparable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1207534"></a>

## CGetTypeHashable::Requires

Source/Runtime/Core/Public/Concepts/GetTypeHashable.h, строка 13 · prototype

```
decltype(Result=GetTypeHash (Val)) CGetTypeHashable::Requires(uint32 & Result,const T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207535"></a>

## CInsertable::Requires

Source/Runtime/Core/Public/Concepts/Insertable.h, строка 11 · prototype

```
decltype(Dest<<Val) CInsertable::Requires(DestType Dest,T & Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207536"></a>

## UE::Core::Iterable::Private::Begin

Source/Runtime/Core/Public/Concepts/Iterable.h, строка 13 · prototype

```
decltype(begin ((T &&)Range)) UE::Core::Iterable::Private::Begin(T && Range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207537"></a>

## UE::Core::Iterable::Private::End

Source/Runtime/Core/Public/Concepts/Iterable.h, строка 16 · prototype

```
decltype(end ((T &&)Range)) UE::Core::Iterable::Private::End(T && Range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207538"></a>

## CIterable::Requires

Source/Runtime/Core/Public/Concepts/Iterable.h, строка 27 · prototype

```
decltype(UE::Core::Iterable::Private::Begin ((T &&)Val),UE::Core::Iterable::Private::End ((T &&)Val)) CIterable::Requires(T && Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207539"></a>

## UE::Private::SparseDynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/SparseDynamicMulticastDelegate.h, строка 14 · prototype

```
void UE::Private::SparseDynamicMulticastDelegate::Resolve(const volatile TSparseDynamicDelegate<MulticastDelegate,OwningClass,DelegateInfoClass> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207540"></a>

## UE::Private::SparseDynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/SparseDynamicMulticastDelegate.h, строка 16 · prototype

```
void UE::Private::SparseDynamicMulticastDelegate::Resolve(...)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207541"></a>

## UE::UE::Private::SparseDynamicMulticastDelegate::Resolve

Source/Runtime/Core/Public/Concepts/SparseDynamicMulticastDelegate.h, строка 28 · prototype

```
UE::UE::Private::SparseDynamicMulticastDelegate::Resolve(Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207542"></a>

## CStaticClassProvider::Requires

Source/Runtime/Core/Public/Concepts/StaticClassProvider.h, строка 13 · prototype

```
decltype(ClassRef=T::StaticClass ()) CStaticClassProvider::Requires(UClass * & ClassRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207543"></a>

## CStaticStructProvider::Requires

Source/Runtime/Core/Public/Concepts/StaticStructProvider.h, строка 13 · prototype

```
decltype(StructRef=T::StaticStruct ()) CStaticStructProvider::Requires(UScriptStruct * & StructRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207544"></a>

## UE::Core::Private::TAdderVTable::TAdderVTable

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 44 · function

```
UE::Core::Private::TAdderVTable::TAdderVTable(void (* InAddConstRef)(void * ContainerPtr,const T & Val),void (* InAddRValueRef)(void * ContainerPtr,T && Val))
```

AST · строки 44–48

```
45 Инициализирует — : AddConstRef(InAddConstRef) , AddRValueRef(InAddRValueRef)
47 Пустое тело функции.
```

<a id="sym-1207545"></a>

## UE::Core::Private::TAdderReserverVTable::TAdderReserverVTable

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 57 · function

```
UE::Core::Private::TAdderReserverVTable::TAdderReserverVTable(void (* InAddConstRef)(void * ContainerPtr,const T & Val),void (* InAddRValueRef)(void * ContainerPtr,T && Val),SizeType (* InNum)(const void * ContainerPtr),void (* InReserve)(void * ContainerPtr,SizeType Size))
```

AST · строки 57–62

```
58 Инициализирует — : TAdderVTable<T>(InAddConstRef, InAddRValueRef) , Num(InNum) , Reserve(InReserve)
61 Пустое тело функции.
```

<a id="sym-1207546"></a>

## UE::Core::Private::TAdderVTableImpl::AddConstRef

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 71 · function

```
void UE::Core::Private::TAdderVTableImpl::AddConstRef(void * ContainerPtr,const T & Val)
```

AST · строки 71–74

```
73 Вызывает ((ContainerType*)ContainerPtr)->Add(Val)
```

<a id="sym-1207547"></a>

## UE::Core::Private::TAdderVTableImpl::AddRValueRef

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 76 · function

```
void UE::Core::Private::TAdderVTableImpl::AddRValueRef(void * ContainerPtr,T && Val)
```

AST · строки 76–79

```
78 Вызывает ((ContainerType*)ContainerPtr)->Add((T&&)Val)
```

<a id="sym-1207548"></a>

## UE::Core::Private::TAdderReserverVTableImpl::Num

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 85 · function

```
SizeType UE::Core::Private::TAdderReserverVTableImpl::Num(const void * ContainerPtr)
```

AST · строки 85–88

```
87 Возвращает ((const ContainerType*)ContainerPtr)->Num()
```

<a id="sym-1207549"></a>

## UE::Core::Private::TAdderReserverVTableImpl::Reserve

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 90 · function

```
void UE::Core::Private::TAdderReserverVTableImpl::Reserve(void * ContainerPtr,SizeType Size)
```

AST · строки 90–93

```
92 Вызывает ((ContainerType*)ContainerPtr)->Reserve(Size)
```

<a id="sym-1207550"></a>

## TAdderRef::TAdderRef

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 118 · function

```
UE_NODEBUG TAdderRef::TAdderRef(ContainerType & InContainer UE_LIFETIMEBOUND)
```

Границы Ctags · строки 118–122

```
121 Пустое тело функции.
```

<a id="sym-1207551"></a>

## TAdderRef::Add

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 124 · function

```
UE_NODEBUG void TAdderRef::Add(const T & Val) const
```

Передаёт управление this->VPtr->AddConstRef с аргументами this->ContainerPtr, Val. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает this->VPtr->AddConstRef(this->ContainerPtr, Val)
```

<a id="sym-1207552"></a>

## TAdderRef::Add

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 129 · function

```
UE_NODEBUG void TAdderRef::Add(T && Val) const
```

AST · строки 129–132

```
131 Вызывает this->VPtr->AddRValueRef(this->ContainerPtr, (T&&)Val)
```

<a id="sym-1207553"></a>

## TAdderRef::TAdderRef

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 135 · function

```
UE_NODEBUG TAdderRef::TAdderRef(const UE::Core::Private::TAdderVTable<T> * InVPtr,void * InContainerPtr)
```

Границы Ctags · строки 135–139

```
138 Пустое тело функции.
```

<a id="sym-1207554"></a>

## TAdderReserverRef::TAdderReserverRef

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 152 · function

```
UE_NODEBUG TAdderReserverRef::TAdderReserverRef(ContainerType & InContainer UE_LIFETIMEBOUND)
```

Границы Ctags · строки 152–156

```
155 Операция — static_assert(sizeof(InContainer.Num()) <= sizeof(SizeType), "Container has a larger SizeType than the TAdderReserverRef expects");
```

<a id="sym-1207555"></a>

## TAdderReserverRef::Num

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 158 · function

```
UE_NODEBUG SizeType TAdderReserverRef::Num() const
```

AST · строки 158–161

```
160 Возвращает static_cast<const UE::Core::Private::TAdderReserverVTable<T, SizeType>*>(this->VPtr)->Num(this->ContainerPtr)
```

<a id="sym-1207556"></a>

## TAdderReserverRef::Reserve

Source/Runtime/Core/Public/Containers/AdderRef.h, строка 163 · function

```
UE_NODEBUG void TAdderReserverRef::Reserve(SizeType Size) const
```

AST · строки 163–166

```
165 Вызывает static_cast<const UE::Core::Private::TAdderReserverVTable<T, SizeType>*>(this->VPtr)->Reserve(this->ContainerPtr, Size)
```

<a id="sym-1207557"></a>

## TAllocatorFixedSizeFreeList::TAllocatorFixedSizeFreeList

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 37 · function

```
TAllocatorFixedSizeFreeList::TAllocatorFixedSizeFreeList(uint32 InitialBlockSize=0)
```

AST · строки 37–47

```
38 Инициализирует — :FreeList(nullptr) ,NumAllocated(0) ,NumLive(0)
43 Операция — static_assert(AllocationSize >= sizeof(FreeListNode), "Allocation size must be large enough to hold pointer.");
46 Вызывает Grow(InitialBlockSize)
```

<a id="sym-1207558"></a>

## TAllocatorFixedSizeFreeList::~TAllocatorFixedSizeFreeList

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 52 · function

```
TAllocatorFixedSizeFreeList::~TAllocatorFixedSizeFreeList()
```

Передаёт управление check с аргументами GIsCriticalError || NumLive == 0. Сам вызов записан как отдельная инструкция.

AST · строки 52–58

```
55 Вызывает check(GIsCriticalError || NumLive == 0)
```

<a id="sym-1207559"></a>

## TAllocatorFixedSizeFreeList::Allocate

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 63 · function

```
void * TAllocatorFixedSizeFreeList::Allocate()
```

AST · строки 63–77

```
65 Вызывает CheckInvariants()
66 Если (!FreeList)
68   Вызывает checkSlow(NumLive == NumAllocated)
69   Вызывает Grow(BlockSize)
72 Объявляет — void *rawMem = (void *)FreeList;
73 Записывает в FreeList значение FreeList->NextFreeAllocation
74 Операция — ++NumLive
75 Вызывает CheckInvariants()
76 Возвращает rawMem
```

<a id="sym-1207560"></a>

## TAllocatorFixedSizeFreeList::Free

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 83 · function

```
void TAllocatorFixedSizeFreeList::Free(void * Element)
```

AST · строки 83–92

```
85 Вызывает CheckInvariants()
86 Вызывает checkSlow( NumLive > 0 )
87 Операция — --NumLive
88 Объявляет — FreeListNode* NewFreeElement = (FreeListNode*)Element;
89 Записывает в NewFreeElement->NextFreeAllocation значение FreeList
90 Записывает в FreeList значение NewFreeElement
91 Вызывает CheckInvariants()
```

<a id="sym-1207561"></a>

## TAllocatorFixedSizeFreeList::GetAllocatedSize

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 98 · function

```
uint32 TAllocatorFixedSizeFreeList::GetAllocatedSize() const
```

AST · строки 98–102

```
100 Вызывает CheckInvariants()
101 Возвращает NumAllocated * AllocationSize
```

<a id="sym-1207562"></a>

## TAllocatorFixedSizeFreeList::Grow

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 108 · function

```
void TAllocatorFixedSizeFreeList::Grow(uint32 NumElements)
```

AST · строки 108–133

```
110 Если (NumElements == 0)
112   Завершает вызов без значения
116 Вызывает check(AllocationSize*NumElements >= sizeof(FreeListNode))
119 Объявляет — uint8* RawMem = (uint8*)FMemory::Malloc(AllocationSize * NumElements);
120 Объявляет — FreeListNode* NewFreeList = (FreeListNode*)RawMem;
123 Цикл — for (uint32 i=0;i<NumElements-1;++i,NewFreeList=NewFreeList->NextFreeAllocation)
125   Записывает в NewFreeList->NextFreeAllocation значение (FreeListNode*)(RawMem + (i+1)*AllocationSize)
129 Записывает в NewFreeList->NextFreeAllocation значение FreeList
130 Записывает в FreeList значение (FreeListNode*)RawMem
132 Обновляет NumAllocated операцией += с NumElements
```

<a id="sym-1207563"></a>

## TAllocatorFixedSizeFreeList::CheckInvariants

Source/Runtime/Core/Public/Containers/AllocatorFixedSizeFreeList.h, строка 142 · function

```
void TAllocatorFixedSizeFreeList::CheckInvariants() const
```

Передаёт управление checkSlow с аргументами NumAllocated >= NumLive. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает checkSlow(NumAllocated >= NumLive)
```

<a id="sym-1207564"></a>

## UE::Core::Private::AllowShrinkingByDefault

Source/Runtime/Core/Public/Containers/AllowShrinking.h, строка 21 · function

```
EAllowShrinking UE::Core::Private::AllowShrinkingByDefault()
```

AST · строки 21–28

```
25 Возвращает UE::Core::Private::ShrinkByDefaultOr<true, AllocatorType>() ? EAllowShrinking::Yes : EAllowShrinking::No
```

<a id="sym-1207565"></a>

## operator new

Source/Runtime/Core/Public/Containers/Array.h, строка 53 · prototype

```
void * operator new(size_t Size,TArray<T,AllocatorType> & Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207566"></a>

## operator new

Source/Runtime/Core/Public/Containers/Array.h, строка 54 · prototype

```
void * operator new(size_t Size,TArray<T,AllocatorType> & Array,typename TArray<T,AllocatorType>::SizeType Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207567"></a>

## TIndexedContainerIterator::TIndexedContainerIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 70 · function

```
UE_NODEBUG TIndexedContainerIterator::TIndexedContainerIterator(ContainerType & InContainer,SizeType StartIndex=0)
```

Границы Ctags · строки 70–74

```
73 Пустое тело функции.
```

<a id="sym-1207568"></a>

## TIndexedContainerIterator::operator ++

Source/Runtime/Core/Public/Containers/Array.h, строка 77 · function

```
UE_NODEBUG TIndexedContainerIterator & TIndexedContainerIterator::operator ++()
```

Границы Ctags · строки 77–81

```
79 Операция — ++Index
80 Возвращает *this
```

<a id="sym-1207569"></a>

## TIndexedContainerIterator::operator ++

Source/Runtime/Core/Public/Containers/Array.h, строка 82 · function

```
UE_NODEBUG TIndexedContainerIterator TIndexedContainerIterator::operator ++(int)
```

AST · строки 82–87

```
84 Объявляет — TIndexedContainerIterator Tmp(*this);
85 Операция — ++Index
86 Возвращает Tmp
```

<a id="sym-1207570"></a>

## TIndexedContainerIterator::operator --

Source/Runtime/Core/Public/Containers/Array.h, строка 90 · function

```
UE_NODEBUG TIndexedContainerIterator & TIndexedContainerIterator::operator --()
```

Границы Ctags · строки 90–94

```
92 Операция — --Index
93 Возвращает *this
```

<a id="sym-1207571"></a>

## TIndexedContainerIterator::operator --

Source/Runtime/Core/Public/Containers/Array.h, строка 95 · function

```
UE_NODEBUG TIndexedContainerIterator TIndexedContainerIterator::operator --(int)
```

AST · строки 95–100

```
97 Объявляет — TIndexedContainerIterator Tmp(*this);
98 Операция — --Index
99 Возвращает Tmp
```

<a id="sym-1207572"></a>

## TIndexedContainerIterator::operator +=

Source/Runtime/Core/Public/Containers/Array.h, строка 103 · function

```
UE_NODEBUG TIndexedContainerIterator & TIndexedContainerIterator::operator +=(SizeType Offset)
```

Границы Ctags · строки 103–107

```
105 Обновляет Index операцией += с Offset
106 Возвращает *this
```

<a id="sym-1207573"></a>

## TIndexedContainerIterator::operator +

Source/Runtime/Core/Public/Containers/Array.h, строка 109 · function

```
UE_NODEBUG TIndexedContainerIterator TIndexedContainerIterator::operator +(SizeType Offset) const
```

AST · строки 109–113

```
111 Объявляет — TIndexedContainerIterator Tmp(*this);
112 Возвращает Tmp += Offset
```

<a id="sym-1207574"></a>

## TIndexedContainerIterator::operator -=

Source/Runtime/Core/Public/Containers/Array.h, строка 115 · function

```
UE_NODEBUG TIndexedContainerIterator & TIndexedContainerIterator::operator -=(SizeType Offset)
```

Границы Ctags · строки 115–118

```
117 Возвращает *this += -Offset
```

<a id="sym-1207575"></a>

## TIndexedContainerIterator::operator -

Source/Runtime/Core/Public/Containers/Array.h, строка 120 · function

```
UE_NODEBUG TIndexedContainerIterator TIndexedContainerIterator::operator -(SizeType Offset) const
```

AST · строки 120–124

```
122 Объявляет — TIndexedContainerIterator Tmp(*this);
123 Возвращает Tmp -= Offset
```

<a id="sym-1207576"></a>

## TIndexedContainerIterator::operator *

Source/Runtime/Core/Public/Containers/Array.h, строка 126 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TIndexedContainerIterator::operator *() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Container[ Index ]
```

<a id="sym-1207577"></a>

## TIndexedContainerIterator::operator ->

Source/Runtime/Core/Public/Containers/Array.h, строка 131 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TIndexedContainerIterator::operator ->() const
```

AST · строки 131–134

```
133 Возвращает &Container[ Index ]
```

<a id="sym-1207578"></a>

## TIndexedContainerIterator::operator bool

Source/Runtime/Core/Public/Containers/Array.h, строка 137 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TIndexedContainerIterator::operator bool() const
```

Возвращает результат Container.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает Container.IsValidIndex(Index)
```

<a id="sym-1207579"></a>

## TIndexedContainerIterator::GetIndex

Source/Runtime/Core/Public/Containers/Array.h, строка 143 · function

```
UE_NODEBUG SizeType TIndexedContainerIterator::GetIndex() const
```

AST · строки 143–146

```
145 Возвращает Index
```

<a id="sym-1207580"></a>

## TIndexedContainerIterator::Reset

Source/Runtime/Core/Public/Containers/Array.h, строка 149 · function

```
UE_NODEBUG void TIndexedContainerIterator::Reset()
```

Выполняет присваивание Index из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в Index значение 0
```

<a id="sym-1207581"></a>

## TIndexedContainerIterator::SetToEnd

Source/Runtime/Core/Public/Containers/Array.h, строка 155 · function

```
UE_NODEBUG void TIndexedContainerIterator::SetToEnd()
```

AST · строки 155–158

```
157 Записывает в Index значение Container.Num()
```

<a id="sym-1207582"></a>

## TIndexedContainerIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/Array.h, строка 161 · function

```
UE_NODEBUG void TIndexedContainerIterator::RemoveCurrent(EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ContainerAllocatorType> ())
```

AST · строки 161–165

```
163 Вызывает Container.RemoveAt(Index, AllowShrinking)
164 Операция — Index--
```

<a id="sym-1207583"></a>

## TIndexedContainerIterator::RemoveCurrentSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 172 · function

```
UE_NODEBUG void TIndexedContainerIterator::RemoveCurrentSwap(EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ContainerAllocatorType> ())
```

AST · строки 172–176

```
174 Вызывает Container.RemoveAtSwap(Index, AllowShrinking)
175 Операция — Index--
```

<a id="sym-1207584"></a>

## TIndexedContainerIterator::operator ==

Source/Runtime/Core/Public/Containers/Array.h, строка 178 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TIndexedContainerIterator::operator ==(const TIndexedContainerIterator & Rhs) const
```

AST · строки 178–181

```
180 Возвращает &Container == &Rhs.Container && Index == Rhs.Index
```

<a id="sym-1207585"></a>

## TIndexedContainerIterator::operator !=

Source/Runtime/Core/Public/Containers/Array.h, строка 183 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TIndexedContainerIterator::operator !=(const TIndexedContainerIterator & Rhs) const
```

AST · строки 183–186

```
185 Возвращает &Container != &Rhs.Container || Index != Rhs.Index
```

<a id="sym-1207586"></a>

## operator +

Source/Runtime/Core/Public/Containers/Array.h, строка 197 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TIndexedContainerIterator<ContainerType,ElementType,SizeType> operator +(SizeType Offset,TIndexedContainerIterator<ContainerType,ElementType,SizeType> RHS)
```

Границы Ctags · строки 197–200

```
199 Возвращает RHS + Offset
```

<a id="sym-1207587"></a>

## TCheckedPointerIterator::TCheckedPointerIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 214 · prototype

```
TCheckedPointerIterator::TCheckedPointerIterator()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207588"></a>

## TCheckedPointerIterator::TCheckedPointerIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 216 · function

```
UE_NODEBUG TCheckedPointerIterator::TCheckedPointerIterator(const SizeType & InNum,ElementType * InPtr)
```

Границы Ctags · строки 216–221

```
220 Пустое тело функции.
```

<a id="sym-1207589"></a>

## TCheckedPointerIterator::operator ->

Source/Runtime/Core/Public/Containers/Array.h, строка 223 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TCheckedPointerIterator::operator ->() const
```

AST · строки 223–233

```
225 Если (bReverse)
227   Возвращает Ptr - 1
229 Иначе
231   Возвращает Ptr
```

<a id="sym-1207590"></a>

## TCheckedPointerIterator::operator *

Source/Runtime/Core/Public/Containers/Array.h, строка 235 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TCheckedPointerIterator::operator *() const
```

Границы Ctags · строки 235–245

```
237 Если (bReverse)
239   Возвращает *(Ptr - 1)
241 Иначе
243   Возвращает *Ptr
```

<a id="sym-1207591"></a>

## TCheckedPointerIterator::operator ++

Source/Runtime/Core/Public/Containers/Array.h, строка 247 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator & TCheckedPointerIterator::operator ++()
```

Границы Ctags · строки 247–258

```
249 Если (bReverse)
251   Операция — --Ptr
253 Иначе
255   Операция — ++Ptr
257 Возвращает *this
```

<a id="sym-1207592"></a>

## TCheckedPointerIterator::operator ++

Source/Runtime/Core/Public/Containers/Array.h, строка 260 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator TCheckedPointerIterator::operator ++(int)
```

AST · строки 260–265

```
262 Объявляет — TCheckedPointerIterator Result = *this;
263 Операция — ++*this
264 Возвращает Result
```

<a id="sym-1207593"></a>

## TCheckedPointerIterator::operator --

Source/Runtime/Core/Public/Containers/Array.h, строка 267 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator & TCheckedPointerIterator::operator --()
```

Границы Ctags · строки 267–278

```
269 Если (bReverse)
271   Операция — ++Ptr
273 Иначе
275   Операция — --Ptr
277 Возвращает *this
```

<a id="sym-1207594"></a>

## TCheckedPointerIterator::operator --

Source/Runtime/Core/Public/Containers/Array.h, строка 280 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator TCheckedPointerIterator::operator --(int)
```

AST · строки 280–285

```
282 Объявляет — TCheckedPointerIterator Result = *this;
283 Операция — --*this
284 Возвращает Result
```

<a id="sym-1207595"></a>

## TCheckedPointerIterator::operator +

Source/Runtime/Core/Public/Containers/Array.h, строка 287 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator TCheckedPointerIterator::operator +(ptrdiff_t N) const
```

AST · строки 287–299

```
289 Объявляет — TCheckedPointerIterator Result = *this;
290 Если (bReverse)
292   Обновляет Result.Ptr операцией -= с N
294 Иначе
296   Обновляет Result.Ptr операцией += с N
298 Возвращает Result
```

<a id="sym-1207596"></a>

## TCheckedPointerIterator::operator +=

Source/Runtime/Core/Public/Containers/Array.h, строка 301 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator & TCheckedPointerIterator::operator +=(ptrdiff_t N)
```

Границы Ctags · строки 301–312

```
303 Если (bReverse)
305   Обновляет this->Ptr операцией -= с N
307 Иначе
309   Обновляет this->Ptr операцией += с N
311 Возвращает *this
```

<a id="sym-1207597"></a>

## TCheckedPointerIterator::operator -

Source/Runtime/Core/Public/Containers/Array.h, строка 314 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator TCheckedPointerIterator::operator -(ptrdiff_t N) const
```

AST · строки 314–326

```
316 Объявляет — TCheckedPointerIterator Result = *this;
317 Если (bReverse)
319   Обновляет Result.Ptr операцией += с N
321 Иначе
323   Обновляет Result.Ptr операцией -= с N
325 Возвращает Result
```

<a id="sym-1207598"></a>

## TCheckedPointerIterator::operator -=

Source/Runtime/Core/Public/Containers/Array.h, строка 328 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TCheckedPointerIterator TCheckedPointerIterator::operator -=(ptrdiff_t N)
```

AST · строки 328–339

```
330 Если (bReverse)
332   Обновляет this->Ptr операцией += с N
334 Иначе
336   Обновляет this->Ptr операцией -= с N
338 Возвращает *this
```

<a id="sym-1207599"></a>

## TCheckedPointerIterator::operator -

Source/Runtime/Core/Public/Containers/Array.h, строка 341 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ptrdiff_t TCheckedPointerIterator::operator -(const TCheckedPointerIterator & Rhs) const
```

AST · строки 341–351

```
343 Если (bReverse)
345   Возвращает Rhs.Ptr - Ptr
347 Иначе
349   Возвращает Ptr - Rhs.Ptr
```

<a id="sym-1207600"></a>

## TCheckedPointerIterator::operator []

Source/Runtime/Core/Public/Containers/Array.h, строка 353 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TCheckedPointerIterator::operator [](ptrdiff_t N) const
```

Границы Ctags · строки 353–363

```
355 Если (bReverse)
357   Возвращает *(Ptr - (N + 1))
359 Иначе
361   Возвращает Ptr[N]
```

<a id="sym-1207601"></a>

## TCheckedPointerIterator::UEOpEquals

Source/Runtime/Core/Public/Containers/Array.h, строка 365 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TCheckedPointerIterator::UEOpEquals(const TCheckedPointerIterator & Rhs) const
```

AST · строки 365–377

```
375 Вызывает ensureMsgf(!CurrentNum || CurrentNum[0] == InitialNum, TEXT("Array has changed during ranged-for iteration!"))
376 Возвращает Ptr == Rhs.Ptr
```

<a id="sym-1207602"></a>

## TCheckedPointerIterator::UEOpLessThan

Source/Runtime/Core/Public/Containers/Array.h, строка 379 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TCheckedPointerIterator::UEOpLessThan(const TCheckedPointerIterator & Rhs) const
```

AST · строки 379–391

```
389 Вызывает ensureMsgf(!CurrentNum || CurrentNum[0] == InitialNum, TEXT("Array has changed during ranged-for iteration!"))
390 Возвращает Ptr < Rhs.Ptr
```

<a id="sym-1207603"></a>

## TDereferencingIterator::TDereferencingIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 404 · function

```
UE_NODEBUG TDereferencingIterator::TDereferencingIterator(IteratorType InIter)
```

Границы Ctags · строки 404–407

```
406 Пустое тело функции.
```

<a id="sym-1207604"></a>

## TDereferencingIterator::operator *

Source/Runtime/Core/Public/Containers/Array.h, строка 409 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TDereferencingIterator::operator *() const
```

Границы Ctags · строки 409–412

```
411 Возвращает *(ElementType*)*Iter
```

<a id="sym-1207605"></a>

## TDereferencingIterator::operator ++

Source/Runtime/Core/Public/Containers/Array.h, строка 414 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TDereferencingIterator & TDereferencingIterator::operator ++()
```

Границы Ctags · строки 414–418

```
416 Операция — ++Iter
417 Возвращает *this
```

<a id="sym-1207606"></a>

## TDereferencingIterator::operator !=

Source/Runtime/Core/Public/Containers/Array.h, строка 420 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TDereferencingIterator::operator !=(const TDereferencingIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Iter и правого операнда Rhs.Iter.

AST · строки 420–423

```
422 Возвращает Iter != Rhs.Iter
```

<a id="sym-1207607"></a>

## UE::Core::Private::CanMoveTArrayPointersBetweenArrayTypes

Source/Runtime/Core/Public/Containers/Array.h, строка 432 · function

```
UE_NODEBUG bool UE::Core::Private::CanMoveTArrayPointersBetweenArrayTypes()
```

AST · строки 432–455

```
434 Операция — using FromAllocatorType = typename FromArrayType::AllocatorType;
435 Операция — using ToAllocatorType = typename ToArrayType::AllocatorType;
436 Операция — using FromElementType = typename FromArrayType::ElementType;
437 Операция — using ToElementType = typename ToArrayType::ElementType;
438 Операция — using UnqualifiedFromElementType = std::remove_cv_t<FromElementType>;
439 Операция — using UnqualifiedToElementType = std::remove_cv_t<ToElementType>;
442 Если (std::is_same_v<FromAllocatorType, ToAllocatorType> || TCanMoveBetweenAllocators<FromAllocatorType, ToAllocatorType>::Value)
444   Возвращает !TLosesQualifiersFromTo_V<FromElementType, ToElementType> && ( std::is_same_v <const ToElementType, const FromElementType> || // The element type of the container must be the same, or... ::TIsBitwiseConstructible<UnqualifiedToElementType, UnqualifiedFromElementType>::Value // ... the element type of the source container must be bitwise constructible from the element type in the destination container )
451 Иначе
453   Возвращает false
```

<a id="sym-1207608"></a>

## UE::Core::Private::ResolveIsTArrayPtr

Source/Runtime/Core/Public/Containers/Array.h, строка 470 · prototype

```
UE_NODEBUG char (&)[2] UE::Core::Private::ResolveIsTArrayPtr(const volatile TArray<ElementType,AllocatorType> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207609"></a>

## UE::Core::Private::ResolveIsTArrayPtr

Source/Runtime/Core/Public/Containers/Array.h, строка 471 · prototype

```
UE_NODEBUG char (&)[1] UE::Core::Private::ResolveIsTArrayPtr(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207610"></a>

## UE::Core::Private::OnInvalidArrayNum

Source/Runtime/Core/Public/Containers/Array.h, строка 476 · prototype

```
void UE::Core::Private::OnInvalidArrayNum(unsigned long long NewNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189192)

<a id="sym-1207611"></a>

## UE::Core::Private::GetAllocatorFlags

Source/Runtime/Core/Public/Containers/Array.h, строка 490 · function

```
UE_NODEBUG uint32 UE::Core::Private::GetAllocatorFlags()
```

AST · строки 490–502

```
492 Объявляет — uint32 Result = 0;
493 Если (::TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
495   Обновляет Result операцией |= с 1
497 Если (::TAllocatorTraits<AllocatorType>::SupportsSlackTracking)
499   Обновляет Result операцией |= с 2
501 Возвращает Result
```

<a id="sym-1207612"></a>

## UE::Core::Private::ReallocGrow1_DoAlloc_Impl

Source/Runtime/Core/Public/Containers/Array.h, строка 509 · function

```
UE_FORCEINLINE_HINT TAllocatorSizeType_T<AllocatorInstanceType> UE::Core::Private::ReallocGrow1_DoAlloc_Impl(uint32 ElementSize,uint32 ElementAlignment,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 509–550

```
516 Операция — using SizeType = TAllocatorSizeType_T<AllocatorInstanceType>;
517 Операция — using USizeType = std::make_unsigned_t<SizeType>;
519 Объявляет — const USizeType UOldMax = (USizeType)ArrayMax;
520 Объявляет — const USizeType UNewNum = UOldMax + 1U;
521 Объявляет — const SizeType OldMax = (SizeType)UOldMax;
522 Объявляет — const SizeType NewNum = (SizeType)UNewNum;
525 Если (NewNum < OldMax)
527   Вызывает OnInvalidArrayNum((unsigned long long)UNewNum)
530 Объявляет — SizeType NewMax;
531 Если (!!(Flags & 1))
533   Записывает в NewMax значение AllocatorInstance.CalculateSlackGrow(NewNum, OldMax, ElementSize, ElementAlignment)
534   Вызывает AllocatorInstance.ResizeAllocation(UOldMax, NewMax, ElementSize, ElementAlignment)
536 Иначе
538   Записывает в NewMax значение AllocatorInstance.CalculateSlackGrow(NewNum, OldMax, ElementSize)
539   Вызывает AllocatorInstance.ResizeAllocation(UOldMax, NewMax, ElementSize)
541 Записывает в ArrayMax значение NewMax
542 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
543   Если (!!(Flags & 2))
545     Вызывает AllocatorInstance.SlackTrackerLogNum(NewNum)
549 Возвращает OldMax
```

<a id="sym-1207613"></a>

## UE::Core::Private::ReallocGrow1_DoAlloc_Tiny

Source/Runtime/Core/Public/Containers/Array.h, строка 555 · function

```
FORCENOINLINE TAllocatorSizeType_T<AllocatorInstanceType> UE::Core::Private::ReallocGrow1_DoAlloc_Tiny(uint16 ElementSizeAndAlignment,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 555–562

```
561 Возвращает ReallocGrow1_DoAlloc_Impl<Flags, AllocatorInstanceType>(ElementSizeAndAlignment & 0xff, ElementSizeAndAlignment >> 8, AllocatorInstance, ArrayMax)
```

<a id="sym-1207614"></a>

## UE::Core::Private::ReallocGrow1_DoAlloc

Source/Runtime/Core/Public/Containers/Array.h, строка 565 · function

```
FORCENOINLINE TAllocatorSizeType_T<AllocatorInstanceType> UE::Core::Private::ReallocGrow1_DoAlloc(uint32 ElementSize,uint32 ElementAlignment,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 565–573

```
572 Возвращает ReallocGrow1_DoAlloc_Impl<Flags, AllocatorInstanceType>(ElementSize, ElementAlignment, AllocatorInstance, ArrayMax)
```

<a id="sym-1207615"></a>

## UE::Core::Private::ReallocGrow

Source/Runtime/Core/Public/Containers/Array.h, строка 577 · function

```
FORCENOINLINE TAllocatorSizeType_T<AllocatorInstanceType> UE::Core::Private::ReallocGrow(uint32 ElementSize,uint32 ElementAlignment,TAllocatorSizeType_T<AllocatorInstanceType> Count,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayNum,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST с фрагментами · строки 577–635

```
586 Операция — using SizeType = TAllocatorSizeType_T<AllocatorInstanceType>;
587 Операция — using USizeType = std::make_unsigned_t<SizeType>;
589 Объявляет — const USizeType UCount = (USizeType)Count;
590 Объявляет — const USizeType UOldNum = (USizeType)ArrayNum;
591 Объявляет — const USizeType UOldMax = (USizeType)ArrayMax;
592 Объявляет — const USizeType UNewNum = UOldNum + UCount;
593 Объявляет — const SizeType OldNum = (SizeType)UOldNum;
594 Объявляет — const SizeType OldMax = (SizeType)UOldMax;
595 Объявляет — const SizeType NewNum = (SizeType)UNewNum;
597 Вызывает checkSlow((OldNum >= 0) & (OldMax >= OldNum) & (Count >= 0))
599 Записывает в ArrayNum значение NewNum
601 Ветка препроцессора — #if DO_GUARD_SLOW
602   Если (UNewNum > UOldMax)
602     Операция — 
603   Ветка препроцессора — #else
606     Если (UCount > UOldMax - UOldNum)
606       Операция — 
610 Если (NewNum < OldNum)
612   Вызывает OnInvalidArrayNum((unsigned long long)UNewNum)
614 Объявляет — SizeType NewMax;
615 Если (!!(Flags & 1))
617   Записывает в NewMax значение AllocatorInstance.CalculateSlackGrow(NewNum, OldMax, ElementSize, ElementAlignment)
618   Вызывает AllocatorInstance.ResizeAllocation(UOldNum, NewMax, ElementSize, ElementAlignment)
620 Иначе
622   Записывает в NewMax значение AllocatorInstance.CalculateSlackGrow(NewNum, OldMax, ElementSize)
623   Вызывает AllocatorInstance.ResizeAllocation(UOldNum, NewMax, ElementSize)
625 Записывает в ArrayMax значение NewMax
626 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
627   Если (!!(Flags & 2))
629     Вызывает AllocatorInstance.SlackTrackerLogNum(NewNum)
634 Возвращает OldNum
```

<a id="sym-1207616"></a>

## UE::Core::Private::ReallocShrink

Source/Runtime/Core/Public/Containers/Array.h, строка 639 · function

```
FORCENOINLINE void UE::Core::Private::ReallocShrink(uint32 ElementSize,uint32 ElementAlignment,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> ArrayNum,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 639–669

```
647 Операция — using SizeType = TAllocatorSizeType_T<AllocatorInstanceType>;
649 Объявляет — SizeType OldArrayMax = ArrayMax;
651 Если (!!(Flags & 1))
653   Объявляет — SizeType NewArrayMax = AllocatorInstance.CalculateSlackShrink(ArrayNum, OldArrayMax, ElementSize, ElementAlignment);
654   Если (NewArrayMax != OldArrayMax)
656     Записывает в ArrayMax значение NewArrayMax
657     Вызывает AllocatorInstance.ResizeAllocation(ArrayNum, NewArrayMax, ElementSize, ElementAlignment)
660 Иначе
662   Объявляет — SizeType NewArrayMax = AllocatorInstance.CalculateSlackShrink(ArrayNum, OldArrayMax, ElementSize);
663   Если (NewArrayMax != OldArrayMax)
665     Записывает в ArrayMax значение NewArrayMax
666     Вызывает AllocatorInstance.ResizeAllocation(ArrayNum, NewArrayMax, ElementSize)
```

<a id="sym-1207617"></a>

## UE::Core::Private::ReallocTo

Source/Runtime/Core/Public/Containers/Array.h, строка 674 · function

```
FORCENOINLINE void UE::Core::Private::ReallocTo(uint32 ElementSize,uint32 ElementAlignment,TAllocatorSizeType_T<AllocatorInstanceType> NewMax,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> ArrayNum,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 674–707

```
683 Если (!!(Flags & 1))
685   Если (NewMax)
687     Записывает в NewMax значение AllocatorInstance.CalculateSlackReserve(NewMax, ElementSize, ElementAlignment)
689   Если (NewMax != ArrayMax)
691     Записывает в ArrayMax значение NewMax
692     Вызывает AllocatorInstance.ResizeAllocation(ArrayNum, NewMax, ElementSize, ElementAlignment)
695 Иначе
697   Если (NewMax)
699     Записывает в NewMax значение AllocatorInstance.CalculateSlackReserve(NewMax, ElementSize)
701   Если (NewMax != ArrayMax)
703     Записывает в ArrayMax значение NewMax
704     Вызывает AllocatorInstance.ResizeAllocation(ArrayNum, NewMax, ElementSize)
```

<a id="sym-1207618"></a>

## UE::Core::Private::ReallocForCopy

Source/Runtime/Core/Public/Containers/Array.h, строка 710 · function

```
FORCENOINLINE void UE::Core::Private::ReallocForCopy(uint32 ElementSize,uint32 ElementAlignment,TAllocatorSizeType_T<AllocatorInstanceType> NewMax,TAllocatorSizeType_T<AllocatorInstanceType> PrevMax,AllocatorInstanceType & AllocatorInstance,TAllocatorSizeType_T<AllocatorInstanceType> ArrayNum,TAllocatorSizeType_T<AllocatorInstanceType> & ArrayMax)
```

AST · строки 710–751

```
720 Если (!!(Flags & 1))
722   Если (NewMax)
724     Записывает в NewMax значение AllocatorInstance.CalculateSlackReserve(NewMax, ElementSize, ElementAlignment)
726   Если (NewMax > PrevMax)
728     Вызывает AllocatorInstance.ResizeAllocation(0, NewMax, ElementSize, ElementAlignment)
730   Иначе
732     Записывает в NewMax значение PrevMax
735 Иначе
737   Если (NewMax)
739     Записывает в NewMax значение AllocatorInstance.CalculateSlackReserve(NewMax, ElementSize)
741   Если (NewMax > PrevMax)
743     Вызывает AllocatorInstance.ResizeAllocation(0, NewMax, ElementSize)
745   Иначе
747     Записывает в NewMax значение PrevMax
750 Записывает в ArrayMax значение NewMax
```

<a id="sym-1207619"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 800 · function

```
UE_FORCEINLINE_HINT  TArray::TArray()
```

Границы Ctags · строки 800–804

```
803 Пустое тело функции.
```

<a id="sym-1207620"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 816 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance)
```

Границы Ctags · строки 816–822

```
821 Вызывает check(!AllocatorInstance.HasAllocation())
```

<a id="sym-1207621"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 825 · function

```
TArray::TArray(EConstEval)
```

AST · строки 825–830

```
826 Инициализирует — : AllocatorInstance(ConstEval) , ArrayNum(0) , ArrayMax(AllocatorInstance.GetInitialCapacity())
829 Пустое тело функции.
```

<a id="sym-1207622"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 839 · function

```
UE_FORCEINLINE_HINT TArray::TArray(const ElementType * Ptr,SizeType Count)
```

Передаёт управление Construct с аргументами Ptr, Count. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает Construct(Ptr, Count)
```

<a id="sym-1207623"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 849 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,const ElementType * Ptr,SizeType Count)
```

Границы Ctags · строки 849–854

```
852 Вызывает check(!AllocatorInstance.HasAllocation())
853 Вызывает Construct(Ptr, Count)
```

<a id="sym-1207624"></a>

## TArray::Construct

Source/Runtime/Core/Public/Containers/Array.h, строка 856 · function

```
UE_FORCEINLINE_HINT void TArray::Construct(const ElementType * Ptr,SizeType Count)
```

AST · строки 856–867

```
858 Если (Count < 0)
861   Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)Count)
864 Вызывает check(Ptr != nullptr || Count == 0)
866 Вызывает CopyToEmpty(Ptr, Count, 0)
```

<a id="sym-1207625"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 871 · prototype

```
TArray::TArray(const TArrayView<OtherElementType,OtherSizeType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207626"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 874 · prototype

```
UE_NODEBUG TArray::TArray(ElementAllocatorType && InAllocatorInstance,const TArrayView<OtherElementType,OtherSizeType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207627"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 879 · function

```
TArray::TArray(std::initializer_list<InElementType> InitList)
```

AST · строки 879–882

```
881 Вызывает CopyToEmpty(InitList.begin(), (SizeType)InitList.size(), 0)
```

<a id="sym-1207628"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 889 · function

```
UE_NODEBUG TArray::TArray(ElementAllocatorType && InAllocatorInstance,std::initializer_list<InElementType> InitList)
```

Границы Ctags · строки 889–894

```
892 Вызывает check(!AllocatorInstance.HasAllocation())
893 Вызывает CopyToEmpty(InitList.begin(), (SizeType)InitList.size(), 0)
```

<a id="sym-1207629"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 906 · function

```
UE_FORCEINLINE_HINT TArray::TArray(const TArray<OtherElementType,OtherAllocator> & Other)
```

AST · строки 906–909

```
908 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207630"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 922 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,const TArray<OtherElementType,OtherAllocator> & Other)
```

Границы Ctags · строки 922–927

```
925 Вызывает check(!AllocatorInstance.HasAllocation())
926 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207631"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 934 · function

```
UE_FORCEINLINE_HINT TArray::TArray(const TArray & Other)
```

AST · строки 934–937

```
936 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207632"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 945 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,const TArray & Other)
```

Границы Ctags · строки 945–950

```
948 Вызывает check(!AllocatorInstance.HasAllocation())
949 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207633"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 959 · function

```
UE_FORCEINLINE_HINT TArray::TArray(const TArray & Other,SizeType ExtraSlack)
```

AST · строки 959–962

```
961 Вызывает CopyToEmptyWithSlack(Other.GetData(), Other.Num(), 0, ExtraSlack)
```

<a id="sym-1207634"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 970 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,const TArray & Other,SizeType ExtraSlack)
```

Границы Ctags · строки 970–975

```
973 Вызывает check(!AllocatorInstance.HasAllocation())
974 Вызывает CopyToEmptyWithSlack(Other.GetData(), Other.Num(), 0, ExtraSlack)
```

<a id="sym-1207635"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 983 · function

```
TArray & TArray::operator =(std::initializer_list<InElementType> InitList)
```

Границы Ctags · строки 983–988

```
985 Вызывает DestructItems(GetData(), ArrayNum)
986 Вызывает CopyToEmpty(InitList.begin(), (SizeType)InitList.size(), ArrayMax)
987 Возвращает *this
```

<a id="sym-1207636"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 999 · function

```
TArray & TArray::operator =(const TArray<ElementType,OtherAllocatorType> & Other)
```

Границы Ctags · строки 999–1004

```
1001 Вызывает DestructItems(GetData(), ArrayNum)
1002 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), ArrayMax)
1003 Возвращает *this
```

<a id="sym-1207637"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 1012 · function

```
TArray & TArray::operator =(const TArray & Other)
```

Границы Ctags · строки 1012–1020

```
1014 Если (this != &Other)
1016   Вызывает DestructItems(GetData(), ArrayNum)
1017   Вызывает CopyToEmpty(Other.GetData(), Other.Num(), ArrayMax)
1019 Возвращает *this
```

<a id="sym-1207638"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 1023 · prototype

```
TArray & TArray::operator =(const TArrayView<OtherElementType,OtherSizeType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207639"></a>

## TArray::SlackTrackerNumChanged

Source/Runtime/Core/Public/Containers/Array.h, строка 1027 · function

```
UE_FORCEINLINE_HINT void TArray::SlackTrackerNumChanged()
```

AST · строки 1027–1035

```
1029 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1030   Если (::TAllocatorTraits<InAllocatorType>::SupportsSlackTracking)
1032     Вызывает AllocatorInstance.SlackTrackerLogNum(ArrayNum)
```

<a id="sym-1207640"></a>

## TArray::MoveOrCopy

Source/Runtime/Core/Public/Containers/Array.h, строка 1045 · function

```
UE_FORCEINLINE_HINT void TArray::MoveOrCopy(ToArrayType & ToArray,FromArrayType & FromArray,SizeType PrevMax)
```

AST · строки 1045–1090

```
1047 Если (UE::Core::Private::CanMoveTArrayPointersBetweenArrayTypes<FromArrayType, ToArrayType>())
1051   Операция — static_assert(std::is_same_v<TArray, ToArrayType>, "MoveOrCopy is expected to be called with the current array type as the destination");
1053   Операция — using FromAllocatorType = typename FromArrayType::AllocatorType;
1054   Операция — using ToAllocatorType = typename ToArrayType::AllocatorType;
1056   Если (TCanMoveBetweenAllocators<FromAllocatorType, ToAllocatorType>::Value)
1058     Вызывает ToArray.AllocatorInstance.template MoveToEmptyFromOtherAllocator<FromAllocatorType>(FromArray.AllocatorInstance)
1060   Иначе
1062     Вызывает ToArray.AllocatorInstance.MoveToEmpty(FromArray.AllocatorInstance)
1065   Записывает в ToArray .ArrayNum значение (SizeType)FromArray.ArrayNum
1066   Записывает в ToArray .ArrayMax значение (SizeType)FromArray.ArrayMax
1069   Если (sizeof(USizeType) < sizeof(typename FromArrayType::USizeType))
1071     Если (ToArray.ArrayNum != FromArray.ArrayNum || ToArray.ArrayMax != FromArray.ArrayMax)
1074       Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)ToArray.ArrayNum)
1078   Записывает в FromArray.ArrayNum значение 0
1079   Записывает в FromArray.ArrayMax значение FromArray.AllocatorInstance.GetInitialCapacity()
1081   Вызывает FromArray.SlackTrackerNumChanged()
1082   Вызывает ToArray.SlackTrackerNumChanged()
1084 Иначе
1088   Вызывает ToArray.CopyToEmpty(FromArray.GetData(), FromArray.Num(), PrevMax)
```

<a id="sym-1207641"></a>

## TArray::MoveOrCopyWithSlack

Source/Runtime/Core/Public/Containers/Array.h, строка 1102 · function

```
UE_FORCEINLINE_HINT void TArray::MoveOrCopyWithSlack(ToArrayType & ToArray,FromArrayType & FromArray,SizeType PrevMax,SizeType ExtraSlack)
```

AST · строки 1102–1127

```
1104 Если (UE::Core::Private::CanMoveTArrayPointersBetweenArrayTypes<FromArrayType, ToArrayType>())
1108   Вызывает MoveOrCopy(ToArray, FromArray, PrevMax)
1110   Объявляет — USizeType LocalArrayNum = (USizeType)ToArray.ArrayNum;
1111   Объявляет — USizeType NewMax = (USizeType)LocalArrayNum + (USizeType)ExtraSlack;
1114   Если ((SizeType)NewMax < (SizeType)LocalArrayNum)
1116     Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)ExtraSlack)
1119   Вызывает ToArray.Reserve(NewMax)
1121 Иначе
1125   Вызывает ToArray.CopyToEmptyWithSlack(FromArray.GetData(), FromArray.Num(), PrevMax, ExtraSlack)
```

<a id="sym-1207642"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1135 · function

```
UE_FORCEINLINE_HINT TArray::TArray(TArray && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other, 0. Сам вызов записан как отдельная инструкция.

AST · строки 1135–1138

```
1137 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1207643"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1146 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,TArray && Other)
```

Границы Ctags · строки 1146–1151

```
1149 Вызывает check(!AllocatorInstance.HasAllocation())
1150 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1207644"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1163 · function

```
UE_FORCEINLINE_HINT TArray::TArray(TArray<OtherElementType,OtherAllocator> && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other, 0. Сам вызов записан как отдельная инструкция.

AST · строки 1163–1166

```
1165 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1207645"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1179 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,TArray<OtherElementType,OtherAllocator> && Other)
```

Границы Ctags · строки 1179–1184

```
1182 Вызывает check(!AllocatorInstance.HasAllocation())
1183 Вызывает MoveOrCopy(*this, Other, 0)
```

<a id="sym-1207646"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1197 · function

```
TArray::TArray(TArray<OtherElementType,AllocatorType> && Other,SizeType ExtraSlack)
```

Передаёт управление MoveOrCopyWithSlack с аргументами *this, Other, 0, ExtraSlack. Сам вызов записан как отдельная инструкция.

AST · строки 1197–1200

```
1199 Вызывает MoveOrCopyWithSlack(*this, Other, 0, ExtraSlack)
```

<a id="sym-1207647"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1213 · function

```
UE_NODEBUG TArray::TArray(ElementAllocatorType && InAllocatorInstance,TArray<OtherElementType,AllocatorType> && Other,SizeType ExtraSlack)
```

Границы Ctags · строки 1213–1218

```
1216 Вызывает check(!AllocatorInstance.HasAllocation())
1217 Вызывает MoveOrCopyWithSlack(*this, Other, 0, ExtraSlack)
```

<a id="sym-1207648"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 1225 · function

```
TArray & TArray::operator =(TArray && Other)
```

Границы Ctags · строки 1225–1233

```
1227 Если (this != &Other)
1229   Вызывает DestructItems(GetData(), ArrayNum)
1230   Вызывает MoveOrCopy(*this, Other, ArrayMax)
1232 Возвращает *this
```

<a id="sym-1207649"></a>

## TArray::~TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1236 · function

```
TArray::~TArray()
```

AST · строки 1236–1244

```
1238 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TArray can only be used with trivially relocatable types")
1240 Вызывает DestructItems(GetData(), ArrayNum)
```

<a id="sym-1207650"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/Array.h, строка 1252 · function

```
UE_NODEBUG TArray::TArray(FIntrusiveUnsetOptionalState Tag)
```

Границы Ctags · строки 1252–1257

```
1255 Пустое тело функции.
```

<a id="sym-1207651"></a>

## TArray::operator ==

Source/Runtime/Core/Public/Containers/Array.h, строка 1258 · function

```
UE_NODEBUG bool TArray::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда ArrayMax и правого операнда -1.

AST · строки 1258–1261

```
1260 Возвращает ArrayMax == -1
```

<a id="sym-1207652"></a>

## TArray::GetData

Source/Runtime/Core/Public/Containers/Array.h, строка 1271 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TArray::GetData()
```

Границы Ctags · строки 1271–1274

```
1273 Возвращает (ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-1207653"></a>

## TArray::GetData

Source/Runtime/Core/Public/Containers/Array.h, строка 1281 · function

```
UE_REWRITE const ElementType * TArray::GetData() const
```

Границы Ctags · строки 1281–1284

```
1283 Возвращает const_cast<TArray*>(this)->GetData()
```

<a id="sym-1207654"></a>

## TArray::GetTypeSize

Source/Runtime/Core/Public/Containers/Array.h, строка 1291 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT uint32 TArray::GetTypeSize()
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1291–1294

```
1293 Возвращает sizeof(ElementType)
```

<a id="sym-1207655"></a>

## TArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/Array.h, строка 1303 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SIZE_T TArray::GetAllocatedSize(void) const
```

AST · строки 1303–1306

```
1305 Возвращает AllocatorInstance.GetAllocatedSize(ArrayMax, sizeof(ElementType))
```

<a id="sym-1207656"></a>

## TArray::GetSlack

Source/Runtime/Core/Public/Containers/Array.h, строка 1313 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TArray::GetSlack() const
```

AST · строки 1313–1316

```
1315 Возвращает ArrayMax - ArrayNum
```

<a id="sym-1207657"></a>

## TArray::CheckInvariants

Source/Runtime/Core/Public/Containers/Array.h, строка 1322 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::CheckInvariants() const
```

AST · строки 1322–1325

```
1324 Вызывает checkSlow((ArrayNum >= 0) & (ArrayMax >= ArrayNum))
```

<a id="sym-1207658"></a>

## TArray::RangeCheck

Source/Runtime/Core/Public/Containers/Array.h, строка 1332 · function

```
UE_FORCEINLINE_HINT void TArray::RangeCheck(SizeType Index) const
```

AST · строки 1332–1341

```
1334 Вызывает CheckInvariants()
1337 Если (AllocatorType::RequireRangeCheck)
1339   Вызывает checkf((Index >= 0) & (Index < ArrayNum),TEXT("Array index out of bounds: %lld into an array of size %lld"),(long long)Index, (long long)ArrayNum)
```

<a id="sym-1207659"></a>

## TArray::RangeCheck

Source/Runtime/Core/Public/Containers/Array.h, строка 1349 · function

```
UE_FORCEINLINE_HINT void TArray::RangeCheck(SizeType Index,SizeType Count) const
```

AST · строки 1349–1358

```
1351 Вызывает CheckInvariants()
1354 Если (AllocatorType::RequireRangeCheck)
1356   Вызывает checkf((Count >= 0) & (Index >= 0) & (Index + Count <= ArrayNum), TEXT("Array range out of bounds: index %lld and length %lld into an array of size %lld"), (long long)Index, (long long)Count, (long long)ArrayNum)
```

<a id="sym-1207660"></a>

## TArray::IsValidIndex

Source/Runtime/Core/Public/Containers/Array.h, строка 1366 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TArray::IsValidIndex(SizeType Index) const
```

AST · строки 1366–1369

```
1368 Возвращает Index >= 0 && Index < ArrayNum
```

<a id="sym-1207661"></a>

## TArray::IsEmpty

Source/Runtime/Core/Public/Containers/Array.h, строка 1377 · function

```
UE_REWRITE bool TArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 1377–1380

```
1379 Возвращает ArrayNum == 0
```

<a id="sym-1207662"></a>

## TArray::Num

Source/Runtime/Core/Public/Containers/Array.h, строка 1388 · function

```
UE_REWRITE SizeType TArray::Num() const
```

AST · строки 1388–1391

```
1390 Возвращает ArrayNum
```

<a id="sym-1207663"></a>

## TArray::NumBytes

Source/Runtime/Core/Public/Containers/Array.h, строка 1394 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SIZE_T TArray::NumBytes() const
```

AST · строки 1394–1397

```
1396 Возвращает static_cast<SIZE_T>(ArrayNum) * sizeof(ElementType)
```

<a id="sym-1207664"></a>

## TArray::Max

Source/Runtime/Core/Public/Containers/Array.h, строка 1405 · function

```
UE_REWRITE SizeType TArray::Max() const
```

AST · строки 1405–1408

```
1407 Возвращает ArrayMax
```

<a id="sym-1207665"></a>

## TArray::operator []

Source/Runtime/Core/Public/Containers/Array.h, строка 1415 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TArray::operator [](SizeType Index)
```

Границы Ctags · строки 1415–1419

```
1417 Вызывает RangeCheck(Index)
1418 Возвращает GetData()[Index]
```

<a id="sym-1207666"></a>

## TArray::operator []

Source/Runtime/Core/Public/Containers/Array.h, строка 1428 · function

```
UE_REWRITE const ElementType & TArray::operator [](SizeType Index) const
```

Границы Ctags · строки 1428–1431

```
1430 Возвращает (*const_cast<TArray*>(this))[Index]
```

<a id="sym-1207667"></a>

## TArray::Pop

Source/Runtime/Core/Public/Containers/Array.h, строка 1440 · function

```
ElementType TArray::Pop(EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 1440–1456

```
1442 Вызывает RangeCheck(0)
1443 Объявляет — ElementType Result = MoveTempIfPossible(GetData()[ArrayNum - 1]);
1444 Вызывает RemoveAtImpl(ArrayNum - 1)
1445 Если (AllowShrinking == EAllowShrinking::Yes)
1447   Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
1455 Возвращает Result
```

<a id="sym-1207668"></a>

## TArray::Push

Source/Runtime/Core/Public/Containers/Array.h, строка 1463 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::Push(ElementType && Item)
```

AST · строки 1463–1466

```
1465 Вызывает Add(MoveTempIfPossible(Item))
```

<a id="sym-1207669"></a>

## TArray::Push

Source/Runtime/Core/Public/Containers/Array.h, строка 1476 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::Push(const ElementType & Item)
```

Передаёт управление Add с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 1476–1479

```
1478 Вызывает Add(Item)
```

<a id="sym-1207670"></a>

## TArray::Top

Source/Runtime/Core/Public/Containers/Array.h, строка 1487 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TArray::Top()
```

Возвращает результат Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1487–1490

```
1489 Возвращает Last()
```

<a id="sym-1207671"></a>

## TArray::Top

Source/Runtime/Core/Public/Containers/Array.h, строка 1491 · function

```
UE_REWRITE const ElementType & TArray::Top() const
```

Границы Ctags · строки 1491–1494

```
1493 Возвращает const_cast<TArray*>(this)->Top()
```

<a id="sym-1207672"></a>

## TArray::Last

Source/Runtime/Core/Public/Containers/Array.h, строка 1502 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TArray::Last(SizeType IndexFromTheEnd=0)
```

Границы Ctags · строки 1502–1506

```
1504 Вызывает RangeCheck(ArrayNum - IndexFromTheEnd - 1)
1505 Возвращает GetData()[ArrayNum - IndexFromTheEnd - 1]
```

<a id="sym-1207673"></a>

## TArray::Last

Source/Runtime/Core/Public/Containers/Array.h, строка 1507 · function

```
UE_REWRITE const ElementType & TArray::Last(SizeType IndexFromTheEnd=0) const
```

Границы Ctags · строки 1507–1510

```
1509 Возвращает const_cast<TArray*>(this)->Last(IndexFromTheEnd)
```

<a id="sym-1207674"></a>

## TArray::Shrink

Source/Runtime/Core/Public/Containers/Array.h, строка 1517 · function

```
UE_FORCEINLINE_HINT void TArray::Shrink()
```

AST · строки 1517–1531

```
1519 Вызывает CheckInvariants()
1520 Если (ArrayMax != ArrayNum)
1522   Вызывает UE::Core::Private::ReallocTo<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), ArrayNum, AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207675"></a>

## TArray::Find

Source/Runtime/Core/Public/Containers/Array.h, строка 1541 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TArray::Find(const ElementType & Item,SizeType & Index) const
```

AST · строки 1541–1545

```
1543 Записывает в Index значение this->Find(Item)
1544 Возвращает Index != INDEX_NONE
```

<a id="sym-1207676"></a>

## TArray::Find

Source/Runtime/Core/Public/Containers/Array.h, строка 1554 · function

```
SizeType TArray::Find(const ElementType & Item) const
```

AST с фрагментами · строки 1554–1565

```
1556 Объявляет — const ElementType* RESTRICT Start = GetData();
1557 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
1559   Если (*Data == Item)
1561     Возвращает static_cast<SizeType>(Data - Start)
1564 Возвращает INDEX_NONE
```

<a id="sym-1207677"></a>

## TArray::FindLast

Source/Runtime/Core/Public/Containers/Array.h, строка 1575 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TArray::FindLast(const ElementType & Item,SizeType & Index) const
```

AST · строки 1575–1579

```
1577 Записывает в Index значение this->FindLast(Item)
1578 Возвращает Index != INDEX_NONE
```

<a id="sym-1207678"></a>

## TArray::FindLast

Source/Runtime/Core/Public/Containers/Array.h, строка 1587 · function

```
SizeType TArray::FindLast(const ElementType & Item) const
```

AST с фрагментами · строки 1587–1598

```
1589 Цикл — for (const ElementType* RESTRICT Start = GetData(), *RESTRICT Data = Start + ArrayNum; Data != Start; )
1591   Операция — --Data
1592   Если (*Data == Item)
1594     Возвращает static_cast<SizeType>(Data - Start)
1597 Возвращает INDEX_NONE
```

<a id="sym-1207679"></a>

## TArray::FindLastByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1608 · function

```
SizeType TArray::FindLastByPredicate(Predicate Pred,SizeType Count) const
```

AST с фрагментами · строки 1608–1620

```
1610 Вызывает check(Count >= 0 && Count <= this->Num())
1611 Цикл — for (const ElementType* RESTRICT Start = GetData(), *RESTRICT Data = Start + Count; Data != Start; )
1613   Операция — --Data
1614   Если (::Invoke(Pred, *Data))
1616     Возвращает static_cast<SizeType>(Data - Start)
1619 Возвращает INDEX_NONE
```

<a id="sym-1207680"></a>

## TArray::FindLastByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1629 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TArray::FindLastByPredicate(Predicate Pred) const
```

Возвращает результат FindLastByPredicate с аргументами Pred, ArrayNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1632

```
1631 Возвращает FindLastByPredicate(Pred, ArrayNum)
```

<a id="sym-1207681"></a>

## TArray::IndexOfByKey

Source/Runtime/Core/Public/Containers/Array.h, строка 1642 · function

```
SizeType TArray::IndexOfByKey(const KeyType & Key) const
```

AST с фрагментами · строки 1642–1653

```
1644 Объявляет — const ElementType* RESTRICT Start = GetData();
1645 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Start + ArrayNum; Data != DataEnd; ++Data)
1647   Если (*Data == Key)
1649     Возвращает static_cast<SizeType>(Data - Start)
1652 Возвращает INDEX_NONE
```

<a id="sym-1207682"></a>

## TArray::IndexOfByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1662 · function

```
SizeType TArray::IndexOfByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 1662–1673

```
1664 Объявляет — const ElementType* RESTRICT Start = GetData();
1665 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Start + ArrayNum; Data != DataEnd; ++Data)
1667   Если (::Invoke(Pred, *Data))
1669     Возвращает static_cast<SizeType>(Data - Start)
1672 Возвращает INDEX_NONE
```

<a id="sym-1207683"></a>

## TArray::FindByKey

Source/Runtime/Core/Public/Containers/Array.h, строка 1684 · function

```
ElementType * TArray::FindByKey(const KeyType & Key)
```

AST с фрагментами · строки 1684–1695

```
1686 Цикл — for (ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
1688   Если (*Data == Key)
1690     Возвращает Data
1694 Возвращает nullptr
```

<a id="sym-1207684"></a>

## TArray::FindByKey

Source/Runtime/Core/Public/Containers/Array.h, строка 1697 · function

```
UE_REWRITE const ElementType * TArray::FindByKey(const KeyType & Key) const
```

AST · строки 1697–1700

```
1699 Возвращает const_cast<TArray*>(this)->FindByKey(Key)
```

<a id="sym-1207685"></a>

## TArray::FindByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1710 · function

```
ElementType * TArray::FindByPredicate(Predicate Pred)
```

AST с фрагментами · строки 1710–1721

```
1712 Цикл — for (ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
1714   Если (::Invoke(Pred, *Data))
1716     Возвращает Data
1720 Возвращает nullptr
```

<a id="sym-1207686"></a>

## TArray::FindByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1723 · function

```
UE_REWRITE const ElementType * TArray::FindByPredicate(Predicate Pred) const
```

AST · строки 1723–1726

```
1725 Возвращает const_cast<TArray*>(this)->FindByPredicate(Pred)
```

<a id="sym-1207687"></a>

## TArray::FilterByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1737 · function

```
TArray<ElementType> TArray::FilterByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 1737–1748

```
1739 Объявляет — TArray<ElementType> FilterResults;
1740 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
1742   Если (::Invoke(Pred, *Data))
1744     Вызывает FilterResults.Add(*Data)
1747 Возвращает FilterResults
```

<a id="sym-1207688"></a>

## TArray::Contains

Source/Runtime/Core/Public/Containers/Array.h, строка 1757 · function

```
bool TArray::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 1757–1767

```
1759 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
1761   Если (*Data == Item)
1763     Возвращает true
1766 Возвращает false
```

<a id="sym-1207689"></a>

## TArray::ContainsByPredicate

Source/Runtime/Core/Public/Containers/Array.h, строка 1777 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT bool TArray::ContainsByPredicate(Predicate Pred) const
```

AST · строки 1777–1780

```
1779 Возвращает FindByPredicate(Pred) != nullptr
```

<a id="sym-1207690"></a>

## TArray::operator ==

Source/Runtime/Core/Public/Containers/Array.h, строка 1788 · function

```
UE_NODEBUG bool TArray::operator ==(const TArray & OtherArray) const
```

AST · строки 1788–1793

```
1790 Объявляет — SizeType Count = Num();
1792 Возвращает Count == OtherArray.Num() && CompareItems(GetData(), OtherArray.GetData(), Count)
```

<a id="sym-1207691"></a>

## TArray::operator !=

Source/Runtime/Core/Public/Containers/Array.h, строка 1802 · function

```
UE_REWRITE bool TArray::operator !=(const TArray & OtherArray) const
```

AST · строки 1802–1805

```
1804 Возвращает !(*this == OtherArray)
```

<a id="sym-1207692"></a>

## TArray::BulkSerialize

Source/Runtime/Core/Public/Containers/Array.h, строка 1832 · function

```
void TArray::BulkSerialize(FArchive & Ar,bool bForcePerElementSerialization=false)
```

AST · строки 1832–1881

```
1834 Объявляет — constexpr int32 ElementSize = sizeof(ElementType);
1836 Объявляет — int32 SerializedElementSize = ElementSize;
1837 Операция — Ar << SerializedElementSize
1839 Если (bForcePerElementSerialization || (Ar.IsSaving() // if we are saving, we always do the ordinary serialize as a way to make sure it matches up with bulk serialization && !Ar.IsCooking() // but cooking and transacting is performance critical, so we skip that && !Ar.IsTransacting()) || Ar.IsByteSwapping() // if we are byteswapping, we need to do that per-element )
1846   Операция — Ar << *this
1848 Иначе
1850   Вызывает CountBytes(Ar)
1851   Если (Ar.IsLoading())
1854     Если (!ensure(SerializedElementSize == ElementSize))
1856       Вызывает Ar.SetError()
1857       Завершает вызов без значения
1863     Объявляет — SizeType NewArrayNum = 0;
1864     Операция — Ar << NewArrayNum
1865     Если (!ensure(NewArrayNum >= 0 && std::numeric_limits<SizeType>::max() / (SizeType)ElementSize >= NewArrayNum))
1867       Вызывает Ar.SetError()
1868       Завершает вызов без значения
1870     Вызывает Empty(NewArrayNum)
1871     Вызывает AddUninitialized(NewArrayNum)
1872     Вызывает Ar.Serialize(GetData(), (int64)NewArrayNum * (int64)ElementSize)
1874   Иначе
1874     Если (Ar.IsSaving())
1876       Объявляет — SizeType ArrayCount = Num();
1877       Операция — Ar << ArrayCount
1878       Вызывает Ar.Serialize(GetData(), (int64)ArrayCount * (int64)ElementSize)
```

<a id="sym-1207693"></a>

## TArray::CountBytes

Source/Runtime/Core/Public/Containers/Array.h, строка 1888 · function

```
UE_NODEBUG void TArray::CountBytes(FArchive & Ar) const
```

AST · строки 1888–1891

```
1890 Вызывает Ar.CountBytes(ArrayNum*sizeof(ElementType), ArrayMax*sizeof(ElementType))
```

<a id="sym-1207694"></a>

## TArray::AddUninitialized

Source/Runtime/Core/Public/Containers/Array.h, строка 1903 · function

```
UE_FORCEINLINE_HINT SizeType TArray::AddUninitialized()
```

AST · строки 1903–1949

```
1923 Если (ArrayNum == ArrayMax)
1933   Если (sizeof(ElementType) <= 255 && alignof(ElementType) <= 255)
1937     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc_Tiny<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType) | (alignof(ElementType) << 8), AllocatorInstance, ArrayMax)
1939   Иначе
1941     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayMax)
1946 Объявляет — SizeType OldArrayNum = ArrayNum;
1947 Операция — ArrayNum++
1948 Возвращает OldArrayNum
```

<a id="sym-1207695"></a>

## TArray::AddUninitialized

Source/Runtime/Core/Public/Containers/Array.h, строка 1950 · function

```
UE_FORCEINLINE_HINT SizeType TArray::AddUninitialized(SizeType Count)
```

AST · строки 1950–1961

```
1953 Возвращает UE::Core::Private::ReallocGrow<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), Count, AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207696"></a>

## TArray::InsertUninitializedImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 1964 · function

```
void TArray::InsertUninitializedImpl(SizeType Index)
```

AST · строки 1964–1983

```
1967 Если (ArrayNum == ArrayMax)
1969   Если (sizeof(ElementType) <= 255 && alignof(ElementType) <= 255)
1971     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc_Tiny<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType) | (alignof(ElementType) << 8), AllocatorInstance, ArrayMax)
1973   Иначе
1975     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayMax)
1979 Объявляет — SizeType OldNum = ArrayNum;
1980 Операция — ArrayNum++
1981 Объявляет — ElementType* Data = GetData() + Index;
1982 Вызывает RelocateConstructItems<ElementType>((void*)(Data + 1), Data, OldNum - Index)
```

<a id="sym-1207697"></a>

## TArray::InsertUninitializedImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 1984 · function

```
void TArray::InsertUninitializedImpl(SizeType Index,SizeType Count)
```

AST · строки 1984–1997

```
1987 Объявляет — SizeType OldNum = UE::Core::Private::ReallocGrow<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), Count, AllocatorInstance, ArrayNum, ArrayMax );
1995 Объявляет — ElementType* Data = GetData() + Index;
1996 Вызывает RelocateConstructItems<ElementType>((void*)(Data + Count), Data, OldNum - Index)
```

<a id="sym-1207698"></a>

## TArray::InsertUninitializedImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 2002 · function

```
UE_NODEBUG void TArray::InsertUninitializedImpl(SizeType Index,OtherSizeType Count)
```

AST · строки 2002–2006

```
2004 Вызывает checkf((OtherSizeType)(SizeType)Count == Count, TEXT("Invalid number of elements to add to this array type: %lld"), (long long)(SizeType)Count)
2005 Возвращает InsertUninitializedImpl(Index, (SizeType)Count)
```

<a id="sym-1207699"></a>

## TArray::InsertUninitialized

Source/Runtime/Core/Public/Containers/Array.h, строка 2021 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::InsertUninitialized(SizeType Index)
```

Передаёт управление InsertUninitializedImpl с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 2021–2024

```
2023 Вызывает InsertUninitializedImpl(Index)
```

<a id="sym-1207700"></a>

## TArray::InsertUninitialized

Source/Runtime/Core/Public/Containers/Array.h, строка 2025 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::InsertUninitialized(SizeType Index,SizeType Count)
```

Передаёт управление InsertUninitializedImpl с аргументами Index, Count. Сам вызов записан как отдельная инструкция.

AST · строки 2025–2028

```
2027 Вызывает InsertUninitializedImpl(Index, Count)
```

<a id="sym-1207701"></a>

## TArray::InsertZeroed

Source/Runtime/Core/Public/Containers/Array.h, строка 2042 · function

```
void TArray::InsertZeroed(SizeType Index)
```

AST · строки 2042–2046

```
2044 Вызывает InsertUninitializedImpl(Index)
2045 Вызывает FMemory::Memzero(GetData() + Index, sizeof(ElementType))
```

<a id="sym-1207702"></a>

## TArray::InsertZeroed

Source/Runtime/Core/Public/Containers/Array.h, строка 2047 · function

```
void TArray::InsertZeroed(SizeType Index,SizeType Count)
```

AST · строки 2047–2051

```
2049 Вызывает InsertUninitializedImpl(Index, Count)
2050 Вызывает FMemory::Memzero(GetData() + Index, Count * sizeof(ElementType))
```

<a id="sym-1207703"></a>

## TArray::InsertZeroed_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2064 · function

```
ElementType & TArray::InsertZeroed_GetRef(SizeType Index)
```

Границы Ctags · строки 2064–2070

```
2066 Вызывает InsertUninitializedImpl(Index, 1)
2067 Объявляет — ElementType* Ptr = GetData() + Index;
2068 Вызывает FMemory::Memzero(Ptr, sizeof(ElementType))
2069 Возвращает *Ptr
```

<a id="sym-1207704"></a>

## TArray::InsertDefaulted

Source/Runtime/Core/Public/Containers/Array.h, строка 2080 · function

```
void TArray::InsertDefaulted(SizeType Index)
```

AST · строки 2080–2084

```
2082 Вызывает InsertUninitializedImpl(Index)
2083 Вызывает DefaultConstructItems<ElementType>((void*)(GetData() + Index), 1)
```

<a id="sym-1207705"></a>

## TArray::InsertDefaulted

Source/Runtime/Core/Public/Containers/Array.h, строка 2085 · function

```
void TArray::InsertDefaulted(SizeType Index,SizeType Count)
```

AST · строки 2085–2089

```
2087 Вызывает InsertUninitializedImpl(Index, Count)
2088 Вызывает DefaultConstructItems<ElementType>((void*)(GetData() + Index), Count)
```

<a id="sym-1207706"></a>

## TArray::InsertDefaulted_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2099 · function

```
ElementType & TArray::InsertDefaulted_GetRef(SizeType Index)
```

Границы Ctags · строки 2099–2105

```
2101 Вызывает InsertUninitializedImpl(Index, 1)
2102 Объявляет — ElementType* Ptr = GetData() + Index;
2103 Вызывает DefaultConstructItems<ElementType>((void*)Ptr, 1)
2104 Возвращает *Ptr
```

<a id="sym-1207707"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2114 · function

```
SizeType TArray::Insert(std::initializer_list<ElementType> InitList,const SizeType InIndex)
```

AST · строки 2114–2122

```
2116 Объявляет — SizeType NumNewElements = (SizeType)InitList.size();
2118 Вызывает InsertUninitializedImpl(InIndex, NumNewElements)
2119 Вызывает ConstructItems<ElementType>((void*)(GetData() + InIndex), InitList.begin(), NumNewElements)
2121 Возвращает InIndex
```

<a id="sym-1207708"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2132 · function

```
SizeType TArray::Insert(const TArray<ElementType,OtherAllocator> & Items,const SizeType InIndex)
```

AST · строки 2132–2142

```
2134 Вызывает check((const void*)this != (const void*)&Items)
2136 Объявляет — auto NumNewElements = Items.Num();
2138 Вызывает InsertUninitializedImpl(InIndex, NumNewElements)
2139 Вызывает ConstructItems<ElementType>((void*)(GetData() + InIndex), Items.GetData(), NumNewElements)
2141 Возвращает InIndex
```

<a id="sym-1207709"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2152 · function

```
SizeType TArray::Insert(TArray<ElementType,OtherAllocator> && Items,const SizeType InIndex)
```

AST · строки 2152–2165

```
2154 Вызывает check((const void*)this != (const void*)&Items)
2156 Объявляет — auto NumNewElements = Items.Num();
2158 Вызывает InsertUninitializedImpl(InIndex, NumNewElements)
2159 Вызывает RelocateConstructItems<ElementType>((void*)(GetData() + InIndex), Items.GetData(), NumNewElements)
2160 Записывает в Items.ArrayNum значение 0
2162 Вызывает Items.SlackTrackerNumChanged()
2164 Возвращает InIndex
```

<a id="sym-1207710"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2176 · function

```
SizeType TArray::Insert(const ElementType * Ptr,SizeType Count,SizeType Index)
```

AST · строки 2176–2184

```
2178 Вызывает check(Ptr != nullptr)
2180 Вызывает InsertUninitializedImpl(Index, Count)
2181 Вызывает ConstructItems<ElementType>((void*)(GetData() + Index), Ptr, Count)
2183 Возвращает Index
```

<a id="sym-1207711"></a>

## TArray::CheckAddress

Source/Runtime/Core/Public/Containers/Array.h, строка 2194 · function

```
UE_FORCEINLINE_HINT void TArray::CheckAddress(const ElementType * Addr) const
```

AST · строки 2194–2197

```
2196 Вызывает checkf(Addr < GetData() || Addr >= (GetData() + ArrayMax), TEXT("Attempting to use a container element (%p) which already comes from the container being modified (%p, ArrayMax: %lld, ArrayNum: %lld, SizeofElement: %zu)!"), Addr, GetData(), (long long)ArrayMax, (long long)ArrayNum, sizeof(ElementType))
```

<a id="sym-1207712"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2208 · function

```
SizeType TArray::Insert(ElementType && Item,SizeType Index)
```

AST · строки 2208–2217

```
2210 Вызывает CheckAddress(&Item)
2214 Вызывает InsertUninitializedImpl(Index)
2215 Операция — ::new((void*)(GetData() + Index)) ElementType(MoveTempIfPossible(Item))
2216 Возвращает Index
```

<a id="sym-1207713"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 2227 · function

```
SizeType TArray::Insert(const ElementType & Item,SizeType Index)
```

AST · строки 2227–2236

```
2229 Вызывает CheckAddress(&Item)
2233 Вызывает InsertUninitializedImpl(Index)
2234 Операция — ::new((void*)(GetData() + Index)) ElementType(Item)
2235 Возвращает Index
```

<a id="sym-1207714"></a>

## TArray::Insert_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2247 · function

```
ElementType & TArray::Insert_GetRef(ElementType && Item,SizeType Index)
```

Границы Ctags · строки 2247–2257

```
2249 Вызывает CheckAddress(&Item)
2253 Вызывает InsertUninitializedImpl(Index)
2254 Объявляет — ElementType* Ptr = GetData() + Index;
2255 Операция — ::new((void*)Ptr) ElementType(MoveTempIfPossible(Item))
2256 Возвращает *Ptr
```

<a id="sym-1207715"></a>

## TArray::Insert_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2267 · function

```
ElementType & TArray::Insert_GetRef(const ElementType & Item,SizeType Index)
```

Границы Ctags · строки 2267–2277

```
2269 Вызывает CheckAddress(&Item)
2273 Вызывает InsertUninitializedImpl(Index)
2274 Объявляет — ElementType* Ptr = GetData() + Index;
2275 Операция — ::new((void*)Ptr) ElementType(Item)
2276 Возвращает *Ptr
```

<a id="sym-1207716"></a>

## TArray::RemoveAtImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 2280 · function

```
void TArray::RemoveAtImpl(SizeType Index)
```

AST · строки 2280–2295

```
2282 Объявляет — ElementType* Dest = GetData() + Index;
2284 Вызывает DestructItem(Dest)
2287 Объявляет — SizeType NumToMove = (ArrayNum - Index) - 1;
2288 Если (NumToMove)
2290   Вызывает RelocateConstructItems<ElementType>((void*)Dest, Dest + 1, NumToMove)
2292 Операция — --ArrayNum
2294 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207717"></a>

## TArray::RemoveAtImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 2297 · function

```
void TArray::RemoveAtImpl(SizeType Index,SizeType Count)
```

AST · строки 2297–2312

```
2299 Объявляет — ElementType* Dest = GetData() + Index;
2301 Вызывает DestructItems(Dest, Count)
2304 Объявляет — SizeType NumToMove = (ArrayNum - Index) - Count;
2305 Если (NumToMove)
2307   Вызывает RelocateConstructItems<ElementType>((void*)Dest, Dest + Count, NumToMove)
2309 Обновляет ArrayNum операцией -= с Count
2311 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207718"></a>

## TArray::RemoveAt

Source/Runtime/Core/Public/Containers/Array.h, строка 2322 · function

```
void TArray::RemoveAt(SizeType Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2322–2336

```
2324 Вызывает RangeCheck(Index)
2325 Вызывает RemoveAtImpl(Index)
2326 Если (AllowShrinking == EAllowShrinking::Yes)
2328   Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207719"></a>

## TArray::RemoveAt

Source/Runtime/Core/Public/Containers/Array.h, строка 2347 · function

```
UE_FORCEINLINE_HINT void TArray::RemoveAt(SizeType Index,SizeType Count,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2347–2364

```
2349 Вызывает RangeCheck(Index, Count)
2350 Если (Count)
2352   Вызывает RemoveAtImpl(Index, (SizeType)Count)
2353   Если (AllowShrinking == EAllowShrinking::Yes)
2355     Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207720"></a>

## TArray::RemoveAtSwapImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 2367 · function

```
void TArray::RemoveAtSwapImpl(SizeType Index)
```

AST · строки 2367–2384

```
2369 Объявляет — ElementType* Data = GetData();
2370 Объявляет — ElementType* Dest = Data + Index;
2372 Вызывает DestructItem(Dest)
2375 Объявляет — const SizeType NumElementsAfterHole = (ArrayNum - Index) - 1;
2376 Объявляет — const SizeType NumElementsToMoveIntoHole = FPlatformMath::Min(1, NumElementsAfterHole);
2377 Если (NumElementsToMoveIntoHole)
2379   Вызывает RelocateConstructItems<ElementType>((void*)Dest, Data + (ArrayNum - NumElementsToMoveIntoHole), NumElementsToMoveIntoHole)
2381 Операция — --ArrayNum
2383 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207721"></a>

## TArray::RemoveAtSwapImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 2386 · function

```
void TArray::RemoveAtSwapImpl(SizeType Index,SizeType Count)
```

AST · строки 2386–2403

```
2388 Объявляет — ElementType* Data = GetData();
2389 Объявляет — ElementType* Dest = Data + Index;
2391 Вызывает DestructItems(Dest, Count)
2394 Объявляет — const SizeType NumElementsAfterHole = (ArrayNum - Index) - Count;
2395 Объявляет — const SizeType NumElementsToMoveIntoHole = FPlatformMath::Min(Count, NumElementsAfterHole);
2396 Если (NumElementsToMoveIntoHole)
2398   Вызывает RelocateConstructItems<ElementType>((void*)Dest, Data + (ArrayNum - NumElementsToMoveIntoHole), NumElementsToMoveIntoHole)
2400 Обновляет ArrayNum операцией -= с Count
2402 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207722"></a>

## TArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 2416 · function

```
UE_FORCEINLINE_HINT void TArray::RemoveAtSwap(SizeType Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2416–2430

```
2418 Вызывает RangeCheck(Index)
2419 Вызывает RemoveAtSwapImpl(Index)
2420 Если (AllowShrinking == EAllowShrinking::Yes)
2422   Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207723"></a>

## TArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 2444 · function

```
UE_FORCEINLINE_HINT void TArray::RemoveAtSwap(SizeType Index,SizeType Count,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2444–2461

```
2446 Вызывает RangeCheck(Index, Count)
2447 Если (Count)
2449   Вызывает RemoveAtSwapImpl(Index, Count)
2450   Если (AllowShrinking == EAllowShrinking::Yes)
2452     Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207724"></a>

## TArray::Reset

Source/Runtime/Core/Public/Containers/Array.h, строка 2469 · function

```
void TArray::Reset(SizeType NewSize=0)
```

AST · строки 2469–2489

```
2471 Если (NewSize < 0)
2474   Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)NewSize)
2478 Если (NewSize <= ArrayMax)
2480   Вызывает DestructItems(GetData(), ArrayNum)
2481   Записывает в ArrayNum значение 0
2483   Вызывает SlackTrackerNumChanged()
2485 Иначе
2487   Вызывает Empty(NewSize)
```

<a id="sym-1207725"></a>

## TArray::Empty

Source/Runtime/Core/Public/Containers/Array.h, строка 2496 · function

```
void TArray::Empty(SizeType Slack=0)
```

AST · строки 2496–2522

```
2498 Если (Slack < 0)
2501   Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)Slack)
2504 Вызывает DestructItems(GetData(), ArrayNum)
2506 Вызывает checkSlow(Slack >= 0)
2507 Записывает в ArrayNum значение 0
2509 Вызывает SlackTrackerNumChanged()
2511 Если (ArrayMax != Slack)
2513   Вызывает UE::Core::Private::ReallocTo<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), Slack, AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207726"></a>

## TArray::SetNum

Source/Runtime/Core/Public/Containers/Array.h, строка 2531 · function

```
void TArray::SetNum(SizeType NewNum,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2531–2548

```
2533 Если (NewNum > Num())
2535   Объявляет — const SizeType Diff = NewNum - ArrayNum;
2536   Объявляет — const SizeType Index = AddUninitialized(Diff);
2537   Вызывает DefaultConstructItems<ElementType>((void*)((uint8*)AllocatorInstance.GetAllocation() + Index * sizeof(ElementType)), Diff)
2539 Иначе
2539   Если (NewNum < 0)
2542     Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)NewNum)
2544   Иначе
2544     Если (NewNum < Num())
2546       Вызывает RemoveAt(NewNum, Num() - NewNum, AllowShrinking)
```

<a id="sym-1207727"></a>

## TArray::SetNumZeroed

Source/Runtime/Core/Public/Containers/Array.h, строка 2558 · function

```
void TArray::SetNumZeroed(SizeType NewNum,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2558–2573

```
2560 Если (NewNum > Num())
2562   Вызывает AddZeroed(NewNum - Num())
2564 Иначе
2564   Если (NewNum < 0)
2567     Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)NewNum)
2569   Иначе
2569     Если (NewNum < Num())
2571       Вызывает RemoveAt(NewNum, Num() - NewNum, AllowShrinking)
```

<a id="sym-1207728"></a>

## TArray::SetNumUninitialized

Source/Runtime/Core/Public/Containers/Array.h, строка 2582 · function

```
void TArray::SetNumUninitialized(SizeType NewNum,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 2582–2597

```
2584 Если (NewNum > Num())
2586   Вызывает AddUninitialized(NewNum - Num())
2588 Иначе
2588   Если (NewNum < 0)
2591     Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)NewNum)
2593   Иначе
2593     Если (NewNum < Num())
2595       Вызывает RemoveAt(NewNum, Num() - NewNum, AllowShrinking)
```

<a id="sym-1207729"></a>

## TArray::SetNumUnsafeInternal

Source/Runtime/Core/Public/Containers/Array.h, строка 2603 · function

```
void TArray::SetNumUnsafeInternal(SizeType NewNum)
```

AST · строки 2603–2609

```
2605 Вызывает checkSlow(NewNum <= Num() && NewNum >= 0)
2606 Записывает в ArrayNum значение NewNum
2608 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207730"></a>

## TArray::PadToNumDefaulted

Source/Runtime/Core/Public/Containers/Array.h, строка 2617 · function

```
SizeType TArray::PadToNumDefaulted(SizeType DesiredNum)
```

AST · строки 2617–2628

```
2619 Объявляет — SizeType Diff = DesiredNum - Num();
2620 Если (Diff <= 0)
2622   Возвращает 0
2625 Вызывает AddDefaulted(Diff)
2627 Возвращает Diff
```

<a id="sym-1207731"></a>

## TArray::PadToNum

Source/Runtime/Core/Public/Containers/Array.h, строка 2637 · function

```
SizeType TArray::PadToNum(SizeType DesiredNum,const ElementType & PadValue)
```

AST · строки 2637–2653

```
2639 Объявляет — SizeType Diff = DesiredNum - Num();
2640 Если (Diff <= 0)
2642   Возвращает 0
2645 Объявляет — SizeType Pos = AddUninitialized(Diff);
2646 Объявляет — ElementType* Data = GetData() + Pos;
2647 Цикл — for (SizeType Index = 0; Index != Diff; ++Index, ++Data)
2649   Операция — (void)new ((void*)Data) ElementType(PadValue)
2652 Возвращает Diff
```

<a id="sym-1207732"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 2664 · function

```
void TArray::Append(const TArray<OtherElementType,OtherAllocatorType> & Source)
```

AST · строки 2664–2679

```
2666 Вызывает check((void*)this != (void*)&Source)
2668 Объявляет — SizeType SourceCount = Source.Num();
2671 Если (!SourceCount)
2673   Завершает вызов без значения
2677 Объявляет — SizeType Pos = AddUninitialized(SourceCount);
2678 Вызывает ConstructItems<ElementType>((void*)(GetData() + Pos), Source.GetData(), SourceCount)
```

<a id="sym-1207733"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 2688 · function

```
void TArray::Append(TArray<OtherElementType,OtherAllocator> && Source)
```

AST · строки 2688–2706

```
2690 Вызывает check((void*)this != (void*)&Source)
2692 Объявляет — SizeType SourceCount = Source.Num();
2695 Если (!SourceCount)
2697   Завершает вызов без значения
2701 Объявляет — SizeType Pos = AddUninitialized(SourceCount);
2702 Вызывает RelocateConstructItems<ElementType>((void*)(GetData() + Pos), Source.GetData(), SourceCount)
2703 Записывает в Source.ArrayNum значение 0
2705 Вызывает Source.SlackTrackerNumChanged()
```

<a id="sym-1207734"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 2722 · function

```
void TArray::Append(RangeType && Source)
```

AST · строки 2722–2738

```
2724 Объявляет — auto InCount = GetNum(Source);
2725 Вызывает checkf((InCount >= 0) && ((sizeof(InCount) < sizeof(SizeType)) || (InCount <= static_cast<decltype(InCount)>(TNumericLimits<SizeType>::Max()))), TEXT("Invalid range size: %lld"), (long long)InCount)
2728 Если (!InCount)
2730   Завершает вызов без значения
2733 Объявляет — SizeType SourceCount = (SizeType)InCount;
2736 Объявляет — SizeType Pos = AddUninitialized(SourceCount);
2737 Вызывает ConstructItems<ElementType>((void*)(GetData() + Pos), GetDataHelper(Source), SourceCount)
```

<a id="sym-1207735"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 2747 · function

```
void TArray::Append(const ElementType * Ptr,SizeType Count)
```

AST · строки 2747–2753

```
2749 Вызывает check(Ptr != nullptr || Count == 0)
2751 Объявляет — SizeType Pos = AddUninitialized(Count);
2752 Вызывает ConstructItems<ElementType>((void*)(GetData() + Pos), Ptr, Count)
```

<a id="sym-1207736"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 2761 · function

```
UE_FORCEINLINE_HINT void TArray::Append(std::initializer_list<ElementType> InitList)
```

AST · строки 2761–2767

```
2763 Объявляет — SizeType Count = (SizeType)InitList.size();
2765 Объявляет — SizeType Pos = AddUninitialized(Count);
2766 Вызывает ConstructItems<ElementType>((void*)(GetData() + Pos), InitList.begin(), Count)
```

<a id="sym-1207737"></a>

## TArray::operator +=

Source/Runtime/Core/Public/Containers/Array.h, строка 2777 · function

```
UE_NODEBUG TArray & TArray::operator +=(TArray && Other)
```

Границы Ctags · строки 2777–2781

```
2779 Вызывает Append(MoveTemp(Other))
2780 Возвращает *this
```

<a id="sym-1207738"></a>

## TArray::operator +=

Source/Runtime/Core/Public/Containers/Array.h, строка 2789 · function

```
UE_NODEBUG TArray & TArray::operator +=(const TArray & Other)
```

Границы Ctags · строки 2789–2793

```
2791 Вызывает Append(Other)
2792 Возвращает *this
```

<a id="sym-1207739"></a>

## TArray::operator +=

Source/Runtime/Core/Public/Containers/Array.h, строка 2800 · function

```
UE_NODEBUG TArray & TArray::operator +=(std::initializer_list<ElementType> InitList)
```

Границы Ctags · строки 2800–2804

```
2802 Вызывает Append(InitList)
2803 Возвращает *this
```

<a id="sym-1207740"></a>

## TArray::Emplace

Source/Runtime/Core/Public/Containers/Array.h, строка 2813 · function

```
UE_FORCEINLINE_HINT SizeType TArray::Emplace(ArgsType &&...Args)
```

AST · строки 2813–2856

```
2839 Если (ArrayNum == ArrayMax)
2841   Если (sizeof(ElementType) <= 255 && alignof(ElementType) <= 255)
2843     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc_Tiny<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType) | (alignof(ElementType) << 8), AllocatorInstance, ArrayMax)
2845   Иначе
2847     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayMax)
2851 Объявляет — SizeType OldArrayNum = ArrayNum;
2852 Операция — ArrayNum++
2853 Объявляет — void* Ptr = (char*)AllocatorInstance.GetAllocation() + sizeof(ElementType) * OldArrayNum;
2854 Операция — (void)new (Ptr) ElementType(Forward<ArgsType>(Args)...)
2855 Возвращает OldArrayNum
```

<a id="sym-1207741"></a>

## TArray::Emplace_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2865 · function

```
UE_FORCEINLINE_HINT ElementType & TArray::Emplace_GetRef(ArgsType &&...Args)
```

Границы Ctags · строки 2865–2908

```
2890 Если (ArrayNum == ArrayMax)
2892   Если (sizeof(ElementType) <= 255 && alignof(ElementType) <= 255)
2895     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc_Tiny<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType) | (alignof(ElementType) << 8), AllocatorInstance, ArrayMax)
2897   Иначе
2900     Записывает в ArrayNum значение UE::Core::Private::ReallocGrow1_DoAlloc<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>(sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayMax)
2904 Объявляет — SizeType OldArrayNum = ArrayNum;
2905 Операция — ArrayNum++
2906 Объявляет — void* Ptr = (char*)AllocatorInstance.GetAllocation() + sizeof(ElementType) * OldArrayNum;
2907 Возвращает *new (Ptr) ElementType(Forward<ArgsType>(Args)...)
```

<a id="sym-1207742"></a>

## TArray::EmplaceAt

Source/Runtime/Core/Public/Containers/Array.h, строка 2917 · function

```
UE_FORCEINLINE_HINT void TArray::EmplaceAt(SizeType Index,ArgsType &&...Args)
```

AST · строки 2917–2921

```
2919 Вызывает InsertUninitializedImpl(Index, 1)
2920 Операция — ::new((void*)(GetData() + Index)) ElementType(Forward<ArgsType>(Args)...)
```

<a id="sym-1207743"></a>

## TArray::EmplaceAt_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2931 · function

```
UE_FORCEINLINE_HINT ElementType & TArray::EmplaceAt_GetRef(SizeType Index,ArgsType &&...Args)
```

Границы Ctags · строки 2931–2937

```
2933 Вызывает InsertUninitializedImpl(Index, 1)
2934 Объявляет — ElementType* Ptr = GetData() + Index;
2935 Операция — ::new((void*)Ptr) ElementType(Forward<ArgsType>(Args)...)
2936 Возвращает *Ptr
```

<a id="sym-1207744"></a>

## TArray::Add

Source/Runtime/Core/Public/Containers/Array.h, строка 2948 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TArray::Add(ElementType && Item)
```

AST · строки 2948–2952

```
2950 Вызывает CheckAddress(&Item)
2951 Возвращает Emplace(MoveTempIfPossible(Item))
```

<a id="sym-1207745"></a>

## TArray::Add

Source/Runtime/Core/Public/Containers/Array.h, строка 2961 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TArray::Add(const ElementType & Item)
```

AST · строки 2961–2965

```
2963 Вызывает CheckAddress(&Item)
2964 Возвращает Emplace(Item)
```

<a id="sym-1207746"></a>

## TArray::Add_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2976 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TArray::Add_GetRef(ElementType && Item)
```

Границы Ctags · строки 2976–2980

```
2978 Вызывает CheckAddress(&Item)
2979 Возвращает Emplace_GetRef(MoveTempIfPossible(Item))
```

<a id="sym-1207747"></a>

## TArray::Add_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 2989 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType & TArray::Add_GetRef(const ElementType & Item)
```

Границы Ctags · строки 2989–2993

```
2991 Вызывает CheckAddress(&Item)
2992 Возвращает Emplace_GetRef(Item)
```

<a id="sym-1207748"></a>

## TArray::AddZeroed

Source/Runtime/Core/Public/Containers/Array.h, строка 3007 · function

```
SizeType TArray::AddZeroed()
```

AST · строки 3007–3012

```
3009 Объявляет — const SizeType Index = AddUninitialized();
3010 Вызывает FMemory::Memzero((uint8*)AllocatorInstance.GetAllocation() + Index * sizeof(ElementType), sizeof(ElementType))
3011 Возвращает Index
```

<a id="sym-1207749"></a>

## TArray::AddZeroed

Source/Runtime/Core/Public/Containers/Array.h, строка 3013 · function

```
SizeType TArray::AddZeroed(SizeType Count)
```

AST · строки 3013–3018

```
3015 Объявляет — const SizeType Index = AddUninitialized(Count);
3016 Вызывает FMemory::Memzero((uint8*)AllocatorInstance.GetAllocation() + Index*sizeof(ElementType), Count*sizeof(ElementType))
3017 Возвращает Index
```

<a id="sym-1207750"></a>

## TArray::AddZeroed_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 3031 · function

```
ElementType & TArray::AddZeroed_GetRef()
```

Границы Ctags · строки 3031–3037

```
3033 Объявляет — const SizeType Index = AddUninitialized();
3034 Объявляет — ElementType* Ptr = GetData() + Index;
3035 Вызывает FMemory::Memzero(Ptr, sizeof(ElementType))
3036 Возвращает *Ptr
```

<a id="sym-1207751"></a>

## TArray::AddDefaulted

Source/Runtime/Core/Public/Containers/Array.h, строка 3047 · function

```
SizeType TArray::AddDefaulted()
```

AST · строки 3047–3052

```
3049 Объявляет — const SizeType Index = AddUninitialized();
3050 Вызывает DefaultConstructItems<ElementType>((void*)((uint8*)AllocatorInstance.GetAllocation() + Index * sizeof(ElementType)), 1)
3051 Возвращает Index
```

<a id="sym-1207752"></a>

## TArray::AddDefaulted

Source/Runtime/Core/Public/Containers/Array.h, строка 3053 · function

```
SizeType TArray::AddDefaulted(SizeType Count)
```

AST · строки 3053–3058

```
3055 Объявляет — const SizeType Index = AddUninitialized(Count);
3056 Вызывает DefaultConstructItems<ElementType>((void*)((uint8*)AllocatorInstance.GetAllocation() + Index * sizeof(ElementType)), Count)
3057 Возвращает Index
```

<a id="sym-1207753"></a>

## TArray::AddDefaulted_GetRef

Source/Runtime/Core/Public/Containers/Array.h, строка 3067 · function

```
ElementType & TArray::AddDefaulted_GetRef()
```

Границы Ctags · строки 3067–3073

```
3069 Объявляет — const SizeType Index = AddUninitialized();
3070 Объявляет — ElementType* Ptr = GetData() + Index;
3071 Вызывает DefaultConstructItems<ElementType>((void*)Ptr, 1)
3072 Возвращает *Ptr
```

<a id="sym-1207754"></a>

## TArray::operator TArray<typename TContainerElementTypeCompatibility<AliasElementType>::ReinterpretType,AllocatorType>&

Source/Runtime/Core/Public/Containers/Array.h, строка 3081 · function

```
TArray::operator TArray<typename TContainerElementTypeCompatibility<AliasElementType>::ReinterpretType,AllocatorType>&()
```

Границы Ctags · строки 3081–3086

```
3083 Операция — using ElementCompat = TContainerElementTypeCompatibility<ElementType>;
3084 Вызывает ElementCompat::ReinterpretRangeContiguous(begin(), end(), Num())
3085 Возвращает *reinterpret_cast<TArray<typename ElementCompat::ReinterpretType>*>(this)
```

<a id="sym-1207755"></a>

## TArray::operator const TArray<typename TContainerElementTypeCompatibility<AliasElementType>::ReinterpretType,AllocatorType>&

Source/Runtime/Core/Public/Containers/Array.h, строка 3094 · function

```
TArray::operator const TArray<typename TContainerElementTypeCompatibility<AliasElementType>::ReinterpretType,AllocatorType>&() const
```

Границы Ctags · строки 3094–3099

```
3096 Операция — using ElementCompat = TContainerElementTypeCompatibility<ElementType>;
3097 Вызывает ElementCompat::ReinterpretRangeContiguous(begin(), end(), Num())
3098 Возвращает *reinterpret_cast<const TArray<typename ElementCompat::ReinterpretType>*>(this)
```

<a id="sym-1207756"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 3111 · function

```
TArray & TArray::operator =(TArray<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,AllocatorType> && Other)
```

Границы Ctags · строки 3111–3117

```
3113 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
3114 Вызывает DestructItems(GetData(), ArrayNum)
3115 Вызывает MoveOrCopy(*this, Other, ArrayMax)
3116 Возвращает *this
```

<a id="sym-1207757"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/Array.h, строка 3131 · function

```
TArray & TArray::operator =(const TArray<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherAllocator> & Other)
```

Границы Ctags · строки 3131–3137

```
3133 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
3134 Вызывает DestructItems(GetData(), ArrayNum)
3135 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), ArrayMax)
3136 Возвращает *this
```

<a id="sym-1207758"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 3152 · function

```
SizeType TArray::Insert(const TArray<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherAllocator> & Items,const SizeType InIndex)
```

AST · строки 3152–3162

```
3154 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
3156 Объявляет — auto NumNewElements = Items.Num();
3158 Вызывает InsertUninitializedImpl(InIndex, NumNewElements)
3159 Вызывает ConstructItems<ElementType>((void*)(GetData() + InIndex), Items.GetData(), NumNewElements)
3161 Возвращает InIndex
```

<a id="sym-1207759"></a>

## TArray::Insert

Source/Runtime/Core/Public/Containers/Array.h, строка 3177 · function

```
SizeType TArray::Insert(TArray<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherAllocator> && Items,const SizeType InIndex)
```

AST · строки 3177–3191

```
3179 Вызывает check((const void*)this != (const void*)&Items)
3180 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
3182 Объявляет — auto NumNewElements = Items.Num();
3184 Вызывает InsertUninitializedImpl(InIndex, NumNewElements)
3185 Вызывает RelocateConstructItems<ElementType>((void*)(GetData() + InIndex), Items.GetData(), NumNewElements)
3186 Записывает в Items.ArrayNum значение 0
3188 Вызывает Items.SlackTrackerNumChanged()
3190 Возвращает InIndex
```

<a id="sym-1207760"></a>

## TArray::Append

Source/Runtime/Core/Public/Containers/Array.h, строка 3205 · function

```
void TArray::Append(const typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType * Ptr,SizeType Count)
```

AST · строки 3205–3212

```
3207 Вызывает check(Ptr != nullptr || Count == 0)
3208 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
3210 Объявляет — SizeType Pos = AddUninitialized(Count);
3211 Вызывает ConstructItems<ElementType>((void*)(GetData() + Pos), Ptr, Count)
```

<a id="sym-1207761"></a>

## TArray::AddUniqueImpl

Source/Runtime/Core/Public/Containers/Array.h, строка 3223 · function

```
SizeType TArray::AddUniqueImpl(ArgsType && Args)
```

AST · строки 3223–3232

```
3225 Объявляет — SizeType Index;
3226 Если (Find(Args, Index))
3228   Возвращает Index
3231 Возвращает Add(Forward<ArgsType>(Args))
```

<a id="sym-1207762"></a>

## TArray::AddUnique

Source/Runtime/Core/Public/Containers/Array.h, строка 3245 · function

```
UE_FORCEINLINE_HINT SizeType TArray::AddUnique(ElementType && Item)
```

AST · строки 3245–3248

```
3247 Возвращает AddUniqueImpl(MoveTempIfPossible(Item))
```

<a id="sym-1207763"></a>

## TArray::AddUnique

Source/Runtime/Core/Public/Containers/Array.h, строка 3257 · function

```
UE_FORCEINLINE_HINT SizeType TArray::AddUnique(const ElementType & Item)
```

Возвращает результат AddUniqueImpl с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3257–3260

```
3259 Возвращает AddUniqueImpl(Item)
```

<a id="sym-1207764"></a>

## TArray::Reserve

Source/Runtime/Core/Public/Containers/Array.h, строка 3268 · function

```
UE_FORCEINLINE_HINT void TArray::Reserve(SizeType Number)
```

AST · строки 3268–3287

```
3270 Вызывает checkSlow(Number >= 0)
3271 Если (Number < 0)
3274   Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)(USizeType)Number)
3276 Иначе
3276   Если (Number > ArrayMax)
3278     Вызывает UE::Core::Private::ReallocTo<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), Number, AllocatorInstance, ArrayNum, ArrayMax )
```

<a id="sym-1207765"></a>

## TArray::Init

Source/Runtime/Core/Public/Containers/Array.h, строка 3295 · function

```
void TArray::Init(const ElementType & Element,SizeType Number)
```

AST · строки 3295–3302

```
3297 Вызывает Empty(Number)
3298 Цикл — for (SizeType Index = 0; Index < Number; ++Index)
3300   Вызывает Add(Element)
```

<a id="sym-1207766"></a>

## TArray::RemoveSingle

Source/Runtime/Core/Public/Containers/Array.h, строка 3312 · function

```
SizeType TArray::RemoveSingle(const ElementType & Item)
```

AST · строки 3312–3333

```
3314 Объявляет — SizeType Index = Find(Item);
3315 Если (Index == INDEX_NONE)
3317   Возвращает 0
3320 Объявляет — auto* RemovePtr = GetData() + Index;
3323 Вызывает DestructItems(RemovePtr, 1)
3324 Вызывает RelocateConstructItems<ElementType>((void*)RemovePtr, RemovePtr + 1, ArrayNum - (Index + 1))
3327 Операция — --ArrayNum
3329 Вызывает SlackTrackerNumChanged()
3332 Возвращает 1
```

<a id="sym-1207767"></a>

## TArray::Remove

Source/Runtime/Core/Public/Containers/Array.h, строка 3343 · function

```
SizeType TArray::Remove(const ElementType & Item)
```

AST · строки 3343–3349

```
3345 Вызывает CheckAddress(&Item)
3348 Возвращает RemoveAll([&Item](ElementType& Element) { return Element == Item; })
```

<a id="sym-1207768"></a>

## TArray::Remove::__anona66994f80102

Source/Runtime/Core/Public/Containers/Array.h, строка 3348 · function

```
TArray::Remove::__anona66994f80102(ElementType& Element)
```

Лямбда AST · строки 3348–3348

```
3348 Захват лямбды — [&Item]
3348 Возвращает Element == Item
```

<a id="sym-1207769"></a>

## TArray::RemoveAll

Source/Runtime/Core/Public/Containers/Array.h, строка 3360 · function

```
SizeType TArray::RemoveAll(const PREDICATE_CLASS & Predicate)
```

AST · строки 3360–3404

```
3362 Объявляет — const SizeType OriginalNum = ArrayNum;
3363 Если (!OriginalNum)
3365   Возвращает 0
3368 Объявляет — ElementType* Data = GetData();
3370 Объявляет — SizeType WriteIndex = 0;
3371 Объявляет — SizeType ReadIndex = 0;
3372 Объявляет — bool bNotMatch = !::Invoke(Predicate, Data[ReadIndex]);
3373 Тело цикла — do
3375   Объявляет — SizeType RunStartIndex = ReadIndex++;
3376   Цикл с условием — while (ReadIndex < OriginalNum && bNotMatch == !::Invoke(Predicate, Data[ReadIndex]))
3378     Операция — ReadIndex++
3380   Объявляет — SizeType RunLength = ReadIndex - RunStartIndex;
3381   Вызывает checkSlow(RunLength > 0)
3382   Если (bNotMatch)
3385     Если (WriteIndex != RunStartIndex)
3387       Вызывает RelocateConstructItems<ElementType>((void*)(Data + WriteIndex), Data + RunStartIndex, RunLength)
3389     Обновляет WriteIndex операцией += с RunLength
3391   Иначе
3394     Вызывает DestructItems(Data + RunStartIndex, RunLength)
3396   Записывает в bNotMatch значение !bNotMatch
3373 Условие продолжения — (ReadIndex < OriginalNum)
3399 Записывает в ArrayNum значение WriteIndex
3401 Вызывает SlackTrackerNumChanged()
3403 Возвращает OriginalNum - ArrayNum
```

<a id="sym-1207770"></a>

## TArray::RemoveAllSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 3415 · function

```
SizeType TArray::RemoveAllSwap(const PREDICATE_CLASS & Predicate,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 3415–3444

```
3417 Объявляет — bool bRemoved = false;
3418 Объявляет — const SizeType OriginalNum = ArrayNum;
3419 Цикл — for (SizeType ItemIndex = 0; ItemIndex < Num();)
3421   Если (::Invoke(Predicate, (*this)[ItemIndex]))
3423     Записывает в bRemoved значение true
3424     Вызывает RemoveAtSwap(ItemIndex, EAllowShrinking::No)
3426   Иначе
3428     Операция — ++ItemIndex
3432 Если (bRemoved && AllowShrinking == EAllowShrinking::Yes)
3434   Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
3443 Возвращает OriginalNum - ArrayNum
```

<a id="sym-1207771"></a>

## TArray::RemoveSingleSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 3457 · function

```
SizeType TArray::RemoveSingleSwap(const ElementType & Item,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 3457–3469

```
3459 Объявляет — SizeType Index = Find(Item);
3460 Если (Index == INDEX_NONE)
3462   Возвращает 0
3465 Вызывает RemoveAtSwap(Index, 1, AllowShrinking)
3468 Возвращает 1
```

<a id="sym-1207772"></a>

## TArray::RemoveSwap

Source/Runtime/Core/Public/Containers/Array.h, строка 3485 · function

```
SizeType TArray::RemoveSwap(const ElementType & Item,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 3485–3512

```
3487 Вызывает CheckAddress(&Item)
3489 Объявляет — const SizeType OriginalNum = ArrayNum;
3490 Объявляет — bool bRemoved = false;
3491 Цикл — for (SizeType Index = 0; Index < ArrayNum; Index++)
3493   Если ((*this)[Index] == Item)
3495     Записывает в bRemoved значение true
3496     Вызывает RemoveAtSwap(Index--, EAllowShrinking::No)
3500 Если (bRemoved && AllowShrinking == EAllowShrinking::Yes)
3502   Вызывает UE::Core::Private::ReallocShrink<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), AllocatorInstance, ArrayNum, ArrayMax )
3511 Возвращает OriginalNum - ArrayNum
```

<a id="sym-1207773"></a>

## TArray::SwapMemory

Source/Runtime/Core/Public/Containers/Array.h, строка 3520 · function

```
UE_FORCEINLINE_HINT void TArray::SwapMemory(SizeType FirstIndexToSwap,SizeType SecondIndexToSwap)
```

AST · строки 3520–3526

```
3522 Вызывает ::Swap( *(ElementType*)((uint8*)AllocatorInstance.GetAllocation() + (sizeof(ElementType)*FirstIndexToSwap)), *(ElementType*)((uint8*)AllocatorInstance.GetAllocation() + (sizeof(ElementType)*SecondIndexToSwap)) )
```

<a id="sym-1207774"></a>

## TArray::Swap

Source/Runtime/Core/Public/Containers/Array.h, строка 3536 · function

```
UE_FORCEINLINE_HINT void TArray::Swap(SizeType FirstIndexToSwap,SizeType SecondIndexToSwap)
```

AST · строки 3536–3544

```
3538 Вызывает check((FirstIndexToSwap >= 0) && (SecondIndexToSwap >= 0))
3539 Вызывает check((ArrayNum > FirstIndexToSwap) && (ArrayNum > SecondIndexToSwap))
3540 Если (FirstIndexToSwap != SecondIndexToSwap)
3542   Вызывает SwapMemory(FirstIndexToSwap, SecondIndexToSwap)
```

<a id="sym-1207775"></a>

## TArray::FindItemByClass

Source/Runtime/Core/Public/Containers/Array.h, строка 3561 · function

```
bool TArray::FindItemByClass(SearchType ** Item=nullptr,SizeType * ItemIndex=nullptr,SizeType StartIndex=0) const
```

AST · строки 3561–3580

```
3563 Объявляет — UClass* SearchClass = SearchType::StaticClass();
3564 Цикл — for (SizeType Idx = StartIndex; Idx < ArrayNum; Idx++)
3566   Если ((*this)[Idx] != nullptr && (*this)[Idx]->IsA(SearchClass))
3568     Если (Item != nullptr)
3570       Записывает в *Item значение (SearchType*)((*this)[Idx])
3572     Если (ItemIndex != nullptr)
3574       Записывает в *ItemIndex значение Idx
3576     Возвращает true
3579 Возвращает false
```

<a id="sym-1207776"></a>

## TArray::CreateIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 3591 · function

```
UE_NODEBUG TIterator TArray::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3591–3594

```
3593 Возвращает TIterator(*this)
```

<a id="sym-1207777"></a>

## TArray::CreateConstIterator

Source/Runtime/Core/Public/Containers/Array.h, строка 3601 · function

```
UE_NODEBUG TConstIterator TArray::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3601–3604

```
3603 Возвращает TConstIterator(*this)
```

<a id="sym-1207778"></a>

## TArray::begin

Source/Runtime/Core/Public/Containers/Array.h, строка 3625 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForIteratorType TArray::begin()
```

Границы Ctags · строки 3625–3625

```
3625 Возвращает RangedForIteratorType (ArrayNum, GetData())
```

<a id="sym-1207779"></a>

## TArray::begin

Source/Runtime/Core/Public/Containers/Array.h, строка 3626 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForConstIteratorType TArray::begin() const
```

Границы Ctags · строки 3626–3626

```
3626 Возвращает RangedForConstIteratorType (ArrayNum, GetData())
```

<a id="sym-1207780"></a>

## TArray::end

Source/Runtime/Core/Public/Containers/Array.h, строка 3627 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForIteratorType TArray::end()
```

Границы Ctags · строки 3627–3627

```
3627 Возвращает RangedForIteratorType (ArrayNum, GetData() + Num())
```

<a id="sym-1207781"></a>

## TArray::end

Source/Runtime/Core/Public/Containers/Array.h, строка 3628 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForConstIteratorType TArray::end() const
```

Границы Ctags · строки 3628–3628

```
3628 Возвращает RangedForConstIteratorType (ArrayNum, GetData() + Num())
```

<a id="sym-1207782"></a>

## TArray::rbegin

Source/Runtime/Core/Public/Containers/Array.h, строка 3629 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForReverseIteratorType TArray::rbegin()
```

AST · строки 3629–3629

```
3629 Возвращает RangedForReverseIteratorType (ArrayNum, GetData() + Num())
```

<a id="sym-1207783"></a>

## TArray::rbegin

Source/Runtime/Core/Public/Containers/Array.h, строка 3630 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForConstReverseIteratorType TArray::rbegin() const
```

AST · строки 3630–3630

```
3630 Возвращает RangedForConstReverseIteratorType(ArrayNum, GetData() + Num())
```

<a id="sym-1207784"></a>

## TArray::rend

Source/Runtime/Core/Public/Containers/Array.h, строка 3631 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForReverseIteratorType TArray::rend()
```

Границы Ctags · строки 3631–3631

```
3631 Возвращает RangedForReverseIteratorType (ArrayNum, GetData())
```

<a id="sym-1207785"></a>

## TArray::rend

Source/Runtime/Core/Public/Containers/Array.h, строка 3632 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT RangedForConstReverseIteratorType TArray::rend() const
```

Границы Ctags · строки 3632–3632

```
3632 Возвращает RangedForConstReverseIteratorType(ArrayNum, GetData())
```

<a id="sym-1207786"></a>

## TArray::Sort

Source/Runtime/Core/Public/Containers/Array.h, строка 3654 · function

```
UE_NODEBUG void TArray::Sort()
```

AST · строки 3654–3657

```
3656 Вызывает Algo::Sort(*this, TDereferenceWrapper<ElementType, TLess<>>(TLess<>()))
```

<a id="sym-1207787"></a>

## TArray::Sort

Source/Runtime/Core/Public/Containers/Array.h, строка 3670 · function

```
UE_NODEBUG void TArray::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 3670–3674

```
3672 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3673 Вызывает Algo::Sort(*this, PredicateWrapper)
```

<a id="sym-1207788"></a>

## TArray::StableSort

Source/Runtime/Core/Public/Containers/Array.h, строка 3686 · function

```
UE_NODEBUG void TArray::StableSort()
```

AST · строки 3686–3689

```
3688 Вызывает Algo::StableSort(*this, TDereferenceWrapper<ElementType, TLess<>>(TLess<>()))
```

<a id="sym-1207789"></a>

## TArray::StableSort

Source/Runtime/Core/Public/Containers/Array.h, строка 3704 · function

```
UE_NODEBUG void TArray::StableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 3704–3708

```
3706 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3707 Вызывает Algo::StableSort(*this, PredicateWrapper)
```

<a id="sym-1207790"></a>

## TArray::DebugGet

Source/Runtime/Core/Public/Containers/Array.h, строка 3718 · function

```
FORCENOINLINE const ElementType & TArray::DebugGet(SizeType Index) const
```

Границы Ctags · строки 3718–3721

```
3720 Возвращает GetData()[Index]
```

<a id="sym-1207791"></a>

## TArray::CopyToEmpty

Source/Runtime/Core/Public/Containers/Array.h, строка 3733 · function

```
void TArray::CopyToEmpty(const OtherElementType * OtherData,OtherSizeType OtherNum,SizeType PrevMax)
```

AST · строки 3733–3758

```
3735 Объявляет — SizeType NewNum = (SizeType)OtherNum;
3736 Вызывает checkf((OtherSizeType)NewNum == OtherNum, TEXT("Invalid number of elements to add to this array type: %lld"), (long long)NewNum)
3738 Записывает в ArrayNum значение NewNum
3739 Если (OtherNum || PrevMax)
3741   Вызывает UE::Core::Private::ReallocForCopy<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), NewNum, PrevMax, AllocatorInstance, ArrayNum, ArrayMax )
3750   Вызывает ConstructItems<ElementType>((void*)GetData(), OtherData, OtherNum)
3752 Иначе
3754   Записывает в ArrayMax значение AllocatorInstance.GetInitialCapacity()
3757 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207792"></a>

## TArray::CopyToEmptyWithSlack

Source/Runtime/Core/Public/Containers/Array.h, строка 3770 · function

```
void TArray::CopyToEmptyWithSlack(const OtherElementType * OtherData,OtherSizeType OtherNum,SizeType PrevMax,SizeType ExtraSlack)
```

AST · строки 3770–3803

```
3772 Объявляет — SizeType NewNum = (SizeType)OtherNum;
3773 Вызывает checkf((OtherSizeType)NewNum == OtherNum, TEXT("Invalid number of elements to add to this array type: %lld"), (long long)NewNum)
3775 Записывает в ArrayNum значение NewNum
3776 Если (OtherNum || ExtraSlack || PrevMax)
3778   Объявляет — USizeType NewMax = NewNum + ExtraSlack;
3781   Если ((SizeType)NewMax < NewNum)
3783     Вызывает UE::Core::Private::OnInvalidArrayNum((unsigned long long)NewMax)
3786   Вызывает UE::Core::Private::ReallocForCopy<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), NewNum + ExtraSlack, PrevMax, AllocatorInstance, ArrayNum, ArrayMax )
3795   Вызывает ConstructItems<ElementType>((void*)GetData(), OtherData, OtherNum)
3797 Иначе
3799   Записывает в ArrayMax значение AllocatorInstance.GetInitialCapacity()
3802 Вызывает SlackTrackerNumChanged()
```

<a id="sym-1207793"></a>

## TArray::WriteMemoryImage

Source/Runtime/Core/Public/Containers/Array.h, строка 3815 · function

```
void TArray::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 3815–3830

```
3817 Если (::TAllocatorTraits<AllocatorType>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
3819   Вызывает this->AllocatorInstance.WriteMemoryImage(Writer, StaticGetTypeLayoutDesc<ElementType>(), this->ArrayNum)
3820   Вызывает Writer.WriteBytes(this->ArrayNum)
3821   Вызывает Writer.WriteBytes(this->ArrayNum)
3823 Иначе
3827   Вызывает check(Writer.Is64BitTarget())
3828   Вызывает Writer.WriteBytes(TArray())
```

<a id="sym-1207794"></a>

## TArray::CopyUnfrozen

Source/Runtime/Core/Public/Containers/Array.h, строка 3832 · function

```
void TArray::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

AST · строки 3832–3844

```
3834 Если (::TAllocatorTraits<AllocatorType>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
3836   Объявляет — TArray* DstArray = ::new(Dst) TArray();
3837   Вызывает DstArray->SetNumZeroed(this->ArrayNum)
3838   Вызывает this->AllocatorInstance.CopyUnfrozen(Context, StaticGetTypeLayoutDesc<ElementType>(), this->ArrayNum, DstArray->GetData())
3840 Иначе
3842   Операция — ::new(Dst) TArray()
```

<a id="sym-1207795"></a>

## TArray::AppendHash

Source/Runtime/Core/Public/Containers/Array.h, строка 3846 · function

```
void TArray::AppendHash(const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 3846–3852

```
3848 Если (::TAllocatorTraits<AllocatorType>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
3850   Вызывает Freeze::AppendHash(StaticGetTypeLayoutDesc<ElementType>(), LayoutParams, Hasher)
```

<a id="sym-1207796"></a>

## TArray::ToString

Source/Runtime/Core/Public/Containers/Array.h, строка 3854 · function

```
void TArray::ToString(const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext) const
```

AST · строки 3854–3860

```
3856 Если (::TAllocatorTraits<AllocatorType>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
3858   Вызывает this->AllocatorInstance.ToString(StaticGetTypeLayoutDesc<ElementType>(), this->ArrayNum, this->ArrayMax, LayoutParams, OutContext)
```

<a id="sym-1207797"></a>

## TArray::Heapify

Source/Runtime/Core/Public/Containers/Array.h, строка 3876 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TArray::Heapify(const PREDICATE_CLASS & Predicate)
```

AST · строки 3876–3880

```
3878 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3879 Вызывает Algo::Heapify(*this, PredicateWrapper)
```

<a id="sym-1207798"></a>

## TArray::Heapify

Source/Runtime/Core/Public/Containers/Array.h, строка 3890 · function

```
UE_NODEBUG void TArray::Heapify()
```

AST · строки 3890–3893

```
3892 Вызывает Heapify(TLess<>())
```

<a id="sym-1207799"></a>

## TArray::HeapPush

Source/Runtime/Core/Public/Containers/Array.h, строка 3907 · function

```
SizeType TArray::HeapPush(ElementType && InItem,const PREDICATE_CLASS & Predicate)
```

AST · строки 3907–3915

```
3910 Вызывает Add(MoveTempIfPossible(InItem))
3911 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3912 Объявляет — SizeType Result = AlgoImpl::HeapSiftUp(GetData(), (SizeType)0, Num() - 1, FIdentityFunctor(), PredicateWrapper);
3914 Возвращает Result
```

<a id="sym-1207800"></a>

## TArray::HeapPush

Source/Runtime/Core/Public/Containers/Array.h, строка 3929 · function

```
SizeType TArray::HeapPush(const ElementType & InItem,const PREDICATE_CLASS & Predicate)
```

AST · строки 3929–3937

```
3932 Вызывает Add(InItem)
3933 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3934 Объявляет — SizeType Result = AlgoImpl::HeapSiftUp(GetData(), (SizeType)0, Num() - 1, FIdentityFunctor(), PredicateWrapper);
3936 Возвращает Result
```

<a id="sym-1207801"></a>

## TArray::HeapPush

Source/Runtime/Core/Public/Containers/Array.h, строка 3950 · function

```
UE_NODEBUG SizeType TArray::HeapPush(ElementType && InItem)
```

AST · строки 3950–3953

```
3952 Возвращает HeapPush(MoveTempIfPossible(InItem), TLess<>())
```

<a id="sym-1207802"></a>

## TArray::HeapPush

Source/Runtime/Core/Public/Containers/Array.h, строка 3966 · function

```
UE_NODEBUG SizeType TArray::HeapPush(const ElementType & InItem)
```

AST · строки 3966–3969

```
3968 Возвращает HeapPush(InItem, TLess<>())
```

<a id="sym-1207803"></a>

## TArray::HeapPop

Source/Runtime/Core/Public/Containers/Array.h, строка 3984 · function

```
void TArray::HeapPop(ElementType & OutItem,const PREDICATE_CLASS & Predicate,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 3984–3991

```
3986 Записывает в OutItem значение MoveTemp((*this)[0])
3987 Вызывает RemoveAtSwap(0, 1, AllowShrinking)
3989 Объявляет — TDereferenceWrapper< ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
3990 Вызывает AlgoImpl::HeapSiftDown(GetData(), (SizeType)0, Num(), FIdentityFunctor(), PredicateWrapper)
```

<a id="sym-1207804"></a>

## TArray::HeapPop

Source/Runtime/Core/Public/Containers/Array.h, строка 4005 · function

```
UE_NODEBUG void TArray::HeapPop(ElementType & OutItem,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 4005–4008

```
4007 Вызывает HeapPop(OutItem, TLess<>(), AllowShrinking)
```

<a id="sym-1207805"></a>

## TArray::VerifyHeap

Source/Runtime/Core/Public/Containers/Array.h, строка 4016 · function

```
UE_NODEBUG void TArray::VerifyHeap(const PREDICATE_CLASS & Predicate)
```

AST · строки 4016–4019

```
4018 Вызывает check(Algo::IsHeap(*this, Predicate))
```

<a id="sym-1207806"></a>

## TArray::HeapPopDiscard

Source/Runtime/Core/Public/Containers/Array.h, строка 4033 · function

```
void TArray::HeapPopDiscard(const PREDICATE_CLASS & Predicate,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 4033–4038

```
4035 Вызывает RemoveAtSwap(0, 1, AllowShrinking)
4036 Объявляет — TDereferenceWrapper< ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
4037 Вызывает AlgoImpl::HeapSiftDown(GetData(), (SizeType)0, Num(), FIdentityFunctor(), PredicateWrapper)
```

<a id="sym-1207807"></a>

## TArray::HeapPopDiscard

Source/Runtime/Core/Public/Containers/Array.h, строка 4050 · function

```
UE_NODEBUG void TArray::HeapPopDiscard(EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 4050–4053

```
4052 Вызывает HeapPopDiscard(TLess<>(), AllowShrinking)
```

<a id="sym-1207808"></a>

## TArray::HeapTop

Source/Runtime/Core/Public/Containers/Array.h, строка 4062 · function

```
UE_NODEBUG const ElementType & TArray::HeapTop() const
```

Границы Ctags · строки 4062–4065

```
4064 Возвращает (*this)[0]
```

<a id="sym-1207809"></a>

## TArray::HeapTop

Source/Runtime/Core/Public/Containers/Array.h, строка 4072 · function

```
UE_NODEBUG ElementType & TArray::HeapTop()
```

Границы Ctags · строки 4072–4075

```
4074 Возвращает (*this)[0]
```

<a id="sym-1207810"></a>

## TArray::HeapRemoveAt

Source/Runtime/Core/Public/Containers/Array.h, строка 4090 · function

```
void TArray::HeapRemoveAt(SizeType Index,const PREDICATE_CLASS & Predicate,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 4090–4097

```
4092 Вызывает RemoveAtSwap(Index, 1, AllowShrinking)
4094 Объявляет — TDereferenceWrapper< ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
4095 Вызывает AlgoImpl::HeapSiftDown(GetData(), Index, Num(), FIdentityFunctor(), PredicateWrapper)
4096 Вызывает AlgoImpl::HeapSiftUp(GetData(), (SizeType)0, FPlatformMath::Min(Index, Num() - 1), FIdentityFunctor(), PredicateWrapper)
```

<a id="sym-1207811"></a>

## TArray::HeapRemoveAt

Source/Runtime/Core/Public/Containers/Array.h, строка 4110 · function

```
UE_NODEBUG void TArray::HeapRemoveAt(SizeType Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<AllocatorType> ())
```

AST · строки 4110–4113

```
4112 Вызывает HeapRemoveAt(Index, TLess<>(), AllowShrinking)
```

<a id="sym-1207812"></a>

## TArray::HeapSort

Source/Runtime/Core/Public/Containers/Array.h, строка 4125 · function

```
UE_NODEBUG void TArray::HeapSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 4125–4129

```
4127 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
4128 Вызывает Algo::HeapSort(*this, PredicateWrapper)
```

<a id="sym-1207813"></a>

## TArray::HeapSort

Source/Runtime/Core/Public/Containers/Array.h, строка 4139 · function

```
UE_NODEBUG void TArray::HeapSort()
```

AST · строки 4139–4142

```
4141 Вызывает HeapSort(TLess<>())
```

<a id="sym-1207814"></a>

## TArray::GetAllocatorInstance

Source/Runtime/Core/Public/Containers/Array.h, строка 4144 · function

```
UE_NODEBUG const ElementAllocatorType & TArray::GetAllocatorInstance() const
```

Границы Ctags · строки 4144–4147

```
4146 Возвращает AllocatorInstance
```

<a id="sym-1207815"></a>

## TArray::GetAllocatorInstance

Source/Runtime/Core/Public/Containers/Array.h, строка 4148 · function

```
UE_NODEBUG ElementAllocatorType & TArray::GetAllocatorInstance()
```

Границы Ctags · строки 4148–4151

```
4150 Возвращает AllocatorInstance
```

<a id="sym-1207816"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/Array.h, строка 4160 · function

```
UE_NODEBUG void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TArray<T,AllocatorType> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 4160–4163

```
4162 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1207817"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/Array.h, строка 4166 · function

```
UE_NODEBUG uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TArray<T,AllocatorType> & Object,void * OutDst)
```

AST · строки 4166–4170

```
4168 Вызывает Object.CopyUnfrozen(Context, OutDst)
4169 Возвращает sizeof(Object)
```

<a id="sym-1207818"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/Array.h, строка 4173 · function

```
UE_NODEBUG uint32 Freeze::IntrinsicAppendHash(const TArray<T,AllocatorType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 4173–4176

```
4175 Возвращает AppendHashForNameAndSize(TypeDesc.Name, sizeof(TArray<T, AllocatorType>), Hasher)
```

<a id="sym-1207819"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Containers/Array.h, строка 4179 · function

```
UE_NODEBUG uint32 Freeze::IntrinsicGetTargetAlignment(const TArray<T,AllocatorType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат FMath::Min с аргументами 8u, LayoutParams.MaxFieldAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4179–4183

```
4182 Возвращает FMath::Min(8u, LayoutParams.MaxFieldAlignment)
```

<a id="sym-1207820"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Containers/Array.h, строка 4186 · function

```
UE_NODEBUG void Freeze::IntrinsicToString(const TArray<T,AllocatorType> & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

Передаёт управление Object.ToString с аргументами LayoutParams, OutContext. Сам вызов записан как отдельная инструкция.

AST · строки 4186–4189

```
4188 Вызывает Object.ToString(LayoutParams, OutContext)
```

<a id="sym-1207821"></a>

## operator new

Source/Runtime/Core/Public/Containers/Array.h, строка 4227 · function

```
UE_NODEBUG void * operator new(size_t Size,TArray<T,AllocatorType> & Array)
```

AST · строки 4227–4232

```
4229 Вызывает check(Size == sizeof(T))
4230 Объявляет — const auto Index = Array.AddUninitialized();
4231 Возвращает &Array[Index]
```

<a id="sym-1207822"></a>

## operator new

Source/Runtime/Core/Public/Containers/Array.h, строка 4234 · function

```
UE_NODEBUG void * operator new(size_t Size,TArray<T,AllocatorType> & Array,typename TArray<T,AllocatorType>::SizeType Index)
```

AST · строки 4234–4239

```
4236 Вызывает check(Size == sizeof(T))
4237 Вызывает Array.InsertUninitialized(Index)
4238 Возвращает &Array[Index]
```

<a id="sym-1207823"></a>

## TArrayPrivateFriend::Serialize

Source/Runtime/Core/Public/Containers/Array.h, строка 4251 · function

```
FArchive & TArrayPrivateFriend::Serialize(FArchive & Ar,TArray<ElementType,AllocatorType> & A)
```

Границы Ctags · строки 4251–4343

```
4253 Вызывает A.CountBytes(Ar)
4256 Операция — using SizeType = typename AllocatorType::SizeType;
4257 Объявляет — constexpr SizeType MaxNetArraySerialize = (16 * 1024 * 1024) / sizeof(ElementType);
4258 Объявляет — SizeType SerializeNum = Ar.IsLoading() ? 0 : A.ArrayNum;
4260 Операция — Ar << SerializeNum
4262 Если (SerializeNum == 0)
4265   Если (Ar.IsLoading())
4267     Вызывает A.Empty()
4269   Возвращает Ar
4272 Если (Ar.IsError() || SerializeNum < 0 || !ensure(!Ar.IsNetArchive() || SerializeNum <= MaxNetArraySerialize))
4274   Вызывает Ar.SetError()
4275   Возвращает Ar
4279 Если (sizeof(ElementType) == 1 || TCanBulkSerialize<ElementType>::Value)
4281   Если (Ar.IsLoading())
4283     Записывает в A.ArrayNum значение SerializeNum
4287   Если ((A.ArrayNum || A.ArrayMax) && Ar.IsLoading())
4289     Вызывает UE::Core::Private::ReallocForCopy<UE::Core::Private::GetAllocatorFlags<AllocatorType>()>( sizeof(ElementType), alignof(ElementType), A.ArrayNum, A.ArrayMax, A.AllocatorInstance, A.ArrayNum, A.ArrayMax )
4300   Если (TIsUECoreVariant<ElementType, double>::Value)
4302     Если (Ar.IsLoading() && Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
4305       Вызывает A.Empty(SerializeNum)
4306       Цикл — for (SizeType i = 0; i < SerializeNum; i++)
4308         Операция — Ar << A.AddDefaulted_GetRef()
4311     Иначе
4313       Вызывает Ar.Serialize(A.GetData(), A.Num() * sizeof(ElementType))
4316   Иначе
4318     Вызывает Ar.Serialize(A.GetData(), A.Num() * sizeof(ElementType))
4322 Иначе
4322   Если (Ar.IsLoading())
4325     Вызывает A.Empty(SerializeNum)
4327     Цикл — for (SizeType i=0; i<SerializeNum; i++)
4329       Операция — Ar << A.AddDefaulted_GetRef()
4332   Иначе
4334     Цикл — for (SizeType i=0; i<A.ArrayNum; i++)
4336       Операция — Ar << A[i]
4340 Вызывает A.SlackTrackerNumChanged()
4342 Возвращает Ar
```

<a id="sym-1207824"></a>

## operator <<

Source/Runtime/Core/Public/Containers/Array.h, строка 4348 · function

```
UE_NODEBUG FArchive & operator <<(FArchive & Ar,TArray<ElementType,AllocatorType> & A)
```

Возвращает результат TArrayPrivateFriend::Serialize с аргументами Ar, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4348–4351

```
4350 Возвращает TArrayPrivateFriend::Serialize(Ar, A)
```

<a id="sym-1207825"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/Array.h, строка 4355 · function

```
uint32 GetTypeHash(const TArray<InElementType,InAllocatorType> & A)
```

AST · строки 4355–4363

```
4357 Объявляет — uint32 Hash = 0;
4358 Перебор — for (const InElementType& V : A)
4360   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(V))
4362 Возвращает Hash
```

<a id="sym-1207826"></a>

## TArrayBuilder::TArrayBuilder

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 20 · function

```
TArrayBuilder::TArrayBuilder()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1207827"></a>

## TArrayBuilder::TArrayBuilder

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 27 · function

```
TArrayBuilder::TArrayBuilder(const TArray<ElementType,OtherAllocator> & InArray)
```

AST · строки 27–29

```
28 Инициализирует — : Array(InArray)
29 Пустое тело функции.
```

<a id="sym-1207828"></a>

## TArrayBuilder::Add

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 40 · function

```
TArrayBuilder & TArrayBuilder::Add(const ElementType & Item)
```

Границы Ctags · строки 40–45

```
42 Вызывает Array.Add(Item)
44 Возвращает *this
```

<a id="sym-1207829"></a>

## TArrayBuilder::AddUnique

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 54 · function

```
TArrayBuilder & TArrayBuilder::AddUnique(const ElementType & Item)
```

Границы Ctags · строки 54–59

```
56 Вызывает Array.AddUnique(Item)
58 Возвращает *this
```

<a id="sym-1207830"></a>

## TArrayBuilder::Append

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 67 · function

```
TArrayBuilder & TArrayBuilder::Append(const TArray<ElementType,OtherAllocator> & OtherArray)
```

Границы Ctags · строки 67–72

```
69 Вызывает Array.Append(OtherArray)
71 Возвращает *this
```

<a id="sym-1207831"></a>

## TArrayBuilder::Build

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 81 · function

```
TArray<ElementType,Allocator> TArrayBuilder::Build()
```

AST · строки 81–84

```
83 Возвращает Array
```

<a id="sym-1207832"></a>

## TArrayBuilder::operator TArray<ElementType,Allocator>

Source/Runtime/Core/Public/Containers/ArrayBuilder.h, строка 91 · function

```
TArrayBuilder::operator TArray<ElementType,Allocator>()
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–94

```
93 Возвращает Build()
```

<a id="sym-1207833"></a>

## UE::Core::ArrayView::Private::GetReinterpretedDataHelper

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 32 · function

```
decltype(auto) UE::Core::ArrayView::Private::GetReinterpretedDataHelper(T && Arg)
```

AST · строки 32–42

```
34 Объявляет — auto NaturalPtr = GetData(Forward<T>(Arg));
35 Операция — using NaturalElementType = std::remove_pointer_t<decltype(NaturalPtr)>;
37 Объявляет — auto Size = GetNum(Arg);
38 Объявляет — auto EndPtr = NaturalPtr + Size;
39 Вызывает TContainerElementTypeCompatibility<NaturalElementType>::ReinterpretRangeContiguous(NaturalPtr, EndPtr, Size)
41 Возвращает reinterpret_cast<typename TContainerElementTypeCompatibility<NaturalElementType>::ReinterpretType*>(NaturalPtr)
```

<a id="sym-1207834"></a>

## UE::Core::ArrayView::Private::TIsCompatibleRangeType::GetData

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 53 · function

```
decltype(auto) UE::Core::ArrayView::Private::TIsCompatibleRangeType::GetData(T && Arg)
```

AST · строки 53–56

```
55 Возвращает GetDataHelper(Forward<T>(Arg))
```

<a id="sym-1207835"></a>

## UE::Core::ArrayView::Private::TIsReinterpretableRangeType::GetData

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 80 · function

```
decltype(auto) UE::Core::ArrayView::Private::TIsReinterpretableRangeType::GetData(T && Arg)
```

AST · строки 80–83

```
82 Возвращает UE::Core::ArrayView::Private::GetReinterpretedDataHelper(Forward<T>(Arg))
```

<a id="sym-1207836"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 140 · prototype

```
TArrayView::TArrayView(const TArrayView &)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207837"></a>

## TArrayView::operator =

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 141 · prototype

```
TArrayView & TArrayView::operator =(const TArrayView &)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1207838"></a>

## TArrayView::~TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 142 · prototype

```
TArrayView::~TArrayView()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1207839"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 147 · function

```
TArrayView::TArrayView()
```

AST · строки 147–151

```
148 Инициализирует — : DataPtr(nullptr) , ArrayNum(0)
150 Пустое тело функции.
```

<a id="sym-1207840"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 181 · function

```
TArrayView::TArrayView(OtherRangeType && Other)
```

AST · строки 181–198

```
182 Инициализирует — : DataPtr(std::conditional_t< TIsCompatibleRangeType<OtherRangeType>::Value, TIsCompatibleRangeType<OtherRangeType>, TIsReinterpretableRangeType<OtherRangeType> >::GetData(Forward<OtherRangeType>(Other)))
188 Объявляет — const auto InCount = GetNum(Forward<OtherRangeType>(Other));
189 Операция — using InCountType = decltype(InCount);
192 Если (sizeof(InCountType) > sizeof(SizeType) || (sizeof(InCountType) == sizeof(SizeType) && std::is_unsigned_v<InCountType>))
194   Вызывает check(InCount <= static_cast<InCountType>(TNumericLimits<SizeType>::Max()))
197 Записывает в ArrayNum значение (SizeType)InCount
```

<a id="sym-1207841"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 213 · function

```
TArrayView::TArrayView(OtherRangeType && Other UE_LIFETIMEBOUND)
```

AST · строки 213–231

```
214 Инициализирует — : DataPtr(std::conditional_t< TIsCompatibleRangeType<OtherRangeType>::Value, TIsCompatibleRangeType<OtherRangeType>, TIsReinterpretableRangeType<OtherRangeType> >::GetData(Forward<OtherRangeType>(Other)))
220 Объявляет — const auto InCount = GetNum(Forward<OtherRangeType>(Other));
221 Операция — using InCountType = decltype(InCount);
222 Если (sizeof(InCountType) > sizeof(SizeType) || (sizeof(InCountType) == sizeof(SizeType) && std::is_unsigned_v<InCountType>))
224   Вызывает check(InCount >= 0 && InCount <= static_cast<InCountType>(TNumericLimits<SizeType>::Max()))
226 Иначе
228   Вызывает check(InCount >= 0)
230 Записывает в ArrayNum значение (SizeType)InCount
```

<a id="sym-1207842"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 243 · function

```
TArrayView::TArrayView(OtherElementType * InData UE_LIFETIMEBOUND,SizeType InCount)
```

AST · строки 243–248

```
244 Инициализирует — : DataPtr(InData) , ArrayNum(InCount)
247 Вызывает check(ArrayNum >= 0)
```

<a id="sym-1207843"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 255 · function

```
TArrayView::TArrayView(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

AST · строки 255–260

```
257 Инициализирует — : DataPtr(GetDataHelper(List)) , ArrayNum(GetNum(List))
259 Пустое тело функции.
```

<a id="sym-1207844"></a>

## TArrayView::operator =

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 291 · function

```
UE_REWRITE TArrayView & TArrayView::operator =(OtherRangeType && Other)
```

Границы Ctags · строки 291–294

```
293 Возвращает *this = TArrayView(Forward<OtherRangeType>(Other))
```

<a id="sym-1207845"></a>

## TArrayView::operator =

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 309 · function

```
UE_REWRITE TArrayView & TArrayView::operator =(OtherRangeType && Other UE_LIFETIMEBOUND)
```

Границы Ctags · строки 309–312

```
311 Возвращает *this = TArrayView(Forward<OtherRangeType>(Other))
```

<a id="sym-1207846"></a>

## TArrayView::operator =

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 319 · function

```
UE_REWRITE TArrayView & TArrayView::operator =(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

Границы Ctags · строки 319–323

```
322 Возвращает *this = TArrayView(List)
```

<a id="sym-1207847"></a>

## TArrayView::TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 336 · function

```
TArrayView::TArrayView(FIntrusiveUnsetOptionalState)
```

AST · строки 336–340

```
337 Инициализирует — : DataPtr(nullptr) , ArrayNum(-1)
339 Пустое тело функции.
```

<a id="sym-1207848"></a>

## TArrayView::UEOpEquals

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 341 · function

```
bool TArrayView::UEOpEquals(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда -1.

AST · строки 341–344

```
343 Возвращает ArrayNum == -1
```

<a id="sym-1207849"></a>

## TArrayView::GetData

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 356 · function

```
UE_FORCEINLINE_HINT ElementType * TArrayView::GetData() const
```

AST · строки 356–359

```
358 Возвращает DataPtr
```

<a id="sym-1207850"></a>

## TArrayView::GetTypeSize

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 366 · function

```
UE_FORCEINLINE_HINT size_t TArrayView::GetTypeSize()
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает sizeof(ElementType)
```

<a id="sym-1207851"></a>

## TArrayView::GetTypeAlignment

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 374 · function

```
UE_FORCEINLINE_HINT size_t TArrayView::GetTypeAlignment()
```

Возвращает результат alignof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает alignof(ElementType)
```

<a id="sym-1207852"></a>

## TArrayView::CheckInvariants

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 382 · function

```
UE_FORCEINLINE_HINT void TArrayView::CheckInvariants() const
```

Передаёт управление checkSlow с аргументами ArrayNum >= 0. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает checkSlow(ArrayNum >= 0)
```

<a id="sym-1207853"></a>

## TArrayView::RangeCheck

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 392 · function

```
void TArrayView::RangeCheck(SizeType Index) const
```

AST · строки 392–397

```
394 Вызывает CheckInvariants()
396 Вызывает checkf((Index >= 0) & (Index < ArrayNum),TEXT("Array index out of bounds: %lld from an array of size %lld"), (long long)Index, (long long)ArrayNum)
```

<a id="sym-1207854"></a>

## TArrayView::SliceRangeCheck

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 406 · function

```
void TArrayView::SliceRangeCheck(SizeType Index,SizeType InNum) const
```

AST · строки 406–411

```
408 Вызывает checkf(Index >= 0, TEXT("Invalid index (%lld)"), (long long)Index)
409 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%lld)"), (long long)InNum)
410 Вызывает checkf(Index + InNum <= ArrayNum, TEXT("Range (index: %lld, count: %lld) lies outside the view of %lld elements"), (long long)Index, (long long)InNum, (long long)ArrayNum)
```

<a id="sym-1207855"></a>

## TArrayView::IsValidIndex

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 420 · function

```
UE_FORCEINLINE_HINT bool TArrayView::IsValidIndex(SizeType Index) const
```

AST · строки 420–423

```
422 Возвращает (Index >= 0) && (Index < ArrayNum)
```

<a id="sym-1207856"></a>

## TArrayView::IsEmpty

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 431 · function

```
bool TArrayView::IsEmpty() const
```

Результат определяет оператор == для левого операнда ArrayNum и правого операнда 0.

AST · строки 431–434

```
433 Возвращает ArrayNum == 0
```

<a id="sym-1207857"></a>

## TArrayView::Num

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 441 · function

```
UE_FORCEINLINE_HINT SizeType TArrayView::Num() const
```

AST · строки 441–444

```
443 Возвращает ArrayNum
```

<a id="sym-1207858"></a>

## TArrayView::NumBytes

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 447 · function

```
UE_FORCEINLINE_HINT SIZE_T TArrayView::NumBytes() const
```

AST · строки 447–450

```
449 Возвращает static_cast<SIZE_T>(ArrayNum) * sizeof(ElementType)
```

<a id="sym-1207859"></a>

## TArrayView::operator []

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 457 · function

```
ElementType & TArrayView::operator [](SizeType Index) const
```

Границы Ctags · строки 457–461

```
459 Вызывает RangeCheck(Index)
460 Возвращает GetData()[Index]
```

<a id="sym-1207860"></a>

## TArrayView::Last

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 471 · function

```
ElementType & TArrayView::Last(SizeType IndexFromTheEnd=0) const
```

Границы Ctags · строки 471–475

```
473 Вызывает RangeCheck(ArrayNum - IndexFromTheEnd - 1)
474 Возвращает GetData()[ArrayNum - IndexFromTheEnd - 1]
```

<a id="sym-1207861"></a>

## TArrayView::Slice

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 487 · function

```
TArrayView TArrayView::Slice(SizeType Index,SizeType InNum) const
```

AST · строки 487–491

```
489 Вызывает SliceRangeCheck(Index, InNum)
490 Возвращает TArrayView(DataPtr + Index, InNum)
```

<a id="sym-1207862"></a>

## TArrayView::Left

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 494 · function

```
TArrayView TArrayView::Left(SizeType Count) const
```

AST · строки 494–497

```
496 Возвращает TArrayView(DataPtr, FMath::Clamp(Count, (SizeType)0, ArrayNum))
```

<a id="sym-1207863"></a>

## TArrayView::LeftChop

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 500 · function

```
TArrayView TArrayView::LeftChop(SizeType Count) const
```

AST · строки 500–503

```
502 Возвращает TArrayView(DataPtr, FMath::Clamp(ArrayNum - Count, (SizeType)0, ArrayNum))
```

<a id="sym-1207864"></a>

## TArrayView::Right

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 506 · function

```
TArrayView TArrayView::Right(SizeType Count) const
```

AST · строки 506–510

```
508 Объявляет — const SizeType OutLen = FMath::Clamp(Count, (SizeType)0, ArrayNum);
509 Возвращает TArrayView(DataPtr + ArrayNum - OutLen, OutLen)
```

<a id="sym-1207865"></a>

## TArrayView::RightChop

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 513 · function

```
TArrayView TArrayView::RightChop(SizeType Count) const
```

AST · строки 513–517

```
515 Объявляет — const SizeType OutLen = FMath::Clamp(ArrayNum - Count, (SizeType)0, ArrayNum);
516 Возвращает TArrayView(DataPtr + ArrayNum - OutLen, OutLen)
```

<a id="sym-1207866"></a>

## TArrayView::Mid

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 520 · function

```
TArrayView TArrayView::Mid(SizeType Index,SizeType Count=TNumericLimits<SizeType>::Max ()) const
```

AST · строки 520–538

```
522 Объявляет — ElementType* const CurrentStart = GetData();
523 Объявляет — const SizeType CurrentLength = Num();
526 Объявляет — const SizeType NegativeIndexOffset = (Index < 0) ? Index : 0;
527 Обновляет Count операцией += с NegativeIndexOffset
528 Обновляет Index операцией -= с NegativeIndexOffset
531 Записывает в Index значение (Index > CurrentLength) ? CurrentLength : Index
534 Записывает в Count значение FMath::Clamp(Count, (SizeType)0, (CurrentLength - Index))
536 Объявляет — TArrayView Result = TArrayView(CurrentStart + Index, Count);
537 Возвращает Result
```

<a id="sym-1207867"></a>

## TArrayView::LeftInline

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 541 · function

```
void TArrayView::LeftInline(SizeType CharCount)
```

AST · строки 541–544

```
543 Записывает в *this значение Left(CharCount)
```

<a id="sym-1207868"></a>

## TArrayView::LeftChopInline

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 547 · function

```
void TArrayView::LeftChopInline(SizeType CharCount)
```

AST · строки 547–550

```
549 Записывает в *this значение LeftChop(CharCount)
```

<a id="sym-1207869"></a>

## TArrayView::RightInline

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 553 · function

```
void TArrayView::RightInline(SizeType CharCount)
```

AST · строки 553–556

```
555 Записывает в *this значение Right(CharCount)
```

<a id="sym-1207870"></a>

## TArrayView::RightChopInline

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 559 · function

```
void TArrayView::RightChopInline(SizeType CharCount)
```

AST · строки 559–562

```
561 Записывает в *this значение RightChop(CharCount)
```

<a id="sym-1207871"></a>

## TArrayView::MidInline

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 565 · function

```
void TArrayView::MidInline(SizeType Position,SizeType CharCount=TNumericLimits<SizeType>::Max ())
```

AST · строки 565–568

```
567 Записывает в *this значение Mid(Position, CharCount)
```

<a id="sym-1207872"></a>

## TArrayView::Find

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 578 · function

```
bool TArrayView::Find(const ElementType & Item,SizeType & Index) const
```

AST · строки 578–582

```
580 Записывает в Index значение this->Find(Item)
581 Возвращает Index != static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207873"></a>

## TArrayView::Find

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 591 · function

```
SizeType TArrayView::Find(const ElementType & Item) const
```

AST с фрагментами · строки 591–602

```
593 Объявляет — const ElementType* RESTRICT Start = GetData();
594 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
596   Если (*Data == Item)
598     Возвращает static_cast<SizeType>(Data - Start)
601 Возвращает static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207874"></a>

## TArrayView::FindLast

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 612 · function

```
bool TArrayView::FindLast(const ElementType & Item,SizeType & Index) const
```

AST · строки 612–616

```
614 Записывает в Index значение this->FindLast(Item)
615 Возвращает Index != static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207875"></a>

## TArrayView::FindLast

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 624 · function

```
SizeType TArrayView::FindLast(const ElementType & Item) const
```

AST с фрагментами · строки 624–635

```
626 Цикл — for (const ElementType* RESTRICT Start = GetData(), *RESTRICT Data = Start + ArrayNum; Data != Start; )
628   Операция — --Data
629   Если (*Data == Item)
631     Возвращает static_cast<SizeType>(Data - Start)
634 Возвращает static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207876"></a>

## TArrayView::FindLastByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 646 · function

```
SizeType TArrayView::FindLastByPredicate(Predicate Pred,SizeType StartIndex) const
```

AST с фрагментами · строки 646–658

```
648 Вызывает check(StartIndex >= 0 && StartIndex <= this->Num())
649 Цикл — for (const ElementType* RESTRICT Start = GetData(), *RESTRICT Data = Start + StartIndex; Data != Start; )
651   Операция — --Data
652   Если (::Invoke(Pred, *Data))
654     Возвращает static_cast<SizeType>(Data - Start)
657 Возвращает static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207877"></a>

## TArrayView::FindLastByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 668 · function

```
UE_FORCEINLINE_HINT SizeType TArrayView::FindLastByPredicate(Predicate Pred) const
```

Возвращает результат FindLastByPredicate с аргументами Pred, ArrayNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает FindLastByPredicate(Pred, ArrayNum)
```

<a id="sym-1207878"></a>

## TArrayView::IndexOfByKey

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 683 · function

```
SizeType TArrayView::IndexOfByKey(const KeyType & Key) const
```

AST с фрагментами · строки 683–694

```
685 Объявляет — const ElementType* RESTRICT Start = GetData();
686 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Start + ArrayNum; Data != DataEnd; ++Data)
688   Если (*Data == Key)
690     Возвращает static_cast<SizeType>(Data - Start)
693 Возвращает static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207879"></a>

## TArrayView::IndexOfByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 705 · function

```
SizeType TArrayView::IndexOfByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 705–716

```
707 Объявляет — const ElementType* RESTRICT Start = GetData();
708 Цикл — for (const ElementType* RESTRICT Data = Start, *RESTRICT DataEnd = Start + ArrayNum; Data != DataEnd; ++Data)
710   Если (::Invoke(Pred, *Data))
712     Возвращает static_cast<SizeType>(Data - Start)
715 Возвращает static_cast<SizeType>(INDEX_NONE)
```

<a id="sym-1207880"></a>

## TArrayView::FindByKey

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 727 · function

```
ElementType * TArrayView::FindByKey(const KeyType & Key) const
```

AST с фрагментами · строки 727–738

```
729 Цикл — for (ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
731   Если (*Data == Key)
733     Возвращает Data
737 Возвращает nullptr
```

<a id="sym-1207881"></a>

## TArrayView::FindByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 749 · function

```
ElementType * TArrayView::FindByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 749–760

```
751 Цикл — for (ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
753   Если (::Invoke(Pred, *Data))
755     Возвращает Data
759 Возвращает nullptr
```

<a id="sym-1207882"></a>

## TArrayView::FilterByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 771 · function

```
TArray<std::remove_const_t<ElementType>> TArrayView::FilterByPredicate(Predicate Pred) const
```

AST с фрагментами · строки 771–782

```
773 Объявляет — TArray<std::remove_const_t<ElementType>> FilterResults;
774 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
776   Если (::Invoke(Pred, *Data))
778     Вызывает FilterResults.Add(*Data)
781 Возвращает FilterResults
```

<a id="sym-1207883"></a>

## TArrayView::Contains

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 790 · function

```
bool TArrayView::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 790–800

```
792 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + ArrayNum; Data != DataEnd; ++Data)
794   Если (*Data == Item)
796     Возвращает true
799 Возвращает false
```

<a id="sym-1207884"></a>

## TArrayView::ContainsByPredicate

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 810 · function

```
UE_FORCEINLINE_HINT bool TArrayView::ContainsByPredicate(Predicate Pred) const
```

AST · строки 810–813

```
812 Возвращает FindByPredicate(Pred) != nullptr
```

<a id="sym-1207885"></a>

## TArrayView::begin

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 820 · function

```
UE_FORCEINLINE_HINT ElementType * TArrayView::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–820

```
820 Возвращает GetData()
```

<a id="sym-1207886"></a>

## TArrayView::end

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 821 · function

```
UE_FORCEINLINE_HINT ElementType * TArrayView::end() const
```

AST · строки 821–821

```
821 Возвращает GetData() + Num()
```

<a id="sym-1207887"></a>

## TArrayView::rbegin

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 822 · function

```
UE_FORCEINLINE_HINT TReversePointerIterator<ElementType> TArrayView::rbegin() const
```

AST · строки 822–822

```
822 Возвращает TReversePointerIterator<ElementType>(GetData() + Num())
```

<a id="sym-1207888"></a>

## TArrayView::rend

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 823 · function

```
UE_FORCEINLINE_HINT TReversePointerIterator<ElementType> TArrayView::rend() const
```

Границы Ctags · строки 823–823

```
823 Возвращает TReversePointerIterator<ElementType>(GetData())
```

<a id="sym-1207889"></a>

## TArrayView::Sort

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 834 · function

```
void TArrayView::Sort()
```

AST · строки 834–837

```
836 Вызывает Algo::Sort(*this, TDereferenceWrapper<ElementType, TLess<>>(TLess<>()))
```

<a id="sym-1207890"></a>

## TArrayView::Sort

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 849 · function

```
void TArrayView::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 849–853

```
851 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
852 Вызывает Algo::Sort(*this, PredicateWrapper)
```

<a id="sym-1207891"></a>

## TArrayView::StableSort

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 864 · function

```
void TArrayView::StableSort()
```

AST · строки 864–867

```
866 Вызывает Algo::StableSort(*this, TDereferenceWrapper<ElementType, TLess<>>(TLess<>()))
```

<a id="sym-1207892"></a>

## TArrayView::StableSort

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 881 · function

```
void TArrayView::StableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 881–885

```
883 Объявляет — TDereferenceWrapper<ElementType, PREDICATE_CLASS> PredicateWrapper(Predicate);
884 Вызывает Algo::StableSort(*this, PredicateWrapper)
```

<a id="sym-1207893"></a>

## TArrayView::UEOpEquals

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 891 · prototype

```
bool TArrayView::UEOpEquals(TArrayView<OtherElementType,OtherSizeType>) const
```

Явное объявление · строки 891–891

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207894"></a>

## TArrayView::UEOpEquals

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 901 · function

```
requires (std::is_convertible_v<decltype(GetDataHelper (std::declval<RangeType &> ())) ,const ElementType * >)bool TArrayView::UEOpEquals(RangeType && Rhs) const
```

AST · строки 901–905

```
903 Объявляет — auto Count = GetNum(Rhs);
904 Возвращает Count == ArrayNum && CompareItems(DataPtr, GetDataHelper(Rhs), Count)
```

<a id="sym-1207895"></a>

## TArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 913 · prototype

```
TArrayView(T *,int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207896"></a>

## MakeArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 934 · function

```
auto MakeArrayView(OtherRangeType && Other)
```

AST · строки 934–937

```
936 Возвращает TArrayView<std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207897"></a>

## MakeArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 944 · function

```
auto MakeArrayView64(OtherRangeType && Other)
```

AST · строки 944–947

```
946 Возвращает TArrayView64<std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207898"></a>

## MakeArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 954 · function

```
auto MakeArrayView(OtherRangeType && Other UE_LIFETIMEBOUND)
```

Границы Ctags · строки 954–957

```
956 Возвращает TArrayView<std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207899"></a>

## MakeArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 964 · function

```
auto MakeArrayView64(OtherRangeType && Other UE_LIFETIMEBOUND)
```

Границы Ctags · строки 964–967

```
966 Возвращает TArrayView64<std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207900"></a>

## MakeArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 970 · function

```
TArrayView<ElementType> MakeArrayView(ElementType * Pointer UE_LIFETIMEBOUND,int32 Size)
```

Границы Ctags · строки 970–973

```
972 Возвращает TArrayView<ElementType>(Pointer, Size)
```

<a id="sym-1207901"></a>

## MakeArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 976 · function

```
TArrayView64<ElementType> MakeArrayView64(ElementType * Pointer UE_LIFETIMEBOUND,int64 Size)
```

Границы Ctags · строки 976–979

```
978 Возвращает TArrayView64<ElementType>(Pointer, Size)
```

<a id="sym-1207902"></a>

## MakeArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 982 · function

```
TArrayView<const ElementType> MakeArrayView(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

AST · строки 982–985

```
984 Возвращает TArrayView<const ElementType>(List.begin(), List.size())
```

<a id="sym-1207903"></a>

## MakeArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 988 · function

```
TArrayView64<const ElementType> MakeArrayView64(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

AST · строки 988–991

```
990 Возвращает TArrayView64<const ElementType>(List.begin(), List.size())
```

<a id="sym-1207904"></a>

## MakeConstArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 998 · function

```
auto MakeConstArrayView(OtherRangeType && Other)
```

AST · строки 998–1001

```
1000 Возвращает TArrayView<const std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207905"></a>

## MakeConstArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1008 · function

```
auto MakeConstArrayView64(OtherRangeType && Other)
```

AST · строки 1008–1011

```
1010 Возвращает TArrayView64<const std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207906"></a>

## MakeConstArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1018 · function

```
auto MakeConstArrayView(OtherRangeType && Other UE_LIFETIMEBOUND)
```

Границы Ctags · строки 1018–1021

```
1020 Возвращает TArrayView<const std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207907"></a>

## MakeConstArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1028 · function

```
auto MakeConstArrayView64(OtherRangeType && Other UE_LIFETIMEBOUND)
```

Границы Ctags · строки 1028–1031

```
1030 Возвращает TArrayView64<const std::remove_pointer_t<decltype(GetData(DeclVal<OtherRangeType&>()))>>(Forward<OtherRangeType>(Other))
```

<a id="sym-1207908"></a>

## MakeConstArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1034 · function

```
TArrayView<const ElementType> MakeConstArrayView(const ElementType * Pointer UE_LIFETIMEBOUND,int32 Size)
```

AST · строки 1034–1037

```
1036 Возвращает TArrayView<const ElementType>(Pointer, Size)
```

<a id="sym-1207909"></a>

## MakeConstArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1040 · function

```
TArrayView64<const ElementType> MakeConstArrayView64(const ElementType * Pointer UE_LIFETIMEBOUND,int64 Size)
```

AST · строки 1040–1043

```
1042 Возвращает TArrayView64<const ElementType>(Pointer, Size)
```

<a id="sym-1207910"></a>

## MakeConstArrayView

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1046 · function

```
TArrayView<const ElementType> MakeConstArrayView(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

AST · строки 1046–1049

```
1048 Возвращает TArrayView<const ElementType>(List.begin(), List.size())
```

<a id="sym-1207911"></a>

## MakeConstArrayView64

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1052 · function

```
TArrayView64<const ElementType> MakeConstArrayView64(std::initializer_list<ElementType> List UE_LIFETIMEBOUND)
```

AST · строки 1052–1055

```
1054 Возвращает TArrayView64<const ElementType>(List.begin(), List.size())
```

<a id="sym-1207912"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1061 · function

```
UE_FORCEINLINE_HINT TArray::TArray(const TArrayView<OtherElementType,OtherSizeType> & Other)
```

AST · строки 1061–1064

```
1063 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207913"></a>

## TArray::TArray

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1068 · function

```
UE_FORCEINLINE_HINT TArray::TArray(ElementAllocatorType && InAllocatorInstance,const TArrayView<OtherElementType,OtherSizeType> & Other)
```

Границы Ctags · строки 1068–1073

```
1071 Вызывает check(!AllocatorInstance.HasAllocation())
1072 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), 0)
```

<a id="sym-1207914"></a>

## TArray::operator =

Source/Runtime/Core/Public/Containers/ArrayView.h, строка 1077 · function

```
TArray<InElementType,InAllocatorType> & TArray::operator =(const TArrayView<OtherElementType,OtherSizeType> & Other)
```

Границы Ctags · строки 1077–1082

```
1079 Вызывает DestructItems(GetData(), ArrayNum)
1080 Вызывает CopyToEmpty(Other.GetData(), Other.Num(), ArrayMax)
1081 Возвращает *this
```

<a id="sym-1207915"></a>

## TArrowWrapper::TArrowWrapper

Source/Runtime/Core/Public/Containers/ArrowWrapper.h, строка 29 · function

```
TArrowWrapper::TArrowWrapper(const WrappedType & InValue)
```

AST · строки 29–32

```
30 Инициализирует — : Value(InValue)
31 Пустое тело функции.
```

<a id="sym-1207916"></a>

## TArrowWrapper::TArrowWrapper

Source/Runtime/Core/Public/Containers/ArrowWrapper.h, строка 34 · function

```
TArrowWrapper::TArrowWrapper(WrappedType && InValue)
```

AST · строки 34–37

```
35 Инициализирует — : Value(MoveTemp(InValue))
36 Пустое тело функции.
```

<a id="sym-1207917"></a>

## TArrowWrapper::operator ->

Source/Runtime/Core/Public/Containers/ArrowWrapper.h, строка 39 · function

```
const WrappedType * TArrowWrapper::operator ->() const
```

Применяет унарный оператор & к this->Value и возвращает результат.

AST · строки 39–42

```
41 Возвращает &this->Value
```

<a id="sym-1207918"></a>

## FTSBackgroundableTicker::GetCoreTicker

Source/Runtime/Core/Public/Containers/BackgroundableTicker.h, строка 17 · prototype

```
FTSBackgroundableTicker & FTSBackgroundableTicker::GetCoreTicker()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189178)

<a id="sym-1207919"></a>

## FTSBackgroundableTicker::FTSBackgroundableTicker

Source/Runtime/Core/Public/Containers/BackgroundableTicker.h, строка 19 · prototype

```
FTSBackgroundableTicker::FTSBackgroundableTicker()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189179)

<a id="sym-1207920"></a>

## FTSBackgroundableTicker::~FTSBackgroundableTicker

Source/Runtime/Core/Public/Containers/BackgroundableTicker.h, строка 20 · prototype

```
FTSBackgroundableTicker::~FTSBackgroundableTicker()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189182)

<a id="sym-1207921"></a>

## TBasicArray::TBasicArray

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 24 · function

```
TBasicArray::TBasicArray()
```

AST · строки 24–27

```
25 Инициализирует — : Data(nullptr)
26 Пустое тело функции.
```

<a id="sym-1207922"></a>

## TBasicArray::TBasicArray

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 30 · prototype

```
TBasicArray::TBasicArray(const TBasicArray &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207923"></a>

## TBasicArray::operator =

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 31 · prototype

```
TBasicArray & TBasicArray::operator =(const TBasicArray &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1207924"></a>

## TBasicArray::TBasicArray

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 33 · function

```
TBasicArray::TBasicArray(TBasicArray && Other)
```

AST · строки 33–37

```
34 Инициализирует — : Data(Other.Data)
36 Записывает в Other.Data значение nullptr
```

<a id="sym-1207925"></a>

## TBasicArray::operator =

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 39 · function

```
TBasicArray & TBasicArray::operator =(TBasicArray && Other)
```

Границы Ctags · строки 39–48

```
41 Объявляет — TBasicArray Temp(MoveTemp(Other));
43 Объявляет — FData* TempData = Temp.Data;
44 Записывает в Temp.Data значение this->Data
45 Записывает в this->Data значение TempData
47 Возвращает *this
```

<a id="sym-1207926"></a>

## TBasicArray::~TBasicArray

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 50 · function

```
TBasicArray::~TBasicArray()
```

AST · строки 50–57

```
52 Если (FData* LocalData = this->Data)
54   Вызывает DestructItems(LocalData->Data, LocalData->Num)
55   Вызывает FMemory::Free(LocalData)
```

<a id="sym-1207927"></a>

## TBasicArray::Emplace

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 60 · function

```
int32 TBasicArray::Emplace(ArgTypes &&...Args)
```

AST · строки 60–68

```
62 Объявляет — int32 Result = Num();
64 Объявляет — void* LocationToAdd = InsertUninitialized(Result);
65 Операция — ::new (LocationToAdd) T(Forward<ArgTypes>(Args)...)
67 Возвращает Result
```

<a id="sym-1207928"></a>

## TBasicArray::EmplaceAt

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 71 · function

```
void TBasicArray::EmplaceAt(int32 Index,ArgTypes &&...Args)
```

AST · строки 71–75

```
73 Объявляет — void* LocationToAdd = InsertUninitialized(Index);
74 Операция — ::new (LocationToAdd) T(Forward<ArgTypes>(Args)...)
```

<a id="sym-1207929"></a>

## TBasicArray::RemoveAt

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 77 · function

```
void TBasicArray::RemoveAt(int32 Index,int32 NumToRemove=1)
```

AST · строки 77–89

```
79 Если (NumToRemove > 0)
81   Объявляет — FData* LocalData = this->Data;
82   Объявляет — int32 LocalNum = LocalData->Num;
84   Объявляет — T* StartToRemove = &LocalData->Data[Index];
85   Вызывает DestructItems(StartToRemove, NumToRemove)
86   Вызывает RelocateConstructItems<T>(StartToRemove, StartToRemove + NumToRemove, LocalNum - NumToRemove)
87   Обновляет LocalData->Num операцией -= с NumToRemove
```

<a id="sym-1207930"></a>

## TBasicArray::IsEmpty

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 91 · function

```
bool TBasicArray::IsEmpty() const
```

AST · строки 91–94

```
93 Возвращает Num() == 0
```

<a id="sym-1207931"></a>

## TBasicArray::Num

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 96 · function

```
int32 TBasicArray::Num() const
```

AST · строки 96–100

```
98 Объявляет — FData* LocalData = Data;
99 Возвращает LocalData ? LocalData->Num : 0
```

<a id="sym-1207932"></a>

## TBasicArray::GetData

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 102 · function

```
T * TBasicArray::GetData()
```

AST · строки 102–106

```
104 Объявляет — FData* LocalData = Data;
105 Возвращает LocalData ? &LocalData->Data[0] : nullptr
```

<a id="sym-1207933"></a>

## TBasicArray::GetData

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 108 · function

```
UE_FORCEINLINE_HINT const T * TBasicArray::GetData() const
```

AST · строки 108–111

```
110 Возвращает const_cast<TBasicArray*>(this)->GetData()
```

<a id="sym-1207934"></a>

## TBasicArray::operator []

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 113 · function

```
UE_FORCEINLINE_HINT T & TBasicArray::operator [](int32 Index)
```

Границы Ctags · строки 113–116

```
115 Возвращает GetData()[Index]
```

<a id="sym-1207935"></a>

## TBasicArray::operator []

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 118 · function

```
UE_FORCEINLINE_HINT const T & TBasicArray::operator [](int32 Index) const
```

Границы Ctags · строки 118–121

```
120 Возвращает GetData()[Index]
```

<a id="sym-1207936"></a>

## TBasicArray::ApplyGrowthFactor

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 126 · function

```
UE_FORCEINLINE_HINT int32 TBasicArray::ApplyGrowthFactor(int32 CurrentNum)
```

AST · строки 126–129

```
128 Возвращает CurrentNum + CurrentNum / 2
```

<a id="sym-1207937"></a>

## TBasicArray::InsertUninitialized

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 131 · function

```
void * TBasicArray::InsertUninitialized(int32 IndexToAdd)
```

AST · строки 131–163

```
133 Объявляет — FData* LocalData = this->Data;
134 Объявляет — T* LocationToAdd = nullptr;
135 Если (!LocalData)
139   Записывает в LocalData значение (FData*)FMemory::Malloc(sizeof(FData) + InitialReservationSize * sizeof(T))
140   Записывает в LocalData->Num значение 1
141   Записывает в LocalData->Max значение InitialReservationSize
142   Записывает в Data значение LocalData
143   Записывает в LocationToAdd значение LocalData->Data
145 Иначе
147   Объявляет — int32 LocalNum = LocalData->Num;
148   Объявляет — int32 LocalMax = LocalData->Max;
150   Если (LocalNum == LocalMax)
152     Записывает в LocalMax значение ApplyGrowthFactor(LocalMax)
153     Записывает в LocalData значение (FData*)FMemory::Realloc(LocalData, sizeof(FData) + LocalMax * sizeof(T))
154     Записывает в LocalData->Max значение LocalMax
155     Записывает в this->Data значение LocalData
157   Записывает в LocationToAdd значение LocalData->Data + IndexToAdd
158   Вызывает RelocateConstructItems<T>(LocationToAdd + 1, LocationToAdd, LocalNum - IndexToAdd)
159   Операция — ++LocalData->Num
162 Возвращает LocationToAdd
```

<a id="sym-1207938"></a>

## begin

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 174 · function

```
T * begin(TBasicArray & Arr)
```

Возвращает результат Arr.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает Arr.GetData()
```

<a id="sym-1207939"></a>

## begin

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 175 · function

```
const T * begin(const TBasicArray & Arr)
```

Возвращает результат Arr.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Arr.GetData()
```

<a id="sym-1207940"></a>

## end

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 176 · function

```
T * end(TBasicArray & Arr)
```

AST · строки 176–176

```
176 Возвращает Arr.GetData() + Arr.Num()
```

<a id="sym-1207941"></a>

## end

Source/Runtime/Core/Public/Containers/BasicArray.h, строка 177 · function

```
const T * end(const TBasicArray & Arr)
```

AST · строки 177–177

```
177 Возвращает Arr.GetData() + Arr.Num()
```

<a id="sym-1207942"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 24 · prototype

```
FBinaryHeap::FBinaryHeap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1207943"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 25 · prototype

```
FBinaryHeap::FBinaryHeap(uint32 InHeapSize,uint32 InIndexSize)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207969)

<a id="sym-1207944"></a>

## FBinaryHeap::~FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 26 · prototype

```
FBinaryHeap::~FBinaryHeap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1207945"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 28 · prototype

```
FBinaryHeap::FBinaryHeap(const FBinaryHeap &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207946"></a>

## FBinaryHeap::operator =

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 29 · prototype

```
void FBinaryHeap::operator =(const FBinaryHeap &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1207947"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 30 · prototype

```
FBinaryHeap::FBinaryHeap(FBinaryHeap && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1207948"></a>

## FBinaryHeap::Clear

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 32 · prototype

```
void FBinaryHeap::Clear()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207972)

<a id="sym-1207949"></a>

## FBinaryHeap::Free

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 33 · prototype

```
void FBinaryHeap::Free()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207973)

<a id="sym-1207950"></a>

## FBinaryHeap::Resize

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 34 · prototype

```
void FBinaryHeap::Resize(uint32 NewHeapSize,uint32 NewIndexSize)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207976)

<a id="sym-1207951"></a>

## FBinaryHeap::IsEmpty

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 36 · function

```
bool FBinaryHeap::IsEmpty() const
```

Результат определяет оператор == для левого операнда HeapNum и правого операнда 0.

AST · строки 36–36

```
36 Возвращает HeapNum == 0
```

<a id="sym-1207952"></a>

## FBinaryHeap::Num

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 37 · function

```
uint32 FBinaryHeap::Num() const
```

AST · строки 37–37

```
37 Возвращает HeapNum
```

<a id="sym-1207953"></a>

## FBinaryHeap::GetHeapSize

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 38 · function

```
uint32 FBinaryHeap::GetHeapSize() const
```

AST · строки 38–38

```
38 Возвращает HeapSize
```

<a id="sym-1207954"></a>

## FBinaryHeap::GetIndexSize

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 39 · function

```
uint32 FBinaryHeap::GetIndexSize() const
```

AST · строки 39–39

```
39 Возвращает IndexSize
```

<a id="sym-1207955"></a>

## FBinaryHeap::IsPresent

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 41 · prototype

```
bool FBinaryHeap::IsPresent(IndexType Index) const
```

[Разбор связанной реализации](symbols-1208.md#sym-1207977)

<a id="sym-1207956"></a>

## FBinaryHeap::GetKey

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 42 · prototype

```
KeyType FBinaryHeap::GetKey(IndexType Index) const
```

[Разбор связанной реализации](symbols-1208.md#sym-1207978)

<a id="sym-1207957"></a>

## FBinaryHeap::Peek

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 43 · prototype

```
IndexType FBinaryHeap::Peek(IndexType Index) const
```

[Разбор связанной реализации](symbols-1208.md#sym-1207979)

<a id="sym-1207958"></a>

## FBinaryHeap::Top

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 45 · prototype

```
IndexType FBinaryHeap::Top() const
```

[Разбор связанной реализации](symbols-1208.md#sym-1207980)

<a id="sym-1207959"></a>

## FBinaryHeap::Pop

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 46 · prototype

```
void FBinaryHeap::Pop()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207981)

<a id="sym-1207960"></a>

## FBinaryHeap::Add

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 48 · prototype

```
void FBinaryHeap::Add(KeyType Key,IndexType Index)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207982)

<a id="sym-1207961"></a>

## FBinaryHeap::Update

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 49 · prototype

```
void FBinaryHeap::Update(KeyType Key,IndexType Index)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207983)

<a id="sym-1207962"></a>

## FBinaryHeap::Remove

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 50 · prototype

```
void FBinaryHeap::Remove(IndexType Index)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207984)

<a id="sym-1207963"></a>

## FBinaryHeap::ResizeHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 53 · prototype

```
void FBinaryHeap::ResizeHeap(uint32 NewHeapSize)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207974)

<a id="sym-1207964"></a>

## FBinaryHeap::ResizeIndexes

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 54 · prototype

```
void FBinaryHeap::ResizeIndexes(uint32 NewIndexSize)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207975)

<a id="sym-1207965"></a>

## FBinaryHeap::UpHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 56 · prototype

```
void FBinaryHeap::UpHeap(IndexType HeapIndex)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207985)

<a id="sym-1207966"></a>

## FBinaryHeap::DownHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 57 · prototype

```
void FBinaryHeap::DownHeap(IndexType HeapIndex)
```

[Разбор связанной реализации](symbols-1208.md#sym-1207986)

<a id="sym-1207967"></a>

## FBinaryHeap::ResetInternal

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 62 · prototype

```
void FBinaryHeap::ResetInternal()
```

[Разбор связанной реализации](symbols-1208.md#sym-1207987)

Комментарий исходника

```
Reset internal variables to a cleared state, does not free data.
```

<a id="sym-1207968"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 75 · function

```
UE_FORCEINLINE_HINT FBinaryHeap::FBinaryHeap()
```

Передаёт управление ResetInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает ResetInternal()
```

<a id="sym-1207969"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 81 · function

```
FBinaryHeap::FBinaryHeap(uint32 InHeapSize,uint32 InIndexSize)
```

AST · строки 81–91

```
82 Инициализирует — : HeapNum(0) , HeapSize( InHeapSize ) , IndexSize( InIndexSize )
86 Записывает в Heap значение new IndexType[ HeapSize ]
87 Записывает в Keys значение new KeyType[ IndexSize ]
88 Записывает в HeapIndexes значение new IndexType[ IndexSize ]
90 Вызывает FMemory::Memset( HeapIndexes, 0xff, IndexSize * sizeof( IndexType ) )
```

<a id="sym-1207970"></a>

## FBinaryHeap::FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 94 · function

```
FBinaryHeap::FBinaryHeap(FBinaryHeap<KeyType,IndexType> && Other)
```

AST · строки 94–105

```
96 Записывает в HeapNum значение Other.HeapNum
97 Записывает в HeapSize значение Other.HeapSize
98 Записывает в IndexSize значение Other.IndexSize
100 Записывает в Heap значение Other.Heap
101 Записывает в Keys значение Other.Keys
102 Записывает в HeapIndexes значение Other.HeapIndexes
104 Вызывает Other.ResetInternal()
```

<a id="sym-1207971"></a>

## FBinaryHeap::~FBinaryHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 108 · function

```
UE_FORCEINLINE_HINT FBinaryHeap::~FBinaryHeap()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Free()
```

<a id="sym-1207972"></a>

## FBinaryHeap::Clear

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 114 · function

```
void FBinaryHeap::Clear()
```

AST · строки 114–118

```
116 Записывает в HeapNum значение 0
117 Вызывает FMemory::Memset( HeapIndexes, 0xff, IndexSize * sizeof( IndexType ) )
```

<a id="sym-1207973"></a>

## FBinaryHeap::Free

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 121 · function

```
void FBinaryHeap::Free()
```

AST · строки 121–128

```
123 Операция — delete[] Heap
124 Операция — delete[] Keys
125 Операция — delete[] HeapIndexes
127 Вызывает ResetInternal()
```

<a id="sym-1207974"></a>

## FBinaryHeap::ResizeHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 131 · function

```
void FBinaryHeap::ResizeHeap(uint32 NewHeapSize)
```

AST · строки 131–157

```
133 Вызывает checkSlow( NewHeapSize != HeapSize )
135 Если ( NewHeapSize == 0 )
137   Записывает в HeapNum значение 0
138   Записывает в HeapSize значение 0
140   Операция — delete[] Heap
141   Записывает в Heap значение nullptr
143   Завершает вызов без значения
146 Объявляет — IndexType* NewHeap = new IndexType[ NewHeapSize ];
148 Если ( HeapSize != 0 )
150   Вызывает FMemory::Memcpy( NewHeap, Heap, HeapSize * sizeof( IndexType ) )
151   Операция — delete[] Heap
154 Записывает в HeapNum значение FMath::Min( HeapNum, NewHeapSize )
155 Записывает в HeapSize значение NewHeapSize
156 Записывает в Heap значение NewHeap
```

<a id="sym-1207975"></a>

## FBinaryHeap::ResizeIndexes

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 160 · function

```
void FBinaryHeap::ResizeIndexes(uint32 NewIndexSize)
```

AST · строки 160–201

```
162 Вызывает checkSlow( NewIndexSize != IndexSize )
164 Если ( NewIndexSize == 0 )
166   Записывает в IndexSize значение 0
168   Операция — delete[] Keys
169   Операция — delete[] HeapIndexes
171   Записывает в Keys значение nullptr
172   Записывает в HeapIndexes значение nullptr
174   Завершает вызов без значения
177 Объявляет — KeyType* NewKeys = new KeyType[ NewIndexSize ];
178 Объявляет — IndexType* NewHeapIndexes = new IndexType[ NewIndexSize ];
180 Если ( IndexSize != 0 )
182   Вызывает check( NewIndexSize >= IndexSize )
184   Цикл — for( uint32 i = 0; i < IndexSize; i++ )
186     Записывает в NewKeys[i] значение Keys[i]
187     Записывает в NewHeapIndexes[i] значение HeapIndexes[i]
189   Операция — delete[] Keys
190   Операция — delete[] HeapIndexes
193 Цикл — for( uint32 i = IndexSize; i < NewIndexSize; i++ )
195   Записывает в NewHeapIndexes[i] значение (IndexType)-1
198 Записывает в IndexSize значение NewIndexSize
199 Записывает в Keys значение NewKeys
200 Записывает в HeapIndexes значение NewHeapIndexes
```

<a id="sym-1207976"></a>

## FBinaryHeap::Resize

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 204 · function

```
void FBinaryHeap::Resize(uint32 NewHeapSize,uint32 NewIndexSize)
```

AST · строки 204–215

```
206 Если ( NewHeapSize != HeapSize )
208   Вызывает ResizeHeap( NewHeapSize )
211 Если ( NewIndexSize != IndexSize )
213   Вызывает ResizeIndexes( NewIndexSize )
```

<a id="sym-1207977"></a>

## FBinaryHeap::IsPresent

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 218 · function

```
bool FBinaryHeap::IsPresent(IndexType Index) const
```

AST · строки 218–225

```
220 Если (Index >= IndexSize)
222   Возвращает false
224 Возвращает HeapIndexes[ Index ] != (IndexType)-1
```

<a id="sym-1207978"></a>

## FBinaryHeap::GetKey

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 228 · function

```
KeyType FBinaryHeap::GetKey(IndexType Index) const
```

AST · строки 228–232

```
230 Вызывает checkSlow( IsPresent( Index ) )
231 Возвращает Keys[ Index ]
```

<a id="sym-1207979"></a>

## FBinaryHeap::Peek

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 235 · function

```
IndexType FBinaryHeap::Peek(IndexType Index) const
```

AST · строки 235–239

```
237 Вызывает checkSlow(Index < HeapNum)
238 Возвращает Heap[Index]
```

<a id="sym-1207980"></a>

## FBinaryHeap::Top

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 242 · function

```
IndexType FBinaryHeap::Top() const
```

AST · строки 242–247

```
244 Вызывает checkSlow( Heap )
245 Вызывает checkSlow( HeapNum > 0 )
246 Возвращает Heap[0]
```

<a id="sym-1207981"></a>

## FBinaryHeap::Pop

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 250 · function

```
void FBinaryHeap::Pop()
```

AST · строки 250–262

```
252 Вызывает checkSlow( Heap )
253 Вызывает checkSlow( HeapNum > 0 )
255 Объявляет — IndexType Index = Heap[0];
257 Записывает в Heap[0] значение Heap[ --HeapNum ]
258 Записывает в HeapIndexes[ Heap[0] ] значение 0
259 Записывает в HeapIndexes[ Index ] значение (IndexType)-1
261 Вызывает DownHeap(0)
```

<a id="sym-1207982"></a>

## FBinaryHeap::Add

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 265 · function

```
void FBinaryHeap::Add(KeyType Key,IndexType Index)
```

AST · строки 265–286

```
267 Если ( HeapNum == HeapSize )
269   Вызывает ResizeHeap( FMath::Max<uint32>( 32u, HeapSize * 2 ) )
272 Если ( Index >= IndexSize )
274   Вызывает ResizeIndexes(FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo(Index + 1)))
277 Вызывает checkSlow( !IsPresent( Index ) )
279 Объявляет — IndexType HeapIndex = HeapNum++;
280 Записывает в Heap[ HeapIndex ] значение Index
282 Записывает в Keys[ Index ] значение Key
283 Записывает в HeapIndexes[ Index ] значение HeapIndex
285 Вызывает UpHeap( HeapIndex )
```

<a id="sym-1207983"></a>

## FBinaryHeap::Update

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 289 · function

```
void FBinaryHeap::Update(KeyType Key,IndexType Index)
```

AST · строки 289–306

```
291 Вызывает checkSlow( Heap )
292 Вызывает checkSlow( IsPresent( Index ) )
294 Записывает в Keys[ Index ] значение Key
296 Объявляет — IndexType HeapIndex = HeapIndexes[ Index ];
297 Объявляет — IndexType Parent = (HeapIndex - 1) >> 1;
298 Если ( HeapIndex > 0 && Key < Keys[ Heap[ Parent ] ] )
300   Вызывает UpHeap( HeapIndex )
302 Иначе
304   Вызывает DownHeap( HeapIndex )
```

<a id="sym-1207984"></a>

## FBinaryHeap::Remove

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 309 · function

```
void FBinaryHeap::Remove(IndexType Index)
```

AST · строки 309–331

```
311 Если ( !IsPresent( Index ) )
313   Завершает вызов без значения
316 Объявляет — KeyType Key = Keys[ Index ];
317 Объявляет — IndexType HeapIndex = HeapIndexes[ Index ];
319 Записывает в Heap[ HeapIndex ] значение Heap[ --HeapNum ]
320 Записывает в HeapIndexes[ Heap[ HeapIndex ] ] значение HeapIndex
321 Записывает в HeapIndexes[ Index ] значение (IndexType)-1
323 Если ( Key < Keys[ Heap[ HeapIndex ] ] )
325   Вызывает DownHeap( HeapIndex )
327 Иначе
329   Вызывает UpHeap( HeapIndex )
```

<a id="sym-1207985"></a>

## FBinaryHeap::UpHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 334 · function

```
void FBinaryHeap::UpHeap(IndexType HeapIndex)
```

AST · строки 334–354

```
336 Объявляет — IndexType Moving = Heap[ HeapIndex ];
337 Объявляет — IndexType i = HeapIndex;
338 Объявляет — IndexType Parent = (i - 1) >> 1;
340 Цикл с условием — while( i > 0 && Keys[ Moving ] < Keys[ Heap[ Parent ] ] )
342   Записывает в Heap[i] значение Heap[ Parent ]
343   Записывает в HeapIndexes[ Heap[i] ] значение i
345   Записывает в i значение Parent
346   Записывает в Parent значение (i - 1) >> 1
349 Если ( i != HeapIndex )
351   Записывает в Heap[i] значение Moving
352   Записывает в HeapIndexes[ Heap[i] ] значение i
```

<a id="sym-1207986"></a>

## FBinaryHeap::DownHeap

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 357 · function

```
void FBinaryHeap::DownHeap(IndexType HeapIndex)
```

AST · строки 357–392

```
359 Объявляет — IndexType Moving = Heap[ HeapIndex ];
360 Объявляет — IndexType i = HeapIndex;
361 Объявляет — IndexType Left = (i << 1) + 1;
362 Объявляет — IndexType Right = Left + 1;
364 Цикл с условием — while( Left < HeapNum )
366   Объявляет — IndexType Smallest = Left;
367   Если ( Right < HeapNum )
369     Записывает в Smallest значение ( Keys[ Heap[Left] ] < Keys[ Heap[Right] ] ) ? Left : Right
372   Если ( Keys[ Heap[Smallest] ] < Keys[ Moving ] )
374     Записывает в Heap[i] значение Heap[ Smallest ]
375     Записывает в HeapIndexes[ Heap[i] ] значение i
377     Записывает в i значение Smallest
378     Записывает в Left значение (i << 1) + 1
379     Записывает в Right значение Left + 1
381   Иначе
383     Выходит из ближайшего цикла или switch — break;
387 Если ( i != HeapIndex )
389   Записывает в Heap[i] значение Moving
390   Записывает в HeapIndexes[ Heap[i] ] значение i
```

<a id="sym-1207987"></a>

## FBinaryHeap::ResetInternal

Source/Runtime/Core/Public/Containers/BinaryHeap.h, строка 395 · function

```
void FBinaryHeap::ResetInternal()
```

AST · строки 395–403

```
397 Записывает в HeapNum значение 0
398 Записывает в HeapSize значение 0
399 Записывает в IndexSize значение 0
400 Записывает в Heap значение nullptr
401 Записывает в Keys значение nullptr
402 Записывает в HeapIndexes значение nullptr
```

<a id="sym-1207988"></a>

## FBitSet::GetAndClearNextBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 28 · function

```
UE_FORCEINLINE_HINT uint32 FBitSet::GetAndClearNextBit(uint32 & Mask)
```

AST · строки 28–34

```
30 Объявляет — const uint32 LowestBitMask = (Mask) & (-(int32)Mask);
31 Объявляет — const uint32 BitIndex = FMath::FloorLog2(LowestBitMask);
32 Обновляет Mask операцией ^= с LowestBitMask
33 Возвращает BitIndex
```

<a id="sym-1207989"></a>

## FBitSet::CalculateNumWords

Source/Runtime/Core/Public/Containers/BitArray.h, строка 39 · function

```
UE_FORCEINLINE_HINT uint32 FBitSet::CalculateNumWords(int32 NumBits)
```

AST · строки 39–43

```
41 Вызывает checkSlow(NumBits >= 0)
42 Возвращает FMath::DivideAndRoundUp(static_cast<uint32>(NumBits), BitsPerWord)
```

<a id="sym-1207990"></a>

## UE::Core::Private::BitwiseBinaryOperatorImpl

Source/Runtime/Core/Public/Containers/BitArray.h, строка 74 · function

```
void UE::Core::Private::BitwiseBinaryOperatorImpl(const TBitArray<AllocatorA> & InA,const TBitArray<AllocatorB> & InB,TBitArray<OutAllocator> & OutResult,EBitwiseOperatorFlags InFlags,ProjectionType && InProjection)
```

AST · строки 74–135

```
76 Вызывает check((const void*)&InA != (const void*)&InB && (const void*)&InA != (const void*)&OutResult && (const void*)&InB != (const void*)&OutResult)
78 Если (EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::MinSize))
81   Объявляет — const int32 MinNumBits = FMath::Min(InA.Num(), InB.Num());
82   Если (MinNumBits > 0)
84     Вызывает OutResult.Reserve(MinNumBits)
85     Записывает в OutResult.NumBits значение MinNumBits
87     Объявляет — typename TBitArray<AllocatorA>::FConstWordIterator IteratorA(InA);
88     Объявляет — typename TBitArray<AllocatorB>::FConstWordIterator IteratorB(InB);
90     Объявляет — typename TBitArray<OutAllocator>::FWordIterator IteratorResult(OutResult);
92     Цикл — for ( ; IteratorResult; ++IteratorResult, ++IteratorA, ++IteratorB)
94       Объявляет — const uint32 NewValue = Invoke(InProjection, IteratorA.GetWord(), IteratorB.GetWord());
95       Вызывает IteratorResult.SetWord(NewValue)
100 Иначе
100   Если (EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::MaxSize))
103     Объявляет — const int32 MaxNumBits = FMath::Max(InA.Num(), InB.Num());
104     Объявляет — const uint32 MissingBitsFill = EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::OneFillMissingBits) ? ~0u : 0;
106     Если (MaxNumBits)
108       Вызывает OutResult.Reserve(MaxNumBits)
109       Записывает в OutResult.NumBits значение MaxNumBits
111       Объявляет — typename TBitArray<AllocatorA>::FConstWordIterator IteratorA(InA);
112       Объявляет — typename TBitArray<AllocatorB>::FConstWordIterator IteratorB(InB);
114       Вызывает IteratorA.FillMissingBits(MissingBitsFill)
115       Вызывает IteratorB.FillMissingBits(MissingBitsFill)
117       Объявляет — typename TBitArray<OutAllocator>::FWordIterator IteratorResult(OutResult);
119       Цикл — for ( ; IteratorResult; ++IteratorResult, ++IteratorA, ++IteratorB)
121         Объявляет — uint32 A = IteratorA ? IteratorA.GetWord() : MissingBitsFill;
122         Объявляет — uint32 B = IteratorB ? IteratorB.GetWord() : MissingBitsFill;
124         Вызывает IteratorResult.SetWord(Invoke(InProjection, A, B))
129   Иначе
131     Вызывает checkf(false, TEXT("Invalid size flag specified for binary bitwise AND"))
134 Вызывает OutResult.CheckInvariants()
```

<a id="sym-1207991"></a>

## UE::Core::Private::BitwiseOperatorImpl

Source/Runtime/Core/Public/Containers/BitArray.h, строка 139 · function

```
void UE::Core::Private::BitwiseOperatorImpl(const TBitArray<OtherAllocator> & InOther,TBitArray<OutAllocator> & OutResult,EBitwiseOperatorFlags InFlags,ProjectionType && InProjection)
```

AST · строки 139–184

```
141 Если (std::is_same_v<OtherAllocator, OutAllocator>)
143   Вызывает check(&InOther != &OutResult)
146 Объявляет — int32 NewNumBits = OutResult.NumBits;
147 Если (EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::MinSize))
149   Записывает в NewNumBits значение FMath::Min(InOther.Num(), OutResult.Num())
151 Иначе
151   Если (EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::MaxSize))
153     Записывает в NewNumBits значение FMath::Max(InOther.Num(), OutResult.Num())
156 Объявляет — const int32 SizeDifference = NewNumBits - OutResult.NumBits;
157 Если (SizeDifference < 0)
159   Записывает в OutResult.NumBits значение NewNumBits
160   Вызывает OutResult.ClearPartialSlackBits()
162 Иначе
162   Если (SizeDifference > 0)
164     Объявляет — const bool bPadValue = EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::OneFillMissingBits);
165     Вызывает OutResult.Add(bPadValue, SizeDifference)
168 Объявляет — const uint32 MissingBitsFill = EnumHasAnyFlags(InFlags, EBitwiseOperatorFlags::OneFillMissingBits) ? ~0u : 0;
169 Если (OutResult.NumBits != 0)
171   Объявляет — typename TBitArray<OtherAllocator>::FConstWordIterator IteratorOther(InOther);
172   Вызывает IteratorOther.FillMissingBits(MissingBitsFill)
174   Объявляет — typename TBitArray<OutAllocator>::FWordIterator IteratorResult(OutResult);
176   Цикл — for ( ; IteratorResult; ++IteratorResult, ++IteratorOther)
178     Объявляет — const uint32 OtherValue = IteratorOther ? IteratorOther.GetWord() : MissingBitsFill;
179     Вызывает IteratorResult.SetWord(Invoke(InProjection, IteratorResult.GetWord(), OtherValue))
183 Вызывает OutResult.CheckInvariants()
```

<a id="sym-1207992"></a>

## FBitReference::FBitReference

Source/Runtime/Core/Public/Containers/BitArray.h, строка 192 · function

```
UE_FORCEINLINE_HINT FBitReference::FBitReference(uint32 & InData UE_LIFETIMEBOUND,uint32 InMask)
```

Границы Ctags · строки 192–195

```
195 Пустое тело функции.
```

<a id="sym-1207993"></a>

## FBitReference::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 197 · function

```
UE_FORCEINLINE_HINT FBitReference::operator bool() const
```

Границы Ctags · строки 197–200

```
199 Возвращает (Data & Mask) != 0
```

<a id="sym-1207994"></a>

## FBitReference::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 201 · function

```
UE_FORCEINLINE_HINT void FBitReference::operator =(const bool NewValue)
```

AST · строки 201–211

```
203 Если (NewValue)
205   Обновляет Data операцией |= с Mask
207 Иначе
209   Обновляет Data операцией &= с ~Mask
```

<a id="sym-1207995"></a>

## FBitReference::operator |=

Source/Runtime/Core/Public/Containers/BitArray.h, строка 212 · function

```
UE_FORCEINLINE_HINT void FBitReference::operator |=(const bool NewValue)
```

AST · строки 212–218

```
214 Если (NewValue)
216   Обновляет Data операцией |= с Mask
```

<a id="sym-1207996"></a>

## FBitReference::operator &=

Source/Runtime/Core/Public/Containers/BitArray.h, строка 219 · function

```
UE_FORCEINLINE_HINT void FBitReference::operator &=(const bool NewValue)
```

AST · строки 219–225

```
221 Если (!NewValue)
223   Обновляет Data операцией &= с ~Mask
```

<a id="sym-1207997"></a>

## FBitReference::AtomicSet

Source/Runtime/Core/Public/Containers/BitArray.h, строка 226 · function

```
UE_FORCEINLINE_HINT void FBitReference::AtomicSet(const bool NewValue)
```

AST · строки 226–243

```
228 Объявляет — uint32 Current = static_cast<uint32>(FPlatformAtomics::AtomicRead_Relaxed((const volatile int32*)&Data));
229 Если (NewValue)
231   Если (!(Current & Mask))
233     Вызывает FPlatformAtomics::InterlockedOr((volatile int32*)&Data, (int32)Mask)
236 Иначе
238   Если (Current & Mask)
240     Вызывает FPlatformAtomics::InterlockedAnd((volatile int32*)&Data, (int32)~Mask)
```

<a id="sym-1207998"></a>

## FBitReference::AtomicGet

Source/Runtime/Core/Public/Containers/BitArray.h, строка 244 · function

```
UE_FORCEINLINE_HINT bool FBitReference::AtomicGet() const
```

AST · строки 244–248

```
246 Объявляет — const uint32 Current = static_cast<uint32>(FPlatformAtomics::AtomicRead_Relaxed((const volatile int32*)&Data));
247 Возвращает (Current & Mask) != 0
```

<a id="sym-1207999"></a>

## FBitReference::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 249 · function

```
UE_FORCEINLINE_HINT FBitReference & FBitReference::operator =(const FBitReference & Copy)
```

Границы Ctags · строки 249–255

```
253 Записывает в *this значение (bool)Copy
254 Возвращает *this
```

<a id="sym-1208000"></a>

## FConstBitReference::FConstBitReference

Source/Runtime/Core/Public/Containers/BitArray.h, строка 268 · function

```
UE_FORCEINLINE_HINT FConstBitReference::FConstBitReference(const uint32 & InData UE_LIFETIMEBOUND,uint32 InMask)
```

Границы Ctags · строки 268–271

```
271 Пустое тело функции.
```

