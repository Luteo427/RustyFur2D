# Записи 1226001–1227000

[По модулям](README.md) · [Предыдущий том](symbols-1226.md) · [Следующий том](symbols-1228.md)

<a id="sym-1226001"></a>

## FRWAccessDetector::FRWAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 61 · function

```
FRWAccessDetector::FRWAccessDetector(FRWAccessDetector && Other)
```

AST · строки 61–64

```
63 Вызывает checkf(Other.AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be \"moved out\" while other threads access it"))
```

<a id="sym-1226002"></a>

## FRWAccessDetector::operator =

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 66 · function

```
FRWAccessDetector & FRWAccessDetector::operator =(FRWAccessDetector && Other)
```

Границы Ctags · строки 66–71

```
68 Вызывает checkf(AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be modified while other threads access it"))
69 Вызывает checkf(Other.AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be \"moved out\" while other threads access it"))
70 Возвращает *this
```

<a id="sym-1226003"></a>

## FRWAccessDetector::FRWAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 73 · function

```
FRWAccessDetector::FRWAccessDetector(const FRWAccessDetector & Other)
```

AST · строки 73–76

```
75 Вызывает checkf(Other.AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be copied while other threads access it"))
```

<a id="sym-1226004"></a>

## FRWAccessDetector::operator =

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 78 · function

```
FRWAccessDetector & FRWAccessDetector::operator =(const FRWAccessDetector & Other)
```

Границы Ctags · строки 78–83

```
80 Вызывает checkf(AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be modified while other threads access it"))
81 Вызывает checkf(Other.AtomicValue.load(std::memory_order_relaxed) == 0, TEXT("Detector cannot be copied while other threads access it"))
82 Возвращает *this
```

<a id="sym-1226005"></a>

## FRWAccessDetector::AcquireReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 89 · function

```
bool FRWAccessDetector::AcquireReadAccess() const
```

AST · строки 89–94

```
91 Объявляет — const bool ErrorDetected = (AtomicValue.fetch_add(1, std::memory_order_relaxed) & WriterBits) != 0;
92 Вызывает checkf(!ErrorDetected || UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Acquiring a read access while there is already a write access"))
93 Возвращает !ErrorDetected
```

<a id="sym-1226006"></a>

## FRWAccessDetector::ReleaseReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 100 · function

```
bool FRWAccessDetector::ReleaseReadAccess() const
```

AST · строки 100–105

```
102 Объявляет — const bool ErrorDetected = (AtomicValue.fetch_sub(1, std::memory_order_relaxed) & WriterBits) != 0;
103 Вызывает checkf(!ErrorDetected || UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Another thread asked to have a write access during this read access"))
104 Возвращает !ErrorDetected
```

<a id="sym-1226007"></a>

## FRWAccessDetector::AcquireWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 111 · function

```
bool FRWAccessDetector::AcquireWriteAccess() const
```

AST · строки 111–116

```
113 Объявляет — const bool ErrorDetected = AtomicValue.fetch_add(WriterIncrementValue, std::memory_order_relaxed) != 0;
114 Вызывает checkf(!ErrorDetected || UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Acquiring a write access while there are ongoing read or write access"))
115 Возвращает !ErrorDetected
```

<a id="sym-1226008"></a>

## FRWAccessDetector::ReleaseWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 122 · function

```
bool FRWAccessDetector::ReleaseWriteAccess() const
```

AST · строки 122–127

```
124 Объявляет — const bool ErrorDetected = AtomicValue.fetch_sub(WriterIncrementValue, std::memory_order_relaxed) != WriterIncrementValue;
125 Вызывает checkf(!ErrorDetected || UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Another thread asked to have a read or write access during this write access"))
126 Возвращает !ErrorDetected
```

<a id="sym-1226009"></a>

## FRWAccessDetector::UpgradeReadAccessToWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 133 · function

```
bool FRWAccessDetector::UpgradeReadAccessToWriteAccess() const
```

AST · строки 133–146

```
135 Объявляет — const bool bErrorDetected = AtomicValue.fetch_add(WriterIncrementValue, std::memory_order_relaxed) != 1;
137 Если (UNLIKELY(bErrorDetected))
139   Вызывает checkf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Upgrading a write access while there are ongoing read or write access"))
140   Возвращает false
144 Обновляет AtomicValue операцией -= с 1
145 Возвращает true
```

<a id="sym-1226010"></a>

## FRWRecursiveAccessDetector::AcquireWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 169 · function

```
bool FRWRecursiveAccessDetector::AcquireWriteAccess() const
```

AST · строки 169–186

```
171 Объявляет — uint32 CurThreadID = FPlatformTLS::GetCurrentThreadId();
173 Если (WriterThreadID == CurThreadID)
175   Операция — RecursiveDepth++
176   Возвращает true
178 Иначе
178   Если (FRWAccessDetector::AcquireWriteAccess())
180     Вызывает check(RecursiveDepth == 0)
181     Записывает в WriterThreadID значение CurThreadID
182     Операция — RecursiveDepth++
183     Возвращает true
185 Возвращает false
```

<a id="sym-1226011"></a>

## FRWRecursiveAccessDetector::ReleaseWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 192 · function

```
bool FRWRecursiveAccessDetector::ReleaseWriteAccess() const
```

AST · строки 192–213

```
194 Объявляет — uint32 CurThreadID = FPlatformTLS::GetCurrentThreadId();
195 Если (WriterThreadID == CurThreadID)
197   Вызывает check(RecursiveDepth > 0)
198   Операция — RecursiveDepth--
200   Если (RecursiveDepth == 0)
202     Записывает в WriterThreadID значение (uint32)-1
203     Возвращает FRWAccessDetector::ReleaseWriteAccess()
205   Возвращает true
207 Иначе
211   Возвращает FRWAccessDetector::ReleaseWriteAccess()
```

<a id="sym-1226012"></a>

## FRWFullyRecursiveAccessDetector::AcquireReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 230 · function

```
bool FRWFullyRecursiveAccessDetector::AcquireReadAccess() const
```

AST · строки 230–238

```
232 Объявляет — uint32 CurThreadID = FPlatformTLS::GetCurrentThreadId();
233 Если (WriterThreadID == CurThreadID)
235   Возвращает true
237 Возвращает FRWAccessDetector::AcquireReadAccess()
```

<a id="sym-1226013"></a>

## FRWFullyRecursiveAccessDetector::ReleaseReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 244 · function

```
bool FRWFullyRecursiveAccessDetector::ReleaseReadAccess() const
```

AST · строки 244–252

```
246 Объявляет — uint32 CurThreadID = FPlatformTLS::GetCurrentThreadId();
247 Если (WriterThreadID == CurThreadID)
249   Возвращает true
251 Возвращает FRWAccessDetector::ReleaseReadAccess()
```

<a id="sym-1226014"></a>

## TScopedReaderAccessDetector::TScopedReaderAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 264 · function

```
TScopedReaderAccessDetector::TScopedReaderAccessDetector(RWAccessDetector & InAccessDetector)
```

AST · строки 264–268

```
265 Инициализирует — : AccessDetector(InAccessDetector)
267 Вызывает AccessDetector.AcquireReadAccess()
```

<a id="sym-1226015"></a>

## TScopedReaderAccessDetector::~TScopedReaderAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 270 · function

```
UE_FORCEINLINE_HINT TScopedReaderAccessDetector::~TScopedReaderAccessDetector()
```

Передаёт управление AccessDetector.ReleaseReadAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает AccessDetector.ReleaseReadAccess()
```

<a id="sym-1226016"></a>

## MakeScopedReaderAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 279 · function

```
UE_FORCEINLINE_HINT TScopedReaderAccessDetector<RWAccessDetector> MakeScopedReaderAccessDetector(RWAccessDetector & InAccessDetector)
```

AST · строки 279–282

```
281 Возвращает TScopedReaderAccessDetector<RWAccessDetector>(InAccessDetector)
```

<a id="sym-1226017"></a>

## TScopedWriterDetector::TScopedWriterDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 288 · function

```
TScopedWriterDetector::TScopedWriterDetector(RWAccessDetector & InAccessDetector)
```

AST · строки 288–292

```
289 Инициализирует — : AccessDetector(InAccessDetector)
291 Вызывает AccessDetector.AcquireWriteAccess()
```

<a id="sym-1226018"></a>

## TScopedWriterDetector::~TScopedWriterDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 294 · function

```
UE_FORCEINLINE_HINT TScopedWriterDetector::~TScopedWriterDetector()
```

Передаёт управление AccessDetector.ReleaseWriteAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает AccessDetector.ReleaseWriteAccess()
```

<a id="sym-1226019"></a>

## MakeScopedWriterAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 303 · function

```
UE_FORCEINLINE_HINT TScopedWriterDetector<RWAccessDetector> MakeScopedWriterAccessDetector(RWAccessDetector & InAccessDetector)
```

AST · строки 303–306

```
305 Возвращает TScopedWriterDetector<RWAccessDetector>(InAccessDetector)
```

<a id="sym-1226020"></a>

## FMRSWRecursiveAccessDetector::FState::FState

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 330 · function

```
FMRSWRecursiveAccessDetector::FState::FState()
```

AST · строки 330–334

```
331 Инициализирует — : Value(0)
333 Операция — static_assert(sizeof(FState) == sizeof(uint64));
```

<a id="sym-1226021"></a>

## FMRSWRecursiveAccessDetector::FState::FState

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 336 · function

```
FMRSWRecursiveAccessDetector::FState::FState(uint64 InValue)
```

AST · строки 336–339

```
337 Инициализирует — : Value(InValue)
338 Пустое тело функции.
```

<a id="sym-1226022"></a>

## FMRSWRecursiveAccessDetector::FState::FState

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 341 · function

```
FMRSWRecursiveAccessDetector::FState::FState(uint32 InReaderNum,uint32 InWriterNum,uint32 InWriterThreadId)
```

AST · строки 341–346

```
342 Инициализирует — : ReaderNum(InReaderNum) , WriterNum(InWriterNum) , WriterThreadId(InWriterThreadId)
345 Пустое тело функции.
```

<a id="sym-1226023"></a>

## FMRSWRecursiveAccessDetector::FState::GetWriterThreadId

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 348 · function

```
uint32 FMRSWRecursiveAccessDetector::FState::GetWriterThreadId() const
```

AST · строки 348–351

```
350 Возвращает WriterThreadId - 1
```

<a id="sym-1226024"></a>

## FMRSWRecursiveAccessDetector::FState::SetWriterThreadId

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 353 · function

```
void FMRSWRecursiveAccessDetector::FState::SetWriterThreadId(uint32 ThreadId)
```

AST · строки 353–356

```
355 Записывает в WriterThreadId значение ThreadId + 1
```

<a id="sym-1226025"></a>

## FMRSWRecursiveAccessDetector::LoadState

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 362 · function

```
UE_FORCEINLINE_HINT FState FMRSWRecursiveAccessDetector::LoadState() const
```

AST · строки 362–365

```
364 Возвращает FState(State.load(std::memory_order_relaxed))
```

<a id="sym-1226026"></a>

## FMRSWRecursiveAccessDetector::ExchangeState

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 367 · function

```
UE_FORCEINLINE_HINT FState FMRSWRecursiveAccessDetector::ExchangeState(FState NewState)
```

AST · строки 367–370

```
369 Возвращает FState(State.exchange(NewState.Value, std::memory_order_relaxed))
```

<a id="sym-1226027"></a>

## FMRSWRecursiveAccessDetector::IncrementReaderNum

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 372 · function

```
FState FMRSWRecursiveAccessDetector::IncrementReaderNum() const
```

AST · строки 372–376

```
374 Объявляет — constexpr FState OneReader{ 1, 0, 0 };
375 Возвращает FState(State.fetch_add(OneReader.Value, std::memory_order_relaxed))
```

<a id="sym-1226028"></a>

## FMRSWRecursiveAccessDetector::DecrementReaderNum

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 378 · function

```
FState FMRSWRecursiveAccessDetector::DecrementReaderNum() const
```

AST · строки 378–382

```
380 Объявляет — constexpr FState OneReader{ 1, 0, 0 };
381 Возвращает FState(State.fetch_sub(OneReader.Value, std::memory_order_relaxed))
```

<a id="sym-1226029"></a>

## operator ==

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 384 · function

```
UE_FORCEINLINE_HINT bool operator ==(FState L,FState R)
```

Результат определяет оператор == для левого операнда L.Value и правого операнда R.Value.

AST · строки 384–387

```
386 Возвращает L.Value == R.Value
```

<a id="sym-1226030"></a>

## FMRSWRecursiveAccessDetector::CheckOtherThreadWriters

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 389 · function

```
bool FMRSWRecursiveAccessDetector::CheckOtherThreadWriters(FState InState)
```

AST · строки 389–406

```
391 Если (InState.WriterNum != 0)
393   Объявляет — uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
394   Если (InState.GetWriterThreadId() != CurrentThreadId)
396     Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Data race detected! Acquiring read access on thread %u concurrently with %d writers on thread %u:\nCurrent thread %u callstack:\n%s\nWriter thread %u callstack:\n%s"), CurrentThreadId, InState.WriterNum, InState.GetWriterThreadId(), CurrentThreadId, *GetCurrentThreadCallstack(), InState.GetWriterThreadId(), *GetThreadCallstack(InState.GetWriterThreadId()))
402     Возвращает false
405 Возвращает true
```

<a id="sym-1226031"></a>

## FMRSWRecursiveAccessDetector::GetCurrentThreadCallstack

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 408 · function

```
FString FMRSWRecursiveAccessDetector::GetCurrentThreadCallstack()
```

AST · строки 408–414

```
410 Объявляет — const SIZE_T StackTraceSize = 65536;
411 Объявляет — ANSICHAR StackTrace[StackTraceSize] = { 0 };
412 Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 0)
413 Возвращает ANSI_TO_TCHAR(StackTrace)
```

<a id="sym-1226032"></a>

## FMRSWRecursiveAccessDetector::GetThreadCallstack

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 416 · function

```
FString FMRSWRecursiveAccessDetector::GetThreadCallstack(uint32 ThreadId)
```

AST · строки 416–433

```
418 Если (ThreadId == uint32(-1))
420   Возвращает TEXT("[none]")
424 Если (FPlatformTLS::GetCurrentThreadId() == ThreadId)
426   Возвращает GetCurrentThreadCallstack()
429 Объявляет — const SIZE_T StackTraceSize = 65536;
430 Объявляет — ANSICHAR StackTrace[StackTraceSize] = { 0 };
431 Вызывает FPlatformStackWalk::ThreadStackWalkAndDump(StackTrace, StackTraceSize, 0, ThreadId)
432 Возвращает ANSI_TO_TCHAR(StackTrace)
```

<a id="sym-1226033"></a>

## FMRSWRecursiveAccessDetector::FDestructionSentinel::FDestructionSentinel

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 446 · function

```
UE_FORCEINLINE_HINT FMRSWRecursiveAccessDetector::FDestructionSentinel::FDestructionSentinel(EAccessType InAccessType)
```

Границы Ctags · строки 446–449

```
448 Пустое тело функции.
```

<a id="sym-1226034"></a>

## FMRSWRecursiveAccessDetector::GetDestructionSentinelStackTls

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 461 · prototype

```
FDestructionSentinelStackTls & FMRSWRecursiveAccessDetector::GetDestructionSentinelStackTls()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199758)

<a id="sym-1226035"></a>

## FMRSWRecursiveAccessDetector::GetReadersTls

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 477 · prototype

```
FReadersTls & FMRSWRecursiveAccessDetector::GetReadersTls()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199757)

<a id="sym-1226036"></a>

## FMRSWRecursiveAccessDetector::RemoveReaderFromTls

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 479 · function

```
void FMRSWRecursiveAccessDetector::RemoveReaderFromTls() const
```

AST · строки 479–498

```
481 Объявляет — int32 ReaderIndex = GetReadersTls().IndexOfByPredicate([this](FReaderNum ReaderNum) { return ReaderNum.Reader == this; });
483 Вызывает ensureMsgf(ReaderIndex != INDEX_NONE, TEXT("Either invalid usage of the access detector (no matching AcquireReadAccess()) or the access detector was trivially relocated (this instance is not registered): %u readers, %u writers on thread %u:\nCurrent thread %u callstack:\n%s"), LoadState().ReaderNum, LoadState().WriterNum, LoadState().GetWriterThreadId(), FPlatformTLS::GetCurrentThreadId(), *GetCurrentThreadCallstack())
488 Если (ReaderIndex == INDEX_NONE)
490   Завершает вызов без значения
493 Объявляет — uint32 ReaderNum = --GetReadersTls()[ReaderIndex].Num;
494 Если (ReaderNum == 0)
496   Вызывает GetReadersTls().RemoveAtSwap(ReaderIndex, EAllowShrinking::No)
```

<a id="sym-1226037"></a>

## FMRSWRecursiveAccessDetector::RemoveReaderFromTls::__anon0f18509c0202

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 481 · function

```
FMRSWRecursiveAccessDetector::RemoveReaderFromTls::__anon0f18509c0202(FReaderNum ReaderNum)
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — [this]
481 Возвращает ReaderNum.Reader == this
```

<a id="sym-1226038"></a>

## FMRSWRecursiveAccessDetector::FMRSWRecursiveAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 502 · prototype

```
FMRSWRecursiveAccessDetector::FMRSWRecursiveAccessDetector()
```

Явное объявление · строки 502–502

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226039"></a>

## FMRSWRecursiveAccessDetector::FMRSWRecursiveAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 504 · function

```
UE_FORCEINLINE_HINT FMRSWRecursiveAccessDetector::FMRSWRecursiveAccessDetector(const FMRSWRecursiveAccessDetector & Other)
```

AST · строки 504–508

```
507 Вызывает CheckOtherThreadWriters(Other.LoadState())
```

<a id="sym-1226040"></a>

## FMRSWRecursiveAccessDetector::operator =

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 510 · function

```
FMRSWRecursiveAccessDetector & FMRSWRecursiveAccessDetector::operator =(const FMRSWRecursiveAccessDetector & Other)
```

Границы Ctags · строки 510–515

```
513 Вызывает CheckOtherThreadWriters(Other.LoadState())
514 Возвращает *this
```

<a id="sym-1226041"></a>

## FMRSWRecursiveAccessDetector::~FMRSWRecursiveAccessDetector

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 519 · function

```
FMRSWRecursiveAccessDetector::~FMRSWRecursiveAccessDetector()
```

AST · строки 519–556

```
523 Объявляет — FState ExpectedState;
524 Цикл — for (int DestructionSentinelIndex = 0; DestructionSentinelIndex != GetDestructionSentinelStackTls().Num(); ++DestructionSentinelIndex)
526   Объявляет — FDestructionSentinel& DestructionSentinel = *GetDestructionSentinelStackTls()[DestructionSentinelIndex];
527   Если (DestructionSentinel.Accessor == this)
529     Записывает в DestructionSentinel.bDestroyed значение true
530     Если (DestructionSentinel.AccessType == EAccessType::Reader)
532       Операция — ++ExpectedState.ReaderNum
534       Вызывает RemoveReaderFromTls()
536     Иначе
538       Операция — ++ExpectedState.WriterNum
539       Вызывает ExpectedState.SetWriterThreadId(FPlatformTLS::GetCurrentThreadId())
542     Вызывает GetDestructionSentinelStackTls().RemoveAtSwap(DestructionSentinelIndex)
543     Операция — --DestructionSentinelIndex
547 Если (LoadState().Value != ExpectedState.Value)
549   Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Race detector destroyed while being accessed on another thread: %d readers, %d writers on thread %u:\nCurrent thread %u callstack:\n%s\nWriter thread %u callstack:\n%s"), LoadState().ReaderNum - ExpectedState.ReaderNum, LoadState().WriterNum - ExpectedState.WriterNum, LoadState().GetWriterThreadId(), FPlatformTLS::GetCurrentThreadId(), *GetCurrentThreadCallstack(), LoadState().GetWriterThreadId(), *GetThreadCallstack(LoadState().GetWriterThreadId()))
```

<a id="sym-1226042"></a>

## FMRSWRecursiveAccessDetector::AcquireReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 558 · function

```
bool FMRSWRecursiveAccessDetector::AcquireReadAccess() const
```

AST · строки 558–578

```
560 Объявляет — FState PrevState = IncrementReaderNum();
562 Объявляет — bool bSuccess = CheckOtherThreadWriters(PrevState);
565 Объявляет — int32 ReaderIndex = PrevState.ReaderNum == 0 ? INDEX_NONE : GetReadersTls().IndexOfByPredicate([this](FReaderNum ReaderNum) { return ReaderNum.Reader == this; });
568 Если (ReaderIndex == INDEX_NONE)
570   Вызывает GetReadersTls().Add(FReaderNum{this, 1})
572 Иначе
574   Операция — ++GetReadersTls()[ReaderIndex].Num
577 Возвращает bSuccess
```

<a id="sym-1226043"></a>

## FMRSWRecursiveAccessDetector::AcquireReadAccess::__anon0f18509c0302

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 567 · function

```
FMRSWRecursiveAccessDetector::AcquireReadAccess::__anon0f18509c0302(FReaderNum ReaderNum)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [this]
567 Возвращает ReaderNum.Reader == this
```

<a id="sym-1226044"></a>

## FMRSWRecursiveAccessDetector::AcquireReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 582 · function

```
bool FMRSWRecursiveAccessDetector::AcquireReadAccess(FDestructionSentinel & DestructionSentinel) const
```

AST · строки 582–588

```
584 Записывает в DestructionSentinel.Accessor значение this
585 Вызывает GetDestructionSentinelStackTls().Add(&DestructionSentinel)
587 Возвращает AcquireReadAccess()
```

<a id="sym-1226045"></a>

## FMRSWRecursiveAccessDetector::ReleaseReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 590 · function

```
bool FMRSWRecursiveAccessDetector::ReleaseReadAccess() const
```

AST · строки 590–596

```
592 Вызывает RemoveReaderFromTls()
593 Вызывает DecrementReaderNum()
595 Возвращает true
```

<a id="sym-1226046"></a>

## FMRSWRecursiveAccessDetector::ReleaseReadAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 600 · function

```
bool FMRSWRecursiveAccessDetector::ReleaseReadAccess(FDestructionSentinel & DestructionSentinel) const
```

AST · строки 600–611

```
602 Объявляет — bool bSuccess = ReleaseReadAccess();
604 Вызывает checkSlow(DestructionSentinel.Accessor == this)
605 Вызывает checkfSlow(GetDestructionSentinelStackTls().Num() != 0, TEXT("An attempt to remove a not registered destruction sentinel"))
606 Вызывает checkfSlow(GetDestructionSentinelStackTls().Last() == &DestructionSentinel, TEXT("Mismatched destruction sentinel: %p != %p"), GetDestructionSentinelStackTls().Last(), &DestructionSentinel)
608 Вызывает GetDestructionSentinelStackTls().RemoveAtSwap(GetDestructionSentinelStackTls().Num() - 1)
610 Возвращает bSuccess
```

<a id="sym-1226047"></a>

## FMRSWRecursiveAccessDetector::AcquireWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 613 · function

```
bool FMRSWRecursiveAccessDetector::AcquireWriteAccess()
```

AST · строки 613–674

```
615 Объявляет — FState LocalState = LoadState();
616 Объявляет — bool bSuccess = true;
618 Если (LocalState.ReaderNum >= 1)
620   Объявляет — int32 ReaderIndex = GetReadersTls().IndexOfByPredicate([this](FReaderNum ReaderNum) { return ReaderNum.Reader == this; });
622   Если (ReaderIndex == INDEX_NONE)
624     Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Either a race detected (%u reader(s) on another thread(s) while acquiring write access on the current thread) or the access detector was trivially relocated:\nCurrent thread %u callstack:\n%s"), LocalState.ReaderNum, FPlatformTLS::GetCurrentThreadId(), *GetCurrentThreadCallstack())
628     Возвращает false
631   Если (GetReadersTls()[ReaderIndex].Num != LocalState.ReaderNum)
633     Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Data race detected: %d reader(s) on another thread(s) while acquiring write access.\nCurrent thread %u callstack:\n%s"), LocalState.ReaderNum - GetReadersTls()[ReaderIndex].Num, FPlatformTLS::GetCurrentThreadId(), *GetCurrentThreadCallstack())
637     Записывает в bSuccess значение false
641 Объявляет — uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
642 Если (LocalState.WriterNum != 0)
644   Если (LocalState.GetWriterThreadId() != CurrentThreadId)
646     Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Data race detected: acquiring write access on thread %u concurrently with %d writers on thread %u:\nCurrent thread %u callstack:\n%s\nWriter thread %u callstack:\n%s"), CurrentThreadId, LocalState.WriterNum, LocalState.GetWriterThreadId(), CurrentThreadId, *GetCurrentThreadCallstack(), LocalState.GetWriterThreadId(), *GetThreadCallstack(LocalState.GetWriterThreadId()))
652     Записывает в bSuccess значение false
656 Объявляет — FState NewState{ LocalState.ReaderNum, LocalState.WriterNum + 1u, CurrentThreadId + 1 };
657 Объявляет — FState PrevState = ExchangeState(NewState);
659 Если (LocalState != PrevState)
661   Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Data race detected: other thread(s) activity during acquiring write access on thread %u: %u -> %u readers, %u -> %u writers on thread %u -> %u:\nCurrent thread %u callstack:\n%s\nWriter thread %u callstack:\n%s"), CurrentThreadId, LocalState.ReaderNum, PrevState.ReaderNum, LocalState.WriterNum, PrevState.WriterNum, LocalState.GetWriterThreadId(), PrevState.GetWriterThreadId(), CurrentThreadId, *GetCurrentThreadCallstack(), PrevState.GetWriterThreadId(), *GetThreadCallstack(PrevState.GetWriterThreadId()))
670   Записывает в bSuccess значение false
673 Возвращает bSuccess
```

<a id="sym-1226048"></a>

## FMRSWRecursiveAccessDetector::AcquireWriteAccess::__anon0f18509c0402

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 620 · function

```
FMRSWRecursiveAccessDetector::AcquireWriteAccess::__anon0f18509c0402(FReaderNum ReaderNum)
```

Лямбда AST · строки 620–620

```
620 Захват лямбды — [this]
620 Возвращает ReaderNum.Reader == this
```

<a id="sym-1226049"></a>

## FMRSWRecursiveAccessDetector::AcquireWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 678 · function

```
bool FMRSWRecursiveAccessDetector::AcquireWriteAccess(FDestructionSentinel & DestructionSentinel)
```

AST · строки 678–684

```
680 Записывает в DestructionSentinel.Accessor значение this
681 Вызывает GetDestructionSentinelStackTls().Add(&DestructionSentinel)
683 Возвращает AcquireWriteAccess()
```

<a id="sym-1226050"></a>

## FMRSWRecursiveAccessDetector::ReleaseWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 686 · function

```
bool FMRSWRecursiveAccessDetector::ReleaseWriteAccess()
```

AST · строки 686–709

```
688 Объявляет — FState LocalState = LoadState();
690 Объявляет — uint32 WriterThreadId = LocalState.WriterNum != 1 ? LocalState.WriterThreadId : InvalidThreadId;
691 Объявляет — FState NewState{ LocalState.ReaderNum, LocalState.WriterNum - 1u, WriterThreadId };
692 Объявляет — FState PrevState = ExchangeState(NewState);
694 Если (LocalState != PrevState)
696   Вызывает ensureMsgf(UE::Private::FMTAccessDetectorOptions::bSuppressCheckFailure, TEXT("Data race detected: other thread(s) activity during releasing write access on thread %d: %u -> %u readers, %u -> %u writers on thread %u -> %u\nCurrent thread %u callstack:\n%s\nWriter thread %u callstack:\n%s"), FPlatformTLS::GetCurrentThreadId(), LocalState.ReaderNum, PrevState.ReaderNum, LocalState.WriterNum, PrevState.WriterNum, LocalState.GetWriterThreadId(), PrevState.GetWriterThreadId(), FPlatformTLS::GetCurrentThreadId(), *GetCurrentThreadCallstack(), PrevState.GetWriterThreadId(), *GetThreadCallstack(PrevState.GetWriterThreadId()))
705   Возвращает false
708 Возвращает true
```

<a id="sym-1226051"></a>

## FMRSWRecursiveAccessDetector::ReleaseWriteAccess

Source/Runtime/Core/Public/Misc/MTAccessDetector.h, строка 713 · function

```
bool FMRSWRecursiveAccessDetector::ReleaseWriteAccess(FDestructionSentinel & DestructionSentinel)
```

AST · строки 713–725

```
715 Объявляет — bool bSuccess = ReleaseWriteAccess();
717 Объявляет — FDestructionSentinelStackTls& DestructionSentinelStackTls = GetDestructionSentinelStackTls();
718 Вызывает checkSlow(DestructionSentinel.Accessor == this)
719 Вызывает checkfSlow(GetDestructionSentinelStackTls().Num() != 0, TEXT("An attempt to remove a not registered destruction sentinel"))
720 Вызывает checkfSlow(GetDestructionSentinelStackTls().Last() == &DestructionSentinel, TEXT("Mismatched destruction sentinel: %p != %p"), GetDestructionSentinelStackTls().Last(), &DestructionSentinel)
722 Вызывает GetDestructionSentinelStackTls().RemoveAtSwap(GetDestructionSentinelStackTls().Num() - 1)
724 Возвращает bSuccess
```

<a id="sym-1226052"></a>

## FRWTransactionallySafeAccessDetectorDefinition::FRWTransactionallySafeAccessDetectorDefinition

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 35 · function

```
FRWTransactionallySafeAccessDetectorDefinition::FRWTransactionallySafeAccessDetectorDefinition()
```

AST · строки 35–37

```
35 Инициализирует — : State(MakeShared<FState>())
36 Пустое тело функции.
```

<a id="sym-1226053"></a>

## FRWTransactionallySafeAccessDetectorDefinition::AcquireReadAccess

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 49 · function

```
bool FRWTransactionallySafeAccessDetectorDefinition::AcquireReadAccess() const
```

AST · строки 49–87

```
51 Если (!AutoRTFM::IsIdle())
53   Объявляет — const bool bResult = AutoRTFM::Open([&] { // The transactional system which can increment the lock counts // is always single-threaded, thus this is safe to check without atomicity. if (0 == State->ReadLockCount && 0 == State->WriteLockCount) { if (UNLIKELY(!State->Detector.AcquireReadAccess())) { return false; } } State->ReadLockCount += 1; return true; });
69   Если (UNLIKELY(!bResult))
71     Возвращает false
74   Вызывает RegisterOnAbortRelease()
75   Возвращает true
77 Иначе
79   Если (UNLIKELY(!State->Detector.AcquireReadAccess()))
81     Возвращает false
84   Вызывает ensure(0 == State->WriteLockCount)
85   Возвращает true
```

<a id="sym-1226054"></a>

## FRWTransactionallySafeAccessDetectorDefinition::AcquireReadAccess::__anon60b8d2930102

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 54 · function

```
FRWTransactionallySafeAccessDetectorDefinition::AcquireReadAccess::__anon60b8d2930102
```

Лямбда AST · строки 54–67

```
53 Захват лямбды — [&]
57 Если (0 == State->ReadLockCount && 0 == State->WriteLockCount)
59   Если (UNLIKELY(!State->Detector.AcquireReadAccess()))
61     Возвращает false
65 Обновляет State->ReadLockCount операцией += с 1
66 Возвращает true
```

<a id="sym-1226055"></a>

## FRWTransactionallySafeAccessDetectorDefinition::ReleaseReadAccess

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 93 · function

```
bool FRWTransactionallySafeAccessDetectorDefinition::ReleaseReadAccess() const
```

AST · строки 93–108

```
95 Если (!AutoRTFM::IsIdle())
97   Вызывает RegisterOnCommitRelease()
101   Возвращает true
103 Иначе
105   Вызывает ensure(0 == State->WriteLockCount)
106   Возвращает State->Detector.ReleaseReadAccess()
```

<a id="sym-1226056"></a>

## FRWTransactionallySafeAccessDetectorDefinition::AcquireWriteAccess

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 114 · function

```
bool FRWTransactionallySafeAccessDetectorDefinition::AcquireWriteAccess() const
```

AST · строки 114–161

```
116 Если (!AutoRTFM::IsIdle())
118   Объявляет — const bool bResult = AutoRTFM::Open([&] { if ((0 == State->ReadLockCount) && (0 == State->WriteLockCount)) { // There have been no prior calls to `AcquireReadAccess` // so we can just claim write access directly. if (UNLIKELY(!State->Detector.AcquireWriteAccess())) { return false; } } else if (0 == State->WriteLockCount) { // There was a prior call to `AcquireReadAccess` so we need // to upgrade our read access to write access. if (UNLIKELY(!State->Detector.UpgradeReadAccessToWriteAccess())) { return false; } } State->WriteLockCount += 1; return true; });
143   Если (UNLIKELY(!bResult))
145     Возвращает false
148   Вызывает RegisterOnAbortRelease()
149   Возвращает true
151 Иначе
153   Если (UNLIKELY(!State->Detector.AcquireWriteAccess()))
155     Возвращает false
158   Вызывает ensure((0 == State->ReadLockCount) && (0 == State->WriteLockCount))
159   Возвращает true
```

<a id="sym-1226057"></a>

## FRWTransactionallySafeAccessDetectorDefinition::AcquireWriteAccess::__anon60b8d2930202

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 119 · function

```
FRWTransactionallySafeAccessDetectorDefinition::AcquireWriteAccess::__anon60b8d2930202
```

Лямбда AST · строки 119–141

```
118 Захват лямбды — [&]
120 Если ((0 == State->ReadLockCount) && (0 == State->WriteLockCount))
124   Если (UNLIKELY(!State->Detector.AcquireWriteAccess()))
126     Возвращает false
129 Иначе
129   Если (0 == State->WriteLockCount)
133     Если (UNLIKELY(!State->Detector.UpgradeReadAccessToWriteAccess()))
135       Возвращает false
139 Обновляет State->WriteLockCount операцией += с 1
140 Возвращает true
```

<a id="sym-1226058"></a>

## FRWTransactionallySafeAccessDetectorDefinition::ReleaseWriteAccess

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 167 · function

```
bool FRWTransactionallySafeAccessDetectorDefinition::ReleaseWriteAccess() const
```

AST · строки 167–182

```
169 Если (!AutoRTFM::IsIdle())
171   Вызывает RegisterOnCommitRelease()
175   Возвращает true
177 Иначе
179   Вызывает ensure((0 == State->ReadLockCount) && (0 == State->WriteLockCount))
180   Возвращает State->Detector.ReleaseWriteAccess()
```

<a id="sym-1226059"></a>

## FRWTransactionallySafeAccessDetectorDefinition::FState::FState

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 199 · prototype

```
UE_AUTORTFM_ALWAYS_OPEN FRWTransactionallySafeAccessDetectorDefinition::FState::FState()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226060"></a>

## FRWTransactionallySafeAccessDetectorDefinition::FState::~FState

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 203 · function

```
UE_AUTORTFM_ALWAYS_OPEN FRWTransactionallySafeAccessDetectorDefinition::FState::~FState()
```

AST · строки 203–207

```
205 Вызывает ensure(0 == ReadLockCount)
206 Вызывает ensure(0 == WriteLockCount)
```

<a id="sym-1226061"></a>

## FRWTransactionallySafeAccessDetectorDefinition::ReleaseAccess

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 210 · function

```
UE_AUTORTFM_NOAUTORTFM void FRWTransactionallySafeAccessDetectorDefinition::ReleaseAccess(TSharedPtr<FState> State)
```

AST · строки 210–235

```
212 Если (0 < State->ReadLockCount)
214   Обновляет State->ReadLockCount операцией -= с 1
216   Если ((0 == State->ReadLockCount) && (0 == State->WriteLockCount))
218     Вызывает State->Detector.ReleaseReadAccess()
221 Иначе
221   Если (0 < State->WriteLockCount)
223     Обновляет State->WriteLockCount операцией -= с 1
225     Если (0 == State->WriteLockCount)
227       Вызывает State->Detector.ReleaseWriteAccess()
230   Иначе
233     Вызывает check(false)
```

<a id="sym-1226062"></a>

## FRWTransactionallySafeAccessDetectorDefinition::RegisterOnAbortRelease

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 237 · function

```
UE_FORCEINLINE_HINT void FRWTransactionallySafeAccessDetectorDefinition::RegisterOnAbortRelease() const
```

AST · строки 237–245

```
241 Вызывает AutoRTFM::OnAbort([State = AutoRTFM::TOpenWrapper{this->State}] { ReleaseAccess(State.Object); })
```

<a id="sym-1226063"></a>

## FRWTransactionallySafeAccessDetectorDefinition::RegisterOnAbortRelease::__anon60b8d2930302

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 242 · function

```
FRWTransactionallySafeAccessDetectorDefinition::RegisterOnAbortRelease::__anon60b8d2930302
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
243 Вызывает ReleaseAccess(State.Object)
```

<a id="sym-1226064"></a>

## FRWTransactionallySafeAccessDetectorDefinition::RegisterOnCommitRelease

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 247 · function

```
UE_FORCEINLINE_HINT void FRWTransactionallySafeAccessDetectorDefinition::RegisterOnCommitRelease() const
```

AST · строки 247–255

```
251 Вызывает AutoRTFM::OnCommit([State = AutoRTFM::TOpenWrapper{this->State}] { ReleaseAccess(State.Object); })
```

<a id="sym-1226065"></a>

## FRWTransactionallySafeAccessDetectorDefinition::RegisterOnCommitRelease::__anon60b8d2930402

Source/Runtime/Core/Public/Misc/MTTransactionallySafeAccessDetector.h, строка 252 · function

```
FRWTransactionallySafeAccessDetectorDefinition::RegisterOnCommitRelease::__anon60b8d2930402
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [State = AutoRTFM::TOpenWrapper{this->State}]
253 Вызывает ReleaseAccess(State.Object)
```

<a id="sym-1226066"></a>

## FMapErrorToken::Create

Source/Runtime/Core/Public/Misc/MapErrors.h, строка 275 · prototype

```
TSharedRef<FMapErrorToken> FMapErrorToken::Create(const FName & InErrorName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199802)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1226067"></a>

## FMapErrorToken::FMapErrorToken

Source/Runtime/Core/Public/Misc/MapErrors.h, строка 279 · prototype

```
FMapErrorToken::FMapErrorToken(const FName & InErrorName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199801)

Комментарий исходника

```
Private constructor
```

<a id="sym-1226068"></a>

## FPageAllocator::Get

Source/Runtime/Core/Public/Misc/MemStack.h, строка 49 · prototype

```
FPageAllocator & FPageAllocator::Get()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199806)

<a id="sym-1226069"></a>

## FPageAllocator::~FPageAllocator

Source/Runtime/Core/Public/Misc/MemStack.h, строка 51 · prototype

```
FPageAllocator::~FPageAllocator()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199805)

<a id="sym-1226070"></a>

## FPageAllocator::Alloc

Source/Runtime/Core/Public/Misc/MemStack.h, строка 52 · prototype

```
void * FPageAllocator::Alloc(int32 Alignment=MIN_ALIGNMENT)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199809) · [вариант 2](symbols-1200.md#sym-1199815)

<a id="sym-1226071"></a>

## FPageAllocator::Free

Source/Runtime/Core/Public/Misc/MemStack.h, строка 53 · prototype

```
void FPageAllocator::Free(void * Mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199810) · [вариант 2](symbols-1200.md#sym-1199816)

<a id="sym-1226072"></a>

## FPageAllocator::AllocSmall

Source/Runtime/Core/Public/Misc/MemStack.h, строка 54 · prototype

```
void * FPageAllocator::AllocSmall()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199811) · [вариант 2](symbols-1200.md#sym-1199817)

<a id="sym-1226073"></a>

## FPageAllocator::FreeSmall

Source/Runtime/Core/Public/Misc/MemStack.h, строка 55 · prototype

```
void FPageAllocator::FreeSmall(void * Mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199812) · [вариант 2](symbols-1200.md#sym-1199818)

<a id="sym-1226074"></a>

## FPageAllocator::BytesUsed

Source/Runtime/Core/Public/Misc/MemStack.h, строка 56 · prototype

```
uint64 FPageAllocator::BytesUsed()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199813) · [вариант 2](symbols-1200.md#sym-1199819)

<a id="sym-1226075"></a>

## FPageAllocator::BytesFree

Source/Runtime/Core/Public/Misc/MemStack.h, строка 57 · prototype

```
uint64 FPageAllocator::BytesFree()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1200.md#sym-1199814) · [вариант 2](symbols-1200.md#sym-1199820)

<a id="sym-1226076"></a>

## FPageAllocator::LatchProtectedMode

Source/Runtime/Core/Public/Misc/MemStack.h, строка 58 · prototype

```
void FPageAllocator::LatchProtectedMode()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199821)

<a id="sym-1226077"></a>

## FPageAllocator::Construct

Source/Runtime/Core/Public/Misc/MemStack.h, строка 62 · prototype

```
FPageAllocator & FPageAllocator::Construct()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1200.md#sym-1199806)

<a id="sym-1226078"></a>

## FPageAllocator::FPageAllocator

Source/Runtime/Core/Public/Misc/MemStack.h, строка 63 · prototype

```
FPageAllocator::FPageAllocator()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199804)

<a id="sym-1226079"></a>

## FPageAllocator::UpdateStats

Source/Runtime/Core/Public/Misc/MemStack.h, строка 66 · prototype

```
void FPageAllocator::UpdateStats()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199823)

<a id="sym-1226080"></a>

## FMemStackBase::FMemStackBase

Source/Runtime/Core/Public/Misc/MemStack.h, строка 89 · prototype

```
FMemStackBase::FMemStackBase(EPageSize PageSize=EPageSize::Small)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199824)

<a id="sym-1226081"></a>

## FMemStackBase::FMemStackBase

Source/Runtime/Core/Public/Misc/MemStack.h, строка 91 · prototype

```
FMemStackBase::FMemStackBase(const FMemStackBase &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226082"></a>

## FMemStackBase::FMemStackBase

Source/Runtime/Core/Public/Misc/MemStack.h, строка 92 · function

```
FMemStackBase::FMemStackBase(FMemStackBase && Other)
```

AST · строки 92–95

```
94 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1226083"></a>

## FMemStackBase::operator =

Source/Runtime/Core/Public/Misc/MemStack.h, строка 97 · function

```
FMemStackBase & FMemStackBase::operator =(FMemStackBase && Other)
```

Границы Ctags · строки 97–112

```
99 Вызывает FreeChunks(nullptr)
100 Записывает в Top значение Other.Top
101 Записывает в End значение Other.End
102 Записывает в TopChunk значение Other.TopChunk
103 Записывает в TopMark значение Other.TopMark
104 Записывает в NumMarks значение Other.NumMarks
105 Записывает в bShouldEnforceAllocMarks значение Other.bShouldEnforceAllocMarks
106 Записывает в Other.Top значение nullptr
107 Записывает в Other.End значение nullptr
108 Записывает в Other.TopChunk значение nullptr
109 Записывает в Other.NumMarks значение 0
110 Записывает в Other.bShouldEnforceAllocMarks значение false
111 Возвращает *this
```

<a id="sym-1226084"></a>

## FMemStackBase::~FMemStackBase

Source/Runtime/Core/Public/Misc/MemStack.h, строка 114 · function

```
FMemStackBase::~FMemStackBase()
```

AST · строки 114–118

```
116 Вызывает check((GIsCriticalError || !NumMarks))
117 Вызывает FreeChunks(nullptr)
```

<a id="sym-1226085"></a>

## FMemStackBase::PushBytes

Source/Runtime/Core/Public/Misc/MemStack.h, строка 120 · function

```
UE_FORCEINLINE_HINT uint8 * FMemStackBase::PushBytes(size_t AllocSize,size_t Alignment)
```

AST · строки 120–123

```
122 Возвращает (uint8*)Alloc(AllocSize, FMath::Max(AllocSize >= 16 ? (size_t)16 : (size_t)8, Alignment))
```

<a id="sym-1226086"></a>

## FMemStackBase::CanFitInPage

Source/Runtime/Core/Public/Misc/MemStack.h, строка 125 · function

```
bool FMemStackBase::CanFitInPage(size_t AllocSize,size_t Alignment) const
```

AST · строки 125–130

```
127 Объявляет — const uint8* Result = Align(Top, Alignment);
128 Объявляет — const uint8* NewTop = Result + AllocSize;
129 Возвращает NewTop <= End
```

<a id="sym-1226087"></a>

## FMemStackBase::Alloc

Source/Runtime/Core/Public/Misc/MemStack.h, строка 132 · function

```
void * FMemStackBase::Alloc(size_t AllocSize,size_t Alignment)
```

AST · строки 132–158

```
135 Вызывает checkSlow(AllocSize>=0)
136 Вызывает checkSlow((Alignment&(Alignment-1))==0)
137 Вызывает checkSlow(Top<=End)
138 Вызывает check(!bShouldEnforceAllocMarks || NumMarks > 0)
141 Объявляет — uint8* Result = Align( Top, Alignment );
142 Объявляет — uint8* NewTop = Result + AllocSize;
145 Если ( NewTop <= End )
147   Записывает в Top значение NewTop
149 Иначе
152   Вызывает AllocateNewChunk( AllocSize + Alignment )
153   Записывает в Result значение Align( Top, Alignment )
154   Записывает в NewTop значение Result + AllocSize
155   Записывает в Top значение NewTop
157 Возвращает Result
```

<a id="sym-1226088"></a>

## FMemStackBase::GetTop

Source/Runtime/Core/Public/Misc/MemStack.h, строка 160 · function

```
UE_FORCEINLINE_HINT uint8 * FMemStackBase::GetTop() const
```

AST · строки 160–163

```
162 Возвращает Top
```

<a id="sym-1226089"></a>

## FMemStackBase::IsEmpty

Source/Runtime/Core/Public/Misc/MemStack.h, строка 166 · function

```
UE_FORCEINLINE_HINT bool FMemStackBase::IsEmpty() const
```

Результат определяет оператор == для левого операнда TopChunk и правого операнда nullptr.

AST · строки 166–169

```
168 Возвращает TopChunk == nullptr
```

<a id="sym-1226090"></a>

## FMemStackBase::Flush

Source/Runtime/Core/Public/Misc/MemStack.h, строка 171 · function

```
void FMemStackBase::Flush()
```

AST · строки 171–175

```
173 Вызывает check(!NumMarks)
174 Вызывает FreeChunks(nullptr)
```

<a id="sym-1226091"></a>

## FMemStackBase::GetNumMarks

Source/Runtime/Core/Public/Misc/MemStack.h, строка 176 · function

```
UE_FORCEINLINE_HINT int32 FMemStackBase::GetNumMarks()
```

AST · строки 176–179

```
178 Возвращает NumMarks
```

<a id="sym-1226092"></a>

## FMemStackBase::GetByteCount

Source/Runtime/Core/Public/Misc/MemStack.h, строка 181 · prototype

```
int32 FMemStackBase::GetByteCount() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199825)

Комментарий исходника

```
@return the number of bytes allocated for this FMemStack that are currently in use.
```

<a id="sym-1226093"></a>

## FMemStackBase::ContainsPointer

Source/Runtime/Core/Public/Misc/MemStack.h, строка 184 · prototype

```
bool FMemStackBase::ContainsPointer(const void * Pointer) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199828)

Комментарий исходника

```
Returns true if the pointer was allocated using this allocator
```

<a id="sym-1226094"></a>

## FMemStackBase::FTaggedMemory::Data

Source/Runtime/Core/Public/Misc/MemStack.h, строка 207 · function

```
uint8 * FMemStackBase::FTaggedMemory::Data() const
```

AST · строки 207–210

```
209 Возвращает ((uint8*)this) + sizeof(FTaggedMemory)
```

<a id="sym-1226095"></a>

## FMemStackBase::AllocateNewChunk

Source/Runtime/Core/Public/Misc/MemStack.h, строка 219 · prototype

```
void FMemStackBase::AllocateNewChunk(int32 MinSize)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199826)

Комментарий исходника

```
Allocate a new chunk of memory of at least MinSize size,
updates the memory stack's Chunks table and ActiveChunks counter.
```

<a id="sym-1226096"></a>

## FMemStackBase::FreeChunks

Source/Runtime/Core/Public/Misc/MemStack.h, строка 222 · prototype

```
void FMemStackBase::FreeChunks(FTaggedMemory * NewTopChunk)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199827)

Комментарий исходника

```
Frees the chunks above the specified chunk on the stack.
```

<a id="sym-1226097"></a>

## FMemStack::FMemStack

Source/Runtime/Core/Public/Misc/MemStack.h, строка 247 · function

```
FMemStack::FMemStack()
```

Выполняет присваивание bShouldEnforceAllocMarks из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в bShouldEnforceAllocMarks значение true
```

<a id="sym-1226098"></a>

## New

Source/Runtime/Core/Public/Misc/MemStack.h, строка 259 · function

```
T * New(FMemStackBase & Mem,int32 Count=1,int32 Align=DEFAULT_ALIGNMENT)
```

AST · строки 259–262

```
261 Возвращает (T*)Mem.PushBytes( Count*sizeof(T), Align )
```

<a id="sym-1226099"></a>

## NewZeroed

Source/Runtime/Core/Public/Misc/MemStack.h, строка 263 · function

```
T * NewZeroed(FMemStackBase & Mem,int32 Count=1,int32 Align=DEFAULT_ALIGNMENT)
```

AST · строки 263–268

```
265 Объявляет — uint8* Result = Mem.PushBytes( Count*sizeof(T), Align );
266 Вызывает FMemory::Memzero( Result, Count*sizeof(T) )
267 Возвращает (T*)Result
```

<a id="sym-1226100"></a>

## NewOned

Source/Runtime/Core/Public/Misc/MemStack.h, строка 269 · function

```
T * NewOned(FMemStackBase & Mem,int32 Count=1,int32 Align=DEFAULT_ALIGNMENT)
```

AST · строки 269–274

```
271 Объявляет — uint8* Result = Mem.PushBytes( Count*sizeof(T), Align );
272 Вызывает FMemory::Memset( Result, 0xff, Count*sizeof(T) )
273 Возвращает (T*)Result
```

<a id="sym-1226101"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 282 · function

```
void * operator new(size_t Size,FMemStackBase & Mem,int32 Count=1)
```

AST · строки 282–288

```
285 Объявляет — const size_t SizeInBytes = Size * Count;
286 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
287 Возвращает Mem.PushBytes( SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__)
```

<a id="sym-1226102"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 289 · function

```
void * operator new(size_t Size,std::align_val_t Align,FMemStackBase & Mem,int32 Count=1)
```

AST · строки 289–295

```
292 Объявляет — const size_t SizeInBytes = Size * Count;
293 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
294 Возвращает Mem.PushBytes(SizeInBytes, (size_t)Align)
```

<a id="sym-1226103"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 296 · function

```
void * operator new(size_t Size,FMemStackBase & Mem,EMemZeroed Tag,int32 Count=1)
```

AST · строки 296–304

```
299 Объявляет — const size_t SizeInBytes = Size * Count;
300 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
301 Объявляет — uint8* Result = Mem.PushBytes( SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__);
302 Вызывает FMemory::Memzero( Result, SizeInBytes )
303 Возвращает Result
```

<a id="sym-1226104"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 305 · function

```
void * operator new(size_t Size,std::align_val_t Align,FMemStackBase & Mem,EMemZeroed Tag,int32 Count=1)
```

AST · строки 305–313

```
308 Объявляет — const size_t SizeInBytes = Size * Count;
309 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
310 Объявляет — uint8* Result = Mem.PushBytes(SizeInBytes, (size_t)Align);
311 Вызывает FMemory::Memzero(Result, SizeInBytes)
312 Возвращает Result
```

<a id="sym-1226105"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 314 · function

```
void * operator new(size_t Size,FMemStackBase & Mem,EMemOned Tag,int32 Count=1)
```

AST · строки 314–322

```
317 Объявляет — const size_t SizeInBytes = Size * Count;
318 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
319 Объявляет — uint8* Result = Mem.PushBytes( SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__);
320 Вызывает FMemory::Memset( Result, 0xff, SizeInBytes )
321 Возвращает Result
```

<a id="sym-1226106"></a>

## operator new

Source/Runtime/Core/Public/Misc/MemStack.h, строка 323 · function

```
void * operator new(size_t Size,std::align_val_t Align,FMemStackBase & Mem,EMemOned Tag,int32 Count=1)
```

AST · строки 323–331

```
326 Объявляет — const size_t SizeInBytes = Size * Count;
327 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
328 Объявляет — uint8* Result = Mem.PushBytes(SizeInBytes, (size_t)Align);
329 Вызывает FMemory::Memset(Result, 0xff, SizeInBytes)
330 Возвращает Result
```

<a id="sym-1226107"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 332 · function

```
void * operator new[](size_t Size,FMemStackBase & Mem,int32 Count=1)
```

AST · строки 332–338

```
335 Объявляет — const size_t SizeInBytes = Size * Count;
336 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
337 Возвращает Mem.PushBytes( SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__)
```

<a id="sym-1226108"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 339 · function

```
void * operator new[](size_t Size,std::align_val_t Align,FMemStackBase & Mem,int32 Count=1)
```

AST · строки 339–345

```
342 Объявляет — const size_t SizeInBytes = Size * Count;
343 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
344 Возвращает Mem.PushBytes(SizeInBytes, (size_t)Align)
```

<a id="sym-1226109"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 346 · function

```
void * operator new[](size_t Size,FMemStackBase & Mem,EMemZeroed Tag,int32 Count=1)
```

AST · строки 346–354

```
349 Объявляет — const size_t SizeInBytes = Size * Count;
350 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
351 Объявляет — uint8* Result = Mem.PushBytes(SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__);
352 Вызывает FMemory::Memzero( Result, SizeInBytes )
353 Возвращает Result
```

<a id="sym-1226110"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 355 · function

```
void * operator new[](size_t Size,std::align_val_t Align,FMemStackBase & Mem,EMemZeroed Tag,int32 Count=1)
```

AST · строки 355–363

```
358 Объявляет — const size_t SizeInBytes = Size * Count;
359 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
360 Объявляет — uint8* Result = Mem.PushBytes(SizeInBytes, (size_t)Align);
361 Вызывает FMemory::Memzero(Result, SizeInBytes)
362 Возвращает Result
```

<a id="sym-1226111"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 364 · function

```
void * operator new[](size_t Size,FMemStackBase & Mem,EMemOned Tag,int32 Count=1)
```

AST · строки 364–372

```
367 Объявляет — const size_t SizeInBytes = Size * Count;
368 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
369 Объявляет — uint8* Result = Mem.PushBytes( SizeInBytes, __STDCPP_DEFAULT_NEW_ALIGNMENT__);
370 Вызывает FMemory::Memset( Result, 0xff, SizeInBytes )
371 Возвращает Result
```

<a id="sym-1226112"></a>

## operator new[]

Source/Runtime/Core/Public/Misc/MemStack.h, строка 373 · function

```
void * operator new[](size_t Size,std::align_val_t Align,FMemStackBase & Mem,EMemOned Tag,int32 Count=1)
```

AST · строки 373–381

```
376 Объявляет — const size_t SizeInBytes = Size * Count;
377 Вызывает checkSlow(SizeInBytes <= (size_t)TNumericLimits<int32>::Max())
378 Объявляет — uint8* Result = Mem.PushBytes(SizeInBytes, (size_t)Align);
379 Вызывает FMemory::Memset(Result, 0xff, SizeInBytes)
380 Возвращает Result
```

<a id="sym-1226113"></a>

## UE::Core::Private::OnInvalidMemStackAllocatorNum

Source/Runtime/Core/Public/Misc/MemStack.h, строка 385 · prototype

```
void UE::Core::Private::OnInvalidMemStackAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-1227.md#sym-1226117)

<a id="sym-1226114"></a>

## TMemStackAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Misc/MemStack.h, строка 404 · function

```
TMemStackAllocator::ForElementType::ForElementType()
```

AST · строки 404–406

```
404 Инициализирует — : Data(nullptr)
406 Пустое тело функции.
```

<a id="sym-1226115"></a>

## TMemStackAllocator::ForElementType::MoveToEmpty

Source/Runtime/Core/Public/Misc/MemStack.h, строка 413 · function

```
void TMemStackAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 413–419

```
415 Вызывает checkSlow(this != &Other)
417 Записывает в Data значение Other.Data
418 Записывает в Other.Data значение nullptr
```

<a id="sym-1226116"></a>

## TMemStackAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Misc/MemStack.h, строка 422 · function

```
UE_FORCEINLINE_HINT ElementType * TMemStackAllocator::ForElementType::GetAllocation() const
```

AST · строки 422–425

```
424 Возвращает Data
```

<a id="sym-1226117"></a>

## TMemStackAllocator::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Misc/MemStack.h, строка 428 · function

```
void TMemStackAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 428–454

```
430 Объявляет — void* OldData = Data;
431 Если ( NewMax )
433   Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
436   Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
438     Вызывает UE::Core::Private::OnInvalidMemStackAllocatorNum(NewMax, NumBytesPerElement)
442   Записывает в Data значение (ElementType*)FMemStack::Get().PushBytes( (int32)(NewMax * NumBytesPerElement), FMath::Max(Alignment,(uint32)alignof(ElementType)) )
448   Если (OldData && CurrentNum)
450     Объявляет — const SizeType NumCopiedElements = FMath::Min(NewMax,CurrentNum);
451     Вызывает FMemory::Memcpy(Data,OldData,NumCopiedElements * NumBytesPerElement)
```

<a id="sym-1226118"></a>

## TMemStackAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Misc/MemStack.h, строка 455 · function

```
UE_FORCEINLINE_HINT SizeType TMemStackAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1226119"></a>

## TMemStackAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Misc/MemStack.h, строка 459 · function

```
UE_FORCEINLINE_HINT SizeType TMemStackAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1226120"></a>

## TMemStackAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Misc/MemStack.h, строка 463 · function

```
UE_FORCEINLINE_HINT SizeType TMemStackAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, false, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, false, Alignment)
```

<a id="sym-1226121"></a>

## TMemStackAllocator::ForElementType::GetAllocatedSize

Source/Runtime/Core/Public/Misc/MemStack.h, строка 468 · function

```
UE_FORCEINLINE_HINT SIZE_T TMemStackAllocator::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 468–471

```
470 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1226122"></a>

## TMemStackAllocator::ForElementType::HasAllocation

Source/Runtime/Core/Public/Misc/MemStack.h, строка 473 · function

```
bool TMemStackAllocator::ForElementType::HasAllocation() const
```

AST · строки 473–476

```
475 Возвращает !!Data
```

<a id="sym-1226123"></a>

## TMemStackAllocator::ForElementType::GetInitialCapacity

Source/Runtime/Core/Public/Misc/MemStack.h, строка 478 · function

```
SizeType TMemStackAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 478–481

```
480 Возвращает 0
```

<a id="sym-1226124"></a>

## FMemMark::FMemMark

Source/Runtime/Core/Public/Misc/MemStack.h, строка 509 · function

```
FMemMark::FMemMark(FMemStackBase & InMem)
```

AST · строки 509–520

```
510 Инициализирует — : Mem(InMem) , Top(InMem.Top) , SavedChunk(InMem.TopChunk) , bPopped(false) , NextTopmostMark(InMem.TopMark)
516 Записывает в Mem.TopMark значение this
519 Операция — Mem.NumMarks++
```

<a id="sym-1226125"></a>

## FMemMark::~FMemMark

Source/Runtime/Core/Public/Misc/MemStack.h, строка 523 · function

```
FMemMark::~FMemMark()
```

Передаёт управление Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает Pop()
```

<a id="sym-1226126"></a>

## FMemMark::Pop

Source/Runtime/Core/Public/Misc/MemStack.h, строка 529 · function

```
void FMemMark::Pop()
```

AST · строки 529–552

```
531 Если (!bPopped)
533   Вызывает check(Mem.TopMark == this)
534   Записывает в bPopped значение true
537   Операция — --Mem.NumMarks
540   Если ( SavedChunk != Mem.TopChunk )
542     Вызывает Mem.FreeChunks( SavedChunk )
546   Записывает в Mem.Top значение Top
547   Записывает в Mem.TopMark значение NextTopmostMark
550   Записывает в Top значение nullptr
```

<a id="sym-1226127"></a>

## UE::MemStack::AllocateString

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 15 · function

```
const TCHAR * UE::MemStack::AllocateString(FMemStackBase & Allocator,const TCHAR * String,int32 Length)
```

AST · строки 15–21

```
17 Объявляет — TCHAR* Result = New<TCHAR>(Allocator, Length + 1);
18 Вызывает FMemory::Memcpy(Result, String, Length * sizeof(TCHAR))
19 Записывает в Result[Length] значение 0
20 Возвращает Result
```

<a id="sym-1226128"></a>

## UE::MemStack::AllocateString

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 23 · function

```
const TCHAR * UE::MemStack::AllocateString(FMemStackBase & Allocator,FStringView String)
```

AST · строки 23–26

```
25 Возвращает AllocateString(Allocator, String.GetData(), String.Len())
```

<a id="sym-1226129"></a>

## UE::MemStack::AllocateStringView

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 28 · function

```
FStringView UE::MemStack::AllocateStringView(FMemStackBase & Allocator,FStringView String)
```

AST · строки 28–31

```
30 Возвращает FStringView(AllocateString(Allocator, String), String.Len())
```

<a id="sym-1226130"></a>

## UE::MemStack::AllocateString

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 33 · function

```
const TCHAR * UE::MemStack::AllocateString(FMemStackBase & Allocator,const FStringBuilderBase & StringBuilder)
```

AST · строки 33–36

```
35 Возвращает AllocateString(Allocator, StringBuilder.GetData(), StringBuilder.Len())
```

<a id="sym-1226131"></a>

## UE::MemStack::AllocateStringf

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 39 · function

```
const TCHAR * UE::MemStack::AllocateStringf(FMemStackBase & Allocator,const FormatType & Format,ArgTypes...Args)
```

AST · строки 39–44

```
41 Объявляет — TStringBuilder<1024> String;
42 Вызывает String.Appendf(Format, Forward<ArgTypes>(Args)...)
43 Возвращает AllocateString(Allocator, String)
```

<a id="sym-1226132"></a>

## UE::MemStack::AllocateStringViewf

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 47 · function

```
FStringView UE::MemStack::AllocateStringViewf(FMemStackBase & Allocator,const FormatType & Format,ArgTypes...Args)
```

AST · строки 47–52

```
49 Объявляет — TStringBuilder<1024> String;
50 Вызывает String.Appendf(Format, Forward<ArgTypes>(Args)...)
51 Возвращает AllocateStringView(Allocator, String.ToView())
```

<a id="sym-1226133"></a>

## UE::MemStack::AllocateArrayView

Source/Runtime/Core/Public/Misc/MemStackUtility.h, строка 55 · function

```
TArrayView<T> UE::MemStack::AllocateArrayView(FMemStackBase & Allocator,TArrayView<T> View)
```

AST · строки 55–67

```
57 Объявляет — T* Data = nullptr;
58 Если (View.Num() > 0)
60   Записывает в Data значение new(Allocator) T[View.Num()]
61   Цикл — for (int32 i = 0; i < View.Num(); ++i)
63     Записывает в Data[i] значение View[i]
66 Возвращает MakeArrayView(Data, View.Num())
```

<a id="sym-1226134"></a>

## IMemoryReadStream::CreateFromCopy

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 16 · prototype

```
TRefCountPtr<IMemoryReadStream> IMemoryReadStream::CreateFromCopy(const void * InMemory,int64 InSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226135"></a>

## IMemoryReadStream::CreateFromCopy

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 17 · prototype

```
TRefCountPtr<IMemoryReadStream> IMemoryReadStream::CreateFromCopy(IMemoryReadStream * InStream)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199836)

<a id="sym-1226136"></a>

## IMemoryReadStream::CreateFromBuffer

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 18 · prototype

```
TRefCountPtr<IMemoryReadStream> IMemoryReadStream::CreateFromBuffer(void * InMemory,int64 InSize,bool bOwnPointer)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199837)

<a id="sym-1226137"></a>

## IMemoryReadStream::Read

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 20 · prototype

```
const void * IMemoryReadStream::Read(int64 & OutSize,int64 InOffset,int64 InSize)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226138"></a>

## IMemoryReadStream::GetSize

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 21 · prototype

```
int64 IMemoryReadStream::GetSize()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226139"></a>

## IMemoryReadStream::CopyTo

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 22 · prototype

```
void IMemoryReadStream::CopyTo(void * Buffer,int64 InOffset,int64 InSize)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199834)

<a id="sym-1226140"></a>

## IMemoryReadStream::EnsureReadNonBlocking

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 23 · function

```
void IMemoryReadStream::EnsureReadNonBlocking()
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1226141"></a>

## IMemoryReadStream::AddRef

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 25 · function

```
UE_FORCEINLINE_HINT uint32 IMemoryReadStream::AddRef() const
```

AST · строки 25–25

```
25 Возвращает uint32(NumRefs.Increment())
```

<a id="sym-1226142"></a>

## IMemoryReadStream::Release

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 27 · function

```
uint32 IMemoryReadStream::Release() const
```

AST · строки 27–35

```
29 Объявляет — const int32 Refs = NumRefs.Decrement();
30 Если (Refs == 0)
32   Операция — delete this
34 Возвращает uint32(Refs)
```

<a id="sym-1226143"></a>

## IMemoryReadStream::GetRefCount

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 37 · function

```
UE_FORCEINLINE_HINT uint32 IMemoryReadStream::GetRefCount() const
```

AST · строки 37–40

```
39 Возвращает uint32(NumRefs.GetValue())
```

<a id="sym-1226144"></a>

## IMemoryReadStream::~IMemoryReadStream

Source/Runtime/Core/Public/Misc/MemoryReadStream.h, строка 43 · prototype

```
IMemoryReadStream::~IMemoryReadStream()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226145"></a>

## FMessageDialog::Debugf

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 22 · prototype

```
void FMessageDialog::Debugf(const FText & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199839)

Комментарий исходника

```
Pops up a message dialog box containing the input string.
@param Message Text of message to show
@param Title Optional title to use (defaults to "Message")
```

<a id="sym-1226146"></a>

## FMessageDialog::Debugf

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 23 · prototype

```
void FMessageDialog::Debugf(const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199840)

<a id="sym-1226147"></a>

## FMessageDialog::ShowLastError

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 26 · prototype

```
void FMessageDialog::ShowLastError()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199841)

Комментарий исходника

```
Pops up a message dialog box containing the last system error code in string form.
```

<a id="sym-1226148"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 35 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,const FText & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199842)

Комментарий исходника

```
Open a modal message box dialog
@param MessageCategory Controls the icon used for the dialog
@param MessageType Controls buttons dialog should have
@param Message Text of message to show
@param Title Optional title to use (defaults to "Message")
```

<a id="sym-1226149"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 36 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199843)

<a id="sym-1226150"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 37 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,const FText & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199844)

<a id="sym-1226151"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 38 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199845)

<a id="sym-1226152"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 48 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199846)

Комментарий исходника

```
Open a modal message box dialog
@param MessageCategory Controls the icon used for the dialog
@param MessageType Controls buttons dialog should have
@param DefaultValue If the application is Unattended, the function will log and return DefaultValue
@param Message Text of message to show
@param Title Optional title to use (defaults to "Message")
```

<a id="sym-1226153"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 49 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199847)

<a id="sym-1226154"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 50 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199848)

<a id="sym-1226155"></a>

## FMessageDialog::Open

Source/Runtime/Core/Public/Misc/MessageDialog.h, строка 51 · prototype

```
EAppReturnType::Type FMessageDialog::Open(EAppMsgCategory MessageCategory,EAppMsgType::Type MessageType,EAppReturnType::Type DefaultValue,const FText & Message,const FText & Title)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199849)

<a id="sym-1226156"></a>

## FMonitoredProcess::FMonitoredProcess

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 48 · prototype

```
FMonitoredProcess::FMonitoredProcess(const FString & InURL,const FString & InParams,bool InHidden,bool InCreatePipes=true)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199853)

Комментарий исходника

```
Creates a new monitored process.

@param InURL The URL of the executable to launch.
@param InParams The command line parameters.
@param InHidden Whether the window of the process should be hidden.
@param InCreatePipes Whether the output should be redirected to the caller.
```

<a id="sym-1226157"></a>

## FMonitoredProcess::FMonitoredProcess

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 59 · prototype

```
FMonitoredProcess::FMonitoredProcess(const FString & InURL,const FString & InParams,const FString & InWorkingDir,bool InHidden,bool InCreatePipes=true)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199854)

Комментарий исходника

```
Creates a new monitored process.

@param InURL The URL of the executable to launch.
@param InParams The command line parameters.
@param InHidden Whether the window of the process should be hidden.
@param InWorkingDir The URL of the working dir where the executable should launch.
@param InCreatePipes Whether the output should be redirected to the caller.
```

<a id="sym-1226158"></a>

## FMonitoredProcess::RunProcessSynchronous

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 70 · prototype

```
bool FMonitoredProcess::RunProcessSynchronous(const FString & InURL,const FString & InParams,TArray<FString> & OutOutput,float Timeout=0.f)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199855)

Комментарий исходника

```
Helper method for synchronously executing a process and gathering the output

@param InURL The URL of the executable to launch
@param InParams The command line parameters
@param OutOutput An array of strings containing the output
@param Timeout An optional maximum time to wait for the process to exit before cancelling it.
@return Returns true if the process completed successfully (return code == 0)
```

<a id="sym-1226159"></a>

## FMonitoredProcess::~FMonitoredProcess

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 73 · prototype

```
FMonitoredProcess::~FMonitoredProcess()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199857)

Комментарий исходника

```
Destructor.
```

<a id="sym-1226160"></a>

## FMonitoredProcess::Cancel

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 82 · function

```
void FMonitoredProcess::Cancel(bool InKillTree=false)
```

AST · строки 82–86

```
84 Записывает в KillTree значение InKillTree
85 Записывает в Canceling значение true
```

<a id="sym-1226161"></a>

## FMonitoredProcess::GetDuration

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 93 · prototype

```
FTimespan FMonitoredProcess::GetDuration() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199858)

Комментарий исходника

```
Gets the duration of time that the task has been running.

@return Time duration.
```

<a id="sym-1226162"></a>

## FMonitoredProcess::GetProcessHandle

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 100 · function

```
FProcHandle FMonitoredProcess::GetProcessHandle() const
```

AST · строки 100–103

```
102 Возвращает ProcessHandle
```

<a id="sym-1226163"></a>

## FMonitoredProcess::GetCommandline

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 108 · function

```
FString FMonitoredProcess::GetCommandline() const
```

AST · строки 108–111

```
110 Возвращает FString::Printf(TEXT("%s %s"), *URL, *Params)
```

<a id="sym-1226164"></a>

## FMonitoredProcess::Update

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 118 · prototype

```
bool FMonitoredProcess::Update()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199864)

Комментарий исходника

```
Checks whether the process is still running. In single threaded mode, this will tick the thread processing

@return true if the process is running, false otherwise.
```

<a id="sym-1226165"></a>

## FMonitoredProcess::Launch

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 121 · prototype

```
bool FMonitoredProcess::Launch()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199859)

Комментарий исходника

```
Launches the process.
```

<a id="sym-1226166"></a>

## FMonitoredProcess::SetSleepInterval

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 128 · function

```
void FMonitoredProcess::SetSleepInterval(float InSleepInterval)
```

Выполняет присваивание SleepInterval из InSleepInterval. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в SleepInterval значение InSleepInterval
```

<a id="sym-1226167"></a>

## FMonitoredProcess::OnCanceled

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 140 · function

```
FSimpleDelegate & FMonitoredProcess::OnCanceled()
```

Границы Ctags · строки 140–143

```
142 Возвращает CanceledDelegate
```

<a id="sym-1226168"></a>

## FMonitoredProcess::OnCompleted

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 150 · function

```
FOnMonitoredProcessCompleted & FMonitoredProcess::OnCompleted()
```

Границы Ctags · строки 150–153

```
152 Возвращает CompletedDelegate
```

<a id="sym-1226169"></a>

## FMonitoredProcess::OnOutput

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 160 · function

```
FOnMonitoredProcessOutput & FMonitoredProcess::OnOutput()
```

Границы Ctags · строки 160–163

```
162 Возвращает OutputDelegate
```

<a id="sym-1226170"></a>

## FMonitoredProcess::GetReturnCode

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 170 · prototype

```
int FMonitoredProcess::GetReturnCode() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199860)

Комментарий исходника

```
Returns the return code from the exited process

@return Process return code
```

<a id="sym-1226171"></a>

## FMonitoredProcess::GetFullOutputWithoutDelegate

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 176 · prototype

```
const FString & FMonitoredProcess::GetFullOutputWithoutDelegate() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199861)

Комментарий исходника

```
Returns the full output, wihtout needing to hookup a delegate and buffer it externally. Note that if OutputDelegate is 
bound, this _will not_ have the entire output
```

<a id="sym-1226172"></a>

## FMonitoredProcess::Init

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 182 · function

```
bool FMonitoredProcess::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–185

```
184 Возвращает true
```

<a id="sym-1226173"></a>

## FMonitoredProcess::Run

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 187 · prototype

```
uint32 FMonitoredProcess::Run()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199865)

<a id="sym-1226174"></a>

## FMonitoredProcess::Stop

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 189 · function

```
void FMonitoredProcess::Stop()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Cancel()
```

<a id="sym-1226175"></a>

## FMonitoredProcess::Exit

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 194 · function

```
void FMonitoredProcess::Exit()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1226176"></a>

## FMonitoredProcess::GetSingleThreadInterface

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 196 · function

```
FSingleThreadRunnable * FMonitoredProcess::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 196–199

```
198 Возвращает this
```

<a id="sym-1226177"></a>

## FMonitoredProcess::Tick

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 206 · prototype

```
void FMonitoredProcess::Tick()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199866)

Комментарий исходника

```
FSingleThreadRunnable interface
```

<a id="sym-1226178"></a>

## FMonitoredProcess::ProcessOutput

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 213 · prototype

```
void FMonitoredProcess::ProcessOutput(const FString & Output)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199862)

Комментарий исходника

```
Processes the given output string.

@param Output The output string to process.
```

<a id="sym-1226179"></a>

## FMonitoredProcess::TickInternal

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 216 · prototype

```
void FMonitoredProcess::TickInternal()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199863)

<a id="sym-1226180"></a>

## FSerializedUATProcess::GetUATPath

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 289 · prototype

```
FString FSerializedUATProcess::GetUATPath()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199874)

Комментарий исходника

```
Get the host-platform-specific path to the UAT running script
```

<a id="sym-1226181"></a>

## FSerializedUATProcess::FSerializedUATProcess

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 292 · prototype

```
FSerializedUATProcess::FSerializedUATProcess(const FString & RunUATCommandline)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199868)

<a id="sym-1226182"></a>

## FSerializedUATProcess::Launch

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 298 · prototype

```
bool FSerializedUATProcess::Launch()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199869)

Комментарий исходника

```
Run UAT, serially with other FSerializedUATProcess objects. Because the actual call is delayed, this will
always return true, and the LaunchFailedDelegate will be called later if an error happens
```

<a id="sym-1226183"></a>

## FSerializedUATProcess::OnLaunchFailed

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 305 · function

```
FSimpleDelegate & FSerializedUATProcess::OnLaunchFailed()
```

Границы Ctags · строки 305–308

```
307 Возвращает LaunchFailedDelegate
```

<a id="sym-1226184"></a>

## FSerializedUATProcess::LaunchNext

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 313 · prototype

```
bool FSerializedUATProcess::LaunchNext()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199870)

<a id="sym-1226185"></a>

## FSerializedUATProcess::LaunchInternal

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 314 · prototype

```
bool FSerializedUATProcess::LaunchInternal()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199871)

<a id="sym-1226186"></a>

## FSerializedUATProcess::CancelQueue

Source/Runtime/Core/Public/Misc/MonitoredProcess.h, строка 315 · prototype

```
void FSerializedUATProcess::CancelQueue()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199867)

<a id="sym-1226187"></a>

## UE::FMonotonicTimeSpan::FMonotonicTimeSpan

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 22 · prototype

```
UE::FMonotonicTimeSpan::FMonotonicTimeSpan()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226188"></a>

## UE::FMonotonicTimeSpan::Zero

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 24 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::Zero()
```

Возвращает результат FMonotonicTimeSpan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FMonotonicTimeSpan()
```

<a id="sym-1226189"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 26 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::Infinity()
```

AST · строки 26–26

```
26 Возвращает FromSeconds(std::numeric_limits<double>::infinity())
```

<a id="sym-1226190"></a>

## UE::FMonotonicTimeSpan::FromSeconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 28 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::FromSeconds(double Seconds)
```

AST · строки 28–33

```
30 Объявляет — FMonotonicTimeSpan TimeSpan;
31 Записывает в TimeSpan.Time значение Seconds
32 Возвращает TimeSpan
```

<a id="sym-1226191"></a>

## UE::FMonotonicTimeSpan::FromMilliseconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 35 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::FromMilliseconds(double Milliseconds)
```

Возвращает результат FromSeconds с аргументами Milliseconds * 0.001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FromSeconds(Milliseconds * 0.001)
```

<a id="sym-1226192"></a>

## UE::FMonotonicTimeSpan::ToSeconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 37 · function

```
double UE::FMonotonicTimeSpan::ToSeconds() const
```

AST · строки 37–37

```
37 Возвращает Time
```

<a id="sym-1226193"></a>

## UE::FMonotonicTimeSpan::ToMilliseconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 38 · function

```
double UE::FMonotonicTimeSpan::ToMilliseconds() const
```

AST · строки 38–38

```
38 Возвращает Time * 1000.0
```

<a id="sym-1226194"></a>

## UE::FMonotonicTimeSpan::IsZero

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 40 · function

```
bool UE::FMonotonicTimeSpan::IsZero() const
```

AST · строки 40–40

```
40 Возвращает *this == Zero()
```

<a id="sym-1226195"></a>

## UE::FMonotonicTimeSpan::IsInfinity

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 41 · function

```
bool UE::FMonotonicTimeSpan::IsInfinity() const
```

AST · строки 41–41

```
41 Возвращает *this == Infinity()
```

<a id="sym-1226196"></a>

## UE::FMonotonicTimeSpan::IsNaN

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 42 · function

```
bool UE::FMonotonicTimeSpan::IsNaN() const
```

Возвращает результат FPlatformMath::IsNaN с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FPlatformMath::IsNaN(Time)
```

<a id="sym-1226197"></a>

## UE::FMonotonicTimeSpan::operator ==

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 44 · function

```
bool UE::FMonotonicTimeSpan::operator ==(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор == для левого операнда Time и правого операнда Other.Time.

AST · строки 44–44

```
44 Возвращает Time == Other.Time
```

<a id="sym-1226198"></a>

## UE::FMonotonicTimeSpan::operator !=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 45 · function

```
bool UE::FMonotonicTimeSpan::operator !=(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор != для левого операнда Time и правого операнда Other.Time.

AST · строки 45–45

```
45 Возвращает Time != Other.Time
```

<a id="sym-1226199"></a>

## UE::FMonotonicTimeSpan::operator <=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 46 · function

```
bool UE::FMonotonicTimeSpan::operator <=(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор <= для левого операнда Time и правого операнда Other.Time.

AST · строки 46–46

```
46 Возвращает Time <= Other.Time
```

<a id="sym-1226200"></a>

## UE::FMonotonicTimeSpan::operator <

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 47 · function

```
bool UE::FMonotonicTimeSpan::operator <(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор < для левого операнда Time и правого операнда Other.Time.

AST · строки 47–47

```
47 Возвращает Time < Other.Time
```

<a id="sym-1226201"></a>

## UE::FMonotonicTimeSpan::operator >=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 48 · function

```
bool UE::FMonotonicTimeSpan::operator >=(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор >= для левого операнда Time и правого операнда Other.Time.

AST · строки 48–48

```
48 Возвращает Time >= Other.Time
```

<a id="sym-1226202"></a>

## UE::FMonotonicTimeSpan::operator >

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 49 · function

```
bool UE::FMonotonicTimeSpan::operator >(const FMonotonicTimeSpan Other) const
```

Результат определяет оператор > для левого операнда Time и правого операнда Other.Time.

AST · строки 49–49

```
49 Возвращает Time > Other.Time
```

<a id="sym-1226203"></a>

## UE::FMonotonicTimeSpan::operator +

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 51 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 51–51

```
51 Возвращает *this
```

<a id="sym-1226204"></a>

## UE::FMonotonicTimeSpan::operator -

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 52 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::operator -() const
```

Возвращает результат FromSeconds с аргументами -Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает FromSeconds(-Time)
```

<a id="sym-1226205"></a>

## UE::FMonotonicTimeSpan::operator +

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 54 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::operator +(const FMonotonicTimeSpan Span) const
```

Возвращает результат FromSeconds с аргументами Time + Span.Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FromSeconds(Time + Span.Time)
```

<a id="sym-1226206"></a>

## UE::FMonotonicTimeSpan::operator -

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 55 · function

```
FMonotonicTimeSpan UE::FMonotonicTimeSpan::operator -(const FMonotonicTimeSpan Span) const
```

Возвращает результат FromSeconds с аргументами Time - Span.Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FromSeconds(Time - Span.Time)
```

<a id="sym-1226207"></a>

## UE::FMonotonicTimeSpan::operator +=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 57 · function

```
FMonotonicTimeSpan & UE::FMonotonicTimeSpan::operator +=(const FMonotonicTimeSpan Span)
```

Границы Ctags · строки 57–57

```
57 Возвращает *this = *this + Span
```

<a id="sym-1226208"></a>

## UE::FMonotonicTimeSpan::operator -=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 58 · function

```
FMonotonicTimeSpan & UE::FMonotonicTimeSpan::operator -=(const FMonotonicTimeSpan Span)
```

Границы Ctags · строки 58–58

```
58 Возвращает *this = *this - Span
```

<a id="sym-1226209"></a>

## UE::FMonotonicTimePoint::Now

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 76 · prototype

```
UE_API FMonotonicTimePoint UE::FMonotonicTimePoint::Now()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199875)

<a id="sym-1226210"></a>

## UE::FMonotonicTimePoint::FMonotonicTimePoint

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 78 · prototype

```
UE::FMonotonicTimePoint::FMonotonicTimePoint()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226211"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 80 · function

```
FMonotonicTimePoint UE::FMonotonicTimePoint::Infinity()
```

AST · строки 80–80

```
80 Возвращает FromSeconds(std::numeric_limits<double>::infinity())
```

<a id="sym-1226212"></a>

## UE::FMonotonicTimePoint::FromSeconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 83 · function

```
FMonotonicTimePoint UE::FMonotonicTimePoint::FromSeconds(const double Seconds)
```

AST · строки 83–88

```
85 Объявляет — FMonotonicTimePoint TimePoint;
86 Записывает в TimePoint.Time значение Seconds
87 Возвращает TimePoint
```

<a id="sym-1226213"></a>

## UE::FMonotonicTimePoint::ToSeconds

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 91 · function

```
double UE::FMonotonicTimePoint::ToSeconds() const
```

AST · строки 91–91

```
91 Возвращает Time
```

<a id="sym-1226214"></a>

## UE::FMonotonicTimePoint::IsInfinity

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 93 · function

```
bool UE::FMonotonicTimePoint::IsInfinity() const
```

AST · строки 93–93

```
93 Возвращает *this == Infinity()
```

<a id="sym-1226215"></a>

## UE::FMonotonicTimePoint::IsNaN

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 94 · function

```
bool UE::FMonotonicTimePoint::IsNaN() const
```

Возвращает результат FPlatformMath::IsNaN с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FPlatformMath::IsNaN(Time)
```

<a id="sym-1226216"></a>

## UE::FMonotonicTimePoint::operator ==

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 96 · function

```
bool UE::FMonotonicTimePoint::operator ==(const FMonotonicTimePoint Other) const
```

Результат определяет оператор == для левого операнда Time и правого операнда Other.Time.

AST · строки 96–96

```
96 Возвращает Time == Other.Time
```

<a id="sym-1226217"></a>

## UE::FMonotonicTimePoint::operator !=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 97 · function

```
bool UE::FMonotonicTimePoint::operator !=(const FMonotonicTimePoint Other) const
```

Результат определяет оператор != для левого операнда Time и правого операнда Other.Time.

AST · строки 97–97

```
97 Возвращает Time != Other.Time
```

<a id="sym-1226218"></a>

## UE::FMonotonicTimePoint::operator <=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 98 · function

```
bool UE::FMonotonicTimePoint::operator <=(const FMonotonicTimePoint Other) const
```

Результат определяет оператор <= для левого операнда Time и правого операнда Other.Time.

AST · строки 98–98

```
98 Возвращает Time <= Other.Time
```

<a id="sym-1226219"></a>

## UE::FMonotonicTimePoint::operator <

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 99 · function

```
bool UE::FMonotonicTimePoint::operator <(const FMonotonicTimePoint Other) const
```

Результат определяет оператор < для левого операнда Time и правого операнда Other.Time.

AST · строки 99–99

```
99 Возвращает Time < Other.Time
```

<a id="sym-1226220"></a>

## UE::FMonotonicTimePoint::operator >=

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 100 · function

```
bool UE::FMonotonicTimePoint::operator >=(const FMonotonicTimePoint Other) const
```

Результат определяет оператор >= для левого операнда Time и правого операнда Other.Time.

AST · строки 100–100

```
100 Возвращает Time >= Other.Time
```

<a id="sym-1226221"></a>

## UE::FMonotonicTimePoint::operator >

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 101 · function

```
bool UE::FMonotonicTimePoint::operator >(const FMonotonicTimePoint Other) const
```

Результат определяет оператор > для левого операнда Time и правого операнда Other.Time.

AST · строки 101–101

```
101 Возвращает Time > Other.Time
```

<a id="sym-1226222"></a>

## UE::FMonotonicTimePoint::operator +

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 103 · function

```
FMonotonicTimePoint UE::FMonotonicTimePoint::operator +(const FMonotonicTimeSpan Span) const
```

AST · строки 103–103

```
103 Возвращает FromSeconds(Time + Span.ToSeconds())
```

<a id="sym-1226223"></a>

## UE::FMonotonicTimePoint::operator -

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 104 · function

```
FMonotonicTimePoint UE::FMonotonicTimePoint::operator -(const FMonotonicTimeSpan Span) const
```

AST · строки 104–104

```
104 Возвращает FromSeconds(Time - Span.ToSeconds())
```

<a id="sym-1226224"></a>

## UE::FMonotonicTimePoint::operator -

Source/Runtime/Core/Public/Misc/MonotonicTime.h, строка 106 · function

```
FMonotonicTimeSpan UE::FMonotonicTimePoint::operator -(const FMonotonicTimePoint Point) const
```

Возвращает результат FMonotonicTimeSpan::FromSeconds с аргументами Time - Point.Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FMonotonicTimeSpan::FromSeconds(Time - Point.Time)
```

<a id="sym-1226225"></a>

## FMusicalTime::FMusicalTime

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 15 · function

```
FMusicalTime::FMusicalTime()
```

AST · строки 15–20

```
16 Инициализирует — : Bar(0) , TickInBar(0) , TicksPerBar(0) , TicksPerBeat(0)
20 Пустое тело функции.
```

<a id="sym-1226226"></a>

## FMusicalTime::FMusicalTime

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 22 · function

```
FMusicalTime::FMusicalTime(int32 InBar,int32 InTickInBar=0,int32 InTicksPerBar=MusicalTime::TicksPerQuarterNote * 4,int32 InTicksPerBeat=MusicalTime::TicksPerQuarterNote)
```

AST · строки 22–27

```
23 Инициализирует — : Bar(InBar) , TickInBar(InTickInBar) , TicksPerBar(InTicksPerBar) , TicksPerBeat(InTicksPerBeat)
27 Пустое тело функции.
```

<a id="sym-1226227"></a>

## FMusicalTime::IsValid

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 39 · function

```
bool FMusicalTime::IsValid() const
```

AST · строки 39–42

```
41 Возвращает TicksPerBar > 0 && TicksPerBeat > 0
```

<a id="sym-1226228"></a>

## FMusicalTime::FractionalBeatInBar

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 44 · function

```
double FMusicalTime::FractionalBeatInBar() const
```

AST · строки 44–51

```
46 Если (!IsValid())
48   Возвращает 0.0
50 Возвращает static_cast<double>(TickInBar) / static_cast<double>(TicksPerBeat)
```

<a id="sym-1226229"></a>

## FMusicalTime::FractionalBar

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 53 · function

```
double FMusicalTime::FractionalBar() const
```

AST · строки 53–60

```
55 Если (!IsValid())
57   Возвращает 0.0
59 Возвращает static_cast<double>(Bar) + (static_cast<double>(TickInBar) / static_cast<double>(TicksPerBar))
```

<a id="sym-1226230"></a>

## FMusicalTime::Serialize

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 65 · prototype

```
bool FMusicalTime::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226241)

Комментарий исходника

```
Serializes the given musical time from or into the specified archive
```

<a id="sym-1226231"></a>

## FMusicalTime::operator -

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 70 · function

```
double FMusicalTime::operator -(const FMusicalTime & Other)
```

AST · строки 70–73

```
72 Возвращает FractionalBar() - Other.FractionalBar()
```

<a id="sym-1226232"></a>

## FMusicalTime::FloorBar

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 75 · function

```
FMusicalTime FMusicalTime::FloorBar(const FMusicalTime & InMusicalTime)
```

AST · строки 75–80

```
77 Объявляет — FMusicalTime OutMusicalTime = InMusicalTime;
78 Записывает в OutMusicalTime.TickInBar значение 0
79 Возвращает OutMusicalTime
```

<a id="sym-1226233"></a>

## FMusicalTime::FloorBeat

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 82 · function

```
FMusicalTime FMusicalTime::FloorBeat(const FMusicalTime & InMusicalTime)
```

AST · строки 82–88

```
84 Объявляет — FMusicalTime OutMusicalTime = InMusicalTime;
85 Объявляет — int32 WholeBeatInBar = OutMusicalTime.TickInBar / OutMusicalTime.TicksPerBeat;
86 Записывает в OutMusicalTime.TickInBar значение WholeBeatInBar * OutMusicalTime.TicksPerBeat
87 Возвращает OutMusicalTime
```

<a id="sym-1226234"></a>

## operator <<

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 92 · function

```
FArchive & operator <<(FArchive & Ar,FMusicalTime & MusicalTime)
```

Границы Ctags · строки 92–96

```
94 Вызывает MusicalTime.Serialize(Ar)
95 Возвращает Ar
```

<a id="sym-1226235"></a>

## operator ==

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 98 · function

```
UE_FORCEINLINE_HINT bool operator ==(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 98–101

```
100 Возвращает A.Bar == B.Bar && A.TickInBar == B.TickInBar
```

<a id="sym-1226236"></a>

## operator !=

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 104 · function

```
UE_FORCEINLINE_HINT bool operator !=(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 104–107

```
106 Возвращает A.Bar != B.Bar || A.TickInBar != B.TickInBar
```

<a id="sym-1226237"></a>

## operator >

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 110 · function

```
UE_FORCEINLINE_HINT bool operator >(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 110–113

```
112 Возвращает A.Bar > B.Bar || ( A.Bar == B.Bar && A.TickInBar > B.TickInBar )
```

<a id="sym-1226238"></a>

## operator >=

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 116 · function

```
UE_FORCEINLINE_HINT bool operator >=(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 116–119

```
118 Возвращает A.Bar > B.Bar || ( A.Bar == B.Bar && A.TickInBar >= B.TickInBar )
```

<a id="sym-1226239"></a>

## operator <

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 122 · function

```
UE_FORCEINLINE_HINT bool operator <(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 122–125

```
124 Возвращает A.Bar < B.Bar || ( A.Bar == B.Bar && A.TickInBar < B.TickInBar )
```

<a id="sym-1226240"></a>

## operator <=

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 128 · function

```
UE_FORCEINLINE_HINT bool operator <=(const FMusicalTime & A,const FMusicalTime & B)
```

AST · строки 128–131

```
130 Возвращает A.Bar < B.Bar || ( A.Bar == B.Bar && A.TickInBar <= B.TickInBar )
```

<a id="sym-1226241"></a>

## FMusicalTime::Serialize

Source/Runtime/Core/Public/Misc/MusicalTime.h, строка 134 · function

```
bool FMusicalTime::Serialize(FArchive & Ar)
```

AST · строки 134–141

```
136 Операция — Ar << Bar
137 Операция — Ar << TickInBar
138 Операция — Ar << TicksPerBar
139 Операция — Ar << TicksPerBeat
140 Возвращает true
```

<a id="sym-1226242"></a>

## FNamePermissionList::FNamePermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 24 · function

```
FNamePermissionList::FNamePermissionList()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1226243"></a>

## FNamePermissionList::~FNamePermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 25 · prototype

```
FNamePermissionList::~FNamePermissionList()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226244"></a>

## FNamePermissionList::PassesFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 28 · prototype

```
bool FNamePermissionList::PassesFilter(const FName Item) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199876)

Комментарий исходника

```
Returns true if passes filter restrictions using exact match
```

<a id="sym-1226245"></a>

## FNamePermissionList::AddDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 34 · prototype

```
bool FNamePermissionList::AddDenyListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199877)

Комментарий исходника

```
Add item to DenyList, this specific item will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226246"></a>

## FNamePermissionList::AddAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 40 · prototype

```
bool FNamePermissionList::AddAllowListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199878)

Комментарий исходника

```
Add item to allowlist after which all items not in the allowlist will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226247"></a>

## FNamePermissionList::RemoveDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 46 · prototype

```
bool FNamePermissionList::RemoveDenyListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199879)

Комментарий исходника

```
Removes a previously-added item from the DenyList.
@return whether the filters changed.
```

<a id="sym-1226248"></a>

## FNamePermissionList::RemoveAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 52 · prototype

```
bool FNamePermissionList::RemoveAllowListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199880)

Комментарий исходника

```
Removes a previously-added item from the allowlist.
@return whether the filters changed.
```

<a id="sym-1226249"></a>

## FNamePermissionList::AddDenyListAll

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 58 · prototype

```
bool FNamePermissionList::AddDenyListAll(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199881)

Комментарий исходника

```
Set to filter out all items.
@return whether the filters changed.
```

<a id="sym-1226250"></a>

## FNamePermissionList::HasFiltering

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 61 · prototype

```
bool FNamePermissionList::HasFiltering() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199882)

Комментарий исходника

```
True if has filters active
```

<a id="sym-1226251"></a>

## FNamePermissionList::GetOwnerNames

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 64 · prototype

```
TArray<FName> FNamePermissionList::GetOwnerNames() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199883)

Комментарий исходника

```
Gathers the names of all the owners in this DenyList.
```

<a id="sym-1226252"></a>

## FNamePermissionList::UnregisterOwner

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 70 · prototype

```
bool FNamePermissionList::UnregisterOwner(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199884)

Комментарий исходника

```
Removes all filtering changes associated with a specific owner name.
@return whether the filters changed.
```

<a id="sym-1226253"></a>

## FNamePermissionList::UnregisterOwners

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 76 · prototype

```
bool FNamePermissionList::UnregisterOwners(const TArray<FName> & OwnerNames)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199885)

Комментарий исходника

```
Removes all filtering changes associated with the specified list of owner names.
@return whether the filters changed.
```

<a id="sym-1226254"></a>

## FNamePermissionList::Append

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 82 · prototype

```
bool FNamePermissionList::Append(const FNamePermissionList & Other)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199886)

Комментарий исходника

```
Add the specified filters to this one.
@return whether the filters changed.
```

<a id="sym-1226255"></a>

## FNamePermissionList::UnregisterOwnersAndAppend

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 88 · prototype

```
bool FNamePermissionList::UnregisterOwnersAndAppend(const TArray<FName> & OwnerNamesToRemove,const FNamePermissionList & FiltersToAdd)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199887)

Комментарий исходника

```
Unregisters specified owners then adds specified filters in one operation (to avoid multiple filters changed events).
@return whether the filters changed.
```

<a id="sym-1226256"></a>

## FNamePermissionList::GetDenyList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 91 · function

```
const TMap<FName,FPermissionListOwners> & FNamePermissionList::GetDenyList() const
```

Границы Ctags · строки 91–91

```
91 Возвращает DenyList
```

<a id="sym-1226257"></a>

## FNamePermissionList::GetAllowList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 94 · function

```
const TMap<FName,FPermissionListOwners> & FNamePermissionList::GetAllowList() const
```

Границы Ctags · строки 94–94

```
94 Возвращает AllowList
```

<a id="sym-1226258"></a>

## FNamePermissionList::IsDenyListAll

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 97 · function

```
bool FNamePermissionList::IsDenyListAll() const
```

AST · строки 97–97

```
97 Возвращает DenyListAll.Num() > 0
```

<a id="sym-1226259"></a>

## FNamePermissionList::OnFilterChanged

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 100 · function

```
FSimpleMulticastDelegate & FNamePermissionList::OnFilterChanged()
```

Границы Ctags · строки 100–100

```
100 Возвращает OnFilterChangedDelegate
```

<a id="sym-1226260"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 148 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FDelegateEnablePathFilter)
```

Явное объявление · строки 148–148

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDelegateEnablePathFilter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1226261"></a>

## FPathPermissionList::FPathPermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 163 · prototype

```
FPathPermissionList::FPathPermissionList(EPathPermissionListType InType=EPathPermissionListType::Default)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200180)

<a id="sym-1226262"></a>

## FPathPermissionList::~FPathPermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 165 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPathPermissionList::~FPathPermissionList()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226263"></a>

## FPathPermissionList::FPathPermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 168 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPathPermissionList::FPathPermissionList(const FPathPermissionList &)
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226264"></a>

## FPathPermissionList::operator =

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 169 · prototype

```
FPathPermissionList & FPathPermissionList::operator =(const FPathPermissionList &)
```

Явное объявление · строки 169–169

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1226265"></a>

## FPathPermissionList::FPathPermissionList

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 171 · prototype

```
FPathPermissionList::FPathPermissionList(FPathPermissionList &&)
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226266"></a>

## FPathPermissionList::operator =

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 172 · prototype

```
FPathPermissionList & FPathPermissionList::operator =(FPathPermissionList &&)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1226267"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 175 · prototype

```
bool FPathPermissionList::PassesFilter(const FStringView Item) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200181)

Комментарий исходника

```
Returns true if passes filter restrictions using exact match
```

<a id="sym-1226268"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 178 · prototype

```
bool FPathPermissionList::PassesFilter(const FName Item) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200182)

Комментарий исходника

```
Returns true if passes filter restrictions using exact match
```

<a id="sym-1226269"></a>

## FPathPermissionList::PassesFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 181 · prototype

```
bool FPathPermissionList::PassesFilter(const TCHAR * Item) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200183)

Комментарий исходника

```
Returns true if passes filter restrictions using exact match
```

<a id="sym-1226270"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 184 · prototype

```
bool FPathPermissionList::PassesStartsWithFilter(const FStringView Item,const bool bAllowParentPaths=false) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200184)

Комментарий исходника

```
Returns true if passes filter restrictions for path
```

<a id="sym-1226271"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 187 · prototype

```
bool FPathPermissionList::PassesStartsWithFilter(const FName Item,const bool bAllowParentPaths=false) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200185)

Комментарий исходника

```
Returns true if passes filter restrictions for path
```

<a id="sym-1226272"></a>

## FPathPermissionList::PassesStartsWithFilter

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 190 · prototype

```
bool FPathPermissionList::PassesStartsWithFilter(const TCHAR * Item,const bool bAllowParentPaths=false) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200186)

Комментарий исходника

```
Returns true if passes filter restrictions for path
```

<a id="sym-1226273"></a>

## FPathPermissionList::PassesStartsWithFilterRecursive

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 229 · prototype

```
EPathPermissionPrefixResult FPathPermissionList::PassesStartsWithFilterRecursive(const FStringView Item,const bool bAllowParentPaths=false) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200187)

Комментарий исходника

```
Checks the given path against the restrictions and return whether it's possible for any child paths to succeed or
fail as well. Returning PassRecursive or FailRecursive guarantees that no child paths of the queried path can
fail or pass the filter respectively. Returning Pass or Fail does not guarantee that there is some path which
fails or passes the filter respectively.

Examples:

Given no deny or allow lists:
Inputs:
	/ -> PassRecursive, because no paths can fail to match the allow list or match the deny list.

Given a deny-list entry:
 Allow: empty
 Deny: /Secret
Inputs:
	/ -> Pass, because some children of this path may be denied.
 /Secret -> FailRecursive, because this path is denied and all children will also be denied.
 /Public -> PassRecursive, because this path is not demied and no children can be denied.

Given an allow-list entry:
	Allow: /JustThis
 Deny: empty
Inputs:
 / -> Fail
	/JustThis -> PassRecursive
 /SomethingElse -> FailRecursive

Given both allow and deny-lists:
 Allow: /Stuff
	Deny: /Stuff/Secret
Inputs:
	/ -> Fail
 /Stuff -> Pass
	/Stuff/Secret -> Fail
	/Stuff/Public -> PassRecursive
```

<a id="sym-1226274"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 236 · prototype

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const FStringView Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200189)

Комментарий исходника

```
Add item to DenyList, this specific item will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226275"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 242 · prototype

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200190)

Комментарий исходника

```
Add item to DenyList, this specific item will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226276"></a>

## FPathPermissionList::AddDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 248 · prototype

```
bool FPathPermissionList::AddDenyListItem(const FName OwnerName,const TCHAR * Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200191)

Комментарий исходника

```
Add item to DenyList, this specific item will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226277"></a>

## FPathPermissionList::ContainsDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 251 · prototype

```
bool FPathPermissionList::ContainsDenyListItem(FStringView Item) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200188)

Комментарий исходника

```
Returns whether the given path has been denied explicitly with a call to AddDenyListItem.
```

<a id="sym-1226278"></a>

## FPathPermissionList::HasDenyListEntries

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 254 · prototype

```
bool FPathPermissionList::HasDenyListEntries() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200195)

Комментарий исходника

```
Returns whether this list has any explicitly denied paths.
```

<a id="sym-1226279"></a>

## FPathPermissionList::GetDenyListEntries

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 257 · prototype

```
TArray<FString> FPathPermissionList::GetDenyListEntries() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200196)

Комментарий исходника

```
Get a copy of the paths explicity denied in this list.
```

<a id="sym-1226280"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 263 · prototype

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const FStringView Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200192)

Комментарий исходника

```
Remove item from the DenyList
@return whether the filters changed
```

<a id="sym-1226281"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 269 · prototype

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200193)

Комментарий исходника

```
Remove item from the DenyList
@return whether the filters changed
```

<a id="sym-1226282"></a>

## FPathPermissionList::RemoveDenyListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 275 · prototype

```
bool FPathPermissionList::RemoveDenyListItem(const FName OwnerName,const TCHAR * Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200194)

Комментарий исходника

```
Remove item from the DenyList
@return whether the filters changed
```

<a id="sym-1226283"></a>

## FPathPermissionList::RemoveDenyListItemAndGetOwners

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 281 · prototype

```
FPermissionListOwners FPathPermissionList::RemoveDenyListItemAndGetOwners(FStringView Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200197)

Комментарий исходника

```
Removes an item from the deny list and returns a list of all the owners of that item
so that the item can be re-introduced.
```

<a id="sym-1226284"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 287 · prototype

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const FStringView Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200200)

Комментарий исходника

```
Add item to allowlist after which all items not in the allowlist will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226285"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 293 · prototype

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200201)

Комментарий исходника

```
Add item to allowlist after which all items not in the allowlist will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226286"></a>

## FPathPermissionList::AddAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 299 · prototype

```
bool FPathPermissionList::AddAllowListItem(const FName OwnerName,const TCHAR * Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200202)

Комментарий исходника

```
Add item to allowlist after which all items not in the allowlist will be filtered out.
@return whether the filters changed.
```

<a id="sym-1226287"></a>

## FPathPermissionList::HasAllowListEntries

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 303 · prototype

```
bool FPathPermissionList::HasAllowListEntries() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200198)

Комментарий исходника

```
Returns whether this list has any explicitly allowed paths, which will lead to it denying access to any paths
not listed.
```

<a id="sym-1226288"></a>

## FPathPermissionList::GetAllowListEntries

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 306 · prototype

```
TArray<FString> FPathPermissionList::GetAllowListEntries() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200199)

Комментарий исходника

```
Returns a copy of the paths explicity allowed in this list
```

<a id="sym-1226289"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 312 · prototype

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const FStringView Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200204)

Комментарий исходника

```
Remove item from the AllowList
@return whether the filters changed
```

<a id="sym-1226290"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 318 · prototype

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const FName Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200205)

Комментарий исходника

```
Remove item from the AllowList
@return whether the filters changed
```

<a id="sym-1226291"></a>

## FPathPermissionList::RemoveAllowListItem

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 324 · prototype

```
bool FPathPermissionList::RemoveAllowListItem(const FName OwnerName,const TCHAR * Item)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200206)

Комментарий исходника

```
Remove item from the AllowList
@return whether the filters changed
```

<a id="sym-1226292"></a>

## FPathPermissionList::AddDenyListAll

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 330 · prototype

```
bool FPathPermissionList::AddDenyListAll(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200203)

Комментарий исходника

```
Set to filter out all items.
@return whether the filters changed.
```

<a id="sym-1226293"></a>

## FPathPermissionList::HasFiltering

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 333 · prototype

```
bool FPathPermissionList::HasFiltering() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200207)

Комментарий исходника

```
True if has filters active
```

<a id="sym-1226294"></a>

## FPathPermissionList::GetOwnerNames

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 336 · prototype

```
TArray<FName> FPathPermissionList::GetOwnerNames() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200208)

Комментарий исходника

```
Gathers the names of all the owners in this DenyList.
```

<a id="sym-1226295"></a>

## FPathPermissionList::UnregisterOwner

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 342 · prototype

```
bool FPathPermissionList::UnregisterOwner(const FName OwnerName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200209)

Комментарий исходника

```
Removes all filtering changes associated with a specific owner name.
@return whether the filters changed.
```

<a id="sym-1226296"></a>

## FPathPermissionList::UnregisterOwners

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 348 · prototype

```
bool FPathPermissionList::UnregisterOwners(const TArray<FName> & OwnerNames)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200210)

Комментарий исходника

```
Removes all filtering changes associated with the specified list of owner names.
@return whether the filters changed.
```

<a id="sym-1226297"></a>

## FPathPermissionList::Append

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 354 · prototype

```
bool FPathPermissionList::Append(const FPathPermissionList & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200211)

Комментарий исходника

```
Add the specified filters to this one. Rules are not applied, direct append lists.
@return whether the filters changed.
```

<a id="sym-1226298"></a>

## FPathPermissionList::CombinePathFilters

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 362 · prototype

```
FPathPermissionList FPathPermissionList::CombinePathFilters(const FPathPermissionList & OtherFilter) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200212)

Комментарий исходника

```
Combine two filters.
Result will contain all DenyList paths combined.
Result will contain AllowList paths that pass both filters.
@return new combined filter.
```

<a id="sym-1226299"></a>

## FPathPermissionList::UnregisterOwnersAndAppend

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 368 · prototype

```
bool FPathPermissionList::UnregisterOwnersAndAppend(const TArray<FName> & OwnerNamesToRemove,const FPathPermissionList & FiltersToAdd)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200213)

Комментарий исходника

```
Unregisters specified owners then adds specified filters in one operation (to avoid multiple filters changed events).
@return whether the filters changed.
```

<a id="sym-1226300"></a>

## FPathPermissionList::IsDenyListAll

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 371 · function

```
bool FPathPermissionList::IsDenyListAll() const
```

AST · строки 371–371

```
371 Возвращает DenyListAll.Num() > 0
```

<a id="sym-1226301"></a>

## FPathPermissionList::OnFilterChanged

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 374 · function

```
FSimpleMulticastDelegate & FPathPermissionList::OnFilterChanged()
```

Границы Ctags · строки 374–374

```
374 Возвращает OnFilterChangedDelegate
```

<a id="sym-1226302"></a>

## FPathPermissionList::AddEnablePathFilterDelegate

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 376 · prototype

```
void FPathPermissionList::AddEnablePathFilterDelegate(FName Owner,FDelegateEnablePathFilter Delegate)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200219)

<a id="sym-1226303"></a>

## FPathPermissionList::RemoveEnablePathFilterDelegate

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 377 · prototype

```
bool FPathPermissionList::RemoveEnablePathFilterDelegate(FName Owner)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200220)

<a id="sym-1226304"></a>

## FPathPermissionList::ToString

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 380 · prototype

```
FString FPathPermissionList::ToString() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200216)

Комментарий исходника

```
Dumps the path permission list details into a multi-line string
```

<a id="sym-1226305"></a>

## FPathPermissionList::VerifyItemMatchesListType

Source/Runtime/Core/Public/Misc/NamePermissionList.h, строка 388 · prototype

```
void FPathPermissionList::VerifyItemMatchesListType(const FStringView Item) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200215)

Комментарий исходника

```
Checks if an item is of a valid format for this list
@return True if the item passes list type test.
```

<a id="sym-1226306"></a>

## FNamedAESKey::IsValid

Source/Runtime/Core/Public/Misc/NamedAESKey.h, строка 14 · function

```
bool FNamedAESKey::IsValid() const
```

Возвращает результат Key.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Key.IsValid()
```

<a id="sym-1226307"></a>

## FNetworkGUID::FNetworkGUID

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 20 · function

```
FNetworkGUID::FNetworkGUID()
```

AST · строки 20–22

```
21 Инициализирует — : ObjectId(0)
22 Пустое тело функции.
```

<a id="sym-1226308"></a>

## operator ==

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 24 · function

```
bool operator ==(const FNetworkGUID & X,const FNetworkGUID & Y)
```

AST · строки 24–27

```
26 Возвращает (X.ObjectId == Y.ObjectId)
```

<a id="sym-1226309"></a>

## operator !=

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 29 · function

```
bool operator !=(const FNetworkGUID & X,const FNetworkGUID & Y)
```

AST · строки 29–32

```
31 Возвращает (X.ObjectId != Y.ObjectId)
```

<a id="sym-1226310"></a>

## operator <<

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 34 · function

```
FArchive & operator <<(FArchive & Ar,FNetworkGUID & G)
```

Границы Ctags · строки 34–38

```
36 Вызывает Ar.SerializeIntPacked64(G.ObjectId)
37 Возвращает Ar
```

<a id="sym-1226311"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 40 · function

```
uint32 GetTypeHash(const FNetworkGUID & Guid)
```

AST · строки 40–43

```
42 Возвращает ::GetTypeHash(Guid.ObjectId)
```

<a id="sym-1226312"></a>

## FNetworkGUID::IsDynamic

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 45 · function

```
bool FNetworkGUID::IsDynamic() const
```

AST · строки 45–48

```
47 Возвращает IsValid() && !IsStatic()
```

<a id="sym-1226313"></a>

## FNetworkGUID::IsStatic

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 50 · function

```
bool FNetworkGUID::IsStatic() const
```

AST · строки 50–53

```
52 Возвращает ObjectId & 1
```

<a id="sym-1226314"></a>

## FNetworkGUID::IsValid

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 55 · function

```
bool FNetworkGUID::IsValid() const
```

Результат определяет оператор > для левого операнда ObjectId и правого операнда 0.

AST · строки 55–58

```
57 Возвращает ObjectId > 0
```

<a id="sym-1226315"></a>

## FNetworkGUID::IsDefault

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 61 · function

```
bool FNetworkGUID::IsDefault() const
```

AST · строки 61–64

```
63 Возвращает (ObjectId == 1)
```

<a id="sym-1226316"></a>

## FNetworkGUID::GetDefault

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 66 · function

```
FNetworkGUID FNetworkGUID::GetDefault()
```

Возвращает результат CreateFromIndex с аргументами 0, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает CreateFromIndex(0, true)
```

<a id="sym-1226317"></a>

## FNetworkGUID::Reset

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 71 · function

```
void FNetworkGUID::Reset()
```

Выполняет присваивание ObjectId из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в ObjectId значение 0
```

<a id="sym-1226318"></a>

## FNetworkGUID::ToString

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 76 · function

```
FString FNetworkGUID::ToString() const
```

AST с фрагментами · строки 76–79

```
78 Возвращает FString::Printf(TEXT("%" UINT64_FMT), ObjectId)
```

<a id="sym-1226319"></a>

## FNetworkGUID::operator <

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 81 · function

```
bool FNetworkGUID::operator <(const FNetworkGUID & Other) const
```

Результат определяет оператор < для левого операнда ObjectId и правого операнда Other.ObjectId.

AST · строки 81–84

```
83 Возвращает ObjectId < Other.ObjectId
```

<a id="sym-1226320"></a>

## FNetworkGUID::CreateFromIndex

Source/Runtime/Core/Public/Misc/NetworkGuid.h, строка 86 · function

```
FNetworkGUID FNetworkGUID::CreateFromIndex(uint64 NetIndex,bool bIsStatic)
```

AST · строки 86–94

```
88 Вызывает check(NetIndex <= (MAX_uint64 >> 1))
90 Объявляет — FNetworkGUID NewGuid;
91 Записывает в NewGuid.ObjectId значение NetIndex << 1 | (bIsStatic ? 1 : 0)
93 Возвращает NewGuid
```

<a id="sym-1226321"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetVersion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1226322"></a>

## FNetworkReplayVersion::FNetworkReplayVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 22 · function

```
FNetworkReplayVersion::FNetworkReplayVersion()
```

AST · строки 22–26

```
23 Инициализирует — : NetworkVersion(0) , Changelist(0)
25 Пустое тело функции.
```

<a id="sym-1226323"></a>

## FNetworkReplayVersion::FNetworkReplayVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 28 · function

```
FNetworkReplayVersion::FNetworkReplayVersion(const FString & InAppString,const uint32 InNetworkVersion,const uint32 InChangelist)
```

AST · строки 28–33

```
29 Инициализирует — : AppString(InAppString) , NetworkVersion(InNetworkVersion) , Changelist(InChangelist)
32 Пустое тело функции.
```

<a id="sym-1226324"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(EEngineNetworkRuntimeFeatures)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226325"></a>

## FNetworkVersion::DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 55 · prototype

```
FNetworkVersion::DECLARE_DELEGATE_RetVal(uint32,FGetLocalNetworkVersionOverride)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FGetLocalNetworkVersionOverride). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1226326"></a>

## FNetworkVersion::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 59 · prototype

```
FNetworkVersion::DECLARE_DELEGATE_RetVal_TwoParams(bool,FIsNetworkCompatibleOverride,uint32,uint32)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsNetworkCompatibleOverride,uint32,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1226327"></a>

## FNetworkVersion::DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 63 · prototype

```
FNetworkVersion::DECLARE_DELEGATE_RetVal(uint32,FGetReplayCompatibleChangeListOverride)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FGetReplayCompatibleChangeListOverride). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1226328"></a>

## FNetworkVersion::GetNetworkCompatibleChangelist

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 66 · prototype

```
uint32 FNetworkVersion::GetNetworkCompatibleChangelist()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199897)

<a id="sym-1226329"></a>

## FNetworkVersion::GetReplayCompatibleChangelist

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 67 · prototype

```
uint32 FNetworkVersion::GetReplayCompatibleChangelist()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199898)

<a id="sym-1226330"></a>

## FNetworkVersion::GetNetworkProtocolVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 69 · prototype

```
uint32 FNetworkVersion::GetNetworkProtocolVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199899)

<a id="sym-1226331"></a>

## FNetworkVersion::GetCompatibleNetworkProtocolVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 70 · prototype

```
uint32 FNetworkVersion::GetCompatibleNetworkProtocolVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199900)

<a id="sym-1226332"></a>

## FNetworkVersion::GetNetworkCustomVersions

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 72 · prototype

```
const FCustomVersionContainer & FNetworkVersion::GetNetworkCustomVersions()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199901)

<a id="sym-1226333"></a>

## FNetworkVersion::RegisterNetworkCustomVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 74 · prototype

```
void FNetworkVersion::RegisterNetworkCustomVersion(const FGuid & VersionGuid,int32 Version,int32 CompatibleVersion,const FName & FriendlyName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199902)

<a id="sym-1226334"></a>

## FNetworkVersion::GetLocalNetworkVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 81 · prototype

```
uint32 FNetworkVersion::GetLocalNetworkVersion(bool AllowOverrideDelegate=true)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199903)

Комментарий исходника

```
Generates a version number, that by default, is based on a checksum of the engine version + project name + project version string
Game/project code can completely override what this value returns through the GetLocalNetworkVersionOverride delegate
If called with AllowOverrideDelegate=false, we will not call the game project override. (This allows projects to call base implementation in their project implementation)
```

<a id="sym-1226335"></a>

## FNetworkVersion::IsNetworkCompatible

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 92 · prototype

```
bool FNetworkVersion::IsNetworkCompatible(const uint32 LocalNetworkVersion,const uint32 RemoteNetworkVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199904)

Комментарий исходника

```
Determine if a connection is compatible with this instance

@param bRequireEngineVersionMatch should the engine versions match exactly
@param LocalNetworkVersion current version of the local machine
@param RemoteNetworkVersion current version of the remote machine

@return true if the two instances can communicate, false otherwise
```

<a id="sym-1226336"></a>

## FNetworkVersion::GetReplayVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 97 · prototype

```
FNetworkReplayVersion FNetworkVersion::GetReplayVersion()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199905)

Комментарий исходника

```
Generates a special struct that contains information to send to replay server
```

<a id="sym-1226337"></a>

## FNetworkVersion::SetProjectVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 106 · prototype

```
void FNetworkVersion::SetProjectVersion(const TCHAR * InVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199894)

Комментарий исходника

```
Sets the project version used for networking. Needs to be a function to verify
string and correctly invalidate cached values

@param  InVersion
@return void
```

<a id="sym-1226338"></a>

## FNetworkVersion::SetGameNetworkProtocolVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 111 · prototype

```
void FNetworkVersion::SetGameNetworkProtocolVersion(uint32 GameNetworkProtocolVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199895)

Комментарий исходника

```
Sets the game network protocol version used for networking and invalidate cached values
```

<a id="sym-1226339"></a>

## FNetworkVersion::SetGameCompatibleNetworkProtocolVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 116 · prototype

```
void FNetworkVersion::SetGameCompatibleNetworkProtocolVersion(uint32 GameCompatibleNetworkProtocolVersion)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199896)

Комментарий исходника

```
Sets the game compatible network protocol version used for networking and invalidate cached values
```

<a id="sym-1226340"></a>

## FNetworkVersion::AreNetworkRuntimeFeaturesCompatible

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 121 · prototype

```
bool FNetworkVersion::AreNetworkRuntimeFeaturesCompatible(EEngineNetworkRuntimeFeatures LocalFeatures,EEngineNetworkRuntimeFeatures RemoteFeatures)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199906)

Комментарий исходника

```
Compares if the connection's runtime features are compatible with each other
```

<a id="sym-1226341"></a>

## FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 126 · prototype

```
void FNetworkVersion::DescribeNetworkRuntimeFeaturesBitset(EEngineNetworkRuntimeFeatures FeaturesBitflag,FStringBuilderBase & OutVerboseDescription)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199907)

Комментарий исходника

```
Build and return a string describing the status of the the network runtime features bitflag
```

<a id="sym-1226342"></a>

## FNetworkVersion::GetProjectVersion

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 133 · function

```
const FString & FNetworkVersion::GetProjectVersion()
```

Возвращает результат GetProjectVersion_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–133

```
133 Возвращает GetProjectVersion_Internal()
```

<a id="sym-1226343"></a>

## FNetworkVersion::InvalidateNetworkChecksum

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 138 · function

```
void FNetworkVersion::InvalidateNetworkChecksum()
```

Выполняет присваивание bHasCachedNetworkChecksum из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bHasCachedNetworkChecksum значение false
```

<a id="sym-1226344"></a>

## FNetworkVersion::GetProjectVersion_Internal

Source/Runtime/Core/Public/Misc/NetworkVersion.h, строка 145 · prototype

```
FString & FNetworkVersion::GetProjectVersion_Internal()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199893)

Комментарий исходника

```
Used to allow BP only projects to override network versions
```

<a id="sym-1226345"></a>

## FNoopCounter::FNoopCounter

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 13 · function

```
FNoopCounter::FNoopCounter()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1226346"></a>

## FNoopCounter::FNoopCounter

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 14 · function

```
FNoopCounter::FNoopCounter(const FNoopCounter & Other)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1226347"></a>

## FNoopCounter::FNoopCounter

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 15 · function

```
FNoopCounter::FNoopCounter(int32 Value)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1226348"></a>

## FNoopCounter::Increment

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 17 · function

```
int32 FNoopCounter::Increment()
```

AST · строки 17–20

```
19 Возвращает 0
```

<a id="sym-1226349"></a>

## FNoopCounter::Add

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 22 · function

```
int32 FNoopCounter::Add(int32 Amount)
```

AST · строки 22–25

```
24 Возвращает 0
```

<a id="sym-1226350"></a>

## FNoopCounter::Decrement

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 27 · function

```
int32 FNoopCounter::Decrement()
```

AST · строки 27–30

```
29 Возвращает 0
```

<a id="sym-1226351"></a>

## FNoopCounter::Subtract

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 32 · function

```
int32 FNoopCounter::Subtract(int32 Amount)
```

AST · строки 32–35

```
34 Возвращает 0
```

<a id="sym-1226352"></a>

## FNoopCounter::Set

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 37 · function

```
int32 FNoopCounter::Set(int32 Value)
```

AST · строки 37–40

```
39 Возвращает 0
```

<a id="sym-1226353"></a>

## FNoopCounter::Reset

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 42 · function

```
int32 FNoopCounter::Reset()
```

AST · строки 42–45

```
44 Возвращает 0
```

<a id="sym-1226354"></a>

## FNoopCounter::GetValue

Source/Runtime/Core/Public/Misc/NoopCounter.h, строка 47 · function

```
int32 FNoopCounter::GetValue() const
```

AST · строки 47–50

```
49 Возвращает 0
```

<a id="sym-1226355"></a>

## UE::Core::Private::ReportNotNullPtr

Source/Runtime/Core/Public/Misc/NotNull.h, строка 77 · prototype

```
CA_NO_RETURN void UE::Core::Private::ReportNotNullPtr()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-1227.md#sym-1226366)

<a id="sym-1226356"></a>

## UE::Core::Private::CheckLoadingNotNullPtr

Source/Runtime/Core/Public/Misc/NotNull.h, строка 78 · prototype

```
void UE::Core::Private::CheckLoadingNotNullPtr(FArchive & Ar)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 272](symbols-1227.md#sym-1226382)

<a id="sym-1226357"></a>

## UE::Core::Private::TNotNullBase::operator T

Source/Runtime/Core/Public/Misc/NotNull.h, строка 102 · function

```
UE::Core::Private::TNotNullBase::operator T() const
```

Границы Ctags · строки 102–105

```
104 Возвращает ((Sub*)this)->Val
```

<a id="sym-1226358"></a>

## UE::Core::Private::TNotNullBase::operator T

Source/Runtime/Core/Public/Misc/NotNull.h, строка 106 · function

```
UE::Core::Private::TNotNullBase::operator T()
```

Границы Ctags · строки 106–109

```
108 Возвращает (T&&)((Sub*)this)->Val
```

<a id="sym-1226359"></a>

## UE::Core::Private::TNotNullBase::operator ->

Source/Runtime/Core/Public/Misc/NotNull.h, строка 112 · function

```
const T & UE::Core::Private::TNotNullBase::operator ->() const
```

Границы Ctags · строки 112–115

```
114 Возвращает ((Sub*)this)->Val
```

<a id="sym-1226360"></a>

## UE::Core::Private::TNotNullBase::operator T*

Source/Runtime/Core/Public/Misc/NotNull.h, строка 125 · function

```
UE_NOTNULL_FUNCTION_NON_NULL_RETURN_START UE::Core::Private::TNotNullBase::operator T*() const
```

Границы Ctags · строки 125–129

```
128 Возвращает ((Sub*)this)->Val
```

<a id="sym-1226361"></a>

## UE::Core::Private::TNotNullBase::operator ->

Source/Runtime/Core/Public/Misc/NotNull.h, строка 133 · function

```
UE_NOTNULL_FUNCTION_NON_NULL_RETURN_START T * UE::Core::Private::TNotNullBase::operator ->() const
```

Границы Ctags · строки 133–137

```
136 Возвращает ((Sub*)this)->Val
```

<a id="sym-1226362"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 155 · prototype

```
TNotNull::TNotNull()
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226363"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 156 · prototype

```
TNotNull::TNotNull(TYPE_OF_NULLPTR)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226364"></a>

## TNotNull::operator =

Source/Runtime/Core/Public/Misc/NotNull.h, строка 157 · prototype

```
TNotNull & TNotNull::operator =(TYPE_OF_NULLPTR)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1226365"></a>

## TNotNull::~TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 158 · prototype

```
TNotNull::~TNotNull()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226366"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 163 · function

```
requires (std::is_constructible_v<T,ArgTypes...> &&!UE::Core::Private::TIsTNotNullParam_V<std::decay_t<ArgTypes>...>)(!TIsImplicitlyConstructible_V<T,ArgTypes...>) TNotNull::TNotNull(ArgTypes &&...Args)
```

AST · строки 163–175

```
164 Инициализирует — : Val((ArgTypes&&)Args...)
166 Ветка препроцессора — #if DO_CHECK
167   Если (UE::Core::Private::TSupportsNotOperator_V<T>)
169     Если (!Val)
171       Вызывает UE::Core::Private::ReportNotNullPtr()
```

<a id="sym-1226367"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 183 · function

```
UE_NODEBUG TNotNull::TNotNull(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 183–187

```
186 Пустое тело функции.
```

<a id="sym-1226368"></a>

## TNotNull::operator ==

Source/Runtime/Core/Public/Misc/NotNull.h, строка 188 · function

```
UE_NODEBUG bool TNotNull::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Val и правого операнда Tag.

AST · строки 188–192

```
191 Возвращает Val == Tag
```

<a id="sym-1226369"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 202 · function

```
TNotNull::TNotNull(const TNotNull<OtherType> & Rhs)
```

AST · строки 202–205

```
203 Инициализирует — : Val(Rhs.Val)
204 Пустое тело функции.
```

<a id="sym-1226370"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 210 · function

```
TNotNull::TNotNull(TNotNull<OtherType> && Rhs)
```

AST · строки 210–213

```
211 Инициализирует — : Val((OtherType&&)Rhs.Val)
212 Пустое тело функции.
```

<a id="sym-1226371"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 216 · prototype

```
TNotNull::TNotNull(TNotNull &&)
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226372"></a>

## TNotNull::TNotNull

Source/Runtime/Core/Public/Misc/NotNull.h, строка 217 · prototype

```
TNotNull::TNotNull(const TNotNull &)
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226373"></a>

## TNotNull::operator =

Source/Runtime/Core/Public/Misc/NotNull.h, строка 218 · prototype

```
TNotNull & TNotNull::operator =(TNotNull &&)
```

Явное объявление · строки 218–218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1226374"></a>

## TNotNull::operator =

Source/Runtime/Core/Public/Misc/NotNull.h, строка 219 · prototype

```
TNotNull & TNotNull::operator =(const TNotNull &)
```

Явное объявление · строки 219–219

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1226375"></a>

## TNotNull::operator bool

Source/Runtime/Core/Public/Misc/NotNull.h, строка 222 · prototype

```
TNotNull::operator bool() const
```

Явное объявление · строки 222–222

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226376"></a>

## TNotNull::operator *

Source/Runtime/Core/Public/Misc/NotNull.h, строка 225 · function

```
decltype(auto) TNotNull::operator *() const
```

AST · строки 225–228

```
227 Возвращает *Val
```

<a id="sym-1226377"></a>

## TNotNull::operator ()

Source/Runtime/Core/Public/Misc/NotNull.h, строка 232 · function

```
decltype(this->Val ((ArgTypes &&)Args...)) TNotNull::operator ()(ArgTypes &&...Args) const
```

AST · строки 232–235

```
234 Возвращает Val((ArgTypes&&)Args...)
```

<a id="sym-1226378"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/NotNull.h, строка 238 · function

```
uint32 GetTypeHash(const TNotNull & NotNull)
```

Возвращает результат GetTypeHashHelper с аргументами NotNull.Val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает GetTypeHashHelper(NotNull.Val)
```

<a id="sym-1226379"></a>

## TNotNull::UEOpEquals

Source/Runtime/Core/Public/Misc/NotNull.h, строка 245 · function

```
decltype(Val==Rhs.Val) TNotNull::UEOpEquals(const TNotNull<U> & Rhs) const
```

Результат определяет оператор == для левого операнда Val и правого операнда Rhs.Val.

AST · строки 245–248

```
247 Возвращает Val == Rhs.Val
```

<a id="sym-1226380"></a>

## TNotNull::UEOpEquals

Source/Runtime/Core/Public/Misc/NotNull.h, строка 250 · function

```
decltype(Val==Rhs) TNotNull::UEOpEquals(const U & Rhs) const
```

AST · строки 250–254

```
252 Операция — static_assert(!std::is_same_v<U, TYPE_OF_NULLPTR>, "Comparing a TNotNull to nullptr is illegal");
253 Возвращает Val == Rhs
```

<a id="sym-1226381"></a>

## TNotNull::UEOpEquals

Source/Runtime/Core/Public/Misc/NotNull.h, строка 257 · prototype

```
bool TNotNull::UEOpEquals(TYPE_OF_NULLPTR Rhs) const
```

Явное объявление · строки 257–257

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226382"></a>

## operator <<

Source/Runtime/Core/Public/Misc/NotNull.h, строка 262 · function

```
decltype(Ar<<(T &)Val) operator <<(FArchive & Ar,TNotNull<T> & Val)
```

AST · строки 262–291

```
264 Если (std::is_void_v<decltype(Ar << (T&)Val)>)
266   Операция — Ar << (T&)Val
267   Ветка препроцессора — #if DO_CHECK
268     Если (UE::Core::Private::TSupportsNotOperator_V<T>)
270       Если (!(T&)Val)
272         Вызывает UE::Core::Private::CheckLoadingNotNullPtr(Ar)
277 Иначе
279   Объявляет — decltype(auto) Result = Ar << (T&)Val;
280   Ветка препроцессора — #if DO_CHECK
281     Если (UE::Core::Private::TSupportsNotOperator_V<T>)
283       Если (!(T&)Val)
285         Вызывает UE::Core::Private::CheckLoadingNotNullPtr(Ar)
289   Возвращает Result
```

<a id="sym-1226383"></a>

## NotNullGet

Source/Runtime/Core/Public/Misc/NotNull.h, строка 295 · function

```
T NotNullGet(const TNotNull<T> & NotNull)
```

AST · строки 295–298

```
297 Возвращает NotNull
```

<a id="sym-1226384"></a>

## NotNullGet

Source/Runtime/Core/Public/Misc/NotNull.h, строка 300 · function

```
T NotNullGet(TNotNull<T> && NotNull)
```

AST · строки 300–303

```
302 Возвращает (TNotNull<T>&&)NotNull
```

<a id="sym-1226385"></a>

## NotNullGet

Source/Runtime/Core/Public/Misc/NotNull.h, строка 315 · function

```
T && NotNullGet(T && NotNull)
```

Границы Ctags · строки 315–318

```
317 Возвращает (T&&)NotNull
```

<a id="sym-1226386"></a>

## FThumbnailCompressionInterface::CompressImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 32 · prototype

```
bool FThumbnailCompressionInterface::CompressImage(const TArray<uint8> & InUncompressedData,const int32 InWidth,const int32 InHeight,TArray<uint8> & OutCompressedData)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226387"></a>

## FThumbnailCompressionInterface::DecompressImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 43 · prototype

```
bool FThumbnailCompressionInterface::DecompressImage(const TArray<uint8> & InCompressedData,const int32 InWidth,const int32 InHeight,TArray<uint8> & OutUncompressedData)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226388"></a>

## FThumbnailCompressionInterface::GetThumbnailCompressorName

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 49 · prototype

```
FName FThumbnailCompressionInterface::GetThumbnailCompressorName() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226389"></a>

## FThumbnailCompressionInterface::IsLosslessCompression

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 55 · prototype

```
bool FThumbnailCompressionInterface::IsLosslessCompression() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226390"></a>

## FThumbnailCompressionInterface::GetMimeType

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 60 · prototype

```
FStringView FThumbnailCompressionInterface::GetMimeType() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226391"></a>

## FObjectThumbnail::SetThumbnailCompressors

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 77 · function

```
void FObjectThumbnail::SetThumbnailCompressors(FThumbnailCompressionInterface * InPNGThumbnailCompressor,FThumbnailCompressionInterface * InJPEGThumbnailCompressor)
```

AST · строки 77–82

```
80 Записывает в PNGThumbnailCompressor значение InPNGThumbnailCompressor
81 Записывает в JPEGThumbnailCompressor значение InJPEGThumbnailCompressor
```

<a id="sym-1226392"></a>

## FObjectThumbnail::FObjectThumbnail

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 93 · prototype

```
FObjectThumbnail::FObjectThumbnail()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199910)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1226393"></a>

## FObjectThumbnail::GetImageWidth

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 96 · function

```
int32 FObjectThumbnail::GetImageWidth() const
```

AST · строки 96–99

```
98 Возвращает ImageWidth
```

<a id="sym-1226394"></a>

## FObjectThumbnail::GetImageHeight

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 102 · function

```
int32 FObjectThumbnail::GetImageHeight() const
```

AST · строки 102–105

```
104 Возвращает ImageHeight
```

<a id="sym-1226395"></a>

## FObjectThumbnail::GetCompressedDataSize

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 108 · function

```
int32 FObjectThumbnail::GetCompressedDataSize() const
```

Возвращает результат CompressedImageData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает CompressedImageData.Num()
```

<a id="sym-1226396"></a>

## FObjectThumbnail::SetImageSize

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 114 · function

```
void FObjectThumbnail::SetImageSize(int32 InWidth,int32 InHeight)
```

AST · строки 114–118

```
116 Записывает в ImageWidth значение InWidth
117 Записывает в ImageHeight значение InHeight
```

<a id="sym-1226397"></a>

## FObjectThumbnail::IsLoadedFromDisk

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 121 · function

```
bool FObjectThumbnail::IsLoadedFromDisk(void) const
```

AST · строки 121–121

```
121 Возвращает bLoadedFromDisk
```

<a id="sym-1226398"></a>

## FObjectThumbnail::IsCreatedAfterCustomThumbsEnabled

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 124 · function

```
bool FObjectThumbnail::IsCreatedAfterCustomThumbsEnabled(void) const
```

AST · строки 124–124

```
124 Возвращает bCreatedAfterCustomThumbForSharedTypesEnabled
```

<a id="sym-1226399"></a>

## FObjectThumbnail::SetCreatedAfterCustomThumbsEnabled

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 127 · function

```
void FObjectThumbnail::SetCreatedAfterCustomThumbsEnabled(void)
```

Выполняет присваивание bCreatedAfterCustomThumbForSharedTypesEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в bCreatedAfterCustomThumbForSharedTypesEnabled значение true
```

<a id="sym-1226400"></a>

## FObjectThumbnail::IsDirty

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 130 · function

```
bool FObjectThumbnail::IsDirty() const
```

AST · строки 130–133

```
132 Возвращает bIsDirty
```

<a id="sym-1226401"></a>

## FObjectThumbnail::MarkAsDirty

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 136 · function

```
void FObjectThumbnail::MarkAsDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bIsDirty значение true
```

<a id="sym-1226402"></a>

## FObjectThumbnail::AccessImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 142 · function

```
TArray<uint8> & FObjectThumbnail::AccessImageData()
```

Границы Ctags · строки 142–145

```
144 Возвращает ImageData
```

<a id="sym-1226403"></a>

## FObjectThumbnail::AccessImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 148 · function

```
const TArray<uint8> & FObjectThumbnail::AccessImageData() const
```

Границы Ctags · строки 148–151

```
150 Возвращает ImageData
```

<a id="sym-1226404"></a>

## FObjectThumbnail::AccessCompressedImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 154 · function

```
TArray<uint8> & FObjectThumbnail::AccessCompressedImageData()
```

Границы Ctags · строки 154–157

```
156 Возвращает CompressedImageData
```

<a id="sym-1226405"></a>

## FObjectThumbnail::IsEmpty

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 160 · function

```
bool FObjectThumbnail::IsEmpty() const
```

AST · строки 160–163

```
162 Возвращает ImageWidth == 0 || ImageHeight == 0
```

<a id="sym-1226406"></a>

## FObjectThumbnail::HasValidImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 171 · function

```
bool FObjectThumbnail::HasValidImageData() const
```

AST · строки 171–174

```
173 Возвращает !ImageData.IsEmpty() || !CompressedImageData.IsEmpty()
```

<a id="sym-1226407"></a>

## FObjectThumbnail::GetCompressor

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 177 · prototype

```
FThumbnailCompressionInterface * FObjectThumbnail::GetCompressor() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199917)

Комментарий исходника

```
Returns thumbnail compressor used on current compressed image data.
```

<a id="sym-1226408"></a>

## FObjectThumbnail::ChooseNewCompressor

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 180 · prototype

```
FThumbnailCompressionInterface * FObjectThumbnail::ChooseNewCompressor() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199918)

Комментарий исходника

```
Returns thumbnail compressor that would be used on current uncompressed image data.
```

<a id="sym-1226409"></a>

## FObjectThumbnail::GetUncompressedImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 188 · prototype

```
const TArray<uint8> & FObjectThumbnail::GetUncompressedImageData() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199911)

Комментарий исходника

```
Returns uncompressed image data, decompressing it on demand if needed.

Prefer GetImage and use FImage/FImageView for image data.

Not actually a const function, may change the "ImageData" member.
```

<a id="sym-1226410"></a>

## FObjectThumbnail::GetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 197 · prototype

```
FImageView FObjectThumbnail::GetImage() const
```

[Разбор связанной реализации](symbols-1227.md#sym-1226430)

Комментарий исходника

```
Returns uncompressed image data as an FImageView, decompressing it on demand if needed.

Note the FImageView does not have a copy of the data, it points at the Thumbnail UncompressedImageData.
If the UncompressedImageData is freed or changed, the FImageView will be affected.

Not actually a const function, may change the "ImageData" member.
```

<a id="sym-1226411"></a>

## FObjectThumbnail::SetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 204 · prototype

```
void FObjectThumbnail::SetImage(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226431)

Комментарий исходника

```
Copy Image into Thumbnail uncompressed image data.
Existing compressed data, if any, is freed.

Thumbnails are always BGRA8-sRGB.  The passed in Image can be other formats and conversion will be done if needed.
```

<a id="sym-1226412"></a>

## FObjectThumbnail::SetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 207 · prototype

```
void FObjectThumbnail::SetImage(FImage && Image)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226432)

Комментарий исходника

```
Move Image data into Thumbnail (convert to BGRA8-SRGB if necessary)
```

<a id="sym-1226413"></a>

## FObjectThumbnail::Serialize

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 210 · prototype

```
void FObjectThumbnail::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199912)

Комментарий исходника

```
Serializers
```

<a id="sym-1226414"></a>

## FObjectThumbnail::Serialize

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 211 · prototype

```
void FObjectThumbnail::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199913)

<a id="sym-1226415"></a>

## FObjectThumbnail::CompressImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 214 · prototype

```
void FObjectThumbnail::CompressImageData()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199914)

Комментарий исходника

```
Compress image data.
```

<a id="sym-1226416"></a>

## FObjectThumbnail::DecompressImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 217 · prototype

```
void FObjectThumbnail::DecompressImageData()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199915)

Комментарий исходника

```
Decompress image data.
```

<a id="sym-1226417"></a>

## FObjectThumbnail::EmptyUncompressedImageData

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 220 · prototype

```
void FObjectThumbnail::EmptyUncompressedImageData()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199916)

Комментарий исходника

```
Empties the uncompressed image data. The next call to GetImage will have to decompress the image again.
```

<a id="sym-1226418"></a>

## FObjectThumbnail::CountBytes

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 227 · prototype

```
void FObjectThumbnail::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199919)

Комментарий исходника

```
Calculates the memory usage of this FObjectThumbnail.

@param	Ar	the FArchiveCountMem (or similar) archive that will store the results of the memory usage calculation.
```

<a id="sym-1226419"></a>

## FObjectThumbnail::CountImageBytes_Compressed

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 234 · prototype

```
void FObjectThumbnail::CountImageBytes_Compressed(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199920)

Комментарий исходника

```
Calculates the amount of memory used by the compressed bytes array.

@param	Ar	the FArchiveCountMem (or similar) archive that will store the results of the memory usage calculation.
```

<a id="sym-1226420"></a>

## FObjectThumbnail::CountImageBytes_Uncompressed

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 241 · prototype

```
void FObjectThumbnail::CountImageBytes_Uncompressed(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199921)

Комментарий исходника

```
Calculates the amount of memory used by the uncompressed bytes array.

@param	Ar	the FArchiveCountMem (or similar) archive that will store the results of the memory usage calculation.
```

<a id="sym-1226421"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 244 · function

```
FArchive & operator <<(FArchive & Ar,FObjectThumbnail & Thumb)
```

Границы Ctags · строки 244–255

```
246 Если ( Ar.IsCountingMemory() )
248   Вызывает Thumb.CountBytes(Ar)
250 Иначе
252   Вызывает Thumb.Serialize(Ar)
254 Возвращает Ar
```

<a id="sym-1226422"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 257 · function

```
FArchive & operator <<(FArchive & Ar,const FObjectThumbnail & Thumb)
```

Границы Ctags · строки 257–261

```
259 Вызывает Thumb.CountBytes(Ar)
260 Возвращает Ar
```

<a id="sym-1226423"></a>

## FObjectThumbnail::operator ==

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 264 · function

```
bool FObjectThumbnail::operator ==(const FObjectThumbnail & Other) const
```

AST · строки 264–270

```
266 Возвращает ImageWidth == Other.ImageWidth && ImageHeight == Other.ImageHeight && bIsDirty == Other.bIsDirty && CompressedImageData == Other.CompressedImageData
```

<a id="sym-1226424"></a>

## FObjectThumbnail::operator !=

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 272 · function

```
bool FObjectThumbnail::operator !=(const FObjectThumbnail & Other) const
```

AST · строки 272–278

```
274 Возвращает ImageWidth != Other.ImageWidth || ImageHeight != Other.ImageHeight || bIsDirty != Other.bIsDirty || CompressedImageData != Other.CompressedImageData
```

<a id="sym-1226425"></a>

## FObjectFullNameAndThumbnail::FObjectFullNameAndThumbnail

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 325 · function

```
FObjectFullNameAndThumbnail::FObjectFullNameAndThumbnail()
```

AST · строки 325–329

```
326 Инициализирует — : ObjectFullName(), ObjectThumbnail( nullptr ), FileOffset( 0 )
329 Пустое тело функции.
```

<a id="sym-1226426"></a>

## FObjectFullNameAndThumbnail::FObjectFullNameAndThumbnail

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 332 · function

```
FObjectFullNameAndThumbnail::FObjectFullNameAndThumbnail(const FName InFullName,const FObjectThumbnail * InThumbnail)
```

AST · строки 332–336

```
333 Инициализирует — : ObjectFullName( InFullName ), ObjectThumbnail( InThumbnail ), FileOffset( 0 )
336 Пустое тело функции.
```

<a id="sym-1226427"></a>

## FObjectFullNameAndThumbnail::CountBytes

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 343 · prototype

```
void FObjectFullNameAndThumbnail::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199922)

Комментарий исходника

```
Calculates the memory usage of this FObjectFullNameAndThumbnail.

@param	Ar	the FArchiveCountMem (or similar) archive that will store the results of the memory usage calculation.
```

<a id="sym-1226428"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 346 · function

```
FArchive & operator <<(FArchive & Ar,FObjectFullNameAndThumbnail & NameThumbPair)
```

Границы Ctags · строки 346–357

```
348 Если ( Ar.IsCountingMemory() )
350   Вызывает NameThumbPair.CountBytes(Ar)
352 Иначе
354   Операция — Ar << NameThumbPair.ObjectFullName << NameThumbPair.FileOffset
356 Возвращает Ar
```

<a id="sym-1226429"></a>

## operator <<

Source/Runtime/Core/Public/Misc/ObjectThumbnail.h, строка 359 · function

```
FArchive & operator <<(FArchive & Ar,const FObjectFullNameAndThumbnail & NameThumbPair)
```

Границы Ctags · строки 359–363

```
361 Вызывает NameThumbPair.CountBytes(Ar)
362 Возвращает Ar
```

<a id="sym-1226430"></a>

## FObjectThumbnail::GetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.inl, строка 11 · function

```
FImageView FObjectThumbnail::GetImage() const
```

AST · строки 11–20

```
13 Объявляет — const TArray< uint8 >& Data = FObjectThumbnail::GetUncompressedImageData();
14 Если ( Data.Num() == 0 )
16   Возвращает FImageView()
19 Возвращает FImageView( (void *)&Data[0],ImageWidth,ImageHeight,ERawImageFormat::BGRA8 )
```

<a id="sym-1226431"></a>

## FObjectThumbnail::SetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.inl, строка 22 · function

```
void FObjectThumbnail::SetImage(const FImageView & Image)
```

AST · строки 22–31

```
28 Объявляет — FImage ImageBGRA8;
29 Вызывает Image.CopyTo(ImageBGRA8,ERawImageFormat::BGRA8,EGammaSpace::sRGB)
30 Вызывает SetImage( MoveTemp(ImageBGRA8) )
```

<a id="sym-1226432"></a>

## FObjectThumbnail::SetImage

Source/Runtime/Core/Public/Misc/ObjectThumbnail.inl, строка 34 · function

```
void FObjectThumbnail::SetImage(FImage && Image)
```

AST · строки 34–46

```
38 Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8,EGammaSpace::sRGB)
40 Записывает в ImageWidth значение Image.SizeX
41 Записывает в ImageHeight значение Image.SizeY
42 Вызывает CompressedImageData.Reset()
43 Записывает в bIsJPEG значение false
44 Записывает в ImageData значение MoveTemp(Image.RawData)
45 Вызывает Image.Reset()
```

<a id="sym-1226433"></a>

## UE::Core::Private::FOptional::IsSet

Source/Runtime/Core/Public/Misc/Optional.h, строка 28 · function

```
bool UE::Core::Private::FOptional::IsSet(Derived * This)
```

AST · строки 28–38

```
30 Если (Derived::bUsingIntrusiveUnsetState)
32   Возвращает !(This->TypedValue == FIntrusiveUnsetOptionalState{})
34 Иначе
36   Возвращает This->bIsSet
```

<a id="sym-1226434"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 66 · function

```
TOptional::TOptional(const OptionalType & InValue)
```

AST · строки 66–69

```
67 Инициализирует — : TOptional(InPlace, InValue)
68 Пустое тело функции.
```

<a id="sym-1226435"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 70 · function

```
TOptional::TOptional(OptionalType && InValue)
```

AST · строки 70–73

```
71 Инициализирует — : TOptional(InPlace, MoveTempIfPossible(InValue))
72 Пустое тело функции.
```

<a id="sym-1226436"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 76 · function

```
requires (std::is_constructible_v<OptionalType,ArgTypes...>) TOptional::TOptional(EInPlace,ArgTypes &&...Args)
```

AST · строки 76–109

```
77 Инициализирует — : TypedValue(Forward<ArgTypes>(Args)...)
100 Если (!bUsingIntrusiveUnsetState)
102   Записывает в this->bIsSet значение true
104 Иначе
107   Вызывает checkf(IsSet(), TEXT("TOptional::TOptional(EInPlace, ...) - optionals should not be unset by emplacement"))
```

<a id="sym-1226437"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 112 · function

```
TOptional::TOptional(FNullOpt)
```

AST · строки 112–115

```
113 Инициализирует — : TOptional()
114 Пустое тело функции.
```

<a id="sym-1226438"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 118 · function

```
TOptional::TOptional()
```

AST · строки 118–121

```
119 Инициализирует — : TypedValue(FIntrusiveUnsetOptionalState{})
120 Пустое тело функции.
```

<a id="sym-1226439"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 124 · function

```
TOptional::TOptional()
```

AST · строки 124–127

```
125 Инициализирует — : UnsetValue()
126 Пустое тело функции.
```

<a id="sym-1226440"></a>

## TOptional::~TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 129 · prototype

```
TOptional::~TOptional()
```

[Разбор связанной реализации](symbols-1227.md#sym-1226441)

<a id="sym-1226441"></a>

## TOptional::~TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 130 · function

```
TOptional::~TOptional()
```

AST · строки 130–137

```
133 Если (IsSet())
135   Вызывает DestroyValue()
```

<a id="sym-1226442"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 140 · function

```
TOptional::TOptional(const TOptional & Other)
```

AST · строки 140–154

```
142 Инициализирует — : TOptional()
144 Объявляет — bool bLocalIsSet = Other.IsSet();
145 Если (!bUsingIntrusiveUnsetState)
147   Записывает в this->bIsSet значение bLocalIsSet
149 Если (bLocalIsSet)
151   Операция — ::new((void*)std::addressof(this->TypedValue)) OptionalType(Other.TypedValue)
```

<a id="sym-1226443"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 155 · prototype

```
TOptional::TOptional(const TOptional & Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226442)

<a id="sym-1226444"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 156 · prototype

```
TOptional::TOptional(const TOptional & Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226442)

<a id="sym-1226445"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 158 · function

```
TOptional::TOptional(TOptional && Other)
```

AST · строки 158–172

```
160 Инициализирует — : TOptional()
162 Объявляет — bool bLocalIsSet = Other.IsSet();
163 Если (!bUsingIntrusiveUnsetState)
165   Записывает в this->bIsSet значение bLocalIsSet
167 Если (bLocalIsSet)
169   Операция — ::new((void*)std::addressof(this->TypedValue)) OptionalType(MoveTempIfPossible(Other.TypedValue))
```

<a id="sym-1226446"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 173 · prototype

```
TOptional::TOptional(TOptional && Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226445)

<a id="sym-1226447"></a>

## TOptional::TOptional

Source/Runtime/Core/Public/Misc/Optional.h, строка 174 · prototype

```
TOptional::TOptional(TOptional && Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226445)

<a id="sym-1226448"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 176 · function

```
TOptional & TOptional::operator =(const TOptional & Other)
```

Границы Ctags · строки 176–193

```
181 Если (&Other != this)
183   Если (Other.IsSet())
185     Вызывает Emplace(Other.GetValue())
187   Иначе
189     Вызывает Reset()
192 Возвращает *this
```

<a id="sym-1226449"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 194 · prototype

```
TOptional & TOptional::operator =(const TOptional & Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226448)

<a id="sym-1226450"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 195 · prototype

```
TOptional & TOptional::operator =(const TOptional & Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226448)

<a id="sym-1226451"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 197 · function

```
TOptional & TOptional::operator =(TOptional && Other)
```

Границы Ctags · строки 197–214

```
202 Если (&Other != this)
204   Если (Other.IsSet())
206     Вызывает Emplace(MoveTempIfPossible(Other.GetValue()))
208   Иначе
210     Вызывает Reset()
213 Возвращает *this
```

<a id="sym-1226452"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 215 · prototype

```
TOptional & TOptional::operator =(TOptional && Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226451)

<a id="sym-1226453"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 216 · prototype

```
TOptional & TOptional::operator =(TOptional && Other)
```

[Разбор связанной реализации](symbols-1227.md#sym-1226451)

<a id="sym-1226454"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 218 · function

```
TOptional & TOptional::operator =(const OptionalType & InValue)
```

Границы Ctags · строки 218–225

```
220 Если (std::addressof(InValue) != std::addressof(this->TypedValue))
222   Вызывает Emplace(InValue)
224 Возвращает *this
```

<a id="sym-1226455"></a>

## TOptional::operator =

Source/Runtime/Core/Public/Misc/Optional.h, строка 226 · function

```
TOptional & TOptional::operator =(OptionalType && InValue)
```

Границы Ctags · строки 226–233

```
228 Если (std::addressof(InValue) != std::addressof(this->TypedValue))
230   Вызывает Emplace(MoveTempIfPossible(InValue))
232 Возвращает *this
```

<a id="sym-1226456"></a>

## TOptional::Reset

Source/Runtime/Core/Public/Misc/Optional.h, строка 235 · function

```
void TOptional::Reset()
```

AST · строки 235–250

```
237 Если (IsSet())
239   Вызывает DestroyValue()
240   Если (bUsingIntrusiveUnsetState)
242     Операция — ::new((void*)std::addressof(this->TypedValue)) OptionalType(FIntrusiveUnsetOptionalState{})
244   Иначе
246     Записывает в this->UnsetValue значение {}
247     Записывает в this->bIsSet значение false
```

<a id="sym-1226457"></a>

## TOptional::Emplace

Source/Runtime/Core/Public/Misc/Optional.h, строка 254 · function

```
requires (std::is_constructible_v<OptionalType,ArgsType...>)OptionalType & TOptional::Emplace(ArgsType &&...Args)
```

Границы Ctags · строки 254–304

```
257 Если (bUsingIntrusiveUnsetState)
259   Вызывает DestroyValue()
261 Иначе
263   Если (IsSet())
265     Вызывает DestroyValue()
291 Объявляет — OptionalType* Result = ::new((void*)std::addressof(this->TypedValue)) OptionalType(Forward<ArgsType>(Args)...);
293 Если (!bUsingIntrusiveUnsetState)
295   Записывает в this->bIsSet значение true
297 Иначе
300   Вызывает checkf(IsSet(), TEXT("TOptional::Emplace(...) - optionals should not be unset by an emplacement"))
303 Возвращает *Result
```

<a id="sym-1226458"></a>

## operator ==

Source/Runtime/Core/Public/Misc/Optional.h, строка 306 · function

```
bool operator ==(const TOptional & Lhs,const TOptional & Rhs)
```

AST · строки 306–321

```
308 Объявляет — bool bIsLhsSet = Lhs.IsSet();
309 Объявляет — bool bIsRhsSet = Rhs.IsSet();
311 Если (bIsLhsSet != bIsRhsSet)
313   Возвращает false
315 Если (!bIsLhsSet)
317   Возвращает true
320 Возвращает Lhs.TypedValue == Rhs.TypedValue
```

<a id="sym-1226459"></a>

## operator !=

Source/Runtime/Core/Public/Misc/Optional.h, строка 323 · function

```
bool operator !=(const TOptional & Lhs,const TOptional & Rhs)
```

AST · строки 323–326

```
325 Возвращает !(Lhs == Rhs)
```

<a id="sym-1226460"></a>

## TOptional::Serialize

Source/Runtime/Core/Public/Misc/Optional.h, строка 328 · function

```
void TOptional::Serialize(FArchive & Ar)
```

AST · строки 328–356

```
330 Объявляет — bool bOptionalIsSet = IsSet();
331 Если (Ar.IsLoading())
333   Объявляет — bool bOptionalWasSaved = false;
334   Операция — Ar << bOptionalWasSaved
335   Если (bOptionalWasSaved)
337     Если (!bOptionalIsSet)
339       Вызывает Emplace()
341     Операция — Ar << GetValue()
343   Иначе
345     Вызывает Reset()
348 Иначе
350   Операция — Ar << bOptionalIsSet
351   Если (bOptionalIsSet)
353     Операция — Ar << GetValue()
```

<a id="sym-1226461"></a>

## TOptional::IsSet

Source/Runtime/Core/Public/Misc/Optional.h, строка 359 · function

```
bool TOptional::IsSet() const
```

Возвращает результат FOptional::IsSet с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает FOptional::IsSet(this)
```

<a id="sym-1226462"></a>

## TOptional::operator bool

Source/Runtime/Core/Public/Misc/Optional.h, строка 364 · function

```
UE_FORCEINLINE_HINT  TOptional::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 364–367

```
366 Возвращает IsSet()
```

<a id="sym-1226463"></a>

## TOptional::GetValue

Source/Runtime/Core/Public/Misc/Optional.h, строка 370 · function

```
OptionalType & TOptional::GetValue()
```

Границы Ctags · строки 370–374

```
372 Вызывает checkf(IsSet(), TEXT("It is an error to call GetValue() on an unset TOptional. Please either check IsSet() or use Get(DefaultValue) instead."))
373 Возвращает this->TypedValue
```

<a id="sym-1226464"></a>

## TOptional::GetValue

Source/Runtime/Core/Public/Misc/Optional.h, строка 375 · function

```
UE_FORCEINLINE_HINT const OptionalType & TOptional::GetValue() const
```

Границы Ctags · строки 375–378

```
377 Возвращает const_cast<TOptional*>(this)->GetValue()
```

<a id="sym-1226465"></a>

## TOptional::GetValue

Source/Runtime/Core/Public/Misc/Optional.h, строка 379 · function

```
UE_FORCEINLINE_HINT OptionalType && TOptional::GetValue()
```

Границы Ctags · строки 379–382

```
381 Возвращает MoveTempIfPossible(GetValue())
```

<a id="sym-1226466"></a>

## TOptional::operator ->

Source/Runtime/Core/Public/Misc/Optional.h, строка 384 · function

```
OptionalType * TOptional::operator ->()
```

AST · строки 384–387

```
386 Возвращает std::addressof(GetValue())
```

<a id="sym-1226467"></a>

## TOptional::operator ->

Source/Runtime/Core/Public/Misc/Optional.h, строка 388 · function

```
UE_FORCEINLINE_HINT const OptionalType * TOptional::operator ->() const
```

AST с фрагментами · строки 388–391

```
390 Возвращает const_cast<TOptional*>(this)->operator->()
```

<a id="sym-1226468"></a>

## TOptional::operator *

Source/Runtime/Core/Public/Misc/Optional.h, строка 393 · function

```
OptionalType & TOptional::operator *()
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–396

```
395 Возвращает GetValue()
```

<a id="sym-1226469"></a>

## TOptional::operator *

Source/Runtime/Core/Public/Misc/Optional.h, строка 397 · function

```
UE_FORCEINLINE_HINT const OptionalType & TOptional::operator *() const
```

Границы Ctags с фрагментами · строки 397–400

```
399 Возвращает const_cast<TOptional*>(this)->operator*()
```

<a id="sym-1226470"></a>

## TOptional::operator *

Source/Runtime/Core/Public/Misc/Optional.h, строка 401 · function

```
UE_FORCEINLINE_HINT OptionalType && TOptional::operator *()
```

Границы Ctags с фрагментами · строки 401–404

```
403 Возвращает MoveTempIfPossible(operator*())
```

<a id="sym-1226471"></a>

## TOptional::Get

Source/Runtime/Core/Public/Misc/Optional.h, строка 407 · function

```
const OptionalType & TOptional::Get(const OptionalType & DefaultValue UE_LIFETIMEBOUND) const
```

Границы Ctags · строки 407–410

```
409 Возвращает IsSet() ? this->TypedValue : DefaultValue
```

<a id="sym-1226472"></a>

## TOptional::GetPtrOrNull

Source/Runtime/Core/Public/Misc/Optional.h, строка 413 · function

```
OptionalType * TOptional::GetPtrOrNull()
```

AST · строки 413–416

```
415 Возвращает IsSet() ? std::addressof(this->TypedValue) : nullptr
```

<a id="sym-1226473"></a>

## TOptional::GetPtrOrNull

Source/Runtime/Core/Public/Misc/Optional.h, строка 417 · function

```
UE_FORCEINLINE_HINT const OptionalType * TOptional::GetPtrOrNull() const
```

AST · строки 417–420

```
419 Возвращает const_cast<TOptional*>(this)->GetPtrOrNull()
```

<a id="sym-1226474"></a>

## TOptional::DestroyValue

Source/Runtime/Core/Public/Misc/Optional.h, строка 426 · function

```
UE_FORCEINLINE_HINT void TOptional::DestroyValue()
```

AST · строки 426–429

```
428 Вызывает DestructItem(std::addressof(this->TypedValue))
```

<a id="sym-1226475"></a>

## TOptional::FUnsetType::FUnsetType

Source/Runtime/Core/Public/Misc/Optional.h, строка 436 · function

```
UE_REWRITE  TOptional::FUnsetType::FUnsetType()
```

AST · строки 436–438

```
437 Пустое тело функции.
```

<a id="sym-1226476"></a>

## operator <<

Source/Runtime/Core/Public/Misc/Optional.h, строка 452 · function

```
FArchive & operator <<(FArchive & Ar,TOptional<OptionalType> & Optional)
```

Границы Ctags · строки 452–456

```
454 Вызывает Optional.Serialize(Ar)
455 Возвращает Ar
```

<a id="sym-1226477"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/Optional.h, строка 459 · function

```
decltype(GetTypeHash (* Optional)) GetTypeHash(const TOptional<OptionalType> & Optional)
```

AST · строки 459–462

```
461 Возвращает Optional.IsSet() ? GetTypeHash(*Optional) : 0
```

<a id="sym-1226478"></a>

## FNullOpt::FNullOpt

Source/Runtime/Core/Public/Misc/OptionalFwd.h, строка 16 · function

```
FNullOpt::FNullOpt(int)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1226479"></a>

## StaticEnum

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 131 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1226480"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 140 · prototype

```
FOutputDevice::FOutputDevice()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199924)

<a id="sym-1226481"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 142 · prototype

```
FOutputDevice::FOutputDevice(FOutputDevice &&)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199925)

<a id="sym-1226482"></a>

## FOutputDevice::FOutputDevice

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 143 · prototype

```
FOutputDevice::FOutputDevice(const FOutputDevice &)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199926)

<a id="sym-1226483"></a>

## FOutputDevice::operator =

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 144 · prototype

```
FOutputDevice & FOutputDevice::operator =(FOutputDevice &&)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199927)

<a id="sym-1226484"></a>

## FOutputDevice::operator =

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 145 · prototype

```
FOutputDevice & FOutputDevice::operator =(const FOutputDevice &)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199928)

<a id="sym-1226485"></a>

## FOutputDevice::~FOutputDevice

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 147 · prototype

```
FOutputDevice::~FOutputDevice()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199929)

<a id="sym-1226486"></a>

## FOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 150 · prototype

```
void FOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226487"></a>

## FOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 151 · function

```
void FOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

Передаёт управление Serialize с аргументами  V, Verbosity, Category . Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает Serialize( V, Verbosity, Category )
```

<a id="sym-1226488"></a>

## FOutputDevice::SerializeRecord

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 156 · prototype

```
void FOutputDevice::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199940)

<a id="sym-1226489"></a>

## FOutputDevice::Flush

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 158 · function

```
void FOutputDevice::Flush()
```

AST · строки 158–160

```
159 Пустое тело функции.
```

<a id="sym-1226490"></a>

## FOutputDevice::TearDown

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 167 · function

```
void FOutputDevice::TearDown()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1226491"></a>

## FOutputDevice::SetSuppressEventTag

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 171 · function

```
void FOutputDevice::SetSuppressEventTag(bool bInSuppressEventTag)
```

Выполняет присваивание bSuppressEventTag из bInSuppressEventTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в bSuppressEventTag значение bInSuppressEventTag
```

<a id="sym-1226492"></a>

## FOutputDevice::GetSuppressEventTag

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 175 · function

```
UE_FORCEINLINE_HINT bool FOutputDevice::GetSuppressEventTag() const
```

AST · строки 175–175

```
175 Возвращает bSuppressEventTag
```

<a id="sym-1226493"></a>

## FOutputDevice::SetAutoEmitLineTerminator

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 176 · function

```
void FOutputDevice::SetAutoEmitLineTerminator(bool bInAutoEmitLineTerminator)
```

Выполняет присваивание bAutoEmitLineTerminator из bInAutoEmitLineTerminator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в bAutoEmitLineTerminator значение bInAutoEmitLineTerminator
```

<a id="sym-1226494"></a>

## FOutputDevice::GetAutoEmitLineTerminator

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 180 · function

```
UE_FORCEINLINE_HINT bool FOutputDevice::GetAutoEmitLineTerminator() const
```

AST · строки 180–180

```
180 Возвращает bAutoEmitLineTerminator
```

<a id="sym-1226495"></a>

## FOutputDevice::Dump

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 186 · function

```
void FOutputDevice::Dump(class FArchive & Ar)
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-1226496"></a>

## FOutputDevice::IsMemoryOnly

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 193 · function

```
bool FOutputDevice::IsMemoryOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-1226497"></a>

## FOutputDevice::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 201 · function

```
bool FOutputDevice::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–204

```
203 Возвращает false
```

<a id="sym-1226498"></a>

## FOutputDevice::CanBeUsedOnMultipleThreads

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 209 · function

```
bool FOutputDevice::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–212

```
211 Возвращает false
```

<a id="sym-1226499"></a>

## FOutputDevice::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 218 · function

```
bool FOutputDevice::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 218–221

```
220 Возвращает false
```

<a id="sym-1226500"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 224 · prototype

```
void FOutputDevice::Log(const TCHAR * S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199934)

Комментарий исходника

```
Simple text printing.
```

<a id="sym-1226501"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 225 · prototype

```
void FOutputDevice::Log(ELogVerbosity::Type Verbosity,const TCHAR * S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199930)

<a id="sym-1226502"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 226 · prototype

```
void FOutputDevice::Log(const FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199932)

<a id="sym-1226503"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 227 · prototype

```
void FOutputDevice::Log(const FString & S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199935)

<a id="sym-1226504"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 228 · prototype

```
void FOutputDevice::Log(const FText & S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199936)

<a id="sym-1226505"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 229 · prototype

```
void FOutputDevice::Log(ELogVerbosity::Type Verbosity,const FString & S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199931)

<a id="sym-1226506"></a>

## FOutputDevice::Log

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 230 · prototype

```
void FOutputDevice::Log(const FName & Category,ELogVerbosity::Type Verbosity,const FString & S)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199933)

<a id="sym-1226507"></a>

## FOutputDevice::LogfImpl

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 233 · prototype

```
void VARARGS FOutputDevice::LogfImpl(const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 251](symbols-1227.md#sym-1226511) · [строка 260](symbols-1227.md#sym-1226512)

<a id="sym-1226508"></a>

## FOutputDevice::LogfImpl

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 234 · prototype

```
void VARARGS FOutputDevice::LogfImpl(ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 251](symbols-1227.md#sym-1226511) · [строка 260](symbols-1227.md#sym-1226512)

<a id="sym-1226509"></a>

## FOutputDevice::CategorizedLogfImpl

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 235 · prototype

```
void VARARGS FOutputDevice::CategorizedLogfImpl(const FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 269](symbols-1227.md#sym-1226513)

<a id="sym-1226510"></a>

## FOutputDevice::Logf

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 239 · function

```
void FOutputDevice::Logf(const FmtType & Fmt)
```

AST · строки 239–243

```
241 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
242 Возвращает Log((const TCHAR*)Fmt)
```

<a id="sym-1226511"></a>

## FOutputDevice::Logf

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 246 · function

```
void FOutputDevice::Logf(const FmtType & Fmt,Types...Args)
```

AST · строки 246–252

```
248 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
249 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FOutputDevice::Logf");
251 Вызывает LogfImpl((const TCHAR*)Fmt, Args...)
```

<a id="sym-1226512"></a>

## FOutputDevice::Logf

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 255 · function

```
void FOutputDevice::Logf(ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 255–261

```
257 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
258 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FOutputDevice::Logf");
260 Вызывает LogfImpl(Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1226513"></a>

## FOutputDevice::CategorizedLogf

Source/Runtime/Core/Public/Misc/OutputDevice.h, строка 264 · function

```
void FOutputDevice::CategorizedLogf(const FName & Category,ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 264–270

```
266 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
267 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FOutputDevice::CategorizedLogf");
269 Вызывает CategorizedLogfImpl(Category, Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1226514"></a>

## FOutputDeviceAnsiError::FOutputDeviceAnsiError

Source/Runtime/Core/Public/Misc/OutputDeviceAnsiError.h, строка 14 · prototype

```
FOutputDeviceAnsiError::FOutputDeviceAnsiError()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199941)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1226515"></a>

## FOutputDeviceAnsiError::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceAnsiError.h, строка 22 · prototype

```
void FOutputDeviceAnsiError::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199942)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1226516"></a>

## FOutputDeviceAnsiError::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDeviceAnsiError.h, строка 24 · function

```
bool FOutputDeviceAnsiError::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1226517"></a>

## FOutputDeviceAnsiError::HandleError

Source/Runtime/Core/Public/Misc/OutputDeviceAnsiError.h, строка 33 · prototype

```
void FOutputDeviceAnsiError::HandleError()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199943)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1226518"></a>

## FOutputDeviceArchiveWrapper::FOutputDeviceArchiveWrapper

Source/Runtime/Core/Public/Misc/OutputDeviceArchiveWrapper.h, строка 23 · function

```
FOutputDeviceArchiveWrapper::FOutputDeviceArchiveWrapper(FArchive * InArchive)
```

AST · строки 23–27

```
24 Инициализирует — : LogAr(InArchive)
26 Вызывает check(InArchive)
```

<a id="sym-1226519"></a>

## FOutputDeviceArchiveWrapper::Flush

Source/Runtime/Core/Public/Misc/OutputDeviceArchiveWrapper.h, строка 30 · prototype

```
void FOutputDeviceArchiveWrapper::Flush()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199944)

Комментарий исходника

```
FOutputDevice interface
```

<a id="sym-1226520"></a>

## FOutputDeviceArchiveWrapper::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceArchiveWrapper.h, строка 31 · prototype

```
void FOutputDeviceArchiveWrapper::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199945)

<a id="sym-1226521"></a>

## FOutputDeviceConsole::Show

Source/Runtime/Core/Public/Misc/OutputDeviceConsole.h, строка 22 · prototype

```
void FOutputDeviceConsole::Show(bool ShowWindow)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226522"></a>

## FOutputDeviceConsole::IsShown

Source/Runtime/Core/Public/Misc/OutputDeviceConsole.h, строка 29 · prototype

```
bool FOutputDeviceConsole::IsShown()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226523"></a>

## FOutputDeviceConsole::IsAttached

Source/Runtime/Core/Public/Misc/OutputDeviceConsole.h, строка 36 · function

```
bool FOutputDeviceConsole::IsAttached()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1226524"></a>

## FOutputDeviceConsole::SetIniFilename

Source/Runtime/Core/Public/Misc/OutputDeviceConsole.h, строка 46 · function

```
void FOutputDeviceConsole::SetIniFilename(const TCHAR * InFilename)
```

Выполняет присваивание IniFilename из InFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в IniFilename значение InFilename
```

<a id="sym-1226525"></a>

## FOutputDeviceDebug::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 21 · prototype

```
void FOutputDeviceDebug::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199946)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1226526"></a>

## FOutputDeviceDebug::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 23 · prototype

```
void FOutputDeviceDebug::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199947)

<a id="sym-1226527"></a>

## FOutputDeviceDebug::SerializeRecord

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 25 · prototype

```
void FOutputDeviceDebug::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199948)

<a id="sym-1226528"></a>

## FOutputDeviceDebug::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 27 · function

```
bool FOutputDeviceDebug::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-1226529"></a>

## FOutputDeviceDebug::CanBeUsedOnMultipleThreads

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 32 · prototype

```
bool FOutputDeviceDebug::CanBeUsedOnMultipleThreads() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199949)

<a id="sym-1226530"></a>

## FOutputDeviceDebug::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 34 · function

```
bool FOutputDeviceDebug::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-1226531"></a>

## FOutputDeviceDebug::ConditionalTickAsync

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 40 · prototype

```
void FOutputDeviceDebug::ConditionalTickAsync(double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199950)

<a id="sym-1226532"></a>

## FOutputDeviceDebug::TickAsync

Source/Runtime/Core/Public/Misc/OutputDeviceDebug.h, строка 41 · prototype

```
void FOutputDeviceDebug::TickAsync()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199951)

<a id="sym-1226533"></a>

## FOutputDeviceError::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDeviceError.h, строка 12 · function

```
bool FOutputDeviceError::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–15

```
14 Возвращает true
```

<a id="sym-1226534"></a>

## FOutputDeviceError::HandleError

Source/Runtime/Core/Public/Misc/OutputDeviceError.h, строка 17 · prototype

```
void FOutputDeviceError::HandleError()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226535"></a>

## FOutputDeviceError::SetErrorProgramCounter

Source/Runtime/Core/Public/Misc/OutputDeviceError.h, строка 20 · function

```
void FOutputDeviceError::SetErrorProgramCounter(void * InProgramCounter)
```

Выполняет присваивание ProgramCounter из InProgramCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в ProgramCounter значение InProgramCounter
```

<a id="sym-1226536"></a>

## FOutputDeviceError::GetErrorProgramCounter

Source/Runtime/Core/Public/Misc/OutputDeviceError.h, строка 26 · function

```
void * FOutputDeviceError::GetErrorProgramCounter() const
```

AST · строки 26–29

```
28 Возвращает ProgramCounter
```

<a id="sym-1226537"></a>

## FAsyncWriter::FlushArchiveAndResetTimer

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 58 · prototype

```
void FAsyncWriter::FlushArchiveAndResetTimer()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199953)

Комментарий исходника

```
[WRITER THREAD] Flushes the archive and reset the flush timer.
```

<a id="sym-1226538"></a>

## FAsyncWriter::SerializeBufferToArchive

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 61 · prototype

```
void FAsyncWriter::SerializeBufferToArchive()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199954)

Комментарий исходника

```
[WRITER THREAD] Serialize the contents of the ring buffer to disk
```

<a id="sym-1226539"></a>

## FAsyncWriter::FlushBuffer

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 64 · prototype

```
void FAsyncWriter::FlushBuffer()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199955)

Комментарий исходника

```
[CLIENT THREAD] Flush the memory buffer (doesn't force the archive to flush). Can only be used from inside of BufferPosCritical lock.
```

<a id="sym-1226540"></a>

## FAsyncWriter::FAsyncWriter

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 74 · prototype

```
FAsyncWriter::FAsyncWriter(FArchive & InAr,FAsyncWriter::EThreadNameOption NameOption=FAsyncWriter::EThreadNameOption::FileName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199956)

<a id="sym-1226541"></a>

## FAsyncWriter::~FAsyncWriter

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 76 · prototype

```
FAsyncWriter::~FAsyncWriter()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199957)

<a id="sym-1226542"></a>

## FAsyncWriter::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 79 · prototype

```
void FAsyncWriter::Serialize(void * InData,int64 Length)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199958)

Комментарий исходника

```
[CLIENT THREAD] Serialize data to buffer that will later be saved to disk by the async thread
```

<a id="sym-1226543"></a>

## FAsyncWriter::Flush

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 82 · prototype

```
void FAsyncWriter::Flush()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199959)

Комментарий исходника

```
Flush all buffers to disk
```

<a id="sym-1226544"></a>

## FAsyncWriter::Init

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 85 · prototype

```
bool FAsyncWriter::Init()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199960)

Комментарий исходника

```
~ Begin FRunnable Interface.
```

<a id="sym-1226545"></a>

## FAsyncWriter::Run

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 86 · prototype

```
uint32 FAsyncWriter::Run()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199961)

<a id="sym-1226546"></a>

## FAsyncWriter::Stop

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 87 · prototype

```
void FAsyncWriter::Stop()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199962)

<a id="sym-1226547"></a>

## FAsyncWriter::GetSingleThreadInterface

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 88 · function

```
FSingleThreadRunnable * FAsyncWriter::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 88–88

```
88 Возвращает this
```

<a id="sym-1226548"></a>

## FAsyncWriter::Tick

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 94 · prototype

```
void FAsyncWriter::Tick()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199963)

Комментарий исходника

```
[CLIENT THREAD] A substitute for Run() for when threading is disabled.
```

<a id="sym-1226549"></a>

## FOutputDeviceFile::FOutputDeviceFile

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 121 · prototype

```
FOutputDeviceFile::FOutputDeviceFile(const TCHAR * InFilename=nullptr,bool bDisableBackup=false,bool bAppendIfExists=false,bool bCreateWriterLazily=true,TFunction<void (const TCHAR *)> FileOpenedCallback=TFunction<void (const TCHAR *)> ())
```

[Разбор связанной реализации](symbols-1200.md#sym-1199964)

Комментарий исходника

```
Constructor, initializing member variables.

@param InFilename	Filename to use, can be nullptr. If null, a file name will be automatically generated. If a filename is specified but cannot be opened
                  because it is already open/used by another process, the implementation will try to generate a new name automatically, until the a file
                  is created or the number of trials exhausted (32). 
@param bDisableBackup If true, existing files will not be backed up
@param bCreateWriterLazily If true, delay the creation of the file until something needs to be written, otherwise, open it immediatedly.
@param FileOpenedCallback If bound, invoked when the output file is successfully opened, passing the actual filename.
```

<a id="sym-1226550"></a>

## FOutputDeviceFile::~FOutputDeviceFile

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 127 · prototype

```
FOutputDeviceFile::~FOutputDeviceFile()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199965)

Комментарий исходника

```
Destructor to perform teardown
```

<a id="sym-1226551"></a>

## FOutputDeviceFile::SetFilename

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 130 · prototype

```
void FOutputDeviceFile::SetFilename(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199966)

Комментарий исходника

```
Sets the filename that the output device writes to.  If the output device was already writing to a file, closes that file.
```

<a id="sym-1226552"></a>

## FOutputDeviceFile::TearDown

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 138 · prototype

```
void FOutputDeviceFile::TearDown()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199967)

Комментарий исходника

```
Closes output device and cleans up. This can't happen in the destructor
as we have to call "delete" which cannot be done for static/ global
objects.
```

<a id="sym-1226553"></a>

## FOutputDeviceFile::Flush

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 144 · prototype

```
void FOutputDeviceFile::Flush()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199968)

Комментарий исходника

```
Flush the write cache so the file isn't truncated in case we crash right
after calling this function.
```

<a id="sym-1226554"></a>

## FOutputDeviceFile::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 146 · prototype

```
void FOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199974)

<a id="sym-1226555"></a>

## FOutputDeviceFile::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 147 · prototype

```
void FOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199975)

<a id="sym-1226556"></a>

## FOutputDeviceFile::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 148 · function

```
bool FOutputDeviceFile::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–151

```
150 Возвращает true
```

<a id="sym-1226557"></a>

## FOutputDeviceFile::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 152 · function

```
bool FOutputDeviceFile::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–155

```
154 Возвращает true
```

<a id="sym-1226558"></a>

## FOutputDeviceFile::CreateBackupCopy

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 159 · prototype

```
void FOutputDeviceFile::CreateBackupCopy(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199969)

Комментарий исходника

```
Creates a backup copy of a log file if it already exists
```

<a id="sym-1226559"></a>

## FOutputDeviceFile::IsBackupCopy

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 162 · prototype

```
bool FOutputDeviceFile::IsBackupCopy(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199970)

Комментарий исходника

```
Checks if the filename represents a backup copy of a log file
```

<a id="sym-1226560"></a>

## FOutputDeviceFile::IncludeCategory

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 165 · prototype

```
void FOutputDeviceFile::IncludeCategory(const class FName & InCategoryName)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199977)

Комментарий исходника

```
Add a category name to our inclusion filter. As soon as one inclusion exists, all others will be ignored
```

<a id="sym-1226561"></a>

## FOutputDeviceFile::GetFilename

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 168 · function

```
const TCHAR * FOutputDeviceFile::GetFilename() const
```

AST · строки 168–168

```
168 Возвращает Filename
```

<a id="sym-1226562"></a>

## FOutputDeviceFile::IsOpened

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 170 · prototype

```
bool FOutputDeviceFile::IsOpened() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199972)

<a id="sym-1226563"></a>

## FOutputDeviceFile::WriteRaw

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 194 · prototype

```
void FOutputDeviceFile::WriteRaw(const TCHAR * C)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199976)

<a id="sym-1226564"></a>

## FOutputDeviceFile::CreateWriter

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 197 · prototype

```
bool FOutputDeviceFile::CreateWriter(uint32 MaxAttempts=32)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199973)

Комментарий исходника

```
Creates the async writer and its archive. Returns true if successful.
```

<a id="sym-1226565"></a>

## FOutputDeviceFile::WriteByteOrderMarkToArchive

Source/Runtime/Core/Public/Misc/OutputDeviceFile.h, строка 199 · prototype

```
void FOutputDeviceFile::WriteByteOrderMarkToArchive(EByteOrderMark ByteOrderMark)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199971)

<a id="sym-1226566"></a>

## FOutputDeviceHelper::AppendFormatLogLine

Source/Runtime/Core/Public/Misc/OutputDeviceHelper.h, строка 18 · prototype

```
void FOutputDeviceHelper::AppendFormatLogLine(FWideStringBuilderBase & Output,ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * Message=nullptr,ELogTimes::Type LogTime=ELogTimes::None,double Time=-1.0,int32 * OutCategoryIndex=nullptr)
```

Употребления имени в той же области · [строка 121](symbols-1200.md#sym-1199609) · [строка 135](symbols-1200.md#sym-1199610) · [строка 56](symbols-1200.md#sym-1199946) · [строка 130](symbols-1200.md#sym-1199948)

Комментарий исходника

```
Append a formatted log line to the string builder.
```

<a id="sym-1226567"></a>

## FOutputDeviceHelper::AppendFormatLogLine

Source/Runtime/Core/Public/Misc/OutputDeviceHelper.h, строка 19 · prototype

```
void FOutputDeviceHelper::AppendFormatLogLine(FUtf8StringBuilderBase & Output,ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * Message=nullptr,ELogTimes::Type LogTime=ELogTimes::None,double Time=-1.0,int32 * OutCategoryIndex=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-1200.md#sym-1199609) · [строка 135](symbols-1200.md#sym-1199610) · [строка 56](symbols-1200.md#sym-1199946) · [строка 130](symbols-1200.md#sym-1199948)

<a id="sym-1226568"></a>

## FOutputDeviceHelper::FormatLogLine

Source/Runtime/Core/Public/Misc/OutputDeviceHelper.h, строка 31 · prototype

```
FString FOutputDeviceHelper::FormatLogLine(ELogVerbosity::Type Verbosity,const FName & Category,const TCHAR * Message=nullptr,ELogTimes::Type LogTime=ELogTimes::None,double Time=-1.0,int32 * OutCategoryIndex=nullptr)
```

Комментарий исходника

```
Formats a log line with date, time, category and verbosity prefix
@param Verbosity Message verbosity
@param Category Message category
@param Message Optional message text. If nullptr, only the date/time/category/verbosity prefix will be returned
@param LogTime Time format
@param Time Time in seconds
@param OutCategoryIndex (if non-null) The index of the category within the return string is written here, or INDEX_NONE if the category is suppressed
@returns Formatted log line
```

<a id="sym-1226569"></a>

## FOutputDeviceHelper::FormatCastAndSerializeLine

Source/Runtime/Core/Public/Misc/OutputDeviceHelper.h, строка 43 · prototype

```
void FOutputDeviceHelper::FormatCastAndSerializeLine(FArchive & Output,const TCHAR * Message,ELogVerbosity::Type Verbosity,const FName & Category,double Time,bool bSuppressEventTag,bool bAutoEmitLineTerminator)
```

Комментарий исходника

```
Formats, casts to ANSI char and serializes a message to archive. Optimized for small number of allocations and Serialize calls
@param Output Output archive 
@param Message Log message
@param Verbosity Message verbosity
@param Category Message category
@param Time Message time
@param bSuppressEventTag True if the message date/time prefix should be suppressed
@param bAutoEmitLineTerminator True if the message should be automatically appended with a line terminator
```

<a id="sym-1226570"></a>

## FOutputDeviceMemory::FOutputDeviceMemory

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 25 · prototype

```
FOutputDeviceMemory::FOutputDeviceMemory(int32 InPreserveSize=256* 1024,int32 InBufferSize=2048* 1024,bool bInSuppressEventTag=false)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199982)

Комментарий исходника

```
Constructor, initializing member variables.

@param InPreserveSize	Bytes of the rung buffer not to overwrite (startup info etc)
@param InBufferSize		Maximum size of the memory ring buffer
```

<a id="sym-1226571"></a>

## FOutputDeviceMemory::~FOutputDeviceMemory

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 27 · prototype

```
FOutputDeviceMemory::~FOutputDeviceMemory()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199983)

<a id="sym-1226572"></a>

## FOutputDeviceMemory::Dump

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 30 · prototype

```
void FOutputDeviceMemory::Dump(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199989)

Комментарий исходника

```
Dumps the contents of the buffer to an archive
```

<a id="sym-1226573"></a>

## FOutputDeviceMemory::DeserializeToBuffer

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 32 · prototype

```
bool FOutputDeviceMemory::DeserializeToBuffer(TArrayView<ANSICHAR> OutBuffer,int32 InOffsetInBytes=0) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199990)

Комментарий исходника

```
Deserialize the contents to a buffer
```

<a id="sym-1226574"></a>

## FOutputDeviceMemory::TearDown

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 40 · prototype

```
void FOutputDeviceMemory::TearDown()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199984)

Комментарий исходника

```
Closes output device and cleans up. This can't happen in the destructor
as we have to call "delete" which cannot be done for static/ global
objects.
```

<a id="sym-1226575"></a>

## FOutputDeviceMemory::Flush

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 46 · prototype

```
void FOutputDeviceMemory::Flush()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199985)

Комментарий исходника

```
Flush the write cache so the file isn't truncated in case we crash right
after calling this function.
```

<a id="sym-1226576"></a>

## FOutputDeviceMemory::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 48 · prototype

```
void FOutputDeviceMemory::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199986)

<a id="sym-1226577"></a>

## FOutputDeviceMemory::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 49 · prototype

```
void FOutputDeviceMemory::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199987)

<a id="sym-1226578"></a>

## FOutputDeviceMemory::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 50 · function

```
bool FOutputDeviceMemory::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-1226579"></a>

## FOutputDeviceMemory::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 54 · function

```
bool FOutputDeviceMemory::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-1226580"></a>

## FOutputDeviceMemory::IsMemoryOnly

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 58 · function

```
bool FOutputDeviceMemory::IsMemoryOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1226581"></a>

## FOutputDeviceMemory::SerializeToBuffer

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 67 · prototype

```
void FOutputDeviceMemory::SerializeToBuffer(ANSICHAR * Data,int32 Length)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199988)

Комментарий исходника

```
Serialize cast data to the actual memory buffer
```

<a id="sym-1226582"></a>

## FOutputDeviceMemory::FOutputDeviceMemoryProxyArchive::FOutputDeviceMemoryProxyArchive

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 74 · function

```
FOutputDeviceMemory::FOutputDeviceMemoryProxyArchive::FOutputDeviceMemoryProxyArchive(FOutputDeviceMemory & InOutputDevice)
```

AST · строки 74–76

```
75 Инициализирует — : OutputDevice(InOutputDevice)
76 Пустое тело функции.
```

<a id="sym-1226583"></a>

## FOutputDeviceMemory::FOutputDeviceMemoryProxyArchive::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceMemory.h, строка 77 · function

```
void FOutputDeviceMemory::FOutputDeviceMemoryProxyArchive::Serialize(void * V,int64 Length)
```

AST · строки 77–80

```
79 Вызывает OutputDevice.SerializeToBuffer((ANSICHAR*)V, Length / sizeof(ANSICHAR))
```

<a id="sym-1226584"></a>

## FOutputDeviceNull::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceNull.h, строка 19 · prototype

```
void FOutputDeviceNull::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199991)

Комментарий исходника

```
NULL implementation of Serialize.

@param	Data	unused
@param	Event	unused
```

<a id="sym-1226585"></a>

## FBufferedLine::FBufferedLine

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 32 · prototype

```
FBufferedLine::FBufferedLine(const TCHAR * InData,const FName & InCategory,ELogVerbosity::Type InVerbosity,const double InTime=-1)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199992)

<a id="sym-1226586"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 48 · prototype

```
ENUM_CLASS_FLAGS(EOutputDeviceRedirectorFlushOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226587"></a>

## FOutputDeviceRedirector::FOutputDeviceRedirector

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 57 · prototype

```
FOutputDeviceRedirector::FOutputDeviceRedirector()
```

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1226588"></a>

## FOutputDeviceRedirector::~FOutputDeviceRedirector

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 60 · prototype

```
FOutputDeviceRedirector::~FOutputDeviceRedirector()
```

Комментарий исходника

```
Destructor *
```

<a id="sym-1226589"></a>

## FOutputDeviceRedirector::Get

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 63 · prototype

```
FOutputDeviceRedirector * FOutputDeviceRedirector::Get()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200061)

Комментарий исходника

```
Get the GLog singleton.
```

<a id="sym-1226590"></a>

## FOutputDeviceRedirector::AddOutputDevice

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 70 · prototype

```
void FOutputDeviceRedirector::AddOutputDevice(FOutputDevice * OutputDevice)
```

Комментарий исходника

```
Adds an output device to the chain of redirections.

@param OutputDevice   Output device to add.
```

<a id="sym-1226591"></a>

## FOutputDeviceRedirector::RemoveOutputDevice

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 77 · prototype

```
void FOutputDeviceRedirector::RemoveOutputDevice(FOutputDevice * OutputDevice)
```

Комментарий исходника

```
Removes an output device from the chain of redirections.

@param OutputDevice   Output device to remove.
```

<a id="sym-1226592"></a>

## FOutputDeviceRedirector::IsRedirectingTo

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 85 · prototype

```
bool FOutputDeviceRedirector::IsRedirectingTo(FOutputDevice * OutputDevice)
```

Комментарий исходника

```
Returns whether an output device is in the list of redirections.

@param OutputDevice   Output device to check the list against.
@return true if messages are currently redirected to the the passed in output device, false otherwise.
```

<a id="sym-1226593"></a>

## FOutputDeviceRedirector::FlushThreadedLogs

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 88 · prototype

```
void FOutputDeviceRedirector::FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions Options=EOutputDeviceRedirectorFlushOptions::None)
```

Комментарий исходника

```
Flushes lines buffered by secondary threads.
```

<a id="sym-1226594"></a>

## FOutputDeviceRedirector::SerializeBacklog

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 95 · prototype

```
void FOutputDeviceRedirector::SerializeBacklog(FOutputDevice * OutputDevice)
```

Комментарий исходника

```
Serializes the current backlog to the specified output device.
@param OutputDevice   Output device that will receive the current backlog.
```

<a id="sym-1226595"></a>

## FOutputDeviceRedirector::EnableBacklog

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 103 · prototype

```
bool FOutputDeviceRedirector::EnableBacklog(bool bEnable)
```

Комментарий исходника

```
Enables or disables the backlog.

@param bEnable   Starts saving a backlog if true, disables and discards any backlog if false.
@return true if the backlog was previously enabled or false if it was not.
```

<a id="sym-1226596"></a>

## FOutputDeviceRedirector::SetCurrentThreadAsPrimaryThread

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 112 · prototype

```
void FOutputDeviceRedirector::SetCurrentThreadAsPrimaryThread()
```

Комментарий исходника

```
Sets the current thread to be the thread that redirects logs to buffered output devices.

The current thread can redirect to buffered output devices without buffering, and becomes
responsible for flushing buffered logs from secondary threads. Logs from secondary threads
will not be redirected unless the current thread periodically flushes threaded logs.
```

<a id="sym-1226597"></a>

## FOutputDeviceRedirector::TryStartDedicatedPrimaryThread

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 121 · prototype

```
bool FOutputDeviceRedirector::TryStartDedicatedPrimaryThread()
```

Комментарий исходника

```
Starts a dedicated primary thread that redirects logs to buffered output devices.

A thread will not be started for certain configurations or platforms, or when threading is disabled.

@return true if a dedicated primary logging thread is running, false otherwise.
```

<a id="sym-1226598"></a>

## FOutputDeviceRedirector::SerializeRecord

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 128 · prototype

```
void FOutputDeviceRedirector::SerializeRecord(const UE::FLogRecord & Record)
```

Комментарий исходника

```
Serializes the log record via all current output devices.

All pointers in the record must remain valid until completion of a fence created after this call.
```

<a id="sym-1226599"></a>

## FOutputDeviceRedirector::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 136 · prototype

```
void FOutputDeviceRedirector::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category,const double Time)
```

Комментарий исходника

```
Serializes the passed in data via all current output devices.

@param Data   Text to log.
@param Event  Event name used for suppression purposes.
```

<a id="sym-1226600"></a>

## FOutputDeviceRedirector::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 144 · prototype

```
void FOutputDeviceRedirector::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200072)

Комментарий исходника

```
Serializes the passed in data via all current output devices.

@param Data   Text to log.
@param Event  Event name used for suppression purposes.
```

<a id="sym-1226601"></a>

## FOutputDeviceRedirector::RedirectLog

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 147 · prototype

```
void FOutputDeviceRedirector::RedirectLog(const FName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Data)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200073)

Комментарий исходника

```
Same as Serialize().
```

<a id="sym-1226602"></a>

## FOutputDeviceRedirector::RedirectLog

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 148 · prototype

```
void FOutputDeviceRedirector::RedirectLog(const FLazyName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Data)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200074)

<a id="sym-1226603"></a>

## FOutputDeviceRedirector::CreateFence

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 155 · prototype

```
FOutputDeviceFence FOutputDeviceRedirector::CreateFence()
```

Комментарий исходника

```
Creates a fence that tracks the status of async operations started prior to creation of the fence.

The fence is considered complete when every log prior to the fence has been broadcast to every output device.
```

<a id="sym-1226604"></a>

## FOutputDeviceRedirector::Flush

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 158 · prototype

```
void FOutputDeviceRedirector::Flush()
```

Комментарий исходника

```
Passes on the flush request to all current output devices.
```

<a id="sym-1226605"></a>

## FOutputDeviceRedirector::Panic

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 169 · prototype

```
void FOutputDeviceRedirector::Panic()
```

Комментарий исходника

```
Attempts to set the calling thread as the panic thread and enable panic mode.

Only one thread can be the panic thread. Subsequent calls from other threads are ignored.
Only redirects logs to panic-safe output devices from this point forward.
Makes the calling thread the primary log thread as well.
Flushes buffered logs to panic-safe output devices.
Flushes panic-safe output devices.
```

<a id="sym-1226606"></a>

## FOutputDeviceRedirector::TearDown

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 176 · prototype

```
void FOutputDeviceRedirector::TearDown()
```

Комментарий исходника

```
Closes output device and cleans up.

This can't happen in the destructor as we might have to call "delete" which cannot be done for static/global objects.
```

<a id="sym-1226607"></a>

## FOutputDeviceRedirector::IsBacklogEnabled

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 180 · prototype

```
bool FOutputDeviceRedirector::IsBacklogEnabled() const
```

Комментарий исходника

```
Determine if the backlog is enabled.
```

<a id="sym-1226608"></a>

## FOutputDeviceRedirector::HasBacklogForCrash

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 183 · prototype

```
UE_INTERNAL bool FOutputDeviceRedirector::HasBacklogForCrash() const
```

Комментарий исходника

```
Internal. Used for crash reporting.
```

<a id="sym-1226609"></a>

## FOutputDeviceRedirector::SerializeBacklogForCrash

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 185 · prototype

```
UE_INTERNAL void FOutputDeviceRedirector::SerializeBacklogForCrash(TNotNull<FOutputDevice * > OutputDevice) const
```

Комментарий исходника

```
Internal. Used for crash reporting.
```

<a id="sym-1226610"></a>

## FOutputDeviceFence::Wait

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 195 · prototype

```
void FOutputDeviceFence::Wait() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200083)

<a id="sym-1226611"></a>

## FOutputDeviceFence::Poll

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 196 · prototype

```
bool FOutputDeviceFence::Poll() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200084)

<a id="sym-1226612"></a>

## FOutputDeviceFence::FOutputDeviceFence

Source/Runtime/Core/Public/Misc/OutputDeviceRedirector.h, строка 199 · prototype

```
FOutputDeviceFence::FOutputDeviceFence()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226613"></a>

## FOutputDeviceStdOutput::FOutputDeviceStdOutput

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 12 · prototype

```
FOutputDeviceStdOutput::FOutputDeviceStdOutput()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200096)

<a id="sym-1226614"></a>

## FOutputDeviceStdOutput::CanBeUsedOnAnyThread

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 14 · function

```
bool FOutputDeviceStdOutput::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-1226615"></a>

## FOutputDeviceStdOutput::CanBeUsedOnPanicThread

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 15 · function

```
bool FOutputDeviceStdOutput::CanBeUsedOnPanicThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-1226616"></a>

## FOutputDeviceStdOutput::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 17 · function

```
void FOutputDeviceStdOutput::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами V, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Serialize(V, Verbosity, Category, -1.0)
```

<a id="sym-1226617"></a>

## FOutputDeviceStdOutput::Serialize

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 22 · prototype

```
void FOutputDeviceStdOutput::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200097)

<a id="sym-1226618"></a>

## FOutputDeviceStdOutput::SerializeRecord

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 23 · prototype

```
void FOutputDeviceStdOutput::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200098)

<a id="sym-1226619"></a>

## FOutputDeviceStdOutput::SerializeAsText

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 26 · prototype

```
void FOutputDeviceStdOutput::SerializeAsText(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226620"></a>

## FOutputDeviceStdOutput::SerializeRecordAsText

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 27 · prototype

```
void FOutputDeviceStdOutput::SerializeRecordAsText(const UE::FLogRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226621"></a>

## FOutputDeviceStdOutput::SerializeAsJson

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 29 · prototype

```
void FOutputDeviceStdOutput::SerializeAsJson(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226622"></a>

## FOutputDeviceStdOutput::SerializeRecordAsJson

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 30 · prototype

```
void FOutputDeviceStdOutput::SerializeRecordAsJson(const UE::FLogRecord & Record)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226623"></a>

## FOutputDeviceStdOutput::WriteAsJson

Source/Runtime/Core/Public/Misc/OutputDeviceStdOut.h, строка 32 · prototype

```
void FOutputDeviceStdOutput::WriteAsJson(const FCbWriter & Writer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 281](symbols-1201.md#sym-1200101) · [строка 323](symbols-1201.md#sym-1200102)

<a id="sym-1226624"></a>

## FParse::Command

Source/Runtime/Core/Public/Misc/Parse.h, строка 28 · prototype

```
bool FParse::Command(const TCHAR ** Stream,const TCHAR * Match,bool bParseMightTriggerExecution=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200136)

Комментарий исходника

```
Sees if Stream starts with the named command.  If it does,
skips through the command and blanks past it.  Returns true of match.
@param bParseMightTriggerExecution true: Caller guarantees this is only part of parsing and no execution happens without further parsing (good for "DumpConsoleCommands").
```

<a id="sym-1226625"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 30 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FName & Name,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200125)

Комментарий исходника

```
Parses a name.
```

<a id="sym-1226626"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 32 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint32 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200126)

Комментарий исходника

```
Parses a uint32.
```

<a id="sym-1226627"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 34 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,struct FGuid & Guid,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200135)

Комментарий исходника

```
Parses a globally unique identifier.
```

<a id="sym-1226628"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 46 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,TCHAR * Value,int32 MaxLen,bool bShouldStopOnSeparator=true,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200114)

Комментарий исходника

```
Parses a string from a text string. 
@param Stream, the string you want to extract the value from.
@param Match, the identifier for the value in the stream.
@param Value, the destination to the value to be extracted to.
@param MaxLen, the maximum size eof the string that can be extracted.
@param bShouldStopOnSeparator, (default = true) If this is true, and the value doesn't start with a '"'
then it may be truncated to ',' or ')' in addition to whitespace.
@param OptStreamGotTo, (default = nullptr) If this is not null, then its dereference is set to the address
of the end of the value within Stream. This permits consuming of stream in a loop where Match may
occur multiple times.
```

<a id="sym-1226629"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 48 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint8 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200127)

Комментарий исходника

```
Parses a byte.
```

<a id="sym-1226630"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 50 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int8 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200128)

Комментарий исходника

```
Parses a signed byte.
```

<a id="sym-1226631"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 52 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint16 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200129)

Комментарий исходника

```
Parses a uint16.
```

<a id="sym-1226632"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 54 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int16 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200130)

Комментарий исходника

```
Parses a signed word.
```

<a id="sym-1226633"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 56 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,float & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200131)

Комментарий исходника

```
Parses a floating-point value.
```

<a id="sym-1226634"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 58 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,double & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200132)

Комментарий исходника

```
Parses a double precision floating-point value.
```

<a id="sym-1226635"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 60 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int32 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200133)

Комментарий исходника

```
Parses a signed double word.
```

<a id="sym-1226636"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 71 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FString & Value,bool bShouldStopOnSeparator=true,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200116)

Комментарий исходника

```
Parses a string. 
@param Stream, the string you want to extract the value from.
@param Match, the identifier for the value in the stream.
@param Value, the destination to the value to be extracted to.
@param bShouldStopOnSeparator, (default = true) If this is true, and the value doesn't start with a '"'
then it may be truncated to ',' or ')' in addition to whitespace.
@param OptStreamGotTo, (default = nullptr) If this is not null, then its dereference is set to the address
of the end of the value within Stream. This permits consuming of stream in a loop where Match may
occur multiple times.
```

<a id="sym-1226637"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 79 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,FText & Value,const TCHAR * Namespace=NULL)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200122)

Комментарий исходника

```
Parses an FText. Doesn't support OptStreamGotTo like the other Value versions due to FText parsing
not returning the end of the text
@param Stream, the string you want to extract the value from.
@param Match, the identifier for the value in the stream.
@param Value, the destination FText value to be extracted to.
@param Namespace, an optional namespace to use when parsing texts that use LOCTEXT (default is an empty namespace).
```

<a id="sym-1226638"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 81 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,uint64 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200123)

Комментарий исходника

```
Parses a quadword.
```

<a id="sym-1226639"></a>

## FParse::Value

Source/Runtime/Core/Public/Misc/Parse.h, строка 83 · prototype

```
bool FParse::Value(const TCHAR * Stream,const TCHAR * Match,int64 & Value,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200124)

Комментарий исходника

```
Parses a signed quadword.
```

<a id="sym-1226640"></a>

## FParse::Bool

Source/Runtime/Core/Public/Misc/Parse.h, строка 85 · prototype

```
bool FParse::Bool(const TCHAR * Stream,const TCHAR * Match,bool & OnOff,const TCHAR ** OptStreamGotTo=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200134)

Комментарий исходника

```
Parses a boolean value.
```

<a id="sym-1226641"></a>

## FParse::Line

Source/Runtime/Core/Public/Misc/Parse.h, строка 87 · prototype

```
bool FParse::Line(const TCHAR ** Stream,TCHAR * Result,int32 MaxLen,bool Exact=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200143)

Комментарий исходника

```
Get a line of Stream (everything up to, but not including, CR/LF. Returns 0 if ok, nonzero if at end of stream and returned 0-length string.
```

<a id="sym-1226642"></a>

## FParse::Line

Source/Runtime/Core/Public/Misc/Parse.h, строка 89 · prototype

```
bool FParse::Line(const TCHAR ** Stream,FString & Result,bool Exact=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200144)

Комментарий исходника

```
Get a line of Stream (everything up to, but not including, CR/LF. Returns 0 if ok, nonzero if at end of stream and returned 0-length string.
```

<a id="sym-1226643"></a>

## FParse::Line

Source/Runtime/Core/Public/Misc/Parse.h, строка 91 · prototype

```
bool FParse::Line(const TCHAR ** Stream,FStringView & Result,bool Exact=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200145)

Комментарий исходника

```
Get a line of Stream (everything up to, but not including, CR/LF. Returns 0 if ok, nonzero if at end of stream and returned 0-length string.
```

<a id="sym-1226644"></a>

## FParse::LineExtended

Source/Runtime/Core/Public/Misc/Parse.h, строка 114 · prototype

```
bool FParse::LineExtended(const TCHAR ** Stream,FString & Result,int32 & LinesConsumed,ELineExtendedFlags Flags=ELineExtendedFlags::Standard)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200149)

<a id="sym-1226645"></a>

## FParse::LineExtended

Source/Runtime/Core/Public/Misc/Parse.h, строка 115 · prototype

```
bool FParse::LineExtended(const TCHAR ** Stream,FStringBuilderBase & Result,int32 & LinesConsumed,ELineExtendedFlags Flags=ELineExtendedFlags::Standard)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200150)

<a id="sym-1226646"></a>

## FParse::Token

Source/Runtime/Core/Public/Misc/Parse.h, строка 117 · prototype

```
bool FParse::Token(const TCHAR * & Str,TCHAR * Result,int32 MaxLen,bool bUseEscape,const TCHAR SingleCharacterDelimiter=TEXT ('\0'))
```

[Разбор связанной реализации](symbols-1201.md#sym-1200139)

Комментарий исходника

```
Grabs the next space-delimited (unless SingleCharacterDelimiter is provided) string from the input stream. If quoted, gets entire quoted string.
```

<a id="sym-1226647"></a>

## FParse::Token

Source/Runtime/Core/Public/Misc/Parse.h, строка 119 · prototype

```
bool FParse::Token(const TCHAR * & Str,FString & Arg,bool bUseEscape,const TCHAR SingleCharacterDelimiter=TEXT ('\0'))
```

[Разбор связанной реализации](symbols-1201.md#sym-1200140)

Комментарий исходника

```
Grabs the next space-delimited (unless SingleCharacterDelimiter is provided) string from the input stream. If quoted, gets entire quoted string.
```

<a id="sym-1226648"></a>

## FParse::AlnumToken

Source/Runtime/Core/Public/Misc/Parse.h, строка 121 · prototype

```
bool FParse::AlnumToken(const TCHAR * & Str,FString & Arg)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200142)

Комментарий исходника

```
Grabs the next alpha-numeric space-delimited token from the input stream.
```

<a id="sym-1226649"></a>

## FParse::Token

Source/Runtime/Core/Public/Misc/Parse.h, строка 123 · prototype

```
FString FParse::Token(const TCHAR * & Str,bool UseEscape)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200141)

Комментарий исходника

```
Grabs the next space-delimited string from the input stream. If quoted, gets entire quoted string.
```

<a id="sym-1226650"></a>

## FParse::Next

Source/Runtime/Core/Public/Misc/Parse.h, строка 125 · prototype

```
void FParse::Next(const TCHAR ** Stream)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200137)

Комментарий исходника

```
Get next command.  Skips past comments and cr's.
```

<a id="sym-1226651"></a>

## FParse::Param

Source/Runtime/Core/Public/Misc/Parse.h, строка 127 · prototype

```
bool FParse::Param(const TCHAR * Stream,const TCHAR * Param)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200115)

Комментарий исходника

```
Checks if a command-line parameter exists in the stream.
```

<a id="sym-1226652"></a>

## FParse::Text

Source/Runtime/Core/Public/Misc/Parse.h, строка 129 · prototype

```
bool FParse::Text(const TCHAR * Stream,FText & Value,const TCHAR * Namespace=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200121)

Комментарий исходника

```
Parse an Text token.
```

<a id="sym-1226653"></a>

## FParse::QuotedString

Source/Runtime/Core/Public/Misc/Parse.h, строка 131 · prototype

```
bool FParse::QuotedString(const TCHAR * Stream,FString & Value,int32 * OutNumCharsRead=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200119)

Комментарий исходника

```
Parse a quoted string token.
```

<a id="sym-1226654"></a>

## FParse::QuotedString

Source/Runtime/Core/Public/Misc/Parse.h, строка 132 · prototype

```
bool FParse::QuotedString(const TCHAR * Stream,FStringBuilderBase & Value,int32 * OutNumCharsRead=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200120)

<a id="sym-1226655"></a>

## FParse::Expression

Source/Runtime/Core/Public/Misc/Parse.h, строка 143 · prototype

```
bool FParse::Expression(const TCHAR * & Str,FString & OutExpression,bool bUseEscape,const TCHAR SingleCharacterDelimiter=TEXT ('\0'))
```

[Разбор связанной реализации](symbols-1201.md#sym-1200155)

Комментарий исходника

```
Parse the next space-delimited (or SingleCharacterDelmiter-delimited) expression, using brackets
(), {}, or [] to allow subexpressions to be part of the single expression even if they contain the
delimiter.
The parsed expression can be either an atomic token such as "Value1" in the stream "Value1 Value2 Value3"
or a bracketed expression such as "(Value1.1 Value1.2)" in the stream "(Value1.1 Value1.2) Value2 Value3".
If quotes are encountered, text inside of the quotes is not interpreted (brackets and delimiters are ignored)
and it is included verbatim in the parsed expression.
Trailing delimiters are not consumed, only leading delimiters.
```

<a id="sym-1226656"></a>

## FParse::HexDigit

Source/Runtime/Core/Public/Misc/Parse.h, строка 148 · function

```
int32 FParse::HexDigit(TCHAR c)
```

AST · строки 148–170

```
150 Объявляет — int32 Result = 0;
152 Если (c >= '0' && c <= '9')
154   Записывает в Result значение c - '0'
156 Иначе
156   Если (c >= 'a' && c <= 'f')
158     Записывает в Result значение c + 10 - 'a'
160   Иначе
160     Если (c >= 'A' && c <= 'F')
162       Записывает в Result значение c + 10 - 'A'
164     Иначе
166       Записывает в Result значение 0
169 Возвращает Result
```

<a id="sym-1226657"></a>

## FParse::HexNumber

Source/Runtime/Core/Public/Misc/Parse.h, строка 173 · prototype

```
uint32 FParse::HexNumber(FStringView HexString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200151)

Комментарий исходника

```
Parses a hexadecimal string value.
```

<a id="sym-1226658"></a>

## FParse::HexNumber64

Source/Runtime/Core/Public/Misc/Parse.h, строка 174 · prototype

```
uint64 FParse::HexNumber64(FStringView HexString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200152)

<a id="sym-1226659"></a>

## FParse::SchemeNameFromURI

Source/Runtime/Core/Public/Misc/Parse.h, строка 177 · prototype

```
bool FParse::SchemeNameFromURI(const TCHAR * InURI,FString & OutSchemeName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200153)

Комментарий исходника

```
Parses the scheme name from a URI
```

<a id="sym-1226660"></a>

## FParse::GrammarBasedCLIParse

Source/Runtime/Core/Public/Misc/Parse.h, строка 223 · prototype

```
FGrammarBasedParseResult FParse::GrammarBasedCLIParse(const TCHAR * Stream,TFunctionRef<void (FStringView,FStringView)> OnCommandCallback,EGrammarBasedParseFlags Flags=EGrammarBasedParseFlags::AllowQuotedCommands)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200179)

Комментарий исходника

```
Grammar
	 Line  -> Cmd*
	 Cmd   -> "Cmd*"			-- allowed if EGrammaredParseFlags::AllowQuotedCommands is given
	 	   | Key(=Value)?   -- invokes OnCommandCallback
	 Key   -> (/|(-?-?))Ident
	 Value -> "[^"]*"
	 	   | [^" \t\r\n]+
	 Ident -> [_a-zA-Z][_a-zA-Z0-9.]*

Grammar Key
  Expressions
 
  Operators
   * = 0 or more of a expression
   + = 1 or more of a expression
   ? = 0 or 1 of an expression (IE, its optional)
  [] = set of characters
  () = treat enclosed expressions as 1 for purpose of other operators
```

<a id="sym-1226661"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/Parse.h, строка 226 · prototype

```
ENUM_CLASS_FLAGS(FParse::EGrammarBasedParseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226662"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/Parse.h, строка 227 · prototype

```
ENUM_CLASS_FLAGS(FParse::ELineExtendedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226663"></a>

## ConsoleCommandLibrary_DumpLibrary

Source/Runtime/Core/Public/Misc/Parse.h, строка 235 · prototype

```
bool ConsoleCommandLibrary_DumpLibrary(class UWorld * InWorld,FExec & SubSystem,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200110)

Комментарий исходника

```
Needed for the console command "DumpConsoleCommands". Outputs registered and unregistered console commands to the supplied device.
```

<a id="sym-1226664"></a>

## ConsoleCommandLibrary_DumpLibraryHTML

Source/Runtime/Core/Public/Misc/Parse.h, строка 238 · prototype

```
bool ConsoleCommandLibrary_DumpLibraryHTML(class UWorld * InWorld,FExec & SubSystem,const FString & OutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200112)

Комментарий исходника

```
Needed for the console command "Help". Outputs registered and unregistered console commands and console variables the supplied file path.
```

<a id="sym-1226665"></a>

## UE::Paths::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/PathTypes.h, строка 28 · prototype

```
UE::Paths::ENUM_CLASS_FLAGS(EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226666"></a>

## FPathViews::GetCleanFilename

Source/Runtime/Core/Public/Misc/PathViews.h, строка 28 · prototype

```
FStringView FPathViews::GetCleanFilename(const FStringView & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200226)

Комментарий исходника

```
Returns the portion of the path after the last separator.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> "C.D"
"A/B/C"   -> "C"
"A/B/"    -> ""
"A"       -> "A"

@return The portion of the path after the last separator.
```

<a id="sym-1226667"></a>

## FPathViews::GetBaseFilename

Source/Runtime/Core/Public/Misc/PathViews.h, строка 41 · prototype

```
FStringView FPathViews::GetBaseFilename(const FStringView & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200227)

Комментарий исходника

```
Returns the portion of the path after the last separator and before the last dot.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> "C"
"A/B/C"   -> "C"
"A/B/"    -> ""
"A"       -> "A"

@return The portion of the path after the last separator and before the last dot.
```

<a id="sym-1226668"></a>

## FPathViews::GetBaseFilenameWithPath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 54 · prototype

```
FStringView FPathViews::GetBaseFilenameWithPath(const FStringView & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200228)

Комментарий исходника

```
Returns the portion of the path before the last dot.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> "A/B/C"
"A/B/C"   -> "A/B/C"
"A/B/"    -> "A/B/"
"A"       -> "A"

@return The portion of the path before the last dot.
```

<a id="sym-1226669"></a>

## FPathViews::GetPath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 67 · prototype

```
FStringView FPathViews::GetPath(const FStringView & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200229)

Комментарий исходника

```
Returns the portion of the path before the last separator.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> "A/B"
"A/B/C"   -> "A/B"
"A/B/"    -> "A/B"
"A"       -> ""

@return The portion of the path before the last separator.
```

<a id="sym-1226670"></a>

## FPathViews::GetExtension

Source/Runtime/Core/Public/Misc/PathViews.h, строка 94 · prototype

```
FStringView FPathViews::GetExtension(const FStringView & InPath,UE::Paths::EFlags Flags=UE::Paths::EFlags::None)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200230)

Комментарий исходника

```
Returns the portion of the path after the last dot following the last separator,
optionally including the dot, optionally allowing compound extensions.

Examples: (Using '/' but '\' is valid too.)
"A/B.C.D" -> "D"    (EFlags::IncludeDot == 0, EFlags::AllowCompoundExtension == 0)
          -> ".D"   (EFlags::IncludeDot == 1, EFlags::AllowCompoundExtension == 0)
          -> "C.D"  (EFlags::IncludeDot == 0, EFlags::AllowCompoundExtension == 1)
          -> ".C.D" (EFlags::IncludeDot == 1, EFlags::AllowCompoundExtension == 1)
"A/B/C.D" -> "D" (EFlags::IncludeDot == 0) or ".D" (EFlags::IncludeDot == 1)
"A/B/.D"  -> "D" (EFlags::IncludeDot == 0) or ".D" (EFlags::IncludeDot == 1)
".D"      -> "D" (EFlags::IncludeDot == 0) or ".D" (EFlags::IncludeDot == 1)
"A/B/C"   -> ""
"A.B/C"   -> ""
"A.B/"    -> ""
"A"       -> ""
"A.B/C.D" -> "D" (EFlags::IncludeDot) or ".D" (EFlags::IncludeDot), even if EFlags::AllowCompoundExtension == 1.

Default: Dot is not included, compound extensions are not allowed.
@param Flags
	EFlags::IncludeDot Includes the leading dot in the result.
	EFlags::AllowCompoundExtension Allows compound extensions (.a.b) in the result.

@return The portion of the path after the last dot following the last separator, optionally including the dot.
```

<a id="sym-1226671"></a>

## FPathViews::GetExtension

Source/Runtime/Core/Public/Misc/PathViews.h, строка 97 · prototype

```
FStringView FPathViews::GetExtension(const FStringView & InPath,bool bIncludeDot)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200231)

Комментарий исходника

```
Legacy version of GetExtension that uses a bool to specify bIncludeDot. EFlags::AllowCompoundExtension == 0.
```

<a id="sym-1226672"></a>

## FPathViews::GetPathLeaf

Source/Runtime/Core/Public/Misc/PathViews.h, строка 110 · prototype

```
FStringView FPathViews::GetPathLeaf(const FStringView & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200232)

Комментарий исходника

```
Returns the last non-empty path component.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> "C.D"
"A/B/C"   -> "C"
"A/B/"    -> "B"
"A"       -> "A"

@return The last non-empty path component.
```

<a id="sym-1226673"></a>

## FPathViews::IsPathLeaf

Source/Runtime/Core/Public/Misc/PathViews.h, строка 125 · prototype

```
bool FPathViews::IsPathLeaf(FStringView InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200234)

Комментарий исходника

```
Return whether the given relative or absolute path is a leaf path - has no separators.

Examples: (Using '/' but '\' functions the same way)
A		-> true
A/		-> true
D:/		-> true
/		-> true
//		-> true
A/B		-> false
D:/A		-> false
//A		-> false
```

<a id="sym-1226674"></a>

## FPathViews::IsDriveSpecifierWithoutRoot

Source/Runtime/Core/Public/Misc/PathViews.h, строка 144 · prototype

```
bool FPathViews::IsDriveSpecifierWithoutRoot(FStringView InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200264)

Комментарий исходника

```
Report whether the given path is an invalid path because it has a drive specifier (':') without a following
path separator indicating the root of that drive. In general usage on Windows, drive specifiers without a
following path separator are interpreted to mean the current working directory of the given drive. But that
context is not always applicable and will need to be handled in system-specific ways.
@see SplitVolumeSpecifier for callers who want to followup by modifing the path.

D:		-> true
D:/		-> false
D:root	-> true
D:/root	-> false
//volume -> false
/root    -> false
relpath  -> false

See FPathViewsVolumeSpecifierTest for further edgecases.
```

<a id="sym-1226675"></a>

## FPathViews::IterateComponents

Source/Runtime/Core/Public/Misc/PathViews.h, строка 159 · prototype

```
void FPathViews::IterateComponents(FStringView InPath,TFunctionRef<void (FStringView)> ComponentVisitor)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200235)

Комментарий исходника

```
Splits InPath into individual directory components, and calls ComponentVisitor on each.
Note that this function does not properly handle Windows network paths such as //ShareName/Path and
drive components such as C: (without trailing slash) may not be considered valid paths by some APIs.

Examples:
"A/B.C" -> {"A", "B.C"}
"A/B/C" -> {"A", "B", "C"}
"../../A/B/C.D" -> {"..", "..", "A", "B", "C.D" }
"/A/B/C" -> { "", "A", "B", "C" }
"C:/A/B/C" -> { "C:", "A", "B", "C" }
"//ShareName/Path" -> { "", "", "ShareName", "Path" }
```

<a id="sym-1226676"></a>

## FPathViews::IterateAncestors

Source/Runtime/Core/Public/Misc/PathViews.h, строка 183 · prototype

```
void FPathViews::IterateAncestors(FStringView InPath,TFunctionRef<bool (FStringView)> AncestorVisitor)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200236)

Комментарий исходника

```
Calls AncestorVisitor with the given path and its ancestor paths.
If AncestorVisitor returns false, iteration stops.
If the string begins with a path root as understood by SplitVolumeSpecifier, that will be the last item visited
with the modification that a separator following a drive specifier will be included by this function.

Examples:
"" -> { "" }
"/" -> { "/" }
"A/B.C" -> { "A/B.C", "A" }
"A/B/C" -> { "A/B/C", "A/B", "A" }
"../../A/B/C.D" -> { "../../A/B/C.D", "../../A/B", "../../A", "../..", ".." }
"/A/B" -> { "/A/B", "/A", "/" }
"/A/B/" -> { "/A/B", "/A", "/" }
"C:/A/B" -> { "C:/A/B", "C:/A", "C:/" }
"C:A/B" -> { "C:A/B", "C:A", "C:" }
"\\ShareName/A/B" -> { "\\ShareName/A/B", "\\ShareName/A", "\\ShareName" }

When moving to the next ancestor, extra trailing separators are also removed, e.g.
"/A//B" -> { "/A//B", "/A" }
Note that separators are not removed except at the end of the current path, as with visiting "/A//B" above.
```

<a id="sym-1226677"></a>

## FPathViews::Split

Source/Runtime/Core/Public/Misc/PathViews.h, строка 202 · prototype

```
void FPathViews::Split(const FStringView & InPath,FStringView & OutPath,FStringView & OutName,FStringView & OutExt)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200237)

Комментарий исходника

```
Splits a path into three parts, any of which may be empty: the path, the clean name, and the extension.

Examples: (Using '/' but '\' is valid too.)
"A/B/C.D" -> ("A/B", "C",   "D")
"A/B/C"   -> ("A/B", "C",   "")
"A/B/"    -> ("A/B", "",    "")
"A/B/.D"  -> ("A/B", "",    "D")
"A/B.C.D" -> ("A",   "B.C", "D")
"A"       -> ("",    "A",   "")
"A.D"     -> ("",    "A",   "D")
".D"      -> ("",    "",    "D")

@param OutPath [out] Receives the path portion of the input string, excluding the trailing separator.
@param OutName [out] Receives the name portion of the input string.
@param OutExt  [out] Receives the extension portion of the input string, excluding the dot.
```

<a id="sym-1226678"></a>

## FPathViews::Append

Source/Runtime/Core/Public/Misc/PathViews.h, строка 222 · function

```
void FPathViews::Append(TStringBuilderBase<CharType> & Builder,ArgTypes &&...Args)
```

AST · строки 222–233

```
224 Объявляет — const auto AddSeparator = [&Builder]() -> TStringBuilderBase<CharType>& { if (!(Builder.Len() == 0 || Builder.LastChar() == '/' || Builder.LastChar() == '\\')) { Builder.AppendChar('/'); } return Builder; };
232 Операция — ((AddSeparator() << Args), ...)
```

<a id="sym-1226679"></a>

## FPathViews::Append::__anon8583648a0102

Source/Runtime/Core/Public/Misc/PathViews.h, строка 225 · function

```
TStringBuilderBase<CharType> & FPathViews::Append::__anon8583648a0102()
```

Лямбда AST · строки 225–231

```
224 Захват лямбды — [&Builder]
226 Если (!(Builder.Len() == 0 || Builder.LastChar() == '/' || Builder.LastChar() == '\\'))
228   Вызывает Builder.AppendChar('/')
230 Возвращает Builder
```

<a id="sym-1226680"></a>

## FPathViews::ChangeExtension

Source/Runtime/Core/Public/Misc/PathViews.h, строка 244 · prototype

```
FString FPathViews::ChangeExtension(const FStringView & InPath,const FStringView & InNewExtension)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200238)

Комментарий исходника

```
Replaces the pre-existing file extension of a filename. 

@param InPath A valid file path with a pre-existing extension.
@param InNewExtension The new extension to use (prefixing with a '.' is optional)

@return The new file path complete with the new extension unless InPath is not valid in which
case a copy of InPath will be returned instead.
```

<a id="sym-1226681"></a>

## FPathViews::SetExtension

Source/Runtime/Core/Public/Misc/PathViews.h, строка 254 · prototype

```
FString FPathViews::SetExtension(const FStringView & InPath,const FStringView & InNewExtension)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200239)

Комментарий исходника

```
Sets the file extension of a filename.

@param InPath A file path with or without a pre-existing extension.
@param InNewExtension The new extension to use (prefixing with a '.' is optional)

@return The new file path complete with the new extension.
```

<a id="sym-1226682"></a>

## FPathViews::IsSeparator

Source/Runtime/Core/Public/Misc/PathViews.h, строка 257 · prototype

```
bool FPathViews::IsSeparator(TCHAR c)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200240)

Комментарий исходника

```
Return whether the given character is a path-separator character (/ or \)
```

<a id="sym-1226683"></a>

## FPathViews::Equals

Source/Runtime/Core/Public/Misc/PathViews.h, строка 280 · prototype

```
bool FPathViews::Equals(FStringView A,FStringView B)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200241)

Комментарий исходника

```
Return true if the given paths are the same path (with exceptions noted below).
Case-insensitive
/ is treated as equal to \
Presence or absence of terminating separator (/) is ignored in the comparison.
Directory elements of . and .. are currently not interpreted and are treated as literal characters.
   Callers should not rely on this behavior as it may be corrected in the future.
   callers should instead conform the paths before calling.
Relative paths and absolute paths are not resolved, and relative paths will never equal absolute paths.
   Callers should not rely on this behavior as it may be corrected in the future;
   callers should instead conform the paths before calling.
Examples:
("../A/B.C", "../A/B.C") -> true
("../A/B", "../A/B.C")	-> false
("../A/", "../A/")		-> true
("../A/", "../A")		-> true
("d:/root/Engine/", "d:\root\Engine") -> true
(../../../Engine/Content", "d:/root/Engine/Content") -> false
(d:/root/Engine/..", "d:/root") -> false
(d:/root/Engine/./Content", "d:/root/Engine/Content") -> false
```

<a id="sym-1226684"></a>

## FPathViews::Less

Source/Runtime/Core/Public/Misc/PathViews.h, строка 304 · prototype

```
bool FPathViews::Less(FStringView A,FStringView B)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200242)

Комментарий исходника

```
Return true if the the first path is lexicographically less than the second path (with caveats noted below).
Case-insensitive
/ is treated as equal to \
Presence or absence of terminating separator (/) is ignored in the comparison.
Directory elements of . and .. are currently not interpreted and are treated as literal characters.
   Callers should not rely on this behavior as it may be corrected in the future.
   callers should instead conform the paths before calling.
Relative paths and absolute paths are not resolved, and relative paths will never equal absolute paths.
   Callers should not rely on this behavior as it may be corrected in the future;
   callers should instead conform the paths before calling.
Examples:
("../A/B.C", "../A/B.C") -> false (they are equal)
("../A/B", "../A/B.C")	-> true (a string is greater than any prefix of itself)
("../A/", "../A/")		-> false (they are equal)
("../A/", "../A")		-> false (they are equal)
("../A", "../A/")		-> false (they are equal)
("d:/root/Engine/", "d:\root\Engine") -> false (they are equal)
(../../../Engine/Content", "d:/root/Engine/Content") -> true ('.' is less than 'd')
(d:/root/Engine/..", "d:/root") -> false (A string is greater than any prefix of itself)
(d:/root/Engine/./Content", "d:/root/Engine/Content") -> false
```

<a id="sym-1226685"></a>

## FPathViews::TryMakeChildPathRelativeTo

Source/Runtime/Core/Public/Misc/PathViews.h, строка 330 · prototype

```
bool FPathViews::TryMakeChildPathRelativeTo(FStringView Child,FStringView Parent,FStringView & OutRelPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200243)

Комментарий исходника

```
Check whether Parent is a parent path of Child and report the relative path if so.
Case-insensitive
/ is treated as equal to \
Presence or absence of terminating separator (/) is ignored in the comparison.
Directory elements of . and .. are currently not interpreted and are treated as literal characters.
   Callers should not rely on this behavior as it may be corrected in the future.
   callers should instead conform the paths before calling.
Relative paths and absolute paths are not resolved, and relative paths will never equal absolute paths.
   Callers should not rely on this behavior as it may be corrected in the future;
   callers should instead conform the paths before calling.
Examples:
("../A/B", "../A")	-> (true, "B")
("../A\B", "../A/")	-> (true, "B")
("../A/", "../A")	-> (true, "")
(".././A/", "../A")	-> (false, "")
("../../../Engine", "d:/root/Engine") -> (false, "")

@param Child An absolute path that may be a child path of Parent.
@param Parent An absolute path that may be a parent path of Child.
@param OutRelPath Receives the relative path from Parent to Child, or empty if Parent is not a parent of Child.

@return True if and only if Child is a child path of Parent (or is equal to it).
```

<a id="sym-1226686"></a>

## FPathViews::IsParentPathOf

Source/Runtime/Core/Public/Misc/PathViews.h, строка 355 · prototype

```
bool FPathViews::IsParentPathOf(FStringView Parent,FStringView Child)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200244)

Комментарий исходника

```
Return whether Parent is a parent path of (or is equal to) Child.
Case-insensitive
/ is treated as equal to \
Presence or absence of terminating separator (/) is ignored in the comparison.
Directory elements of . and .. are currently not interpreted and are treated as literal characters.
   Callers should not rely on this behavior as it may be corrected in the future.
   callers should instead conform the paths before calling.
Relative paths and absolute paths are not resolved, and relative paths will never equal absolute paths.
   Callers should not rely on this behavior as it may be corrected in the future;
   callers should instead conform the paths before calling.
Examples:
("../A", "../A/B")	-> true
("../A/", "../A\B")	-> true
("../A", "../A/")	-> true
("../A", ".././A/")	-> false
("d:/root/Engine", "../../../Engine") -> false

@param Parent An absolute path that may be a parent path of Child.
@param Child An absolute path that may be a child path of Parent.

@return True if and only if Child is a child path of Parent (or is equal to it).
```

<a id="sym-1226687"></a>

## FPathViews::IsRelativePath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 361 · prototype

```
bool FPathViews::IsRelativePath(FStringView InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200245)

Комментарий исходника

```
Return whether the given path is a relativepath - does not start with a separator or volume:.
Returns true for empty paths.
```

<a id="sym-1226688"></a>

## FPathViews::HasRedundantTerminatingSeparator

Source/Runtime/Core/Public/Misc/PathViews.h, строка 374 · prototype

```
bool FPathViews::HasRedundantTerminatingSeparator(FStringView A)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200233)

Комментарий исходника

```
Report whether the path has an unneeded trailing slash. 
/root/path	-> false
/root/		-> true
/root//		-> true
/			-> false
//			-> false
///			-> true
d:/			-> false
d://			-> true
```

<a id="sym-1226689"></a>

## FPathViews::ToAbsolutePath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 377 · prototype

```
void FPathViews::ToAbsolutePath(FStringView InPath,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200250)

Комментарий исходника

```
Convert to absolute using process BaseDir(), normalize and append. FPaths::ConvertRelativePathToFull() equivalent.
```

<a id="sym-1226690"></a>

## FPathViews::ToAbsolutePath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 380 · prototype

```
void FPathViews::ToAbsolutePath(FStringView BasePath,FStringView InPath,FStringBuilderBase & OutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200249)

Комментарий исходника

```
Convert to absolute using explicit BasePath, normalize and append. FPaths::ConvertRelativePathToFull() equivalent.
```

<a id="sym-1226691"></a>

## FPathViews::ToAbsolutePathInline

Source/Runtime/Core/Public/Misc/PathViews.h, строка 383 · prototype

```
void FPathViews::ToAbsolutePathInline(FStringBuilderBase & InOutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200248)

Комментарий исходника

```
Convert to absolute using process BaseDir() and normalize inlined. FPaths::ConvertRelativePathToFull() equivalent.
```

<a id="sym-1226692"></a>

## FPathViews::ToAbsolutePathInline

Source/Runtime/Core/Public/Misc/PathViews.h, строка 386 · prototype

```
void FPathViews::ToAbsolutePathInline(FStringView BasePath,FStringBuilderBase & InOutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200247)

Комментарий исходника

```
Convert to absolute using explicit BasePath and normalize inlined. FPaths::ConvertRelativePathToFull() equivalent.
```

<a id="sym-1226693"></a>

## FPathViews::NormalizeFilename

Source/Runtime/Core/Public/Misc/PathViews.h, строка 389 · prototype

```
void FPathViews::NormalizeFilename(FStringBuilderBase & InOutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200251)

Комментарий исходника

```
Convert \\ to / and do platform-specific normalization
```

<a id="sym-1226694"></a>

## FPathViews::NormalizeDirectoryName

Source/Runtime/Core/Public/Misc/PathViews.h, строка 392 · prototype

```
void FPathViews::NormalizeDirectoryName(FStringBuilderBase & InOutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200252)

Комментарий исходника

```
Normalize and remove trailing slash unless the preceding character is '/' or ':'
```

<a id="sym-1226695"></a>

## FPathViews::CollapseRelativeDirectories

Source/Runtime/Core/Public/Misc/PathViews.h, строка 395 · prototype

```
bool FPathViews::CollapseRelativeDirectories(FStringBuilderBase & InOutPath,bool bCollapseAllPossible=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200261)

Комментарий исходника

```
Collapses redundant paths like "/./" and "SkipDir/..". FPaths::CollapseRelativeDirectories() equivalent.
```

<a id="sym-1226696"></a>

## FPathViews::RemoveDuplicateSlashes

Source/Runtime/Core/Public/Misc/PathViews.h, строка 398 · prototype

```
void FPathViews::RemoveDuplicateSlashes(FStringBuilderBase & InOutPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200262)

Комментарий исходника

```
Removes duplicate forward slashes, e.g. "a/b//c////f.e" -> "a/b/c/f.e"
```

<a id="sym-1226697"></a>

## FPathViews::SplitFirstComponent

Source/Runtime/Core/Public/Misc/PathViews.h, строка 410 · prototype

```
void FPathViews::SplitFirstComponent(FStringView InPath,FStringView & OutFirstComponent,FStringView & OutRemainder)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200263)

Комментарий исходника

```
Split the given absolute or relative path into its topmost directory and the relative path from that directory.
Directory elements of . and .. are currently not interpreted and are treated as literal characters.
   Callers should not rely on this behavior as it may be corrected in the future.
   callers should instead conform the paths before calling.

@param InPath The path to split.
@param OutFirstComponent Receives the first directory element in the path, or InPath if it is a leaf path.
@param OutRemainder Receives the relative path from OutFirstComponent to InPath, or empty if InPath is a leaf path.
```

<a id="sym-1226698"></a>

## FPathViews::SplitVolumeSpecifier

Source/Runtime/Core/Public/Misc/PathViews.h, строка 428 · prototype

```
void FPathViews::SplitVolumeSpecifier(FStringView InPath,FStringView & OutVolumeSpecifier,FStringView & OutRemainder)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200265)

Комментарий исходника

```
Split the path into a volume specifier and the rest of the path.
This function handles drive specifiers without a root in a specific way, see the examples and
@see IsDriveSpecifierWithoutRoot

<emptystring>      -> { '', '' }
D:		          -> { 'D:', '' }
D:root/path        -> { 'D:', 'root/path' }
D:/root/path       -> { 'D:', '/root/path' }
//volume           -> { '//volume', '' }
//volume/root/path -> { '//volume', '/root/path' }
root/path          -> { '', 'root/path' }
/root/path         -> { '', '/root/path' }

See FPathViewsVolumeSpecifierTest for further edgecases.
```

<a id="sym-1226699"></a>

## FPathViews::AppendPath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 436 · prototype

```
void FPathViews::AppendPath(FStringBuilderBase & InOutPath,FStringView AppendPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200266)

Комментарий исходника

```
If AppendPath is a relative path, append it as a relative path onto InOutPath.
If AppendPath is absolute, reset InOutPath and replace it with RelPath.
Handles presence or absence of terminating separator in BasePath.
Does not interpret . or ..; each occurrence of these in either path will remain in the combined InOutPath.
```

<a id="sym-1226700"></a>

## FPathViews::GetMountPointNameFromPath

Source/Runtime/Core/Public/Misc/PathViews.h, строка 444 · prototype

```
FStringView FPathViews::GetMountPointNameFromPath(const FStringView InPath,bool * bOutHadClassesPrefix=nullptr,bool bInWithoutSlashes=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200267)

Комментарий исходника

```
Returns the name of the mount point in a path
Removes starting forward slash and Classes_ prefix if bInWithoutSlashes is true
Example: "/Classes_A/Textures" returns "A" and sets bOutHadClassesPrefix=true if bInWithoutSlashes is true
          returns "/Classes_A" otherwise and sets bOutHadClassesPrefix=false
```

<a id="sym-1226701"></a>

## UE::Core::Private::GetBindingType

Source/Runtime/Core/Public/Misc/Paths.h, строка 19 · prototype

```
const TCHAR * UE::Core::Private::GetBindingType(const TCHAR * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226702"></a>

## UE::Core::Private::GetBindingType

Source/Runtime/Core/Public/Misc/Paths.h, строка 20 · prototype

```
const FString & UE::Core::Private::GetBindingType(const FString & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226703"></a>

## UE::Core::Private::GetBindingType

Source/Runtime/Core/Public/Misc/Paths.h, строка 21 · prototype

```
const FStringView & UE::Core::Private::GetBindingType(const FStringView & StringView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1226704"></a>

## FPaths::CanGetProjectDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 43 · prototype

```
bool FPaths::CanGetProjectDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200277)

Комментарий исходника

```
@return true if ProjectDir() is allowed to be called
```

<a id="sym-1226705"></a>

## FPaths::IsStaged

Source/Runtime/Core/Public/Misc/Paths.h, строка 48 · prototype

```
bool FPaths::IsStaged()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200278)

Комментарий исходника

```
@return true if the build has been staged and uses the simplified remapped directory structure made when staging
```

<a id="sym-1226706"></a>

## FPaths::ShouldSaveToUserDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 53 · prototype

```
bool FPaths::ShouldSaveToUserDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200279)

Комментарий исходника

```
Should the "saved" directory structures be rooted in the user dir or relative to the "engine/game"
```

<a id="sym-1226707"></a>

## FPaths::LaunchDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 58 · prototype

```
FString FPaths::LaunchDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200280)

Комментарий исходника

```
Returns the directory the application was launched from (useful for commandline utilities)
```

<a id="sym-1226708"></a>

## FPaths::EngineDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 67 · prototype

```
FString FPaths::EngineDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200281)

Комментарий исходника

```
Returns the base directory of the "core" engine that can be shared across
several games or across games & mods. Shaders and base localization files
e.g. reside in the engine directory.

@return engine directory
```

<a id="sym-1226709"></a>

## FPaths::EngineUserDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 74 · prototype

```
FString FPaths::EngineUserDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200282)

Комментарий исходника

```
Returns the root directory for user-specific engine files. Always writable.

@return root user directory
```

<a id="sym-1226710"></a>

## FPaths::EngineVersionAgnosticUserDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 81 · prototype

```
FString FPaths::EngineVersionAgnosticUserDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200283)

Комментарий исходника

```
Returns the root directory for user-specific engine files which can be shared between versions. Always writable.

@return root user directory
```

<a id="sym-1226711"></a>

## FPaths::EngineContentDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 89 · prototype

```
FString FPaths::EngineContentDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200284)

Комментарий исходника

```
Returns the content directory of the "core" engine that can be shared across
several games or across games & mods. 

@return engine content directory
```

<a id="sym-1226712"></a>

## FPaths::EngineConfigDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 96 · prototype

```
FString FPaths::EngineConfigDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200285)

Комментарий исходника

```
Returns the directory the root configuration files are located.

@return root config directory
```

<a id="sym-1226713"></a>

## FPaths::EngineEditorSettingsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 103 · prototype

```
FString FPaths::EngineEditorSettingsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200286)

Комментарий исходника

```
Returns the Editor Settings directory of the engine

@return Editor Settings directory.
```

<a id="sym-1226714"></a>

## FPaths::EngineIntermediateDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 110 · prototype

```
FString FPaths::EngineIntermediateDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200287)

Комментарий исходника

```
Returns the intermediate directory of the engine

@return content directory
```

<a id="sym-1226715"></a>

## FPaths::EngineSavedDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 117 · prototype

```
FString FPaths::EngineSavedDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200288)

Комментарий исходника

```
Returns the saved directory of the engine

@return Saved directory.
```

<a id="sym-1226716"></a>

## FPaths::EnginePluginsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 124 · prototype

```
FString FPaths::EnginePluginsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200289)

Комментарий исходника

```
Returns the plugins directory of the engine

@return Plugins directory.
```

<a id="sym-1226717"></a>

## FPaths::EngineDefaultLayoutDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 130 · prototype

```
FString FPaths::EngineDefaultLayoutDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200290)

Комментарий исходника

```
Returns the directory for default Editor UI Layout files of the engine
@return Directory for default Editor UI Layout files.
```

<a id="sym-1226718"></a>

## FPaths::EngineProjectLayoutDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 136 · prototype

```
FString FPaths::EngineProjectLayoutDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200291)

Комментарий исходника

```
Returns the directory for project Editor UI Layout files of the engine
@return Directory for project Editor UI Layout files.
```

<a id="sym-1226719"></a>

## FPaths::EngineUserLayoutDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 142 · prototype

```
FString FPaths::EngineUserLayoutDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200292)

Комментарий исходника

```
Returns the directory for user-generated Editor UI Layout files of the engine
@return Directory for user-generated Editor UI Layout files.
```

<a id="sym-1226720"></a>

## FPaths::EnterpriseDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 149 · prototype

```
FString FPaths::EnterpriseDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200293)

Комментарий исходника

```
Returns the base directory enterprise directory.

@return enterprise directory
```

<a id="sym-1226721"></a>

## FPaths::EnterprisePluginsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 156 · prototype

```
FString FPaths::EnterprisePluginsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200294)

Комментарий исходника

```
Returns the enterprise plugins directory

@return Plugins directory.
```

<a id="sym-1226722"></a>

## FPaths::EnterpriseFeaturePackDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 163 · prototype

```
FString FPaths::EnterpriseFeaturePackDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200295)

Комментарий исходника

```
Returns the enterprise FeaturePack directory

@return FeaturePack directory.
```

<a id="sym-1226723"></a>

## FPaths::EnginePlatformExtensionDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 171 · function

```
FString FPaths::EnginePlatformExtensionDir(const TCHAR * Platform)
```

AST · строки 171–174

```
173 Возвращает ConvertPath(FPaths::EngineDir(), EPathConversion::Engine_PlatformExtension, Platform)
```

<a id="sym-1226724"></a>

## FPaths::ProjectPlatformExtensionDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 182 · function

```
FString FPaths::ProjectPlatformExtensionDir(const TCHAR * Platform)
```

AST · строки 182–185

```
184 Возвращает ConvertPath(FPaths::ProjectDir(), EPathConversion::Project_PlatformExtension, Platform)
```

<a id="sym-1226725"></a>

## FPaths::ConvertPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 206 · prototype

```
FString FPaths::ConvertPath(const FString & Path,EPathConversion Method,const TCHAR * ExtraData=nullptr,const TCHAR * OverrideProjectDir=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200296)

Комментарий исходника

```
Converts a path with the given method. Initially used for converting from normal paths to platform extensions (programs make it confusing, so haveing
one source of truth is a good idea)
```

<a id="sym-1226726"></a>

## FPaths::GetExtensionDirs

Source/Runtime/Core/Public/Misc/Paths.h, строка 214 · prototype

```
TArray<FString> FPaths::GetExtensionDirs(const FString & BaseDir,const FString & SubDir,bool bCheckValid)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200300)

Комментарий исходника

```
Returns platform and restricted extensions that are present and if bCheckValid is set, valid
(for platforms, it uses FDataDrivenPlatformInfo to determine valid platforms, it doesn't just use what's present)

@return BaseDir and usable extension directories under BaseDir (either Engine or Project)
```

<a id="sym-1226727"></a>

## FPaths::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/Paths.h, строка 229 · prototype

```
FPaths::FRIEND_ENUM_CLASS_FLAGS(EGetExtensionDirsFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1226728"></a>

## FPaths::GetExtensionDirs

Source/Runtime/Core/Public/Misc/Paths.h, строка 237 · prototype

```
TArray<FString> FPaths::GetExtensionDirs(const FString & BaseDir,const FString & SubDir=FString (),EGetExtensionDirsFlags Flags=EGetExtensionDirsFlags::Default)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200301)

Комментарий исходника

```
Returns platform and restricted extensions that are present and if CheckPlatformsValid is set, valid
(for platforms, it uses FDataDrivenPlatformInfo to determine valid platforms, it doesn't just use what's present)

@return BaseDir and usable extension directories under BaseDir (either Engine or Project)
```

<a id="sym-1226729"></a>

## FPaths::RootDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 247 · prototype

```
FString FPaths::RootDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200302)

Комментарий исходника

```
Returns the root directory of the engine directory tree

@return Root directory.
```

<a id="sym-1226730"></a>

## FPaths::GameFeatureRootPrefix

Source/Runtime/Core/Public/Misc/Paths.h, строка 251 · prototype

```
const TCHAR * FPaths::GameFeatureRootPrefix()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200367)

Комментарий исходника

```
Returns the special path used when mounting FeaturePaks in editor
```

<a id="sym-1226731"></a>

## FPaths::ProjectDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 262 · prototype

```
FString FPaths::ProjectDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200303)

Комментарий исходника

```
Returns the base directory of the current project by looking at FApp::GetProjectName().
This is usually a subdirectory of the installation
root directory and can be overridden on the command line to allow self
contained mod support.

@return base directory
```

<a id="sym-1226732"></a>

## FPaths::ProjectUserDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 269 · prototype

```
FString FPaths::ProjectUserDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200304)

Комментарий исходника

```
Returns the root directory for user-specific game files.

@return game user directory
```

<a id="sym-1226733"></a>

## FPaths::ProjectContentDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 276 · prototype

```
FString FPaths::ProjectContentDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200305)

Комментарий исходника

```
Returns the content directory of the current game by looking at FApp::GetProjectName().

@return content directory
```

<a id="sym-1226734"></a>

## FPaths::ProjectConfigDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 283 · prototype

```
FString FPaths::ProjectConfigDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200306)

Комментарий исходника

```
Returns the directory the root configuration files are located.

@return root config directory
```

<a id="sym-1226735"></a>

## FPaths::ProjectSavedDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 290 · prototype

```
const FString & FPaths::ProjectSavedDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200307)

Комментарий исходника

```
Returns the saved directory of the current game by looking at FApp::GetProjectName().

@return saved directory
```

<a id="sym-1226736"></a>

## FPaths::ProjectIntermediateDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 297 · prototype

```
FString FPaths::ProjectIntermediateDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200308)

Комментарий исходника

```
Returns the intermediate directory of the current game by looking at FApp::GetProjectName().

@return intermediate directory
```

<a id="sym-1226737"></a>

## FPaths::ShaderWorkingDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 299 · prototype

```
FString FPaths::ShaderWorkingDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200309)

<a id="sym-1226738"></a>

## FPaths::ProjectPluginsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 306 · prototype

```
FString FPaths::ProjectPluginsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200310)

Комментарий исходника

```
Returns the plugins directory of the current game by looking at FApp::GetProjectName().

@return plugins directory
```

<a id="sym-1226739"></a>

## FPaths::ProjectModsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 313 · prototype

```
FString FPaths::ProjectModsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200311)

Комментарий исходника

```
Returns the mods directory of the current project by looking at FApp::GetProjectName().

@return mods directory
```

<a id="sym-1226740"></a>

## FPaths::HasProjectPersistentDownloadDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 318 · prototype

```
bool FPaths::HasProjectPersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200312)

Комментарий исходника

```
Returns true if a writable directory for downloaded data that persists across play sessions is available
```

<a id="sym-1226741"></a>

## FPaths::ProjectPersistentDownloadDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 323 · prototype

```
FString FPaths::ProjectPersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200313)

Комментарий исходника

```
Returns the writable directory for downloaded data that persists across play sessions.
```

<a id="sym-1226742"></a>

## FPaths::SourceConfigDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 331 · prototype

```
FString FPaths::SourceConfigDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200314)

Комментарий исходника

```
Returns the directory the engine uses to look for the source leaf ini files. This
can't be an .ini variable for obvious reasons.

@return source config directory
```

<a id="sym-1226743"></a>

## FPaths::GeneratedConfigDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 338 · prototype

```
FString FPaths::GeneratedConfigDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200315)

Комментарий исходника

```
Returns the directory the engine saves generated config files.

@return config directory
```

<a id="sym-1226744"></a>

## FPaths::SandboxesDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 345 · prototype

```
FString FPaths::SandboxesDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200316)

Комментарий исходника

```
Returns the directory the engine stores sandbox output

@return sandbox directory
```

<a id="sym-1226745"></a>

## FPaths::ProfilingDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 352 · prototype

```
FString FPaths::ProfilingDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200317)

Комментарий исходника

```
Returns the directory the engine uses to output profiling files.

@return log directory
```

<a id="sym-1226746"></a>

## FPaths::ScreenShotDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 359 · prototype

```
FString FPaths::ScreenShotDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200318)

Комментарий исходника

```
Returns the directory the engine uses to output screenshot files.

@return screenshot directory
```

<a id="sym-1226747"></a>

## FPaths::BugItDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 366 · prototype

```
FString FPaths::BugItDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200319)

Комментарий исходника

```
Returns the directory the engine uses to output BugIt files.

@return screenshot directory
```

<a id="sym-1226748"></a>

## FPaths::VideoCaptureDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 373 · prototype

```
FString FPaths::VideoCaptureDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200320)

Комментарий исходника

```
Returns the directory the engine uses to output user requested video capture files.

@return Video capture directory
```

<a id="sym-1226749"></a>

## FPaths::AudioCaptureDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 380 · prototype

```
FString FPaths::AudioCaptureDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200321)

Комментарий исходника

```
Returns the directory the engine uses to output user requested audio capture files.

@return Audio capture directory
```

<a id="sym-1226750"></a>

## FPaths::ProjectLogDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 389 · prototype

```
FString FPaths::ProjectLogDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200322)

Комментарий исходника

```
Returns the directory the engine uses to output logs. This currently can't 
be an .ini setting as the game starts logging before it can read from .ini
files.

@return log directory
```

<a id="sym-1226751"></a>

## FPaths::AutomationDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 392 · prototype

```
FString FPaths::AutomationDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200323)

Комментарий исходника

```
Returns the directory for automation save files
```

<a id="sym-1226752"></a>

## FPaths::AutomationTransientDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 395 · prototype

```
FString FPaths::AutomationTransientDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200324)

Комментарий исходника

```
Returns the directory for automation save files that are meant to be deleted every run
```

<a id="sym-1226753"></a>

## FPaths::AutomationReportsDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 398 · prototype

```
FString FPaths::AutomationReportsDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200325)

Комментарий исходника

```
Returns the directory for results of automation tests. May be deleted every run.
```

<a id="sym-1226754"></a>

## FPaths::AutomationLogDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 401 · prototype

```
FString FPaths::AutomationLogDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200326)

Комментарий исходника

```
Returns the directory for automation log files
```

<a id="sym-1226755"></a>

## FPaths::CloudDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 404 · prototype

```
FString FPaths::CloudDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200327)

Комментарий исходника

```
Returns the directory for local files used in cloud emulation or support
```

<a id="sym-1226756"></a>

## FPaths::GameDevelopersDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 410 · prototype

```
FString FPaths::GameDevelopersDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200328)

Комментарий исходника

```
Returns the directory that contains subfolders for developer-specific content
Example: "../../../ProjectName/Content/Developers
```

<a id="sym-1226757"></a>

## FPaths::DevelopersFolderName

Source/Runtime/Core/Public/Misc/Paths.h, строка 416 · prototype

```
FStringView FPaths::DevelopersFolderName()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200329)

Комментарий исходника

```
Returns the name of the subfolder for developer-specific content
Example: "Developers"
```

<a id="sym-1226758"></a>

## FPaths::GameUserDeveloperFolderName

Source/Runtime/Core/Public/Misc/Paths.h, строка 419 · prototype

```
FString FPaths::GameUserDeveloperFolderName()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200330)

Комментарий исходника

```
Returns The folder name for the developer-specific directory for the current user
```

<a id="sym-1226759"></a>

## FPaths::GameUserDeveloperDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 422 · prototype

```
FString FPaths::GameUserDeveloperDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200331)

Комментарий исходника

```
Returns The directory that contains developer-specific content for the current user
```

<a id="sym-1226760"></a>

## FPaths::DiffDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 425 · prototype

```
FString FPaths::DiffDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200332)

Комментарий исходника

```
Returns the directory for temp files used for diffing
```

<a id="sym-1226761"></a>

## FPaths::GetEngineLocalizationPaths

Source/Runtime/Core/Public/Misc/Paths.h, строка 430 · prototype

```
const TArray<FString> & FPaths::GetEngineLocalizationPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200333)

Комментарий исходника

```
Returns a list of engine-specific localization paths
```

<a id="sym-1226762"></a>

## FPaths::GetEditorLocalizationPaths

Source/Runtime/Core/Public/Misc/Paths.h, строка 435 · prototype

```
const TArray<FString> & FPaths::GetEditorLocalizationPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200334)

Комментарий исходника

```
Returns a list of editor-specific localization paths
```

<a id="sym-1226763"></a>

## FPaths::GetPropertyNameLocalizationPaths

Source/Runtime/Core/Public/Misc/Paths.h, строка 440 · prototype

```
const TArray<FString> & FPaths::GetPropertyNameLocalizationPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200335)

Комментарий исходника

```
Returns a list of property name localization paths
```

<a id="sym-1226764"></a>

## FPaths::GetToolTipLocalizationPaths

Source/Runtime/Core/Public/Misc/Paths.h, строка 445 · prototype

```
const TArray<FString> & FPaths::GetToolTipLocalizationPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200336)

Комментарий исходника

```
Returns a list of tool tip localization paths
```

<a id="sym-1226765"></a>

## FPaths::GetGameLocalizationPaths

Source/Runtime/Core/Public/Misc/Paths.h, строка 450 · prototype

```
const TArray<FString> & FPaths::GetGameLocalizationPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200337)

Комментарий исходника

```
Returns a list of game-specific localization paths
```

<a id="sym-1226766"></a>

## FPaths::GetPlatformLocalizationFolderName

Source/Runtime/Core/Public/Misc/Paths.h, строка 455 · prototype

```
FString FPaths::GetPlatformLocalizationFolderName()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200338)

Комментарий исходника

```
Get the name of the platform-specific localization sub-folder
```

<a id="sym-1226767"></a>

## FPaths::GetRestrictedFolderNames

Source/Runtime/Core/Public/Misc/Paths.h, строка 460 · prototype

```
const TArray<FString> & FPaths::GetRestrictedFolderNames()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200339)

Комментарий исходника

```
Returns a list of restricted/internal folder names (without any slashes) which may be tested against full paths to determine if a path is restricted or not.
```

<a id="sym-1226768"></a>

## FPaths::IsRestrictedPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 465 · prototype

```
bool FPaths::IsRestrictedPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200340)

Комментарий исходника

```
Determines if supplied path uses a restricted/internal subdirectory.	Note that slashes are normalized and character case is ignored for the comparison.
```

<a id="sym-1226769"></a>

## FPaths::GameAgnosticSavedDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 473 · prototype

```
FString FPaths::GameAgnosticSavedDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200341)

Комментарий исходника

```
Returns the saved directory that is not game specific. This is usually the same as
EngineSavedDir().

@return saved directory
```

<a id="sym-1226770"></a>

## FPaths::EngineSourceDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 476 · prototype

```
FString FPaths::EngineSourceDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200342)

Комментарий исходника

```
Returns the directory where engine source code files are kept
```

<a id="sym-1226771"></a>

## FPaths::GameSourceDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 479 · prototype

```
FString FPaths::GameSourceDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200343)

Комментарий исходника

```
Returns the directory where game source code files are kept
```

<a id="sym-1226772"></a>

## FPaths::FeaturePackDir

Source/Runtime/Core/Public/Misc/Paths.h, строка 482 · prototype

```
FString FPaths::FeaturePackDir()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200344)

Комментарий исходника

```
Returns the directory where feature packs are kept
```

<a id="sym-1226773"></a>

## FPaths::IsProjectFilePathSet

Source/Runtime/Core/Public/Misc/Paths.h, строка 489 · prototype

```
bool FPaths::IsProjectFilePathSet()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200345)

Комментарий исходника

```
Checks whether the path to the project file, if any, is set.

@return true if the path is set, false otherwise.
```

<a id="sym-1226774"></a>

## FPaths::GetProjectFilePath

Source/Runtime/Core/Public/Misc/Paths.h, строка 496 · prototype

```
FString FPaths::GetProjectFilePath()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200346)

Комментарий исходника

```
Gets the path to the project file.

@return Project file path.
```

<a id="sym-1226775"></a>

## FPaths::SetProjectFilePath

Source/Runtime/Core/Public/Misc/Paths.h, строка 503 · prototype

```
void FPaths::SetProjectFilePath(const FString & NewGameProjectFilePath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200347)

Комментарий исходника

```
Sets the path to the project file.

@param NewGameProjectFilePath - The project file path to set.
```

<a id="sym-1226776"></a>

## FPaths::GetExtension

Source/Runtime/Core/Public/Misc/Paths.h, строка 515 · prototype

```
FString FPaths::GetExtension(const FString & InPath,UE::Paths::EFlags Flags=UE::Paths::EFlags::None)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200350)

Комментарий исходника

```
Gets the extension for this filename.

Default: Dot is not included, compound extensions are not allowed.
@param Flags
	EFlags::IncludeDot Includes the leading dot in the result.
	EFlags::AllowCompoundExtension Allows compound extensions (.a.b) in the result.

@return	the extension of this filename, or an empty string if the filename doesn't have an extension.
```

<a id="sym-1226777"></a>

## FPaths::GetExtension

Source/Runtime/Core/Public/Misc/Paths.h, строка 517 · prototype

```
FString FPaths::GetExtension(const FString & InPath,bool bIncludeDot)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200351)

Комментарий исходника

```
Legacy version of GetExtension that uses a bool to specify bIncludeDot. EFlags::AllowCompoundExtension == 0.
```

<a id="sym-1226778"></a>

## FPaths::GetCleanFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 520 · prototype

```
FString FPaths::GetCleanFilename(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200352)

Комментарий исходника

```
Returns the filename (with extension), minus any path information.
```

<a id="sym-1226779"></a>

## FPaths::GetCleanFilenameUtf8

Source/Runtime/Core/Public/Misc/Paths.h, строка 521 · prototype

```
FString FPaths::GetCleanFilenameUtf8(const FUtf8String & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200353)

<a id="sym-1226780"></a>

## FPaths::GetCleanFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 524 · prototype

```
FString FPaths::GetCleanFilename(FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200354)

Комментарий исходника

```
Returns the filename (with extension), minus any path information.
```

<a id="sym-1226781"></a>

## FPaths::GetBaseFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 527 · prototype

```
FString FPaths::GetBaseFilename(const FString & InPath,bool bRemovePath=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200356)

Комментарий исходника

```
Returns the same thing as GetCleanFilename, but without the extension
```

<a id="sym-1226782"></a>

## FPaths::GetBaseFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 530 · prototype

```
FString FPaths::GetBaseFilename(FString && InPath,bool bRemovePath=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200357)

Комментарий исходника

```
Returns the same thing as GetCleanFilename, but without the extension
```

<a id="sym-1226783"></a>

## FPaths::GetPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 533 · prototype

```
FString FPaths::GetPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200358)

Комментарий исходника

```
Returns the path in front of the filename
```

<a id="sym-1226784"></a>

## FPaths::GetPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 536 · prototype

```
FString FPaths::GetPath(FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200359)

Комментарий исходника

```
Returns the path in front of the filename
```

<a id="sym-1226785"></a>

## FPaths::GetPathLeaf

Source/Runtime/Core/Public/Misc/Paths.h, строка 539 · prototype

```
FString FPaths::GetPathLeaf(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200360)

Комментарий исходника

```
Returns the leaf in the path
```

<a id="sym-1226786"></a>

## FPaths::GetPathLeaf

Source/Runtime/Core/Public/Misc/Paths.h, строка 542 · prototype

```
FString FPaths::GetPathLeaf(FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200361)

Комментарий исходника

```
Returns the leaf in the path
```

<a id="sym-1226787"></a>

## FPaths::ChangeExtension

Source/Runtime/Core/Public/Misc/Paths.h, строка 545 · prototype

```
FString FPaths::ChangeExtension(const FString & InPath,const FString & InNewExtension)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200362)

Комментарий исходника

```
Changes the extension of the given filename (does nothing if the file has no extension)
```

<a id="sym-1226788"></a>

## FPaths::SetExtension

Source/Runtime/Core/Public/Misc/Paths.h, строка 548 · prototype

```
FString FPaths::SetExtension(const FString & InPath,const FString & InNewExtension)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200363)

Комментарий исходника

```
Sets the extension of the given filename (like ChangeExtension, but also applies the extension if the file doesn't have one)
```

<a id="sym-1226789"></a>

## FPaths::FileExists

Source/Runtime/Core/Public/Misc/Paths.h, строка 551 · prototype

```
bool FPaths::FileExists(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200364)

Комментарий исходника

```
Returns true if this file was found, false otherwise
```

<a id="sym-1226790"></a>

## FPaths::DirectoryExists

Source/Runtime/Core/Public/Misc/Paths.h, строка 554 · prototype

```
bool FPaths::DirectoryExists(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200365)

Комментарий исходника

```
Returns true if this directory was found, false otherwise
```

<a id="sym-1226791"></a>

## FPaths::IsDrive

Source/Runtime/Core/Public/Misc/Paths.h, строка 557 · prototype

```
bool FPaths::IsDrive(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200366)

Комментарий исходника

```
Returns true if this path represents a root drive or volume
```

<a id="sym-1226792"></a>

## FPaths::IsRelative

Source/Runtime/Core/Public/Misc/Paths.h, строка 560 · prototype

```
bool FPaths::IsRelative(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200368)

Комментарий исходника

```
Returns true if this path is relative to another path
```

<a id="sym-1226793"></a>

## FPaths::NormalizeFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 563 · prototype

```
void FPaths::NormalizeFilename(FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200370)

Комментарий исходника

```
Convert all / and \ to TEXT("/")
```

<a id="sym-1226794"></a>

## FPaths::FindCorrectCase

Source/Runtime/Core/Public/Misc/Paths.h, строка 566 · prototype

```
FString FPaths::FindCorrectCase(const FString & Path)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200348)

Комментарий исходника

```
Converts the path casing to match the casing found on disk without resolving directory junctions
```

<a id="sym-1226795"></a>

## FPaths::IsSamePath

Source/Runtime/Core/Public/Misc/Paths.h, строка 576 · prototype

```
bool FPaths::IsSamePath(const FString & PathA,const FString & PathB)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200395)

Комментарий исходника

```
Checks if two paths are the same.

@param PathA First path to check.
@param PathB Second path to check.

@returns True if both paths are the same. False otherwise.
```

<a id="sym-1226796"></a>

## FPaths::IsUnderDirectory

Source/Runtime/Core/Public/Misc/Paths.h, строка 579 · prototype

```
bool FPaths::IsUnderDirectory(const FString & InPath,const FString & InDirectory)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200396)

Комментарий исходника

```
Determines if a path is under a given directory
```

<a id="sym-1226797"></a>

## FPaths::NormalizeDirectoryName

Source/Runtime/Core/Public/Misc/Paths.h, строка 582 · prototype

```
void FPaths::NormalizeDirectoryName(FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200371)

Комментарий исходника

```
Normalize all / and \ to TEXT("/") and remove any trailing TEXT("/") if the character before that is not a TEXT("/") or a colon
```

<a id="sym-1226798"></a>

## FPaths::CollapseRelativeDirectories

Source/Runtime/Core/Public/Misc/Paths.h, строка 596 · prototype

```
bool FPaths::CollapseRelativeDirectories(FString & InPath,bool bCollapseAllPossible=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200372)

Комментарий исходника

```
Takes a fully pathed string and eliminates relative pathing (eg: annihilates ".." with the adjacent directory).
Assumes all slashes have been converted to TEXT('/').
For example, takes the string:
BaseDirectory/SomeDirectory/../SomeOtherDirectory/Filename.ext
and converts it to:
BaseDirectory/SomeOtherDirectory/Filename.ext
@param bCollapseAllPossible If false, and there are leading .. that are uncollapsible, the function
       early exits and does not modify .. or . that occur later in the path. If true, the function
       collapses all . and .. that can be collapsed. Return value is the same in either case.
@return true if all directories were collapsed, else false.
```

<a id="sym-1226799"></a>

## FPaths::RemoveDuplicateSlashes

Source/Runtime/Core/Public/Misc/Paths.h, строка 606 · prototype

```
void FPaths::RemoveDuplicateSlashes(FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200374)

Комментарий исходника

```
Removes duplicate slashes in paths.
Assumes all slashes have been converted to TEXT('/').
For example, takes the string:
BaseDirectory/SomeDirectory//SomeOtherDirectory////Filename.ext
and converts it to:
BaseDirectory/SomeDirectory/SomeOtherDirectory/Filename.ext
```

<a id="sym-1226800"></a>

## FPaths::RemoveDuplicateSlashes

Source/Runtime/Core/Public/Misc/Paths.h, строка 609 · prototype

```
FString FPaths::RemoveDuplicateSlashes(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200373)

Комментарий исходника

```
Returns a copy of the given path on which duplicate slashes were removed (see the inplace version for more details).
```

<a id="sym-1226801"></a>

## FPaths::CreateStandardFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 618 · prototype

```
FString FPaths::CreateStandardFilename(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200375)

Комментарий исходника

```
Make fully standard "Unreal" pathname:
   - Normalizes path separators [NormalizeFilename]
   - Removes extraneous separators  [NormalizeDirectoryName, as well removing adjacent separators]
   - Collapses internal ..'s
   - Makes relative to Engine\Binaries\<Platform> (will ALWAYS start with ..\..\..)
```

<a id="sym-1226802"></a>

## FPaths::MakeStandardFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 620 · prototype

```
void FPaths::MakeStandardFilename(FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200376)

<a id="sym-1226803"></a>

## FPaths::MakePlatformFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 623 · prototype

```
void FPaths::MakePlatformFilename(FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200377)

Комментарий исходника

```
Takes an "Unreal" pathname and converts it to a platform filename.
```

<a id="sym-1226804"></a>

## FPaths::MakePathRelativeTo

Source/Runtime/Core/Public/Misc/Paths.h, строка 632 · prototype

```
bool FPaths::MakePathRelativeTo(FString & InPath,const TCHAR * InRelativeTo)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200378)

Комментарий исходника

```
Assuming both paths (or filenames) are relative to the same base dir, modifies InPath to be relative to InRelativeTo

@param InPath Path to change to be relative to InRelativeTo
@param InRelativeTo Path to use as the new relative base
@returns true if InPath was changed to be relative
```

<a id="sym-1226805"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 637 · prototype

```
FString FPaths::ConvertRelativePathToFull(const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200379)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the process BaseDir().
```

<a id="sym-1226806"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 642 · prototype

```
FString FPaths::ConvertRelativePathToFull(FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200380)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the process BaseDir().
```

<a id="sym-1226807"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 647 · prototype

```
FString FPaths::ConvertRelativePathToFull(const FString & BasePath,const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200381)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the specified BasePath.
```

<a id="sym-1226808"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 652 · prototype

```
FString FPaths::ConvertRelativePathToFull(const FString & BasePath,FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200382)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the specified BasePath.
```

<a id="sym-1226809"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 657 · prototype

```
FString FPaths::ConvertRelativePathToFull(FString && BasePath,const FString & InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200383)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the specified BasePath.
```

<a id="sym-1226810"></a>

## FPaths::ConvertRelativePathToFull

Source/Runtime/Core/Public/Misc/Paths.h, строка 662 · prototype

```
FString FPaths::ConvertRelativePathToFull(FString && BasePath,FString && InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200384)

Комментарий исходника

```
Converts a relative path name to a fully qualified name relative to the specified BasePath.
```

<a id="sym-1226811"></a>

## FPaths::ConvertToSandboxPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 669 · prototype

```
FString FPaths::ConvertToSandboxPath(const FString & InPath,const TCHAR * InSandboxName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200385)

Комментарий исходника

```
Converts a normal path to a sandbox path (in Saved/Sandboxes).

@param InSandboxName The name of the sandbox.
```

<a id="sym-1226812"></a>

## FPaths::ConvertFromSandboxPath

Source/Runtime/Core/Public/Misc/Paths.h, строка 676 · prototype

```
FString FPaths::ConvertFromSandboxPath(const FString & InPath,const TCHAR * InSandboxName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200386)

Комментарий исходника

```
Converts a sandbox (in Saved/Sandboxes) path to a normal path.

@param InSandboxName The name of the sandbox.
```

<a id="sym-1226813"></a>

## FPaths::CreateTempFilename

Source/Runtime/Core/Public/Misc/Paths.h, строка 685 · prototype

```
FString FPaths::CreateTempFilename(const TCHAR * Path,const TCHAR * Prefix=TEXT (""),const TCHAR * Extension=TEXT (".tmp"))
```

[Разбор связанной реализации](symbols-1201.md#sym-1200387)

Комментарий исходника

```
Creates a temporary filename with the specified prefix.

@param Path The file pathname.
@param Prefix The file prefix.
@param Extension File extension ('.' required).
```

<a id="sym-1226814"></a>

## FPaths::GetInvalidFileSystemChars

Source/Runtime/Core/Public/Misc/Paths.h, строка 690 · prototype

```
FString FPaths::GetInvalidFileSystemChars()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200388)

Комментарий исходника

```
Returns a string containing all invalid characters as dictated by the operating system
```

<a id="sym-1226815"></a>

## FPaths::MakeValidFileName

Source/Runtime/Core/Public/Misc/Paths.h, строка 696 · prototype

```
FString FPaths::MakeValidFileName(const FString & InString,const TCHAR InReplacementChar=TEXT ('\0'))
```

[Разбор связанной реализации](symbols-1201.md#sym-1200389)

Комментарий исходника

```
Returns a string that is safe to use as a filename because all items in
GetInvalidFileSystemChars() are removed
```

<a id="sym-1226816"></a>

## FPaths::ValidatePath

Source/Runtime/Core/Public/Misc/Paths.h, строка 705 · prototype

```
bool FPaths::ValidatePath(const FString & InPath,FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200390)

Комментарий исходника

```
Validates that the parts that make up the path contain no invalid characters as dictated by the operating system
Note that this is a different set of restrictions to those imposed by FPackageName

@param InPath - path to validate
@param OutReason - optional parameter to fill with the failure reason
```

<a id="sym-1226817"></a>

## FPaths::Split

Source/Runtime/Core/Public/Misc/Paths.h, строка 715 · prototype

```
void FPaths::Split(const FString & InPath,FString & PathPart,FString & FilenamePart,FString & ExtensionPart)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200392)

Комментарий исходника

```
Parses a fully qualified or relative filename into its components (filename, path, extension).

@param	InPath			[in] Full filename path
@param	PathPart		[out] receives the value of the path portion of the input string
@param	FilenamePart	[out] receives the value of the filename portion of the input string
@param	ExtensionPart	[out] receives the value of the extension portion of the input string
```

<a id="sym-1226818"></a>

## FPaths::GetRelativePathToRoot

Source/Runtime/Core/Public/Misc/Paths.h, строка 718 · prototype

```
const FString & FPaths::GetRelativePathToRoot()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200393)

Комментарий исходника

```
Gets the relative path to get from BaseDir to RootDirectory
```

<a id="sym-1226819"></a>

## FPaths::Combine

Source/Runtime/Core/Public/Misc/Paths.h, строка 721 · function

```
UE_FORCEINLINE_HINT FString FPaths::Combine(PathTypes &&...InPaths)
```

AST · строки 721–724

```
723 Возвращает CombineImpl<PathTypes...>(Forward<PathTypes>(InPaths)...)
```

<a id="sym-1226820"></a>

## FPaths::TearDown

Source/Runtime/Core/Public/Misc/Paths.h, строка 729 · prototype

```
void FPaths::TearDown()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200397)

Комментарий исходника

```
Frees any memory retained by FPaths.
```

<a id="sym-1226821"></a>

## FPaths::CombineInternal

Source/Runtime/Core/Public/Misc/Paths.h, строка 733 · prototype

```
FString FPaths::CombineInternal(const FStringView * Paths,int32 NumPaths)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200394)

<a id="sym-1226822"></a>

## FPaths::PlatformIndependentNormalizePath

Source/Runtime/Core/Public/Misc/Paths.h, строка 739 · prototype

```
void FPaths::PlatformIndependentNormalizePath(FString & Path,bool bRemoveDuplicateSlashes,int32 & OutFirstColonIndex,int32 & OutFirstSlashIndex)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200369)

Комментарий исходника

```
Helper function to reduce duplication between NormalizeFilename and other functions that need to normalize
while also doing other transformations. Does not do all steps of NormalizeFilename, see the comments in the
function for details of which steps it handles.
```

<a id="sym-1226823"></a>

## FPaths::CombineImpl

Source/Runtime/Core/Public/Misc/Paths.h, строка 746 · function

```
FString FPaths::CombineImpl(UE::Core::Private::TToStringType_T<std::decay_t<PathTypes>>...InPaths)
```

AST · строки 746–750

```
748 Объявляет — const FStringView Paths[] = { FStringView(InPaths)... };
749 Возвращает CombineInternal(Paths, UE_ARRAY_COUNT(Paths))
```

<a id="sym-1226824"></a>

## FPaths::CustomUserDirArgument

Source/Runtime/Core/Public/Misc/Paths.h, строка 753 · prototype

```
const FString & FPaths::CustomUserDirArgument()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200398)

Комментарий исходника

```
Returns, if any, the value of the -userdir command line argument. This can be used to sandbox artifacts to a desired location
```

<a id="sym-1226825"></a>

## FPaths::CustomShaderDirArgument

Source/Runtime/Core/Public/Misc/Paths.h, строка 756 · prototype

```
const FString & FPaths::CustomShaderDirArgument()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200399)

Комментарий исходника

```
Returns, if any, the value of the -shaderworkingdir command line argument. This can be used to sandbox shader working files to a desired location
```

<a id="sym-1226826"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/Paths.h, строка 759 · prototype

```
ENUM_CLASS_FLAGS(FPaths::EGetExtensionDirsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1226827"></a>

## FPreLoadFile::FPreLoadFile

Source/Runtime/Core/Public/Misc/PreLoadFile.h, строка 14 · prototype

```
FPreLoadFile::FPreLoadFile(const TCHAR * InPath)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200415)

<a id="sym-1226828"></a>

## FPreLoadFile::TakeOwnershipOfLoadedData

Source/Runtime/Core/Public/Misc/PreLoadFile.h, строка 16 · prototype

```
void * FPreLoadFile::TakeOwnershipOfLoadedData(int64 * OutFileSize=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200419)

<a id="sym-1226829"></a>

## FPreLoadFile::TakeOwnershipOfLoadedDataByPath

Source/Runtime/Core/Public/Misc/PreLoadFile.h, строка 17 · prototype

```
void * FPreLoadFile::TakeOwnershipOfLoadedDataByPath(const TCHAR * Filename,int64 * OutFileSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200420)

<a id="sym-1226830"></a>

## FPreLoadFile::KickOffRead

Source/Runtime/Core/Public/Misc/PreLoadFile.h, строка 20 · prototype

```
void FPreLoadFile::KickOffRead()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200416)

<a id="sym-1226831"></a>

## FPreloadableArchive::FPreloadableArchive

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 73 · prototype

```
FPreloadableArchive::FPreloadableArchive(FStringView ArchiveName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200422)

<a id="sym-1226832"></a>

## FPreloadableArchive::~FPreloadableArchive

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 74 · prototype

```
FPreloadableArchive::~FPreloadableArchive()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200423)

<a id="sym-1226833"></a>

## FPreloadableArchive::SetPageSize

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 78 · prototype

```
void FPreloadableArchive::SetPageSize(int64 PageSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200424)

Комментарий исходника

```
Set the PageSize used read requests made to the LowerLevel Archive in PreloadBytes mode when reading bytes into the In-Memory cache. Invalid to set after Initialization; PageSize must be constant during use.
```

<a id="sym-1226834"></a>

## FPreloadableArchive::InitializeAsync

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 80 · prototype

```
void FPreloadableArchive::InitializeAsync(FCreateArchive && InCreateArchiveFunction,uint32 InFlags=Flags::None,int64 PrimeSize=DefaultPrimeSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200425)

Комментарий исходника

```
Initialize the FPreloadableFile asynchronously, performing FileOpen operations on another thread. Use IsInitialized or WaitForInitialization to check progress.
```

<a id="sym-1226835"></a>

## FPreloadableArchive::InitializeAsync

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 81 · prototype

```
void FPreloadableArchive::InitializeAsync(FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 InFlags=Flags::None,int64 PrimeSize=DefaultPrimeSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200426)

<a id="sym-1226836"></a>

## FPreloadableArchive::IsInitialized

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 83 · prototype

```
bool FPreloadableArchive::IsInitialized() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200427)

Комментарий исходника

```
Return whether InitializeAsync has completed. If Close is called, state returns to false until the next call to InitializeAsync.
```

<a id="sym-1226837"></a>

## FPreloadableArchive::WaitForInitialization

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 85 · prototype

```
void FPreloadableArchive::WaitForInitialization() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200428)

Комментарий исходника

```
Wait for InitializeAsync to complete if it is running, otherwise return immediately.
```

<a id="sym-1226838"></a>

## FPreloadableArchive::StartPreload

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 89 · prototype

```
bool FPreloadableArchive::StartPreload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200432)

Комментарий исходника

```
When in PreloadBytes mode, if not already preloading, allocate if necessary the memory for the preloaded bytes and start the chain of asynchronous ReadRequests for the bytes. Returns whether preloading is now active.
```

<a id="sym-1226839"></a>

## FPreloadableArchive::StopPreload

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 91 · prototype

```
void FPreloadableArchive::StopPreload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200433)

Комментарий исходника

```
Cancel any current asynchronous ReadRequests and wait for the asynchronous work to exit.
```

<a id="sym-1226840"></a>

## FPreloadableArchive::IsPreloading

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 93 · prototype

```
bool FPreloadableArchive::IsPreloading() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200434)

Комментарий исходника

```
Return whether preloading is in progress. Value may not be up to date since asynchronous work might complete in a race condition.
```

<a id="sym-1226841"></a>

## FPreloadableArchive::AllocateCache

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 95 · prototype

```
bool FPreloadableArchive::AllocateCache()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200435)

Комментарий исходника

```
When in PreloadBytes mode, allocate if necessary the memory for the preloaded bytes. Return whether the memory is now allocated.
```

<a id="sym-1226842"></a>

## FPreloadableArchive::ReleaseCache

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 97 · prototype

```
void FPreloadableArchive::ReleaseCache()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200436)

Комментарий исходника

```
Free all memory used by the cache or for preloading (calling StopPreload if necessary).
```

<a id="sym-1226843"></a>

## FPreloadableArchive::IsCacheAllocated

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 99 · prototype

```
bool FPreloadableArchive::IsCacheAllocated() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200437)

Комментарий исходника

```
Return whether the cache is currently allocated.
```

<a id="sym-1226844"></a>

## FPreloadableArchive::DetachLowerLevel

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 101 · prototype

```
FArchive * FPreloadableArchive::DetachLowerLevel()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200438)

Комментарий исходника

```
Return the LowerLevel FArchive if it has been allocated. May return null, even if the FPreloadableFile is currently active. If return value is non-null, caller is responsible for deleting it.
```

<a id="sym-1226845"></a>

## FPreloadableArchive::HasValidData

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 103 · prototype

```
bool FPreloadableArchive::HasValidData() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200439)

Комментарий исходника

```
Return whether this archive has an inner archive it can provide data out of. Serialize will fail if this returns false.
```

<a id="sym-1226846"></a>

## FPreloadableArchive::Serialize

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 106 · prototype

```
void FPreloadableArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200446)

Комментарий исходника

```
FArchive
```

<a id="sym-1226847"></a>

## FPreloadableArchive::Seek

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 107 · prototype

```
void FPreloadableArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200449)

<a id="sym-1226848"></a>

## FPreloadableArchive::Tell

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 108 · prototype

```
int64 FPreloadableArchive::Tell()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200450)

<a id="sym-1226849"></a>

## FPreloadableArchive::TotalSize

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 110 · prototype

```
int64 FPreloadableArchive::TotalSize()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200451)

Комментарий исходника

```
Return the size of the file, or -1 if the file does not exist. This is also the amount of memory that will be allocated by AllocateCache.
```

<a id="sym-1226850"></a>

## FPreloadableArchive::Close

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 111 · prototype

```
bool FPreloadableArchive::Close()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200452)

<a id="sym-1226851"></a>

## FPreloadableArchive::GetArchiveName

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 112 · prototype

```
FString FPreloadableArchive::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200453)

<a id="sym-1226852"></a>

## FPreloadableArchive::InitializeInternalAsync

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 116 · prototype

```
void FPreloadableArchive::InitializeInternalAsync(FCreateArchive && InCreateArchiveFunction,FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 InFlags,int64 PrimeSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200429)

Комментарий исходника

```
Helper function for InitializeAsync, sets up the asynchronous call to InitializeInternal
```

<a id="sym-1226853"></a>

## FPreloadableArchive::InitializeInternal

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 118 · prototype

```
void FPreloadableArchive::InitializeInternal(FCreateArchive && InCreateArchiveFunction,FCreateAsyncArchive && InCreateAsyncArchiveFunction,uint32 Flags,int64 PrimeSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200431)

Комментарий исходника

```
Helper function for InitializeAsync, called from a TaskGraph thread.
```

<a id="sym-1226854"></a>

## FPreloadableArchive::SerializeInternal

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 120 · prototype

```
void FPreloadableArchive::SerializeInternal(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200447)

<a id="sym-1226855"></a>

## FPreloadableArchive::PausePreload

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 122 · prototype

```
void FPreloadableArchive::PausePreload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200440)

<a id="sym-1226856"></a>

## FPreloadableArchive::ResumePreload

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 123 · prototype

```
void FPreloadableArchive::ResumePreload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200441)

<a id="sym-1226857"></a>

## FPreloadableArchive::ResumePreloadNonRecursive

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 124 · prototype

```
bool FPreloadableArchive::ResumePreloadNonRecursive()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200442)

<a id="sym-1226858"></a>

## FPreloadableArchive::OnReadComplete

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 125 · prototype

```
void FPreloadableArchive::OnReadComplete(bool bCanceled,IAsyncReadRequest * ReadRequest)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200444)

<a id="sym-1226859"></a>

## FPreloadableArchive::FreeRetiredRequests

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 126 · prototype

```
void FPreloadableArchive::FreeRetiredRequests()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200445)

<a id="sym-1226860"></a>

## FPreloadableArchive::SerializeSynchronously

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 127 · prototype

```
void FPreloadableArchive::SerializeSynchronously(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200448)

<a id="sym-1226861"></a>

## FPreloadableArchive::FSavedReadCompleteArguments::Set

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 177 · function

```
void FPreloadableArchive::FSavedReadCompleteArguments::Set(bool bInCanceled,IAsyncReadRequest * InReadRequest)
```

AST · строки 177–181

```
179 Записывает в bCanceled значение bInCanceled
180 Записывает в ReadRequest значение InReadRequest
```

<a id="sym-1226862"></a>

## FPreloadableArchive::FSavedReadCompleteArguments::Get

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 182 · function

```
void FPreloadableArchive::FSavedReadCompleteArguments::Get(bool & bOutCanceled,IAsyncReadRequest * & OutReadRequest)
```

AST · строки 182–187

```
184 Записывает в bOutCanceled значение bCanceled
185 Записывает в OutReadRequest значение ReadRequest
186 Записывает в ReadRequest значение nullptr
```

<a id="sym-1226863"></a>

## FPreloadableFile::FPreloadableFile

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 212 · prototype

```
FPreloadableFile::FPreloadableFile(FStringView FileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200454)

<a id="sym-1226864"></a>

## FPreloadableFile::InitializeAsync

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 215 · prototype

```
void FPreloadableFile::InitializeAsync(uint32 InFlags=Flags::None,int64 PrimeSize=DefaultPrimeSize)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200455)

Комментарий исходника

```
Initialize the FPreloadableFile asynchronously, performing FileOpen operations on another thread. Use IsInitialized or WaitForInitialization to check progress.
```

<a id="sym-1226865"></a>

## FPreloadableFile::TryRegister

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 224 · prototype

```
bool FPreloadableFile::TryRegister(const TSharedPtr<FPreloadableFile> & PreloadableFile)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200459)

Комментарий исходника

```
Try to register the given FPreloadableFile instance to handle the next call to TryTakeArchive for its FileName.
Will fail if the instance has not been initialized or if another instance has already registered for the Filename.
Return whether the instance is currently registered. Returns true if the instance was already registered.
Registered files are referenced-counted, and the reference will not be dropped until (1) (TryTakeArchive or UnRegister is called) and (2) (PreloadBytes mode only) the archive returned from TryTakeArchive is deleted.
```

<a id="sym-1226866"></a>

## FPreloadableFile::TryTakeArchive

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 231 · prototype

```
FArchive * FPreloadableFile::TryTakeArchive(const TCHAR * FileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200460)

Комментарий исходника

```
Look up an FPreloadableFile instance registered for the given FileName, and return an FArchive from it.
If found, removes the registration so no future call to TryTakeArchive can sue the same FArchive.
If the instance is in PreloadHandle mode, the Lower-Level FArchive will be detached from the FPreloadableFile and returned using DetachLowerLevel.
If the instance is in PreloadBytes mode, a ProxyArchive will be returned that forwards call to the FPreloadableFile instance.
```

<a id="sym-1226867"></a>

## FPreloadableFile::UnRegister

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 233 · prototype

```
bool FPreloadableFile::UnRegister(const TSharedPtr<FPreloadableFile> & PreloadableFile)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200461)

Комментарий исходника

```
Remove the FPreloadableFile instance if it is registered for its FileName. Returns whether the instance was registered.
```

<a id="sym-1226868"></a>

## FPreloadableArchiveProxy::FPreloadableArchiveProxy

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 248 · function

```
FPreloadableArchiveProxy::FPreloadableArchiveProxy(const TSharedPtr<FPreloadableArchive> & InArchive)
```

AST · строки 248–252

```
249 Инициализирует — :Archive(InArchive)
251 Вызывает check(Archive)
```

<a id="sym-1226869"></a>

## FPreloadableArchiveProxy::Seek

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 253 · function

```
void FPreloadableArchiveProxy::Seek(int64 InPos)
```

Передаёт управление Archive->Seek с аргументами InPos. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает Archive->Seek(InPos)
```

<a id="sym-1226870"></a>

## FPreloadableArchiveProxy::Tell

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 257 · function

```
int64 FPreloadableArchiveProxy::Tell()
```

Возвращает результат Archive->Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает Archive->Tell()
```

<a id="sym-1226871"></a>

## FPreloadableArchiveProxy::TotalSize

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 261 · function

```
int64 FPreloadableArchiveProxy::TotalSize()
```

Возвращает результат Archive->TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает Archive->TotalSize()
```

<a id="sym-1226872"></a>

## FPreloadableArchiveProxy::Close

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 265 · function

```
bool FPreloadableArchiveProxy::Close()
```

Возвращает результат Archive->Close без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Archive->Close()
```

<a id="sym-1226873"></a>

## FPreloadableArchiveProxy::Serialize

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 269 · function

```
void FPreloadableArchiveProxy::Serialize(void * V,int64 Length)
```

Передаёт управление Archive->Serialize с аргументами V, Length. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает Archive->Serialize(V, Length)
```

<a id="sym-1226874"></a>

## FPreloadableArchiveProxy::GetArchiveName

Source/Runtime/Core/Public/Misc/PreloadableFile.h, строка 273 · function

```
FString FPreloadableArchiveProxy::GetArchiveName() const
```

Возвращает результат Archive->GetArchiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Archive->GetArchiveName()
```

<a id="sym-1226875"></a>

## FQualifiedFrameTime::FQualifiedFrameTime

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 18 · function

```
FQualifiedFrameTime::FQualifiedFrameTime()
```

AST · строки 18–20

```
19 Инициализирует — : Time(0), Rate(24, 1)
20 Пустое тело функции.
```

<a id="sym-1226876"></a>

## FQualifiedFrameTime::FQualifiedFrameTime

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 25 · function

```
FQualifiedFrameTime::FQualifiedFrameTime(const FFrameTime & InTime,const FFrameRate & InRate)
```

AST · строки 25–27

```
26 Инициализирует — : Time(InTime), Rate(InRate)
27 Пустое тело функции.
```

<a id="sym-1226877"></a>

## FQualifiedFrameTime::FQualifiedFrameTime

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 32 · function

```
FQualifiedFrameTime::FQualifiedFrameTime(const FTimecode & InTimecode,const FFrameRate & InRate)
```

AST · строки 32–36

```
33 Инициализирует — : Time(InTimecode.ToFrameNumber(InRate), InTimecode.Subframe) , Rate(InRate)
35 Пустое тело функции.
```

<a id="sym-1226878"></a>

## FQualifiedFrameTime::AsSeconds

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 43 · function

```
double FQualifiedFrameTime::AsSeconds() const
```

AST · строки 43–46

```
45 Возвращает Time / Rate
```

<a id="sym-1226879"></a>

## FQualifiedFrameTime::ConvertTo

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 51 · function

```
FFrameTime FQualifiedFrameTime::ConvertTo(FFrameRate DesiredRate) const
```

Возвращает результат FFrameRate::TransformTime с аргументами Time, Rate, DesiredRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FFrameRate::TransformTime(Time, Rate, DesiredRate)
```

<a id="sym-1226880"></a>

## FQualifiedFrameTime::ToTimecode

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 62 · function

```
FTimecode FQualifiedFrameTime::ToTimecode() const
```

Возвращает результат FTimecode::FromFrameTime с аргументами Time, Rate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FTimecode::FromFrameTime(Time, Rate)
```

<a id="sym-1226881"></a>

## FQualifiedFrameTime::ToTimecode

Source/Runtime/Core/Public/Misc/QualifiedFrameTime.h, строка 75 · function

```
FTimecode FQualifiedFrameTime::ToTimecode(bool bDropFrame) const
```

Возвращает результат FTimecode::FromFrameTime с аргументами Time, Rate, bDropFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FTimecode::FromFrameTime(Time, Rate, bDropFrame)
```

<a id="sym-1226882"></a>

## LexToString

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 24 · function

```
const TCHAR * LexToString(EQueuedWorkPriority Priority)
```

AST · строки 24–45

```
26 Выбор ветви — switch (Priority)
28   Ветка EQueuedWorkPriority::Blocking
29     Возвращает TEXT("Blocking")
30   Ветка EQueuedWorkPriority::Highest
31     Возвращает TEXT("Highest")
32   Ветка EQueuedWorkPriority::High
33     Возвращает TEXT("High")
34   Ветка EQueuedWorkPriority::Normal
35     Возвращает TEXT("Normal")
36   Ветка EQueuedWorkPriority::Low
37     Возвращает TEXT("Low")
38   Ветка EQueuedWorkPriority::Lowest
39     Возвращает TEXT("Lowest")
40   Ветка EQueuedWorkPriority::Count
41   Ветка default
42     Вызывает check(false)
43     Возвращает TEXT("Unknown")
```

<a id="sym-1226883"></a>

## FThreadPoolPriorityQueue::FThreadPoolPriorityQueue

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 55 · prototype

```
FThreadPoolPriorityQueue::FThreadPoolPriorityQueue()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193856)

<a id="sym-1226884"></a>

## FThreadPoolPriorityQueue::Enqueue

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 60 · prototype

```
void FThreadPoolPriorityQueue::Enqueue(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193857)

Комментарий исходника

```
Enqueue a work item at specified priority
```

<a id="sym-1226885"></a>

## FThreadPoolPriorityQueue::Retract

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 65 · prototype

```
bool FThreadPoolPriorityQueue::Retract(IQueuedWork * InQueuedWork)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193858)

Комментарий исходника

```
Search and remove a queued work item from the list
```

<a id="sym-1226886"></a>

## FThreadPoolPriorityQueue::Dequeue

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 70 · prototype

```
IQueuedWork * FThreadPoolPriorityQueue::Dequeue(EQueuedWorkPriority * OutDequeuedWorkPriority=nullptr)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193859)

Комментарий исходника

```
Get the next work item in priority order.
```

<a id="sym-1226887"></a>

## FThreadPoolPriorityQueue::Peek

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 75 · prototype

```
IQueuedWork * FThreadPoolPriorityQueue::Peek(EQueuedWorkPriority * OutDequeuedWorkPriority=nullptr) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193860)

Комментарий исходника

```
Get the next work item in priority order without actually dequeuing.
```

<a id="sym-1226888"></a>

## FThreadPoolPriorityQueue::Reset

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 80 · prototype

```
void FThreadPoolPriorityQueue::Reset()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193861)

Комментарий исходника

```
Empty the queue.
```

<a id="sym-1226889"></a>

## FThreadPoolPriorityQueue::Num

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 85 · function

```
int32 FThreadPoolPriorityQueue::Num() const
```

AST · строки 85–85

```
85 Возвращает NumQueuedWork
```

<a id="sym-1226890"></a>

## FThreadPoolPriorityQueue::Sort

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 90 · prototype

```
void FThreadPoolPriorityQueue::Sort(EQueuedWorkPriority InPriorityBucket,TFunctionRef<bool (const IQueuedWork * A,const IQueuedWork * B)> Predicate)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193862)

Комментарий исходника

```
Sort Priority Bucket given Predicate
```

<a id="sym-1226891"></a>

## FQueuedThreadPool::Create

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 116 · prototype

```
bool FQueuedThreadPool::Create(uint32 InNumQueuedThreads,uint32 StackSize=(32* 1024),EThreadPriority ThreadPriority=TPri_Normal,const TCHAR * Name=TEXT ("UnknownThreadPool"))
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226892"></a>

## FQueuedThreadPool::CreateForkable

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 129 · function

```
bool FQueuedThreadPool::CreateForkable(uint32 InNumQueuedThreads,uint32 StackSize=(32* 1024),EThreadPriority ThreadPriority=TPri_Normal,const TCHAR * Name=TEXT ("UnknownThreadPool"))
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–132

```
131 Возвращает false
```

<a id="sym-1226893"></a>

## FQueuedThreadPool::Destroy

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 135 · prototype

```
void FQueuedThreadPool::Destroy()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226894"></a>

## FQueuedThreadPool::AddQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 145 · prototype

```
void FQueuedThreadPool::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InQueuedWorkPriority=EQueuedWorkPriority::Normal)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226895"></a>

## FQueuedThreadPool::RetractQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 154 · prototype

```
bool FQueuedThreadPool::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226896"></a>

## FQueuedThreadPool::GetNumThreads

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 159 · prototype

```
int32 FQueuedThreadPool::GetNumThreads() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1226897"></a>

## FQueuedThreadPool::FQueuedThreadPool

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 162 · prototype

```
FQueuedThreadPool::FQueuedThreadPool()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193882)

<a id="sym-1226898"></a>

## FQueuedThreadPool::~FQueuedThreadPool

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 163 · prototype

```
FQueuedThreadPool::~FQueuedThreadPool()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193883)

<a id="sym-1226899"></a>

## FQueuedThreadPool::Allocate

Source/Runtime/Core/Public/Misc/QueuedThreadPool.h, строка 172 · prototype

```
FQueuedThreadPool * FQueuedThreadPool::Allocate()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193881)

Комментарий исходника

```
Allocates a thread pool

@return A new thread pool.
```

<a id="sym-1226900"></a>

## __anona6acb26b0102

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 36 · function

```
__anona6acb26b0102(EQueuedWorkPriority InPriority)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает InPriority
```

<a id="sym-1226901"></a>

## FQueuedThreadPoolWrapper::FQueuedThreadPoolWrapper

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 51 · prototype

```
FQueuedThreadPoolWrapper::FQueuedThreadPoolWrapper(FQueuedThreadPool * InWrappedQueuedThreadPool,int32 InMaxConcurrency=-1,TFunction<EQueuedWorkPriority (EQueuedWorkPriority)> InPriorityMapper=DefaultQueuedWorkPriorityWrapper)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200464)

Комментарий исходника

```
InWrappedQueuedThreadPool  Underlying thread pool to schedule task to.
InMaxConcurrency           Maximum number of concurrent tasks allowed, -1 will limit concurrency to number of threads available in the underlying thread pool.
InPriorityMapper           Thread-safe function used to map any priority from this Queue to the priority that should be used when scheduling the task on the underlying thread pool.
```

<a id="sym-1226902"></a>

## FQueuedThreadPoolWrapper::Pause

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 57 · prototype

```
void FQueuedThreadPoolWrapper::Pause()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200469)

Комментарий исходника

```
Queued task are not scheduled against the wrapped thread-pool until resumed
```

<a id="sym-1226903"></a>

## FQueuedThreadPoolWrapper::Resume

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 62 · prototype

```
void FQueuedThreadPoolWrapper::Resume(int32 InNumQueuedWork=-1)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200470)

Комментарий исходника

```
Resume a specified amount of queued work, or -1 to unpause.
```

<a id="sym-1226904"></a>

## FQueuedThreadPoolWrapper::SetMaxConcurrency

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 67 · prototype

```
void FQueuedThreadPoolWrapper::SetMaxConcurrency(int32 MaxConcurrency=-1)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200468)

Комментарий исходника

```
Dynamically adjust the maximum number of concurrent tasks, -1 for unlimited.
```

<a id="sym-1226905"></a>

## FQueuedThreadPoolWrapper::GetEstimatedMemory

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 72 · function

```
int64 FQueuedThreadPoolWrapper::GetEstimatedMemory() const
```

AST · строки 72–75

```
74 Возвращает -1ll
```

<a id="sym-1226906"></a>

## FQueuedThreadPoolWrapper::AddQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 77 · prototype

```
void FQueuedThreadPoolWrapper::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200471)

<a id="sym-1226907"></a>

## FQueuedThreadPoolWrapper::RetractQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 78 · prototype

```
bool FQueuedThreadPoolWrapper::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200472)

<a id="sym-1226908"></a>

## FQueuedThreadPoolWrapper::GetNumThreads

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 79 · prototype

```
int32 FQueuedThreadPoolWrapper::GetNumThreads() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200473)

<a id="sym-1226909"></a>

## FQueuedThreadPoolWrapper::GetCurrentConcurrency

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 80 · function

```
int32 FQueuedThreadPoolWrapper::GetCurrentConcurrency() const
```

Возвращает результат CurrentConcurrency.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает CurrentConcurrency.load(std::memory_order_relaxed)
```

<a id="sym-1226910"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 86 · prototype

```
FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200462)

<a id="sym-1226911"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 88 · prototype

```
FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork(const FScheduledWork &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226912"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::operator =

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 89 · prototype

```
FScheduledWork & FQueuedThreadPoolWrapper::FScheduledWork::operator =(const FScheduledWork &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1226913"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 91 · prototype

```
FQueuedThreadPoolWrapper::FScheduledWork::FScheduledWork(const FScheduledWork &&)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1226914"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::operator =

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 92 · prototype

```
FScheduledWork & FQueuedThreadPoolWrapper::FScheduledWork::operator =(const FScheduledWork &&)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1226915"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetDebugName

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 96 · function

```
const TCHAR * FQueuedThreadPoolWrapper::FScheduledWork::GetDebugName() const
```

AST · строки 96–107

```
99 Если ( Work )
101   Возвращает Work->GetDebugName()
103 Иначе
105   Возвращает TEXT("FScheduledWork")
```

<a id="sym-1226916"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::DoThreadedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 109 · function

```
void FQueuedThreadPoolWrapper::FScheduledWork::DoThreadedWork()
```

AST · строки 109–122

```
116 Объявляет — FExecutionResourceContextScope ExecutionContextScope(this);
118 Вызывает Work->DoThreadedWork()
121 Вызывает Release()
```

<a id="sym-1226917"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::AddRef

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 124 · function

```
void FQueuedThreadPoolWrapper::FScheduledWork::AddRef() const
```

Передаёт управление NumRefs.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает NumRefs.Increment()
```

<a id="sym-1226918"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::Release

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 129 · function

```
FReturnedRefCountValue FQueuedThreadPoolWrapper::FScheduledWork::Release() const
```

AST · строки 129–142

```
131 Объявляет — uint32 Refs = uint32(NumRefs.Decrement());
136 Если (Refs == 0)
138   Вызывает ParentPool->Schedule(const_cast<FScheduledWork*>(this))
141 Возвращает FReturnedRefCountValue{ Refs }
```

<a id="sym-1226919"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetRefCount

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 144 · function

```
FReturnedRefCountValue FQueuedThreadPoolWrapper::FScheduledWork::GetRefCount() const
```

AST · строки 144–147

```
146 Возвращает FReturnedRefCountValue{ static_cast<uint32>(NumRefs.GetValue()) }
```

<a id="sym-1226920"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::Assign

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 149 · function

```
void FQueuedThreadPoolWrapper::FScheduledWork::Assign(FQueuedThreadPoolWrapper * InParentPool,IQueuedWork * InWork,EQueuedWorkPriority InPriority)
```

AST · строки 149–156

```
151 Вызывает check(NumRefs.GetValue() == 0)
152 Записывает в ParentPool значение InParentPool
153 Записывает в Work значение InWork
154 Записывает в Priority значение InPriority
155 Вызывает AddRef()
```

<a id="sym-1226921"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::Abandon

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 158 · function

```
void FQueuedThreadPoolWrapper::FScheduledWork::Abandon()
```

AST · строки 158–163

```
160 Вызывает Work->Abandon()
162 Вызывает Release()
```

<a id="sym-1226922"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetQueuedWorkFlags

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 165 · function

```
EQueuedWorkFlags FQueuedThreadPoolWrapper::FScheduledWork::GetQueuedWorkFlags() const
```

Возвращает результат Work->GetQueuedWorkFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Work->GetQueuedWorkFlags()
```

<a id="sym-1226923"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetRequiredMemory

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 170 · function

```
int64 FQueuedThreadPoolWrapper::FScheduledWork::GetRequiredMemory() const
```

Возвращает результат Work->GetRequiredMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Work->GetRequiredMemory()
```

<a id="sym-1226924"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetInnerWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 175 · function

```
IQueuedWork * FQueuedThreadPoolWrapper::FScheduledWork::GetInnerWork() const
```

AST · строки 175–178

```
177 Возвращает Work
```

<a id="sym-1226925"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::GetPriority

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 180 · function

```
EQueuedWorkPriority FQueuedThreadPoolWrapper::FScheduledWork::GetPriority() const
```

AST · строки 180–183

```
182 Возвращает Priority
```

<a id="sym-1226926"></a>

## FQueuedThreadPoolWrapper::FScheduledWork::Reset

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 185 · function

```
void FQueuedThreadPoolWrapper::FScheduledWork::Reset()
```

Выполняет присваивание Work из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в Work значение nullptr
```

<a id="sym-1226927"></a>

## FQueuedThreadPoolWrapper::GetMaxConcurrency

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 204 · function

```
int32 FQueuedThreadPoolWrapper::GetMaxConcurrency() const
```

Возвращает результат MaxConcurrency.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает MaxConcurrency.load(std::memory_order_relaxed)
```

<a id="sym-1226928"></a>

## FQueuedThreadPoolWrapper::OnScheduled

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 207 · function

```
void FQueuedThreadPoolWrapper::OnScheduled(const IQueuedWork *)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1226929"></a>

## FQueuedThreadPoolWrapper::OnUnscheduled

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 210 · function

```
void FQueuedThreadPoolWrapper::OnUnscheduled(const IQueuedWork *)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1226930"></a>

## FQueuedThreadPoolWrapper::AllocateScheduledWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 213 · function

```
FScheduledWork * FQueuedThreadPoolWrapper::AllocateScheduledWork()
```

AST · строки 213–213

```
213 Возвращает new FScheduledWork()
```

<a id="sym-1226931"></a>

## FQueuedThreadPoolWrapper::CanSchedule

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 216 · prototype

```
bool FQueuedThreadPoolWrapper::CanSchedule(EQueuedWorkPriority Priority) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200475)

Комментарий исходника

```
Can be overridden to ignore specific priority levels if required.
```

<a id="sym-1226932"></a>

## FQueuedThreadPoolWrapper::AllocateWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 218 · prototype

```
FScheduledWork * FQueuedThreadPoolWrapper::AllocateWork(IQueuedWork * InnerWork,EQueuedWorkPriority Priority)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200476)

<a id="sym-1226933"></a>

## FQueuedThreadPoolWrapper::Create

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 219 · prototype

```
bool FQueuedThreadPoolWrapper::Create(uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200466)

<a id="sym-1226934"></a>

## FQueuedThreadPoolWrapper::Destroy

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 220 · prototype

```
void FQueuedThreadPoolWrapper::Destroy()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200467)

<a id="sym-1226935"></a>

## FQueuedThreadPoolWrapper::Schedule

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 221 · prototype

```
void FQueuedThreadPoolWrapper::Schedule(FScheduledWork * Work=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200478)

<a id="sym-1226936"></a>

## FQueuedThreadPoolWrapper::ReleaseWorkNoLock

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 222 · prototype

```
void FQueuedThreadPoolWrapper::ReleaseWorkNoLock(FScheduledWork * Work)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200474)

<a id="sym-1226937"></a>

## FQueuedThreadPoolWrapper::TryRetractWorkNoLock

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 223 · prototype

```
bool FQueuedThreadPoolWrapper::TryRetractWorkNoLock(EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200477)

<a id="sym-1226938"></a>

## FQueuedThreadPoolDynamicWrapper::FQueuedThreadPoolDynamicWrapper

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 250 · function

```
FQueuedThreadPoolDynamicWrapper::FQueuedThreadPoolDynamicWrapper(FQueuedThreadPool * InWrappedQueuedThreadPool,int32 InMaxConcurrency=-1,TFunction<EQueuedWorkPriority (EQueuedWorkPriority)> InPriorityMapper=DefaultQueuedWorkPriorityWrapper)
```

AST · строки 250–253

```
251 Инициализирует — : FQueuedThreadPoolWrapper(InWrappedQueuedThreadPool, InMaxConcurrency, InPriorityMapper)
252 Пустое тело функции.
```

<a id="sym-1226939"></a>

## FQueuedThreadPoolDynamicWrapper::AddQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 255 · function

```
void FQueuedThreadPoolDynamicWrapper::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

Передаёт управление FQueuedThreadPoolWrapper::AddQueuedWork с аргументами InQueuedWork, EQueuedWorkPriority::Normal. Сам вызов записан как отдельная инструкция.

AST · строки 255–259

```
258 Вызывает FQueuedThreadPoolWrapper::AddQueuedWork(InQueuedWork, EQueuedWorkPriority::Normal)
```

<a id="sym-1226940"></a>

## FQueuedThreadPoolDynamicWrapper::Sort

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 264 · function

```
void FQueuedThreadPoolDynamicWrapper::Sort(TFunctionRef<bool (const IQueuedWork * Lhs,const IQueuedWork * Rhs)> Predicate)
```

AST · строки 264–268

```
266 Объявляет — FScopeLock ScopeLock(&Lock);
267 Вызывает QueuedWork.Sort(EQueuedWorkPriority::Normal, Predicate)
```

<a id="sym-1226941"></a>

## FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 279 · function

```
FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper(TFunction<ENamedThreads::Type (EQueuedWorkPriority)> InPriorityMapper=nullptr)
```

AST · строки 279–291

```
280 Инициализирует — : TaskCount(0) , bIsExiting(0)
283 Если (InPriorityMapper)
285   Записывает в PriorityMapper значение InPriorityMapper
287 Иначе
289   Записывает в PriorityMapper значение [this](EQueuedWorkPriority InPriority) { return GetDefaultPriorityMapping(InPriority); }
```

<a id="sym-1226942"></a>

## FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper::__anona6acb26b0202

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 289 · function

```
FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper::__anona6acb26b0202(EQueuedWorkPriority InPriority)
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Возвращает GetDefaultPriorityMapping(InPriority)
```

<a id="sym-1226943"></a>

## FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 296 · function

```
FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper(ENamedThreads::Type InDesiredThread)
```

AST · строки 296–301

```
297 Инициализирует — : TaskCount(0) , bIsExiting(0)
300 Записывает в PriorityMapper значение [InDesiredThread](EQueuedWorkPriority InPriority) { return InDesiredThread; }
```

<a id="sym-1226944"></a>

## FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper::__anona6acb26b0302

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 300 · function

```
FQueuedThreadPoolTaskGraphWrapper::FQueuedThreadPoolTaskGraphWrapper::__anona6acb26b0302(EQueuedWorkPriority InPriority)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [InDesiredThread]
300 Возвращает InDesiredThread
```

<a id="sym-1226945"></a>

## FQueuedThreadPoolTaskGraphWrapper::~FQueuedThreadPoolTaskGraphWrapper

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 303 · function

```
FQueuedThreadPoolTaskGraphWrapper::~FQueuedThreadPoolTaskGraphWrapper()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает Destroy()
```

<a id="sym-1226946"></a>

## FQueuedThreadPoolTaskGraphWrapper::AddQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 308 · function

```
void FQueuedThreadPoolTaskGraphWrapper::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

AST · строки 308–323

```
310 Вызывает check(bIsExiting == false)
311 Операция — TaskCount++
312 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this, InQueuedWork](ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent) { FMemMark Mark(FMemStack::Get()); InQueuedWork->DoThreadedWork(); OnTaskCompleted(InQueuedWork); }, QUICK_USE_CYCLE_STAT(FQueuedThreadPoolTaskGraphWrapper, STATGROUP_ThreadPoolAsyncTasks), nullptr, PriorityMapper(InPriority) )
```

<a id="sym-1226947"></a>

## FQueuedThreadPoolTaskGraphWrapper::AddQueuedWork::__anona6acb26b0402

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 314 · function

```
FQueuedThreadPoolTaskGraphWrapper::AddQueuedWork::__anona6acb26b0402(ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent)
```

Лямбда AST · строки 314–318

```
313 Захват лямбды — [this, InQueuedWork]
315 Объявляет — FMemMark Mark(FMemStack::Get());
316 Вызывает InQueuedWork->DoThreadedWork()
317 Вызывает OnTaskCompleted(InQueuedWork)
```

<a id="sym-1226948"></a>

## FQueuedThreadPoolTaskGraphWrapper::RetractQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 325 · function

```
bool FQueuedThreadPoolTaskGraphWrapper::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–329

```
328 Возвращает false
```

<a id="sym-1226949"></a>

## FQueuedThreadPoolTaskGraphWrapper::OnTaskCompleted

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 331 · function

```
void FQueuedThreadPoolTaskGraphWrapper::OnTaskCompleted(IQueuedWork * InQueuedWork)
```

AST · строки 331–337

```
333 Если (--TaskCount == 0 && bIsExiting)
335   Вызывает Finished.Notify()
```

<a id="sym-1226950"></a>

## FQueuedThreadPoolTaskGraphWrapper::GetNumThreads

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 339 · function

```
int32 FQueuedThreadPoolTaskGraphWrapper::GetNumThreads() const
```

AST · строки 339–342

```
341 Возвращает FTaskGraphInterface::Get().GetNumWorkerThreads()
```

<a id="sym-1226951"></a>

## FQueuedThreadPoolTaskGraphWrapper::GetDefaultPriorityMapping

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 344 · function

```
ENamedThreads::Type FQueuedThreadPoolTaskGraphWrapper::GetDefaultPriorityMapping(EQueuedWorkPriority InQueuedWorkPriority)
```

AST · строки 344–356

```
346 Объявляет — ENamedThreads::Type DesiredThread = ENamedThreads::AnyNormalThreadNormalTask;
347 Если (InQueuedWorkPriority > EQueuedWorkPriority::Normal)
349   Записывает в DesiredThread значение ENamedThreads::AnyBackgroundThreadNormalTask
351 Иначе
351   Если (InQueuedWorkPriority < EQueuedWorkPriority::Normal)
353     Записывает в DesiredThread значение ENamedThreads::AnyHiPriThreadNormalTask
355 Возвращает DesiredThread
```

<a id="sym-1226952"></a>

## FQueuedThreadPoolTaskGraphWrapper::Create

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 358 · function

```
bool FQueuedThreadPoolTaskGraphWrapper::Create(uint32 InNumQueuedThreads,uint32 StackSize,EThreadPriority ThreadPriority,const TCHAR * Name)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 358–361

```
360 Возвращает true
```

<a id="sym-1226953"></a>

## FQueuedThreadPoolTaskGraphWrapper::Destroy

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 363 · function

```
void FQueuedThreadPoolTaskGraphWrapper::Destroy()
```

AST · строки 363–371

```
365 Записывает в bIsExiting значение true
367 Если (TaskCount != 0)
369   Вызывает Finished.Wait()
```

<a id="sym-1226954"></a>

## FQueuedLowLevelThreadPool::FQueuedWorkInternalData::Retract

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 388 · function

```
bool FQueuedLowLevelThreadPool::FQueuedWorkInternalData::Retract()
```

Возвращает результат Task.TryCancel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает Task.TryCancel()
```

<a id="sym-1226955"></a>

## FQueuedLowLevelThreadPool::FQueuedLowLevelThreadPool

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 397 · function

```
FQueuedLowLevelThreadPool::FQueuedLowLevelThreadPool(TFunction<EQueuedWorkPriority (EQueuedWorkPriority)> InPriorityMapper=DefaultQueuedWorkPriorityWrapper,LowLevelTasks::FScheduler * InScheduler=& LowLevelTasks::FScheduler::Get ())
```

AST · строки 397–400

```
398 Инициализирует — : Scheduler(InScheduler), PriorityMapper(InPriorityMapper)
399 Пустое тело функции.
```

<a id="sym-1226956"></a>

## FQueuedLowLevelThreadPool::~FQueuedLowLevelThreadPool

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 402 · function

```
FQueuedLowLevelThreadPool::~FQueuedLowLevelThreadPool()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает Destroy()
```

<a id="sym-1226957"></a>

## FQueuedLowLevelThreadPool::operator new

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 407 · function

```
void * FQueuedLowLevelThreadPool::operator new(size_t size)
```

Возвращает результат FMemory::Malloc с аргументами size, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает FMemory::Malloc(size, 128)
```

<a id="sym-1226958"></a>

## FQueuedLowLevelThreadPool::operator delete

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 412 · function

```
void FQueuedLowLevelThreadPool::operator delete(void * ptr)
```

Передаёт управление FMemory::Free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает FMemory::Free(ptr)
```

<a id="sym-1226959"></a>

## FQueuedLowLevelThreadPool::Pause

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 420 · function

```
void FQueuedLowLevelThreadPool::Pause()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 420–423

```
422 Записывает в bIsPaused значение true
```

<a id="sym-1226960"></a>

## FQueuedLowLevelThreadPool::Resume

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 428 · function

```
void FQueuedLowLevelThreadPool::Resume(int32 InNumQueuedWork=-1)
```

AST · строки 428–448

```
430 Цикл — for (uint32 i = 0; i < uint32(InNumQueuedWork); i++)
432   Объявляет — FQueuedWorkInternalData* QueuedWork = Dequeue();
433   Если (!QueuedWork)
435     Выходит из ближайшего цикла или switch — break;
437   Вызывает TaskCount.fetch_add(1, std::memory_order_acquire)
438   Вызывает verifySlow(Scheduler->TryLaunch(QueuedWork->Task, LowLevelTasks::EQueuePreference::GlobalQueuePreference))
441 Если (InNumQueuedWork == -1)
443   Записывает в bIsPaused значение false
446 Объявляет — bool bWakeUpWorker = true;
447 Вызывает ScheduleTasks(bWakeUpWorker)
```

<a id="sym-1226961"></a>

## FQueuedLowLevelThreadPool::ScheduleTasks

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 451 · function

```
void FQueuedLowLevelThreadPool::ScheduleTasks(bool & bWakeUpWorker)
```

AST · строки 451–467

```
453 Цикл с условием — while (!bIsPaused)
455   Объявляет — FQueuedWorkInternalData* QueuedWork = Dequeue();
456   Если (QueuedWork)
458     Вызывает verifySlow(Scheduler->TryLaunch(QueuedWork->Task, bWakeUpWorker ? LowLevelTasks::EQueuePreference::GlobalQueuePreference : LowLevelTasks::EQueuePreference::LocalQueuePreference, bWakeUpWorker))
459     Вызывает TaskCount.fetch_add(1, std::memory_order_acquire)
460     Записывает в bWakeUpWorker значение true
462   Иначе
464     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1226962"></a>

## FQueuedLowLevelThreadPool::FinalizeExecution

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 469 · function

```
void FQueuedLowLevelThreadPool::FinalizeExecution()
```

AST · строки 469–480

```
471 Если (TaskCount.fetch_sub(1, std::memory_order_release) == 1 && bIsExiting)
473   Вызывает Finished.Notify()
475 Иначе
477   Объявляет — bool bWakeUpWorker = false;
478   Вызывает ScheduleTasks(bWakeUpWorker)
```

<a id="sym-1226963"></a>

## FQueuedLowLevelThreadPool::AddQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 482 · function

```
void FQueuedLowLevelThreadPool::AddQueuedWork(IQueuedWork * InQueuedWork,EQueuedWorkPriority InPriority=EQueuedWorkPriority::Normal)
```

AST · строки 482–509

```
484 Вызывает check(bIsExiting == false)
486 Объявляет — FQueuedWorkInternalData* QueuedWorkInternalData = new FQueuedWorkInternalData();
487 Записывает в InQueuedWork->InternalData значение QueuedWorkInternalData
488 Объявляет — EQueuedWorkPriority Priority = PriorityMapper(InPriority);
490 Объявляет — LowLevelTasks::ETaskPriority TaskPriorityMapper[int(EQueuedWorkPriority::Count)] = { LowLevelTasks::ETaskPriority::High, LowLevelTasks::ETaskPriority::High, LowLevelTasks::ETaskPriority::BackgroundHigh, LowLevelTasks::ETaskPriority::BackgroundNormal, LowLevelTasks::ETaskPriority::BackgroundLow, LowLevelTasks::ETaskPriority::BackgroundLow };
491 Объявляет — LowLevelTasks::ETaskPriority TaskPriority = TaskPriorityMapper[int(Priority)];
492 Объявляет — LowLevelTasks::ETaskFlags Flags = (InQueuedWork->GetQueuedWorkFlags() & EQueuedWorkFlags::DoNotRunInsideBusyWait) == EQueuedWorkFlags::None ? LowLevelTasks::ETaskFlags::DefaultFlags : (LowLevelTasks::ETaskFlags::DefaultFlags & ~LowLevelTasks::ETaskFlags::AllowBusyWaiting);
494 Вызывает QueuedWorkInternalData->Task.Init(TEXT("FQueuedLowLevelThreadPoolTask"), TaskPriority, [InQueuedWork, InternalData = InQueuedWork->InternalData, Deleter = LowLevelTasks::TDeleter<FQueuedLowLevelThreadPool, &FQueuedLowLevelThreadPool::FinalizeExecution>{ this }] { FMemMark Mark(FMemStack::Get()); InQueuedWork->DoThreadedWork(); }, Flags)
500 Если (!bIsPaused)
502   Вызывает TaskCount.fetch_add(1, std::memory_order_acquire)
503   Вызывает verifySlow(Scheduler->TryLaunch(QueuedWorkInternalData->Task, LowLevelTasks::EQueuePreference::GlobalQueuePreference))
505 Иначе
507   Вызывает Enqueue(Priority, QueuedWorkInternalData)
```

<a id="sym-1226964"></a>

## FQueuedLowLevelThreadPool::AddQueuedWork::__anona6acb26b0502

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 495 · function

```
FQueuedLowLevelThreadPool::AddQueuedWork::__anona6acb26b0502
```

Лямбда AST · строки 495–498

```
494 Захват лямбды — [InQueuedWork, InternalData = InQueuedWork->InternalData, Deleter = LowLevelTasks::TDeleter<FQueuedLowLevelThreadPool, &FQueuedLowLevelThreadPool::FinalizeExecution>{ this }]
496 Объявляет — FMemMark Mark(FMemStack::Get());
497 Вызывает InQueuedWork->DoThreadedWork()
```

<a id="sym-1226965"></a>

## FQueuedLowLevelThreadPool::RetractQueuedWork

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 511 · function

```
bool FQueuedLowLevelThreadPool::RetractQueuedWork(IQueuedWork * InQueuedWork)
```

AST · строки 511–523

```
513 Объявляет — bool bCancelled = false;
514 Если (InQueuedWork->InternalData.IsValid())
516   Записывает в bCancelled значение InQueuedWork->InternalData->Retract()
517   Записывает в InQueuedWork->InternalData значение nullptr
520 Объявляет — bool bWakeUpWorker = true;
521 Вызывает ScheduleTasks(bWakeUpWorker)
522 Возвращает bCancelled
```

<a id="sym-1226966"></a>

## FQueuedLowLevelThreadPool::GetNumThreads

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 525 · function

```
int32 FQueuedLowLevelThreadPool::GetNumThreads() const
```

Возвращает результат Scheduler->GetNumWorkers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает Scheduler->GetNumWorkers()
```

<a id="sym-1226967"></a>

## FQueuedLowLevelThreadPool::Create

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 531 · function

```
bool FQueuedLowLevelThreadPool::Create(uint32 InNumQueuedThreads,uint32 InStackSize,EThreadPriority InThreadPriority,const TCHAR * InName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 531–534

```
533 Возвращает true
```

<a id="sym-1226968"></a>

## FQueuedLowLevelThreadPool::Destroy

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 536 · function

```
void FQueuedLowLevelThreadPool::Destroy()
```

AST · строки 536–557

```
538 Записывает в bIsExiting значение true
540 Цикл с условием — while (true)
542   Объявляет — FQueuedWorkInternalData* QueuedWork = Dequeue();
543   Если (!QueuedWork)
545     Выходит из ближайшего цикла или switch — break;
548   Вызывает verify(QueuedWork->Retract())
549   Операция — TaskCount++
550   Вызывает verifySlow(Scheduler->TryLaunch(QueuedWork->Task, LowLevelTasks::EQueuePreference::GlobalQueuePreference))
553 Если (TaskCount != 0)
555   Вызывает Finished.Wait()
```

<a id="sym-1226969"></a>

## FQueuedLowLevelThreadPool::Dequeue

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 562 · function

```
FQueuedWorkInternalData * FQueuedLowLevelThreadPool::Dequeue()
```

AST · строки 562–573

```
564 Цикл — for (int32 i = 0; i < int32(EQueuedWorkPriority::Count); i++)
566   Объявляет — FQueuedWorkInternalData* QueuedWork = PendingWork[i].dequeue();
567   Если (QueuedWork)
569     Возвращает QueuedWork
572 Возвращает nullptr
```

<a id="sym-1226970"></a>

## FQueuedLowLevelThreadPool::Enqueue

Source/Runtime/Core/Public/Misc/QueuedThreadPoolWrapper.h, строка 575 · function

```
void FQueuedLowLevelThreadPool::Enqueue(EQueuedWorkPriority Priority,FQueuedWorkInternalData * Item)
```

AST · строки 575–578

```
577 Вызывает PendingWork[int32(Priority)].enqueue(Item)
```

<a id="sym-1226971"></a>

## UE::TRWSpinLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 23 · prototype

```
UE::TRWSpinLock::UE_NONCOPYABLE(TRWSpinLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1226972"></a>

## UE::TRWSpinLock::TRWSpinLock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 25 · prototype

```
UE::TRWSpinLock::TRWSpinLock()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1226973"></a>

## UE::TRWSpinLock::TryWriteLock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 27 · function

```
bool UE::TRWSpinLock::TryWriteLock()
```

AST · строки 27–31

```
29 Объявляет — SizeType Expected = 0;
30 Возвращает Lock.compare_exchange_strong(Expected, TNumericLimits<SizeType>::Max(), std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1226974"></a>

## UE::TRWSpinLock::WriteLock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 33 · function

```
void UE::TRWSpinLock::WriteLock()
```

AST · строки 33–43

```
35 Цикл с условием — while (!TryWriteLock())
38   Цикл с условием — while (Lock.load(std::memory_order_relaxed) != 0)
40     Вызывает FPlatformProcess::Yield()
```

<a id="sym-1226975"></a>

## UE::TRWSpinLock::WriteUnlock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 45 · function

```
void UE::TRWSpinLock::WriteUnlock()
```

Передаёт управление Lock.store с аргументами 0, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Lock.store(0, std::memory_order_release)
```

<a id="sym-1226976"></a>

## UE::TRWSpinLock::TryReadLock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 50 · function

```
bool UE::TRWSpinLock::TryReadLock()
```

AST · строки 50–60

```
52 Объявляет — SizeType LocalValue = Lock.load(std::memory_order_relaxed);
54 Если (LocalValue >= TNumericLimits<SizeType>::Max() - 1)
56   Возвращает false
59 Возвращает Lock.compare_exchange_strong(LocalValue, LocalValue + 1, std::memory_order_acquire, std::memory_order_relaxed)
```

<a id="sym-1226977"></a>

## UE::TRWSpinLock::ReadUnlock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 62 · function

```
void UE::TRWSpinLock::ReadUnlock()
```

Передаёт управление Lock.fetch_sub с аргументами 1, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Lock.fetch_sub(1, std::memory_order_release)
```

<a id="sym-1226978"></a>

## UE::TRWSpinLock::ReadLock

Source/Runtime/Core/Public/Misc/RWSpinLock.h, строка 67 · function

```
void UE::TRWSpinLock::ReadLock()
```

AST · строки 67–73

```
69 Цикл с условием — while (!TryReadLock())
71   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1226979"></a>

## TRangeAllocator::FChunk::FRange::FRange

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 102 · function

```
TRangeAllocator::FChunk::FRange::FRange(uint16 InOffsetMultiplier,uint16 InSizeMultiplier)
```

AST · строки 102–105

```
103 Инициализирует — : OffsetMultiplier(InOffsetMultiplier) , SizeMultiplier(InSizeMultiplier)
105 Пустое тело функции.
```

<a id="sym-1226980"></a>

## TRangeAllocator::FChunk::FChunk

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 120 · function

```
TRangeAllocator::FChunk::FChunk(const FRangeAllocator & Allocator)
```

AST · строки 120–125

```
121 Инициализирует — : FChunkModifier(Allocator) , InfoIndex(INDEX_NONE)
124 Вызывает FreeRanges.Add(FRange(0, Allocator.ChunkSize / MinAlignment))
```

<a id="sym-1226981"></a>

## TRangeAllocator::FChunk::Alloc

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 127 · function

```
SIZE_T TRangeAllocator::FChunk::Alloc(uint32 InSize,uint32 InAlignment,uint16 & InOutMaxFreeRangeSize,uint16 & OutOffset,uint16 & OutSize)
```

AST · строки 127–193

```
129 Объявляет — bool bMaxRangeSizeDirty = false;
130 Объявляет — uint16 NewMaxFreeRangeSize = 0;
131 Вызывает Check(InSize / MinAlignment <= UINT16_MAX)
132 Объявляет — const uint16 Size = uint16(InSize / MinAlignment);
133 Вызывает Check(InAlignment >= MinAlignment && InAlignment / MinAlignment <= UINT16_MAX)
134 Объявляет — const uint16 Alignment = uint16(InAlignment / MinAlignment);
135 Объявляет — SIZE_T OffsetInChunk = 0;
138 Вызывает Check(FreeRanges.Num() > 0)
139 Объявляет — int32 Index = 0;
140 Цикл — for (; Index < FreeRanges.Num(); ++Index)
142   Объявляет — FRange& Range = FreeRanges[Index];
143   Объявляет — const uint16 Start = Range.OffsetMultiplier;
144   Объявляет — const uint16 AlignedStart = Align(Start, Alignment);
145   Объявляет — const uint16 Padding = AlignedStart - Start;
146   Вызывает Check((uint32)Padding + (uint32)Size <= (uint32)UINT16_MAX)
147   Объявляет — const uint16 RequiredSize = Padding + Size;
148   Если (Range.SizeMultiplier >= RequiredSize)
150     Объявляет — const uint16 RemainingSize = Range.SizeMultiplier - RequiredSize;
151     Записывает в bMaxRangeSizeDirty значение Range.SizeMultiplier == InOutMaxFreeRangeSize
152     Записывает в OffsetInChunk значение (SIZE_T)AlignedStart * MinAlignment
153     Записывает в OutOffset значение Range.OffsetMultiplier
154     Записывает в OutSize значение RequiredSize
155     Если (!RemainingSize)
157       Вызывает FreeRanges.RemoveAt(Index, EAllowShrinking::No)
159     Иначе
161       Обновляет Range.OffsetMultiplier операцией += с RequiredSize
162       Записывает в Range.SizeMultiplier значение RemainingSize
163       Записывает в NewMaxFreeRangeSize значение FMath::Max(NewMaxFreeRangeSize, Range.SizeMultiplier)
166     Если (!bMaxRangeSizeDirty)
168       Возвращает AdjustAllocation(OffsetInChunk)
170     Операция — ++Index
171     Выходит из ближайшего цикла или switch — break;
173   Иначе
175     Записывает в NewMaxFreeRangeSize значение FMath::Max(NewMaxFreeRangeSize, Range.SizeMultiplier)
180 Если (bMaxRangeSizeDirty)
182   Цикл — for (; Index < FreeRanges.Num(); ++Index)
184     Объявляет — const FRange& Range = FreeRanges[Index];
185     Записывает в NewMaxFreeRangeSize значение FMath::Max(NewMaxFreeRangeSize, Range.SizeMultiplier)
187   Записывает в InOutMaxFreeRangeSize значение NewMaxFreeRangeSize
188   Возвращает AdjustAllocation(OffsetInChunk)
192 Возвращает 0
```

<a id="sym-1226982"></a>

## TRangeAllocator::FChunk::Free

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 195 · function

```
void TRangeAllocator::FChunk::Free(uint16 Offset,uint16 Size,uint16 & InOutMaxFreeRangeSize)
```

AST · строки 195–240

```
197 Объявляет — const int32 UpperBoundIndex = Algo::UpperBoundBy(FreeRanges, Offset, [](const FRange& Range) { return Range.OffsetMultiplier; });
198 Вызывает Check(UpperBoundIndex >= 0 && UpperBoundIndex <= FreeRanges.Num())
199 Вызывает Check(UpperBoundIndex == FreeRanges.Num() || Offset < FreeRanges[UpperBoundIndex].OffsetMultiplier)
200 Объявляет — const int32 LowerBoundIndex = UpperBoundIndex - 1;
201 Вызывает Check(LowerBoundIndex >= -1 && LowerBoundIndex < FreeRanges.Num())
202 Вызывает Check(LowerBoundIndex == -1 || FreeRanges[LowerBoundIndex].OffsetMultiplier < Offset)
203 Объявляет — bool bInsertRange = true;
205 Если (LowerBoundIndex >= 0 && Offset == FreeRanges[LowerBoundIndex].OffsetMultiplier + FreeRanges[LowerBoundIndex].SizeMultiplier)
207   Вызывает Check((uint32)Size + FreeRanges[LowerBoundIndex].SizeMultiplier <= UINT16_MAX)
208   Обновляет FreeRanges[LowerBoundIndex].SizeMultiplier операцией += с Size
209   Записывает в Offset значение FreeRanges[LowerBoundIndex].OffsetMultiplier
210   Записывает в Size значение FreeRanges[LowerBoundIndex].SizeMultiplier
211   Записывает в bInsertRange значение false
214 Если (UpperBoundIndex < FreeRanges.Num() && Offset + Size == FreeRanges[UpperBoundIndex].OffsetMultiplier)
216   Если (bInsertRange)
218     Записывает в FreeRanges[UpperBoundIndex].OffsetMultiplier значение Offset
219     Вызывает Check((uint32)Size + FreeRanges[UpperBoundIndex].SizeMultiplier <= UINT16_MAX)
220     Обновляет FreeRanges[UpperBoundIndex].SizeMultiplier операцией += с Size
221     Записывает в Size значение FreeRanges[UpperBoundIndex].SizeMultiplier
222     Записывает в bInsertRange значение false
224   Иначе
226     Обновляет FreeRanges[LowerBoundIndex].SizeMultiplier операцией += с FreeRanges[UpperBoundIndex].SizeMultiplier
227     Записывает в Size значение FreeRanges[LowerBoundIndex].SizeMultiplier
228     Вызывает FreeRanges.RemoveAt(UpperBoundIndex, EAllowShrinking::No)
232 Если (bInsertRange)
234   Вызывает FreeRanges.Insert(FRange(Offset, Size), UpperBoundIndex)
235   Вызывает Check(UpperBoundIndex + 1 == FreeRanges.Num() || Offset < FreeRanges[UpperBoundIndex + 1].OffsetMultiplier)
236   Вызывает Check(UpperBoundIndex == 0 || FreeRanges[UpperBoundIndex - 1].OffsetMultiplier < Offset)
239 Записывает в InOutMaxFreeRangeSize значение FMath::Max(InOutMaxFreeRangeSize, Size)
```

<a id="sym-1226983"></a>

## TRangeAllocator::FChunk::Free::__anonb44ffe7d0202

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 197 · function

```
TRangeAllocator::FChunk::Free::__anonb44ffe7d0202(const FRange& Range)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Возвращает Range.OffsetMultiplier
```

<a id="sym-1226984"></a>

## TRangeAllocator::FFreeChunkInfo::FFreeChunkInfo

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 248 · function

```
TRangeAllocator::FFreeChunkInfo::FFreeChunkInfo(uint16 InMaxFreeRangeSize,uint16 InChunkIndex)
```

AST · строки 248–251

```
249 Инициализирует — : MaxFreeRangeSize(InMaxFreeRangeSize) , ChunkIndex(InChunkIndex)
251 Пустое тело функции.
```

<a id="sym-1226985"></a>

## TRangeAllocator::RemoveFreeChunkInfo

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 254 · function

```
void TRangeAllocator::RemoveFreeChunkInfo(int32 InfoIndex)
```

AST · строки 254–261

```
256 Если (InfoIndex != FreeChunkInfos.Num() - 1)
258   Записывает в Chunks[FreeChunkInfos.Last().ChunkIndex].InfoIndex значение InfoIndex
260 Вызывает FreeChunkInfos.RemoveAtSwap(InfoIndex, EAllowShrinking::No)
```

<a id="sym-1226986"></a>

## TRangeAllocator::FreeChunk

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 263 · function

```
void TRangeAllocator::FreeChunk(uint32 ChunkIndex)
```

AST · строки 263–276

```
265 Ветка препроцессора — #if RANGE_ALLOCATOR_RECORD_STATS
266   Обновляет SizeTotal операцией -= с ChunkSize
268 Объявляет — const int32 InfoIndex = Chunks[ChunkIndex].InfoIndex;
269 Если (InfoIndex != INDEX_NONE)
271   Вызывает RemoveFreeChunkInfo(InfoIndex)
273 Вызывает Chunks[ChunkIndex].~FChunk()
274 Записывает в Chunks[ChunkIndex].NextFreeChunkSlot значение FreeChunkSlotHead
275 Записывает в FreeChunkSlotHead значение ChunkIndex
```

<a id="sym-1226987"></a>

## TRangeAllocator::TRangeAllocator

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 301 · function

```
TRangeAllocator::TRangeAllocator(uint32 InMinAllocSize,ArgTypes &&...Args)
```

AST · строки 301–305

```
302 Инициализирует — : FAllocatorModifier(Forward<ArgTypes>(Args)...) , MinAllocSize(uint16(InMinAllocSize / MinAlignment)) , FreeChunkSlotHead(INDEX_NONE)
305 Пустое тело функции.
```

<a id="sym-1226988"></a>

## TRangeAllocator::Alloc

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 307 · function

```
FPointerType TRangeAllocator::Alloc(uint32 Size,uint32 Alignment,FAllocInfo & OutAllocInfo)
```

AST · строки 307–398

```
309 Объявляет — FScopeLock Lock(&CS);
311 Записывает в Alignment значение Align(FMath::Max(Alignment, MinAlignment), MinAlignment)
312 Вызывает Check(FMath::IsPowerOfTwo(Alignment))
313 Записывает в Size значение Align(Size, Alignment)
314 Вызывает Check(Size <= ChunkSize)
315 Вызывает Check(Size >= MinAllocSize * MinAlignment)
317 Объявляет — const uint16 NumFreeChunks = (uint16)FreeChunkInfos.Num();
318 Объявляет — TArray<uint16, TInlineAllocator<24>> MayFitInfoIndices;
321 Цикл — for (uint16 Index = 0; Index < NumFreeChunks; ++Index)
323   Объявляет — FFreeChunkInfo& Info = FreeChunkInfos[Index];
324   Если (Size + Alignment - 1 <= (uint32)Info.MaxFreeRangeSize * MinAlignment)
326     Объявляет — FChunk& Chunk = Chunks[Info.ChunkIndex];
327     Объявляет — SIZE_T Ptr = Chunk.Alloc(Size, Alignment, Info.MaxFreeRangeSize, OutAllocInfo.RangeOffset, OutAllocInfo.RangeSize);
328     Вызывает Check(Ptr != 0)
329     Ветка препроцессора — #if RANGE_ALLOCATOR_RECORD_STATS
330       Обновляет SizeUsed операцией += с OutAllocInfo.RangeSize * MinAlignment
332     Записывает в OutAllocInfo.ChunkIndex значение Info.ChunkIndex
333     Вызывает OutAllocInfo.InitCustomInfo(Chunk, Ptr)
334     Если (Info.MaxFreeRangeSize < MinAllocSize)
336       Записывает в Chunk.InfoIndex значение INDEX_NONE
337       Вызывает RemoveFreeChunkInfo(Index)
339     Возвращает MakePointer(Ptr)
341   Иначе
341     Если (Size <= (uint32)Info.MaxFreeRangeSize * MinAlignment)
343       Вызывает MayFitInfoIndices.Add(Index)
348 Цикл — for (int32 Index = 0; Index < MayFitInfoIndices.Num(); ++Index)
350   Объявляет — const int32 InfoIndex = MayFitInfoIndices[Index];
351   Объявляет — FFreeChunkInfo& Info = FreeChunkInfos[InfoIndex];
352   Объявляет — FChunk& Chunk = Chunks[Info.ChunkIndex];
353   Объявляет — SIZE_T Ptr = Chunk.Alloc(Size, Alignment, Info.MaxFreeRangeSize, OutAllocInfo.RangeOffset, OutAllocInfo.RangeSize);
354   Если (Ptr != 0)
356     Ветка препроцессора — #if RANGE_ALLOCATOR_RECORD_STATS
357       Обновляет SizeUsed операцией += с OutAllocInfo.RangeSize * MinAlignment
359     Записывает в OutAllocInfo.ChunkIndex значение Info.ChunkIndex
360     Вызывает OutAllocInfo.InitCustomInfo(Chunk, Ptr)
361     Если (Info.MaxFreeRangeSize < MinAllocSize)
363       Записывает в Chunk.InfoIndex значение INDEX_NONE
364       Вызывает RemoveFreeChunkInfo(InfoIndex)
366     Возвращает MakePointer(Ptr)
371 Объявляет — uint16 MaxFreeRangeSize = ChunkSize / MinAlignment;
372 Вызывает Check(Chunks.Num() < UINT16_MAX)
373 Объявляет — int32 ChunkIndex;
374 Если (FreeChunkSlotHead != INDEX_NONE)
376   Записывает в ChunkIndex значение FreeChunkSlotHead
377   Записывает в FreeChunkSlotHead значение Chunks[FreeChunkSlotHead].NextFreeChunkSlot
379 Иначе
381   Записывает в ChunkIndex значение Chunks.AddUninitialized()
383 Объявляет — FChunk& Chunk = Chunks[ChunkIndex];
384 Операция — ::new ((void*)&Chunk) FChunk(*this)
385 Объявляет — SIZE_T Ptr = Chunk.Alloc(Size, Alignment, MaxFreeRangeSize, OutAllocInfo.RangeOffset, OutAllocInfo.RangeSize);
386 Вызывает Check(Ptr != 0)
387 Ветка препроцессора — #if RANGE_ALLOCATOR_RECORD_STATS
388   Обновляет SizeTotal операцией += с ChunkSize
389   Обновляет SizeUsed операцией += с OutAllocInfo.RangeSize * MinAlignment
391 Записывает в OutAllocInfo.ChunkIndex значение ChunkIndex
392 Вызывает OutAllocInfo.InitCustomInfo(Chunk, Ptr)
393 Если (MaxFreeRangeSize >= MinAllocSize)
395   Записывает в Chunk.InfoIndex значение FreeChunkInfos.Add(FFreeChunkInfo(MaxFreeRangeSize, (uint16)ChunkIndex))
397 Возвращает MakePointer(Ptr)
```

<a id="sym-1226989"></a>

## TRangeAllocator::Free

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 400 · function

```
void TRangeAllocator::Free(const FAllocInfo & AllocInfo)
```

AST · строки 400–427

```
402 Объявляет — FScopeLock Lock(&CS);
404 Объявляет — const int32 InfoIndex = Chunks[AllocInfo.ChunkIndex].InfoIndex;
405 Объявляет — uint16 NewMaxFreeRangeSize = InfoIndex == INDEX_NONE ? 0 : FreeChunkInfos[InfoIndex].MaxFreeRangeSize;
407 Вызывает Chunks[AllocInfo.ChunkIndex].Free(AllocInfo.RangeOffset, AllocInfo.RangeSize, NewMaxFreeRangeSize)
408 Ветка препроцессора — #if RANGE_ALLOCATOR_RECORD_STATS
409   Обновляет SizeUsed операцией -= с AllocInfo.RangeSize * MinAlignment
411 Если (NewMaxFreeRangeSize == ChunkSize / MinAlignment)
413   Вызывает FreeChunk(AllocInfo.ChunkIndex)
415 Иначе
415   Если (InfoIndex == INDEX_NONE)
417     Если (NewMaxFreeRangeSize >= MinAllocSize)
419       Вызывает Check(AllocInfo.ChunkIndex <= UINT16_MAX)
420       Записывает в Chunks[AllocInfo.ChunkIndex].InfoIndex значение FreeChunkInfos.Add(FFreeChunkInfo(NewMaxFreeRangeSize, (uint16)AllocInfo.ChunkIndex))
423   Иначе
425     Записывает в FreeChunkInfos[InfoIndex].MaxFreeRangeSize значение NewMaxFreeRangeSize
```

<a id="sym-1226990"></a>

## TRangeAllocator::Contains

Source/Runtime/Core/Public/Misc/RangeAllocator.h, строка 429 · function

```
bool TRangeAllocator::Contains(FConstPointerType Addr) const
```

AST · строки 429–441

```
431 Объявляет — FScopeLock Lock(&CS);
433 Перебор — for (const FChunk& Chunk : Chunks)
435   Если (Chunk.IsValid() && Chunk.Contains(Addr))
437     Возвращает true
440 Возвращает false
```

<a id="sym-1226991"></a>

## FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 22 · function

```
FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1226992"></a>

## FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 23 · prototype

```
FRemoteConfigAsyncIOInfo::FRemoteConfigAsyncIOInfo(const TCHAR * InDefaultIniFile)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200479)

<a id="sym-1226993"></a>

## FRemoteConfigAsyncWorker::FRemoteConfigAsyncWorker

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 56 · prototype

```
FRemoteConfigAsyncWorker::FRemoteConfigAsyncWorker(const TCHAR * InFilename,FRemoteConfigAsyncIOInfo & InIOInfo,FString * InContents,bool bInIsRead)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200480)

Комментарий исходника

```
Constructor.
```

<a id="sym-1226994"></a>

## FRemoteConfigAsyncWorker::DoWork

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 59 · prototype

```
void FRemoteConfigAsyncWorker::DoWork()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200481)

Комментарий исходника

```
Performs the actual IO operations.
```

<a id="sym-1226995"></a>

## FRemoteConfigAsyncWorker::IsReadSuccess

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 62 · prototype

```
bool FRemoteConfigAsyncWorker::IsReadSuccess() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200482)

Комментарий исходника

```
Returns true if the read IO operation succeeded.
```

<a id="sym-1226996"></a>

## FRemoteConfigAsyncWorker::GetIOInfo

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 65 · prototype

```
FRemoteConfigAsyncIOInfo & FRemoteConfigAsyncWorker::GetIOInfo()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200483)

Комментарий исходника

```
Returns the local IO info object
```

<a id="sym-1226997"></a>

## FRemoteConfigAsyncWorker::GetStatId

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 67 · function

```
UE_FORCEINLINE_HINT TStatId FRemoteConfigAsyncWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRemoteConfigAsyncWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRemoteConfigAsyncWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1226998"></a>

## FRemoteConfigAsyncWorker::CanAbandon

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 73 · prototype

```
bool FRemoteConfigAsyncWorker::CanAbandon()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200484)

Комментарий исходника

```
Indicates to the thread pool that this task is abandonable.
```

<a id="sym-1226999"></a>

## FRemoteConfigAsyncWorker::Abandon

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 76 · prototype

```
void FRemoteConfigAsyncWorker::Abandon()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200485)

Комментарий исходника

```
Abandon routine
```

<a id="sym-1227000"></a>

## FRemoteConfigAsyncCachedWriteTask::FRemoteConfigAsyncCachedWriteTask

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 100 · function

```
FRemoteConfigAsyncCachedWriteTask::FRemoteConfigAsyncCachedWriteTask(const TCHAR * InFileName,FString * InContents)
```

AST · строки 100–104

```
102 Записывает в Filename значение InFileName
103 Записывает в Contents значение *InContents
```

