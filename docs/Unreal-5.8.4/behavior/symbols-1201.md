# Записи 1200001–1201000

[По модулям](README.md) · [Предыдущий том](symbols-1200.md) · [Следующий том](symbols-1202.md)

<a id="sym-1200001"></a>

## UE::Private::FOutputDeviceItem::FOutputDeviceItem

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 108 · function

```
UE::Private::FOutputDeviceItem::FOutputDeviceItem(const TCHAR * const Data,const FName & Category,const ELogVerbosity::Type Verbosity,const double Time)
```

AST · строки 108–111

```
109 Инициализирует — : Value(TInPlaceType<FOutputDeviceLine>(), Data, Category, Verbosity, Time)
110 Пустое тело функции.
```

<a id="sym-1200002"></a>

## UE::Private::FOutputDeviceItem::FOutputDeviceItem

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 113 · function

```
UE::Private::FOutputDeviceItem::FOutputDeviceItem(const FLogRecord & Record)
```

AST · строки 113–116

```
114 Инициализирует — : Value(TInPlaceType<FLogRecord>(), Record)
115 Пустое тело функции.
```

<a id="sym-1200003"></a>

## UE::Private::FOutputDeviceItem::FOutputDeviceItem

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 118 · function

```
UE::Private::FOutputDeviceItem::FOutputDeviceItem(uint64 FenceIndex)
```

AST · строки 118–121

```
119 Инициализирует — : Value(TInPlaceType<uint64>(), FenceIndex)
120 Пустое тело функции.
```

<a id="sym-1200004"></a>

## UE::Private::FOutputDeviceItem::FOutputDeviceItem

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 123 · prototype

```
UE::Private::FOutputDeviceItem::FOutputDeviceItem(FOutputDeviceItem &&)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1200005"></a>

## UE::Private::FOutputDeviceItem::operator =

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 124 · prototype

```
FOutputDeviceItem & UE::Private::FOutputDeviceItem::operator =(FOutputDeviceItem &&)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1200006"></a>

## UE::Private::FOutputDeviceItem::FOutputDeviceItem

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 126 · prototype

```
UE::Private::FOutputDeviceItem::FOutputDeviceItem(const FOutputDeviceItem &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1200007"></a>

## UE::Private::FOutputDeviceItem::operator =

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 127 · prototype

```
FOutputDeviceItem & UE::Private::FOutputDeviceItem::operator =(const FOutputDeviceItem &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1200008"></a>

## UE::Private::CalculateRedirectorCacheLinePadding

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 130 · function

```
uint64 UE::Private::CalculateRedirectorCacheLinePadding(const uint64 Size)
```

AST · строки 130–133

```
132 Возвращает PLATFORM_CACHE_LINE_SIZE * FMath::DivideAndRoundUp<uint64>(Size, PLATFORM_CACHE_LINE_SIZE) - Size
```

<a id="sym-1200009"></a>

## UE::Private::FOutputDeviceRedirectorState::HasPanicThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 197 · function

```
bool UE::Private::FOutputDeviceRedirectorState::HasPanicThread() const
```

AST · строки 197–200

```
199 Возвращает PanicThreadId.load(std::memory_order_relaxed) != MAX_uint32
```

<a id="sym-1200010"></a>

## UE::Private::FOutputDeviceRedirectorState::IsPrimaryThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 202 · function

```
bool UE::Private::FOutputDeviceRedirectorState::IsPrimaryThread(const uint32 ThreadId) const
```

AST · строки 202–205

```
204 Возвращает ThreadId == PrimaryThreadId.load(std::memory_order_relaxed)
```

<a id="sym-1200011"></a>

## UE::Private::FOutputDeviceRedirectorState::IsPanicThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 207 · function

```
bool UE::Private::FOutputDeviceRedirectorState::IsPanicThread(const uint32 ThreadId) const
```

AST · строки 207–210

```
209 Возвращает ThreadId == PanicThreadId.load(std::memory_order_relaxed)
```

<a id="sym-1200012"></a>

## UE::Private::FOutputDeviceRedirectorState::CanLockFromThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 212 · function

```
bool UE::Private::FOutputDeviceRedirectorState::CanLockFromThread(const uint32 ThreadId) const
```

AST · строки 212–220

```
214 Если (UNLIKELY(ThreadId == LockedThreadId.load(std::memory_order_relaxed)))
216   Возвращает false
218 Объявляет — const uint32 LocalPanicThreadId = PanicThreadId.load(std::memory_order_relaxed);
219 Возвращает LocalPanicThreadId == MAX_uint32 || LocalPanicThreadId == ThreadId
```

<a id="sym-1200013"></a>

## UE::Private::FOutputDeviceRedirectorState::AddOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 222 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::AddOutputDevice(FOutputDevice * OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200014"></a>

## UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 223 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice(FOutputDevice * OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200015"></a>

## UE::Private::FOutputDeviceRedirectorState::TryStartThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 225 · prototype

```
bool UE::Private::FOutputDeviceRedirectorState::TryStartThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1200016"></a>

## UE::Private::FOutputDeviceRedirectorState::TryStopThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 226 · prototype

```
bool UE::Private::FOutputDeviceRedirectorState::TryStopThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1200017"></a>

## UE::Private::FOutputDeviceRedirectorState::ThreadLoop

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 228 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::ThreadLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1200018"></a>

## UE::Private::FOutputDeviceRedirectorState::ConditionalFlushBufferedItems

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 230 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::ConditionalFlushBufferedItems(EOutputDeviceRedirectorFlushOptions Options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 641](symbols-1201.md#sym-1200052)

<a id="sym-1200019"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 231 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 508](symbols-1201.md#sym-1200045) · [строка 533](symbols-1201.md#sym-1200046)

<a id="sym-1200020"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItemsTo

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 234 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItemsTo(VisitorType && Visitor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 564](symbols-1201.md#sym-1200047) · [строка 688](symbols-1201.md#sym-1200053)

<a id="sym-1200021"></a>

## UE::Private::FOutputDeviceRedirectorState::CreateFence

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 236 · prototype

```
uint64 UE::Private::FOutputDeviceRedirectorState::CreateFence()
```

Реализация для этой записи пока не установлена.

<a id="sym-1200022"></a>

## UE::Private::FOutputDeviceRedirectorState::WaitFence

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 237 · prototype

```
void UE::Private::FOutputDeviceRedirectorState::WaitFence(uint64 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200023"></a>

## UE::Private::FOutputDeviceRedirectorState::BroadcastTo

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 240 · function

```
void UE::Private::FOutputDeviceRedirectorState::BroadcastTo(const uint32 ThreadId,const OutputDevicesType & OutputDevices,const TBitArray<TInlineAllocator<1>> & CanBeUsedOnPanicThread,FunctionType && Function,ArgTypes &&...Args)
```

AST · строки 240–256

```
247 Объявляет — int32 Index = 0;
248 Объявляет — const bool bIsPanicThread = IsPanicThread(ThreadId);
249 Перебор — for (FOutputDevice* OutputDevice : OutputDevices)
251   Если (!bIsPanicThread || CanBeUsedOnPanicThread[Index++])
253     Вызывает Invoke(Function, OutputDevice, Forward<ArgTypes>(Args)...)
```

<a id="sym-1200024"></a>

## UE::Private::FOutputDeviceRedirectorState::EnableBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 258 · prototype

```
FORCENOINLINE bool UE::Private::FOutputDeviceRedirectorState::EnableBacklog(bool bEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200025"></a>

## UE::Private::FOutputDeviceRedirectorState::AddToBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 259 · prototype

```
FORCENOINLINE void UE::Private::FOutputDeviceRedirectorState::AddToBacklog(const FLogRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200026"></a>

## UE::Private::FOutputDeviceRedirectorState::AddToBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 260 · prototype

```
FORCENOINLINE void UE::Private::FOutputDeviceRedirectorState::AddToBacklog(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200027"></a>

## UE::Private::FOutputDeviceRedirectorState::SerializeBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 261 · prototype

```
FORCENOINLINE void UE::Private::FOutputDeviceRedirectorState::SerializeBacklog(TNotNull<FOutputDevice * > OutputDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1200028"></a>

## UE::Private::FOutputDevicesReadScopeLock::FOutputDevicesReadScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 275 · function

```
UE::Private::FOutputDevicesReadScopeLock::FOutputDevicesReadScopeLock(FOutputDeviceRedirectorState & InState)
```

Передаёт управление AcquireLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 275–279

```
278 Вызывает AcquireLock()
```

<a id="sym-1200029"></a>

## UE::Private::FOutputDevicesReadScopeLock::~FOutputDevicesReadScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 281 · function

```
UE::Private::FOutputDevicesReadScopeLock::~FOutputDevicesReadScopeLock()
```

Передаёт управление ReleaseLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает ReleaseLock()
```

<a id="sym-1200030"></a>

## UE::Private::FOutputDevicesReadScopeLock::AcquireLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 287 · function

```
void UE::Private::FOutputDevicesReadScopeLock::AcquireLock()
```

AST · строки 287–294

```
290 Если (State.OutputDevicesLockState.fetch_add(2, std::memory_order_acquire) & 1)
292   Вызывает WaitForWriteLock()
```

<a id="sym-1200031"></a>

## UE::Private::FOutputDevicesReadScopeLock::ReleaseLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 296 · function

```
void UE::Private::FOutputDevicesReadScopeLock::ReleaseLock()
```

Передаёт управление State.OutputDevicesLockState.fetch_sub с аргументами 2, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает State.OutputDevicesLockState.fetch_sub(2, std::memory_order_release)
```

<a id="sym-1200032"></a>

## UE::Private::FOutputDevicesReadScopeLock::WaitForWriteLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 301 · function

```
FORCENOINLINE void UE::Private::FOutputDevicesReadScopeLock::WaitForWriteLock()
```

AST · строки 301–311

```
303 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOutputDevicesReadScopeLock)
305 Вызывает State.OutputDevicesLockState.fetch_sub(2, std::memory_order_relaxed)
307 Объявляет — TReadScopeLock ScopeLock(State.OutputDevicesLock);
309 Объявляет — uint32 LockState = State.OutputDevicesLockState.fetch_add(2, std::memory_order_relaxed);
310 Вызывает check((LockState & 1) == 0)
```

<a id="sym-1200033"></a>

## UE::Private::FOutputDevicesWriteScopeLock::FOutputDevicesWriteScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 326 · function

```
UE::Private::FOutputDevicesWriteScopeLock::FOutputDevicesWriteScopeLock(FOutputDeviceRedirectorState & InState)
```

Границы Ctags · строки 326–349

```
330 Вызывает check(!AutoRTFM::IsClosed())
332 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOutputDevicesWriteScopeLock)
334 Вызывает State.OutputDevicesLock.WriteLock()
335 Вызывает State.LockedThreadId.store(FPlatformTLS::GetCurrentThreadId(), std::memory_order_relaxed)
337 Объявляет — uint32 LockState = State.OutputDevicesLockState.fetch_or(uint32(1), std::memory_order_acquire);
338 Вызывает check((LockState & 1) == 0)
339 Если (LockState > 1)
342   Тело цикла — do
344     Вызывает FPlatformProcess::Sleep(0)
345     Записывает в LockState значение State.OutputDevicesLockState.load(std::memory_order_acquire)
342   Условие продолжения — (LockState > 1)
```

<a id="sym-1200034"></a>

## UE::Private::FOutputDevicesWriteScopeLock::~FOutputDevicesWriteScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 351 · function

```
UE::Private::FOutputDevicesWriteScopeLock::~FOutputDevicesWriteScopeLock()
```

AST · строки 351–358

```
354 Объявляет — uint32 LockState = State.OutputDevicesLockState.fetch_and(~uint32(1), std::memory_order_release);
355 Вызывает check((LockState & 1) == 1)
356 Вызывает State.LockedThreadId.store(MAX_uint32, std::memory_order_relaxed)
357 Вызывает State.OutputDevicesLock.WriteUnlock()
```

<a id="sym-1200035"></a>

## UE::Private::FOutputDevicesPrimaryScopeLock::FOutputDevicesPrimaryScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 378 · function

```
UE::Private::FOutputDevicesPrimaryScopeLock::FOutputDevicesPrimaryScopeLock(FOutputDeviceRedirectorState & InState)
```

AST · строки 378–406

```
379 Инициализирует — : State(InState)
381 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
382 Если (State.CanLockFromThread(ThreadId))
384   Если (State.IsPanicThread(ThreadId))
386     Записывает в bLocked значение true
388   Иначе
390     Вызывает State.OutputDevicesLock.WriteLock()
391     Если (!State.CanLockFromThread(ThreadId))
393       Вызывает State.OutputDevicesLock.WriteUnlock()
395     Иначе
397       Записывает в bNeedsUnlock значение true
398       Записывает в bLocked значение true
401   Если (bLocked)
403     Вызывает State.LockedThreadId.store(ThreadId, std::memory_order_relaxed)
```

<a id="sym-1200036"></a>

## UE::Private::FOutputDevicesPrimaryScopeLock::~FOutputDevicesPrimaryScopeLock

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 408 · function

```
UE::Private::FOutputDevicesPrimaryScopeLock::~FOutputDevicesPrimaryScopeLock()
```

AST · строки 408–418

```
410 Если (bLocked)
412   Вызывает State.LockedThreadId.store(MAX_uint32, std::memory_order_relaxed)
414 Если (bNeedsUnlock)
416   Вызывает State.OutputDevicesLock.WriteUnlock()
```

<a id="sym-1200037"></a>

## UE::Private::FOutputDevicesPrimaryScopeLock::IsLocked

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 420 · function

```
bool UE::Private::FOutputDevicesPrimaryScopeLock::IsLocked() const
```

AST · строки 420–420

```
420 Возвращает bLocked
```

<a id="sym-1200038"></a>

## UE::Private::FOutputDeviceRedirectorState::AddOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 429 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::AddOutputDevice(FOutputDevice * OutputDevice)
```

AST · строки 429–448

```
431 Объявляет — const auto AddTo = [OutputDevice](TArray<FOutputDevice*>& OutputDevices, TBitArray<TInlineAllocator<1>>& Flags) { const int32 Count = OutputDevices.Num(); if (OutputDevices.AddUnique(OutputDevice) == Count) { Flags.Add(OutputDevice->CanBeUsedOnPanicThread()); } };
439 Объявляет — FOutputDevicesWriteScopeLock ScopeLock(*this);
440 Если (OutputDevice->CanBeUsedOnMultipleThreads())
442   Вызывает AddTo(UnbufferedOutputDevices, UnbufferedOutputDevicesCanBeUsedOnPanicThread)
444 Иначе
446   Вызывает AddTo(BufferedOutputDevices, BufferedOutputDevicesCanBeUsedOnPanicThread)
```

<a id="sym-1200039"></a>

## UE::Private::FOutputDeviceRedirectorState::AddOutputDevice::__anon1d6858ba0102

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 432 · function

```
UE::Private::FOutputDeviceRedirectorState::AddOutputDevice::__anon1d6858ba0102(TArray<FOutputDevice*>& OutputDevices, TBitArray<TInlineAllocator<1>>& Flags)
```

Лямбда AST · строки 432–438

```
431 Захват лямбды — [OutputDevice]
433 Объявляет — const int32 Count = OutputDevices.Num();
434 Если (OutputDevices.AddUnique(OutputDevice) == Count)
436   Вызывает Flags.Add(OutputDevice->CanBeUsedOnPanicThread())
```

<a id="sym-1200040"></a>

## UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 451 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice(FOutputDevice * OutputDevice)
```

AST · строки 451–464

```
453 Объявляет — const auto RemoveFrom = [OutputDevice](TArray<FOutputDevice*>& OutputDevices, TBitArray<TInlineAllocator<1>>& Flags) { if (const int32 Index = OutputDevices.FindLast(OutputDevice); Index != INDEX_NONE) { OutputDevices.RemoveAt(Index); Flags.RemoveAt(Index); } };
461 Объявляет — FOutputDevicesWriteScopeLock ScopeLock(*this);
462 Вызывает RemoveFrom(BufferedOutputDevices, BufferedOutputDevicesCanBeUsedOnPanicThread)
463 Вызывает RemoveFrom(UnbufferedOutputDevices, UnbufferedOutputDevicesCanBeUsedOnPanicThread)
```

<a id="sym-1200041"></a>

## UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice::__anon1d6858ba0202

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 454 · function

```
UE::Private::FOutputDeviceRedirectorState::RemoveOutputDevice::__anon1d6858ba0202(TArray<FOutputDevice*>& OutputDevices, TBitArray<TInlineAllocator<1>>& Flags)
```

Лямбда AST · строки 454–460

```
453 Захват лямбды — [OutputDevice]
455 Если (const int32 Index = OutputDevices.FindLast(OutputDevice); Index != INDEX_NONE)
457   Вызывает OutputDevices.RemoveAt(Index)
458   Вызывает Flags.RemoveAt(Index)
```

<a id="sym-1200042"></a>

## UE::Private::FOutputDeviceRedirectorState::TryStartThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 467 · function

```
UE_AUTORTFM_NOAUTORTFM bool UE::Private::FOutputDeviceRedirectorState::TryStartThread()
```

AST · строки 467–474

```
469 Если (FWriteScopeLock ThreadScopeLock(ThreadLock); !bThreadStarted.exchange(true, std::memory_order_relaxed))
471   Записывает в Thread значение FThread(TEXT("OutputDeviceRedirector"), [this] { ThreadLoop(); })
473 Возвращает true
```

<a id="sym-1200043"></a>

## UE::Private::FOutputDeviceRedirectorState::TryStartThread::__anon1d6858ba0302

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 471 · function

```
UE::Private::FOutputDeviceRedirectorState::TryStartThread::__anon1d6858ba0302
```

Лямбда AST · строки 471–471

```
471 Захват лямбды — [this]
471 Вызывает ThreadLoop()
```

<a id="sym-1200044"></a>

## UE::Private::FOutputDeviceRedirectorState::TryStopThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 477 · function

```
UE_AUTORTFM_NOAUTORTFM bool UE::Private::FOutputDeviceRedirectorState::TryStopThread()
```

AST · строки 477–485

```
479 Если (FWriteScopeLock ThreadScopeLock(ThreadLock); bThreadStarted.exchange(false, std::memory_order_relaxed))
481   Вызывает ThreadWakeEvent.Notify()
482   Вызывает Thread.Join()
484 Возвращает true
```

<a id="sym-1200045"></a>

## UE::Private::FOutputDeviceRedirectorState::ThreadLoop

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 488 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::ThreadLoop()
```

AST · строки 488–514

```
490 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
492 Если (FOutputDevicesPrimaryScopeLock Lock(*this); Lock.IsLocked())
494   Вызывает PrimaryThreadId.store(ThreadId, std::memory_order_relaxed)
497 Цикл — for (;;)
499   Объявляет — FEventCountToken Token = ThreadWakeEvent.PrepareWait();
500   Если (!bThreadStarted.load(std::memory_order_relaxed))
502     Выходит из ближайшего цикла или switch — break;
504   Цикл с условием — while (BufferedItemCount.load(std::memory_order_relaxed) && IsPrimaryThread(ThreadId))
506     Если (FOutputDevicesPrimaryScopeLock Lock(*this); Lock.IsLocked())
508       Вызывает FlushBufferedItems()
511   Вызывает ThreadIdleEvent.Notify()
512   Вызывает ThreadWakeEvent.Wait(Token)
```

<a id="sym-1200046"></a>

## UE::Private::FOutputDeviceRedirectorState::ConditionalFlushBufferedItems

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 517 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::ConditionalFlushBufferedItems(EOutputDeviceRedirectorFlushOptions Options)
```

AST · строки 517–535

```
519 Если (FReadScopeLock Lock(ThreadLock); bThreadStarted.load(std::memory_order_relaxed))
521   Если (!EnumHasAnyFlags(Options, EOutputDeviceRedirectorFlushOptions::Async))
523     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOutputDeviceRedirector::FlushThreadedLogs)
524     Объявляет — FEventCountToken Token = ThreadIdleEvent.PrepareWait();
525     Вызывает ThreadWakeEvent.Notify()
526     Вызывает ThreadIdleEvent.Wait(Token)
528   Завершает вызов без значения
531 Если (FOutputDevicesPrimaryScopeLock Lock(*this); Lock.IsLocked())
533   Вызывает FlushBufferedItems()
```

<a id="sym-1200047"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 538 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems()
```

AST · строки 538–565

```
540 Если (!BufferedItemCount.load(std::memory_order_relaxed))
542   Завершает вызов без значения
545 Операция — struct FVisitor { FOutputDeviceRedirectorState& State; const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId(); const bool bIsPanicThread = State.IsPanicThread(ThreadId); inline void operator()(const FOutputDeviceLine& Line) { State.BroadcastTo(ThreadId, State.BufferedOutputDevices, State.BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, Serialize), Line.Data, Line.Verbosity, Line.Category, Line.Time); } inline void operator()(const FLogRecord& Record) { State.BroadcastTo(ThreadId, State.BufferedOutputDevices, State.BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, SerializeRecord), Record); } }
564 Вызывает FlushBufferedItemsTo(FVisitor{*this})
```

<a id="sym-1200048"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems::FVisitor::operator ()

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 551 · function

```
void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems::FVisitor::operator ()(const FOutputDeviceLine & Line)
```

AST · строки 551–556

```
553 Вызывает State.BroadcastTo(ThreadId, State.BufferedOutputDevices, State.BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, Serialize), Line.Data, Line.Verbosity, Line.Category, Line.Time)
```

<a id="sym-1200049"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems::FVisitor::operator ()

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 558 · function

```
void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItems::FVisitor::operator ()(const FLogRecord & Record)
```

AST · строки 558–562

```
560 Вызывает State.BroadcastTo(ThreadId, State.BufferedOutputDevices, State.BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, SerializeRecord), Record)
```

<a id="sym-1200050"></a>

## UE::Private::FOutputDeviceRedirectorState::FlushBufferedItemsTo

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 569 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::FlushBufferedItemsTo(VisitorType && Visitor)
```

AST · строки 569–617

```
571 Если (!BufferedItemCount.load(std::memory_order_relaxed))
573   Завершает вызов без значения
576 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOutputDeviceRedirector::FlushBufferedItems)
578 Цикл — for (uint32 Count = BufferedItemCount.exchange(0, std::memory_order_relaxed); Count; --Count)
580   Цикл — for (;;)
582     Если (!Visitor.bIsPanicThread && HasPanicThread())
585       Вызывает BufferedItemCount.fetch_add(Count, std::memory_order_relaxed)
586       Завершает вызов без значения
590     Если (TOptional<FOutputDeviceItem> Item = BufferedItems.Dequeue())
592       Вызывает Visit([this, &Visitor]<class ValueType>(const ValueType& Value) { if constexpr (!std::is_same_v<ValueType, uint64>) { Visitor(Value); } else { const uint64 FenceIndex = Value; for (uint64 LastFenceIndex = FenceCompleteIndex.load(std::memory_order_relaxed);;) { if (FenceIndex <= LastFenceIndex || FenceCompleteIndex.compare_exchange_weak(LastFenceIndex, FenceIndex, std::memory_order_release)) { break; } } FenceCompleteEvent.Notify(); } }, Item->Value)
611       Выходит из ближайшего цикла или switch — break;
614     Вызывает FPlatformProcess::Yield()
```

<a id="sym-1200051"></a>

## UE::Private::FOutputDeviceRedirectorState::CreateFence

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 620 · function

```
UE_AUTORTFM_NOAUTORTFM uint64 UE::Private::FOutputDeviceRedirectorState::CreateFence()
```

AST · строки 620–629

```
622 Объявляет — uint64 Index = FenceCreateIndex.fetch_add(1, std::memory_order_relaxed) + 1;
623 Вызывает BufferedItems.Enqueue(Index)
624 Если (!BufferedItemCount.fetch_add(1, std::memory_order_relaxed))
626   Вызывает ThreadWakeEvent.Notify()
628 Возвращает Index
```

<a id="sym-1200052"></a>

## UE::Private::FOutputDeviceRedirectorState::WaitFence

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 632 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::WaitFence(uint64 Index)
```

AST · строки 632–650

```
634 Цикл — for (;;)
636   Если (Index <= FenceCompleteIndex.load(std::memory_order_acquire))
638     Завершает вызов без значения
641   Вызывает ConditionalFlushBufferedItems(EOutputDeviceRedirectorFlushOptions::Async)
643   Объявляет — FEventCountToken Token = FenceCompleteEvent.PrepareWait();
644   Если (Index <= FenceCompleteIndex.load(std::memory_order_acquire))
646     Завершает вызов без значения
648   Вызывает FenceCompleteEvent.Wait(Token)
```

<a id="sym-1200053"></a>

## UE::Private::FOutputDeviceRedirectorState::EnableBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 653 · function

```
UE_AUTORTFM_NOAUTORTFM bool UE::Private::FOutputDeviceRedirectorState::EnableBacklog(bool bEnable)
```

AST · строки 653–692

```
655 Объявляет — FWriteScopeLock ScopeLock(BacklogLock);
656 Объявляет — const bool bWasEnabled = bEnableBacklog;
657 Записывает в bEnableBacklog значение bEnable
658 Если (!bEnable)
660   Вызывает BacklogLines.Empty()
662 Иначе
662   Если (!bWasEnabled)
667     Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
668     Если (FOutputDevicesPrimaryScopeLock PrimaryLock(*this); PrimaryLock.IsLocked() && IsPrimaryThread(ThreadId) && BufferedOutputDevices.IsEmpty())
671       Операция — struct FVisitor { FOutputDeviceRedirectorState& State; const bool bIsPanicThread; inline void operator()(const FOutputDeviceLine& Line) { State.BacklogLines.Emplace(Line.Data, Line.Category, Line.Verbosity, Line.Time); } inline void operator()(const FLogRecord& Record) { TStringBuilder<512> Text; Record.FormatMessageTo(Text); State.BacklogLines.Emplace(*Text, Record.GetCategory(), Record.GetVerbosity(), FPlatformTime::Seconds() - GStartTime); } }
688       Вызывает FlushBufferedItemsTo(FVisitor{*this, IsPanicThread(ThreadId)})
691 Возвращает bWasEnabled
```

<a id="sym-1200054"></a>

## UE::Private::FOutputDeviceRedirectorState::EnableBacklog::FVisitor::operator ()

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 676 · function

```
void UE::Private::FOutputDeviceRedirectorState::EnableBacklog::FVisitor::operator ()(const FOutputDeviceLine & Line)
```

Передаёт управление State.BacklogLines.Emplace с аргументами Line.Data, Line.Category, Line.Verbosity, Line.Time. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает State.BacklogLines.Emplace(Line.Data, Line.Category, Line.Verbosity, Line.Time)
```

<a id="sym-1200055"></a>

## UE::Private::FOutputDeviceRedirectorState::EnableBacklog::FVisitor::operator ()

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 681 · function

```
void UE::Private::FOutputDeviceRedirectorState::EnableBacklog::FVisitor::operator ()(const FLogRecord & Record)
```

AST · строки 681–686

```
683 Объявляет — TStringBuilder<512> Text;
684 Вызывает Record.FormatMessageTo(Text)
685 Вызывает State.BacklogLines.Emplace(*Text, Record.GetCategory(), Record.GetVerbosity(), FPlatformTime::Seconds() - GStartTime)
```

<a id="sym-1200056"></a>

## UE::Private::FOutputDeviceRedirectorState::AddToBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 695 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::AddToBacklog(const FLogRecord & Record)
```

AST · строки 695–700

```
697 Объявляет — TStringBuilder<512> Text;
698 Вызывает Record.FormatMessageTo(Text)
699 Вызывает AddToBacklog(*Text, Record.GetVerbosity(), Record.GetCategory(), FPlatformTime::Seconds() - GStartTime)
```

<a id="sym-1200057"></a>

## UE::Private::FOutputDeviceRedirectorState::AddToBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 703 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::Private::FOutputDeviceRedirectorState::AddToBacklog(const TCHAR * const Data,const ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

AST · строки 703–717

```
711 Если (SerializeBacklogCount.load(std::memory_order_relaxed) > 0)
713   Завершает вызов без значения
715 Объявляет — FWriteScopeLock ScopeLock(BacklogLock);
716 Вызывает BacklogLines.Emplace(Data, Category, Verbosity, Time)
```

<a id="sym-1200058"></a>

## UE::Private::FOutputDeviceRedirectorState::SerializeBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 719 · function

```
void UE::Private::FOutputDeviceRedirectorState::SerializeBacklog(TNotNull<FOutputDevice * > OutputDevice)
```

AST · строки 719–728

```
721 Объявляет — FReadScopeLock ScopeLock(BacklogLock);
722 Вызывает SerializeBacklogCount.fetch_add(1, std::memory_order_relaxed)
723 Перебор — for (const FBufferedLine& BacklogLine : BacklogLines)
725   Вызывает OutputDevice->Serialize(BacklogLine.Data.Get(), BacklogLine.Verbosity, BacklogLine.Category, BacklogLine.Time)
727 Вызывает SerializeBacklogCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1200059"></a>

## FOutputDeviceRedirector::FOutputDeviceRedirector

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 733 · function

```
UE_AUTORTFM_NOAUTORTFM FOutputDeviceRedirector::FOutputDeviceRedirector()
```

AST · строки 733–736

```
734 Инициализирует — : State(MakePimpl<UE::Private::FOutputDeviceRedirectorState>())
735 Пустое тело функции.
```

<a id="sym-1200060"></a>

## FOutputDeviceRedirector::~FOutputDeviceRedirector

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 741 · function

```
UE_AUTORTFM_NOAUTORTFM FOutputDeviceRedirector::~FOutputDeviceRedirector()
```

AST · строки 741–747

```
743 Если (this == FOutputDeviceRedirector::Get())
745   Записывает в GWasGLogDestroyed значение true
```

<a id="sym-1200061"></a>

## FOutputDeviceRedirector::Get

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 749 · function

```
FOutputDeviceRedirector * FOutputDeviceRedirector::Get()
```

AST · строки 749–753

```
751 Объявляет — static FOutputDeviceRedirector Singleton;
752 Возвращает &Singleton
```

<a id="sym-1200062"></a>

## FOutputDeviceRedirector::AddOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 756 · function

```
UE_AUTORTFM_NOAUTORTFM void FOutputDeviceRedirector::AddOutputDevice(FOutputDevice * OutputDevice)
```

AST · строки 756–774

```
758 Если (OutputDevice)
760   Если (State->bEnableBacklog)
764     Вызывает State->ConditionalFlushBufferedItems(EOutputDeviceRedirectorFlushOptions::None)
767   Вызывает State->AddOutputDevice(OutputDevice)
769   Если (State->bEnableBacklog)
771     Вызывает State->SerializeBacklog(OutputDevice)
```

<a id="sym-1200063"></a>

## FOutputDeviceRedirector::RemoveOutputDevice

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 777 · function

```
UE_AUTORTFM_NOAUTORTFM void FOutputDeviceRedirector::RemoveOutputDevice(FOutputDevice * OutputDevice)
```

AST · строки 777–783

```
779 Если (OutputDevice)
781   Вызывает State->RemoveOutputDevice(OutputDevice)
```

<a id="sym-1200064"></a>

## FOutputDeviceRedirector::IsRedirectingTo

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 786 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FOutputDeviceRedirector::IsRedirectingTo(FOutputDevice * OutputDevice)
```

AST · строки 786–790

```
788 Объявляет — UE::Private::FOutputDevicesReadScopeLock Lock(*State);
789 Возвращает State->BufferedOutputDevices.Contains(OutputDevice) || State->UnbufferedOutputDevices.Contains(OutputDevice)
```

<a id="sym-1200065"></a>

## FOutputDeviceRedirector::FlushThreadedLogs

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 793 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions Options)
```

Передаёт управление State->ConditionalFlushBufferedItems с аргументами Options. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает State->ConditionalFlushBufferedItems(Options)
```

<a id="sym-1200066"></a>

## FOutputDeviceRedirector::SerializeBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 799 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::SerializeBacklog(FOutputDevice * OutputDevice)
```

AST · строки 799–802

```
800 Пустое тело функции.
```

<a id="sym-1200067"></a>

## FOutputDeviceRedirector::EnableBacklog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 805 · function

```
UE_AUTORTFM_NOAUTORTFM bool FOutputDeviceRedirector::EnableBacklog(bool bEnable)
```

Возвращает результат State->EnableBacklog с аргументами bEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает State->EnableBacklog(bEnable)
```

<a id="sym-1200068"></a>

## FOutputDeviceRedirector::SetCurrentThreadAsPrimaryThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 811 · function

```
UE_AUTORTFM_NOAUTORTFM void FOutputDeviceRedirector::SetCurrentThreadAsPrimaryThread()
```

AST · строки 811–826

```
813 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
815 Если (UE::Private::FOutputDevicesPrimaryScopeLock Lock(*State); !Lock.IsLocked() || State->PrimaryThreadId.load(std::memory_order_relaxed) == ThreadId)
817   Завершает вызов без значения
819 Иначе
821   Вызывает State->PrimaryThreadId.store(ThreadId, std::memory_order_relaxed)
822   Вызывает State->FlushBufferedItems()
825 Вызывает State->TryStopThread()
```

<a id="sym-1200069"></a>

## FOutputDeviceRedirector::TryStartDedicatedPrimaryThread

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 829 · function

```
UE_AUTORTFM_NOAUTORTFM bool FOutputDeviceRedirector::TryStartDedicatedPrimaryThread()
```

AST · строки 829–832

```
831 Возвращает FApp::ShouldUseThreadingForPerformance() && State->TryStartThread()
```

<a id="sym-1200070"></a>

## FOutputDeviceRedirector::SerializeRecord

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 835 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 835–879

```
837 Объявляет — using namespace UE::Private;
839 Объявляет — FOutputDevicesReadScopeLock Lock(*State);
841 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
844 Вызывает State->BroadcastTo(ThreadId, State->UnbufferedOutputDevices, State->UnbufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, SerializeRecord), Record)
849 Если (UNLIKELY(State->bEnableBacklog && !State->HasPanicThread()))
851   Вызывает State->AddToBacklog(Record)
856 Если (State->IsPrimaryThread(ThreadId) && !State->BufferedOutputDevices.IsEmpty())
860   Если (FOutputDevicesPrimaryScopeLock PrimaryLock(*State); PrimaryLock.IsLocked() && State->IsPrimaryThread(ThreadId))
862     Вызывает State->FlushBufferedItems()
863     Вызывает State->BroadcastTo(ThreadId, State->BufferedOutputDevices, State->BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, SerializeRecord), Record)
865     Если (UNLIKELY(State->IsPanicThread(ThreadId)))
867       Вызывает Flush()
869     Завершает вызов без значения
874 Вызывает State->BufferedItems.Enqueue(Record)
875 Если (!State->BufferedItemCount.fetch_add(1, std::memory_order_relaxed))
877   Вызывает State->ThreadWakeEvent.Notify()
```

<a id="sym-1200071"></a>

## FOutputDeviceRedirector::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 882 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::Serialize(const TCHAR * const Data,const ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

AST · строки 882–942

```
884 Объявляет — using namespace UE::Private;
886 Объявляет — const double RealTime = Time == -1.0 ? FPlatformTime::Seconds() - GStartTime : Time;
888 Объявляет — FOutputDevicesReadScopeLock Lock(*State);
890 Ветка препроцессора — #if PLATFORM_DESKTOP
892   Если (UNLIKELY(State->BufferedOutputDevices.IsEmpty() && IsEngineExitRequested()))
894     Ветка препроцессора — #if PLATFORM_WINDOWS
895       Вызывает _tprintf(_T("%s\n"), Data)
897     Вызывает FGenericPlatformMisc::LocalPrint(Data)
898     Завершает вызов без значения
902 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
905 Вызывает State->BroadcastTo(ThreadId, State->UnbufferedOutputDevices, State->UnbufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, Serialize), Data, Verbosity, Category, RealTime)
911 Если (UNLIKELY(State->bEnableBacklog && !State->HasPanicThread()))
913   Вызывает State->AddToBacklog(Data, Verbosity, Category, RealTime)
918 Если (State->IsPrimaryThread(ThreadId) && !State->BufferedOutputDevices.IsEmpty())
922   Если (FOutputDevicesPrimaryScopeLock PrimaryLock(*State); PrimaryLock.IsLocked() && State->IsPrimaryThread(ThreadId))
924     Вызывает State->FlushBufferedItems()
925     Вызывает State->BroadcastTo(ThreadId, State->BufferedOutputDevices, State->BufferedOutputDevicesCanBeUsedOnPanicThread, UE_PROJECTION_MEMBER(FOutputDevice, Serialize), Data, Verbosity, Category, RealTime)
928     Если (UNLIKELY(State->IsPanicThread(ThreadId)))
930       Вызывает Flush()
932     Завершает вызов без значения
937 Вызывает State->BufferedItems.Enqueue(Data, Category, Verbosity, RealTime)
938 Если (!State->BufferedItemCount.fetch_add(1, std::memory_order_relaxed))
940   Вызывает State->ThreadWakeEvent.Notify()
```

<a id="sym-1200072"></a>

## FOutputDeviceRedirector::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 944 · function

```
void FOutputDeviceRedirector::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1200073"></a>

## FOutputDeviceRedirector::RedirectLog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 949 · function

```
void FOutputDeviceRedirector::RedirectLog(const FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Data)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 949–952

```
951 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1200074"></a>

## FOutputDeviceRedirector::RedirectLog

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 954 · function

```
void FOutputDeviceRedirector::RedirectLog(const FLazyName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Data)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1200075"></a>

## FOutputDeviceRedirector::CreateFence

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 960 · function

```
UE_AUTORTFM_NOAUTORTFM FOutputDeviceFence FOutputDeviceRedirector::CreateFence()
```

AST · строки 960–966

```
962 Объявляет — FOutputDeviceFence Fence;
963 Записывает в Fence.State значение State.Get()
964 Записывает в Fence.Index значение State->CreateFence()
965 Возвращает Fence
```

<a id="sym-1200076"></a>

## FOutputDeviceRedirector::Flush

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 969 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::Flush()
```

AST · строки 969–978

```
971 Если (UE::Private::FOutputDevicesPrimaryScopeLock Lock(*State); Lock.IsLocked())
973   Вызывает State->FlushBufferedItems()
974   Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
975   Вызывает State->BroadcastTo(ThreadId, State->BufferedOutputDevices, State->BufferedOutputDevicesCanBeUsedOnPanicThread, &FOutputDevice::Flush)
976   Вызывает State->BroadcastTo(ThreadId, State->UnbufferedOutputDevices, State->UnbufferedOutputDevicesCanBeUsedOnPanicThread, &FOutputDevice::Flush)
```

<a id="sym-1200077"></a>

## FOutputDeviceRedirector::Panic

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 981 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FOutputDeviceRedirector::Panic()
```

AST · строки 981–1016

```
983 Объявляет — uint32 PreviousThreadId = MAX_uint32;
984 Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
985 Если (State->PanicThreadId.compare_exchange_strong(PreviousThreadId, ThreadId, std::memory_order_relaxed))
994   Объявляет — constexpr double WaitTime = 1.0;
995   Цикл — for (const double EndTime = FPlatformTime::Seconds() + WaitTime; FPlatformTime::Seconds() < EndTime;)
997     Если (State->OutputDevicesLock.TryWriteLock())
999       Вызывает State->OutputDevicesLock.WriteUnlock()
1000       Выходит из ближайшего цикла или switch — break;
1002     Вызывает FPlatformProcess::Yield()
1006   Вызывает State->PrimaryThreadId.exchange(ThreadId, std::memory_order_relaxed)
1009   Вызывает Flush()
1011 Иначе
1011   Если (PreviousThreadId == ThreadId)
1014     Вызывает Flush()
```

<a id="sym-1200078"></a>

## FOutputDeviceRedirector::TearDown

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1019 · function

```
UE_AUTORTFM_NOAUTORTFM void FOutputDeviceRedirector::TearDown()
```

AST · строки 1019–1047

```
1021 Вызывает SetCurrentThreadAsPrimaryThread()
1023 Вызывает Flush()
1025 Вызывает State->TryStopThread()
1027 Объявляет — TArray<FOutputDevice*> LocalBufferedDevices;
1028 Объявляет — TArray<FOutputDevice*> LocalUnbufferedDevices;
1031 Объявляет — UE::Private::FOutputDevicesWriteScopeLock Lock(*State);
1032 Записывает в LocalBufferedDevices значение MoveTemp(State->BufferedOutputDevices)
1033 Записывает в LocalUnbufferedDevices значение MoveTemp(State->UnbufferedOutputDevices)
1034 Вызывает State->BufferedOutputDevices.Empty()
1035 Вызывает State->UnbufferedOutputDevices.Empty()
1038 Перебор — for (FOutputDevice* OutputDevice : LocalBufferedDevices)
1040   Вызывает OutputDevice->TearDown()
1043 Перебор — for (FOutputDevice* OutputDevice : LocalUnbufferedDevices)
1045   Вызывает OutputDevice->TearDown()
```

<a id="sym-1200079"></a>

## FOutputDeviceRedirector::IsBacklogEnabled

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1050 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FOutputDeviceRedirector::IsBacklogEnabled() const
```

Возвращает результат HasBacklogForCrash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1050–1053

```
1052 Возвращает HasBacklogForCrash()
```

<a id="sym-1200080"></a>

## FOutputDeviceRedirector::HasBacklogForCrash

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1055 · function

```
bool FOutputDeviceRedirector::HasBacklogForCrash() const
```

AST · строки 1055–1059

```
1057 Объявляет — FReadScopeLock Lock(State->BacklogLock);
1058 Возвращает State->bEnableBacklog
```

<a id="sym-1200081"></a>

## FOutputDeviceRedirector::SerializeBacklogForCrash

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1061 · function

```
void FOutputDeviceRedirector::SerializeBacklogForCrash(TNotNull<FOutputDevice * > OutputDevice) const
```

Передаёт управление State->SerializeBacklog с аргументами OutputDevice. Сам вызов записан как отдельная инструкция.

AST · строки 1061–1064

```
1063 Вызывает State->SerializeBacklog(OutputDevice)
```

<a id="sym-1200082"></a>

## GetGlobalLogSingleton

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1066 · function

```
FOutputDeviceRedirector * GetGlobalLogSingleton()
```

Границы Ctags · строки 1066–1069

```
1068 Возвращает GWasGLogDestroyed ? nullptr : FOutputDeviceRedirector::Get()
```

<a id="sym-1200083"></a>

## FOutputDeviceFence::Wait

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1071 · function

```
void FOutputDeviceFence::Wait() const
```

Передаёт управление State->WaitFence с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 1071–1074

```
1073 Вызывает State->WaitFence(Index)
```

<a id="sym-1200084"></a>

## FOutputDeviceFence::Poll

Source/Runtime/Core/Private/Misc/OutputDeviceRedirector.cpp, строка 1076 · function

```
bool FOutputDeviceFence::Poll() const
```

AST · строки 1076–1079

```
1078 Возвращает Index <= State->FenceCompleteIndex.load(std::memory_order_relaxed)
```

<a id="sym-1200085"></a>

## UE::Logging::Private::WriteLineToStdOut

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 33 · function

```
void UE::Logging::Private::WriteLineToStdOut(FUtf8StringBuilderBase & Line)
```

AST · строки 33–37

```
35 Вызывает fwrite(Line.GetData(), 1, Line.Len(), stdout)
36 Вызывает fflush(stdout)
```

<a id="sym-1200086"></a>

## UE::Logging::Private::WriteLineToStdOut

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 40 · function

```
void UE::Logging::Private::WriteLineToStdOut(FWideStringBuilderBase & Line)
```

AST · строки 40–49

```
42 Ветка препроцессора — #if PLATFORM_USE_LS_SPEC_FOR_WIDECHAR
44   Вызывает printf("%ls", *Line)
45   Ветка препроцессора — #else
46     Вызывает wprintf(TEXT("%s"), *Line)
48 Вызывает fflush(stdout)
```

<a id="sym-1200087"></a>

## UE::Logging::Private::WriteLineToConsole

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 53 · function

```
void UE::Logging::Private::WriteLineToConsole(FWideStringBuilderBase & Line)
```

AST · строки 53–56

```
55 Вызывает WriteConsoleW(GetStdHandle(STD_OUTPUT_HANDLE), *Line, Line.Len(), nullptr, nullptr)
```

<a id="sym-1200088"></a>

## UE::Logging::Private::AddFormatPrefix

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 59 · function

```
void UE::Logging::Private::AddFormatPrefix(FUtf8StringBuilderBase & Format,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 59–69

```
61 Если (bShowCategory)
63   Операция — Format << ANSITEXTVIEW("{_channel}: ")
65 Если (bShowVerbosity)
67   Операция — Format << ANSITEXTVIEW("{_severity}: ")
```

<a id="sym-1200089"></a>

## UE::Logging::Private::AddMessagePrefix

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 71 · function

```
void UE::Logging::Private::AddMessagePrefix(FUtf8StringBuilderBase & Message,const FName & Category,ELogVerbosity::Type Verbosity,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 71–81

```
73 Если (bShowCategory)
75   Операция — Message << Category << ANSITEXTVIEW(": ")
77 Если (bShowVerbosity)
79   Операция — Message << ToString(Verbosity) << ANSITEXTVIEW(": ")
```

<a id="sym-1200090"></a>

## UE::Logging::Private::AddMessageFields

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 83 · function

```
void UE::Logging::Private::AddMessageFields(FCbWriter & Writer,const FName & Category,ELogVerbosity::Type Verbosity,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 83–99

```
85 Если (bShowCategory)
87   Вызывает Writer.BeginObject(ANSITEXTVIEW("_channel"))
88   Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("Channel"))
89   Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<64>(Category))
90   Вызывает Writer.EndObject()
92 Если (bShowVerbosity)
94   Вызывает Writer.BeginObject(ANSITEXTVIEW("_severity"))
95   Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("Severity"))
96   Вызывает Writer.AddString(ANSITEXTVIEW("$text"), ToString(Verbosity))
97   Вызывает Writer.EndObject()
```

<a id="sym-1200091"></a>

## UE::Logging::Private::AddMessage

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 101 · function

```
FORCENOINLINE void UE::Logging::Private::AddMessage(FCbWriter & Writer,const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 101–107

```
103 Объявляет — TUtf8StringBuilder<512> Message;
104 Вызывает AddMessagePrefix(Message, Category, Verbosity, bShowCategory, bShowVerbosity)
105 Операция — Message << V
106 Вызывает Writer.AddString(ANSITEXTVIEW("message"), Message)
```

<a id="sym-1200092"></a>

## UE::Logging::Private::AddFormat

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 109 · function

```
FORCENOINLINE void UE::Logging::Private::AddFormat(FCbWriter & Writer,const TCHAR * Message,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 109–129

```
111 Объявляет — TUtf8StringBuilder<512> Format;
112 Вызывает AddFormatPrefix(Format, bShowCategory, bShowVerbosity)
115 Цикл — for (constexpr FAsciiSet Brackets("{}");;)
117   Объявляет — const TCHAR* End = FAsciiSet::FindFirstOrEnd(Message, Brackets);
118   Вызывает Format.Append(Message, UE_PTRDIFF_TO_INT32(End - Message))
119   Если (!*End)
121     Выходит из ближайшего цикла или switch — break;
123   Вызывает Format.AppendChar(*End)
124   Вызывает Format.AppendChar(*End)
125   Записывает в Message значение End + 1
128 Вызывает Writer.AddString(ANSITEXTVIEW("format"), Format)
```

<a id="sym-1200093"></a>

## UE::Logging::Private::AddMessage

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 131 · function

```
FORCENOINLINE void UE::Logging::Private::AddMessage(FCbWriter & Writer,const UE::FLogRecord & Record,bool bShowCategory,bool bShowVerbosity)
```

AST · строки 131–137

```
133 Объявляет — TUtf8StringBuilder<512> Message;
134 Вызывает AddMessagePrefix(Message, Record.GetCategory(), Record.GetVerbosity(), bShowCategory, bShowVerbosity)
135 Вызывает Record.FormatMessageTo(Message)
136 Вызывает Writer.AddString(ANSITEXTVIEW("message"), Message)
```

<a id="sym-1200094"></a>

## UE::Logging::Private::GetLevel

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 139 · function

```
FAnsiStringView UE::Logging::Private::GetLevel(ELogVerbosity::Type Verbosity)
```

AST · строки 139–157

```
141 Выбор ветви — switch (Verbosity & ELogVerbosity::VerbosityMask)
143   Ветка ELogVerbosity::Fatal
144     Возвращает ANSITEXTVIEW("Critical")
145   Ветка ELogVerbosity::Error
146     Возвращает ANSITEXTVIEW("Error")
147   Ветка ELogVerbosity::Warning
148     Возвращает ANSITEXTVIEW("Warning")
149   Ветка ELogVerbosity::Display
150   Ветка ELogVerbosity::Log
151   Ветка default
152     Возвращает ANSITEXTVIEW("Information")
153   Ветка ELogVerbosity::Verbose
154   Ветка ELogVerbosity::VeryVerbose
155     Возвращает ANSITEXTVIEW("Debug")
```

<a id="sym-1200095"></a>

## IsStdOutAttachedToConsole

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 162 · function

```
bool IsStdOutAttachedToConsole()
```

AST · строки 162–172

```
164 Если (HANDLE Handle = GetStdHandle(STD_OUTPUT_HANDLE); Handle != INVALID_HANDLE_VALUE)
166   Если (DWORD FileType = GetFileType(Handle); FileType == FILE_TYPE_CHAR)
168     Возвращает true
171 Возвращает false
```

<a id="sym-1200096"></a>

## FOutputDeviceStdOutput::FOutputDeviceStdOutput

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 175 · function

```
FOutputDeviceStdOutput::FOutputDeviceStdOutput()
```

AST с фрагментами · строки 175–206

```
177 Ветка препроцессора — #if PLATFORM_WINDOWS
178   Записывает в bIsConsoleOutput значение IsStdOutAttachedToConsole() && !FParse::Param(FCommandLine::Get(), TEXT("GenericConsoleOutput"))
181 Записывает в bIsJsonOutput значение FParse::Param(FCommandLine::Get(), TEXT("JsonStdOut"))
182 Если (!bIsJsonOutput)
184   Если (FString Env = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_LOG_JSON_TO_STDOUT")); !Env.IsEmpty())
186     Записывает в bIsJsonOutput значение FCString::Atoi(*Env) != 0
190 Если (FParse::Param(FCommandLine::Get(), TEXT("AllowStdOutLogVerbosity")))
192   Записывает в AllowedLogVerbosity значение ELogVerbosity::Log
195 Если (FParse::Param(FCommandLine::Get(), TEXT("FullStdOutLogOutput")))
197   Записывает в AllowedLogVerbosity значение ELogVerbosity::All
200 Если (stdout == nullptr)
202   Объявляет — PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS AllowedLogVerbosity = ELogVerbosity::NoLogging;
204   Операция — PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS
```

<a id="sym-1200097"></a>

## FOutputDeviceStdOutput::Serialize

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 208 · function

```
void FOutputDeviceStdOutput::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 208–214

```
210 Если (Verbosity <= AllowedLogVerbosity)
212   Возвращает bIsJsonOutput ? SerializeAsJson(V, Verbosity, Category, Time) : SerializeAsText(V, Verbosity, Category, Time)
```

<a id="sym-1200098"></a>

## FOutputDeviceStdOutput::SerializeRecord

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 216 · function

```
void FOutputDeviceStdOutput::SerializeRecord(const UE::FLogRecord & Record)
```

AST · строки 216–222

```
218 Если (Record.GetVerbosity() <= AllowedLogVerbosity)
220   Возвращает bIsJsonOutput ? SerializeRecordAsJson(Record) : SerializeRecordAsText(Record)
```

<a id="sym-1200099"></a>

## FOutputDeviceStdOutput::SerializeAsText

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 224 · function

```
FORCENOINLINE void FOutputDeviceStdOutput::SerializeAsText(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 224–246

```
226 Объявляет — using namespace UE::Logging::Private;
228 Объявляет — auto FormatLine = [V, Verbosity, &Category, Time]<typename CharType>(TStringBuilderBase<CharType>& Line) -> TStringBuilderBase<CharType>& { FOutputDeviceHelper::AppendFormatLogLine(Line, Verbosity, Category, V, GPrintLogTimes, Time); Line.AppendChar('\n'); return Line; };
235 Ветка препроцессора — #if PLATFORM_WINDOWS
236   Если (bIsConsoleOutput)
238     Объявляет — TStringBuilderWithBuffer<WIDECHAR, 512> Line;
239     Вызывает WriteLineToConsole(FormatLine(Line))
240     Завершает вызов без значения
244 Объявляет — TStringBuilderWithBuffer<StdOutCharType, 512> Line;
245 Вызывает WriteLineToStdOut(FormatLine(Line))
```

<a id="sym-1200100"></a>

## FOutputDeviceStdOutput::SerializeRecordAsText

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 248 · function

```
FORCENOINLINE void FOutputDeviceStdOutput::SerializeRecordAsText(const UE::FLogRecord & Record)
```

AST · строки 248–253

```
250 Объявляет — TStringBuilder<512> V;
251 Вызывает Record.FormatMessageTo(V)
252 Вызывает Serialize(*V, Record.GetVerbosity(), Record.GetCategory(), -1.0)
```

<a id="sym-1200101"></a>

## FOutputDeviceStdOutput::SerializeAsJson

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 255 · function

```
FORCENOINLINE void FOutputDeviceStdOutput::SerializeAsJson(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

AST · строки 255–282

```
257 Объявляет — using namespace UE::Logging::Private;
259 Объявляет — const bool bShowCategory = GPrintLogCategory && !Category.IsNone();
260 Объявляет — const bool bShowVerbosity = GPrintLogVerbosity && (Verbosity & ELogVerbosity::VerbosityMask) != ELogVerbosity::Log;
262 Объявляет — TCbWriter<1024> Writer;
263 Вызывает Writer.BeginObject()
264 Вызывает Writer.AddDateTime(ANSITEXTVIEW("time"), FDateTime::UtcNow())
265 Если (const uint64 Frame = GFrameCounter)
267   Вызывает Writer.AddInteger(ANSITEXTVIEW("frame"), Frame)
269 Вызывает Writer.AddString(ANSITEXTVIEW("level"), GetLevel(Verbosity))
270 Вызывает AddMessage(Writer, V, Verbosity, Category, bShowCategory, bShowVerbosity)
271 Если (bShowCategory || bShowVerbosity)
273   Вызывает Writer.BeginObject(ANSITEXTVIEW("properties"))
274   Вызывает AddMessageFields(Writer, Category, Verbosity, bShowCategory, bShowVerbosity)
275   Вызывает Writer.EndObject()
277   Вызывает AddFormat(Writer, V, bShowCategory, bShowVerbosity)
279 Вызывает Writer.EndObject()
281 Вызывает WriteAsJson(Writer)
```

<a id="sym-1200102"></a>

## FOutputDeviceStdOutput::SerializeRecordAsJson

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 284 · function

```
FORCENOINLINE void FOutputDeviceStdOutput::SerializeRecordAsJson(const UE::FLogRecord & Record)
```

AST · строки 284–324

```
286 Объявляет — using namespace UE;
287 Объявляет — using namespace UE::Logging::Private;
289 Объявляет — const bool bShowCategory = GPrintLogCategory && !Record.GetCategory().IsNone();
290 Объявляет — const bool bShowVerbosity = GPrintLogVerbosity && (Record.GetVerbosity() & ELogVerbosity::VerbosityMask) != ELogVerbosity::Log;
292 Объявляет — TCbWriter<1024> Writer;
293 Вызывает Writer.BeginObject()
294 Вызывает Writer.AddDateTime(ANSITEXTVIEW("time"), Record.GetTime().GetUtcTime())
295 Если (const uint64 Frame = GFrameCounter)
297   Вызывает Writer.AddInteger(ANSITEXTVIEW("frame"), Frame)
299 Вызывает Writer.AddString(ANSITEXTVIEW("level"), GetLevel(Record.GetVerbosity()))
300 Вызывает AddMessage(Writer, Record, bShowCategory, bShowVerbosity)
301 Если (bShowCategory || bShowVerbosity || Record.GetFields())
303   Объявляет — TUtf8StringBuilder<512> Format;
304   Вызывает AddFormatPrefix(Format, bShowCategory, bShowVerbosity)
306   Вызывает Writer.BeginObject(ANSITEXTVIEW("properties"))
307   Вызывает AddMessageFields(Writer, Record.GetCategory(), Record.GetVerbosity(), bShowCategory, bShowVerbosity)
308   Если (const TCHAR* TextNamespace = Record.GetTextNamespace())
310     Вызывает Writer.AddString(ANSITEXTVIEW("_ns"), TextNamespace)
312   Если (const TCHAR* TextKey = Record.GetTextKey())
314     Вызывает Writer.AddString(ANSITEXTVIEW("_key"), TextKey)
316   Вызывает Record.ConvertToCommonLog(Format, Writer)
317   Вызывает Writer.EndObject()
319   Вызывает Writer.AddString(ANSITEXTVIEW("format"), Format)
321 Вызывает Writer.EndObject()
323 Вызывает WriteAsJson(Writer)
```

<a id="sym-1200103"></a>

## FOutputDeviceStdOutput::WriteAsJson

Source/Runtime/Core/Private/Misc/OutputDeviceStdOut.cpp, строка 326 · function

```
FORCENOINLINE void FOutputDeviceStdOutput::WriteAsJson(const FCbWriter & Writer)
```

AST · строки 326–352

```
328 Объявляет — using namespace UE::Logging::Private;
330 Объявляет — TArray<uint8, TInlineAllocator64<512>> Buffer;
331 Вызывает Buffer.AddUninitialized((int64)Writer.GetSaveSize())
332 Объявляет — FCbFieldView Object = Writer.Save(MakeMemoryView(Buffer));
334 Объявляет — auto FormatLine = []<typename CharType>(const FCbFieldView& Field, TStringBuilderBase<CharType>& Line) -> TStringBuilderBase<CharType>& { CompactBinaryToCompactJson(Field, Line); Line.AppendChar('\n'); return Line; };
341 Ветка препроцессора — #if PLATFORM_WINDOWS
342   Если (bIsConsoleOutput)
344     Объявляет — TStringBuilderWithBuffer<WIDECHAR, 512> Line;
345     Вызывает WriteLineToConsole(FormatLine(Object, Line))
346     Завершает вызов без значения
350 Объявляет — TStringBuilderWithBuffer<StdOutCharType, 512> Line;
351 Вызывает WriteLineToStdOut(FormatLine(Object, Line))
```

<a id="sym-1200104"></a>

## ConsoleCommandLibrary::ConsoleCommandLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 34 · prototype

```
ConsoleCommandLibrary::ConsoleCommandLibrary(FStringView InPrefix)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200107)

<a id="sym-1200105"></a>

## ConsoleCommandLibrary::~ConsoleCommandLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 36 · prototype

```
ConsoleCommandLibrary::~ConsoleCommandLibrary()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200108)

<a id="sym-1200106"></a>

## ConsoleCommandLibrary::OnParseCommand

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 38 · function

```
void ConsoleCommandLibrary::OnParseCommand(const TCHAR * Cmd)
```

AST · строки 38–44

```
40 Если (FCString::Strnicmp(Cmd, Prefix.GetData(), Prefix.Len()) == 0)
42   Вызывает KnownNames.Add(Cmd)
```

<a id="sym-1200107"></a>

## ConsoleCommandLibrary::ConsoleCommandLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 53 · function

```
ConsoleCommandLibrary::ConsoleCommandLibrary(FStringView InPrefix)
```

AST · строки 53–57

```
53 Инициализирует — : Prefix(InPrefix)
56 Записывает в GConsoleCommandLibrary значение this
```

<a id="sym-1200108"></a>

## ConsoleCommandLibrary::~ConsoleCommandLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 59 · function

```
ConsoleCommandLibrary::~ConsoleCommandLibrary()
```

Выполняет присваивание GConsoleCommandLibrary из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–63

```
62 Записывает в GConsoleCommandLibrary значение 0
```

<a id="sym-1200109"></a>

## ConsoleCommandLibrary_DumpLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 65 · function

```
bool ConsoleCommandLibrary_DumpLibrary(UWorld * InWorld,FExec & SubSystem,const FString & Pattern,FOutputDevice & Ar)
```

AST · строки 65–70

```
67 Объявляет — TStringBuilder<32> Prefix;
68 Операция — Prefix << FStringView(Pattern).LeftChop(1)
69 Возвращает ConsoleCommandLibrary_DumpLibrary(InWorld, SubSystem, *Prefix, Ar)
```

<a id="sym-1200110"></a>

## ConsoleCommandLibrary_DumpLibrary

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 72 · function

```
bool ConsoleCommandLibrary_DumpLibrary(UWorld * InWorld,FExec & SubSystem,const TCHAR * Prefix,FOutputDevice & Ar)
```

AST · строки 72–116

```
75 Объявляет — ConsoleCommandLibrary LocalConsoleCommandLibrary(Prefix);
78 Объявляет — bool bExecuted = false;
80 Объявляет — TStringBuilder<32> FakeCmd;
81 Операция — FakeCmd << Prefix << '*'
83 Объявляет — FOutputDeviceNull Null;
84 Записывает в bExecuted значение SubSystem.Exec(InWorld, *FakeCmd, Null)
87 Объявляет — auto VisitConsoleCommand = [&Sink = LocalConsoleCommandLibrary.KnownNames](const TCHAR *Name, IConsoleObject* Object) { if (!Object->TestFlags(ECVF_Unregistered) && Object->AsCommand()) { Sink.Add(Name); } };
96 Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda(VisitConsoleCommand), Prefix)
98 Вызывает LocalConsoleCommandLibrary.KnownNames.Sort( TLess<FString>() )
100 Цикл — for(TSet<FString>::TConstIterator It(LocalConsoleCommandLibrary.KnownNames); It; ++It)
102   Объявляет — const FString Name = *It;
104   Вызывает Ar.Logf(TEXT("%s"), *Name)
106 Вызывает Ar.Logf(TEXT(""))
109 Если (bExecuted)
111   Вызывает Ar.Logf(TEXT("ERROR: The function was supposed to only find matching commands but not have any side effect."))
112   Вызывает Ar.Logf(TEXT("However Exec() returned true which means we either executed a command or the command parsing returned true where it shouldn't."))
115 Возвращает true
```

<a id="sym-1200111"></a>

## ConsoleCommandLibrary_DumpLibrary::__anon0597dec10102

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 88 · function

```
ConsoleCommandLibrary_DumpLibrary::__anon0597dec10102(const TCHAR *Name, IConsoleObject* Object)
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [&Sink = LocalConsoleCommandLibrary.KnownNames]
89 Если (!Object->TestFlags(ECVF_Unregistered) && Object->AsCommand())
91   Вызывает Sink.Add(Name)
```

<a id="sym-1200112"></a>

## ConsoleCommandLibrary_DumpLibraryHTML

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 118 · function

```
bool ConsoleCommandLibrary_DumpLibraryHTML(UWorld * InWorld,FExec & SubSystem,const FString & OutPath)
```

AST · строки 118–236

```
120 Объявляет — FStringView Prefix = TEXT("");
123 Объявляет — ConsoleCommandLibrary LocalConsoleCommandLibrary(Prefix);
126 Объявляет — bool bExecuted = false;
128 Объявляет — const TCHAR* FakeCmd = TEXT("*");
130 Объявляет — FOutputDeviceNull Null;
131 Записывает в bExecuted значение SubSystem.Exec(InWorld, FakeCmd, Null)
134 Объявляет — auto VisitConsoleObject = [&Sink = LocalConsoleCommandLibrary.KnownNames](const TCHAR *Name, IConsoleObject* Object) { if (!Object->TestFlags(ECVF_Unregistered)) { Sink.Add(Name); } };
143 Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateLambda(VisitConsoleObject))
145 Вызывает LocalConsoleCommandLibrary.KnownNames.Sort( TLess<FString>() )
147 Объявляет — FString TemplateFilename = FPaths::Combine(FPlatformProcess::BaseDir(), TEXT("../../Documentation/Extras"), TEXT("ConsoleHelpTemplate.html"));
148 Объявляет — FString TemplateFile;
149 Если (FFileHelper::LoadFileToString(TemplateFile, *TemplateFilename, FFileHelper::EHashOptions::EnableVerify | FFileHelper::EHashOptions::ErrorMissingHash) )
152   Ветка препроцессора — #if ALLOW_DEBUG_FILES
153     Объявляет — FArchive* File = IFileManager::Get().CreateDebugFileWriter(*OutPath);
154     Ветка препроцессора — #else
155       Объявляет — FArchive* File = nullptr;
158   Если (File)
160     Объявляет — FLazyPrintf LazyPrintf(*TemplateFile);
163     Вызывает LazyPrintf.PushParam(TEXT("UE5 Console Variables and Commands"))
165     Вызывает LazyPrintf.PushParam(TEXT("Unreal Engine 5 Console Variables and Commands"))
167     Вызывает LazyPrintf.PushParam(TEXT("Unreal Engine 5 console command 'Help'"))
169     Вызывает LazyPrintf.PushParam(TEXT("0.95"))
171     Вызывает LazyPrintf.PushParam(*FDateTime::Now().ToString())
173     Объявляет — FString AllData;
175     Цикл — for (TSet<FString>::TConstIterator It(LocalConsoleCommandLibrary.KnownNames); It; ++It)
177       Объявляет — const FString& Name = *It;
179       Объявляет — auto Element = IConsoleManager::Get().FindConsoleObject(*Name);
181       Если (Element)
185         Объявляет — FString Help = Element->GetHelp();
187         Записывает в Help значение Help.ReplaceCharWithEscapedChar()
189         Объявляет — const TCHAR* ElementType = TEXT("Unknown");
191         Если (Element->AsVariable())
193           Записывает в ElementType значение TEXT("Var")
195         Иначе
195           Если (Element->AsCommand())
197             Записывает в ElementType значение TEXT("Cmd")
201         Объявляет — FString DataLine = FString::Printf(TEXT("{name: \"%s\", help:\"%s\", type:\"%s\"},\r\n"), *Name, *Help, ElementType);
203         Обновляет AllData операцией += с DataLine
205       Иначе
209         Объявляет — FString DataLine = FString::Printf(TEXT("{name: \"%s\", help:\"Sorry: Exec commands have no help\", type:\"Exec\"},\r\n"), *Name);
211         Обновляет AllData операцией += с DataLine
215     Вызывает LazyPrintf.PushParam(*AllData)
217     Объявляет — FTCHARToUTF8 UTF8Help(*LazyPrintf.GetResultString());
218     Вызывает File->Serialize((ANSICHAR*)UTF8Help.Get(), UTF8Help.Length())
220     Операция — delete File
221     Записывает в File значение 0
223     Возвращает true
227 Возвращает false
```

<a id="sym-1200113"></a>

## ConsoleCommandLibrary_DumpLibraryHTML::__anon0597dec10202

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 135 · function

```
ConsoleCommandLibrary_DumpLibraryHTML::__anon0597dec10202(const TCHAR *Name, IConsoleObject* Object)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [&Sink = LocalConsoleCommandLibrary.KnownNames]
136 Если (!Object->TestFlags(ECVF_Unregistered))
138   Вызывает Sink.Add(Name)
```

<a id="sym-1200114"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 242 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,TCHAR * Value,int32 MaxLen,bool bShouldStopOnSeparator,const TCHAR ** OptStreamGotTo)
```

AST · строки 242–320

```
251 Если (MaxLen == 0)
253   Возвращает false
255 Вызывает check(Value && MaxLen > 0)
257 Объявляет — bool bSuccess = false;
258 Объявляет — int32 MatchLen = FCString::Strlen(Match);
260 Если (OptStreamGotTo)
262   Записывает в *OptStreamGotTo значение nullptr
265 Объявляет — const TCHAR* FoundInStream = FCString::Strifind(Stream, Match, true);
266 Если (FoundInStream == nullptr)
268   Записывает в Value[0] значение TCHAR('\0')
269   Возвращает false
272 Объявляет — const TCHAR* ValueStartInStream = FoundInStream + MatchLen;
273 Объявляет — const TCHAR* ValueEndInStream;
278 Объявляет — const bool bArgumentsQuoted = *ValueStartInStream == '"';
280 Если (bArgumentsQuoted)
283   Обновляет ValueStartInStream операцией += с 1
284   Записывает в ValueEndInStream значение FCString::Strstr(ValueStartInStream, TEXT("\x22"))
286   Если (ValueEndInStream == nullptr)
289     Записывает в ValueEndInStream значение FoundInStream + FCString::Strlen(FoundInStream)
292 Иначе
295   Объявляет — const TCHAR* WhiteSpaceChars = TEXT(" \r\n\t");
296   Обновляет ValueStartInStream операцией += с FCString::Strspn(ValueStartInStream, WhiteSpaceChars)
299   Объявляет — const TCHAR* TerminatingChars = bShouldStopOnSeparator ? TEXT(",) \r\n\t") : WhiteSpaceChars;
300   Записывает в ValueEndInStream значение ValueStartInStream + FCString::Strcspn(ValueStartInStream, TerminatingChars)
303 Объявляет — int32 ValueLength = FMath::Min<int32>(MaxLen - 1, UE_PTRDIFF_TO_INT32(ValueEndInStream - ValueStartInStream));
306 Вызывает FMemory::Memcpy(Value, ValueStartInStream, sizeof(Value[0]) * ValueLength)
307 Записывает в Value[ValueLength] значение TCHAR('\0')
309 Если (OptStreamGotTo)
311   Если (bArgumentsQuoted && *ValueEndInStream == '"')
313     Операция — ++ValueEndInStream
316   Записывает в *OptStreamGotTo значение ValueEndInStream
319 Возвращает true
```

<a id="sym-1200115"></a>

## FParse::Param

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 325 · function

```
bool FParse::Param(const TCHAR * Stream,const TCHAR * Param)
```

AST · строки 325–351

```
327 Если (*Param == '-' || *Param == '/')
329   Операция — ++Param
332 Объявляет — const TCHAR* Start = Stream;
333 Если ( *Stream )
335   Цикл с условием — while( (Start=FCString::Strifind(Start,Param,true)) != NULL )
337     Если ( Start>Stream && (Start[-1]=='-' || Start[-1]=='/') && (Stream > (Start - 2) || FChar::IsWhitespace(Start[-2])))
340       Объявляет — const TCHAR* End = Start + FCString::Strlen(Param);
341       Если ( End == NULL || *End == 0 || FChar::IsWhitespace(*End) )
343         Возвращает true
347     Операция — Start++
350 Возвращает false
```

<a id="sym-1200116"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 356 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FString & Value,bool bShouldStopOnSeparator,const TCHAR ** OptStreamGotTo)
```

AST · строки 356–378

```
358 Если (!Stream)
360   Возвращает false
363 Объявляет — int32 StreamLen = FCString::Strlen(Stream);
364 Если (StreamLen > 0)
366   Объявляет — TArray<TCHAR, TInlineAllocator<4096>> ValueCharArray;
367   Вызывает ValueCharArray.AddUninitialized(StreamLen + 1)
368   Записывает в ValueCharArray[0] значение TCHAR('\0')
370   Если ( FParse::Value(Stream, Match, ValueCharArray.GetData(), ValueCharArray.Num(), bShouldStopOnSeparator, OptStreamGotTo) )
372     Записывает в Value значение FString(ValueCharArray.GetData())
373     Возвращает true
377 Возвращает false
```

<a id="sym-1200117"></a>

## ParseQuotedString

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 381 · function

```
bool ParseQuotedString(const TCHAR * Buffer,T & Value,int32 * OutNumCharsRead)
```

AST · строки 381–511

```
383 Если (OutNumCharsRead)
385   Записывает в *OutNumCharsRead значение 0
388 Объявляет — const TCHAR* Start = Buffer;
391 Если (*Buffer++ != TCHAR('"'))
393   Возвращает false
396 Объявляет — constexpr FAsciiSet StopCharacters = FAsciiSet("\"\n\r") + '\0';
397 Объявляет — constexpr FAsciiSet StopAndEscapeCharacters = StopCharacters + '\\';
398 Объявляет — auto ShouldParse = [=](const TCHAR Ch) { return StopCharacters.Test(Ch) == 0; };
400 Цикл с условием — while (true)
403   Объявляет — const TCHAR* UnescapedEnd = FAsciiSet::FindFirstOrEnd(Buffer, StopAndEscapeCharacters);
404   Объявляет — FStringView UnescapedSubstring(Buffer, int32(UnescapedEnd - Buffer));
405   Обновляет Value операцией += с UnescapedSubstring
406   Записывает в Buffer значение UnescapedEnd
408   Если (*Buffer != '\\')
410     Выходит из ближайшего цикла или switch — break;
412   Иначе
412     Если (*++Buffer == TCHAR('\\'))
414       Обновляет Value операцией += с TCHAR('\\')
415       Операция — ++Buffer
417     Иначе
417       Если (*Buffer == TCHAR('"'))
419         Обновляет Value операцией += с TCHAR('"')
420         Операция — ++Buffer
422       Иначе
422         Если (*Buffer == TCHAR('\''))
424           Обновляет Value операцией += с TCHAR('\'')
425           Операция — ++Buffer
427         Иначе
427           Если (*Buffer == TCHAR('n'))
429             Обновляет Value операцией += с TCHAR('\n')
430             Операция — ++Buffer
432           Иначе
432             Если (*Buffer == TCHAR('r'))
434               Обновляет Value операцией += с TCHAR('\r')
435               Операция — ++Buffer
437             Иначе
437               Если (*Buffer == TCHAR('t'))
439                 Обновляет Value операцией += с TCHAR('\t')
440                 Операция — ++Buffer
442               Иначе
442                 Если (FChar::IsOctDigit(*Buffer))
444                   Объявляет — TStringBuilder<16> OctSequence;
445                   Цикл с условием — while (ShouldParse(*Buffer) && FChar::IsOctDigit(*Buffer) && OctSequence.Len() < 3) // Octal sequences can only be up-to 3 digits long
447                     Обновляет OctSequence операцией += с *Buffer++
450                   Обновляет Value операцией += с (TCHAR)FCString::Strtoi(*OctSequence, nullptr, 8)
452                 Иначе
452                   Если (*Buffer == TCHAR('x') && FChar::IsHexDigit(*(Buffer + 1)))
454                     Операция — ++Buffer
456                     Объявляет — TStringBuilder<16> HexSequence;
457                     Цикл с условием — while (ShouldParse(*Buffer) && FChar::IsHexDigit(*Buffer))
459                       Обновляет HexSequence операцией += с *Buffer++
462                     Обновляет Value операцией += с (TCHAR)FCString::Strtoi(*HexSequence, nullptr, 16)
464                   Иначе
464                     Если (*Buffer == TCHAR('u') && FChar::IsHexDigit(*(Buffer + 1)))
466                       Операция — ++Buffer
468                       Объявляет — TStringBuilder<4> UnicodeSequence;
469                       Цикл с условием — while (ShouldParse(*Buffer) && FChar::IsHexDigit(*Buffer) && UnicodeSequence.Len() < 4) // UTF-16 sequences can only be up-to 4 digits long
471                         Обновляет UnicodeSequence операцией += с *Buffer++
474                       Объявляет — const UTF16CHAR Utf16Char = static_cast<UTF16CHAR>(FCString::Strtoi(*UnicodeSequence, nullptr, 16));
475                       Объявляет — const FUTF16ToTCHAR Utf16Str(&Utf16Char, /* Len */ 1);
476                       Обновляет Value операцией += с FStringView(Utf16Str.Get(), Utf16Str.Length())
478                     Иначе
478                       Если (*Buffer == TCHAR('U') && FChar::IsHexDigit(*(Buffer + 1)))
480                         Операция — ++Buffer
482                         Объявляет — TStringBuilder<8> UnicodeSequence;
483                         Цикл с условием — while (ShouldParse(*Buffer) && FChar::IsHexDigit(*Buffer) && UnicodeSequence.Len() < 8) // UTF-32 sequences can only be up-to 8 digits long
485                           Обновляет UnicodeSequence операцией += с *Buffer++
488                         Объявляет — const UTF32CHAR Utf32Char = static_cast<UTF32CHAR>(FCString::Strtoi(*UnicodeSequence, nullptr, 16));
489                         Объявляет — const FUTF32ToTCHAR Utf32Str(&Utf32Char, /* Len */ 1);
490                         Обновляет Value операцией += с FStringView(Utf32Str.Get(), Utf32Str.Length())
492                       Иначе
494                         Обновляет Value операцией += с TCHAR('\\')
495                         Обновляет Value операцией += с *Buffer++
500 Если (*Buffer++ != TCHAR('"'))
502   Возвращает false
505 Если (OutNumCharsRead)
507   Записывает в *OutNumCharsRead значение UE_PTRDIFF_TO_INT32(Buffer - Start)
510 Возвращает true
```

<a id="sym-1200118"></a>

## ParseQuotedString::__anon0597dec10302

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 398 · function

```
ParseQuotedString::__anon0597dec10302(const TCHAR Ch)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — [=]
398 Возвращает StopCharacters.Test(Ch) == 0
```

<a id="sym-1200119"></a>

## FParse::QuotedString

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 513 · function

```
bool FParse::QuotedString(const TCHAR * Buffer,FString & Value,int32 * OutNumCharsRead)
```

Возвращает результат ParseQuotedString с аргументами Buffer, Value, OutNumCharsRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает ParseQuotedString(Buffer, Value, OutNumCharsRead)
```

<a id="sym-1200120"></a>

## FParse::QuotedString

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 518 · function

```
bool FParse::QuotedString(const TCHAR * Buffer,FStringBuilderBase & Value,int32 * OutNumCharsRead)
```

Возвращает результат ParseQuotedString с аргументами Buffer, Value, OutNumCharsRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает ParseQuotedString(Buffer, Value, OutNumCharsRead)
```

<a id="sym-1200121"></a>

## FParse::Text

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 527 · function

```
bool FParse::Text(const TCHAR * Buffer,FText & Value,const TCHAR * Namespace)
```

AST · строки 527–530

```
529 Возвращает FTextStringHelper::ReadFromBuffer(Buffer, Value, Namespace) != nullptr
```

<a id="sym-1200122"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 536 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FText & Value,const TCHAR * Namespace)
```

AST · строки 536–547

```
539 Записывает в Stream значение FCString::Strifind( Stream, Match )
540 Если ( Stream )
542   Обновляет Stream операцией += с FCString::Strlen( Match )
543   Возвращает FParse::Text( Stream, Value, Namespace )
546 Возвращает false
```

<a id="sym-1200123"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 552 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint64 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 552–555

```
554 Возвращает FParse::Value( Stream, Match, *(int64*)&Value, OptStreamGotTo)
```

<a id="sym-1200124"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 560 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int64 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 560–579

```
562 Объявляет — TCHAR Temp[4096] = {};
563 Объявляет — TCHAR* Ptr = Temp;
564 Если (FParse::Value( Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
566   Записывает в Value значение 0
567   Объявляет — bool Negative = (*Ptr=='-');
568   Обновляет Ptr операцией += с Negative
569   Цикл с условием — while( *Ptr>='0' && *Ptr<='9' )
570     Записывает в Value значение Value*10 + *Ptr++ - '0'
571   Если ( Negative )
572     Записывает в Value значение -Value
573   Возвращает true
575 Иначе
577   Возвращает false
```

<a id="sym-1200125"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 584 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FName & Name,const TCHAR ** OptStreamGotTo)
```

AST · строки 584–596

```
586 Объявляет — TCHAR TempStr[NAME_SIZE];
588 Если (!FParse::Value(Stream, Match, TempStr, NAME_SIZE, true, OptStreamGotTo))
590   Возвращает false
593 Записывает в Name значение FName(TempStr)
595 Возвращает true
```

<a id="sym-1200126"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 601 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint32 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 601–613

```
603 Объявляет — TCHAR Temp[256];
604 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
606   Возвращает false
608 Объявляет — TCHAR* End_NotUsed;
610 Записывает в Value значение FCString::Strtoi(Temp, &End_NotUsed, 10 )
612 Возвращает true
```

<a id="sym-1200127"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 618 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint8 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 618–628

```
620 Объявляет — TCHAR Temp[256];
621 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
623   Возвращает false
626 Записывает в Value значение (uint8)FCString::Atoi( Temp )
627 Возвращает Value!=0 || FChar::IsDigit(Temp[0])
```

<a id="sym-1200128"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 633 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int8 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 633–643

```
635 Объявляет — TCHAR Temp[256];
636 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
638   Возвращает false
641 Записывает в Value значение (int8)FCString::Atoi( Temp )
642 Возвращает Value!=0 || FChar::IsDigit(Temp[0])
```

<a id="sym-1200129"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 648 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint16 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 648–658

```
650 Объявляет — TCHAR Temp[256];
651 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
653   Возвращает false
656 Записывает в Value значение (uint16)FCString::Atoi( Temp )
657 Возвращает Value!=0 || FChar::IsDigit(Temp[0])
```

<a id="sym-1200130"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 663 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int16 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 663–673

```
665 Объявляет — TCHAR Temp[256];
666 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
668   Возвращает false
671 Записывает в Value значение (int16)FCString::Atoi( Temp )
672 Возвращает Value!=0 || FChar::IsDigit(Temp[0])
```

<a id="sym-1200131"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 678 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,float & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 678–688

```
680 Объявляет — TCHAR Temp[256];
681 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
683   Возвращает false
686 Записывает в Value значение FCString::Atof( Temp )
687 Возвращает true
```

<a id="sym-1200132"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 693 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,double & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 693–703

```
695 Объявляет — TCHAR Temp[256];
696 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
698   Возвращает false
701 Записывает в Value значение FCString::Atod(Temp)
702 Возвращает true
```

<a id="sym-1200133"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 709 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int32 & Value,const TCHAR ** OptStreamGotTo)
```

AST · строки 709–719

```
711 Объявляет — TCHAR Temp[256];
712 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp), true, OptStreamGotTo))
714   Возвращает false
717 Записывает в Value значение FCString::Atoi( Temp )
718 Возвращает true
```

<a id="sym-1200134"></a>

## FParse::Bool

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 724 · function

```
bool FParse::Bool(const TCHAR * Stream,const TCHAR * Match,bool & OnOff,const TCHAR ** OptStreamGotTo)
```

AST · строки 724–736

```
726 Объявляет — TCHAR TempStr[16];
727 Если (FParse::Value(Stream, Match, TempStr, UE_ARRAY_COUNT(TempStr), true, OptStreamGotTo))
729   Записывает в OnOff значение FCString::ToBool(TempStr)
730   Возвращает true
732 Иначе
734   Возвращает false
```

<a id="sym-1200135"></a>

## FParse::Value

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 741 · function

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,struct FGuid & Guid,const TCHAR ** OptStreamGotTo)
```

AST · строки 741–759

```
743 Объявляет — TCHAR Temp[256];
744 Если (!FParse::Value(Stream, Match, Temp, UE_ARRAY_COUNT(Temp)))
746   Возвращает false
749 Записывает в Guid.A значение Guid.B = Guid.C = Guid.D = 0
750 Если ( FCString::Strlen(Temp)==32 )
752   Объявляет — TCHAR* End;
753   Записывает в Guid.D значение FCString::Strtoi( Temp+24, &End, 16 )
753   Записывает в Temp[24] значение TCHAR('\0')
754   Записывает в Guid.C значение FCString::Strtoi( Temp+16, &End, 16 )
754   Записывает в Temp[16] значение TCHAR('\0')
755   Записывает в Guid.B значение FCString::Strtoi( Temp+8, &End, 16 )
755   Записывает в Temp[8 ] значение TCHAR('\0')
756   Записывает в Guid.A значение FCString::Strtoi( Temp+0, &End, 16 )
756   Записывает в Temp[0 ] значение TCHAR('\0')
758 Возвращает true
```

<a id="sym-1200136"></a>

## FParse::Command

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 767 · function

```
bool FParse::Command(const TCHAR ** Stream,const TCHAR * Match,bool bParseMightTriggerExecution)
```

AST · строки 767–813

```
769 Ветка препроцессора — #if !UE_BUILD_SHIPPING
770   Если (GConsoleCommandLibrary)
772     Вызывает GConsoleCommandLibrary->OnParseCommand(Match)
774     Если (bParseMightTriggerExecution)
777       Возвращает false
782 Цикл с условием — while (**Stream == TEXT(' ') || **Stream == TEXT('\t'))
784   Операция — (*Stream)++
787 Объявляет — int32 MatchLen = FCString::Strlen(Match);
788 Если (FCString::Strnicmp(*Stream, Match, MatchLen) == 0)
790   Обновляет *Stream операцией += с MatchLen
791   Если ( !FChar::IsAlnum(**Stream))
794     Цикл с условием — while (**Stream == TEXT(' ') || **Stream == TEXT('\t'))
796       Операция — (*Stream)++
799     Вызывает FCoreDelegates::OnNamedCommandParsed.Broadcast(Match)
801     Возвращает true
803   Иначе
805     Обновляет *Stream операцией -= с MatchLen
806     Возвращает false
809 Иначе
811   Возвращает false
```

<a id="sym-1200137"></a>

## FParse::Next

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 818 · function

```
void FParse::Next(const TCHAR ** Stream)
```

AST · строки 818–834

```
821 Операция — SkipJunk: while( **Stream==' ' || **Stream==9 || **Stream==13 || **Stream==10 ) ++*Stream;
825 Если ( **Stream==';' )
828   Цикл с условием — while( **Stream!=0 && **Stream!=10 && **Stream!=13 )
829     Операция — ++*Stream
830   Переходит к метке — goto SkipJunk;
```

<a id="sym-1200138"></a>

## IsDelimiterOrWhitespace

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 836 · function

```
bool IsDelimiterOrWhitespace(TCHAR Character,const TCHAR SingleCharacterDelimiter)
```

AST · строки 836–840

```
838 Возвращает (SingleCharacterDelimiter == TEXT('\0') && FChar::IsWhitespace(Character)) || (SingleCharacterDelimiter != TEXT('\0') && Character == SingleCharacterDelimiter)
```

<a id="sym-1200139"></a>

## FParse::Token

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 846 · function

```
bool FParse::Token(const TCHAR * & Str,TCHAR * Result,int32 MaxLen,bool bUseEscape,const TCHAR SingleCharacterDelimiter)
```

AST · строки 846–933

```
848 Объявляет — int32 Len=0;
851 Цикл с условием — while (IsDelimiterOrWhitespace(*Str, SingleCharacterDelimiter))
853   Операция — Str++
856 Если ( *Str == TEXT('"') )
859   Операция — Str++
860   Цикл с условием — while (*Str && *Str != TEXT('"') && (Len + 1) < MaxLen)
862     Объявляет — TCHAR Character = *Str++;
863     Если (Character == TEXT('\\') && bUseEscape)
866       Записывает в Character значение *Str++
867       Если (!Character)
869         Выходит из ближайшего цикла или switch — break;
872     Если ((Len + 1) < MaxLen)
874       Записывает в Result[Len++] значение Character
877   Если (*Str == TEXT('"'))
879     Операция — Str++
882 Иначе
886   Объявляет — bool bInQuote = false;
888   Цикл с условием — while (1)
890     Объявляет — TCHAR Character = *Str;
891     Если (Character == 0)
893       Выходит из ближайшего цикла или switch — break;
895     Если (!bInQuote)
897       Если (IsDelimiterOrWhitespace(Character, SingleCharacterDelimiter))
900         Выходит из ближайшего цикла или switch — break;
903     Операция — Str++
906     Если (Character == TEXT('\\') && bUseEscape && bInQuote)
908       Если ((Len+1) < MaxLen)
910         Записывает в Result[Len++] значение Character
913       Записывает в Character значение *Str
914       Если (!Character)
916         Выходит из ближайшего цикла или switch — break;
918       Операция — Str++
920     Иначе
920       Если (Character == TEXT('"'))
922         Записывает в bInQuote значение !bInQuote
925     Если ( (Len+1)<MaxLen )
927       Записывает в Result[Len++] значение Character
931 Записывает в Result[Len] значение TCHAR('\0')
932 Возвращает Len != 0
```

<a id="sym-1200140"></a>

## FParse::Token

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 935 · function

```
bool FParse::Token(const TCHAR * & Str,FString & Arg,bool bUseEscape,const TCHAR SingleCharacterDelimiter)
```

AST · строки 935–1017

```
937 Вызывает Arg.Reset()
940 Цикл с условием — while (IsDelimiterOrWhitespace(*Str, SingleCharacterDelimiter))
942   Операция — Str++
945 Если ( *Str == TEXT('"') )
948   Операция — Str++
949   Цикл с условием — while (*Str && *Str != TEXT('"'))
951     Объявляет — TCHAR Character = *Str++;
952     Если (Character == TEXT('\\') && bUseEscape)
955       Записывает в Character значение *Str++
956       Если (!Character)
958         Выходит из ближайшего цикла или switch — break;
962     Обновляет Arg операцией += с Character
965   Если (*Str == TEXT('"'))
967     Операция — Str++
970 Иначе
974   Объявляет — bool bInQuote = false;
976   Цикл с условием — while (1)
978     Объявляет — TCHAR Character = *Str;
979     Если (Character == 0)
981       Выходит из ближайшего цикла или switch — break;
983     Если (!bInQuote)
985       Если (IsDelimiterOrWhitespace(Character, SingleCharacterDelimiter))
989         Операция — Str++
990         Выходит из ближайшего цикла или switch — break;
993     Операция — Str++
996     Если (Character == TEXT('\\') && bUseEscape && bInQuote)
998       Обновляет Arg операцией += с Character
1000       Записывает в Character значение *Str
1001       Если (!Character)
1003         Выходит из ближайшего цикла или switch — break;
1005       Операция — Str++
1007     Иначе
1007       Если (Character == TEXT('"'))
1009         Записывает в bInQuote значение !bInQuote
1012     Обновляет Arg операцией += с Character
1016 Возвращает Arg.Len() > 0
```

<a id="sym-1200141"></a>

## FParse::Token

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1018 · function

```
FString FParse::Token(const TCHAR * & Str,bool UseEscape)
```

AST · строки 1018–1030

```
1020 Объявляет — FString Token;
1023 Вызывает Token.Reserve(1023)
1025 Вызывает FParse::Token(Str, Token, UseEscape)
1027 Вызывает Token.Shrink()
1029 Возвращает MoveTemp(Token)
```

<a id="sym-1200142"></a>

## FParse::AlnumToken

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1032 · function

```
bool FParse::AlnumToken(const TCHAR * & Str,FString & Arg)
```

AST · строки 1032–1049

```
1034 Вызывает Arg.Reset()
1037 Цикл с условием — while (FChar::IsWhitespace(*Str))
1039   Операция — Str++
1042 Цикл с условием — while (FChar::IsAlnum(*Str) || *Str == TEXT('_'))
1044   Обновляет Arg операцией += с *Str
1045   Операция — Str++
1048 Возвращает Arg.Len() > 0
```

<a id="sym-1200143"></a>

## FParse::Line

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1055 · function

```
bool FParse::Line(const TCHAR ** Stream,TCHAR * Result,int32 MaxLen,bool bExact)
```

AST · строки 1055–1115

```
1057 Объявляет — bool bGotStream = false;
1058 Объявляет — bool bIsQuoted = false;
1059 Объявляет — bool bIgnore = false;
1061 Записывает в *Result значение TCHAR('\0')
1062 Цикл с условием — while (**Stream != TEXT('\0') && **Stream != TEXT('\n') && **Stream != TEXT('\r') && --MaxLen > 0)
1065   Если (!bIsQuoted && !bExact && (*Stream)[0]=='/' && (*Stream)[1] == TEXT('/'))
1067     Записывает в bIgnore значение true
1071   Если (!bIsQuoted && !bExact && **Stream == TEXT('|'))
1073     Выходит из ближайшего цикла или switch — break;
1077   Записывает в bIsQuoted значение bIsQuoted ^ (**Stream == TEXT('\"'))
1078   Записывает в bGotStream значение true
1081   Если (!bIgnore)
1083     Записывает в *(Result++) значение *((*Stream)++)
1085   Иначе
1087     Операция — (*Stream)++
1091 Если (bExact)
1094   Если (**Stream == TEXT('\r'))
1096     Операция — (*Stream)++
1099   Если (**Stream == TEXT('\n'))
1101     Операция — (*Stream)++
1104 Иначе
1107   Цикл с условием — while (**Stream == TEXT('\n') || **Stream == TEXT('\r') || **Stream == TEXT('|'))
1109     Операция — (*Stream)++
1113 Записывает в *Result значение TEXT('\0')
1114 Возвращает **Stream != TEXT('\0') || bGotStream
```

<a id="sym-1200144"></a>

## FParse::Line

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1117 · function

```
bool FParse::Line(const TCHAR ** Stream,FString & Result,bool bExact)
```

AST · строки 1117–1123

```
1119 Объявляет — FStringView View;
1120 Объявляет — bool bReturnValue = Line(Stream, View, bExact);
1121 Записывает в Result значение View
1122 Возвращает bReturnValue
```

<a id="sym-1200145"></a>

## FParse::Line

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1125 · function

```
bool FParse::Line(const TCHAR ** Stream,FStringView & Result,bool bExact)
```

AST · строки 1125–1190

```
1127 Объявляет — bool bGotStream = false;
1128 Объявляет — bool bIsQuoted = false;
1129 Объявляет — bool bIgnore = false;
1131 Вызывает Result.Reset()
1132 Объявляет — const TCHAR* StartOfLine = nullptr;
1134 Цикл с условием — while (**Stream != TEXT('\0') && **Stream != TEXT('\n') && **Stream != TEXT('\r'))
1137   Если (!bIsQuoted && !bExact && (*Stream)[0] == TEXT('/') && (*Stream)[1] == TEXT('/'))
1139     Записывает в bIgnore значение true
1143   Если (!bIsQuoted && !bExact && **Stream == TEXT('|'))
1145     Выходит из ближайшего цикла или switch — break;
1149   Записывает в bIsQuoted значение bIsQuoted ^ (**Stream == TEXT('\"'))
1150   Записывает в bGotStream значение true
1153   Если (!bIgnore && !StartOfLine)
1155     Записывает в StartOfLine значение (*Stream)++
1157   Иначе
1159     Операция — (*Stream)++
1163 Если (StartOfLine)
1165   Записывает в Result значение FStringView(StartOfLine, int32((*Stream) - StartOfLine))
1168 Если (bExact)
1171   Если (**Stream == TEXT('\r'))
1173     Операция — (*Stream)++
1175   Если (**Stream == TEXT('\n'))
1177     Операция — (*Stream)++
1180 Иначе
1183   Цикл с условием — while (**Stream == TEXT('\n') || **Stream == TEXT('\r') || **Stream == TEXT('|'))
1185     Операция — (*Stream)++
1189 Возвращает **Stream != TEXT('\0') || bGotStream
```

<a id="sym-1200146"></a>

## ParseLineExtended

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1193 · function

```
bool ParseLineExtended(const TCHAR ** InOutStream,T & Result,int32 & LinesConsumed,FParse::ELineExtendedFlags Flags)
```

AST · строки 1193–1330

```
1195 Объявляет — const TCHAR* Stream = *InOutStream;
1196 Объявляет — bool bGotStream = false;
1197 Объявляет — bool bIsQuoted = false;
1198 Объявляет — bool bIgnore = false;
1199 Объявляет — int32 BracketDepth = 0;
1201 Объявляет — const bool bBreakOnPipe = EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::BreakOnPipe);
1202 Объявляет — const bool bHandleBracketMultiline = EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::AllowBracketedMultiline);
1203 Объявляет — const bool bHandleEscapedMultiline = EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::AllowEscapedEOLMultiline);
1204 Объявляет — const bool bHandleDoubleSlashComments = EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::SwallowDoubleSlashComments);
1205 Объявляет — const bool bHandleSemicolonComments = EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::SwallowSemicolonComments);
1207 Вызывает Result.Reset()
1208 Записывает в LinesConsumed значение 0
1210 Объявляет — auto IsLineBreak = [](const TCHAR* Str, bool bProcessPipeAsBreak) -> bool { return Str[0] == '\n' || Str[0] == '\r' || (bProcessPipeAsBreak && Str[0] == '|'); };
1215 Объявляет — auto TryConsumeLineBreak = [](const TCHAR* Str, bool bProcessPipeAsBreak, int& NumChars, int& NumLines) -> bool { if (Str[0] == '\n' || Str[0] == '\r' || (bProcessPipeAsBreak && Str[0] == '|')) { NumChars = 1; // pipes are breaks that don't count as multiplle lines
				if (Str[0] == '|')
				{
					NumLines = 0;
				}
				else
				{
					NumLines = 1;
					// look for a \r\n (or \n\r?) pair
					if ((Str[1] == '\n' || Str[1] == '\r') && Str[0] != Str[1]) { NumChars = 2; } } return true; } NumChars = 0; NumLines = 0; return false; };
1242 Цикл с условием — while (Stream[0] != '\0' && (!IsLineBreak(Stream, bBreakOnPipe && !bIsQuoted) || BracketDepth > 0))
1245   Если (!bIsQuoted && ((bHandleDoubleSlashComments && Stream[0] == '/' && Stream[1] == '/') || (bHandleSemicolonComments && Stream[0] == ';')))
1249     Записывает в bIgnore значение true
1252   Записывает в bGotStream значение true
1255   Объявляет — int NumChars, NumLines;
1256   Если ((bHandleBracketMultiline && BracketDepth > 0 && TryConsumeLineBreak(Stream, false, NumChars, NumLines)) || (bHandleEscapedMultiline && Stream[0] == '\\' && TryConsumeLineBreak(Stream + 1, false, NumChars, NumLines)))
1259     Обновляет Result операцией += с TEXT(' ')
1260     Обновляет LinesConsumed операцией += с NumLines
1261     Если (Stream[0] == '\\')
1263       Операция — Stream++
1265     Обновляет Stream операцией += с NumChars
1269   Иначе
1269     Если (bHandleBracketMultiline && !bIsQuoted && Stream[0] == '{')
1271       Операция — BracketDepth++
1272       Операция — Stream++
1274     Иначе
1274       Если (!bIsQuoted && Stream[0] == '}' && BracketDepth > 0)
1276         Операция — BracketDepth--
1277         Операция — Stream++
1280       Иначе
1280         Если (bIsQuoted && !bIgnore && Stream[0] == '\\' && (Stream[1] == '\"' || Stream[1] == '\\'))
1282           Обновляет Result операцией += с FStringView(Stream, 2)
1283           Обновляет Stream операцией += с 2
1285         Иначе
1287           Записывает в bIsQuoted значение bIsQuoted ^ (Stream[0] == '\"')
1290           Если (!bIgnore)
1292             Обновляет Result операцией += с *(Stream++)
1294           Иначе
1296             Операция — Stream++
1301 Если (Stream[0] == '\0')
1303   Если (bGotStream)
1305     Операция — LinesConsumed++
1308 Иначе
1312   Объявляет — int NumChars, NumLines;
1313   Цикл с условием — while (TryConsumeLineBreak(Stream, bBreakOnPipe, NumChars, NumLines))
1316     Обновляет Stream операцией += с NumChars
1318     Обновляет LinesConsumed операцией += с NumLines
1321     Если (!EnumHasAnyFlags(Flags, FParse::ELineExtendedFlags::SwallowExtraEOLs))
1323       Выходит из ближайшего цикла или switch — break;
1328 Записывает в *InOutStream значение Stream
1329 Возвращает **InOutStream != '\0' || bGotStream
```

<a id="sym-1200147"></a>

## ParseLineExtended::__anon0597dec10402

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1211 · function

```
bool ParseLineExtended::__anon0597dec10402(const TCHAR* Str, bool bProcessPipeAsBreak)
```

Лямбда AST · строки 1211–1213

```
1210 Захват лямбды — []
1212 Возвращает Str[0] == '\n' || Str[0] == '\r' || (bProcessPipeAsBreak && Str[0] == '|')
```

<a id="sym-1200148"></a>

## ParseLineExtended::__anon0597dec10502

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1216 · function

```
bool ParseLineExtended::__anon0597dec10502(const TCHAR* Str, bool bProcessPipeAsBreak, int& NumChars, int& NumLines)
```

Лямбда AST · строки 1216–1240

```
1215 Захват лямбды — []
1217 Если (Str[0] == '\n' || Str[0] == '\r' || (bProcessPipeAsBreak && Str[0] == '|'))
1219   Записывает в NumChars значение 1
1221   Если (Str[0] == '|')
1223     Записывает в NumLines значение 0
1225   Иначе
1227     Записывает в NumLines значение 1
1229     Если ((Str[1] == '\n' || Str[1] == '\r') && Str[0] != Str[1])
1231       Записывает в NumChars значение 2
1235   Возвращает true
1237 Записывает в NumChars значение 0
1238 Записывает в NumLines значение 0
1239 Возвращает false
```

<a id="sym-1200149"></a>

## FParse::LineExtended

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1332 · function

```
bool FParse::LineExtended(const TCHAR ** Stream,FString & Result,int32 & LinesConsumed,ELineExtendedFlags Flags)
```

Возвращает результат ParseLineExtended с аргументами Stream, Result, LinesConsumed, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1335

```
1334 Возвращает ParseLineExtended(Stream, Result, LinesConsumed, Flags)
```

<a id="sym-1200150"></a>

## FParse::LineExtended

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1337 · function

```
bool FParse::LineExtended(const TCHAR ** Stream,FStringBuilderBase & Result,int32 & LinesConsumed,ELineExtendedFlags Flags)
```

Возвращает результат ParseLineExtended с аргументами Stream, Result, LinesConsumed, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1340

```
1339 Возвращает ParseLineExtended(Stream, Result, LinesConsumed, Flags)
```

<a id="sym-1200151"></a>

## FParse::HexNumber

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1342 · function

```
uint32 FParse::HexNumber(FStringView HexString)
```

AST · строки 1342–1353

```
1344 Объявляет — uint32 Ret = 0;
1346 Перебор — for (const TCHAR HexChar : HexString)
1348   Обновляет Ret операцией *= с 16
1349   Обновляет Ret операцией += с FParse::HexDigit(HexChar)
1352 Возвращает Ret
```

<a id="sym-1200152"></a>

## FParse::HexNumber64

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1355 · function

```
uint64 FParse::HexNumber64(FStringView HexString)
```

AST · строки 1355–1366

```
1357 Объявляет — uint64 Ret = 0;
1359 Перебор — for (const TCHAR HexChar : HexString)
1361   Обновляет Ret операцией *= с 16
1362   Обновляет Ret операцией += с FParse::HexDigit(HexChar)
1365 Возвращает Ret
```

<a id="sym-1200153"></a>

## FParse::SchemeNameFromURI

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1368 · function

```
bool FParse::SchemeNameFromURI(const TCHAR * URI,FString & OutSchemeName)
```

AST · строки 1368–1382

```
1370 Цикл — for(int32 Idx = 0;;Idx++)
1372   Если (!FChar::IsAlpha(URI[Idx]) && !FChar::IsDigit(URI[Idx]) && URI[Idx] != TEXT('+') && URI[Idx] != TEXT('.') && URI[Idx] != TEXT('-'))
1374     Если (Idx > 0 && URI[Idx] == TEXT(':'))
1376       Записывает в OutSchemeName значение FString::ConstructFromPtrSize(URI, Idx)
1377       Возвращает true
1379     Возвращает false
```

<a id="sym-1200154"></a>

## GetCloseBracketCharacterForOpenBracket

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1384 · function

```
TCHAR GetCloseBracketCharacterForOpenBracket(TCHAR Character)
```

AST · строки 1384–1393

```
1386 Выбор ветви — switch (Character)
1388   Ветка TEXT('(')
1388     Возвращает TEXT(')')
1389   Ветка TEXT('[')
1389     Возвращает TEXT(']')
1390   Ветка TEXT('{')
1390     Возвращает TEXT('}')
1391   Ветка default
1391     Возвращает TEXT('\0')
```

<a id="sym-1200155"></a>

## FParse::Expression

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1395 · function

```
bool FParse::Expression(const TCHAR * & Str,FString & OutExpression,bool bUseEscape,const TCHAR SingleCharacterDelimiter)
```

AST · строки 1395–1491

```
1397 Вызывает OutExpression.Reset()
1399 Объявляет — const TCHAR* OriginalStr = Str;
1402 Цикл с условием — while (IsDelimiterOrWhitespace(*Str, SingleCharacterDelimiter))
1404   Операция — Str++
1407 Если (*Str == TEXT('"'))
1410   Возвращает FParse::Token(Str, OutExpression, bUseEscape, SingleCharacterDelimiter)
1415 Объявляет — bool bInQuote = false;
1416 Объявляет — TArray<TCHAR> BracketStack;
1418 Цикл с условием — while (1)
1420   Объявляет — TCHAR Character = *Str;
1421   Если (Character == 0)
1423     Выходит из ближайшего цикла или switch — break;
1425   Если (!bInQuote)
1429     Если (Character == TEXT('(') || Character == TEXT('[') || Character == TEXT('{'))
1431       Вызывает BracketStack.Add(Character)
1433     Иначе
1433       Если (Character == TEXT(')') || Character == TEXT(']') || Character == TEXT('}'))
1435         Если (BracketStack.IsEmpty())
1441           Выходит из ближайшего цикла или switch — break;
1443         Если (GetCloseBracketCharacterForOpenBracket(BracketStack.Top()) != Character)
1446           Выходит из ближайшего цикла или switch — break;
1448         Вызывает BracketStack.Pop()
1451     Если (BracketStack.IsEmpty())
1453       Если (IsDelimiterOrWhitespace(Character, SingleCharacterDelimiter))
1456         Выходит из ближайшего цикла или switch — break;
1460   Операция — Str++
1463   Если (Character == TEXT('\\') && bUseEscape && bInQuote)
1465     Обновляет OutExpression операцией += с Character
1467     Записывает в Character значение *Str
1468     Если (!Character)
1470       Выходит из ближайшего цикла или switch — break;
1472     Операция — Str++
1474   Иначе
1474     Если (Character == TEXT('"'))
1476       Записывает в bInQuote значение !bInQuote
1479   Обновляет OutExpression операцией += с Character
1483 Если (!BracketStack.IsEmpty() || bInQuote)
1485   Записывает в Str значение OriginalStr
1486   Вызывает OutExpression.Reset()
1487   Возвращает false
1490 Возвращает OutExpression.Len() > 0
```

<a id="sym-1200156"></a>

## FParseLineExtendedTest::RunTest

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1498 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParseLineExtendedTest,"System.Core.Misc.ParseLineExtended",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FParseLineExtendedTest::RunTest(const FString & Parameters)
```

AST · строки 1498–1536

```
1500 Объявляет — const TCHAR* Tests[] = { TEXT("Test string"), // Normal string TEXT("{Test string}"), // Braced string TEXT("\"Test string\""), // Quoted string TEXT("\"Test \\\"string\\\"\""), // Quoted string w/ escaped quotes TEXT("a=\"Test\", b=\"Test\""), // Quoted value list TEXT("a=\"Test\\\\\", b=\"{Test}\""), // Quoted value list w/ escaped backslash preceeding closing quote TEXT("a=\"Test\\\\\\\" String\", b=\"{Test}\""),// Quoted value list w/ escaped backslash preceeding escaped quote TEXT("Test=(Inner=\"{content}\")"), // Nested value list };
1511 Объявляет — const TCHAR* Expected[] = { TEXT("Test string"), TEXT("Test string"), TEXT("\"Test string\""), TEXT("\"Test \\\"string\\\"\""), TEXT("a=\"Test\", b=\"Test\""), TEXT("a=\"Test\\\\\", b=\"{Test}\""), TEXT("a=\"Test\\\\\\\" String\", b=\"{Test}\""), TEXT("Test=(Inner=\"{content}\")"), };
1522 Объявляет — int32 LinesConsumed = 0;
1523 Объявляет — FString Result;
1525 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Tests); ++Index)
1527   Записывает в LinesConsumed значение 0
1528   Вызывает Result.Reset()
1530   Объявляет — const TCHAR* Stream = Tests[Index];
1531   Объявляет — bool bSuccess = FParse::LineExtended(&Stream, Result, LinesConsumed, FParse::ELineExtendedFlags::OldDefaultMode);
1532   Вызывает TestTrue(*FString::Printf(TEXT("Expecting parsed line [%s] to be [%s]. Result was [%s]."), Tests[Index], Expected[Index], *Result), bSuccess && Result == Expected[Index])
1535 Возвращает true
```

<a id="sym-1200157"></a>

## FParseExpressionSimpleTest::RunTest

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1539 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParseExpressionSimpleTest,"System.Core.Misc.ParseExpressionSimple",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FParseExpressionSimpleTest::RunTest(const FString & Parameters)
```

AST · строки 1539–1607

```
1541 Объявляет — const TCHAR* Tests[] = { TEXT("Test string"), // Normal string TEXT("{Test string}"), // Braced string TEXT("\"Test string\""), // Quoted string -> quotation marks will be trimmed TEXT("\"Test \\\"string\\\"\""), // Quoted string w/ escaped quotes TEXT("a=\"Test\",b=\"Test\""), // Quoted value list -> quotation marks are left in tact TEXT("a=\"Test\\\\\",b=\"{Test}\""), // Quoted value list w/ escaped backslash preceeding closing quote TEXT("a=\"Test\\\\\\\" String\",b=\"{Test}\""), // Quoted value list w/ escaped backslash preceeding escaped quote TEXT("Test=(Inner=\"{content}\")"), // Nested value list TEXT("Test=(Inner=\"{content}\",Inner2=[\"{{{{\"])"), // Double nested value list TEXT("B=(C,D))"), // Trailing brackets when parsed from interleaved expressions, e.g. "A=(B=(C,D))" TEXT("(Inner=\"{content}\",Inner2=[\"{{{{\"]"), // Failed expression due to unbalanced brackets TEXT(")Inner("), // Failed expression due to wrong bracket orientation TEXT("([MismatchedBrackets)]"), // Failed expression due to mismatched brackets };
1558 Операция — struct FParseExpressionExpectedTestResult { bool bSuccess; const TCHAR Delimiter; TArray<const TCHAR*> ExpectedExpressions; }
1565 Объявляет — const FParseExpressionExpectedTestResult ExpectedResults[] = { FParseExpressionExpectedTestResult{ true, TEXT(' '), { TEXT("Test"), TEXT("string") } }, FParseExpressionExpectedTestResult{ true, TEXT(' '), { TEXT("{Test string}") } }, FParseExpressionExpectedTestResult{ true, TEXT(' '), { TEXT("Test string") } }, FParseExpressionExpectedTestResult{ true, TEXT(' '), { TEXT("Test \"string\"") } }, FParseExpressionExpectedTestResult{ true, TEXT(','), { TEXT("a=\"Test\""), TEXT("b=\"Test\"") } }, FParseExpressionExpectedTestResult{ true, TEXT(','), { TEXT("a=\"Test\\\\\""), TEXT("b=\"{Test}\"") } }, FParseExpressionExpectedTestResult{ true, TEXT(','), { TEXT("a=\"Test\\\\\\\" String\""), TEXT("b=\"{Test}\"") } }, FParseExpressionExpectedTestResult{ true, TEXT('='), { TEXT("Test"), TEXT("(Inner=\"{content}\")") } }, FParseExpressionExpectedTestResult{ true, TEXT('='), { TEXT("Test"), TEXT("(Inner=\"{content}\",Inner2=[\"{{{{\"])") } }, FParseExpressionExpectedTestResult{ true, TEXT('='), { TEXT("B"), TEXT("(C,D)")}}, FParseExpressionExpectedTestResult{ false, TEXT('='), { } }, FParseExpressionExpectedTestResult{ false, TEXT('\0'), { } }, FParseExpressionExpectedTestResult{ false, TEXT('\0'), { } }, };
1582 Объявляет — FString Result;
1583 Цикл — for (int32 TestIndex = 0; TestIndex < UE_ARRAY_COUNT(ExpectedResults); ++TestIndex)
1585   Объявляет — const TCHAR* Stream = Tests[TestIndex];
1586   Объявляет — const FParseExpressionExpectedTestResult& Expected = ExpectedResults[TestIndex];
1587   Если (Expected.bSuccess)
1589     Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < Expected.ExpectedExpressions.Num(); ++ExpressionIndex)
1591       Вызывает Result.Reset()
1592       Объявляет — const TCHAR* ExpectedExpression = Expected.ExpectedExpressions[ExpressionIndex];
1593       Объявляет — bool bSuccess = FParse::Expression(Stream, Result, true, Expected.Delimiter);
1594       Вызывает TestTrue(*FString::Printf(TEXT("Expecting parsed expression [%s] %d/%d to be [%s]. Result was [%s]."), Tests[TestIndex], ExpressionIndex + 1, Expected.ExpectedExpressions.Num(), ExpectedExpression, *Result), bSuccess && Result == ExpectedExpression)
1598   Иначе
1600     Вызывает Result.Reset()
1601     Объявляет — bool bSuccess = FParse::Expression(Stream, Result, true, Expected.Delimiter);
1602     Вызывает TestFalse(*FString::Printf(TEXT("Expecting parsed expression [%s] to fail. Result was [%s]."), Tests[TestIndex], *Result), bSuccess)
1606 Возвращает true
```

<a id="sym-1200158"></a>

## __anon0597dec10611::FGrammarBasedParser::FGrammarBasedParser

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1623 · function

```
__anon0597dec10611::FGrammarBasedParser::FGrammarBasedParser(TFunctionRef<void (FStringView,FStringView)> InOnCmd,const TCHAR * InCursor,FParse::EGrammarBasedParseFlags InBehaviourFlags)
```

AST · строки 1623–1623

```
1623 Инициализирует — : OnCmd{ MoveTemp(InOnCmd) }, Cursor{ InCursor }, BehaviourFlags{ InBehaviourFlags }, Result{}
1623 Пустое тело функции.
```

<a id="sym-1200159"></a>

## __anon0597dec10611::FGrammarBasedParser::SkipWhitespace

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1625 · function

```
const TCHAR * __anon0597dec10611::FGrammarBasedParser::SkipWhitespace()
```

AST · строки 1625–1632

```
1627 Цикл с условием — while (FChar::IsWhitespace(*Cursor))
1629   Операция — ++Cursor
1631 Возвращает Cursor
```

<a id="sym-1200160"></a>

## __anon0597dec10611::FGrammarBasedParser::MatchChar

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1634 · function

```
bool __anon0597dec10611::FGrammarBasedParser::MatchChar(TCHAR Char)
```

AST · строки 1634–1642

```
1636 Если (*Cursor == Char)
1638   Операция — ++Cursor
1639   Возвращает true
1641 Возвращает false
```

<a id="sym-1200161"></a>

## __anon0597dec10611::FGrammarBasedParser::MatchBetween

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1644 · function

```
bool __anon0597dec10611::FGrammarBasedParser::MatchBetween(TCHAR Min,TCHAR Max)
```

AST · строки 1644–1652

```
1646 Если (Min <= *Cursor && *Cursor <= Max)
1648   Операция — ++Cursor
1649   Возвращает true
1651 Возвращает false
```

<a id="sym-1200162"></a>

## __anon0597dec10611::FGrammarBasedParser::MatchValueChar

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1654 · function

```
bool __anon0597dec10611::FGrammarBasedParser::MatchValueChar()
```

AST · строки 1654–1663

```
1656 Если (!FChar::IsWhitespace(*Cursor) && (*Cursor != TCHAR('"')))
1659   Операция — ++Cursor
1660   Возвращает true
1662 Возвращает false
```

<a id="sym-1200163"></a>

## __anon0597dec10611::FGrammarBasedParser::IsAt

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1665 · function

```
bool __anon0597dec10611::FGrammarBasedParser::IsAt(TCHAR Char) const
```

AST · строки 1665–1668

```
1667 Возвращает *Cursor == Char
```

<a id="sym-1200164"></a>

## __anon0597dec10611::FGrammarBasedParser::IsEnd

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1670 · function

```
bool __anon0597dec10611::FGrammarBasedParser::IsEnd() const
```

AST · строки 1670–1673

```
1672 Возвращает *Cursor == TCHAR('\0')
```

<a id="sym-1200165"></a>

## __anon0597dec10611::FGrammarBasedParser::SetError

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1675 · function

```
void __anon0597dec10611::FGrammarBasedParser::SetError(FParse::EGrammarBasedParseErrorCode Code,const TCHAR * At)
```

AST · строки 1675–1679

```
1677 Записывает в Result.At значение At
1678 Записывает в Result.ErrorCode значение Code
```

<a id="sym-1200166"></a>

## __anon0597dec10611::FGrammarBasedParser::SetError

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1681 · function

```
void __anon0597dec10611::FGrammarBasedParser::SetError(FParse::EGrammarBasedParseErrorCode Code)
```

Передаёт управление SetError с аргументами Code, Cursor. Сам вызов записан как отдельная инструкция.

AST · строки 1681–1684

```
1683 Вызывает SetError(Code, Cursor)
```

<a id="sym-1200167"></a>

## __anon0597dec10611::FGrammarBasedParser::HasError

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1686 · function

```
bool __anon0597dec10611::FGrammarBasedParser::HasError() const
```

Результат определяет оператор > для левого операнда Result.ErrorCode и правого операнда FParse::EGrammarBasedParseErrorCode::NotRun.

AST · строки 1686–1689

```
1688 Возвращает Result.ErrorCode > FParse::EGrammarBasedParseErrorCode::NotRun
```

<a id="sym-1200168"></a>

## __anon0597dec10611::FGrammarBasedParser::ZeroOrMore

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1692 · function

```
void __anon0597dec10611::FGrammarBasedParser::ZeroOrMore(OperationType && ParseExpression)
```

AST · строки 1692–1706

```
1694 Цикл — for (;;)
1696   Если (HasError() || IsEnd())
1698     Выходит из ближайшего цикла или switch — break;
1701   Если (!ParseExpression())
1703     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200169"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseLine

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1708 · function

```
FStringView __anon0597dec10611::FGrammarBasedParser::ParseLine()
```

AST · строки 1708–1724

```
1710 Объявляет — const TCHAR* Start = SkipWhitespace();
1711 Вызывает ZeroOrMore([this]() { FStringView ResultCmd = ParseCmd(); return ResultCmd.Len() != 0; })
1717 Если (!HasError())
1719   Вызывает SetError(FParse::EGrammarBasedParseErrorCode::Succeeded)
1720   Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
1723 Возвращает {}
```

<a id="sym-1200170"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseLine::__anon0597dec10702

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1712 · function

```
__anon0597dec10611::FGrammarBasedParser::ParseLine::__anon0597dec10702()
```

Лямбда AST · строки 1712–1715

```
1711 Захват лямбды — [this]
1713 Объявляет — FStringView ResultCmd = ParseCmd();
1714 Возвращает ResultCmd.Len() != 0
```

<a id="sym-1200171"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseCmd

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1726 · function

```
FStringView __anon0597dec10611::FGrammarBasedParser::ParseCmd()
```

AST · строки 1726–1793

```
1728 Объявляет — const TCHAR* Start = Cursor;
1730 Если (MatchChar(TCHAR('"')))
1732   Объявляет — const TCHAR* QuoteAt = Start;
1734   Если (!(BehaviourFlags & FParse::EGrammarBasedParseFlags::AllowQuotedCommands))
1736     Вызывает SetError(FParse::EGrammarBasedParseErrorCode::DisallowedQuotedCommand, QuoteAt)
1737     Возвращает {}
1740   Записывает в Start значение Cursor
1741   Вызывает ZeroOrMore([this]() { SkipWhitespace(); if (IsAt(TCHAR('"'))) { return false; } FStringView ResultCmd = ParseCmd(); return ResultCmd.Len() != 0; })
1752   Если (!MatchChar(TCHAR('"')))
1754     Вызывает SetError(FParse::EGrammarBasedParseErrorCode::UnBalancedQuote, QuoteAt)
1755     Возвращает {}
1757   Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
1760 Объявляет — FStringView Item = ParseKey();
1761 Если (HasError())
1763   Возвращает {}
1765 Вызывает SkipWhitespace()
1766 Если (MatchChar(TCHAR('=')))
1768   Объявляет — FStringView ItemValue = ParseValue();
1769   Если (HasError())
1771     Возвращает {}
1773   Вызывает OnCmd(Item, ItemValue)
1775 Иначе
1777   Если (Item.Len())
1779     Вызывает OnCmd(Item, FStringView{})
1781   Иначе
1784     Объявляет — FStringView ItemValue = ParseValue();
1785     Если (HasError())
1787       Возвращает {}
1789     Вызывает OnCmd(FStringView{}, ItemValue)
1792 Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
```

<a id="sym-1200172"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseCmd::__anon0597dec10802

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1742 · function

```
__anon0597dec10611::FGrammarBasedParser::ParseCmd::__anon0597dec10802()
```

Лямбда AST · строки 1742–1750

```
1741 Захват лямбды — [this]
1743 Вызывает SkipWhitespace()
1744 Если (IsAt(TCHAR('"')))
1746   Возвращает false
1748 Объявляет — FStringView ResultCmd = ParseCmd();
1749 Возвращает ResultCmd.Len() != 0
```

<a id="sym-1200173"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseKey

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1795 · function

```
FStringView __anon0597dec10611::FGrammarBasedParser::ParseKey()
```

AST · строки 1795–1805

```
1797 Объявляет — const TCHAR* Start = SkipWhitespace();
1798 Если (!MatchChar(TCHAR('/')))
1800   Вызывает MatchChar(TCHAR('-'))
1801   Вызывает MatchChar(TCHAR('-'))
1803 Вызывает ParseIdent()
1804 Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
```

<a id="sym-1200174"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseValue

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1807 · function

```
FStringView __anon0597dec10611::FGrammarBasedParser::ParseValue()
```

AST · строки 1807–1834

```
1809 Объявляет — const TCHAR* Start = SkipWhitespace();
1812 Если (MatchChar(TCHAR('"')))
1814   Цикл с условием — while (*Cursor && (TCHAR('"') != *Cursor))
1816     Операция — ++Cursor
1819   Если (!MatchChar(TCHAR('"')))
1821     Вызывает SetError(FParse::EGrammarBasedParseErrorCode::UnBalancedQuote, Start)
1822     Возвращает {}
1824   Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
1829 Вызывает ZeroOrMore([this]() { return MatchValueChar(); })
1833 Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
```

<a id="sym-1200175"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseValue::__anon0597dec10902

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1830 · function

```
__anon0597dec10611::FGrammarBasedParser::ParseValue::__anon0597dec10902()
```

Лямбда AST · строки 1830–1832

```
1829 Захват лямбды — [this]
1831 Возвращает MatchValueChar()
```

<a id="sym-1200176"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseIdent

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1838 · function

```
FStringView __anon0597dec10611::FGrammarBasedParser::ParseIdent()
```

AST · строки 1838–1852

```
1840 Объявляет — const TCHAR* Start = Cursor;
1842 Если (FChar::IsAlpha(*Cursor) || (*Cursor == TCHAR('_')))
1845   Вызывает ZeroOrMore([this]() { ++Cursor; return FChar::IsAlnum(*Cursor) || IsAt(TCHAR('_')) || IsAt(TCHAR('.')); })
1851 Возвращает FStringView{ Start, UE_PTRDIFF_TO_INT32(Cursor - Start) }
```

<a id="sym-1200177"></a>

## __anon0597dec10611::FGrammarBasedParser::ParseIdent::__anon0597dec10a02

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1846 · function

```
__anon0597dec10611::FGrammarBasedParser::ParseIdent::__anon0597dec10a02()
```

Лямбда AST · строки 1846–1849

```
1845 Захват лямбды — [this]
1847 Операция — ++Cursor
1848 Возвращает FChar::IsAlnum(*Cursor) || IsAt(TCHAR('_')) || IsAt(TCHAR('.'))
```

<a id="sym-1200178"></a>

## __anon0597dec10611::FGrammarBasedParser::DoParse

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1855 · function

```
FParse::FGrammarBasedParseResult __anon0597dec10611::FGrammarBasedParser::DoParse(const TCHAR * Stream,TFunctionRef<void (FStringView,FStringView)> OnCommandCallback,FParse::EGrammarBasedParseFlags Flags)
```

AST · строки 1855–1861

```
1858 Объявляет — FGrammarBasedParser Parser{ OnCommandCallback, Stream, Flags };
1859 Вызывает Parser.ParseLine()
1860 Возвращает MoveTemp(Parser.Result)
```

<a id="sym-1200179"></a>

## FParse::GrammarBasedCLIParse

Source/Runtime/Core/Private/Misc/Parse.cpp, строка 1866 · function

```
FParse::FGrammarBasedParseResult FParse::GrammarBasedCLIParse(const TCHAR * Stream,TFunctionRef<void (FStringView,FStringView)> OnCommandCallback,EGrammarBasedParseFlags Flags)
```

AST · строки 1866–1869

```
1868 Возвращает FGrammarBasedParser::DoParse(Stream, MoveTemp(OnCommandCallback), Flags)
```

<a id="sym-1200180"></a>

## FPathPermissionList::FPathPermissionList

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 19 · function

```
FPathPermissionList::FPathPermissionList(EPathPermissionListType InType)
```

AST · строки 19–19

```
19 Инициализирует — : ListType(InType)
19 Пустое тело функции.
```

<a id="sym-1200181"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 21 · function

```
bool FPathPermissionList::PassesFilter(const FStringView Item) const
```

AST · строки 21–86

```
23 Если (DenyListAll.Num() > 0)
25   Возвращает false
28 Вызывает VerifyItemMatchesListType(Item)
30 Если (!AllowTree.IsEmpty() || !DenyTree.IsEmpty())
32   Если (!AllowTree.IsEmpty() && !AllowTree.Contains(Item))
37     Если (EnablePathFilterDelegates.IsEmpty())
39       Возвращает false
43     Перебор — for (const TTuple<FName, FDelegateEnablePathFilter>& Entry : EnablePathFilterDelegates)
48       Если (Entry.Value.IsBound() && Entry.Value.Execute())
50         Возвращает false
57   Если (const FPermissionListOwners* Owners = DenyTree.Find(Item))
61     Если (EnablePathFilterDelegates.IsEmpty())
63       Возвращает false
68     Перебор — for (FName Owner : *Owners)
70       Если (const FDelegateEnablePathFilter* Filter = EnablePathFilterDelegates.Find(Owner))
73         Если (Filter->IsBound() && Filter->Execute())
75           Возвращает false
85 Возвращает true
```

<a id="sym-1200182"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 88 · function

```
bool FPathPermissionList::PassesFilter(const FName Item) const
```

AST · строки 88–91

```
90 Возвращает PassesFilter(FNameBuilder(Item))
```

<a id="sym-1200183"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 93 · function

```
bool FPathPermissionList::PassesFilter(const TCHAR * Item) const
```

AST · строки 93–96

```
95 Возвращает PassesFilter(FStringView(Item))
```

<a id="sym-1200184"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 98 · function

```
bool FPathPermissionList::PassesStartsWithFilter(const FStringView Item,const bool bAllowParentPaths) const
```

AST · строки 98–110

```
100 Выбор ветви — switch (PassesStartsWithFilterRecursive(Item, bAllowParentPaths))
102   Ветка EPathPermissionPrefixResult::Fail
103   Ветка EPathPermissionPrefixResult::FailRecursive
104     Возвращает false
105   Ветка EPathPermissionPrefixResult::Pass
106   Ветка EPathPermissionPrefixResult::PassRecursive
107   Ветка default
108     Возвращает true
```

<a id="sym-1200185"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 112 · function

```
bool FPathPermissionList::PassesStartsWithFilter(const FName Item,const bool bAllowParentPaths) const
```

AST · строки 112–115

```
114 Возвращает PassesStartsWithFilter(FNameBuilder(Item), bAllowParentPaths)
```

<a id="sym-1200186"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 117 · function

```
bool FPathPermissionList::PassesStartsWithFilter(const TCHAR * Item,const bool bAllowParentPaths) const
```

AST · строки 117–120

```
119 Возвращает PassesStartsWithFilter(FStringView(Item), bAllowParentPaths)
```

<a id="sym-1200187"></a>

## FPathPermissionList::PassesStartsWithFilterRecursive

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 122 · function

```
EPathPermissionPrefixResult FPathPermissionList::PassesStartsWithFilterRecursive(const FStringView Item,const bool bAllowParentPaths) const
```

AST · строки 122–173

```
125 Вызывает VerifyItemMatchesListType(Item)
127 Если (!HasFiltering())
129   Возвращает EPathPermissionPrefixResult::PassRecursive
132 Если (DenyListAll.Num() > 0)
134   Возвращает EPathPermissionPrefixResult::FailRecursive
137 Объявляет — bool bChildrenMayBeDenied = false;
138 Если (!DenyTree.IsEmpty())
140   Если (DenyTree.FindClosestValue(Item) != nullptr)
142     Возвращает EPathPermissionPrefixResult::FailRecursive
146 Если (AllowTree.IsEmpty())
149   Возвращает DenyTree.ContainsChildPaths(Item) ? EPathPermissionPrefixResult::Pass : EPathPermissionPrefixResult::PassRecursive
153 Объявляет — bool bPassedAllowList = AllowTree.FindClosestValue(Item) != nullptr;
154 Если (!bPassedAllowList && bAllowParentPaths && AllowTree.ContainsChildPaths(Item))
156   Записывает в bPassedAllowList значение true
158 Если (bPassedAllowList)
164   Возвращает DenyTree.ContainsChildPaths(Item) ? EPathPermissionPrefixResult::Pass : EPathPermissionPrefixResult::PassRecursive
171 Возвращает AllowTree.ContainsChildPaths(Item) ? EPathPermissionPrefixResult::Fail : EPathPermissionPrefixResult::FailRecursive
```

<a id="sym-1200188"></a>

## FPathPermissionList::ContainsDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 175 · function

```
bool FPathPermissionList::ContainsDenyListItem(FStringView Item) const
```

Возвращает результат DenyTree.Contains с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает DenyTree.Contains(Item)
```

<a id="sym-1200189"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 180 · function

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const FStringView Item)
```

AST · строки 180–193

```
182 Вызывает VerifyItemMatchesListType(Item)
184 Объявляет — bool bExisted = false;
185 Вызывает DenyTree.FindOrAdd(Item, &bExisted).AddUnique(OwnerName)
186 Объявляет — bool bFilterChanged = !bExisted;
187 Если (bFilterChanged && !bSuppressOnFilterChanged)
189   Вызывает OnFilterChanged().Broadcast()
192 Возвращает bFilterChanged
```

<a id="sym-1200190"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 195 · function

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const FName Item)
```

AST · строки 195–198

```
197 Возвращает AddDenyListItem(OwnerName, FNameBuilder(Item))
```

<a id="sym-1200191"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 200 · function

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const TCHAR * Item)
```

AST · строки 200–203

```
202 Возвращает AddDenyListItem(OwnerName, FStringView(Item))
```

<a id="sym-1200192"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 205 · function

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const FStringView Item)
```

AST · строки 205–222

```
207 Объявляет — FPermissionListOwners* Owners = DenyTree.Find(Item);
208 Если (Owners && Owners->Remove(OwnerName) == 1)
210   Если (Owners->Num() == 0)
212     Вызывает DenyTree.Remove(Item)
213     Если (!bSuppressOnFilterChanged)
215       Вызывает OnFilterChanged().Broadcast()
217     Возвращает true
221 Возвращает false
```

<a id="sym-1200193"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 224 · function

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const FName Item)
```

AST · строки 224–227

```
226 Возвращает RemoveDenyListItem(OwnerName, FNameBuilder(Item))
```

<a id="sym-1200194"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 229 · function

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const TCHAR * Item)
```

AST · строки 229–232

```
231 Возвращает RemoveDenyListItem(OwnerName, FStringView(Item))
```

<a id="sym-1200195"></a>

## FPathPermissionList::HasDenyListEntries

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 234 · function

```
bool FPathPermissionList::HasDenyListEntries() const
```

AST · строки 234–237

```
236 Возвращает DenyTree.IsEmpty() == false
```

<a id="sym-1200196"></a>

## FPathPermissionList::GetDenyListEntries

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 239 · function

```
TArray<FString> FPathPermissionList::GetDenyListEntries() const
```

AST · строки 239–244

```
241 Объявляет — TArray<FString> Entries;
242 Вызывает DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
243 Возвращает MoveTemp(Entries)
```

<a id="sym-1200197"></a>

## FPathPermissionList::RemoveDenyListItemAndGetOwners

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 246 · function

```
FPermissionListOwners FPathPermissionList::RemoveDenyListItemAndGetOwners(FStringView Item)
```

AST · строки 246–260

```
248 Если (FPermissionListOwners* Owners = DenyTree.Find(Item))
250   Объявляет — FPermissionListOwners RemovedOwners = MoveTemp(*Owners);
251   Вызывает DenyTree.Remove(Item)
253   Если (!bSuppressOnFilterChanged)
255     Вызывает OnFilterChanged().Broadcast()
257   Возвращает RemovedOwners
259 Возвращает {}
```

<a id="sym-1200198"></a>

## FPathPermissionList::HasAllowListEntries

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 262 · function

```
bool FPathPermissionList::HasAllowListEntries() const
```

AST · строки 262–265

```
264 Возвращает AllowTree.IsEmpty() == false
```

<a id="sym-1200199"></a>

## FPathPermissionList::GetAllowListEntries

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 267 · function

```
TArray<FString> FPathPermissionList::GetAllowListEntries() const
```

AST · строки 267–272

```
269 Объявляет — TArray<FString> Entries;
270 Вызывает AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
271 Возвращает MoveTemp(Entries)
```

<a id="sym-1200200"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 274 · function

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const FStringView Item)
```

AST · строки 274–286

```
276 Вызывает VerifyItemMatchesListType(Item)
277 Объявляет — bool bExisted = false;
278 Вызывает AllowTree.FindOrAdd(Item, &bExisted).AddUnique(OwnerName)
279 Объявляет — bool bFilterChanged = !bExisted;
280 Если (bFilterChanged && !bSuppressOnFilterChanged)
282   Вызывает OnFilterChanged().Broadcast()
285 Возвращает bFilterChanged
```

<a id="sym-1200201"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 288 · function

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const FName Item)
```

AST · строки 288–291

```
290 Возвращает AddAllowListItem(OwnerName, FNameBuilder(Item))
```

<a id="sym-1200202"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 293 · function

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const TCHAR * Item)
```

AST · строки 293–296

```
295 Возвращает AddAllowListItem(OwnerName, FStringView(Item))
```

<a id="sym-1200203"></a>

## FPathPermissionList::AddDenyListAll

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 298 · function

```
bool FPathPermissionList::AddDenyListAll(const FName OwnerName)
```

AST · строки 298–310

```
300 Объявляет — const int32 OldNum = DenyListAll.Num();
301 Вызывает DenyListAll.AddUnique(OwnerName)
303 Объявляет — const bool bFilterChanged = OldNum != DenyListAll.Num();
304 Если (bFilterChanged && !bSuppressOnFilterChanged)
306   Вызывает OnFilterChanged().Broadcast()
309 Возвращает bFilterChanged
```

<a id="sym-1200204"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 312 · function

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const FStringView Item)
```

AST · строки 312–329

```
314 Объявляет — FPermissionListOwners* Owners = AllowTree.Find(Item);
315 Если (Owners && Owners->Remove(OwnerName) == 1)
317   Если (Owners->Num() == 0)
319     Вызывает AllowTree.Remove(Item)
320     Если (!bSuppressOnFilterChanged)
322       Вызывает OnFilterChanged().Broadcast()
324     Возвращает true
328 Возвращает false
```

<a id="sym-1200205"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 331 · function

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const FName Item)
```

AST · строки 331–334

```
333 Возвращает RemoveAllowListItem(OwnerName, FNameBuilder(Item))
```

<a id="sym-1200206"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 336 · function

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const TCHAR * Item)
```

AST · строки 336–339

```
338 Возвращает RemoveAllowListItem(OwnerName, FStringView(Item))
```

<a id="sym-1200207"></a>

## FPathPermissionList::HasFiltering

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 341 · function

```
bool FPathPermissionList::HasFiltering() const
```

AST · строки 341–344

```
343 Возвращает !DenyTree.IsEmpty() || !AllowTree.IsEmpty() || DenyListAll.Num() > 0
```

<a id="sym-1200208"></a>

## FPathPermissionList::GetOwnerNames

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 346 · function

```
TArray<FName> FPathPermissionList::GetOwnerNames() const
```

AST · строки 346–379

```
348 Объявляет — TArray<FName> OwnerNames;
350 Объявляет — TArray<FString> Entries;
351 Вызывает DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
352 Перебор — for (const FString& DenyEntry : Entries)
354   Если (const FPermissionListOwners* Owners = DenyTree.Find(DenyEntry))
356     Перебор — for (FName OwnerName : *Owners)
358       Вызывает OwnerNames.AddUnique(OwnerName)
363 Вызывает Entries.Reset()
364 Вызывает AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
365 Перебор — for (const FString& AllowEntry : Entries)
367   Перебор — for (FName OwnerName : *AllowTree.Find(AllowEntry))
369     Вызывает OwnerNames.AddUnique(OwnerName)
373 Перебор — for (const auto& OwnerName : DenyListAll)
375   Вызывает OwnerNames.AddUnique(OwnerName)
378 Возвращает OwnerNames
```

<a id="sym-1200209"></a>

## FPathPermissionList::UnregisterOwner

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 381 · function

```
bool FPathPermissionList::UnregisterOwner(const FName OwnerName)
```

AST · строки 381–428

```
383 Объявляет — bool bFilterChanged = false;
385 Объявляет — TArray<FString> Entries;
386 Вызывает DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
387 Перебор — for (const FString& DenyEntry : Entries)
389   Если (FPermissionListOwners* Owners = DenyTree.Find(DenyEntry))
391     Вызывает Owners->Remove(OwnerName)
392     Если (Owners->Num() == 0)
394       Вызывает DenyTree.Remove(DenyEntry)
395       Записывает в bFilterChanged значение true
400 Вызывает Entries.Reset()
401 Вызывает AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
402 Перебор — for (const FString& AllowEntry : Entries)
404   Если (FPermissionListOwners* Owners = AllowTree.Find(AllowEntry))
406     Вызывает Owners->Remove(OwnerName)
407     Если (Owners->Num() == 0)
409       Вызывает AllowTree.Remove(AllowEntry)
410       Записывает в bFilterChanged значение true
415 Обновляет bFilterChanged операцией |= с (DenyListAll.Remove(OwnerName) > 0)
418 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
419 Обновляет bFilterChanged операцией |= с RemoveEnablePathFilterDelegate(OwnerName)
422 Если (bFilterChanged && !bSuppressOnFilterChanged)
424   Вызывает OnFilterChanged().Broadcast()
427 Возвращает bFilterChanged
```

<a id="sym-1200210"></a>

## FPathPermissionList::UnregisterOwners

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 430 · function

```
bool FPathPermissionList::UnregisterOwners(const TArray<FName> & OwnerNames)
```

AST · строки 430–448

```
432 Объявляет — bool bFilterChanged = false;
434 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
436 Перебор — for (const FName& OwnerName : OwnerNames)
438   Обновляет bFilterChanged операцией |= с UnregisterOwner(OwnerName)
442 Если (bFilterChanged && !bSuppressOnFilterChanged)
444   Вызывает OnFilterChanged().Broadcast()
447 Возвращает bFilterChanged
```

<a id="sym-1200211"></a>

## FPathPermissionList::Append

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 450 · function

```
bool FPathPermissionList::Append(const FPathPermissionList & Other)
```

AST · строки 450–494

```
452 Вызывает ensureAlwaysMsgf(ListType == Other.ListType, TEXT("Trying to combine PathPermissionLists of different types"))
454 Объявляет — bool bFilterChanged = false;
456 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
458 Объявляет — TArray<FString> Entries;
459 Вызывает Other.DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
462 Перебор — for (const FString& DenyEntry : Entries)
464   Перебор — for (FName OwnerName : *Other.DenyTree.Find(DenyEntry))
466     Обновляет bFilterChanged операцией |= с AddDenyListItem(OwnerName, DenyEntry)
470 Вызывает Entries.Reset()
471 Вызывает Other.AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
474 Перебор — for (const FString& AllowEntry : Entries)
476   Перебор — for (const auto& OwnerName : *Other.AllowTree.Find(AllowEntry))
478     Обновляет bFilterChanged операцией |= с AddAllowListItem(OwnerName, AllowEntry)
482 Перебор — for (FName OwnerName : Other.DenyListAll)
484   Обновляет bFilterChanged операцией |= с AddDenyListAll(OwnerName)
488 Если (bFilterChanged && !bSuppressOnFilterChanged)
490   Вызывает OnFilterChanged().Broadcast()
493 Возвращает bFilterChanged
```

<a id="sym-1200212"></a>

## FPathPermissionList::CombinePathFilters

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 496 · function

```
FPathPermissionList FPathPermissionList::CombinePathFilters(const FPathPermissionList & OtherFilter) const
```

AST · строки 496–565

```
498 Объявляет — FPathPermissionList Result;
500 Вызывает Result.DenyListAll.Append(DenyListAll)
501 Вызывает Result.DenyListAll.Append(OtherFilter.DenyListAll)
503 Объявляет — TArray<FString> Entries;
504 Вызывает DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
505 Перебор — for (const FString& DenyEntry : Entries)
507   Перебор — for (FName OwnerName : *DenyTree.Find(DenyEntry))
509     Вызывает Result.AddDenyListItem(OwnerName, DenyEntry)
513 Вызывает Entries.Reset()
514 Вызывает OtherFilter.DenyTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
517 Перебор — for (const FString& DenyEntry : Entries)
519   Перебор — for (const FName& OwnerName : *OtherFilter.DenyTree.Find(DenyEntry))
521     Вызывает Result.AddDenyListItem(OwnerName, DenyEntry)
525 Если (!AllowTree.IsEmpty() || !OtherFilter.AllowTree.IsEmpty())
527   Вызывает Entries.Reset()
528   Вызывает AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
531   Перебор — for (const FString& AllowEntry : Entries)
533     Если (OtherFilter.PassesStartsWithFilter(AllowEntry, true))
535       Перебор — for (const FName& OwnerName : *AllowTree.Find(AllowEntry))
537         Вызывает Result.AddAllowListItem(OwnerName, AllowEntry)
542   Вызывает Entries.Reset()
543   Вызывает OtherFilter.AllowTree.TryGetChildren({}, Entries, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
546   Перебор — for (const FString& AllowEntry : Entries)
548     Если (PassesStartsWithFilter(AllowEntry, true))
550       Перебор — for (const FName& OwnerName : *OtherFilter.AllowTree.Find(AllowEntry))
552         Вызывает Result.AddAllowListItem(OwnerName, AllowEntry)
558   Если (Result.AllowTree.IsEmpty())
560     Вызывает Result.AddDenyListAll(NAME_None)
564 Возвращает Result
```

<a id="sym-1200213"></a>

## FPathPermissionList::UnregisterOwnersAndAppend

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 567 · function

```
bool FPathPermissionList::UnregisterOwnersAndAppend(const TArray<FName> & OwnerNamesToRemove,const FPathPermissionList & FiltersToAdd)
```

AST · строки 567–583

```
569 Объявляет — bool bFilterChanged = false;
571 Объявляет — TGuardValue<bool> Guard(bSuppressOnFilterChanged, true);
573 Обновляет bFilterChanged операцией |= с UnregisterOwners(OwnerNamesToRemove)
574 Обновляет bFilterChanged операцией |= с Append(FiltersToAdd)
577 Если (bFilterChanged && !bSuppressOnFilterChanged)
579   Вызывает OnFilterChanged().Broadcast()
582 Возвращает bFilterChanged
```

<a id="sym-1200214"></a>

## IsClassPathNameOrNone

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 586 · function

```
bool IsClassPathNameOrNone(const FStringView Item)
```

AST · строки 586–589

```
588 Возвращает !Item.Len() || Item[0] == '/' || Item == TEXTVIEW("None")
```

<a id="sym-1200215"></a>

## FPathPermissionList::VerifyItemMatchesListType

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 591 · function

```
void FPathPermissionList::VerifyItemMatchesListType(const FStringView Item) const
```

AST · строки 591–598

```
593 Если (ListType == EPathPermissionListType::ClassPaths)
596   Вызывает ensureAlwaysMsgf(IsClassPathNameOrNone(Item), TEXT("Short class name \"%.*s\" provided for PathPermissionList representing class paths"), Item.Len(), Item.GetData())
```

<a id="sym-1200216"></a>

## FPathPermissionList::ToString

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 600 · function

```
FString FPathPermissionList::ToString() const
```

AST · строки 600–664

```
602 Объявляет — TStringBuilder<4096> StringBuilder;
604 Объявляет — auto SortAndAppendOwners = [&StringBuilder](FPermissionListOwners Owners) { Owners.Sort(FNameLexicalLess()); StringBuilder.AppendChar(TCHAR('(')); bool bFirst = true; for (FName Owner : Owners) { if (bFirst) { bFirst = false; } else { StringBuilder.Append(TEXT(", ")); } StringBuilder.Append(Owner.ToString()); } StringBuilder.AppendChar(TCHAR(')')); };
624 Если (!DenyListAll.IsEmpty())
626   Вызывает StringBuilder.Append(TEXT("Deny All "))
627   Вызывает SortAndAppendOwners(DenyListAll)
628   Вызывает StringBuilder.Append(TEXT("\n"))
628   Операция — ;
631 Объявляет — auto AppendList = [&StringBuilder, &SortAndAppendOwners](const TDirectoryTree<FPermissionListOwners>& Tree) { TArray<FString> AllPaths; Tree.TryGetChildren({}, AllPaths, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent); Algo::Sort(AllPaths); for (const FString& Path : AllPaths) { StringBuilder.AppendChar(TCHAR('\t')); StringBuilder.AppendChar(TCHAR('"')); StringBuilder.Append(Path); StringBuilder.AppendChar(TCHAR('"')); StringBuilder.AppendChar(TCHAR(' ')); if (const FPermissionListOwners* List = Tree.Find(Path)) { SortAndAppendOwners(*List); } StringBuilder.AppendChar(TCHAR('\n')); } };
651 Если (!DenyTree.IsEmpty())
653   Вызывает StringBuilder.Append(TEXT("Deny List\n"))
654   Вызывает AppendList(DenyTree)
657 Если (!AllowTree.IsEmpty())
659   Вызывает StringBuilder.Append(TEXT("Allow List\n"))
660   Вызывает AppendList(AllowTree)
663 Возвращает FString(StringBuilder)
```

<a id="sym-1200217"></a>

## FPathPermissionList::ToString::__anona3a196780102

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 604 · function

```
FPathPermissionList::ToString::__anona3a196780102(FPermissionListOwners Owners)
```

Лямбда AST · строки 604–622

```
604 Захват лямбды — [&StringBuilder]
605 Вызывает Owners.Sort(FNameLexicalLess())
607 Вызывает StringBuilder.AppendChar(TCHAR('('))
608 Объявляет — bool bFirst = true;
609 Перебор — for (FName Owner : Owners)
611   Если (bFirst)
613     Записывает в bFirst значение false
615   Иначе
617     Вызывает StringBuilder.Append(TEXT(", "))
619   Вызывает StringBuilder.Append(Owner.ToString())
621 Вызывает StringBuilder.AppendChar(TCHAR(')'))
```

<a id="sym-1200218"></a>

## FPathPermissionList::ToString::__anona3a196780202

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 631 · function

```
FPathPermissionList::ToString::__anona3a196780202(const TDirectoryTree<FPermissionListOwners>& Tree)
```

Лямбда AST · строки 631–649

```
631 Захват лямбды — [&StringBuilder, &SortAndAppendOwners]
632 Объявляет — TArray<FString> AllPaths;
633 Вызывает Tree.TryGetChildren({}, AllPaths, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedParent)
634 Вызывает Algo::Sort(AllPaths)
635 Перебор — for (const FString& Path : AllPaths)
637   Вызывает StringBuilder.AppendChar(TCHAR('\t'))
638   Вызывает StringBuilder.AppendChar(TCHAR('"'))
639   Вызывает StringBuilder.Append(Path)
640   Вызывает StringBuilder.AppendChar(TCHAR('"'))
641   Вызывает StringBuilder.AppendChar(TCHAR(' '))
643   Если (const FPermissionListOwners* List = Tree.Find(Path))
645     Вызывает SortAndAppendOwners(*List)
647   Вызывает StringBuilder.AppendChar(TCHAR('\n'))
```

<a id="sym-1200219"></a>

## FPathPermissionList::AddEnablePathFilterDelegate

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 666 · function

```
void FPathPermissionList::AddEnablePathFilterDelegate(FName Owner,FDelegateEnablePathFilter Delegate)
```

AST · строки 666–674

```
668 Вызывает EnablePathFilterDelegates.Add(Owner, Delegate)
670 Если (!bSuppressOnFilterChanged)
672   Вызывает OnFilterChanged().Broadcast()
```

<a id="sym-1200220"></a>

## FPathPermissionList::RemoveEnablePathFilterDelegate

Source/Runtime/Core/Private/Misc/PathPermissionList.cpp, строка 676 · function

```
bool FPathPermissionList::RemoveEnablePathFilterDelegate(FName Owner)
```

AST · строки 676–686

```
678 Объявляет — bool bRemovedDelegate = EnablePathFilterDelegates.Remove(Owner) > 0;
680 Если (bRemovedDelegate && !bSuppressOnFilterChanged)
682   Вызывает OnFilterChanged().Broadcast()
685 Возвращает bRemovedDelegate
```

<a id="sym-1200221"></a>

## UE4PathViews_Private::IsSlashOrBackslash

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 26 · function

```
bool UE4PathViews_Private::IsSlashOrBackslash(TCHAR C)
```

AST · строки 26–26

```
26 Возвращает C == TEXT('/') || C == TEXT('\\')
```

<a id="sym-1200222"></a>

## UE4PathViews_Private::IsNotSlashOrBackslash

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 27 · function

```
bool UE4PathViews_Private::IsNotSlashOrBackslash(TCHAR C)
```

AST · строки 27–27

```
27 Возвращает C != TEXT('/') && C != TEXT('\\')
```

<a id="sym-1200223"></a>

## UE4PathViews_Private::IsSlashOrBackslashOrPeriod

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 29 · function

```
bool UE4PathViews_Private::IsSlashOrBackslashOrPeriod(TCHAR C)
```

AST · строки 29–29

```
29 Возвращает C == TEXT('/') || C == TEXT('\\') || C == TEXT('.')
```

<a id="sym-1200224"></a>

## UE4PathViews_Private::StringEqualsIgnoreCaseIgnoreSeparator

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 31 · function

```
bool UE4PathViews_Private::StringEqualsIgnoreCaseIgnoreSeparator(FStringView A,FStringView B)
```

AST · строки 31–60

```
33 Если (A.Len() != B.Len())
35   Возвращает false
37 Объявляет — const TCHAR* AData = A.GetData();
38 Объявляет — const TCHAR* AEnd = AData + A.Len();
39 Объявляет — const TCHAR* BData = B.GetData();
40 Цикл — for (; AData < AEnd; ++AData, ++BData)
42   Объявляет — TCHAR AChar = FChar::ToUpper(*AData);
43   Объявляет — TCHAR BChar = FChar::ToUpper(*BData);
44   Если (IsSlashOrBackslash(AChar))
46     Если (!IsSlashOrBackslash(BChar))
48       Возвращает false
51   Иначе
53     Если (AChar != BChar)
55       Возвращает false
59 Возвращает true
```

<a id="sym-1200225"></a>

## UE4PathViews_Private::StringLessIgnoreCaseIgnoreSeparator

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 62 · function

```
bool UE4PathViews_Private::StringLessIgnoreCaseIgnoreSeparator(FStringView A,FStringView B)
```

AST · строки 62–97

```
64 Объявляет — const TCHAR* AData = A.GetData();
65 Объявляет — const TCHAR* AEnd = AData + A.Len();
66 Объявляет — const TCHAR* BData = B.GetData();
67 Объявляет — const TCHAR* BEnd = BData + B.Len();
68 Цикл — for (; AData < AEnd && BData < BEnd; ++AData, ++BData)
70   Объявляет — TCHAR AChar = FChar::ToUpper(*AData);
71   Объявляет — TCHAR BChar = FChar::ToUpper(*BData);
72   Если (IsSlashOrBackslash(AChar))
74     Если (!IsSlashOrBackslash(BChar))
76       Возвращает true
79   Иначе
79     Если (IsSlashOrBackslash(BChar))
81       Возвращает false
83     Иначе
85       Если (AChar != BChar)
87         Возвращает AChar < BChar
91 Если (BData < BEnd)
94   Возвращает true
96 Возвращает false
```

<a id="sym-1200226"></a>

## FPathViews::GetCleanFilename

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 100 · function

```
FStringView FPathViews::GetCleanFilename(const FStringView & InPath)
```

AST · строки 100–107

```
102 Если (const TCHAR* StartPos = Algo::FindLastByPredicate(InPath, UE4PathViews_Private::IsSlashOrBackslash))
104   Возвращает InPath.RightChop(UE_PTRDIFF_TO_INT32(StartPos - InPath.GetData() + 1))
106 Возвращает InPath
```

<a id="sym-1200227"></a>

## FPathViews::GetBaseFilename

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 109 · function

```
FStringView FPathViews::GetBaseFilename(const FStringView & InPath)
```

AST · строки 109–113

```
111 Объявляет — const FStringView CleanPath = GetCleanFilename(InPath);
112 Возвращает CleanPath.LeftChop(GetExtension(CleanPath, /*bIncludeDot*/ true).Len())
```

<a id="sym-1200228"></a>

## FPathViews::GetBaseFilenameWithPath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 115 · function

```
FStringView FPathViews::GetBaseFilenameWithPath(const FStringView & InPath)
```

AST · строки 115–118

```
117 Возвращает InPath.LeftChop(GetExtension(InPath, /*bIncludeDot*/ true).Len())
```

<a id="sym-1200229"></a>

## FPathViews::GetPath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 120 · function

```
FStringView FPathViews::GetPath(const FStringView & InPath)
```

AST · строки 120–127

```
122 Если (const TCHAR* EndPos = Algo::FindLastByPredicate(InPath, UE4PathViews_Private::IsSlashOrBackslash))
124   Возвращает InPath.Left(UE_PTRDIFF_TO_INT32(EndPos - InPath.GetData()))
126 Возвращает FStringView()
```

<a id="sym-1200230"></a>

## FPathViews::GetExtension

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 129 · function

```
FStringView FPathViews::GetExtension(const FStringView & InPath,UE::Paths::EFlags Flags)
```

AST · строки 129–143

```
131 Объявляет — using namespace UE::Paths;
133 Объявляет — FStringView CleanFilename = GetCleanFilename(InPath);
134 Объявляет — const TCHAR* Dot = !EnumHasAnyFlags(Flags, EFlags::AllowCompoundExtension) ? Algo::FindLast(CleanFilename, TEXT('.')) : Algo::Find(CleanFilename, TEXT('.'));
137 Если (Dot)
139   Объявляет — const TCHAR* Extension = EnumHasAnyFlags(Flags, EFlags::IncludeDot) ? Dot : Dot + 1;
140   Возвращает FStringView(Extension, UE_PTRDIFF_TO_INT32(InPath.GetData() + InPath.Len() - Extension))
142 Возвращает FStringView()
```

<a id="sym-1200231"></a>

## FPathViews::GetExtension

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 145 · function

```
FStringView FPathViews::GetExtension(const FStringView & InPath,bool bIncludeDot)
```

AST · строки 145–149

```
147 Объявляет — using namespace UE::Paths;
148 Возвращает GetExtension(InPath, bIncludeDot ? EFlags::IncludeDot : EFlags::None)
```

<a id="sym-1200232"></a>

## FPathViews::GetPathLeaf

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 151 · function

```
FStringView FPathViews::GetPathLeaf(const FStringView & InPath)
```

AST · строки 151–159

```
153 Если (const TCHAR* EndPos = Algo::FindLastByPredicate(InPath, UE4PathViews_Private::IsNotSlashOrBackslash))
155   Операция — ++EndPos
156   Возвращает GetCleanFilename(InPath.Left(UE_PTRDIFF_TO_INT32(EndPos - InPath.GetData())))
158 Возвращает FStringView()
```

<a id="sym-1200233"></a>

## FPathViews::HasRedundantTerminatingSeparator

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 161 · function

```
bool FPathViews::HasRedundantTerminatingSeparator(FStringView A)
```

AST · строки 161–210

```
163 Объявляет — using namespace UE4PathViews_Private;
165 Если (A.Len() <= 2)
167   Если (A.Len() <= 1)
170     Возвращает false
172   Иначе
172     Если (!IsSlashOrBackslash(A[1]))
175       Возвращает false
177     Иначе
177       Если (IsSlashOrBackslash(A[0]))
180         Возвращает false
182       Иначе
182         Если (A[0] == ':')
185           Возвращает false
187         Иначе
190           Возвращает true
193 Иначе
193   Если (!IsSlashOrBackslash(A[A.Len() - 1]))
196     Возвращает false
198   Иначе
198     Если (A[A.Len() - 2] == ':')
203       Возвращает false
205     Иначе
208       Возвращает true
```

<a id="sym-1200234"></a>

## FPathViews::IsPathLeaf

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 212 · function

```
bool FPathViews::IsPathLeaf(FStringView InPath)
```

AST · строки 212–230

```
214 Объявляет — using namespace UE4PathViews_Private;
216 Объявляет — const TCHAR* FirstSlash = Algo::FindByPredicate(InPath, IsSlashOrBackslash);
217 Если (FirstSlash == nullptr)
219   Возвращает true
221 Если (Algo::FindByPredicate(InPath.RightChop(UE_PTRDIFF_TO_INT32(FirstSlash - InPath.GetData())), IsNotSlashOrBackslash) == nullptr)
226   Возвращает true
228 Возвращает false
```

<a id="sym-1200235"></a>

## FPathViews::IterateComponents

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 232 · function

```
void FPathViews::IterateComponents(FStringView InPath,TFunctionRef<void (FStringView)> ComponentVisitor)
```

Передаёт управление UE::String::ParseTokensMultiple с аргументами InPath, { '/', '\\' }, ComponentVisitor. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает UE::String::ParseTokensMultiple(InPath, { '/', '\\' }, ComponentVisitor)
```

<a id="sym-1200236"></a>

## FPathViews::IterateAncestors

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 237 · function

```
void FPathViews::IterateAncestors(FStringView InPath,TFunctionRef<bool (FStringView)> AncestorVisitor)
```

AST · строки 237–284

```
239 Объявляет — constexpr const FAsciiSet Separators("\\/");
240 Объявляет — constexpr const FAsciiSet NonSeparators(~Separators);
244 Объявляет — FStringView Root;
245 Объявляет — FStringView Remainder;
246 Вызывает FPathViews::SplitVolumeSpecifier(InPath, Root, Remainder)
247 Если (Root.Len() > 0 && Root[Root.Len() - 1] == ':' && Remainder.Len() > 0 && Separators.Contains(Remainder[0]))
250   Записывает в Root значение { Root.GetData(), Root.Len() + 1 }
252 Иначе
252   Если (Root.Len() == 0 && InPath.Len() > 0 && Separators.Contains(InPath[0]))
255     Записывает в Root значение { InPath.GetData(), 1 }
258 Тело цикла — do
261   Записывает в InPath значение FAsciiSet::TrimSuffixWith(InPath, Separators)
265   Если (InPath.GetData() + InPath.Len() <= Root.GetData() + Root.Len())
267     Выходит из ближайшего цикла или switch — break;
270   Если (!AncestorVisitor(InPath))
272     Завершает вызов без значения
276   Записывает в InPath значение FAsciiSet::TrimSuffixWithout(InPath, Separators)
258 Условие продолжения — (!InPath.IsEmpty())
280 Если (!Root.IsEmpty())
282   Вызывает AncestorVisitor(Root)
```

<a id="sym-1200237"></a>

## FPathViews::Split

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 286 · function

```
void FPathViews::Split(const FStringView & InPath,FStringView & OutPath,FStringView & OutName,FStringView & OutExt)
```

AST · строки 286–304

```
288 Объявляет — const FStringView CleanName = GetCleanFilename(InPath);
289 Объявляет — const TCHAR* DotPos = Algo::FindLast(CleanName, TEXT('.'));
290 Объявляет — const int32 NameLen = DotPos ? UE_PTRDIFF_TO_INT32(DotPos - CleanName.GetData()) : CleanName.Len();
291 Записывает в OutPath значение InPath.LeftChop(CleanName.Len() + 1)
294 Если (DotPos && CleanName == TEXTVIEW(".."))
296   Записывает в OutName значение CleanName
297   Вызывает OutExt.Reset()
299 Иначе
301   Записывает в OutName значение CleanName.Left(NameLen)
302   Записывает в OutExt значение CleanName.RightChop(NameLen + 1)
```

<a id="sym-1200238"></a>

## FPathViews::ChangeExtension

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 306 · function

```
FString FPathViews::ChangeExtension(const FStringView & InPath,const FStringView & InNewExtension)
```

AST · строки 306–336

```
309 Объявляет — const TCHAR* PathEndPos = Algo::FindLastByPredicate(InPath, UE4PathViews_Private::IsSlashOrBackslashOrPeriod);
310 Если (PathEndPos != nullptr && *PathEndPos == TEXT('.'))
312   Объявляет — const int32 Pos = UE_PTRDIFF_TO_INT32(PathEndPos - InPath.GetData());
313   Объявляет — const FStringView FileWithoutExtension = InPath.Left(Pos);
315   Если (!InNewExtension.IsEmpty() && !InNewExtension.StartsWith(TEXT('.')))
318     Объявляет — FString Result(FileWithoutExtension, InNewExtension.Len() + 1);
319     Обновляет Result операцией += с '.'
320     Обновляет Result операцией += с InNewExtension
322     Возвращает Result
324   Иначе
326     Объявляет — FString Result(FileWithoutExtension, InNewExtension.Len());
327     Обновляет Result операцией += с InNewExtension
329     Возвращает Result
332 Иначе
334   Возвращает FString(InPath)
```

<a id="sym-1200239"></a>

## FPathViews::SetExtension

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 338 · function

```
FString FPathViews::SetExtension(const FStringView & InPath,const FStringView & InNewExtension)
```

AST · строки 338–365

```
340 Объявляет — int32 Pos = INDEX_NONE;
341 Объявляет — const TCHAR* PathEndPos = Algo::FindLastByPredicate(InPath, UE4PathViews_Private::IsSlashOrBackslashOrPeriod);
342 Если (PathEndPos != nullptr && *PathEndPos == TEXT('.'))
344   Записывает в Pos значение UE_PTRDIFF_TO_INT32(PathEndPos - InPath.GetData())
347 Объявляет — const FStringView FileWithoutExtension = Pos == INDEX_NONE ? InPath : InPath.Left(Pos);
349 Если (!InNewExtension.IsEmpty() && !InNewExtension.StartsWith(TEXT('.')))
352   Объявляет — FString Result(FileWithoutExtension, InNewExtension.Len() + 1);
353   Обновляет Result операцией += с TEXT('.')
354   Обновляет Result операцией += с InNewExtension
356   Возвращает Result
358 Иначе
360   Объявляет — FString Result(FileWithoutExtension, InNewExtension.Len());
361   Обновляет Result операцией += с InNewExtension
363   Возвращает Result
```

<a id="sym-1200240"></a>

## FPathViews::IsSeparator

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 367 · function

```
bool FPathViews::IsSeparator(TCHAR c)
```

Возвращает результат UE4PathViews_Private::IsSlashOrBackslash с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает UE4PathViews_Private::IsSlashOrBackslash(c)
```

<a id="sym-1200241"></a>

## FPathViews::Equals

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 372 · function

```
bool FPathViews::Equals(FStringView A,FStringView B)
```

AST · строки 372–385

```
374 Объявляет — using namespace UE4PathViews_Private;
376 Цикл с условием — while (HasRedundantTerminatingSeparator(A))
378   Вызывает A.LeftChopInline(1)
380 Цикл с условием — while (HasRedundantTerminatingSeparator(B))
382   Вызывает B.LeftChopInline(1)
384 Возвращает StringEqualsIgnoreCaseIgnoreSeparator(A, B)
```

<a id="sym-1200242"></a>

## FPathViews::Less

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 387 · function

```
bool FPathViews::Less(FStringView A,FStringView B)
```

AST · строки 387–400

```
389 Объявляет — using namespace UE4PathViews_Private;
391 Цикл с условием — while (HasRedundantTerminatingSeparator(A))
393   Вызывает A.LeftChopInline(1)
395 Цикл с условием — while (HasRedundantTerminatingSeparator(B))
397   Вызывает B.LeftChopInline(1)
399 Возвращает StringLessIgnoreCaseIgnoreSeparator(A, B)
```

<a id="sym-1200243"></a>

## FPathViews::TryMakeChildPathRelativeTo

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 402 · function

```
bool FPathViews::TryMakeChildPathRelativeTo(FStringView Child,FStringView Parent,FStringView & OutRelPath)
```

AST · строки 402–475

```
404 Объявляет — using namespace UE4PathViews_Private;
406 Цикл с условием — while (HasRedundantTerminatingSeparator(Parent))
408   Вызывает Parent.LeftChopInline(1)
411 Если (Parent.Len() == 0)
414   Вызывает OutRelPath.Reset()
415   Возвращает false
417 Если (Child.Len() < Parent.Len())
420   Вызывает OutRelPath.Reset()
421   Возвращает false
424 Вызывает check(Child.Len() > 0 && Parent.Len() > 0)
426 Если (!StringEqualsIgnoreCaseIgnoreSeparator(Parent, Child.SubStr(0, Parent.Len())))
429   Вызывает OutRelPath.Reset()
430   Возвращает false
432 Если (Child.Len() == Parent.Len())
435   Вызывает OutRelPath.Reset()
436   Возвращает true
439 Вызывает check(Child.Len() >= Parent.Len() + 1)
441 Если (IsSlashOrBackslash(Parent[Parent.Len() - 1]))
444   Если (Parent.Len() == 1 && IsSlashOrBackslash(Child[1]))
447     Вызывает OutRelPath.Reset()
448     Возвращает false
451   Записывает в OutRelPath значение Child.RightChop(Parent.Len())
453 Иначе
455   Если (!IsSlashOrBackslash(Child[Parent.Len()]))
459     Вызывает OutRelPath.Reset()
460     Возвращает false
466   Записывает в OutRelPath значение Child.RightChop(Parent.Len() + 1)
470 Цикл с условием — while (OutRelPath.Len() > 0 && IsSlashOrBackslash(OutRelPath[0]))
472   Вызывает OutRelPath.RightChopInline(1)
474 Возвращает true
```

<a id="sym-1200244"></a>

## FPathViews::IsParentPathOf

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 477 · function

```
bool FPathViews::IsParentPathOf(FStringView Parent,FStringView Child)
```

AST · строки 477–481

```
479 Объявляет — FStringView RelPath;
480 Возвращает TryMakeChildPathRelativeTo(Child, Parent, RelPath)
```

<a id="sym-1200245"></a>

## FPathViews::IsRelativePath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 483 · function

```
bool FPathViews::IsRelativePath(FStringView InPath)
```

AST · строки 483–511

```
485 Объявляет — using namespace UE4PathViews_Private;
487 Если (const TCHAR* EndPos = Algo::FindByPredicate(InPath, IsSlashOrBackslash))
489   Объявляет — const int32 FirstLen = UE_PTRDIFF_TO_INT32(EndPos - InPath.GetData());
490   Если (FirstLen == 0)
493     Возвращает false
495   Иначе
495     Если (InPath[FirstLen - 1] == TEXT(':'))
498       Возвращает false
500     Иначе
503       Возвращает true
506 Иначе
509   Возвращает true
```

<a id="sym-1200246"></a>

## NormalizeAndCollapseDirectories

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 513 · function

```
void NormalizeAndCollapseDirectories(FStringBuilderBase & InOutPath)
```

AST · строки 513–525

```
515 Вызывает FPathViews::NormalizeFilename(InOutPath)
516 Вызывает FPathViews::CollapseRelativeDirectories(InOutPath)
518 Если (InOutPath.Len() == 0)
523   Операция — InOutPath << '/'
```

<a id="sym-1200247"></a>

## FPathViews::ToAbsolutePathInline

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 527 · function

```
void FPathViews::ToAbsolutePathInline(FStringView BasePath,FStringBuilderBase & InOutPath)
```

AST · строки 527–546

```
529 Вызывает check(BasePath.Len() > 0)
531 Если (IsRelativePath(InOutPath))
533   Если (BasePath.EndsWith(TEXT('/')) || BasePath.EndsWith(TEXT('\\')))
535     Вызывает InOutPath.Prepend(BasePath)
537   Иначе
539     Объявляет — TStringBuilder<128> BaseWithSlash;
540     Операция — BaseWithSlash << BasePath << '/'
541     Вызывает InOutPath.Prepend(BaseWithSlash)
545 Вызывает NormalizeAndCollapseDirectories(InOutPath)
```

<a id="sym-1200248"></a>

## FPathViews::ToAbsolutePathInline

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 548 · function

```
void FPathViews::ToAbsolutePathInline(FStringBuilderBase & InOutPath)
```

AST · строки 548–551

```
550 Вызывает ToAbsolutePathInline(FStringView(FPlatformProcess::BaseDir()), InOutPath)
```

<a id="sym-1200249"></a>

## FPathViews::ToAbsolutePath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 553 · function

```
void FPathViews::ToAbsolutePath(FStringView BasePath,FStringView InPath,FStringBuilderBase & OutPath)
```

AST · строки 553–573

```
555 Если (int32 OriginalLen = OutPath.Len())
558   Объявляет — TStringBuilder<256> AbsolutePath;
559   Вызывает ToAbsolutePath(BasePath, InPath, AbsolutePath)
560   Вызывает OutPath.Append(AbsolutePath)
562 Иначе
564   Если (IsRelativePath(InPath))
566     Операция — OutPath << BasePath
569   Вызывает FPathViews::Append(OutPath, InPath)
571   Вызывает NormalizeAndCollapseDirectories(OutPath)
```

<a id="sym-1200250"></a>

## FPathViews::ToAbsolutePath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 575 · function

```
void FPathViews::ToAbsolutePath(FStringView InPath,FStringBuilderBase & OutPath)
```

AST · строки 575–578

```
577 Вызывает ToAbsolutePath(FStringView(FPlatformProcess::BaseDir()), InPath, OutPath)
```

<a id="sym-1200251"></a>

## FPathViews::NormalizeFilename

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 580 · function

```
void FPathViews::NormalizeFilename(FStringBuilderBase & InOutPath)
```

AST · строки 580–584

```
582 Вызывает Algo::Replace(MakeArrayView(InOutPath), TEXT('\\'), TEXT('/'))
583 Вызывает FPlatformMisc::NormalizePath(InOutPath)
```

<a id="sym-1200252"></a>

## FPathViews::NormalizeDirectoryName

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 586 · function

```
void FPathViews::NormalizeDirectoryName(FStringBuilderBase & InOutPath)
```

AST · строки 586–591

```
588 Вызывает Algo::Replace(MakeArrayView(InOutPath), TEXT('\\'), TEXT('/'))
589 Вызывает InOutPath.RemoveSuffix(HasRedundantTerminatingSeparator(InOutPath.ToView()) ? 1 : 0)
590 Вызывает FPlatformMisc::NormalizePath(InOutPath)
```

<a id="sym-1200253"></a>

## FindNext

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 593 · function

```
int32 FindNext(FStringView View,int32 FromIdx,FStringView Search)
```

AST · строки 593–597

```
595 Объявляет — int32 RelativeIdx = UE::String::FindFirst(View.RightChop(FromIdx), Search);
596 Возвращает RelativeIdx == INDEX_NONE ? INDEX_NONE : RelativeIdx + FromIdx
```

<a id="sym-1200254"></a>

## Contains

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 599 · function

```
bool Contains(FStringView Str,TCHAR Char)
```

AST · строки 599–603

```
601 Объявляет — int32 Dummy;
602 Возвращает Str.FindChar(Char, Dummy)
```

<a id="sym-1200255"></a>

## RemoveAll

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 605 · function

```
void RemoveAll(FStringBuilderBase & String,FStringView Substring)
```

AST · строки 605–619

```
607 Объявляет — int32 Pos = String.Len();
608 Цикл с условием — while (true)
610   Записывает в Pos значение UE::String::FindLast(String.ToView().Left(Pos), Substring)
612   Если (Pos == INDEX_NONE)
614     Выходит из ближайшего цикла или switch — break;
617   Вызывает String.RemoveAt(Pos, Substring.Len())
```

<a id="sym-1200256"></a>

## UE4PathViews_Private::CollapseRemoveAt

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 624 · function

```
void UE4PathViews_Private::CollapseRemoveAt(FStringBuilderBase & Builder,int32 Index,int32 Count)
```

Передаёт управление Builder.RemoveAt с аргументами Index, Count. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает Builder.RemoveAt(Index, Count)
```

<a id="sym-1200257"></a>

## UE4PathViews_Private::CollapseRemoveAt

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 629 · function

```
void UE4PathViews_Private::CollapseRemoveAt(FString & String,int32 Index,int32 Count)
```

Передаёт управление String.RemoveAt с аргументами Index, Count, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает String.RemoveAt(Index, Count, EAllowShrinking::No)
```

<a id="sym-1200258"></a>

## UE4PathViews_Private::CollapseRelativeDirectoriesImplTemplate

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 635 · function

```
void UE4PathViews_Private::CollapseRelativeDirectoriesImplTemplate(WritableStringType & InOutPath,bool bCollapseAllPossible,bool & bOutAllCollapsed)
```

AST · строки 635–829

```
638 Объявляет — constexpr FStringView DotDot(TEXTVIEW(".."));
639 Объявляет — constexpr FStringView SlashDot(TEXTVIEW("/."));
640 Объявляет — constexpr FStringView DotSlash(TEXTVIEW("./"));
641 Объявляет — constexpr FStringView SlashDotDot(TEXTVIEW("/.."));
643 Записывает в bOutAllCollapsed значение true
644 Объявляет — int32 StartOfCollapsibleDirs = 0;
647 Объявляет — FStringView Path = FStringView(InOutPath);
648 Объявляет — int32 FirstSlashOrColonIndex = UE::String::FindFirstOfAnyChar(Path, { ':', '/' });
649 Если (FirstSlashOrColonIndex != INDEX_NONE && Path[FirstSlashOrColonIndex] == ':')
651   Записывает в StartOfCollapsibleDirs значение FirstSlashOrColonIndex + 1
656 Объявляет — FStringView PathAfterColon = Path.RightChop(StartOfCollapsibleDirs);
657 Если (PathAfterColon.StartsWith(DotSlash, ESearchCase::CaseSensitive))
659   Вызывает CollapseRemoveAt(InOutPath, StartOfCollapsibleDirs, DotSlash.Len())
662 Иначе
662   Если (PathAfterColon == SlashDot)
664     Обновляет StartOfCollapsibleDirs операцией += с SlashDot.Len()
667 Объявляет — int32 NextScanIndex = StartOfCollapsibleDirs;
669 Цикл — for (;;)
671   Записывает в Path значение FStringView(InOutPath)
673   Если (NextScanIndex == Path.Len())
675     Выходит из ближайшего цикла или switch — break;
680   Если (NextScanIndex == StartOfCollapsibleDirs)
682     Объявляет — FStringView CollapsibleText = Path.RightChop(StartOfCollapsibleDirs);
683     Если (CollapsibleText.StartsWith(DotDot, ESearchCase::CaseSensitive) && // But don't mark that we could not convert it if it is a directory name that starts with ..,
				// such as "..whodoesthis/".
				(CollapsibleText.Len() == DotDot.Len() || CollapsibleText[DotDot.Len()] == '/'))
688       Обновляет StartOfCollapsibleDirs операцией += с DotDot.Len()
689       Записывает в bOutAllCollapsed значение false
690       Если (!bCollapseAllPossible)
692         Завершает вызов без значения
694       Переходит к следующей итерации — continue;
699   Объявляет — FStringView ScanText = Path.RightChop(NextScanIndex);
700   Объявляет — int32 Index = UE::String::FindFirst(ScanText, SlashDot, ESearchCase::CaseSensitive);
701   Если (Index == INDEX_NONE)
703     Выходит из ближайшего цикла или switch — break;
705   Обновляет Index операцией += с NextScanIndex
708   Если (Index + SlashDot.Len() == Path.Len() || Path[Index + SlashDot.Len()] == '/')
710     Вызывает CollapseRemoveAt(InOutPath, Index, SlashDot.Len())
711     Переходит к следующей итерации — continue;
715   Если (Path[Index + SlashDot.Len()] != '.')
717     Записывает в NextScanIndex значение Index + SlashDot.Len() + 1
718     Переходит к следующей итерации — continue;
722   Если (Index + SlashDotDot.Len() < Path.Len() && Path[Index + SlashDotDot.Len()] != '/')
724     Записывает в NextScanIndex значение Index + SlashDotDot.Len() + 1
725     Переходит к следующей итерации — continue;
731   Если (Index == StartOfCollapsibleDirs)
733     Записывает в StartOfCollapsibleDirs значение Index + SlashDotDot.Len()
734     Записывает в NextScanIndex значение StartOfCollapsibleDirs
735     Записывает в bOutAllCollapsed значение false
736     Если (!bCollapseAllPossible)
738       Завершает вызов без значения
740     Переходит к следующей итерации — continue;
746   Объявляет — bool bHasLeadingSlash = true;
747   Объявляет — int32 PreviousSeparatorIndex = -1;
748   Объявляет — int32 RemovalStart = 0;
749   Объявляет — FStringView PreviousText = Path.Left(Index);
751   Объявляет — bool bFoundPreviousSeparator = PreviousText.FindLastChar('/', PreviousSeparatorIndex);
753   Если (bFoundPreviousSeparator)
762     Если (PreviousSeparatorIndex == Index - 1)
765       Цикл с условием — while (PreviousSeparatorIndex > 0 && PreviousText[PreviousSeparatorIndex - 1] == '/')
767         Операция — --PreviousSeparatorIndex
774       Если (PreviousSeparatorIndex == 0)
776         Записывает в bFoundPreviousSeparator значение true
778       Иначе
782         Записывает в PreviousText значение Path.Left(PreviousSeparatorIndex)
783         Записывает в bFoundPreviousSeparator значение PreviousText.FindLastChar('/', PreviousSeparatorIndex)
790   Если (bFoundPreviousSeparator)
792     Записывает в RemovalStart значение PreviousSeparatorIndex
794   Иначе
800     Записывает в RemovalStart значение StartOfCollapsibleDirs
801     Записывает в bHasLeadingSlash значение false
806   Если (RemovalStart < StartOfCollapsibleDirs)
808     Записывает в StartOfCollapsibleDirs значение Index + SlashDotDot.Len()
809     Записывает в NextScanIndex значение StartOfCollapsibleDirs
810     Записывает в bOutAllCollapsed значение false
811     Если (!bCollapseAllPossible)
813       Завершает вызов без значения
815     Переходит к следующей итерации — continue;
820   Объявляет — int32 RemoveLength = Index - RemovalStart + SlashDotDot.Len();
821   Если (!bHasLeadingSlash && RemovalStart + RemoveLength < Path.Len())
824     Операция — ++RemoveLength
826   Вызывает CollapseRemoveAt(InOutPath, RemovalStart, RemoveLength)
827   Записывает в NextScanIndex значение RemovalStart
```

<a id="sym-1200259"></a>

## UE4PathViews_Private::CollapseRelativeDirectoriesImpl

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 831 · function

```
void UE4PathViews_Private::CollapseRelativeDirectoriesImpl(FStringBuilderBase & InOutPath,bool bCollapseAllPossible,bool & bOutAllCollapsed)
```

Передаёт управление CollapseRelativeDirectoriesImplTemplate с аргументами InOutPath, bCollapseAllPossible, bOutAllCollapsed. Сам вызов записан как отдельная инструкция.

AST · строки 831–834

```
833 Вызывает CollapseRelativeDirectoriesImplTemplate(InOutPath, bCollapseAllPossible, bOutAllCollapsed)
```

<a id="sym-1200260"></a>

## UE4PathViews_Private::CollapseRelativeDirectoriesImpl

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 836 · function

```
void UE4PathViews_Private::CollapseRelativeDirectoriesImpl(FString & InOutPath,bool bCollapseAllPossible,bool & bOutAllCollapsed)
```

AST · строки 836–840

```
838 Вызывает CollapseRelativeDirectoriesImplTemplate(InOutPath, bCollapseAllPossible, bOutAllCollapsed)
839 Вызывает InOutPath.TrimToNullTerminator()
```

<a id="sym-1200261"></a>

## FPathViews::CollapseRelativeDirectories

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 844 · function

```
bool FPathViews::CollapseRelativeDirectories(FStringBuilderBase & InOutPath,bool bCollapseAllPossible)
```

AST · строки 844–849

```
846 Объявляет — bool bAllCollapsed;
847 Вызывает UE4PathViews_Private::CollapseRelativeDirectoriesImpl(InOutPath, bCollapseAllPossible, bAllCollapsed)
848 Возвращает bAllCollapsed
```

<a id="sym-1200262"></a>

## FPathViews::RemoveDuplicateSlashes

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 851 · function

```
void FPathViews::RemoveDuplicateSlashes(FStringBuilderBase & InOutPath)
```

AST · строки 851–871

```
853 Объявляет — int32 DoubleSlashIdx = UE::String::FindFirst(InOutPath.ToView(), TEXTVIEW("//"));
854 Если (DoubleSlashIdx == INDEX_NONE)
856   Завершает вызов без значения
859 Объявляет — TCHAR* WriteIt = InOutPath.GetData() + DoubleSlashIdx + 1;
860 Объявляет — TCHAR* ReadIt = WriteIt + 1;
861 Цикл — for (TCHAR* End = InOutPath.GetData() + InOutPath.Len(), LastChar = TEXT('/'); ReadIt != End; LastChar = *ReadIt++)
863   Если ((*ReadIt != TEXT('/')) | (LastChar != TEXT('/')))
865     Записывает в *WriteIt++ значение *ReadIt
869 Записывает в *WriteIt значение TEXT('\0')
870 Вызывает InOutPath.RemoveSuffix(int32(ReadIt - WriteIt))
```

<a id="sym-1200263"></a>

## FPathViews::SplitFirstComponent

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 873 · function

```
void FPathViews::SplitFirstComponent(FStringView InPath,FStringView & OutFirstComponent,FStringView & OutRemainder)
```

AST · строки 873–939

```
875 Объявляет — using namespace UE4PathViews_Private;
877 Если (const TCHAR* EndPos = Algo::FindByPredicate(InPath, IsSlashOrBackslash))
879   Объявляет — const int32 FirstLen = UE_PTRDIFF_TO_INT32(EndPos - InPath.GetData());
880   Если (FirstLen == 0)
883     Если (InPath.Len() == 1)
888       Записывает в OutFirstComponent значение InPath
889       Вызывает OutRemainder.Reset()
891     Иначе
891       Если (IsSlashOrBackslash(InPath[1]))
896         Записывает в OutFirstComponent значение InPath.Left(2)
897         Записывает в OutRemainder значение InPath.RightChop(2)
899       Иначе
904         Записывает в OutFirstComponent значение InPath.Left(1)
905         Записывает в OutRemainder значение InPath.RightChop(1)
908   Иначе
908     Если (InPath[FirstLen - 1] == TEXT(':'))
913       Записывает в OutFirstComponent значение InPath.Left(FirstLen + 1)
914       Записывает в OutRemainder значение InPath.RightChop(FirstLen + 1)
916     Иначе
921       Записывает в OutFirstComponent значение InPath.Left(FirstLen)
922       Записывает в OutRemainder значение InPath.RightChop(FirstLen + 1)
925 Иначе
930   Записывает в OutFirstComponent значение InPath
931   Вызывает OutRemainder.Reset()
935 Цикл с условием — while (OutRemainder.Len() > 0 && IsSlashOrBackslash(OutRemainder[0]))
937   Вызывает OutRemainder.RightChopInline(1)
```

<a id="sym-1200264"></a>

## FPathViews::IsDriveSpecifierWithoutRoot

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 941 · function

```
bool FPathViews::IsDriveSpecifierWithoutRoot(FStringView InPath)
```

AST · строки 941–979

```
943 Объявляет — const int32 PathLen = InPath.Len();
944 Объявляет — const TCHAR* const PathData = InPath.GetData();
945 Цикл — for (int32 Index = 0; Index < PathLen; ++Index)
947   Объявляет — TCHAR C = PathData[Index];
948   Если (UE4PathViews_Private::IsSlashOrBackslash(C))
951     Возвращает false
953   Если (C == ':')
955     Операция — ++Index
956     Если (Index == PathLen)
959       Возвращает true
961     Записывает в C значение PathData[Index]
962     Если (C == ':')
966       Возвращает false
968     Если (UE4PathViews_Private::IsSlashOrBackslash(C))
971       Возвращает false
974     Возвращает true
978 Возвращает false
```

<a id="sym-1200265"></a>

## FPathViews::SplitVolumeSpecifier

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 981 · function

```
void FPathViews::SplitVolumeSpecifier(FStringView InPath,FStringView & OutVolumeSpecifier,FStringView & OutRemainder)
```

AST · строки 981–1098

```
983 Объявляет — const int32 PathLen = InPath.Len();
984 Объявляет — const TCHAR* const PathData = InPath.GetData();
986 Если (PathLen == 0)
988   Вызывает OutVolumeSpecifier.Reset()
989   Вызывает OutRemainder.Reset()
990   Завершает вызов без значения
993 Если (PathData[0] == ':')
995   Записывает в OutVolumeSpecifier значение InPath.Left(1)
996   Если (PathLen == 1)
999     Вызывает OutRemainder.Reset()
1001   Иначе
1004     Записывает в OutRemainder значение InPath.RightChop(1)
1006   Завершает вызов без значения
1009 Если (PathLen == 1)
1012   Вызывает OutVolumeSpecifier.Reset()
1013   Записывает в OutRemainder значение InPath
1014   Завершает вызов без значения
1017 Если (UE4PathViews_Private::IsSlashOrBackslash(PathData[0]))
1019   Если (UE4PathViews_Private::IsSlashOrBackslash(PathData[1]))
1022     Если (PathLen == 2)
1024       Записывает в OutVolumeSpecifier значение InPath
1025       Вызывает OutRemainder.Reset()
1026       Завершает вызов без значения
1030     Объявляет — int32 SlashSlashEnd = 2;
1031     Цикл с условием — while (SlashSlashEnd < PathLen && UE4PathViews_Private::IsSlashOrBackslash(PathData[SlashSlashEnd]))
1033       Операция — ++SlashSlashEnd
1036     Объявляет — const TCHAR* VolumeEnd = Algo::FindByPredicate(FStringView(PathData + SlashSlashEnd, PathLen-SlashSlashEnd), UE4PathViews_Private::IsSlashOrBackslash);
1038     Если (!VolumeEnd)
1041       Записывает в OutVolumeSpecifier значение InPath
1042       Вызывает OutRemainder.Reset()
1043       Завершает вызов без значения
1047     Записывает в OutVolumeSpecifier значение InPath.Left(static_cast<int32>(VolumeEnd - PathData))
1048     Записывает в OutRemainder значение InPath.RightChop(OutVolumeSpecifier.Len())
1049     Завершает вызов без значения
1053   Вызывает OutVolumeSpecifier.Reset()
1054   Записывает в OutRemainder значение InPath
1055   Завершает вызов без значения
1058 Если (PathData[1] == ':')
1061   Записывает в OutVolumeSpecifier значение InPath.Left(2)
1062   Записывает в OutRemainder значение InPath.RightChop(2)
1063   Завершает вызов без значения
1067 Цикл — for (int32 Index = 2; Index < PathLen; ++Index)
1069   Объявляет — TCHAR C = PathData[Index];
1070   Если (UE4PathViews_Private::IsSlashOrBackslash(C))
1073     Вызывает OutVolumeSpecifier.Reset()
1074     Записывает в OutRemainder значение InPath
1075     Завершает вызов без значения
1077   Если (C == ':')
1079     Операция — ++Index
1080     Записывает в OutVolumeSpecifier значение InPath.Left(Index)
1081     Если (Index == PathLen)
1084       Вызывает OutRemainder.Reset()
1086     Иначе
1089       Записывает в OutRemainder значение InPath.RightChop(Index)
1091     Завершает вызов без значения
1096 Вызывает OutVolumeSpecifier.Reset()
1097 Записывает в OutRemainder значение InPath
```

<a id="sym-1200266"></a>

## FPathViews::AppendPath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 1100 · function

```
void FPathViews::AppendPath(FStringBuilderBase & InOutPath,FStringView AppendPath)
```

AST · строки 1100–1120

```
1102 Объявляет — using namespace UE4PathViews_Private;
1104 Если (AppendPath.Len() == 0)
1107 Иначе
1107   Если (IsRelativePath(AppendPath))
1109     Если (InOutPath.Len() > 0 && !IsSlashOrBackslash(InOutPath.LastChar()))
1111       Операция — InOutPath << TEXT('/')
1113     Операция — InOutPath << AppendPath
1115   Иначе
1117     Вызывает InOutPath.Reset()
1118     Операция — InOutPath << AppendPath
```

<a id="sym-1200267"></a>

## FPathViews::GetMountPointNameFromPath

Source/Runtime/Core/Private/Misc/PathViews.cpp, строка 1122 · function

```
FStringView FPathViews::GetMountPointNameFromPath(const FStringView InPath,bool * bOutHadClassesPrefix,bool bInWithoutSlashes)
```

AST · строки 1122–1151

```
1124 Объявляет — FStringView MountPointStringView;
1125 Если (InPath.Len() > 0 && InPath[0] == '/')
1127   Объявляет — int32 SecondForwardSlash = InPath.Len();
1128   Объявляет — int32 WithoutSlashes = bInWithoutSlashes ? 1 : 0;
1129   Если (FStringView(InPath.GetData() + 1, InPath.Len() - 1).FindChar(TEXT('/'), SecondForwardSlash))
1131     Записывает в MountPointStringView значение FStringView(InPath.GetData() + WithoutSlashes, SecondForwardSlash + 1 - WithoutSlashes)
1133   Иначе
1135     Записывает в MountPointStringView значение FStringView(InPath.GetData() + WithoutSlashes, InPath.Len() - WithoutSlashes)
1138   Объявляет — static const FString ClassesPrefix = "Classes_";
1139   Объявляет — const bool bHasClassesPrefix = MountPointStringView.StartsWith(ClassesPrefix);
1140   Если (bHasClassesPrefix)
1142     Вызывает MountPointStringView.RightInline(MountPointStringView.Len() - ClassesPrefix.Len())
1145   Если (bOutHadClassesPrefix)
1147     Записывает в *bOutHadClassesPrefix значение bHasClassesPrefix
1150 Возвращает MountPointStringView
```

<a id="sym-1200268"></a>

## UE4PathViews_Private::CollapseRelativeDirectoriesImpl

Source/Runtime/Core/Private/Misc/PathViewsPrivate.h, строка 13 · prototype

```
void UE4PathViews_Private::CollapseRelativeDirectoriesImpl(FString & InPath,bool bCollapseAllPossible,bool & bOutAllCollapsed)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200260)

<a id="sym-1200269"></a>

## UE4PathViews_Private::CollapseRelativeDirectoriesImpl

Source/Runtime/Core/Private/Misc/PathViewsPrivate.h, строка 14 · prototype

```
void UE4PathViews_Private::CollapseRelativeDirectoriesImpl(FStringBuilderBase & InPath,bool bCollapseAllPossible,bool & bOutAllCollapsed)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200259)

<a id="sym-1200270"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPaths,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1200271"></a>

## UE4Paths_Private::__anon86e0f0660102

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 82 · function

```
UE4Paths_Private::__anon86e0f0660102(auto C)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает C == '/' || C == '\\'
```

<a id="sym-1200272"></a>

## UE4Paths_Private::__anon86e0f0660202

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 83 · function

```
UE4Paths_Private::__anon86e0f0660202(auto C)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает C != '/' && C != '\\'
```

<a id="sym-1200273"></a>

## UE4Paths_Private::GetSavedDirSuffix

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 85 · function

```
FString UE4Paths_Private::GetSavedDirSuffix(const FString & BaseDir,const TCHAR * CommandLineArgument)
```

AST · строки 85–110

```
87 Объявляет — FString Result = BaseDir + TEXT("Saved");
89 Объявляет — FString NonDefaultSavedDirSuffix;
90 Если (FParse::Value(FCommandLine::Get(), CommandLineArgument, NonDefaultSavedDirSuffix))
92   Цикл — for (int32 CharIdx = 0; CharIdx < NonDefaultSavedDirSuffix.Len(); ++CharIdx)
94     Если (!FCString::Strchr(VALID_SAVEDDIRSUFFIX_CHARACTERS, NonDefaultSavedDirSuffix[CharIdx]))
96       Вызывает NonDefaultSavedDirSuffix.RemoveAt(CharIdx, EAllowShrinking::No)
97       Операция — --CharIdx
102 Если (!NonDefaultSavedDirSuffix.IsEmpty())
104   Обновляет Result операцией += с TEXT("_") + NonDefaultSavedDirSuffix
107 Обновляет Result операцией += с TEXT("/")
109 Возвращает Result
```

<a id="sym-1200274"></a>

## UE4Paths_Private::GameSavedDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 112 · function

```
FString UE4Paths_Private::GameSavedDir()
```

AST · строки 112–115

```
114 Возвращает GetSavedDirSuffix(FPaths::ProjectUserDir(), TEXT("-saveddirsuffix="))
```

<a id="sym-1200275"></a>

## UE4Paths_Private::EngineSavedDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 117 · function

```
FString UE4Paths_Private::EngineSavedDir()
```

AST · строки 117–120

```
119 Возвращает GetSavedDirSuffix(FPaths::EngineUserDir(), TEXT("-enginesaveddirsuffix="))
```

<a id="sym-1200276"></a>

## UE4Paths_Private::ConvertRelativePathToFullInternal

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 123 · function

```
FString UE4Paths_Private::ConvertRelativePathToFullInternal(BasePathAsStringOrStringView && BasePath,FString && InPath)
```

AST · строки 123–148

```
125 Объявляет — FString FullyPathed;
126 Если ( FPaths::IsRelative(InPath) )
128   Записывает в FullyPathed значение MoveTempIfPossible(BasePath)
129   Обновляет FullyPathed операцией /= с MoveTemp(InPath)
131 Иначе
133   Записывает в FullyPathed значение MoveTemp(InPath)
136 Вызывает FPaths::NormalizeFilename(FullyPathed)
137 Вызывает FPaths::CollapseRelativeDirectories(FullyPathed)
139 Если (FullyPathed.Len() == 0)
144   Записывает в FullyPathed значение TEXT("/")
147 Возвращает FullyPathed
```

<a id="sym-1200277"></a>

## FPaths::CanGetProjectDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 156 · function

```
bool FPaths::CanGetProjectDir()
```

Возвращает результат применения оператора ! к UE::Paths::bIsComputingStaged.

AST · строки 156–159

```
158 Возвращает !UE::Paths::bIsComputingStaged
```

<a id="sym-1200278"></a>

## FPaths::IsStaged

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 161 · function

```
bool FPaths::IsStaged()
```

AST с фрагментами · строки 161–181

```
163 Объявляет — static bool bHasInitialized = false;
164 Объявляет — static bool bIsStaged;
166 Если (!bHasInitialized)
168   Записывает в UE::Paths::bIsComputingStaged значение true
170   Фрагмент с неоднозначным синтаксисом — bIsStaged =
171   Ветка препроцессора — #if !IS_PROGRAM
172     Операция — FPlatformProperties::RequiresCookedData() || #endif FileExists(Combine(EngineConfigDir(), FString::Printf(TEXT("StagedBuild_%s.ini"), FApp::GetProjectName())))
176     Записывает в UE::Paths::bIsComputingStaged значение false
177     Записывает в bHasInitialized значение true
180 Возвращает bIsStaged
```

<a id="sym-1200279"></a>

## FPaths::ShouldSaveToUserDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 183 · function

```
bool FPaths::ShouldSaveToUserDir()
```

AST · строки 183–192

```
185 Объявляет — static bool bShouldSaveToUserDir = FApp::IsInstalled() || FParse::Param(FCommandLine::Get(), TEXT("SaveToUserDir")) || FPlatformProcess::ShouldSaveToUserDir() || !CustomUserDirArgument().IsEmpty();
191 Возвращает bShouldSaveToUserDir
```

<a id="sym-1200280"></a>

## FPaths::LaunchDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 194 · function

```
FString FPaths::LaunchDir()
```

AST · строки 194–197

```
196 Возвращает FString(FPlatformMisc::LaunchDir())
```

<a id="sym-1200281"></a>

## FPaths::EngineDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 199 · function

```
FString FPaths::EngineDir()
```

AST · строки 199–202

```
201 Возвращает FString(FPlatformMisc::EngineDir())
```

<a id="sym-1200282"></a>

## FPaths::EngineUserDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 204 · function

```
FString FPaths::EngineUserDir()
```

AST · строки 204–214

```
206 Если (ShouldSaveToUserDir() || FApp::IsEngineInstalled())
208   Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), *FEngineVersion::Current().ToString(EVersionComponent::Minor)) + TEXT("/")
210 Иначе
212   Возвращает FPaths::EngineDir()
```

<a id="sym-1200283"></a>

## FPaths::EngineVersionAgnosticUserDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 216 · function

```
FString FPaths::EngineVersionAgnosticUserDir()
```

AST · строки 216–226

```
218 Если (ShouldSaveToUserDir() || FApp::IsEngineInstalled())
220   Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("Common")) + TEXT("/")
222 Иначе
224   Возвращает FPaths::EngineDir()
```

<a id="sym-1200284"></a>

## FPaths::EngineContentDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 228 · function

```
FString FPaths::EngineContentDir()
```

AST · строки 228–231

```
230 Возвращает FPaths::EngineDir() + TEXT("Content/")
```

<a id="sym-1200285"></a>

## FPaths::EngineConfigDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 233 · function

```
FString FPaths::EngineConfigDir()
```

AST · строки 233–236

```
235 Возвращает FPaths::EngineDir() + TEXT("Config/")
```

<a id="sym-1200286"></a>

## FPaths::EngineEditorSettingsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 238 · function

```
FString FPaths::EngineEditorSettingsDir()
```

AST · строки 238–246

```
240 Ветка препроцессора — #if IS_MONOLITHIC
242   Возвращает FPaths::GeneratedConfigDir()
243   Ветка препроцессора — #else
244     Возвращает FPaths::GameAgnosticSavedDir() + TEXT("Config/")
```

<a id="sym-1200287"></a>

## FPaths::EngineIntermediateDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 248 · function

```
FString FPaths::EngineIntermediateDir()
```

AST · строки 248–251

```
250 Возвращает FPaths::EngineDir() + TEXT("Intermediate/")
```

<a id="sym-1200288"></a>

## FPaths::EngineSavedDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 253 · function

```
FString FPaths::EngineSavedDir()
```

AST · строки 253–262

```
255 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
256 Если (!StaticData.bEngineSavedDirInitialized)
258   Записывает в StaticData.EngineSavedDir значение UE4Paths_Private::EngineSavedDir()
259   Записывает в StaticData.bEngineSavedDirInitialized значение true
261 Возвращает StaticData.EngineSavedDir
```

<a id="sym-1200289"></a>

## FPaths::EnginePluginsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 264 · function

```
FString FPaths::EnginePluginsDir()
```

AST · строки 264–267

```
266 Возвращает FPaths::EngineDir() + TEXT("Plugins/")
```

<a id="sym-1200290"></a>

## FPaths::EngineDefaultLayoutDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 269 · function

```
FString FPaths::EngineDefaultLayoutDir()
```

AST · строки 269–272

```
271 Возвращает FPaths::EngineConfigDir() + TEXT("Layouts/")
```

<a id="sym-1200291"></a>

## FPaths::EngineProjectLayoutDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 274 · function

```
FString FPaths::EngineProjectLayoutDir()
```

AST · строки 274–277

```
276 Возвращает FPaths::ProjectConfigDir() + TEXT("Layouts/")
```

<a id="sym-1200292"></a>

## FPaths::EngineUserLayoutDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 279 · function

```
FString FPaths::EngineUserLayoutDir()
```

AST · строки 279–282

```
281 Возвращает FPaths::EngineEditorSettingsDir() + TEXT("Layouts/")
```

<a id="sym-1200293"></a>

## FPaths::EnterpriseDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 284 · function

```
FString FPaths::EnterpriseDir()
```

AST · строки 284–287

```
286 Возвращает FPaths::RootDir() + TEXT("Enterprise/")
```

<a id="sym-1200294"></a>

## FPaths::EnterprisePluginsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 289 · function

```
FString FPaths::EnterprisePluginsDir()
```

AST · строки 289–292

```
291 Возвращает EnterpriseDir() + TEXT("Plugins/")
```

<a id="sym-1200295"></a>

## FPaths::EnterpriseFeaturePackDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 294 · function

```
FString FPaths::EnterpriseFeaturePackDir()
```

AST · строки 294–297

```
296 Возвращает FPaths::EnterpriseDir() + TEXT("FeaturePacks/")
```

<a id="sym-1200296"></a>

## FPaths::ConvertPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 299 · function

```
FString FPaths::ConvertPath(const FString & Path,EPathConversion Method,const TCHAR * ExtraData,const TCHAR * OverrideProjectDir)
```

AST · строки 299–378

```
317 Объявляет — const bool bIsProgram = OverrideProjectDir == nullptr ? IS_PROGRAM : FCString::Strstr(OverrideProjectDir, TEXT("/Programs/")) != nullptr;
318 Объявляет — const bool bIsProjectConversion = (int)Method >= (int)EPathConversion::Project_First;
319 Объявляет — const bool bIsEngineConversion = !bIsProjectConversion;
321 Объявляет — FString Prefix, Suffix;
323 Если (bIsProgram && bIsProjectConversion)
325   Объявляет — int ProgramsLoc = Path.Replace(TEXT("\\"), TEXT("/")).Find(TEXT("/Programs/"));
326   Записывает в Prefix значение Path.Mid(0, ProgramsLoc + 1)
327   Записывает в Suffix значение Path.Mid(ProgramsLoc + 1)
330 Иначе
330   Если (OverrideProjectDir != nullptr && (int)Method >= (int)EPathConversion::Project_First)
333     Записывает в Prefix значение OverrideProjectDir
335     Записывает в Suffix значение Path.Mid(Prefix.Len())
337   Иначе
345     Записывает в Prefix значение (int)Method < (int)EPathConversion::Project_First ? FPaths::EngineDir() : FPaths::ProjectDir()
347     Записывает в Suffix значение Path.Mid(Prefix.Len())
352 Если (!Suffix.EndsWith(TEXT("/")) && Path.EndsWith(TEXT("/")))
354   Обновляет Suffix операцией += с TEXT("/")
356 Объявляет — bool bAppendSuffix = Suffix.Len() > 0;
358 Выбор ветви — switch (Method)
360   Ветка EPathConversion::Engine_PlatformExtension
361   Ветка EPathConversion::Project_PlatformExtension
362     Возвращает bAppendSuffix ? FPaths::Combine(Prefix, TEXT("Platforms"), ExtraData, Suffix) : FPaths::Combine(Prefix, TEXT("Platforms"), ExtraData)
364   Ветка EPathConversion::Engine_NotForLicensees
365   Ветка EPathConversion::Project_NotForLicensees
366     Возвращает bAppendSuffix ? FPaths::Combine(Prefix, TEXT("Restricted/NotForLicensees"), Suffix) : FPaths::Combine(Prefix, TEXT("Restricted/NotForLicensees"))
368   Ветка EPathConversion::Engine_NoRedist
369   Ветка EPathConversion::Project_NoRedist
370     Возвращает bAppendSuffix ? FPaths::Combine(Prefix, TEXT("Restricted/NoRedist"), Suffix) : FPaths::Combine(Prefix, TEXT("Restricted/NoRedist"))
372   Ветка EPathConversion::Engine_LimitedAccess
373   Ветка EPathConversion::Project_LimitedAccess
374     Возвращает bAppendSuffix ? FPaths::Combine(Prefix, TEXT("Restricted/LimitedAccess"), Suffix) : FPaths::Combine(Prefix, TEXT("Restricted/LimitedAccess"))
377 Возвращает TEXT("")
```

<a id="sym-1200297"></a>

## AddIfDirectoryExists

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 381 · function

```
void AddIfDirectoryExists(TArray<FString> & ExtensionDirs,FString && Dir)
```

AST · строки 381–387

```
383 Если (FPaths::DirectoryExists(Dir))
385   Вызывает ExtensionDirs.Add(Dir)
```

<a id="sym-1200298"></a>

## GetExtensionDirsInternal

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 389 · function

```
void GetExtensionDirsInternal(TArray<FString> & ExtensionDirs,const FString & BaseDir,const FString & SubDir,FPaths::EGetExtensionDirsFlags Flags)
```

AST · строки 389–419

```
391 Если (EnumHasAnyFlags(Flags, FPaths::EGetExtensionDirsFlags::WithBase))
393   Вызывает AddIfDirectoryExists(ExtensionDirs, FPaths::Combine(BaseDir, SubDir))
396 Если (EnumHasAnyFlags(Flags, FPaths::EGetExtensionDirsFlags::WithPlatforms))
398   Объявляет — const bool bCheckValid = EnumHasAnyFlags(Flags, FPaths::EGetExtensionDirsFlags::CheckPlatformsValid);
400   Объявляет — FString PlatformExtensionBaseDir = FPaths::Combine(BaseDir, TEXT("Platforms"));
401   Перебор — for (const FString& PlatformName : FDataDrivenPlatformInfoRegistry::GetPlatformDirectoryNames(bCheckValid))
403     Вызывает AddIfDirectoryExists(ExtensionDirs, FPaths::Combine(PlatformExtensionBaseDir, PlatformName, SubDir))
407 Если (EnumHasAnyFlags(Flags, FPaths::EGetExtensionDirsFlags::WithRestricted))
409   Объявляет — FString RestrictedBaseDir = FPaths::Combine(BaseDir, TEXT("Restricted"));
410   Вызывает IFileManager::Get().IterateDirectory(*RestrictedBaseDir, [&ExtensionDirs, SubDir, Flags](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { GetExtensionDirsInternal(ExtensionDirs, FilenameOrDirectory, SubDir, Flags); } return true; })
```

<a id="sym-1200299"></a>

## GetExtensionDirsInternal::__anon86e0f0660302

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 411 · function

```
bool GetExtensionDirsInternal::__anon86e0f0660302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 411–417

```
410 Захват лямбды — [&ExtensionDirs, SubDir, Flags]
412 Если (bIsDirectory)
414   Вызывает GetExtensionDirsInternal(ExtensionDirs, FilenameOrDirectory, SubDir, Flags)
416 Возвращает true
```

<a id="sym-1200300"></a>

## FPaths::GetExtensionDirs

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 421 · function

```
TArray<FString> FPaths::GetExtensionDirs(const FString & BaseDir,const FString & SubDir,bool bCheckValid)
```

AST · строки 421–432

```
423 Объявляет — EGetExtensionDirsFlags Flags = EGetExtensionDirsFlags::Default;
424 Если (!bCheckValid)
426   Обновляет Flags операцией &= с ~EGetExtensionDirsFlags::CheckPlatformsValid
429 Объявляет — TArray<FString> ExtensionDirs;
430 Вызывает GetExtensionDirsInternal(ExtensionDirs, BaseDir, SubDir, Flags)
431 Возвращает ExtensionDirs
```

<a id="sym-1200301"></a>

## FPaths::GetExtensionDirs

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 434 · function

```
TArray<FString> FPaths::GetExtensionDirs(const FString & BaseDir,const FString & SubDir,EGetExtensionDirsFlags Flags)
```

AST · строки 434–439

```
436 Объявляет — TArray<FString> ExtensionDirs;
437 Вызывает GetExtensionDirsInternal(ExtensionDirs, BaseDir, SubDir, Flags)
438 Возвращает ExtensionDirs
```

<a id="sym-1200302"></a>

## FPaths::RootDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 441 · function

```
FString FPaths::RootDir()
```

AST · строки 441–444

```
443 Возвращает FString(FPlatformMisc::RootDir())
```

<a id="sym-1200303"></a>

## FPaths::ProjectDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 446 · function

```
FString FPaths::ProjectDir()
```

AST · строки 446–449

```
448 Возвращает FString(FPlatformMisc::ProjectDir())
```

<a id="sym-1200304"></a>

## FPaths::ProjectUserDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 451 · function

```
FString FPaths::ProjectUserDir()
```

AST · строки 451–473

```
453 Объявляет — const FString& UserDirArg = CustomUserDirArgument();
455 Если (!UserDirArg.IsEmpty())
457   Возвращает UserDirArg
460 Если (ShouldSaveToUserDir())
463   Ветка препроцессора — #ifdef UE_SAVED_DIR_OVERRIDE
464     Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), TEXT(UE_STRINGIZE(UE_SAVED_DIR_OVERRIDE))) + TEXT("/")
465     Ветка препроцессора — #else
466       Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), FApp::GetProjectName()) + TEXT("/")
469 Иначе
471   Возвращает FPaths::ProjectDir()
```

<a id="sym-1200305"></a>

## FPaths::ProjectContentDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 475 · function

```
FString FPaths::ProjectContentDir()
```

AST · строки 475–478

```
477 Возвращает FPaths::ProjectDir() + TEXT("Content/")
```

<a id="sym-1200306"></a>

## FPaths::ProjectConfigDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 480 · function

```
FString FPaths::ProjectConfigDir()
```

AST · строки 480–483

```
482 Возвращает FPaths::ProjectDir() + TEXT("Config/")
```

<a id="sym-1200307"></a>

## FPaths::ProjectSavedDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 485 · function

```
const FString & FPaths::ProjectSavedDir()
```

Границы Ctags · строки 485–494

```
487 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
488 Если (!StaticData.bGameSavedDirInitialized)
490   Записывает в StaticData.GameSavedDir значение UE4Paths_Private::GameSavedDir()
491   Записывает в StaticData.bGameSavedDirInitialized значение true
493 Возвращает StaticData.GameSavedDir
```

<a id="sym-1200308"></a>

## FPaths::ProjectIntermediateDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 496 · function

```
FString FPaths::ProjectIntermediateDir()
```

AST · строки 496–499

```
498 Возвращает ProjectUserDir() + TEXT("Intermediate/")
```

<a id="sym-1200309"></a>

## FPaths::ShaderWorkingDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 501 · function

```
FString FPaths::ShaderWorkingDir()
```

AST · строки 501–511

```
503 Объявляет — const FString& ShaderDirArg = CustomShaderDirArgument();
505 Если (!ShaderDirArg.IsEmpty())
507   Возвращает ShaderDirArg
510 Возвращает FPlatformProcess::ShaderWorkingDir()
```

<a id="sym-1200310"></a>

## FPaths::ProjectPluginsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 513 · function

```
FString FPaths::ProjectPluginsDir()
```

AST · строки 513–516

```
515 Возвращает FPaths::ProjectDir() + TEXT("Plugins/")
```

<a id="sym-1200311"></a>

## FPaths::ProjectModsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 518 · function

```
FString FPaths::ProjectModsDir()
```

AST · строки 518–521

```
520 Возвращает FPaths::ProjectDir() + TEXT("Mods/")
```

<a id="sym-1200312"></a>

## FPaths::HasProjectPersistentDownloadDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 523 · function

```
bool FPaths::HasProjectPersistentDownloadDir()
```

Возвращает результат FPlatformMisc::HasProjectPersistentDownloadDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает FPlatformMisc::HasProjectPersistentDownloadDir()
```

<a id="sym-1200313"></a>

## FPaths::ProjectPersistentDownloadDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 528 · function

```
FString FPaths::ProjectPersistentDownloadDir()
```

Возвращает результат FPlatformMisc::GamePersistentDownloadDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает FPlatformMisc::GamePersistentDownloadDir()
```

<a id="sym-1200314"></a>

## FPaths::SourceConfigDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 533 · function

```
FString FPaths::SourceConfigDir()
```

AST · строки 533–536

```
535 Возвращает FPaths::ProjectDir() + TEXT("Config/")
```

<a id="sym-1200315"></a>

## FPaths::GeneratedConfigDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 538 · function

```
FString FPaths::GeneratedConfigDir()
```

Возвращает результат FPlatformMisc::GeneratedConfigDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает FPlatformMisc::GeneratedConfigDir()
```

<a id="sym-1200316"></a>

## FPaths::SandboxesDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 543 · function

```
FString FPaths::SandboxesDir()
```

AST · строки 543–546

```
545 Возвращает FPaths::ProjectDir() + TEXT("Saved/Sandboxes")
```

<a id="sym-1200317"></a>

## FPaths::ProfilingDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 548 · function

```
FString FPaths::ProfilingDir()
```

AST · строки 548–551

```
550 Возвращает FPaths::ProjectSavedDir() + TEXT("Profiling/")
```

<a id="sym-1200318"></a>

## FPaths::ScreenShotDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 553 · function

```
FString FPaths::ScreenShotDir()
```

AST · строки 553–556

```
555 Возвращает FPaths::ProjectSavedDir() + TEXT("Screenshots/") + FPlatformProperties::PlatformName() + TEXT("/")
```

<a id="sym-1200319"></a>

## FPaths::BugItDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 558 · function

```
FString FPaths::BugItDir()
```

AST · строки 558–561

```
560 Возвращает FPaths::ProjectSavedDir() + TEXT("BugIt/") + FPlatformProperties::PlatformName() + TEXT("/")
```

<a id="sym-1200320"></a>

## FPaths::VideoCaptureDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 563 · function

```
FString FPaths::VideoCaptureDir()
```

AST · строки 563–566

```
565 Возвращает FPaths::ProjectSavedDir() + TEXT("VideoCaptures/")
```

<a id="sym-1200321"></a>

## FPaths::AudioCaptureDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 568 · function

```
FString FPaths::AudioCaptureDir()
```

AST · строки 568–571

```
570 Возвращает FPaths::ProjectSavedDir() + TEXT("AudioCaptures/")
```

<a id="sym-1200322"></a>

## FPaths::ProjectLogDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 573 · function

```
FString FPaths::ProjectLogDir()
```

AST · строки 573–595

```
575 Ветка препроцессора — #if defined(OVERRIDE_LOG_DIRECTORY_PLATFORM)
576   Объявляет — const FString* OverrideDir = OVERRIDE_LOG_DIRECTORY_PLATFORM::GetOverrideLogDirectory();
577   Если (OverrideDir != nullptr)
579     Возвращает *OverrideDir
581   Ветка препроцессора — #elif PLATFORM_MAC || SUPPORTS_LOGS_IN_USERDIR
582     Если (CustomUserDirArgument().IsEmpty())
584       Возвращает FPlatformProcess::UserLogsDir()
586     Ветка препроцессора — #elif PLATFORM_ANDROID && USE_ANDROID_FILE
587       Объявляет — const FString* OverrideDir = IAndroidPlatformFile::GetOverrideLogDirectory();
588       Если (OverrideDir != nullptr)
590         Возвращает *OverrideDir
594 Возвращает FPaths::ProjectSavedDir() + TEXT("Logs/")
```

<a id="sym-1200323"></a>

## FPaths::AutomationDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 597 · function

```
FString FPaths::AutomationDir()
```

AST · строки 597–600

```
599 Возвращает FPaths::ProjectSavedDir() + TEXT("Automation/")
```

<a id="sym-1200324"></a>

## FPaths::AutomationTransientDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 602 · function

```
FString FPaths::AutomationTransientDir()
```

AST · строки 602–605

```
604 Возвращает FPaths::AutomationDir() + TEXT("Tmp/")
```

<a id="sym-1200325"></a>

## FPaths::AutomationReportsDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 607 · function

```
FString FPaths::AutomationReportsDir()
```

AST · строки 607–610

```
609 Возвращает FPaths::AutomationDir() + TEXT("Reports/")
```

<a id="sym-1200326"></a>

## FPaths::AutomationLogDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 612 · function

```
FString FPaths::AutomationLogDir()
```

AST · строки 612–615

```
614 Возвращает FPaths::AutomationDir() + TEXT("Logs/")
```

<a id="sym-1200327"></a>

## FPaths::CloudDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 617 · function

```
FString FPaths::CloudDir()
```

Возвращает результат FPlatformMisc::CloudDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает FPlatformMisc::CloudDir()
```

<a id="sym-1200328"></a>

## FPaths::GameDevelopersDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 622 · function

```
FString FPaths::GameDevelopersDir()
```

AST · строки 622–628

```
624 Объявляет — FString ContentDir = FPaths::ProjectContentDir();
625 Объявляет — FStringView DevelopersFolder = DevelopersFolderName();
626 Возвращает FString::Printf(TEXT("%.*s%.*s/"), ContentDir.Len(), *ContentDir, DevelopersFolder.Len(), DevelopersFolder.GetData())
```

<a id="sym-1200329"></a>

## FPaths::DevelopersFolderName

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 630 · function

```
FStringView FPaths::DevelopersFolderName()
```

Возвращает результат TEXTVIEW с аргументами "Developers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает TEXTVIEW("Developers")
```

<a id="sym-1200330"></a>

## FPaths::GameUserDeveloperFolderName

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 635 · function

```
FString FPaths::GameUserDeveloperFolderName()
```

AST · строки 635–657

```
637 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
639 Если (!StaticData.bUserFolderInitialized)
642   Объявляет — const FString InvalidChars = INVALID_LONGPACKAGE_CHARACTERS;
643   Объявляет — const FString& UserName = FPlatformProcess::UserName();
645   Записывает в StaticData.UserFolder значение UserName
647   Цикл — for (int32 CharIdx = 0; CharIdx < InvalidChars.Len(); ++CharIdx)
649     Объявляет — const FString Char = InvalidChars.Mid(CharIdx, 1);
650     Записывает в StaticData.UserFolder значение StaticData.UserFolder.Replace(*Char, TEXT("_"), ESearchCase::CaseSensitive)
653   Записывает в StaticData.bUserFolderInitialized значение true
656 Возвращает StaticData.UserFolder
```

<a id="sym-1200331"></a>

## FPaths::GameUserDeveloperDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 659 · function

```
FString FPaths::GameUserDeveloperDir()
```

AST · строки 659–662

```
661 Возвращает FPaths::GameDevelopersDir() + GameUserDeveloperFolderName() + TEXT("/")
```

<a id="sym-1200332"></a>

## FPaths::DiffDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 664 · function

```
FString FPaths::DiffDir()
```

AST · строки 664–667

```
666 Возвращает FPaths::ProjectSavedDir() + TEXT("Diff/")
```

<a id="sym-1200333"></a>

## FPaths::GetEngineLocalizationPaths

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 669 · function

```
const TArray<FString> & FPaths::GetEngineLocalizationPaths()
```

Границы Ctags · строки 669–690

```
671 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
673 Если (!StaticData.bEngineLocalizationPathsInitialized)
675   Если (GConfig && GConfig->IsReadyForUse())
677     Вызывает GConfig->GetArray( TEXT("Internationalization"), TEXT("LocalizationPaths"), StaticData.EngineLocalizationPaths, GEngineIni )
678     Ветка препроцессора — #if UE_ENABLE_ICU
679       Вызывает UE_CLOGF(!StaticData.EngineLocalizationPaths.Num(), LogInit, Warning, "No paths for engine localization data were specifed in the engine configuration.")
681     Записывает в StaticData.bEngineLocalizationPathsInitialized значение true
683   Иначе
685     Вызывает StaticData.EngineLocalizationPaths.AddUnique(TEXT("../../../Engine/Content/Localization/Engine"))
689 Возвращает StaticData.EngineLocalizationPaths
```

<a id="sym-1200334"></a>

## FPaths::GetEditorLocalizationPaths

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 692 · function

```
const TArray<FString> & FPaths::GetEditorLocalizationPaths()
```

Границы Ctags · строки 692–714

```
694 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
696 Если (!StaticData.bEditorLocalizationPathsInitialized)
698   Если (GConfig && GConfig->IsReadyForUse())
700     Вызывает GConfig->GetArray( TEXT("Internationalization"), TEXT("LocalizationPaths"), StaticData.EditorLocalizationPaths, GEditorIni )
701     Если (!StaticData.EditorLocalizationPaths.Num())
703       Вызывает UE_LOGF(LogInit, Warning, "No paths for editor localization data were specifed in the editor configuration.")
705     Записывает в StaticData.bEditorLocalizationPathsInitialized значение true
707   Иначе
709     Вызывает StaticData.EditorLocalizationPaths.AddUnique(TEXT("../../../Engine/Content/Localization/Editor"))
713 Возвращает StaticData.EditorLocalizationPaths
```

<a id="sym-1200335"></a>

## FPaths::GetPropertyNameLocalizationPaths

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 716 · function

```
const TArray<FString> & FPaths::GetPropertyNameLocalizationPaths()
```

Границы Ctags · строки 716–738

```
718 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
720 Если (!StaticData.bPropertyNameLocalizationPathsInitialized)
722   Если (GConfig && GConfig->IsReadyForUse())
724     Вызывает GConfig->GetArray( TEXT("Internationalization"), TEXT("PropertyNameLocalizationPaths"), StaticData.PropertyNameLocalizationPaths, GEditorIni )
725     Если (!StaticData.PropertyNameLocalizationPaths.Num())
727       Вызывает UE_LOGF(LogInit, Warning, "No paths for property name localization data were specifed in the editor configuration.")
729     Записывает в StaticData.bPropertyNameLocalizationPathsInitialized значение true
731   Иначе
733     Вызывает StaticData.PropertyNameLocalizationPaths.AddUnique(TEXT("../../../Engine/Content/Localization/PropertyNames"))
737 Возвращает StaticData.PropertyNameLocalizationPaths
```

<a id="sym-1200336"></a>

## FPaths::GetToolTipLocalizationPaths

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 740 · function

```
const TArray<FString> & FPaths::GetToolTipLocalizationPaths()
```

Границы Ctags · строки 740–762

```
742 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
744 Если (!StaticData.bToolTipLocalizationPathsInitialized)
746   Если (GConfig && GConfig->IsReadyForUse())
748     Вызывает GConfig->GetArray( TEXT("Internationalization"), TEXT("ToolTipLocalizationPaths"), StaticData.ToolTipLocalizationPaths, GEditorIni )
749     Если (!StaticData.ToolTipLocalizationPaths.Num())
751       Вызывает UE_LOGF(LogInit, Warning, "No paths for tooltips localization data were specifed in the editor configuration.")
753     Записывает в StaticData.bToolTipLocalizationPathsInitialized значение true
755   Иначе
757     Вызывает StaticData.ToolTipLocalizationPaths.AddUnique(TEXT("../../../Engine/Content/Localization/ToolTips"))
761 Возвращает StaticData.ToolTipLocalizationPaths
```

<a id="sym-1200337"></a>

## FPaths::GetGameLocalizationPaths

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 764 · function

```
const TArray<FString> & FPaths::GetGameLocalizationPaths()
```

Границы Ctags · строки 764–782

```
766 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
768 Если (!StaticData.bGameLocalizationPathsInitialized)
770   Если (GConfig && GConfig->IsReadyForUse())
772     Вызывает GConfig->GetArray( TEXT("Internationalization"), TEXT("LocalizationPaths"), StaticData.GameLocalizationPaths, GGameIni )
773     Ветка препроцессора — #if UE_ENABLE_ICU
774       Вызывает UE_CLOGF(!StaticData.GameLocalizationPaths.Num(), LogPaths, Warning, "No paths for game localization data were specifed in the game configuration.")
776     Записывает в StaticData.bGameLocalizationPathsInitialized значение true
781 Возвращает StaticData.GameLocalizationPaths
```

<a id="sym-1200338"></a>

## FPaths::GetPlatformLocalizationFolderName

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 784 · function

```
FString FPaths::GetPlatformLocalizationFolderName()
```

Возвращает результат TEXT с аргументами "Platforms". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–788

```
787 Возвращает TEXT("Platforms")
```

<a id="sym-1200339"></a>

## FPaths::GetRestrictedFolderNames

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 790 · function

```
const TArray<FString> & FPaths::GetRestrictedFolderNames()
```

Границы Ctags · строки 790–812

```
792 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
794 Если (!StaticData.bRestrictedFolderNamesInitialized)
796   Вызывает StaticData.RestrictedFolderNames.Add(TEXT("LimitedAccess"))
797   Вызывает StaticData.RestrictedFolderNames.Add(TEXT("NotForLicensees"))
798   Вызывает StaticData.RestrictedFolderNames.Add(TEXT("NoRedist"))
799   Вызывает StaticData.RestrictedFolderNames.Add(TEXT("CarefullyRedist"))
800   Вызывает StaticData.RestrictedFolderNames.Add(TEXT("EpicInternal"))
803   Перебор — for (FName PlatformStr : FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms())
805     Вызывает StaticData.RestrictedFolderNames.Add(PlatformStr.ToString())
808   Записывает в StaticData.bRestrictedFolderNamesInitialized значение true
811 Возвращает StaticData.RestrictedFolderNames
```

<a id="sym-1200340"></a>

## FPaths::IsRestrictedPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 814 · function

```
bool FPaths::IsRestrictedPath(const FString & InPath)
```

AST · строки 814–847

```
816 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
818 Если (!StaticData.bRestrictedSlashedFolderNamesInitialized)
821   Объявляет — FString LeadingSlash("/");
823   Перебор — for (const FString& FolderStr : GetRestrictedFolderNames())
825     Вызывает StaticData.RestrictedSlashedFolderNames.Add(LeadingSlash + FolderStr + TEXT('/'))
828   Записывает в StaticData.bRestrictedSlashedFolderNamesInitialized значение true
832 Объявляет — FString NormalizedPath(InPath);
833 Вызывает NormalizeFilename(NormalizedPath)
836 Обновляет NormalizedPath операцией /= с FString()
838 Перебор — for (const FString& SubDir : StaticData.RestrictedSlashedFolderNames)
840   Если (NormalizedPath.Contains(SubDir))
842     Возвращает true
846 Возвращает false
```

<a id="sym-1200341"></a>

## FPaths::GameAgnosticSavedDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 849 · function

```
FString FPaths::GameAgnosticSavedDir()
```

Возвращает результат EngineSavedDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает EngineSavedDir()
```

<a id="sym-1200342"></a>

## FPaths::EngineSourceDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 854 · function

```
FString FPaths::EngineSourceDir()
```

AST · строки 854–857

```
856 Возвращает FPaths::EngineDir() + TEXT("Source/")
```

<a id="sym-1200343"></a>

## FPaths::GameSourceDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 859 · function

```
FString FPaths::GameSourceDir()
```

AST · строки 859–862

```
861 Возвращает FPaths::ProjectDir() + TEXT("Source/")
```

<a id="sym-1200344"></a>

## FPaths::FeaturePackDir

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 864 · function

```
FString FPaths::FeaturePackDir()
```

AST · строки 864–867

```
866 Возвращает FPaths::RootDir() + TEXT("FeaturePacks/")
```

<a id="sym-1200345"></a>

## FPaths::IsProjectFilePathSet

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 869 · function

```
bool FPaths::IsProjectFilePathSet()
```

AST · строки 869–874

```
871 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
872 Объявляет — FScopeLock Lock(&StaticData.GameProjectFilePathLock);
873 Возвращает !StaticData.GameProjectFilePath.IsEmpty()
```

<a id="sym-1200346"></a>

## FPaths::GetProjectFilePath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 876 · function

```
FString FPaths::GetProjectFilePath()
```

AST · строки 876–881

```
878 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
879 Объявляет — FScopeLock Lock(&StaticData.GameProjectFilePathLock);
880 Возвращает StaticData.GameProjectFilePath
```

<a id="sym-1200347"></a>

## FPaths::SetProjectFilePath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 883 · function

```
void FPaths::SetProjectFilePath(const FString & NewGameProjectFilePath)
```

AST · строки 883–889

```
885 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
886 Объявляет — FScopeLock Lock(&StaticData.GameProjectFilePathLock);
887 Записывает в StaticData.GameProjectFilePath значение NewGameProjectFilePath
888 Вызывает FPaths::NormalizeFilename(StaticData.GameProjectFilePath)
```

<a id="sym-1200348"></a>

## FPaths::FindCorrectCase

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 891 · function

```
FString FPaths::FindCorrectCase(const FString & Path)
```

AST · строки 891–940

```
893 Ветка препроцессора — #if PLATFORM_WINDOWS
898   Объявляет — TStringBuilder<MAX_PATH> Builder;
899   Вызывает FPathViews::IterateComponents( Path, [&Builder](FStringView CurrentPathComponent) { if (Builder.Len() != 0) { Builder.AppendChar(TEXT('/')); } // Any volume name should be upper case const bool bIsVolumeSegment = CurrentPathComponent.EndsWith(TEXT(':')); if (bIsVolumeSegment) { Builder.Append(FString(CurrentPathComponent).ToUpper()); return; } int32 LenBeforeCurrentComponent = Builder.Len(); Builder.Append(CurrentPathComponent); // Skip over all segments that are either empty or contain relative transforms, they should remain as-is const bool bIsIgnoredSegment = CurrentPathComponent.IsEmpty() || CurrentPathComponent.Equals(TEXTVIEW(".")) || CurrentPathComponent.Equals(TEXTVIEW("..")); if (bIsIgnoredSegment) { return; } WIN32_FIND_DATAW Data; HANDLE Handle = FindFirstFileW(StringCast<WIDECHAR>(*Builder, Builder.Len() + 1).Get(), &Data); if (Handle != INVALID_HANDLE_VALUE) { Builder.RemoveSuffix(Builder.Len() - LenBeforeCurrentComponent); Builder.Append(Data.cFileName); FindClose(Handle); } } )
936   Возвращает FString(Builder)
937   Ветка препроцессора — #else
938     Возвращает IFileManager::Get().GetFilenameOnDisk(*Path)
```

<a id="sym-1200349"></a>

## FPaths::FindCorrectCase::__anon86e0f0660402

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 902 · function

```
FPaths::FindCorrectCase::__anon86e0f0660402(FStringView CurrentPathComponent)
```

Лямбда AST · строки 902–934

```
901 Захват лямбды — [&Builder]
903 Если (Builder.Len() != 0)
905   Вызывает Builder.AppendChar(TEXT('/'))
909 Объявляет — const bool bIsVolumeSegment = CurrentPathComponent.EndsWith(TEXT(':'));
910 Если (bIsVolumeSegment)
912   Вызывает Builder.Append(FString(CurrentPathComponent).ToUpper())
913   Завершает вызов без значения
916 Объявляет — int32 LenBeforeCurrentComponent = Builder.Len();
917 Вызывает Builder.Append(CurrentPathComponent)
920 Объявляет — const bool bIsIgnoredSegment = CurrentPathComponent.IsEmpty() || CurrentPathComponent.Equals(TEXTVIEW(".")) || CurrentPathComponent.Equals(TEXTVIEW(".."));
921 Если (bIsIgnoredSegment)
923   Завершает вызов без значения
926 Объявляет — WIN32_FIND_DATAW Data;
927 Объявляет — HANDLE Handle = FindFirstFileW(StringCast<WIDECHAR>(*Builder, Builder.Len() + 1).Get(), &Data);
928 Если (Handle != INVALID_HANDLE_VALUE)
930   Вызывает Builder.RemoveSuffix(Builder.Len() - LenBeforeCurrentComponent)
931   Вызывает Builder.Append(Data.cFileName)
932   Вызывает FindClose(Handle)
```

<a id="sym-1200350"></a>

## FPaths::GetExtension

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 942 · function

```
FString FPaths::GetExtension(const FString & InPath,UE::Paths::EFlags Flags)
```

AST · строки 942–956

```
944 Объявляет — using namespace UE::Paths;
946 Объявляет — const FString CleanFilename = GetCleanFilename(InPath);
947 Объявляет — int32 DotPos = !EnumHasAnyFlags(Flags, EFlags::AllowCompoundExtension) ? CleanFilename.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromEnd) : CleanFilename.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromStart);
950 Если (DotPos != INDEX_NONE)
952   Возвращает CleanFilename.Mid(DotPos + (EnumHasAnyFlags(Flags, EFlags::IncludeDot) ? 0 : 1))
955 Возвращает TEXT("")
```

<a id="sym-1200351"></a>

## FPaths::GetExtension

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 958 · function

```
FString FPaths::GetExtension(const FString & InPath,bool bIncludeDot)
```

AST · строки 958–963

```
960 Объявляет — using namespace UE::Paths;
962 Возвращает GetExtension(InPath, bIncludeDot ? EFlags::IncludeDot : EFlags::None)
```

<a id="sym-1200352"></a>

## FPaths::GetCleanFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 965 · function

```
FString FPaths::GetCleanFilename(const FString & InPath)
```

AST · строки 965–974

```
967 Операция — static_assert(INDEX_NONE == -1, "INDEX_NONE assumed to be -1");
969 Объявляет — int32 EndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsNotSlashOrBackslash) + 1;
970 Объявляет — int32 StartPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash) + 1;
972 Объявляет — FString Result = (StartPos <= EndPos) ? InPath.Mid(StartPos, EndPos - StartPos) : "";
973 Возвращает Result
```

<a id="sym-1200353"></a>

## FPaths::GetCleanFilenameUtf8

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 976 · function

```
FString FPaths::GetCleanFilenameUtf8(const FUtf8String & InPath)
```

AST · строки 976–983

```
978 Объявляет — int32 EndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsNotSlashOrBackslash) + 1;
979 Объявляет — int32 StartPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash) + 1;
981 Объявляет — FString Result = (StartPos <= EndPos) ? FString(InPath.Mid(StartPos, EndPos - StartPos)) : "";
982 Возвращает Result
```

<a id="sym-1200354"></a>

## FPaths::GetCleanFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 985 · function

```
FString FPaths::GetCleanFilename(FString && InPath)
```

AST · строки 985–1003

```
987 Операция — static_assert(INDEX_NONE == -1, "INDEX_NONE assumed to be -1");
989 Объявляет — int32 EndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsNotSlashOrBackslash) + 1;
990 Объявляет — int32 StartPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash) + 1;
992 Если (StartPos <= EndPos)
994   Вызывает InPath.RemoveAt(EndPos, InPath.Len() - EndPos, EAllowShrinking::No)
995   Вызывает InPath.RemoveAt(0, StartPos, EAllowShrinking::No)
997 Иначе
999   Вызывает InPath.Empty()
1002 Возвращает MoveTemp(InPath)
```

<a id="sym-1200355"></a>

## GetBaseFilenameImpl

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1006 · function

```
FString GetBaseFilenameImpl(T && InPath,bool bRemovePath)
```

AST · строки 1006–1029

```
1008 Объявляет — FString Wk = bRemovePath ? FPaths::GetCleanFilename(Forward<T>(InPath)) : Forward<T>(InPath);
1011 Объявляет — const int32 ExtPos = Wk.Find(TEXT("."), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
1013 Если (ExtPos != INDEX_NONE)
1016   Объявляет — int32 LeafPos = INDEX_NONE;
1017   Если (!bRemovePath)
1019     Записывает в LeafPos значение Wk.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash)
1022   Если (LeafPos == INDEX_NONE || ExtPos > LeafPos)
1024     Вызывает Wk.LeftInline(ExtPos)
1028 Возвращает Wk
```

<a id="sym-1200356"></a>

## FPaths::GetBaseFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1031 · function

```
FString FPaths::GetBaseFilename(const FString & InPath,bool bRemovePath)
```

Возвращает результат GetBaseFilenameImpl с аргументами InPath, bRemovePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1031–1034

```
1033 Возвращает GetBaseFilenameImpl(InPath, bRemovePath)
```

<a id="sym-1200357"></a>

## FPaths::GetBaseFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1036 · function

```
FString FPaths::GetBaseFilename(FString && InPath,bool bRemovePath)
```

AST · строки 1036–1039

```
1038 Возвращает GetBaseFilenameImpl(MoveTemp(InPath), bRemovePath)
```

<a id="sym-1200358"></a>

## FPaths::GetPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1041 · function

```
FString FPaths::GetPath(const FString & InPath)
```

AST · строки 1041–1052

```
1043 Объявляет — int32 Pos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash);
1045 Объявляет — FString Result;
1046 Если (Pos != INDEX_NONE)
1048   Записывает в Result значение InPath.Left(Pos)
1051 Возвращает Result
```

<a id="sym-1200359"></a>

## FPaths::GetPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1054 · function

```
FString FPaths::GetPath(FString && InPath)
```

AST · строки 1054–1066

```
1056 Объявляет — int32 Pos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash);
1058 Объявляет — FString Result;
1059 Если (Pos != INDEX_NONE)
1061   Вызывает InPath.RemoveAt(Pos, InPath.Len() - Pos, EAllowShrinking::No)
1062   Записывает в Result значение MoveTemp(InPath)
1065 Возвращает Result
```

<a id="sym-1200360"></a>

## FPaths::GetPathLeaf

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1068 · function

```
FString FPaths::GetPathLeaf(const FString & InPath)
```

AST · строки 1068–1077

```
1070 Операция — static_assert(INDEX_NONE == -1, "INDEX_NONE assumed to be -1");
1072 Объявляет — int32 EndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsNotSlashOrBackslash) + 1;
1073 Объявляет — int32 StartPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash, EndPos) + 1;
1075 Объявляет — FString Result = InPath.Mid(StartPos, EndPos - StartPos);
1076 Возвращает Result
```

<a id="sym-1200361"></a>

## FPaths::GetPathLeaf

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1079 · function

```
FString FPaths::GetPathLeaf(FString && InPath)
```

AST · строки 1079–1090

```
1081 Операция — static_assert(INDEX_NONE == -1, "INDEX_NONE assumed to be -1");
1083 Объявляет — int32 EndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsNotSlashOrBackslash) + 1;
1084 Объявляет — int32 StartPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash, EndPos) + 1;
1086 Вызывает InPath.RemoveAt(EndPos, InPath.Len() - EndPos, EAllowShrinking::No)
1087 Вызывает InPath.RemoveAt(0, StartPos, EAllowShrinking::No)
1089 Возвращает MoveTemp(InPath)
```

<a id="sym-1200362"></a>

## FPaths::ChangeExtension

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1092 · function

```
FString FPaths::ChangeExtension(const FString & InPath,const FString & InNewExtension)
```

AST · строки 1092–1120

```
1094 Объявляет — int32 Pos = INDEX_NONE;
1095 Если (InPath.FindLastChar(TEXT('.'), Pos))
1097   Объявляет — const int32 PathEndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash);
1098   Если (PathEndPos != INDEX_NONE && PathEndPos > Pos)
1101     Записывает в Pos значение INDEX_NONE
1105 Если (Pos != INDEX_NONE)
1107   Объявляет — FString Result = InPath.Left(Pos);
1109   Если (InNewExtension.Len() && InNewExtension[0] != '.')
1111     Обновляет Result операцией += с '.'
1114   Обновляет Result операцией += с InNewExtension
1116   Возвращает Result
1119 Возвращает InPath
```

<a id="sym-1200363"></a>

## FPaths::SetExtension

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1122 · function

```
FString FPaths::SetExtension(const FString & InPath,const FString & InNewExtension)
```

AST · строки 1122–1145

```
1124 Объявляет — int32 Pos = INDEX_NONE;
1125 Если (InPath.FindLastChar(TEXT('.'), Pos))
1127   Объявляет — const int32 PathEndPos = InPath.FindLastCharByPredicate(UE4Paths_Private::IsSlashOrBackslash);
1128   Если (PathEndPos != INDEX_NONE && PathEndPos > Pos)
1131     Записывает в Pos значение INDEX_NONE
1135 Объявляет — FString Result = Pos == INDEX_NONE ? InPath : InPath.Left(Pos);
1137 Если (InNewExtension.Len() && InNewExtension[0] != '.')
1139   Обновляет Result операцией += с '.'
1142 Обновляет Result операцией += с InNewExtension
1144 Возвращает Result
```

<a id="sym-1200364"></a>

## FPaths::FileExists

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1147 · function

```
bool FPaths::FileExists(const FString & InPath)
```

AST · строки 1147–1150

```
1149 Возвращает IFileManager::Get().FileExists(*InPath)
```

<a id="sym-1200365"></a>

## FPaths::DirectoryExists

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1152 · function

```
bool FPaths::DirectoryExists(const FString & InPath)
```

AST · строки 1152–1155

```
1154 Возвращает IFileManager::Get().DirectoryExists(*InPath)
```

<a id="sym-1200366"></a>

## FPaths::IsDrive

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1157 · function

```
bool FPaths::IsDrive(const FString & InPath)
```

AST · строки 1157–1256

```
1159 Объявляет — FString ConvertedPathString = InPath;
1161 Записывает в ConvertedPathString значение ConvertedPathString.Replace(TEXT("/"), TEXT("\\"), ESearchCase::CaseSensitive)
1162 Объявляет — const TCHAR* ConvertedPath= *ConvertedPathString;
1165 Если (ConvertedPath[0] == TCHAR(0))
1167   Возвращает true
1169 Иначе
1169   Если (FChar::ToUpper(ConvertedPath[0])!=FChar::ToLower(ConvertedPath[0]) && ConvertedPath[1]==TEXT(':') && ConvertedPath[2]==0)
1171     Возвращает true
1173   Иначе
1173     Если (FCString::Strcmp(ConvertedPath,TEXT("\\"))==0)
1175       Возвращает true
1177     Иначе
1177       Если (FCString::Strcmp(ConvertedPath,TEXT("\\\\"))==0)
1179         Возвращает true
1181       Иначе
1181         Если (ConvertedPath[0]==TEXT('\\') && ConvertedPath[1]==TEXT('\\') && !FCString::Strchr(ConvertedPath+2,TEXT('\\')))
1183           Возвращает true
1185         Иначе
1189           Объявляет — FString TempPath(ConvertedPath);
1191           Если (TempPath.Find(TEXT("\\"), ESearchCase::CaseSensitive, ESearchDir::FromEnd) != (TempPath.Len() - 1))
1193             Обновляет TempPath операцией += с TEXT("\\")
1196           Объявляет — FString CheckPath;
1197           Объявляет — int32 ColonSlashIndex = TempPath.Find(TEXT(":\\"), ESearchCase::CaseSensitive);
1198           Если (ColonSlashIndex != INDEX_NONE)
1201             Записывает в CheckPath значение TempPath.Right(TempPath.Len() - ColonSlashIndex - 2)
1203           Иначе
1206             Если (TempPath.StartsWith(TEXT("\\\\"), ESearchCase::CaseSensitive) == true)
1208               Записывает в CheckPath значение TempPath.Right(TempPath.Len() - 2)
1210               Объявляет — int32 SlashIndex = CheckPath.Find(TEXT("\\"), ESearchCase::CaseSensitive);
1211               Если (SlashIndex != INDEX_NONE)
1213                 Вызывает CheckPath.RightInline(CheckPath.Len() - SlashIndex - 1, EAllowShrinking::No)
1215               Иначе
1217                 Вызывает CheckPath.Reset()
1222           Если (CheckPath.Len() > 0)
1225             Вызывает CheckPath.ReplaceInline(TEXT("\\\\"), TEXT("\\"), ESearchCase::CaseSensitive)
1227             Объявляет — int32 CheckCount = 0;
1228             Объявляет — int32 SlashIndex = CheckPath.Find(TEXT("\\"), ESearchCase::CaseSensitive);
1229             Цикл с условием — while (SlashIndex != INDEX_NONE)
1231               Объявляет — FString FolderName = CheckPath.Left(SlashIndex);
1232               Если (FolderName == TEXT(".."))
1235                 Операция — CheckCount--
1237               Иначе
1240                 Операция — CheckCount++
1242               Вызывает CheckPath.RightInline(CheckPath.Len() - SlashIndex - 1, EAllowShrinking::No)
1243               Записывает в SlashIndex значение CheckPath.Find(TEXT("\\"), ESearchCase::CaseSensitive)
1246             Если (CheckCount <= 0)
1249               Возвращает true
1255 Возвращает false
```

<a id="sym-1200367"></a>

## FPaths::GameFeatureRootPrefix

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1259 · function

```
const TCHAR * FPaths::GameFeatureRootPrefix()
```

Возвращает результат TEXT с аргументами "root:/". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1259–1262

```
1261 Возвращает TEXT("root:/")
```

<a id="sym-1200368"></a>

## FPaths::IsRelative

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1265 · function

```
bool FPaths::IsRelative(const FString & InPath)
```

AST с фрагментами · строки 1265–1280

```
1268 Объявляет — const uint32 PathLen = InPath.Len();
1269 Объявляет — const bool IsRooted = PathLen && ((InPath[0] == '/') || // Root of the current directory on Windows, root on UNIX-likes. Also covers "\\", considering normalization replaces "\\" with "//". (PathLen >= 2 && ( // Check it's safe to access InPath[1]!
			((InPath[0] == '\\') && (InPath[1] == '\\'))					// Root of the current directory on Windows. Also covers "\\" for UNC or "network" paths.
			|| (InPath[1] == ':' && FChar::IsAlpha(InPath[0])) // Starts with "<DriveLetter>:" #if WITH_EDITOR || (InPath.StartsWith(GameFeatureRootPrefix(), ESearchCase::IgnoreCase)) #endif // WITH_EDITOR )) );
1279 Возвращает !IsRooted
```

<a id="sym-1200369"></a>

## FPaths::PlatformIndependentNormalizePath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1282 · function

```
void FPaths::PlatformIndependentNormalizePath(FString & Path,bool bRemoveDuplicateSlashes,int32 & OutFirstColonIndex,int32 & OutFirstSlashIndex)
```

AST · строки 1282–1330

```
1285 Объявляет — TCHAR* Start = Path.GetCharArray().GetData();
1286 Объявляет — TCHAR* ReadHead = Start;
1287 Объявляет — TCHAR* WriteHead = Start;
1288 Объявляет — TCHAR* End = ReadHead + Path.Len();
1289 Записывает в OutFirstColonIndex значение INDEX_NONE
1290 Записывает в OutFirstSlashIndex значение INDEX_NONE
1292 Цикл с условием — while (ReadHead < End)
1294   Объявляет — TCHAR C = *ReadHead++;
1295   Объявляет — bool bWrite = true;
1298   Если (C == '\\')
1300     Записывает в C значение '/'
1304   Если (C == '/' && OutFirstSlashIndex == INDEX_NONE)
1306     Записывает в OutFirstSlashIndex значение static_cast<int32>(WriteHead - Start)
1308   Если (C == ':' && OutFirstColonIndex == INDEX_NONE)
1310     Записывает в OutFirstColonIndex значение static_cast<int32>(WriteHead - Start)
1314   Если (bRemoveDuplicateSlashes && C == '/' && WriteHead > Start && WriteHead[-1] == '/')
1316     Записывает в bWrite значение false
1319   Если (bWrite)
1321     Записывает в *WriteHead++ значение C
1325 Если (WriteHead < End)
1327   Записывает в *WriteHead++ значение TEXT('\0')
1328   Вызывает Path.TrimToNullTerminator()
```

<a id="sym-1200370"></a>

## FPaths::NormalizeFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1332 · function

```
void FPaths::NormalizeFilename(FString & InPath)
```

AST · строки 1332–1339

```
1334 Объявляет — int32 FirstColonIndex;
1335 Объявляет — int32 FirstSlashIndex;
1336 Вызывает PlatformIndependentNormalizePath(InPath, false /* bRemoveDuplicateSlashes */, FirstColonIndex, FirstSlashIndex)
1338 Вызывает FPlatformMisc::NormalizePath(InPath)
```

<a id="sym-1200371"></a>

## FPaths::NormalizeDirectoryName

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1341 · function

```
void FPaths::NormalizeDirectoryName(FString & InPath)
```

AST · строки 1341–1358

```
1343 Объявляет — int32 FirstColonIndex;
1344 Объявляет — int32 FirstSlashIndex;
1345 Вызывает PlatformIndependentNormalizePath(InPath, false /* bRemoveDuplicateSlashes */, FirstColonIndex, FirstSlashIndex)
1347 Если (InPath.EndsWith(TEXT("/"), ESearchCase::CaseSensitive) && !InPath.EndsWith(TEXT("//"), ESearchCase::CaseSensitive) && !InPath.EndsWith(TEXT(":/"), ESearchCase::CaseSensitive))
1352   Записывает в InPath.GetCharArray()[InPath.Len() - 1] значение TEXT('\0')
1354   Вызывает InPath.TrimToNullTerminator()
1357 Вызывает FPlatformMisc::NormalizePath(InPath)
```

<a id="sym-1200372"></a>

## FPaths::CollapseRelativeDirectories

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1360 · function

```
bool FPaths::CollapseRelativeDirectories(FString & InPath,bool bCollapseAllPossible)
```

AST · строки 1360–1365

```
1362 Объявляет — bool bAllCollapsed;
1363 Вызывает UE4PathViews_Private::CollapseRelativeDirectoriesImpl(InPath, bCollapseAllPossible, bAllCollapsed)
1364 Возвращает bAllCollapsed
```

<a id="sym-1200373"></a>

## FPaths::RemoveDuplicateSlashes

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1367 · function

```
FString FPaths::RemoveDuplicateSlashes(const FString & InPath)
```

AST · строки 1367–1372

```
1369 Объявляет — FString Result = InPath;
1370 Вызывает RemoveDuplicateSlashes(Result)
1371 Возвращает MoveTemp(Result)
```

<a id="sym-1200374"></a>

## FPaths::RemoveDuplicateSlashes

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1374 · function

```
void FPaths::RemoveDuplicateSlashes(FString & InPath)
```

AST · строки 1374–1410

```
1376 Объявляет — TCHAR* Text = InPath.GetCharArray().GetData();
1377 Если (!Text)
1379   Завершает вызов без значения
1381 Объявляет — const TCHAR* const TwoSlashStr = TEXT("//");
1382 Объявляет — const TCHAR SlashChr = TEXT('/');
1384 Объявляет — TCHAR* const EditStart = TCString<TCHAR>::Strstr(Text, TwoSlashStr);
1385 Если (!EditStart)
1387   Завершает вызов без значения
1389 Объявляет — const TCHAR* const TextEnd = Text + InPath.Len();
1392 Объявляет — TCHAR* Write = EditStart + 1;
1393 Объявляет — const TCHAR* Read = Write + 1;
1395 Цикл — for (; Read < TextEnd; ++Read)
1397   Объявляет — TCHAR NextChar = *Read;
1398   Если (Write[-1] != SlashChr || NextChar != SlashChr)
1400     Записывает в *Write++ значение NextChar
1402   Иначе
1408 Записывает в *Write значение TEXT('\0')
1409 Вызывает InPath.TrimToNullTerminator()
```

<a id="sym-1200375"></a>

## FPaths::CreateStandardFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1412 · function

```
FString FPaths::CreateStandardFilename(const FString & InPath)
```

AST · строки 1412–1508

```
1415 Если (InPath.Len() == 0)
1417   Объявляет — FString BaseDir = FPlatformProcess::BaseDir();
1419   Если (BaseDir.Len() == 0)
1420     Возвращает BaseDir
1421   Возвращает FPaths::CreateStandardFilename(BaseDir)
1427 Если (InPath.StartsWith(TEXTVIEW("\\\\")))
1429   Возвращает InPath
1433 Объявляет — FString NormalizedPath = InPath;
1434 Объявляет — int32 ColonIndex = -1;
1435 Объявляет — int32 SlashIndex = -1;
1436 Вызывает PlatformIndependentNormalizePath(NormalizedPath, true /* bRemoveDuplicateSlashes */, ColonIndex, SlashIndex)
1437 Объявляет — bool bHasVolumeSpecifier = ColonIndex > 0 && (SlashIndex < 0 || ColonIndex < SlashIndex);
1439 Объявляет — const TCHAR* RootDirectory = FPlatformMisc::RootDir();
1440 Объявляет — const FStringView RootDirectoryView(RootDirectory);
1445 Объявляет — bool bCannotBeStandardized = bHasVolumeSpecifier && !NormalizedPath.StartsWith(RootDirectoryView);
1447 Обновляет bCannotBeStandardized операцией |= с SlashIndex == 0 && !NormalizedPath.StartsWith(RootDirectoryView)
1450 Если (bCannotBeStandardized)
1452   Вызывает FPlatformMisc::NormalizePath(NormalizedPath)
1453   Вызывает CollapseRelativeDirectories(NormalizedPath, true /* bCollapseAllPossible */)
1454   Возвращает NormalizedPath
1458 Объявляет — const FString& RelativePathToRoot = FPaths::GetRelativePathToRoot();
1459 Если (NormalizedPath.StartsWith(RelativePathToRoot))
1461   Вызывает FPlatformMisc::NormalizePath(NormalizedPath)
1462   Вызывает CollapseRelativeDirectories(NormalizedPath, true /* bCollapseAllPossible */)
1468   Объявляет — FStringView Suffix = FStringView(NormalizedPath).RightChop(RelativePathToRoot.Len());
1469   Если (Suffix.Len() > 0 && Suffix[0] == '/')
1471     Записывает в Suffix значение Suffix.RightChop(1)
1473   Если (!Suffix.StartsWith(TEXT("..")))
1475     Возвращает NormalizedPath
1486 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(NormalizedPath);
1487 Если (!FullPath.StartsWith(RootDirectoryView))
1492   Если (FullPath.Contains(RootDirectoryView))
1497     Вызывает UE_LOGF(LogPaths, Warning, "CreateStandardFilename: Unexpected: InPath '%ls' transformed to '%ls' which contains but does not start with '%.*ls'.", *InPath, *FullPath, RootDirectoryView.Len(), RootDirectoryView.GetData())
1501   Возвращает FullPath
1504 Вызывает NormalizedPath.Reset()
1505 Обновляет NormalizedPath операцией += с RelativePathToRoot
1506 Обновляет NormalizedPath операцией += с FStringView(FullPath).RightChop(RootDirectoryView.Len())
1507 Возвращает NormalizedPath
```

<a id="sym-1200376"></a>

## FPaths::MakeStandardFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1510 · function

```
void FPaths::MakeStandardFilename(FString & InPath)
```

AST · строки 1510–1513

```
1512 Записывает в InPath значение FPaths::CreateStandardFilename(InPath)
```

<a id="sym-1200377"></a>

## FPaths::MakePlatformFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1515 · function

```
void FPaths::MakePlatformFilename(FString & InPath)
```

AST · строки 1515–1519

```
1517 Вызывает InPath.ReplaceInline(TEXT( "\\" ), FPlatformMisc::GetDefaultPathSeparator(), ESearchCase::CaseSensitive)
1518 Вызывает InPath.ReplaceInline(TEXT( "/" ), FPlatformMisc::GetDefaultPathSeparator(), ESearchCase::CaseSensitive)
```

<a id="sym-1200378"></a>

## FPaths::MakePathRelativeTo

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1521 · function

```
bool FPaths::MakePathRelativeTo(FString & InPath,const TCHAR * InRelativeTo)
```

AST · строки 1521–1582

```
1523 Объявляет — FString Target = FPaths::ConvertRelativePathToFull(InPath);
1524 Объявляет — FString Source = FPaths::GetPath(FPaths::ConvertRelativePathToFull(InRelativeTo));
1526 Вызывает Source.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
1527 Вызывает Target.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
1529 Объявляет — const UE::String::EParseTokensOptions ParseOptions = UE::String::EParseTokensOptions::IgnoreCase | UE::String::EParseTokensOptions::SkipEmpty;
1531 Объявляет — TArray<FStringView, TInlineAllocator<16>> TargetArrayBuffer;
1532 Вызывает UE::String::ParseTokens(Target, TEXTVIEW("/"), TargetArrayBuffer, ParseOptions)
1533 Объявляет — TArrayView<FStringView> TargetArray(TargetArrayBuffer);
1534 Объявляет — TArray<FStringView, TInlineAllocator<16>> SourceArrayBuffer;
1535 Вызывает UE::String::ParseTokens(Source, TEXTVIEW("/"), SourceArrayBuffer, ParseOptions)
1536 Объявляет — TArrayView<FStringView> SourceArray(SourceArrayBuffer);
1538 Если (TargetArray.Num() && SourceArray.Num())
1541   Если ((TargetArray[0].Len() > 1) && (TargetArray[0][1] == TEXT(':')) && (SourceArray[0].Len() > 1) && (SourceArray[0][1] == TEXT(':')))
1543     Если (FChar::ToUpper(TargetArray[0][0]) != FChar::ToUpper(SourceArray[0][0]))
1546       Возвращает false
1551 Цикл с условием — while (TargetArray.Num() && SourceArray.Num() && TargetArray[0] == SourceArray[0])
1553   Вызывает TargetArray.RightChopInline(1)
1554   Вызывает SourceArray.RightChopInline(1)
1557 Объявляет — FStringView ParentDirSeparator = TEXTVIEW("../");
1558 Объявляет — FStringView DirSeparator = TEXTVIEW("/");
1559 Объявляет — int32 ResultsLen = SourceArray.Num() * ParentDirSeparator.Len() + (FMath::Max(TargetArray.Num(),1) - 1)*DirSeparator.Len();
1560 Перебор — for (const FStringView& TargetDir : TargetArray)
1562   Обновляет ResultsLen операцией += с TargetDir.Len()
1565 Объявляет — FString Result;
1566 Вызывает Result.Reserve(ResultsLen)
1567 Цикл — for (int32 Index = 0; Index < SourceArray.Num(); Index++)
1569   Обновляет Result операцией += с ParentDirSeparator
1571 Цикл — for (int32 Index = 0; Index < TargetArray.Num(); Index++)
1573   Обновляет Result операцией += с TargetArray[Index]
1574   Если (Index + 1 < TargetArray.Num())
1576     Обновляет Result операцией += с DirSeparator
1580 Записывает в InPath значение MoveTemp(Result)
1581 Возвращает true
```

<a id="sym-1200379"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1584 · function

```
FString FPaths::ConvertRelativePathToFull(const FString & InPath)
```

AST · строки 1584–1587

```
1586 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(FStringView(FPlatformProcess::BaseDir()), FString(InPath))
```

<a id="sym-1200380"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1589 · function

```
FString FPaths::ConvertRelativePathToFull(FString && InPath)
```

AST · строки 1589–1592

```
1591 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(FStringView(FPlatformProcess::BaseDir()), MoveTemp(InPath))
```

<a id="sym-1200381"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1594 · function

```
FString FPaths::ConvertRelativePathToFull(const FString & BasePath,const FString & InPath)
```

AST · строки 1594–1597

```
1596 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(BasePath, CopyTemp(InPath))
```

<a id="sym-1200382"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1599 · function

```
FString FPaths::ConvertRelativePathToFull(const FString & BasePath,FString && InPath)
```

AST · строки 1599–1602

```
1601 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(BasePath, MoveTemp(InPath))
```

<a id="sym-1200383"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1604 · function

```
FString FPaths::ConvertRelativePathToFull(FString && BasePath,const FString & InPath)
```

AST · строки 1604–1607

```
1606 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(MoveTemp(BasePath), CopyTemp(InPath))
```

<a id="sym-1200384"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1609 · function

```
FString FPaths::ConvertRelativePathToFull(FString && BasePath,FString && InPath)
```

AST · строки 1609–1612

```
1611 Возвращает UE4Paths_Private::ConvertRelativePathToFullInternal(MoveTemp(BasePath), MoveTemp(InPath))
```

<a id="sym-1200385"></a>

## FPaths::ConvertToSandboxPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1614 · function

```
FString FPaths::ConvertToSandboxPath(const FString & InPath,const TCHAR * InSandboxName)
```

AST · строки 1614–1632

```
1616 Объявляет — FString SandboxDirectory = FPaths::SandboxesDir() / InSandboxName;
1617 Вызывает FPaths::NormalizeFilename(SandboxDirectory)
1619 Объявляет — FString RootDirectory = FPaths::RootDir();
1620 Вызывает FPaths::CollapseRelativeDirectories(RootDirectory)
1621 Вызывает FPaths::NormalizeFilename(RootDirectory)
1623 Объявляет — FString SandboxPath = FPaths::ConvertRelativePathToFull(InPath);
1624 Если (!SandboxPath.StartsWith(RootDirectory))
1626   Вызывает UE_LOGF(LogInit, Fatal, "%ls does not start with %ls so this is not a valid sandbox path.", *SandboxPath, *RootDirectory)
1628 Вызывает check(SandboxPath.StartsWith(RootDirectory))
1629 Вызывает SandboxPath.ReplaceInline(*RootDirectory, *SandboxDirectory)
1631 Возвращает SandboxPath
```

<a id="sym-1200386"></a>

## FPaths::ConvertFromSandboxPath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1634 · function

```
FString FPaths::ConvertFromSandboxPath(const FString & InPath,const TCHAR * InSandboxName)
```

AST · строки 1634–1644

```
1636 Объявляет — FString SandboxDirectory = FPaths::SandboxesDir() / InSandboxName;
1637 Вызывает FPaths::NormalizeFilename(SandboxDirectory)
1638 Объявляет — FString RootDirectory = FPaths::RootDir();
1640 Объявляет — FString SandboxPath(InPath);
1641 Вызывает check(SandboxPath.StartsWith(SandboxDirectory))
1642 Вызывает SandboxPath.ReplaceInline(*SandboxDirectory, *RootDirectory)
1643 Возвращает SandboxPath
```

<a id="sym-1200387"></a>

## FPaths::CreateTempFilename

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1646 · function

```
FString FPaths::CreateTempFilename(const TCHAR * Path,const TCHAR * Prefix,const TCHAR * Extension)
```

AST · строки 1646–1656

```
1648 Объявляет — FString UniqueFilename;
1649 Тело цикла — do
1651   Записывает в UniqueFilename значение FPaths::Combine(Path, *FString::Printf(TEXT("%s%s%s"), Prefix, *FGuid::NewGuid().ToString(), Extension))
1649 Условие продолжения — (IFileManager::Get().FileSize(*UniqueFilename) >= 0)
1655 Возвращает UniqueFilename
```

<a id="sym-1200388"></a>

## FPaths::GetInvalidFileSystemChars

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1658 · function

```
FString FPaths::GetInvalidFileSystemChars()
```

AST · строки 1658–1666

```
1664 Объявляет — static const TCHAR* RestrictedChars = TEXT("/?:&\\*\"<>|%#@^");
1665 Возвращает RestrictedChars
```

<a id="sym-1200389"></a>

## FPaths::MakeValidFileName

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1668 · function

```
FString FPaths::MakeValidFileName(const FString & InString,const TCHAR InReplacementChar)
```

AST · строки 1668–1729

```
1670 Объявляет — const FString RestrictedChars = GetInvalidFileSystemChars();
1672 Объявляет — const int InLen = InString.Len();
1674 Объявляет — TArray<TCHAR> Output;
1675 Вызывает Output.AddUninitialized(InLen + 1)
1678 Цикл — for (int i = 0; i < InLen; i++)
1680   Объявляет — int32 Unused = 0;
1681   Если (RestrictedChars.FindChar(InString[i], Unused))
1683     Записывает в Output[i] значение InReplacementChar
1685   Иначе
1687     Записывает в Output[i] значение InString[i]
1691 Записывает в Output[InLen] значение TEXT('\0')
1693 Если (InReplacementChar == 0)
1695   Объявляет — int CurrentChar = 0;
1698   Объявляет — int iFill = 0;
1699   Цикл — for (int iChar = 0; iChar < InLen; iChar++)
1701     Если (Output[iChar] == 0)
1704       Если (iFill < iChar)
1706         Записывает в iFill значение iChar
1710       Цикл с условием — while (++iFill < InLen)
1712         Если (Output[iFill] != 0)
1714           Выходит из ближайшего цикла или switch — break;
1718       Если (iFill < InLen)
1721         Записывает в Output[iChar] значение Output[iFill]
1722         Записывает в Output[iFill] значение TEXT('\0')
1728 Возвращает FString(Output.GetData())
```

<a id="sym-1200390"></a>

## FPaths::ValidatePath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1731 · function

```
bool FPaths::ValidatePath(const FString & InPath,FText * OutReason)
```

AST · строки 1731–1839

```
1733 Объявляет — const FString RestrictedChars = GetInvalidFileSystemChars();
1734 Объявляет — static const TCHAR* RestrictedNames[] = { TEXT("CON"), TEXT("PRN"), TEXT("AUX"), TEXT("CLOCK$"), TEXT("NUL"), TEXT("COM1"), TEXT("COM2"), TEXT("COM3"), TEXT("COM4"), TEXT("COM5"), TEXT("COM6"), TEXT("COM7"), TEXT("COM8"), TEXT("COM9"), TEXT("LPT1"), TEXT("LPT2"), TEXT("LPT3"), TEXT("LPT4"), TEXT("LPT5"), TEXT("LPT6"), TEXT("LPT7"), TEXT("LPT8"), TEXT("LPT9") };
1738 Объявляет — FString Standardized = InPath;
1739 Вызывает NormalizeFilename(Standardized)
1740 Вызывает CollapseRelativeDirectories(Standardized)
1743 Если (Standardized.StartsWith(TEXT("//")))
1745   Вызывает Standardized.RightChopInline(1, EAllowShrinking::No)
1746   Вызывает RemoveDuplicateSlashes(Standardized)
1747   Записывает в Standardized значение TEXT("/") + MoveTemp(Standardized)
1749 Иначе
1751   Вызывает RemoveDuplicateSlashes(Standardized)
1756 Объявляет — bool bResult = true;
1757 Объявляет — bool bAllowNextTokenToBeDrive = true;
1758 Вызывает FPathViews::IterateComponents(Standardized, [&bAllowNextTokenToBeDrive,&Standardized,&RestrictedChars,&bResult,&OutReason] (FStringView PathPart) { if (!bResult) { // Keep the first error and stop validating return; } bool bAllowDrive = bAllowNextTokenToBeDrive; bAllowNextTokenToBeDrive = false; if (PathPart.IsEmpty()) { // We can get an empty path part due to duplicate slashes at the beginning or a // a terminating slash return; } // Check for invalid characters FString MatchedInvalidChars; for (TCHAR InvalidCharacter : RestrictedChars) { int32 UnusedIndex; if (PathPart.FindChar(InvalidCharacter, UnusedIndex)) { if (InvalidCharacter == ':' && bAllowDrive && IsDrive(FString(PathPart))) { // Colons are allowed in drive specifiers continue; } if (InvalidCharacter == '?') { int64 StartPos = PathPart.GetData() - *Standardized; if (StartPos < 0 || StartPos > int64(Standardized.Len())) { StartPos = INDEX_NONE; } // ? is allowed at the beginning of the path to support windows-style long paths: "\\?\K:\LongPath" if (StartPos == 2 && PathPart.Len() == 1 && Standardized.StartsWith(TEXT("//")) && Standardized.Len() > 4 && Standardized[3] == '/') { // Also allow a drive specifier in the next pathpart bAllowNextTokenToBeDrive = true; continue; } } MatchedInvalidChars += InvalidCharacter; } } if (MatchedInvalidChars.Len()) { if (OutReason) { FFormatNamedArguments Args; Args.Add(TEXT("IllegalPathCharacters"), FText::FromString(MatchedInvalidChars)); *OutReason = FText::Format(NSLOCTEXT("Core", "PathContainsInvalidCharacters", "Path may not contain the following characters: {IllegalPathCharacters}"), Args); } bResult = false; return; } // Check for reserved names for (const TCHAR* RestrictedName : RestrictedNames) { if (PathPart.Equals(RestrictedName, ESearchCase::IgnoreCase)) { if (OutReason) { FFormatNamedArguments Args; Args.Add(TEXT("RestrictedName"), FText::FromString(RestrictedName)); *OutReason = FText::Format(NSLOCTEXT("Core", "PathContainsRestrictedName", "Path may not contain a restricted name: {RestrictedName}"), Args); } bResult = false; return; } } })
1838 Возвращает bResult
```

<a id="sym-1200391"></a>

## FPaths::ValidatePath::__anon86e0f0660502

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1761 · function

```
FPaths::ValidatePath::__anon86e0f0660502(FStringView PathPart)
```

Лямбда AST · строки 1761–1836

```
1759 Захват лямбды — [&bAllowNextTokenToBeDrive,&Standardized,&RestrictedChars,&bResult,&OutReason]
1762 Если (!bResult)
1765   Завершает вызов без значения
1767 Объявляет — bool bAllowDrive = bAllowNextTokenToBeDrive;
1768 Записывает в bAllowNextTokenToBeDrive значение false
1769 Если (PathPart.IsEmpty())
1773   Завершает вызов без значения
1777 Объявляет — FString MatchedInvalidChars;
1778 Перебор — for (TCHAR InvalidCharacter : RestrictedChars)
1780   Объявляет — int32 UnusedIndex;
1781   Если (PathPart.FindChar(InvalidCharacter, UnusedIndex))
1783     Если (InvalidCharacter == ':' && bAllowDrive && IsDrive(FString(PathPart)))
1786       Переходит к следующей итерации — continue;
1788     Если (InvalidCharacter == '?')
1790       Объявляет — int64 StartPos = PathPart.GetData() - *Standardized;
1791       Если (StartPos < 0 || StartPos > int64(Standardized.Len()))
1793         Записывает в StartPos значение INDEX_NONE
1796       Если (StartPos == 2 && PathPart.Len() == 1 && Standardized.StartsWith(TEXT("//")) && Standardized.Len() > 4 && Standardized[3] == '/')
1800         Записывает в bAllowNextTokenToBeDrive значение true
1801         Переходит к следующей итерации — continue;
1805     Обновляет MatchedInvalidChars операцией += с InvalidCharacter
1809 Если (MatchedInvalidChars.Len())
1811   Если (OutReason)
1813     Объявляет — FFormatNamedArguments Args;
1814     Вызывает Args.Add(TEXT("IllegalPathCharacters"), FText::FromString(MatchedInvalidChars))
1815     Записывает в *OutReason значение FText::Format(NSLOCTEXT("Core", "PathContainsInvalidCharacters", "Path may not contain the following characters: {IllegalPathCharacters}"), Args)
1817   Записывает в bResult значение false
1818   Завершает вызов без значения
1822 Перебор — for (const TCHAR* RestrictedName : RestrictedNames)
1824   Если (PathPart.Equals(RestrictedName, ESearchCase::IgnoreCase))
1826     Если (OutReason)
1828       Объявляет — FFormatNamedArguments Args;
1829       Вызывает Args.Add(TEXT("RestrictedName"), FText::FromString(RestrictedName))
1830       Записывает в *OutReason значение FText::Format(NSLOCTEXT("Core", "PathContainsRestrictedName", "Path may not contain a restricted name: {RestrictedName}"), Args)
1832     Записывает в bResult значение false
1833     Завершает вызов без значения
```

<a id="sym-1200392"></a>

## FPaths::Split

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1841 · function

```
void FPaths::Split(const FString & InPath,FString & PathPart,FString & FilenamePart,FString & ExtensionPart)
```

AST · строки 1841–1851

```
1843 Объявляет — FStringView PathView;
1844 Объявляет — FStringView FilenameView;
1845 Объявляет — FStringView ExtensionView;
1847 Вызывает FPathViews::Split(InPath, PathView, FilenameView, ExtensionView)
1848 Записывает в PathPart значение PathView
1849 Записывает в FilenamePart значение FilenameView
1850 Записывает в ExtensionPart значение ExtensionView
```

<a id="sym-1200393"></a>

## FPaths::GetRelativePathToRoot

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1853 · function

```
const FString & FPaths::GetRelativePathToRoot()
```

Границы Ctags · строки 1853–1876

```
1855 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
1857 Если (!StaticData.bRelativePathToRootInitialized)
1859   Объявляет — FString RootDirectory = FPaths::RootDir();
1860   Объявляет — FString BaseDirectory = FPlatformProcess::BaseDir();
1863   Записывает в StaticData.RelativePathToRoot значение RootDirectory
1864   Вызывает FPaths::MakePathRelativeTo(StaticData.RelativePathToRoot, *BaseDirectory)
1867   Если ((StaticData.RelativePathToRoot.Len() > 0) && (StaticData.RelativePathToRoot.EndsWith(TEXT("/"), ESearchCase::CaseSensitive) == false) && (StaticData.RelativePathToRoot.EndsWith(TEXT("\\"), ESearchCase::CaseSensitive) == false))
1869     Обновляет StaticData.RelativePathToRoot операцией += с TEXT("/")
1872   Записывает в StaticData.bRelativePathToRootInitialized значение true
1875 Возвращает StaticData.RelativePathToRoot
```

<a id="sym-1200394"></a>

## FPaths::CombineInternal

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1878 · function

```
FString FPaths::CombineInternal(const FStringView * Paths,int32 NumPaths)
```

AST · строки 1878–1898

```
1880 Вызывает check(Paths && NumPaths > 0)
1882 Объявляет — int32 CombinedPathLen = 0;
1883 Цикл — for (int32 i=0; i < NumPaths; ++i)
1885   Обновляет CombinedPathLen операцией += с Paths[i].Len() + 1
1888 Объявляет — FString CombinedPath;
1889 Вызывает CombinedPath.Reserve(CombinedPathLen)
1890 Обновляет CombinedPath операцией += с Paths[0]
1892 Цикл — for (int32 i=1; i < NumPaths; ++i)
1894   Обновляет CombinedPath операцией /= с Paths[i]
1897 Возвращает CombinedPath
```

<a id="sym-1200395"></a>

## FPaths::IsSamePath

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1900 · function

```
bool FPaths::IsSamePath(const FString & PathA,const FString & PathB)
```

AST · строки 1900–1913

```
1902 Объявляет — FString TmpA = FPaths::ConvertRelativePathToFull(PathA);
1903 Объявляет — FString TmpB = FPaths::ConvertRelativePathToFull(PathB);
1905 Вызывает FPaths::RemoveDuplicateSlashes(TmpA)
1906 Вызывает FPaths::RemoveDuplicateSlashes(TmpB)
1908 Ветка препроцессора — #if PLATFORM_MICROSOFT
1909   Возвращает FCString::Stricmp(*TmpA, *TmpB) == 0
1910   Ветка препроцессора — #else
1911     Возвращает FCString::Strcmp(*TmpA, *TmpB) == 0
```

<a id="sym-1200396"></a>

## FPaths::IsUnderDirectory

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1915 · function

```
bool FPaths::IsUnderDirectory(const FString & InPath,const FString & InDirectory)
```

AST · строки 1915–1932

```
1917 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(InPath);
1919 Объявляет — FString Directory = FPaths::ConvertRelativePathToFull(InDirectory);
1920 Если (Directory.EndsWith(TEXT("/")))
1922   Вызывает Directory.RemoveAt(Directory.Len() - 1)
1925 Ветка препроцессора — #if PLATFORM_MICROSOFT
1926   Объявляет — int Compare = FCString::Strnicmp(*Path, *Directory, Directory.Len());
1927   Ветка препроцессора — #else
1928     Объявляет — int Compare = FCString::Strncmp(*Path, *Directory, Directory.Len());
1931 Возвращает Compare == 0 && (Path.Len() == Directory.Len() || Path[Directory.Len()] == TEXT('/'))
```

<a id="sym-1200397"></a>

## FPaths::TearDown

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1935 · function

```
void FPaths::TearDown()
```

AST · строки 1935–1938

```
1937 Вызывает TLazySingleton<FStaticData>::TearDown()
```

<a id="sym-1200398"></a>

## FPaths::CustomUserDirArgument

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1940 · function

```
const FString & FPaths::CustomUserDirArgument()
```

Границы Ctags · строки 1940–1966

```
1942 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
1944 Если (!StaticData.bUserDirArgInitialized)
1948   Вызывает FParse::Value(FCommandLine::Get(), TEXT("UserDir="), StaticData.UserDirArg)
1949   Записывает в StaticData.bUserDirArgInitialized значение true
1951   Если (StaticData.UserDirArg.IsEmpty() == false)
1953     Если (FPaths::IsRelative(StaticData.UserDirArg))
1955       Записывает в StaticData.UserDirArg значение FPaths::Combine(*FPaths::ProjectDir(), *StaticData.UserDirArg) + TEXT("/")
1957     Иначе
1959       Вызывает FPaths::NormalizeDirectoryName(StaticData.UserDirArg)
1960       Записывает в StaticData.UserDirArg значение StaticData.UserDirArg + TEXT("/")
1965 Возвращает StaticData.UserDirArg
```

<a id="sym-1200399"></a>

## FPaths::CustomShaderDirArgument

Source/Runtime/Core/Private/Misc/Paths.cpp, строка 1968 · function

```
const FString & FPaths::CustomShaderDirArgument()
```

Границы Ctags · строки 1968–1994

```
1970 Объявляет — FStaticData& StaticData = TLazySingleton<FStaticData>::Get();
1972 Если (!StaticData.bShaderDirInitialized)
1976   Вызывает FParse::Value(FCommandLine::Get(), TEXT("ShaderWorkingDir="), StaticData.ShaderDir)
1977   Записывает в StaticData.bShaderDirInitialized значение true
1979   Если (StaticData.ShaderDir.IsEmpty() == false)
1981     Если (FPaths::IsRelative(StaticData.ShaderDir))
1983       Записывает в StaticData.ShaderDir значение FPaths::Combine(*FPaths::ProjectDir(), *StaticData.ShaderDir) + TEXT("/")
1985     Иначе
1987       Вызывает FPaths::NormalizeDirectoryName(StaticData.ShaderDir)
1988       Записывает в StaticData.ShaderDir значение StaticData.ShaderDir + TEXT("/")
1993 Возвращает StaticData.ShaderDir
```

<a id="sym-1200400"></a>

## FPixelFormatInfo::FPixelFormatInfo

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 10 · function

```
FPixelFormatInfo::FPixelFormatInfo(EPixelFormat InUnrealFormat,const TCHAR * InName,int32 InBlockSizeX,int32 InBlockSizeY,int32 InBlockSizeZ,int32 InBlockBytes,int32 InNumComponents,bool InSupported)
```

AST · строки 10–29

```
19 Инициализирует — : Name(InName) , UnrealFormat(InUnrealFormat) , BlockSizeX(InBlockSizeX) , BlockSizeY(InBlockSizeY) , BlockSizeZ(InBlockSizeZ) , BlockBytes(InBlockBytes) , NumComponents(InNumComponents) , Supported(InSupported) , bIs24BitUnormDepthStencil(true)
28 Пустое тело функции.
```

<a id="sym-1200401"></a>

## FPixelFormatInfo::Get3DImageSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 153 · function

```
uint64 FPixelFormatInfo::Get3DImageSizeInBytes(uint32 InWidth,uint32 InHeight,uint32 InDepth) const
```

AST · строки 153–160

```
155 Объявляет — const uint64 WidthInBlocks = GetBlockCountForWidth(InWidth);
156 Объявляет — const uint64 HeightInBlocks = GetBlockCountForHeight(InHeight);
159 Возвращает InDepth * WidthInBlocks * HeightInBlocks * BlockBytes
```

<a id="sym-1200402"></a>

## FPixelFormatInfo::Get3DTextureMipSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 162 · function

```
uint64 FPixelFormatInfo::Get3DTextureMipSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InTextureDepth,uint32 InMipIndex) const
```

AST · строки 162–168

```
164 Объявляет — int32 MipWidth = FMath::Max((int32)InTextureWidth >> InMipIndex, 1);
165 Объявляет — int32 MipHeight = FMath::Max((int32)InTextureHeight >> InMipIndex, 1);
166 Объявляет — int32 MipDepth = FMath::Max((int32)InTextureDepth >> InMipIndex, 1);
167 Возвращает Get3DImageSizeInBytes(MipWidth, MipHeight, MipDepth)
```

<a id="sym-1200403"></a>

## FPixelFormatInfo::Get3DTextureSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 170 · function

```
uint64 FPixelFormatInfo::Get3DTextureSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InTextureDepth,uint32 InMipCount) const
```

AST · строки 170–184

```
172 Объявляет — uint64 Size = 0;
173 Объявляет — int32 MipWidth = InTextureWidth;
174 Объявляет — int32 MipHeight = InTextureHeight;
175 Объявляет — int32 MipDepth = InTextureDepth;
176 Цикл — for (uint32 MipIndex = 0; MipIndex < InMipCount; ++MipIndex)
178   Обновляет Size операцией += с Get3DImageSizeInBytes(MipWidth, MipHeight, MipDepth)
179   Записывает в MipWidth значение FMath::Max(MipWidth >> 1, 1)
180   Записывает в MipHeight значение FMath::Max(MipHeight >> 1, 1)
181   Записывает в MipDepth значение FMath::Max(MipDepth >> 1, 1)
183 Возвращает Size
```

<a id="sym-1200404"></a>

## FPixelFormatInfo::GetBlockCountForWidth

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 186 · function

```
uint64 FPixelFormatInfo::GetBlockCountForWidth(uint32 InWidth) const
```

AST · строки 186–197

```
189 Если (BlockSizeX > 0)
191   Возвращает (InWidth + BlockSizeX - 1) / BlockSizeX
193 Иначе
195   Возвращает 0
```

<a id="sym-1200405"></a>

## FPixelFormatInfo::GetBlockCountForHeight

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 200 · function

```
uint64 FPixelFormatInfo::GetBlockCountForHeight(uint32 InHeight) const
```

AST · строки 200–211

```
203 Если (BlockSizeY > 0)
205   Возвращает (InHeight + BlockSizeY - 1) / BlockSizeY
207 Иначе
209   Возвращает 0
```

<a id="sym-1200406"></a>

## FPixelFormatInfo::Get2DImageSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 213 · function

```
uint64 FPixelFormatInfo::Get2DImageSizeInBytes(uint32 InWidth,uint32 InHeight) const
```

AST · строки 213–218

```
215 Объявляет — const uint64 WidthInBlocks = GetBlockCountForWidth(InWidth);
216 Объявляет — const uint64 HeightInBlocks = GetBlockCountForHeight(InHeight);
217 Возвращает WidthInBlocks * HeightInBlocks * BlockBytes
```

<a id="sym-1200407"></a>

## FPixelFormatInfo::Get2DTextureMipSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 220 · function

```
uint64 FPixelFormatInfo::Get2DTextureMipSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InMipIndex) const
```

AST · строки 220–225

```
222 Объявляет — int32 MipWidth = FMath::Max((int32)InTextureWidth >> InMipIndex, 1);
223 Объявляет — int32 MipHeight = FMath::Max((int32)InTextureHeight >> InMipIndex, 1);
224 Возвращает Get2DImageSizeInBytes(MipWidth, MipHeight)
```

<a id="sym-1200408"></a>

## FPixelFormatInfo::Get2DTextureSizeInBytes

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 227 · function

```
uint64 FPixelFormatInfo::Get2DTextureSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InMipCount) const
```

AST · строки 227–239

```
229 Объявляет — uint64 Size = 0;
230 Объявляет — int32 MipWidth = InTextureWidth;
231 Объявляет — int32 MipHeight = InTextureHeight;
232 Цикл — for ( uint32 MipIndex=0; MipIndex < InMipCount; ++MipIndex )
234   Обновляет Size операцией += с Get2DImageSizeInBytes(MipWidth, MipHeight)
235   Записывает в MipWidth значение FMath::Max(MipWidth >> 1, 1)
236   Записывает в MipHeight значение FMath::Max(MipHeight >> 1, 1)
238 Возвращает Size
```

<a id="sym-1200409"></a>

## GetPixelFormatString

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 251 · function

```
const TCHAR * GetPixelFormatString(EPixelFormat InPixelFormat)
```

AST с фрагментами · строки 251–259

```
253 Выбор ветви — switch (InPixelFormat)
255   Вызывает FOREACH_ENUM_EPIXELFORMAT_CORE(CASE_ENUM_TO_TEXT)
256   Ветка default
257     Возвращает TEXT("PF_Unknown")
```

<a id="sym-1200410"></a>

## GetPixelFormatFromString

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 261 · function

```
EPixelFormat GetPixelFormatFromString(const TCHAR * InPixelFormatStr)
```

AST с фрагментами · строки 261–267

```
263 Операция — #define TEXT_TO_PIXELFORMAT(f) TEXT_TO_ENUM(f, InPixelFormatStr);
264 Вызывает FOREACH_ENUM_EPIXELFORMAT_CORE(TEXT_TO_PIXELFORMAT)
265 Операция — #undef TEXT_TO_PIXELFORMAT
266 Возвращает PF_Unknown
```

<a id="sym-1200411"></a>

## FValidatePixelFormats::FValidatePixelFormats

Source/Runtime/Core/Private/Misc/PixelFormat.cpp, строка 271 · function

```
FValidatePixelFormats::FValidatePixelFormats()
```

AST · строки 271–278

```
273 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(GPixelFormats); ++Index)
276   Вызывает checkf((EPixelFormat)Index == GPixelFormats[Index].UnrealFormat, TEXT("Missing entry for EPixelFormat %d"), (int32)Index)
```

<a id="sym-1200412"></a>

## FPreloadFileRegistry::Get

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 19 · function

```
FPreloadFileRegistry & FPreloadFileRegistry::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FPreloadFileRegistry Instance;
22 Возвращает Instance
```

<a id="sym-1200413"></a>

## __anonb448df0d0102

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 31 · function

```
__anonb448df0d0102
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Если (STATS)
31   Возвращает EDelayedRegisterRunPhase::StatSystemReady
31 Иначе
31   Возвращает EDelayedRegisterRunPhase::FileSystemReady
```

<a id="sym-1200414"></a>

## __anonb448df0d0202

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 31 · function

```
__anonb448df0d0202
```

Лямбда AST · строки 31–36

```
31 Захват лямбды — [this]
32 Записывает в bSystemNoLongerTakingRequests значение false
33 Ветка препроцессора — #if PLATFORM_CAN_ASYNC_PRELOAD_FILES
34   Вызывает KickOffRead()
```

<a id="sym-1200415"></a>

## FPreLoadFile::FPreLoadFile

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 30 · function

```
FPreLoadFile::FPreLoadFile(const TCHAR * InPath)
```

AST · строки 30–48

```
31 Инициализирует — : FDelayedAutoRegisterHelper([] { if constexpr (STATS) { return EDelayedRegisterRunPhase::StatSystemReady; } else { return EDelayedRegisterRunPhase::FileSystemReady; }}(), [this] { bSystemNoLongerTakingRequests = false; #if PLATFORM_CAN_ASYNC_PRELOAD_FILES KickOffRead(); #endif }) , bIsComplete(false) , bFailedToOpenInKickOff(false) , Data(nullptr) , FileSize(0) , Path(InPath) , CompletionEvent(nullptr)
44 Вызывает checkf(bSystemNoLongerTakingRequests == false, TEXT("Created a PreLoadFile object after it is no longer valid"))
45 Объявляет — FPreloadFileRegistry& Registry = FPreloadFileRegistry::Get();
46 Объявляет — FScopeLock Lock(&Registry.FileLock);
47 Вызывает Registry.Files.Add(Path, this)
```

<a id="sym-1200416"></a>

## FPreLoadFile::KickOffRead

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 50 · function

```
void FPreLoadFile::KickOffRead()
```

AST · строки 50–115

```
52 Вызывает SCOPED_BOOT_TIMING("FPreLoadFile::KickOffRead")
54 Если (Path.StartsWith(TEXT("{PROJECT}")))
56   Записывает в Path значение Path.Replace(TEXT("{PROJECT}"), *FPaths::ProjectDir())
60 Если (CompletionEvent == nullptr)
62   Записывает в CompletionEvent значение FPlatformProcess::GetSynchEventFromPool()
63   Вызывает check(CompletionEvent != nullptr)
66 Ветка препроцессора — #if PLATFORM_CAN_ASYNC_PRELOAD_FILES
67   Объявляет — FAsyncFileCallBack SizeCallbackFunction = [this](bool bWasCancelled, IAsyncReadRequest* SizeRequest) { FileSize = (int32)SizeRequest->GetSizeResults(); if (FileSize > 0) { FAsyncFileCallBack ReadCallbackFunction = [this](bool bWasCancelledInner, IAsyncReadRequest* ReadRequest) { Data = ReadRequest->GetReadResults(); CompletionEvent->Trigger(); }; AsyncReadHandle->ReadRequest(0, FileSize, EAsyncIOPriorityAndFlags::AIOP_High, &ReadCallbackFunction); } else { // it's possible pak files with the file weren't mounted yet, so note that we didn't find it, and try again in TakeOwnership time bFailedToOpenInKickOff = true; FileSize = -1; CompletionEvent->Trigger(); } };
90   Записывает в AsyncReadHandle значение FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*Path)
91   Записывает в SizeRequestHandle значение AsyncReadHandle->SizeRequest(&SizeCallbackFunction)
93   Ветка препроцессора — #else
95     Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*Path);
96     Если (Reader != nullptr)
98       Записывает в FileSize значение Reader->TotalSize()
99       Записывает в Data значение FMemory::Malloc(FileSize)
100       Вызывает Reader->Serialize(Data, FileSize)
101       Операция — delete Reader
102       Вызывает CompletionEvent->Trigger()
104     Иначе
109       Вызывает CompletionEvent->Trigger()
112       Записывает в bFailedToOpenInKickOff значение true
```

<a id="sym-1200417"></a>

## FPreLoadFile::KickOffRead::__anonb448df0d0302

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 68 · function

```
FPreLoadFile::KickOffRead::__anonb448df0d0302(bool bWasCancelled, IAsyncReadRequest* SizeRequest)
```

Лямбда AST · строки 68–88

```
67 Захват лямбды — [this]
69 Записывает в FileSize значение (int32)SizeRequest->GetSizeResults()
71 Если (FileSize > 0)
73   Объявляет — FAsyncFileCallBack ReadCallbackFunction = [this](bool bWasCancelledInner, IAsyncReadRequest* ReadRequest) { Data = ReadRequest->GetReadResults(); CompletionEvent->Trigger(); };
78   Вызывает AsyncReadHandle->ReadRequest(0, FileSize, EAsyncIOPriorityAndFlags::AIOP_High, &ReadCallbackFunction)
80 Иначе
83   Записывает в bFailedToOpenInKickOff значение true
85   Записывает в FileSize значение -1
86   Вызывает CompletionEvent->Trigger()
```

<a id="sym-1200418"></a>

## FPreLoadFile::KickOffRead::__anonb448df0d0302::__anonb448df0d0402

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 74 · function

```
FPreLoadFile::KickOffRead::__anonb448df0d0302::__anonb448df0d0402(bool bWasCancelledInner, IAsyncReadRequest* ReadRequest)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
75 Записывает в Data значение ReadRequest->GetReadResults()
76 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1200419"></a>

## FPreLoadFile::TakeOwnershipOfLoadedData

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 118 · function

```
void * FPreLoadFile::TakeOwnershipOfLoadedData(int64 * OutFileSize)
```

AST · строки 118–171

```
120 Если (CompletionEvent)
122   Если (CompletionEvent->Wait(0) == false)
125     Вызывает CompletionEvent->Wait()
130 Если (!CompletionEvent || bFailedToOpenInKickOff)
132   Вызывает check(CompletionEvent == nullptr || !CompletionEvent->IsManualReset())
134   Вызывает KickOffRead()
136   Вызывает check(CompletionEvent)
137   Если (CompletionEvent->Wait(0) == false)
140     Вызывает CompletionEvent->Wait()
144 Ветка препроцессора — #if PLATFORM_CAN_ASYNC_PRELOAD_FILES
145   Операция — delete SizeRequestHandle
146   Операция — delete AsyncReadHandle
147   Записывает в SizeRequestHandle значение nullptr
148   Записывает в AsyncReadHandle значение nullptr
151 Вызывает FPlatformProcess::ReturnSynchEventToPool(CompletionEvent)
152 Записывает в CompletionEvent значение nullptr
155 Если (OutFileSize)
157   Записывает в *OutFileSize значение FileSize
160 Объявляет — void* ReturnData = Data;
161 Записывает в Data значение nullptr
165 Объявляет — FPreloadFileRegistry& Registry = FPreloadFileRegistry::Get();
166 Объявляет — FScopeLock Lock(&Registry.FileLock);
167 Вызывает Registry.Files.Remove(Path)
170 Возвращает ReturnData
```

<a id="sym-1200420"></a>

## FPreLoadFile::TakeOwnershipOfLoadedDataByPath

Source/Runtime/Core/Private/Misc/PreLoadFile.cpp, строка 173 · function

```
void * FPreLoadFile::TakeOwnershipOfLoadedDataByPath(const TCHAR * Filename,int64 * OutFileSize)
```

AST · строки 173–190

```
175 Объявляет — FPreLoadFile* ExistingPreLoad;
177 Объявляет — FPreloadFileRegistry& Registry = FPreloadFileRegistry::Get();
178 Объявляет — FScopeLock Lock(&Registry.FileLock);
179 Записывает в ExistingPreLoad значение Registry.Files.FindRef(Filename)
183 Если (ExistingPreLoad == nullptr)
185   Записывает в *OutFileSize значение 0
186   Возвращает nullptr
189 Возвращает ExistingPreLoad->TakeOwnershipOfLoadedData(OutFileSize)
```

<a id="sym-1200421"></a>

## FPreloadableArchiveImpl::__anon515add210102

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 28 · function

```
FPreloadableArchiveImpl::__anon515add210102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — []
29 Вызывает AddStat(TEXT("Package.Load"), FCookStatsManager::CreateKeyValueArray(TEXT("NumPreloadedPages"), NumPreloadedPages))
30 Вызывает AddStat(TEXT("Package.Load"), FCookStatsManager::CreateKeyValueArray(TEXT("NumNonPreloadedPages"), NumNonPreloadedPages))
31 Вызывает AddStat(TEXT("Package.Load"), FCookStatsManager::CreateKeyValueArray(TEXT("SerializeTime"), SerializeTime))
32 Вызывает AddStat(TEXT("Package.Load"), FCookStatsManager::CreateKeyValueArray(TEXT("OpenFileTime"), OpenFileTime))
```

<a id="sym-1200422"></a>

## FPreloadableArchive::FPreloadableArchive

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 37 · function

```
FPreloadableArchive::FPreloadableArchive(FStringView InArchiveName)
```

AST · строки 37–49

```
38 Инициализирует — : FArchive() , ArchiveName(InArchiveName) , bInitialized(false) , bIsPreloading(false) , bIsPreloadingPaused(false) , CacheEnd(0)
45 Записывает в PendingAsyncComplete значение FPlatformProcess::GetSynchEventFromPool(true)
46 Вызывает PendingAsyncComplete->Trigger()
47 Вызывает this->SetIsLoading(true)
48 Вызывает this->SetIsPersistent(true)
```

<a id="sym-1200423"></a>

## FPreloadableArchive::~FPreloadableArchive

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 51 · function

```
FPreloadableArchive::~FPreloadableArchive()
```

AST · строки 51–59

```
53 Вызывает Close()
57 Вызывает PendingAsyncComplete->Wait()
58 Вызывает FPlatformProcess::ReturnSynchEventToPool(PendingAsyncComplete)
```

<a id="sym-1200424"></a>

## FPreloadableArchive::SetPageSize

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 61 · function

```
void FPreloadableArchive::SetPageSize(int64 InPageSize)
```

AST · строки 61–73

```
63 Если (!bInitialized)
65   Вызывает PendingAsyncComplete->Wait()
67 Если (bInitialized)
69   Вызывает checkf(!bInitialized, TEXT("It is invalid to SetPageSize after initialization"))
70   Завершает вызов без значения
72 Записывает в PageSize значение InPageSize
```

<a id="sym-1200425"></a>

## FPreloadableArchive::InitializeAsync

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 75 · function

```
void FPreloadableArchive::InitializeAsync(FCreateArchive && InCreateArchiveFunction,uint32 InFlags,int64 PrimeSize)
```

AST · строки 75–79

```
77 Записывает в InFlags значение (InFlags & (~Flags::ModeBits)) | Flags::PreloadHandle
78 Вызывает InitializeInternalAsync(MoveTemp(InCreateArchiveFunction), FCreateAsyncArchive(), InFlags, PrimeSize)
```

<a id="sym-1200426"></a>

## FPreloadableArchive::InitializeAsync

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 81 · function

```
void FPreloadableArchive::InitializeAsync(FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 InFlags,int64 PrimeSize)
```

AST · строки 81–85

```
83 Записывает в InFlags значение (InFlags & (~Flags::ModeBits)) | Flags::PreloadBytes
84 Вызывает InitializeInternalAsync(FCreateArchive(), MoveTemp(InCreateAsyncArchiveFunction), InFlags, PrimeSize)
```

<a id="sym-1200427"></a>

## FPreloadableArchive::IsInitialized

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 87 · function

```
bool FPreloadableArchive::IsInitialized() const
```

AST · строки 87–90

```
89 Возвращает bInitialized
```

<a id="sym-1200428"></a>

## FPreloadableArchive::WaitForInitialization

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 92 · function

```
void FPreloadableArchive::WaitForInitialization() const
```

AST · строки 92–99

```
94 Если (bInitialized)
96   Завершает вызов без значения
98 Вызывает PendingAsyncComplete->Wait()
```

<a id="sym-1200429"></a>

## FPreloadableArchive::InitializeInternalAsync

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 101 · function

```
void FPreloadableArchive::InitializeInternalAsync(FCreateArchive && InCreateArchiveFunction,FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 InFlags,int64 PrimeSize)
```

AST · строки 101–118

```
103 Если (!bInitialized)
105   Вызывает PendingAsyncComplete->Wait()
107 Если (bInitialized)
109   Завершает вызов без значения
111 Вызывает check(PendingAsyncComplete->Wait())
112 Вызывает PendingAsyncComplete->Reset()
113 Вызывает Async(EAsyncExecution::TaskGraph, [this, InFlags, PrimeSize, PassedArchiveFunction = MoveTemp(InCreateArchiveFunction), PassedAsyncArchiveFunction = MoveTemp(InCreateAsyncArchiveFunction)] () mutable { InitializeInternal(MoveTemp(PassedArchiveFunction), MoveTemp(PassedAsyncArchiveFunction), InFlags, PrimeSize); })
```

<a id="sym-1200430"></a>

## FPreloadableArchive::InitializeInternalAsync::__anon515add210202

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 115 · function

```
FPreloadableArchive::InitializeInternalAsync::__anon515add210202()
```

Лямбда AST · строки 115–117

```
113 Захват лямбды — [this, InFlags, PrimeSize, PassedArchiveFunction = MoveTemp(InCreateArchiveFunction), PassedAsyncArchiveFunction = MoveTemp(InCreateAsyncArchiveFunction)]
116 Вызывает InitializeInternal(MoveTemp(PassedArchiveFunction), MoveTemp(PassedAsyncArchiveFunction), InFlags, PrimeSize)
```

<a id="sym-1200431"></a>

## FPreloadableArchive::InitializeInternal

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 121 · function

```
void FPreloadableArchive::InitializeInternal(FCreateArchive && InCreateArchiveFunction,FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 InFlags,int64 PrimeSize)
```

AST · строки 121–191

```
123 Вызывает check(!bInitialized)
125 Объявляет — uint32 Mode = InFlags & Flags::ModeBits;
126 Выбор ветви — switch (Mode)
128   Ветка Flags::PreloadBytes
130     Если (InCreateAsyncArchiveFunction)
132       Вызывает AsynchronousHandle.Reset(InCreateAsyncArchiveFunction())
134     Если (AsynchronousHandle)
136       Объявляет — IAsyncReadRequest* SizeRequest = AsynchronousHandle->SizeRequest();
137       Если (!SizeRequest)
140         Вызывает AsynchronousHandle.Reset()
142       Иначе
144         Вызывает SizeRequest->WaitCompletion()
145         Записывает в Size значение SizeRequest->GetSizeResults()
146         Операция — delete SizeRequest
149     Выходит из ближайшего цикла или switch — break;
151   Ветка Flags::PreloadHandle
153     Если (InCreateArchiveFunction)
155       Ветка препроцессора — #if PRELOADABLEFILE_COOK_STATS_ENABLED
156         Объявляет — FScopeLock OpenFileTimeScopeLock(&FPreloadableArchiveImpl::OpenFileTimeLock);
157         Объявляет — FScopedDurationTimer ScopedDurationTimer(FPreloadableArchiveImpl::OpenFileTime);
159       Вызывает SynchronousArchive.Reset(InCreateArchiveFunction())
162     Если (SynchronousArchive)
164       Записывает в Size значение SynchronousArchive->TotalSize()
165       Если ((InFlags & (Flags::Prime)) && PrimeSize > 0)
167         Вызывает SynchronousArchive->Precache(0, PrimeSize)
170     Выходит из ближайшего цикла или switch — break;
172   Ветка default
174     Вызывает checkf(false, TEXT("Invalid mode %u."), Mode)
175     Выходит из ближайшего цикла или switch — break;
179 Ветка препроцессора — #if FPRELOADABLEFILE_TEST_ENABLED
180   Если (Size != -1 && InCreateArchiveFunction)
182     Вызывает TestArchive.Reset(InCreateArchiveFunction())
183     Вызывает check(TestArchive)
187 Вызывает FPlatformMisc::MemoryBarrier()
188 Записывает в bInitialized значение true
189 Вызывает FPlatformMisc::MemoryBarrier()
190 Вызывает PendingAsyncComplete->Trigger()
```

<a id="sym-1200432"></a>

## FPreloadableArchive::StartPreload

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 193 · function

```
bool FPreloadableArchive::StartPreload()
```

AST · строки 193–218

```
195 Если (bIsPreloading)
197   Возвращает true
199 Если (!bInitialized)
201   Вызывает UE_LOGF(LogCore, Error, "Attempted FPreloadableArchive::StartPreload when uninitialized. Call will be ignored.")
202   Возвращает false
204 Если (!AllocateCache())
206   Возвращает false
211 Вызывает PendingAsyncComplete->Wait()
213 Объявляет — FScopeLock ScopeLock(&PreloadLock);
214 Записывает в bIsPreloading значение true
215 Вызывает check(!bIsPreloadingPaused)
216 Вызывает ResumePreload()
217 Возвращает true
```

<a id="sym-1200433"></a>

## FPreloadableArchive::StopPreload

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 220 · function

```
void FPreloadableArchive::StopPreload()
```

AST · строки 220–231

```
222 Если (!bIsPreloading)
224   Объявляет — FScopeLock ScopeLock(&PreloadLock);
225   Вызывает FreeRetiredRequests()
226   Завершает вызов без значения
228 Вызывает PausePreload()
229 Записывает в bIsPreloading значение false
230 Записывает в bIsPreloadingPaused значение false
```

<a id="sym-1200434"></a>

## FPreloadableArchive::IsPreloading

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 233 · function

```
bool FPreloadableArchive::IsPreloading() const
```

AST · строки 233–238

```
237 Возвращает bIsPreloading
```

<a id="sym-1200435"></a>

## FPreloadableArchive::AllocateCache

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 240 · function

```
bool FPreloadableArchive::AllocateCache()
```

AST · строки 240–263

```
242 Если (IsCacheAllocated())
244   Возвращает true
246 Если (!bInitialized)
248   Вызывает UE_LOGF(LogCore, Error, "Attempted FPreloadableArchive::AllocateCache when uninitialized. Call will be ignored.")
249   Возвращает false
251 Если (Size < 0)
253   Возвращает false
255 Если (!AsynchronousHandle)
257   Возвращает false
260 Вызывает check(CacheBytes == nullptr)
261 Записывает в CacheBytes значение reinterpret_cast<uint8*>(FMemory::Malloc(FMath::Max(Size, (int64)1)))
262 Возвращает true
```

<a id="sym-1200436"></a>

## FPreloadableArchive::ReleaseCache

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 265 · function

```
void FPreloadableArchive::ReleaseCache()
```

AST · строки 265–281

```
267 Если (!IsCacheAllocated())
269   Завершает вызов без значения
272 Вызывает StopPreload()
273 Ветка препроцессора — #if PRELOADABLEFILE_COOK_STATS_ENABLED
274   Обновляет FPreloadableArchiveImpl::NumPreloadedPages операцией += с CacheEnd / PageSize
275   Обновляет FPreloadableArchiveImpl::NumNonPreloadedPages операцией += с (Size - CacheEnd + PageSize - 1) / PageSize
277 Вызывает FMemory::Free(CacheBytes)
278 Записывает в CacheBytes значение nullptr
279 Вызывает check(RetiredRequests.Num() == 0)
280 Вызывает RetiredRequests.Shrink()
```

<a id="sym-1200437"></a>

## FPreloadableArchive::IsCacheAllocated

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 283 · function

```
bool FPreloadableArchive::IsCacheAllocated() const
```

Результат определяет оператор != для левого операнда CacheBytes и правого операнда nullptr.

AST · строки 283–286

```
285 Возвращает CacheBytes != nullptr
```

<a id="sym-1200438"></a>

## FPreloadableArchive::DetachLowerLevel

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 288 · function

```
FArchive * FPreloadableArchive::DetachLowerLevel()
```

AST · строки 288–292

```
290 Вызывает WaitForInitialization()
291 Возвращает SynchronousArchive.Release()
```

<a id="sym-1200439"></a>

## FPreloadableArchive::HasValidData

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 294 · function

```
bool FPreloadableArchive::HasValidData() const
```

AST · строки 294–298

```
296 Вызывает WaitForInitialization()
297 Возвращает SynchronousArchive || AsynchronousHandle
```

<a id="sym-1200440"></a>

## FPreloadableArchive::PausePreload

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 300 · function

```
void FPreloadableArchive::PausePreload()
```

AST · строки 300–309

```
302 Записывает в bIsPreloadingPaused значение true
303 Вызывает PendingAsyncComplete->Wait()
306 Объявляет — FScopeLock ScopeLock(&PreloadLock);
307 Вызывает FreeRetiredRequests()
```

<a id="sym-1200441"></a>

## FPreloadableArchive::ResumePreload

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 311 · function

```
void FPreloadableArchive::ResumePreload()
```

AST · строки 311–337

```
315 Вызывает check(PendingAsyncComplete->Wait(0))
317 Записывает в bIsPreloadingPaused значение false
318 Вызывает PendingAsyncComplete->Reset()
319 Объявляет — bool bComplete = ResumePreloadNonRecursive();
320 Если (!bReadCompleteWasCalledInline)
322   Если (bComplete)
324     Вызывает PendingAsyncComplete->Trigger()
327 Иначе
329   Вызывает check(!bComplete)
330   Объявляет — bool bCanceled;
331   Объявляет — IAsyncReadRequest* ReadRequest;
332   Вызывает SavedReadCompleteArguments.Get(bCanceled, ReadRequest)
335   Вызывает OnReadComplete(bCanceled, ReadRequest)
```

<a id="sym-1200442"></a>

## FPreloadableArchive::ResumePreloadNonRecursive

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 339 · function

```
bool FPreloadableArchive::ResumePreloadNonRecursive()
```

AST · строки 339–373

```
341 Вызывает check(!PendingAsyncComplete->Wait(0))
342 Объявляет — int64 RemainingSize = Size - CacheEnd;
343 Если (RemainingSize <= 0)
345   Вызывает FPlatformMisc::MemoryBarrier()
346   Записывает в bIsPreloading значение false
347   Вызывает FPlatformMisc::MemoryBarrier()
348   Возвращает true
350 Если (bIsPreloadingPaused)
352   Возвращает true
354 Объявляет — int64 ReadSize = FMath::Min(RemainingSize, PageSize);
357 Вызывает check(!bIsInlineReadComplete && !bReadCompleteWasCalledInline)
358 Записывает в bIsInlineReadComplete значение true
359 Объявляет — FAsyncFileCallBack CompletionCallback = [this](bool bCanceled, IAsyncReadRequest* InRequest) { OnReadComplete(bCanceled, InRequest); };
360 Объявляет — IAsyncReadRequest* ReadRequest = AsynchronousHandle->ReadRequest(CacheEnd, ReadSize, AIOP_Normal, &CompletionCallback, CacheBytes + CacheEnd);
361 Если (!ReadRequest)
364   Вызывает UE_LOGF(LogCore, Warning, "ReadRequest returned null")
365   Записывает в bIsInlineReadComplete значение false
366   Вызывает FPlatformMisc::MemoryBarrier()
367   Записывает в bIsPreloading значение false
368   Вызывает FPlatformMisc::MemoryBarrier()
369   Возвращает true
371 Записывает в bIsInlineReadComplete значение false
372 Возвращает false
```

<a id="sym-1200443"></a>

## FPreloadableArchive::ResumePreloadNonRecursive::__anon515add210302

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 359 · function

```
FPreloadableArchive::ResumePreloadNonRecursive::__anon515add210302(bool bCanceled, IAsyncReadRequest* InRequest)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Вызывает OnReadComplete(bCanceled, InRequest)
```

<a id="sym-1200444"></a>

## FPreloadableArchive::OnReadComplete

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 375 · function

```
void FPreloadableArchive::OnReadComplete(bool bCanceled,IAsyncReadRequest * ReadRequest)
```

AST · строки 375–440

```
377 Объявляет — TArray<IAsyncReadRequest*> LocalRetired;
378 Цикл с условием — while (true)
380   Объявляет — FScopeLock ScopeLock(&PreloadLock);
381   Если (bIsInlineReadComplete)
383     Вызывает SavedReadCompleteArguments.Set(bCanceled, ReadRequest)
384     Записывает в bReadCompleteWasCalledInline значение true
385     Вызывает check(LocalRetired.Num() == 0)
386     Завершает вызов без значения
388   Записывает в bReadCompleteWasCalledInline значение false
389   Вызывает FreeRetiredRequests()
400   Вызывает LocalRetired.Add(ReadRequest)
402   Объявляет — uint8* ReadResults = ReadRequest->GetReadResults();
403   Если (bCanceled || !ReadResults)
405     Вызывает UE_LOGF(LogCore, Warning, "Precaching failed for %ls: %ls.", *GetArchiveName(), (bCanceled ? TEXT("Canceled") : TEXT("GetReadResults returned null")))
406     Вызывает RetiredRequests.Append(MoveTemp(LocalRetired))
407     Вызывает FPlatformMisc::MemoryBarrier()
408     Записывает в bIsPreloading значение false
409     Вызывает FPlatformMisc::MemoryBarrier()
410     Вызывает PendingAsyncComplete->Trigger()
411     Завершает вызов без значения
413   Иначе
415     Вызывает check(ReadResults == CacheBytes + CacheEnd)
416     Объявляет — int64 ReadSize = FMath::Min(PageSize, Size - CacheEnd);
417     Вызывает FPlatformMisc::MemoryBarrier()
418     Обновляет CacheEnd операцией += с ReadSize
419     Объявляет — bool bComplete = ResumePreloadNonRecursive();
420     Если (!bReadCompleteWasCalledInline)
422       Вызывает RetiredRequests.Append(MoveTemp(LocalRetired))
423       Если (bComplete)
425         Вызывает PendingAsyncComplete->Trigger()
427       Завершает вызов без значения
429     Иначе
431       Вызывает check(!bComplete)
436       Вызывает SavedReadCompleteArguments.Get(bCanceled, ReadRequest)
```

<a id="sym-1200445"></a>

## FPreloadableArchive::FreeRetiredRequests

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 442 · function

```
void FPreloadableArchive::FreeRetiredRequests()
```

AST · строки 442–450

```
444 Перебор — for (IAsyncReadRequest* Retired : RetiredRequests)
446   Вызывает Retired->WaitCompletion()
447   Операция — delete Retired
449 Вызывает RetiredRequests.Reset()
```

<a id="sym-1200446"></a>

## FPreloadableArchive::Serialize

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 453 · function

```
void FPreloadableArchive::Serialize(void * V,int64 Length)
```

AST с фрагментами · строки 453–487

```
455 Ветка препроцессора — #if PRELOADABLEFILE_COOK_STATS_ENABLED
456   Объявляет — FScopedDurationTimer ScopeTimer(FPreloadableArchiveImpl::SerializeTime);
458 Ветка препроцессора — #if FPRELOADABLEFILE_TEST_ENABLED
459   Если (!TestArchive)
461     Вызывает SerializeInternal(V, Length)
462     Завершает вызов без значения
465   Объявляет — int64 SavedPos = Pos;
467   Объявляет — bool bWasPreloading = IsPreloading();
468   Вызывает TestArchive->Seek(Pos)
469   Объявляет — TArray64<uint8> TestBytes;
470   Вызывает TestBytes.AddUninitialized(Length)
471   Вызывает TestArchive->Serialize(TestBytes.GetData(), Length)
473   Вызывает SerializeInternal(V, Length)
475   Объявляет — bool bBytesMatch = FMemory::Memcmp(V, TestBytes.GetData(), Length) == 0;
476   Объявляет — bool bPosMatch = Pos == TestArchive->Tell();
477   Если (!bBytesMatch || !bPosMatch)
479     Вызывает UE_LOGF(LogCore, Warning, "FPreloadableArchive::Serialize Mismatch on %ls. BytesMatch=%ls, PosMatch=%ls, WasPreloading=%ls", *GetArchiveName(), (bBytesMatch ? TEXT("true") : TEXT("false")), (bPosMatch ? TEXT("true") : TEXT("false")), (bWasPreloading ? TEXT("true") : TEXT("false")))
482     Вызывает Seek(SavedPos)
483     Вызывает TestArchive->Seek(SavedPos)
484     Вызывает SerializeInternal(V, Length)
485     Вызывает TestArchive->Serialize(TestBytes.GetData(), Length)
```

<a id="sym-1200447"></a>

## FPreloadableArchive::SerializeInternal

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 489 · function

```
void FPreloadableArchive::SerializeInternal(void * V,int64 Length)
```

AST с фрагментами · строки 489–555

```
491 Операция — #endif
492 Если (!bInitialized)
494   Вызывает SetError()
495   Вызывает UE_LOGF(LogCore, Error, "Attempted to Serialize from FPreloadableArchive when not initialized.")
496   Завершает вызов без значения
498 Если (Pos + Length > Size)
500   Вызывает SetError()
501   Вызывает UE_LOG(LogCore, Error, TEXT("Requested read of %" INT64_FMT " bytes when %" INT64_FMT " bytes remain (file=%s, size=%" INT64_FMT ")"), Length, Size - Pos, *GetArchiveName(), Size)
502   Завершает вызов без значения
505 Если (!IsCacheAllocated())
507   Вызывает SerializeSynchronously(V, Length)
508   Завершает вызов без значения
511 Объявляет — bool bLocalIsPreloading = bIsPreloading;
512 Объявляет — int64 LocalCacheEnd = CacheEnd;
513 Объявляет — int64 EndPos = Pos + Length;
514 Цикл с условием — while (Pos < EndPos)
516   Если (LocalCacheEnd > Pos)
518     Объявляет — int64 ReadLength = FMath::Min(LocalCacheEnd, EndPos) - Pos;
519     Вызывает FMemory::Memcpy(V, CacheBytes + Pos, ReadLength)
520     Записывает в V значение ((uint8*)V) + ReadLength
521     Обновляет Pos операцией += с ReadLength
523   Иначе
525     Если (bLocalIsPreloading)
527       Вызывает PausePreload()
528       Вызывает check(PendingAsyncComplete->Wait(0))
529       Записывает в LocalCacheEnd значение CacheEnd
530       Если (LocalCacheEnd > Pos)
533         Объявляет — FScopeLock ScopeLock(&PreloadLock);
534         Вызывает ResumePreload()
537         Записывает в bLocalIsPreloading значение bIsPreloading
538         Переходит к следующей итерации — continue;
540       Иначе
543         Записывает в bIsPreloading значение false
544         Записывает в bIsPreloadingPaused значение false
545         Записывает в bLocalIsPreloading значение false
549     Объявляет — int64 ReadLength = EndPos - Pos;
550     Вызывает SerializeSynchronously(V, ReadLength)
551     Записывает в V значение ((uint8*)V) + ReadLength
```

<a id="sym-1200448"></a>

## FPreloadableArchive::SerializeSynchronously

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 557 · function

```
void FPreloadableArchive::SerializeSynchronously(void * V,int64 Length)
```

AST · строки 557–625

```
559 Если (SynchronousArchive)
561   Вызывает SynchronousArchive->Seek(Pos)
562   Если (SynchronousArchive->IsError())
564     Если (!IsError())
566       Вызывает UE_LOGF(LogCore, Warning, "Failed to seek to offset %lld in %ls.", Pos, *GetArchiveName())
567       Вызывает SetError()
570   Иначе
572     Вызывает SynchronousArchive->Serialize(V, Length)
573     Если (SynchronousArchive->IsError() && !IsError())
575       Вызывает UE_LOGF(LogCore, Warning, "Failed to read %lld bytes at offset %lld in %ls.", Length, Pos, *GetArchiveName())
576       Вызывает SetError()
579   Обновляет Pos операцией += с Length
581 Иначе
581   Если (AsynchronousHandle)
583     Если (Length == 0)
586       Завершает вызов без значения
588     Объявляет — IAsyncReadRequest* ReadRequest = AsynchronousHandle->ReadRequest(Pos, Length, AIOP_Normal, nullptr, reinterpret_cast<uint8*>(V));
589     Если (!ReadRequest)
591       Если (!IsError())
593         Вызывает UE_LOGF(LogCore, Warning, "Failed to create ReadRequest to offset %lld in %ls.", Pos, *GetArchiveName())
594         Вызывает SetError()
597     Иначе
599       Если (!ReadRequest->WaitCompletion())
601         Если (!IsError())
603           Вызывает UE_LOGF(LogCore, Warning, "Failed to WaitCompletion on ReadRequest to offset %lld in %ls.", Pos, *GetArchiveName())
604           Вызывает SetError()
607       Иначе
609         Вызывает ensure(ReadRequest->GetReadResults() == V)
610         Обновляет Pos операцией += с Length
613       Операция — delete ReadRequest
616   Иначе
618     Если (!IsError())
620       Вызывает UE_LOGF(LogCore, Warning, "No InnerArchive available for serialization in %ls", *GetArchiveName())
621       Вызывает SetError()
624 Завершает вызов без значения
```

<a id="sym-1200449"></a>

## FPreloadableArchive::Seek

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 627 · function

```
void FPreloadableArchive::Seek(int64 InPos)
```

AST · строки 627–632

```
629 Вызывает checkf(InPos >= 0, TEXT("Attempted to seek to a negative location (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *GetArchiveName())
630 Вызывает checkf(InPos <= Size, TEXT("Attempted to seek past the end of file (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *GetArchiveName())
631 Записывает в Pos значение InPos
```

<a id="sym-1200450"></a>

## FPreloadableArchive::Tell

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 634 · function

```
int64 FPreloadableArchive::Tell()
```

AST · строки 634–637

```
636 Возвращает Pos
```

<a id="sym-1200451"></a>

## FPreloadableArchive::TotalSize

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 639 · function

```
int64 FPreloadableArchive::TotalSize()
```

AST · строки 639–642

```
641 Возвращает Size
```

<a id="sym-1200452"></a>

## FPreloadableArchive::Close

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 644 · function

```
bool FPreloadableArchive::Close()
```

AST · строки 644–660

```
646 Если (!bInitialized)
648   Вызывает PendingAsyncComplete->Wait()
650 Вызывает ReleaseCache()
652 Вызывает AsynchronousHandle.Reset()
653 Вызывает SynchronousArchive.Reset()
654 Ветка препроцессора — #if FPRELOADABLEFILE_TEST_ENABLED
655   Вызывает TestArchive.Reset()
658 Записывает в bInitialized значение false
659 Возвращает !IsError()
```

<a id="sym-1200453"></a>

## FPreloadableArchive::GetArchiveName

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 662 · function

```
FString FPreloadableArchive::GetArchiveName() const
```

AST · строки 662–676

```
664 Если (!ArchiveName.IsEmpty())
666   Возвращает ArchiveName
668 Иначе
668   Если (SynchronousArchive)
670     Возвращает SynchronousArchive->GetArchiveName()
672   Иначе
674     Возвращает TEXT("FPreloadableArchive")
```

<a id="sym-1200454"></a>

## FPreloadableFile::FPreloadableFile

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 680 · function

```
FPreloadableFile::FPreloadableFile(FStringView FileName)
```

AST · строки 680–684

```
681 Инициализирует — : FPreloadableArchive(FileName)
683 Вызывает FPaths::MakeStandardFilename(ArchiveName)
```

<a id="sym-1200455"></a>

## FPreloadableFile::InitializeAsync

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 686 · function

```
void FPreloadableFile::InitializeAsync(uint32 InFlags,int64 PrimeSize)
```

AST с фрагментами · строки 686–711

```
688 Объявляет — uint32 Mode = InFlags & Flags::ModeBits;
689 Выбор ветви — switch (Mode)
691   Ветка Flags::PreloadBytes
692   Фрагмент с неоднозначным синтаксисом — InitializeInternalAsync(
693   Ветка препроцессора — #if FPRELOADABLEFILE_TEST_ENABLED
694     Операция — [this]() { return IFileManager::Get().CreateFileReader(*ArchiveName); }, #else FCreateArchive(), #endif [this]() { return FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*ArchiveName); }, InFlags, PrimeSize
700     Выходит из ближайшего цикла или switch — break;
701     Ветка Flags::PreloadHandle
702       Вызывает InitializeInternalAsync( [this]() { return IFileManager::Get().CreateFileReader(*ArchiveName); }, FCreateAsyncArchive(), InFlags, PrimeSize)
706       Выходит из ближайшего цикла или switch — break;
707     Ветка default
708       Вызывает checkf(false, TEXT("Invalid mode %u."), Mode)
709       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200456"></a>

## FPreloadableFile::InitializeAsync::__anon515add210402

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 694 · function

```
FPreloadableFile::InitializeAsync::__anon515add210402()
```

Лямбда AST · строки 694–694

```
694 Захват лямбды — [this]
694 Возвращает IFileManager::Get().CreateFileReader(*ArchiveName)
```

<a id="sym-1200457"></a>

## FPreloadableFile::InitializeAsync::__anon515add210502

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 698 · function

```
FPreloadableFile::InitializeAsync::__anon515add210502()
```

Лямбда AST · строки 698–698

```
698 Захват лямбды — [this]
698 Возвращает FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*ArchiveName)
```

<a id="sym-1200458"></a>

## FPreloadableFile::InitializeAsync::__anon515add210602

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 703 · function

```
FPreloadableFile::InitializeAsync::__anon515add210602()
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — [this]
703 Возвращает IFileManager::Get().CreateFileReader(*ArchiveName)
```

<a id="sym-1200459"></a>

## FPreloadableFile::TryRegister

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 713 · function

```
bool FPreloadableFile::TryRegister(const TSharedPtr<FPreloadableFile> & PreloadableFile)
```

AST · строки 713–728

```
715 Если (!PreloadableFile || !PreloadableFile->IsInitialized() || PreloadableFile->TotalSize() < 0)
717   Возвращает false
720 Объявляет — TSharedPtr<FPreloadableFile>& ExistingFile = RegisteredFiles.FindOrAdd(PreloadableFile->ArchiveName);
721 Если (ExistingFile)
723   Возвращает ExistingFile.Get() == PreloadableFile.Get()
726 Записывает в ExistingFile значение PreloadableFile
727 Возвращает true
```

<a id="sym-1200460"></a>

## FPreloadableFile::TryTakeArchive

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 730 · function

```
FArchive * FPreloadableFile::TryTakeArchive(const TCHAR * FileName)
```

AST · строки 730–757

```
732 Если (RegisteredFiles.Num() == 0)
734   Возвращает nullptr
737 Объявляет — FString StandardFileName(FileName);
738 Вызывает FPaths::MakeStandardFilename(StandardFileName)
739 Объявляет — TSharedPtr<FPreloadableFile> ExistingFile;
740 Если (!RegisteredFiles.RemoveAndCopyValue(*StandardFileName, ExistingFile))
742   Возвращает nullptr
744 Если (!ExistingFile->IsInitialized())
747   Возвращает nullptr
749 Объявляет — FArchive* Result = ExistingFile->DetachLowerLevel();
750 Если (Result)
753   Возвращает Result
756 Возвращает new FPreloadableArchiveProxy(ExistingFile)
```

<a id="sym-1200461"></a>

## FPreloadableFile::UnRegister

Source/Runtime/Core/Private/Misc/PreloadableFile.cpp, строка 759 · function

```
bool FPreloadableFile::UnRegister(const TSharedPtr<FPreloadableFile> & PreloadableFile)
```

AST · строки 759–781

```
761 Если (!PreloadableFile)
763   Возвращает false
766 Объявляет — TSharedPtr<FPreloadableFile> ExistingFile;
767 Если (!RegisteredFiles.RemoveAndCopyValue(PreloadableFile->ArchiveName, ExistingFile))
769   Возвращает false
772 Если (ExistingFile.Get() != PreloadableFile.Get())
776   Вызывает RegisteredFiles.Add(PreloadableFile->ArchiveName, MoveTemp(ExistingFile))
777   Возвращает false
780 Возвращает true
```

<a id="sym-1200462"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 20 · function

```
FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork()
```

Передаёт управление TRACE_COUNTER_SET с аргументами QueuedThreadPoolWrapperScheduledWorkAllocs, ++QueuedThreadPoolWrapperImpl::ScheduledWorkAllocs. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 20–23

```
22 Вызывает TRACE_COUNTER_SET(QueuedThreadPoolWrapperScheduledWorkAllocs, ++QueuedThreadPoolWrapperImpl::ScheduledWorkAllocs)
```

<a id="sym-1200463"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::~FScheduledWork

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 25 · function

```
FQueuedThreadPoolWrapper::FScheduledWork::~FScheduledWork()
```

Границы Ctags · строки 25–29

```
27 Вызывает check(NumRefs.GetValue() == 0)
28 Вызывает TRACE_COUNTER_SET(QueuedThreadPoolWrapperScheduledWorkAllocs, --QueuedThreadPoolWrapperImpl::ScheduledWorkAllocs)
```

<a id="sym-1200464"></a>

## FQueuedThreadPoolWrapper::FQueuedThreadPoolWrapper

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 31 · function

```
FQueuedThreadPoolWrapper::FQueuedThreadPoolWrapper(FQueuedThreadPool * InWrappedQueuedThreadPool,int32 InMaxConcurrency,TFunction<EQueuedWorkPriority (EQueuedWorkPriority)> InPriorityMapper)
```

AST · строки 31–38

```
32 Инициализирует — : PriorityMapper(InPriorityMapper) , WrappedQueuedThreadPool(InWrappedQueuedThreadPool) , MaxConcurrency(InMaxConcurrency == -1 ? InWrappedQueuedThreadPool->GetNumThreads() : InMaxConcurrency) , MaxTaskToSchedule(-1) , CurrentConcurrency(0)
37 Пустое тело функции.
```

<a id="sym-1200465"></a>

## FQueuedThreadPoolWrapper::~FQueuedThreadPoolWrapper

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 40 · function

```
FQueuedThreadPoolWrapper::~FQueuedThreadPoolWrapper()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Destroy()
```

<a id="sym-1200466"></a>

## FQueuedThreadPoolWrapper::Create

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 45 · function

```
bool FQueuedThreadPoolWrapper::Create(uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1200467"></a>

## FQueuedThreadPoolWrapper::Destroy

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 50 · function

```
void FQueuedThreadPoolWrapper::Destroy()
```

AST · строки 50–102

```
53 Объявляет — FScopeLock ScopeLock(&Lock);
56 Цикл с условием — while (IQueuedWork* WorkItem = QueuedWork.Dequeue())
58   Вызывает WorkItem->Abandon()
61 Вызывает QueuedWork.Reset()
64 Объявляет — TArray<FScheduledWork*> ScheduledWorkToRetract;
65 Вызывает ScheduledWork.GenerateValueArray(ScheduledWorkToRetract)
67 Перебор — for (FScheduledWork* Work : ScheduledWorkToRetract)
69   Если (WrappedQueuedThreadPool->RetractQueuedWork(Work))
71     Вызывает Work->GetInnerWork()->Abandon()
74     Вызывает check(Work->NumRefs.GetValue() == 1)
75     Вызывает Work->NumRefs.Decrement()
76     Вызывает ReleaseWorkNoLock(Work)
81 Если (CurrentConcurrency)
86   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FQueuedThreadPoolWrapper::DestroyWait)
87   Цикл с условием — while (CurrentConcurrency)
89     Вызывает FPlatformProcess::Sleep(0.1f)
94 Объявляет — FScopeLock ScopeLock(&Lock);
95 Перебор — for (FScheduledWork* Work : WorkPool)
97   Вызывает check(Work->GetInnerWork() == nullptr)
98   Операция — delete Work
100 Вызывает WorkPool.Empty()
```

<a id="sym-1200468"></a>

## FQueuedThreadPoolWrapper::SetMaxConcurrency

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 104 · function

```
void FQueuedThreadPoolWrapper::SetMaxConcurrency(int32 InMaxConcurrency)
```

AST · строки 104–110

```
106 Записывает в MaxConcurrency значение InMaxConcurrency == -1 ? WrappedQueuedThreadPool->GetNumThreads() : InMaxConcurrency
109 Вызывает Schedule()
```

<a id="sym-1200469"></a>

## FQueuedThreadPoolWrapper::Pause

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 112 · function

```
void FQueuedThreadPoolWrapper::Pause()
```

AST · строки 112–116

```
114 Объявляет — FScopeLock ScopeLock(&Lock);
115 Записывает в MaxTaskToSchedule значение 0
```

<a id="sym-1200470"></a>

## FQueuedThreadPoolWrapper::Resume

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 118 · function

```
void FQueuedThreadPoolWrapper::Resume(int32 InNumQueuedWork)
```

AST · строки 118–126

```
121 Объявляет — FScopeLock ScopeLock(&Lock);
122 Записывает в MaxTaskToSchedule значение InNumQueuedWork
125 Вызывает Schedule()
```

<a id="sym-1200471"></a>

## FQueuedThreadPoolWrapper::AddQueuedWork

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 128 · function

```
void FQueuedThreadPoolWrapper::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority)
```

AST · строки 128–136

```
131 Объявляет — FScopeLock ScopeLock(&Lock);
132 Вызывает QueuedWork.Enqueue(InQueuedWork, InPriority)
135 Вызывает Schedule()
```

<a id="sym-1200472"></a>

## FQueuedThreadPoolWrapper::RetractQueuedWork

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 138 · function

```
bool FQueuedThreadPoolWrapper::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

AST · строки 138–162

```
140 Объявляет — FScheduledWork* Retracted = nullptr;
142 Объявляет — FScopeLock ScopeLock(&Lock);
143 Если (QueuedWork.Retract(InQueuedWork))
145   Возвращает true
148 Записывает в Retracted значение ScheduledWork.FindRef(InQueuedWork)
149 Если (Retracted && !WrappedQueuedThreadPool->RetractQueuedWork(Retracted))
151   Записывает в Retracted значение nullptr
155 Если (Retracted)
158   Вызывает check(Retracted->NumRefs.GetValue() == 1)
159   Вызывает Retracted->Release()
161 Возвращает Retracted != nullptr
```

<a id="sym-1200473"></a>

## FQueuedThreadPoolWrapper::GetNumThreads

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 164 · function

```
int32 FQueuedThreadPoolWrapper::GetNumThreads() const
```

AST · строки 164–167

```
166 Возвращает MaxConcurrency
```

<a id="sym-1200474"></a>

## FQueuedThreadPoolWrapper::ReleaseWorkNoLock

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 169 · function

```
void FQueuedThreadPoolWrapper::ReleaseWorkNoLock(FScheduledWork * Work)
```

AST · строки 169–179

```
171 Вызывает check(Work->NumRefs.GetValue() == 0)
172 Операция — CurrentConcurrency--
173 Вызывает OnUnscheduled(Work)
175 Вызывает ScheduledWork.Remove(Work->GetInnerWork())
176 Вызывает Work->Reset()
177 Вызывает check(Work->NumRefs.GetValue() == 0)
178 Вызывает WorkPool.Push(Work)
```

<a id="sym-1200475"></a>

## FQueuedThreadPoolWrapper::CanSchedule

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 181 · function

```
bool FQueuedThreadPoolWrapper::CanSchedule(EQueuedWorkPriority Priority) const
```

AST · строки 181–184

```
183 Возвращает (MaxTaskToSchedule == -1 || MaxTaskToSchedule > 0 || Priority == EQueuedWorkPriority::Blocking) && CurrentConcurrency < GetMaxConcurrency()
```

<a id="sym-1200476"></a>

## FQueuedThreadPoolWrapper::AllocateWork

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 186 · function

```
FQueuedThreadPoolWrapper::FScheduledWork * FQueuedThreadPoolWrapper::AllocateWork(IQueuedWork * InnerWork,EQueuedWorkPriority Priority)
```

AST · строки 186–200

```
188 Объявляет — FScheduledWork* Work = nullptr;
189 Если (WorkPool.Num() > 0)
191   Записывает в Work значение WorkPool.Pop(EAllowShrinking::No)
193 Иначе
195   Записывает в Work значение AllocateScheduledWork()
198 Вызывает Work->Assign(this, InnerWork, Priority)
199 Возвращает Work
```

<a id="sym-1200477"></a>

## FQueuedThreadPoolWrapper::TryRetractWorkNoLock

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 202 · function

```
bool FQueuedThreadPoolWrapper::TryRetractWorkNoLock(EQueuedWorkPriority InPriority)
```

AST · строки 202–229

```
206 Перебор — for (TTuple<IQueuedWork*, FScheduledWork*>& Pair : ScheduledWork)
209   Если (Pair.Value->GetPriority() > InPriority)
211     Если (WrappedQueuedThreadPool->RetractQueuedWork(Pair.Value))
214       Вызывает check(Pair.Value->NumRefs.GetValue() == 1)
215       Вызывает QueuedWork.Enqueue(Pair.Key, Pair.Value->GetPriority())
216       Вызывает Pair.Value->Release()
218       Если (MaxTaskToSchedule != -1)
220         Операция — MaxTaskToSchedule++
223       Возвращает true
228 Возвращает false
```

<a id="sym-1200478"></a>

## FQueuedThreadPoolWrapper::Schedule

Source/Runtime/Core/Private/Misc/QueuedThreadPoolWrapper.cpp, строка 231 · function

```
void FQueuedThreadPoolWrapper::Schedule(FScheduledWork * Work)
```

AST · строки 231–299

```
233 Объявляет — FScopeLock ScopeLock(&Lock);
238 Если (Work != nullptr)
240   Вызывает ReleaseWorkNoLock(Work)
246 Если (bIsScheduling)
248   Завершает вызов без значения
252 Объявляет — TGuardValue<bool> SchedulingScope(bIsScheduling, true);
255 Объявляет — EQueuedWorkPriority NextWorkPriority = EQueuedWorkPriority::Count;
256 Объявляет — IQueuedWork* NextWork = QueuedWork.Peek(&NextWorkPriority);
261 Если (NextWork == nullptr)
263   Завершает вызов без значения
267 Цикл с условием — while (!CanSchedule(NextWorkPriority) && TryRetractWorkNoLock(NextWorkPriority))
275 Цикл с условием — while (QueuedWork.Num() > 0 && CanSchedule(NextWorkPriority))
277   Объявляет — EQueuedWorkPriority WorkPriority;
278   Объявляет — IQueuedWork* InnerWork = QueuedWork.Dequeue(&WorkPriority);
280   Если (InnerWork)
282     Операция — CurrentConcurrency++
284     Записывает в Work значение AllocateWork(InnerWork, WorkPriority)
285     Вызывает ScheduledWork.Add(InnerWork, Work)
286     Вызывает OnScheduled(Work)
287     Вызывает WrappedQueuedThreadPool->AddQueuedWork(Work, WorkPriority == EQueuedWorkPriority::Blocking ? WorkPriority : PriorityMapper(WorkPriority))
289     Если (MaxTaskToSchedule > 0)
291       Операция — MaxTaskToSchedule--
294   Иначе
296     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200479"></a>

## FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 31 · function

```
FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo(const TCHAR * InDefaultIniFile)
```

AST · строки 31–36

```
32 Инициализирует — : bReadIOFailed(false) , bWasProcessed(false)
35 Вызывает FCString::Strcpy(DefaultIniFile, InDefaultIniFile)
```

<a id="sym-1200480"></a>

## FRemoteConfigAsyncWorker::FRemoteConfigAsyncWorker

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 43 · function

```
FRemoteConfigAsyncWorker::FRemoteConfigAsyncWorker(const TCHAR * InFilename,FRemoteConfigAsyncIOInfo & InIOInfo,FString * InContents,bool bInIsRead)
```

AST · строки 43–54

```
45 Вызывает check(FCString::Strlen(InFilename) < 1024)
46 Вызывает FCString::Strcpy(Filename, InFilename)
47 Записывает в bIsRead значение bInIsRead
48 Записывает в IOInfo значение InIOInfo
49 Если (InContents)
52   Записывает в Contents значение *InContents
```

<a id="sym-1200481"></a>

## FRemoteConfigAsyncWorker::DoWork

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 57 · function

```
void FRemoteConfigAsyncWorker::DoWork()
```

AST · строки 57–73

```
59 Если (bIsRead)
62   Записывает в IOInfo.TimeStamp значение IFileManager::Get().GetTimeStamp(Filename)
63   Записывает в IOInfo.bReadIOFailed значение !FFileHelper::LoadFileToString(IOInfo.Buffer, Filename)
65 Иначе
68   Если (!Contents.IsEmpty())
70     Вызывает FFileHelper::SaveStringToFile(Contents, Filename)
```

<a id="sym-1200482"></a>

## FRemoteConfigAsyncWorker::IsReadSuccess

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 76 · function

```
bool FRemoteConfigAsyncWorker::IsReadSuccess() const
```

Возвращает результат применения оператора ! к IOInfo.bReadIOFailed.

AST · строки 76–79

```
78 Возвращает !IOInfo.bReadIOFailed
```

<a id="sym-1200483"></a>

## FRemoteConfigAsyncWorker::GetIOInfo

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 82 · function

```
FRemoteConfigAsyncIOInfo & FRemoteConfigAsyncWorker::GetIOInfo()
```

Границы Ctags · строки 82–85

```
84 Возвращает IOInfo
```

<a id="sym-1200484"></a>

## FRemoteConfigAsyncWorker::CanAbandon

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 89 · function

```
bool FRemoteConfigAsyncWorker::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–93

```
92 Возвращает false
```

<a id="sym-1200485"></a>

## FRemoteConfigAsyncWorker::Abandon

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 96 · function

```
void FRemoteConfigAsyncWorker::Abandon()
```

AST · строки 96–99

```
97 Пустое тело функции.
```

<a id="sym-1200486"></a>

## FRemoteConfigAsyncTaskManager::Get

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 106 · function

```
FRemoteConfigAsyncTaskManager * FRemoteConfigAsyncTaskManager::Get()
```

Применяет унарный оператор & к GRemoteConfigIOManager и возвращает результат.

AST · строки 106–109

```
108 Возвращает &GRemoteConfigIOManager
```

<a id="sym-1200487"></a>

## FRemoteConfigAsyncTaskManager::Tick

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 112 · function

```
void FRemoteConfigAsyncTaskManager::Tick()
```

AST · строки 112–123

```
114 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
116 Цикл — for ( auto It = CachedWriteTasks.CreateIterator(); It; ++It)
118   Если (GRemoteConfig.Write(*It->Filename, It->Contents))
120     Вызывает It.RemoveCurrent()
```

<a id="sym-1200488"></a>

## FRemoteConfigAsyncTaskManager::FindCachedWriteTask

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 126 · function

```
bool FRemoteConfigAsyncTaskManager::FindCachedWriteTask(const TCHAR * InFilename,bool bCompareContents,const TCHAR * InContents)
```

AST · строки 126–137

```
128 Цикл — for (int32 Idx = 0; Idx < CachedWriteTasks.Num(); ++Idx)
130   Если (!FCString::Stricmp(InFilename, *CachedWriteTasks[Idx].Filename) && (!bCompareContents || !FCString::Stricmp(InContents, *CachedWriteTasks[Idx].Contents)))
133     Возвращает true
136 Возвращает false
```

<a id="sym-1200489"></a>

## FRemoteConfigAsyncTaskManager::StartTask

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 140 · function

```
bool FRemoteConfigAsyncTaskManager::StartTask(const TCHAR * InFilename,const TCHAR * RemotePath,FRemoteConfigAsyncIOInfo & InIOInfo,FString * InContents,bool bInIsRead)
```

AST · строки 140–178

```
142 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
143 Объявляет — FAsyncTask<FRemoteConfigAsyncWorker>* AsyncTask = PendingTasks.FindRef(FString(InFilename));
146 Если (AsyncTask)
148   Если (!bInIsRead)
150     Если (AsyncTask->IsDone())
153       Операция — delete AsyncTask
154       Вызывает PendingTasks.Remove(FString(InFilename))
156     Иначе
159       Если (!FindCachedWriteTask(InFilename, true, **InContents))
161         Вызывает CachedWriteTasks.Add(FRemoteConfigAsyncCachedWriteTask(InFilename, InContents))
163       Возвращает false
166   Иначе
169     Возвращает false
174 Объявляет — FAsyncTask<FRemoteConfigAsyncWorker>*& NewTask = PendingTasks.Add(FString(InFilename), new FAsyncTask<FRemoteConfigAsyncWorker>(RemotePath, InIOInfo, InContents, bInIsRead));
175 Вызывает NewTask->StartBackgroundTask()
177 Возвращает true
```

<a id="sym-1200490"></a>

## FRemoteConfigAsyncTaskManager::IsFinished

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 181 · function

```
bool FRemoteConfigAsyncTaskManager::IsFinished(const TCHAR * InFilename)
```

AST · строки 181–188

```
183 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
184 Объявляет — FAsyncTask<FRemoteConfigAsyncWorker>* AsyncTask = NULL;
185 Записывает в AsyncTask значение PendingTasks.FindRef(FString(InFilename))
187 Возвращает AsyncTask? AsyncTask->IsDone(): true
```

<a id="sym-1200491"></a>

## FRemoteConfigAsyncTaskManager::AreAllTasksFinished

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 191 · function

```
bool FRemoteConfigAsyncTaskManager::AreAllTasksFinished(bool bDoRemoval)
```

AST · строки 191–223

```
193 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
195 Цикл — for (TMap<FString, FAsyncTask<FRemoteConfigAsyncWorker>* >::TIterator It(PendingTasks); It; ++It)
198   Если (CachedWriteTasks.Num() > 0)
200     Возвращает false
203   Объявляет — FAsyncTask<FRemoteConfigAsyncWorker>* AsyncTask = NULL;
204   Записывает в AsyncTask значение PendingTasks.FindRef(It.Key())
206   Если (AsyncTask)
208     Если (AsyncTask->IsDone() && bDoRemoval)
211       Операция — delete AsyncTask
212       Вызывает It.RemoveCurrent()
214     Иначе
217       Возвращает false
222 Возвращает true
```

<a id="sym-1200492"></a>

## FRemoteConfigAsyncTaskManager::GetReadData

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 226 · function

```
bool FRemoteConfigAsyncTaskManager::GetReadData(const TCHAR * InFilename,FRemoteConfigAsyncIOInfo & OutIOInfo)
```

AST · строки 226–244

```
228 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
229 Объявляет — FAsyncTask<FRemoteConfigAsyncWorker>* AsyncTask = NULL;
232 Если (!IsFinished(InFilename))
234   Возвращает false
237 Вызывает PendingTasks.RemoveAndCopyValue(FString(InFilename), AsyncTask)
238 Вызывает check(AsyncTask)
240 Объявляет — bool RetVal = AsyncTask->GetTask().IsReadSuccess();
241 Записывает в OutIOInfo значение AsyncTask->GetTask().GetIOInfo()
242 Операция — delete AsyncTask
243 Возвращает RetVal
```

<a id="sym-1200493"></a>

## FRemoteConfig::FRemoteConfig

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 251 · function

```
FRemoteConfig::FRemoteConfig()
```

AST · строки 251–255

```
252 Инициализирует — : Timeout(-1.0f) , bIsEnabled(true) , bHasCachedFilenames(false)
255 Пустое тело функции.
```

<a id="sym-1200494"></a>

## FRemoteConfig::Get

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 258 · function

```
FRemoteConfig * FRemoteConfig::Get()
```

Применяет унарный оператор & к GRemoteConfig и возвращает результат.

AST · строки 258–261

```
260 Возвращает &GRemoteConfig
```

<a id="sym-1200495"></a>

## FRemoteConfig::IsRemoteFile

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 264 · function

```
bool FRemoteConfig::IsRemoteFile(const TCHAR * Filename)
```

AST · строки 264–296

```
266 Объявляет — FString IniFileName(Filename);
267 Объявляет — FString BaseFilename = FPaths::GetBaseFilename(IniFileName);
269 Если (!bHasCachedFilenames && GConfig->FindConfigFile(GEngineIni))
272   Вызывает GConfig->GetArray(TEXT("RemoteConfiguration"), TEXT("IniToLoad"), CachedFileNames, GEngineIni)
273   Записывает в bHasCachedFilenames значение true
276   Вызывает GConfig->GetBool(TEXT("RemoteConfiguration"), TEXT("Enabled"), bIsEnabled, GEngineIni)
281 Если (!bIsEnabled)
283   Возвращает false
287 Цикл — for (int32 Idx = 0; Idx < CachedFileNames.Num(); ++Idx)
289   Если (!FCString::Stricmp(*BaseFilename, *CachedFileNames[Idx]))
291     Возвращает true
295 Возвращает false
```

<a id="sym-1200496"></a>

## FRemoteConfig::ShouldReadRemoteFile

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 299 · function

```
bool FRemoteConfig::ShouldReadRemoteFile(const TCHAR * Filename)
```

AST · строки 299–302

```
301 Возвращает IsRemoteFile(Filename) && !FindConfig(Filename)
```

<a id="sym-1200497"></a>

## FRemoteConfig::FindConfig

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 305 · function

```
FRemoteConfigAsyncIOInfo * FRemoteConfig::FindConfig(const TCHAR * Filename)
```

AST · строки 305–308

```
307 Возвращает ConfigBuffers.FindByHash(FCrc::Strihash_DEPRECATED(Filename), Filename)
```

<a id="sym-1200498"></a>

## FRemoteConfig::IsFinished

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 311 · function

```
bool FRemoteConfig::IsFinished(const TCHAR * InFilename)
```

Возвращает результат GRemoteConfigIOManager.IsFinished с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает GRemoteConfigIOManager.IsFinished(InFilename)
```

<a id="sym-1200499"></a>

## FRemoteConfig::Read

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 317 · function

```
bool FRemoteConfig::Read(const TCHAR * GeneratedIniFile,const TCHAR * DefaultIniFile)
```

AST · строки 317–331

```
319 Объявляет — FString FullPath = GenerateRemotePath(GeneratedIniFile);
321 Если (Timeout < 0.0f)
324   Вызывает GConfig->GetFloat(TEXT("RemoteConfiguration"), TEXT("Timeout"), Timeout, GEngineIni)
327 Объявляет — FRemoteConfigAsyncIOInfo& IOInfo = ConfigBuffers.Add(FString(GeneratedIniFile), FRemoteConfigAsyncIOInfo(DefaultIniFile));
329 Записывает в IOInfo.StartReadTime значение FPlatformTime::Seconds()
330 Возвращает GRemoteConfigIOManager.StartTask(GeneratedIniFile, *FullPath, IOInfo, NULL, true)
```

<a id="sym-1200500"></a>

## FRemoteConfig::Write

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 334 · function

```
bool FRemoteConfig::Write(const TCHAR * Filename,FString & Contents)
```

AST · строки 334–347

```
336 Объявляет — FRemoteConfigAsyncIOInfo* IOInfo = FindConfig(Filename);
338 Если (IOInfo)
340   Объявляет — FString FullPath = GenerateRemotePath(Filename);
342   Записывает в IOInfo->StartWriteTime значение FPlatformTime::Seconds()
343   Возвращает GRemoteConfigIOManager.StartTask(Filename, *FullPath, *IOInfo, &Contents, false)
346 Возвращает true
```

<a id="sym-1200501"></a>

## FRemoteConfig::FinishRead

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 350 · function

```
void FRemoteConfig::FinishRead(const TCHAR * Filename)
```

AST · строки 350–371

```
352 Объявляет — FRemoteConfigAsyncIOInfo* IOInfo = FindConfig(Filename);
353 Если (IOInfo && !IOInfo->bWasProcessed)
355   Цикл с условием — while (!GRemoteConfigIOManager.IsFinished(Filename))
357     Если ((FPlatformTime::Seconds() - IOInfo->StartReadTime) > Timeout)
360       Записывает в IOInfo->bReadIOFailed значение true
361       Выходит из ближайшего цикла или switch — break;
366   Объявляет — FString DestFileName(Filename);
367   Вызывает GRemoteConfigIOManager.GetReadData(Filename, *IOInfo)
368   Записывает в IOInfo->bWasProcessed значение true
369   Вызывает FConfigCacheIni::LoadGlobalIniFile(DestFileName, IOInfo->DefaultIniFile)
```

<a id="sym-1200502"></a>

## FRemoteConfig::Flush

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 374 · function

```
void FRemoteConfig::Flush()
```

AST · строки 374–386

```
377 Объявляет — double Time = FPlatformTime::Seconds();
378 Цикл с условием — while (!GRemoteConfigIOManager.AreAllTasksFinished(true))
380   Вызывает GRemoteConfigIOManager.Tick()
381   Если ((FPlatformTime::Seconds() - Time) > GRemoteConfig.Timeout)
383     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200503"></a>

## FRemoteConfig::ReplaceIniCharWithSpecialChar

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 403 · function

```
FString FRemoteConfig::ReplaceIniCharWithSpecialChar(const FString & Str)
```

AST · строки 403–411

```
405 Объявляет — FString Result = Str;
406 Цикл — for (int32 Idx = 0; Idx < NUM_SPECIAL_CHARS; ++Idx)
408   Записывает в Result значение Result.Replace(SpecialCharMap[Idx][0], SpecialCharMap[Idx][1])
410 Возвращает Result
```

<a id="sym-1200504"></a>

## FRemoteConfig::ReplaceIniSpecialCharWithChar

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 414 · function

```
FString FRemoteConfig::ReplaceIniSpecialCharWithChar(const FString & Str)
```

AST · строки 414–422

```
416 Объявляет — FString Result = Str;
417 Цикл — for (int32 Idx = 0; Idx < NUM_SPECIAL_CHARS; ++Idx)
419   Записывает в Result значение Result.Replace(SpecialCharMap[Idx][1], SpecialCharMap[Idx][0])
421 Возвращает Result
```

<a id="sym-1200505"></a>

## FRemoteConfig::GenerateRemotePath

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 425 · function

```
FString FRemoteConfig::GenerateRemotePath(const TCHAR * Filename)
```

AST · строки 425–434

```
427 Объявляет — FString IniFileName(Filename);
428 Объявляет — FString BaseFilename = FPaths::GetBaseFilename(IniFileName);
429 Объявляет — FString PathPrefix = GConfig->GetStr(TEXT("RemoteConfiguration"), TEXT("ConfigPathPrefix"), GEngineIni);
430 Объявляет — FString PathSuffix = GConfig->GetStr(TEXT("RemoteConfiguration"), TEXT("ConfigPathSuffix"), GEngineIni);
431 Объявляет — FString UserName = FPlatformProcess::UserName(false);
433 Возвращает FString::Printf(TEXT("%s/%s/%s/%s/%s.ini"), *PathPrefix, *UserName, *PathSuffix, FApp::GetProjectName(), *BaseFilename)
```

<a id="sym-1200506"></a>

## IsUsingLocalIniFile

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 442 · function

```
bool IsUsingLocalIniFile(const TCHAR * FilenameToLoad,const TCHAR * IniFileName)
```

AST · строки 442–448

```
444 Вызывает check(FilenameToLoad)
445 Объявляет — FRemoteConfigAsyncIOInfo* RemoteInfo = GRemoteConfig.FindConfig(FilenameToLoad);
446 Объявляет — bool bIsGeneratedFile = IniFileName? !FCString::Stricmp(FilenameToLoad, IniFileName): true;
447 Возвращает !RemoteInfo || !bIsGeneratedFile || (RemoteInfo && RemoteInfo->bReadIOFailed)
```

<a id="sym-1200507"></a>

## ProcessIniContents

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 451 · function

```
void ProcessIniContents(const TCHAR * FilenameToLoad,const TCHAR * IniFileName,FConfigFile * Config,bool bDoEmptyConfig,bool bDoCombine)
```

AST · строки 451–491

```
453 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "ProcessIniContents" ), STAT_ProcessIniContents, STATGROUP_LoadTime )
455 Вызывает check(FilenameToLoad)
456 Вызывает check(IniFileName)
457 Вызывает check(Config)
458 Если (IsUsingLocalIniFile(FilenameToLoad, IniFileName))
462   Если (bDoCombine)
464     Вызывает Config->Combine(IniFileName)
466   Иначе
468     Вызывает Config->Read(IniFileName)
471 Иначе
475   Объявляет — FRemoteConfigAsyncIOInfo* RemoteInfo = GRemoteConfig.FindConfig(FilenameToLoad);
477   Если (bDoEmptyConfig)
479     Вызывает Config->Empty()
482   Если (bDoCombine)
484     Вызывает Config->CombineFromBuffer(RemoteInfo->Buffer, FilenameToLoad)
486   Иначе
488     Вызывает Config->ProcessInputFileContents(RemoteInfo->Buffer, FilenameToLoad)
```

<a id="sym-1200508"></a>

## GetIniTimeStamp

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 494 · function

```
FDateTime GetIniTimeStamp(const TCHAR * FilenameToLoad,const TCHAR * IniFileName)
```

AST · строки 494–507

```
496 Вызывает check(FilenameToLoad)
497 Вызывает check(IniFileName)
498 Если (IsUsingLocalIniFile(FilenameToLoad, IniFileName))
500   Возвращает IFileManager::Get().GetTimeStamp(IniFileName)
502 Иначе
504   Объявляет — FRemoteConfigAsyncIOInfo* RemoteInfo = GRemoteConfig.FindConfig(FilenameToLoad);
505   Возвращает RemoteInfo->TimeStamp
```

<a id="sym-1200509"></a>

## MakeLocalCopy

Source/Runtime/Core/Private/Misc/RemoteConfigIni.cpp, строка 510 · function

```
void MakeLocalCopy(const TCHAR * Filename)
```

AST · строки 510–536

```
512 Вызывает check(Filename)
513 Если (IsUsingLocalIniFile(Filename, NULL))
516   Завершает вызов без значения
519 Если (IFileManager::Get().FileSize(Filename) >= 0)
521   Объявляет — FString FilenameStr = Filename;
522   Если (FCString::Stristr(*FilenameStr, TEXT(".ini")))
524     Вызывает FilenameStr.LeftChopInline(4, EAllowShrinking::No)
526   Иначе
528     Вызывает check(false)
531   Объявляет — TCHAR FilenameLocal[1024];
532   Вызывает FCString::Strcpy(FilenameLocal, *FilenameStr)
533   Вызывает FCString::Strcat(FilenameLocal, TEXT("_Local.ini"))
534   Вызывает IFileManager::Get().Copy(FilenameLocal, Filename)
```

<a id="sym-1200510"></a>

## FRuntimeErrors::LogRuntimeIssue

Source/Runtime/Core/Private/Misc/RuntimeErrors.cpp, строка 9 · function

```
void FRuntimeErrors::LogRuntimeIssue(ELogVerbosity::Type Verbosity,const ANSICHAR * FileName,int32 LineNumber,const FText & Message)
```

Передаёт управление OnRuntimeIssueLogged.Execute с аргументами Verbosity, FileName, LineNumber, Message. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает OnRuntimeIssueLogged.Execute(Verbosity, FileName, LineNumber, Message)
```

<a id="sym-1200511"></a>

## FRuntimeErrors::LogRuntimeIssueReturningFalse

Source/Runtime/Core/Private/Misc/RuntimeErrors.cpp, строка 14 · function

```
bool FRuntimeErrors::LogRuntimeIssueReturningFalse(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line)
```

AST · строки 14–24

```
16 Ветка препроцессора — #if UE_RAISE_RUNTIME_ERRORS
18   Объявляет — TCHAR ErrorString[MAX_SPRINTF];
19   Вызывает FCString::Sprintf(ErrorString, TEXT("ensureAsRuntimeWarning condition failed: %s"), ANSI_TO_TCHAR(Expr))
21   Вызывает FRuntimeErrors::LogRuntimeIssue(ELogVerbosity::Error, File, Line, FText::AsCultureInvariant(FString(ErrorString)))
23 Возвращает false
```

<a id="sym-1200512"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSecureHash,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1200513"></a>

## FMD5::FMD5

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 120 · function

```
FMD5::FMD5()
```

AST · строки 120–128

```
122 Записывает в Context.count[0] значение Context.count[1] = 0
124 Записывает в Context.state[0] значение 0x67452301
125 Записывает в Context.state[1] значение 0xefcdab89
126 Записывает в Context.state[2] значение 0x98badcfe
127 Записывает в Context.state[3] значение 0x10325476
```

<a id="sym-1200514"></a>

## FMD5::~FMD5

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 130 · function

```
FMD5::~FMD5()
```

AST · строки 130–133

```
131 Пустое тело функции.
```

<a id="sym-1200515"></a>

## FMD5::Update

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 135 · function

```
void FMD5::Update(const uint8 * input,uint64 inputLen)
```

AST · строки 135–168

```
137 Объявляет — uint64 i, index, partLen;
140 Записывает в index значение (int32)((Context.count[0] >> 3) & 0x3F)
143 Объявляет — uint64 inputBitCount = inputLen << 3;
144 Объявляет — uint64 newBitCount = (uint64(Context.count[0]) | (uint64(Context.count[1]) << 32)) + inputBitCount;
145 Записывает в Context.count[0] значение uint32(newBitCount)
146 Записывает в Context.count[1] значение uint32(newBitCount >> 32)
148 Записывает в partLen значение 64 - index
151 Если (inputLen >= partLen)
153   Вызывает FMemory::Memcpy( &Context.buffer[index], input, partLen )
154   Вызывает Transform( Context.state, Context.buffer )
155   Цикл — for (i = partLen; i + 63 < inputLen; i += 64)
157     Вызывает Transform( Context.state, &input[i] )
159   Записывает в index значение 0
161 Иначе
163   Записывает в i значение 0
167 Вызывает FMemory::Memcpy( &Context.buffer[index], &input[i], inputLen-i )
```

<a id="sym-1200516"></a>

## FMD5::Final

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 170 · function

```
void FMD5::Final(uint8 * digest)
```

AST · строки 170–191

```
172 Объявляет — uint8 bits[8];
173 Объявляет — int32 index, padLen;
176 Вызывает Encode( bits, Context.count, 8 )
179 Записывает в index значение (int32)((Context.count[0] >> 3) & 0x3f)
180 Записывает в padLen значение (index < 56) ? (56 - index) : (120 - index)
181 Вызывает Update( PADDING, padLen )
184 Вызывает Update( bits, 8 )
187 Вызывает Encode( digest, Context.state, 16 )
190 Вызывает FMemory::Memset( &Context, 0, sizeof(Context) )
```

<a id="sym-1200517"></a>

## FMD5::Transform

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 193 · function

```
void FMD5::Transform(uint32 * state,const uint8 * block)
```

AST · строки 193–278

```
195 Объявляет — uint32 a = state[0], b = state[1], c = state[2], d = state[3], x[16];
197 Вызывает Decode( x, block, 64 )
200 Вызывает MD5_FF (a, b, c, d, x[ 0], _S11, 0xd76aa478)
201 Вызывает MD5_FF (d, a, b, c, x[ 1], _S12, 0xe8c7b756)
202 Вызывает MD5_FF (c, d, a, b, x[ 2], _S13, 0x242070db)
203 Вызывает MD5_FF (b, c, d, a, x[ 3], _S14, 0xc1bdceee)
204 Вызывает MD5_FF (a, b, c, d, x[ 4], _S11, 0xf57c0faf)
205 Вызывает MD5_FF (d, a, b, c, x[ 5], _S12, 0x4787c62a)
206 Вызывает MD5_FF (c, d, a, b, x[ 6], _S13, 0xa8304613)
207 Вызывает MD5_FF (b, c, d, a, x[ 7], _S14, 0xfd469501)
208 Вызывает MD5_FF (a, b, c, d, x[ 8], _S11, 0x698098d8)
209 Вызывает MD5_FF (d, a, b, c, x[ 9], _S12, 0x8b44f7af)
210 Вызывает MD5_FF (c, d, a, b, x[10], _S13, 0xffff5bb1)
211 Вызывает MD5_FF (b, c, d, a, x[11], _S14, 0x895cd7be)
212 Вызывает MD5_FF (a, b, c, d, x[12], _S11, 0x6b901122)
213 Вызывает MD5_FF (d, a, b, c, x[13], _S12, 0xfd987193)
214 Вызывает MD5_FF (c, d, a, b, x[14], _S13, 0xa679438e)
215 Вызывает MD5_FF (b, c, d, a, x[15], _S14, 0x49b40821)
218 Вызывает MD5_GG (a, b, c, d, x[ 1], _S21, 0xf61e2562)
219 Вызывает MD5_GG (d, a, b, c, x[ 6], _S22, 0xc040b340)
220 Вызывает MD5_GG (c, d, a, b, x[11], _S23, 0x265e5a51)
221 Вызывает MD5_GG (b, c, d, a, x[ 0], _S24, 0xe9b6c7aa)
222 Вызывает MD5_GG (a, b, c, d, x[ 5], _S21, 0xd62f105d)
223 Вызывает MD5_GG (d, a, b, c, x[10], _S22, 0x2441453)
224 Вызывает MD5_GG (c, d, a, b, x[15], _S23, 0xd8a1e681)
225 Вызывает MD5_GG (b, c, d, a, x[ 4], _S24, 0xe7d3fbc8)
226 Вызывает MD5_GG (a, b, c, d, x[ 9], _S21, 0x21e1cde6)
227 Вызывает MD5_GG (d, a, b, c, x[14], _S22, 0xc33707d6)
228 Вызывает MD5_GG (c, d, a, b, x[ 3], _S23, 0xf4d50d87)
229 Вызывает MD5_GG (b, c, d, a, x[ 8], _S24, 0x455a14ed)
230 Вызывает MD5_GG (a, b, c, d, x[13], _S21, 0xa9e3e905)
231 Вызывает MD5_GG (d, a, b, c, x[ 2], _S22, 0xfcefa3f8)
232 Вызывает MD5_GG (c, d, a, b, x[ 7], _S23, 0x676f02d9)
233 Вызывает MD5_GG (b, c, d, a, x[12], _S24, 0x8d2a4c8a)
236 Вызывает MD5_HH (a, b, c, d, x[ 5], _S31, 0xfffa3942)
237 Вызывает MD5_HH (d, a, b, c, x[ 8], _S32, 0x8771f681)
238 Вызывает MD5_HH (c, d, a, b, x[11], _S33, 0x6d9d6122)
239 Вызывает MD5_HH (b, c, d, a, x[14], _S34, 0xfde5380c)
240 Вызывает MD5_HH (a, b, c, d, x[ 1], _S31, 0xa4beea44)
241 Вызывает MD5_HH (d, a, b, c, x[ 4], _S32, 0x4bdecfa9)
242 Вызывает MD5_HH (c, d, a, b, x[ 7], _S33, 0xf6bb4b60)
243 Вызывает MD5_HH (b, c, d, a, x[10], _S34, 0xbebfbc70)
244 Вызывает MD5_HH (a, b, c, d, x[13], _S31, 0x289b7ec6)
245 Вызывает MD5_HH (d, a, b, c, x[ 0], _S32, 0xeaa127fa)
246 Вызывает MD5_HH (c, d, a, b, x[ 3], _S33, 0xd4ef3085)
247 Вызывает MD5_HH (b, c, d, a, x[ 6], _S34, 0x4881d05)
248 Вызывает MD5_HH (a, b, c, d, x[ 9], _S31, 0xd9d4d039)
249 Вызывает MD5_HH (d, a, b, c, x[12], _S32, 0xe6db99e5)
250 Вызывает MD5_HH (c, d, a, b, x[15], _S33, 0x1fa27cf8)
251 Вызывает MD5_HH (b, c, d, a, x[ 2], _S34, 0xc4ac5665)
254 Вызывает MD5_II (a, b, c, d, x[ 0], _S41, 0xf4292244)
255 Вызывает MD5_II (d, a, b, c, x[ 7], _S42, 0x432aff97)
256 Вызывает MD5_II (c, d, a, b, x[14], _S43, 0xab9423a7)
257 Вызывает MD5_II (b, c, d, a, x[ 5], _S44, 0xfc93a039)
258 Вызывает MD5_II (a, b, c, d, x[12], _S41, 0x655b59c3)
259 Вызывает MD5_II (d, a, b, c, x[ 3], _S42, 0x8f0ccc92)
260 Вызывает MD5_II (c, d, a, b, x[10], _S43, 0xffeff47d)
261 Вызывает MD5_II (b, c, d, a, x[ 1], _S44, 0x85845dd1)
262 Вызывает MD5_II (a, b, c, d, x[ 8], _S41, 0x6fa87e4f)
263 Вызывает MD5_II (d, a, b, c, x[15], _S42, 0xfe2ce6e0)
264 Вызывает MD5_II (c, d, a, b, x[ 6], _S43, 0xa3014314)
265 Вызывает MD5_II (b, c, d, a, x[13], _S44, 0x4e0811a1)
266 Вызывает MD5_II (a, b, c, d, x[ 4], _S41, 0xf7537e82)
267 Вызывает MD5_II (d, a, b, c, x[11], _S42, 0xbd3af235)
268 Вызывает MD5_II (c, d, a, b, x[ 2], _S43, 0x2ad7d2bb)
269 Вызывает MD5_II (b, c, d, a, x[ 9], _S44, 0xeb86d391)
271 Обновляет state[0] операцией += с a
272 Обновляет state[1] операцией += с b
273 Обновляет state[2] операцией += с c
274 Обновляет state[3] операцией += с d
277 Вызывает FMemory::Memset( x, 0, sizeof(x) )
```

<a id="sym-1200518"></a>

## FMD5::Encode

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 280 · function

```
void FMD5::Encode(uint8 * output,const uint32 * input,int32 len)
```

AST · строки 280–291

```
282 Объявляет — int32 i, j;
284 Цикл — for (i = 0, j = 0; j < len; i++, j += 4)
286   Записывает в output[j] значение (uint8)(input[i] & 0xff)
287   Записывает в output[j+1] значение (uint8)((input[i] >> 8) & 0xff)
288   Записывает в output[j+2] значение (uint8)((input[i] >> 16) & 0xff)
289   Записывает в output[j+3] значение (uint8)((input[i] >> 24) & 0xff)
```

<a id="sym-1200519"></a>

## FMD5::Decode

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 293 · function

```
void FMD5::Decode(uint32 * output,const uint8 * input,int32 len)
```

AST · строки 293–302

```
295 Объявляет — int32 i, j;
297 Цикл — for (i = 0, j = 0; j < len; i++, j += 4)
299   Записывает в output[i] значение ((uint32)input[j]) | (((uint32)input[j+1]) << 8) | (((uint32)input[j+2]) << 16) | (((uint32)input[j+3]) << 24)
```

<a id="sym-1200520"></a>

## FMD5Hash::LexToString

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 498 · function

```
FString FMD5Hash::LexToString() const
```

AST · строки 498–508

```
500 Если (!bIsValid)
502   Возвращает FString()
505 Возвращает FString::Printf(TEXT("%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x%02x"), Bytes[0], Bytes[1], Bytes[2], Bytes[3], Bytes[4], Bytes[5], Bytes[6], Bytes[7], Bytes[8], Bytes[9], Bytes[10], Bytes[11], Bytes[12], Bytes[13], Bytes[14], Bytes[15])
```

<a id="sym-1200521"></a>

## FMD5Hash::LexFromString

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 510 · function

```
void FMD5Hash::LexFromString(const TCHAR * Buffer)
```

AST · строки 510–561

```
512 Объявляет — auto HexCharacterToDecimalValue = [](const TCHAR InHexChar, uint8& OutDecValue) -> bool { TCHAR Base = TEXT('\0'); if (InHexChar >= '0' && InHexChar <= '9') { OutDecValue = (uint8)(InHexChar - '0'); } else if (InHexChar >= 'A' && InHexChar <= 'F') { OutDecValue = (uint8)((InHexChar - 'A') + 10); } else if (InHexChar >= 'a' && InHexChar <= 'f') { OutDecValue = (uint8)((InHexChar - 'a') + 10); } else { return false; } return true; };
535 Объявляет — uint8 NewBytes[16];
536 Цикл — for (int32 ByteIndex = 0, BufferIndex = 0; ByteIndex < 16; ++ByteIndex)
538   Объявляет — const TCHAR FirstChar = Buffer[BufferIndex++];
539   Если (FirstChar == '\0')
541     Завершает вызов без значения
544   Объявляет — const TCHAR SecondChar = Buffer[BufferIndex++];
545   Если (SecondChar == '\0')
547     Завершает вызов без значения
550   Объявляет — uint8 FirstCharVal, SecondCharVal;
551   Если (!HexCharacterToDecimalValue(FirstChar, FirstCharVal) || !HexCharacterToDecimalValue(SecondChar, SecondCharVal))
553     Завершает вызов без значения
556   Записывает в NewBytes[ByteIndex] значение (uint8)((FirstCharVal << 4) + SecondCharVal)
559 Вызывает FMemory::Memcpy(Bytes, NewBytes, 16)
560 Записывает в bIsValid значение true
```

<a id="sym-1200522"></a>

## FMD5Hash::LexFromString::__anonaf3902b11102

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 513 · function

```
bool FMD5Hash::LexFromString::__anonaf3902b11102(const TCHAR InHexChar, uint8& OutDecValue)
```

Лямбда AST · строки 513–533

```
512 Захват лямбды — []
514 Объявляет — TCHAR Base = TEXT('\0');
515 Если (InHexChar >= '0' && InHexChar <= '9')
517   Записывает в OutDecValue значение (uint8)(InHexChar - '0')
519 Иначе
519   Если (InHexChar >= 'A' && InHexChar <= 'F')
521     Записывает в OutDecValue значение (uint8)((InHexChar - 'A') + 10)
523   Иначе
523     Если (InHexChar >= 'a' && InHexChar <= 'f')
525       Записывает в OutDecValue значение (uint8)((InHexChar - 'a') + 10)
527     Иначе
529       Возвращает false
532 Возвращает true
```

<a id="sym-1200523"></a>

## FMD5Hash::HashFile

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 563 · function

```
FMD5Hash FMD5Hash::HashFile(const TCHAR * InFilename,TArray<uint8> * Buffer)
```

AST · строки 563–570

```
565 Объявляет — FArchive* Ar = IFileManager::Get().CreateFileReader(InFilename);
566 Объявляет — FMD5Hash Result = HashFileFromArchive( Ar, Buffer );
567 Операция — delete Ar
569 Возвращает Result
```

<a id="sym-1200524"></a>

## FMD5Hash::HashFileFromArchive

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 572 · function

```
FMD5Hash FMD5Hash::HashFileFromArchive(FArchive * Ar,TArray<uint8> * Buffer)
```

AST · строки 572–602

```
574 Объявляет — FMD5Hash Hash;
575 Если (Ar)
577   Объявляет — TArray<uint8> LocalScratch;
578   Если (!Buffer)
580     Вызывает LocalScratch.SetNumUninitialized(1024 * 64)
581     Записывает в Buffer значение &LocalScratch
583   Объявляет — FMD5 MD5;
585   Объявляет — const int64 Size = Ar->TotalSize();
586   Объявляет — int64 Position = 0;
589   Цикл с условием — while (Position < Size)
591     Объявляет — const auto ReadNum = FMath::Min(Size - Position, (int64)Buffer->Num());
592     Вызывает Ar->Serialize(Buffer->GetData(), ReadNum)
593     Вызывает MD5.Update(Buffer->GetData(), ReadNum)
595     Обновляет Position операцией += с ReadNum
598   Вызывает Hash.Set(MD5)
601 Возвращает Hash
```

<a id="sym-1200525"></a>

## FMD5Hash::WriteCompactBinary

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 604 · function

```
FCbWriter & FMD5Hash::WriteCompactBinary(FCbWriter & Writer) const
```

Границы Ctags · строки 604–609

```
607 Вызывает Writer.AddBinary(MakeMemoryView(Bytes, GetSize()))
608 Возвращает Writer
```

<a id="sym-1200526"></a>

## FMD5Hash::LoadFromCompactBinary

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 611 · function

```
bool FMD5Hash::LoadFromCompactBinary(const FCbFieldView & Field)
```

AST · строки 611–623

```
613 Объявляет — FMemoryView BinaryView = const_cast<FCbFieldView&>(Field).AsBinaryView();
614 Если (BinaryView.GetSize() != GetSize())
616   Записывает в bIsValid значение false
617   Возвращает false
620 Вызывает FMemory::Memcpy(Bytes, BinaryView.GetData(), GetSize())
621 Записывает в bIsValid значение true
622 Возвращает true
```

<a id="sym-1200527"></a>

## FSHAHash::LoadFromCompactBinary

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 661 · function

```
bool FSHAHash::LoadFromCompactBinary(const FCbFieldView & Field)
```

AST · строки 661–671

```
663 Объявляет — FMemoryView Bytes = const_cast<FCbFieldView&>(Field).AsBinaryView();
664 Если (Bytes.GetSize() != sizeof(Hash))
666   Записывает в *this значение FSHAHash()
667   Возвращает false
669 Вызывает FMemory::Memcpy(Hash, Bytes.GetData(), Bytes.GetSize())
670 Возвращает true
```

<a id="sym-1200528"></a>

## FSHAHash::WriteCompactBinary

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 673 · function

```
FCbWriter & FSHAHash::WriteCompactBinary(FCbWriter & Writer) const
```

Границы Ctags · строки 673–677

```
675 Вызывает Writer.AddBinary(FMemoryView(&Hash, sizeof(Hash)))
676 Возвращает Writer
```

<a id="sym-1200529"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 679 · function

```
void Freeze::IntrinsicToString(const FSHAHash & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

AST · строки 679–682

```
681 Вызывает OutContext.String->Appendf(TEXT("%s\n"), *Object.ToString())
```

<a id="sym-1200530"></a>

## FSHA1::FSHA1

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 684 · function

```
FSHA1::FSHA1()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает Reset()
```

<a id="sym-1200531"></a>

## FSHA1::~FSHA1

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 689 · function

```
FSHA1::~FSHA1()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает Reset()
```

<a id="sym-1200532"></a>

## FSHA1::Reset

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 694 · function

```
void FSHA1::Reset()
```

AST · строки 694–705

```
697 Записывает в m_state[0] значение 0x67452301
698 Записывает в m_state[1] значение 0xEFCDAB89
699 Записывает в m_state[2] значение 0x98BADCFE
700 Записывает в m_state[3] значение 0x10325476
701 Записывает в m_state[4] значение 0xC3D2E1F0
704 Записывает в m_count значение 0
```

<a id="sym-1200533"></a>

## DetectShaInstructions

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 709 · function

```
bool DetectShaInstructions()
```

AST · строки 709–723

```
711 Объявляет — int info1[4];
712 Объявляет — int info7[4];
713 Ветка препроцессора — #if PLATFORM_COMPILER_CLANG
714   Вызывает __cpuid(1, info1[0], info1[1], info1[2], info1[3])
715   Вызывает __cpuid_count(7, 0, info7[0], info7[1], info7[2], info7[3])
716   Ветка препроцессора — #else
717     Вызывает __cpuid(info1, 1)
718     Вызывает __cpuidex(info7, 7, 0)
720 Объявляет — bool bHasSSSE3 = (info1[2] & 0x00000200) != 0;
721 Объявляет — bool bHasSHA = (info7[1] & 0x20000000) != 0;
722 Возвращает bHasSSSE3 && bHasSHA
```

<a id="sym-1200534"></a>

## CanUseShaInstructions

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 725 · function

```
bool CanUseShaInstructions()
```

AST · строки 725–735

```
727 Ветка препроцессора — #if UE_PLATFORM_SHA_FALLBACK
729   Объявляет — static bool bCanUse = DetectShaInstructions();
730   Возвращает bCanUse
731   Ветка препроцессора — #else
733     Возвращает true
```

<a id="sym-1200535"></a>

## Sha1TransformX86

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 741 · function

```
void Sha1TransformX86(uint32 * State,const void * Buffer,uint64 Size)
```

AST · строки 741–935

```
747 Объявляет — __m128i REVERSE_BYTES = _mm_setr_epi8( 0x0f, 0x0e, 0x0d, 0x0c, 0x0b, 0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00);
752 Объявляет — __m128i ABCD = _mm_loadu_si128((const __m128i*)State);
753 Объявляет — __m128i E0 = _mm_setr_epi32(0, 0, 0, State[4]);
754 Записывает в ABCD значение _mm_shuffle_epi32(ABCD, _MM_SHUFFLE(0, 1, 2, 3))
756 Объявляет — const __m128i* Data = (const __m128i*)Buffer;
757 Цикл с условием — while (Size >= SHA1_BLOCK_SIZE)
759   Объявляет — __m128i E1;
762   Объявляет — __m128i ABCD_SAVE = ABCD;
763   Объявляет — __m128i E_SAVE = E0;
766   Объявляет — __m128i M0 = _mm_loadu_si128(Data + 0);
767   Объявляет — __m128i M1 = _mm_loadu_si128(Data + 1);
768   Объявляет — __m128i M2 = _mm_loadu_si128(Data + 2);
769   Объявляет — __m128i M3 = _mm_loadu_si128(Data + 3);
770   Записывает в M0 значение _mm_shuffle_epi8(M0, REVERSE_BYTES)
771   Записывает в M1 значение _mm_shuffle_epi8(M1, REVERSE_BYTES)
772   Записывает в M2 значение _mm_shuffle_epi8(M2, REVERSE_BYTES)
773   Записывает в M3 значение _mm_shuffle_epi8(M3, REVERSE_BYTES)
776   Записывает в E0 значение _mm_add_epi32(E0, M0)
777   Записывает в E1 значение ABCD
778   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 0)
781   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M1)
782   Записывает в E0 значение ABCD
783   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 0)
784   Записывает в M0 значение _mm_sha1msg1_epu32(M0, M1)
787   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M2)
788   Записывает в E1 значение ABCD
789   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 0)
790   Записывает в M1 значение _mm_sha1msg1_epu32(M1, M2)
791   Записывает в M0 значение _mm_xor_si128(M0, M2)
794   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M3)
795   Записывает в E0 значение ABCD
796   Записывает в M0 значение _mm_sha1msg2_epu32(M0, M3)
797   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 0)
798   Записывает в M2 значение _mm_sha1msg1_epu32(M2, M3)
799   Записывает в M1 значение _mm_xor_si128(M1, M3)
802   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M0)
803   Записывает в E1 значение ABCD
804   Записывает в M1 значение _mm_sha1msg2_epu32(M1, M0)
805   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 0)
806   Записывает в M3 значение _mm_sha1msg1_epu32(M3, M0)
807   Записывает в M2 значение _mm_xor_si128(M2, M0)
810   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M1)
811   Записывает в E0 значение ABCD
812   Записывает в M2 значение _mm_sha1msg2_epu32(M2, M1)
813   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 1)
814   Записывает в M0 значение _mm_sha1msg1_epu32(M0, M1)
815   Записывает в M3 значение _mm_xor_si128(M3, M1)
818   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M2)
819   Записывает в E1 значение ABCD
820   Записывает в M3 значение _mm_sha1msg2_epu32(M3, M2)
821   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 1)
822   Записывает в M1 значение _mm_sha1msg1_epu32(M1, M2)
823   Записывает в M0 значение _mm_xor_si128(M0, M2)
826   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M3)
827   Записывает в E0 значение ABCD
828   Записывает в M0 значение _mm_sha1msg2_epu32(M0, M3)
829   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 1)
830   Записывает в M2 значение _mm_sha1msg1_epu32(M2, M3)
831   Записывает в M1 значение _mm_xor_si128(M1, M3)
834   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M0)
835   Записывает в E1 значение ABCD
836   Записывает в M1 значение _mm_sha1msg2_epu32(M1, M0)
837   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 1)
838   Записывает в M3 значение _mm_sha1msg1_epu32(M3, M0)
839   Записывает в M2 значение _mm_xor_si128(M2, M0)
842   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M1)
843   Записывает в E0 значение ABCD
844   Записывает в M2 значение _mm_sha1msg2_epu32(M2, M1)
845   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 1)
846   Записывает в M0 значение _mm_sha1msg1_epu32(M0, M1)
847   Записывает в M3 значение _mm_xor_si128(M3, M1)
850   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M2)
851   Записывает в E1 значение ABCD
852   Записывает в M3 значение _mm_sha1msg2_epu32(M3, M2)
853   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 2)
854   Записывает в M1 значение _mm_sha1msg1_epu32(M1, M2)
855   Записывает в M0 значение _mm_xor_si128(M0, M2)
858   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M3)
859   Записывает в E0 значение ABCD
860   Записывает в M0 значение _mm_sha1msg2_epu32(M0, M3)
861   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 2)
862   Записывает в M2 значение _mm_sha1msg1_epu32(M2, M3)
863   Записывает в M1 значение _mm_xor_si128(M1, M3)
866   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M0)
867   Записывает в E1 значение ABCD
868   Записывает в M1 значение _mm_sha1msg2_epu32(M1, M0)
869   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 2)
870   Записывает в M3 значение _mm_sha1msg1_epu32(M3, M0)
871   Записывает в M2 значение _mm_xor_si128(M2, M0)
874   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M1)
875   Записывает в E0 значение ABCD
876   Записывает в M2 значение _mm_sha1msg2_epu32(M2, M1)
877   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 2)
878   Записывает в M0 значение _mm_sha1msg1_epu32(M0, M1)
879   Записывает в M3 значение _mm_xor_si128(M3, M1)
882   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M2)
883   Записывает в E1 значение ABCD
884   Записывает в M3 значение _mm_sha1msg2_epu32(M3, M2)
885   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 2)
886   Записывает в M1 значение _mm_sha1msg1_epu32(M1, M2)
887   Записывает в M0 значение _mm_xor_si128(M0, M2)
890   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M3)
891   Записывает в E0 значение ABCD
892   Записывает в M0 значение _mm_sha1msg2_epu32(M0, M3)
893   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 3)
894   Записывает в M2 значение _mm_sha1msg1_epu32(M2, M3)
895   Записывает в M1 значение _mm_xor_si128(M1, M3)
898   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M0)
899   Записывает в E1 значение ABCD
900   Записывает в M1 значение _mm_sha1msg2_epu32(M1, M0)
901   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 3)
902   Записывает в M3 значение _mm_sha1msg1_epu32(M3, M0)
903   Записывает в M2 значение _mm_xor_si128(M2, M0)
906   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M1)
907   Записывает в E0 значение ABCD
908   Записывает в M2 значение _mm_sha1msg2_epu32(M2, M1)
909   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 3)
910   Записывает в M3 значение _mm_xor_si128(M3, M1)
913   Записывает в E0 значение _mm_sha1nexte_epu32(E0, M2)
914   Записывает в E1 значение ABCD
915   Записывает в M3 значение _mm_sha1msg2_epu32(M3, M2)
916   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E0, 3)
919   Записывает в E1 значение _mm_sha1nexte_epu32(E1, M3)
920   Записывает в E0 значение ABCD
921   Записывает в ABCD значение _mm_sha1rnds4_epu32(ABCD, E1, 3)
924   Записывает в E0 значение _mm_sha1nexte_epu32(E0, E_SAVE)
925   Записывает в ABCD значение _mm_add_epi32(ABCD, ABCD_SAVE)
927   Обновляет Data операцией += с 4
928   Обновляет Size операцией -= с SHA1_BLOCK_SIZE
932 Записывает в ABCD значение _mm_shuffle_epi32(ABCD, _MM_SHUFFLE(0, 1, 2, 3))
933 Вызывает _mm_storeu_si128((__m128i*)State, ABCD)
934 Записывает в State[4] значение _mm_extract_epi32(E0, 3)
```

<a id="sym-1200536"></a>

## Sha1TransformARMV8

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 945 · function

```
void Sha1TransformARMV8(uint32 * State,const uint8_t * Buffer,uint64 Size)
```

AST · строки 945–1112

```
950 Объявляет — uint32x4_t ABCD = vld1q_u32(State);
951 Объявляет — uint32 E0 = State[4];
953 Цикл с условием — while (Size >= SHA1_BLOCK_SIZE)
956   Объявляет — uint32x4_t ABCD_SAVE = ABCD;
957   Объявляет — uint32_t E0_SAVE = E0;
960   Объявляет — uint32x4_t M0 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(Buffer + 0 * 16)));
961   Объявляет — uint32x4_t M1 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(Buffer + 1 * 16)));
962   Объявляет — uint32x4_t M2 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(Buffer + 2 * 16)));
963   Объявляет — uint32x4_t M3 = vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(Buffer + 3 * 16)));
965   Объявляет — uint32x4_t T0 = vaddq_u32(M0, vdupq_n_u32(0x5A827999));
966   Объявляет — uint32x4_t T1 = vaddq_u32(M1, vdupq_n_u32(0x5A827999));
967   Объявляет — uint32 E1;
970   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
971   Записывает в ABCD значение vsha1cq_u32(ABCD, E0, T0)
972   Записывает в T0 значение vaddq_u32(M2, vdupq_n_u32(0x5A827999))
973   Записывает в M0 значение vsha1su0q_u32(M0, M1, M2)
976   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
977   Записывает в ABCD значение vsha1cq_u32(ABCD, E1, T1)
978   Записывает в T1 значение vaddq_u32(M3, vdupq_n_u32(0x5A827999))
979   Записывает в M0 значение vsha1su1q_u32(M0, M3)
980   Записывает в M1 значение vsha1su0q_u32(M1, M2, M3)
983   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
984   Записывает в ABCD значение vsha1cq_u32(ABCD, E0, T0)
985   Записывает в T0 значение vaddq_u32(M0, vdupq_n_u32(0x5A827999))
986   Записывает в M1 значение vsha1su1q_u32(M1, M0)
987   Записывает в M2 значение vsha1su0q_u32(M2, M3, M0)
990   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
991   Записывает в ABCD значение vsha1cq_u32(ABCD, E1, T1)
992   Записывает в T1 значение vaddq_u32(M1, vdupq_n_u32(0x6ED9EBA1))
993   Записывает в M2 значение vsha1su1q_u32(M2, M1)
994   Записывает в M3 значение vsha1su0q_u32(M3, M0, M1)
997   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
998   Записывает в ABCD значение vsha1cq_u32(ABCD, E0, T0)
999   Записывает в T0 значение vaddq_u32(M2, vdupq_n_u32(0x6ED9EBA1))
1000   Записывает в M3 значение vsha1su1q_u32(M3, M2)
1001   Записывает в M0 значение vsha1su0q_u32(M0, M1, M2)
1004   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1005   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1006   Записывает в T1 значение vaddq_u32(M3, vdupq_n_u32(0x6ED9EBA1))
1007   Записывает в M0 значение vsha1su1q_u32(M0, M3)
1008   Записывает в M1 значение vsha1su0q_u32(M1, M2, M3)
1011   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1012   Записывает в ABCD значение vsha1pq_u32(ABCD, E0, T0)
1013   Записывает в T0 значение vaddq_u32(M0, vdupq_n_u32(0x6ED9EBA1))
1014   Записывает в M1 значение vsha1su1q_u32(M1, M0)
1015   Записывает в M2 значение vsha1su0q_u32(M2, M3, M0)
1018   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1019   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1020   Записывает в T1 значение vaddq_u32(M1, vdupq_n_u32(0x6ED9EBA1))
1021   Записывает в M2 значение vsha1su1q_u32(M2, M1)
1022   Записывает в M3 значение vsha1su0q_u32(M3, M0, M1)
1025   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1026   Записывает в ABCD значение vsha1pq_u32(ABCD, E0, T0)
1027   Записывает в T0 значение vaddq_u32(M2, vdupq_n_u32(0x8F1BBCDC))
1028   Записывает в M3 значение vsha1su1q_u32(M3, M2)
1029   Записывает в M0 значение vsha1su0q_u32(M0, M1, M2)
1032   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1033   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1034   Записывает в T1 значение vaddq_u32(M3, vdupq_n_u32(0x8F1BBCDC))
1035   Записывает в M0 значение vsha1su1q_u32(M0, M3)
1036   Записывает в M1 значение vsha1su0q_u32(M1, M2, M3)
1039   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1040   Записывает в ABCD значение vsha1mq_u32(ABCD, E0, T0)
1041   Записывает в T0 значение vaddq_u32(M0, vdupq_n_u32(0x8F1BBCDC))
1042   Записывает в M1 значение vsha1su1q_u32(M1, M0)
1043   Записывает в M2 значение vsha1su0q_u32(M2, M3, M0)
1046   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1047   Записывает в ABCD значение vsha1mq_u32(ABCD, E1, T1)
1048   Записывает в T1 значение vaddq_u32(M1, vdupq_n_u32(0x8F1BBCDC))
1049   Записывает в M2 значение vsha1su1q_u32(M2, M1)
1050   Записывает в M3 значение vsha1su0q_u32(M3, M0, M1)
1053   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1054   Записывает в ABCD значение vsha1mq_u32(ABCD, E0, T0)
1055   Записывает в T0 значение vaddq_u32(M2, vdupq_n_u32(0x8F1BBCDC))
1056   Записывает в M3 значение vsha1su1q_u32(M3, M2)
1057   Записывает в M0 значение vsha1su0q_u32(M0, M1, M2)
1060   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1061   Записывает в ABCD значение vsha1mq_u32(ABCD, E1, T1)
1062   Записывает в T1 значение vaddq_u32(M3, vdupq_n_u32(0xCA62C1D6))
1063   Записывает в M0 значение vsha1su1q_u32(M0, M3)
1064   Записывает в M1 значение vsha1su0q_u32(M1, M2, M3)
1067   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1068   Записывает в ABCD значение vsha1mq_u32(ABCD, E0, T0)
1069   Записывает в T0 значение vaddq_u32(M0, vdupq_n_u32(0xCA62C1D6))
1070   Записывает в M1 значение vsha1su1q_u32(M1, M0)
1071   Записывает в M2 значение vsha1su0q_u32(M2, M3, M0)
1074   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1075   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1076   Записывает в T1 значение vaddq_u32(M1, vdupq_n_u32(0xCA62C1D6))
1077   Записывает в M2 значение vsha1su1q_u32(M2, M1)
1078   Записывает в M3 значение vsha1su0q_u32(M3, M0, M1)
1081   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1082   Записывает в ABCD значение vsha1pq_u32(ABCD, E0, T0)
1083   Записывает в T0 значение vaddq_u32(M2, vdupq_n_u32(0xCA62C1D6))
1084   Записывает в M3 значение vsha1su1q_u32(M3, M2)
1085   Записывает в M0 значение vsha1su0q_u32(M0, M1, M2)
1088   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1089   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1090   Записывает в T1 значение vaddq_u32(M3, vdupq_n_u32(0xCA62C1D6))
1091   Записывает в M0 значение vsha1su1q_u32(M0, M3)
1094   Записывает в E1 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1095   Записывает в ABCD значение vsha1pq_u32(ABCD, E0, T0)
1098   Записывает в E0 значение vsha1h_u32(vgetq_lane_u32(ABCD, 0))
1099   Записывает в ABCD значение vsha1pq_u32(ABCD, E1, T1)
1102   Обновляет E0 операцией += с E0_SAVE
1103   Записывает в ABCD значение vaddq_u32(ABCD_SAVE, ABCD)
1105   Обновляет Buffer операцией += с SHA1_BLOCK_SIZE
1106   Обновляет Size операцией -= с SHA1_BLOCK_SIZE
1110 Вызывает vst1q_u32(State, ABCD)
1111 Записывает в State[4] значение E0
```

<a id="sym-1200537"></a>

## FSHA1::Transform

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1116 · function

```
void FSHA1::Transform(const uint8 * buffer,uint64 len)
```

AST · строки 1116–1192

```
1118 Ветка препроцессора — #if UE_PLATFORM_SHA_X86
1119   Если (CanUseShaInstructions())
1121     Вызывает Sha1TransformX86(m_state, buffer, len)
1122     Завершает вызов без значения
1126 Ветка препроцессора — #if UE_PLATFORM_SHA_ARMV8
1127   Вызывает Sha1TransformARMV8(m_state, buffer, len)
1128   Завершает вызов без значения
1131 Ветка препроцессора — #if UE_PLATFORM_SHA_FALLBACK
1134   Объявляет — uint32 a = m_state[0];
1135   Объявляет — uint32 b = m_state[1];
1136   Объявляет — uint32 c = m_state[2];
1137   Объявляет — uint32 d = m_state[3];
1138   Объявляет — uint32 e = m_state[4];
1140   Цикл с условием — while (len >= SHA1_BLOCK_SIZE)
1142     Объявляет — uint32 block[16];
1143     Вызывает FMemory::Memcpy(block, buffer, SHA1_BLOCK_SIZE)
1146     Объявляет — uint32 a0 = a;
1147     Объявляет — uint32 b0 = b;
1148     Объявляет — uint32 c0 = c;
1149     Объявляет — uint32 d0 = d;
1150     Объявляет — uint32 e0 = e;
1153     Вызывает _R0(a,b,c,d,e, 0)
1153     Вызывает _R0(e,a,b,c,d, 1)
1153     Вызывает _R0(d,e,a,b,c, 2)
1153     Вызывает _R0(c,d,e,a,b, 3)
1154     Вызывает _R0(b,c,d,e,a, 4)
1154     Вызывает _R0(a,b,c,d,e, 5)
1154     Вызывает _R0(e,a,b,c,d, 6)
1154     Вызывает _R0(d,e,a,b,c, 7)
1155     Вызывает _R0(c,d,e,a,b, 8)
1155     Вызывает _R0(b,c,d,e,a, 9)
1155     Вызывает _R0(a,b,c,d,e,10)
1155     Вызывает _R0(e,a,b,c,d,11)
1156     Вызывает _R0(d,e,a,b,c,12)
1156     Вызывает _R0(c,d,e,a,b,13)
1156     Вызывает _R0(b,c,d,e,a,14)
1156     Вызывает _R0(a,b,c,d,e,15)
1157     Вызывает _R1(e,a,b,c,d,16)
1157     Вызывает _R1(d,e,a,b,c,17)
1157     Вызывает _R1(c,d,e,a,b,18)
1157     Вызывает _R1(b,c,d,e,a,19)
1158     Вызывает _R2(a,b,c,d,e,20)
1158     Вызывает _R2(e,a,b,c,d,21)
1158     Вызывает _R2(d,e,a,b,c,22)
1158     Вызывает _R2(c,d,e,a,b,23)
1159     Вызывает _R2(b,c,d,e,a,24)
1159     Вызывает _R2(a,b,c,d,e,25)
1159     Вызывает _R2(e,a,b,c,d,26)
1159     Вызывает _R2(d,e,a,b,c,27)
1160     Вызывает _R2(c,d,e,a,b,28)
1160     Вызывает _R2(b,c,d,e,a,29)
1160     Вызывает _R2(a,b,c,d,e,30)
1160     Вызывает _R2(e,a,b,c,d,31)
1161     Вызывает _R2(d,e,a,b,c,32)
1161     Вызывает _R2(c,d,e,a,b,33)
1161     Вызывает _R2(b,c,d,e,a,34)
1161     Вызывает _R2(a,b,c,d,e,35)
1162     Вызывает _R2(e,a,b,c,d,36)
1162     Вызывает _R2(d,e,a,b,c,37)
1162     Вызывает _R2(c,d,e,a,b,38)
1162     Вызывает _R2(b,c,d,e,a,39)
1163     Вызывает _R3(a,b,c,d,e,40)
1163     Вызывает _R3(e,a,b,c,d,41)
1163     Вызывает _R3(d,e,a,b,c,42)
1163     Вызывает _R3(c,d,e,a,b,43)
1164     Вызывает _R3(b,c,d,e,a,44)
1164     Вызывает _R3(a,b,c,d,e,45)
1164     Вызывает _R3(e,a,b,c,d,46)
1164     Вызывает _R3(d,e,a,b,c,47)
1165     Вызывает _R3(c,d,e,a,b,48)
1165     Вызывает _R3(b,c,d,e,a,49)
1165     Вызывает _R3(a,b,c,d,e,50)
1165     Вызывает _R3(e,a,b,c,d,51)
1166     Вызывает _R3(d,e,a,b,c,52)
1166     Вызывает _R3(c,d,e,a,b,53)
1166     Вызывает _R3(b,c,d,e,a,54)
1166     Вызывает _R3(a,b,c,d,e,55)
1167     Вызывает _R3(e,a,b,c,d,56)
1167     Вызывает _R3(d,e,a,b,c,57)
1167     Вызывает _R3(c,d,e,a,b,58)
1167     Вызывает _R3(b,c,d,e,a,59)
1168     Вызывает _R4(a,b,c,d,e,60)
1168     Вызывает _R4(e,a,b,c,d,61)
1168     Вызывает _R4(d,e,a,b,c,62)
1168     Вызывает _R4(c,d,e,a,b,63)
1169     Вызывает _R4(b,c,d,e,a,64)
1169     Вызывает _R4(a,b,c,d,e,65)
1169     Вызывает _R4(e,a,b,c,d,66)
1169     Вызывает _R4(d,e,a,b,c,67)
1170     Вызывает _R4(c,d,e,a,b,68)
1170     Вызывает _R4(b,c,d,e,a,69)
1170     Вызывает _R4(a,b,c,d,e,70)
1170     Вызывает _R4(e,a,b,c,d,71)
1171     Вызывает _R4(d,e,a,b,c,72)
1171     Вызывает _R4(c,d,e,a,b,73)
1171     Вызывает _R4(b,c,d,e,a,74)
1171     Вызывает _R4(a,b,c,d,e,75)
1172     Вызывает _R4(e,a,b,c,d,76)
1172     Вызывает _R4(d,e,a,b,c,77)
1172     Вызывает _R4(c,d,e,a,b,78)
1172     Вызывает _R4(b,c,d,e,a,79)
1175     Обновляет a операцией += с a0
1176     Обновляет b операцией += с b0
1177     Обновляет c операцией += с c0
1178     Обновляет d операцией += с d0
1179     Обновляет e операцией += с e0
1181     Обновляет buffer операцией += с SHA1_BLOCK_SIZE
1182     Обновляет len операцией -= с SHA1_BLOCK_SIZE
1186   Записывает в m_state[0] значение a
1187   Записывает в m_state[1] значение b
1188   Записывает в m_state[2] значение c
1189   Записывает в m_state[3] значение d
1190   Записывает в m_state[4] значение e
```

<a id="sym-1200538"></a>

## FSHA1::Update

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1205 · function

```
void FSHA1::Update(const uint8 * data,uint64 len)
```

AST · строки 1205–1237

```
1207 Если (len == 0)
1209   Завершает вызов без значения
1212 Объявляет — size_t left = m_count % SHA1_BLOCK_SIZE;
1213 Объявляет — size_t fill = SHA1_BLOCK_SIZE - left;
1215 Обновляет m_count операцией += с len
1217 Если (left && len >= fill)
1220   Вызывает FMemory::Memcpy(&m_buffer[left], data, fill)
1221   Вызывает Transform(m_buffer, SHA1_BLOCK_SIZE)
1222   Обновляет data операцией += с fill
1223   Обновляет len операцией -= с fill
1224   Записывает в left значение 0
1227 Если (len >= SHA1_BLOCK_SIZE)
1230   Вызывает Transform(data, len)
1231   Обновляет data операцией += с len & ~(SHA1_BLOCK_SIZE - 1)
1232   Обновляет len операцией %= с SHA1_BLOCK_SIZE
1236 Вызывает FMemory::Memcpy(&m_buffer[left], data, len)
```

<a id="sym-1200539"></a>

## FSHA1::UpdateWithString

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1240 · function

```
void FSHA1::UpdateWithString(const TCHAR * String,uint32 Length)
```

AST · строки 1240–1243

```
1242 Вызывает Update((const uint8*)StringCast<UCS2CHAR>(String, Length).Get(), Length * sizeof(UCS2CHAR))
```

<a id="sym-1200540"></a>

## FSHA1::Final

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1245 · function

```
void FSHA1::Final()
```

AST · строки 1245–1266

```
1248 Объявляет — uint8 finalcount[8];
1249 Цикл — for (int i = 0; i < 8; i++)
1251   Записывает в finalcount[i] значение (uint8)((m_count << 3) >> ((7 - i) * 8))
1255 Объявляет — size_t last = m_count % SHA1_BLOCK_SIZE;
1256 Объявляет — size_t padn = (last < SHA1_BLOCK_SIZE - 8) ? (SHA1_BLOCK_SIZE - 8 - last) : (2 * SHA1_BLOCK_SIZE - 8 - last);
1257 Вызывает Update(PADDING, padn)
1260 Вызывает Update(finalcount, sizeof(finalcount))
1262 Цикл — for (int i = 0; i < 20; i++)
1264   Записывает в m_digest[i] значение (uint8)(m_state[i >> 2] >> ((3 - (i & 3)) * 8))
```

<a id="sym-1200541"></a>

## FSHA1::GetHash

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1269 · function

```
void FSHA1::GetHash(uint8 * puDest) const
```

Передаёт управление FMemory::Memcpy с аргументами puDest, m_digest, 20. Сам вызов записан как отдельная инструкция.

AST · строки 1269–1272

```
1271 Вызывает FMemory::Memcpy(puDest, m_digest, 20)
```

<a id="sym-1200542"></a>

## FSHA1::HashBuffer

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1281 · function

```
void FSHA1::HashBuffer(const void * Data,uint64 DataSize,uint8 * OutHash)
```

AST · строки 1281–1288

```
1284 Объявляет — FSHA1 Sha;
1285 Вызывает Sha.Update((const uint8*)Data, DataSize)
1286 Вызывает Sha.Final()
1287 Вызывает Sha.GetHash(OutHash)
```

<a id="sym-1200543"></a>

## FSHA1::HMACBuffer

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1290 · function

```
void FSHA1::HMACBuffer(const void * Key,uint32 KeySize,const void * Data,uint64 DataSize,uint8 * OutHash)
```

AST · строки 1290–1346

```
1292 Объявляет — const uint8 BlockSize = 64;
1293 Объявляет — const uint8 HashSize = 20;
1294 Объявляет — uint8 FinalKey[BlockSize];
1297 Если (KeySize > BlockSize)
1299   Вызывает HashBuffer(Key, KeySize, FinalKey)
1301   Вызывает FMemory::Memzero(FinalKey + HashSize, BlockSize - HashSize)
1303 Иначе
1303   Если (KeySize < BlockSize)
1305     Вызывает FMemory::Memcpy(FinalKey, Key, KeySize)
1306     Вызывает FMemory::Memzero(FinalKey + KeySize, BlockSize - KeySize)
1308   Иначе
1310     Вызывает FMemory::Memcpy(FinalKey, Key, KeySize)
1314 Объявляет — uint8 OKeyPad[BlockSize];
1315 Объявляет — uint8 IKeyPad[BlockSize];
1317 Цикл — for (int32 i=0; i<BlockSize; i++)
1319   Записывает в OKeyPad[i] значение 0x5C ^ FinalKey[i]
1320   Записывает в IKeyPad[i] значение 0x36 ^ FinalKey[i]
1325 Объявляет — uint8* IKeyPad_Data = new uint8[UE_ARRAY_COUNT(IKeyPad) + DataSize];
1327 Вызывает FMemory::Memcpy(IKeyPad_Data, IKeyPad, UE_ARRAY_COUNT(IKeyPad))
1328 Вызывает FMemory::Memcpy(IKeyPad_Data + UE_ARRAY_COUNT(IKeyPad), Data, DataSize)
1331 Объявляет — uint8 IKeyPad_Data_Hash[HashSize];
1333 Вызывает HashBuffer(IKeyPad_Data, UE_ARRAY_COUNT(IKeyPad) + DataSize, IKeyPad_Data_Hash)
1335 Операция — delete[] IKeyPad_Data
1338 Объявляет — uint8 OKeyPad_IHash[UE_ARRAY_COUNT(OKeyPad) + HashSize];
1340 Вызывает FMemory::Memcpy(OKeyPad_IHash, OKeyPad, UE_ARRAY_COUNT(OKeyPad))
1341 Вызывает FMemory::Memcpy(OKeyPad_IHash + UE_ARRAY_COUNT(OKeyPad), IKeyPad_Data_Hash, HashSize)
1345 Вызывает HashBuffer(OKeyPad_IHash, UE_ARRAY_COUNT(OKeyPad_IHash), OutHash)
```

<a id="sym-1200544"></a>

## FSHA1::InitializeFileHashesFromBuffer

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1353 · function

```
void FSHA1::InitializeFileHashesFromBuffer(uint8 * Buffer,uint64 BufferSize,bool bDuplicateKeyMemory)
```

AST · строки 1353–1404

```
1356 Объявляет — bool bIsDoingFullFileHashes = true;
1358 Объявляет — uint64 Offset = 0;
1359 Цикл с условием — while (Offset < BufferSize)
1362   Объявляет — ANSICHAR* Filename = (ANSICHAR*)Buffer + Offset;
1365   Если (Filename[0])
1368     Обновляет Offset операцией += с FCStringAnsi::Strlen(Filename) + 1
1371     Если (FCStringAnsi::Strcmp(Filename, HASHES_SHA_DIVIDER) == 0)
1374       Записывает в bIsDoingFullFileHashes значение false
1377       Переходит к следующей итерации — continue;
1382     Объявляет — uint8* Hash;
1383     Если (bDuplicateKeyMemory)
1385       Записывает в Hash значение (uint8*)FMemory::Malloc(20)
1386       Вызывает FMemory::Memcpy(Hash, Buffer + Offset, 20)
1388     Иначе
1390       Записывает в Hash значение Buffer + Offset
1394     Вызывает (bIsDoingFullFileHashes ? FullFileSHAHashMap : ScriptSHAHashMap).Add(ANSI_TO_TCHAR(Filename), Hash)
1397     Обновляет Offset операцией += с 20
1402 Вызывает check(Offset == BufferSize)
```

<a id="sym-1200545"></a>

## FSHA1::GetFileSHAHash

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1417 · function

```
bool FSHA1::GetFileSHAHash(const TCHAR * Pathname,uint8 Hash[20],bool bIsFullPackageHash)
```

AST · строки 1417–1431

```
1420 Объявляет — uint8** HashData = (bIsFullPackageHash ? FullFileSHAHashMap : ScriptSHAHashMap).Find(FPaths::GetCleanFilename(Pathname).ToLower());
1423 Если (HashData && Hash)
1426   Вызывает FMemory::Memcpy(Hash, *HashData, 20)
1430 Возвращает HashData != NULL
```

<a id="sym-1200546"></a>

## FAsyncSHAVerify::DoWork

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1441 · function

```
void FAsyncSHAVerify::DoWork()
```

AST · строки 1441–1493

```
1444 Объявляет — bool bFailedHashLookup = false;
1446 Вызывает UE_LOGF(LogSHA, Log, "FAsyncSHAVerify running for hash [%ls]",*Pathname )
1449 Если (Pathname.Len() > 0)
1452   Если (FSHA1::GetFileSHAHash(*Pathname, Hash) == false)
1456     Записывает в bFailedHashLookup значение true
1460 Объявляет — bool bFailed;
1463 Если (!bFailedHashLookup)
1465   Объявляет — uint8 CompareHash[20];
1467   Вызывает FSHA1::HashBuffer(Buffer, BufferSize, CompareHash)
1470   Записывает в bFailed значение FMemory::Memcmp(Hash, CompareHash, sizeof(Hash)) != 0
1472 Иначе
1474   Ветка препроцессора — #if UE_BUILD_SHIPPING
1476     Записывает в bFailed значение bIsUnfoundHashAnError
1477     Ветка препроцессора — #else
1478       Записывает в bFailed значение false
1483 Если (bShouldDeleteBuffer)
1485   Вызывает FMemory::Free(Buffer)
1489 Если (bFailed)
1491   Вызывает appOnFailSHAVerification(*Pathname, bFailedHashLookup)
```

<a id="sym-1200547"></a>

## appOnFailSHAVerification

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1507 · function

```
void appOnFailSHAVerification(const TCHAR * FailedPathname,bool bFailedDueToMissingHash)
```

AST · строки 1507–1518

```
1509 Ветка препроцессора — #if !DISABLE_AUTHENTICATION_FOR_DEV
1510   Вызывает UE_LOGF(LogSecureHash, Fatal,"SHA Verification failed for '%ls'. Reason: %ls", FailedPathname ? FailedPathname : TEXT("Unknown file"), bFailedDueToMissingHash ? TEXT("Missing hash") : TEXT("Bad hash"))
1513   Ветка препроцессора — #else
1514     Вызывает UE_LOGF(LogSHA, Log, "SHA Verification failed for '%ls'. Reason: %ls", FailedPathname ? FailedPathname : TEXT("Unknown file"), bFailedDueToMissingHash ? TEXT("Missing hash") : TEXT("Bad hash"))
```

<a id="sym-1200548"></a>

## FBufferReaderWithSHA::~FBufferReaderWithSHA

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1520 · function

```
FBufferReaderWithSHA::~FBufferReaderWithSHA()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1520–1523

```
1522 Вызывает Close()
```

<a id="sym-1200549"></a>

## FBufferReaderWithSHA::Close

Source/Runtime/Core/Private/Misc/SecureHash.cpp, строка 1525 · function

```
bool FBufferReaderWithSHA::Close()
```

AST · строки 1525–1537

```
1528 Если (ReaderData)
1531   Вызывает (new FAutoDeleteAsyncTask<FAsyncSHAVerify>(ReaderData, ReaderSize, bFreeOnClose, *SourcePathname, bIsUnfoundHashAnError))->StartBackgroundTask()
1532   Записывает в ReaderData значение NULL
1536 Возвращает !IsError()
```

<a id="sym-1200550"></a>

## FSlowTask::ShouldCreateThrottledSlowTask

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 26 · function

```
bool FSlowTask::ShouldCreateThrottledSlowTask()
```

AST · строки 26–38

```
28 Объявляет — static double LastThrottledSlowTaskTime = 0;
30 Объявляет — double CurrentTime = FPlatformTime::Seconds();
31 Если (CurrentTime - LastThrottledSlowTaskTime > 0.1)
33   Записывает в LastThrottledSlowTaskTime значение CurrentTime
34   Возвращает true
37 Возвращает false
```

<a id="sym-1200551"></a>

## FSlowTask::FSlowTask

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 40 · function

```
FSlowTask::FSlowTask(float InAmountOfWork,const FText & InDefaultMessage,bool bInEnabled,FFeedbackContext & InContext)
```

AST · строки 40–59

```
41 Инициализирует — : DefaultMessage(InDefaultMessage) , FrameMessage() , TotalAmountOfWork(InAmountOfWork) , CompletedWork(0) , CurrentFrameScope(0) , Visibility(ESlowTaskVisibility::Default) , StartTime(FPlatformTime::Seconds()) , bEnabled(bInEnabled && IsInGameThread()) , bCreatedDialog(false) // only set to true if we create a dialog , Context(InContext) , bSkipRecursiveDialogCreation(false) , RegionId(0)
55 Если (TotalAmountOfWork == 0.f)
57   Записывает в TotalAmountOfWork значение CurrentFrameScope = 1.f
```

<a id="sym-1200552"></a>

## FSlowTask::MakeRecursiveDialogIfNeeded

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 61 · function

```
void FSlowTask::MakeRecursiveDialogIfNeeded()
```

AST · строки 61–81

```
63 Если (bEnabled)
65   Если (bSkipRecursiveDialogCreation)
67     Вызывает MakeDialogIfNeeded()
68     Завершает вызов без значения
71   Записывает в bSkipRecursiveDialogCreation значение true
72   Перебор — for (FSlowTask* Scope : Context.ScopeStack)
74     Если (Scope->MakeDialogIfNeeded())
77       Записывает в bSkipRecursiveDialogCreation значение false
```

<a id="sym-1200553"></a>

## FSlowTask::MakeDialogIfNeeded

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 83 · function

```
bool FSlowTask::MakeDialogIfNeeded()
```

AST · строки 83–97

```
85 Если (bEnabled && !bCreatedDialog && OpenDialogThreshold.IsSet())
87   Если (static_cast<float>(FPlatformTime::Seconds() - StartTime) < OpenDialogThreshold.GetValue())
90     Возвращает true
93   Вызывает MakeDialog(bDelayedDialogShowCancelButton, bDelayedDialogAllowInPIE)
96 Возвращает false
```

<a id="sym-1200554"></a>

## FSlowTask::Initialize

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 99 · function

```
void FSlowTask::Initialize()
```

AST · строки 99–111

```
101 Если (bEnabled)
103   Вызывает Context.ScopeStack.Push(this)
104   Ветка препроцессора — #if MISCTRACE_ENABLED
105     Если (Context.ScopeStack.Num() <= GSlowTaskMaxTraceRegionDepth)
107       Записывает в RegionId значение TRACE_BEGIN_REGION_WITH_ID(!DefaultMessage.IsEmpty() ? *DefaultMessage.ToString() : TEXT("<SlowTask>"))
```

<a id="sym-1200555"></a>

## FSlowTask::ForceRefresh

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 113 · function

```
void FSlowTask::ForceRefresh(FFeedbackContext & Context)
```

AST · строки 113–119

```
117 Вызывает Context.RequestUpdateUI(true)
118 Вызывает Context.RequestUpdateUI(true)
```

<a id="sym-1200556"></a>

## FSlowTask::Destroy

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 121 · function

```
void FSlowTask::Destroy()
```

AST · строки 121–168

```
123 Если (bEnabled)
125   Если (bCreatedDialog)
127     Вызывает checkSlow(GIsSlowTask)
130     Вызывает ForceRefresh(Context)
132     Вызывает Context.FinalizeSlowTask()
135   Объявляет — FSlowTaskStack& Stack = Context.ScopeStack;
136   Если (ensure(Stack.Num() != 0))
138     Ветка препроцессора — #if MISCTRACE_ENABLED
139       Если (Context.ScopeStack.Num() <= GSlowTaskMaxTraceRegionDepth)
141         Если (RegionId != 0)
143           Вызывает TRACE_END_REGION_WITH_ID(RegionId)
148     Объявляет — FSlowTask* Task = Stack.Last();
149     Если (!IsEngineExitRequested() && ensureMsgf(Task == this, TEXT("Out-of-order slow task construction/destruction: destroying '%s' but '%s' is at the top of the stack"), *DefaultMessage.ToString(), *Task->DefaultMessage.ToString()))
151       Вызывает Stack.Pop(EAllowShrinking::No)
153     Иначе
155       Вызывает Stack.RemoveSingleSwap(this, EAllowShrinking::No)
159   Если (Stack.Num() != 0)
162     Объявляет — FSlowTask* Parent = Stack.Last();
163     Вызывает Parent->EnterProgressFrame(0, Parent->FrameMessage)
165     Вызывает Parent->Context.RequestUpdateUI()
```

<a id="sym-1200557"></a>

## FSlowTask::MakeDialogDelayed

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 170 · function

```
void FSlowTask::MakeDialogDelayed(float Threshold,bool bShowCancelButton,bool bAllowInPIE)
```

AST · строки 170–175

```
172 Записывает в OpenDialogThreshold значение Threshold
173 Записывает в bDelayedDialogShowCancelButton значение bShowCancelButton
174 Записывает в bDelayedDialogAllowInPIE значение bAllowInPIE
```

<a id="sym-1200558"></a>

## FSlowTask::EnterProgressFrame

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 177 · function

```
void FSlowTask::EnterProgressFrame(float ExpectedWorkThisFrame,const FText & Text)
```

AST · строки 177–201

```
179 Если (bEnabled)
181   Вызывает check(IsInGameThread())
184   Если (!Text.IsEmpty())
186     Записывает в FrameMessage значение Text
188   Иначе
190     Записывает в FrameMessage значение FText::GetEmpty()
192   Обновляет CompletedWork операцией += с CurrentFrameScope
194   Объявляет — const float WorkRemaining = TotalAmountOfWork - CompletedWork;
196   Вызывает ensureMsgf(ExpectedWorkThisFrame <= 1.01f * TotalAmountOfWork - CompletedWork, TEXT("Work overflow in slow task. Please revise call-site to account for entire progress range."))
197   Записывает в CurrentFrameScope значение FMath::Min(WorkRemaining, ExpectedWorkThisFrame)
199   Вызывает TickProgress()
```

<a id="sym-1200559"></a>

## FSlowTask::TickProgress

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 203 · function

```
void FSlowTask::TickProgress()
```

AST · строки 203–216

```
205 Если (bEnabled)
207   Вызывает check(IsInGameThread())
210   Вызывает FPlatformMisc::PumpMessagesForSlowTask()
212   Вызывает MakeRecursiveDialogIfNeeded()
214   Вызывает Context.RequestUpdateUI()
```

<a id="sym-1200560"></a>

## FSlowTask::ForceRefresh

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 218 · function

```
void FSlowTask::ForceRefresh()
```

AST · строки 218–224

```
220 Если (bEnabled)
222   Вызывает ForceRefresh(Context)
```

<a id="sym-1200561"></a>

## FSlowTask::GetCurrentMessage

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 226 · function

```
const FText & FSlowTask::GetCurrentMessage() const
```

Границы Ctags · строки 226–229

```
228 Возвращает FrameMessage.IsEmpty() ? DefaultMessage : FrameMessage
```

<a id="sym-1200562"></a>

## FSlowTask::MakeDialog

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 231 · function

```
void FSlowTask::MakeDialog(bool bShowCancelButton,bool bAllowInPIE)
```

AST · строки 231–246

```
233 Объявляет — const auto IsDisabledByPIE = [this, bAllowInPIE]() { return Context.IsPlayingInEditor() && !bAllowInPIE; };
234 Объявляет — const bool bIsDialogAllowed = bEnabled && IsInGameThread() && !GIsSilent && !IsDisabledByPIE() && !IsRunningCommandlet() && Visibility != ESlowTaskVisibility::Invisible;
235 Если (bIsDialogAllowed && !GIsSlowTask)
237   Вызывает Context.StartSlowTask(GetCurrentMessage(), bShowCancelButton)
238   Если (GIsSlowTask)
240     Записывает в bCreatedDialog значение true
243     Вызывает ForceRefresh(Context)
```

<a id="sym-1200563"></a>

## FSlowTask::MakeDialog::__anon0a556fbe0102

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 233 · function

```
FSlowTask::MakeDialog::__anon0a556fbe0102()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this, bAllowInPIE]
233 Возвращает Context.IsPlayingInEditor() && !bAllowInPIE
```

<a id="sym-1200564"></a>

## FSlowTask::ShouldCancel

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 248 · function

```
bool FSlowTask::ShouldCancel() const
```

AST · строки 248–260

```
250 Если (bEnabled && GIsSlowTask)
252   Вызывает check(IsInGameThread())
255   Вызывает Context.RequestUpdateUI()
257   Возвращает Context.ReceivedUserCancel()
259 Возвращает false
```

<a id="sym-1200565"></a>

## Private::SimulateSlowTask

Source/Runtime/Core/Private/Misc/SlowTask.cpp, строка 265 · function

```
void Private::SimulateSlowTask(const TArray<FString> & Arguments)
```

AST · строки 265–289

```
267 Объявляет — double SecondsToStall = 2.0;
268 Если (Arguments.Num() >= 1)
270   Вызывает LexFromString(SecondsToStall, *Arguments[0])
273 Вызывает SCOPED_NAMED_EVENT_TEXT(TEXT("Simulated SlowTask"), FColor::Red)
275 Объявляет — FSlowTask SlowTask(static_cast<float>(SecondsToStall));
276 Вызывает SlowTask.Initialize()
277 Вызывает SlowTask.MakeDialog()
279 Объявляет — const double StartTime = FPlatformTime::Seconds();
280 Цикл с условием — while (FPlatformTime::Seconds() - StartTime < SecondsToStall)
283   Объявляет — const float SleepTimeSeconds = 0.1f;
284   Вызывает SlowTask.EnterProgressFrame(SleepTimeSeconds)
285   Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
288 Вызывает SlowTask.Destroy()
```

<a id="sym-1200566"></a>

## FSlowTaskStack::GetProgressFraction

Source/Runtime/Core/Private/Misc/SlowTaskStack.cpp, строка 6 · function

```
float FSlowTaskStack::GetProgressFraction(int32 Index) const
```

AST · строки 6–23

```
8 Объявляет — const int32 StartIndex = Num() - 1;
9 Объявляет — const int32 EndIndex = Index;
11 Объявляет — float Progress = 0.f;
12 Цикл — for (int32 CurrentIndex = StartIndex; CurrentIndex >= EndIndex; --CurrentIndex)
14   Объявляет — const FSlowTask* Scope = (*this)[CurrentIndex];
16   Объявляет — const float ThisScopeCompleted = float(Scope->CompletedWork) / Scope->TotalAmountOfWork;
17   Объявляет — const float ThisScopeCurrentFrame = float(Scope->CurrentFrameScope) / Scope->TotalAmountOfWork;
19   Записывает в Progress значение ThisScopeCompleted + ThisScopeCurrentFrame*Progress
22 Возвращает Progress
```

<a id="sym-1200567"></a>

## UE::SourceLocation::Private::AppendFull

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 17 · function

```
void UE::SourceLocation::Private::AppendFull(DestBufferType & Dest,const FSourceLocation & Location)
```

AST · строки 17–22

```
19 Ветка препроцессора — #if UE_INCLUDE_SOURCE_LOCATION
20   Вызывает Dest.Appendf(CHARTEXT(FmtCharType, "%hs(%d:%d) %hs"), Location.GetFileName(), Location.GetLine(), Location.GetColumn(), Location.GetFunctionName())
```

<a id="sym-1200568"></a>

## UE::SourceLocation::Private::AppendFileAndLine

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 31 · function

```
void UE::SourceLocation::Private::AppendFileAndLine(DestBufferType & Dest,const FSourceLocation & Location)
```

AST · строки 31–36

```
33 Ветка препроцессора — #if UE_INCLUDE_SOURCE_LOCATION
34   Вызывает Dest.Appendf(CHARTEXT(FmtCharType, "%hs(%d)"), Location.GetFileName(), Location.GetLine())
```

<a id="sym-1200569"></a>

## UE::SourceLocation::Private::SerializeForLogFull

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 38 · function

```
void UE::SourceLocation::Private::SerializeForLogFull(FCbWriter & Writer,const FSourceLocation & Location)
```

AST · строки 38–50

```
40 Вызывает Writer.BeginObject()
41 Ветка препроцессора — #if UE_INCLUDE_SOURCE_LOCATION
42   Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("SourceLocationFull"))
43   Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<512>(Full(Location)))
44   Вызывает Writer.AddString(ANSITEXTVIEW("File"), Location.GetFileName())
45   Вызывает Writer.AddInteger(ANSITEXTVIEW("Line"), Location.GetLine())
46   Вызывает Writer.AddInteger(ANSITEXTVIEW("Column"), Location.GetColumn())
47   Вызывает Writer.AddString(ANSITEXTVIEW("Function"), Location.GetFunctionName())
49 Вызывает Writer.EndObject()
```

<a id="sym-1200570"></a>

## UE::SourceLocation::Private::SerializeForLogFileAndLine

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 52 · function

```
void UE::SourceLocation::Private::SerializeForLogFileAndLine(FCbWriter & Writer,const FSourceLocation & Location)
```

AST · строки 52–62

```
54 Вызывает Writer.BeginObject()
55 Ветка препроцессора — #if UE_INCLUDE_SOURCE_LOCATION
56   Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("SourceLocationFileAndLine"))
57   Вызывает Writer.AddString(ANSITEXTVIEW("$text"), WriteToUtf8String<300>(FileAndLine(Location)))
58   Вызывает Writer.AddString(ANSITEXTVIEW("File"), Location.GetFileName())
59   Вызывает Writer.AddInteger(ANSITEXTVIEW("Line"), Location.GetLine())
61 Вызывает Writer.EndObject()
```

<a id="sym-1200571"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 69 · function

```
FString UE::SourceLocation::FFullAdapter::ToString() const
```

AST · строки 69–74

```
71 Объявляет — FString Result;
72 Вызывает ToString(Result)
73 Возвращает Result
```

<a id="sym-1200572"></a>

## UE::SourceLocation::FFullAdapter::ToUtf8String

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 76 · function

```
FUtf8String UE::SourceLocation::FFullAdapter::ToUtf8String() const
```

AST · строки 76–81

```
78 Объявляет — FUtf8String Result;
79 Вызывает ToString(Result)
80 Возвращает Result
```

<a id="sym-1200573"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 83 · function

```
void UE::SourceLocation::FFullAdapter::ToString(FWideString & Out) const
```

AST · строки 83–87

```
85 Вызывает Out.Reset()
86 Вызывает Private::AppendFull<WIDECHAR>(Out, Location)
```

<a id="sym-1200574"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 89 · function

```
void UE::SourceLocation::FFullAdapter::ToString(FUtf8String & Out) const
```

AST · строки 89–93

```
91 Вызывает Out.Reset()
92 Вызывает Private::AppendFull<UTF8CHAR>(Out, Location)
```

<a id="sym-1200575"></a>

## UE::SourceLocation::FFullAdapter::AppendString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 95 · function

```
void UE::SourceLocation::FFullAdapter::AppendString(FWideStringBuilderBase & Out) const
```

AST · строки 95–98

```
97 Вызывает Private::AppendFull<WIDECHAR>(Out, Location)
```

<a id="sym-1200576"></a>

## UE::SourceLocation::FFullAdapter::AppendString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 100 · function

```
void UE::SourceLocation::FFullAdapter::AppendString(FUtf8StringBuilderBase & Out) const
```

AST · строки 100–103

```
102 Вызывает Private::AppendFull<UTF8CHAR>(Out, Location)
```

<a id="sym-1200577"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 105 · function

```
FString UE::SourceLocation::FFileAndLineAdapter::ToString() const
```

AST · строки 105–110

```
107 Объявляет — FString Result;
108 Вызывает ToString(Result)
109 Возвращает Result
```

<a id="sym-1200578"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToUtf8String

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 112 · function

```
FUtf8String UE::SourceLocation::FFileAndLineAdapter::ToUtf8String() const
```

AST · строки 112–117

```
114 Объявляет — FUtf8String Result;
115 Вызывает ToString(Result)
116 Возвращает Result
```

<a id="sym-1200579"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 119 · function

```
void UE::SourceLocation::FFileAndLineAdapter::ToString(FWideString & Out) const
```

AST · строки 119–123

```
121 Вызывает Out.Reset()
122 Вызывает Private::AppendFileAndLine<WIDECHAR>(Out, Location)
```

<a id="sym-1200580"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 125 · function

```
void UE::SourceLocation::FFileAndLineAdapter::ToString(FUtf8String & Out) const
```

AST · строки 125–129

```
127 Вызывает Out.Reset()
128 Вызывает Private::AppendFileAndLine<UTF8CHAR>(Out, Location)
```

<a id="sym-1200581"></a>

## UE::SourceLocation::FFileAndLineAdapter::AppendString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 131 · function

```
void UE::SourceLocation::FFileAndLineAdapter::AppendString(FWideStringBuilderBase & Out) const
```

AST · строки 131–134

```
133 Вызывает Private::AppendFileAndLine<WIDECHAR>(Out, Location)
```

<a id="sym-1200582"></a>

## UE::SourceLocation::FFileAndLineAdapter::AppendString

Source/Runtime/Core/Private/Misc/SourceLocationUtils.cpp, строка 136 · function

```
void UE::SourceLocation::FFileAndLineAdapter::AppendString(FUtf8StringBuilderBase & Out) const
```

AST · строки 136–139

```
138 Вызывает Private::AppendFileAndLine<UTF8CHAR>(Out, Location)
```

<a id="sym-1200583"></a>

## TStringBuilderBase::~TStringBuilderBase

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 11 · function

```
TStringBuilderBase::~TStringBuilderBase()
```

AST · строки 11–17

```
13 Если (bIsDynamic)
15   Вызывает FreeBuffer(Base)
```

<a id="sym-1200584"></a>

## TStringBuilderBase::Extend

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 20 · function

```
void TStringBuilderBase::Extend(SIZE_T ExtraCapacity)
```

AST · строки 20–46

```
22 Вызывает checkf(!bIsExternal, TEXT("Extending the capacity of an external string builder is not supported. " "Size = %" SIZE_T_FMT " Capacity = %" SIZE_T_FMT" ExtraCapacity = %" SIZE_T_FMT "."), SIZE_T(CurPos - Base), SIZE_T(End - Base), ExtraCapacity)
26 Объявляет — const SIZE_T OldCapacity = End - Base;
27 Объявляет — const SIZE_T NewCapacity = FPlatformMath::Max<SIZE_T>(FMath::RoundUpToPowerOfTwo64(OldCapacity + ExtraCapacity), 32);
29 Объявляет — C* NewBase = (C*)AllocBuffer(NewCapacity);
31 Объявляет — SIZE_T Pos = CurPos - Base;
32 Если (Pos)
34   Вызывает FMemory::Memcpy(NewBase, Base, Pos * sizeof(C))
37 Если (bIsDynamic)
39   Вызывает FreeBuffer(Base)
42 Записывает в Base значение NewBase
43 Записывает в CurPos значение NewBase + Pos
44 Записывает в End значение NewBase + NewCapacity
45 Записывает в bIsDynamic значение true
```

<a id="sym-1200585"></a>

## TStringBuilderBase::AllocBuffer

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 49 · function

```
void * TStringBuilderBase::AllocBuffer(SIZE_T CharCount)
```

AST · строки 49–52

```
51 Возвращает FMemory::Malloc(CharCount * sizeof(C), alignof(C))
```

<a id="sym-1200586"></a>

## TStringBuilderBase::FreeBuffer

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 55 · function

```
void TStringBuilderBase::FreeBuffer(void * Buffer)
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает FMemory::Free(Buffer)
```

<a id="sym-1200587"></a>

## TStringBuilderBase::AppendV

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 61 · function

```
TStringBuilderBase<C> & TStringBuilderBase::AppendV(const C * Fmt,va_list Args)
```

Границы Ctags · строки 61–87

```
63 Цикл — for (;;)
65   Объявляет — const int32 RemainingSize = (int32)(End - CurPos);
67   Объявляет — va_list ArgPack;
68   Вызывает va_copy(ArgPack, Args)
69   Объявляет — const int32 RequiredSize = TCString<C>::FormatV(CurPos, RemainingSize, Fmt, ArgPack);
70   Вызывает va_end(ArgPack)
72   Если (RequiredSize < 0)
74     Вызывает UE_DEBUG_BREAK()
75     Возвращает *this
78   Если (RequiredSize < RemainingSize)
80     Обновляет CurPos операцией += с RequiredSize
81     Возвращает *this
85   Вызывает Extend(RequiredSize - RemainingSize + 1)
```

<a id="sym-1200588"></a>

## TStringBuilderBase::AppendfImpl

Source/Runtime/Core/Private/Misc/StringBuilder.cpp, строка 90 · function

```
TStringBuilderBase<C> & TStringBuilderBase::AppendfImpl(BuilderType & Self,const C * Fmt,...)
```

Границы Ctags с фрагментами · строки 90–96

```
92 Объявляет — va_list ArgPack;
93 Вызывает va_start(ArgPack, Fmt)
94 Операция — ON_SCOPE_EXIT { va_end(ArgPack); }
95 Возвращает Self.AppendV(Fmt, ArgPack)
```

<a id="sym-1200589"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 12 · function

```
FStringFormatArg::FStringFormatArg(const int32 Value)
```

AST · строки 12–12

```
12 Инициализирует — : Type(Int), IntValue(Value)
12 Пустое тело функции.
```

<a id="sym-1200590"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 13 · function

```
FStringFormatArg::FStringFormatArg(const uint32 Value)
```

AST · строки 13–13

```
13 Инициализирует — : Type(UInt), UIntValue(Value)
13 Пустое тело функции.
```

<a id="sym-1200591"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 14 · function

```
FStringFormatArg::FStringFormatArg(const int64 Value)
```

AST · строки 14–14

```
14 Инициализирует — : Type(Int), IntValue(Value)
14 Пустое тело функции.
```

<a id="sym-1200592"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 15 · function

```
FStringFormatArg::FStringFormatArg(const uint64 Value)
```

AST · строки 15–15

```
15 Инициализирует — : Type(UInt), UIntValue(Value)
15 Пустое тело функции.
```

<a id="sym-1200593"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 16 · function

```
FStringFormatArg::FStringFormatArg(const float Value)
```

AST · строки 16–16

```
16 Инициализирует — : Type(Double), DoubleValue(Value)
16 Пустое тело функции.
```

<a id="sym-1200594"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 17 · function

```
FStringFormatArg::FStringFormatArg(const double Value)
```

AST · строки 17–17

```
17 Инициализирует — : Type(Double), DoubleValue(Value)
17 Пустое тело функции.
```

<a id="sym-1200595"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 18 · function

```
FStringFormatArg::FStringFormatArg(FString Value)
```

AST · строки 18–18

```
18 Инициализирует — : Type(String), StringValue(MoveTemp(Value))
18 Пустое тело функции.
```

<a id="sym-1200596"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 19 · function

```
FStringFormatArg::FStringFormatArg(FStringView Value)
```

AST · строки 19–19

```
19 Инициализирует — : Type(String), StringValue(Value)
19 Пустое тело функции.
```

<a id="sym-1200597"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 20 · function

```
FStringFormatArg::FStringFormatArg(const ANSICHAR * Value)
```

AST · строки 20–20

```
20 Инициализирует — : Type(StringLiteralANSI), StringLiteralANSIValue(Value)
20 Пустое тело функции.
```

<a id="sym-1200598"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 21 · function

```
FStringFormatArg::FStringFormatArg(const WIDECHAR * Value)
```

AST · строки 21–21

```
21 Инициализирует — : Type(StringLiteralWIDE), StringLiteralWIDEValue(Value)
21 Пустое тело функции.
```

<a id="sym-1200599"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 22 · function

```
FStringFormatArg::FStringFormatArg(const UCS2CHAR * Value)
```

AST · строки 22–22

```
22 Инициализирует — : Type(StringLiteralUCS2), StringLiteralUCS2Value(Value)
22 Пустое тело функции.
```

<a id="sym-1200600"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 23 · function

```
FStringFormatArg::FStringFormatArg(const UTF8CHAR * Value)
```

AST · строки 23–23

```
23 Инициализирует — : Type(StringLiteralUTF8), StringLiteralUTF8Value(Value)
23 Пустое тело функции.
```

<a id="sym-1200601"></a>

## FStringFormatArg::operator =

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 24 · function

```
FStringFormatArg & FStringFormatArg::operator =(const FStringFormatArg & Other)
```

Границы Ctags · строки 24–42

```
26 Если (this != &Other)
28   Записывает в Type значение Other.Type
29   Выбор ветви — switch (Type)
31     Ветка Int
31       Записывает в IntValue значение Other.IntValue
31       Выходит из ближайшего цикла или switch — break;
32     Ветка UInt
32       Записывает в UIntValue значение Other.UIntValue
32       Выходит из ближайшего цикла или switch — break;
33     Ветка Double
33       Записывает в IntValue значение Other.IntValue
33       Выходит из ближайшего цикла или switch — break;
34     Ветка String
34       Записывает в StringValue значение Other.StringValue
34       Выходит из ближайшего цикла или switch — break;
35     Ветка StringLiteralANSI
35       Записывает в StringLiteralANSIValue значение Other.StringLiteralANSIValue
35       Выходит из ближайшего цикла или switch — break;
36     Ветка StringLiteralWIDE
36       Записывает в StringLiteralWIDEValue значение Other.StringLiteralWIDEValue
36       Выходит из ближайшего цикла или switch — break;
37     Ветка StringLiteralUCS2
37       Записывает в StringLiteralUCS2Value значение Other.StringLiteralUCS2Value
37       Выходит из ближайшего цикла или switch — break;
38     Ветка StringLiteralUTF8
38       Записывает в StringLiteralUTF8Value значение Other.StringLiteralUTF8Value
38       Выходит из ближайшего цикла или switch — break;
41 Возвращает *this
```

<a id="sym-1200602"></a>

## FStringFormatArg::operator =

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 43 · function

```
FStringFormatArg & FStringFormatArg::operator =(FStringFormatArg && Other)
```

Границы Ctags · строки 43–61

```
45 Если (this != &Other)
47   Записывает в Type значение Other.Type
48   Выбор ветви — switch (Type)
50     Ветка Int
50       Записывает в IntValue значение Other.IntValue
50       Выходит из ближайшего цикла или switch — break;
51     Ветка UInt
51       Записывает в UIntValue значение Other.UIntValue
51       Выходит из ближайшего цикла или switch — break;
52     Ветка Double
52       Записывает в IntValue значение Other.IntValue
52       Выходит из ближайшего цикла или switch — break;
53     Ветка String
53       Записывает в StringValue значение MoveTemp(Other.StringValue)
53       Выходит из ближайшего цикла или switch — break;
54     Ветка StringLiteralANSI
54       Записывает в StringLiteralANSIValue значение Other.StringLiteralANSIValue
54       Выходит из ближайшего цикла или switch — break;
55     Ветка StringLiteralWIDE
55       Записывает в StringLiteralWIDEValue значение Other.StringLiteralWIDEValue
55       Выходит из ближайшего цикла или switch — break;
56     Ветка StringLiteralUCS2
56       Записывает в StringLiteralUCS2Value значение Other.StringLiteralUCS2Value
56       Выходит из ближайшего цикла или switch — break;
57     Ветка StringLiteralUTF8
57       Записывает в StringLiteralUTF8Value значение Other.StringLiteralUTF8Value
57       Выходит из ближайшего цикла или switch — break;
60 Возвращает *this
```

<a id="sym-1200603"></a>

## AppendToString

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 64 · function

```
void AppendToString(const FStringFormatArg & Arg,StringType & StringToAppendTo)
```

AST · строки 64–77

```
66 Выбор ветви — switch(Arg.Type)
68   Ветка FStringFormatArg::Int
68     Вызывает StringToAppendTo.Append(LexToString<StringType>(Arg.IntValue))
68     Выходит из ближайшего цикла или switch — break;
69   Ветка FStringFormatArg::UInt
69     Вызывает StringToAppendTo.Append(LexToString<StringType>(Arg.UIntValue))
69     Выходит из ближайшего цикла или switch — break;
70   Ветка FStringFormatArg::Double
70     Вызывает StringToAppendTo.Append(LexToString<StringType>(Arg.DoubleValue))
70     Выходит из ближайшего цикла или switch — break;
71   Ветка FStringFormatArg::String
71     Вызывает StringToAppendTo.AppendChars(*Arg.StringValue, Arg.StringValue.Len())
71     Выходит из ближайшего цикла или switch — break;
72   Ветка FStringFormatArg::StringLiteralANSI
72     Вызывает StringToAppendTo.Append(Arg.StringLiteralANSIValue)
72     Выходит из ближайшего цикла или switch — break;
73   Ветка FStringFormatArg::StringLiteralWIDE
73     Вызывает StringToAppendTo.Append(Arg.StringLiteralWIDEValue)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка FStringFormatArg::StringLiteralUCS2
74     Вызывает StringToAppendTo.Append(Arg.StringLiteralUCS2Value)
74     Выходит из ближайшего цикла или switch — break;
75   Ветка FStringFormatArg::StringLiteralUTF8
75     Вызывает StringToAppendTo.Append(Arg.StringLiteralUTF8Value)
75     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200604"></a>

## TStringLiteral::TStringLiteral

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 83 · function

```
TStringLiteral::TStringLiteral(const TStringToken<CharType> & InString)
```

AST · строки 83–87

```
84 Инициализирует — : String(InString) , Len(UE_PTRDIFF_TO_INT32(InString.GetTokenEndPos() - InString.GetTokenStartPos()))
86 Пустое тело функции.
```

<a id="sym-1200605"></a>

## TTokenFormatSpecifier::TTokenFormatSpecifier

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 99 · function

```
TTokenFormatSpecifier::TTokenFormatSpecifier(const TStringToken<CharType> & InIdentifier,const TStringToken<CharType> & InEntireToken)
```

AST · строки 99–104

```
100 Инициализирует — : Identifier(InIdentifier) , EntireToken(InEntireToken) , Len(UE_PTRDIFF_TO_INT32(Identifier.GetTokenEndPos() - Identifier.GetTokenStartPos()))
103 Пустое тело функции.
```

<a id="sym-1200606"></a>

## TIndexSpecifier::TIndexSpecifier

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 118 · function

```
TIndexSpecifier::TIndexSpecifier(int32 InIndex,const TStringToken<CharType> & InEntireToken)
```

AST · строки 118–122

```
119 Инициализирует — : Index(InIndex) , EntireToken(InEntireToken)
121 Пустое тело функции.
```

<a id="sym-1200607"></a>

## TEscapedCharacter::TEscapedCharacter

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 134 · function

```
TEscapedCharacter::TEscapedCharacter(CharType InChar)
```

AST · строки 134–137

```
135 Инициализирует — : Character(InChar)
136 Пустое тело функции.
```

<a id="sym-1200608"></a>

## GenerateErrorMsg

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 157 · function

```
GenerateErrorMsg(const TStringToken<CharType> & Token)
```

AST · строки 157–162

```
159 Объявляет — FFormatOrderedArguments Args;
160 Вызывает Args.Add(FText::FromString(FString(Token.GetTokenEndPos()).Left(10) + TEXT("...")))
161 Возвращает FExpressionError(FText::Format(LOCTEXT("InvalidTokenDefinition", "Invalid token definition at '{0}'"), Args))
```

<a id="sym-1200609"></a>

## ParseIndex

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 165 · function

```
TOptional<FExpressionError> ParseIndex(TExpressionTokenConsumer<CharType> & Consumer,bool bEmitErrors)
```

AST · строки 165–228

```
167 Объявляет — auto& Stream = Consumer.GetStream();
169 Объявляет — TOptional<TStringToken<CharType>> OpeningChar = Stream.ParseSymbol(CHARTEXT(CharType, '{'));
170 Если (!OpeningChar.IsSet())
172   Возвращает {}
175 Объявляет — TStringToken<CharType>& EntireToken = OpeningChar.GetValue();
178 Вызывает Stream.ParseToken([](CharType InC) { return TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore; }, &EntireToken)
181 Объявляет — TOptional<int32> Index;
182 Вызывает Stream.ParseToken([&](CharType InC) { if (TChar<CharType>::IsDigit(InC)) { if (!Index.IsSet()) { Index = 0; } Index.GetValue() *= 10; Index.GetValue() += InC - '0'; return EParseState::Continue; } return EParseState::StopBefore; }, &EntireToken)
196 Если (!Index.IsSet())
199   Если (bEmitErrors)
201     Возвращает GenerateErrorMsg(EntireToken)
203   Иначе
205     Возвращает {}
210 Вызывает Stream.ParseToken([](CharType InC) { return TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore; }, &EntireToken)
212 Если (!Stream.ParseSymbol(CHARTEXT(CharType, '}'), &EntireToken).IsSet())
215   Если (bEmitErrors)
217     Возвращает GenerateErrorMsg(EntireToken)
219   Иначе
221     Возвращает {}
226 Вызывает Consumer.Add(EntireToken, TIndexSpecifier<CharType>(Index.GetValue(), EntireToken))
227 Возвращает {}
```

<a id="sym-1200610"></a>

## ParseIndex::__anonebfd66d10102

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 178 · function

```
ParseIndex::__anonebfd66d10102(CharType InC)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — []
178 Возвращает TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1200611"></a>

## ParseIndex::__anonebfd66d10202

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 182 · function

```
ParseIndex::__anonebfd66d10202(CharType InC)
```

Лямбда AST · строки 182–194

```
182 Захват лямбды — [&]
183 Если (TChar<CharType>::IsDigit(InC))
185   Если (!Index.IsSet())
187     Записывает в Index значение 0
189   Обновляет Index.GetValue() операцией *= с 10
190   Обновляет Index.GetValue() операцией += с InC - '0'
191   Возвращает EParseState::Continue
193 Возвращает EParseState::StopBefore
```

<a id="sym-1200612"></a>

## ParseIndex::__anonebfd66d10302

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 210 · function

```
ParseIndex::__anonebfd66d10302(CharType InC)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1200613"></a>

## ParseSpecifier

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 231 · function

```
TOptional<FExpressionError> ParseSpecifier(TExpressionTokenConsumer<CharType> & Consumer,bool bEmitErrors)
```

AST · строки 231–296

```
233 Объявляет — auto& Stream = Consumer.GetStream();
235 Объявляет — TOptional<TStringToken<CharType>> OpeningChar = Stream.ParseSymbol(CHARTEXT(CharType, '{'));
236 Если (!OpeningChar.IsSet())
238   Возвращает {}
241 Объявляет — TStringToken<CharType>& EntireToken = OpeningChar.GetValue();
244 Вызывает Stream.ParseToken([](CharType InC) { return TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore; }, &EntireToken)
247 Объявляет — TOptional<TStringToken<CharType>> Identifier = Stream.ParseToken([](CharType InC) { if (TChar<CharType>::IsWhitespace(InC) || InC == '}') { return EParseState::StopBefore; } else if (TChar<CharType>::IsIdentifier(InC)) { return EParseState::Continue; } else { return EParseState::Cancel; } }, &EntireToken);
263 Если (!Identifier.IsSet())
267   Если (bEmitErrors)
269     Возвращает GenerateErrorMsg(EntireToken)
271   Иначе
273     Возвращает {}
278 Вызывает Stream.ParseToken([](CharType InC) { return TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore; }, &EntireToken)
280 Если (!Stream.ParseSymbol(CHARTEXT(CharType, '}'), &EntireToken).IsSet())
283   Если (bEmitErrors)
285     Возвращает GenerateErrorMsg(EntireToken)
287   Иначе
289     Возвращает {}
294 Вызывает Consumer.Add(EntireToken, TTokenFormatSpecifier<CharType>(Identifier.GetValue(), EntireToken))
295 Возвращает {}
```

<a id="sym-1200614"></a>

## ParseSpecifier::__anonebfd66d10402

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 244 · function

```
ParseSpecifier::__anonebfd66d10402(CharType InC)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Возвращает TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1200615"></a>

## ParseSpecifier::__anonebfd66d10502

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 247 · function

```
ParseSpecifier::__anonebfd66d10502(CharType InC)
```

Лямбда AST · строки 247–261

```
247 Захват лямбды — []
248 Если (TChar<CharType>::IsWhitespace(InC) || InC == '}')
250   Возвращает EParseState::StopBefore
252 Иначе
252   Если (TChar<CharType>::IsIdentifier(InC))
254     Возвращает EParseState::Continue
256   Иначе
258     Возвращает EParseState::Cancel
```

<a id="sym-1200616"></a>

## ParseSpecifier::__anonebfd66d10602

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 278 · function

```
ParseSpecifier::__anonebfd66d10602(CharType InC)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает TChar<CharType>::IsWhitespace(InC) ? EParseState::Continue : EParseState::StopBefore
```

<a id="sym-1200617"></a>

## ParseEscapedChar

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 300 · function

```
TOptional<FExpressionError> ParseEscapedChar(TExpressionTokenConsumer<CharType> & Consumer,bool bEmitErrors)
```

AST · строки 300–337

```
302 Объявляет — static const CharType* ValidEscapeChars = CHARTEXT(CharType, "{`");
304 Объявляет — TOptional<TStringToken<CharType>> Token = Consumer.GetStream().ParseSymbol(CHARTEXT(CharType, '`'));
305 Если (!Token.IsSet())
307   Возвращает {}
311 Объявляет — TOptional<TStringToken<CharType>> EscapedChar = Consumer.GetStream().ParseSymbol(&Token.GetValue());
312 Если (!EscapedChar.IsSet())
314   Возвращает {}
318 Объявляет — const CharType Character = *EscapedChar->GetTokenStartPos();
319 Если (TCString<CharType>::Strchr(ValidEscapeChars, Character))
322   Вызывает Consumer.Add(Token.GetValue(), TEscapedCharacter<CharType>(Character))
323   Возвращает {}
325 Иначе
325   Если (bEmitErrors)
327     Объявляет — TString<CharType> CharStr;
328     Обновляет CharStr операцией += с Character
329     Объявляет — FFormatOrderedArguments Args;
330     Вызывает Args.Add(FText::FromString(CharStr))
331     Возвращает FExpressionError(FText::Format(LOCTEXT("InvalidEscapeCharacter", "Invalid escape character '{0}'"), Args))
333   Иначе
335     Возвращает {}
```

<a id="sym-1200618"></a>

## ParseLiteral

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 341 · function

```
TOptional<FExpressionError> ParseLiteral(TExpressionTokenConsumer<CharType> & Consumer,bool bEmitErrors)
```

AST · строки 341–368

```
344 Объявляет — bool bFirstChar = true;
345 Объявляет — TOptional<TStringToken<CharType>> Token = Consumer.GetStream().ParseToken([&](CharType C){ if (C == CHARTEXT(CharType, '{') && !bFirstChar) { return EParseState::StopBefore; } else if (C == CHARTEXT(CharType, '`')) { return EParseState::StopBefore; } else { bFirstChar = false; // Keep consuming return EParseState::Continue; } });
362 Если (Token.IsSet())
365   Вызывает Consumer.Add(Token.GetValue(), TStringLiteral<CharType>(Token.GetValue()))
367 Возвращает {}
```

<a id="sym-1200619"></a>

## ParseLiteral::__anonebfd66d10702

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 345 · function

```
ParseLiteral::__anonebfd66d10702(CharType C)
```

Лямбда AST · строки 345–360

```
345 Захват лямбды — [&]
346 Если (C == CHARTEXT(CharType, '{') && !bFirstChar)
348   Возвращает EParseState::StopBefore
350 Иначе
350   Если (C == CHARTEXT(CharType, '`'))
352     Возвращает EParseState::StopBefore
354   Иначе
356     Записывает в bFirstChar значение false
358     Возвращает EParseState::Continue
```

<a id="sym-1200620"></a>

## TStringFormatter::TStringFormatter

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 371 · function

```
TStringFormatter::TStringFormatter()
```

AST · строки 371–394

```
373 Объявляет — using namespace ExpressionParser;
376 Вызывает NamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseSpecifier(Consumer, false); })
377 Вызывает NamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseEscapedChar(Consumer, false); })
378 Вызывает NamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseLiteral(Consumer, false); })
381 Вызывает StrictNamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseSpecifier(Consumer, true); })
382 Вызывает StrictNamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseEscapedChar(Consumer, true); })
383 Вызывает StrictNamedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseLiteral(Consumer, true); })
386 Вызывает OrderedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseIndex(Consumer, false); })
387 Вызывает OrderedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseEscapedChar(Consumer, false); })
388 Вызывает OrderedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseLiteral(Consumer, false); })
391 Вызывает StrictOrderedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseIndex(Consumer, true); })
392 Вызывает OrderedDefinitions .DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseEscapedChar(Consumer, true); })
393 Вызывает StrictOrderedDefinitions.DefineToken([](TExpressionTokenConsumer<CharType>& Consumer) { return ParseLiteral(Consumer, true); })
```

<a id="sym-1200621"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10802

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 376 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10802(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — []
376 Возвращает ParseSpecifier(Consumer, false)
```

<a id="sym-1200622"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10902

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 377 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10902(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — []
377 Возвращает ParseEscapedChar(Consumer, false)
```

<a id="sym-1200623"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10a02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 378 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10a02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — []
378 Возвращает ParseLiteral(Consumer, false)
```

<a id="sym-1200624"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10b02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 381 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10b02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает ParseSpecifier(Consumer, true)
```

<a id="sym-1200625"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10c02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 382 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10c02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает ParseEscapedChar(Consumer, true)
```

<a id="sym-1200626"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10d02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 383 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10d02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 383–383

```
383 Захват лямбды — []
383 Возвращает ParseLiteral(Consumer, true)
```

<a id="sym-1200627"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10e02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 386 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10e02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 386–386

```
386 Захват лямбды — []
386 Возвращает ParseIndex(Consumer, false)
```

<a id="sym-1200628"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d10f02

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 387 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d10f02(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — []
387 Возвращает ParseEscapedChar(Consumer, false)
```

<a id="sym-1200629"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d11002

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 388 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d11002(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — []
388 Возвращает ParseLiteral(Consumer, false)
```

<a id="sym-1200630"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d11102

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 391 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d11102(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — []
391 Возвращает ParseIndex(Consumer, true)
```

<a id="sym-1200631"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d11202

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 392 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d11202(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — []
392 Возвращает ParseEscapedChar(Consumer, true)
```

<a id="sym-1200632"></a>

## TStringFormatter::TStringFormatter::__anonebfd66d11302

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 393 · function

```
TStringFormatter::TStringFormatter::__anonebfd66d11302(TExpressionTokenConsumer<CharType>& Consumer)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — []
393 Возвращает ParseLiteral(Consumer, true)
```

<a id="sym-1200633"></a>

## TStringFormatter::FormatInternal

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 397 · function

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatInternal(const CharType * InExpression,const TMap<TString<CharType>,FStringFormatArg> & Args,bool bStrict) const
```

AST · строки 397–454

```
399 Объявляет — TValueOrError<TArray<TExpressionToken<CharType>>, FExpressionError> Result = ExpressionParser::Lex(InExpression, bStrict ? StrictNamedDefinitions : NamedDefinitions);
400 Если (!Result.IsValid())
402   Возвращает MakeError(Result.StealError())
405 Объявляет — TArray<TExpressionToken<CharType>>& Tokens = Result.GetValue();
406 Если (Tokens.Num() == 0)
408   Возвращает MakeValue(InExpression)
412 Объявляет — TString<CharType> Formatted;
413 Вызывает Formatted.Reserve(UE_PTRDIFF_TO_INT32(Tokens.Last().Context.GetTokenEndPos() - InExpression))
414 Перебор — for (const TExpressionToken<CharType>& Token : Tokens)
416   Если (const TStringLiteral<CharType>* Literal = Token.Node.template Cast<TStringLiteral<CharType>>())
418     Вызывает Formatted.AppendChars(Literal->String.GetTokenStartPos(), Literal->Len)
420   Иначе
420     Если (const TEscapedCharacter<CharType>* Escaped = Token.Node.template Cast<TEscapedCharacter<CharType>>())
422       Вызывает Formatted.AppendChar(Escaped->Character)
424     Иначе
424       Если (const TTokenFormatSpecifier<CharType>* FormatToken = Token.Node.template Cast<TTokenFormatSpecifier<CharType>>())
426         Объявляет — const FStringFormatArg* Arg = nullptr;
427         Перебор — for (const TPair<TString<CharType>, FStringFormatArg>& Pair : Args)
429           Если (Pair.Key.Len() == FormatToken->Len && TCString<CharType>::Strnicmp(FormatToken->Identifier.GetTokenStartPos(), *Pair.Key, FormatToken->Len) == 0)
431             Записывает в Arg значение &Pair.Value
432             Выходит из ближайшего цикла или switch — break;
436         Если (Arg)
438           Вызывает AppendToString(*Arg, Formatted)
440         Иначе
440           Если (bStrict)
442             Возвращает MakeError(FText::Format(LOCTEXT("UndefinedFormatSpecifier", "Undefined format token: {0}"), FText::FromString(FString(FormatToken->Identifier.GetString()))))
444           Иначе
447             Объявляет — const int32 Length = UE_PTRDIFF_TO_INT32(FormatToken->EntireToken.GetTokenEndPos() - FormatToken->EntireToken.GetTokenStartPos());
448             Вызывает Formatted.AppendChars(FormatToken->EntireToken.GetTokenStartPos(), Length)
453 Возвращает MakeValue(MoveTemp(Formatted))
```

<a id="sym-1200634"></a>

## TStringFormatter::FormatInternal

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 457 · function

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatInternal(const CharType * InExpression,const TArray<FStringFormatArg> & Args,bool bStrict) const
```

AST · строки 457–504

```
459 Объявляет — TValueOrError<TArray<TExpressionToken<CharType>>, FExpressionError> Result = ExpressionParser::Lex(InExpression, bStrict ? StrictOrderedDefinitions : OrderedDefinitions);
460 Если (!Result.IsValid())
462   Возвращает MakeError(Result.StealError())
465 Объявляет — TArray<TExpressionToken<CharType>>& Tokens = Result.GetValue();
466 Если (Tokens.Num() == 0)
468   Возвращает MakeValue(InExpression)
472 Объявляет — TString<CharType> Formatted;
473 Вызывает Formatted.Reserve(UE_PTRDIFF_TO_INT32(Tokens.Last().Context.GetTokenEndPos() - InExpression))
474 Перебор — for (const TExpressionToken<CharType>& Token : Tokens)
476   Если (const TStringLiteral<CharType>* Literal = Token.Node.template Cast<TStringLiteral<CharType>>())
478     Вызывает Formatted.AppendChars(Literal->String.GetTokenStartPos(), Literal->Len)
480   Иначе
480     Если (const TEscapedCharacter<CharType>* Escaped = Token.Node.template Cast<TEscapedCharacter<CharType>>())
482       Вызывает Formatted.AppendChar(Escaped->Character)
484     Иначе
484       Если (const TIndexSpecifier<CharType>* IndexToken = Token.Node.template Cast<TIndexSpecifier<CharType>>())
486         Если (Args.IsValidIndex(IndexToken->Index))
488           Вызывает AppendToString(Args[IndexToken->Index], Formatted)
490         Иначе
490           Если (bStrict)
492             Возвращает MakeError(FText::Format(LOCTEXT("InvalidArgumentIndex", "Invalid argument index: {0}"), FText::AsNumber(IndexToken->Index)))
494           Иначе
497             Объявляет — const int32 Length = UE_PTRDIFF_TO_INT32(IndexToken->EntireToken.GetTokenEndPos() - IndexToken->EntireToken.GetTokenStartPos());
498             Вызывает Formatted.AppendChars(IndexToken->EntireToken.GetTokenStartPos(), Length)
503 Возвращает MakeValue(MoveTemp(Formatted))
```

<a id="sym-1200635"></a>

## GetDefaultFormatter

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 508 · function

```
TStringFormatter<CharType> & GetDefaultFormatter()
```

Границы Ctags · строки 508–512

```
510 Объявляет — static TStringFormatter<CharType> DefaultFormatter;
511 Возвращает DefaultFormatter
```

<a id="sym-1200636"></a>

## FAnsiString::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 514 · function

```
FAnsiString FAnsiString::FormatImpl(const ANSICHAR * InFormatString,const FAnsiStringFormatNamedArguments & InNamedArguments)
```

AST · строки 514–518

```
516 Объявляет — TStringFormatter<ANSICHAR>& DefaultFormatter = GetDefaultFormatter<ANSICHAR>();
517 Возвращает DefaultFormatter.Format(InFormatString, InNamedArguments)
```

<a id="sym-1200637"></a>

## FAnsiString::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 520 · function

```
FAnsiString FAnsiString::FormatImpl(const ANSICHAR * InFormatString,const FStringFormatOrderedArguments & InOrderedArguments)
```

AST · строки 520–524

```
522 Объявляет — TStringFormatter<ANSICHAR>& DefaultFormatter = GetDefaultFormatter<ANSICHAR>();
523 Возвращает DefaultFormatter.Format(InFormatString, InOrderedArguments)
```

<a id="sym-1200638"></a>

## FString::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 526 · function

```
FString FString::FormatImpl(const TCHAR * InFormatString,const FStringFormatNamedArguments & InNamedArguments)
```

AST · строки 526–530

```
528 Объявляет — TStringFormatter<TCHAR>& DefaultFormatter = GetDefaultFormatter<TCHAR>();
529 Возвращает DefaultFormatter.Format(InFormatString, InNamedArguments)
```

<a id="sym-1200639"></a>

## FString::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 532 · function

```
FString FString::FormatImpl(const TCHAR * InFormatString,const FStringFormatOrderedArguments & InOrderedArguments)
```

AST · строки 532–536

```
534 Объявляет — TStringFormatter<TCHAR>& DefaultFormatter = GetDefaultFormatter<TCHAR>();
535 Возвращает DefaultFormatter.Format(InFormatString, InOrderedArguments)
```

<a id="sym-1200640"></a>

## FUtf8String::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 538 · function

```
FUtf8String FUtf8String::FormatImpl(const UTF8CHAR * InFormatString,const FUtf8StringFormatNamedArguments & InNamedArguments)
```

AST · строки 538–542

```
540 Объявляет — TStringFormatter<UTF8CHAR>& DefaultFormatter = GetDefaultFormatter<UTF8CHAR>();
541 Возвращает DefaultFormatter.Format(InFormatString, InNamedArguments)
```

<a id="sym-1200641"></a>

## FUtf8String::FormatImpl

Source/Runtime/Core/Private/Misc/StringFormatter.cpp, строка 544 · function

```
FUtf8String FUtf8String::FormatImpl(const UTF8CHAR * InFormatString,const FStringFormatOrderedArguments & InOrderedArguments)
```

AST · строки 544–548

```
546 Объявляет — TStringFormatter<UTF8CHAR>& DefaultFormatter = GetDefaultFormatter<UTF8CHAR>();
547 Возвращает DefaultFormatter.Format(InFormatString, InOrderedArguments)
```

<a id="sym-1200642"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/StringUtility.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStringUtility,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1200643"></a>

## StringUtility::UnescapeURI

Source/Runtime/Core/Private/Misc/StringUtility.cpp, строка 12 · function

```
FString StringUtility::UnescapeURI(const FString & URLString)
```

AST · строки 12–21

```
16 Объявляет — FString DecodedString = URLString.Replace(TEXT("%20"), TEXT(" "), ESearchCase::CaseSensitive);
17 Записывает в DecodedString значение DecodedString.Replace(TEXT("%21"), TEXT("!"), ESearchCase::CaseSensitive)
18 Записывает в DecodedString значение DecodedString.Replace(TEXT("%3F"), TEXT("?"), ESearchCase::CaseSensitive)
20 Возвращает DecodedString
```

<a id="sym-1200644"></a>

## TextFilterExpressionParser::ConsumeOperator

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 38 · function

```
TOptional<FExpressionError> TextFilterExpressionParser::ConsumeOperator(FExpressionTokenConsumer & Consumer)
```

AST · строки 38–52

```
40 Объявляет — auto& Stream = Consumer.GetStream();
42 Перебор — for (const TCHAR* Moniker : TSymbol::Monikers)
44   Объявляет — TOptional<FStringToken> OperatorToken = Stream.ParseToken(Moniker);
45   Если (OperatorToken.IsSet())
47     Вызывает Consumer.Add(OperatorToken.GetValue(), TSymbol())
51 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1200645"></a>

## TextFilterExpressionParser::ConsumeNumber

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 55 · function

```
TOptional<FExpressionError> TextFilterExpressionParser::ConsumeNumber(FExpressionTokenConsumer & Consumer)
```

AST · строки 55–67

```
57 Объявляет — auto& Stream = Consumer.GetStream();
59 Объявляет — TOptional<FStringToken> NumberToken = ExpressionParser::ParseLocalizedNumberWithAgnosticFallback(Stream);
61 Если (NumberToken.IsSet())
63   Вызывает Consumer.Add(NumberToken.GetValue(), FExpressionNode(FTextToken(NumberToken.GetValue().GetString(), ETextFilterTextComparisonMode::Partial, FTextToken::EInvertResult::No)))
66 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1200646"></a>

## TextFilterExpressionParser::UnescapeQuotedString

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 70 · function

```
void TextFilterExpressionParser::UnescapeQuotedString(FString & Str,const TCHAR InQuoteChar)
```

AST · строки 70–78

```
72 Объявляет — const TCHAR EscapedQuote[] = { TEXT('\\'), InQuoteChar, TEXT('\0') };
73 Объявляет — const TCHAR UnescapedQuote[] = { InQuoteChar, TEXT('\0') };
76 Вызывает Str.ReplaceInline(EscapedQuote, UnescapedQuote)
77 Вызывает Str.ReplaceInline(TEXT("\\\\"), TEXT("\\"))
```

<a id="sym-1200647"></a>

## TextFilterExpressionParser::CreateTextTokenFromUnquotedString

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 81 · function

```
FTextToken TextFilterExpressionParser::CreateTextTokenFromUnquotedString(FString InString)
```

AST · строки 81–127

```
83 Объявляет — ETextFilterTextComparisonMode TextComparisonMode = ETextFilterTextComparisonMode::Partial;
86 Если (InString.Len() > 0 && InString[0] == '+')
89   Записывает в TextComparisonMode значение ETextFilterTextComparisonMode::Exact
90   Вызывает InString.RemoveAt(0, EAllowShrinking::No)
92 Иначе
92   Если (InString.Len() > 2 && InString.StartsWith(TEXT("..."), ESearchCase::CaseSensitive))
95     Записывает в TextComparisonMode значение ETextFilterTextComparisonMode::EndsWith
96     Вызывает InString.RemoveAt(0, 3, EAllowShrinking::No)
98   Иначе
98     Если (InString.Len() > 2 && InString.EndsWith(TEXT("..."), ESearchCase::CaseSensitive))
101       Записывает в TextComparisonMode значение ETextFilterTextComparisonMode::StartsWith
102       Вызывает InString.RemoveAt(InString.Len() - 3, 3, EAllowShrinking::No)
106 Объявляет — FTextToken::EInvertResult InvertResult = FTextToken::EInvertResult::No;
107 Если (InString.Len() > 0 && InString[0] == '-')
110   Записывает в InvertResult значение FTextToken::EInvertResult::Yes
111   Вызывает InString.RemoveAt(0, EAllowShrinking::No)
115 Если (InString.Len() > 1 && (InString[0] == '"' || InString[0] == '\''))
117   Объявляет — const TCHAR QuoteChar = InString[0];
118   Если (InString[InString.Len() - 1] == QuoteChar)
121     Вызывает InString.RemoveAt(0, EAllowShrinking::No)
122     Вызывает InString.RemoveAt(InString.Len() - 1, EAllowShrinking::No)
126 Возвращает FTextToken(MoveTemp(InString), TextComparisonMode, InvertResult)
```

<a id="sym-1200648"></a>

## TextFilterExpressionParser::ConsumeTextImpl

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 130 · function

```
TOptional<FExpressionError> TextFilterExpressionParser::ConsumeTextImpl(FExpressionTokenConsumer & Consumer,const TFunctionRef<bool (TCHAR)> IsBreakingCharacter)
```

AST · строки 130–194

```
132 Объявляет — auto& Stream = Consumer.GetStream();
134 Объявляет — FString FinalString;
135 Объявляет — FString CurrentQuotedString;
137 Объявляет — TCHAR QuoteChar = TEXT('\0');
138 Объявляет — int32 NumConsecutiveSlashes = 0;
139 Объявляет — TOptional<FStringToken> TextToken = Stream.ParseToken([&](TCHAR InC) { if (QuoteChar == 0) // Parsing a non-quoted string... { // Are we starting a quoted sub-string? if (InC == '"' || InC == '\'') { CurrentQuotedString.AppendChar(InC); QuoteChar = InC; NumConsecutiveSlashes = 0; } else { // Consume until we hit a breaking character if (IsBreakingCharacter(InC)) { return EParseState::StopBefore; } FinalString.AppendChar(InC); } } else // Parsing a quoted sub-string... { CurrentQuotedString.AppendChar(InC); // Are we ending a quoted sub-string? if (InC == QuoteChar && NumConsecutiveSlashes%2 == 0) { UnescapeQuotedString(CurrentQuotedString, QuoteChar); FinalString.Append(CurrentQuotedString); CurrentQuotedString.Reset(); QuoteChar = TEXT('\0'); } if (InC == '\\') { NumConsecutiveSlashes++; } else { NumConsecutiveSlashes = 0; } } return EParseState::Continue; });
188 Если (TextToken.IsSet())
190   Вызывает Consumer.Add(TextToken.GetValue(), CreateTextTokenFromUnquotedString(MoveTemp(FinalString)))
193 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1200649"></a>

## TextFilterExpressionParser::ConsumeTextImpl::__anon542017340102

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 140 · function

```
TextFilterExpressionParser::ConsumeTextImpl::__anon542017340102(TCHAR InC)
```

Лямбда AST · строки 140–186

```
139 Захват лямбды — [&]
141 Если (QuoteChar == 0)
144   Если (InC == '"' || InC == '\'')
146     Вызывает CurrentQuotedString.AppendChar(InC)
147     Записывает в QuoteChar значение InC
148     Записывает в NumConsecutiveSlashes значение 0
150   Иначе
153     Если (IsBreakingCharacter(InC))
155       Возвращает EParseState::StopBefore
158     Вызывает FinalString.AppendChar(InC)
161 Иначе
163   Вызывает CurrentQuotedString.AppendChar(InC)
166   Если (InC == QuoteChar && NumConsecutiveSlashes%2 == 0)
168     Вызывает UnescapeQuotedString(CurrentQuotedString, QuoteChar)
169     Вызывает FinalString.Append(CurrentQuotedString)
171     Вызывает CurrentQuotedString.Reset()
172     Записывает в QuoteChar значение TEXT('\0')
175   Если (InC == '\\')
177     Операция — NumConsecutiveSlashes++
179   Иначе
181     Записывает в NumConsecutiveSlashes значение 0
185 Возвращает EParseState::Continue
```

<a id="sym-1200650"></a>

## TextFilterExpressionParser::ConsumeBasicText

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 197 · function

```
TOptional<FExpressionError> TextFilterExpressionParser::ConsumeBasicText(FExpressionTokenConsumer & Consumer)
```

AST · строки 197–210

```
199 Возвращает ConsumeTextImpl(Consumer, [](TCHAR InC) -> bool { for (const TCHAR BreakingCharacter : BasicTextBreakingCharacters) { if (InC == BreakingCharacter) { return true; } } return false; })
```

<a id="sym-1200651"></a>

## TextFilterExpressionParser::ConsumeBasicText::__anon542017340202

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 200 · function

```
bool TextFilterExpressionParser::ConsumeBasicText::__anon542017340202(TCHAR InC)
```

Лямбда AST · строки 200–209

```
199 Захват лямбды — []
201 Перебор — for (const TCHAR BreakingCharacter : BasicTextBreakingCharacters)
203   Если (InC == BreakingCharacter)
205     Возвращает true
208 Возвращает false
```

<a id="sym-1200652"></a>

## TextFilterExpressionParser::ConsumeComplexText

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 213 · function

```
TOptional<FExpressionError> TextFilterExpressionParser::ConsumeComplexText(FExpressionTokenConsumer & Consumer)
```

AST · строки 213–226

```
215 Возвращает ConsumeTextImpl(Consumer, [](TCHAR InC) -> bool { for (const TCHAR BreakingCharacter : ComplexTextBreakingCharacters) { if (InC == BreakingCharacter) { return true; } } return false; })
```

<a id="sym-1200653"></a>

## TextFilterExpressionParser::ConsumeComplexText::__anon542017340302

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 216 · function

```
bool TextFilterExpressionParser::ConsumeComplexText::__anon542017340302(TCHAR InC)
```

Лямбда AST · строки 216–225

```
215 Захват лямбды — []
217 Перебор — for (const TCHAR BreakingCharacter : ComplexTextBreakingCharacters)
219   Если (InC == BreakingCharacter)
221     Возвращает true
224 Возвращает false
```

<a id="sym-1200654"></a>

## FDummyTextFilterExpressionContext::TestBasicStringExpression

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 235 · function

```
bool FDummyTextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-1200655"></a>

## FDummyTextFilterExpressionContext::TestComplexExpression

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 239 · function

```
bool FDummyTextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–242

```
241 Возвращает false
```

<a id="sym-1200656"></a>

## FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 245 · function

```
FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator(const ETextFilterExpressionEvaluatorMode InMode)
```

AST · строки 245–250

```
246 Инициализирует — : ExpressionEvaluatorMode(InMode) , FilterType(ETextFilterExpressionType::Empty)
249 Вызывает ConstructExpressionParser()
```

<a id="sym-1200657"></a>

## FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 252 · function

```
FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator(const FTextFilterExpressionEvaluator & Other)
```

AST · строки 252–258

```
253 Инициализирует — : ExpressionEvaluatorMode(Other.ExpressionEvaluatorMode) , FilterType(ETextFilterExpressionType::Empty)
256 Вызывает ConstructExpressionParser()
257 Вызывает SetFilterText(Other.FilterText)
```

<a id="sym-1200658"></a>

## FTextFilterExpressionEvaluator::~FTextFilterExpressionEvaluator

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 260 · prototype

```
FTextFilterExpressionEvaluator::~FTextFilterExpressionEvaluator()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1200659"></a>

## FTextFilterExpressionEvaluator::operator =

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 262 · function

```
FTextFilterExpressionEvaluator & FTextFilterExpressionEvaluator::operator =(const FTextFilterExpressionEvaluator & Other)
```

Границы Ctags · строки 262–286

```
264 Записывает в FilterType значение ETextFilterExpressionType::Empty
265 Записывает в FilterText значение FText::GetEmpty()
266 Записывает в FilterErrorText значение FText::GetEmpty()
267 Вызывает ExpressionTokens.Reset()
268 Вызывает CompiledFilter.Reset()
271 Если (ExpressionEvaluatorMode != Other.ExpressionEvaluatorMode)
273   Записывает в ExpressionEvaluatorMode значение Other.ExpressionEvaluatorMode
275   Записывает в TokenDefinitions значение FTokenDefinitions()
276   Записывает в Grammar значение FExpressionGrammar()
277   Записывает в JumpTable значение TOperatorJumpTable<ITextFilterExpressionContext>()
279   Вызывает ConstructExpressionParser()
283 Вызывает SetFilterText(Other.FilterText)
285 Возвращает *this
```

<a id="sym-1200660"></a>

## FTextFilterExpressionEvaluator::GetFilterType

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 288 · function

```
ETextFilterExpressionType FTextFilterExpressionEvaluator::GetFilterType() const
```

AST · строки 288–291

```
290 Возвращает FilterType
```

<a id="sym-1200661"></a>

## FTextFilterExpressionEvaluator::GetFilterText

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 293 · function

```
FText FTextFilterExpressionEvaluator::GetFilterText() const
```

AST · строки 293–296

```
295 Возвращает FilterText
```

<a id="sym-1200662"></a>

## FTextFilterExpressionEvaluator::SetFilterText

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 298 · function

```
bool FTextFilterExpressionEvaluator::SetFilterText(const FText & InFilterText)
```

AST · строки 298–474

```
300 Объявляет — using namespace TextFilterExpressionParser;
301 Объявляет — using TextFilterExpressionParser::FTextToken;
304 Если (FilterText.ToString().Equals(InFilterText.ToString(), ESearchCase::CaseSensitive))
306   Возвращает false
309 Записывает в FilterType значение ETextFilterExpressionType::Invalid
310 Записывает в FilterText значение InFilterText
311 Вызывает ExpressionTokens.Reset()
312 Вызывает CompiledFilterSingleBasicStringTextToken.Reset()
314 Если (FilterText.IsEmptyOrWhitespace())
317   Записывает в FilterType значение ETextFilterExpressionType::Empty
318   Записывает в FilterErrorText значение FText::GetEmpty()
319   Вызывает CompiledFilter.Reset()
321 Иначе
324   Объявляет — auto LexResult = ExpressionParser::Lex(*FilterText.ToString(), TokenDefinitions);
325   Если (LexResult.IsValid())
327     Объявляет — auto& TmpLexTokens = LexResult.GetValue();
328     Вызывает ExpressionTokens.Reserve(TmpLexTokens.Num())
330     Объявляет — bool bIsComplexExpression = false;
334     Объявляет — bool bExpressionContainsText = false;
335     Перебор — for (FExpressionToken& CurrentToken : TmpLexTokens)
337       Если (CurrentToken.Node.Cast<FTextToken>())
339         Записывает в bExpressionContainsText значение true
340         Выходит из ближайшего цикла или switch — break;
344     Если (bExpressionContainsText)
347       Объявляет — bool bWasPreviousTokenValidToInjectANDOperatorAfter = false;
348       Цикл — for (int32 TokenIdx = 0; TokenIdx < TmpLexTokens.Num(); ++TokenIdx)
350         Объявляет — FExpressionToken& CurrentToken = TmpLexTokens[TokenIdx];
352         Если (TokenIdx + 3 < TmpLexTokens.Num())
354           Если (const FTextToken* TextToken = CurrentToken.Node.Cast<FTextToken>())
356             Объявляет — FStringToken FunctionName(CurrentToken.Context);
358             Объявляет — FExpressionToken& ExpressionStartToken = TmpLexTokens[TokenIdx + 1];
359             Если (ExpressionStartToken.Node.Cast<FSubExpressionStart>())
362               Обновляет TokenIdx операцией += с 1
363               Объявляет — FExpressionToken* NextToken = &TmpLexTokens[++TokenIdx];
364               Объявляет — FStringToken FunctionParameter(NextToken->Context);
365               Объявляет — int32 NestedCount = 1;
366               Цикл — for (; TokenIdx < TmpLexTokens.Num(); ++TokenIdx)
368                 Записывает в NextToken значение &TmpLexTokens[TokenIdx]
370                 Если (NextToken->Node.Cast<FSubExpressionStart>())
372                   Операция — ++NestedCount
374                 Иначе
374                   Если (NextToken->Node.Cast<FSubExpressionEnd>())
376                     Операция — --NestedCount
377                     Если (NestedCount == 0)
379                       Выходит из ближайшего цикла или switch — break;
382                 Вызывает FunctionParameter.Accumulate(NextToken->Context)
384               Объявляет — FStringToken EmptyToken;
385               Вызывает ExpressionTokens.Add(FExpressionToken(EmptyToken, FSubExpressionStart()))
386               Вызывает ExpressionTokens.Add(FExpressionToken(FunctionName, FTextToken(FunctionName.GetString(), ETextFilterTextComparisonMode::Partial, FTextToken::EInvertResult::No)))
387               Вызывает ExpressionTokens.Add(FExpressionToken(EmptyToken, FFunction()))
388               Вызывает ExpressionTokens.Add(FExpressionToken(FunctionParameter, FTextToken(FunctionParameter.GetString(), ETextFilterTextComparisonMode::Partial, FTextToken::EInvertResult::No)))
389               Вызывает ExpressionTokens.Add(FExpressionToken(EmptyToken, FSubExpressionEnd()))
390               Переходит к следующей итерации — continue;
395         Если (!bIsComplexExpression && (CurrentToken.Node.Cast<FEqual>() || CurrentToken.Node.Cast<FNotEqual>() || CurrentToken.Node.Cast<FLess>() || CurrentToken.Node.Cast<FLessOrEqual>() || CurrentToken.Node.Cast<FGreater>() || CurrentToken.Node.Cast<FGreaterOrEqual>()) )
399           Записывает в bIsComplexExpression значение true
403         Если (bWasPreviousTokenValidToInjectANDOperatorAfter)
406           Объявляет — const bool bIsCurrentTokenValidToInjectANDOperatorBefore = (CurrentToken.Node.Cast<FTextToken>() || CurrentToken.Node.Cast<FSubExpressionStart>() || CurrentToken.Node.Cast<FNot>());
407           Если (bIsCurrentTokenValidToInjectANDOperatorBefore)
410             Вызывает ExpressionTokens.Add(FExpressionToken(CurrentToken.Context, FAnd()))
415         Записывает в bWasPreviousTokenValidToInjectANDOperatorAfter значение (CurrentToken.Node.Cast<FTextToken>() || CurrentToken.Node.Cast<FSubExpressionEnd>())
418         Вызывает ExpressionTokens.Add(MoveTemp(CurrentToken))
421     Иначе
421       Если (TmpLexTokens.Num() > 0)
423         Объявляет — FStringToken CombinedTokenContext = TmpLexTokens[0].Context;
424         Цикл — for (int32 TokenIndex = 1; TokenIndex < TmpLexTokens.Num(); ++TokenIndex)
426           Вызывает CombinedTokenContext.Accumulate(TmpLexTokens[TokenIndex].Context)
428         Вызывает ExpressionTokens.Add(FExpressionToken(CombinedTokenContext, CreateTextTokenFromUnquotedString(FText::TrimPrecedingAndTrailing(FilterText).ToString())))
432     Объявляет — TArray<FExpressionToken> LocalExpressionTokens;
433     Вызывает LocalExpressionTokens.Reserve(ExpressionTokens.Num())
434     Перебор — for (const FExpressionToken& Token : ExpressionTokens)
436       Вызывает LocalExpressionTokens.Add(FExpressionToken(Token.Context, Token.Node.Copy()))
439     Записывает в CompiledFilter значение ExpressionParser::Compile(MoveTemp(LocalExpressionTokens), Grammar)
442     Объявляет — auto& CompiledResult = CompiledFilter.GetValue();
443     Если (CompiledResult.IsValid())
445       Записывает в FilterType значение (bIsComplexExpression) ? ETextFilterExpressionType::Complex : ETextFilterExpressionType::BasicString
446       Записывает в FilterErrorText значение FText::GetEmpty()
449       Объявляет — FDummyTextFilterExpressionContext DummyContext;
450       Вызывает EvaluateCompiledExpression(CompiledFilter.GetValue(), DummyContext, &FilterErrorText)
453       Если (CompiledFilter->GetValue().Num() == 1 && CompiledFilter->GetValue()[0].Type == FCompiledToken::Operand)
455         Объявляет — FExpressionResult ExpressionResult = MakeValue(CompiledFilter->GetValue()[0].Node.Copy());
456         Если (const FTextToken* TextResult = ExpressionResult.GetValue().Cast<FTextToken>())
458           Записывает в CompiledFilterSingleBasicStringTextToken значение *TextResult
462     Иначе
464       Записывает в FilterErrorText значение CompiledResult.GetError().Text
467   Иначе
469     Записывает в FilterErrorText значение LexResult.GetError().Text
473 Возвращает true
```

<a id="sym-1200663"></a>

## FTextFilterExpressionEvaluator::GetFilterErrorText

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 476 · function

```
FText FTextFilterExpressionEvaluator::GetFilterErrorText() const
```

AST · строки 476–479

```
478 Возвращает FilterErrorText
```

<a id="sym-1200664"></a>

## FTextFilterExpressionEvaluator::GetFilterExpressionTokens

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 481 · function

```
const TArray<FExpressionToken> & FTextFilterExpressionEvaluator::GetFilterExpressionTokens() const
```

Границы Ctags · строки 481–484

```
483 Возвращает ExpressionTokens
```

<a id="sym-1200665"></a>

## FTextFilterExpressionEvaluator::TestTextFilter

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 486 · function

```
bool FTextFilterExpressionEvaluator::TestTextFilter(const ITextFilterExpressionContext & InContext) const
```

AST · строки 486–499

```
488 Если (FilterType == ETextFilterExpressionType::Empty)
490   Возвращает true
493 Если (CompiledFilter.IsSet())
495   Возвращает EvaluateCompiledExpression(CompiledFilter.GetValue(), InContext, nullptr)
498 Возвращает false
```

<a id="sym-1200666"></a>

## FTextFilterExpressionEvaluator::AddFunctionTokenCallback

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 501 · function

```
void FTextFilterExpressionEvaluator::AddFunctionTokenCallback(FString InFunctionName,FTokenFunctionHandler InCallback)
```

Передаёт управление TokenFunctionHandlers.Add с аргументами InFunctionName, InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает TokenFunctionHandlers.Add(InFunctionName, InCallback)
```

<a id="sym-1200667"></a>

## FTextFilterExpressionEvaluator::SetupGrammar

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 506 · function

```
void FTextFilterExpressionEvaluator::SetupGrammar()
```

AST · строки 506–544

```
508 Объявляет — using namespace TextFilterExpressionParser;
509 Объявляет — using TextFilterExpressionParser::FTextToken;
511 Вызывает TokenDefinitions.IgnoreWhitespace()
512 Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FSubExpressionStart>)
513 Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FSubExpressionEnd>)
514 Если (ExpressionEvaluatorMode == ETextFilterExpressionEvaluatorMode::Complex)
517   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FLessOrEqual>)
518   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FLess>)
519   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FGreaterOrEqual>)
520   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FGreater>)
521   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FNotEqual>)
522   Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FEqual>)
524 Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FOr>)
525 Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FAnd>)
526 Вызывает TokenDefinitions.DefineToken(&ConsumeOperator<FNot>)
527 Если (ExpressionEvaluatorMode == ETextFilterExpressionEvaluatorMode::Complex)
529   Вызывает TokenDefinitions.DefineToken(&ConsumeNumber)
531 Вызывает TokenDefinitions.DefineToken((ExpressionEvaluatorMode == ETextFilterExpressionEvaluatorMode::Complex) ? &ConsumeComplexText : &ConsumeBasicText)
533 Вызывает Grammar.DefineGrouping<FSubExpressionStart, FSubExpressionEnd>()
534 Вызывает Grammar.DefineBinaryOperator<FLessOrEqual>(1)
535 Вызывает Grammar.DefineBinaryOperator<FLess>(1)
536 Вызывает Grammar.DefineBinaryOperator<FGreaterOrEqual>(1)
537 Вызывает Grammar.DefineBinaryOperator<FGreater>(1)
538 Вызывает Grammar.DefineBinaryOperator<FNotEqual>(1)
539 Вызывает Grammar.DefineBinaryOperator<FEqual>(1)
540 Вызывает Grammar.DefineBinaryOperator<FOr>(2)
541 Вызывает Grammar.DefineBinaryOperator<FAnd>(2)
542 Вызывает Grammar.DefineBinaryOperator<FFunction>(1)
543 Вызывает Grammar.DefinePreUnaryOperator<FNot>()
```

<a id="sym-1200668"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 546 · function

```
void FTextFilterExpressionEvaluator::ConstructExpressionParser()
```

AST · строки 546–582

```
548 Объявляет — using namespace TextFilterExpressionParser;
549 Объявляет — using TextFilterExpressionParser::FTextToken;
550 Вызывает SetupGrammar()
552 Вызывает JumpTable.MapBinary<FLessOrEqual>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::LessOrEqual); })
553 Вызывает JumpTable.MapBinary<FLess>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Less); })
554 Вызывает JumpTable.MapBinary<FGreaterOrEqual>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual); })
555 Вызывает JumpTable.MapBinary<FGreater>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Greater); })
556 Вызывает JumpTable.MapBinary<FNotEqual>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::NotEqual); })
557 Вызывает JumpTable.MapBinary<FEqual>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Equal); })
559 Вызывает JumpTable.MapBinary<FOr>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return A.EvaluateAsBasicStringExpression(InContext) || B.EvaluateAsBasicStringExpression(InContext); })
560 Вызывает JumpTable.MapBinary<FOr>([](const FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { return A.EvaluateAsBasicStringExpression(InContext) || B; })
561 Вызывает JumpTable.MapBinary<FOr>([](bool A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return A || B.EvaluateAsBasicStringExpression(InContext); })
562 Вызывает JumpTable.MapBinary<FOr>([](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A || B; })
564 Вызывает JumpTable.MapBinary<FAnd>([](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return A.EvaluateAsBasicStringExpression(InContext) && B.EvaluateAsBasicStringExpression(InContext); })
565 Вызывает JumpTable.MapBinary<FAnd>([](const FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { return A.EvaluateAsBasicStringExpression(InContext) && B; })
566 Вызывает JumpTable.MapBinary<FAnd>([](bool A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { return A && B.EvaluateAsBasicStringExpression(InContext); })
567 Вызывает JumpTable.MapBinary<FAnd>([](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A && B; })
569 Вызывает JumpTable.MapPreUnary<FNot>([](const FTextToken& V, const ITextFilterExpressionContext* InContext) { return !V.EvaluateAsBasicStringExpression(InContext); })
570 Вызывает JumpTable.MapPreUnary<FNot>([](bool V, const ITextFilterExpressionContext* InContext) { return !V; })
572 Вызывает JumpTable.MapBinary<FFunction>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = false; if (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString())) { bResult = FunctionCallback->Execute(B.GetString()); } return bResult; })
```

<a id="sym-1200669"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340402

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 552 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340402(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — []
552 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::LessOrEqual)
```

<a id="sym-1200670"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340502

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 553 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340502(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — []
553 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Less)
```

<a id="sym-1200671"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340602

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 554 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340602(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual)
```

<a id="sym-1200672"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340702

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 555 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340702(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — []
555 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Greater)
```

<a id="sym-1200673"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340802

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 556 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340802(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — []
556 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::NotEqual)
```

<a id="sym-1200674"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340902

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 557 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340902(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 557–557

```
557 Захват лямбды — []
557 Возвращает B.EvaluateAsComplexExpression(InContext, A.GetString(), ETextFilterComparisonOperation::Equal)
```

<a id="sym-1200675"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340a02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 559 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340a02(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — []
559 Возвращает A.EvaluateAsBasicStringExpression(InContext) || B.EvaluateAsBasicStringExpression(InContext)
```

<a id="sym-1200676"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340b02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 560 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340b02(const FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — []
560 Возвращает A.EvaluateAsBasicStringExpression(InContext) || B
```

<a id="sym-1200677"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340c02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 561 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340c02(bool A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Возвращает A || B.EvaluateAsBasicStringExpression(InContext)
```

<a id="sym-1200678"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340d02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 562 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340d02(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — []
562 Возвращает A || B
```

<a id="sym-1200679"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340e02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 564 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340e02(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — []
564 Возвращает A.EvaluateAsBasicStringExpression(InContext) && B.EvaluateAsBasicStringExpression(InContext)
```

<a id="sym-1200680"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340f02

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 565 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017340f02(const FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 565–565

```
565 Захват лямбды — []
565 Возвращает A.EvaluateAsBasicStringExpression(InContext) && B
```

<a id="sym-1200681"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341002

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 566 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341002(bool A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — []
566 Возвращает A && B.EvaluateAsBasicStringExpression(InContext)
```

<a id="sym-1200682"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341102

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 567 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341102(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — []
567 Возвращает A && B
```

<a id="sym-1200683"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341202

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 569 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341202(const FTextToken& V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 569–569

```
569 Захват лямбды — []
569 Возвращает !V.EvaluateAsBasicStringExpression(InContext)
```

<a id="sym-1200684"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341302

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 570 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341302(bool V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — []
570 Возвращает !V
```

<a id="sym-1200685"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341402

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 574 · function

```
FTextFilterExpressionEvaluator::ConstructExpressionParser::__anon542017341402(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 574–581

```
573 Захват лямбды — [this]
575 Объявляет — bool bResult = false;
576 Если (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString()))
578   Записывает в bResult значение FunctionCallback->Execute(B.GetString())
580 Возвращает bResult
```

<a id="sym-1200686"></a>

## FTextFilterExpressionEvaluator::EvaluateCompiledExpression

Source/Runtime/Core/Private/Misc/TextFilterExpressionEvaluator.cpp, строка 584 · function

```
bool FTextFilterExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

AST · строки 584–616

```
586 Объявляет — using namespace TextFilterExpressionParser;
587 Объявляет — using TextFilterExpressionParser::FTextToken;
589 Если (InCompiledResult.IsValid())
592   Если (CompiledFilterSingleBasicStringTextToken.IsSet())
594     Возвращает CompiledFilterSingleBasicStringTextToken->EvaluateAsBasicStringExpression(&InContext)
597   Объявляет — auto EvalResult = ExpressionParser::Evaluate(InCompiledResult.GetValue(), JumpTable, &InContext);
598   Если (EvalResult.IsValid())
600     Если (const bool* BoolResult = EvalResult.GetValue().Cast<bool>())
602       Возвращает *BoolResult
604     Иначе
604       Если (const FTextToken* TextResult = EvalResult.GetValue().Cast<FTextToken>())
606         Возвращает TextResult->EvaluateAsBasicStringExpression(&InContext)
609   Иначе
609     Если (OutErrorText)
611       Записывает в *OutErrorText значение EvalResult.GetError().Text
615 Возвращает false
```

<a id="sym-1200687"></a>

## TextFilterTests::FTestFilterItem::FTestFilterItem

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 19 · function

```
TextFilterTests::FTestFilterItem::FTestFilterItem()
```

AST · строки 19–34

```
21 Вызывает BasicStrings.Add(TEXT("Wooble"))
22 Вызывает BasicStrings.Add(TEXT("Flibble"))
23 Вызывает BasicStrings.Add(TEXT("Type'/Path/To/Asset.Asset'"))
24 Вызывает BasicStrings.Add(TEXT("Other'/Path/To/Asset.Asset'FollowingText"))
25 Вызывает BasicStrings.Add(TEXT("Funky<String>"))
26 Вызывает BasicStrings.Add(TEXT("My-Item"))
27 Вызывает BasicStrings.Add(TEXT("My+Item"))
28 Вызывает BasicStrings.Add(TEXT("My.Item"))
30 Вызывает KeyValuePairs.Add("StringKey", TEXT("Test"))
31 Вызывает KeyValuePairs.Add("IntKey", TEXT("123"))
32 Вызывает KeyValuePairs.Add("FloatKey", TEXT("456.789"))
33 Вызывает KeyValuePairs.Add("NegFloatKey", TEXT("-456.789"))
```

<a id="sym-1200688"></a>

## TextFilterTests::FTestFilterItem::TestBasicStringExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 37 · function

```
bool TextFilterTests::FTestFilterItem::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 37–47

```
39 Перебор — for (const FString& BasicString : BasicStrings)
41   Если (TextFilterUtils::TestBasicStringExpression(BasicString, InValue, InTextComparisonMode))
43     Возвращает true
46 Возвращает false
```

<a id="sym-1200689"></a>

## TextFilterTests::FTestFilterItem::TestComplexExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 48 · function

```
bool TextFilterTests::FTestFilterItem::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 48–56

```
50 Объявляет — const FString* ItemValue = KeyValuePairs.Find(InKey);
51 Если (ItemValue)
53   Возвращает TextFilterUtils::TestComplexExpression(*ItemValue, InValue, InComparisonOperation, InTextComparisonMode)
55 Возвращает false
```

<a id="sym-1200690"></a>

## TextFilterTests::FTestFilterItem::ExtractItemStrings

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 59 · function

```
void TextFilterTests::FTestFilterItem::ExtractItemStrings(const FTestFilterItem * InItem,TArray<FString> & OutStrings)
```

Выполняет присваивание OutStrings из InItem->BasicStrings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в OutStrings значение InItem->BasicStrings
```

<a id="sym-1200691"></a>

## TextFilterTests::FTestFilterItem::TestItemComplexExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 63 · function

```
bool TextFilterTests::FTestFilterItem::TestItemComplexExpression(const FTestFilterItem * InItem,const FName & InKey,const FTextFilterString & InValue,ETextFilterComparisonOperation InComparisonOperation,ETextFilterTextComparisonMode InTextComparisonMode)
```

Возвращает результат InItem->TestComplexExpression с аргументами InKey, InValue, InComparisonOperation, InTextComparisonMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает InItem->TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode)
```

<a id="sym-1200692"></a>

## TextFilterTests::ITestFilterExpression::~ITestFilterExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 74 · function

```
TextFilterTests::ITestFilterExpression::~ITestFilterExpression()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1200693"></a>

## TextFilterTests::ITestFilterExpression::TestFilterExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 75 · prototype

```
bool TextFilterTests::ITestFilterExpression::TestFilterExpression(const TCHAR * InFilterExpression,const bool bExpected)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1200694"></a>

## TextFilterTests::FTestFilterExpression::FTestFilterExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 80 · function

```
TextFilterTests::FTestFilterExpression::FTestFilterExpression(FAutomationTestBase * InTest,const FTestFilterItem * InTestItem)
```

AST · строки 80–84

```
81 Инициализирует — : Test(InTest) , TestItem(InTestItem)
83 Пустое тело функции.
```

<a id="sym-1200695"></a>

## TextFilterTests::FTestFilterExpression::TestFilterExpression

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 86 · function

```
bool TextFilterTests::FTestFilterExpression::TestFilterExpression(const TCHAR * InFilterExpression,const bool bExpected)
```

AST · строки 86–110

```
88 Объявляет — FText FilterErrorText;
89 Объявляет — const bool bActual = TestFilterExpressionImpl(InFilterExpression, TestItem, FilterErrorText);
91 Объявляет — bool bResult = true;
93 Если (!FilterErrorText.IsEmpty())
95   Вызывает Test->AddError(FString::Printf(TEXT("Filter expression '%s' reported an error: %s"), InFilterExpression, *FilterErrorText.ToString()))
96   Записывает в bResult значение false
99 Если (bActual != bExpected)
101   Вызывает Test->AddError(FString::Printf(TEXT("Filter expression '%s' evaluated incorrectly: Expected: %s, Actual: %s"), InFilterExpression, (bExpected) ? TEXT("true") : TEXT("false"), (bActual) ? TEXT("true") : TEXT("false")) )
106   Записывает в bResult значение false
109 Возвращает bResult
```

<a id="sym-1200696"></a>

## TextFilterTests::FTestFilterExpression::TestFilterExpressionImpl

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 112 · prototype

```
bool TextFilterTests::FTestFilterExpression::TestFilterExpressionImpl(const TCHAR * InFilterExpression,const FTestFilterItem * InTestItem,FText & OutErrorText)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1200697"></a>

## TextFilterTests::FTestFilterExpression_TextFilterExpressionEvaluator::FTestFilterExpression_TextFilterExpressionEvaluator

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 120 · function

```
TextFilterTests::FTestFilterExpression_TextFilterExpressionEvaluator::FTestFilterExpression_TextFilterExpressionEvaluator(FAutomationTestBase * InTest,const FTestFilterItem * InTestItem,FTextFilterExpressionEvaluator * InTextFilterExpressionEvaluator)
```

AST · строки 120–124

```
121 Инициализирует — : FTestFilterExpression(InTest, InTestItem) , TextFilterExpressionEvaluator(InTextFilterExpressionEvaluator)
123 Пустое тело функции.
```

<a id="sym-1200698"></a>

## TextFilterTests::FTestFilterExpression_TextFilterExpressionEvaluator::TestFilterExpressionImpl

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 126 · function

```
bool TextFilterTests::FTestFilterExpression_TextFilterExpressionEvaluator::TestFilterExpressionImpl(const TCHAR * InFilterExpression,const FTestFilterItem * InTestItem,FText & OutErrorText)
```

AST · строки 126–131

```
128 Вызывает TextFilterExpressionEvaluator->SetFilterText(FText::FromString(InFilterExpression))
129 Записывает в OutErrorText значение TextFilterExpressionEvaluator->GetFilterErrorText()
130 Возвращает TextFilterExpressionEvaluator->TestTextFilter(*InTestItem)
```

<a id="sym-1200699"></a>

## TextFilterTests::FTestFilterExpression_TextFilter::FTestFilterExpression_TextFilter

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 138 · function

```
TextFilterTests::FTestFilterExpression_TextFilter::FTestFilterExpression_TextFilter(FAutomationTestBase * InTest,const FTestFilterItem * InTestItem,TTextFilter<const FTestFilterItem * > * InTextFilter)
```

AST · строки 138–142

```
139 Инициализирует — : FTestFilterExpression(InTest, InTestItem) , TextFilter(InTextFilter)
141 Пустое тело функции.
```

<a id="sym-1200700"></a>

## TextFilterTests::FTestFilterExpression_TextFilter::TestFilterExpressionImpl

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 144 · function

```
bool TextFilterTests::FTestFilterExpression_TextFilter::TestFilterExpressionImpl(const TCHAR * InFilterExpression,const FTestFilterItem * InTestItem,FText & OutErrorText)
```

AST · строки 144–149

```
146 Вызывает TextFilter->SetRawFilterText(FText::FromString(InFilterExpression))
147 Записывает в OutErrorText значение TextFilter->GetFilterErrorText()
148 Возвращает TextFilter->PassesFilter(InTestItem)
```

<a id="sym-1200701"></a>

## TextFilterTests::TestAllCommonFilterExpressions

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 154 · function

```
bool TextFilterTests::TestAllCommonFilterExpressions(ITestFilterExpression & InTestPayload)
```

AST · строки 154–188

```
156 Объявляет — bool bResult = true;
158 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble"), true)
159 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Woo..."), true)
160 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("...ble"), true)
161 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wo... AND ...le"), true)
162 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("'Wooble'"), true)
163 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("'Woo'"), true)
164 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+'Wooble'"), true)
165 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+'Woo'"), false)
166 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+Wooble"), true)
167 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+Woo"), false)
168 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble2"), false)
169 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("-Wooble2"), true)
170 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble2 Flibble"), false)
171 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble2 OR Flibble"), true)
172 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble2 AND Flibble"), false)
173 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Wooble && !Flibble"), false)
174 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Flibble -Wooble2"), true)
175 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Flibble OR -Wooble2"), true)
176 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Flibble AND -Wooble2"), true)
177 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Type'/Path/To/Asset.Asset'"), true)
178 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Other'/Path/To/Asset.Asset'FollowingText"), true)
179 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("\"Funky<String>\""), true)
180 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("My-Item"), true)
181 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+My-Item"), true)
182 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("My+Item"), true)
183 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+My+Item"), true)
184 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("My.Item"), true)
185 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("+My.Item"), true)
187 Возвращает bResult
```

<a id="sym-1200702"></a>

## TextFilterTests::TestAllBasicFilterExpressions

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 190 · function

```
bool TextFilterTests::TestAllBasicFilterExpressions(ITestFilterExpression & InTestPayload)
```

AST · строки 190–198

```
192 Объявляет — bool bResult = true;
194 Обновляет bResult операцией &= с TestAllCommonFilterExpressions(InTestPayload)
195 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("Funky<String>"), true)
197 Возвращает bResult
```

<a id="sym-1200703"></a>

## TextFilterTests::TestAllComplexFilterExpressions

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 200 · function

```
bool TextFilterTests::TestAllComplexFilterExpressions(ITestFilterExpression & InTestPayload)
```

AST · строки 200–222

```
202 Объявляет — bool bResult = true;
204 Обновляет bResult операцией &= с TestAllCommonFilterExpressions(InTestPayload)
205 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("'Funky<String>'"), true)
206 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("StringKey=Test"), true)
207 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("StringKey!=Test"), false)
208 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("IntKey=123"), true)
209 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("IntKey>122"), true)
210 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("IntKey<122"), false)
211 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("FloatKey=456.789"), true)
212 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("FloatKey>456"), true)
213 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("FloatKey<456"), false)
214 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("NegFloatKey=-456.789"), true)
215 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("NegFloatKey>-456"), false)
216 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("NegFloatKey<-456"), true)
217 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("IntKey==300 || FloatKey==456.789"), true)
218 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("IntKey==300 && FloatKey==456.789"), false)
219 Обновляет bResult операцией &= с InTestPayload.TestFilterExpression(TEXT("(IntKey==300 && FloatKey==456.789) OR StringKey==Test"), true)
221 Возвращает bResult
```

<a id="sym-1200704"></a>

## FTextFilterTests_TextFilterExpressionEvaluator::RunTest

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 226 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTextFilterTests_TextFilterExpressionEvaluator,"System.Core.Text.TextFilterExpressionEvaluator",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FTextFilterTests_TextFilterExpressionEvaluator::RunTest(const FString & Parameters)
```

AST · строки 226–249

```
228 Объявляет — using namespace TextFilterTests;
230 Объявляет — FTestFilterItem TestItem;
232 Объявляет — bool bResult = true;
236 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString);
237 Объявляет — FTestFilterExpression_TextFilterExpressionEvaluator TestFilterExpressionContext(this, &TestItem, &TextFilterExpressionEvaluator);
238 Обновляет bResult операцией &= с TestAllBasicFilterExpressions(TestFilterExpressionContext)
243 Объявляет — FTextFilterExpressionEvaluator TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex);
244 Объявляет — FTestFilterExpression_TextFilterExpressionEvaluator TestFilterExpressionContext(this, &TestItem, &TextFilterExpressionEvaluator);
245 Обновляет bResult операцией &= с TestAllComplexFilterExpressions(TestFilterExpressionContext)
248 Возвращает bResult
```

<a id="sym-1200705"></a>

## FTextFilterTests_TextFilter::RunTest

Source/Runtime/Core/Private/Misc/TextFilterTests.cpp, строка 252 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTextFilterTests_TextFilter,"System.Core.Text.TextFilter",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FTextFilterTests_TextFilter::RunTest(const FString & Parameters)
```

AST · строки 252–280

```
254 Объявляет — using namespace TextFilterTests;
256 Объявляет — FTestFilterItem TestItem;
258 Объявляет — bool bResult = true;
262 Объявляет — TTextFilter<const FTestFilterItem*> TextFilter( TTextFilter<const FTestFilterItem*>::FItemToStringArray::CreateStatic(&FTestFilterItem::ExtractItemStrings) );
265 Объявляет — FTestFilterExpression_TextFilter TestFilterExpressionContext(this, &TestItem, &TextFilter);
266 Обновляет bResult операцией &= с TestAllBasicFilterExpressions(TestFilterExpressionContext)
271 Объявляет — TTextFilter<const FTestFilterItem*> TextFilter( TTextFilter<const FTestFilterItem*>::FItemToStringArray::CreateStatic(&FTestFilterItem::ExtractItemStrings), TTextFilter<const FTestFilterItem*>::FItemTestComplexExpression::CreateStatic(&FTestFilterItem::TestItemComplexExpression) );
275 Объявляет — FTestFilterExpression_TextFilter TestFilterExpressionContext(this, &TestItem, &TextFilter);
276 Обновляет bResult операцией &= с TestAllComplexFilterExpressions(TestFilterExpressionContext)
279 Возвращает bResult
```

<a id="sym-1200706"></a>

## TextFilterInternal::CompareStrings

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 13 · function

```
bool TextFilterInternal::CompareStrings(const CharType * Str,int32 Length,const CharType * Find,int32 FindLength,const ETextFilterTextComparisonMode InTextComparisonMode,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

AST · строки 13–75

```
15 Если (SearchCase == ESearchCase::CaseSensitive)
17   Выбор ветви — switch(InTextComparisonMode)
19     Ветка ETextFilterTextComparisonMode::Exact
20       Возвращает TCString<CharType>::Strcmp(Str, Find) == 0
21     Ветка ETextFilterTextComparisonMode::Partial
22       Возвращает TCString<CharType>::Strstr(Str, Find) != nullptr
23     Ветка ETextFilterTextComparisonMode::StartsWith
24       Если (FindLength < 0)
26         Записывает в FindLength значение TCString<CharType>::Strlen(Find)
28       Возвращает FindLength > 0 && TCString<CharType>::Strncmp(Str, Find, FindLength) == 0
29     Ветка ETextFilterTextComparisonMode::EndsWith
30       Если (Length < 0)
32         Записывает в Length значение TCString<CharType>::Strlen(Str)
34       Если (FindLength < 0)
36         Записывает в FindLength значение TCString<CharType>::Strlen(Find)
38       Возвращает Length > 0 && Length >= FindLength && TCString<CharType>::Strncmp(Str + (Length - FindLength), Find, FindLength) == 0
40     Ветка default
41       Выходит из ближайшего цикла или switch — break;
44 Иначе
46   Выбор ветви — switch(InTextComparisonMode)
48     Ветка ETextFilterTextComparisonMode::Exact
49       Возвращает TCString<CharType>::Stricmp(Str, Find) == 0
50     Ветка ETextFilterTextComparisonMode::Partial
51       Возвращает TCString<CharType>::Stristr(Str, Find) != nullptr
52     Ветка ETextFilterTextComparisonMode::StartsWith
53       Если (FindLength < 0)
55         Записывает в FindLength значение TCString<CharType>::Strlen(Find)
57       Возвращает FindLength > 0 && TCString<CharType>::Strnicmp(Str, Find, FindLength) == 0
58     Ветка ETextFilterTextComparisonMode::EndsWith
59       Если (Length < 0)
61         Записывает в Length значение TCString<CharType>::Strlen(Str)
63       Если (FindLength < 0)
65         Записывает в FindLength значение TCString<CharType>::Strlen(Find)
67       Возвращает Length > 0 && Length >= FindLength && TCString<CharType>::Strnicmp(Str + (Length - FindLength), Find, FindLength) == 0
69     Ветка default
70       Выходит из ближайшего цикла или switch — break;
74 Возвращает false
```

<a id="sym-1200707"></a>

## FastToUpper::ToUpper

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 218 · function

```
TCHAR FastToUpper::ToUpper(const TCHAR InChar)
```

AST · строки 218–225

```
220 Если (InChar < ToUpperAdjustmentTableCount)
222   Возвращает (TCHAR)(InChar + ToUpperAdjustmentTable[(int32)InChar])
224 Возвращает FChar::ToUpper(InChar)
```

<a id="sym-1200708"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 228 · prototype

```
FTextFilterString::FTextFilterString()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1200709"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 230 · prototype

```
FTextFilterString::FTextFilterString(const FTextFilterString & Other)
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1200710"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 232 · prototype

```
FTextFilterString::FTextFilterString(FTextFilterString && Other)
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1200711"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 234 · function

```
FTextFilterString::FTextFilterString(const FString & InString)
```

AST · строки 234–238

```
235 Инициализирует — : InternalString(InString)
237 Вызывает UppercaseInternalString()
```

<a id="sym-1200712"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 240 · function

```
FTextFilterString::FTextFilterString(FString && InString)
```

AST · строки 240–244

```
241 Инициализирует — : InternalString(MoveTemp(InString))
243 Вызывает UppercaseInternalString()
```

<a id="sym-1200713"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 246 · function

```
FTextFilterString::FTextFilterString(FStringView InString)
```

AST · строки 246–250

```
247 Инициализирует — : InternalString(InString)
249 Вызывает UppercaseInternalString()
```

<a id="sym-1200714"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 252 · function

```
FTextFilterString::FTextFilterString(const TCHAR * InString)
```

AST · строки 252–256

```
253 Инициализирует — : InternalString(InString)
255 Вызывает UppercaseInternalString()
```

<a id="sym-1200715"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 258 · function

```
FTextFilterString::FTextFilterString(FName InName)
```

AST · строки 258–262

```
260 Вызывает InName.AppendString(InternalString)
261 Вызывает UppercaseInternalString()
```

<a id="sym-1200716"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 264 · prototype

```
FTextFilterString & FTextFilterString::operator =(const FTextFilterString & Other)
```

Явное объявление · строки 264–264

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1200717"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 266 · prototype

```
FTextFilterString & FTextFilterString::operator =(FTextFilterString && Other)
```

Явное объявление · строки 266–266

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1200718"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 268 · function

```
FTextFilterString & FTextFilterString::operator =(const FString & InString)
```

Границы Ctags · строки 268–273

```
270 Записывает в InternalString значение InString
271 Вызывает UppercaseInternalString()
272 Возвращает *this
```

<a id="sym-1200719"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 275 · function

```
FTextFilterString & FTextFilterString::operator =(FStringView InString)
```

Границы Ctags · строки 275–280

```
277 Записывает в InternalString значение InString
278 Вызывает UppercaseInternalString()
279 Возвращает *this
```

<a id="sym-1200720"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 282 · function

```
FTextFilterString & FTextFilterString::operator =(const TCHAR * InString)
```

Границы Ctags · строки 282–287

```
284 Записывает в InternalString значение InString
285 Вызывает UppercaseInternalString()
286 Возвращает *this
```

<a id="sym-1200721"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 289 · function

```
FTextFilterString & FTextFilterString::operator =(FName InName)
```

Границы Ctags · строки 289–295

```
291 Вызывает InternalString.Reset()
292 Вызывает InName.AppendString(InternalString)
293 Вызывает UppercaseInternalString()
294 Возвращает *this
```

<a id="sym-1200722"></a>

## FTextFilterString::CompareText

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 297 · function

```
bool FTextFilterString::CompareText(const FTextFilterString & InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 297–300

```
299 Возвращает TextFilterInternal::CompareStrings<TCHAR>(*InternalString, InternalString.Len(), *InOther.InternalString, InOther.InternalString.Len(), InTextComparisonMode)
```

<a id="sym-1200723"></a>

## FTextFilterString::CompareFString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 302 · function

```
bool FTextFilterString::CompareFString(const FString & InOtherUpper,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 302–305

```
304 Возвращает TextFilterInternal::CompareStrings<TCHAR>(*InOtherUpper, InOtherUpper.Len(), *InternalString, InternalString.Len(), InTextComparisonMode)
```

<a id="sym-1200724"></a>

## FTextFilterString::CompareFStringView

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 307 · function

```
bool FTextFilterString::CompareFStringView(FStringView InOtherUpper,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 307–310

```
309 Возвращает TextFilterInternal::CompareStrings<TCHAR>(InOtherUpper.GetData(), InOtherUpper.Len(), *InternalString, InternalString.Len(), InTextComparisonMode)
```

<a id="sym-1200725"></a>

## FTextFilterString::CompareName

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 312 · function

```
bool FTextFilterString::CompareName(const FName & InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 312–327

```
314 Объявляет — TextFilterUtils::FNameBufferWithNumber OtherNameBuffer(InOther);
315 Если (OtherNameBuffer.IsWide())
317   Вызывает FCString::Strupr(OtherNameBuffer.GetWideNamePtr(), OtherNameBuffer.GetMaxBufferLength())
318   Возвращает TextFilterInternal::CompareStrings<TCHAR>(OtherNameBuffer.GetWideNamePtr(), -1, *InternalString, InternalString.Len(), InTextComparisonMode)
320 Иначе
320   Если (InternalStringAnsi.Num() > 1)
322     Вызывает FCStringAnsi::Strupr(OtherNameBuffer.GetAnsiNamePtr(), OtherNameBuffer.GetMaxBufferLength())
323     Возвращает TextFilterInternal::CompareStrings<ANSICHAR>(OtherNameBuffer.GetAnsiNamePtr(), -1, InternalStringAnsi.GetData(), InternalStringAnsi.Num() - 1, InTextComparisonMode)
326 Возвращает false
```

<a id="sym-1200726"></a>

## FTextFilterString::CanCompareNumeric

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 329 · function

```
bool FTextFilterString::CanCompareNumeric(const FTextFilterString & InOther) const
```

AST · строки 329–332

```
331 Возвращает InternalString.IsNumeric() && InOther.InternalString.IsNumeric()
```

<a id="sym-1200727"></a>

## FTextFilterString::CompareNumeric

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 334 · function

```
bool FTextFilterString::CompareNumeric(const FTextFilterString & InOther,const ETextFilterComparisonOperation InComparisonOperation) const
```

AST · строки 334–360

```
336 Объявляет — const double OurNumericValue = FCString::Atod(*InternalString);
337 Объявляет — const double OtherNumericValue = FCString::Atod(*InOther.InternalString);
338 Объявляет — const double Difference = OurNumericValue - OtherNumericValue;
340 Объявляет — const int32 ComparisonSign = (int32)FMath::Sign(Difference);
341 Выбор ветви — switch (InComparisonOperation)
343   Ветка ETextFilterComparisonOperation::Equal
344     Возвращает ComparisonSign == 0
345   Ветка ETextFilterComparisonOperation::NotEqual
346     Возвращает ComparisonSign != 0
347   Ветка ETextFilterComparisonOperation::Less
348     Возвращает ComparisonSign < 0
349   Ветка ETextFilterComparisonOperation::LessOrEqual
350     Возвращает ComparisonSign <= 0
351   Ветка ETextFilterComparisonOperation::Greater
352     Возвращает ComparisonSign > 0
353   Ветка ETextFilterComparisonOperation::GreaterOrEqual
354     Возвращает ComparisonSign >= 0
355   Ветка default
356     Вызывает check(false)
357 Операция — ;
359 Возвращает false
```

<a id="sym-1200728"></a>

## FTextFilterString::UppercaseInternalString

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 362 · function

```
void FTextFilterString::UppercaseInternalString()
```

AST · строки 362–370

```
364 Цикл — for (TCHAR* CharPtr = const_cast<TCHAR*>(*InternalString); *CharPtr; ++CharPtr)
366   Записывает в *CharPtr значение FastToUpper::ToUpper(*CharPtr)
369 Вызывает TextFilterUtils::TryConvertWideToAnsi(InternalString, InternalStringAnsi)
```

<a id="sym-1200729"></a>

## TextFilterUtils::TryConvertWideToAnsi

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 372 · function

```
bool TextFilterUtils::TryConvertWideToAnsi(const FString & SourceWideString,TArray<ANSICHAR> & DestAnsiString)
```

AST · строки 372–388

```
374 Вызывает DestAnsiString.Reset()
376 Если (FCString::IsPureAnsi(*SourceWideString))
378   Если (SourceWideString.Len() > 0)
380     Вызывает DestAnsiString.AddUninitialized(SourceWideString.Len() + 1)
381     Вызывает FPlatformString::Convert(DestAnsiString.GetData(), DestAnsiString.Num(), *SourceWideString, SourceWideString.Len() + 1)
384   Возвращает true
387 Возвращает false
```

<a id="sym-1200730"></a>

## TextFilterUtils::NameStrincmp

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 390 · function

```
int32 TextFilterUtils::NameStrincmp(const FName & Name,const FString & WideOther,const TArray<ANSICHAR> & AnsiOther,int32 Length)
```

AST · строки 390–406

```
392 Объявляет — TextFilterUtils::FNameBufferWithNumber NameBuffer(Name);
393 Если (NameBuffer.IsWide())
395   Возвращает FCStringWide::Strnicmp(NameBuffer.GetWideNamePtr(), *WideOther, Length)
397 Иначе
397   Если (AnsiOther.Num() > 1)
399     Возвращает FCStringAnsi::Strnicmp(NameBuffer.GetAnsiNamePtr(), AnsiOther.GetData(), Length)
401   Иначе
404     Возвращает -1
```

<a id="sym-1200731"></a>

## TextFilterUtils::TestBasicStringExpression

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 408 · function

```
bool TextFilterUtils::TestBasicStringExpression(const FTextFilterString & InValue1,const FTextFilterString & InValue2,const ETextFilterTextComparisonMode InTextComparisonMode)
```

Возвращает результат InValue1.CompareText с аргументами InValue2, InTextComparisonMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает InValue1.CompareText(InValue2, InTextComparisonMode)
```

<a id="sym-1200732"></a>

## TextFilterUtils::TestComplexExpression

Source/Runtime/Core/Private/Misc/TextFilterUtils.cpp, строка 413 · function

```
bool TextFilterUtils::TestComplexExpression(const FTextFilterString & InValue1,const FTextFilterString & InValue2,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode)
```

AST · строки 413–428

```
415 Если (InValue1.CanCompareNumeric(InValue2))
417   Возвращает InValue1.CompareNumeric(InValue2, InComparisonOperation)
421 Если (InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual)
423   Объявляет — const bool bIsMatch = InValue1.CompareText(InValue2, InTextComparisonMode);
424   Возвращает (InComparisonOperation == ETextFilterComparisonOperation::Equal) ? bIsMatch : !bIsMatch
427 Возвращает false
```

<a id="sym-1200733"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTimeGuard,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1200734"></a>

## FTimeGuard::SetEnabled

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 17 · function

```
void FTimeGuard::SetEnabled(bool InEnable)
```

Выполняет присваивание bEnabled из InEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в bEnabled значение InEnable
```

<a id="sym-1200735"></a>

## FTimeGuard::SetFrameTimeThresholdMS

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 22 · function

```
void FTimeGuard::SetFrameTimeThresholdMS(float InTimeMS)
```

Выполняет присваивание FrameTimeThresholdMS из InTimeMS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в FrameTimeThresholdMS значение InTimeMS
```

<a id="sym-1200736"></a>

## FTimeGuard::ClearData

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 27 · function

```
void FTimeGuard::ClearData()
```

AST · строки 27–31

```
29 Объявляет — FScopeLock Lock(&ReportMutex);
30 Вызывает HitchData.Empty()
```

<a id="sym-1200737"></a>

## FTimeGuard::GetData

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 33 · function

```
void FTimeGuard::GetData(TMap<const TCHAR *,FGuardInfo,FDefaultSetAllocator,TStringPointerMapKeyFuncs_DEPRECATED<const TCHAR *,FGuardInfo>> & Dest)
```

AST · строки 33–37

```
35 Объявляет — FScopeLock Lock(&ReportMutex);
36 Записывает в Dest значение HitchData
```

<a id="sym-1200738"></a>

## FTimeGuard::ReportHitch

Source/Runtime/Core/Private/Misc/TimeGuard.cpp, строка 39 · function

```
void FTimeGuard::ReportHitch(const TCHAR * VolatileInName,const float TimeMS,bool VolatileName)
```

AST · строки 39–75

```
41 Объявляет — FScopeLock lock(&ReportMutex);
43 Объявляет — const TCHAR* InName = VolatileInName;
44 Если ( VolatileName )
46   Объявляет — const TCHAR** CachedName = VolatileNames.Find(VolatileInName);
47   Если ( CachedName == nullptr )
49     Объявляет — int32 StringLength = FCString::Strlen(VolatileInName) + 1;
50     Объявляет — TCHAR *NewString = new TCHAR[StringLength];
51     Вызывает FCString::Strcpy(NewString, StringLength, VolatileInName)
52     Вызывает VolatileNames.Add(NewString)
53     Записывает в InName значение NewString
55   Иначе
57     Записывает в InName значение *CachedName
61 Объявляет — FGuardInfo& Data = HitchData.FindOrAdd(InName);
63 Если (Data.Count == 0)
65   Записывает в Data.FirstTime значение FDateTime::UtcNow()
68 Операция — Data.Count++
69 Обновляет Data.Total операцией += с TimeMS
70 Записывает в Data.Min значение FMath::Min(Data.Min, TimeMS)
71 Записывает в Data.Max значение FMath::Max(Data.Max, TimeMS)
72 Записывает в Data.LastTime значение FDateTime::UtcNow()
74 Вызывает UE_LOGF(LogTimeGuard, Warning, "Detected Hitch of %0.2fms in %ls", TimeMS, InName)
```

<a id="sym-1200739"></a>

## FTimecode::UseDropFormatTimecodeByDefaultWhenSupported

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 22 · function

```
bool FTimecode::UseDropFormatTimecodeByDefaultWhenSupported()
```

Возвращает результат CVarUseDropFormatTimecodeByDefaultWhenSupported.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает CVarUseDropFormatTimecodeByDefaultWhenSupported.GetValueOnAnyThread()
```

<a id="sym-1200740"></a>

## UE::Core::Private::FTimecodeParser::FTimecodeParser

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 56 · function

```
UE::Core::Private::FTimecodeParser::FTimecodeParser()
```

AST · строки 56–66

```
57 Инициализирует — : AllSeparators({ TEXT(':'), TEXT(';'), TEXT('.') }) , SubFrameSeparators({TEXT('.')}) , DropFrameSeparators({ TEXT(';'), TEXT('.') })
62 Вызывает ValueSeparators.Add(&AllSeparators)
63 Вызывает ValueSeparators.Add(&AllSeparators)
64 Вызывает ValueSeparators.Add(&AllSeparators)
65 Вызывает ValueSeparators.Add(&SubFrameSeparators)
```

<a id="sym-1200741"></a>

## UE::Core::Private::FTimecodeParser::Evaluate

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 68 · function

```
TOptional<FTimecode> UE::Core::Private::FTimecodeParser::Evaluate(const FStringView InString) const
```

AST · строки 68–202

```
70 Объявляет — TArray<TCHAR, TInlineAllocator<64>> Buffer;
71 Объявляет — constexpr int32 MaxNumberOfValues = 5;
72 Объявляет — constexpr int32 MinNumberOfValues = 4;
73 Объявляет — TArray<double, TInlineAllocator<MaxNumberOfValues>> Values;
74 Объявляет — TArray<int32, TInlineAllocator<MaxNumberOfValues>> Signs;
77 Объявляет — constexpr int32 FrameSeparatorPosition = 2;
78 Объявляет — constexpr int32 SubFrameSeparatorPosition = 3;
80 Объявляет — bool bDropFrameFormat = false;
81 Объявляет — bool bDropFrameSeparatorEncountered = false;
83 Объявляет — auto TryPushValue = [&Buffer, &Values, &Signs]() -> bool { Buffer.Push(TEXT('\0')); // Validation if (!FCString::IsNumeric(Buffer.GetData())) { return false; } // Keep track of sign independently of values because Atoi can't represent -0;
				Signs.Push(Buffer[0] == TEXT('-') ? -1 : 1);

				if (Values.Num() >= MinNumberOfValues)
				{
					// Sub-frame fraction is parsed as a positive-only decimal fraction.
					// It will be made negative only if there is no other way to preserve the sign (i.e all other values are zero).
					Buffer.RemoveAll([](TCHAR InChar) { return InChar == TEXT('-') || InChar == TEXT('+'); });
					Buffer.Insert(TEXT('.'), 0); Values.Push(FCString::Atof(Buffer.GetData())); } else { // hours, minutes, seconds and frames are integers Values.Push(FCString::Atoi(Buffer.GetData())); } Buffer.Reset(); return true; };
115 Перебор — for (const TCHAR Char : InString)
117   Если (AllSeparators.Contains(Char))
119     Объявляет — const uint32 SeparatorPosition = Values.Num();
122     Если (!ValueSeparators.IsValidIndex(SeparatorPosition) || !ValueSeparators[SeparatorPosition]->Contains(Char))
125       Возвращает {}
128     Если (Buffer.IsEmpty() || !TryPushValue())
131       Возвращает {}
136     Если (DropFrameSeparators.Contains(Char) && SeparatorPosition < SubFrameSeparatorPosition)
138       Записывает в bDropFrameSeparatorEncountered значение true
141       Если (SeparatorPosition == FrameSeparatorPosition)
143         Записывает в bDropFrameFormat значение true
147   Иначе
147     Если (!FChar::IsWhitespace(Char))
149       Вызывает Buffer.Push(Char)
154 Если (bDropFrameSeparatorEncountered && !bDropFrameFormat)
156   Возвращает {}
160 Если (Buffer.IsEmpty() || !TryPushValue())
162   Возвращает {}
166 Если (Values.Num() < MinNumberOfValues || Values.Num() > MaxNumberOfValues)
168   Возвращает {}
172 Если (Signs.Contains(-1))
175   Объявляет — const bool bFoundNegative = Values.ContainsByPredicate([](double InValue) { return InValue < 0.0; });
178   Если (!bFoundNegative)
180     Если (double* FirstNonZeroValue = Values.FindByPredicate([](double InValue) { return InValue > 0.0; }))
182       Записывает в *FirstNonZeroValue значение -*FirstNonZeroValue
187 Объявляет — FTimecode TC;
188 Записывает в TC.Hours значение static_cast<int32>(Values[0])
189 Записывает в TC.Minutes значение static_cast<int32>(Values[1])
190 Записывает в TC.Seconds значение static_cast<int32>(Values[2])
191 Записывает в TC.Frames значение static_cast<int32>(Values[3])
193 Если (Values.IsValidIndex(4))
196   Записывает в TC.Subframe значение FMath::Clamp(static_cast<float>(Values[4]), -1.0f, 1.0f)
199 Записывает в TC.bDropFrameFormat значение bDropFrameFormat
201 Возвращает TC
```

<a id="sym-1200742"></a>

## UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500102

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 84 · function

```
bool UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500102()
```

Лямбда AST · строки 84–112

```
83 Захват лямбды — [&Buffer, &Values, &Signs]
85 Вызывает Buffer.Push(TEXT('\0'))
88 Если (!FCString::IsNumeric(Buffer.GetData()))
90   Возвращает false
94 Вызывает Signs.Push(Buffer[0] == TEXT('-') ? -1 : 1)
96 Если (Values.Num() >= MinNumberOfValues)
100   Вызывает Buffer.RemoveAll([](TCHAR InChar) { return InChar == TEXT('-') || InChar == TEXT('+'); })
101   Вызывает Buffer.Insert(TEXT('.'), 0)
102   Вызывает Values.Push(FCString::Atof(Buffer.GetData()))
104 Иначе
107   Вызывает Values.Push(FCString::Atoi(Buffer.GetData()))
110 Вызывает Buffer.Reset()
111 Возвращает true
```

<a id="sym-1200743"></a>

## UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500102::__anon5c7e70500202

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 100 · function

```
UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500102::__anon5c7e70500202(TCHAR InChar)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает InChar == TEXT('-') || InChar == TEXT('+')
```

<a id="sym-1200744"></a>

## UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500302

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 175 · function

```
UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500302(double InValue)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает InValue < 0.0
```

<a id="sym-1200745"></a>

## UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500402

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 180 · function

```
UE::Core::Private::FTimecodeParser::Evaluate::__anon5c7e70500402(double InValue)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Возвращает InValue > 0.0
```

<a id="sym-1200746"></a>

## UE::Core::Private::FTimecodeParser::Get

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 204 · function

```
FTimecodeParser & UE::Core::Private::FTimecodeParser::Get()
```

Границы Ctags · строки 204–208

```
206 Объявляет — static FTimecodeParser StaticTimecodeParser;
207 Возвращает StaticTimecodeParser
```

<a id="sym-1200747"></a>

## FTimecode::ParseTimecode

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 212 · function

```
TOptional<FTimecode> FTimecode::ParseTimecode(const FStringView InTimecodeString)
```

AST · строки 212–217

```
214 Объявляет — using namespace UE::Core::Private;
215 Объявляет — FTimecodeParser& StaticTimecodeParser = FTimecodeParser::Get();
216 Возвращает StaticTimecodeParser.Evaluate(InTimecodeString)
```

<a id="sym-1200748"></a>

## FTimecode::ToString

Source/Runtime/Core/Private/Misc/Timecode.cpp, строка 220 · function

```
FString FTimecode::ToString(bool bForceSignDisplay,bool bDisplaySubframe) const
```

AST · строки 220–270

```
222 Объявляет — bool bHasNegativeComponent = Hours < 0 || Minutes < 0 || Seconds < 0 || Frames < 0;
224 Объявляет — const TCHAR* NegativeSign = TEXT("- ");
225 Объявляет — const TCHAR* PositiveSign = TEXT("+ ");
226 Объявляет — const TCHAR* SignText = TEXT("");
228 Если (bHasNegativeComponent)
230   Записывает в SignText значение NegativeSign
232 Иначе
232   Если (bForceSignDisplay)
234     Записывает в SignText значение PositiveSign
239 Объявляет — TStringBuilder<64> Builder;
240 Если (bDropFrameFormat)
242   Вызывает Builder.Appendf(TEXT("%s%02d:%02d:%02d;%02d"), SignText, FMath::Abs(Hours), FMath::Abs(Minutes), FMath::Abs(Seconds), FMath::Abs(Frames))
244 Иначе
246   Вызывает Builder.Appendf(TEXT("%s%02d:%02d:%02d:%02d"), SignText, FMath::Abs(Hours), FMath::Abs(Minutes), FMath::Abs(Seconds), FMath::Abs(Frames))
249 Выбор ветви — switch (CVarForceStringifyTimecodeSubframes.GetValueOnAnyThread())
251   Ветка 1
252     Записывает в bDisplaySubframe значение true
253     Выходит из ближайшего цикла или switch — break;
255   Ветка 2
256     Записывает в bDisplaySubframe значение false
257     Выходит из ближайшего цикла или switch — break;
259   Ветка default
260     Выходит из ближайшего цикла или switch — break;
263 Если (bDisplaySubframe)
265   Объявляет — int32 ClampedSubframe = static_cast<int32>(FMath::Clamp(100 * Subframe, 0, 99));
266   Вызывает Builder.Appendf(TEXT(".%02d"), ClampedSubframe)
269 Возвращает FString(Builder)
```

<a id="sym-1200749"></a>

## FTimespan::ExportTextItem

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 17 · function

```
bool FTimespan::ExportTextItem(FString & ValueStr,FTimespan const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 17–22

```
19 Обновляет ValueStr операцией += с ToString(TEXT("%D.%h:%m:%s.%n"))
21 Возвращает true
```

<a id="sym-1200750"></a>

## FTimespan::ImportTextItem

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 25 · function

```
bool FTimespan::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 25–42

```
27 Объявляет — const int32 ExportTimespanLen = 27;
29 Если (FPlatformString::Strlen(Buffer) < ExportTimespanLen)
31   Возвращает false
34 Если (!Parse(FString(Buffer).Left(ExportTimespanLen), *this))
36   Возвращает false
39 Обновляет Buffer операцией += с ExportTimespanLen
41 Возвращает true
```

<a id="sym-1200751"></a>

## FTimespan::Serialize

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 45 · function

```
bool FTimespan::Serialize(FArchive & Ar)
```

AST · строки 45–50

```
47 Операция — Ar << *this
49 Возвращает true
```

<a id="sym-1200752"></a>

## FTimespan::NetSerialize

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 53 · function

```
bool FTimespan::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 53–58

```
55 Операция — Ar << *this
56 Записывает в bOutSuccess значение true
57 Возвращает true
```

<a id="sym-1200753"></a>

## FTimespan::ToString

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 61 · function

```
FString FTimespan::ToString() const
```

AST · строки 61–69

```
63 Если (GetDays() == 0)
65   Возвращает ToString(TEXT("%h:%m:%s.%f"))
68 Возвращает ToString(TEXT("%d.%h:%m:%s.%f"))
```

<a id="sym-1200754"></a>

## FTimespan::ToString

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 72 · function

```
FString FTimespan::ToString(const TCHAR * Format) const
```

AST · строки 72–106

```
74 Объявляет — FString Result;
76 Обновляет Result операцией += с (Ticks < 0) ? TCHAR('-') : TCHAR('+')
78 Цикл с условием — while (*Format != TCHAR('\0'))
80   Если ((*Format == TCHAR('%')) && (*++Format != TCHAR('\0')))
82     Выбор ветви — switch (*Format)
84       Ветка TCHAR('d')
84         Обновляет Result операцией += с FString::Printf(TEXT("%i"), FMath::Abs(GetDays()))
84         Выходит из ближайшего цикла или switch — break;
85       Ветка TCHAR('D')
85         Обновляет Result операцией += с FString::Printf(TEXT("%08i"), FMath::Abs(GetDays()))
85         Выходит из ближайшего цикла или switch — break;
86       Ветка TCHAR('h')
86         Обновляет Result операцией += с FString::Printf(TEXT("%02i"), FMath::Abs(GetHours()))
86         Выходит из ближайшего цикла или switch — break;
87       Ветка TCHAR('m')
87         Обновляет Result операцией += с FString::Printf(TEXT("%02i"), FMath::Abs(GetMinutes()))
87         Выходит из ближайшего цикла или switch — break;
88       Ветка TCHAR('s')
88         Обновляет Result операцией += с FString::Printf(TEXT("%02i"), FMath::Abs(GetSeconds()))
88         Выходит из ближайшего цикла или switch — break;
89       Ветка TCHAR('f')
89         Обновляет Result операцией += с FString::Printf(TEXT("%03i"), FMath::Abs(GetFractionMilli()))
89         Выходит из ближайшего цикла или switch — break;
90       Ветка TCHAR('u')
90         Обновляет Result операцией += с FString::Printf(TEXT("%06i"), FMath::Abs(GetFractionMicro()))
90         Выходит из ближайшего цикла или switch — break;
91       Ветка TCHAR('t')
91         Обновляет Result операцией += с FString::Printf(TEXT("%07i"), FMath::Abs(GetFractionTicks()))
91         Выходит из ближайшего цикла или switch — break;
92       Ветка TCHAR('n')
92         Обновляет Result операцией += с FString::Printf(TEXT("%09i"), FMath::Abs(GetFractionNano()))
92         Выходит из ближайшего цикла или switch — break;
93       Ветка default
94         Обновляет Result операцией += с *Format
97   Иначе
99     Обновляет Result операцией += с *Format
102   Операция — ++Format
105 Возвращает Result
```

<a id="sym-1200755"></a>

## FTimespan::Parse

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 112 · function

```
bool FTimespan::Parse(const FString & TimespanString,FTimespan & OutTimespan)
```

AST · строки 112–192

```
117 Объявляет — const bool HasFractional = TimespanString.Contains(TEXT(".")) || TimespanString.Contains(TEXT(","));
118 Объявляет — FString TokenString = TimespanString;
119 Вызывает TokenString.ReplaceInline(TEXT("."), TEXT(":"))
120 Вызывает TokenString.ReplaceInline(TEXT(","), TEXT(":"))
122 Объявляет — const bool Negative = TokenString.StartsWith(TEXT("-"));
123 Вызывает TokenString.ReplaceInline(TEXT("-"), TEXT(":"))
124 Вызывает TokenString.ReplaceInline(TEXT("+"), TEXT(":"))
126 Объявляет — TArray<FString> Tokens;
127 Вызывает TokenString.ParseIntoArray(Tokens, TEXT(":"), true)
129 Если (!HasFractional)
131   Вызывает Tokens.AddDefaulted()
135 Перебор — for (const FString& Token : Tokens)
137   Если (!Token.IsEmpty() && !Token.IsNumeric())
139     Возвращает false
144 Если (Tokens.Num() < 5)
146   Вызывает Tokens.InsertDefaulted(0, 5 - Tokens.Num())
148 Иначе
148   Если (Tokens.Num() > 5)
150     Возвращает false
154 Если (HasFractional)
156   Объявляет — const int32 FractionalLen = Tokens[4].Len();
158   Если (FractionalLen > 9)
160     Вызывает Tokens[4].LeftInline(9, EAllowShrinking::No)
162   Иначе
162     Если (FractionalLen < 9)
164       Обновляет Tokens[4] операцией += с FString("000000000").Left(9 - FractionalLen)
168 Объявляет — const int32 Days = FCString::Atoi(*Tokens[0]);
169 Объявляет — const int32 Hours = FCString::Atoi(*Tokens[1]);
170 Объявляет — const int32 Minutes = FCString::Atoi(*Tokens[2]);
171 Объявляет — const int32 Seconds = FCString::Atoi(*Tokens[3]);
172 Объявляет — const int32 FractionNano = FCString::Atoi(*Tokens[4]);
174 Если ((Days > (ETimespan::MaxTicks / ETimespan::TicksPerDay) - 1))
176   Возвращает false
179 Если ((Hours > 23) || (Minutes > 59) || (Seconds > 59) || (FractionNano > 999999999))
181   Возвращает false
184 Вызывает OutTimespan.Assign(Days, Hours, Minutes, Seconds, FractionNano)
186 Если (Negative)
188   Обновляет OutTimespan.Ticks операцией *= с -1
191 Возвращает true
```

<a id="sym-1200756"></a>

## operator <<

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 198 · function

```
FArchive & operator <<(FArchive & Ar,FTimespan & Timespan)
```

Границы Ctags · строки 198–201

```
200 Возвращает Ar << Timespan.Ticks
```

<a id="sym-1200757"></a>

## GetTypeHash

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 204 · function

```
uint32 GetTypeHash(const FTimespan & Timespan)
```

Возвращает результат GetTypeHash с аргументами Timespan.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает GetTypeHash(Timespan.Ticks)
```

<a id="sym-1200758"></a>

## FTimespan::Assign

Source/Runtime/Core/Private/Misc/Timespan.cpp, строка 213 · function

```
void FTimespan::Assign(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 FractionNano)
```

AST · строки 213–226

```
215 Объявляет — int64 TotalTicks = 0;
217 Обновляет TotalTicks операцией += с Days * ETimespan::TicksPerDay
218 Обновляет TotalTicks операцией += с Hours * ETimespan::TicksPerHour
219 Обновляет TotalTicks операцией += с Minutes * ETimespan::TicksPerMinute
220 Обновляет TotalTicks операцией += с Seconds * ETimespan::TicksPerSecond
221 Обновляет TotalTicks операцией += с FractionNano / ETimespan::NanosecondsPerTick
223 Вызывает check((TotalTicks >= ETimespan::MinTicks) && (TotalTicks <= ETimespan::MaxTicks))
225 Записывает в Ticks значение TotalTicks
```

<a id="sym-1200759"></a>

## FTrackedActivityManager::Get

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 14 · function

```
FTrackedActivityManager & FTrackedActivityManager::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FTrackedActivityManager Manager;
17 Возвращает Manager
```

<a id="sym-1200760"></a>

## FTrackedActivityManager::Create

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 46 · function

```
FActivity * FTrackedActivityManager::Create(const TCHAR * Name,const TCHAR * Status,ELight Light,EType Type,int32 SortValue)
```

AST · строки 46–59

```
48 Объявляет — FActivity* Activity = new FActivity();
49 Записывает в Activity->Name значение Name
50 Записывает в Activity->Type значение Type
51 Записывает в Activity->SortValue значение SortValue
52 Вызывает Activity->Stack.Add({ Status, Light, false })
54 Объявляет — UE::TScopeLock _(ActivitiesCs);
55 Записывает в Activity->Id значение IdCounter++
56 Вызывает Activities.Add(Activity)
57 Вызывает SendEvent(FTrackedActivity::EEvent::Added, *Activity)
58 Возвращает Activity
```

<a id="sym-1200761"></a>

## FTrackedActivityManager::Destroy

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 61 · function

```
void FTrackedActivityManager::Destroy(FActivity * Activity)
```

AST · строки 61–70

```
63 Вызывает check(Activity->Stack.Num() == 1)
65 Объявляет — UE::TScopeLock _(ActivitiesCs);
66 Вызывает Activities.Remove(Activity)
67 Вызывает SendEvent(FTrackedActivity::EEvent::Removed, *Activity)
69 Операция — delete Activity
```

<a id="sym-1200762"></a>

## FTrackedActivityManager::Push

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 72 · function

```
uint32 FTrackedActivityManager::Push(FActivity & Activity,const TCHAR * Status,bool bShowParent,ELight Light)
```

AST · строки 72–79

```
74 Объявляет — UE::TScopeLock _(ActivitiesCs);
75 Объявляет — uint32 Index = Activity.Stack.Num();
76 Вызывает Activity.Stack.Add({ Status, Light, bShowParent })
77 Вызывает SendEvent(FTrackedActivity::EEvent::Changed, Activity)
78 Возвращает Index
```

<a id="sym-1200763"></a>

## FTrackedActivityManager::Pop

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 81 · function

```
void FTrackedActivityManager::Pop(FActivity & Activity)
```

AST · строки 81–86

```
83 Объявляет — UE::TScopeLock _(ActivitiesCs);
84 Вызывает Activity.Stack.SetNum(Activity.Stack.Num() - 1)
85 Вызывает SendEvent(FTrackedActivity::EEvent::Changed, Activity)
```

<a id="sym-1200764"></a>

## FTrackedActivityManager::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 88 · function

```
void FTrackedActivityManager::Update(FActivity & Activity,const TCHAR * Status,uint32 Index)
```

AST · строки 88–94

```
90 Объявляет — UE::TScopeLock _(ActivitiesCs);
91 Объявляет — FTrackedActivityManager::FInfo& Info = Index == ~0u ? Activity.Stack.Last() : Activity.Stack[Index];
92 Записывает в Info.Status значение Status
93 Вызывает SendEvent(FTrackedActivity::EEvent::Changed, Activity)
```

<a id="sym-1200765"></a>

## FTrackedActivityManager::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 96 · function

```
void FTrackedActivityManager::Update(FActivity & Activity,const TCHAR * Status,ELight Light,uint32 Index)
```

AST · строки 96–103

```
98 Объявляет — UE::TScopeLock _(ActivitiesCs);
99 Объявляет — FTrackedActivityManager::FInfo& Info = Index == ~0u ? Activity.Stack.Last() : Activity.Stack[Index];
100 Записывает в Info.Status значение Status
101 Записывает в Info.Light значение Light
102 Вызывает SendEvent(FTrackedActivity::EEvent::Changed, Activity)
```

<a id="sym-1200766"></a>

## FTrackedActivityManager::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 105 · function

```
void FTrackedActivityManager::Update(FActivity & Activity,ELight Light,uint32 Index)
```

AST · строки 105–111

```
107 Объявляет — UE::TScopeLock _(ActivitiesCs);
108 Объявляет — FTrackedActivityManager::FInfo& Info = Index == ~0u ? Activity.Stack.Last() : Activity.Stack[Index];
109 Записывает в Info.Light значение Light
110 Вызывает SendEvent(FTrackedActivity::EEvent::Changed, Activity)
```

<a id="sym-1200767"></a>

## FTrackedActivityManager::GetInfo

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 113 · function

```
FTrackedActivity::FInfo FTrackedActivityManager::GetInfo(const FActivity & Activity,uint32 MaxDepth,TStringBuilder<256> & Temp)
```

AST · строки 113–139

```
115 Объявляет — uint32 StackIndex = FMath::Min<uint32>(Activity.Stack.Num(), MaxDepth) - 1;
116 Объявляет — auto& Info = Activity.Stack[StackIndex];
118 Объявляет — const TCHAR* Status = *Info.Status;
119 Объявляет — ELight Light = Info.Light;
121 Если (Info.bShowParent)
123   Вызывает Temp.Append(Activity.Stack[StackIndex - 1].Status)
124   Вызывает Temp.Append(Status)
125   Записывает в Status значение *Temp
128 Цикл с условием — while (Light == ELight::Inherit)
130   Если (StackIndex == 0)
132     Записывает в Light значение ELight::None
133     Выходит из ближайшего цикла или switch — break;
135   Записывает в Light значение Activity.Stack[--StackIndex].Light
138 Возвращает { *Activity.Name, Status, Light, Activity.Type, Activity.SortValue, Activity.Id }
```

<a id="sym-1200768"></a>

## FTrackedActivityManager::TraverseActivities

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 141 · function

```
void FTrackedActivityManager::TraverseActivities(const TFunction<void (const FTrackedActivity::FInfo & Info)> & Func)
```

AST · строки 141–150

```
143 Объявляет — UE::TScopeLock _(ActivitiesCs);
145 Перебор — for (auto A : Activities)
147   Объявляет — TStringBuilder<256> Temp;
148   Вызывает Func(GetInfo(*A, ~0u, Temp))
```

<a id="sym-1200769"></a>

## FTrackedActivityManager::RegisterEventListener

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 152 · function

```
void FTrackedActivityManager::RegisterEventListener(TUniqueFunction<void (FTrackedActivity::EEvent Event,const FTrackedActivity::FInfo & Info)> && Func,uint32 MaxDepth)
```

AST · строки 152–159

```
154 Вызывает checkf(!EventFunc, TEXT("TrackedActivity system is only supporting one event listener at the time. Please add support"))
155 Объявляет — UE::TScopeLock _(ActivitiesCs);
157 Записывает в EventFunc значение MoveTemp(Func)
158 Записывает в EventFuncMaxDepth значение MaxDepth
```

<a id="sym-1200770"></a>

## FTrackedActivityManager::UnregisterEventListener

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 161 · function

```
void FTrackedActivityManager::UnregisterEventListener()
```

AST · строки 161–167

```
163 Вызывает checkf(EventFunc, TEXT("TrackedActivity system is not currently registered"))
164 Объявляет — UE::TScopeLock _(ActivitiesCs);
166 Записывает в EventFunc значение {}
```

<a id="sym-1200771"></a>

## FTrackedActivityManager::SendEvent

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 169 · function

```
void FTrackedActivityManager::SendEvent(FTrackedActivity::EEvent Event,FActivity & Activity)
```

AST с фрагментами · строки 169–182

```
171 Если (!EventFunc)
172   Завершает вызов без значения
173 Объявляет — TStringBuilder<256> Temp;
174 Объявляет — FTrackedActivity::FInfo ActivityInfo{GetInfo(Activity, EventFuncMaxDepth, Temp)};
178 Операция — UE_AUTORTFM_OPEN { EventFunc(Event, ActivityInfo); }
```

<a id="sym-1200772"></a>

## FTrackedActivity::FTrackedActivity

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 186 · function

```
FTrackedActivity::FTrackedActivity(const TCHAR * Name,const TCHAR * Status,ELight Light,EType Type,int32 SortValue)
```

AST · строки 186–189

```
188 Записывает в Internal значение FTrackedActivityManager::Get().Create(Name, Status, Light, Type, SortValue)
```

<a id="sym-1200773"></a>

## FTrackedActivity::~FTrackedActivity

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 191 · function

```
FTrackedActivity::~FTrackedActivity()
```

AST · строки 191–194

```
193 Вызывает FTrackedActivityManager::Get().Destroy((FTrackedActivityManager::FActivity*)Internal)
```

<a id="sym-1200774"></a>

## FTrackedActivity::Push

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 196 · function

```
uint32 FTrackedActivity::Push(const TCHAR * Status,bool bShowParent,ELight Light)
```

AST · строки 196–199

```
198 Возвращает FTrackedActivityManager::Get().Push(*(FTrackedActivityManager::FActivity*)Internal, Status, bShowParent, Light)
```

<a id="sym-1200775"></a>

## FTrackedActivity::Pop

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 201 · function

```
void FTrackedActivity::Pop()
```

AST · строки 201–204

```
203 Вызывает FTrackedActivityManager::Get().Pop(*(FTrackedActivityManager::FActivity*)Internal)
```

<a id="sym-1200776"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 206 · function

```
void FTrackedActivity::Update(const TCHAR * Status,uint32 Index)
```

AST · строки 206–209

```
208 Вызывает FTrackedActivityManager::Get().Update(*(FTrackedActivityManager::FActivity*)Internal, Status, Index)
```

<a id="sym-1200777"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 211 · function

```
void FTrackedActivity::Update(const TCHAR * Status,ELight Light,uint32 Index)
```

AST · строки 211–214

```
213 Вызывает FTrackedActivityManager::Get().Update(*(FTrackedActivityManager::FActivity*)Internal, Status, Light, Index)
```

<a id="sym-1200778"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 216 · function

```
void FTrackedActivity::Update(ELight Light,uint32 Index)
```

AST · строки 216–219

```
218 Вызывает FTrackedActivityManager::Get().Update(*(FTrackedActivityManager::FActivity*)Internal, Light, Index)
```

<a id="sym-1200779"></a>

## FTrackedActivity::GetEngineActivity

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 221 · function

```
FTrackedActivity & FTrackedActivity::GetEngineActivity()
```

Границы Ctags · строки 221–225

```
223 Объявляет — static TSharedPtr<FTrackedActivity> A(MakeShared<FTrackedActivity>(TEXT("Status"), TEXT("Unknown"), ELight::None, EType::Activity, 0));
224 Возвращает *A
```

<a id="sym-1200780"></a>

## FTrackedActivity::GetIOActivity

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 227 · function

```
FTrackedActivity & FTrackedActivity::GetIOActivity()
```

Границы Ctags · строки 227–231

```
229 Объявляет — static TSharedPtr<FTrackedActivity> A(MakeShared<FTrackedActivity>(TEXT("I/O"), TEXT("Idle"), ELight::None, EType::Activity, 1));
230 Возвращает *A
```

<a id="sym-1200781"></a>

## FTrackedActivity::RegisterEventListener

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 233 · function

```
void FTrackedActivity::RegisterEventListener(TUniqueFunction<void (EEvent Event,const FInfo & Info)> && Func,uint32 MaxDepth)
```

AST · строки 233–236

```
235 Вызывает FTrackedActivityManager::Get().RegisterEventListener(MoveTemp(Func), MaxDepth)
```

<a id="sym-1200782"></a>

## FTrackedActivity::UnregisterEventListener

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 238 · function

```
void FTrackedActivity::UnregisterEventListener()
```

AST · строки 238–241

```
240 Вызывает FTrackedActivityManager::Get().UnregisterEventListener()
```

<a id="sym-1200783"></a>

## FTrackedActivity::TraverseActivities

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 243 · function

```
void FTrackedActivity::TraverseActivities(const TFunction<void (const FInfo & Info)> & Func)
```

AST · строки 243–246

```
245 Вызывает FTrackedActivityManager::Get().TraverseActivities(Func)
```

<a id="sym-1200784"></a>

## FTrackedActivityScope::FTrackedActivityScope

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 248 · function

```
FTrackedActivityScope::FTrackedActivityScope(FTrackedActivity & A,const TCHAR * Status,bool bShowParent,FTrackedActivity::ELight Light)
```

AST · строки 248–252

```
249 Инициализирует — : Activity(A)
251 Вызывает Activity.Push(Status, bShowParent, Light)
```

<a id="sym-1200785"></a>

## FTrackedActivityScope::~FTrackedActivityScope

Source/Runtime/Core/Private/Misc/TrackedActivity.cpp, строка 253 · function

```
FTrackedActivityScope::~FTrackedActivityScope()
```

Передаёт управление Activity.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Activity.Pop()
```

<a id="sym-1200786"></a>

## TransformUtilities::GetRoundedTransformCRC32

Source/Runtime/Core/Private/Misc/TransformUtilities.cpp, строка 9 · function

```
uint32 TransformUtilities::GetRoundedTransformCRC32(const FTransform & InTransform)
```

AST · строки 9–25

```
11 Объявляет — FVector Location(InTransform.GetLocation());
13 Объявляет — FIntVector IntLocation(FMath::RoundToInt32(Location.X), FMath::RoundToInt32(Location.Y), FMath::RoundToInt32(Location.Z));
14 Объявляет — uint32 CRC = FCrc::TypeCrc32(IntLocation);
16 Объявляет — FRotator Rotator(InTransform.Rotator().GetDenormalized());
17 Объявляет — const int32 MAX_DEGREES = 360;
18 Объявляет — FIntVector IntRotation(FMath::RoundToInt32(Rotator.Pitch) % MAX_DEGREES, FMath::RoundToInt32(Rotator.Yaw) % MAX_DEGREES, FMath::RoundToInt32(Rotator.Roll) % MAX_DEGREES);
19 Записывает в CRC значение FCrc::TypeCrc32(IntRotation, CRC)
21 Объявляет — const float SCALE_FACTOR = 100;
22 Объявляет — FVector Scale(InTransform.GetScale3D());
23 Объявляет — FIntVector IntScale(FMath::RoundToInt32(Scale.X * SCALE_FACTOR), FMath::RoundToInt32(Scale.Y * SCALE_FACTOR), FMath::RoundToInt32(Scale.Z * SCALE_FACTOR));
24 Возвращает FCrc::TypeCrc32(IntScale, CRC)
```

<a id="sym-1200787"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUProjectInfo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1200788"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogUProjectInfo)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1200789"></a>

## FUProjectDictionary::FUProjectDictionary

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 12 · function

```
FUProjectDictionary::FUProjectDictionary(const FString & InRootDir)
```

AST · строки 12–16

```
14 Записывает в RootDir значение InRootDir
15 Вызывает Refresh()
```

<a id="sym-1200790"></a>

## FUProjectDictionary::Refresh

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 18 · function

```
void FUProjectDictionary::Refresh()
```

AST · строки 18–81

```
20 Вызывает ProjectRootDirs.Reset()
21 Вызывает ShortProjectNameDictionary.Reset()
24 Объявляет — TArray<FString> ProjectDirsFiles;
25 Вызывает IFileManager::Get().FindFiles(ProjectDirsFiles, *(RootDir / FString("*.uprojectdirs")), true, false)
28 Объявляет — FString NormalizedRootDir = FPaths::ConvertRelativePathToFull(RootDir);
29 Вызывает FPaths::NormalizeDirectoryName(NormalizedRootDir)
30 Объявляет — FString NormalizedRootDirPrefix = NormalizedRootDir / TEXT("");
33 Перебор — for(const FString& ProjectDirsFile: ProjectDirsFiles)
35   Объявляет — TArray<FString> Lines;
36   Если (FFileHelper::LoadANSITextFileToStrings(*(RootDir / ProjectDirsFile), &IFileManager::Get(), Lines))
38     Перебор — for(const FString& Line: Lines)
40       Объявляет — FString Entry = Line.TrimStart();
41       Если (!Entry.IsEmpty() && !Entry.StartsWith(";"))
43         Объявляет — FString DirectoryName = FPaths::ConvertRelativePathToFull(RootDir, Entry);
44         Вызывает FPaths::NormalizeDirectoryName(DirectoryName)
45         Если (DirectoryName.StartsWith(NormalizedRootDirPrefix) || DirectoryName == NormalizedRootDir)
47           Вызывает ProjectRootDirs.AddUnique(DirectoryName)
49         Иначе
51           Вызывает UE_LOGF(LogUProjectInfo, Warning, "Project search path '%ls' is not under root directory, ignoring.", *Entry)
59 Перебор — for(const FString& ProjectRootDir: ProjectRootDirs)
62   Объявляет — TArray<FString> ProjectDirs;
63   Вызывает IFileManager::Get().FindFiles(ProjectDirs, *(ProjectRootDir / FString("*")), false, true)
66   Перебор — for(const FString& ProjectDir: ProjectDirs)
69     Объявляет — TArray<FString> ProjectFiles;
70     Вызывает IFileManager::Get().FindFiles(ProjectFiles, *(ProjectRootDir / ProjectDir / TEXT("*.uproject")), true, false)
73     Перебор — for(const FString& ProjectFile: ProjectFiles)
75       Объявляет — FString ShortName = FPaths::GetBaseFilename(ProjectFile);
76       Объявляет — FString FullProjectFile = ProjectRootDir / ProjectDir / ProjectFile;
77       Вызывает ShortProjectNameDictionary.Add(ShortName, FullProjectFile)
```

<a id="sym-1200791"></a>

## FUProjectDictionary::IsForeignProject

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 83 · function

```
bool FUProjectDictionary::IsForeignProject(const FString & InProjectFileName) const
```

AST · строки 83–105

```
85 Объявляет — FString ProjectFileName = FPaths::ConvertRelativePathToFull(InProjectFileName);
88 Цикл — for(TMap<FString, FString>::TConstIterator Iter(ShortProjectNameDictionary); Iter; ++Iter)
90   Если (Iter.Value() == ProjectFileName)
92     Возвращает false
97 Объявляет — FString ProjectRootDir = FPaths::GetPath(FPaths::GetPath(ProjectFileName));
98 Если (ProjectRootDirs.Contains(ProjectRootDir))
100   Возвращает false
104 Возвращает true
```

<a id="sym-1200792"></a>

## FUProjectDictionary::GetRelativeProjectPathForGame

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 107 · function

```
FString FUProjectDictionary::GetRelativeProjectPathForGame(const TCHAR * InGameName,const FString & BaseDir) const
```

AST · строки 107–117

```
109 Объявляет — const FString* ProjectFile = ShortProjectNameDictionary.Find(*(FString(InGameName).ToLower()));
110 Если (ProjectFile != NULL)
112   Объявляет — FString RelativePath = *ProjectFile;
113   Вызывает FPaths::MakePathRelativeTo(RelativePath, *BaseDir)
114   Возвращает RelativePath
116 Возвращает TEXT("")
```

<a id="sym-1200793"></a>

## FUProjectDictionary::GetProjectPathForGame

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 119 · function

```
FString FUProjectDictionary::GetProjectPathForGame(const TCHAR * InGameName) const
```

AST · строки 119–126

```
121 Если (const FString* ProjectFile = ShortProjectNameDictionary.Find(*(FString(InGameName).ToLower())))
123   Возвращает *ProjectFile
125 Возвращает {}
```

<a id="sym-1200794"></a>

## FUProjectDictionary::GetProjectPaths

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 128 · function

```
TArray<FString> FUProjectDictionary::GetProjectPaths() const
```

AST · строки 128–133

```
130 Объявляет — TArray<FString> Paths;
131 Вызывает ShortProjectNameDictionary.GenerateValueArray(Paths)
132 Возвращает Paths
```

<a id="sym-1200795"></a>

## FUProjectDictionary::GetDefault

Source/Runtime/Core/Private/Misc/UProjectInfo.cpp, строка 135 · function

```
FUProjectDictionary & FUProjectDictionary::GetDefault()
```

Границы Ctags · строки 135–153

```
137 Объявляет — static FUProjectDictionary DefaultDictionary(FPaths::RootDir());
139 Ветка препроцессора — #if !NO_LOGGING
140   Объявляет — static bool bHaveLoggedProjects = false;
141   Если (!bHaveLoggedProjects)
143     Вызывает UE_LOGF(LogUProjectInfo, Verbose, "Found projects:")
144     Цикл — for(TMap<FString, FString>::TConstIterator Iter(DefaultDictionary.ShortProjectNameDictionary); Iter; ++Iter)
146       Вызывает UE_LOGF(LogUProjectInfo, Verbose, "    %ls: \"%ls\"", *Iter.Key(), *Iter.Value())
148     Записывает в bHaveLoggedProjects значение true
152 Возвращает DefaultDictionary
```

<a id="sym-1200796"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 19 · function

```
UE::Core::FURLRequestFilter::FURLRequestFilter(const TCHAR * ConfigSectionRootName,const FString & ConfigFileName)
```

Передаёт управление UpdateConfig с аргументами ConfigSectionRootName, ConfigFileName. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает UpdateConfig(ConfigSectionRootName, ConfigFileName)
```

<a id="sym-1200797"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 24 · function

```
UE::Core::FURLRequestFilter::FURLRequestFilter(const FRequestMap & InAllowedRequests)
```

AST · строки 24–27

```
25 Инициализирует — : AllowedRequests(InAllowedRequests)
26 Пустое тело функции.
```

<a id="sym-1200798"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 29 · function

```
UE::Core::FURLRequestFilter::FURLRequestFilter(FRequestMap && InAllowedRequests)
```

AST · строки 29–32

```
30 Инициализирует — : AllowedRequests(MoveTemp(InAllowedRequests))
31 Пустое тело функции.
```

<a id="sym-1200799"></a>

## UE::Core::FURLRequestFilter::UpdateConfig

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 34 · function

```
void UE::Core::FURLRequestFilter::UpdateConfig(const TCHAR * ConfigSectionRootName,const FString & ConfigFileName)
```

AST · строки 34–85

```
36 Если (ConfigFileName.IsEmpty() || GConfig == nullptr)
38   Завершает вызов без значения
41 Вызывает AllowedRequests.Empty()
43 Объявляет — const FConfigFile* File = GConfig->FindConfigFile(ConfigFileName);
44 Если (File != nullptr)
46   Вызывает Algo::ForEach(*File, [this, ConfigSectionRootName](const FConfigFileMap::ElementType& Entry) { const FString& SectionName = Entry.Key; // Find config sections with the syntax [ConfigSectionRootName scheme] const int32 DelimiterIndex = UE::String::FindLastChar(SectionName, ' '); if (DelimiterIndex != INDEX_NONE) { FStringView RootName = SectionName; RootName.LeftInline(DelimiterIndex); RootName.TrimStartAndEndInline(); if (!RootName.Equals(ConfigSectionRootName, ESearchCase::CaseSensitive)) { return; } FStringView Scheme = SectionName; Scheme.RightChopInline(DelimiterIndex); Scheme.TrimStartAndEndInline(); TArray<FString> Domains; Entry.Value.MultiFind(TEXT("AllowedDomains"), Domains, true); #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) TArray<FString> DevDomains; Entry.Value.MultiFind(TEXT("DevAllowedDomains"), DevDomains, true); Domains.Append(DevDomains); #endif // Empty scheme or domain list is OK AllowedRequests.Emplace(FString(Scheme), MoveTemp(Domains)); } else if (SectionName.Equals(ConfigSectionRootName, ESearchCase::CaseSensitive)) { AllowedRequests.Emplace(FString(), TArray<FString>()); } })
```

<a id="sym-1200800"></a>

## UE::Core::FURLRequestFilter::UpdateConfig::__anon271a10480102

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 47 · function

```
UE::Core::FURLRequestFilter::UpdateConfig::__anon271a10480102(const FConfigFileMap::ElementType& Entry)
```

Лямбда AST · строки 47–83

```
46 Захват лямбды — [this, ConfigSectionRootName]
48 Объявляет — const FString& SectionName = Entry.Key;
51 Объявляет — const int32 DelimiterIndex = UE::String::FindLastChar(SectionName, ' ');
52 Если (DelimiterIndex != INDEX_NONE)
54   Объявляет — FStringView RootName = SectionName;
55   Вызывает RootName.LeftInline(DelimiterIndex)
56   Вызывает RootName.TrimStartAndEndInline()
58   Если (!RootName.Equals(ConfigSectionRootName, ESearchCase::CaseSensitive))
60     Завершает вызов без значения
63   Объявляет — FStringView Scheme = SectionName;
64   Вызывает Scheme.RightChopInline(DelimiterIndex)
65   Вызывает Scheme.TrimStartAndEndInline()
67   Объявляет — TArray<FString> Domains;
68   Вызывает Entry.Value.MultiFind(TEXT("AllowedDomains"), Domains, true)
70   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
71     Объявляет — TArray<FString> DevDomains;
72     Вызывает Entry.Value.MultiFind(TEXT("DevAllowedDomains"), DevDomains, true)
73     Вызывает Domains.Append(DevDomains)
77   Вызывает AllowedRequests.Emplace(FString(Scheme), MoveTemp(Domains))
79 Иначе
79   Если (SectionName.Equals(ConfigSectionRootName, ESearchCase::CaseSensitive))
81     Вызывает AllowedRequests.Emplace(FString(), TArray<FString>())
```

<a id="sym-1200801"></a>

## UE::Core::FURLRequestFilter::IsRequestAllowed

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 87 · function

```
bool UE::Core::FURLRequestFilter::IsRequestAllowed(FStringView InURL) const
```

AST · строки 87–166

```
89 Если (AllowedRequests.IsEmpty())
92   Возвращает true
95 Объявляет — FStringView Scheme;
96 Объявляет — FStringView Domain;
98 Объявляет — const FStringView Delimiter = TEXT("://");
99 Объявляет — const int32 FoundIndex = UE::String::FindFirst(InURL, Delimiter);
100 Если (FoundIndex != INDEX_NONE)
102   Записывает в Scheme значение InURL.Left(FoundIndex)
103   Записывает в Domain значение InURL.RightChop(FoundIndex + Delimiter.Len())
105 Иначе
107   Записывает в Domain значение InURL
113 Если (Domain.StartsWith('['))
115   Объявляет — const int32 DomainEnd = UE::String::FindFirstChar(Domain, ']');
116   Если (DomainEnd != INDEX_NONE)
118     Вызывает Domain.LeftInline(DomainEnd + 1)
121 Иначе
123   Объявляет — const int32 FoundDomainEndIndex = UE::String::FindFirstOfAnyChar(Domain, TEXTVIEW("/?:#"));
124   Если (FoundDomainEndIndex != INDEX_NONE)
126     Вызывает Domain.LeftInline(FoundDomainEndIndex)
131 Объявляет — const FRequestMap::ElementType* FoundScheme = Algo::FindByPredicate(AllowedRequests, [Scheme](const FRequestMap::ElementType& Item) { return !Item.Key.IsEmpty() && Scheme.Equals(Item.Key, ESearchCase::IgnoreCase); });
136 Если (FoundScheme == nullptr)
138   Вызывает UE_LOGF(LogCore, Log, "Scheme for URL %.*ls not allowed.", InURL.Len(), InURL.GetData())
139   Возвращает false
142 Если (FoundScheme->Value.IsEmpty())
145   Возвращает true
149 Объявляет — const bool bFoundDomain = Algo::AnyOf(FoundScheme->Value, [Domain](const FString& Entry) { if (UE::String::FindFirstChar(Entry, '.') == 0) { // Entry starts with a period, check the end of the domain to allow for subdomains return Domain.EndsWith(Entry, ESearchCase::IgnoreCase); } else { // Entry does not start with a period, match the whole domain. return !Entry.IsEmpty() && Domain.Equals(Entry, ESearchCase::IgnoreCase); } });
163 Вызывает UE_CLOGF(!bFoundDomain, LogCore, Log, "Domain for URL %.*ls not allowed.", InURL.Len(), InURL.GetData())
165 Возвращает bFoundDomain
```

<a id="sym-1200802"></a>

## UE::Core::FURLRequestFilter::IsRequestAllowed::__anon271a10480202

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 132 · function

```
UE::Core::FURLRequestFilter::IsRequestAllowed::__anon271a10480202(const FRequestMap::ElementType& Item)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [Scheme]
133 Возвращает !Item.Key.IsEmpty() && Scheme.Equals(Item.Key, ESearchCase::IgnoreCase)
```

<a id="sym-1200803"></a>

## UE::Core::FURLRequestFilter::IsRequestAllowed::__anon271a10480302

Source/Runtime/Core/Private/Misc/URLRequestFilter.cpp, строка 150 · function

```
UE::Core::FURLRequestFilter::IsRequestAllowed::__anon271a10480302(const FString& Entry)
```

Лямбда AST · строки 150–161

```
149 Захват лямбды — [Domain]
151 Если (UE::String::FindFirstChar(Entry, '.') == 0)
154   Возвращает Domain.EndsWith(Entry, ESearchCase::IgnoreCase)
156 Иначе
159   Возвращает !Entry.IsEmpty() && Domain.Equals(Entry, ESearchCase::IgnoreCase)
```

<a id="sym-1200804"></a>

## GrowableLogfV

Source/Runtime/Core/Private/Misc/VarargsHelper.h, строка 12 · function

```
bool GrowableLogfV(const TCHAR * Fmt,va_list Args,const SerializeFuncType & SerializeFunc)
```

AST · строки 12–50

```
15 Объявляет — constexpr int DefaultBufferSize = 512;
17 Объявляет — TCHAR StackBuffer[DefaultBufferSize];
18 Объявляет — TCHAR* Buffer = StackBuffer;
19 Объявляет — int32 BufferSize = DefaultBufferSize;
20 Объявляет — TCHAR* AllocatedBuffer = nullptr;
21 Объявляет — int32 Length = -1;
23 Цикл — for (;;)
25   Объявляет — va_list ArgsCopy;
26   Вызывает va_copy(ArgsCopy, Args)
27   Записывает в Length значение FCString::GetVarArgs(Buffer, BufferSize, Fmt, ArgsCopy)
28   Вызывает va_end(ArgsCopy)
30   Если (Length >= 0 && Length < BufferSize - 1)
32     Выходит из ближайшего цикла или switch — break;
37   Вызывает FMemory::SystemFree(AllocatedBuffer)
38   Обновляет BufferSize операцией *= с 2
39   Записывает в Buffer значение AllocatedBuffer = (TCHAR*) FMemory::SystemMalloc(BufferSize * sizeof(TCHAR))
40   Если (Buffer == nullptr)
42     Возвращает false
45 Записывает в Buffer[Length] значение TEXT('\0')
47 Вызывает SerializeFunc(Buffer)
48 Вызывает FMemory::SystemFree(AllocatedBuffer)
49 Возвращает true
```

<a id="sym-1200805"></a>

## FWildcardString::ContainsWildcards

Source/Runtime/Core/Private/Misc/WildcardString.cpp, строка 10 · function

```
bool FWildcardString::ContainsWildcards(const TCHAR * Pattern)
```

AST · строки 10–26

```
12 Если (Pattern != nullptr)
14   Цикл с условием — while (*Pattern != EndOfString)
16     Если ((*Pattern == ExactWildcard) || (*Pattern == SequenceWildcard))
18       Возвращает true
21     Операция — Pattern++
25 Возвращает false
```

<a id="sym-1200806"></a>

## FWildcardString::IsMatch

Source/Runtime/Core/Private/Misc/WildcardString.cpp, строка 29 · function

```
bool FWildcardString::IsMatch(const TCHAR * Pattern,const TCHAR * Input)
```

AST · строки 29–84

```
31 Если ((Pattern == nullptr) || (Input == nullptr))
33   Возвращает false
36 Объявляет — const TCHAR* pp = Pattern;
37 Объявляет — const TCHAR* pinput = nullptr;
39 Цикл с условием — while (*Input != EndOfString)
41   Если (*Pattern == SequenceWildcard)
44     Если (*++Pattern == EndOfString)
46       Возвращает true
49     Записывает в pp значение Pattern
50     Записывает в pinput значение Input + 1
52   Иначе
52     Если ((*Pattern == ExactWildcard) || (*Pattern == *Input))
55       Операция — Pattern++
56       Операция — Input++
58     Иначе
58       Если (pinput == nullptr)
61         Возвращает false
63       Иначе
65         Записывает в Pattern значение pp
66         Записывает в Input значение pinput++
71 Цикл с условием — while (*Pattern == SequenceWildcard)
73   Операция — Pattern++
77 Если (*Pattern == EndOfString)
79   Возвращает true
83 Возвращает false
```

<a id="sym-1200807"></a>

## FWildcardString::IsMatchSubstring

Source/Runtime/Core/Private/Misc/WildcardString.cpp, строка 86 · function

```
bool FWildcardString::IsMatchSubstring(const TCHAR * Pattern,const TCHAR * Input,const TCHAR * InputEnd,ESearchCase::Type SearchCase)
```

AST · строки 86–144

```
88 Если ((Pattern == nullptr) || (Input == nullptr) || (InputEnd == nullptr))
90   Возвращает false
93 Объявляет — const TCHAR* pp = Pattern;
94 Объявляет — const TCHAR* pinput = nullptr;
96 Цикл с условием — while (Input != InputEnd)
98   Объявляет — TCHAR InputChar = SearchCase == ESearchCase::IgnoreCase ? TChar<TCHAR>::ToLower(*Input) : *Input;
99   Объявляет — TCHAR PatternChar = SearchCase == ESearchCase::IgnoreCase ? TChar<TCHAR>::ToLower(*Pattern) : *Pattern;
101   Если (*Pattern == SequenceWildcard)
104     Если (*++Pattern == EndOfString)
106       Возвращает true
109     Записывает в pp значение Pattern
110     Записывает в pinput значение Input + 1
112   Иначе
112     Если ((*Pattern == ExactWildcard) || (PatternChar == InputChar))
115       Операция — Pattern++
116       Операция — Input++
118     Иначе
118       Если (pinput == nullptr)
121         Возвращает false
123       Иначе
125         Записывает в Pattern значение pp
126         Записывает в Input значение pinput++
131 Цикл с условием — while (*Pattern == SequenceWildcard)
133   Операция — Pattern++
137 Если (*Pattern == EndOfString)
139   Возвращает true
143 Возвращает false
```

<a id="sym-1200808"></a>

## FUEZipTests::RunTest

Source/Runtime/Core/Private/Misc/ZipTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUEZipTests,"System.Core.UEZip",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FUEZipTests::RunTest(const FString & Parameters)
```

AST · строки 17–148

```
19 Объявляет — const TArray<int32> Arr1 = { 1, 2, 3, 4, 5 };
20 Объявляет — const TArray<FString> Arr2 = { "Orange", "Banana", "Apple", "Pear", "Cherry" };
21 Объявляет — const float Arr3[] = { 3.1415f, 1.4142f, 2.7183f, 1.6180f, 0.1234f };
27 Объявляет — TArray<int32> Copy;
28 Перебор — for (const auto& Single : UE::Zip(Arr1))
30   Операция — static_assert(std::is_same_v<decltype(Single), const TTuple<const int32&>&>);
31   Вызывает Copy.Add(Single.Get<0>())
33 Вызывает check(Copy == TArray<int32>({ 1, 2, 3, 4, 5 }))
38 Объявляет — TArray<int32> Copy1;
39 Объявляет — TArray<FString> Copy2;
40 Перебор — for (const auto& Pair : UE::Zip(Arr1, Arr2))
42   Операция — static_assert(std::is_same_v<decltype(Pair), const TTuple<const int32&, const FString&>&>);
43   Вызывает Copy1.Add(Pair.Get<0>())
44   Вызывает Copy2.Add(Pair.Get<1>())
46 Вызывает check(Copy1 == TArray<int32> ({ 1, 2, 3, 4, 5 }))
47 Вызывает check(Copy2 == TArray<FString>({ "Orange", "Banana", "Apple", "Pear", "Cherry" }))
52 Объявляет — TArray<int32> Copy1;
53 Объявляет — TArray<FString> Copy2;
54 Объявляет — TArray<float> Copy3;
55 Перебор — for (const auto& Triple : UE::Zip(Arr1, Arr2, Arr3))
57   Операция — static_assert(std::is_same_v<decltype(Triple), const TTuple<const int32&, const FString&, const float&>&>);
58   Вызывает Copy1.Add(Triple.Get<0>())
59   Вызывает Copy2.Add(Triple.Get<1>())
60   Вызывает Copy3.Add(Triple.Get<2>())
62 Вызывает check(Copy1 == TArray<int32> ({ 1, 2, 3, 4, 5 }))
63 Вызывает check(Copy2 == TArray<FString>({ "Orange", "Banana", "Apple", "Pear", "Cherry" }))
64 Вызывает check(Copy3 == TArray<float> ({ 3.1415f, 1.4142f, 2.7183f, 1.6180f, 0.1234f }))
69 Объявляет — TArray<int32> Arr1Copy = Arr1;
70 Объявляет — TArray<FString> Arr2Copy = Arr2;
71 Перебор — for (const auto& Pair : UE::Zip(Arr1Copy, Arr2Copy))
73   Операция — static_assert(std::is_same_v<decltype(Pair), const TTuple<int32&, FString&>&>);
76   Обновляет Pair.Get<0>() операцией *= с 10
79   Обновляет Pair.Get<1>() операцией += с FString::Printf(TEXT("|%s"), *Pair.Get<1>())
81 Вызывает check(Arr1Copy == TArray<int32> ({ 10, 20, 30, 40, 50 }))
82 Вызывает check(Arr2Copy == TArray<FString>({ "Orange|Orange", "Banana|Banana", "Apple|Apple", "Pear|Pear", "Cherry|Cherry" }))
87 Объявляет — TArray<int32> Arr1Copy = Arr1;
88 Объявляет — TArray<FString> Arr2Copy = Arr2;
89 Перебор — for (const auto& Pair : UE::Zip(Arr1Copy, AsConst(Arr2Copy)))
91   Операция — static_assert(std::is_same_v<decltype(Pair), const TTuple<int32&, const FString&>&>);
97 Объявляет — TArray<int32> Short1 = { 2, 3, 5 };
98 Объявляет — TArray<float> Short3 = { 4.0f, 3.0f, 2.0f, 1.0f };
100 Операция — using TupleType = TTuple<int32, FString, float>;
101 Операция — using CopyType = TArray<TupleType>;
102 Объявляет — CopyType Copy;
105 Перебор — for (auto&& [Int, String, Float] : UE::Zip(Short1, Arr2, Short3))
107   Вызывает Copy.Add({ Int, String, Float })
109 Вызывает check(Copy == CopyType({ { 2, "Orange", 4.0f }, { 3, "Banana", 3.0f }, { 5, "Apple", 2.0f } }))
114 Объявляет — auto MakeArray = []() { return TArray<FAnsiString>{ "Abcde", "Fghi", "Klm", "No", "P" }; };
119 Объявляет — TArray<int32> Copy1;
120 Объявляет — TArray<FAnsiString> Copy2;
121 Перебор — for (const auto& Pair : UE::Zip(Arr1, MakeArray()))
123   Операция — static_assert(std::is_same_v<decltype(Pair), const TTuple<const int32&, const FAnsiString&>&>);
124   Вызывает Copy1.Add(Pair.Key)
125   Вызывает Copy2.Add(Pair.Value)
127 Вызывает check(Copy1 == TArray<int32>({ 1, 2, 3, 4, 5 }))
128 Вызывает check(Copy2 == TArray<FAnsiString>({ "Abcde", "Fghi", "Klm", "No", "P" }))
135 Объявляет — TArray<int32> Arr1Copy = Arr1;
136 Объявляет — TArray<FString> Arr2Copy = Arr2;
137 Вызывает Algo::SortBy(UE::Zip(Arr1Copy, Arr2Copy), GetElementByIndex<1>)
138 Вызывает check(Arr1Copy == TArray<int32> ({ 3, 2, 5, 1, 4 }))
139 Вызывает check(Arr2Copy == TArray<FString>({ "Apple", "Banana", "Cherry", "Orange", "Pear" }))
142 Вызывает Algo::SortBy(UE::Zip(Arr1Copy, Arr2Copy), GetElementByIndex<0>)
143 Вызывает check(Arr1Copy == TArray<int32>({ 1, 2, 3, 4, 5 }))
144 Вызывает check(Arr2Copy == TArray<FString>({ "Orange", "Banana", "Apple", "Pear", "Cherry" }))
147 Возвращает !HasAnyErrors()
```

<a id="sym-1200809"></a>

## FUEZipTests::RunTest::__anon04cb50cc0102

Source/Runtime/Core/Private/Misc/ZipTests.cpp, строка 115 · function

```
FUEZipTests::RunTest::__anon04cb50cc0102()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Возвращает TArray<FAnsiString>{ "Abcde", "Fghi", "Klm", "No", "P" }
```

<a id="sym-1200810"></a>

## FBuildVersion::FBuildVersion

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 10 · function

```
FBuildVersion::FBuildVersion()
```

AST · строки 10–19

```
11 Инициализирует — : MajorVersion(0) , MinorVersion(0) , PatchVersion(0) , Changelist(0) , CompatibleChangelist(0) , IsLicenseeVersion(0) , IsPromotedBuild(0)
18 Пустое тело функции.
```

<a id="sym-1200811"></a>

## FBuildVersion::GetEffectiveCompatibleChangelist

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 21 · function

```
int FBuildVersion::GetEffectiveCompatibleChangelist() const
```

AST · строки 21–24

```
23 Возвращает (Changelist != 0 && CompatibleChangelist != 0) ? CompatibleChangelist : Changelist
```

<a id="sym-1200812"></a>

## FBuildVersion::GetEngineVersion

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 26 · function

```
FEngineVersion FBuildVersion::GetEngineVersion() const
```

AST · строки 26–34

```
28 Объявляет — int EncodedChangelist = Changelist;
29 Если (IsLicenseeVersion)
31   Записывает в EncodedChangelist значение FEngineVersion::EncodeLicenseeChangelist(EncodedChangelist)
33 Возвращает FEngineVersion((uint16)MajorVersion, (uint16)MinorVersion, (uint16)PatchVersion, EncodedChangelist, BranchName)
```

<a id="sym-1200813"></a>

## FBuildVersion::GetCompatibleEngineVersion

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 36 · function

```
FEngineVersion FBuildVersion::GetCompatibleEngineVersion() const
```

AST · строки 36–44

```
38 Объявляет — int EncodedChangelist = GetEffectiveCompatibleChangelist();
39 Если (IsLicenseeVersion)
41   Записывает в EncodedChangelist значение FEngineVersion::EncodeLicenseeChangelist(EncodedChangelist)
43 Возвращает FEngineVersion((uint16)MajorVersion, (uint16)MinorVersion, (uint16)PatchVersion, EncodedChangelist, BranchName)
```

<a id="sym-1200814"></a>

## FBuildVersion::GetDefaultFileName

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 46 · function

```
FString FBuildVersion::GetDefaultFileName()
```

AST · строки 46–49

```
48 Возвращает FPaths::EngineDir() / TEXT("Build/Build.version")
```

<a id="sym-1200815"></a>

## FBuildVersion::GetFileNameForCurrentExecutable

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 51 · function

```
FString FBuildVersion::GetFileNameForCurrentExecutable()
```

AST · строки 51–77

```
53 Объявляет — FString AppExecutableName = FPlatformProcess::ExecutableName();
54 Ветка препроцессора — #if PLATFORM_DESKTOP
55   Если (AppExecutableName.EndsWith(TEXT("-Cmd")))
57     Вызывает AppExecutableName.LeftChopInline(4, EAllowShrinking::No)
60 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
62   Если (FApp::GetBuildConfiguration() == EBuildConfiguration::DebugGame)
64     Цикл — for (int32 Idx = 0; Idx < 2; Idx++)
66       Объявляет — int EndIdx;
67       Если (!AppExecutableName.FindLastChar('-', EndIdx))
69         Выходит из ближайшего цикла или switch — break;
71       Вызывает AppExecutableName.LeftInline(EndIdx, EAllowShrinking::No)
75 Объявляет — FString Result = FPlatformProcess::GetModulesDirectory() / AppExecutableName + TEXT(".version");
76 Возвращает Result
```

<a id="sym-1200816"></a>

## FBuildVersion::TryRead

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 79 · function

```
bool FBuildVersion::TryRead(const FString & FileName,FBuildVersion & OutVersion)
```

AST · строки 79–89

```
82 Объявляет — FString Text;
83 Если (!FFileHelper::LoadFileToString(Text, *FileName))
85   Возвращает false
88 Возвращает TryReadFromString(Text, OutVersion)
```

<a id="sym-1200817"></a>

## FBuildVersion::TryReadFromString

Source/Runtime/Core/Private/Modules/BuildVersion.cpp, строка 91 · function

```
bool FBuildVersion::TryReadFromString(const FString & Text,FBuildVersion & OutVersion)
```

AST · строки 91–220

```
93 Объявляет — const TCHAR* Ptr = *Text;
94 Если (!FSimpleParse::MatchZeroOrMoreWhitespace(Ptr) || !FSimpleParse::MatchChar(Ptr, TEXT('{')) || !FSimpleParse::MatchZeroOrMoreWhitespace(Ptr) || FSimpleParse::MatchChar(Ptr, TEXT('}')))
96   Возвращает false
99 Объявляет — bool bParsedMajorVersion = false;
100 Объявляет — bool bParsedMinorVersion = false;
101 Объявляет — bool bParsedPatchVersion = false;
102 Цикл — for (;;)
104   Объявляет — FString Field;
105   Если (!FSimpleParse::ParseString(Ptr, Field))
107     Возвращает false
110   Если (!FSimpleParse::MatchZeroOrMoreWhitespace(Ptr) || !FSimpleParse::MatchChar(Ptr, TEXT(':')) || !FSimpleParse::MatchZeroOrMoreWhitespace(Ptr))
112     Возвращает false
115   Если (Field == TEXT("MajorVersion"))
117     Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.MajorVersion))
119       Возвращает false
122     Записывает в bParsedMajorVersion значение true
124   Иначе
124     Если (Field == TEXT("MinorVersion"))
126       Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.MinorVersion))
128         Возвращает false
131       Записывает в bParsedMinorVersion значение true
133     Иначе
133       Если (Field == TEXT("PatchVersion"))
135         Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.PatchVersion))
137           Возвращает false
140         Записывает в bParsedPatchVersion значение true
142       Иначе
142         Если (Field == TEXT("Changelist"))
144           Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.Changelist))
146             Возвращает false
149         Иначе
149           Если (Field == TEXT("CompatibleChangelist"))
151             Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.CompatibleChangelist))
153               Возвращает false
156           Иначе
156             Если (Field == TEXT("IsLicenseeVersion"))
158               Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.IsLicenseeVersion))
160                 Возвращает false
163             Иначе
163               Если (Field == TEXT("IsPromotedBuild"))
165                 Если (!FSimpleParse::ParseUnsignedNumber(Ptr, OutVersion.IsPromotedBuild))
167                   Возвращает false
170               Иначе
170                 Если (Field == TEXT("BranchName"))
172                   Если (!FSimpleParse::ParseString(Ptr, OutVersion.BranchName))
174                     Возвращает false
177                 Иначе
177                   Если (Field == TEXT("BuildId"))
179                     Если (!FSimpleParse::ParseString(Ptr, OutVersion.BuildId))
181                       Возвращает false
184                   Иначе
184                     Если (Field == TEXT("BuildVersion"))
186                       Если (!FSimpleParse::ParseString(Ptr, OutVersion.BuildVersion))
188                         Возвращает false
191                     Иначе
191                       Если (Field == TEXT("BuildURL"))
193                         Если (!FSimpleParse::ParseString(Ptr, OutVersion.BuildUrl))
195                           Возвращает false
198                       Иначе
200                         Вызывает UE_LOGF(LogCore, Warning, "Unknown field '%ls' found when serializing FBuildVersion", *Field)
201                         Возвращает false
204   Если (!FSimpleParse::MatchZeroOrMoreWhitespace(Ptr))
206     Возвращает false
209   Если (FSimpleParse::MatchChar(Ptr, TEXT('}')))
212     Возвращает bParsedMajorVersion && bParsedMinorVersion && bParsedPatchVersion
215   Если (!FSimpleParse::MatchChar(Ptr, TEXT(',')) || !FSimpleParse::MatchZeroOrMoreWhitespace(Ptr))
217     Возвращает false
```

<a id="sym-1200818"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModuleManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1200819"></a>

## __anon5e1a03540102

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 59 · function

```
__anon5e1a03540102()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Вызывает FModuleManager::Get().LogMergedLibraryUsage()
```

<a id="sym-1200820"></a>

## __anon5e1a03540202

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 68 · function

```
__anon5e1a03540202(const TArray<FString>& Args)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — []
69 Если (Args.Num() == 1)
71   Вызывает FModuleManager::Get().LoadAllModulesInMergedLibrary(Args[0])
```

<a id="sym-1200821"></a>

## __anon5e1a03540302

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 80 · function

```
__anon5e1a03540302(const TArray<FString>& Args)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — []
81 Если (Args.Num() == 1)
83   Вызывает FModuleManager::Get().UnloadAllModulesInMergedLibrary(Args[0])
```

<a id="sym-1200822"></a>

## GetClassesToReinstanceForHotReload

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 91 · function

```
TMap<UClass *,UClass * > & GetClassesToReinstanceForHotReload()
```

Границы Ctags · строки 91–95

```
93 Объявляет — static TMap<UClass*, UClass*> Data;
94 Возвращает Data
```

<a id="sym-1200823"></a>

## FModuleInitializerEntry::FModuleInitializerEntry

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 100 · function

```
FModuleInitializerEntry::FModuleInitializerEntry(const TCHAR * InName,FInitializeModuleFunctionPtr InFunction,const TCHAR * InName2)
```

AST · строки 100–119

```
101 Инициализирует — : Name(InName) , Name2(nullptr) , Function(InFunction)
105 Если (FCString::Stricmp(InName, InName2) != 0)
107   Записывает в Name2 значение InName2
110 Записывает в Prev значение nullptr
111 Записывает в Next значение GFirstModuleInitializerEntry
113 Если (GFirstModuleInitializerEntry)
115   Записывает в GFirstModuleInitializerEntry->Prev значение this
118 Записывает в GFirstModuleInitializerEntry значение this
```

<a id="sym-1200824"></a>

## FModuleInitializerEntry::~FModuleInitializerEntry

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 121 · function

```
FModuleInitializerEntry::~FModuleInitializerEntry()
```

AST · строки 121–136

```
123 Если (Next)
125   Записывает в Next->Prev значение Prev
128 Если (Prev)
130   Записывает в Prev->Next значение Next
132 Иначе
134   Записывает в GFirstModuleInitializerEntry значение Next
```

<a id="sym-1200825"></a>

## FModuleInitializerEntry::FindModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 138 · function

```
FInitializeModuleFunctionPtr FModuleInitializerEntry::FindModule(const TCHAR * Name)
```

AST · строки 138–152

```
140 Цикл — for (FModuleInitializerEntry* Entry = GFirstModuleInitializerEntry; Entry; Entry = Entry->Next)
142   Если (FCString::Stricmp(Name, Entry->Name) == 0)
144     Возвращает Entry->Function
146   Если (Entry->Name2 && FCString::Stricmp(Name, Entry->Name2) == 0)
148     Возвращает Entry->Function
151 Возвращает nullptr
```

<a id="sym-1200826"></a>

## FModuleManager::WarnIfItWasntSafeToLoadHere

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 157 · function

```
void FModuleManager::WarnIfItWasntSafeToLoadHere(const FName InModuleName)
```

AST · строки 157–163

```
159 Если ( !IsInGameThread() )
161   Вызывает UE_LOGF(LogModuleManager, Warning, "ModuleManager: Attempting to load '%ls' outside the main thread.  This module was already loaded - so we didn't crash but this isn't safe.  Please call LoadModule on the main/game thread only.  You can use GetModule or GetModuleChecked instead, those are safe to call outside the game thread.", *InModuleName.ToString())
```

<a id="sym-1200827"></a>

## FModuleManager::FindModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 166 · function

```
UE_AUTORTFM_ALWAYS_OPEN FModuleManager::ModuleInfoPtr FModuleManager::FindModule(FName InModuleName)
```

AST · строки 166–177

```
168 Объявляет — FModuleManager::ModuleInfoPtr Result = nullptr;
170 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
171 Если ( FModuleManager::ModuleInfoRef* FoundModule = Modules.Find(InModuleName))
173   Записывает в Result значение *FoundModule
176 Возвращает Result
```

<a id="sym-1200828"></a>

## FModuleManager::FindModuleChecked

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 179 · function

```
FModuleManager::ModuleInfoRef FModuleManager::FindModuleChecked(FName InModuleName)
```

AST · строки 179–183

```
181 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
182 Возвращает Modules.FindChecked(InModuleName)
```

<a id="sym-1200829"></a>

## UE::Core::Private::GetModuleManagerSingleton

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 186 · function

```
TOptional<FModuleManager> & UE::Core::Private::GetModuleManagerSingleton()
```

Границы Ctags · строки 186–190

```
188 Объявляет — static TOptional<FModuleManager> Singleton(InPlace, FModuleManager::FPrivateToken{});
189 Возвращает Singleton
```

<a id="sym-1200830"></a>

## FModuleManager::TearDown

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 193 · function

```
void FModuleManager::TearDown()
```

AST · строки 193–197

```
195 Вызывает check(IsInGameThread())
196 Вызывает UE::Core::Private::GetModuleManagerSingleton().Reset()
```

<a id="sym-1200831"></a>

## FModuleManager::Get

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 199 · function

```
FModuleManager & FModuleManager::Get()
```

Границы Ctags · строки 199–202

```
201 Возвращает UE::Core::Private::GetModuleManagerSingleton().GetValue()
```

<a id="sym-1200832"></a>

## FModuleManager::FModuleManager

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 204 · function

```
FModuleManager::FModuleManager(FPrivateToken)
```

AST · строки 204–231

```
205 Инициализирует — : bCanProcessNewlyLoadedObjects(false) , bExtraBinarySearchPathsAdded(false) , bIsLoadingDynamicLibrary(false)
209 Вызывает check(IsInGameThread())
211 Ветка препроцессора — #if !IS_MONOLITHIC && !UE_MERGED_MODULES
216   Объявляет — FString ModulesBootstrapFilename;
217   Если (FParse::Value(FCommandLine::Get(), TEXT("ModulesBootstrap="), ModulesBootstrapFilename))
219     Объявляет — TArray<uint8> FileContent;
220     Если (FFileHelper::LoadFileToArray(FileContent, *ModulesBootstrapFilename, FILEREAD_Silent))
222       Объявляет — FMemoryReader MemoryReader(FileContent, true);
223       Вызывает SerializeStateForBootstrap_Impl(MemoryReader)
225     Иначе
227       Вызывает UE_LOGF(LogModuleManager, Display, "Unable to bootstrap from archive %ls, will fallback on normal initialization", *ModulesBootstrapFilename)
```

<a id="sym-1200833"></a>

## FModuleManager::~FModuleManager

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 233 · function

```
FModuleManager::~FModuleManager()
```

AST · строки 233–237

```
234 Пустое тело функции.
```

<a id="sym-1200834"></a>

## FModuleManager::GetModulePtr_Internal

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 239 · function

```
IModuleInterface * FModuleManager::GetModulePtr_Internal(FName ModuleName)
```

AST · строки 239–255

```
241 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
243 Объявляет — ModuleInfoPtr ModuleInfo = ModuleManager.FindModule(ModuleName);
244 Если (!ModuleInfo.IsValid())
246   Возвращает nullptr
249 Если (!ModuleInfo->Module.IsValid())
251   Возвращает nullptr
254 Возвращает ModuleInfo->Module.Get()
```

<a id="sym-1200835"></a>

## FModuleManager::FindModules

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 257 · function

```
void FModuleManager::FindModules(const TCHAR * WildcardWithoutExtension,TArray<FName> & OutModules) const
```

AST · строки 257–266

```
259 Объявляет — TArray<FModuleDiskInfo> FoundModules;
260 Вызывает FindModules(WildcardWithoutExtension, FoundModules)
261 Вызывает OutModules.Reserve(OutModules.Num() + FoundModules.Num())
262 Перебор — for (FModuleDiskInfo& Module : FoundModules)
264   Вызывает OutModules.Add(Module.Name)
```

<a id="sym-1200836"></a>

## FModuleManager::FindModules

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 268 · function

```
void FModuleManager::FindModules(const TCHAR * WildcardWithoutExtension,TArray<FModuleDiskInfo> & OutModules) const
```

AST · строки 268–323

```
273 Ветка препроцессора — #if !IS_MONOLITHIC && !UE_MERGED_MODULES
275   Объявляет — TMap<FName, FString> ModulePaths;
276   Вызывает FindModulePaths(WildcardWithoutExtension, ModulePaths)
278   Цикл — for(TMap<FName, FString>::TConstIterator Iter(ModulePaths); Iter; ++Iter)
280     Вызывает OutModules.Add(FModuleDiskInfo{ Iter.Key(), Iter.Value() })
283   Ветка препроцессора — #else
285     Объявляет — bool bContainsWildcardCharacter = false;
286     Если (WildcardWithoutExtension)
288       Объявляет — const TCHAR* WCh = WildcardWithoutExtension;
289       Цикл с условием — while (*WCh)
291         Если (*WCh == '*' || *WCh == '?')
293           Записывает в bContainsWildcardCharacter значение true
294           Выходит из ближайшего цикла или switch — break;
296         Операция — WCh++
300     Вызывает ProcessPendingStaticallyLinkedModuleInitializers()
301     Если (bContainsWildcardCharacter)
304       Объявляет — FString Wildcard(WildcardWithoutExtension);
305       Перебор — for (const TPair<FName, FInitializeStaticallyLinkedModule>& It : StaticallyLinkedModuleInitializers)
307         Если (It.Key.ToString().MatchesWildcard(Wildcard))
309           Вызывает OutModules.Add(FModuleDiskInfo{ It.Key, FString() })
313     Иначе
316       Объявляет — FName WildcardName(WildcardWithoutExtension);
317       Если (StaticallyLinkedModuleInitializers.Contains(WildcardName))
319         Вызывает OutModules.Add(FModuleDiskInfo{ WildcardName, FString() })
```

<a id="sym-1200837"></a>

## FModuleManager::ModuleExists

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 325 · function

```
bool FModuleManager::ModuleExists(const TCHAR * ModuleName,FString * OutModuleFilePath) const
```

AST · строки 325–345

```
327 Объявляет — TArray<FModuleDiskInfo> FoundModules;
328 Вызывает FindModules(ModuleName, FoundModules)
329 Если (FoundModules.IsEmpty())
331   Если (OutModuleFilePath)
333     Вызывает OutModuleFilePath->Reset()
335   Возвращает false
337 Иначе
339   Если (OutModuleFilePath)
341     Записывает в *OutModuleFilePath значение FoundModules[0].FilePath
343   Возвращает true
```

<a id="sym-1200838"></a>

## FModuleManager::IsModuleLoaded

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 347 · function

```
bool FModuleManager::IsModuleLoaded(const FName InModuleName) const
```

AST · строки 347–369

```
350 Объявляет — TSharedPtr<const FModuleInfo, ESPMode::ThreadSafe> ModuleInfoPtr = FindModule(InModuleName);
351 Если ( ModuleInfoPtr.IsValid() )
353   Объявляет — const FModuleInfo& ModuleInfo = *ModuleInfoPtr;
356   Если ( ModuleInfo.Module.IsValid() )
363     Возвращает true
368 Возвращает false
```

<a id="sym-1200839"></a>

## FModuleManager::IsModuleUpToDate

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 372 · function

```
bool FModuleManager::IsModuleUpToDate(const FName InModuleName) const
```

AST · строки 372–386

```
374 Объявляет — TMap<FName, FString> ModulePathMap;
375 Вызывает FindModulePaths(*InModuleName.ToString(), ModulePathMap)
377 Перебор — for (const TPair<FName, FString>& Pair : ModulePathMap)
379   Если (!FPlatformProcess::ModuleExists(Pair.Value))
381     Возвращает false
385 Возвращает ModulePathMap.Num() == 1
```

<a id="sym-1200840"></a>

## FindNewestModuleFile

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 389 · function

```
bool FindNewestModuleFile(TArray<FString> & FilesToSearch,const FDateTime & NewerThan,const FString & ModuleFileSearchDirectory,const FString & Prefix,const FString & Suffix,FString & OutFilename)
```

AST · строки 389–430

```
392 Объявляет — bool bFound = false;
393 Объявляет — FDateTime NewestFoundFileTime = NewerThan;
395 Перебор — for (const auto& FoundFile : FilesToSearch)
399   Объявляет — const FString FoundFilePath = ModuleFileSearchDirectory.IsEmpty() ? FoundFile : (ModuleFileSearchDirectory / FoundFile);
402   Вызывает check(FoundFilePath.Len() > Prefix.Len() + Suffix.Len())
403   Объявляет — FString Center = FoundFilePath.Mid(Prefix.Len(), FoundFilePath.Len() - Prefix.Len() - Suffix.Len());
404   Вызывает check(Center.StartsWith(TEXT("-")))
405   Если (!Center.IsNumeric())
408     Переходит к следующей итерации — continue;
412   Объявляет — const FDateTime FoundFileTime = IFileManager::Get().GetTimeStamp(*FoundFilePath);
413   Если (ensure(FoundFileTime != FDateTime::MinValue()))
416     Если (FoundFileTime > NewestFoundFileTime)
418       Записывает в bFound значение true
419       Записывает в NewestFoundFileTime значение FoundFileTime
420       Записывает в OutFilename значение FPaths::GetCleanFilename(FoundFilePath)
423   Иначе
429 Возвращает bFound
```

<a id="sym-1200841"></a>

## FModuleManager::AddModuleToModulesList

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 432 · function

```
void FModuleManager::AddModuleToModulesList(const FName InModuleName,FModuleManager::ModuleInfoRef & InModuleInfo)
```

AST · строки 432–443

```
435 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
438 Вызывает Modules.Add(InModuleName, InModuleInfo)
442 Вызывает FModuleManager::Get().ModulesChangedEvent.Broadcast(InModuleName, EModuleChangeReason::PluginDirectoryChanged)
```

<a id="sym-1200842"></a>

## FModuleManager::AddModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 445 · function

```
void FModuleManager::AddModule(const FName InModuleName)
```

AST · строки 445–462

```
448 Если (!((ensureMsgf(InModuleName != NAME_None, TEXT("FModuleManager::AddModule() was called with an invalid module name (empty string or 'None'.)  This is not allowed.")) && !Modules.Contains(InModuleName))))
451   Завершает вызов без значения
454 Объявляет — ModuleInfoRef ModuleInfo(new FModuleInfo());
456 Ветка препроцессора — #if !IS_MONOLITHIC
457   Вызывает RefreshModuleFilenameFromManifestImpl(InModuleName, ModuleInfo.Get())
461 Вызывает FModuleManager::Get().AddModuleToModulesList(InModuleName, ModuleInfo)
```

<a id="sym-1200843"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 466 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,LoadModule,NoSync)
```

Границы Ctags · строки 466–534

```
483 Объявляет — FString ModuleNameString = InModuleName.ToString();
485 Объявляет — TMap<FName, FString> ModulePathMap;
486 Вызывает FindModulePaths(*ModuleNameString, ModulePathMap)
488 Если (ModulePathMap.Num() != 1)
490   Завершает вызов без значения
493 Объявляет — FString ModuleFilename = MoveTemp(TMap<FName, FString>::TIterator(ModulePathMap).Value());
495 Объявляет — const int32 MatchPos = ModuleFilename.Find(ModuleNameString, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
498 Ветка препроцессора — #if UE_MERGED_MODULES
499   Если (MatchPos == INDEX_NONE)
501     Завершает вызов без значения
505 Если (!ensureMsgf(MatchPos != INDEX_NONE, TEXT("Could not find module name '%s' in module filename '%s'"), *InModuleName.ToString(), *ModuleFilename))
507   Завершает вызов без значения
511 Объявляет — const int32 SuffixStart = MatchPos + ModuleNameString.Len();
512 Объявляет — int32 SuffixEnd = SuffixStart;
513 Если (ModuleFilename[SuffixEnd] == TEXT('-'))
515   Операция — ++SuffixEnd
516   Цикл с условием — while (FCString::Strchr(TEXT("0123456789"), ModuleFilename[SuffixEnd]))
518     Операция — ++SuffixEnd
522   Если (SuffixEnd - SuffixStart == 1)
524     Операция — --SuffixEnd
528 Объявляет — const FString Prefix = ModuleFilename.Left(SuffixStart);
529 Объявляет — const FString Suffix = ModuleFilename.Right(ModuleFilename.Len() - SuffixEnd);
532 Записывает в ModuleInfo.OriginalFilename значение Prefix + Suffix
533 Записывает в ModuleInfo.Filename значение ModuleFilename
```

<a id="sym-1200844"></a>

## FModuleManager::RefreshModuleFilenameFromManifest

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 536 · function

```
void FModuleManager::RefreshModuleFilenameFromManifest(const FName InModuleName)
```

AST · строки 536–542

```
538 Если (ModuleInfoPtr ModuleInfoPtr = FindModule(InModuleName))
540   Вызывает this->RefreshModuleFilenameFromManifestImpl(InModuleName, *ModuleInfoPtr)
```

<a id="sym-1200845"></a>

## FModuleManager::InternalLoadLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 544 · function

```
void * FModuleManager::InternalLoadLibrary(FName ModuleName,const FString & LibraryToLoad)
```

AST · строки 544–601

```
546 Вызывает UE_LOGF(LogModuleManager, Log, "InternalLoadLibrary: '%ls' ('%ls')", *ModuleName.ToString(), *LibraryToLoad)
548 Вызывает LLM_SCOPE_BYNAME(TEXT("Modules"))
550 Объявляет — void* Handle = nullptr;
552 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
553   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FPlatformProcess_GetDllHandle, CpuChannel) << FPlatformProcess_GetDllHandle.Name(*LibraryToLoad)
557 Ветка препроцессора — #if UE_MERGED_MODULES
560   Вызывает DelayUnloadLibraries.Remove(LibraryToLoad)
561   Если (void** ExistingHandle = LibraryHandles.Find(LibraryToLoad))
563     Вызывает UE_LOGF(LogModuleManager, Log, "InternalLoadLibrary: already loaded library '%ls'", *LibraryToLoad)
565     Возвращает ExistingHandle
571   Объявляет — TArray<FName> Dependencies = GetAllSharedLibrariesForLibrary(LibraryToLoad);
572   Перебор — for (FName Dependency : Dependencies)
574     Если (LibraryHandles.Find(Dependency.ToString()) == nullptr)
576       Вызывает UE_LOGF(LogModuleManager, Log, "InternalLoadLibrary: loading dependency '%ls'", *Dependency.ToString())
577       Вызывает InternalLoadLibrary(NAME_None, Dependency.ToString())
584 Объявляет — const uint64_t InitialMemUsed = FPlatformMemory::GetMemoryUsedFast();
586 Объявляет — TGuardValue<bool> IsLoadingDynamicLibraryGuard(bIsLoadingDynamicLibrary, true);
587 Записывает в Handle значение FPlatformProcess::GetDllHandle(*LibraryToLoad)
589 Объявляет — const uint64_t FinalMemUsed = FPlatformMemory::GetMemoryUsedFast();
591 Ветка препроцессора — #if UE_MERGED_MODULES
594   Вызывает LibraryHandles.Add(LibraryToLoad, Handle)
598 Вызывает UE_LOGF(LogModuleManager, Verbose, "InternalLoadLibrary: used about %llu KB", (FinalMemUsed - InitialMemUsed) / 1024)
600 Возвращает Handle
```

<a id="sym-1200846"></a>

## FModuleManager::InternalFreeLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 603 · function

```
void FModuleManager::InternalFreeLibrary(FName ModuleName,void * Handle)
```

AST с фрагментами · строки 603–736

```
605 Вызывает UE_LOGF(LogModuleManager, Verbose, "InternalFreeLibrary: '%ls'", *ModuleName.ToString())
607 Ветка препроцессора — #if UE_MERGED_MODULES
618   Объявляет — int32 ModuleCount = 0;
619   Объявляет — FString LibraryToUnload;
622   Если (ModuleName != NAME_None)
624     Объявляет — ModuleInfoRef ModuleInfo = Modules[ModuleName];
625     Записывает в LibraryToUnload значение FPaths::ConvertRelativePathToFull(ModuleInfo->Filename)
626     Записывает в ModuleCount значение GetLoadedModulesForLibrary(LibraryToUnload).Num()
627     Вызывает UE_LOGF(LogModuleManager, Verbose, "InternalFreeLibrary: library '%ls' has %d users", *LibraryToUnload, ModuleCount)
631   Иначе
631     Если (Handle)
633       Перебор — for (const TPair<FString, void*>& LibraryNameAndHandle : LibraryHandles)
635         Если (LibraryNameAndHandle.Value == Handle)
637           Записывает в LibraryToUnload значение LibraryNameAndHandle.Key
638           Вызывает UE_LOGF(LogModuleManager, Verbose, "InternalFreeLibrary: library '%ls' was explicitly requested", *LibraryToUnload)
639           Выходит из ближайшего цикла или switch — break;
643     Иначе
645       Вызывает UE_LOGF(LogModuleManager, Fatal, "InternalFreeLibrary: no module name or valid handle was passed")
649   Объявляет — const auto CanUnloadLibrary = [&LibraryToUnload, this]() { if (!GEnableMergedLibraryUnloading) { return false; } if (DelayUnloadLibraries.Contains(LibraryToUnload)) { return false; } if (GPersistentMergedLibraries.Len()) { TArray<FString> PersistentLibraries; GPersistentMergedLibraries.ParseIntoArray(PersistentLibraries, TEXT(",")); for (const FString& PersistentLibrary : PersistentLibraries) { if (LibraryToUnload.Contains(PersistentLibrary)) { return false; } } } return true; };
678   Если (ModuleCount == 0 && CanUnloadLibrary())
680     Вызывает UE_LOGF(LogModuleManager, Log, "InternalFreeLibrary: preparing unload for library '%ls'", *LibraryToUnload)
682     Объявляет — TArray<FName> UnloadedModules;
686     Перебор — for (TPair<FName, FInitializeStaticallyLinkedModule> OtherModuleNameAndInfo : StaticallyLinkedModuleInitializers)
688       Объявляет — TMap<FName, FString> OtherModulesPathMap;
689       Вызывает FindModulePaths(*OtherModuleNameAndInfo.Key.ToString(), OtherModulesPathMap)
690       Объявляет — const FString* OtherModuleLibraryNamePtr = OtherModulesPathMap.Find(OtherModuleNameAndInfo.Key);
692       Если (OtherModuleLibraryNamePtr && *OtherModuleLibraryNamePtr == LibraryToUnload)
694         Вызывает UE_LOGF(LogModuleManager, Verbose, "InternalFreeLibrary: cleaning up for module '%ls'", *OtherModuleNameAndInfo.Key.ToString())
697         Вызывает UnloadedModules.Add(OtherModuleNameAndInfo.Key)
701     Перебор — for (FName UnloadedModule : UnloadedModules)
703       Вызывает StaticallyLinkedModuleInitializers.Remove(UnloadedModule)
707     Вызывает DelayUnloadLibraries.Add(LibraryToUnload, UnloadedModules)
711     Вызывает OnModulesUnloadCallback.Broadcast(UnloadedModules)
716   Если (ModuleName != NAME_None)
718     Перебор — for (const TPair<FString, void*>& LibraryNameAndHandle : LibraryHandles)
720       Объявляет — const FString LibraryName = FPaths::ConvertRelativePathToFull(LibraryNameAndHandle.Key);
721       Объявляет — const TArray<FName> LoadedModules = GetLoadedModulesForLibrary(LibraryName);
722       Объявляет — const TArray<FName> LoadedLibraries = GetLoadedLibrariesForSharedLibrary(LibraryName);
724       Если (LoadedModules.IsEmpty() && LoadedLibraries.IsEmpty())
726         Вызывает UE_LOGF(LogModuleManager, Log, "InternalFreeLibrary: '%ls' is now unused", *LibraryName)
728         Вызывает InternalFreeLibrary(NAME_None, LibraryNameAndHandle.Value)
733   Ветка препроцессора — #else
734     Вызывает FPlatformProcess::FreeDllHandle(Handle)
```

<a id="sym-1200847"></a>

## FModuleManager::InternalFreeLibrary::__anon5e1a03540402

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 650 · function

```
FModuleManager::InternalFreeLibrary::__anon5e1a03540402()
```

Лямбда AST · строки 650–676

```
649 Захват лямбды — [&LibraryToUnload, this]
651 Если (!GEnableMergedLibraryUnloading)
653   Возвращает false
656 Если (DelayUnloadLibraries.Contains(LibraryToUnload))
658   Возвращает false
661 Если (GPersistentMergedLibraries.Len())
663   Объявляет — TArray<FString> PersistentLibraries;
664   Вызывает GPersistentMergedLibraries.ParseIntoArray(PersistentLibraries, TEXT(","))
666   Перебор — for (const FString& PersistentLibrary : PersistentLibraries)
668     Если (LibraryToUnload.Contains(PersistentLibrary))
670       Возвращает false
675 Возвращает true
```

<a id="sym-1200848"></a>

## FModuleManager::GetLoadedModulesForLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 740 · function

```
TArray<FName> FModuleManager::GetLoadedModulesForLibrary(const FString & LibraryFilename) const
```

AST · строки 740–754

```
742 Объявляет — TArray<FName> UsingModules;
744 Перебор — for (const TPair<FName, ModuleInfoRef>& ModuleNameAndInfo : Modules)
746   Объявляет — const ModuleInfoRef& ModuleInfo = ModuleNameAndInfo.Value;
747   Если (ModuleInfo->Module.IsValid() && !ModuleInfo->Filename.IsEmpty() && LibraryFilename == FPaths::ConvertRelativePathToFull(ModuleInfo->Filename))
749     Вызывает UsingModules.Add(ModuleNameAndInfo.Key)
753 Возвращает UsingModules
```

<a id="sym-1200849"></a>

## FModuleManager::GetLoadedLibrariesForSharedLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 756 · function

```
TArray<FName> FModuleManager::GetLoadedLibrariesForSharedLibrary(const FString & LibraryFilename) const
```

AST · строки 756–790

```
758 Объявляет — TArray<FName> UsingLibraries;
761 Перебор — for (const TPair<FString, TArray<FString>>& LibraryAndDependenciesPair : LibraryDependencies)
765   Объявляет — FString OtherLibraryFilename;
766   Перебор — for (const TPair<FString, void*>& LibraryHandlePair : LibraryHandles)
768     Если (LibraryHandlePair.Key.EndsWith(LibraryAndDependenciesPair.Key))
770       Записывает в OtherLibraryFilename значение LibraryHandlePair.Key
771       Выходит из ближайшего цикла или switch — break;
776   Если (!OtherLibraryFilename.IsEmpty())
778     Перебор — for (const FString& Dependency : LibraryAndDependenciesPair.Value)
780       Если (LibraryFilename.EndsWith(Dependency))
782         Вызывает UsingLibraries.Add(*OtherLibraryFilename)
783         Выходит из ближайшего цикла или switch — break;
789 Возвращает UsingLibraries
```

<a id="sym-1200850"></a>

## FModuleManager::GetAllSharedLibrariesForLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 792 · function

```
TArray<FName> FModuleManager::GetAllSharedLibrariesForLibrary(const FString & LibraryFilename) const
```

AST · строки 792–811

```
794 Объявляет — TArray<FName> AllSharedLibraries;
796 Перебор — for (const TPair<FString, TArray<FString>>& LibraryAndDependenciesPair : LibraryDependencies)
798   Если (LibraryFilename.EndsWith(LibraryAndDependenciesPair.Key))
800     Перебор — for (const FString& Dependency : LibraryAndDependenciesPair.Value)
802       Объявляет — const FString DependencyFilename = FPaths::Combine(FPlatformProcess::GetModulesDirectory(), Dependency);
803       Вызывает AllSharedLibraries.AddUnique(*FPaths::ConvertRelativePathToFull(DependencyFilename))
806     Выходит из ближайшего цикла или switch — break;
810 Возвращает AllSharedLibraries
```

<a id="sym-1200851"></a>

## FModuleManager::LogMergedLibraryUsage

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 817 · function

```
void FModuleManager::LogMergedLibraryUsage()
```

AST · строки 817–855

```
819 Перебор — for (const TPair<FString, void*>& LibraryNameAndHandle : LibraryHandles)
821   Объявляет — const FString LibraryName = FPaths::ConvertRelativePathToFull(LibraryNameAndHandle.Key);
822   Объявляет — const TArray<FName> LoadedModules = GetLoadedModulesForLibrary(LibraryName);
823   Объявляет — const TArray<FName> SharedLibraries = GetAllSharedLibrariesForLibrary(LibraryName);
824   Объявляет — const TArray<FName> LoadedLibraries = GetLoadedLibrariesForSharedLibrary(LibraryName);
826   Вызывает UE_LOGF(LogModuleManager, Log, "Merged library usage for '%ls'", *LibraryName)
828   Если (LoadedModules.Num())
830     Вызывает UE_LOGF(LogModuleManager, Log, "  %d modules loaded for this library", LoadedModules.Num())
831     Перебор — for (const FName& Module : LoadedModules)
833       Вызывает UE_LOGF(LogModuleManager, Log, "    '%ls'", *Module.ToString())
837   Если (SharedLibraries.Num())
839     Вызывает UE_LOGF(LogModuleManager, Log, "  depends on %d other libraries", SharedLibraries.Num())
840     Перебор — for (const FName& Library : SharedLibraries)
842       Вызывает UE_LOGF(LogModuleManager, Log, "    '%ls'", *Library.ToString())
846   Если (LoadedLibraries.Num())
848     Вызывает UE_LOGF(LogModuleManager, Log, "  %d other libraries depend on this library", LoadedLibraries.Num())
849     Перебор — for (const FName& Library : LoadedLibraries)
851       Вызывает UE_LOGF(LogModuleManager, Log, "    '%ls'", *Library.ToString())
```

<a id="sym-1200852"></a>

## FModuleManager::LoadAllModulesInMergedLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 857 · function

```
void FModuleManager::LoadAllModulesInMergedLibrary(FStringView LibraryName)
```

AST · строки 857–867

```
859 Перебор — for (const TPair<FName, ModuleInfoRef>& ModuleNameAndInfo : Modules)
861   Объявляет — const ModuleInfoRef& ModuleInfo = ModuleNameAndInfo.Value;
862   Если (ModuleInfo->Filename.Contains(LibraryName))
864     Вызывает LoadModule(ModuleNameAndInfo.Key)
```

<a id="sym-1200853"></a>

## FModuleManager::UnloadAllModulesInMergedLibrary

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 869 · function

```
void FModuleManager::UnloadAllModulesInMergedLibrary(FStringView LibraryName)
```

AST · строки 869–879

```
871 Перебор — for (const TPair<FName, ModuleInfoRef>& ModuleNameAndInfo : Modules)
873   Объявляет — const ModuleInfoRef& ModuleInfo = ModuleNameAndInfo.Value;
874   Если (ModuleInfo->Module.IsValid() && ModuleInfo->Filename.Contains(LibraryName))
876     Вызывает UnloadModule(ModuleNameAndInfo.Key, false, true)
```

<a id="sym-1200854"></a>

## FModuleManager::OnObjectCleanup

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 885 · function

```
void FModuleManager::OnObjectCleanup()
```

AST · строки 885–922

```
887 Ветка препроцессора — #if UE_MERGED_MODULES
890   Цикл — for (auto LibraryAndModulesIterator = DelayUnloadLibraries.CreateIterator(); LibraryAndModulesIterator; ++LibraryAndModulesIterator)
893     Если (ensure(CheckLiveObjectsInModulesCallback.IsBound()) && !CheckLiveObjectsInModulesCallback.Execute(LibraryAndModulesIterator.Value()))
895       Объявляет — void** HandlePtr = LibraryHandles.Find(LibraryAndModulesIterator.Key());
896       Если (HandlePtr)
898         Вызывает UE_LOGF(LogModuleManager, Log, "OnObjectCleanup: unloading dynamic library '%ls'", *LibraryAndModulesIterator.Key())
900         Вызывает AutoRTFM::UnreachableIfClosed()
903         Вызывает OnLibraryUnmountCallback.Broadcast()
905         Ветка препроцессора — #if UE_DELEGATE_CHECK_LIFETIME
906           Вызывает FMulticastDelegateTracker::CheckForStaleDelegatesInModules(LibraryAndModulesIterator.Value())
909         Объявляет — const uint64_t InitialMemUsed = FPlatformMemory::GetMemoryUsedFast();
910         Вызывает FPlatformProcess::FreeDllHandle(*HandlePtr)
911         Объявляет — const uint64_t FinalMemUsed = FPlatformMemory::GetMemoryUsedFast();
913         Вызывает UE_LOGF(LogModuleManager, Verbose, "OnObjectCleanup: freed about %llu KB", (InitialMemUsed - FinalMemUsed) / 1024)
914         Вызывает LibraryHandles.Remove(LibraryAndModulesIterator.Key())
917       Вызывает LibraryAndModulesIterator.RemoveCurrent()
```

<a id="sym-1200855"></a>

## FModuleManager::LoadModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 924 · function

```
IModuleInterface * FModuleManager::LoadModule(const FName InModuleName,ELoadModuleFlags InLoadModuleFlags)
```

AST · строки 924–928

```
926 Объявляет — EModuleLoadResult FailureReason = EModuleLoadResult::Success;
927 Возвращает GetOrLoadModule(InModuleName, FailureReason, InLoadModuleFlags)
```

<a id="sym-1200856"></a>

## FModuleManager::GetOrLoadModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 930 · function

```
IModuleInterface * FModuleManager::GetOrLoadModule(const FName InModuleName,EModuleLoadResult & OutFailureReason,ELoadModuleFlags InLoadModuleFlags)
```

AST · строки 930–952

```
932 Вызывает LLM_SCOPE_BYNAME(TEXT("Modules"))
935 Объявляет — IModuleInterface* Module = GetModule(InModuleName);
936 Если (Module)
938   Возвращает Module
940 Иначе
940   Если (!IsInGameThread())
942     Записывает в OutFailureReason значение EModuleLoadResult::NotLoadedByGameThread
943     Возвращает Module
946 Объявляет — IModuleInterface* Result = LoadModuleWithFailureReason(InModuleName, OutFailureReason, InLoadModuleFlags);
949 Вызывает checkSlow((Result != nullptr) == IsModuleLoaded(InModuleName))
951 Возвращает Result
```

<a id="sym-1200857"></a>

## LexToString

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 954 · function

```
const TCHAR * LexToString(EModuleLoadResult LoadResult)
```

AST · строки 954–966

```
956 Выбор ветви — switch (LoadResult)
958   Ветка EModuleLoadResult::Success
958     Возвращает TEXT("Success")
959   Ветка EModuleLoadResult::FileNotFound
959     Возвращает TEXT("FileNotFound")
960   Ветка EModuleLoadResult::FileIncompatible
960     Возвращает TEXT("FileIncompatible")
961   Ветка EModuleLoadResult::CouldNotBeLoadedByOS
961     Возвращает TEXT("CouldNotBeLoadedByOS")
962   Ветка EModuleLoadResult::FailedToInitialize
962     Возвращает TEXT("FailedToInitialize")
963   Ветка EModuleLoadResult::NotLoadedByGameThread
963     Возвращает TEXT("NotLoadedByGameThread")
964   Ветка default
964     Возвращает TEXT("<Unknown>")
```

<a id="sym-1200858"></a>

## FModuleManager::LoadModuleChecked

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 968 · function

```
IModuleInterface & FModuleManager::LoadModuleChecked(const FName InModuleName)
```

Границы Ctags · строки 968–979

```
970 Объявляет — EModuleLoadResult FailureReason = EModuleLoadResult::Success;
971 Объявляет — IModuleInterface* Module = GetOrLoadModule(InModuleName, FailureReason, ELoadModuleFlags::LogFailures);
973 Вызывает checkf(Module, TEXT("ModuleName=%s, Failure=%s, IsInGameThread=%s"), *InModuleName.ToString(), LexToString(FailureReason), IsInGameThread() ? TEXT("Yes") : TEXT("No"))
978 Возвращает *Module
```

<a id="sym-1200859"></a>

## FModuleManager::LoadModuleWithFailureReason

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 981 · function

```
IModuleInterface * FModuleManager::LoadModuleWithFailureReason(const FName InModuleName,EModuleLoadResult & OutFailureReason,ELoadModuleFlags InLoadModuleFlags)
```

AST с фрагментами · строки 981–1315

```
983 Объявляет — IModuleInterface* LoadedModule = nullptr;
984 Записывает в OutFailureReason значение EModuleLoadResult::Success
989 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
990   Вызывает WarnIfItWasntSafeToLoadHere(InModuleName)
994 Объявляет — ModuleInfoPtr FoundModulePtr = FindModule(InModuleName);
996 Объявляет — const auto EnsureModuleFilename = [this, InModuleName, &FoundModulePtr]() { #if UE_MERGED_MODULES ModuleInfoRef ModuleInfo = FoundModulePtr.ToSharedRef(); if (ModuleInfo->Filename.IsEmpty() || !FPlatformProcess::ModuleExists(ModuleInfo->Filename)) { TMap<FName, FString> ModulePathMap; FindModulePaths(*InModuleName.ToString(), ModulePathMap); if (ModulePathMap.Num() == 1) { ModuleInfo->Filename = MoveTemp(TMap<FName, FString>::TIterator(ModulePathMap).Value()); } } #endif // UE_MERGED_MODULES };
1012 Если (FoundModulePtr.IsValid())
1014   Записывает в LoadedModule значение FoundModulePtr->Module.Get()
1016   Если (LoadedModule)
1018     Вызывает EnsureModuleFilename()
1023     Возвращает LoadedModule
1027 Вызывает UE_LOGF(LogModuleManager, Verbose, "LoadModuleWithFailureReason %ls", *InModuleName.ToString())
1034 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Loading Module %s"), *InModuleName.ToString())
1035 Объявляет — FScopedBootTiming BootTimingScope("LoadModule");
1036 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Module Load"), STAT_ModuleLoad, STATGROUP_LoadTime)
1037 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1038   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, LoadModule, CpuChannel) << LoadModule.Name(*InModuleName.ToString())
1042 Ветка препроцессора — #if STATS
1044   Объявляет — static FString Module = "Module";
1045   Объявляет — const FString LongName = Module / InModuleName.GetPlainNameString();
1046   Объявляет — const TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_UObjects>( LongName );
1047   Объявляет — FScopeCycleCounter CycleCounter( StatId );
1050 Если (!FoundModulePtr.IsValid())
1053   Вызывает AddModule(InModuleName)
1056   Записывает в FoundModulePtr значение FindModule(InModuleName)
1066 Объявляет — ModuleInfoRef ModuleInfo = FoundModulePtr.ToSharedRef();
1073 Вызывает checkf((!ModuleInfo->bWasUnloadedAtShutdown), TEXT("Attempted to load module '%s' that was already unloaded at shutdown.  FModuleManager::LoadModule() was called to load a module that was previously loaded, and was unloaded at shutdown time.  If this assert goes off, you're trying to load a module during the shutdown phase that was already cleaned up.  The easiest way to fix this is to change your code to query for an already-loaded module instead of trying to load it directly."), *InModuleName.ToString())
1077 Объявляет — const auto InitializeModule = [this, InModuleName, InLoadModuleFlags, &ModuleInfo, &LoadedModule, &OutFailureReason, &EnsureModuleFilename](const FInitializeStaticallyLinkedModule* ModuleInitializerPtr) { const FInitializeStaticallyLinkedModule& ModuleInitializer(*ModuleInitializerPtr); // Initialize the module! ModuleInfo->Module = TUniquePtr<IModuleInterface>(ModuleInitializer.Execute()); if (ModuleInfo->Module.IsValid()) { FScopedBootTiming BootScope("LoadModule  - ", InModuleName); TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("LoadModule - %s"), *InModuleName.ToString()); { // Defer String Table find/load during CDO registration, as it may happen // before StartupModule has had a chance to load the String Table IStringTableEngineBridge::FScopedDeferFindOrLoad DeferStringTableFindOrLoad; ProcessLoadedObjectsCallback.Broadcast(InModuleName, bCanProcessNewlyLoadedObjects); } // Startup the module { #if CPUPROFILERTRACE_ENABLED UE_TRACE_LOG_SCOPED_T(Cpu, StartupModule, CpuChannel) << StartupModule.Name(*InModuleName.ToString()); #endif // CPUPROFILERTRACE_ENABLED ModuleInfo->Module->StartupModule(); } // The module might try to load other dependent modules in StartupModule. In this case, we want those modules shut down AFTER this one because we may still depend on the module at shutdown. ModuleInfo->LoadOrder = FModuleInfo::CurrentLoadOrder++; // It's now ok for other threads to use the module.
			ModuleInfo->bIsReady = true;

			// Module was started successfully!  Fire callbacks.
			ModulesChangedEvent.Broadcast(InModuleName, EModuleChangeReason::ModuleLoaded);

			// Set the return parameter
			EnsureModuleFilename();
			LoadedModule = ModuleInfo->Module.Get();
		}
		else
		{
			UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None,
				LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because InitializeModule function failed (returned nullptr.)", *InModuleName.ToString()); OutFailureReason = EModuleLoadResult::FailedToInitialize; } };
1128 Вызывает ProcessPendingStaticallyLinkedModuleInitializers()
1129 Объявляет — const FInitializeStaticallyLinkedModule* ModuleInitializerPtr = StaticallyLinkedModuleInitializers.Find(InModuleName);
1130 Если (ModuleInitializerPtr != nullptr)
1132   Вызывает InitializeModule(ModuleInitializerPtr)
1134 Ветка препроцессора — #if IS_MONOLITHIC
1135   Операция — else { // Monolithic builds that do not have the initializer were *not found* during the build step, so return FileNotFound // (FileNotFound is an acceptable error in some case - ie loading a content only project) UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Module '%ls' not found - its StaticallyLinkedModuleInitializers function is null.", *InModuleName.ToString())
1142   Записывает в OutFailureReason значение EModuleLoadResult::FileNotFound
1143   Фрагмент с неоднозначным синтаксисом — }
1144   Ветка препроцессора — #else
1145     Операция — else { // Make sure that any UObjects that need to be registered were already processed before we go and // load another module. We just do this so that we can easily tell whether UObjects are present // in the module being loaded. if (bCanProcessNewlyLoadedObjects) { // Defer String Table find/load during CDO registration, as it may happen // before StartupModule has had a chance to load the String Table IStringTableEngineBridge::FScopedDeferFindOrLoad DeferStringTableFindOrLoad; ProcessLoadedObjectsCallback.Broadcast(NAME_None, bCanProcessNewlyLoadedObjects); } // Try to dynamically load the DLL UE_LOGF(LogModuleManager, Verbose, "ModuleManager: Load Module '%ls' DLL '%ls'", *InModuleName.ToString(), *ModuleInfo->Filename)
1163     Если (ModuleInfo->Filename.IsEmpty() || !FPlatformProcess::ModuleExists(ModuleInfo->Filename))
1165       Объявляет — TMap<FName, FString> ModulePathMap;
1166       Вызывает FindModulePaths(*InModuleName.ToString(), ModulePathMap)
1168       Если (ModulePathMap.Num() != 1)
1170         Вызывает UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls'  - %d instances of that module name found.", *InModuleName.ToString(), ModulePathMap.Num())
1173         Записывает в OutFailureReason значение EModuleLoadResult::FileNotFound
1174         Возвращает nullptr
1177       Записывает в ModuleInfo->Filename значение MoveTemp(TMap<FName, FString>::TIterator(ModulePathMap).Value())
1181     Объявляет — const FString ModuleFileToLoad = FPaths::ConvertRelativePathToFull(ModuleInfo->Filename);
1184     Записывает в ModuleInfo->Handle значение nullptr
1187     Если (FPlatformProcess::ModuleExists(ModuleFileToLoad))
1189       Записывает в ModuleInfo->Handle значение InternalLoadLibrary(InModuleName, ModuleFileToLoad)
1191       Если (ModuleInfo->Handle != nullptr)
1193         Ветка препроцессора — #if UE_MERGED_MODULES
1196           Вызывает ProcessPendingStaticallyLinkedModuleInitializers()
1197           Объявляет — const FInitializeStaticallyLinkedModule* MergedModuleInitializerPtr = StaticallyLinkedModuleInitializers.Find(InModuleName);
1198           Если (MergedModuleInitializerPtr != nullptr)
1200             Вызывает InitializeModule(MergedModuleInitializerPtr)
1208         Объявляет — IStringTableEngineBridge::FScopedDeferFindOrLoad DeferStringTableFindOrLoad;
1217         Вызывает ProcessLoadedObjectsCallback.Broadcast(InModuleName, bCanProcessNewlyLoadedObjects)
1222         Объявляет — FInitializeModuleFunctionPtr InitializeModuleFunctionPtr = FModuleInitializerEntry::FindModule(*InModuleName.ToString());
1224         Ветка препроцессора — #if !UE_MERGED_MODULES
1225           Если (!InitializeModuleFunctionPtr)
1228             Записывает в InitializeModuleFunctionPtr значение (FInitializeModuleFunctionPtr)FPlatformProcess::GetDllExport(ModuleInfo->Handle, TEXT("InitializeModule"))
1232         Если (InitializeModuleFunctionPtr != nullptr)
1234           Если ( ModuleInfo->Module.IsValid() )
1237             Записывает в LoadedModule значение ModuleInfo->Module.Get()
1239           Иначе
1242             Записывает в ModuleInfo->Module значение TUniquePtr<IModuleInterface>(InitializeModuleFunctionPtr())
1244             Если (ModuleInfo->Module.IsValid())
1248               Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1249                 Операция — UE_TRACE_LOG_SCOPED_T(Cpu, StartupModule, CpuChannel) << StartupModule.Name(*InModuleName.ToString())
1252               Вызывает ModuleInfo->Module->StartupModule()
1256               Записывает в ModuleInfo->LoadOrder значение FModuleInfo::CurrentLoadOrder++
1259               Записывает в ModuleInfo->bIsReady значение true
1262               Вызывает ModulesChangedEvent.Broadcast(InModuleName, EModuleChangeReason::ModuleLoaded)
1265               Вызывает EnsureModuleFilename()
1266               Записывает в LoadedModule значение ModuleInfo->Module.Get()
1268             Иначе
1270               Вызывает UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because InitializeModule function failed (returned nullptr.)", *ModuleFileToLoad)
1273               Вызывает InternalFreeLibrary(InModuleName, ModuleInfo->Handle)
1274               Записывает в ModuleInfo->Handle значение nullptr
1275               Записывает в OutFailureReason значение EModuleLoadResult::FailedToInitialize
1280         Ветка препроцессора — #if !UE_MERGED_MODULES
1283           Операция — else { UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because InitializeModule function was not found.", *ModuleFileToLoad)
1288           Вызывает InternalFreeLibrary(InModuleName, ModuleInfo->Handle)
1289           Записывает в ModuleInfo->Handle значение nullptr
1290           Записывает в OutFailureReason значение EModuleLoadResult::FailedToInitialize
1291           Фрагмент с неоднозначным синтаксисом — }
1296       Иначе
1298         Вызывает UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because the file couldn't be loaded by the OS.", *ModuleFileToLoad)
1301         Записывает в OutFailureReason значение EModuleLoadResult::CouldNotBeLoadedByOS
1304     Иначе
1306       Вызывает UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because the file '%ls' was not found.", *InModuleName.ToString(), *ModuleFileToLoad)
1309       Записывает в OutFailureReason значение EModuleLoadResult::FileNotFound
1311   Фрагмент с неоднозначным синтаксисом — }
1314 Возвращает LoadedModule
```

<a id="sym-1200860"></a>

## FModuleManager::LoadModuleWithFailureReason::__anon5e1a03540502

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 997 · function

```
FModuleManager::LoadModuleWithFailureReason::__anon5e1a03540502()
```

Лямбда AST · строки 997–1010

```
996 Захват лямбды — [this, InModuleName, &FoundModulePtr]
998 Ветка препроцессора — #if UE_MERGED_MODULES
999   Объявляет — ModuleInfoRef ModuleInfo = FoundModulePtr.ToSharedRef();
1000   Если (ModuleInfo->Filename.IsEmpty() || !FPlatformProcess::ModuleExists(ModuleInfo->Filename))
1002     Объявляет — TMap<FName, FString> ModulePathMap;
1003     Вызывает FindModulePaths(*InModuleName.ToString(), ModulePathMap)
1004     Если (ModulePathMap.Num() == 1)
1006       Записывает в ModuleInfo->Filename значение MoveTemp(TMap<FName, FString>::TIterator(ModulePathMap).Value())
```

<a id="sym-1200861"></a>

## FModuleManager::LoadModuleWithFailureReason::__anon5e1a03540602

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1078 · function

```
FModuleManager::LoadModuleWithFailureReason::__anon5e1a03540602(const FInitializeStaticallyLinkedModule* ModuleInitializerPtr)
```

Лямбда AST с фрагментами · строки 1078–1126

```
1077 Захват лямбды — [this, InModuleName, InLoadModuleFlags, &ModuleInfo, &LoadedModule, &OutFailureReason, &EnsureModuleFilename]
1079 Объявляет — const FInitializeStaticallyLinkedModule& ModuleInitializer(*ModuleInitializerPtr);
1082 Записывает в ModuleInfo->Module значение TUniquePtr<IModuleInterface>(ModuleInitializer.Execute())
1084 Если (ModuleInfo->Module.IsValid())
1086   Объявляет — FScopedBootTiming BootScope("LoadModule  - ", InModuleName);
1087   Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("LoadModule - %s"), *InModuleName.ToString())
1092   Объявляет — IStringTableEngineBridge::FScopedDeferFindOrLoad DeferStringTableFindOrLoad;
1094   Вызывает ProcessLoadedObjectsCallback.Broadcast(InModuleName, bCanProcessNewlyLoadedObjects)
1099   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1100     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, StartupModule, CpuChannel) << StartupModule.Name(*InModuleName.ToString())
1103   Вызывает ModuleInfo->Module->StartupModule()
1107   Записывает в ModuleInfo->LoadOrder значение FModuleInfo::CurrentLoadOrder++
1110   Записывает в ModuleInfo->bIsReady значение true
1113   Вызывает ModulesChangedEvent.Broadcast(InModuleName, EModuleChangeReason::ModuleLoaded)
1116   Вызывает EnsureModuleFilename()
1117   Записывает в LoadedModule значение ModuleInfo->Module.Get()
1119 Иначе
1121   Вызывает UE_CLOGF((InLoadModuleFlags & ELoadModuleFlags::LogFailures) != ELoadModuleFlags::None, LogModuleManager, Warning, "ModuleManager: Unable to load module '%ls' because InitializeModule function failed (returned nullptr.)", *InModuleName.ToString())
1124   Записывает в OutFailureReason значение EModuleLoadResult::FailedToInitialize
```

<a id="sym-1200862"></a>

## FModuleManager::UnloadModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1317 · function

```
bool FModuleManager::UnloadModule(const FName InModuleName,bool bIsShutdown,bool bAllowUnloadCode)
```

AST · строки 1317–1407

```
1319 Вызывает UE_LOGF(LogModuleManager, Verbose, "UnloadModule %ls %d", *InModuleName.ToString(), bAllowUnloadCode)
1322 Объявляет — ModuleInfoPtr ModuleInfoPtr = FindModule(InModuleName);
1323 Если ( ModuleInfoPtr.IsValid() )
1325   Объявляет — FModuleInfo& ModuleInfo = *ModuleInfoPtr;
1328   Если ( ModuleInfo.Module.IsValid() )
1332     Если (AutoRTFM::IsClosed())
1334       Вызывает AutoRTFM::OnCommit([this, InModuleName, bIsShutdown, bAllowUnloadCode] { this->UnloadModule(InModuleName, bIsShutdown, bAllowUnloadCode); })
1338       Возвращает true
1342     Записывает в ModuleInfo.bIsReady значение false
1345     Вызывает ModuleInfo.Module->ShutdownModule()
1348     Вызывает ModuleInfo.Module.Reset()
1350     Ветка препроцессора — #if IS_MONOLITHIC
1352       Ветка препроцессора — #if UE_DELEGATE_CHECK_LIFETIME
1353         Вызывает FMulticastDelegateTracker::CheckForStaleDelegatesInModules({ InModuleName })
1356       Ветка препроцессора — #else
1358         Ветка препроцессора — #if UE_MERGED_MODULES
1360           Если (ModuleInfo.Handle == nullptr)
1362             Объявляет — void** HandlePtr = LibraryHandles.Find(ModuleInfo.Filename);
1363             Если (HandlePtr)
1365               Записывает в ModuleInfo.Handle значение *HandlePtr
1370         Если ( ModuleInfo.Handle != nullptr )
1376           Если ( !bIsShutdown && bAllowUnloadCode )
1379             Вызывает InternalFreeLibrary( InModuleName, ModuleInfo.Handle )
1381           Записывает в ModuleInfo.Handle значение nullptr
1388     Если ( bIsShutdown )
1390       Записывает в ModuleInfo.bWasUnloadedAtShutdown значение true
1396     Иначе
1399       Вызывает ModulesChangedEvent.Broadcast( InModuleName, EModuleChangeReason::ModuleUnloaded )
1402     Возвращает true
1406 Возвращает false
```

<a id="sym-1200863"></a>

## FModuleManager::UnloadModule::__anon5e1a03540702

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1335 · function

```
FModuleManager::UnloadModule::__anon5e1a03540702
```

Лямбда AST · строки 1335–1337

```
1334 Захват лямбды — [this, InModuleName, bIsShutdown, bAllowUnloadCode]
1336 Вызывает this->UnloadModule(InModuleName, bIsShutdown, bAllowUnloadCode)
```

<a id="sym-1200864"></a>

## FModuleManager::AbandonModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1409 · function

```
void FModuleManager::AbandonModule(const FName InModuleName)
```

AST · строки 1409–1436

```
1412 Объявляет — ModuleInfoPtr ModuleInfoPtr = FindModule(InModuleName);
1413 Если ( ModuleInfoPtr.IsValid() )
1415   Объявляет — FModuleInfo& ModuleInfo = *ModuleInfoPtr;
1418   Если ( ModuleInfo.Module.IsValid() )
1421     Записывает в ModuleInfo.bIsReady значение false
1424     Вызывает ModuleInfo.Module->ShutdownModule()
1430     Вызывает ModuleInfo.Module.Reset()
1433     Вызывает ModulesChangedEvent.Broadcast( InModuleName, EModuleChangeReason::ModuleUnloaded )
```

<a id="sym-1200865"></a>

## FModuleManager::UnloadModulesAtShutdown

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1438 · function

```
void FModuleManager::UnloadModulesAtShutdown()
```

AST · строки 1438–1496

```
1440 Вызывает ensure(IsInGameThread())
1442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnloadModulesAtShutdown)
1444 Операция — struct FModulePair { FName ModuleName; int32 LoadOrder; IModuleInterface* Module; FModulePair(FName InModuleName, int32 InLoadOrder, IModuleInterface* InModule) : ModuleName(InModuleName) , LoadOrder(InLoadOrder) , Module(InModule) { check(LoadOrder > 0); // else was never initialized } bool operator<(const FModulePair& Other) const { return LoadOrder > Other.LoadOrder; //intentionally backwards, we want the last loaded module first } }
1462 Объявляет — TArray<FModulePair> ModulesToUnload;
1464 Перебор — for (const auto& ModuleIt : Modules)
1466   Объявляет — ModuleInfoRef ModuleInfo( ModuleIt.Value );
1469   Если ( ModuleInfo->Module.IsValid() )
1472     Если ( ModuleInfo->Module->SupportsAutomaticShutdown() )
1474       Вызывает ModulesToUnload.Emplace(ModuleIt.Key, ModuleIt.Value->LoadOrder, ModuleInfo->Module.Get())
1479 Вызывает ModulesToUnload.Sort()
1482 Перебор — for (FModulePair& ModuleToUnload : ModulesToUnload)
1484   Вызывает ModuleToUnload.Module->PreUnloadCallback()
1485   Записывает в ModuleToUnload.Module значение nullptr
1489 Перебор — for (FModulePair& ModuleToUnload : ModulesToUnload)
1491   Вызывает UE_LOGF(LogModuleManager, Verbose, "Shutting down and abandoning module %ls (%d)", *ModuleToUnload.ModuleName.ToString(), ModuleToUnload.LoadOrder)
1492   Объявляет — const bool bIsShutdown = true;
1493   Вызывает UnloadModule(ModuleToUnload.ModuleName, bIsShutdown)
1494   Вызывает UE_LOGF(LogModuleManager, Verbose, "Returned from UnloadModule.")
```

<a id="sym-1200866"></a>

## FModuleManager::UnloadModulesAtShutdown::FModulePair::FModulePair

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1449 · function

```
FModuleManager::UnloadModulesAtShutdown::FModulePair::FModulePair(FName InModuleName,int32 InLoadOrder,IModuleInterface * InModule)
```

AST · строки 1449–1455

```
1450 Инициализирует — : ModuleName(InModuleName) , LoadOrder(InLoadOrder) , Module(InModule)
1454 Вызывает check(LoadOrder > 0)
```

<a id="sym-1200867"></a>

## FModuleManager::UnloadModulesAtShutdown::FModulePair::operator <

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1456 · function

```
bool FModuleManager::UnloadModulesAtShutdown::FModulePair::operator <(const FModulePair & Other) const
```

Результат определяет оператор > для левого операнда LoadOrder и правого операнда Other.LoadOrder.

AST · строки 1456–1459

```
1458 Возвращает LoadOrder > Other.LoadOrder
```

<a id="sym-1200868"></a>

## FModuleManager::GetModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1498 · function

```
IModuleInterface * FModuleManager::GetModule(const FName InModuleName)
```

AST · строки 1498–1523

```
1501 Объявляет — ModuleInfoPtr ModuleInfo = FindModule(InModuleName);
1503 Если (!ModuleInfo.IsValid())
1505   Возвращает nullptr
1510 Если ( ModuleInfo->bIsReady || IsInGameThread() )
1512   Возвращает ModuleInfo->Module.Get()
1515 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1519   Вызывает UE_LOGF(LogModuleManager, Warning, "GetModule racing against IsReady: %ls", *InModuleName.ToString())
1522 Возвращает nullptr
```

<a id="sym-1200869"></a>

## FModuleManager::IsModuleSafeToUse

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1525 · function

```
bool FModuleManager::IsModuleSafeToUse(const FName InModuleName) const
```

AST · строки 1525–1559

```
1527 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
1529 Если (bIsLoadingDynamicLibrary)
1532   Возвращает true
1535 Если (!ModulePathsCache.Contains(InModuleName))
1538   Возвращает true
1541 Ветка препроцессора — #if UE_MERGED_MODULES
1542   Объявляет — const FString& ModuleLibrary = ModulePathsCache[InModuleName];
1543   Если (LibraryHandles.Contains(ModuleLibrary))
1546     Возвращает true
1550   Возвращает false
1552   Ветка препроцессора — #else
1555     Возвращает IsModuleLoaded(InModuleName)
```

<a id="sym-1200870"></a>

## FModuleManager::Exec_Dev

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1561 · function

```
bool FModuleManager::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1561–1686

```
1563 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1564   Если ( FParse::Command( &Cmd, TEXT( "Module" ) ) )
1567     Если ( FParse::Command( &Cmd, TEXT( "List" ) ) )
1569       Если ( Modules.Num() > 0 )
1571         Вызывает Ar.Logf( TEXT( "Listing all %i known modules:\n" ), Modules.Num() )
1573         Объявляет — TArray< FString > StringsToDisplay;
1574         Цикл — for( FModuleMap::TConstIterator ModuleIt( Modules ); ModuleIt; ++ModuleIt )
1576           Вызывает StringsToDisplay.Add( FString::Printf( TEXT( "    %s [File: %s] [Loaded: %s]" ), *ModuleIt.Key().ToString(), *ModuleIt.Value()->Filename, ModuleIt.Value()->Module.IsValid() != false? TEXT( "Yes" ) : TEXT( "No" ) ) )
1584         Вызывает StringsToDisplay.Sort()
1587         Цикл — for( TArray< FString >::TConstIterator StringIt( StringsToDisplay ); StringIt; ++StringIt )
1589           Вызывает Ar.Log( *StringIt )
1592       Иначе
1594         Вызывает Ar.Logf( TEXT( "No modules are currently known." ), Modules.Num() )
1597       Возвращает true
1600     Ветка препроцессора — #if !IS_MONOLITHIC
1602       Объявляет — else if( FParse::Command( &Cmd, TEXT( "Load" ) ) )
1604       Объявляет — const FString ModuleNameStr = FParse::Token( Cmd, 0 );
1605       Если ( !ModuleNameStr.IsEmpty() )
1607         Объявляет — const FName ModuleName( *ModuleNameStr );
1608         Если ( !IsModuleLoaded( ModuleName ) )
1610           Вызывает Ar.Logf( TEXT( "Loading module" ) )
1611           Вызывает LoadModuleWithCallback( ModuleName, Ar )
1613         Иначе
1615           Вызывает Ar.Logf( TEXT( "Module is already loaded." ) )
1618       Иначе
1620         Вызывает Ar.Logf( TEXT( "Please specify a module name to load." ) )
1623       Возвращает true
1628       Объявляет — else if( FParse::Command( &Cmd, TEXT( "Unload" ) ) )
1630       Объявляет — const FString ModuleNameStr = FParse::Token( Cmd, 0 );
1631       Если ( !ModuleNameStr.IsEmpty() )
1633         Объявляет — const FName ModuleName( *ModuleNameStr );
1635         Если ( IsModuleLoaded( ModuleName ) )
1637           Вызывает Ar.Logf( TEXT( "Unloading module." ) )
1638           Вызывает UnloadOrAbandonModuleWithCallback( ModuleName, Ar )
1640         Иначе
1642           Вызывает Ar.Logf( TEXT( "Module is not currently loaded." ) )
1645       Иначе
1647         Вызывает Ar.Logf( TEXT( "Please specify a module name to unload." ) )
1650       Возвращает true
1655       Объявляет — else if( FParse::Command( &Cmd, TEXT( "Reload" ) ) )
1657       Объявляет — const FString ModuleNameStr = FParse::Token( Cmd, 0 );
1658       Если ( !ModuleNameStr.IsEmpty() )
1660         Объявляет — const FName ModuleName( *ModuleNameStr );
1662         Если ( IsModuleLoaded( ModuleName ) )
1664           Вызывает Ar.Logf( TEXT( "Reloading module.  (Module is currently loaded.)" ) )
1665           Вызывает UnloadOrAbandonModuleWithCallback( ModuleName, Ar )
1667         Иначе
1669           Вызывает Ar.Logf( TEXT( "Reloading module.  (Module was not loaded.)" ) )
1672         Если ( !IsModuleLoaded( ModuleName ) )
1674           Вызывает Ar.Logf( TEXT( "Reloading module" ) )
1675           Вызывает LoadModuleWithCallback( ModuleName, Ar )
1679       Возвращает true
1685 Возвращает false
```

<a id="sym-1200871"></a>

## FModuleManager::QueryModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1688 · function

```
bool FModuleManager::QueryModule(const FName InModuleName,FModuleStatus & OutModuleStatus) const
```

AST · строки 1688–1709

```
1691 Объявляет — TSharedPtr<const FModuleInfo, ESPMode::ThreadSafe> ModuleInfoPtr = FindModule(InModuleName);
1693 Если (!ModuleInfoPtr.IsValid())
1696   Возвращает false
1699 Записывает в OutModuleStatus.Name значение InModuleName.ToString()
1700 Записывает в OutModuleStatus.FilePath значение FPaths::ConvertRelativePathToFull(ModuleInfoPtr->Filename)
1701 Записывает в OutModuleStatus.bIsLoaded значение ModuleInfoPtr->Module.IsValid()
1703 Если ( OutModuleStatus.bIsLoaded )
1705   Записывает в OutModuleStatus.bIsGameModule значение ModuleInfoPtr->Module->IsGameModule()
1708 Возвращает true
```

<a id="sym-1200872"></a>

## FModuleManager::QueryModules

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1711 · function

```
void FModuleManager::QueryModules(TArray<FModuleStatus> & OutModuleStatuses) const
```

AST · строки 1711–1732

```
1713 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
1714 Вызывает OutModuleStatuses.Reset(Modules.Num())
1716 Перебор — for (const TPair<FName, ModuleInfoRef>& ModuleIt : Modules)
1718   Объявляет — const FModuleInfo& CurModule = *ModuleIt.Value;
1720   Объявляет — FModuleStatus ModuleStatus;
1721   Записывает в ModuleStatus.Name значение ModuleIt.Key.ToString()
1722   Записывает в ModuleStatus.FilePath значение FPaths::ConvertRelativePathToFull(CurModule.Filename)
1723   Записывает в ModuleStatus.bIsLoaded значение CurModule.Module.IsValid()
1725   Если ( ModuleStatus.bIsLoaded )
1727     Записывает в ModuleStatus.bIsGameModule значение CurModule.Module->IsGameModule()
1730   Вызывает OutModuleStatuses.Add(MoveTemp(ModuleStatus))
```

<a id="sym-1200873"></a>

## FModuleManager::GetModuleFilename

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1735 · function

```
FString FModuleManager::GetModuleFilename(FName ModuleName) const
```

AST · строки 1735–1738

```
1737 Возвращает FindModuleChecked(ModuleName)->Filename
```

<a id="sym-1200874"></a>

## FModuleManager::SetModuleFilename

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1740 · function

```
void FModuleManager::SetModuleFilename(FName ModuleName,const FString & Filename)
```

AST · строки 1740–1749

```
1742 Объявляет — auto Module = FindModuleChecked(ModuleName);
1743 Записывает в Module->Filename значение Filename
1745 Если (Module->OriginalFilename.IsEmpty())
1747   Записывает в Module->OriginalFilename значение Filename
```

<a id="sym-1200875"></a>

## FModuleManager::HasAnyOverridenModuleFilename

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1751 · function

```
bool FModuleManager::HasAnyOverridenModuleFilename() const
```

AST · строки 1751–1763

```
1753 Объявляет — FScopeLock Lock(&ModulesCriticalSection);
1754 Перебор — for (const TPair<FName, ModuleInfoRef>& ModuleIt : Modules)
1756   Объявляет — const FModuleInfo& CurModule = *ModuleIt.Value;
1757   Если (!CurModule.OriginalFilename.IsEmpty() && CurModule.Filename != CurModule.OriginalFilename)
1759     Возвращает true
1762 Возвращает false
```

<a id="sym-1200876"></a>

## FModuleManager::SaveCurrentStateForBootstrap

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1765 · function

```
void FModuleManager::SaveCurrentStateForBootstrap(const TCHAR * Filename)
```

AST · строки 1765–1775

```
1767 Объявляет — TArray<uint8> FileContent;
1770 Объявляет — FMemoryWriter MemoryWriter(FileContent, true);
1771 Вызывает FModuleManager::Get().SerializeStateForBootstrap_Impl(MemoryWriter)
1774 Вызывает FFileHelper::SaveArrayToFile(FileContent, Filename)
```

<a id="sym-1200877"></a>

## operator <<

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1777 · function

```
FArchive & operator <<(FArchive & Ar,FModuleManager & ModuleManager)
```

Границы Ctags · строки 1777–1787

```
1779 Операция — Ar << ModuleManager.ModulePathsCache
1780 Операция — Ar << ModuleManager.PendingEngineBinariesDirectories
1781 Операция — Ar << ModuleManager.PendingGameBinariesDirectories
1782 Операция — Ar << ModuleManager.EngineBinariesDirectories
1783 Операция — Ar << ModuleManager.GameBinariesDirectories
1784 Операция — Ar << ModuleManager.bExtraBinarySearchPathsAdded
1785 Операция — Ar << ModuleManager.BuildId
1786 Возвращает Ar
```

<a id="sym-1200878"></a>

## FModuleManager::SerializeStateForBootstrap_Impl

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1789 · function

```
void FModuleManager::SerializeStateForBootstrap_Impl(FArchive & Ar)
```

AST · строки 1789–1817

```
1797 Объявляет — TArray<FString> DllDirectories;
1798 Если (Ar.IsSaving())
1800   Объявляет — TMap<FName, FString> OutModulePaths;
1802   Вызывает FindModulePaths(TEXT("*"), OutModulePaths)
1804   Вызывает FPlatformProcess::GetDllDirectories(DllDirectories)
1807 Операция — Ar << *this
1808 Операция — Ar << DllDirectories
1810 Если (Ar.IsLoading())
1812   Перебор — for (const FString& DllDirectory : DllDirectories)
1814     Вызывает FPlatformProcess::AddDllDirectory(*DllDirectory)
```

<a id="sym-1200879"></a>

## FModuleManager::ResetModulePathsCache

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1820 · function

```
void FModuleManager::ResetModulePathsCache()
```

AST · строки 1820–1827

```
1822 Вызывает ModulePathsCache.Reset()
1825 Вызывает PendingEngineBinariesDirectories.Append(MoveTemp(EngineBinariesDirectories))
1826 Вызывает PendingGameBinariesDirectories .Append(MoveTemp(GameBinariesDirectories))
```

<a id="sym-1200880"></a>

## FModuleManager::FindModulePaths

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1830 · function

```
void FModuleManager::FindModulePaths(const TCHAR * NamePattern,TMap<FName,FString> & OutModulePaths) const
```

AST с фрагментами · строки 1830–1928

```
1832 Если (ModulePathsCache.Num() == 0)
1835   Если (!BuildId.IsSet())
1837     Объявляет — FString FileName = FModuleManifest::GetFileName(FPlatformProcess::GetModulesDirectory(), false);
1839     Объявляет — FModuleManifest Manifest;
1840     Если (!FModuleManifest::TryRead(FileName, Manifest))
1842       Вызывает UE_LOGF(LogModuleManager, Fatal, "Unable to read module manifest from '%ls'. Module manifests are generated at build time, and must be present to locate modules at runtime.", *FileName)
1845     Записывает в BuildId значение Manifest.BuildId
1849   Вызывает FindModulePathsInDirectory(FPlatformProcess::GetModulesDirectory(), false, ModulePathsCache)
1851   Ветка препроцессора — #if !WITH_EDITOR
1856     Если (FApp::GetBuildConfiguration() == EBuildConfiguration::DebugGame)
1858       Вызывает FindModulePathsInDirectory(FPlatformProcess::GetModulesDirectory(), true, ModulePathsCache)
1868 Если (PendingEngineBinariesDirectories.Num() > 0)
1870   Объявляет — TArray<FString> LocalPendingEngineBinariesDirectories = MoveTemp(PendingEngineBinariesDirectories);
1871   Вызывает check(PendingEngineBinariesDirectories.Num() == 0)
1873   Перебор — for (const FString& EngineBinaryDirectory : LocalPendingEngineBinariesDirectories)
1875     Вызывает FindModulePathsInDirectory(EngineBinaryDirectory, false, ModulePathsCache)
1878   Вызывает EngineBinariesDirectories.Append(MoveTemp(LocalPendingEngineBinariesDirectories))
1882 Если (PendingGameBinariesDirectories.Num() > 0)
1884   Объявляет — TArray<FString> LocalPendingGameBinariesDirectories = MoveTemp(PendingGameBinariesDirectories);
1885   Вызывает check(PendingGameBinariesDirectories.Num() == 0)
1887   Перебор — for (const FString& GameBinaryDirectory : LocalPendingGameBinariesDirectories)
1889     Вызывает FindModulePathsInDirectory(GameBinaryDirectory, true, ModulePathsCache)
1892   Вызывает GameBinariesDirectories.Append(MoveTemp(LocalPendingGameBinariesDirectories))
1896 Если (FCString::Strcmp(NamePattern, TEXT("*")) == 0)
1898   Записывает в OutModulePaths значение ModulePathsCache
1899   Завершает вызов без значения
1903 Если (FCString::Strchr(NamePattern, '*') == nullptr)
1905   Объявляет — FName Key(NamePattern, FNAME_Find);
1906   Если (Key != FName())
1908     Если (const FString* Value = ModulePathsCache.Find(Key))
1910       Вызывает OutModulePaths.Add(Key, *Value)
1914 Иначе
1917   Объявляет — FString KeyTemp;
1918   Вызывает KeyTemp.Reserve(256)
1919   Перебор — for (const TPair<FName, FString>& Pair : ModulePathsCache)
1921     Вызывает Pair.Key.ToString(KeyTemp)
1922     Если (KeyTemp.MatchesWildcard(NamePattern))
1924       Вызывает OutModulePaths.Add(Pair.Key, Pair.Value)
```

<a id="sym-1200881"></a>

## FModuleManager::FindModulePathsInDirectory

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1930 · function

```
void FModuleManager::FindModulePathsInDirectory(const FString & InDirectoryName,bool bIsGameDirectory,TMap<FName,FString> & OutModulePaths) const
```

AST · строки 1930–1966

```
1933 Объявляет — TArray<FString> SearchDirectoryNames;
1934 Вызывает IFileManager::Get().FindFilesRecursive(SearchDirectoryNames, *InDirectoryName, TEXT("*"), false, true)
1935 Вызывает SearchDirectoryNames.Insert(InDirectoryName, 0)
1938 Перебор — for (const FString& SearchDirectoryName : SearchDirectoryNames)
1940   Объявляет — FModuleManifest Manifest;
1941   Объявляет — FString Filename = FModuleManifest::GetFileName(SearchDirectoryName, bIsGameDirectory);
1942   Если (FModuleManifest::TryRead(Filename, Manifest))
1944     Если ((Manifest.BuildId == BuildId.GetValue() || SearchDirectoryName.Contains(TEXT("/Engine/Plugins/Bridge/"))))
1946       Ветка препроцессора — #if UE_MERGED_MODULES
1947         Записывает в LibraryDependencies значение Manifest.LibraryDependencies
1950       Перебор — for (const TPair<FString, FString>& Pair : Manifest.ModuleNameToFileName)
1952         Вызывает OutModulePaths.Add(FName(*Pair.Key), *FPaths::Combine(*SearchDirectoryName, *Pair.Value))
1955     Иначе
1957       Вызывает UE_LOGFMT(LogModuleManager, Log, "Skipping out-of-date modules in manifest '{Filename}' (BuildId {ModuleBuildId} != {BuildId}):", Filename, Manifest.BuildId, BuildId.GetValue())
1959       Перебор — for (const TPair<FString, FString>& Pair : Manifest.ModuleNameToFileName)
1961         Вызывает UE_LOGFMT(LogModuleManager, Log, "    Skipping module '{Filename}'.", *FPaths::Combine(*SearchDirectoryName, *Pair.Value))
```

<a id="sym-1200882"></a>

## FModuleManager::ProcessPendingStaticallyLinkedModuleInitializers

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1969 · function

```
void FModuleManager::ProcessPendingStaticallyLinkedModuleInitializers() const
```

AST · строки 1969–1987

```
1971 Если (PendingStaticallyLinkedModuleInitializers.Num() == 0)
1973   Завершает вызов без значения
1976 Перебор — for (TPair<FLazyName, FInitializeStaticallyLinkedModule>& Module : PendingStaticallyLinkedModuleInitializers)
1978   Вызывает UE_LOGF(LogModuleManager, VeryVerbose, "ProcessPendingStaticallyLinkedModuleInitializers: '%ls'", *FName(Module.Key).ToString())
1981   Объявляет — FName NameKey = FName(Module.Key);
1982   Вызывает checkf(!StaticallyLinkedModuleInitializers.Contains(NameKey), TEXT("Duplicate module '%s' registered"), *NameKey.ToString())
1983   Вызывает StaticallyLinkedModuleInitializers.Add(NameKey, Module.Value)
1986 Вызывает PendingStaticallyLinkedModuleInitializers.Empty()
```

<a id="sym-1200883"></a>

## FModuleManager::UnloadOrAbandonModuleWithCallback

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 1989 · function

```
void FModuleManager::UnloadOrAbandonModuleWithCallback(const FName InModuleName,FOutputDevice & Ar)
```

AST · строки 1989–2012

```
1991 Объявляет — auto Module = FindModuleChecked(InModuleName);
1993 Вызывает Module->Module->PreUnloadCallback()
1995 Объявляет — const bool bIsHotReloadable = DoesLoadedModuleHaveUObjects( InModuleName );
1996 Если (bIsHotReloadable && Module->Module->SupportsDynamicReloading())
1998   Если ( !UnloadModule( InModuleName ))
2000     Вызывает Ar.Logf(TEXT("Module couldn't be unloaded, and so can't be recompiled while the engine is running."))
2003 Иначе
2006   Вызывает Ar.Logf(TEXT("Module being reloaded does not support dynamic unloading -- abandoning existing loaded module so that we can load the recompiled version!"))
2007   Вызывает AbandonModule( InModuleName )
2011 Вызывает check(!IsModuleLoaded(InModuleName))
```

<a id="sym-1200884"></a>

## FModuleManager::AbandonModuleWithCallback

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2015 · function

```
void FModuleManager::AbandonModuleWithCallback(const FName InModuleName)
```

AST · строки 2015–2025

```
2017 Объявляет — auto Module = FindModuleChecked(InModuleName);
2019 Вызывает Module->Module->PreUnloadCallback()
2021 Вызывает AbandonModule( InModuleName )
2024 Вызывает check(!IsModuleLoaded(InModuleName))
```

<a id="sym-1200885"></a>

## FModuleManager::LoadModuleWithCallback

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2028 · function

```
bool FModuleManager::LoadModuleWithCallback(const FName InModuleName,FOutputDevice & Ar)
```

AST · строки 2028–2039

```
2030 Объявляет — IModuleInterface* LoadedModule = LoadModule( InModuleName );
2031 Если (!LoadedModule)
2033   Вызывает Ar.Logf(TEXT("Module couldn't be loaded."))
2034   Возвращает false
2037 Вызывает LoadedModule->PostLoadCallback()
2038 Возвращает true
```

<a id="sym-1200886"></a>

## FModuleManager::AddExtraBinarySearchPaths

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2041 · function

```
void FModuleManager::AddExtraBinarySearchPaths()
```

AST · строки 2041–2064

```
2043 Если (!bExtraBinarySearchPathsAdded)
2046   Объявляет — TArray<FString> RestrictedFolderNames = { TEXT("NoRedist"), TEXT("NotForLicensees"), TEXT("CarefullyRedist"), TEXT("LimitedAccess") };
2047   Перебор — for (FName PlatformName : FDataDrivenPlatformInfoRegistry::GetConfidentialPlatforms())
2049     Вызывает RestrictedFolderNames.Add(PlatformName.ToString())
2052   Объявляет — FString ModuleDir = FPlatformProcess::GetModulesDirectory();
2053   Перебор — for (const FString& RestrictedFolderName : RestrictedFolderNames)
2055     Объявляет — FString RestrictedFolder = ModuleDir / RestrictedFolderName;
2056     Если (FPaths::DirectoryExists(RestrictedFolder))
2058       Вызывает AddBinariesDirectory(*RestrictedFolder, false)
2062   Записывает в bExtraBinarySearchPathsAdded значение true
```

<a id="sym-1200887"></a>

## FModuleManager::MakeUniqueModuleFilename

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2066 · function

```
void FModuleManager::MakeUniqueModuleFilename(const FName InModuleName,FString & UniqueSuffix,FString & UniqueModuleFileName) const
```

AST · строки 2066–2092

```
2070 Объявляет — TSharedRef<const FModuleInfo, ESPMode::ThreadSafe> Module = FindModuleChecked(InModuleName);
2072 Объявляет — IFileManager& FileManager = IFileManager::Get();
2074 Тело цикла — do
2077   Записывает в UniqueSuffix значение FString::Printf( TEXT("%04d"), FMath::Rand() % 10000 )
2079   Объявляет — const FString ModuleName = InModuleName.ToString();
2080   Объявляет — const int32 MatchPos = Module->OriginalFilename.Find(ModuleName, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
2082   Если (MatchPos != INDEX_NONE)
2084     Объявляет — const int32 SuffixPos = MatchPos + ModuleName.Len();
2085     Записывает в UniqueModuleFileName значение FString::Printf( TEXT( "%s-%s%s" ), *Module->OriginalFilename.Left( SuffixPos ), *UniqueSuffix, *Module->OriginalFilename.Right( Module->OriginalFilename.Len() - SuffixPos ) )
2074 Условие продолжения — (FileManager.GetFileAgeSeconds(*UniqueModuleFileName) != -1.0)
```

<a id="sym-1200888"></a>

## FModuleManager::GetUBTConfiguration

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2094 · function

```
const TCHAR * FModuleManager::GetUBTConfiguration()
```

AST · строки 2094–2097

```
2096 Возвращает LexToString(FApp::GetBuildConfiguration())
```

<a id="sym-1200889"></a>

## FModuleManager::RegisterStaticallyLinkedModule

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2099 · function

```
void FModuleManager::RegisterStaticallyLinkedModule(const FLazyName InModuleName,FInitializeStaticallyLinkedModuleRaw * InInitializer)
```

AST · строки 2099–2102

```
2101 Вызывает Get().PendingStaticallyLinkedModuleInitializers.Emplace(InModuleName, FInitializeStaticallyLinkedModule::CreateStatic(InInitializer))
```

<a id="sym-1200890"></a>

## FModuleManager::StartProcessingNewlyLoadedObjects

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2104 · function

```
void FModuleManager::StartProcessingNewlyLoadedObjects()
```

AST · строки 2104–2110

```
2106 Вызывает UE_LOGFMT(LogModuleManager, Log, "StartProcessingNewlyLoadedObjects")
2108 Вызывает ensure( bCanProcessNewlyLoadedObjects == false )
2109 Записывает в bCanProcessNewlyLoadedObjects значение true
```

<a id="sym-1200891"></a>

## FModuleManager::AddBinariesDirectory

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2113 · function

```
void FModuleManager::AddBinariesDirectory(const TCHAR * InDirectory,bool bIsGameDirectory)
```

AST · строки 2113–2136

```
2115 Если (bIsGameDirectory)
2117   Вызывает PendingGameBinariesDirectories.Add(InDirectory)
2119 Иначе
2121   Вызывает PendingEngineBinariesDirectories.Add(InDirectory)
2124 Вызывает FPlatformProcess::AddDllDirectory(InDirectory)
2127 Объявляет — const TCHAR* RestrictedFolderNames[] = { TEXT("NoRedist"), TEXT("NotForLicensees"), TEXT("CarefullyRedist"), TEXT("LimitedAccess") };
2128 Перебор — for (const TCHAR* RestrictedFolderName : RestrictedFolderNames)
2130   Объявляет — FString RestrictedFolder = FPaths::Combine(InDirectory, RestrictedFolderName);
2131   Если (FPaths::DirectoryExists(RestrictedFolder))
2133     Вызывает AddBinariesDirectory(*RestrictedFolder, bIsGameDirectory)
```

<a id="sym-1200892"></a>

## FModuleManager::LoadModuleBinaryOnly

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2138 · function

```
void FModuleManager::LoadModuleBinaryOnly(FName ModuleName)
```

AST · строки 2138–2149

```
2140 Ветка препроцессора — #if !IS_MONOLITHIC
2141   Объявляет — TMap<FName, FString> ModulePaths;
2142   Вызывает FindModulePaths(*ModuleName.ToString(), ModulePaths)
2143   Если (ModulePaths.Num() == 1)
2145     Объявляет — FString ModuleFilename = MoveTemp(TMap<FName, FString>::TIterator(ModulePaths).Value());
2146     Вызывает InternalLoadLibrary(ModuleName, ModuleFilename)
```

<a id="sym-1200893"></a>

## FModuleManager::SetGameBinariesDirectory

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2151 · function

```
void FModuleManager::SetGameBinariesDirectory(const TCHAR * InDirectory)
```

AST · строки 2151–2162

```
2153 Ветка препроцессора — #if !IS_MONOLITHIC
2157   Вызывает FPlatformProcess::PushDllDirectory(InDirectory)
2160   Вызывает PendingGameBinariesDirectories.Add(InDirectory)
```

<a id="sym-1200894"></a>

## FModuleManager::GetGameBinariesDirectory

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2164 · function

```
FString FModuleManager::GetGameBinariesDirectory() const
```

AST · строки 2164–2175

```
2166 Если (GameBinariesDirectories.Num())
2168   Возвращает GameBinariesDirectories[0]
2170 Если (PendingGameBinariesDirectories.Num())
2172   Возвращает PendingGameBinariesDirectories[0]
2174 Возвращает FString()
```

<a id="sym-1200895"></a>

## FModuleManager::DoesLoadedModuleHaveUObjects

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2177 · function

```
bool FModuleManager::DoesLoadedModuleHaveUObjects(const FName ModuleName) const
```

AST · строки 2177–2185

```
2179 Если (IsModuleLoaded(ModuleName) && IsPackageLoaded.IsBound())
2181   Возвращает IsPackageLoaded.Execute(*FString(FString("/Script/") + ModuleName.ToString()))
2184 Возвращает false
```

<a id="sym-1200896"></a>

## FModuleManager::GetModuleCount

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2187 · function

```
int32 FModuleManager::GetModuleCount() const
```

Возвращает результат Modules.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2187–2193

```
2192 Возвращает Modules.Num()
```

<a id="sym-1200897"></a>

## GetActiveReloadType

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2202 · function

```
EActiveReloadType GetActiveReloadType()
```

AST с фрагментами · строки 2202–2215

```
2204 Ветка препроцессора — #if WITH_HOT_RELOAD
2205   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2211   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2214 Возвращает GActiveReloadType
```

<a id="sym-1200898"></a>

## BeginReload

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2217 · function

```
void BeginReload(EActiveReloadType ActiveReloadType,IReload & Interface)
```

AST с фрагментами · строки 2217–2228

```
2219 Вызывает check(GActiveReloadInterface == nullptr)
2220 Ветка препроцессора — #if WITH_HOT_RELOAD
2221   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsHotReload = ActiveReloadType == EActiveReloadType::HotReload;
2223   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2226 Записывает в GActiveReloadType значение ActiveReloadType
2227 Записывает в GActiveReloadInterface значение &Interface
```

<a id="sym-1200899"></a>

## EndReload

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2230 · function

```
void EndReload()
```

AST с фрагментами · строки 2230–2239

```
2232 Ветка препроцессора — #if WITH_HOT_RELOAD
2233   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsHotReload = false;
2235   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2237 Записывает в GActiveReloadType значение EActiveReloadType::None
2238 Записывает в GActiveReloadInterface значение nullptr
```

<a id="sym-1200900"></a>

## GetActiveReloadInterface

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2241 · function

```
IReload * GetActiveReloadInterface()
```

AST · строки 2241–2244

```
2243 Возвращает GActiveReloadInterface
```

<a id="sym-1200901"></a>

## IsReloadActive

Source/Runtime/Core/Private/Modules/ModuleManager.cpp, строка 2246 · function

```
bool IsReloadActive()
```

AST · строки 2246–2249

```
2248 Возвращает GetActiveReloadType() != EActiveReloadType::None
```

<a id="sym-1200902"></a>

## FModuleManifest::FModuleManifest

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 10 · function

```
FModuleManifest::FModuleManifest()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1200903"></a>

## FModuleManifest::GetFileName

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 14 · function

```
FString FModuleManifest::GetFileName(const FString & DirectoryName,bool bIsGameFolder)
```

AST · строки 14–21

```
16 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
17   Возвращает DirectoryName / ((FApp::GetBuildConfiguration() == EBuildConfiguration::DebugGame && bIsGameFolder)? TEXT(UBT_MODULE_MANIFEST_DEBUGGAME) : TEXT(UBT_MODULE_MANIFEST))
18   Ветка препроцессора — #else
19     Возвращает DirectoryName / TEXT(UBT_MODULE_MANIFEST)
```

<a id="sym-1200904"></a>

## FindOrAddHeterogeneous

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 25 · function

```
ValueType & FindOrAddHeterogeneous(TMap<KeyType,ValueType> & Map,const AltKeyType & Key,const AltValueType & Value)
```

Границы Ctags · строки 25–30

```
27 Вызывает checkSlow(GetTypeHash(KeyType(Key)) == GetTypeHash(Key))
28 Объявляет — ValueType* Existing = Map.FindByHash(GetTypeHash(Key), Key);
29 Возвращает Existing ? *Existing : Map.Emplace(KeyType(Key), AltValueType(Value))
```

<a id="sym-1200905"></a>

## FModuleManifest::TryRead

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 32 · function

```
bool FModuleManifest::TryRead(const FString & FileName,FModuleManifest & OutManifest)
```

AST · строки 32–246

```
35 Объявляет — FString Text;
36 Если (!FFileHelper::LoadFileToString(Text, *FileName))
38   Возвращает false
41 Объявляет — const TCHAR* Ptr = *Text;
44 Объявляет — const auto Whitespace = [&Ptr]() { return FSimpleParse::MatchZeroOrMoreWhitespace(Ptr); };
48 Объявляет — const auto ObjectStart = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT('{')); };
52 Объявляет — const auto ObjectEnd = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT('}')); };
56 Объявляет — const auto ArrayStart = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT('[')); };
60 Объявляет — const auto ArrayEnd = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT(']')); };
64 Объявляет — const auto Colon = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT(':')); };
68 Объявляет — const auto Comma = [&Ptr]() { return FSimpleParse::MatchChar(Ptr, TEXT(',')); };
73 Если (!Whitespace() || !ObjectStart())
75   Возвращает false
78 Если (!Whitespace() || ObjectEnd())
80   Возвращает false
83 Цикл — for (;;)
85   Объявляет — TStringBuilder<64> Field;
86   Если (!FSimpleParse::ParseString(Ptr, Field))
88     Возвращает false
91   Если (!Whitespace() || !Colon())
93     Возвращает false
96   Если (!Whitespace())
98     Возвращает false
101   Если (Field.ToView() == TEXTVIEW("BuildId"))
103     Если (!FSimpleParse::ParseString(Ptr, OutManifest.BuildId))
105       Возвращает false
110   Иначе
110     Если (Field.ToView() == TEXTVIEW("Modules"))
112       Если (!Whitespace() || !ObjectStart())
114         Возвращает false
117       Если (!Whitespace())
119         Возвращает false
122       Если (!ObjectEnd())
124         Цикл — for (;;)
126           Объявляет — TStringBuilder<64> ModuleName;
127           Объявляет — TStringBuilder<80> ModulePath;
128           Если (!FSimpleParse::ParseString(Ptr, ModuleName) || !Whitespace() || !Colon() || !Whitespace() || !FSimpleParse::ParseString(Ptr, ModulePath) || !Whitespace())
130             Возвращает false
133           Вызывает FindOrAddHeterogeneous(OutManifest.ModuleNameToFileName, ModuleName.ToView(), ModulePath.ToView())
135           Если (ObjectEnd())
137             Выходит из ближайшего цикла или switch — break;
140           Если (!Comma() || !Whitespace())
142             Возвращает false
149     Иначе
149       Если (Field.ToView() == TEXTVIEW("LibraryDependencies"))
151         Если (!Whitespace() || !ObjectStart())
153           Возвращает false
156         Если (!Whitespace())
158           Возвращает false
161         Если (!ObjectEnd())
163           Цикл — for (;;)
165             Объявляет — TStringBuilder<64> LibraryName;
166             Если (!FSimpleParse::ParseString(Ptr, LibraryName) || !Whitespace() || !Colon())
168               Возвращает false
171             Если (!Whitespace() || !ArrayStart())
173               Возвращает false
176             Если (!Whitespace())
178               Возвращает false
181             Вызывает OutManifest.LibraryDependencies.Add(LibraryName.ToString(), TArray<FString>())
183             Цикл — for (;;)
185               Объявляет — TStringBuilder<64> DependencyName;
186               Если (!FSimpleParse::ParseString(Ptr, DependencyName) || !Whitespace())
188                 Возвращает false
191               Вызывает OutManifest.LibraryDependencies[LibraryName.ToString()].Add(DependencyName.ToString())
193               Если (!Whitespace())
195                 Возвращает false
198               Если (ArrayEnd())
200                 Выходит из ближайшего цикла или switch — break;
203               Если (!Comma() || !Whitespace())
205                 Возвращает false
209             Если (!Whitespace())
211               Возвращает false
214             Если (ObjectEnd())
216               Выходит из ближайшего цикла или switch — break;
219             Если (!Comma() || !Whitespace())
221               Возвращает false
226       Иначе
228         Возвращает false
231   Если (!Whitespace())
233     Возвращает false
236   Если (ObjectEnd())
238     Возвращает true
241   Если (!Comma() || !Whitespace())
243     Возвращает false
```

<a id="sym-1200906"></a>

## FModuleManifest::TryRead::__anone026b5f00102

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 45 · function

```
FModuleManifest::TryRead::__anone026b5f00102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&Ptr]
46 Возвращает FSimpleParse::MatchZeroOrMoreWhitespace(Ptr)
```

<a id="sym-1200907"></a>

## FModuleManifest::TryRead::__anone026b5f00202

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 49 · function

```
FModuleManifest::TryRead::__anone026b5f00202()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&Ptr]
50 Возвращает FSimpleParse::MatchChar(Ptr, TEXT('{'))
```

<a id="sym-1200908"></a>

## FModuleManifest::TryRead::__anone026b5f00302

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 53 · function

```
FModuleManifest::TryRead::__anone026b5f00302()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&Ptr]
54 Возвращает FSimpleParse::MatchChar(Ptr, TEXT('}'))
```

<a id="sym-1200909"></a>

## FModuleManifest::TryRead::__anone026b5f00402

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 57 · function

```
FModuleManifest::TryRead::__anone026b5f00402()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [&Ptr]
58 Возвращает FSimpleParse::MatchChar(Ptr, TEXT('['))
```

<a id="sym-1200910"></a>

## FModuleManifest::TryRead::__anone026b5f00502

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 61 · function

```
FModuleManifest::TryRead::__anone026b5f00502()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&Ptr]
62 Возвращает FSimpleParse::MatchChar(Ptr, TEXT(']'))
```

<a id="sym-1200911"></a>

## FModuleManifest::TryRead::__anone026b5f00602

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 65 · function

```
FModuleManifest::TryRead::__anone026b5f00602()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&Ptr]
66 Возвращает FSimpleParse::MatchChar(Ptr, TEXT(':'))
```

<a id="sym-1200912"></a>

## FModuleManifest::TryRead::__anone026b5f00702

Source/Runtime/Core/Private/Modules/ModuleManifest.cpp, строка 69 · function

```
FModuleManifest::TryRead::__anone026b5f00702()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&Ptr]
70 Возвращает FSimpleParse::MatchChar(Ptr, TEXT(','))
```

<a id="sym-1200913"></a>

## FSimpleParse::MatchZeroOrMoreWhitespace

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 8 · function

```
bool FSimpleParse::MatchZeroOrMoreWhitespace(const TCHAR * & InOutPtr)
```

AST · строки 8–17

```
10 Объявляет — const TCHAR* Ptr = InOutPtr;
11 Цикл с условием — while (*Ptr == TEXT(' ') || *Ptr == TEXT('\n') || *Ptr == TEXT('\r') || *Ptr == TEXT('\t'))
13   Операция — ++Ptr
15 Записывает в InOutPtr значение Ptr
16 Возвращает true
```

<a id="sym-1200914"></a>

## FSimpleParse::MatchChar

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 19 · function

```
bool FSimpleParse::MatchChar(const TCHAR * & InOutPtr,TCHAR Ch)
```

AST · строки 19–29

```
21 Объявляет — const TCHAR* Ptr = InOutPtr;
22 Если (*Ptr != Ch)
24   Возвращает false
27 Записывает в InOutPtr значение Ptr + 1
28 Возвращает true
```

<a id="sym-1200915"></a>

## SimpleParseString

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 32 · function

```
bool SimpleParseString(const TCHAR * & InOutPtr,T & OutStr)
```

AST · строки 32–80

```
34 Объявляет — const TCHAR* Ptr = InOutPtr;
35 Если (*Ptr != '"')
37   Возвращает false
40 Цикл — for (;;)
42   Операция — ++Ptr
44   Объявляет — TCHAR Ch = *Ptr;
45   Выбор ветви — switch (Ch)
47     Ветка '"'
48       Записывает в InOutPtr значение Ptr + 1
49       Возвращает true
51     Ветка '\0'
52     Ветка '\n'
53     Ветка '\r'
54     Ветка '\t'
55       Возвращает false
57     Ветка '\\'
58       Операция — ++Ptr
59       Выбор ветви — switch (*Ptr)
61         Ветка '\\'
61           Обновляет OutStr операцией += с '\\'
61           Выходит из ближайшего цикла или switch — break;
62         Ветка '\"'
62           Обновляет OutStr операцией += с '\"'
62           Выходит из ближайшего цикла или switch — break;
63         Ветка '/'
63           Обновляет OutStr операцией += с '/'
63           Выходит из ближайшего цикла или switch — break;
64         Ветка 'b'
64           Обновляет OutStr операцией += с '\b'
64           Выходит из ближайшего цикла или switch — break;
65         Ветка 'f'
65           Обновляет OutStr операцией += с '\f'
65           Выходит из ближайшего цикла или switch — break;
66         Ветка 'n'
66           Обновляет OutStr операцией += с '\n'
66           Выходит из ближайшего цикла или switch — break;
67         Ветка 'r'
67           Обновляет OutStr операцией += с '\r'
67           Выходит из ближайшего цикла или switch — break;
68         Ветка 't'
68           Обновляет OutStr операцией += с '\t'
68           Выходит из ближайшего цикла или switch — break;
70         Ветка default
71           Возвращает false
73       Выходит из ближайшего цикла или switch — break;
75     Ветка default
76       Обновляет OutStr операцией += с Ch
77       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200916"></a>

## FSimpleParse::ParseString

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 82 · function

```
bool FSimpleParse::ParseString(const TCHAR * & InOutPtr,FString & OutStr)
```

Возвращает результат SimpleParseString с аргументами InOutPtr, OutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает SimpleParseString(InOutPtr, OutStr)
```

<a id="sym-1200917"></a>

## FSimpleParse::ParseString

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 87 · function

```
bool FSimpleParse::ParseString(const TCHAR * & InOutPtr,FStringBuilderBase & OutStr)
```

Возвращает результат SimpleParseString с аргументами InOutPtr, OutStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает SimpleParseString(InOutPtr, OutStr)
```

<a id="sym-1200918"></a>

## FSimpleParse::ParseUnsignedNumber

Source/Runtime/Core/Private/Modules/SimpleParse.cpp, строка 92 · function

```
bool FSimpleParse::ParseUnsignedNumber(const TCHAR * & InOutPtr,int32 & OutNumber)
```

AST · строки 92–119

```
94 Объявляет — const TCHAR* Ptr = InOutPtr;
96 Объявляет — TCHAR Ch = *Ptr;
97 Если (Ch < TEXT('0') || Ch > TEXT('9'))
99   Возвращает false
102 Операция — ++Ptr
103 Объявляет — int32 Number = Ch - TEXT('0');
104 Цикл — for (;;)
106   Записывает в Ch значение *Ptr
108   Если (Ch < TEXT('0') || Ch > TEXT('9'))
110     Записывает в InOutPtr значение Ptr
111     Записывает в OutNumber значение Number
112     Возвращает true
115   Обновляет Number операцией *= с 10
116   Обновляет Number операцией += с Ch - TEXT('0')
117   Операция — ++Ptr
```

<a id="sym-1200919"></a>

## FSimpleParse::MatchZeroOrMoreWhitespace

Source/Runtime/Core/Private/Modules/SimpleParse.h, строка 12 · prototype

```
bool FSimpleParse::MatchZeroOrMoreWhitespace(const TCHAR * & InOutPtr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200913)

<a id="sym-1200920"></a>

## FSimpleParse::MatchChar

Source/Runtime/Core/Private/Modules/SimpleParse.h, строка 13 · prototype

```
bool FSimpleParse::MatchChar(const TCHAR * & InOutPtr,TCHAR Ch)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200914)

<a id="sym-1200921"></a>

## FSimpleParse::ParseString

Source/Runtime/Core/Private/Modules/SimpleParse.h, строка 14 · prototype

```
bool FSimpleParse::ParseString(const TCHAR * & InOutPtr,FString & OutStr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200916)

<a id="sym-1200922"></a>

## FSimpleParse::ParseString

Source/Runtime/Core/Private/Modules/SimpleParse.h, строка 15 · prototype

```
bool FSimpleParse::ParseString(const TCHAR * & InOutPtr,FStringBuilderBase & OutStr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200917)

<a id="sym-1200923"></a>

## FSimpleParse::ParseUnsignedNumber

Source/Runtime/Core/Private/Modules/SimpleParse.h, строка 16 · prototype

```
bool FSimpleParse::ParseUnsignedNumber(const TCHAR * & InOutPtr,int32 & OutNumber)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200918)

<a id="sym-1200924"></a>

## FCoreDebuggingStateTest::RunTest

Source/Runtime/Core/Private/Modules/Tests/VisualizerDebuggingStateTests.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCoreDebuggingStateTest,"System.Core.DebuggingState",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCoreDebuggingStateTest::RunTest(const FString & Parameters)
```

AST · строки 12–115

```
14 Объявляет — using namespace UE::Core;
16 Операция — struct FTestData { FGuid ID; const char* String; uint32* Pointer; }
23 Операция — struct FTestState : FVisualizerDebuggingState { EVisualizerDebuggingStateResult Assign(const FGuid& UniqueId, void* DebugPtr) { return AssignImpl(UniqueId, DebugPtr); } void* Find(const FGuid& UniqueId) const { return FVisualizerDebuggingState::Find(UniqueId); } }
35 Объявляет — FTestState TestState;
37 Объявляет — uint32 ResultValues[] = { 1u, 10u, 100u, 1000u, 2u, 20u, 200u, 2000u };
48 Объявляет — FTestData Tests[] = { { FGuid(), "93a891b0f3404d9c9b1f51981966e1e0", &ResultValues[0] }, { FGuid(), "06a5fe3be35d4d2987abfeaea8c54035", &ResultValues[1] }, { FGuid(), "e87d5c5d7f9948d4a051de51ecfb9b25", &ResultValues[2] }, { FGuid(), "1233cca4d6ee400cad1ca3f8802ac523", &ResultValues[3] }, };
56 Цикл — for (int32 Pass = 0; Pass < 2; ++Pass)
58   Цикл — for (int32 TestIndex = 0; TestIndex < UE_ARRAY_COUNT(Tests); ++TestIndex)
60     Объявляет — FTestData& Test = Tests[TestIndex];
62     Записывает в Test.Pointer значение &ResultValues[TestIndex + Pass*UE_ARRAY_COUNT(Tests)]
64     Если (!FGuid::ParseExact(Test.String, EGuidFormats::DigitsLower, Test.ID))
66       Вызывает this->AddError(FString::Printf(TEXT("Error parsing GUID string %hs!"), Test.String))
67       Переходит к следующей итерации — continue;
70     Объявляет — EVisualizerDebuggingStateResult Result = TestState.Assign(Test.ID, Test.Pointer);
71     Если (Result != EVisualizerDebuggingStateResult::Success)
73       Вызывает this->AddError(FString::Printf(TEXT("There was an error registering %hs was not found!"), Test.String))
78 Объявляет — void* ExpectedResults[] = { &ResultValues[4], &ResultValues[5], &ResultValues[6], &ResultValues[7], };
85 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Tests); ++Index)
87   Объявляет — const FTestData& Test = Tests[Index];
88   Объявляет — void* Result = TestState.Find(Test.ID);
89   Если (Result == nullptr)
91     Вызывает this->AddError(FString::Printf(TEXT("Debugging pointer for moniker %hs was not found!"), Test.String))
93   Иначе
93     Если (Result != Test.Pointer || Result != ExpectedResults[Index])
95       Вызывает this->AddError(FString::Printf(TEXT("Debugging pointer for moniker %hs was incorrect!"), Test.String))
100 Объявляет — static const char* const CollisionGuid = "9b1f51981966e1e006a5fe3be35d4d29";
101 Объявляет — FGuid CollisionId;
102 Если (!FGuid::ParseExact(CollisionGuid, EGuidFormats::DigitsLower, CollisionId))
104   Вызывает this->AddError(FString::Printf(TEXT("Error parsing GUID string %hs!"), CollisionGuid))
105   Возвращает false
108 Если (TestState.Assign(CollisionId, nullptr) != EVisualizerDebuggingStateResult::StringCollision)
110   Вызывает this->AddError(FString::Printf(TEXT("Expected FVisualizerDebuggingState::Assign(\"%hs\") to result in a string collision but it did not"), CollisionGuid))
111   Возвращает false
114 Возвращает true
```

<a id="sym-1200925"></a>

## FCoreDebuggingStateTest::RunTest::FTestState::Assign

Source/Runtime/Core/Private/Modules/Tests/VisualizerDebuggingStateTests.cpp, строка 25 · function

```
EVisualizerDebuggingStateResult FCoreDebuggingStateTest::RunTest::FTestState::Assign(const FGuid & UniqueId,void * DebugPtr)
```

Возвращает результат AssignImpl с аргументами UniqueId, DebugPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает AssignImpl(UniqueId, DebugPtr)
```

<a id="sym-1200926"></a>

## FCoreDebuggingStateTest::RunTest::FTestState::Find

Source/Runtime/Core/Private/Modules/Tests/VisualizerDebuggingStateTests.cpp, строка 29 · function

```
void * FCoreDebuggingStateTest::RunTest::FTestState::Find(const FGuid & UniqueId) const
```

Возвращает результат FVisualizerDebuggingState::Find с аргументами UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FVisualizerDebuggingState::Find(UniqueId)
```

<a id="sym-1200927"></a>

## UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState

Source/Runtime/Core/Private/Modules/VisualizerDebuggingState.cpp, строка 39 · function

```
UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState()
```

AST · строки 39–44

```
41 Ветка препроцессора — #if UE_VISUALIZER_DEBUGGING_STATE
42   Записывает в PimplData значение new FVisualizerDebuggingStateImpl
```

<a id="sym-1200928"></a>

## UE::Core::FVisualizerDebuggingState::~FVisualizerDebuggingState

Source/Runtime/Core/Private/Modules/VisualizerDebuggingState.cpp, строка 46 · function

```
UE::Core::FVisualizerDebuggingState::~FVisualizerDebuggingState()
```

AST · строки 46–51

```
48 Ветка препроцессора — #if UE_VISUALIZER_DEBUGGING_STATE
49   Операция — delete PimplData
```

<a id="sym-1200929"></a>

## UE::Core::FVisualizerDebuggingState::Assign

Source/Runtime/Core/Private/Modules/VisualizerDebuggingState.cpp, строка 55 · function

```
EVisualizerDebuggingStateResult UE::Core::FVisualizerDebuggingState::Assign(const FGuid & UniqueId,void * Ptr)
```

AST · строки 55–63

```
57 Если (!GCoreDebuggingState)
59   Объявляет — static FVisualizerDebuggingState State;
60   Записывает в GCoreDebuggingState значение &State
62 Возвращает GCoreDebuggingState->AssignImpl(UniqueId, Ptr)
```

<a id="sym-1200930"></a>

## UE::Core::FVisualizerDebuggingState::Find

Source/Runtime/Core/Private/Modules/VisualizerDebuggingState.cpp, строка 65 · function

```
void * UE::Core::FVisualizerDebuggingState::Find(const FGuid & UniqueId) const
```

AST · строки 65–77

```
67 Если (GuidString != nullptr)
69   Объявляет — const int32 Index = Algo::IndexOf(PimplData->UniqueIds, UniqueId);
70   Если (Index != INDEX_NONE)
72     Возвращает Ptrs[Index]
76 Возвращает nullptr
```

<a id="sym-1200931"></a>

## UE::Core::FVisualizerDebuggingState::AssignImpl

Source/Runtime/Core/Private/Modules/VisualizerDebuggingState.cpp, строка 79 · function

```
EVisualizerDebuggingStateResult UE::Core::FVisualizerDebuggingState::AssignImpl(const FGuid & UniqueId,void * Ptr)
```

AST · строки 79–118

```
81 Вызывает check(UniqueId.IsValid())
84 Объявляет — const int32 ExistingIndex = Algo::IndexOf(PimplData->UniqueIds, UniqueId);
85 Если (ExistingIndex != INDEX_NONE)
87   Записывает в Ptrs[ExistingIndex] значение Ptr
88   Возвращает EVisualizerDebuggingStateResult::Success
91 Объявляет — TAnsiStringBuilder<32> ThisGuidString;
92 Вызывает UniqueId.AppendString(ThisGuidString, EGuidFormats::DigitsLower)
95 Если (GuidString != nullptr && FCStringAnsi::Strstr(GuidString, *ThisGuidString) != nullptr)
97   Возвращает EVisualizerDebuggingStateResult::StringCollision
101 Объявляет — const int32 PreviousNum = PimplData->UniqueIds.Num();
102 Объявляет — const int32 NewNum = PreviousNum + 1;
105 Вызывает PimplData->OrderedGuidString.Append(ThisGuidString)
106 Вызывает PimplData->UniqueIds.Emplace(UniqueId)
107 Вызывает PimplData->DebugPtrs.Emplace(Ptr)
110 Вызывает check(PimplData->DebugPtrs.Num() == PimplData->UniqueIds.Num())
111 Вызывает check(PimplData->DebugPtrs.Num()*32 == PimplData->OrderedGuidString.Len())
114 Записывает в Ptrs значение PimplData->DebugPtrs.GetData()
115 Записывает в GuidString значение *PimplData->OrderedGuidString
117 Возвращает EVisualizerDebuggingStateResult::Success
```

<a id="sym-1200932"></a>

## FPosixOSPlatformProcess::IsFirstInstance

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 17 · function

```
bool FPosixOSPlatformProcess::IsFirstInstance()
```

AST · строки 17–55

```
20 Объявляет — static bool bIsFirstInstance = false;
21 Объявляет — static bool bNeverFirst = FParse::Param(FCommandLine::Get(), TEXT("neverfirst"));
23 Если (!bIsFirstInstance && !bNeverFirst)
26   Если (GFileLockDescriptor == -1)
28     Объявляет — FString LockFileName("/tmp/");
29     Объявляет — FString ExecPath(FPlatformProcess::ExecutableName());
30     Вызывает ExecPath.ReplaceInline(TEXT("/"), TEXT("-"), ESearchCase::CaseSensitive)
32     Вызывает ExecPath.RightInline(80, EAllowShrinking::No)
34     Обновляет LockFileName операцией += с ExecPath
36     Записывает в GFileLockDescriptor значение open(TCHAR_TO_UTF8(*LockFileName), O_RDWR | O_CREAT, 0666)
39   Если (GFileLockDescriptor != -1)
41     Если (flock(GFileLockDescriptor, LOCK_EX | LOCK_NB) == 0)
44       Записывает в bIsFirstInstance значение true
46     Иначе
49       Записывает в bIsFirstInstance значение false
54 Возвращает bIsFirstInstance
```

<a id="sym-1200933"></a>

## FPosixOSPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 57 · function

```
void FPosixOSPlatformProcess::CeaseBeingFirstInstance()
```

AST · строки 57–66

```
59 Если (GFileLockDescriptor != -1)
62   Вызывает flock(GFileLockDescriptor, LOCK_UN | LOCK_NB)
63   Вызывает close(GFileLockDescriptor)
64   Записывает в GFileLockDescriptor значение -1
```

<a id="sym-1200934"></a>

## FPosixOSProcessSentinel::FPosixOSProcessSentinel

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 73 · function

```
FPosixOSProcessSentinel::FPosixOSProcessSentinel()
```

AST · строки 73–77

```
74 Инициализирует — : fd(-1)
75 Пустое тело функции.
```

<a id="sym-1200935"></a>

## FPosixOSProcessSentinel::~FPosixOSProcessSentinel

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 79 · function

```
FPosixOSProcessSentinel::~FPosixOSProcessSentinel()
```

AST · строки 79–83

```
81 Вызывает close(fd)
82 Вызывает unlink(TCHAR_TO_UTF8(*SavedFilename))
```

<a id="sym-1200936"></a>

## FPosixOSProcessSentinel::CreateSentinelFile

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 85 · function

```
bool FPosixOSProcessSentinel::CreateSentinelFile(const TCHAR * Name,const FString & Contents)
```

AST · строки 85–105

```
87 Записывает в SavedFilename значение MakeFilename(Name)
89 Записывает в fd значение open(TCHAR_TO_UTF8(*SavedFilename), O_RDWR | O_CREAT, 0666)
90 Если (flock(fd, LOCK_EX | LOCK_NB) != 0)
92   Вызывает close(fd)
93   Вызывает UE_LOGF(LogHAL, Error, "Another instance is running, unable to create sentinel file %ls. Will not create or remove sentinel in this process", *SavedFilename)
94   Записывает в fd значение -1
95   Возвращает false
99 Объявляет — FTCHARToUTF8 Convert(*Contents);
100 Вызывает ftruncate(fd, 0)
101 Вызывает write(fd, Convert.Get(), Convert.Length())
103 Вызывает UE_LOGF(LogHAL, Display, "Created sentinel %ls", *SavedFilename)
104 Возвращает true
```

<a id="sym-1200937"></a>

## FPosixOSProcessSentinel::DoesSentinelFileExistImpl

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 110 · function

```
bool FPosixOSProcessSentinel::DoesSentinelFileExistImpl(const TCHAR * Name,FString * OptionalOutContents)
```

AST · строки 110–145

```
112 Объявляет — FString Filename = MakeFilename(Name);
115 Если (!IFileManager::Get().FileExists(*Filename))
117   Возвращает false
121 Объявляет — int TempFd = open(TCHAR_TO_UTF8(*Filename), O_RDWR, 0666);
122 Если (TempFd == -1)
124   Вызывает UE_LOGF(LogHAL, Error, "Didn't expect open to fail %ls", *Filename)
125   Возвращает false
129 Если (flock(TempFd, LOCK_EX | LOCK_NB) == 0)
131   Вызывает close(TempFd)
133   Вызывает IFileManager::Get().Delete(*Filename)
134   Возвращает false
136 Вызывает close(TempFd)
139 Если (OptionalOutContents)
141   Вызывает FFileHelper::LoadFileToString(*OptionalOutContents, *Filename)
144 Возвращает true
```

<a id="sym-1200938"></a>

## FPosixOSPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Private/PosixOS/PosixOSPlatformProcess.cpp, строка 153 · function

```
TSharedPtr<IProcessSentinel> FPosixOSPlatformProcess::CreateProcessSentinelObject()
```

AST · строки 153–156

```
155 Возвращает TSharedPtr<IProcessSentinel>(new FPosixOSProcessSentinel())
```

<a id="sym-1200939"></a>

## FABTest::FABTest

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 50 · function

```
FABTest::FABTest()
```

AST · строки 50–68

```
51 Инициализирует — : Stream(9567) , bABTestActive(false) , bABScopeTestActive(false) , bFrameLog(false) , ABTestNumSamples(0) , RemainingCoolDown(0) , CurrentTest(0) , RemainingTrial(0) , RemainingPrint(0) , HistoryNum(0) , ReportNum(0) , CoolDown(0) , MinFramesPerTrial(0) , NumResamples(0) , TotalScopeTimeInFrame(0) , LastGCFrame(0)
67 Пустое тело функции.
```

<a id="sym-1200940"></a>

## FABTest::StartFrameLog

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 70 · function

```
void FABTest::StartFrameLog()
```

AST · строки 70–77

```
72 Записывает в TotalTime значение 0.0
73 Записывает в TotalFrames значение 0
74 Записывает в Spikes значение 0
75 Записывает в bFrameLog значение true
76 Вызывает ABTEST_LOG(TEXT("Starting frame log."))
```

<a id="sym-1200941"></a>

## FABTest::FrameLogTick

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 79 · function

```
void FABTest::FrameLogTick(double Delta)
```

AST · строки 79–94

```
81 Если (Delta > .034)
83   Операция — Spikes++
85 Иначе
87   Операция — TotalFrames++
88   Обновляет TotalTime операцией += с Delta
90 Если (TotalFrames > 0 && TotalFrames % 1000 == 0)
92   Вызывает ABTEST_LOG(TEXT("%8d frames   %6.3fms/f    %8d spikes rejected "), TotalFrames, float(1000.0 * TotalTime / TotalFrames), Spikes)
```

<a id="sym-1200942"></a>

## FABTest::TickAndGetCommand

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 96 · function

```
const TCHAR * FABTest::TickAndGetCommand()
```

AST · строки 96–241

```
98 Объявляет — const TCHAR* OutCommand = nullptr;
100 Объявляет — static double LastTime = 0;
101 Если (bABTestActive && RemainingCoolDown)
103   Операция — RemainingCoolDown--
105 Иначе
105   Если (bABTestActive && LastGCFrame != GLastGCFrame && !bABScopeTestActive)
107     Вызывает ABTEST_LOG(TEXT("Rejecting abtest frame because of GC."))
109   Иначе
109     Если (bABTestActive)
111       Объявляет — double Delta;
112       Если (bABScopeTestActive)
114         Записывает в Delta значение TotalScopeTimeInFrame
116       Иначе
118         Записывает в Delta значение FPlatformTime::Seconds() - LastTime
119         Вызывает check(Delta > 0.0)
122       Объявляет — FSample* Sample = nullptr;
123       Если (ABTestNumSamples < HistoryNum)
125         Вызывает check(ABTestNumSamples == Samples.Num())
126         Записывает в Sample значение &Samples.AddDefaulted_GetRef()
128       Иначе
130         Записывает в Sample значение &Samples[ABTestNumSamples % HistoryNum]
133         Вызывает check(Totals[Sample->TestIndex] > Sample->Micros || bABScopeTestActive)
134         Обновляет Totals[Sample->TestIndex] операцией -= с Sample->Micros
135         Вызывает check(Counts[Sample->TestIndex])
136         Операция — Counts[Sample->TestIndex]--
137         Вызывает check(Sample->InResamples.Num() == NumResamples)
138         Цикл — for (TConstSetBitIterator<> CurIndexIt(Sample->InResamples); CurIndexIt; ++CurIndexIt)
140           Объявляет — int32 ResampleIndex = CurIndexIt.GetIndex();
141           Вызывает check(ResampleAccumulators[ResampleIndex] > Sample->Micros || bABScopeTestActive)
142           Обновляет ResampleAccumulators[ResampleIndex] операцией -= с Sample->Micros
143           Вызывает check(ResampleCount[ResampleIndex])
144           Операция — ResampleCount[ResampleIndex]--
147       Операция — ABTestNumSamples++
148       Записывает в Sample->Micros значение uint32(Delta * 1000000.0f)
149       Вызывает check(Sample->Micros || bABScopeTestActive)
150       Записывает в Sample->TestIndex значение CurrentTest
151       Обновляет Totals[Sample->TestIndex] операцией += с Sample->Micros
152       Операция — Counts[Sample->TestIndex]++
153       Вызывает Sample->InResamples.Empty(NumResamples)
154       Цикл — for (int32 ResampleIndex = 0; ResampleIndex < NumResamples; ResampleIndex++)
156         Объявляет — bool In = Stream.FRand() > 0.5f;
157         Вызывает Sample->InResamples.Add(In)
158         Если (In)
160           Обновляет ResampleAccumulators[ResampleIndex] операцией += с Sample->Micros
161           Операция — ResampleCount[ResampleIndex]++
164       Вызывает check(RemainingPrint)
165       Если (!--RemainingPrint)
167         Если (Counts[0] && Counts[1])
169           Вызывает ABTEST_LOG(TEXT("      %7.4fms  (%4d samples)  A = '%s'"), float(Totals[0]) / float(Counts[0]) / 1000.0f, Counts[0], *ABTestCmds[0])
170           Вызывает ABTEST_LOG(TEXT("      %7.4fms  (%4d samples)  B = '%s'"), float(Totals[1]) / float(Counts[1]) / 1000.0f, Counts[1], *ABTestCmds[1])
172           Объявляет — float Diff = (float(Totals[0]) / float(Counts[0]) / 1000.0f) - (float(Totals[1]) / float(Counts[1]) / 1000.0f);
173           Объявляет — bool bAIsFaster = false;
174           Если (Diff < 0.0f)
176             Обновляет Diff операцией *= с -1.0f
177             Записывает в bAIsFaster значение true
179           Объявляет — static TArray<float> Scores;
180           Вызывает Scores.Reset()
181           Объявляет — uint32 TotalFrame = Totals[0] + Totals[1];
182           Объявляет — uint32 TotalCount = Counts[0] + Counts[1];
183           Цикл — for (int32 ResampleIndex = 0; ResampleIndex < NumResamples; ResampleIndex++)
185             Вызывает check(TotalFrame > ResampleAccumulators[ResampleIndex] || bABScopeTestActive)
186             Объявляет — uint32 Opposite = TotalFrame - ResampleAccumulators[ResampleIndex];
187             Вызывает check(TotalCount > ResampleCount[ResampleIndex] || bABScopeTestActive)
188             Объявляет — uint32 OppositeCount = TotalCount - ResampleCount[ResampleIndex];
192             Объявляет — float SampleDiff = FMath::Abs((float(ResampleAccumulators[ResampleIndex]) / float(ResampleCount[ResampleIndex]) / 1000.0f) - (float(Opposite) / float(OppositeCount) / 1000.0f));
193             Вызывает Scores.Add(SampleDiff)
196           Вызывает Scores.Sort()
197           Объявляет — int32 Conf = NumResamples;
198           Цикл — for (int32 Trial = 0; Trial < NumResamples; Trial++)
200             Если (Scores[Trial] > Diff)
202               Записывает в Conf значение Trial
203               Выходит из ближайшего цикла или switch — break;
207           Объявляет — float fConf = 1.0f - (0.5f + float(Conf) / float(NumResamples) / 2.0f);
209           Если (bAIsFaster)
211             Вызывает ABTEST_LOG(TEXT("      A is %7.4fms faster than B;  %3.0f%% chance this is noise."), Diff, fConf * 100.0f)
213           Иначе
215             Вызывает ABTEST_LOG(TEXT("      B is %7.4fms faster than A;  %3.0f%% chance this is noise."), Diff, fConf * 100.0f)
218           Вызывает ABTEST_LOG(TEXT("----------------"))
220         Иначе
222           Вызывает ABTEST_LOG(TEXT("No Samples?"))
224         Записывает в RemainingPrint значение ReportNum
226       Вызывает check(RemainingTrial)
227       Если (!--RemainingTrial)
229         Записывает в OutCommand значение SwitchTest(1 - CurrentTest)
232     Иначе
232       Если (bFrameLog)
234         Вызывает FrameLogTick(FPlatformTime::Seconds() - LastTime)
236 Записывает в LastTime значение FPlatformTime::Seconds()
238 Записывает в TotalScopeTimeInFrame значение 0.0
239 Записывает в LastGCFrame значение GLastGCFrame
240 Возвращает OutCommand
```

<a id="sym-1200943"></a>

## FABTest::Get

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 243 · function

```
FABTest & FABTest::Get()
```

Границы Ctags · строки 243–247

```
245 Объявляет — static FABTest Singleton;
246 Возвращает Singleton
```

<a id="sym-1200944"></a>

## FABTest::ABTestCmdFunc

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 249 · function

```
void FABTest::ABTestCmdFunc(const TArray<FString> & Args)
```

AST · строки 249–310

```
251 Объявляет — FString ABTestCmds[2];
252 Если (Args.Num() == 1 && Args[0].Compare(FString("framelog"), ESearchCase::IgnoreCase) == 0)
254   Вызывает Get().Stop()
255   Вызывает Get().StartFrameLog()
256   Завершает вызов без значения
258 Если (Args.Num() == 1 && Args[0].Compare(FString("stop"), ESearchCase::IgnoreCase) == 0)
260   Вызывает Get().Stop()
261   Завершает вызов без значения
263 Если (Args.Num() == 1 && Args[0].Compare(FString("scope"), ESearchCase::IgnoreCase) == 0)
265   Записывает в ABTestCmds[0] значение FString("ScopeA")
266   Записывает в ABTestCmds[1] значение FString("ScopeB")
267   Вызывает Get().Start(ABTestCmds, true)
268   Завершает вызов без значения
270 Если (Args.Num() == 3 && !Args[0].StartsWith(TEXT("\"")))
272   Записывает в ABTestCmds[0] значение Args[0].TrimQuotes() + TEXT(" ") + Args[1].TrimQuotes()
273   Записывает в ABTestCmds[1] значение Args[0].TrimQuotes() + TEXT(" ") + Args[2].TrimQuotes()
275 Иначе
275   Если (Args.Num() > 2 && Args[0].StartsWith(TEXT("\"")))
277     Объявляет — FString Work;
278     Объявляет — int32 Test = 0;
279     Цикл — for (int32 Index = 0; Index < Args.Num(); Index++)
281       Обновляет Work операцией += с Args[Index]
282       Если (Work.Len() > 2 && Work.StartsWith(TEXT("\"")) && Work.EndsWith(TEXT("\"")))
284         Записывает в ABTestCmds[Test++] значение Work.TrimQuotes()
285         Вызывает Work.Empty()
286         Если (Test > 1)
288           Выходит из ближайшего цикла или switch — break;
291       Иначе
291         Если (Index + 1 < Args.Num())
293           Обновляет Work операцией += с TEXT(" ")
297   Иначе
297     Если (Args.Num() == 2)
299       Записывает в ABTestCmds[0] значение Args[0].TrimQuotes()
300       Записывает в ABTestCmds[1] значение Args[1].TrimQuotes()
302     Иначе
304       Вызывает ABTEST_LOG(TEXT("abtest command requires two (quoted) arguments or three args or 'stop' or 'scope'."))
305       Вызывает ABTEST_LOG(TEXT("Example: abtest \"r.MyCVar 0\" \"r.MyCVar 1\""))
306       Вызывает ABTEST_LOG(TEXT("Example: abtest r.MyCVar 0 1"))
307       Завершает вызов без значения
309 Вызывает Get().Start(ABTestCmds, false)
```

<a id="sym-1200945"></a>

## FABTest::Stop

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 312 · function

```
void FABTest::Stop()
```

AST · строки 312–326

```
314 Если (bABTestActive)
316   Вызывает ABTEST_LOG(TEXT("Running 'A' console command and stopping test."))
317   Вызывает SwitchTest(0)
318   Записывает в bABTestActive значение false
320 Иначе
320   Если (bFrameLog)
322     Вызывает ABTEST_LOG(TEXT("Stopping frame log."))
323     Записывает в bFrameLog значение false
325 Записывает в bABScopeTestActive значение false
```

<a id="sym-1200946"></a>

## FABTest::Start

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 328 · function

```
void FABTest::Start(FString * InABTestCmds,bool bScopeTest)
```

AST · строки 328–369

```
330 Если (bABTestActive)
332   Вызывает Stop()
335 Если (InABTestCmds)
337   Записывает в ABTestCmds[0] значение InABTestCmds[0]
338   Записывает в ABTestCmds[1] значение InABTestCmds[1]
340 Иначе
342   Записывает в ABTestCmds[0] значение FString()
343   Записывает в ABTestCmds[1] значение FString()
346 Записывает в bABScopeTestActive значение bScopeTest
348 Записывает в HistoryNum значение CVarABTestHistory.GetValueOnGameThread()
349 Записывает в ReportNum значение CVarABTestReportNum.GetValueOnGameThread()
350 Записывает в CoolDown значение CVarABTestCoolDown.GetValueOnGameThread()
351 Записывает в MinFramesPerTrial значение CVarABTestMinFramesPerTrial.GetValueOnGameThread()
352 Записывает в NumResamples значение CVarABTestNumResamples.GetValueOnGameThread()
354 Вызывает Samples.Empty(HistoryNum)
355 Вызывает ResampleAccumulators.Empty(NumResamples)
356 Вызывает ResampleAccumulators.AddZeroed(NumResamples)
357 Вызывает ResampleCount.Empty(NumResamples)
358 Вызывает ResampleCount.AddZeroed(NumResamples)
359 Записывает в ABTestNumSamples значение 0
360 Записывает в Totals[0] значение 0
361 Записывает в Totals[1] значение 0
362 Записывает в Counts[0] значение 0
363 Записывает в Counts[1] значение 0
364 Записывает в RemainingPrint значение ReportNum
366 Записывает в bABTestActive значение true
367 Вызывает SwitchTest(0)
368 Вызывает ABTEST_LOG(TEXT("abtest started with A = '%s' and B = '%s'"), *ABTestCmds[0], *ABTestCmds[1])
```

<a id="sym-1200947"></a>

## FABTest::SwitchTest

Source/Runtime/Core/Private/ProfilingDebugging/ABTesting.cpp, строка 371 · function

```
const TCHAR * FABTest::SwitchTest(int32 Index)
```

AST · строки 371–383

```
373 Записывает в RemainingCoolDown значение CoolDown
374 Записывает в CurrentTest значение Index
375 Записывает в RemainingTrial значение Stream.RandRange(MinFramesPerTrial, MinFramesPerTrial * 3)
376 Вызывает check(RemainingTrial)
378 Если (!bABScopeTestActive)
380   Возвращает *(ABTestCmds[CurrentTest])
382 Возвращает nullptr
```

<a id="sym-1200948"></a>

## PerfettoExternalProfiler::StartProfileInternal

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 23 · function

```
FString PerfettoExternalProfiler::StartProfileInternal(const FString & ProfilerArgs)
```

AST · строки 23–52

```
25 Объявляет — FString ActiveProfileName = FAndroidProfiler::StartCapture(ProfilerArgs, [](const FAndroidProfiler::FProfileResults& Results) { if (!Results.FilePath.IsEmpty()) { const FString FilenameOnly = FPaths::GetCleanFilename(Results.FilePath); const FString DestPath = FPaths::ProfilingDir() / FilenameOnly; UE_CLOGF(!Results.Error.IsEmpty(), LogProfilingDebugging, Warning, "Profile %ls completed with log: %ls", *Results.ProfileName, *Results.Error); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); // move the file to public path so adb can get to it. bool bFileMoved = PlatformFile.MoveFile(*DestPath, *Results.FilePath); if (!bFileMoved) { // copy the file if the move fails. bFileMoved = PlatformFile.CopyFile(*DestPath, *Results.FilePath); PlatformFile.DeleteFile(*Results.FilePath); } IAndroidPlatformFile& AndroidPlatformFile = IAndroidPlatformFile::GetPlatformPhysical(); const FString DestAbsolutePath = AndroidPlatformFile.FileRootPath(*DestPath); UE_LOGF(LogProfilingDebugging, Log, "Profile %ls complete, retrieve via 'adb pull %ls'", *Results.ProfileName, *DestAbsolutePath); } else { UE_LOGF(LogProfilingDebugging, Error, "Profile %ls failed: %ls", *Results.ProfileName, *Results.Error); } });
51 Возвращает ActiveProfileName
```

<a id="sym-1200949"></a>

## PerfettoExternalProfiler::StartProfileInternal::__anonab1a2ec70102

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 26 · function

```
PerfettoExternalProfiler::StartProfileInternal::__anonab1a2ec70102(const FAndroidProfiler::FProfileResults& Results)
```

Лямбда AST · строки 26–50

```
25 Захват лямбды — []
27 Если (!Results.FilePath.IsEmpty())
29   Объявляет — const FString FilenameOnly = FPaths::GetCleanFilename(Results.FilePath);
30   Объявляет — const FString DestPath = FPaths::ProfilingDir() / FilenameOnly;
31   Вызывает UE_CLOGF(!Results.Error.IsEmpty(), LogProfilingDebugging, Warning, "Profile %ls completed with log: %ls", *Results.ProfileName, *Results.Error)
32   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
34   Объявляет — bool bFileMoved = PlatformFile.MoveFile(*DestPath, *Results.FilePath);
35   Если (!bFileMoved)
38     Записывает в bFileMoved значение PlatformFile.CopyFile(*DestPath, *Results.FilePath)
39     Вызывает PlatformFile.DeleteFile(*Results.FilePath)
41   Объявляет — IAndroidPlatformFile& AndroidPlatformFile = IAndroidPlatformFile::GetPlatformPhysical();
43   Объявляет — const FString DestAbsolutePath = AndroidPlatformFile.FileRootPath(*DestPath);
44   Вызывает UE_LOGF(LogProfilingDebugging, Log, "Profile %ls complete, retrieve via 'adb pull %ls'", *Results.ProfileName, *DestAbsolutePath)
46 Иначе
48   Вызывает UE_LOGF(LogProfilingDebugging, Error, "Profile %ls failed: %ls", *Results.ProfileName, *Results.Error)
```

<a id="sym-1200950"></a>

## PerfettoExternalProfiler::CancelProfilerInternal

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 54 · function

```
void PerfettoExternalProfiler::CancelProfilerInternal(const FString & ProfileName)
```

Передаёт управление FAndroidProfiler::StopCapture с аргументами ProfileName. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FAndroidProfiler::StopCapture(ProfileName)
```

<a id="sym-1200951"></a>

## FPerfettoExternalProfiler::FPerfettoExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 70 · function

```
FPerfettoExternalProfiler::FPerfettoExternalProfiler()
```

AST · строки 70–74

```
73 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1200952"></a>

## FPerfettoExternalProfiler::~FPerfettoExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 77 · function

```
FPerfettoExternalProfiler::~FPerfettoExternalProfiler()
```

AST · строки 77–80

```
79 Вызывает IModularFeatures::Get().UnregisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1200953"></a>

## FPerfettoExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 83 · function

```
const TCHAR * FPerfettoExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "AndroidPerfetto" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT( "AndroidPerfetto" )
```

<a id="sym-1200954"></a>

## FPerfettoExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 89 · function

```
void FPerfettoExternalProfiler::ProfilerPauseFunction()
```

AST · строки 89–93

```
91 Объявляет — FScopeLock Lock(&ProfilerCS);
92 Вызывает FAndroidProfiler::StopCapture( ActiveProfileName )
```

<a id="sym-1200955"></a>

## FPerfettoExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 96 · function

```
void FPerfettoExternalProfiler::ProfilerResumeFunction()
```

AST · строки 96–100

```
98 Объявляет — FScopeLock Lock(&ProfilerCS);
99 Записывает в ActiveProfileName значение PerfettoExternalProfiler::StartProfileInternal( ProfilerArgs )
```

<a id="sym-1200956"></a>

## FPerfettoExternalProfiler::Register

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 102 · function

```
void FPerfettoExternalProfiler::Register()
```

AST · строки 102–135

```
104 Объявляет — FString CmdLineProfileArgsOverride;
105 Если (FParse::Value(FCommandLine::Get(), TEXT("-androidprofilerargs="), CmdLineProfileArgsOverride))
107   Записывает в ProfilerArgs значение CmdLineProfileArgsOverride
110 Если (FParse::Value(FCommandLine::Get(), TEXT("-androidprofilercsvargs="), CmdLineProfileArgsOverride))
112   Записывает в CSVProfilerArgs значение CmdLineProfileArgsOverride
115 Объявляет — FString FrameRange;
116 Объявляет — bool bEnableCSVProfiler = FParse::Param(FCommandLine::Get(), TEXT("-csvExtProfCpu"));
117 Если (FParse::Value(FCommandLine::Get(), TEXT("-csvExtProfCpu="), FrameRange))
119   Объявляет — FString Start, End;
120   Если (FrameRange.Split(TEXT(":"), &Start, &End))
122     Записывает в FrameStart значение FCString::Atoi(*Start)
123     Записывает в FrameEnd значение FCString::Atoi(*End)
125   Записывает в bEnableCSVProfiler значение true
128 Если (bEnableCSVProfiler)
130   Ветка препроцессора — #if CSV_PROFILER
131     Записывает в OnCSVStartCaptureHandle значение FCsvProfiler::Get()->OnCSVProfileStart().AddRaw(this, &FPerfettoExternalProfiler::StartDelegate)
132     Записывает в OnCSVStopCaptureHandle значение FCsvProfiler::Get()->OnCSVProfileEnd().AddRaw(this, &FPerfettoExternalProfiler::EndDelegate)
```

<a id="sym-1200957"></a>

## FPerfettoExternalProfiler::StartDelegate

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 137 · function

```
void FPerfettoExternalProfiler::StartDelegate()
```

AST · строки 137–143

```
139 Если (CSVCaptureMode == ECSVCaptureMode::None)
141   Записывает в CSVCaptureMode значение ECSVCaptureMode::Start
```

<a id="sym-1200958"></a>

## FPerfettoExternalProfiler::EndDelegate

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 145 · function

```
void FPerfettoExternalProfiler::EndDelegate()
```

AST · строки 145–152

```
147 Объявляет — FScopeLock Lock(&ProfilerCS);
148 Если (CSVCaptureMode != ECSVCaptureMode::None)
150   Записывает в CSVCaptureMode значение ECSVCaptureMode::Stop
```

<a id="sym-1200959"></a>

## FPerfettoExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 154 · function

```
void FPerfettoExternalProfiler::FrameSync()
```

AST · строки 154–188

```
156 Ветка препроцессора — #if CSV_PROFILER
157   Выбор ветви — switch (CSVCaptureMode)
159     Ветка ECSVCaptureMode::Start
161       Если (FCsvProfiler::Get()->GetCaptureFrameNumber() >= FrameStart)
163         Объявляет — FScopeLock Lock(&ProfilerCS);
164         Записывает в CSVActiveProfileName значение PerfettoExternalProfiler::StartProfileInternal(CSVProfilerArgs)
165         Записывает в CSVCaptureMode значение ECSVCaptureMode::InProgress
168       Выходит из ближайшего цикла или switch — break;
169     Ветка ECSVCaptureMode::InProgress
171       Если (FCsvProfiler::Get()->IsCapturing() && FCsvProfiler::Get()->GetCaptureFrameNumber() >= FrameEnd)
173         Записывает в CSVCaptureMode значение ECSVCaptureMode::Stop
176       Выходит из ближайшего цикла или switch — break;
177     Ветка ECSVCaptureMode::Stop
179       Объявляет — FScopeLock Lock(&ProfilerCS);
180       Вызывает FAndroidProfiler::StopCapture(CSVActiveProfileName)
181       Записывает в CSVCaptureMode значение ECSVCaptureMode::None
183       Выходит из ближайшего цикла или switch — break;
184     Ветка default
185       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1200960"></a>

## FPerfettoExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 192 · function

```
bool FPerfettoExternalProfiler::Initialize()
```

AST · строки 192–198

```
194 Записывает в ProfilerArgs значение TEXT("system duration=100 buffersize=10000")
196 Записывает в CSVProfilerArgs значение TEXT("system duration=1000 buffersize=10000 profilename=csvprofile")
197 Возвращает true
```

<a id="sym-1200961"></a>

## PerfettoExternalProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Android/AndroidExternalProfiler.cpp, строка 222 · function

```
PerfettoExternalProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 222–229

```
224 Объявляет — static TUniquePtr<FPerfettoExternalProfiler> PerfettoExternal = MakeUnique<FPerfettoExternalProfiler>();
225 Если ( !PerfettoExternal->Initialize() )
227   Вызывает PerfettoExternal.Reset()
```

<a id="sym-1200962"></a>

## MemoryTrace_IsActive

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 25 · prototype

```
bool MemoryTrace_IsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1200963"></a>

## FAppleMemoryProbe::~FAppleMemoryProbe

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 37 · function

```
FAppleMemoryProbe::~FAppleMemoryProbe()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Stop()
```

<a id="sym-1200964"></a>

## FAppleMemoryProbe::Start

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 42 · function

```
void FAppleMemoryProbe::Start()
```

AST · строки 42–54

```
44 Записывает в bRunThread значение true
46 Записывает в ScanThread значение MakeUnique<FThread>(TEXT("AppleMemoryProbe"), [this]() { while (bRunThread && (GAppleMemoryProbeInterval > 0.0f)) { ScanMemory(); FPlatformProcess::Sleep(GAppleMemoryProbeInterval); } }, 0, TPri_Lowest)
```

<a id="sym-1200965"></a>

## FAppleMemoryProbe::Start::__anon3e166f940102

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 47 · function

```
FAppleMemoryProbe::Start::__anon3e166f940102()
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [this]
48 Цикл с условием — while (bRunThread && (GAppleMemoryProbeInterval > 0.0f))
50   Вызывает ScanMemory()
51   Вызывает FPlatformProcess::Sleep(GAppleMemoryProbeInterval)
```

<a id="sym-1200966"></a>

## FAppleMemoryProbe::Stop

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 56 · function

```
void FAppleMemoryProbe::Stop()
```

AST · строки 56–61

```
58 Записывает в bRunThread значение false
59 Вызывает ScanThread->Join()
60 Вызывает ScanThread.Reset()
```

<a id="sym-1200967"></a>

## FAppleMemoryProbe::FMemoryRegion::FMemoryRegion

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 69 · function

```
FAppleMemoryProbe::FMemoryRegion::FMemoryRegion(const uint64 InBegin,const uint64 InEnd)
```

AST · строки 69–72

```
70 Инициализирует — : Begin(InBegin), End(InEnd)
71 Пустое тело функции.
```

<a id="sym-1200968"></a>

## FAppleMemoryProbe::FMemoryRegion::Overlap

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 74 · function

```
bool FAppleMemoryProbe::FMemoryRegion::Overlap(const FMemoryRegion & Other) const
```

AST · строки 74–77

```
76 Возвращает Begin <= Other.End && Other.Begin <= End
```

<a id="sym-1200969"></a>

## FAppleMemoryProbe::PageSize

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 107 · function

```
const uint64 FAppleMemoryProbe::PageSize()
```

AST · строки 107–110

```
109 Возвращает vm_page_size
```

<a id="sym-1200970"></a>

## FAppleMemoryProbe::PageMapIndexToMemoryRegion

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 112 · function

```
const FMemoryRegion FAppleMemoryProbe::PageMapIndexToMemoryRegion(const uint64 PageMapIndex)
```

AST · строки 112–119

```
114 Возвращает { PageMapIndex * kPageMapSize * PageSize(), (PageMapIndex + 1) * kPageMapSize * PageSize() - 1 }
```

<a id="sym-1200971"></a>

## FAppleMemoryProbe::PageIndexToPtr

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 121 · function

```
const uint64 FAppleMemoryProbe::PageIndexToPtr(const uint64 PageMapIndex,const uint64 PageIndex)
```

AST · строки 121–124

```
123 Возвращает PageMapIndex * kPageMapSize * kMinExpectedPageSize + PageIndex * PageSize()
```

<a id="sym-1200972"></a>

## FAppleMemoryProbe::ShouldScanRange

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 126 · function

```
bool FAppleMemoryProbe::ShouldScanRange(const uint32 VMTag)
```

AST · строки 126–130

```
129 Возвращает VMTag >= VM_MEMORY_APPLICATION_SPECIFIC_1 && VMTag < VM_MEMORY_APPLICATION_SPECIFIC_16
```

<a id="sym-1200973"></a>

## FAppleMemoryProbe::IsMemoryRegionValid

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 133 · function

```
bool FAppleMemoryProbe::IsMemoryRegionValid(const FMemoryRegion & Region)
```

AST · строки 133–137

```
135 Объявляет — const int32 Index = Algo::UpperBound(MemoryRegions, Region, [](const FMemoryRegion& A, const FMemoryRegion& B) {return A.Begin < B.Begin;});
136 Возвращает MemoryRegions[Index > 0 ? Index - 1 : 0].Overlap(Region)
```

<a id="sym-1200974"></a>

## FAppleMemoryProbe::IsMemoryRegionValid::__anon3e166f940202

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 135 · function

```
FAppleMemoryProbe::IsMemoryRegionValid::__anon3e166f940202(const FMemoryRegion& A, const FMemoryRegion& B)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — []
135 Возвращает A.Begin < B.Begin
```

<a id="sym-1200975"></a>

## FAppleMemoryProbe::ScanMemory

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 139 · function

```
void FAppleMemoryProbe::ScanMemory()
```

AST · строки 139–295

```
141 Если (!MemoryTrace_IsActive())
143   Завершает вызов без значения
146 Вызывает MemoryRegions.Empty()
148 Объявляет — const mach_port_t Task = mach_task_self();
149 Объявляет — vm_address_t NextAddr = 0;
150 Объявляет — vm_size_t Size = 0;
151 Объявляет — natural_t Depth = 0;
152 Объявляет — vm_region_submap_info_data_64_t Info = {};
153 Объявляет — mach_msg_type_number_t InfoCount = VM_REGION_SUBMAP_INFO_COUNT_64;
154 Объявляет — uint64_t ProgramSize = 0;
157 Цикл с условием — while (true)
159   Если (vm_region_recurse_64(Task, &NextAddr, &Size, &Depth, (vm_region_info_t)&Info, &InfoCount) != KERN_SUCCESS)
161     Записывает в NextAddr значение -1
162     Выходит из ближайшего цикла или switch — break;
165   Объявляет — const vm_address_t CurrAddr = NextAddr;
166   Обновляет NextAddr операцией += с Size
168   Если (!Info.is_submap)
170     Объявляет — Dl_info dl_info{};
171     Вызывает dladdr(reinterpret_cast<void*>(CurrAddr), &dl_info)
173     Если (dl_info.dli_fname != nullptr && FAnsiStringView(dl_info.dli_fname).EndsWith(TCHAR_TO_ANSI(FPlatformProcess::ExecutableName())))
176       Обновляет ProgramSize операцией += с Info.pages_resident * vm_page_size
180   Если (!ShouldScanRange(Info.user_tag))
182     Переходит к следующей итерации — continue;
185   Если (!MemoryRegions.IsEmpty())
187     Объявляет — FMemoryRegion& LastRegion = MemoryRegions.Last();
188     Если (LastRegion.End + 1 == CurrAddr)
190       Записывает в LastRegion.End значение NextAddr - 1
192     Иначе
194       Вызывает MemoryRegions.Emplace(CurrAddr, NextAddr - 1)
197   Иначе
199     Вызывает MemoryRegions.Emplace(CurrAddr, NextAddr - 1)
203 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
204   Вызывает FLowLevelMemTracker::Get().SetProgramSize(ProgramSize)
206 Вызывает FGenericPlatformMemory::SetProgramSize(ProgramSize)
208 Объявляет — struct { uint32 PageMaps; uint32 PageMapsFailed; uint32 IsPagedOut; uint32 IsPagedIn; uint32 IsFreedInSwap; } Stats = {};
217 Цикл — for (uint64 PageMapIndex = 0; PageMapIndex < kPageMapsCount; ++PageMapIndex)
219   Объявляет — TUniquePtr<FPageMapArray>& PageMap = PageMaps[PageMapIndex];
221   Объявляет — const FMemoryRegion Region = PageMapIndexToMemoryRegion(PageMapIndex);
222   Если (IsMemoryRegionValid(Region))
225     Если (mincore((const void*)Region.Begin, kPageMapSize * PageSize(), (char*)TempStatusVec) == 0)
227       Операция — Stats.PageMaps++
229     Иначе
231       Операция — Stats.PageMapsFailed++
232       Переходит к следующей итерации — continue;
235     Если (!PageMap.IsValid())
237       Записывает в PageMap значение MakeUnique<FPageMapArray>()
238       Вызывает PageMap->SetNum(kPageMapSize, false)
241     Цикл — for (int32 PageIndex = 0; PageIndex < (int32)kPageMapSize; ++PageIndex)
243       Объявляет — FBitReference PageMapStatus = (*PageMap)[PageIndex];
244       Объявляет — const bool bIsInCore = (TempStatusVec[PageIndex] & MINCORE_INCORE) != 0;
245       Объявляет — const bool bIsPagedOut = (TempStatusVec[PageIndex] & MINCORE_PAGED_OUT) != 0;
246       Объявляет — const bool bWasPagedOut = (bool)PageMapStatus;
248       Если (bWasPagedOut != bIsPagedOut)
250         Записывает в PageMapStatus значение bIsPagedOut
252         Объявляет — const uint64 Ptr = PageIndexToPtr(PageMapIndex, PageIndex);
254         Если (bIsPagedOut)
263           Вызывает MemoryTrace_SwapOp(Ptr, EMemoryTraceSwapOperation::PageOut)
264           Операция — Stats.IsPagedOut++
266         Иначе
266           Если (bIsInCore)
268             Вызывает MemoryTrace_SwapOp(Ptr, EMemoryTraceSwapOperation::PageIn)
269             Операция — Stats.IsPagedIn++
271           Иначе
271             Если (bWasPagedOut)
273               Вызывает MemoryTrace_SwapOp(Ptr, EMemoryTraceSwapOperation::FreeInSwap)
274               Операция — Stats.IsFreedInSwap++
279   Иначе
281     Если (PageMap.IsValid())
283       Объявляет — int32 PageIndex = INDEX_NONE;
284       Цикл с условием — while ((PageIndex = PageMap->FindFrom(true, PageIndex == INDEX_NONE ? 0 : PageIndex + 1)) != INDEX_NONE)
286         Объявляет — const uint64 Ptr = PageIndexToPtr(PageMapIndex, PageIndex);
287         Вызывает MemoryTrace_SwapOp(Ptr, EMemoryTraceSwapOperation::FreeInSwap)
288         Операция — Stats.IsFreedInSwap++
291       Вызывает PageMap.Reset()
```

<a id="sym-1200976"></a>

## MemoryTrace_InitMemoryProbe

Source/Runtime/Core/Private/ProfilingDebugging/Apple/AppleMemoryProbe.cpp, строка 298 · function

```
void MemoryTrace_InitMemoryProbe()
```

AST с фрагментами · строки 298–307

```
300 Объявляет — static TUniquePtr<FAppleMemoryProbe> MemoryProbe;
303 Вызывает dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ MemoryProbe = MakeUnique<FAppleMemoryProbe>(); MemoryProbe->Start(); })
```

<a id="sym-1200977"></a>

## FInstrumentsExternalProfiler::FInstrumentsExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 32 · function

```
FInstrumentsExternalProfiler::FInstrumentsExternalProfiler()
```

AST · строки 32–36

```
35 Вызывает IModularFeatures::Get().RegisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1200978"></a>

## FInstrumentsExternalProfiler::~FInstrumentsExternalProfiler

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 40 · function

```
FInstrumentsExternalProfiler::~FInstrumentsExternalProfiler()
```

AST · строки 40–43

```
42 Вызывает IModularFeatures::Get().UnregisterModularFeature( FExternalProfiler::GetFeatureName(), this )
```

<a id="sym-1200979"></a>

## FInstrumentsExternalProfiler::FrameSync

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 45 · function

```
void FInstrumentsExternalProfiler::FrameSync()
```

Передаёт управление FApplePlatformDebugEvents::DebugSignPost с аргументами 0, 0, 0, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FApplePlatformDebugEvents::DebugSignPost(0, 0, 0, 0, 0)
```

<a id="sym-1200980"></a>

## FInstrumentsExternalProfiler::GetProfilerName

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 51 · function

```
const TCHAR * FInstrumentsExternalProfiler::GetProfilerName() const
```

Возвращает результат TEXT с аргументами  "Instruments" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает TEXT( "Instruments" )
```

<a id="sym-1200981"></a>

## FInstrumentsExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 58 · function

```
void FInstrumentsExternalProfiler::ProfilerPauseFunction()
```

AST · строки 58–66

```
61 Если (Handle.IsValid())
63   Вызывает FPlatformProcess::TerminateProc(Handle)
64   Вызывает FPlatformProcess::CloseProc(Handle)
```

<a id="sym-1200982"></a>

## FInstrumentsExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 70 · function

```
void FInstrumentsExternalProfiler::ProfilerResumeFunction()
```

AST · строки 70–83

```
73 Если (!Handle.IsValid())
75   Объявляет — FString TemplatePath = FPaths::EngineDir() / TEXT("Instruments") / TEXT("UE4 System Trace.tracetemplate");
76   Если (!IFileManager::Get().FileExists(*TemplatePath))
78     Записывает в TemplatePath значение TEXT("Metal System Trace")
80   Объявляет — FString Params = FString::Printf(TEXT("-p %d -t \"%s\""), getpid(), *TemplatePath);
81   Записывает в Handle значение FPlatformProcess::CreateProc( TEXT("/usr/bin/instruments"), *Params, false, false, false, nullptr, 0, nullptr, nullptr, nullptr)
```

<a id="sym-1200983"></a>

## FInstrumentsExternalProfiler::Initialize

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 93 · function

```
bool FInstrumentsExternalProfiler::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-1200984"></a>

## InstrumentsProfiler::FAtModuleInit::FAtModuleInit

Source/Runtime/Core/Private/ProfilingDebugging/Apple/InstrumentsExternalProfiler.cpp, строка 109 · function

```
InstrumentsProfiler::FAtModuleInit::FAtModuleInit()
```

AST · строки 109–116

```
111 Объявляет — static TUniquePtr<FInstrumentsExternalProfiler> ProfilerInstruments = MakeUnique<FInstrumentsExternalProfiler>();
112 Если ( !ProfilerInstruments->Initialize() )
114   Вызывает ProfilerInstruments.Reset()
```

<a id="sym-1200985"></a>

## UE_TRACE_METADATA_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/AssetMetadataTrace.cpp, строка 10 · prototype

```
UE_TRACE_METADATA_EVENT_DEFINE(Asset)
```

[Одноимённые определения макроса](macros.md#macro-1993)

<a id="sym-1200986"></a>

## UE_TRACE_EVENT_DEFINE

Source/Runtime/Core/Private/ProfilingDebugging/AssetMetadataTrace.cpp, строка 13 · prototype

```
PackageId UE_TRACE_EVENT_DEFINE(Package,PackageMapping)
```

[Одноимённые определения макроса](macros.md#macro-1991)

<a id="sym-1200987"></a>

## FBootProfiling::GetBootDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 17 · function

```
double FBootProfiling::GetBootDuration()
```

AST · строки 17–20

```
19 Возвращает GEngineInitEndTime - GStartTime
```

<a id="sym-1200988"></a>

## FBootProfiling::GetPreInitPreStartupScreenDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 22 · function

```
double FBootProfiling::GetPreInitPreStartupScreenDuration()
```

AST · строки 22–25

```
24 Возвращает GEnginePreInitPreStartupScreenEndTime - GStartTime
```

<a id="sym-1200989"></a>

## FBootProfiling::GetPreInitPostStartupScreenDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 27 · function

```
double FBootProfiling::GetPreInitPostStartupScreenDuration()
```

AST · строки 27–30

```
29 Возвращает GEnginePreInitPostStartupScreenEndTime - GEnginePreInitPreStartupScreenEndTime
```

<a id="sym-1200990"></a>

## FBootProfiling::GetEngineInitDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 32 · function

```
double FBootProfiling::GetEngineInitDuration()
```

AST · строки 32–35

```
34 Возвращает GEngineInitEndTime - GEnginePreInitPostStartupScreenEndTime
```

<a id="sym-1200991"></a>

## FBootProfiling::OnPreInitPreStartupScreenComplete

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 37 · function

```
void FBootProfiling::OnPreInitPreStartupScreenComplete()
```

AST · строки 37–40

```
39 Записывает в GEnginePreInitPreStartupScreenEndTime значение FPlatformTime::Seconds()
```

<a id="sym-1200992"></a>

## FBootProfiling::OnPreInitPostStartupScreenComplete

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 42 · function

```
void FBootProfiling::OnPreInitPostStartupScreenComplete()
```

AST · строки 42–45

```
44 Записывает в GEnginePreInitPostStartupScreenEndTime значение FPlatformTime::Seconds()
```

<a id="sym-1200993"></a>

## FBootProfiling::OnInitComplete

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 47 · function

```
void FBootProfiling::OnInitComplete()
```

AST · строки 47–51

```
49 Записывает в GEngineInitEndTime значение FPlatformTime::Seconds()
50 Записывает в GEngineInitializing значение false
```

<a id="sym-1200994"></a>

## FBootProfiling::InitCounters

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 53 · function

```
void FBootProfiling::InitCounters()
```

AST · строки 53–70

```
55 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic([] { ++GAppSuspendedCounter[!GEngineInitializing]; GCurrentlyInBackground = true; })
60 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic([] { if (!GCurrentlyInBackground) { // never saw a WillEnterBackground event, which happens on e.g. PS4, so we have to bump GAppSuspendedCounter ++GAppSuspendedCounter[!GEngineInitializing]; } ++GAppActivatedCounter[!GEngineInitializing]; GCurrentlyInBackground = false; })
```

<a id="sym-1200995"></a>

## FBootProfiling::InitCounters::__anonebdeae2e0102

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 56 · function

```
FBootProfiling::InitCounters::__anonebdeae2e0102
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — []
57 Операция — ++GAppSuspendedCounter[!GEngineInitializing]
58 Записывает в GCurrentlyInBackground значение true
```

<a id="sym-1200996"></a>

## FBootProfiling::InitCounters::__anonebdeae2e0202

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 61 · function

```
FBootProfiling::InitCounters::__anonebdeae2e0202
```

Лямбда AST · строки 61–69

```
60 Захват лямбды — []
62 Если (!GCurrentlyInBackground)
65   Операция — ++GAppSuspendedCounter[!GEngineInitializing]
67 Операция — ++GAppActivatedCounter[!GEngineInitializing]
68 Записывает в GCurrentlyInBackground значение false
```

<a id="sym-1200997"></a>

## GetPhaseCounter

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 72 · function

```
int GetPhaseCounter(FBootProfiling::ECounterPhase phase,const int counters[2])
```

AST · строки 72–81

```
74 Выбор ветви — switch (phase)
76   Ветка FBootProfiling::ECounterPhase::DuringEngineInit
76     Возвращает counters[0]
77   Ветка FBootProfiling::ECounterPhase::PostEngineInit
77     Возвращает counters[1]
78   Ветка FBootProfiling::ECounterPhase::AllPhases
78     Возвращает counters[0] + counters[1]
79   Ветка default
79     Возвращает -1
```

<a id="sym-1200998"></a>

## FBootProfiling::GetAppSuspendedCounter

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 83 · function

```
int FBootProfiling::GetAppSuspendedCounter(ECounterPhase phase)
```

Возвращает результат GetPhaseCounter с аргументами phase, GAppSuspendedCounter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает GetPhaseCounter(phase, GAppSuspendedCounter)
```

<a id="sym-1200999"></a>

## FBootProfiling::GetAppActivatedCounter

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 88 · function

```
int FBootProfiling::GetAppActivatedCounter(ECounterPhase phase)
```

Возвращает результат GetPhaseCounter с аргументами phase, GAppActivatedCounter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetPhaseCounter(phase, GAppActivatedCounter)
```

<a id="sym-1201000"></a>

## FBootProfiling::AddBlockingDialogDuration

Source/Runtime/Core/Private/ProfilingDebugging/BootProfiling.cpp, строка 93 · function

```
void FBootProfiling::AddBlockingDialogDuration(double Seconds)
```

AST · строки 93–96

```
95 Обновляет GBlockingDialogDuration операцией += с Seconds
```

