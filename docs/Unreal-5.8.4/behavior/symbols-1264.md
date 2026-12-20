# Записи 1263001–1264000

[По модулям](README.md) · [Предыдущий том](symbols-1263.md) · [Следующий том](symbols-1265.md)

<a id="sym-1263001"></a>

## Verse::FHeap::TryToExternallySynchronouslyTerminateGC

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 265 · prototype

```
bool Verse::FHeap::TryToExternallySynchronouslyTerminateGC(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249288)

Комментарий исходника

```
To be called from an external control system: Permit the GC to terminate. This returns true if the Verse
GC was pending termination and was able to terminate, false otherwise.
```

<a id="sym-1263002"></a>

## Verse::FHeap::AddExternalMarkStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 282 · prototype

```
void Verse::FHeap::AddExternalMarkStack(FMarkStack &&)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249290)

Комментарий исходника

```
External GCs are expected to create their own FMarkStack instance(s) and mark VCells using that API.
Then, eventually, passing those MarkStacks to Verse using this AddExternalMarkStack() function. This
ensures that the Verse GC is aware of external marking activity in its heap.

Only use this function with EnableExternalControl().

Never call this function before ExternallySignalGCStartAndWaitUntilItDoes().

Never pass a MarkStack that had objects from a previous collection (i.e. from before
ExternallySignalGCStartAndWaitUntilItDoes()).

Never call ExternallySynchronouslyTerminateGC() if you have any MarkStacks that you haven't yet passed to
the Verse GC using this AddExternalMarkStack() function.

This function clears the contents of the MarkStack you give it.
```

<a id="sym-1263003"></a>

## Verse::FHeap::OwnsAddress

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 287 · prototype

```
AUTORTFM_OPEN bool Verse::FHeap::OwnsAddress(void *)
```

Комментарий исходника

```
It doesn't mean it's actually a valid cell, but it does mean that libpas owns this address.
This doesn't alter the contents of the heap, so it's safe to call from the closed, and can be useful
if you need to do pointer sanity-checking.
```

<a id="sym-1263004"></a>

## Verse::FHeap::GetTotalTimeSpentCollecting

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 289 · function

```
double Verse::FHeap::GetTotalTimeSpentCollecting()
```

AST · строки 289–292

```
291 Возвращает TotalTimeSpentCollecting
```

<a id="sym-1263005"></a>

## Verse::FHeap::FHeap

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 302 · prototype

```
Verse::FHeap::FHeap()
```

Явное объявление · строки 302–302

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263006"></a>

## Verse::FHeap::IsWithoutThreadingDuringCollection

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 304 · prototype

```
bool Verse::FHeap::IsWithoutThreadingDuringCollection()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249248)

<a id="sym-1263007"></a>

## Verse::FHeap::NormalizeWithoutThreadingAtCollectionStart

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 308 · prototype

```
bool Verse::FHeap::NormalizeWithoutThreadingAtCollectionStart()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249249)

Комментарий исходника

```
If we have threading, this returns false. If we don't have threading, it asserts we aren't GCing right now and checks if we should
turn on threading.
```

<a id="sym-1263008"></a>

## Verse::FHeap::CollectorThreadMain

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 310 · prototype

```
void Verse::FHeap::CollectorThreadMain()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249250)

<a id="sym-1263009"></a>

## Verse::FHeap::CollectorThreadBody

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 311 · prototype

```
void Verse::FHeap::CollectorThreadBody(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249251)

<a id="sym-1263010"></a>

## Verse::FHeap::OnLowLevelMemTrackerTick

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 313 · prototype

```
void Verse::FHeap::OnLowLevelMemTrackerTick()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249247)

<a id="sym-1263011"></a>

## Verse::FHeap::WaitForTrigger

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 315 · prototype

```
void Verse::FHeap::WaitForTrigger(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249252)

<a id="sym-1263012"></a>

## Verse::FHeap::RunCollectionCycle

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 317 · prototype

```
void Verse::FHeap::RunCollectionCycle(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249253)

<a id="sym-1263013"></a>

## Verse::FHeap::RunPreMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 318 · prototype

```
void Verse::FHeap::RunPreMarking(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249254)

<a id="sym-1263014"></a>

## Verse::FHeap::RunPostMarking

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 319 · prototype

```
void Verse::FHeap::RunPostMarking(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249255)

<a id="sym-1263015"></a>

## Verse::FHeap::MarkForExternalControlWithoutThreading

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 320 · prototype

```
void Verse::FHeap::MarkForExternalControlWithoutThreading(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249282)

<a id="sym-1263016"></a>

## Verse::FHeap::Terminate

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 322 · prototype

```
void Verse::FHeap::Terminate()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249261)

<a id="sym-1263017"></a>

## Verse::FHeap::CancelTermination

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 323 · prototype

```
void Verse::FHeap::CancelTermination()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249262)

<a id="sym-1263018"></a>

## Verse::FHeap::BeginCollection

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 325 · prototype

```
void Verse::FHeap::BeginCollection(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249256)

<a id="sym-1263019"></a>

## Verse::FHeap::MarkRoots

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 326 · prototype

```
void Verse::FHeap::MarkRoots(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249259)

<a id="sym-1263020"></a>

## Verse::FHeap::Mark

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 327 · prototype

```
void Verse::FHeap::Mark(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249260)

<a id="sym-1263021"></a>

## Verse::FHeap::AttemptToTerminate

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 328 · prototype

```
bool Verse::FHeap::AttemptToTerminate(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249263)

<a id="sym-1263022"></a>

## Verse::FHeap::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 329 · prototype

```
void Verse::FHeap::ConductCensus(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249265)

<a id="sym-1263023"></a>

## Verse::FHeap::RunDestructors

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 330 · prototype

```
void Verse::FHeap::RunDestructors(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249268)

<a id="sym-1263024"></a>

## Verse::FHeap::Sweep

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 331 · prototype

```
void Verse::FHeap::Sweep(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249270)

<a id="sym-1263025"></a>

## Verse::FHeap::EndCollection

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 332 · prototype

```
void Verse::FHeap::EndCollection(FIOContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249272)

<a id="sym-1263026"></a>

## Verse::FHeap::LiveBytesTriggerCallback

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 334 · prototype

```
void Verse::FHeap::LiveBytesTriggerCallback()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249277)

<a id="sym-1263027"></a>

## Verse::FHeap::CensusCallback

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 335 · prototype

```
void Verse::FHeap::CensusCallback(void * Object,void * Arg)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249278)

<a id="sym-1263028"></a>

## Verse::FHeap::DestructorCallback

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 336 · prototype

```
void Verse::FHeap::DestructorCallback(void * Object,void * Arg)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249279)

<a id="sym-1263029"></a>

## Verse::FHeap::CheckCycleTriggerInvariants

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 338 · prototype

```
void Verse::FHeap::CheckCycleTriggerInvariants()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249273)

<a id="sym-1263030"></a>

## Verse::FHeap::RequestCollectionCycle

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 339 · prototype

```
FCollectionCycleRequest Verse::FHeap::RequestCollectionCycle(uint64 DesiredRequestCompleteDelta)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249276)

<a id="sym-1263031"></a>

## Verse::FHeap::IsGCTerminationPendingExternalSignalImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 341 · prototype

```
bool Verse::FHeap::IsGCTerminationPendingExternalSignalImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249285)

<a id="sym-1263032"></a>

## Verse::FHeap::ReportMarkedNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeap.h, строка 343 · function

```
void Verse::FHeap::ReportMarkedNativeBytes(size_t Bytes)
```

AST · строки 343–347

```
345 Обновляет MarkedNativeBytes операцией += с Bytes
346 Вызывает V_DIE_IF(static_cast<ptrdiff_t>(MarkedNativeBytes) < 0)
```

<a id="sym-1263033"></a>

## Verse::FHeapClientDataGuard::FHeapClientDataGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapClientDataGuard.h, строка 14 · function

```
Verse::FHeapClientDataGuard::FHeapClientDataGuard(FHeapPageHeader * InHeader)
```

AST · строки 14–18

```
15 Инициализирует — : Header(InHeader) , ClientDataPtr(Header->LockClientData())
17 Пустое тело функции.
```

<a id="sym-1263034"></a>

## Verse::FHeapClientDataGuard::~FHeapClientDataGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapClientDataGuard.h, строка 20 · function

```
Verse::FHeapClientDataGuard::~FHeapClientDataGuard()
```

Передаёт управление Header->UnlockClientData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Header->UnlockClientData()
```

<a id="sym-1263035"></a>

## Verse::FHeapClientDataGuard::GetHeader

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapClientDataGuard.h, строка 25 · function

```
FHeapPageHeader * Verse::FHeapClientDataGuard::GetHeader() const
```

AST · строки 25–28

```
27 Возвращает Header
```

<a id="sym-1263036"></a>

## Verse::FHeapClientDataGuard::GetClientDataPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapClientDataGuard.h, строка 30 · function

```
void ** Verse::FHeapClientDataGuard::GetClientDataPtr() const
```

AST · строки 30–33

```
32 Возвращает ClientDataPtr
```

<a id="sym-1263037"></a>

## Verse::VHeapInt::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 52 · function

```
AUTORTFM_DISABLE VHeapInt & Verse::VHeapInt::New(FAllocationContext Context,uint32 NumWords)
```

Границы Ctags · строки 52–55

```
54 Возвращает *CreateWithLength(Context, NumWords)
```

<a id="sym-1263038"></a>

## Verse::VHeapInt::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 57 · function

```
AUTORTFM_DISABLE VHeapInt & Verse::VHeapInt::New(FAllocationContext Context,bool Sign,TArrayView<Digit> Digits)
```

Границы Ctags · строки 57–60

```
59 Возвращает *CreateWithDigits(Context, Sign, Digits)
```

<a id="sym-1263039"></a>

## Verse::VHeapInt::FromInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 62 · function

```
AUTORTFM_DISABLE FORCENOINLINE VHeapInt & Verse::VHeapInt::FromInt64(FAllocationContext Context,int64 Int64)
```

Границы Ctags · строки 62–65

```
64 Возвращает *CreateFrom(Context, Int64)
```

<a id="sym-1263040"></a>

## Verse::VHeapInt::IsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 67 · prototype

```
bool Verse::VHeapInt::IsInt32() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249302)

<a id="sym-1263041"></a>

## Verse::VHeapInt::AsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 68 · prototype

```
int32 Verse::VHeapInt::AsInt32() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249303)

<a id="sym-1263042"></a>

## Verse::VHeapInt::IsInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 70 · prototype

```
bool Verse::VHeapInt::IsInt64() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249304)

<a id="sym-1263043"></a>

## Verse::VHeapInt::AsInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 71 · prototype

```
int64 Verse::VHeapInt::AsInt64() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249305)

<a id="sym-1263044"></a>

## Verse::VHeapInt::ConvertToFloat

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 73 · prototype

```
VFloat Verse::VHeapInt::ConvertToFloat() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249306)

<a id="sym-1263045"></a>

## Verse::VHeapInt::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 75 · prototype

```
bool Verse::VHeapInt::Equals(VHeapInt & X,VHeapInt & Y)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249335)

<a id="sym-1263046"></a>

## Verse::VHeapInt::CreateZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 77 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::CreateZero(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 456](symbols-1250.md#sym-1249311) · [строка 550](symbols-1250.md#sym-1249315) · [строка 776](symbols-1250.md#sym-1249318) · [строка 1368](symbols-1250.md#sym-1249341)

<a id="sym-1263047"></a>

## Verse::VHeapInt::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 79 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Add(FAllocationContext,VHeapInt & X,VHeapInt & Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263048"></a>

## Verse::VHeapInt::Sub

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 80 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Sub(FAllocationContext,VHeapInt & X,VHeapInt & Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263049"></a>

## Verse::VHeapInt::Multiply

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 81 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Multiply(FAllocationContext,VHeapInt & X,VHeapInt & Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263050"></a>

## Verse::VHeapInt::Divide

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 82 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Divide(FAllocationContext,VHeapInt & X,VHeapInt & Y,bool * bOutHasNonZeroRemainder=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263051"></a>

## Verse::VHeapInt::Modulo

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 83 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Modulo(FAllocationContext,VHeapInt & X,VHeapInt & Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263052"></a>

## Verse::VHeapInt::DivideModulo

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 85 · prototype

```
AUTORTFM_DISABLE TTuple<VHeapInt *,Digit> Verse::VHeapInt::DivideModulo(FAllocationContext,VHeapInt &,Digit)
```

Комментарий исходника

```
Note, modulo result is always positive, even where `Modulo` would produce a negative result.
```

<a id="sym-1263053"></a>

## Verse::VHeapInt::UnaryMinus

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 86 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::UnaryMinus(FAllocationContext,VHeapInt & X)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1269](symbols-1250.md#sym-1249339)

<a id="sym-1263054"></a>

## Verse::VHeapInt::Compare

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 96 · prototype

```
ComparisonResult Verse::VHeapInt::Compare(VHeapInt & X,VHeapInt & Y)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249337)

<a id="sym-1263055"></a>

## Verse::VHeapInt::IsZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 98 · function

```
bool Verse::VHeapInt::IsZero() const
```

AST · строки 98–102

```
100 Вызывает check(GetLength() || !GetSign())
101 Возвращает GetLength() == 0
```

<a id="sym-1263056"></a>

## Verse::VHeapInt::GetSign

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 105 · function

```
bool Verse::VHeapInt::GetSign() const
```

AST · строки 105–105

```
105 Возвращает static_cast<bool>(Sign)
```

<a id="sym-1263057"></a>

## Verse::VHeapInt::GetDigit

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 106 · prototype

```
Digit Verse::VHeapInt::GetDigit(const uint32 Index) const
```

[Разбор связанной реализации](symbols-1264.md#sym-1263094)

<a id="sym-1263058"></a>

## Verse::VHeapInt::GetLength

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 107 · function

```
unsigned int Verse::VHeapInt::GetLength() const
```

AST · строки 107–107

```
107 Возвращает Length
```

<a id="sym-1263059"></a>

## Verse::VHeapInt::AppendDecimalToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 109 · prototype

```
AUTORTFM_DISABLE void Verse::VHeapInt::AppendDecimalToString(FUtf8StringBuilderBase & Builder,FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 219](symbols-1250.md#sym-1249300) · [строка 230](symbols-1250.md#sym-1249301)

<a id="sym-1263060"></a>

## Verse::VHeapInt::AppendHexToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 110 · prototype

```
void Verse::VHeapInt::AppendHexToString(FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249299)

<a id="sym-1263061"></a>

## Verse::VHeapInt::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 112 · prototype

```
AUTORTFM_DISABLE void Verse::VHeapInt::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263062"></a>

## Verse::VHeapInt::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 113 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VHeapInt::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263063"></a>

## Verse::VHeapInt::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 116 · prototype

```
AUTORTFM_DISABLE void Verse::VHeapInt::SerializeLayout(FAllocationContext Context,VHeapInt * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263064"></a>

## Verse::VHeapInt::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 117 · prototype

```
AUTORTFM_DISABLE void Verse::VHeapInt::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263065"></a>

## Verse::VHeapInt::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 124 · prototype

```
void Verse::VHeapInt::Initialize(InitializationType)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249307)

<a id="sym-1263066"></a>

## Verse::VHeapInt::SetDigit

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 125 · prototype

```
void Verse::VHeapInt::SetDigit(const uint32 Index,Digit Value)
```

[Разбор связанной реализации](symbols-1264.md#sym-1263095)

<a id="sym-1263067"></a>

## Verse::VHeapInt::CreateWithLength

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 126 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::CreateWithLength(FAllocationContext,uint32 length)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 423](symbols-1250.md#sym-1249308)

<a id="sym-1263068"></a>

## Verse::VHeapInt::Copy

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 127 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::Copy(FAllocationContext,const VHeapInt & X)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 566](symbols-1250.md#sym-1249315)

<a id="sym-1263069"></a>

## Verse::VHeapInt::DataStorage

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 128 · function

```
Digit * Verse::VHeapInt::DataStorage()
```

AST · строки 128–131

```
130 Возвращает Digits
```

<a id="sym-1263070"></a>

## Verse::VHeapInt::VHeapInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 144 · function

```
AUTORTFM_DISABLE Verse::VHeapInt::VHeapInt(FAllocationContext Context,uint32 NumWords)
```

Границы Ctags · строки 144–148

```
147 Пустое тело функции.
```

<a id="sym-1263071"></a>

## Verse::VHeapInt::CreateFrom

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 150 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::CreateFrom(FAllocationContext,int64 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263072"></a>

## Verse::VHeapInt::CreateWithDigits

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 151 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::CreateWithDigits(FAllocationContext,bool Sign,TArrayView<Digit> Digits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263073"></a>

## Verse::VHeapInt::SetSign

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 153 · function

```
void Verse::VHeapInt::SetSign(bool NewSign)
```

Выполняет присваивание Sign из NewSign. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в Sign значение NewSign
```

<a id="sym-1263074"></a>

## Verse::VHeapInt::RightTrim

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 155 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::RightTrim(FAllocationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263075"></a>

## Verse::VHeapInt::CreateFromImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 157 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::CreateFromImpl(FAllocationContext,uint64 Value,bool sign)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 498](symbols-1250.md#sym-1249312)

<a id="sym-1263076"></a>

## Verse::VHeapInt::AbsoluteCompare

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 163 · prototype

```
ComparisonResult Verse::VHeapInt::AbsoluteCompare(const VHeapInt & X,const VHeapInt & Y)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249336)

<a id="sym-1263077"></a>

## Verse::VHeapInt::AbsoluteCompare

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 164 · prototype

```
ComparisonResult Verse::VHeapInt::AbsoluteCompare(const VHeapInt &,Digit)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249338)

<a id="sym-1263078"></a>

## Verse::VHeapInt::MultiplyAccumulate

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 165 · prototype

```
void Verse::VHeapInt::MultiplyAccumulate(const VHeapInt & Multiplicand,Digit Multiplier,VHeapInt * Accumulator,uint32 AccumulatorIndex)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249334)

<a id="sym-1263079"></a>

## Verse::VHeapInt::DigitAdd

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 168 · prototype

```
Digit Verse::VHeapInt::DigitAdd(Digit A,Digit B,Digit & Carry)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249331)

Комментарий исходника

```
Digit arithmetic helpers.
```

<a id="sym-1263080"></a>

## Verse::VHeapInt::DigitSub

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 169 · prototype

```
Digit Verse::VHeapInt::DigitSub(Digit A,Digit B,Digit & Borrow)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249332)

<a id="sym-1263081"></a>

## Verse::VHeapInt::DigitMul

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 170 · prototype

```
Digit Verse::VHeapInt::DigitMul(Digit A,Digit B,Digit & High)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249333)

<a id="sym-1263082"></a>

## Verse::VHeapInt::AbsoluteAdd

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 172 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::AbsoluteAdd(FAllocationContext,VHeapInt & X,VHeapInt & Y,bool ResultSign)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1053](symbols-1250.md#sym-1249329) · [строка 1074](symbols-1250.md#sym-1249330)

<a id="sym-1263083"></a>

## Verse::VHeapInt::AbsoluteSub

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 173 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::AbsoluteSub(FAllocationContext,VHeapInt & X,VHeapInt & Y,bool ResultSign)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1061](symbols-1250.md#sym-1249329) · [строка 1081](symbols-1250.md#sym-1249330)

<a id="sym-1263084"></a>

## Verse::VHeapInt::AbsoluteInplaceAdd

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 175 · prototype

```
Digit Verse::VHeapInt::AbsoluteInplaceAdd(const VHeapInt & Summand,uint32 StartIndex)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249321)

<a id="sym-1263085"></a>

## Verse::VHeapInt::AbsoluteInplaceSub

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 176 · prototype

```
Digit Verse::VHeapInt::AbsoluteInplaceSub(const VHeapInt & Subtrahend,uint32 StartIndex)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249322)

<a id="sym-1263086"></a>

## Verse::VHeapInt::InplaceRightShift

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 177 · prototype

```
void Verse::VHeapInt::InplaceRightShift(uint32 Shift)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249323)

<a id="sym-1263087"></a>

## Verse::VHeapInt::AbsoluteDivWithDigitDivisor

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 179 · prototype

```
AUTORTFM_DISABLE bool Verse::VHeapInt::AbsoluteDivWithDigitDivisor(FAllocationContext Context,const VHeapInt & X,Digit Divisor,VHeapInt ** Quotient,Digit & Remainder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1250.md#sym-1249315) · [строка 780](symbols-1250.md#sym-1249318) · [строка 809](symbols-1250.md#sym-1249319)

<a id="sym-1263088"></a>

## Verse::VHeapInt::AbsoluteDivWithHeapIntDivisor

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 180 · prototype

```
AUTORTFM_DISABLE void Verse::VHeapInt::AbsoluteDivWithHeapIntDivisor(FAllocationContext Context,const VHeapInt & Dividend,const VHeapInt & Divisor,VHeapInt ** Quotient,VHeapInt ** Remainder,bool * bOutHasNonZeroRemainder=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 580](symbols-1250.md#sym-1249315) · [строка 786](symbols-1250.md#sym-1249318)

<a id="sym-1263089"></a>

## Verse::VHeapInt::DigitDiv

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 181 · prototype

```
Digit Verse::VHeapInt::DigitDiv(Digit high,Digit low,Digit divisor,Digit & remainder)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249326)

<a id="sym-1263090"></a>

## Verse::VHeapInt::AbsoluteLeftShiftAlwaysCopy

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 189 · prototype

```
AUTORTFM_DISABLE VHeapInt * Verse::VHeapInt::AbsoluteLeftShiftAlwaysCopy(FAllocationContext Context,const VHeapInt & X,uint32 Shift,LeftShiftMode Mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263091"></a>

## Verse::VHeapInt::ProductGreaterThan

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 190 · prototype

```
bool Verse::VHeapInt::ProductGreaterThan(Digit Factor1,Digit Factor2,Digit High,Digit Low)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249320)

<a id="sym-1263092"></a>

## Verse::VHeapInt::InternalMultiplyAdd

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 192 · prototype

```
void Verse::VHeapInt::InternalMultiplyAdd(const VHeapInt & Source,Digit Factor,Digit Summand,uint32 N,VHeapInt * Result)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249324)

<a id="sym-1263093"></a>

## Verse::VHeapInt::DataStorage

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 194 · function

```
const Digit * Verse::VHeapInt::DataStorage() const
```

AST · строки 194–197

```
196 Возвращает Digits
```

<a id="sym-1263094"></a>

## Verse::VHeapInt::GetDigit

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 204 · function

```
VHeapInt::Digit Verse::VHeapInt::GetDigit(const uint32 Index) const
```

AST · строки 204–208

```
206 Вызывает check(Index < GetLength())
207 Возвращает DataStorage()[Index]
```

<a id="sym-1263095"></a>

## Verse::VHeapInt::SetDigit

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 210 · function

```
void Verse::VHeapInt::SetDigit(uint32 Index,Digit Value)
```

AST · строки 210–214

```
212 Вызывает check(Index < GetLength())
213 Записывает в DataStorage()[Index] значение Value
```

<a id="sym-1263096"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapInt.h, строка 216 · function

```
uint32 Verse::GetTypeHash(const VHeapInt & HeapInt)
```

AST · строки 216–226

```
218 Объявляет — uint32 Result = ::GetTypeHash(HeapInt.GetSign());
220 Цикл — for (uint32 I = 0; I < HeapInt.GetLength(); I++)
222   Записывает в Result значение ::HashCombineFast(Result, ::GetTypeHash(HeapInt.GetDigit(I)))
225 Возвращает Result
```

<a id="sym-1263097"></a>

## Verse::FHeapIterationSet::Create

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 18 · function

```
FHeapIterationSet * Verse::FHeapIterationSet::Create()
```

AST · строки 18–21

```
20 Возвращает reinterpret_cast<FHeapIterationSet*>(verse_heap_object_set_create())
```

<a id="sym-1263098"></a>

## Verse::FHeapIterationSet::AllObjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 23 · function

```
FHeapIterationSet * Verse::FHeapIterationSet::AllObjects()
```

AST · строки 23–26

```
25 Возвращает reinterpret_cast<FHeapIterationSet*>(&verse_heap_all_objects)
```

<a id="sym-1263099"></a>

## Verse::FHeapIterationSet::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 28 · function

```
void Verse::FHeapIterationSet::Add(FSubspace * Subspace)
```

AST · строки 28–31

```
30 Вызывает verse_heap_add_to_set(reinterpret_cast<pas_heap*>(Subspace), reinterpret_cast<verse_heap_object_set*>(this))
```

<a id="sym-1263100"></a>

## Verse::FHeapIterationSet::StartIterateBeforeHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 33 · function

```
void Verse::FHeapIterationSet::StartIterateBeforeHandshake()
```

AST · строки 33–36

```
35 Вызывает verse_heap_object_set_start_iterate_before_handshake(reinterpret_cast<verse_heap_object_set*>(this))
```

<a id="sym-1263101"></a>

## Verse::FHeapIterationSet::StartIterateAfterHandshake

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 38 · function

```
size_t Verse::FHeapIterationSet::StartIterateAfterHandshake()
```

AST · строки 38–42

```
40 Возвращает verse_heap_object_set_start_iterate_after_handshake( reinterpret_cast<verse_heap_object_set*>(this))
```

<a id="sym-1263102"></a>

## Verse::FHeapIterationSet::IterateRange

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 44 · function

```
void Verse::FHeapIterationSet::IterateRange(size_t Begin,size_t End,verse_heap_iterate_filter Filter,void (* Callback)(void * Object,void * Arg),void * Arg)
```

AST · строки 44–53

```
51 Вызывает verse_heap_object_set_iterate_range( reinterpret_cast<verse_heap_object_set*>(this), Begin, End, Filter, Callback, Arg)
```

<a id="sym-1263103"></a>

## Verse::FHeapIterationSet::EndIterate

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 55 · function

```
void Verse::FHeapIterationSet::EndIterate()
```

AST · строки 55–58

```
57 Вызывает verse_heap_object_set_end_iterate(reinterpret_cast<verse_heap_object_set*>(this))
```

<a id="sym-1263104"></a>

## Verse::FHeapIterationSet::FHeapIterationSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 61 · prototype

```
Verse::FHeapIterationSet::FHeapIterationSet()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263105"></a>

## Verse::FHeapIterationSet::FHeapIterationSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapIterationSet.h, строка 62 · prototype

```
Verse::FHeapIterationSet::FHeapIterationSet(const FHeapIterationSet &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263106"></a>

## Verse::FHeapPageHeader::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapPageHeader.h, строка 16 · function

```
FHeapPageHeader * Verse::FHeapPageHeader::Get(const void * Ptr)
```

AST · строки 16–19

```
18 Возвращает reinterpret_cast<FHeapPageHeader*>(verse_heap_get_page_header(reinterpret_cast<uintptr_t>(Ptr)))
```

<a id="sym-1263107"></a>

## Verse::FHeapPageHeader::LockClientData

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapPageHeader.h, строка 21 · function

```
void ** Verse::FHeapPageHeader::LockClientData()
```

AST · строки 21–24

```
23 Возвращает verse_heap_page_header_lock_client_data(reinterpret_cast<verse_heap_page_header*>(this))
```

<a id="sym-1263108"></a>

## Verse::FHeapPageHeader::UnlockClientData

Source/Runtime/CoreUObject/Public/VerseVM/VVMHeapPageHeader.h, строка 26 · function

```
void Verse::FHeapPageHeader::UnlockClientData()
```

AST · строки 26–29

```
28 Вызывает verse_heap_page_header_unlock_client_data(reinterpret_cast<verse_heap_page_header*>(this))
```

<a id="sym-1263109"></a>

## Verse::FInstantiationScope::FInstantiationScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 21 · function

```
Verse::FInstantiationScope::FInstantiationScope(const FInstantiationContext & NewContext)
```

AST · строки 21–25

```
22 Инициализирует — : OldContext(Context)
24 Записывает в Context значение NewContext
```

<a id="sym-1263110"></a>

## Verse::FInstantiationScope::FInstantiationScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 27 · prototype

```
Verse::FInstantiationScope::FInstantiationScope(const FInstantiationScope &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263111"></a>

## Verse::FInstantiationScope::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 28 · prototype

```
FInstantiationScope & Verse::FInstantiationScope::operator =(const FInstantiationScope &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1263112"></a>

## Verse::FInstantiationScope::FInstantiationScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 29 · prototype

```
Verse::FInstantiationScope::FInstantiationScope(FInstantiationScope &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263113"></a>

## Verse::FInstantiationScope::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 30 · prototype

```
FInstantiationScope & Verse::FInstantiationScope::operator =(FInstantiationScope &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1263114"></a>

## Verse::FInstantiationScope::~FInstantiationScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMInstantiationContext.h, строка 32 · function

```
Verse::FInstantiationScope::~FInstantiationScope()
```

Выполняет присваивание Context из OldContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в Context значение OldContext
```

<a id="sym-1263115"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 24 · function

```
AUTORTFM_ENABLE Verse::VInt::VInt()
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-1263116"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 28 · prototype

```
AUTORTFM_ENABLE Verse::VInt::VInt(const VInt &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263117"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 29 · function

```
AUTORTFM_ENABLE Verse::VInt::VInt(VValue InValue)
```

Границы Ctags · строки 29–33

```
32 Вызывает checkSlow(InValue.IsInt())
```

<a id="sym-1263118"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 34 · function

```
AUTORTFM_ENABLE Verse::VInt::VInt(int32 InInt32)
```

Границы Ctags · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-1263119"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 38 · prototype

```
Verse::VInt::VInt(int64)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263120"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 39 · function

```
Verse::VInt::VInt(FAllocationContext Context,int64 Int64)
```

AST · строки 39–44

```
40 Инициализирует — : VValue(Int64 >= INT32_MIN && Int64 <= INT32_MAX ? VValue::FromInt32(static_cast<int32>(Int64)) : VHeapInt::FromInt64(Context, Int64))
43 Пустое тело функции.
```

<a id="sym-1263121"></a>

## Verse::VInt::VInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 45 · function

```
AUTORTFM_ENABLE Verse::VInt::VInt(VHeapInt & N)
```

Границы Ctags · строки 45–50

```
49 Пустое тело функции.
```

<a id="sym-1263122"></a>

## Verse::VInt::IsZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 52 · function

```
bool Verse::VInt::IsZero() const
```

AST · строки 52–60

```
54 Если (IsInt32())
56   Возвращает AsInt32() == 0
58 Объявляет — VHeapInt& HeapInt = StaticCast<VHeapInt>();
59 Возвращает HeapInt.IsZero()
```

<a id="sym-1263123"></a>

## Verse::VInt::IsNegative

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 62 · function

```
bool Verse::VInt::IsNegative() const
```

AST · строки 62–70

```
64 Если (IsInt32())
66   Возвращает AsInt32() < 0
68 Объявляет — VHeapInt& HeapInt = StaticCast<VHeapInt>();
69 Возвращает HeapInt.GetSign()
```

<a id="sym-1263124"></a>

## Verse::VInt::IsInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 72 · prototype

```
AUTORTFM_ENABLE bool Verse::VInt::IsInt64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263125"></a>

## Verse::VInt::AsInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 73 · prototype

```
AUTORTFM_ENABLE int64 Verse::VInt::AsInt64() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263126"></a>

## Verse::VInt::IsUint32

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 75 · prototype

```
AUTORTFM_ENABLE bool Verse::VInt::IsUint32() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263127"></a>

## Verse::VInt::AsUint32

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 76 · prototype

```
AUTORTFM_ENABLE uint32 Verse::VInt::AsUint32() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263128"></a>

## Verse::VInt::ConvertToFloat

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 78 · prototype

```
AUTORTFM_ENABLE VFloat Verse::VInt::ConvertToFloat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263129"></a>

## Verse::VInt::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 80 · prototype

```
VInt Verse::VInt::Add(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261824)

<a id="sym-1263130"></a>

## Verse::VInt::Sub

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 81 · prototype

```
VInt Verse::VInt::Sub(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261825)

<a id="sym-1263131"></a>

## Verse::VInt::Mul

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 82 · prototype

```
VInt Verse::VInt::Mul(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261826)

<a id="sym-1263132"></a>

## Verse::VInt::Div

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 83 · prototype

```
VInt Verse::VInt::Div(FAllocationContext Context,VInt Lhs,VInt Rhs,bool * bOutHasNonZeroRemainder=nullptr)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261827)

<a id="sym-1263133"></a>

## Verse::VInt::Mod

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 84 · prototype

```
VInt Verse::VInt::Mod(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261828)

<a id="sym-1263134"></a>

## Verse::VInt::Neg

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 85 · prototype

```
VInt Verse::VInt::Neg(FAllocationContext Context,VInt N)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261829)

<a id="sym-1263135"></a>

## Verse::VInt::Abs

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 86 · prototype

```
VInt Verse::VInt::Abs(FAllocationContext Context,VInt N)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261830)

<a id="sym-1263136"></a>

## Verse::VInt::Eq

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 87 · prototype

```
bool Verse::VInt::Eq(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261831)

<a id="sym-1263137"></a>

## Verse::VInt::Eq

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 88 · prototype

```
bool Verse::VInt::Eq(FAllocationContext Context,VInt Lhs,VValue Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261832)

<a id="sym-1263138"></a>

## Verse::VInt::Gt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 89 · prototype

```
bool Verse::VInt::Gt(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261834)

<a id="sym-1263139"></a>

## Verse::VInt::Lt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 90 · prototype

```
bool Verse::VInt::Lt(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261833)

<a id="sym-1263140"></a>

## Verse::VInt::Gte

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 91 · prototype

```
bool Verse::VInt::Gte(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261836)

<a id="sym-1263141"></a>

## Verse::VInt::Lte

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 92 · prototype

```
bool Verse::VInt::Lte(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261835)

<a id="sym-1263142"></a>

## Verse::VInt::AppendDecimalToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 96 · prototype

```
void Verse::VInt::AppendDecimalToString(FUtf8StringBuilderBase & Builder,FAllocationContext Context) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250240)

<a id="sym-1263143"></a>

## Verse::VInt::AppendHexToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 97 · prototype

```
void Verse::VInt::AppendHexToString(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250241)

<a id="sym-1263144"></a>

## Verse::VInt::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 98 · prototype

```
TSharedPtr<FJsonValue> Verse::VInt::ToJSON(FAllocationContext Context,EValueJSONFormat Format) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249649)

<a id="sym-1263145"></a>

## Verse::VInt::ConvertToFloatSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 101 · prototype

```
VFloat Verse::VInt::ConvertToFloatSlowPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263146"></a>

## Verse::VInt::AddSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 103 · prototype

```
VInt Verse::VInt::AddSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261837)

<a id="sym-1263147"></a>

## Verse::VInt::SubSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 104 · prototype

```
VInt Verse::VInt::SubSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261838)

<a id="sym-1263148"></a>

## Verse::VInt::MulSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 105 · prototype

```
VInt Verse::VInt::MulSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261839)

<a id="sym-1263149"></a>

## Verse::VInt::DivSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 106 · prototype

```
VInt Verse::VInt::DivSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs,bool * bOutHasNonZeroRemainder)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261840)

<a id="sym-1263150"></a>

## Verse::VInt::ModSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 107 · prototype

```
VInt Verse::VInt::ModSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261841)

<a id="sym-1263151"></a>

## Verse::VInt::NegSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 108 · prototype

```
VInt Verse::VInt::NegSlowPath(FAllocationContext Context,VInt N)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261843)

<a id="sym-1263152"></a>

## Verse::VInt::AbsSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 109 · prototype

```
VInt Verse::VInt::AbsSlowPath(FAllocationContext Context,VInt N)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261844)

<a id="sym-1263153"></a>

## Verse::VInt::EqSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 110 · prototype

```
bool Verse::VInt::EqSlowPath(FAllocationContext Context,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261842)

<a id="sym-1263154"></a>

## Verse::VInt::LtSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 111 · prototype

```
bool Verse::VInt::LtSlowPath(FAllocationContext,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261845)

<a id="sym-1263155"></a>

## Verse::VInt::GtSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 112 · prototype

```
bool Verse::VInt::GtSlowPath(FAllocationContext,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261846)

<a id="sym-1263156"></a>

## Verse::VInt::LteSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 113 · prototype

```
bool Verse::VInt::LteSlowPath(FAllocationContext,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261847)

<a id="sym-1263157"></a>

## Verse::VInt::GteSlowPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 114 · prototype

```
bool Verse::VInt::GteSlowPath(FAllocationContext,VInt Lhs,VInt Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261848)

<a id="sym-1263158"></a>

## Verse::VInt::AsHeapInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMInt.h, строка 116 · prototype

```
VHeapInt & Verse::VInt::AsHeapInt(FAllocationContext,VInt N)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261849)

<a id="sym-1263159"></a>

## Verse::VIntType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 23 · function

```
AUTORTFM_DISABLE VIntType & Verse::VIntType::New(FAllocationContext Context,VInt InMin,VInt InMax)
```

Границы Ctags · строки 23–26

```
25 Возвращает *new (Context.AllocateFastCell(sizeof(VIntType))) VIntType(Context, InMin, InMax)
```

<a id="sym-1263160"></a>

## Verse::VIntType::GetMin

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 28 · function

```
const VInt Verse::VIntType::GetMin() const
```

Возвращает результат Min.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Min.Get()
```

<a id="sym-1263161"></a>

## Verse::VIntType::GetMax

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 33 · function

```
const VInt Verse::VIntType::GetMax() const
```

Возвращает результат Max.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Max.Get()
```

<a id="sym-1263162"></a>

## Verse::VIntType::SubsumesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 38 · prototype

```
AUTORTFM_DISABLE bool Verse::VIntType::SubsumesImpl(FAllocationContext Context,VValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263163"></a>

## Verse::VIntType::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 40 · prototype

```
AUTORTFM_DISABLE void Verse::VIntType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263164"></a>

## Verse::VIntType::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 41 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VIntType::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263165"></a>

## Verse::VIntType::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 42 · prototype

```
AUTORTFM_DISABLE VValue Verse::VIntType::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263166"></a>

## Verse::VIntType::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 45 · prototype

```
AUTORTFM_DISABLE void Verse::VIntType::SerializeLayout(FAllocationContext Context,VIntType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263167"></a>

## Verse::VIntType::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 46 · prototype

```
AUTORTFM_DISABLE void Verse::VIntType::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263168"></a>

## Verse::VIntType::VIntType

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntType.h, строка 49 · function

```
Verse::VIntType::VIntType(FAllocationContext & Context,VInt InMin,VInt InMax)
```

AST · строки 49–54

```
50 Инициализирует — : VType(Context, &GlobalTrivialEmergentType.Get(Context)) , Min(Context, InMin) , Max(Context, InMax)
53 Пустое тело функции.
```

<a id="sym-1263169"></a>

## Verse::VIntrinsics::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 33 · function

```
VIntrinsics & Verse::VIntrinsics::New(FAllocationContext Context,VPackage & BuiltInPackage)
```

Границы Ctags · строки 33–36

```
35 Возвращает *new (Context.AllocateFastCell(sizeof(VIntrinsics))) VIntrinsics(Context, BuiltInPackage)
```

<a id="sym-1263170"></a>

## Verse::VIntrinsics::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 38 · prototype

```
void Verse::VIntrinsics::Initialize(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249629)

<a id="sym-1263171"></a>

## Verse::VIntrinsics::AbsImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 41 · prototype

```
FNativeCallResult Verse::VIntrinsics::AbsImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249632)

<a id="sym-1263172"></a>

## Verse::VIntrinsics::CeilImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 42 · prototype

```
FNativeCallResult Verse::VIntrinsics::CeilImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249633)

<a id="sym-1263173"></a>

## Verse::VIntrinsics::FloorImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 43 · prototype

```
FNativeCallResult Verse::VIntrinsics::FloorImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249634)

<a id="sym-1263174"></a>

## Verse::VIntrinsics::ConcatenateMapsImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 44 · prototype

```
FNativeCallResult Verse::VIntrinsics::ConcatenateMapsImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249635)

<a id="sym-1263175"></a>

## Verse::VIntrinsics::WeakMapTypeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 45 · prototype

```
FNativeCallResult Verse::VIntrinsics::WeakMapTypeImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249637)

<a id="sym-1263176"></a>

## Verse::VIntrinsics::FitsInPlayerMapImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 46 · prototype

```
FNativeCallResult Verse::VIntrinsics::FitsInPlayerMapImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249638)

<a id="sym-1263177"></a>

## Verse::VIntrinsics::MakePersistentMapImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 47 · prototype

```
FNativeCallResult Verse::VIntrinsics::MakePersistentMapImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249639)

<a id="sym-1263178"></a>

## Verse::VIntrinsics::MakeSessionVarImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 48 · prototype

```
FNativeCallResult Verse::VIntrinsics::MakeSessionVarImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249640)

<a id="sym-1263179"></a>

## Verse::VIntrinsics::NotifyPersistentMapMutationImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 49 · prototype

```
FNativeCallResult Verse::VIntrinsics::NotifyPersistentMapMutationImpl(FRunningContext Context,VValue Self,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249641)

<a id="sym-1263180"></a>

## Verse::VIntrinsics::VIntrinsics

Source/Runtime/CoreUObject/Public/VerseVM/VVMIntrinsics.h, строка 51 · prototype

```
Verse::VIntrinsics::VIntrinsics(FAllocationContext Context,VPackage & BuiltInPackage)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249630)

<a id="sym-1263181"></a>

## Verse::Persona::InjectLLMDescription

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 55 · prototype

```
void Verse::Persona::InjectLLMDescription(const UStruct * DeclaredIn,FProperty * Property,FJsonObject & FieldObject)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249659)

<a id="sym-1263182"></a>

## Verse::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 78 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::ToJSON(FRunningContext,VValue,EValueJSONFormat,AUTORTFM_IMPLICIT_DISABLE FToJsonCallback,uint32 RecursionDepth=0,FJsonObject * Defs=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263183"></a>

## Verse::Int64ToJson

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 81 · prototype

```
TSharedRef<FJsonValue> Verse::Int64ToJson(int64 Arg)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249643)

<a id="sym-1263184"></a>

## Verse::TryGetInt64

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 83 · prototype

```
bool Verse::TryGetInt64(const FJsonValue & JsonValue,int64 & Int64Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249644)

<a id="sym-1263185"></a>

## Verse::AUTORTFM_DISABLE_IF

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 85 · prototype

```
Verse::AUTORTFM_DISABLE_IF(WITH_VERSE_VM)
```

[Одноимённые определения макроса](macros.md#macro-35)

<a id="sym-1263186"></a>

## Verse::AUTORTFM_DISABLE_IF

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 87 · prototype

```
Verse::AUTORTFM_DISABLE_IF(WITH_VERSE_VM)
```

[Одноимённые определения макроса](macros.md#macro-35)

<a id="sym-1263187"></a>

## Verse::AUTORTFM_DISABLE_IF

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 90 · prototype

```
Verse::AUTORTFM_DISABLE_IF(WITH_VERSE_VM)
```

[Одноимённые определения макроса](macros.md#macro-35)

<a id="sym-1263188"></a>

## Verse::Unwrap

Source/Runtime/CoreUObject/Public/VerseVM/VVMJson.h, строка 92 · prototype

```
TSharedPtr<FJsonValue> Verse::Unwrap(const FJsonValue & Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249648)

<a id="sym-1263189"></a>

## Verse::AddLeakedObjectForLazyInitialization

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 15 · prototype

```
void Verse::AddLeakedObjectForLazyInitialization(void * Object)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249660)

<a id="sym-1263190"></a>

## Verse::TLazyInitialized::TLazyInitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 30 · prototype

```
Verse::TLazyInitialized::TLazyInitialized()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263191"></a>

## Verse::TLazyInitialized::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 32 · function

```
T & Verse::TLazyInitialized::Get()
```

Границы Ctags · строки 32–44

```
34 Объявляет — T* Result = Data.load(std::memory_order_relaxed);
35 Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
36 Если (Result)
38   Возвращает *Result
40 Иначе
42   Возвращает GetSlow()
```

<a id="sym-1263192"></a>

## Verse::TLazyInitialized::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 46 · function

```
T & Verse::TLazyInitialized::operator *()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает Get()
```

<a id="sym-1263193"></a>

## Verse::TLazyInitialized::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 51 · function

```
T * Verse::TLazyInitialized::operator ->()
```

AST · строки 51–54

```
53 Возвращает &Get()
```

<a id="sym-1263194"></a>

## Verse::TLazyInitialized::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 56 · function

```
const T & Verse::TLazyInitialized::Get() const
```

Границы Ctags · строки 56–59

```
58 Возвращает const_cast<TLazyInitialized*>(this)->Get()
```

<a id="sym-1263195"></a>

## Verse::TLazyInitialized::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 61 · function

```
const T & Verse::TLazyInitialized::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает Get()
```

<a id="sym-1263196"></a>

## Verse::TLazyInitialized::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 66 · function

```
const T * Verse::TLazyInitialized::operator ->() const
```

AST · строки 66–69

```
68 Возвращает &Get()
```

<a id="sym-1263197"></a>

## Verse::TLazyInitialized::GetSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMLazyInitialized.h, строка 72 · function

```
FORCENOINLINE T & Verse::TLazyInitialized::GetSlow()
```

Границы Ctags · строки 72–89

```
74 Объявляет — T* Object = new T();
75 Объявляет — T* Expected = nullptr;
76 Вызывает Data.compare_exchange_strong(Expected, Object)
77 Объявляет — T* Result;
78 Если (Expected)
80   Вызывает AddLeakedObjectForLazyInitialization(Object)
81   Записывает в Result значение Expected
83 Иначе
85   Записывает в Result значение Object
87 Вызывает V_DIE_UNLESS(Data.load() == Result)
88 Возвращает *Result
```

<a id="sym-1263198"></a>

## Verse::FLoadFieldCacheCase::FLoadFieldCacheCase

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 17 · prototype

```
Verse::FLoadFieldCacheCase::FLoadFieldCacheCase()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263199"></a>

## Verse::FLoadFieldCacheCase::FLoadFieldCacheCase

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 18 · function

```
Verse::FLoadFieldCacheCase::FLoadFieldCacheCase(const FLoadFieldCacheCase & Other)
```

AST · строки 18–23

```
19 Инициализирует — : Kind(Other.Kind) , EmergentTypeOffset(Other.EmergentTypeOffset)
22 Записывает в U.Offset значение Other.U.Offset
```

<a id="sym-1263200"></a>

## Verse::FLoadFieldCacheCase::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 25 · function

```
FLoadFieldCacheCase & Verse::FLoadFieldCacheCase::operator =(const FLoadFieldCacheCase & Other)
```

Границы Ctags · строки 25–31

```
27 Записывает в Kind значение Other.Kind
28 Записывает в EmergentTypeOffset значение Other.EmergentTypeOffset
29 Записывает в U.Offset значение Other.U.Offset
30 Возвращает *this
```

<a id="sym-1263201"></a>

## Verse::FLoadFieldCacheCase::Offset

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 42 · function

```
FLoadFieldCacheCase Verse::FLoadFieldCacheCase::Offset(VEmergentType * EmergentType,uint64 Offset)
```

AST · строки 42–49

```
44 Объявляет — FLoadFieldCacheCase Result;
45 Записывает в Result.Kind значение EKind::Offset
46 Записывает в Result.EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
47 Записывает в Result.U.Offset значение Offset
48 Возвращает Result
```

<a id="sym-1263202"></a>

## Verse::FLoadFieldCacheCase::Constant

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 51 · function

```
FLoadFieldCacheCase Verse::FLoadFieldCacheCase::Constant(VEmergentType * EmergentType,VValue Value)
```

AST · строки 51–58

```
53 Объявляет — FLoadFieldCacheCase Result;
54 Записывает в Result.Kind значение EKind::ConstantValue
55 Записывает в Result.EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
56 Записывает в Result.U.Value значение Value
57 Возвращает Result
```

<a id="sym-1263203"></a>

## Verse::FLoadFieldCacheCase::Function

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 60 · function

```
FLoadFieldCacheCase Verse::FLoadFieldCacheCase::Function(VEmergentType * EmergentType,VFunction * Function)
```

AST · строки 60–68

```
62 Объявляет — FLoadFieldCacheCase Result;
63 Записывает в Result.Kind значение EKind::ConstantFunction
64 Записывает в Result.EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
65 Записывает в Result.U.Function значение Function
66 Вызывает V_DIE_UNLESS(Function)
67 Возвращает Result
```

<a id="sym-1263204"></a>

## Verse::FLoadFieldCacheCase::Accessor

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 70 · function

```
FLoadFieldCacheCase Verse::FLoadFieldCacheCase::Accessor(VEmergentType * EmergentType,VAccessor * Accessor)
```

AST · строки 70–78

```
72 Объявляет — FLoadFieldCacheCase Result;
73 Записывает в Result.Kind значение EKind::Accessor
74 Записывает в Result.EmergentTypeOffset значение FHeap::EmergentTypePtrToOffset(EmergentType)
75 Записывает в Result.U.Accessor значение Accessor
76 Вызывает V_DIE_UNLESS(Accessor)
77 Возвращает Result
```

<a id="sym-1263205"></a>

## Verse::FLoadFieldCacheCase::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMLoadFieldInlineCache.h, строка 80 · function

```
Verse::FLoadFieldCacheCase::operator bool()
```

Результат определяет оператор != для левого операнда Kind и правого операнда EKind::Invalid.

Границы Ctags · строки 80–80

```
80 Возвращает Kind != EKind::Invalid
```

<a id="sym-1263206"></a>

## Verse::FLocalAllocator::FLocalAllocator

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 18 · prototype

```
Verse::FLocalAllocator::FLocalAllocator()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263207"></a>

## Verse::FLocalAllocator::~FLocalAllocator

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 19 · prototype

```
Verse::FLocalAllocator::~FLocalAllocator()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249661)

<a id="sym-1263208"></a>

## Verse::FLocalAllocator::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 21 · prototype

```
void Verse::FLocalAllocator::Initialize(FSubspace * Subspace,size_t Size)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249662)

<a id="sym-1263209"></a>

## Verse::FLocalAllocator::Stop

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 22 · prototype

```
void Verse::FLocalAllocator::Stop()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249663)

<a id="sym-1263210"></a>

## Verse::FLocalAllocator::Allocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 23 · prototype

```
std::byte * Verse::FLocalAllocator::Allocate()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249664)

<a id="sym-1263211"></a>

## Verse::FLocalAllocator::TryAllocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocalAllocator.h, строка 24 · prototype

```
std::byte * Verse::FLocalAllocator::TryAllocate()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249665)

<a id="sym-1263212"></a>

## Verse::FLocation::FLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 19 · prototype

```
Verse::FLocation::FLocation()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263213"></a>

## Verse::FLocation::FLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 21 · function

```
Verse::FLocation::FLocation(uint32 Line)
```

AST · строки 21–24

```
22 Инициализирует — : Line(Line)
23 Пустое тело функции.
```

<a id="sym-1263214"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 26 · function

```
bool Verse::operator ==(FLocation Left,FLocation Right)
```

Результат определяет оператор == для левого операнда Left.Line и правого операнда Right.Line.

AST · строки 26–29

```
28 Возвращает Left.Line == Right.Line
```

<a id="sym-1263215"></a>

## Verse::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 31 · function

```
bool Verse::operator !=(FLocation Left,FLocation Right)
```

Результат определяет оператор != для левого операнда Left.Line и правого операнда Right.Line.

AST · строки 31–34

```
33 Возвращает Left.Line != Right.Line
```

<a id="sym-1263216"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 36 · function

```
uint32 Verse::GetTypeHash(const FLocation & Location)
```

AST · строки 36–39

```
38 Возвращает ::GetTypeHash(Location.Line)
```

<a id="sym-1263217"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 42 · function

```
void Verse::Visit(TVisitor & Visitor,FLocation & Value)
```

AST · строки 42–45

```
44 Вызывает Visitor.Visit(Value.Line, TEXT("Line"))
```

<a id="sym-1263218"></a>

## Verse::EmptyLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMLocation.h, строка 50 · function

```
FLocation Verse::EmptyLocation()
```

AST · строки 50–53

```
52 Возвращает FLocation{0}
```

<a id="sym-1263219"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/VerseVM/VVMLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVerseVM,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1263220"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/VerseVM/VVMLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVerseGC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1263221"></a>

## Verse::VMapBase::RangedForIterator::RangedForIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 48 · function

```
Verse::VMapBase::RangedForIterator::RangedForIterator(const VMapBase * Map,uint32 Index)
```

AST · строки 48–50

```
49 Инициализирует — : Map(Map) , Index(Index)
50 Пустое тело функции.
```

<a id="sym-1263222"></a>

## Verse::VMapBase::RangedForIterator::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 51 · function

```
TPair<VValue,VValue> Verse::VMapBase::RangedForIterator::operator *() const
```

AST · строки 51–55

```
53 Объявляет — const PairType& Pair = Map->GetPairTable()[Map->GetSequenceTable()[Index]];
54 Возвращает {Pair.Key.Get().Follow(), Pair.Value.Get().Follow()}
```

<a id="sym-1263223"></a>

## Verse::VMapBase::RangedForIterator::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 56 · function

```
bool Verse::VMapBase::RangedForIterator::operator ==(const RangedForIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 56–56

```
56 Возвращает Index == Rhs.Index
```

<a id="sym-1263224"></a>

## Verse::VMapBase::RangedForIterator::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 57 · function

```
bool Verse::VMapBase::RangedForIterator::operator !=(const RangedForIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 57–57

```
57 Возвращает Index != Rhs.Index
```

<a id="sym-1263225"></a>

## Verse::VMapBase::RangedForIterator::operator ++

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 58 · function

```
RangedForIterator & Verse::VMapBase::RangedForIterator::operator ++()
```

Границы Ctags · строки 58–62

```
60 Операция — ++Index
61 Возвращает *this
```

<a id="sym-1263226"></a>

## Verse::VMapBase::VMapBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 69 · prototype

```
Verse::VMapBase::VMapBase(FAllocationContext Context,uint32 InitialCapacity,VEmergentType * Type)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261857)

<a id="sym-1263227"></a>

## Verse::VMapBase::VMapBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 71 · prototype

```
Verse::VMapBase::VMapBase(FAllocationContext Context,uint32 MaxNumEntries,const GetEntryByIndex & GetEntry,VEmergentType * Type)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261858)

<a id="sym-1263228"></a>

## Verse::VMapBase::AddWithoutLocking

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 75 · prototype

```
AUTORTFM_DISABLE TPair<uint32,bool> Verse::VMapBase::AddWithoutLocking(FAllocationContext Context,uint32 KeyHash,VValue Key,VValue Value,bool bTransactional=false)
```

Комментарий исходника

```
This should only be called if you already have the required mutexes or know you don't need them.
Returns the slot in the data table where the value was inserted and a boolean indicating if an existing entry was replaced.
```

<a id="sym-1263229"></a>

## Verse::VMapBase::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 78 · function

```
uint32 Verse::VMapBase::Num() const
```

AST · строки 78–81

```
80 Возвращает NumElements
```

<a id="sym-1263230"></a>

## Verse::VMapBase::FindByHashWithSlot

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 83 · prototype

```
AUTORTFM_DISABLE VValue Verse::VMapBase::FindByHashWithSlot(FAllocationContext Context,uint32 Hash,VValue Key,uint32 * OutSlot)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-1264.md#sym-1263231) · [строка 92](symbols-1264.md#sym-1263232)

<a id="sym-1263231"></a>

## Verse::VMapBase::FindWithSlot

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 84 · function

```
AUTORTFM_DISABLE VValue Verse::VMapBase::FindWithSlot(FAllocationContext Context,VValue Key,SequenceType * OutSlot)
```

AST · строки 84–88

```
86 Объявляет — uint32 Hash = GetTypeHash(Key);
87 Возвращает FindByHashWithSlot(Context, Hash, Key, OutSlot)
```

<a id="sym-1263232"></a>

## Verse::VMapBase::FindByHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 89 · function

```
AUTORTFM_DISABLE VValue Verse::VMapBase::FindByHash(FAllocationContext Context,uint32 Hash,VValue Key)
```

AST · строки 89–93

```
91 Объявляет — SequenceType Slot;
92 Возвращает FindByHashWithSlot(Context, Hash, Key, &Slot)
```

<a id="sym-1263233"></a>

## Verse::VMapBase::Find

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 94 · function

```
AUTORTFM_DISABLE VValue Verse::VMapBase::Find(FAllocationContext Context,VValue Key)
```

AST · строки 94–98

```
96 Объявляет — uint32 Hash = GetTypeHash(Key);
97 Возвращает FindByHash(Context, Hash, Key)
```

<a id="sym-1263234"></a>

## Verse::VMapBase::GetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 102 · function

```
VValue Verse::VMapBase::GetKey(uint32 Index)
```

AST · строки 102–108

```
104 Вызывает check(Index < Capacity)
105 Объявляет — PairType* PairTable = GetPairTable();
106 Объявляет — SequenceType* SequenceTable = GetSequenceTable();
107 Возвращает PairTable[SequenceTable[Index]].Key.Follow()
```

<a id="sym-1263235"></a>

## Verse::VMapBase::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 110 · function

```
VValue Verse::VMapBase::GetValue(uint32 Index)
```

AST · строки 110–116

```
112 Вызывает check(Index < Capacity)
113 Объявляет — PairType* PairTable = GetPairTable();
114 Объявляет — SequenceType* SequenceTable = GetSequenceTable();
115 Возвращает PairTable[SequenceTable[Index]].Value.Follow()
```

<a id="sym-1263236"></a>

## Verse::VMapBase::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 118 · prototype

```
AUTORTFM_DISABLE void Verse::VMapBase::Add(FAllocationContext Context,VValue Key,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263237"></a>

## Verse::VMapBase::AddTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 120 · prototype

```
void Verse::VMapBase::AddTransactionally(FAllocationContext Context,VValue Key,VValue Value)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261856)

<a id="sym-1263238"></a>

## Verse::VMapBase::Reserve

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 122 · prototype

```
AUTORTFM_DISABLE void Verse::VMapBase::Reserve(FAllocationContext Context,uint32 InCapacity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 264](symbols-1250.md#sym-1249682) · [строка 46](symbols-1262.md#sym-1261857) · [строка 58](symbols-1262.md#sym-1261858)

<a id="sym-1263239"></a>

## Verse::VMapBase::GetPairTableSizeForCapacity

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 124 · function

```
size_t Verse::VMapBase::GetPairTableSizeForCapacity(uint32 InCapacity) const
```

AST · строки 124–127

```
126 Возвращает sizeof(PairType) * InCapacity
```

<a id="sym-1263240"></a>

## Verse::VMapBase::GetSequenceTableSizeForCapacity

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 128 · function

```
size_t Verse::VMapBase::GetSequenceTableSizeForCapacity(uint32 InCapacity) const
```

AST · строки 128–131

```
130 Возвращает sizeof(SequenceType) * InCapacity
```

<a id="sym-1263241"></a>

## Verse::VMapBase::GetPairTableSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 132 · function

```
size_t Verse::VMapBase::GetPairTableSize() const
```

Возвращает результат GetPairTableSizeForCapacity с аргументами Capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает GetPairTableSizeForCapacity(Capacity)
```

<a id="sym-1263242"></a>

## Verse::VMapBase::GetSequenceTableSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 136 · function

```
size_t Verse::VMapBase::GetSequenceTableSize() const
```

Возвращает результат GetSequenceTableSizeForCapacity с аргументами Capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает GetSequenceTableSizeForCapacity(Capacity)
```

<a id="sym-1263243"></a>

## Verse::VMapBase::GetAllocatedSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 140 · function

```
size_t Verse::VMapBase::GetAllocatedSize() const
```

AST · строки 140–143

```
142 Возвращает GetPairTableSize() + GetSequenceTableSize()
```

<a id="sym-1263244"></a>

## Verse::VMapBase::GetPairTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 144 · function

```
const PairType * Verse::VMapBase::GetPairTable() const
```

AST · строки 144–147

```
146 Возвращает Data.Get().GetPtr()
```

<a id="sym-1263245"></a>

## Verse::VMapBase::GetSequenceTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 148 · function

```
const SequenceType * Verse::VMapBase::GetSequenceTable() const
```

AST · строки 148–151

```
150 Возвращает SequenceData.Get().GetPtr()
```

<a id="sym-1263246"></a>

## Verse::VMapBase::GetPairTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 152 · function

```
PairType * Verse::VMapBase::GetPairTable()
```

AST · строки 152–155

```
154 Возвращает Data.Get().GetPtr()
```

<a id="sym-1263247"></a>

## Verse::VMapBase::GetSequenceTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 156 · function

```
SequenceType * Verse::VMapBase::GetSequenceTable()
```

AST · строки 156–159

```
158 Возвращает SequenceData.Get().GetPtr()
```

<a id="sym-1263248"></a>

## Verse::VMapBase::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 163 · function

```
AUTORTFM_DISABLE MapType & Verse::VMapBase::New(FAllocationContext Context,uint32 InitialCapacity=0)
```

Границы Ctags · строки 163–168

```
165 Объявляет — std::byte* Cell = Context.AllocateFastCell(sizeof(MapType));
166 Объявляет — VEmergentType& EmergentType = MapType::GlobalTrivialEmergentType.Get(Context);
167 Возвращает *new (Cell) MapType{Context, InitialCapacity, &EmergentType}
```

<a id="sym-1263249"></a>

## Verse::VMapBase::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 171 · prototype

```
MapType & Verse::VMapBase::New(FAllocationContext Context,uint32 MaxNumEntries,const GetEntryByIndex & GetEntry)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261859)

<a id="sym-1263250"></a>

## Verse::VMapBase::ForEachImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 174 · prototype

```
void Verse::VMapBase::ForEachImpl(FunctionType)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249686)

<a id="sym-1263251"></a>

## Verse::VMapBase::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 177 · prototype

```
void Verse::VMapBase::ForEach(FunctionType)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249687)

<a id="sym-1263252"></a>

## Verse::VMapBase::TraverseImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 180 · prototype

```
AUTORTFM_DISABLE MapType & Verse::VMapBase::TraverseImpl(FAllocationContext,FunctionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263253"></a>

## Verse::VMapBase::Traverse

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 183 · prototype

```
AUTORTFM_DISABLE MapType & Verse::VMapBase::Traverse(FAllocationContext,FunctionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263254"></a>

## Verse::VMapBase::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 185 · prototype

```
AUTORTFM_DISABLE VValue Verse::VMapBase::MeltImpl(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263255"></a>

## Verse::VMapBase::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 187 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VMapBase::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263256"></a>

## Verse::VMapBase::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 189 · prototype

```
uint32 Verse::VMapBase::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249671)

<a id="sym-1263257"></a>

## Verse::VMapBase::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 191 · prototype

```
void Verse::VMapBase::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249672)

<a id="sym-1263258"></a>

## Verse::VMapBase::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 193 · prototype

```
AUTORTFM_DISABLE void Verse::VMapBase::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263259"></a>

## Verse::VMapBase::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 194 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VMapBase::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263260"></a>

## Verse::VMapBase::SerializeLayoutImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 197 · prototype

```
AUTORTFM_DISABLE void Verse::VMapBase::SerializeLayoutImpl(FAllocationContext Context,MapType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263261"></a>

## Verse::VMapBase::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 199 · prototype

```
AUTORTFM_DISABLE void Verse::VMapBase::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263262"></a>

## Verse::VMapBase::begin

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 203 · function

```
RangedForIterator Verse::VMapBase::begin() const
```

AST · строки 203–207

```
205 Объявляет — RangedForIterator it(this, 0);
206 Возвращает it
```

<a id="sym-1263263"></a>

## Verse::VMapBase::end

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 209 · function

```
RangedForIterator Verse::VMapBase::end() const
```

AST · строки 209–213

```
211 Объявляет — RangedForIterator it(this, NumElements);
212 Возвращает it
```

<a id="sym-1263264"></a>

## Verse::VMap::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 229 · function

```
AUTORTFM_DISABLE void Verse::VMap::SerializeLayout(FAllocationContext Context,VMap * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 229–229

```
229 Вызывает SerializeLayoutImpl<VMap>(Context, This, Visitor)
```

<a id="sym-1263265"></a>

## Verse::VMutableMap::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 239 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VMutableMap::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263266"></a>

## Verse::VMutableMap::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 241 · function

```
AUTORTFM_DISABLE void Verse::VMutableMap::SerializeLayout(FAllocationContext Context,VMutableMap * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 241–241

```
241 Вызывает SerializeLayoutImpl<VMutableMap>(Context, This, Visitor)
```

<a id="sym-1263267"></a>

## Verse::VPersistentMap::Register

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 249 · prototype

```
AUTORTFM_DISABLE VPersistentMap & Verse::VPersistentMap::Register(FAllocationContext Context,FString Path,FString RelativePath,EPersistenceExternalAccess,UObject * Outer,VValue ValueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263268"></a>

## Verse::VPersistentMap::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 251 · prototype

```
AUTORTFM_DISABLE void Verse::VPersistentMap::SerializeLayout(FAllocationContext Context,VPersistentMap * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263269"></a>

## Verse::VPersistentMap::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 253 · prototype

```
AUTORTFM_DISABLE void Verse::VPersistentMap::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263270"></a>

## Verse::VPersistentMap::GetValueType

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 255 · function

```
VType & Verse::VPersistentMap::GetValueType() const
```

Границы Ctags · строки 255–255

```
255 Возвращает ValueType.Get().StaticCast<VType>()
```

<a id="sym-1263271"></a>

## Verse::VPersistentMap::NotifyKeyUpdate

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 257 · prototype

```
void Verse::VPersistentMap::NotifyKeyUpdate(FAllocationContext Context,VValue Key,VValue Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249701)

<a id="sym-1263272"></a>

## Verse::VPersistentMap::VPersistentMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 266 · function

```
AUTORTFM_DISABLE Verse::VPersistentMap::VPersistentMap(FAllocationContext Context,FString Path,FString RelativePath,EPersistenceExternalAccess ExternalAccess,VValue ValueType)
```

Границы Ctags · строки 266–273

```
272 Пустое тело функции.
```

<a id="sym-1263273"></a>

## Verse::VPersistentMap::VPersistentMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 275 · function

```
AUTORTFM_DISABLE Verse::VPersistentMap::VPersistentMap(FAllocationContext Context)
```

Границы Ctags · строки 275–278

```
277 Пустое тело функции.
```

<a id="sym-1263274"></a>

## Verse::VPersistentMap::RegisterWithSaveService

Source/Runtime/CoreUObject/Public/VerseVM/VVMMap.h, строка 280 · prototype

```
void Verse::VPersistentMap::RegisterWithSaveService(FName MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249705)

<a id="sym-1263275"></a>

## Verse::FMarkStack::FMarkStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 23 · prototype

```
Verse::FMarkStack::FMarkStack()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263276"></a>

## Verse::FMarkStack::~FMarkStack

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 26 · prototype

```
Verse::FMarkStack::~FMarkStack()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249711)

Комментарий исходника

```
It's illegal to destroy a mark stack that has anything in it.
```

<a id="sym-1263277"></a>

## Verse::FMarkStack::IsEmpty

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 28 · function

```
bool Verse::FMarkStack::IsEmpty() const
```

Возвращает результат Stack.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Stack.IsEmpty()
```

<a id="sym-1263278"></a>

## Verse::FMarkStack::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 33 · function

```
size_t Verse::FMarkStack::Num() const
```

Возвращает результат Stack.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Stack.Num()
```

<a id="sym-1263279"></a>

## Verse::FMarkStack::Pop

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 38 · function

```
VCell * Verse::FMarkStack::Pop()
```

AST · строки 38–48

```
40 Если (IsEmpty())
42   Возвращает nullptr
44 Иначе
46   Возвращает Stack.Pop(EAllowShrinking::No)
```

<a id="sym-1263280"></a>

## Verse::FMarkStack::TryMarkNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 50 · function

```
bool Verse::FMarkStack::TryMarkNonNull(const VCell * Cell)
```

AST · строки 50–58

```
52 Если (!FHeap::IsMarked(Cell))
54   Вызывает MarkSlow(Cell)
55   Возвращает true
57 Возвращает false
```

<a id="sym-1263281"></a>

## Verse::FMarkStack::MarkNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 60 · function

```
void Verse::FMarkStack::MarkNonNull(const VCell * Cell)
```

AST · строки 60–66

```
62 Если (!FHeap::IsMarked(Cell))
64   Вызывает MarkSlow(Cell)
```

<a id="sym-1263282"></a>

## Verse::FMarkStack::FencedMarkNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 68 · function

```
void Verse::FMarkStack::FencedMarkNonNull(const VCell * Cell)
```

AST · строки 68–74

```
70 Если (!FHeap::IsMarked(Cell))
72   Вызывает FencedMarkSlow(Cell)
```

<a id="sym-1263283"></a>

## Verse::FMarkStack::Mark

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 76 · function

```
void Verse::FMarkStack::Mark(const VCell * Cell)
```

AST · строки 76–82

```
78 Если (Cell)
80   Вызывает MarkNonNull(Cell)
```

<a id="sym-1263284"></a>

## Verse::FMarkStack::MarkAuxNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 84 · function

```
void Verse::FMarkStack::MarkAuxNonNull(const void * Aux)
```

AST · строки 84–90

```
86 Если (!FHeap::IsMarked(Aux))
88   Вызывает MarkAuxSlow(Aux)
```

<a id="sym-1263285"></a>

## Verse::FMarkStack::FencedMarkAuxNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 92 · function

```
void Verse::FMarkStack::FencedMarkAuxNonNull(const void * Aux)
```

AST · строки 92–98

```
94 Если (!FHeap::IsMarked(Aux))
96   Вызывает FencedMarkAuxSlow(Aux)
```

<a id="sym-1263286"></a>

## Verse::FMarkStack::MarkAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 100 · function

```
void Verse::FMarkStack::MarkAux(const void * Aux)
```

AST · строки 100–106

```
102 Если (Aux)
104   Вызывает MarkAuxNonNull(Aux)
```

<a id="sym-1263287"></a>

## Verse::FMarkStack::MarkNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 108 · function

```
void Verse::FMarkStack::MarkNonNull(const UObject * Object)
```

AST · строки 108–114

```
110 Если (ensure(UE::GC::GIsFrankenGCCollecting))
112   Вызывает Object->VerseMarkAsReachable()
```

<a id="sym-1263288"></a>

## Verse::FMarkStack::Mark

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 116 · function

```
void Verse::FMarkStack::Mark(const UObject * Object)
```

AST · строки 116–122

```
118 Если (Object)
120   Вызывает MarkNonNull(Object)
```

<a id="sym-1263289"></a>

## Verse::FMarkStack::Append

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 124 · function

```
void Verse::FMarkStack::Append(FMarkStack && Other)
```

AST · строки 124–127

```
126 Вызывает Stack.Append(MoveTemp(Other.Stack))
```

<a id="sym-1263290"></a>

## Verse::FMarkStack::ReportNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 129 · function

```
void Verse::FMarkStack::ReportNativeBytes(size_t Bytes)
```

Передаёт управление FHeap::ReportMarkedNativeBytes с аргументами Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает FHeap::ReportMarkedNativeBytes(Bytes)
```

<a id="sym-1263291"></a>

## Verse::FMarkStack::MarkSlowImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 136 · prototype

```
void Verse::FMarkStack::MarkSlowImpl(const VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249712)

<a id="sym-1263292"></a>

## Verse::FMarkStack::MarkSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 138 · prototype

```
void Verse::FMarkStack::MarkSlow(const VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249713)

<a id="sym-1263293"></a>

## Verse::FMarkStack::FencedMarkSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 139 · prototype

```
void Verse::FMarkStack::FencedMarkSlow(const VCell * Cell)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249714)

<a id="sym-1263294"></a>

## Verse::FMarkStack::MarkAuxSlowImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 142 · prototype

```
void Verse::FMarkStack::MarkAuxSlowImpl(const void * Aux)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249715)

<a id="sym-1263295"></a>

## Verse::FMarkStack::MarkAuxSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 144 · prototype

```
void Verse::FMarkStack::MarkAuxSlow(const void * Aux)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249716)

<a id="sym-1263296"></a>

## Verse::FMarkStack::FencedMarkAuxSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStack.h, строка 145 · prototype

```
void Verse::FMarkStack::FencedMarkAuxSlow(const void * Aux)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249717)

<a id="sym-1263297"></a>

## Verse::FMarkStackVisitor::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 18 · prototype

```
Verse::FMarkStackVisitor::UE_NONCOPYABLE(FMarkStackVisitor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1263298"></a>

## Verse::FMarkStackVisitor::FMarkStackVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 22 · function

```
Verse::FMarkStackVisitor::FMarkStackVisitor(FMarkStack & InMarkStack)
```

AST · строки 22–25

```
23 Инициализирует — : MarkStack(InMarkStack)
24 Пустое тело функции.
```

<a id="sym-1263299"></a>

## Verse::FMarkStackVisitor::VisitNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 27 · function

```
void Verse::FMarkStackVisitor::VisitNonNull(VCell * InCell,const TCHAR *)
```

Передаёт управление MarkStack.MarkNonNull с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает MarkStack.MarkNonNull(InCell)
```

<a id="sym-1263300"></a>

## Verse::FMarkStackVisitor::VisitNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 32 · function

```
void Verse::FMarkStackVisitor::VisitNonNull(UObject * InObject,const TCHAR *)
```

Передаёт управление MarkStack.MarkNonNull с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает MarkStack.MarkNonNull(InObject)
```

<a id="sym-1263301"></a>

## Verse::FMarkStackVisitor::VisitAuxNonNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 37 · function

```
void Verse::FMarkStackVisitor::VisitAuxNonNull(void * InAux,const TCHAR *)
```

Передаёт управление MarkStack.MarkAuxNonNull с аргументами InAux. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает MarkStack.MarkAuxNonNull(InAux)
```

<a id="sym-1263302"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 42 · function

```
void Verse::FMarkStackVisitor::Visit(VCell * InCell,const TCHAR * ElementName)
```

AST · строки 42–48

```
44 Если (InCell != nullptr)
46   Вызывает VisitNonNull(InCell, ElementName)
```

<a id="sym-1263303"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 50 · function

```
void Verse::FMarkStackVisitor::Visit(UObject * InObject,const TCHAR * ElementName)
```

AST · строки 50–56

```
52 Если (InObject != nullptr)
54   Вызывает VisitNonNull(InObject, ElementName)
```

<a id="sym-1263304"></a>

## Verse::FMarkStackVisitor::VisitAux

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 58 · function

```
void Verse::FMarkStackVisitor::VisitAux(void * Aux,const TCHAR *)
```

AST · строки 58–64

```
60 Если (Aux != nullptr)
62   Вызывает VisitAuxNonNull(Aux, TEXT(""))
```

<a id="sym-1263305"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 66 · prototype

```
void Verse::FMarkStackVisitor::Visit(VValue,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261863)

<a id="sym-1263306"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 71 · function

```
void Verse::FMarkStackVisitor::Visit(TWriteBarrier<T> & Value,const TCHAR *)
```

AST · строки 71–74

```
73 Вызывает Visit(Value.Get(), TEXT(""))
```

<a id="sym-1263307"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 77 · function

```
void Verse::FMarkStackVisitor::Visit(TObjectPtr<T> & Value,const TCHAR *)
```

AST · строки 77–80

```
79 Вызывает Visit(Value.Get(), TEXT(""))
```

<a id="sym-1263308"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 83 · prototype

```
void Verse::FMarkStackVisitor::Visit(T &,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261861)

<a id="sym-1263309"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 86 · function

```
void Verse::FMarkStackVisitor::Visit(T * Values,uint64 Count,const TCHAR *)
```

AST · строки 86–89

```
88 Вызывает Visit(Values, Values + Count, TEXT(""))
```

<a id="sym-1263310"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 92 · prototype

```
void Verse::FMarkStackVisitor::Visit(T Begin,T End,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261862)

<a id="sym-1263311"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 96 · prototype

```
void Verse::FMarkStackVisitor::Visit(TArray<ElementType,AllocatorType> & Values,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261864)

Комментарий исходника

```
Arrays
```

<a id="sym-1263312"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 100 · prototype

```
void Verse::FMarkStackVisitor::Visit(TSet<ElementType,KeyFuncs,Allocator> & Values,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261865)

Комментарий исходника

```
Sets
```

<a id="sym-1263313"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 104 · prototype

```
void Verse::FMarkStackVisitor::Visit(TMap<KeyType,ValueType,SetAllocator,KeyFuncs> & Values,const TCHAR *)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261866)

Комментарий исходника

```
Maps
```

<a id="sym-1263314"></a>

## Verse::FMarkStackVisitor::IsMarked

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 106 · function

```
bool Verse::FMarkStackVisitor::IsMarked(VCell * InCell,const TCHAR *)
```

Возвращает результат FHeap::IsMarked с аргументами InCell. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FHeap::IsMarked(InCell)
```

<a id="sym-1263315"></a>

## Verse::FMarkStackVisitor::ReportNativeBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 111 · function

```
void Verse::FMarkStackVisitor::ReportNativeBytes(size_t Bytes)
```

Передаёт управление MarkStack.ReportNativeBytes с аргументами Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает MarkStack.ReportNativeBytes(Bytes)
```

<a id="sym-1263316"></a>

## Verse::FMarkStackVisitor::MarkNativeStructAsReachable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 116 · function

```
void Verse::FMarkStackVisitor::MarkNativeStructAsReachable(VNativeStruct * NativeStruct)
```

Передаёт управление UE::GC::MarkNativeStructAsReachable с аргументами NativeStruct. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает UE::GC::MarkNativeStructAsReachable(NativeStruct)
```

<a id="sym-1263317"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 123 · function

```
void Verse::FMarkStackVisitor::Visit(uint8 Value,const TCHAR * ElementName)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1263318"></a>

## Verse::FMarkStackVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMMarkStackVisitor.h, строка 124 · function

```
void Verse::FMarkStackVisitor::Visit(uint32 Value,const TCHAR * ElementName)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1263319"></a>

## Verse::VMutableArray::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 24 · prototype

```
void Verse::VMutableArray::Reset(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249720)

<a id="sym-1263320"></a>

## Verse::VMutableArray::ResetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 26 · prototype

```
void Verse::VMutableArray::ResetTransactionally(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249721)

<a id="sym-1263321"></a>

## Verse::VMutableArray::AddValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 29 · function

```
AUTORTFM_DISABLE void Verse::VMutableArray::AddValue(FAllocationContext Context,VValue Value)
```

AST · строки 29–32

```
31 Вызывает AddValue<EWriteMode::NonTransactional>(Context, Value)
```

<a id="sym-1263322"></a>

## Verse::VMutableArray::AddValueTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 34 · function

```
AUTORTFM_DISABLE void Verse::VMutableArray::AddValueTransactionally(FAllocationContext Context,VValue Value)
```

AST · строки 34–37

```
36 Вызывает AddValue<EWriteMode::Transactional>(Context, Value)
```

<a id="sym-1263323"></a>

## Verse::VMutableArray::AddValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 40 · prototype

```
AUTORTFM_DISABLE void Verse::VMutableArray::AddValue(FAllocationContext,VValue)
```

[Разбор связанной реализации](symbols-1264.md#sym-1263321)

<a id="sym-1263324"></a>

## Verse::VMutableArray::RemoveRange

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 43 · prototype

```
void Verse::VMutableArray::RemoveRange(FAccessContext,uint32 StartIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249724)

Комментарий исходника

```
Removes `Count` array elements, starting from `StartIndex`, keeping all other array elements in order.
```

<a id="sym-1263325"></a>

## Verse::VMutableArray::RemoveSwap

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 46 · prototype

```
void Verse::VMutableArray::RemoveSwap(FAccessContext,uint32 RemoveIndex)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249725)

Комментарий исходника

```
Eliminates the array element at `RemoveIndex`, and moves the last array element into its place.
```

<a id="sym-1263326"></a>

## Verse::VMutableArray::Append

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 49 · prototype

```
AUTORTFM_DISABLE void Verse::VMutableArray::Append(FAllocationContext Context,VArrayBase & Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263327"></a>

## Verse::VMutableArray::Append

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 50 · prototype

```
AUTORTFM_DISABLE void Verse::VMutableArray::Append(FAllocationContext Context,VArrayBase & Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263328"></a>

## Verse::VMutableArray::Concat

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 52 · prototype

```
VMutableArray & Verse::VMutableArray::Concat(FAllocationContext Context,VArrayBase & Lhs,VArrayBase & Rhs)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261870)

<a id="sym-1263329"></a>

## Verse::VMutableArray::InPlaceMakeImmutable

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 54 · prototype

```
void Verse::VMutableArray::InPlaceMakeImmutable(FAllocationContext)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261871)

<a id="sym-1263330"></a>

## Verse::VMutableArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 56 · function

```
AUTORTFM_DISABLE VMutableArray & Verse::VMutableArray::New(FAllocationContext Context,uint32 NumValues,uint32 InitialCapacity,EArrayType ArrayType)
```

Границы Ctags · строки 56–59

```
58 Возвращает *new (Context.AllocateFastCell(sizeof(VMutableArray))) VMutableArray(Context, NumValues, InitialCapacity, ArrayType)
```

<a id="sym-1263331"></a>

## Verse::VMutableArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 61 · function

```
AUTORTFM_DISABLE VMutableArray & Verse::VMutableArray::New(FAllocationContext Context,std::initializer_list<VValue> InitList)
```

Границы Ctags · строки 61–64

```
63 Возвращает *new (Context.AllocateFastCell(sizeof(VMutableArray))) VMutableArray(Context, InitList)
```

<a id="sym-1263332"></a>

## Verse::VMutableArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 67 · function

```
AUTORTFM_DISABLE VMutableArray & Verse::VMutableArray::New(FAllocationContext Context,uint32 InNumValues,InitIndexFunc && InitFunc)
```

Границы Ctags · строки 67–70

```
69 Возвращает *new (Context.AllocateFastCell(sizeof(VMutableArray))) VMutableArray(Context, InNumValues, InitFunc)
```

<a id="sym-1263333"></a>

## Verse::VMutableArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 72 · function

```
AUTORTFM_DISABLE VMutableArray & Verse::VMutableArray::New(FAllocationContext Context,FUtf8StringView String)
```

Границы Ctags · строки 72–75

```
74 Возвращает *new (Context.AllocateFastCell(sizeof(VMutableArray))) VMutableArray(Context, String)
```

<a id="sym-1263334"></a>

## Verse::VMutableArray::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 77 · function

```
AUTORTFM_DISABLE VMutableArray & Verse::VMutableArray::New(FAllocationContext Context)
```

Возвращает результат VMutableArray::New с аргументами Context, 0, 0, EArrayType::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает VMutableArray::New(Context, 0, 0, EArrayType::None)
```

<a id="sym-1263335"></a>

## Verse::VMutableArray::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 82 · function

```
AUTORTFM_DISABLE void Verse::VMutableArray::SerializeLayout(FAllocationContext Context,VMutableArray * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 82–82

```
82 Вызывает SerializeLayoutImpl<VMutableArray>(Context, This, Visitor)
```

<a id="sym-1263336"></a>

## Verse::VMutableArray::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 84 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VMutableArray::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263337"></a>

## Verse::VMutableArray::Truncate

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 87 · prototype

```
void Verse::VMutableArray::Truncate(uint32 ElementsToRemove)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249723)

Комментарий исходника

```
Discards the last `ElementsToRemove` elements from the array's backing buffer; does not reclaim memory.
```

<a id="sym-1263338"></a>

## Verse::VMutableArray::VMutableArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 90 · function

```
AUTORTFM_DISABLE Verse::VMutableArray::VMutableArray(FAllocationContext Context,uint32 NumValues,uint32 InitialCapacity,EArrayType ArrayType)
```

Передаёт управление V_DIE_UNLESS с аргументами InitialCapacity >= NumValues. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 90–94

```
93 Вызывает V_DIE_UNLESS(InitialCapacity >= NumValues)
```

<a id="sym-1263339"></a>

## Verse::VMutableArray::VMutableArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 96 · function

```
AUTORTFM_DISABLE Verse::VMutableArray::VMutableArray(FAllocationContext Context,std::initializer_list<VValue> InitList)
```

Границы Ctags · строки 96–99

```
98 Пустое тело функции.
```

<a id="sym-1263340"></a>

## Verse::VMutableArray::VMutableArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 102 · function

```
AUTORTFM_DISABLE Verse::VMutableArray::VMutableArray(FAllocationContext Context,uint32 InNumValues,InitIndexFunc && InitFunc)
```

Границы Ctags · строки 102–105

```
104 Пустое тело функции.
```

<a id="sym-1263341"></a>

## Verse::VMutableArray::VMutableArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 107 · function

```
AUTORTFM_DISABLE Verse::VMutableArray::VMutableArray(FAllocationContext Context,FUtf8StringView String)
```

Границы Ctags · строки 107–110

```
109 Пустое тело функции.
```

<a id="sym-1263342"></a>

## Verse::VMutableArray::CopyRange

Source/Runtime/CoreUObject/Public/VerseVM/VVMMutableArray.h, строка 113 · prototype

```
void Verse::VMutableArray::CopyRange(FAccessContext,uint32 SrcIndex,uint32 DstIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249722)

Комментарий исходника

```
Copies `Count` array elements from `SrcIndex` to `DstIndex`.
```

<a id="sym-1263343"></a>

## Verse::VNameValueMap::VNameValueMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 18 · function

```
AUTORTFM_DISABLE Verse::VNameValueMap::VNameValueMap(FAllocationContext Context,uint32 Capacity)
```

Границы Ctags · строки 18–21

```
20 Пустое тело функции.
```

<a id="sym-1263344"></a>

## Verse::VNameValueMap::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 26 · function

```
uint32 Verse::VNameValueMap::Num() const
```

AST · строки 26–29

```
28 Возвращает NameAndValues->Num() / 2
```

<a id="sym-1263345"></a>

## Verse::VNameValueMap::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 31 · function

```
void Verse::VNameValueMap::Reset(FAllocationContext Context)
```

Передаёт управление NameAndValues->Reset с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает NameAndValues->Reset(Context)
```

<a id="sym-1263346"></a>

## Verse::VNameValueMap::GetName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 36 · function

```
VUniqueString & Verse::VNameValueMap::GetName(uint32 Index) const
```

Границы Ctags · строки 36–41

```
38 Вызывает checkSlow(Index < static_cast<int32>(Num()))
39 Объявляет — VValue Value = NameAndValues->GetValue(2 * Index);
40 Возвращает Value.StaticCast<VUniqueString>()
```

<a id="sym-1263347"></a>

## Verse::VNameValueMap::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 43 · function

```
VValue Verse::VNameValueMap::GetValue(uint32 Index) const
```

AST · строки 43–47

```
45 Вызывает checkSlow(Index < static_cast<int32>(Num()))
46 Возвращает NameAndValues->GetValue(2 * Index + 1)
```

<a id="sym-1263348"></a>

## Verse::VNameValueMap::GetCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 50 · function

```
CellType & Verse::VNameValueMap::GetCell(uint32 Index) const
```

Границы Ctags · строки 50–53

```
52 Возвращает GetValue(Index).StaticCast<CellType>()
```

<a id="sym-1263349"></a>

## Verse::VNameValueMap::AddValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 55 · function

```
void Verse::VNameValueMap::AddValue(FAllocationContext Context,VUniqueString & Name,VValue Value)
```

AST · строки 55–59

```
57 Вызывает NameAndValues->AddValue(Context, VValue(Name))
58 Вызывает NameAndValues->AddValue(Context, Value)
```

<a id="sym-1263350"></a>

## Verse::VNameValueMap::RemoveValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 61 · function

```
TOptional<VValue> Verse::VNameValueMap::RemoveValue(FAccessContext Context,FUtf8StringView Name)
```

AST · строки 61–72

```
63 Объявляет — uint32 Index = IndexOf(Name);
64 Если (Index == INDEX_NONE)
66   Возвращает {}
69 Объявляет — VValue RemovedValue = NameAndValues->GetValue(2 * Index + 1);
70 Вызывает NameAndValues->RemoveRange(Context, 2 * Index, 2)
71 Возвращает RemovedValue
```

<a id="sym-1263351"></a>

## Verse::VNameValueMap::IndexOf

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 74 · function

```
uint32 Verse::VNameValueMap::IndexOf(FUtf8StringView Name,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

AST · строки 74–84

```
76 Цикл — for (uint32 Index = 0, End = Num(); Index < End; ++Index)
78   Если (GetName(Index).AsStringView().Equals(Name, SearchCase))
80     Возвращает Index
83 Возвращает INDEX_NONE
```

<a id="sym-1263352"></a>

## Verse::VNameValueMap::Lookup

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 86 · function

```
VValue Verse::VNameValueMap::Lookup(FUtf8StringView Name,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

AST · строки 86–90

```
88 Объявляет — uint32 Index = IndexOf(Name, SearchCase);
89 Возвращает Index != INDEX_NONE ? GetValue(Index) : VValue()
```

<a id="sym-1263353"></a>

## Verse::VNameValueMap::LookupCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 93 · function

```
CellType * Verse::VNameValueMap::LookupCell(FUtf8StringView Name) const
```

AST · строки 93–97

```
95 Объявляет — VValue Value = Lookup(Name);
96 Возвращает Value.DynamicCast<CellType>()
```

<a id="sym-1263354"></a>

## Verse::VNameValueMap::LookupCellByFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 100 · function

```
CellType * Verse::VNameValueMap::LookupCellByFName(FName Name) const
```

AST · строки 100–106

```
102 Объявляет — TUtf8StringBuilder<128> NameString;
103 Вызывает Name.AppendString(NameString)
104 Объявляет — VValue Value = Lookup(NameString, ESearchCase::IgnoreCase);
105 Возвращает Value.DynamicCast<CellType>()
```

<a id="sym-1263355"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMNameValueMap.h, строка 109 · function

```
void Verse::Visit(TVisitor & Visitor,VNameValueMap & Value)
```

AST · строки 109–112

```
111 Вызывает Visitor.Visit(Value.NameAndValues, TEXT("NamesAndValues"))
```

<a id="sym-1263356"></a>

## Verse::VNamedType::GetPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 24 · function

```
VPackage & Verse::VNamedType::GetPackage() const
```

Границы Ctags · строки 24–24

```
24 Возвращает *Package
```

<a id="sym-1263357"></a>

## Verse::VNamedType::GetRelativePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 25 · function

```
VArray & Verse::VNamedType::GetRelativePath() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *RelativePath
```

<a id="sym-1263358"></a>

## Verse::VNamedType::GetBaseName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 26 · function

```
VArray & Verse::VNamedType::GetBaseName() const
```

Границы Ctags · строки 26–26

```
26 Возвращает *BaseName
```

<a id="sym-1263359"></a>

## Verse::VNamedType::AppendQualifiedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 28 · prototype

```
void Verse::VNamedType::AppendQualifiedName(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249735)

<a id="sym-1263360"></a>

## Verse::VNamedType::AppendScopeName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 29 · prototype

```
void Verse::VNamedType::AppendScopeName(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249737)

<a id="sym-1263361"></a>

## Verse::VNamedType::AppendMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 30 · prototype

```
void Verse::VNamedType::AppendMangledName(FUtf8StringBuilderBase & Builder,UTF8CHAR Separator=UTF8CHAR ('-')) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249738)

<a id="sym-1263362"></a>

## Verse::VNamedType::GetFullName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 31 · prototype

```
FUtf8String Verse::VNamedType::GetFullName()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249736)

<a id="sym-1263363"></a>

## Verse::VNamedType::HasUEType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 33 · function

```
bool Verse::VNamedType::HasUEType() const
```

AST · строки 33–33

```
33 Возвращает !!NativeType
```

<a id="sym-1263364"></a>

## Verse::VNamedType::GetUEType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 35 · function

```
FieldType * Verse::VNamedType::GetUEType() const
```

AST · строки 35–35

```
35 Возвращает Cast<FieldType>(NativeType.Follow().ExtractUObject())
```

<a id="sym-1263365"></a>

## Verse::VNamedType::GetUETypeChecked

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 37 · function

```
FieldType * Verse::VNamedType::GetUETypeChecked() const
```

AST · строки 37–37

```
37 Возвращает CastChecked<FieldType>(NativeType.Follow().AsUObject())
```

<a id="sym-1263366"></a>

## Verse::VNamedType::IsImportAsPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 38 · function

```
bool Verse::VNamedType::IsImportAsPlaceholder() const
```

AST · строки 38–38

```
38 Возвращает NativeType.Follow().IsPlaceholder()
```

<a id="sym-1263367"></a>

## Verse::VNamedType::IsNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 39 · function

```
bool Verse::VNamedType::IsNativeBound() const
```

AST · строки 39–39

```
39 Возвращает bNativeBound
```

<a id="sym-1263368"></a>

## Verse::VNamedType::AddRedirect

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 41 · prototype

```
void Verse::VNamedType::AddRedirect(ECoreRedirectFlags Kind)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249739)

<a id="sym-1263369"></a>

## Verse::VNamedType::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 43 · prototype

```
AUTORTFM_DISABLE void Verse::VNamedType::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263370"></a>

## Verse::VNamedType::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 45 · prototype

```
void Verse::VNamedType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249731)

<a id="sym-1263371"></a>

## Verse::VNamedType::VNamedType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 48 · prototype

```
AUTORTFM_DISABLE Verse::VNamedType::VNamedType(FAllocationContext Context,VEmergentType * EmergentType,VPackage * InPackage,VArray * InRelativePath,VArray * InBaseName,VArray * InAttributeIndices,VArray * InAttributes,VValue InImportType,bool bInNativeBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263372"></a>

## Verse::VNamedType::VNamedType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNamedType.h, строка 50 · prototype

```
AUTORTFM_DISABLE Verse::VNamedType::VNamedType(FAllocationContext Context,VEmergentType * EmergentType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263373"></a>

## Verse::Names::Private::MangleCasedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 29 · prototype

```
FString Verse::Names::Private::MangleCasedName(FStringView Name,FStringView CrcName,bool * bOutNameWasMangled=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249741)

Комментарий исходника

```
The following method are intended to take a case sensitive name (which maybe already adorned with package information)
and convert it into a case insensitive name. This is done by prepending a CRC of the name. The Crc is calculated on the
CrcName, which is a qualified name in the case of fields in interfaces. Otherwise it's the same as Name.
```

<a id="sym-1263374"></a>

## Verse::Names::Private::UnmangleCasedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 30 · prototype

```
FString Verse::Names::Private::UnmangleCasedName(const FName MaybeMangledName,bool * bOutNameWasMangled=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249742)

<a id="sym-1263375"></a>

## Verse::Names::Private::EncodeName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 38 · prototype

```
FUtf8String Verse::Names::Private::EncodeName(FUtf8StringView Path)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249743)

Комментарий исходника

```
Encode and decode a verse names.  This is currently only used to encode functions.
The method takes characters that could be considered invalid for UE names and makes them valid
```

<a id="sym-1263376"></a>

## Verse::Names::Private::EncodeName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 39 · prototype

```
FString Verse::Names::Private::EncodeName(FStringView Path)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249744)

<a id="sym-1263377"></a>

## Verse::Names::Private::DecodeName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 40 · prototype

```
FUtf8String Verse::Names::Private::DecodeName(FUtf8StringView Path)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249745)

<a id="sym-1263378"></a>

## Verse::Names::Private::DecodeName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 41 · prototype

```
FString Verse::Names::Private::DecodeName(FStringView Path)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249747)

<a id="sym-1263379"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 78 · prototype

```
Verse::Names::GetDecoratedName(TStringView<CharType> Path,TStringView<CharType> Module,TStringView<CharType> Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263380"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 79 · prototype

```
TUtf8StringBuilder Verse::Names::GetDecoratedName(FUtf8StringView Path,FUtf8StringView Module,FUtf8StringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263381"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 80 · prototype

```
TStringBuilder Verse::Names::GetDecoratedName(FStringView Path,FStringView Module,FStringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263382"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 83 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetDecoratedName(TStringView<CharType> Path,TStringView<CharType> Name)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249751)

<a id="sym-1263383"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 84 · prototype

```
TUtf8StringBuilder Verse::Names::GetDecoratedName(FUtf8StringView Path,FUtf8StringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263384"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 85 · prototype

```
TStringBuilder Verse::Names::GetDecoratedName(FStringView Path,FStringView Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263385"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 88 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForVni(TStringView<CharType> MountPointName,TStringView<CharType> CppModuleName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249754)

<a id="sym-1263386"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 89 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForVni(FUtf8StringView MountPointName,FUtf8StringView CppModuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263387"></a>

## Verse::Names::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 90 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForVni(FStringView MountPointName,FStringView CppModuleName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263388"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 93 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForContent(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249757)

<a id="sym-1263389"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 94 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263390"></a>

## Verse::Names::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 95 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263391"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 98 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForPublishedContent(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249760)

<a id="sym-1263392"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 99 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForPublishedContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263393"></a>

## Verse::Names::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 100 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForPublishedContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263394"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 103 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageNameForAssets(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249763)

<a id="sym-1263395"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 104 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageNameForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263396"></a>

## Verse::Names::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 105 · prototype

```
TStringBuilder Verse::Names::GetVersePackageNameForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263397"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 108 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageDirForContent(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249766)

<a id="sym-1263398"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 109 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageDirForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263399"></a>

## Verse::Names::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 110 · prototype

```
TStringBuilder Verse::Names::GetVersePackageDirForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263400"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 113 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetVersePackageDirForAssets(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249769)

<a id="sym-1263401"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 114 · prototype

```
TUtf8StringBuilder Verse::Names::GetVersePackageDirForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263402"></a>

## Verse::Names::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 115 · prototype

```
TStringBuilder Verse::Names::GetVersePackageDirForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263403"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 118 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForVni(TStringView<CharType> MountPointName,TStringView<CharType> CppModuleName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249772)

<a id="sym-1263404"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 119 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForVni(FUtf8StringView MountPointName,FUtf8StringView CppModuleName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1250.md#sym-1249781)

<a id="sym-1263405"></a>

## Verse::Names::GetUPackagePathForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 120 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForVni(FStringView MountPointName,FStringView CppModuleName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1250.md#sym-1249781)

<a id="sym-1263406"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 123 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForContent(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249775)

<a id="sym-1263407"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 124 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForContent(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-1250.md#sym-1249781)

<a id="sym-1263408"></a>

## Verse::Names::GetUPackagePathForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 125 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForContent(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-1250.md#sym-1249781)

<a id="sym-1263409"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 128 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePathForAssets(TStringView<CharType> MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249778)

<a id="sym-1263410"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 129 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePathForAssets(FUtf8StringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 378](symbols-1250.md#sym-1249781)

<a id="sym-1263411"></a>

## Verse::Names::GetUPackagePathForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 130 · prototype

```
TStringBuilder Verse::Names::GetUPackagePathForAssets(FStringView MountPointName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 378](symbols-1250.md#sym-1249781)

<a id="sym-1263412"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 133 · prototype

```
TStringBuilderWithBuffer<CharType,DefaultNameLength> Verse::Names::GetUPackagePath(TStringView<CharType> VersePackageName,EVersePackageType * OutPackageType=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249781)

<a id="sym-1263413"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 134 · prototype

```
TUtf8StringBuilder Verse::Names::GetUPackagePath(FUtf8StringView VersePackageName,EVersePackageType * OutPackageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263414"></a>

## Verse::Names::GetUPackagePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 135 · prototype

```
TStringBuilder Verse::Names::GetUPackagePath(FStringView VersePackageName,EVersePackageType * OutPackageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263415"></a>

## Verse::Names::IsFullPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 142 · function

```
bool Verse::Names::IsFullPath(FUtf8StringView Name)
```

AST · строки 142–145

```
144 Возвращает Name.Len() > 0 && Name[0] == UTF8CHAR('(')
```

<a id="sym-1263416"></a>

## Verse::Names::IsFullPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 146 · function

```
bool Verse::Names::IsFullPath(FStringView Name)
```

AST · строки 146–149

```
148 Возвращает Name.Len() > 0 && Name[0] == TCHAR('(')
```

<a id="sym-1263417"></a>

## Verse::Names::RemoveQualifier

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 150 · function

```
FUtf8StringView Verse::Names::RemoveQualifier(FUtf8StringView QualifiedName)
```

AST · строки 150–158

```
152 Объявляет — int32 Index = 0;
153 Если (QualifiedName.FindChar(UTF8CHAR(')'), Index))
155   Вызывает QualifiedName.RemovePrefix(Index + 1)
157 Возвращает QualifiedName
```

<a id="sym-1263418"></a>

## Verse::Names::RemoveQualifier

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 159 · function

```
FStringView Verse::Names::RemoveQualifier(FStringView QualifiedName)
```

AST · строки 159–167

```
161 Объявляет — int32 Index = 0;
162 Если (QualifiedName.FindChar(')', Index))
164   Вызывает QualifiedName.RemovePrefix(Index + 1)
166 Возвращает QualifiedName
```

<a id="sym-1263419"></a>

## Verse::Names::VersePropToUEName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 177 · prototype

```
FString Verse::Names::VersePropToUEName(FStringView VerseName,FStringView CrcVerseName,bool * bWasVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249784)

Комментарий исходника

```
Convert a Verse property name to a UE name as a string
If bWasVerseName is true, then the name needed to be modified to be used as a UE name
```

<a id="sym-1263420"></a>

## Verse::Names::VersePropToUEName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 178 · prototype

```
FString Verse::Names::VersePropToUEName(FStringView VerseName,bool * bWasVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249785)

<a id="sym-1263421"></a>

## Verse::Names::VersePropToUEFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 182 · prototype

```
FName Verse::Names::VersePropToUEFName(FStringView VerseName,FStringView CrcVerseName,bool * bWasVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249786)

Комментарий исходника

```
Convert a Verse property name to a UE name as an FName.  If the resulting name is too long, the engine will check.
If bWasVerseName is true, then the name needed to be modified to be used as a UE name
```

<a id="sym-1263422"></a>

## Verse::Names::VersePropToUEFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 183 · prototype

```
FName Verse::Names::VersePropToUEFName(FStringView VerseName,bool * bWasVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249787)

<a id="sym-1263423"></a>

## Verse::Names::UEPropToVerseName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 188 · prototype

```
FString Verse::Names::UEPropToVerseName(FStringView UEName,bool * bIsVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249788)

Комментарий исходника

```
Convert a UE property name to the original Verse name.
WARNING: The resulting string is case sensitive and should NEVER be converted to an FName
If bIsVerseName is true, then the UE name was originally a verse name.
```

<a id="sym-1263424"></a>

## Verse::Names::UEPropToVerseName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 189 · prototype

```
FString Verse::Names::UEPropToVerseName(FName UEName,bool * bIsVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249789)

<a id="sym-1263425"></a>

## Verse::Names::UEPropToVerseFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 193 · prototype

```
FName Verse::Names::UEPropToVerseFName(FStringView UEName,bool * bIsVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249791)

Комментарий исходника

```
WARNING: This version is commonly used to signal that the code is depending on the verse name
being stored in an FName which is not valid.
```

<a id="sym-1263426"></a>

## Verse::Names::UEPropToVerseFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 194 · prototype

```
FName Verse::Names::UEPropToVerseFName(FName UEName,bool * bIsVerseName=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249790)

<a id="sym-1263427"></a>

## Verse::Names::VerseFuncToUEName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 203 · prototype

```
FString Verse::Names::VerseFuncToUEName(FStringView VerseName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249792)

Комментарий исходника

```
Convert a Verse function name to a UE name as a string
```

<a id="sym-1263428"></a>

## Verse::Names::VerseFuncToUEFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 206 · prototype

```
FName Verse::Names::VerseFuncToUEFName(FStringView VerseName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249793)

Комментарий исходника

```
Convert a Verse function name to a UE name as an FName.  If the resulting name is too long, the engine will check.
```

<a id="sym-1263429"></a>

## Verse::Names::UEFuncToVerseName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 211 · prototype

```
FString Verse::Names::UEFuncToVerseName(FStringView UEName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249794)

Комментарий исходника

```
Convert a UE function name to the original Verse name.
WARNING: The resulting string is case sensitive and should NEVER be converted to an FName
If bIsVerseName is true, then the UE name was originally a verse name.
```

<a id="sym-1263430"></a>

## Verse::Names::UEFuncToVerseName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 212 · prototype

```
FString Verse::Names::UEFuncToVerseName(FName UEName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249795)

<a id="sym-1263431"></a>

## Verse::Names::GetVerseDeadPrefix

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 219 · prototype

```
FStringView Verse::Names::GetVerseDeadPrefix()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249796)

Комментарий исходника

```
Return the verse dead prefix
```

<a id="sym-1263432"></a>

## Verse::Names::HasVerseDeadPrefix

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 222 · prototype

```
bool Verse::Names::HasVerseDeadPrefix(FStringView Name)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249797)

Комментарий исходника

```
Test to see if the given name has the prefix
```

<a id="sym-1263433"></a>

## Verse::Names::AddVerseDeadPrefix

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 225 · prototype

```
FString Verse::Names::AddVerseDeadPrefix(FStringView Name)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249798)

Комментарий исходника

```
Add the verse dead prefix.  Will not add a prefix if one already exists
```

<a id="sym-1263434"></a>

## Verse::Names::RemoveVerseDeadPrefix

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 228 · prototype

```
FStringView Verse::Names::RemoveVerseDeadPrefix(FStringView Name)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249799)

Комментарий исходника

```
Remove the verse dead prefix if it exists
```

<a id="sym-1263435"></a>

## Verse::Names::MakeTypeDead

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 231 · prototype

```
void Verse::Names::MakeTypeDead(UObject * Object,UObject * NewOuter)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249800)

Комментарий исходника

```
Rename the given type to dead and move it to the given new outer
```

<a id="sym-1263436"></a>

## Verse::Names::GetDecoratedName

Source/Runtime/CoreUObject/Public/VerseVM/VVMNames.h, строка 234 · prototype

```
FString Verse::Names::GetDecoratedName(FProperty * Property)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249801)

Комментарий исходника

```
Get the decorated verse name for a property on a UVerseClass or a UVerseStruct
```

<a id="sym-1263437"></a>

## Verse::TNativeAllocationGuard::TNativeAllocationGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeAllocationGuard.h, строка 15 · function

```
Verse::TNativeAllocationGuard::TNativeAllocationGuard(THolder * InHolder)
```

AST · строки 15–19

```
16 Инициализирует — : Holder(InHolder) , PreviousAllocatedSize(Holder->GetAllocatedSize())
18 Пустое тело функции.
```

<a id="sym-1263438"></a>

## Verse::TNativeAllocationGuard::~TNativeAllocationGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeAllocationGuard.h, строка 21 · function

```
Verse::TNativeAllocationGuard::~TNativeAllocationGuard()
```

AST · строки 21–24

```
23 Вызывает FHeap::ReportAllocatedNativeBytes(Holder->GetAllocatedSize() - PreviousAllocatedSize)
```

<a id="sym-1263439"></a>

## Verse::VNativeConstructorWrapper::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 40 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeConstructorWrapper::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263440"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 42 · prototype

```
AUTORTFM_DISABLE VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,VNativeStruct & NativeStruct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263441"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 43 · prototype

```
AUTORTFM_DISABLE VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,UObject * NativeObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263442"></a>

## Verse::VNativeConstructorWrapper::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 44 · prototype

```
AUTORTFM_DISABLE VNativeConstructorWrapper & Verse::VNativeConstructorWrapper::New(FAllocationContext Context,VClass & Class,VShape & Shape,UObject * NativeObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263443"></a>

## Verse::VNativeConstructorWrapper::CreateFieldCached

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 46 · prototype

```
AUTORTFM_DISABLE bool Verse::VNativeConstructorWrapper::CreateFieldCached(FAllocationContext Context,FCreateFieldCacheCase Cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263444"></a>

## Verse::VNativeConstructorWrapper::CreateField

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 47 · prototype

```
AUTORTFM_DISABLE bool Verse::VNativeConstructorWrapper::CreateField(FAllocationContext Context,VUniqueString & FieldName,FCreateFieldCacheCase * OutCacheCase=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263445"></a>

## Verse::VNativeConstructorWrapper::IsFieldCreated

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 49 · function

```
bool Verse::VNativeConstructorWrapper::IsFieldCreated(uint32 FieldIndex)
```

AST · строки 49–52

```
51 Возвращает GetEmergentType()->IsFieldCreated(FieldIndex)
```

<a id="sym-1263446"></a>

## Verse::VNativeConstructorWrapper::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 55 · function

```
VValue Verse::VNativeConstructorWrapper::LoadField(FAllocationContext Context,uint32 FieldIndex)
```

AST · строки 55–58

```
57 Возвращает Fields[FieldIndex].Get(Context)
```

<a id="sym-1263447"></a>

## Verse::VNativeConstructorWrapper::UnifyField

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 61 · function

```
VValue Verse::VNativeConstructorWrapper::UnifyField(FAllocationContext Context,uint32 FieldIndex)
```

AST · строки 61–67

```
63 Объявляет — VRestValue& Field = Fields[FieldIndex];
64 Объявляет — VValue Placeholder = !Field.CanDefQuickly() ? Field.Get(Context) : VValue();
65 Вызывает Field.SetNonCellNorPlaceholder(VValue())
66 Возвращает Placeholder
```

<a id="sym-1263448"></a>

## Verse::VNativeConstructorWrapper::WrappedObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 69 · prototype

```
VValue Verse::VNativeConstructorWrapper::WrappedObject() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261878)

<a id="sym-1263449"></a>

## Verse::VNativeConstructorWrapper::VNativeConstructorWrapper

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 77 · prototype

```
AUTORTFM_DISABLE Verse::VNativeConstructorWrapper::VNativeConstructorWrapper(FAllocationContext Context,VClass & Class,VNativeStruct & NativeStruct,VShape * Shape,int32 NumFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263450"></a>

## Verse::VNativeConstructorWrapper::VNativeConstructorWrapper

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConstructorWrapper.h, строка 78 · prototype

```
AUTORTFM_DISABLE Verse::VNativeConstructorWrapper::VNativeConstructorWrapper(FAllocationContext Context,VClass & Class,UObject * NativeObject,VShape * Shape,int32 NumFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263451"></a>

## Verse::TToVValue::Emplace

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 74 · function

```
void Verse::TToVValue::Emplace()
```

Передаёт управление Value.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает Value.Emplace()
```

<a id="sym-1263452"></a>

## Verse::TToVValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 76 · function

```
TToVValue & Verse::TToVValue::operator =(NativeType Other)
```

Границы Ctags · строки 76–80

```
78 Записывает в Value значение MoveTemp(Other)
79 Возвращает *this
```

<a id="sym-1263453"></a>

## Verse::TToVValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 81 · function

```
TToVValue & Verse::TToVValue::operator =(TOptional<NativeType> Other)
```

Границы Ctags · строки 81–85

```
83 Записывает в Value значение MoveTemp(Other)
84 Возвращает *this
```

<a id="sym-1263454"></a>

## Verse::TToVValue::operator TOptional<NativeType>&

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 87 · function

```
Verse::TToVValue::operator TOptional<NativeType>&()
```

Границы Ctags · строки 87–87

```
87 Возвращает Value
```

<a id="sym-1263455"></a>

## Verse::TToVValue::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 88 · function

```
NativeType & Verse::TToVValue::operator *()
```

Границы Ctags · строки 88–88

```
88 Возвращает *Value
```

<a id="sym-1263456"></a>

## Verse::TToVValue::Emplace

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 97 · function

```
void Verse::TToVValue::Emplace()
```

Передаёт управление Value.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает Value.Emplace()
```

<a id="sym-1263457"></a>

## Verse::TToVValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 99 · function

```
TToVValue & Verse::TToVValue::operator =(TNonNullPtr<ObjectType> Other)
```

Границы Ctags · строки 99–103

```
101 Записывает в Value значение Other.Get()
102 Возвращает *this
```

<a id="sym-1263458"></a>

## Verse::TToVValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 104 · function

```
TToVValue & Verse::TToVValue::operator =(TOptional<TNonNullPtr<ObjectType>> Other)
```

Границы Ctags · строки 104–115

```
106 Если (Other.IsSet())
108   Записывает в Value значение Other.GetValue().Get()
110 Иначе
112   Вызывает Value.Reset()
114 Возвращает *this
```

<a id="sym-1263459"></a>

## Verse::TFromVValue::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 127 · function

```
NativeType Verse::TFromVValue::GetValue()
```

Возвращает результат MoveTemp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает MoveTemp(Value)
```

<a id="sym-1263460"></a>

## Verse::TFromVValue::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 134 · function

```
TNonNullPtr<NativeType> Verse::TFromVValue::GetValue()
```

AST · строки 134–134

```
134 Возвращает Value
```

<a id="sym-1263461"></a>

## Verse::TFromVValue::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 145 · function

```
const NativeType & Verse::TFromVValue::GetValue()
```

Границы Ctags · строки 145–145

```
145 Возвращает *Value
```

<a id="sym-1263462"></a>

## Verse::TFromVValue::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 152 · function

```
NativeType Verse::TFromVValue::GetValue()
```

AST · строки 152–152

```
152 Возвращает Value
```

<a id="sym-1263463"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 161 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,EVerseFalse)
```

Передаёт управление VERSE_UNREACHABLE без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–165

```
164 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1263464"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 167 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,EVerseTrue)
```

Возвращает результат GlobalFalse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GlobalFalse()
```

<a id="sym-1263465"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 172 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,bool Logic)
```

Возвращает результат VValue::FromBool с аргументами Logic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает VValue::FromBool(Logic)
```

<a id="sym-1263466"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 177 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,int64 Number)
```

AST · строки 177–180

```
179 Возвращает VValue(VInt(Context, Number))
```

<a id="sym-1263467"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 182 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const FVerseRational & Rational)
```

AST · строки 182–187

```
184 Объявляет — VValue Numerator = ToVValue(Context, Rational.Numerator);
185 Объявляет — VValue Denominator = ToVValue(Context, Rational.Denominator);
186 Возвращает VRational::New(Context, VInt(Numerator), VInt(Denominator))
```

<a id="sym-1263468"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 189 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,double Number)
```

AST · строки 189–192

```
191 Возвращает VValue(VFloat(Number))
```

<a id="sym-1263469"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 194 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const FNativeString & String)
```

AST · строки 194–197

```
196 Возвращает VValue(VArray::New(Context, String))
```

<a id="sym-1263470"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 199 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,UTF8CHAR Char)
```

Возвращает результат VValue::Char с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает VValue::Char(Char)
```

<a id="sym-1263471"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 204 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,UTF32CHAR Char32)
```

Возвращает результат VValue::Char32 с аргументами Char32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает VValue::Char32(Char32)
```

<a id="sym-1263472"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 210 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,EnumType Enumerator)
```

AST · строки 210–215

```
214 Возвращает StaticVEnumeration<EnumType>().GetEnumeratorChecked(static_cast<int32>(Enumerator))
```

<a id="sym-1263473"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 218 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,ObjectType * Object)
```

AST · строки 218–224

```
221 Объявляет — UObject* Obj = reinterpret_cast<UObject*>(Object);
222 Вызывает check(Obj->IsValidLowLevel())
223 Возвращает VValue(Obj)
```

<a id="sym-1263474"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 226 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,TNonNullPtr<ObjectType> Object)
```

AST · строки 226–229

```
228 Возвращает ToVValue(Context, Object.Get())
```

<a id="sym-1263475"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 231 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,::TObjectPtr<ObjectType> Object)
```

AST · строки 231–234

```
233 Возвращает ToVValue(Context, Object.Get())
```

<a id="sym-1263476"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 237 · prototype

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,TInterfaceInstance<InterfaceProxyType> Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263477"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 240 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,StructType && Struct)
```

AST · строки 240–243

```
242 Возвращает StaticVClass<typename TDecay<StructType>::Type>().NewNativeStruct(Context, Forward<StructType>(Struct))
```

<a id="sym-1263478"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 246 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const TNativeTuple<ElementTypes...> & Tuple)
```

AST · строки 246–249

```
248 Возвращает ToVValue(Context, Tuple, std::make_index_sequence<sizeof...(ElementTypes)>())
```

<a id="sym-1263479"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 252 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const TNativeTuple<ElementTypes...> & Tuple,std::index_sequence<Indices...>)
```

AST · строки 252–255

```
254 Возвращает VArray::New(Context, {ToVValue(Context, Tuple.template Get<Indices>())...})
```

<a id="sym-1263480"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 258 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const NativeType & Type)
```

AST · строки 258–261

```
260 Возвращает *Type.Type
```

<a id="sym-1263481"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 264 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const TArray<ElementType> & Array)
```

AST · строки 264–270

```
266 Объявляет — VArray& NewArray = VArray::New(Context, Array.Num(), [Context, &Array](uint32 Index) { return ToVValue(Context, Array[Index]); });
269 Возвращает NewArray
```

<a id="sym-1263482"></a>

## Verse::FNativeConverter::ToVValue::__anonda0e252f0102

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 266 · function

```
Verse::FNativeConverter::ToVValue::__anonda0e252f0102(uint32 Index)
```

Лямбда AST · строки 266–268

```
266 Захват лямбды — [Context, &Array]
267 Возвращает ToVValue(Context, Array[Index])
```

<a id="sym-1263483"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 273 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const TMap<KeyType,ValueType> & Map)
```

AST · строки 273–283

```
275 Объявляет — TArray<TPair<VValue, VValue>> Pairs;
276 Вызывает Pairs.Reserve(Map.Num())
277 Перебор — for (auto Pair : Map)
279   Вызывает Pairs.Push({ToVValue(Context, Pair.Key), ToVValue(Context, Pair.Value)})
282 Возвращает VMapBase::New<VMap>(Context, Pairs.Num(), [&](uint32 I) { return Pairs[I]; })
```

<a id="sym-1263484"></a>

## Verse::FNativeConverter::ToVValue::__anonda0e252f0202

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 282 · function

```
Verse::FNativeConverter::ToVValue::__anonda0e252f0202(uint32 I)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [&]
282 Возвращает Pairs[I]
```

<a id="sym-1263485"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 286 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const::TOptional<ValueType> & Optional)
```

AST · строки 286–296

```
288 Если (Optional.IsSet())
290   Возвращает VOption::New(Context, ToVValue(Context, Optional.GetValue()))
292 Иначе
294   Возвращает GlobalFalse()
```

<a id="sym-1263486"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 298 · function

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const::FNullOpt & Optional)
```

Возвращает результат GlobalFalse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает GlobalFalse()
```

<a id="sym-1263487"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 303 · prototype

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const FVerseValue & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263488"></a>

## Verse::FNativeConverter::ToVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 304 · prototype

```
VValue Verse::FNativeConverter::ToVValue(FAllocationContext Context,const FVerseFunction & Function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263489"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 308 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<EVerseTrue> & OutNative)
```

AST · строки 308–313

```
310 Вызывает V_REQUIRE_CONCRETE(Value)
311 Записывает в OutNative.Value значение EVerseTrue::Value
312 Возвращает {FOpResult::Return}
```

<a id="sym-1263490"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 315 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<bool> & OutNative)
```

AST · строки 315–321

```
317 Вызывает V_REQUIRE_CONCRETE(Value)
318 Вызывает V_DIE_UNLESS(Value.IsLogic())
319 Записывает в OutNative.Value значение Value.AsBool()
320 Возвращает {FOpResult::Return}
```

<a id="sym-1263491"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 323 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<int64> & OutNative)
```

AST · строки 323–335

```
325 Вызывает V_REQUIRE_CONCRETE(Value)
326 Вызывает V_DIE_UNLESS(Value.IsInt())
327 Объявляет — VInt ValueHelper(Value);
328 Если (!ValueHelper.IsInt64())
330   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_GeneratedNativeInternal, FText::FromString("Value exceeds the range of a 64 bit integer."))
331   Возвращает {FOpResult::Error}
333 Записывает в OutNative.Value значение ValueHelper.AsInt64()
334 Возвращает {FOpResult::Return}
```

<a id="sym-1263492"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 337 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<FVerseRational> & OutNative)
```

AST · строки 337–371

```
339 Вызывает V_REQUIRE_CONCRETE(Value)
340 Объявляет — TFromVValue<int64> Numerator;
341 Объявляет — TFromVValue<int64> Denominator;
342 Если (Value.IsInt())
344   Объявляет — FOpResult NumeratorResult = FromVValue(Context, Value, Numerator);
345   Если (!NumeratorResult.IsReturn())
347     Возвращает NumeratorResult
349   Записывает в Denominator.Value значение 1
351 Иначе
351   Если (VRational* Rational = Value.DynamicCast<VRational>())
353     Объявляет — FOpResult NumeratorResult = FromVValue(Context, Rational->Numerator.Get(), Numerator);
354     Если (!NumeratorResult.IsReturn())
356       Возвращает NumeratorResult
358     Объявляет — FOpResult DenominatorResult = FromVValue(Context, Rational->Denominator.Get(), Denominator);
359     Если (!DenominatorResult.IsReturn())
361       Возвращает DenominatorResult
364   Иначе
366     Вызывает V_DIE("Unexpected rational value")
368 Записывает в OutNative.Value.Numerator значение Numerator.GetValue()
369 Записывает в OutNative.Value.Denominator значение Denominator.GetValue()
370 Возвращает {FOpResult::Return}
```

<a id="sym-1263493"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 373 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<double> & OutNative)
```

AST · строки 373–379

```
375 Вызывает V_REQUIRE_CONCRETE(Value)
376 Вызывает V_DIE_UNLESS(Value.IsFloat())
377 Записывает в OutNative.Value значение Value.AsFloat().AsDouble()
378 Возвращает {FOpResult::Return}
```

<a id="sym-1263494"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 381 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<FNativeString> & OutNative)
```

AST · строки 381–398

```
383 Вызывает V_REQUIRE_CONCRETE(Value)
384 Вызывает V_DIE_UNLESS(Value.IsCellOfType<VArrayBase>())
385 Объявляет — VArrayBase& Array = Value.StaticCast<VArrayBase>();
387 Если (TOptional<FUtf8StringView> View = Array.AsOptionalStringView())
389   Записывает в OutNative.Value значение *View
390   Возвращает {FOpResult::Return}
392 Если (TOptional<FUtf8String> String = Array.AsOptionalUtf8String())
394   Записывает в OutNative.Value значение MoveTemp(*String)
395   Возвращает {FOpResult::Return}
397 Вызывает V_DIE("Unable to convert array to string")
```

<a id="sym-1263495"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 400 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<UTF8CHAR> & OutNative)
```

AST · строки 400–406

```
402 Вызывает V_REQUIRE_CONCRETE(Value)
403 Вызывает V_DIE_UNLESS(Value.IsChar())
404 Записывает в OutNative.Value значение Value.AsChar()
405 Возвращает {FOpResult::Return}
```

<a id="sym-1263496"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 408 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<UTF32CHAR> & OutNative)
```

AST · строки 408–414

```
410 Вызывает V_REQUIRE_CONCRETE(Value)
411 Вызывает V_DIE_UNLESS(Value.IsChar32())
412 Записывает в OutNative.Value значение Value.AsChar32()
413 Возвращает {FOpResult::Return}
```

<a id="sym-1263497"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 418 · function

```
TEnableIf<TIsEnumClass<EnumType>::Value,FOpResult>::Type Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<EnumType> & OutNative)
```

AST · строки 418–430

```
420 Вызывает V_REQUIRE_CONCRETE(Value)
421 Вызывает V_DIE_UNLESS(Value.IsEnumerator())
422 Объявляет — int32 IntValue = Value.StaticCast<VEnumerator>().GetIntValue();
423 Записывает в OutNative.Value значение EnumType(IntValue)
424 Если (static_cast<int32>(OutNative.Value) != IntValue)
426   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_GeneratedNativeInternal, FText::FromString("Native enumerators must be integers between 0 and 255"))
427   Возвращает {FOpResult::Error}
429 Возвращает {FOpResult::Return}
```

<a id="sym-1263498"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 433 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TNonNullPtr<ObjectType>> & OutNative)
```

AST · строки 433–440

```
435 Вызывает V_REQUIRE_CONCRETE(Value)
436 Вызывает V_DIE_UNLESS(Value.IsUObject())
438 Записывает в OutNative.Value значение reinterpret_cast<ObjectType*>(Value.AsUObject())
439 Возвращает {FOpResult::Return}
```

<a id="sym-1263499"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 443 · prototype

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TInterfaceInstance<InterfaceProxyType>> & OutNative)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263500"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 447 · function

```
TEnableIf<TIsNativeStruct<StructType>::Value,FOpResult>::Type Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<StructType> & OutNative)
```

AST · строки 447–452

```
449 Вызывает V_REQUIRE_CONCRETE(Value)
450 Записывает в OutNative.Value значение &Value.StaticCast<VNativeStruct>().GetStruct<StructType>()
451 Возвращает {FOpResult::Return}
```

<a id="sym-1263501"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 455 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TNativeTuple<ElementTypes...>> & OutNative)
```

AST · строки 455–458

```
457 Возвращает FromVValue(Context, Value, OutNative, std::make_index_sequence<sizeof...(ElementTypes)>())
```

<a id="sym-1263502"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 461 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TNativeTuple<ElementTypes...>> & OutNative,std::index_sequence<Indices...>)
```

AST · строки 461–480

```
463 Вызывает V_REQUIRE_CONCRETE(Value)
464 Объявляет — const VArrayBase& Array = Value.StaticCast<VArrayBase>();
465 Объявляет — FOpResult Result{FOpResult::Return};
466 Объявляет — auto ElementFromVValue = [&](const VValue ElementValue, auto& OutNativeElement) { // Only convert this element if the previous element successfully converted if (Result.IsReturn()) { TFromVValue<typename TRemoveReference<decltype(OutNativeElement)>::Type> NativeElement; Result = FromVValue(Context, ElementValue, NativeElement); if (Result.IsReturn()) { OutNativeElement = NativeElement.GetValue(); } } };
478 Операция — (ElementFromVValue(Array.GetValue(Indices), OutNative.Value.template Get<Indices>()), ...)
479 Возвращает Result
```

<a id="sym-1263503"></a>

## Verse::FNativeConverter::FromVValue::__anonda0e252f0302

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 466 · function

```
Verse::FNativeConverter::FromVValue::__anonda0e252f0302(const VValue ElementValue, auto& OutNativeElement)
```

Лямбда AST · строки 466–477

```
466 Захват лямбды — [&]
468 Если (Result.IsReturn())
470   Объявляет — TFromVValue<typename TRemoveReference<decltype(OutNativeElement)>::Type> NativeElement;
471   Записывает в Result значение FromVValue(Context, ElementValue, NativeElement)
472   Если (Result.IsReturn())
474     Записывает в OutNativeElement значение NativeElement.GetValue()
```

<a id="sym-1263504"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 483 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<NativeType> & OutNative)
```

AST · строки 483–495

```
485 Вызывает V_REQUIRE_CONCRETE(Value)
486 Объявляет — VType* Type = Value.DynamicCast<VType>();
487 Если (!Type)
489   Вызывает Context.RaiseVerseRuntimeError(ERuntimeDiagnostic::ErrRuntime_GeneratedNativeInternal, FText::FromString("Attempted to assign an incompatible type to a native function parameter or native field."))
490   Возвращает {FOpResult::Error}
493 Вызывает OutNative.Value.Type.Set(Context, Type)
494 Возвращает {FOpResult::Return}
```

<a id="sym-1263505"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 498 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TArray<ElementType>> & OutNative)
```

AST · строки 498–516

```
500 Вызывает V_REQUIRE_CONCRETE(Value)
501 Вызывает V_DIE_UNLESS(Value.IsCellOfType<VArrayBase>())
502 Объявляет — const VArrayBase& Array = Value.StaticCast<VArrayBase>();
503 Вызывает ensure(OutNative.Value.IsEmpty())
504 Вызывает OutNative.Value.Reserve(Array.Num())
505 Перебор — for (const VValue Element : Array)
507   Объявляет — TFromVValue<ElementType> NativeElement;
508   Объявляет — FOpResult ElementOpResult = FromVValue(Context, Element, NativeElement);
509   Если (!ElementOpResult.IsReturn())
511     Возвращает ElementOpResult
513   Вызывает OutNative.Value.Add(NativeElement.GetValue())
515 Возвращает {FOpResult::Return}
```

<a id="sym-1263506"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 519 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TMap<KeyType,ValueType>> & OutNative)
```

AST · строки 519–543

```
521 Вызывает V_REQUIRE_CONCRETE(Value)
522 Вызывает V_DIE_UNLESS(Value.IsCellOfType<VMap>())
523 Объявляет — const VMap& Map = Value.StaticCast<VMap>();
524 Вызывает ensure(OutNative.Value.IsEmpty())
525 Вызывает OutNative.Value.Reserve(Map.Num())
526 Перебор — for (const TPair<VValue, VValue> Pair : Map)
528   Объявляет — TFromVValue<KeyType> NativeKey;
529   Объявляет — FOpResult KeyOpResult = FromVValue(Context, Pair.Key, NativeKey);
530   Если (!KeyOpResult.IsReturn())
532     Возвращает KeyOpResult
534   Объявляет — TFromVValue<ValueType> NativeValue;
535   Объявляет — FOpResult ValueOpResult = FromVValue(Context, Pair.Value, NativeValue);
536   Если (!ValueOpResult.IsReturn())
538     Возвращает ValueOpResult
540   Вызывает OutNative.Value.Add(NativeKey.GetValue(), NativeValue.GetValue())
542 Возвращает {FOpResult::Return}
```

<a id="sym-1263507"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 546 · function

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TOptional<ValueType>> & OutNative)
```

AST · строки 546–565

```
548 Вызывает V_REQUIRE_CONCRETE(Value)
549 Вызывает ensure(!OutNative.Value.IsSet())
550 Если (VOption* Option = Value.DynamicCast<VOption>())
552   Объявляет — TFromVValue<ValueType> NativeValue;
553   Объявляет — FOpResult ValueOpResult = FromVValue(Context, Option->GetValue(), NativeValue);
554   Если (!ValueOpResult.IsReturn())
556     Возвращает ValueOpResult
558   Вызывает OutNative.Value.Emplace(NativeValue.GetValue())
560 Иначе
562   Вызывает V_DIE_UNLESS(Value == GlobalFalse())
564 Возвращает {FOpResult::Return}
```

<a id="sym-1263508"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 567 · prototype

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<FVerseValue> & OutNative)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263509"></a>

## Verse::FNativeConverter::FromVValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 570 · prototype

```
FOpResult Verse::FNativeConverter::FromVValue(FAllocationContext Context,const VValue Value,TFromVValue<TVerseFunction<ReturnType (ParamTypes...)>> & OutNative)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263510"></a>

## FVRestValueProperty::GetVersePropertyValue_InContainer

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 576 · function

```
NativeType FVRestValueProperty::GetVersePropertyValue_InContainer(const void * Container) const
```

AST · строки 576–586

```
578 Возвращает AutoRTFM::Open([this, Container] { Verse::FRunningContext Context = Verse::FRunningContextPromise{}; Verse::VRestValue* RestValue = const_cast<Verse::VRestValue*>(GetPropertyValuePtr_InContainer(Container)); Verse::TFromVValue<NativeType> NativeValue; Verse::FOpResult Result = Verse::FNativeConverter::FromVValue(Context, RestValue->Get(Context), NativeValue); V_DIE_UNLESS(Result.IsReturn()); return NativeValue.GetValue(); })
```

<a id="sym-1263511"></a>

## FVRestValueProperty::GetVersePropertyValue_InContainer::__anonda0e252f0402

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeConverter.h, строка 578 · function

```
FVRestValueProperty::GetVersePropertyValue_InContainer::__anonda0e252f0402
```

Лямбда AST · строки 578–585

```
578 Захват лямбды — [this, Container]
579 Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
580 Объявляет — Verse::VRestValue* RestValue = const_cast<Verse::VRestValue*>(GetPropertyValuePtr_InContainer(Container));
581 Объявляет — Verse::TFromVValue<NativeType> NativeValue;
582 Объявляет — Verse::FOpResult Result = Verse::FNativeConverter::FromVValue(Context, RestValue->Get(Context), NativeValue);
583 Вызывает V_DIE_UNLESS(Result.IsReturn())
584 Возвращает NativeValue.GetValue()
```

<a id="sym-1263512"></a>

## Verse::VNativeProcedure::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 43 · function

```
AUTORTFM_DISABLE VNativeProcedure & Verse::VNativeProcedure::New(FAllocationContext Context,uint32 NumPositionalParameters,FThunkFn Thunk,VUniqueString & InName)
```

Границы Ctags · строки 43–46

```
45 Возвращает *new (Context.AllocateFastCell(sizeof(VNativeProcedure))) VNativeProcedure(Context, NumPositionalParameters, Thunk, &InName)
```

<a id="sym-1263513"></a>

## Verse::VNativeProcedure::SetThunk

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 49 · prototype

```
void Verse::VNativeProcedure::SetThunk(Verse::VPackage * Package,FUtf8StringView VerseScopePath,FUtf8StringView DecoratedName,FThunkFn NativeFuncPtr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249814)

Комментарий исходника

```
Lookup a native function and set it's thunk to a C++ function
```

<a id="sym-1263514"></a>

## Verse::VNativeProcedure::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 51 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeProcedure::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263515"></a>

## Verse::VNativeProcedure::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 52 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeProcedure::SerializeLayout(FAllocationContext Context,VNativeProcedure * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263516"></a>

## Verse::VNativeProcedure::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 53 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeProcedure::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263517"></a>

## Verse::VNativeProcedure::VNativeProcedure

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeProcedure.h, строка 56 · function

```
AUTORTFM_DISABLE Verse::VNativeProcedure::VNativeProcedure(FAllocationContext Context,uint32 InNumPositionalParameters,FThunkFn InThunk,VUniqueString * InName)
```

Границы Ctags · строки 56–62

```
61 Пустое тело функции.
```

<a id="sym-1263518"></a>

## FVerseRational::ReduceAndNormalizeSigns

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRational.h, строка 23 · function

```
FVerseRational FVerseRational::ReduceAndNormalizeSigns() const
```

AST · строки 23–51

```
25 Объявляет — int64 A = Numerator;
26 Объявляет — int64 B = Denominator;
27 Цикл с условием — while (B)
29   Объявляет — int64 Remainder = A % B;
30   Записывает в A значение B
31   Записывает в B значение Remainder
35 Если ((Numerator == INT64_MIN || Denominator == INT64_MIN) && A == -1)
37   Записывает в A значение 1
40 Объявляет — FVerseRational Result;
41 Записывает в Result.Numerator значение Numerator / A
42 Записывает в Result.Denominator значение Denominator / A
44 Если (Result.Denominator < 0 && Result.Numerator != INT64_MIN && Result.Denominator != INT64_MIN)
46   Записывает в Result.Numerator значение -Result.Numerator
47   Записывает в Result.Denominator значение -Result.Denominator
50 Возвращает Result
```

<a id="sym-1263519"></a>

## operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRational.h, строка 53 · function

```
bool operator ==(const FVerseRational & A,const FVerseRational & B)
```

AST · строки 53–59

```
55 Объявляет — FVerseRational ReducedA = A.ReduceAndNormalizeSigns();
56 Объявляет — FVerseRational ReducedB = B.ReduceAndNormalizeSigns();
57 Возвращает ReducedA.Numerator == ReducedB.Numerator && ReducedA.Denominator == ReducedB.Denominator
```

<a id="sym-1263520"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRational.h, строка 61 · function

```
uint32 GetTypeHash(const FVerseRational & R)
```

AST · строки 61–69

```
63 Объявляет — FVerseRational ReducedR = R.ReduceAndNormalizeSigns();
65 Объявляет — const uint32 NumeratorHash = GetTypeHash(ReducedR.Numerator);
66 Возвращает ReducedR.Denominator == 1 ? NumeratorHash : HashCombineFast(NumeratorHash, GetTypeHash(ReducedR.Denominator))
```

<a id="sym-1263521"></a>

## operator <<

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRational.h, строка 71 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FVerseRational & R)
```

AST · строки 71–78

```
73 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
74 Объявляет — FStructuredArchive::FSlot NumeratorField = Record.EnterField(TEXT("Numerator"));
75 Операция — NumeratorField << R.Numerator
76 Объявляет — FStructuredArchive::FSlot DenominatorField = Record.EnterField(TEXT("Denominator"));
77 Операция — DenominatorField << R.Denominator
```

<a id="sym-1263522"></a>

## Verse::VNativeRef::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 40 · prototype

```
TPair<void *,FProperty * > Verse::VNativeRef::GetData(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249816)

<a id="sym-1263523"></a>

## Verse::VNativeRef::Call

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 42 · prototype

```
FOpResult Verse::VNativeRef::Call(FAllocationContext Context,VValue Argument,bool bSet)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249817)

<a id="sym-1263524"></a>

## Verse::VNativeRef::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 43 · prototype

```
FOpResult Verse::VNativeRef::LoadField(FAllocationContext Context,VUniqueString & FieldName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249819)

<a id="sym-1263525"></a>

## Verse::VNativeRef::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 45 · prototype

```
FOpResult Verse::VNativeRef::Get(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249820)

<a id="sym-1263526"></a>

## Verse::VNativeRef::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 51 · prototype

```
FOpResult Verse::VNativeRef::Get(FAllocationContext Context,const void * Container,FProperty * Property)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249821)

Комментарий исходника

```
Returns FOpResult::Return on success, with a freshly-allocated, VValue-based copy of the property data in the result's Value.
If an error occurs while accessing the native field, generates a runtime error and then returns FOpResult::Error.
```

<a id="sym-1263527"></a>

## Verse::VNativeRef::Peek

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 57 · prototype

```
VValue Verse::VNativeRef::Peek(FAllocationContext Context,const void * Container,FProperty * Property)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249822)

Комментарий исходника

```
Returns a freshly-allocated, VValue-based copy of the property data in the result's Value.
If an error occurs while accessing the native field, returns an uninitialized VValue.
```

<a id="sym-1263528"></a>

## Verse::VNativeRef::GetStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 63 · prototype

```
FOpResult Verse::VNativeRef::GetStruct(FAllocationContext Context,const void * Data,UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249825)

Комментарий исходника

```
Returns FOpResult::Return on success, with a freshly-allocated, VValue-based copy of the struct in the result's Value.
If an error occurs while accessing the struct, generates a runtime error and then returns FOpResult::Error.
```

<a id="sym-1263529"></a>

## Verse::VNativeRef::PeekStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 69 · prototype

```
VValue Verse::VNativeRef::PeekStruct(FAllocationContext Context,const void * Data,UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249826)

Комментарий исходника

```
Returns FOpResult::Return on success, with a freshly-allocated, VValue-based copy of the struct in the result's Value.
If an error occurs while accessing the native field, returns an uninitialized VValue.
```

<a id="sym-1263530"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 71 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,VValue Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249829)

<a id="sym-1263531"></a>

## Verse::VNativeRef::SetNonTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 73 · prototype

```
FOpResult Verse::VNativeRef::SetNonTransactionally(FAllocationContext Context,VValue Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249830)

<a id="sym-1263532"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 76 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,BaseType Base,void * Container,FProperty * Property,VValue Value)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249837)

<a id="sym-1263533"></a>

## Verse::VNativeRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 78 · function

```
VNativeRef & Verse::VNativeRef::New(FAllocationContext Context,UObject * Base,FProperty * Property)
```

Границы Ctags · строки 78–81

```
80 Возвращает *new (Context.AllocateFastCell(sizeof(VNativeRef))) VNativeRef(Context, Base, Property)
```

<a id="sym-1263534"></a>

## Verse::VNativeRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 83 · function

```
VNativeRef & Verse::VNativeRef::New(FAllocationContext Context,VNativeStruct * Base,FProperty * Property)
```

Границы Ctags · строки 83–86

```
85 Возвращает *new (Context.AllocateFastCell(sizeof(VNativeRef))) VNativeRef(Context, *Base, Property)
```

<a id="sym-1263535"></a>

## Verse::VNativeRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 88 · function

```
VNativeRef & Verse::VNativeRef::New(FAllocationContext Context,VNativeRef * Base,FProperty * Property)
```

Границы Ctags · строки 88–91

```
90 Возвращает *new (Context.AllocateFastCell(sizeof(VNativeRef))) VNativeRef(Context, *Base, Property)
```

<a id="sym-1263536"></a>

## Verse::VNativeRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 93 · function

```
VNativeRef & Verse::VNativeRef::New(FAllocationContext Context,VNativeRef * Base,int32 Index)
```

Границы Ctags · строки 93–96

```
95 Возвращает *new (Context.AllocateFastCell(sizeof(VNativeRef))) VNativeRef(Context, *Base, Index)
```

<a id="sym-1263537"></a>

## Verse::VNativeRef::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 98 · prototype

```
FOpResult Verse::VNativeRef::FreezeImpl(FAllocationContext Context,VTask * Task)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249852)

<a id="sym-1263538"></a>

## Verse::VNativeRef::VNativeRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 101 · function

```
Verse::VNativeRef::VNativeRef(FAllocationContext Context,VValue InBase,FProperty * InProperty)
```

AST · строки 101–109

```
102 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Base(Context, InBase) , Epoch(Context.GetWriteEpoch()) , UProperty(InProperty) , Type(EType::FProperty)
108 Вызывает SetIsDeeplyMutable()
```

<a id="sym-1263539"></a>

## Verse::VNativeRef::VNativeRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 111 · function

```
Verse::VNativeRef::VNativeRef(FAllocationContext Context,VValue InBase,int32 InIndex)
```

AST · строки 111–119

```
112 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Base(Context, InBase) , Epoch(Context.GetWriteEpoch()) , Index(InIndex) , Type(EType::Index)
118 Вызывает SetIsDeeplyMutable()
```

<a id="sym-1263540"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 122 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,UObject * Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263541"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 123 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,VNativeStruct * Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263542"></a>

## Verse::VNativeRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeRef.h, строка 124 · prototype

```
FOpResult Verse::VNativeRef::Set(FAllocationContext Context,std::nullptr_t Base,void * Container,FProperty * Property,VValue Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263543"></a>

## Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 37 · prototype

```
Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263544"></a>

## Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 38 · function

```
Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents(const FUtf8String & InString)
```

AST · строки 38–39

```
39 Инициализирует — : String(InString)
39 Пустое тело функции.
```

<a id="sym-1263545"></a>

## Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 40 · function

```
Verse::FNativeString::FCopyOnWriteContents::FCopyOnWriteContents(FUtf8String && InString)
```

AST · строки 40–41

```
41 Инициализирует — : String(MoveTemp(InString))
41 Пустое тело функции.
```

<a id="sym-1263546"></a>

## Verse::FNativeString::FCopyOnWriteContents::Hash

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 46 · function

```
int32 Verse::FNativeString::FCopyOnWriteContents::Hash() const
```

AST · строки 46–62

```
48 Если (0 == CachedHash)
51   Записывает в CachedHash значение FCrc::StrCrc32Len(*String, String.Len())
55   Если (UNLIKELY(0 == CachedHash))
57     Записывает в CachedHash значение -1
61 Возвращает CachedHash
```

<a id="sym-1263547"></a>

## Verse::FNativeString::FCopyOnWriteContents::ResetCachedHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 64 · function

```
UE_FORCEINLINE_HINT void Verse::FNativeString::FCopyOnWriteContents::ResetCachedHash()
```

Выполняет присваивание CachedHash из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в CachedHash значение 0
```

<a id="sym-1263548"></a>

## Verse::FNativeString::FCopyOnWrite::FCopyOnWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 72 · prototype

```
UE_FORCEINLINE_HINT Verse::FNativeString::FCopyOnWrite::FCopyOnWrite()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263549"></a>

## Verse::FNativeString::FCopyOnWrite::FCopyOnWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 73 · function

```
UE_FORCEINLINE_HINT Verse::FNativeString::FCopyOnWrite::FCopyOnWrite(const FUtf8String & InString)
```

Границы Ctags · строки 73–74

```
74 Пустое тело функции.
```

<a id="sym-1263550"></a>

## Verse::FNativeString::FCopyOnWrite::FCopyOnWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 75 · function

```
UE_FORCEINLINE_HINT Verse::FNativeString::FCopyOnWrite::FCopyOnWrite(FUtf8String && InString)
```

Границы Ctags · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1263551"></a>

## Verse::FNativeString::FCopyOnWrite::Read

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 78 · function

```
const FUtf8String & Verse::FNativeString::FCopyOnWrite::Read() const
```

Границы Ctags · строки 78–82

```
80 Вызывает const_cast<FCopyOnWrite*>(this)->SetIfNull()
81 Возвращает Payload->String
```

<a id="sym-1263552"></a>

## Verse::FNativeString::FCopyOnWrite::Write

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 84 · function

```
FUtf8String & Verse::FNativeString::FCopyOnWrite::Write()
```

Границы Ctags · строки 84–98

```
86 Если (!SetIfNull())
88   Если (!Payload.IsUnique())
90     Записывает в Payload значение MakeShared<FCopyOnWriteContents, ESPMode::ThreadSafe>(Payload->String)
94   Вызывает Payload->ResetCachedHash()
97 Возвращает Payload->String
```

<a id="sym-1263553"></a>

## Verse::FNativeString::FCopyOnWrite::Hash

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 100 · function

```
int32 Verse::FNativeString::FCopyOnWrite::Hash() const
```

AST · строки 100–104

```
102 Вызывает const_cast<FCopyOnWrite*>(this)->SetIfNull()
103 Возвращает Payload->Hash()
```

<a id="sym-1263554"></a>

## Verse::FNativeString::FCopyOnWrite::SetIfNull

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 111 · function

```
bool Verse::FNativeString::FCopyOnWrite::SetIfNull()
```

AST · строки 111–120

```
113 Если (UNLIKELY(!Payload.IsValid()))
115   Записывает в Payload значение MakeShared<FCopyOnWriteContents, ESPMode::ThreadSafe>()
116   Возвращает true
119 Возвращает false
```

<a id="sym-1263555"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 133 · prototype

```
Verse::FNativeString::FNativeString()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263556"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 134 · prototype

```
Verse::FNativeString::FNativeString(FNativeString &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263557"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 135 · prototype

```
Verse::FNativeString::FNativeString(const FNativeString &)
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263558"></a>

## Verse::FNativeString::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 136 · prototype

```
FNativeString & Verse::FNativeString::operator =(FNativeString &&)
```

Явное объявление · строки 136–136

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1263559"></a>

## Verse::FNativeString::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 137 · prototype

```
FNativeString & Verse::FNativeString::operator =(const FNativeString &)
```

Явное объявление · строки 137–137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1263560"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 139 · function

```
UE_FORCEINLINE_HINT Verse::FNativeString::FNativeString(const ANSICHAR * Str)
```

Границы Ctags · строки 139–140

```
140 Пустое тело функции.
```

<a id="sym-1263561"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 142 · function

```
UE_FORCEINLINE_HINT Verse::FNativeString::FNativeString(FUtf8String && InString)
```

Границы Ctags · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-1263562"></a>

## Verse::FNativeString::FNativeString

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 149 · function

```
requires (!std::is_same_v<std::decay_t<CharRangeType>,FNativeString> && TIsContiguousContainer<CharRangeType>::Value && TIsCharType_V<CharRangeElementType>)UE_FORCEINLINE_HINT Verse::FNativeString::FNativeString(CharRangeType && Range)
```

Границы Ctags · строки 149–152

```
151 Пустое тело функции.
```

<a id="sym-1263563"></a>

## Verse::FNativeString::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 158 · function

```
requires (!std::is_same_v<std::decay_t<CharRangeType>,FNativeString> && TIsContiguousContainer<CharRangeType>::Value && TIsCharType_V<CharRangeElementType>)FNativeString & Verse::FNativeString::operator =(CharRangeType && Range)
```

Границы Ctags · строки 158–162

```
160 Записывает в Payload значение FUtf8String(Forward<CharRangeType>(Range))
161 Возвращает *this
```

<a id="sym-1263564"></a>

## Verse::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 164 · function

```
UE_FORCEINLINE_HINT ElementType * Verse::GetData(FNativeString & InString)
```

AST · строки 164–164

```
164 Возвращает GetData(InString.Payload.Write())
```

<a id="sym-1263565"></a>

## Verse::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 165 · function

```
UE_FORCEINLINE_HINT const ElementType * Verse::GetData(const FNativeString & InString)
```

AST · строки 165–165

```
165 Возвращает GetData(InString.Payload.Read())
```

<a id="sym-1263566"></a>

## Verse::GetNum

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 167 · function

```
UE_FORCEINLINE_HINT int32 Verse::GetNum(const FNativeString & InString)
```

AST · строки 167–167

```
167 Возвращает GetNum(InString.Payload.Read())
```

<a id="sym-1263567"></a>

## Verse::FNativeString::operator []

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 169 · function

```
UE_FORCEINLINE_HINT ElementType & Verse::FNativeString::operator [](int32 Index)
```

Границы Ctags · строки 169–169

```
169 Возвращает Payload.Write()[Index]
```

<a id="sym-1263568"></a>

## Verse::FNativeString::operator []

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 170 · function

```
UE_FORCEINLINE_HINT const ElementType & Verse::FNativeString::operator [](int32 Index) const
```

Границы Ctags · строки 170–170

```
170 Возвращает Payload.Read()[Index]
```

<a id="sym-1263569"></a>

## Verse::FNativeString::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 172 · function

```
UE_FORCEINLINE_HINT const ElementType * Verse::FNativeString::operator *() const
```

AST · строки 172–172

```
172 Возвращает *Payload.Read()
```

<a id="sym-1263570"></a>

## Verse::FNativeString::Len

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 174 · function

```
UE_FORCEINLINE_HINT int Verse::FNativeString::Len() const
```

AST · строки 174–174

```
174 Возвращает Payload.Read().Len()
```

<a id="sym-1263571"></a>

## Verse::FNativeString::IsEmpty

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 175 · function

```
UE_FORCEINLINE_HINT bool Verse::FNativeString::IsEmpty() const
```

AST · строки 175–175

```
175 Возвращает Payload.Read().IsEmpty()
```

<a id="sym-1263572"></a>

## Verse::FNativeString::IsValidIndex

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 176 · function

```
UE_FORCEINLINE_HINT bool Verse::FNativeString::IsValidIndex(int32 Index) const
```

AST · строки 176–176

```
176 Возвращает Payload.Read().IsValidIndex(Index)
```

<a id="sym-1263573"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 178 · function

```
UE_FORCEINLINE_HINT bool Verse::operator ==(const FNativeString & Lhs,const FNativeString & Rhs)
```

Возвращает результат Lhs.Equals с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–182

```
181 Возвращает Lhs.Equals(Rhs)
```

<a id="sym-1263574"></a>

## Verse::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 184 · function

```
UE_FORCEINLINE_HINT bool Verse::operator !=(const FNativeString & Lhs,const FNativeString & Rhs)
```

AST · строки 184–188

```
187 Возвращает !Lhs.Equals(Rhs)
```

<a id="sym-1263575"></a>

## Verse::FNativeString::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 190 · function

```
UE_FORCEINLINE_HINT bool Verse::FNativeString::Equals(const FNativeString & Other) const
```

AST · строки 190–193

```
192 Возвращает Payload.Read().Equals(Other.Payload.Read(), ESearchCase::CaseSensitive)
```

<a id="sym-1263576"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 195 · function

```
UE_FORCEINLINE_HINT int32 Verse::GetTypeHash(const FNativeString & S)
```

Возвращает результат S.Payload.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает S.Payload.Hash()
```

<a id="sym-1263577"></a>

## Verse::FNativeString::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 200 · function

```
void Verse::FNativeString::Reset(int32 NewReservedSize=0)
```

AST · строки 200–200

```
200 Вызывает Payload.Write().Reset(NewReservedSize)
```

<a id="sym-1263578"></a>

## Verse::FNativeString::operator +=

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 206 · function

```
FNativeString & Verse::FNativeString::operator +=(CharRangeType && Str)
```

Границы Ctags · строки 206–210

```
208 Обновляет Payload.Write() операцией += с Forward<CharRangeType>(Str)
209 Возвращает *this
```

<a id="sym-1263579"></a>

## Verse::FNativeString::operator +=

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 211 · function

```
FNativeString & Verse::FNativeString::operator +=(const ANSICHAR * Str)
```

Границы Ctags · строки 211–215

```
213 Обновляет Payload.Write() операцией += с Str
214 Возвращает *this
```

<a id="sym-1263580"></a>

## Verse::operator +

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 221 · function

```
FNativeString Verse::operator +(FNativeString && Lhs,CharRangeType && Rhs)
```

AST · строки 221–225

```
223 Обновляет Lhs.Payload.Write() операцией += с Forward<CharRangeType>(Rhs)
224 Возвращает Lhs
```

<a id="sym-1263581"></a>

## Verse::operator +

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 226 · function

```
FNativeString Verse::operator +(FNativeString && Lhs,const ANSICHAR * Rhs)
```

AST · строки 226–230

```
228 Обновляет Lhs.Payload.Write() операцией += с Rhs
229 Возвращает Lhs
```

<a id="sym-1263582"></a>

## Verse::FNativeString::Printf

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 233 · function

```
UE_FORCEINLINE_HINT FNativeString Verse::FNativeString::Printf(UE::Core::TCheckedFormatString<FUtf8String::FmtCharType,Types...> Fmt,Types...Args)
```

Возвращает результат FUtf8String::Printf с аргументами Fmt, Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FUtf8String::Printf(Fmt, Args...)
```

<a id="sym-1263583"></a>

## Verse::operator <<

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeString.h, строка 238 · function

```
UE_FORCEINLINE_HINT FArchive & Verse::operator <<(FArchive & Ar,FNativeString & S)
```

Границы Ctags · строки 238–238

```
238 Возвращает Ar << S.Payload.Write()
```

<a id="sym-1263584"></a>

## Verse::StaticVClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 14 · prototype

```
VClass & Verse::StaticVClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1263585"></a>

## Verse::VNativeStruct::GetStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 23 · prototype

```
CppStructType & Verse::VNativeStruct::GetStruct()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261879)

<a id="sym-1263586"></a>

## Verse::VNativeStruct::GetStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 24 · prototype

```
void * Verse::VNativeStruct::GetStruct()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261880)

<a id="sym-1263587"></a>

## Verse::VNativeStruct::GetUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 26 · prototype

```
UScriptStruct * Verse::VNativeStruct::GetUScriptStruct(VEmergentType & EmergentType)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261881)

<a id="sym-1263588"></a>

## Verse::VNativeStruct::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 30 · prototype

```
AUTORTFM_DISABLE VNativeStruct & Verse::VNativeStruct::New(FAllocationContext Context,VEmergentType & InEmergentType,CppStructType && InStruct)
```

Комментарий исходника

```
Allocate a new VNativeStruct and move an existing struct into it
```

<a id="sym-1263589"></a>

## Verse::VNativeStruct::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 33 · prototype

```
AUTORTFM_DISABLE VNativeStruct & Verse::VNativeStruct::NewUninitialized(FAllocationContext Context,VEmergentType & InEmergentType)
```

Комментарий исходника

```
Allocate a new blank VNativeStruct
```

<a id="sym-1263590"></a>

## Verse::VNativeStruct::Duplicate

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 35 · prototype

```
AUTORTFM_DISABLE VNativeStruct & Verse::VNativeStruct::Duplicate(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263591"></a>

## Verse::VNativeStruct::AllocateCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 40 · prototype

```
AUTORTFM_DISABLE std::byte * Verse::VNativeStruct::AllocateCell(FAllocationContext Context,size_t Size,bool bHasDestructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263592"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 43 · prototype

```
AUTORTFM_DISABLE Verse::VNativeStruct::VNativeStruct(FAllocationContext Context,VEmergentType & InEmergentType,CppStructType && InStruct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263593"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 44 · prototype

```
AUTORTFM_DISABLE Verse::VNativeStruct::VNativeStruct(FAllocationContext Context,VEmergentType & InEmergentType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263594"></a>

## Verse::VNativeStruct::VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 45 · prototype

```
AUTORTFM_DISABLE Verse::VNativeStruct::VNativeStruct(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263595"></a>

## Verse::VNativeStruct::~VNativeStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 46 · prototype

```
Verse::VNativeStruct::~VNativeStruct()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261890)

<a id="sym-1263596"></a>

## Verse::VNativeStruct::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 48 · prototype

```
ECompares Verse::VNativeStruct::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249858)

<a id="sym-1263597"></a>

## Verse::VNativeStruct::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 49 · prototype

```
uint32 Verse::VNativeStruct::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249860)

<a id="sym-1263598"></a>

## Verse::VNativeStruct::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 50 · prototype

```
AUTORTFM_DISABLE VValue Verse::VNativeStruct::MeltImpl(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263599"></a>

## Verse::VNativeStruct::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 51 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VNativeStruct::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263600"></a>

## Verse::VNativeStruct::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 52 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeStruct::SerializeLayout(FAllocationContext,VNativeStruct * &,FStructuredArchiveVisitor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263601"></a>

## Verse::VNativeStruct::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeStruct.h, строка 53 · prototype

```
AUTORTFM_DISABLE void Verse::VNativeStruct::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263602"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 53 · prototype

```
Verse::TNativeTuple::TNativeTuple()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263603"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 55 · function

```
Verse::TNativeTuple::TNativeTuple(const Type & Arg)
```

AST · строки 55–58

```
56 Инициализирует — : First(Arg)
57 Пустое тело функции.
```

<a id="sym-1263604"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 61 · function

```
Verse::TNativeTuple::TNativeTuple(TArg && Arg)
```

AST · строки 61–64

```
62 Инициализирует — : First(Forward<TArg>(Arg))
63 Пустое тело функции.
```

<a id="sym-1263605"></a>

## Verse::TNativeTuple::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 67 · function

```
auto & Verse::TNativeTuple::Get()
```

Границы Ctags · строки 67–70

```
69 Возвращает TGetTupleElem<Idx, TNativeTuple<Type>>::Get(*this)
```

<a id="sym-1263606"></a>

## Verse::TNativeTuple::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 73 · function

```
const auto & Verse::TNativeTuple::Get() const
```

Границы Ctags · строки 73–76

```
75 Возвращает TGetTupleElem<Idx, TNativeTuple<Type>>::Get(*this)
```

<a id="sym-1263607"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 78 · function

```
bool Verse::operator ==(const TNativeTuple<Type> & Lhs,const TNativeTuple<Type> & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.First и правого операнда Rhs.First.

AST · строки 78–81

```
80 Возвращает Lhs.First == Rhs.First
```

<a id="sym-1263608"></a>

## Verse::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 82 · function

```
bool Verse::operator !=(const TNativeTuple<Type> & Lhs,const TNativeTuple<Type> & Rhs)
```

AST · строки 82–85

```
84 Возвращает !(Lhs == Rhs)
```

<a id="sym-1263609"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 99 · prototype

```
Verse::TNativeTuple::TNativeTuple()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263610"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 101 · function

```
Verse::TNativeTuple::TNativeTuple(const Type & Arg,const RestTypes &...Args)
```

AST · строки 101–105

```
102 Инициализирует — : First(Arg) , Rest(Args...)
104 Пустое тело функции.
```

<a id="sym-1263611"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 108 · function

```
Verse::TNativeTuple::TNativeTuple(TArg && Arg,TArgs &&...Args)
```

AST · строки 108–112

```
109 Инициализирует — : First(Forward<TArg>(Arg)) , Rest(Forward<TArgs>(Args)...)
111 Пустое тело функции.
```

<a id="sym-1263612"></a>

## Verse::TNativeTuple::TNativeTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 115 · function

```
Verse::TNativeTuple::TNativeTuple(const TNativeTuple<OtherType,OtherRestTypes...> & Other)
```

AST · строки 115–119

```
116 Инициализирует — : First(Other.First) , Rest(Other.Rest)
118 Пустое тело функции.
```

<a id="sym-1263613"></a>

## Verse::TNativeTuple::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 124 · function

```
auto & Verse::TNativeTuple::Get()
```

Границы Ctags · строки 124–127

```
126 Возвращает TGetTupleElem<Idx, TNativeTuple<Type, RestTypes...>>::Get(*this)
```

<a id="sym-1263614"></a>

## Verse::TNativeTuple::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 132 · function

```
const auto & Verse::TNativeTuple::Get() const
```

Границы Ctags · строки 132–135

```
134 Возвращает TGetTupleElem<Idx, TNativeTuple<Type, RestTypes...>>::Get(*this)
```

<a id="sym-1263615"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 137 · function

```
bool Verse::operator ==(const TNativeTuple<Type,RestTypes...> & Lhs,const TNativeTuple<Type,RestTypes...> & Rhs)
```

AST · строки 137–140

```
139 Возвращает Lhs.First == Rhs.First && Lhs.Rest == Rhs.Rest
```

<a id="sym-1263616"></a>

## Verse::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 141 · function

```
bool Verse::operator !=(const TNativeTuple<Type,RestTypes...> & Lhs,const TNativeTuple<Type,RestTypes...> & Rhs)
```

AST · строки 141–144

```
143 Возвращает !(Lhs == Rhs)
```

<a id="sym-1263617"></a>

## Verse::TGetTupleElem::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 152 · function

```
Type & Verse::TGetTupleElem::Get(TNativeTuple<Type,RestTypes...> & Data)
```

Границы Ctags · строки 152–155

```
154 Возвращает Data.First
```

<a id="sym-1263618"></a>

## Verse::TGetTupleElem::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 157 · function

```
const Type & Verse::TGetTupleElem::Get(const TNativeTuple<Type,RestTypes...> & Data)
```

Границы Ctags · строки 157–160

```
159 Возвращает Data.First
```

<a id="sym-1263619"></a>

## Verse::TGetTupleElem::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 168 · function

```
decltype(auto) Verse::TGetTupleElem::Get(TNativeTuple<Type,RestTypes...> & Data)
```

AST · строки 168–171

```
170 Возвращает TGetTupleElem<Idx - 1, TNativeTuple<RestTypes...>>::Get(Data.Rest)
```

<a id="sym-1263620"></a>

## Verse::TGetTupleElem::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeTuple.h, строка 173 · function

```
decltype(auto) Verse::TGetTupleElem::Get(const TNativeTuple<Type,RestTypes...> & Data)
```

AST · строки 173–176

```
175 Возвращает TGetTupleElem<Idx - 1, TNativeTuple<RestTypes...>>::Get(Data.Rest)
```

<a id="sym-1263621"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 49 · prototype

```
Verse::FNativeType::FNativeType()
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263622"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 50 · function

```
Verse::FNativeType::FNativeType(EDefaultConstructNativeType)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1263623"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 52 · function

```
Verse::FNativeType::FNativeType(UStruct * InType)
```

AST · строки 52–55

```
53 Инициализирует — : Type(InType)
54 Пустое тело функции.
```

<a id="sym-1263624"></a>

## Verse::FNativeType::IsNullUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 57 · function

```
bool Verse::FNativeType::IsNullUnsafeDoNotUse() const
```

Возвращает результат применения оператора ! к Type.

AST · строки 57–57

```
57 Возвращает !Type
```

<a id="sym-1263625"></a>

## Verse::FNativeType::IsEqualUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 58 · function

```
bool Verse::FNativeType::IsEqualUnsafeDoNotUse(const FNativeType & Other) const
```

Результат определяет оператор == для левого операнда Type и правого операнда Other.Type.

AST · строки 58–58

```
58 Возвращает Type == Other.Type
```

<a id="sym-1263626"></a>

## Verse::FNativeType::AsUEStructNullableUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 59 · function

```
UStruct * Verse::FNativeType::AsUEStructNullableUnsafeDoNotUse() const
```

Возвращает результат Type.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает Type.Get()
```

<a id="sym-1263627"></a>

## Verse::FNativeType::AsUEClassNullableUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 60 · function

```
UClass * Verse::FNativeType::AsUEClassNullableUnsafeDoNotUse() const
```

AST · строки 60–60

```
60 Возвращает Cast<UClass>(AsUEStructNullableUnsafeDoNotUse())
```

<a id="sym-1263628"></a>

## Verse::FNativeType::AsUEClassCheckedUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 61 · function

```
UClass * Verse::FNativeType::AsUEClassCheckedUnsafeDoNotUse() const
```

Возвращает результат AsUEClassChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает AsUEClassChecked()
```

<a id="sym-1263629"></a>

## Verse::FNativeType::AsUEClassChecked

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 64 · function

```
UClass * Verse::FNativeType::AsUEClassChecked() const
```

AST · строки 64–67

```
66 Возвращает CastChecked<UClass>(Type)
```

<a id="sym-1263630"></a>

## Verse::FNativeType::IsTypeOf

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 69 · function

```
bool Verse::FNativeType::IsTypeOf(const UObject * Obj) const
```

AST · строки 69–76

```
71 Если (const UClass* Class = Cast<const UClass>(Type))
73   Возвращает Obj->IsA(Class)
75 Возвращает false
```

<a id="sym-1263631"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 88 · prototype

```
Verse::FNativeType::FNativeType()
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263632"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 89 · function

```
Verse::FNativeType::FNativeType(EDefaultConstructNativeType)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1263633"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 91 · function

```
Verse::FNativeType::FNativeType(UStruct * InType)
```

AST · строки 91–114

```
93 Объявляет — FAllocationContext Context = FAllocationContextPromise{};
94 Объявляет — VType* VerseType = nullptr;
95 Если (!InType)
97   Записывает в VerseType значение &Verse::GlobalFalse()
99 Иначе
99   Если (UVerseClass* VerseClass = Cast<UVerseClass>(InType))
101     Записывает в VerseType значение VerseClass->Class.Get()
103   Иначе
103     Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(InType))
105       Записывает в VerseType значение VerseStruct->Class.Get()
107     Иначе
109       Записывает в VerseType значение Verse::GlobalProgram->LookupImport(Context, InType)
110       Вызывает V_DIE_UNLESS(VerseType)
113 Вызывает Type.Set(Context, VerseType)
```

<a id="sym-1263634"></a>

## Verse::FNativeType::FNativeType

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 116 · function

```
Verse::FNativeType::FNativeType(VType * InType)
```

AST · строки 116–120

```
118 Объявляет — FAllocationContext Context = FAllocationContextPromise{};
119 Вызывает Type.Set(Context, InType)
```

<a id="sym-1263635"></a>

## Verse::FNativeType::IsNullUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 122 · function

```
bool Verse::FNativeType::IsNullUnsafeDoNotUse() const
```

Возвращает результат применения оператора ! к Type.

AST · строки 122–122

```
122 Возвращает !Type
```

<a id="sym-1263636"></a>

## Verse::FNativeType::IsEqualUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 123 · function

```
bool Verse::FNativeType::IsEqualUnsafeDoNotUse(const FNativeType & Other) const
```

Результат определяет оператор == для левого операнда Type и правого операнда Other.Type.

AST · строки 123–123

```
123 Возвращает Type == Other.Type
```

<a id="sym-1263637"></a>

## Verse::FNativeType::AsUEStructNullableUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 125 · function

```
UStruct * Verse::FNativeType::AsUEStructNullableUnsafeDoNotUse() const
```

AST · строки 125–135

```
127 Если (Type)
129   Если (VClass* Class = Type->DynamicCast<VClass>())
131     Возвращает Class->GetUETypeChecked<UStruct>()
134 Возвращает nullptr
```

<a id="sym-1263638"></a>

## Verse::FNativeType::AsUEClassNullableUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 137 · function

```
UClass * Verse::FNativeType::AsUEClassNullableUnsafeDoNotUse() const
```

AST · строки 137–140

```
139 Возвращает Cast<UClass>(AsUEStructNullableUnsafeDoNotUse())
```

<a id="sym-1263639"></a>

## Verse::FNativeType::AsUEClassCheckedUnsafeDoNotUse

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 142 · function

```
UClass * Verse::FNativeType::AsUEClassCheckedUnsafeDoNotUse() const
```

Возвращает результат AsUEClassChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает AsUEClassChecked()
```

<a id="sym-1263640"></a>

## Verse::FNativeType::Subsumes

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 144 · function

```
bool Verse::FNativeType::Subsumes(FAllocationContext Context,VCell & Object) const
```

Возвращает результат Type->Subsumes с аргументами Context, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Type->Subsumes(Context, Object)
```

<a id="sym-1263641"></a>

## Verse::FNativeType::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 149 · function

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::FNativeType::ToJSON(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs) const
```

AST · строки 149–162

```
157 Если (TSharedPtr<FJsonValue> Result = Callback(Context, *Type, Format, VisitedObjects, RecursionDepth, Defs))
159   Возвращает Result
161 Возвращает Type->ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs)
```

<a id="sym-1263642"></a>

## Verse::FNativeType::FromJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 164 · function

```
AUTORTFM_DISABLE VValue Verse::FNativeType::FromJSON(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback) const
```

Возвращает результат Type->FromJSON с аргументами Context, JsonValue, Format, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Type->FromJSON(Context, JsonValue, Format, Callback)
```

<a id="sym-1263643"></a>

## Verse::FNativeType::IsSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 169 · function

```
bool Verse::FNativeType::IsSubtype(const Verse::VType & InType)
```

AST · строки 169–172

```
171 Возвращает InType.GetCppClassInfo()->IsA(Type->GetCppClassInfo())
```

<a id="sym-1263644"></a>

## Verse::FNativeType::AsUEClassChecked

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 175 · function

```
UClass * Verse::FNativeType::AsUEClassChecked() const
```

AST · строки 175–180

```
177 Объявляет — UClass* Result = AsUEClassNullableUnsafeDoNotUse();
178 Вызывает check(Result)
179 Возвращает Result
```

<a id="sym-1263645"></a>

## Verse::FNativeType::IsTypeOf

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 182 · function

```
bool Verse::FNativeType::IsTypeOf(const UObject * Obj) const
```

AST · строки 182–185

```
184 Возвращает Obj->IsA(AsUEClassNullableUnsafeDoNotUse())
```

<a id="sym-1263646"></a>

## Verse::TNativeSubtype::TNativeSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 202 · prototype

```
Verse::TNativeSubtype::TNativeSubtype()
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263647"></a>

## Verse::TNativeSubtype::TNativeSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 203 · function

```
Verse::TNativeSubtype::TNativeSubtype(EDefaultConstructNativeType)
```

AST · строки 203–204

```
204 Инициализирует — : BaseType(EDefaultConstructNativeType::UnsafeDoNotUse)
204 Пустое тело функции.
```

<a id="sym-1263648"></a>

## Verse::TNativeSubtype::TNativeSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 205 · function

```
Verse::TNativeSubtype::TNativeSubtype(BaseType && Other)
```

AST · строки 205–206

```
206 Инициализирует — : BaseType(MoveTemp(Other))
206 Вызывает CheckValid()
```

<a id="sym-1263649"></a>

## Verse::TNativeSubtype::TNativeSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 207 · function

```
Verse::TNativeSubtype::TNativeSubtype(const BaseType & Other)
```

AST · строки 207–208

```
208 Инициализирует — : BaseType(Other)
208 Вызывает CheckValid()
```

<a id="sym-1263650"></a>

## Verse::TNativeSubtype::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 209 · function

```
TNativeSubtype & Verse::TNativeSubtype::operator =(BaseType && Other)
```

Границы Ctags · строки 209–214

```
211 Вызывает BaseType::operator=(MoveTemp(Other))
212 Вызывает CheckValid()
213 Возвращает *this
```

<a id="sym-1263651"></a>

## Verse::TNativeSubtype::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 215 · function

```
TNativeSubtype & Verse::TNativeSubtype::operator =(const BaseType & Other)
```

Границы Ctags · строки 215–220

```
217 Вызывает BaseType::operator=(Other)
218 Вызывает CheckValid()
219 Возвращает *this
```

<a id="sym-1263652"></a>

## Verse::TNativeSubtype::TNativeSubtype

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 225 · function

```
Verse::TNativeSubtype::TNativeSubtype(UClass * InType)
```

AST · строки 225–229

```
226 Инициализирует — : BaseType(InType)
228 Вызывает CheckValid()
```

<a id="sym-1263653"></a>

## Verse::TNativeSubtype::ValidateOrRaiseRuntimeError

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 231 · function

```
bool Verse::TNativeSubtype::ValidateOrRaiseRuntimeError() const
```

AST · строки 231–239

```
233 Если (!IsValid())
235   Вызывает RAISE_VERSE_RUNTIME_ERROR_CODE(ERuntimeDiagnostic::ErrRuntime_NativeInternal)
236   Возвращает false
238 Возвращает true
```

<a id="sym-1263654"></a>

## Verse::TNativeSubtype::IsValid

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 242 · prototype

```
bool Verse::TNativeSubtype::IsValid() const
```

[Разбор связанной реализации](symbols-1264.md#sym-1263656)

<a id="sym-1263655"></a>

## Verse::TNativeSubtype::CheckValid

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 243 · function

```
void Verse::TNativeSubtype::CheckValid() const
```

AST · строки 243–249

```
245 Если (!bAllowInvalid)
247   Вызывает check(IsValid())
```

<a id="sym-1263656"></a>

## Verse::TNativeSubtype::IsValid

Source/Runtime/CoreUObject/Public/VerseVM/VVMNativeType.h, строка 289 · function

```
bool Verse::TNativeSubtype::IsValid() const
```

AST · строки 289–293

```
291 Объявляет — UClass* UEClass = this->AsUEClassNullableUnsafeDoNotUse();
292 Возвращает UEClass && UEClass->IsChildOf(T::StaticClass())
```

<a id="sym-1263657"></a>

## Verse::TNeverDestroyed::TNeverDestroyed

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 16 · function

```
Verse::TNeverDestroyed::TNeverDestroyed()
```

AST · строки 16–20

```
18 Вызывает UE_LOGF(LogVerseVM, Display, "Running TNeverDestroyed constructor at %p", this)
19 Операция — new (&Get()) T()
```

<a id="sym-1263658"></a>

## Verse::TNeverDestroyed::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 22 · function

```
T & Verse::TNeverDestroyed::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает *reinterpret_cast<T*>(Data)
```

<a id="sym-1263659"></a>

## Verse::TNeverDestroyed::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 27 · function

```
T & Verse::TNeverDestroyed::operator *()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–30

```
29 Возвращает Get()
```

<a id="sym-1263660"></a>

## Verse::TNeverDestroyed::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 32 · function

```
T * Verse::TNeverDestroyed::operator ->()
```

AST · строки 32–35

```
34 Возвращает &Get()
```

<a id="sym-1263661"></a>

## Verse::TNeverDestroyed::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 37 · function

```
const T & Verse::TNeverDestroyed::Get() const
```

Границы Ctags · строки 37–40

```
39 Возвращает *reinterpret_cast<T*>(Data)
```

<a id="sym-1263662"></a>

## Verse::TNeverDestroyed::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 42 · function

```
const T & Verse::TNeverDestroyed::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает Get()
```

<a id="sym-1263663"></a>

## Verse::TNeverDestroyed::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMNeverDestroyed.h, строка 47 · function

```
const T * Verse::TNeverDestroyed::operator ->() const
```

AST · строки 47–50

```
49 Возвращает &Get()
```

<a id="sym-1263664"></a>

## Verse::VObject::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 24 · prototype

```
FOpResult Verse::VObject::LoadField(FAllocationContext Context,const VUniqueString & Name,VValue Self=VValue (),FLoadFieldCacheCase * OutCacheCase=nullptr)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261893)

<a id="sym-1263665"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 27 · prototype

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VUniqueString & Name,VValue Value)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261896)

<a id="sym-1263666"></a>

## Verse::VObject::IsStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 29 · function

```
bool Verse::VObject::IsStruct()
```

Возвращает результат IsDeeplyMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает IsDeeplyMutable()
```

<a id="sym-1263667"></a>

## Verse::VObject::SetIsStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 30 · function

```
void Verse::VObject::SetIsStruct()
```

Передаёт управление SetIsDeeplyMutable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает SetIsDeeplyMutable()
```

<a id="sym-1263668"></a>

## Verse::VObject::AllFields

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 34 · prototype

```
bool Verse::VObject::AllFields(FAllocationContext Context,TBinaryFunction)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261892)

Комментарий исходника

```
`TBinaryFunction` should be invocable with `(declval<FUtf8StringView>(), declval<FOpResult>())`.
```

<a id="sym-1263669"></a>

## Verse::VObject::GetClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 36 · function

```
VClass & Verse::VObject::GetClass() const
```

Границы Ctags · строки 36–39

```
38 Возвращает GetEmergentType()->Type->StaticCast<VClass>()
```

<a id="sym-1263670"></a>

## Verse::VObject::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 41 · prototype

```
void Verse::VObject::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249870)

<a id="sym-1263671"></a>

## Verse::VObject::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 43 · prototype

```
AUTORTFM_DISABLE void Verse::VObject::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263672"></a>

## Verse::VObject::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 45 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VObject::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263673"></a>

## Verse::VObject::VObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 52 · prototype

```
Verse::VObject::VObject(FAllocationContext Context,VEmergentType & InEmergentType)
```

[Разбор связанной реализации](symbols-1264.md#sym-1263680)

<a id="sym-1263674"></a>

## Verse::VObject::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 56 · prototype

```
FOpResult Verse::VObject::LoadField(FAllocationContext Context,VEmergentType & EmergentType,const VShape::VEntry * Field,VValue Self=VValue (),FLoadFieldCacheCase * OutCacheCase=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249869)

<a id="sym-1263675"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 59 · prototype

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VShape & Shape,const VUniqueString & Name,void * Data,VValue Value)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261894)

<a id="sym-1263676"></a>

## Verse::VObject::SetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 62 · prototype

```
FOpResult Verse::VObject::SetField(FAllocationContext Context,const VShape::VEntry & Field,void * Data,VValue Value)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261895)

<a id="sym-1263677"></a>

## Verse::VObject::DataOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 64 · prototype

```
size_t Verse::VObject::DataOffset(const VCppClassInfo & CppClassInfo)
```

[Разбор связанной реализации](symbols-1264.md#sym-1263681)

<a id="sym-1263678"></a>

## Verse::VObject::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 84 · prototype

```
void * Verse::VObject::GetData(const VCppClassInfo & CppClassInfo) const
```

[Разбор связанной реализации](symbols-1264.md#sym-1263682)

Комментарий исходника

````
Mutable variables store their data as a `VRestValue`.
It's not an array of `VValue`s because you can potentially load a class member before actually defining it. i.e.

```
c := class {x:int}
C := c{}
Foo(C.X) # allocates a placeholder
C.X := 1  # This is the first time `c.X` actually gets defined.
```

This stores the actual data for individual fields. Some constants and procedures are stored in the shape, not the
object (since then there's no need to do an unnecessary index lookup).

The mapping of offsets to each field are stored in the emergent type's "shape".  The reason why the object
doesn't just store the mapping of fields to data itself is that it will eventually help when we implement inline
caches for retrieving fields on objects. It also helps reduce memory usage because multiple objects can share
the same hash table that describes their layouts.
````

<a id="sym-1263679"></a>

## Verse::VObject::GetFieldData

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 85 · prototype

```
VRestValue * Verse::VObject::GetFieldData(const VCppClassInfo & CppClassInfo) const
```

[Разбор связанной реализации](symbols-1264.md#sym-1263683)

<a id="sym-1263680"></a>

## Verse::VObject::VObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 88 · function

```
Verse::VObject::VObject(FAllocationContext Context,VEmergentType & InEmergentType)
```

AST · строки 88–92

```
89 Инициализирует — : VHeapValue(Context, &InEmergentType)
90 Пустое тело функции.
```

<a id="sym-1263681"></a>

## Verse::VObject::DataOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 94 · function

```
size_t Verse::VObject::DataOffset(const VCppClassInfo & CppClassInfo)
```

Возвращает результат Align с аргументами CppClassInfo.SizeWithoutFields, DataAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Align(CppClassInfo.SizeWithoutFields, DataAlignment)
```

<a id="sym-1263682"></a>

## Verse::VObject::GetData

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 99 · function

```
void * Verse::VObject::GetData(const VCppClassInfo & CppClassInfo) const
```

AST · строки 99–102

```
101 Возвращает BitCast<uint8*>(this) + DataOffset(CppClassInfo)
```

<a id="sym-1263683"></a>

## Verse::VObject::GetFieldData

Source/Runtime/CoreUObject/Public/VerseVM/VVMObject.h, строка 104 · function

```
VRestValue * Verse::VObject::GetFieldData(const VCppClassInfo & CppClassInfo) const
```

AST · строки 104–107

```
106 Возвращает BitCast<VRestValue*>(GetData(CppClassInfo))
```

<a id="sym-1263684"></a>

## Verse::ObjectPrinting::FHandler::TryStringHandle

Source/Runtime/CoreUObject/Public/VerseVM/VVMObjectPrinting.h, строка 19 · prototype

```
bool Verse::ObjectPrinting::FHandler::TryStringHandle(UObject * Object,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263685"></a>

## Verse::ObjectPrinting::RegisterHandler

Source/Runtime/CoreUObject/Public/VerseVM/VVMObjectPrinting.h, строка 22 · prototype

```
void Verse::ObjectPrinting::RegisterHandler(FHandler * Handler)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249873)

<a id="sym-1263686"></a>

## Verse::ObjectPrinting::UnregisterHandler

Source/Runtime/CoreUObject/Public/VerseVM/VVMObjectPrinting.h, строка 23 · prototype

```
void Verse::ObjectPrinting::UnregisterHandler(FHandler * Handler)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249874)

<a id="sym-1263687"></a>

## Verse::AppendToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMObjectPrinting.h, строка 26 · prototype

```
void Verse::AppendToString(FUtf8StringBuilderBase & Builder,UObject * Object,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249875)

<a id="sym-1263688"></a>

## Verse::FOpResult::FOpResult

Source/Runtime/CoreUObject/Public/VerseVM/VVMOpResult.h, строка 55 · function

```
Verse::FOpResult::FOpResult()
```

AST · строки 55–58

```
56 Инициализирует — : Kind(FOpResult::Error)
57 Пустое тело функции.
```

<a id="sym-1263689"></a>

## Verse::FOpResult::FOpResult

Source/Runtime/CoreUObject/Public/VerseVM/VVMOpResult.h, строка 60 · function

```
Verse::FOpResult::FOpResult(EKind Kind,VValue Value=VValue ())
```

AST · строки 60–64

```
61 Инициализирует — : Kind(Kind) , Value(Value)
63 Пустое тело функции.
```

<a id="sym-1263690"></a>

## Verse::FOpResult::IsReturn

Source/Runtime/CoreUObject/Public/VerseVM/VVMOpResult.h, строка 66 · function

```
bool Verse::FOpResult::IsReturn() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Return.

AST · строки 66–69

```
68 Возвращает Kind == Return
```

<a id="sym-1263691"></a>

## Verse::FOpResult::IsError

Source/Runtime/CoreUObject/Public/VerseVM/VVMOpResult.h, строка 71 · function

```
bool Verse::FOpResult::IsError() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда Error.

AST · строки 71–74

```
73 Возвращает Kind == Error
```

<a id="sym-1263692"></a>

## Verse::VOption::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 24 · function

```
AUTORTFM_DISABLE VOption & Verse::VOption::New(FAllocationContext Context,VValue InValue)
```

Границы Ctags · строки 24–27

```
26 Возвращает *new (Context.AllocateFastCell(sizeof(VOption))) VOption(Context, InValue)
```

<a id="sym-1263693"></a>

## Verse::VOption::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 29 · function

```
VValue Verse::VOption::GetValue() const
```

AST · строки 29–32

```
31 Возвращает Value.Get().Follow()
```

<a id="sym-1263694"></a>

## Verse::VOption::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 34 · function

```
void Verse::VOption::SetValue(FAllocationContext Context,VValue InValue)
```

AST · строки 34–38

```
36 Вызывает check(!InValue.IsUninitialized())
37 Вызывает Value.Set(Context, InValue)
```

<a id="sym-1263695"></a>

## Verse::VOption::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 40 · prototype

```
uint32 Verse::VOption::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249882)

<a id="sym-1263696"></a>

## Verse::VOption::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 41 · prototype

```
AUTORTFM_DISABLE VValue Verse::VOption::MeltImpl(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263697"></a>

## Verse::VOption::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 42 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VOption::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263698"></a>

## Verse::VOption::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 43 · prototype

```
void Verse::VOption::VisitMembersImpl(FAllocationContext Context,FDebuggerVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249886)

<a id="sym-1263699"></a>

## Verse::VOption::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 44 · prototype

```
AUTORTFM_DISABLE void Verse::VOption::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263700"></a>

## Verse::VOption::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 45 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VOption::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263701"></a>

## Verse::VOption::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 48 · prototype

```
AUTORTFM_DISABLE void Verse::VOption::SerializeLayout(FAllocationContext Context,VOption * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263702"></a>

## Verse::VOption::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 49 · prototype

```
AUTORTFM_DISABLE void Verse::VOption::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263703"></a>

## Verse::VOption::VOption

Source/Runtime/CoreUObject/Public/VerseVM/VVMOption.h, строка 54 · function

```
AUTORTFM_DISABLE Verse::VOption::VOption(FAllocationContext Context,VValue InValue)
```

Передаёт управление SetIsDeeplyMutable без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 54–59

```
58 Вызывает SetIsDeeplyMutable()
```

<a id="sym-1263704"></a>

## FOverloaded::FOverloaded

Source/Runtime/CoreUObject/Public/VerseVM/VVMOverloaded.h, строка 15 · function

```
FOverloaded::FOverloaded(U &&...Args)
```

AST · строки 15–18

```
16 Инициализирует — : T(::Forward<U>(Args))...
17 Пустое тело функции.
```

<a id="sym-1263705"></a>

## FOverloaded

Source/Runtime/CoreUObject/Public/VerseVM/VVMOverloaded.h, строка 24 · prototype

```
FOverloaded(T &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263706"></a>

## Verse::VPackage::GetName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 44 · function

```
VUniqueString & Verse::VPackage::GetName() const
```

Границы Ctags · строки 44–44

```
44 Возвращает *Name
```

<a id="sym-1263707"></a>

## Verse::VPackage::GetRootPath

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 45 · function

```
VUniqueString & Verse::VPackage::GetRootPath() const
```

Границы Ctags · строки 45–45

```
45 Возвращает *RootPath
```

<a id="sym-1263708"></a>

## Verse::VPackage::NumDefinitions

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 47 · function

```
uint32 Verse::VPackage::NumDefinitions() const
```

Возвращает результат Definitions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Definitions.Num()
```

<a id="sym-1263709"></a>

## Verse::VPackage::GetDefinitionName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 48 · function

```
VUniqueString & Verse::VPackage::GetDefinitionName(uint32 Index) const
```

Возвращает результат Definitions.GetName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает Definitions.GetName(Index)
```

<a id="sym-1263710"></a>

## Verse::VPackage::GetDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 49 · function

```
VValue Verse::VPackage::GetDefinition(uint32 Index) const
```

AST · строки 49–49

```
49 Возвращает Definitions.GetValue(Index).Follow()
```

<a id="sym-1263711"></a>

## Verse::VPackage::AddDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 50 · function

```
void Verse::VPackage::AddDefinition(FAllocationContext Context,VUniqueString & Path,VValue Definition)
```

Передаёт управление Definitions.AddValue с аргументами Context, Path, Definition. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает Definitions.AddValue(Context, Path, Definition)
```

<a id="sym-1263712"></a>

## Verse::VPackage::LookupDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 51 · function

```
VValue Verse::VPackage::LookupDefinition(FUtf8StringView Path) const
```

Возвращает результат Definitions.Lookup с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Definitions.Lookup(Path)
```

<a id="sym-1263713"></a>

## Verse::VPackage::LookupDefinition

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 53 · function

```
CellType * Verse::VPackage::LookupDefinition(FUtf8StringView Path) const
```

AST · строки 53–53

```
53 Возвращает Definitions.LookupCell<CellType>(Path)
```

<a id="sym-1263714"></a>

## Verse::VPackage::NotifyUsedTupleType

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 55 · prototype

```
AUTORTFM_DISABLE void Verse::VPackage::NotifyUsedTupleType(FAllocationContext Context,VTupleType * TupleType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263715"></a>

## Verse::VPackage::ForEachUsedTupleType

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 57 · prototype

```
void Verse::VPackage::ForEachUsedTupleType(FunctorType && Functor)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261897)

<a id="sym-1263716"></a>

## Verse::VPackage::NotifyUsedImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 59 · prototype

```
AUTORTFM_DISABLE void Verse::VPackage::NotifyUsedImport(FAllocationContext Context,VNamedType * TypeWithImport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263717"></a>

## Verse::VPackage::ForEachUsedImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 61 · prototype

```
void Verse::VPackage::ForEachUsedImport(FunctorType && Functor)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261899)

<a id="sym-1263718"></a>

## Verse::VPackage::GetUPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 63 · prototype

```
UPackage * Verse::VPackage::GetUPackage() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249900)

<a id="sym-1263719"></a>

## Verse::VPackage::GetOrCreateUPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 64 · prototype

```
UPackage * Verse::VPackage::GetOrCreateUPackage(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249901)

<a id="sym-1263720"></a>

## Verse::VPackage::AddRedirect

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 65 · prototype

```
void Verse::VPackage::AddRedirect(FCoreRedirect && Redirect)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249902)

<a id="sym-1263721"></a>

## Verse::VPackage::ApplyRedirects

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 66 · prototype

```
void Verse::VPackage::ApplyRedirects()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249903)

<a id="sym-1263722"></a>

## Verse::VPackage::ResetRedirects

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 67 · prototype

```
void Verse::VPackage::ResetRedirects()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249904)

<a id="sym-1263723"></a>

## Verse::VPackage::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 69 · function

```
AUTORTFM_DISABLE VPackage & Verse::VPackage::New(FAllocationContext Context,VUniqueString & Name,VUniqueString & RootPath,uint32 Capacity)
```

Границы Ctags · строки 69–72

```
71 Возвращает *new (Context.Allocate(FHeap::DestructorAndCensusSpace, sizeof(VPackage))) VPackage(Context, &Name, &RootPath, Capacity)
```

<a id="sym-1263724"></a>

## Verse::VPackage::RecordCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 74 · prototype

```
void Verse::VPackage::RecordCells(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249895)

<a id="sym-1263725"></a>

## Verse::VPackage::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 76 · prototype

```
AUTORTFM_DISABLE void Verse::VPackage::SerializeLayout(FAllocationContext Context,VPackage * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263726"></a>

## Verse::VPackage::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 77 · prototype

```
AUTORTFM_DISABLE void Verse::VPackage::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263727"></a>

## Verse::VPackage::VPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 82 · prototype

```
AUTORTFM_DISABLE Verse::VPackage::VPackage(FAllocationContext Context,VUniqueString * InName,VUniqueString * InRootPath,uint32 Capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263728"></a>

## Verse::VPackage::~VPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackage.h, строка 83 · prototype

```
Verse::VPackage::~VPackage()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249894)

<a id="sym-1263729"></a>

## Verse::FPackageName::GetVersePackageNameForVni

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 22 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageNameForVni(const TCHAR * MountPointName,const TCHAR * CppModuleName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249907)

Комментарий исходника

```
The following methods are being deprecated and should use Verse::Names methods found in VVMNames.h
```

<a id="sym-1263730"></a>

## Verse::FPackageName::GetVersePackageNameForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 23 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageNameForContent(const TCHAR * MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249908)

<a id="sym-1263731"></a>

## Verse::FPackageName::GetVersePackageNameForPublishedContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 24 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageNameForPublishedContent(const TCHAR * MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249909)

<a id="sym-1263732"></a>

## Verse::FPackageName::GetVersePackageNameForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 25 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageNameForAssets(const TCHAR * MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249910)

<a id="sym-1263733"></a>

## Verse::FPackageName::GetVersePackageDirForContent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 26 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageDirForContent(const TCHAR * MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249911)

<a id="sym-1263734"></a>

## Verse::FPackageName::GetVersePackageDirForAssets

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 27 · prototype

```
UE_API FString Verse::FPackageName::GetVersePackageDirForAssets(const TCHAR * MountPointName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249912)

<a id="sym-1263735"></a>

## Verse::FPackageName::GetVersePackageNameFromUPackagePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 30 · prototype

```
UE_API FName Verse::FPackageName::GetVersePackageNameFromUPackagePath(FName UPackagePath,EVersePackageType * OutPackageType=nullptr)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249913)

Комментарий исходника

```
The following methods don't have a Verse::Names version yet
```

<a id="sym-1263736"></a>

## Verse::FPackageName::GetMountPointName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 31 · prototype

```
UE_API FString Verse::FPackageName::GetMountPointName(const TCHAR * VersePackageName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249915)

<a id="sym-1263737"></a>

## Verse::FPackageName::GetCppModuleName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 32 · prototype

```
UE_API FName Verse::FPackageName::GetCppModuleName(const TCHAR * VersePackageName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249916)

<a id="sym-1263738"></a>

## Verse::FPackageName::GetPackageType

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 33 · prototype

```
UE_API EVersePackageType Verse::FPackageName::GetPackageType(const TCHAR * VersePackageName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249918)

<a id="sym-1263739"></a>

## Verse::FPackageName::GetPackageType

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 34 · prototype

```
UE_API EVersePackageType Verse::FPackageName::GetPackageType(const UTF8CHAR * VersePackageName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249919)

<a id="sym-1263740"></a>

## Verse::FPackageName::GetTaskUClassName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 36 · prototype

```
UE_API FString Verse::FPackageName::GetTaskUClassName(const TCHAR * OwnerScopeName,const TCHAR * DecoratedAndMangledFunctionName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249920)

<a id="sym-1263741"></a>

## Verse::FPackageName::GetTaskUClassName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 37 · prototype

```
UE_API FString Verse::FPackageName::GetTaskUClassName(const UObject & OwnerScope,const TCHAR * DecoratedAndMangledFunctionName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249921)

<a id="sym-1263742"></a>

## Verse::FPackageName::PackageRequiresInternalAPI

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageName.h, строка 39 · prototype

```
UE_API bool Verse::FPackageName::PackageRequiresInternalAPI(const char * Name,const EVersePackageScope VerseScope)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249922)

<a id="sym-1263743"></a>

## ToVersePackageType

Source/Runtime/CoreUObject/Public/VerseVM/VVMPackageTypes.h, строка 29 · function

```
TOptional<EVersePackageType> ToVersePackageType(const FStringView String)
```

AST · строки 29–51

```
31 Если (String == TEXT("VNI"))
33   Возвращает {EVersePackageType::VNI}
35 Иначе
35   Если (String == TEXT("Content"))
37     Возвращает {EVersePackageType::Content}
39   Иначе
39     Если (String == TEXT("PublishedContent"))
41       Возвращает {EVersePackageType::PublishedContent}
43     Иначе
43       Если (String == TEXT("Assets"))
45         Возвращает {EVersePackageType::Assets}
47       Иначе
49         Возвращает {}
```

<a id="sym-1263744"></a>

## Verse::MapFromPersistentJson

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 18 · prototype

```
TOptional<TMap<FJsonObject::FStringType,TSharedPtr<FJsonValue>>> Verse::MapFromPersistentJson(const FJsonObject & JsonObject)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249923)

<a id="sym-1263745"></a>

## Verse::ShortNameToFieldName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 21 · function

```
FString Verse::ShortNameToFieldName(TShortName && ShortName)
```

AST · строки 21–24

```
23 Возвращает "x_" + FString{::Forward<TShortName>(ShortName)}
```

<a id="sym-1263746"></a>

## Verse::NameToShortName

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 27 · function

```
TOptional<TArg> Verse::NameToShortName(TArg PropertyName)
```

AST · строки 27–42

```
29 Объявляет — int32 Index;
31 Если (!PropertyName.FindChar('x', Index))
33   Возвращает {}
35 Вызывает PropertyName.RightChopInline(Index + 1)
37 Если (!PropertyName.FindChar('_', Index))
39   Возвращает {}
41 Возвращает PropertyName.RightChop(Index + 1)
```

<a id="sym-1263747"></a>

## Verse::FUpdatedPersistentPairVM::FUpdatedPersistentPairVM

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 92 · function

```
Verse::FUpdatedPersistentPairVM::FUpdatedPersistentPairVM(FString Path,FString RelativePath,const FMapProperty * MapProperty,void * Key,void * Value)
```

AST · строки 92–99

```
93 Инициализирует — : Path(::MoveTemp(Path)) , RelativePath(::MoveTemp(RelativePath)) , MapProperty(MapProperty) , Key(Key) , Value(Value)
98 Пустое тело функции.
```

<a id="sym-1263748"></a>

## Verse::FUpdatedPersistentPairVM::FUpdatedPersistentPairVM

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 101 · function

```
Verse::FUpdatedPersistentPairVM::FUpdatedPersistentPairVM(FString Path,FString RelativePath,VValue Key,VValue Value)
```

AST · строки 101–107

```
102 Инициализирует — : Path(::MoveTemp(Path)) , RelativePath(::MoveTemp(RelativePath)) , Key(Key) , Value(Value)
106 Пустое тело функции.
```

<a id="sym-1263749"></a>

## Verse::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 110 · function

```
bool Verse::operator ==(const FUpdatedPersistentPairVM & Left,const FUpdatedPersistentPairVM & Right)
```

AST · строки 110–117

```
112 Ветка препроцессора — #if WITH_VERSE_BPVM
113   Возвращает Left.Key == Right.Key && FCString::Strcmp(*Left.Path, *Right.Path) == 0
114   Ветка препроцессора — #else
115     Возвращает Left.Key.GetEncodedBits() == Right.Key.GetEncodedBits() && FCString::Strcmp(*Left.Path, *Right.Path) == 0
```

<a id="sym-1263750"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 119 · function

```
uint32 Verse::GetTypeHash(const FUpdatedPersistentPairVM & Arg)
```

Возвращает результат FCrc::StrCrc32 с аргументами *Arg.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает FCrc::StrCrc32(*Arg.Path)
```

<a id="sym-1263751"></a>

## Verse::operator <

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 124 · function

```
bool Verse::operator <(const FUpdatedPersistentPairVM & Left,const FUpdatedPersistentPairVM & Right)
```

AST с фрагментами · строки 124–143

```
126 Фрагмент с неоднозначным синтаксисом — #if WITH_VERSE_BPVM if (Left.Key < Right.Key) #else if (Left.Key.GetEncodedBits() < Right.Key.GetEncodedBits()) #endif { return true; } #if WITH_VERSE_BPVM if (Right.Key < Left.Key) #else if (Right.Key.GetEncodedBits() < Left.Key.GetEncodedBits()) #endif { return false; } return FCString::Strcmp(*Left.Path, *Right.Path) < 0;
```

<a id="sym-1263752"></a>

## Verse::IsExternallyWritable

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 156 · function

```
bool Verse::IsExternallyWritable(EPersistenceExternalAccess Arg)
```

AST · строки 156–159

```
158 Возвращает static_cast<uint8>(Arg) & static_cast<uint8>(EPersistenceExternalAccess::Write)
```

<a id="sym-1263753"></a>

## Verse::IsExternallyReadable

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 161 · function

```
bool Verse::IsExternallyReadable(EPersistenceExternalAccess Arg)
```

AST · строки 161–164

```
163 Возвращает static_cast<uint8>(Arg) & static_cast<uint8>(EPersistenceExternalAccess::Read)
```

<a id="sym-1263754"></a>

## Verse::IVersePersistence::~IVersePersistence

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 169 · prototype

```
Verse::IVersePersistence::~IVersePersistence()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263755"></a>

## Verse::IVersePersistence::GetPersistablePredicate

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 182 · prototype

```
const TPersistablePredicateVM Verse::IVersePersistence::GetPersistablePredicate() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263756"></a>

## Verse::IVersePersistence::SetPersistablePredicate

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 187 · prototype

```
void Verse::IVersePersistence::SetPersistablePredicate(TPersistablePredicateSave)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263757"></a>

## Verse::IVersePersistence::AddPersistentMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 195 · prototype

```
void Verse::IVersePersistence::AddPersistentMap(const FString & Path,const FString & RelativePath,EExternalAccess,const FMapProperty *,UObject * Container)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263758"></a>

## Verse::IVersePersistence::AddPersistentMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 200 · prototype

```
void Verse::IVersePersistence::AddPersistentMap(const FString & Path,const FString & RelativePath,EExternalAccess,const FString & MountPointName,VPersistentMap & Map)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263759"></a>

## Verse::IVersePersistence::UpdatePersistentPairs

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 206 · prototype

```
void Verse::IVersePersistence::UpdatePersistentPairs(const FUpdatedPersistentPairVM *,const FUpdatedPersistentPairVM *)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263760"></a>

## Verse::IVersePersistence::DECLARE_EVENT_FourParams

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 211 · prototype

```
Verse::IVersePersistence::DECLARE_EVENT_FourParams(IVersePersistence,FOnPersistentMapConstructed,const FString & Path,const FString & RelativePath,EExternalAccess,const FString & MountPointName)
```

Явное объявление · строки 211–211

```
Объявляет событие. Аргументы объявления — (IVersePersistence,FOnPersistentMapConstructed,const FString & Path,const FString & RelativePath,EExternalAccess,const FString & MountPointName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1263761"></a>

## Verse::IVersePersistence::OnPersistentMapConstructed

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 212 · prototype

```
FOnPersistentMapConstructed & Verse::IVersePersistence::OnPersistentMapConstructed()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263762"></a>

## Verse::IVersePersistence::DECLARE_EVENT_OneParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 214 · prototype

```
Verse::IVersePersistence::DECLARE_EVENT_OneParam(IVersePersistence,FOnPersistentPairsUpdated,const TArray<FUpdatedPersistentPairSave> &)
```

Явное объявление · строки 214–214

```
Объявляет событие. Аргументы объявления — (IVersePersistence,FOnPersistentPairsUpdated,const TArray<FUpdatedPersistentPairSave> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1263763"></a>

## Verse::IVersePersistence::OnPersistentPairsUpdated

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 215 · prototype

```
FOnPersistentPairsUpdated & Verse::IVersePersistence::OnPersistentPairsUpdated()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263764"></a>

## Verse::IVersePersistence::DECLARE_EVENT

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 217 · prototype

```
Verse::IVersePersistence::DECLARE_EVENT(IVersePersistence,FOnPersistentMapsReleased)
```

Явное объявление · строки 217–217

```
Объявляет событие. Аргументы объявления — (IVersePersistence,FOnPersistentMapsReleased). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1263765"></a>

## Verse::IVersePersistence::OnPersistentMapsReleased

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 218 · prototype

```
FOnPersistentMapsReleased & Verse::IVersePersistence::OnPersistentMapsReleased()
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263766"></a>

## Verse::IVersePersistence::DECLARE_EVENT_OneParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 225 · prototype

```
Verse::IVersePersistence::DECLARE_EVENT_OneParam(IVersePersistence,FOnPersistentMapKeyAdded,void *)
```

Явное объявление · строки 225–225

```
Объявляет событие. Аргументы объявления — (IVersePersistence,FOnPersistentMapKeyAdded,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1263767"></a>

## Verse::IVersePersistence::OnPersistentMapKeyAdded

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 226 · prototype

```
FOnPersistentMapKeyAdded & Verse::IVersePersistence::OnPersistentMapKeyAdded()
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263768"></a>

## Verse::IVersePersistence::DECLARE_EVENT_OneParam

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 233 · prototype

```
Verse::IVersePersistence::DECLARE_EVENT_OneParam(IVersePersistence,FOnPersistentMapKeyRemoved,void *)
```

Явное объявление · строки 233–233

```
Объявляет событие. Аргументы объявления — (IVersePersistence,FOnPersistentMapKeyRemoved,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1263769"></a>

## Verse::IVersePersistence::OnPersistentMapKeyRemoved

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 234 · prototype

```
FOnPersistentMapKeyRemoved & Verse::IVersePersistence::OnPersistentMapKeyRemoved()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263770"></a>

## Verse::IVersePersistence::AddPersistentPair

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 239 · prototype

```
void Verse::IVersePersistence::AddPersistentPair(const FString & Path,const void * Key,const TSharedRef<const FJsonValue> & Value)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263771"></a>

## Verse::IVersePersistence::AddPersistentPair

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 245 · prototype

```
void Verse::IVersePersistence::AddPersistentPair(const FString & Path,const void * Key,const void * Data)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263772"></a>

## Verse::IVersePersistence::AddPersistentPair

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 250 · prototype

```
void Verse::IVersePersistence::AddPersistentPair(const FString & Path,const void * Key,VValue Value)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263773"></a>

## Verse::IVersePersistence::RemovePersistentPairs

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 256 · prototype

```
void Verse::IVersePersistence::RemovePersistentPairs(const void * Key)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263774"></a>

## Verse::IVersePersistence::ResetWeakMaps

Source/Runtime/CoreUObject/Public/VerseVM/VVMPersistence.h, строка 264 · prototype

```
void Verse::IVersePersistence::ResetWeakMaps()
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1263775"></a>

## Verse::VPlaceholder::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 28 · function

```
AUTORTFM_DISABLE VPlaceholder & Verse::VPlaceholder::New(FAllocationContext Context,uint16 SplitDepth)
```

Границы Ctags · строки 28–31

```
30 Возвращает *new (Context.AllocateFastCell(sizeof(VPlaceholder))) VPlaceholder(Context, SplitDepth)
```

<a id="sym-1263776"></a>

## Verse::VPlaceholder::SplitDepth

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 33 · function

```
uint16 Verse::VPlaceholder::SplitDepth() const
```

AST · строки 33–33

```
33 Возвращает Misc2And3
```

<a id="sym-1263777"></a>

## Verse::VPlaceholder::HasSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 34 · function

```
bool Verse::VPlaceholder::HasSuspension() const
```

AST · строки 34–34

```
34 Возвращает Mode() == EMode::HasSuspension
```

<a id="sym-1263778"></a>

## Verse::VPlaceholder::HasValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 35 · function

```
bool Verse::VPlaceholder::HasValue() const
```

AST · строки 35–35

```
35 Возвращает Mode() == EMode::HasValue
```

<a id="sym-1263779"></a>

## Verse::VPlaceholder::HasParent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 36 · function

```
bool Verse::VPlaceholder::HasParent() const
```

AST · строки 36–36

```
36 Возвращает Mode() == EMode::HasParent
```

<a id="sym-1263780"></a>

## Verse::VPlaceholder::GetSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 38 · function

```
VSuspension * Verse::VPlaceholder::GetSuspension() const
```

AST · строки 38–49

```
40 Вызывает checkSlow(HasSuspension())
41 Если (Value.Get().IsUninitialized())
43   Возвращает nullptr
45 Иначе
47   Возвращает &Value.Get().AsCell().StaticCast<VSuspension>()
```

<a id="sym-1263781"></a>

## Verse::VPlaceholder::GetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 51 · function

```
VValue Verse::VPlaceholder::GetValue() const
```

AST · строки 51–55

```
53 Вызывает checkSlow(HasValue())
54 Возвращает Value.Get()
```

<a id="sym-1263782"></a>

## Verse::VPlaceholder::GetParent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 57 · function

```
VPlaceholder * Verse::VPlaceholder::GetParent() const
```

AST · строки 57–61

```
59 Вызывает checkSlow(HasParent())
60 Возвращает &Value.Get().AsPlaceholder()
```

<a id="sym-1263783"></a>

## Verse::VPlaceholder::Unify

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 63 · function

```
void Verse::VPlaceholder::Unify(FAllocationContext Context,FTrail & Trail,VPlaceholder & Other)
```

AST · строки 63–85

```
65 Вызывает checkSlow(HasSuspension() && Other.HasSuspension())
66 Если (this == &Other)
68   Завершает вызов без значения
70 Если (!GetSuspension())
72   Вызывает SetParentTrailed(Context, Trail, Other)
73   Завершает вызов без значения
75 Если (!Other.GetSuspension())
77   Вызывает Other.SetParentTrailed(Context, Trail, *this)
78   Завершает вызов без значения
83 Вызывает GetSuspension()->Last().Next.Set(Context, Other.GetSuspension())
84 Вызывает Other.SetParentTrailed(Context, Trail, *this)
```

<a id="sym-1263784"></a>

## Verse::VPlaceholder::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 87 · function

```
VSuspension * Verse::VPlaceholder::SetValue(FAccessContext Context,VValue InValue)
```

AST · строки 87–94

```
89 Вызывает checkSlow(!InValue.IsPlaceholder())
90 Объявляет — VSuspension* Result = GetSuspension();
91 Записывает в Mode() значение EMode::HasValue
92 Вызывает Value.Set(Context, InValue)
93 Возвращает Result
```

<a id="sym-1263785"></a>

## Verse::VPlaceholder::SetValueTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 96 · function

```
VSuspension * Verse::VPlaceholder::SetValueTrailed(FAllocationContext Context,FTrail & Trail,VValue InValue)
```

AST · строки 96–103

```
98 Вызывает checkSlow(!InValue.IsPlaceholder())
99 Объявляет — VSuspension* Result = GetSuspension();
100 Вызывает SetModeTrailed(Context, Trail, EMode::HasValue)
101 Вызывает Value.SetTrailed(Context, Trail, InValue)
102 Возвращает Result
```

<a id="sym-1263786"></a>

## Verse::VPlaceholder::Follow

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 105 · prototype

```
VValue Verse::VPlaceholder::Follow()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249926)

<a id="sym-1263787"></a>

## Verse::VPlaceholder::EnqueueSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 108 · function

```
void Verse::VPlaceholder::EnqueueSuspension(FAccessContext Context,VSuspension & Suspension)
```

AST · строки 108–116

```
110 Объявляет — VPlaceholder& Root = Follow().GetRootPlaceholder();
111 Если (VSuspension* PreviousSuspension = Root.GetSuspension())
113   Вызывает Suspension.Next.Set(Context, PreviousSuspension)
115 Вызывает Root.Value.Set(Context, Suspension)
```

<a id="sym-1263788"></a>

## Verse::VPlaceholder::SetParent

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 119 · function

```
void Verse::VPlaceholder::SetParent(FAccessContext Context,VPlaceholder & Other)
```

AST · строки 119–123

```
121 Записывает в Mode() значение EMode::HasParent
122 Вызывает Value.Set(Context, VValue::Placeholder(Other))
```

<a id="sym-1263789"></a>

## Verse::VPlaceholder::SetParentTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 125 · function

```
void Verse::VPlaceholder::SetParentTrailed(FAllocationContext Context,FTrail & Trail,VPlaceholder & Other)
```

AST · строки 125–129

```
127 Вызывает SetModeTrailed(Context, Trail, EMode::HasParent)
128 Вызывает Value.SetTrailed(Context, Trail, VValue::Placeholder(Other))
```

<a id="sym-1263790"></a>

## Verse::VPlaceholder::Mode

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 131 · function

```
EMode & Verse::VPlaceholder::Mode() const
```

Границы Ctags · строки 131–131

```
131 Возвращает *BitCast<EMode*>(&Misc3)
```

<a id="sym-1263791"></a>

## Verse::VPlaceholder::SetModeTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 133 · prototype

```
void Verse::VPlaceholder::SetModeTrailed(FAllocationContext Context,FTrail & Trail,EMode InMode)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261900)

<a id="sym-1263792"></a>

## Verse::VPlaceholder::VPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMPlaceholder.h, строка 135 · function

```
AUTORTFM_DISABLE Verse::VPlaceholder::VPlaceholder(FAllocationContext Context,uint16 InputSplitDepth)
```

Границы Ctags · строки 135–142

```
138 Вызывает checkSlow(SplitDepth() == InputSplitDepth)
139 Записывает в Misc2And3 значение InputSplitDepth
140 Записывает в Mode() значение EMode::HasSuspension
141 Вызывает checkSlow(!GetSuspension())
```

<a id="sym-1263793"></a>

## Verse::VProcedure::GetNamedParamsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 79 · function

```
FNamedParam * Verse::VProcedure::GetNamedParamsBegin()
```

AST · строки 79–79

```
79 Возвращает BitCast<FNamedParam*>(BitCast<std::byte*>(this) + GetLayout().NamedParamsOffset)
```

<a id="sym-1263794"></a>

## Verse::VProcedure::GetNamedParamsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 80 · function

```
FNamedParam * Verse::VProcedure::GetNamedParamsEnd()
```

AST · строки 80–80

```
80 Возвращает GetNamedParamsBegin() + NumNamedParameters
```

<a id="sym-1263795"></a>

## Verse::VProcedure::GetConstantsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 82 · function

```
TWriteBarrier<VValue> * Verse::VProcedure::GetConstantsBegin()
```

AST · строки 82–82

```
82 Возвращает BitCast<TWriteBarrier<VValue>*>(BitCast<std::byte*>(this) + GetLayout().ConstantsOffset)
```

<a id="sym-1263796"></a>

## Verse::VProcedure::GetConstantsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 83 · function

```
TWriteBarrier<VValue> * Verse::VProcedure::GetConstantsEnd()
```

AST · строки 83–83

```
83 Возвращает GetConstantsBegin() + NumConstants
```

<a id="sym-1263797"></a>

## Verse::VProcedure::GetPCForOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 85 · function

```
FOp * Verse::VProcedure::GetPCForOffset(uint32 Offset)
```

AST · строки 85–85

```
85 Возвращает BitCast<FOp*>(BitCast<std::byte*>(this) + GetLayout().OpsOffset + Offset)
```

<a id="sym-1263798"></a>

## Verse::VProcedure::GetOpsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 86 · function

```
FOp * Verse::VProcedure::GetOpsBegin()
```

Возвращает результат GetPCForOffset с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает GetPCForOffset(0)
```

<a id="sym-1263799"></a>

## Verse::VProcedure::GetOpsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 87 · function

```
FOp * Verse::VProcedure::GetOpsEnd()
```

Возвращает результат GetPCForOffset с аргументами NumOpBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает GetPCForOffset(NumOpBytes)
```

<a id="sym-1263800"></a>

## Verse::VProcedure::ContainsPC

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 88 · function

```
bool Verse::VProcedure::ContainsPC(FOp * PC)
```

AST · строки 88–91

```
90 Возвращает uintptr_t(BitCast<std::byte*>(PC) - BitCast<std::byte*>(this)) - uintptr_t(GetLayout().OpsOffset) < uintptr_t(NumOpBytes)
```

<a id="sym-1263801"></a>

## Verse::VProcedure::GetOperandsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 93 · function

```
FValueOperand * Verse::VProcedure::GetOperandsBegin()
```

AST · строки 93–93

```
93 Возвращает BitCast<FValueOperand*>(BitCast<std::byte*>(this) + GetLayout().OperandsOffset)
```

<a id="sym-1263802"></a>

## Verse::VProcedure::GetOperandsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 94 · function

```
FValueOperand * Verse::VProcedure::GetOperandsEnd()
```

AST · строки 94–94

```
94 Возвращает GetOperandsBegin() + NumOperands
```

<a id="sym-1263803"></a>

## Verse::VProcedure::GetLabelsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 96 · function

```
FLabelOffset * Verse::VProcedure::GetLabelsBegin()
```

AST · строки 96–96

```
96 Возвращает BitCast<FLabelOffset*>(BitCast<std::byte*>(this) + GetLayout().LabelsOffset)
```

<a id="sym-1263804"></a>

## Verse::VProcedure::GetLabelsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 97 · function

```
FLabelOffset * Verse::VProcedure::GetLabelsEnd()
```

AST · строки 97–97

```
97 Возвращает GetLabelsBegin() + NumLabels
```

<a id="sym-1263805"></a>

## Verse::VProcedure::GetUnwindEdgesBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 99 · function

```
FUnwindEdge * Verse::VProcedure::GetUnwindEdgesBegin()
```

AST · строки 99–99

```
99 Возвращает BitCast<FUnwindEdge*>(BitCast<std::byte*>(this) + GetLayout().UnwindEdgesOffset)
```

<a id="sym-1263806"></a>

## Verse::VProcedure::GetUnwindEdgesEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 100 · function

```
FUnwindEdge * Verse::VProcedure::GetUnwindEdgesEnd()
```

AST · строки 100–100

```
100 Возвращает GetUnwindEdgesBegin() + NumUnwindEdges
```

<a id="sym-1263807"></a>

## Verse::VProcedure::GetOpLocationsBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 102 · function

```
FOpLocation * Verse::VProcedure::GetOpLocationsBegin()
```

AST · строки 102–102

```
102 Возвращает BitCast<FOpLocation*>(BitCast<std::byte*>(this) + GetLayout().OpLocationsOffset)
```

<a id="sym-1263808"></a>

## Verse::VProcedure::GetOpLocationsEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 103 · function

```
FOpLocation * Verse::VProcedure::GetOpLocationsEnd()
```

AST · строки 103–103

```
103 Возвращает GetOpLocationsBegin() + NumOpLocations
```

<a id="sym-1263809"></a>

## Verse::VProcedure::GetRegisterNamesBegin

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 105 · function

```
FRegisterName * Verse::VProcedure::GetRegisterNamesBegin()
```

AST · строки 105–105

```
105 Возвращает BitCast<FRegisterName*>(BitCast<std::byte*>(this) + GetLayout().RegisterNamesOffset)
```

<a id="sym-1263810"></a>

## Verse::VProcedure::GetRegisterNamesEnd

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 106 · function

```
FRegisterName * Verse::VProcedure::GetRegisterNamesEnd()
```

AST · строки 106–106

```
106 Возвращает GetRegisterNamesBegin() + NumRegisterNames
```

<a id="sym-1263811"></a>

## Verse::VProcedure::BytecodeOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 109 · function

```
uint32 Verse::VProcedure::BytecodeOffset(const FOp & Bytecode)
```

Возвращает результат BytecodeOffset с аргументами &Bytecode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает BytecodeOffset(&Bytecode)
```

<a id="sym-1263812"></a>

## Verse::VProcedure::BytecodeOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 114 · function

```
uint32 Verse::VProcedure::BytecodeOffset(const void * Data)
```

AST · строки 114–118

```
116 Вызывает checkSlow(GetOpsBegin() <= Data && Data < GetOpsEnd())
117 Возвращает static_cast<uint32>(BitCast<char*>(Data) - BitCast<char*>(GetOpsBegin()))
```

<a id="sym-1263813"></a>

## Verse::VProcedure::GetLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 120 · function

```
const FLocation * Verse::VProcedure::GetLocation(const FOp & Op)
```

AST · строки 120–123

```
122 Возвращает GetLocation(BytecodeOffset(Op))
```

<a id="sym-1263814"></a>

## Verse::VProcedure::GetLocation

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 125 · function

```
const FLocation * Verse::VProcedure::GetLocation(int32 OpOffset)
```

AST · строки 125–128

```
127 Возвращает Verse::GetLocation(GetOpLocationsBegin(), GetOpLocationsEnd(), OpOffset)
```

<a id="sym-1263815"></a>

## Verse::VProcedure::SetConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 130 · function

```
void Verse::VProcedure::SetConstant(FAllocationContext Context,FConstantIndex ConstantIndex,VValue Value)
```

AST · строки 130–134

```
132 Вызывает checkSlow(ConstantIndex.Index < NumConstants)
133 Вызывает GetConstantsBegin()[ConstantIndex.Index].Set(Context, Value)
```

<a id="sym-1263816"></a>

## Verse::VProcedure::GetConstant

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 136 · function

```
VValue Verse::VProcedure::GetConstant(FConstantIndex ConstantIndex)
```

AST · строки 136–140

```
138 Вызывает checkSlow(ConstantIndex.Index < NumConstants)
139 Возвращает GetConstantsBegin()[ConstantIndex.Index].Get()
```

<a id="sym-1263817"></a>

## Verse::VProcedure::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 142 · function

```
AUTORTFM_DISABLE VProcedure & Verse::VProcedure::NewUninitialized(FAllocationContext Context,uint32 NumNamedParameters,uint32 NumConstants,uint32 NumOpBytes,uint32 NumOperands,uint32 NumLabels,uint32 NumUnwindEdges,uint32 NumOpLocations,uint32 NumRegisterNames)
```

Границы Ctags · строки 142–165

```
153 Объявляет — FLayout Layout = CalcLayout(NumNamedParameters, NumConstants, NumOpBytes, NumOperands, NumLabels, NumUnwindEdges, NumOpLocations, NumRegisterNames);
155 Возвращает *new (Context.Allocate(FHeap::CensusSpace, Layout.TotalSize)) VProcedure( Context, NumNamedParameters, NumConstants, NumOpBytes, NumOperands, NumLabels, NumUnwindEdges, NumOpLocations, NumRegisterNames)
```

<a id="sym-1263818"></a>

## Verse::VProcedure::ConductCensusImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 167 · prototype

```
void Verse::VProcedure::ConductCensusImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249931)

<a id="sym-1263819"></a>

## Verse::VProcedure::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 169 · prototype

```
AUTORTFM_DISABLE void Verse::VProcedure::SerializeLayout(FAllocationContext Context,VProcedure * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263820"></a>

## Verse::VProcedure::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 170 · prototype

```
AUTORTFM_DISABLE void Verse::VProcedure::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263821"></a>

## Verse::VProcedure::SanitizeOpCodes

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 173 · prototype

```
TArray<uint8> Verse::VProcedure::SanitizeOpCodes()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249938)

<a id="sym-1263822"></a>

## Verse::VProcedure::CalcLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 188 · function

```
FLayout Verse::VProcedure::CalcLayout(uint32 NumNamedParameters,uint32 NumConstants,uint32 NumOpBytes,uint32 NumOperands,uint32 NumLabels,uint32 NumUnwindEdges,uint32 NumOpLocations,uint32 NumRegisterNames)
```

AST · строки 188–213

```
198 Объявляет — FStructBuilder StructBuilder;
199 Вызывает StructBuilder.AddMember(offsetof(VProcedure, Trailing), alignof(VProcedure))
201 Объявляет — FLayout Layout;
202 Записывает в Layout.NamedParamsOffset значение StructBuilder.AddMember(sizeof(FNamedParam) * NumNamedParameters, alignof(FNamedParam))
203 Записывает в Layout.ConstantsOffset значение StructBuilder.AddMember(sizeof(TWriteBarrier<VValue>) * NumConstants, alignof(TWriteBarrier<VValue>))
204 Записывает в Layout.OpsOffset значение StructBuilder.AddMember(NumOpBytes, OpAlignment)
205 Записывает в Layout.OperandsOffset значение StructBuilder.AddMember(sizeof(FValueOperand) * NumOperands, alignof(FValueOperand))
206 Записывает в Layout.LabelsOffset значение StructBuilder.AddMember(sizeof(FLabelOffset) * NumLabels, alignof(FLabelOffset))
207 Записывает в Layout.UnwindEdgesOffset значение StructBuilder.AddMember(sizeof(FUnwindEdge) * NumUnwindEdges, alignof(FUnwindEdge))
208 Записывает в Layout.OpLocationsOffset значение StructBuilder.AddMember(sizeof(FOpLocation) * NumOpLocations, alignof(FOpLocation))
209 Записывает в Layout.RegisterNamesOffset значение StructBuilder.AddMember(sizeof(FRegisterName) * NumRegisterNames, alignof(FRegisterName))
210 Записывает в Layout.TotalSize значение StructBuilder.GetSize()
212 Возвращает Layout
```

<a id="sym-1263823"></a>

## Verse::VProcedure::GetLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 215 · function

```
FLayout Verse::VProcedure::GetLayout() const
```

Возвращает результат CalcLayout с аргументами NumNamedParameters, NumConstants, NumOpBytes, NumOperands, NumLabels, NumUnwindEdges, NumOpLocations, NumRegisterNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает CalcLayout(NumNamedParameters, NumConstants, NumOpBytes, NumOperands, NumLabels, NumUnwindEdges, NumOpLocations, NumRegisterNames)
```

<a id="sym-1263824"></a>

## Verse::VProcedure::VProcedure

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 220 · function

```
AUTORTFM_DISABLE Verse::VProcedure::VProcedure(FAllocationContext Context,uint32 InNumNamedParameters,uint32 InNumConstants,uint32 InNumOpBytes,uint32 InNumOperands,uint32 InNumLabels,uint32 InNumUnwindEdges,uint32 InNumOpLocations,uint32 InNumRegisterNames)
```

Границы Ctags · строки 220–268

```
240 Цикл — for (FNamedParam* NamedParam = GetNamedParamsBegin(); NamedParam != GetNamedParamsEnd(); ++NamedParam)
242   Операция — new (NamedParam) FNamedParam{}
244 Цикл — for (TWriteBarrier<VValue>* Constant = GetConstantsBegin(); Constant != GetConstantsEnd(); ++Constant)
246   Операция — new (Constant) TWriteBarrier<VValue>{}
248 Цикл — for (FValueOperand* Operand = GetOperandsBegin(); Operand != GetOperandsEnd(); ++Operand)
250   Операция — new (Operand) FValueOperand{}
252 Цикл — for (FLabelOffset* Label = GetLabelsBegin(); Label != GetLabelsEnd(); ++Label)
254   Операция — new (Label) FLabelOffset{}
256 Цикл — for (FUnwindEdge* UnwindEdge = GetUnwindEdgesBegin(); UnwindEdge != GetUnwindEdgesEnd(); ++UnwindEdge)
258   Операция — new (UnwindEdge) FUnwindEdge{}
260 Цикл — for (FOpLocation* OpLocation = GetOpLocationsBegin(); OpLocation != GetOpLocationsEnd(); ++OpLocation)
262   Операция — new (OpLocation) FOpLocation{}
264 Цикл — for (FRegisterName* RegisterName = GetRegisterNamesBegin(); RegisterName != GetRegisterNamesEnd(); ++RegisterName)
266   Операция — new (RegisterName) FRegisterName{}
```

<a id="sym-1263825"></a>

## Verse::VProcedure::ForEachOpCode

Source/Runtime/CoreUObject/Public/VerseVM/VVMProcedure.h, строка 271 · prototype

```
void Verse::VProcedure::ForEachOpCode(FuncType && Func)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249941)

<a id="sym-1263826"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/CoreUObject/Public/VerseVM/VVMProfilingLibrary.h, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE(FVerseBeginProfilingEventHandler)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FVerseBeginProfilingEventHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1263827"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/VerseVM/VVMProfilingLibrary.h, строка 40 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FVerseEndProfilingEventHandler,const char *,double,const FProfileLocus &)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FVerseEndProfilingEventHandler,const char *,double,const FProfileLocus &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1263828"></a>

## FVerseProfilingDelegates::RaiseBeginProfilingEvent

Source/Runtime/CoreUObject/Public/VerseVM/VVMProfilingLibrary.h, строка 48 · prototype

```
UE_API void FVerseProfilingDelegates::RaiseBeginProfilingEvent()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249942)

<a id="sym-1263829"></a>

## FVerseProfilingDelegates::RaiseEndProfilingEvent

Source/Runtime/CoreUObject/Public/VerseVM/VVMProfilingLibrary.h, строка 49 · prototype

```
UE_API void FVerseProfilingDelegates::RaiseEndProfilingEvent(const char * UserTag,double TimeInMs,const FProfileLocus &)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249943)

<a id="sym-1263830"></a>

## Verse::VProgram::NumPackages

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 24 · function

```
uint32 Verse::VProgram::NumPackages() const
```

Возвращает результат PackageMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает PackageMap.Num()
```

<a id="sym-1263831"></a>

## Verse::VProgram::GetPackageName

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 25 · function

```
const VUniqueString & Verse::VProgram::GetPackageName(uint32 Index) const
```

Возвращает результат PackageMap.GetName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–25

```
25 Возвращает PackageMap.GetName(Index)
```

<a id="sym-1263832"></a>

## Verse::VProgram::GetPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 26 · function

```
VPackage & Verse::VProgram::GetPackage(uint32 Index) const
```

Границы Ctags · строки 26–26

```
26 Возвращает PackageMap.GetCell<VPackage>(Index)
```

<a id="sym-1263833"></a>

## Verse::VProgram::AddPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 27 · prototype

```
AUTORTFM_DISABLE void Verse::VProgram::AddPackage(FAllocationContext Context,VUniqueString & Name,VPackage & Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263834"></a>

## Verse::VProgram::RemovePackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 28 · prototype

```
void Verse::VProgram::RemovePackage(FAccessContext,FUtf8StringView VersePackageName)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249948)

<a id="sym-1263835"></a>

## Verse::VProgram::LookupPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 29 · function

```
VPackage * Verse::VProgram::LookupPackage(FUtf8StringView VersePackageName) const
```

AST · строки 29–29

```
29 Возвращает PackageMap.LookupCell<VPackage>(VersePackageName)
```

<a id="sym-1263836"></a>

## Verse::VProgram::LookupPackageByFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 30 · function

```
VPackage * Verse::VProgram::LookupPackageByFName(FName VersePackageName) const
```

AST · строки 30–30

```
30 Возвращает PackageMap.LookupCellByFName<VPackage>(VersePackageName)
```

<a id="sym-1263837"></a>

## Verse::VProgram::AddTupleType

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 33 · prototype

```
AUTORTFM_DISABLE void Verse::VProgram::AddTupleType(FAllocationContext Context,VUniqueString & MangledName,VTupleType & TupleType)
```

Комментарий исходника

```
Will overwrite existing entry if exists
```

<a id="sym-1263838"></a>

## Verse::VProgram::LookupTupleType

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 34 · prototype

```
VTupleType * Verse::VProgram::LookupTupleType(FAccessContext Context,VUniqueString & MangledName) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249951)

<a id="sym-1263839"></a>

## Verse::VProgram::AddImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 37 · prototype

```
AUTORTFM_DISABLE void Verse::VProgram::AddImport(FAllocationContext Context,VNamedType & TypeWithImport)
```

Комментарий исходника

```
Will overwrite existing entry if exists
```

<a id="sym-1263840"></a>

## Verse::VProgram::LookupImport

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 38 · prototype

```
VNamedType * Verse::VProgram::LookupImport(FAllocationContext Context,UField * ImportedType) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249955)

<a id="sym-1263841"></a>

## Verse::VProgram::LookupShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 39 · prototype

```
VShape * Verse::VProgram::LookupShape(FAllocationContext Context,UField * ImportedType) const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249956)

<a id="sym-1263842"></a>

## Verse::VProgram::LookupPackage

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 40 · prototype

```
VPackage * Verse::VProgram::LookupPackage(FAllocationContext Context,UPackage * Package)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249957)

<a id="sym-1263843"></a>

## Verse::VProgram::GetIntrinsics

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 42 · function

```
VIntrinsics & Verse::VProgram::GetIntrinsics() const
```

Границы Ctags · строки 42–42

```
42 Возвращает *Intrinsics.Get()
```

<a id="sym-1263844"></a>

## Verse::VProgram::AddIntrinsics

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 43 · function

```
void Verse::VProgram::AddIntrinsics(FAllocationContext Context,VIntrinsics & InIntrinsics)
```

Передаёт управление Intrinsics.Set с аргументами Context, InIntrinsics. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает Intrinsics.Set(Context, InIntrinsics)
```

<a id="sym-1263845"></a>

## Verse::VProgram::GetUpdatePersistentWeakMapPlayer

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 45 · function

```
VFunction & Verse::VProgram::GetUpdatePersistentWeakMapPlayer() const
```

Границы Ctags · строки 45–45

```
45 Возвращает *UpdatePersistentWeakMapPlayer.Get()
```

<a id="sym-1263846"></a>

## Verse::VProgram::AddUpdatePersistentWeakMapPlayer

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 46 · function

```
void Verse::VProgram::AddUpdatePersistentWeakMapPlayer(FAllocationContext Context,VFunction & InUpdatePersistentWeakMapPlayer)
```

Передаёт управление UpdatePersistentWeakMapPlayer.Set с аргументами Context, InUpdatePersistentWeakMapPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает UpdatePersistentWeakMapPlayer.Set(Context, InUpdatePersistentWeakMapPlayer)
```

<a id="sym-1263847"></a>

## Verse::VProgram::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 48 · prototype

```
void Verse::VProgram::Reset(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249953)

<a id="sym-1263848"></a>

## Verse::VProgram::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 50 · function

```
AUTORTFM_DISABLE VProgram & Verse::VProgram::New(FAllocationContext Context,uint32 Capacity)
```

Границы Ctags · строки 50–53

```
52 Возвращает *new (Context.Allocate(FHeap::DestructorSpace, sizeof(VProgram))) VProgram(Context, Capacity)
```

<a id="sym-1263849"></a>

## Verse::VProgram::VProgram

Source/Runtime/CoreUObject/Public/VerseVM/VVMProgram.h, строка 56 · function

```
AUTORTFM_DISABLE Verse::VProgram::VProgram(FAllocationContext Context,uint32 Capacity)
```

Границы Ctags · строки 56–60

```
59 Пустое тело функции.
```

<a id="sym-1263850"></a>

## Verse::BitCeil

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 27 · function

```
size_t Verse::BitCeil(size_t X)
```

AST · строки 27–35

```
29 Объявляет — size_t Pow2 = 1;
30 Цикл с условием — while (Pow2 < X)
32   Обновляет Pow2 операцией *= с 2
34 Возвращает Pow2
```

<a id="sym-1263851"></a>

## Verse::TPtrVariant::TPtrVariant

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 48 · function

```
Verse::TPtrVariant::TPtrVariant(T InT)
```

AST · строки 48–54

```
50 Объявляет — uintptr_t IncomingPtr = BitCast<uintptr_t>(InT);
51 Объявляет — uintptr_t TTag = TagOf<T, Ts...>::Value;
52 Вызывает checkSlow(!(IncomingPtr & Mask))
53 Записывает в Ptr значение IncomingPtr | TTag
```

<a id="sym-1263852"></a>

## Verse::TPtrVariant::Is

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 57 · function

```
bool Verse::TPtrVariant::Is()
```

AST · строки 57–61

```
59 Операция — static_assert((std::is_same_v<T, Ts> || ...));
60 Возвращает (Ptr & Mask) == TagOf<T, Ts...>::Value
```

<a id="sym-1263853"></a>

## Verse::TPtrVariant::As

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 64 · function

```
T Verse::TPtrVariant::As()
```

AST · строки 64–69

```
66 Операция — static_assert((std::is_same_v<T, Ts> || ...));
67 Вызывает checkSlow(Is<T>())
68 Возвращает BitCast<T>(Ptr & ~Mask)
```

<a id="sym-1263854"></a>

## Verse::TPtrVariant::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 71 · function

```
bool Verse::TPtrVariant::operator ==(TPtrVariant Other) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда Other.Ptr.

AST · строки 71–74

```
73 Возвращает Ptr == Other.Ptr
```

<a id="sym-1263855"></a>

## Verse::TPtrVariant::RawPtr

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 76 · function

```
uintptr_t Verse::TPtrVariant::RawPtr() const
```

AST · строки 76–76

```
76 Возвращает Ptr
```

<a id="sym-1263856"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMPtrVariant.h, строка 83 · function

```
uint32 Verse::GetTypeHash(TPtrVariant<Ts...> Ptr)
```

AST · строки 83–86

```
85 Возвращает PointerHash(BitCast<void*>(Ptr.RawPtr()))
```

<a id="sym-1263857"></a>

## Verse::VRational::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 27 · prototype

```
AUTORTFM_DISABLE VRational & Verse::VRational::Add(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263858"></a>

## Verse::VRational::Sub

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 28 · prototype

```
AUTORTFM_DISABLE VRational & Verse::VRational::Sub(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263859"></a>

## Verse::VRational::Mul

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 29 · prototype

```
AUTORTFM_DISABLE VRational & Verse::VRational::Mul(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263860"></a>

## Verse::VRational::Div

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 30 · prototype

```
AUTORTFM_DISABLE VRational & Verse::VRational::Div(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263861"></a>

## Verse::VRational::Neg

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 31 · prototype

```
AUTORTFM_DISABLE VRational & Verse::VRational::Neg(FAllocationContext Context,VRational & N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263862"></a>

## Verse::VRational::Eq

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 32 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Eq(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222](symbols-1250.md#sym-1249976)

<a id="sym-1263863"></a>

## Verse::VRational::Eq

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 33 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Eq(FAllocationContext Context,VRational & Lhs,VInt Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222](symbols-1250.md#sym-1249976)

<a id="sym-1263864"></a>

## Verse::VRational::Gt

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 34 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Gt(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263865"></a>

## Verse::VRational::Lt

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 35 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Lt(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263866"></a>

## Verse::VRational::Gte

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 36 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Gte(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263867"></a>

## Verse::VRational::Lte

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 37 · prototype

```
AUTORTFM_DISABLE bool Verse::VRational::Lte(FAllocationContext Context,VRational & Lhs,VRational & Rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263868"></a>

## Verse::VRational::Floor

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 39 · prototype

```
AUTORTFM_DISABLE VInt Verse::VRational::Floor(FAllocationContext Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263869"></a>

## Verse::VRational::Ceil

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 40 · prototype

```
AUTORTFM_DISABLE VInt Verse::VRational::Ceil(FAllocationContext Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263870"></a>

## Verse::VRational::IsZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 42 · function

```
bool Verse::VRational::IsZero() const
```

AST · строки 42–42

```
42 Возвращает Numerator.Get().IsZero()
```

<a id="sym-1263871"></a>

## Verse::VRational::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 44 · function

```
AUTORTFM_DISABLE VRational & Verse::VRational::New(FAllocationContext Context,VInt InNumerator,VInt InDenominator)
```

Границы Ctags · строки 44–47

```
46 Возвращает *new (Context.AllocateFastCell(sizeof(VRational))) VRational(Context, InNumerator, InDenominator)
```

<a id="sym-1263872"></a>

## Verse::VRational::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 49 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VRational::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263873"></a>

## Verse::VRational::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 51 · prototype

```
uint32 Verse::VRational::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1250.md#sym-1249977)

<a id="sym-1263874"></a>

## Verse::VRational::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 53 · prototype

```
AUTORTFM_DISABLE void Verse::VRational::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263875"></a>

## Verse::VRational::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 55 · prototype

```
AUTORTFM_DISABLE void Verse::VRational::SerializeLayout(FAllocationContext Context,VRational * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263876"></a>

## Verse::VRational::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 56 · prototype

```
AUTORTFM_DISABLE void Verse::VRational::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263877"></a>

## Verse::VRational::VRational

Source/Runtime/CoreUObject/Public/VerseVM/VVMRational.h, строка 59 · prototype

```
AUTORTFM_DISABLE Verse::VRational::VRational(FAllocationContext Context,VInt InNumerator,VInt InDenominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263878"></a>

## Verse::FRefAwaiterHeader::FRefAwaiterHeader

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 20 · prototype

```
Verse::FRefAwaiterHeader::FRefAwaiterHeader()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263879"></a>

## Verse::FRefAwaiterHeader::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 27 · prototype

```
void Verse::FRefAwaiterHeader::ForEach(const TSet<FRefAwaiter> &,UnaryFunction) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261903)

Комментарий исходника

```
Non-reentrant
```

<a id="sym-1263880"></a>

## Verse::FRefAwaiterHeader::AnyOf

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 31 · prototype

```
bool Verse::FRefAwaiterHeader::AnyOf(const TSet<FRefAwaiter> &,UnaryFunction) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261904)

Комментарий исходника

```
Reentrant
```

<a id="sym-1263881"></a>

## Verse::FRefAwaiter::FRefAwaiter

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 36 · prototype

```
Verse::FRefAwaiter::FRefAwaiter(FAccessContext Context,VTask & Task,const FOp & AwaitPC)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261905)

<a id="sym-1263882"></a>

## Verse::FRefAwaiter::Attach

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 45 · function

```
void Verse::FRefAwaiter::Attach(TSet<FRefAwaiter> & Set,FRefAwaiterHeader & Header,FSetElementId ThisElementId)
```

AST · строки 45–51

```
47 Записывает в Prev значение Header.Prev
48 Записывает в Get(Set, Header, Prev).Next значение ThisElementId
49 Записывает в Next значение {}
50 Записывает в Get(Set, Header, Next).Prev значение ThisElementId
```

<a id="sym-1263883"></a>

## Verse::FRefAwaiter::Detach

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 53 · function

```
void Verse::FRefAwaiter::Detach(TSet<FRefAwaiter> & Set,FRefAwaiterHeader & Header)
```

AST · строки 53–57

```
55 Записывает в Get(Set, Header, Prev).Next значение Next
56 Записывает в Get(Set, Header, Next).Prev значение Prev
```

<a id="sym-1263884"></a>

## Verse::FRefAwaiter::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 60 · function

```
FRefAwaiterHeader & Verse::FRefAwaiter::Get(TSet<FRefAwaiter> & Set,FRefAwaiterHeader & Header,FSetElementId ElementId)
```

Границы Ctags · строки 60–67

```
62 Если (ElementId.IsValidId())
64   Возвращает Set[ElementId]
66 Возвращает Header
```

<a id="sym-1263885"></a>

## Verse::VRefRareData::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 75 · function

```
AUTORTFM_DISABLE VRefRareData & Verse::VRefRareData::New(FAllocationContext Context,VValue Domain)
```

Границы Ctags · строки 75–78

```
77 Возвращает *new (Context.Allocate(FHeap::DestructorSpace, sizeof(VRefRareData))) VRefRareData{Context, Domain}
```

<a id="sym-1263886"></a>

## Verse::VRefRareData::GetDomain

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 80 · function

```
VValue Verse::VRefRareData::GetDomain() const
```

Возвращает результат Domain.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Domain.Get()
```

<a id="sym-1263887"></a>

## Verse::VRefRareData::GetLiveTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 85 · prototype

```
VTask * Verse::VRefRareData::GetLiveTask() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249982)

<a id="sym-1263888"></a>

## Verse::VRefRareData::SetLiveTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 87 · prototype

```
void Verse::VRefRareData::SetLiveTask(FAllocationContext,VTask *)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249981)

<a id="sym-1263889"></a>

## Verse::VRefRareData::AddAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 89 · prototype

```
void Verse::VRefRareData::AddAwaitTask(FAccessContext,VTask &)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249983)

<a id="sym-1263890"></a>

## Verse::VRefRareData::ForEachAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 92 · prototype

```
void Verse::VRefRareData::ForEachAwaitTask(UnaryFunction) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261908)

<a id="sym-1263891"></a>

## Verse::VRefRareData::AnyAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 95 · prototype

```
bool Verse::VRefRareData::AnyAwaitTask(UnaryFunction) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261910)

<a id="sym-1263892"></a>

## Verse::VRefRareData::GetAllocatedSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 97 · function

```
size_t Verse::VRefRareData::GetAllocatedSize() const
```

Возвращает результат AwaiterBuffer.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает AwaiterBuffer.GetAllocatedSize()
```

<a id="sym-1263893"></a>

## Verse::VRefRareData::VRefRareData

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 103 · function

```
AUTORTFM_DISABLE Verse::VRefRareData::VRefRareData(FAllocationContext Context,VValue Domain)
```

Границы Ctags · строки 103–108

```
107 Вызывает FHeap::ReportAllocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1263894"></a>

## Verse::VRefRareData::VRefRareData

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 110 · prototype

```
Verse::VRefRareData::VRefRareData(const VRefRareData &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263895"></a>

## Verse::VRefRareData::VRefRareData

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 112 · prototype

```
Verse::VRefRareData::VRefRareData(VRefRareData &&)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1263896"></a>

## Verse::VRefRareData::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 114 · prototype

```
VRefRareData & Verse::VRefRareData::operator =(const VRefRareData &)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1263897"></a>

## Verse::VRefRareData::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 116 · prototype

```
VRefRareData & Verse::VRefRareData::operator =(VRefRareData &&)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1263898"></a>

## Verse::VRefRareData::~VRefRareData

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 118 · function

```
Verse::VRefRareData::~VRefRareData()
```

AST · строки 118–121

```
120 Вызывает FHeap::ReportDeallocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1263899"></a>

## Verse::VRefRareData::ContainsAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 123 · prototype

```
bool Verse::VRefRareData::ContainsAwaitTask(const VTask &,const FOp &)
```

[Разбор связанной реализации](symbols-1250.md#sym-1249984)

<a id="sym-1263900"></a>

## Verse::VRef::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 136 · function

```
AUTORTFM_DISABLE VRef & Verse::VRef::New(FAllocationContext Context,VValue Domain={})
```

Границы Ctags · строки 136–139

```
138 Возвращает *new (Context.AllocateFastCell(sizeof(VRef))) VRef(Context, Domain)
```

<a id="sym-1263901"></a>

## Verse::VRef::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 141 · function

```
VValue Verse::VRef::Get(FAllocationContext Context)
```

Возвращает результат Value.Get с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Value.Get(Context)
```

<a id="sym-1263902"></a>

## Verse::VRef::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 146 · prototype

```
void Verse::VRef::Set(FAllocationContext Context,VValue NewValue)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261912)

<a id="sym-1263903"></a>

## Verse::VRef::SetNonTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 148 · function

```
void Verse::VRef::SetNonTransactionally(FAccessContext Context,VValue NewValue)
```

Возвращает результат Value.Set с аргументами Context, NewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Value.Set(Context, NewValue)
```

<a id="sym-1263904"></a>

## Verse::VRef::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 153 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263905"></a>

## Verse::VRef::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 154 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VRef::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263906"></a>

## Verse::VRef::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 155 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::SerializeLayout(FAllocationContext Context,VRef * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263907"></a>

## Verse::VRef::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 156 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263908"></a>

## Verse::VRef::GetDomain

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 159 · function

```
VValue Verse::VRef::GetDomain() const
```

AST · строки 159–162

```
161 Возвращает RareData ? RareData->GetDomain() : VValue{}
```

<a id="sym-1263909"></a>

## Verse::VRef::GetLiveTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 164 · prototype

```
VTask * Verse::VRef::GetLiveTask() const
```

[Разбор связанной реализации](symbols-1250.md#sym-1249993)

<a id="sym-1263910"></a>

## Verse::VRef::SetLiveTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 166 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::SetLiveTask(FAllocationContext,VTask *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263911"></a>

## Verse::VRef::AddAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 168 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::AddAwaitTask(FAllocationContext,VTask &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263912"></a>

## Verse::VRef::ForEachAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 171 · function

```
void Verse::VRef::ForEachAwaitTask(UnaryFunction F) const
```

AST · строки 171–177

```
173 Если (RareData)
175   Вызывает RareData->ForEachAwaitTask(F)
```

<a id="sym-1263913"></a>

## Verse::VRef::AnyAwaitTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 180 · function

```
bool Verse::VRef::AnyAwaitTask(UnaryFunction F) const
```

AST · строки 180–183

```
182 Возвращает RareData && RareData->AnyAwaitTask(F)
```

<a id="sym-1263914"></a>

## Verse::VRef::VisitMembersImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 185 · prototype

```
AUTORTFM_DISABLE void Verse::VRef::VisitMembersImpl(FAllocationContext,FDebuggerVisitor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263915"></a>

## Verse::VRef::VRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 191 · function

```
Verse::VRef::VRef(FAllocationContext Context,VValue Domain)
```

AST · строки 191–197

```
192 Инициализирует — : VHeapValue{Context, &GlobalTrivialEmergentType.Get(Context)} // TODO: Figure out what split depth meets here. , Value{0} , RareData{Context, Domain ? &VRefRareData::New(Context, Domain) : nullptr}
196 Пустое тело функции.
```

<a id="sym-1263916"></a>

## Verse::UnwrapTransparentRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 213 · function

```
VValue Verse::UnwrapTransparentRef(FAllocationContext Context,VValue Value,VTask * Task,SetType Set)
```

AST · строки 213–233

```
215 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
217 Если (VRef* TransparentRef = Value.ExtractTransparentRef())
219   Если (Task && Task->AwaitPC)
221     Вызывает TransparentRef->AddAwaitTask(Context, *Task)
223   Возвращает TransparentRef->Get(Context)
225 Если (Task && Task->AwaitPC)
227   Объявляет — VRef& NewRef = VRef::New(Context, {});
228   Вызывает NewRef.SetNonTransactionally(Context, Value)
229   Вызывает NewRef.AddAwaitTask(Context, *Task)
230   Вызывает Set(VValue::TransparentRef(NewRef))
232 Возвращает Value
```

<a id="sym-1263917"></a>

## Verse::VBatchedRefs::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 240 · function

```
VBatchedRefs & Verse::VBatchedRefs::New(FAllocationContext Context)
```

Границы Ctags · строки 240–243

```
242 Возвращает *new (Context.AllocateFastCell(sizeof(VBatchedRefs))) VBatchedRefs(Context)
```

<a id="sym-1263918"></a>

## Verse::VBatchedRefs::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 245 · function

```
void Verse::VBatchedRefs::Add(FAllocationContext Context,VRef & BatchedRef)
```

AST · строки 245–249

```
247 Вызывает V_DIE_IF(BatchNestingDepth == 0)
248 Вызывает BatchedRefs->AddValueTransactionally(Context, BatchedRef)
```

<a id="sym-1263919"></a>

## Verse::VBatchedRefs::BeginBatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 251 · function

```
void Verse::VBatchedRefs::BeginBatch()
```

Передаёт управление AutoRTFM::Assign с аргументами BatchNestingDepth, BatchNestingDepth + 1. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает AutoRTFM::Assign(BatchNestingDepth, BatchNestingDepth + 1)
```

<a id="sym-1263920"></a>

## Verse::VBatchedRefs::EndBatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 256 · function

```
void Verse::VBatchedRefs::EndBatch()
```

AST · строки 256–260

```
258 Вызывает V_DIE_IF(BatchNestingDepth == 0)
259 Вызывает AutoRTFM::Assign(BatchNestingDepth, BatchNestingDepth - 1)
```

<a id="sym-1263921"></a>

## Verse::VBatchedRefs::Batched

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 262 · function

```
bool Verse::VBatchedRefs::Batched()
```

Результат определяет оператор != для левого операнда BatchNestingDepth и правого операнда 0.

AST · строки 262–265

```
264 Возвращает BatchNestingDepth != 0
```

<a id="sym-1263922"></a>

## Verse::VBatchedRefs::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 268 · function

```
void Verse::VBatchedRefs::ForEach(UnaryFunction F) const
```

AST · строки 268–274

```
270 Перебор — for (VValue RefValue : *BatchedRefs)
272   Вызывает F(RefValue.StaticCast<VRef>())
```

<a id="sym-1263923"></a>

## Verse::VBatchedRefs::AnyOf

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 277 · function

```
bool Verse::VBatchedRefs::AnyOf(UnaryFunction F) const
```

AST · строки 277–287

```
279 Перебор — for (VValue RefValue : *BatchedRefs)
281   Если (F(RefValue.StaticCast<VRef>()))
283     Возвращает true
286 Возвращает false
```

<a id="sym-1263924"></a>

## Verse::VBatchedRefs::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 289 · function

```
void Verse::VBatchedRefs::Reset(FAllocationContext Context)
```

Передаёт управление BatchedRefs->ResetTransactionally с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает BatchedRefs->ResetTransactionally(Context)
```

<a id="sym-1263925"></a>

## Verse::VBatchedRefs::VBatchedRefs

Source/Runtime/CoreUObject/Public/VerseVM/VVMRef.h, строка 295 · function

```
Verse::VBatchedRefs::VBatchedRefs(FAllocationContext Context)
```

AST · строки 295–299

```
296 Инициализирует — : VHeapValue{Context, &GlobalTrivialEmergentType.Get(Context)} , BatchedRefs{Context, VMutableArray::New(Context)}
298 Пустое тело функции.
```

<a id="sym-1263926"></a>

## Verse::FRegisterName::FRegisterName

Source/Runtime/CoreUObject/Public/VerseVM/VVMRegisterName.h, строка 20 · prototype

```
Verse::FRegisterName::FRegisterName()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263927"></a>

## Verse::FRegisterName::FRegisterName

Source/Runtime/CoreUObject/Public/VerseVM/VVMRegisterName.h, строка 22 · function

```
Verse::FRegisterName::FRegisterName(FAccessContext InContext,FRegisterIndex InIndex,VUniqueString & InName)
```

AST · строки 22–26

```
23 Инициализирует — : Index(InIndex) , Name(InContext, InName)
25 Пустое тело функции.
```

<a id="sym-1263928"></a>

## Verse::operator <

Source/Runtime/CoreUObject/Public/VerseVM/VVMRegisterName.h, строка 28 · function

```
bool Verse::operator <(const FRegisterName & Left,const FRegisterName & Right)
```

AST · строки 28–48

```
30 Если (Left.Index < Right.Index)
32   Возвращает true
34 Если (Right.Index < Left.Index)
36   Возвращает false
38 Если (Left.LiveRange < Right.LiveRange)
40   Возвращает true
42 Если (Right.LiveRange < Left.LiveRange)
44   Возвращает false
47 Возвращает Left.Name.Get() < Right.Name.Get()
```

<a id="sym-1263929"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMRegisterName.h, строка 51 · function

```
void Verse::Visit(TVisitor & Visitor,FRegisterName & Value)
```

AST · строки 51–56

```
53 Вызывает Visitor.Visit(Value.Index, TEXT("Index"))
54 Вызывает Visitor.Visit(Value.Name, TEXT("Name"))
55 Вызывает Visitor.Visit(Value.LiveRange, TEXT("LiveRange"))
```

<a id="sym-1263930"></a>

## Verse::VRestValue::VRestValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 29 · prototype

```
Verse::VRestValue::VRestValue(const VRestValue &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263931"></a>

## Verse::VRestValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 30 · prototype

```
VRestValue & Verse::VRestValue::operator =(const VRestValue &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1263932"></a>

## Verse::VRestValue::VRestValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 32 · function

```
Verse::VRestValue::VRestValue(uint16 SplitDepth)
```

Передаёт управление Reset с аргументами SplitDepth. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Reset(SplitDepth)
```

<a id="sym-1263933"></a>

## Verse::VRestValue::VRestValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 37 · function

```
Verse::VRestValue::VRestValue(FAccessContext Context,VValue Value)
```

AST · строки 37–40

```
38 Инициализирует — : Value(Context, Value)
39 Пустое тело функции.
```

<a id="sym-1263934"></a>

## Verse::VRestValue::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 42 · function

```
void Verse::VRestValue::Reset(uint16 SplitDepth)
```

AST · строки 42–45

```
44 Вызывает SetNonCellNorPlaceholder(VValue::Root(SplitDepth))
```

<a id="sym-1263935"></a>

## Verse::VRestValue::ResetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 47 · function

```
void Verse::VRestValue::ResetTransactionally(uint16 SplitDepth)
```

AST · строки 47–50

```
49 Вызывает SetNonCellNorPlaceholderTransactionally(VValue::Root(SplitDepth))
```

<a id="sym-1263936"></a>

## Verse::VRestValue::ResetTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 52 · function

```
void Verse::VRestValue::ResetTrailed(FAllocationContext Context,FTrail & Trail,uint16 SplitDepth)
```

AST · строки 52–55

```
54 Вызывает SetNonCellNorPlaceholderTrailed(Context, Trail, VValue::Root(SplitDepth))
```

<a id="sym-1263937"></a>

## Verse::VRestValue::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 58 · function

```
AUTORTFM_DISABLE void Verse::VRestValue::Set(FAccessContext Context,VValue NewValue)
```

AST · строки 58–68

```
60 Если (WriteMode == EWriteMode::Transactional)
62   Вызывает SetTransactionally(Context, NewValue)
64 Иначе
66   Вызывает Set(Context, NewValue)
```

<a id="sym-1263938"></a>

## Verse::VRestValue::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 70 · function

```
void Verse::VRestValue::Set(FAccessContext Context,VValue NewValue)
```

AST · строки 70–74

```
72 Вызывает checkSlow(!NewValue.IsRoot())
73 Вызывает Value.Set(Context, NewValue)
```

<a id="sym-1263939"></a>

## Verse::VRestValue::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 76 · prototype

```
void Verse::VRestValue::SetTransactionally(FAccessContext,VValue)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261901)

<a id="sym-1263940"></a>

## Verse::VRestValue::SetTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 78 · prototype

```
void Verse::VRestValue::SetTrailed(FAllocationContext,FTrail &,VValue)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261902)

<a id="sym-1263941"></a>

## Verse::VRestValue::SetNonCellNorPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 80 · function

```
void Verse::VRestValue::SetNonCellNorPlaceholder(VValue NewValue)
```

Передаёт управление Value.SetNonCellNorPlaceholder с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Value.SetNonCellNorPlaceholder(NewValue)
```

<a id="sym-1263942"></a>

## Verse::VRestValue::SetNonCellNorPlaceholderTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 85 · function

```
void Verse::VRestValue::SetNonCellNorPlaceholderTransactionally(VValue NewValue)
```

Передаёт управление Value.SetNonCellNorPlaceholderTransactionally с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Value.SetNonCellNorPlaceholderTransactionally(NewValue)
```

<a id="sym-1263943"></a>

## Verse::VRestValue::SetNonCellNorPlaceholderTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 90 · function

```
void Verse::VRestValue::SetNonCellNorPlaceholderTrailed(FAllocationContext Context,FTrail & Trail,VValue NewValue)
```

Передаёт управление Value.SetNonCellNorPlaceholderTrailed с аргументами Context, Trail, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Value.SetNonCellNorPlaceholderTrailed(Context, Trail, NewValue)
```

<a id="sym-1263944"></a>

## Verse::VRestValue::IsRoot

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 95 · function

```
bool Verse::VRestValue::IsRoot() const
```

AST · строки 95–98

```
97 Возвращает Value.Get().IsRoot()
```

<a id="sym-1263945"></a>

## Verse::VRestValue::CanDefQuickly

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 100 · function

```
bool Verse::VRestValue::CanDefQuickly() const
```

Возвращает результат IsRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает IsRoot()
```

<a id="sym-1263946"></a>

## Verse::VRestValue::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 105 · prototype

```
VValue Verse::VRestValue::Get(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263947"></a>

## Verse::VRestValue::GetRaw

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 107 · function

```
VValue Verse::VRestValue::GetRaw()
```

Возвращает результат Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Value.Get()
```

<a id="sym-1263948"></a>

## Verse::VRestValue::GetSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 112 · prototype

```
AUTORTFM_DISABLE VValue Verse::VRestValue::GetSlow(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 28](symbols-1262.md#sym-1261972)

<a id="sym-1263949"></a>

## Verse::VRestValue::GetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 114 · prototype

```
VValue Verse::VRestValue::GetTransactionally(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263950"></a>

## Verse::VRestValue::GetSlowTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 116 · prototype

```
AUTORTFM_DISABLE VValue Verse::VRestValue::GetSlowTransactionally(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1262.md#sym-1261973)

<a id="sym-1263951"></a>

## Verse::VRestValue::IsUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 118 · function

```
bool Verse::VRestValue::IsUninitialized() const
```

AST · строки 118–121

```
120 Возвращает Value.Get().IsUninitialized()
```

<a id="sym-1263952"></a>

## Verse::VRestValue::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 123 · prototype

```
bool Verse::VRestValue::operator ==(const VRestValue & Other) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261974)

<a id="sym-1263953"></a>

## Verse::VRestValue::AppendToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 125 · prototype

```
AUTORTFM_DISABLE void Verse::VRestValue::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263954"></a>

## Verse::VRestValue::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 126 · prototype

```
FUtf8String Verse::VRestValue::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth=0) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250247)

<a id="sym-1263955"></a>

## Verse::VRestValue::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 127 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VRestValue::ToJSON(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth=0,FJsonObject * Defs=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1263956"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 130 · function

```
void Verse::Visit(TVisitor & Visitor,VRestValue & InValue)
```

AST · строки 130–133

```
132 Вызывает Visitor.Visit(InValue.Value, TEXT(""))
```

<a id="sym-1263957"></a>

## Verse::VRestValue::VRestValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 138 · prototype

```
Verse::VRestValue::VRestValue()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263958"></a>

## FReferenceCollector::AddReferencedVerseValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMRestValue.h, строка 151 · function

```
void FReferenceCollector::AddReferencedVerseValue(Verse::VRestValue & InValue,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

Передаёт управление AddReferencedVerseValue с аргументами InValue.Value, ReferencingObject, ReferencingProperty. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает AddReferencedVerseValue(InValue.Value, ReferencingObject, ReferencingProperty)
```

<a id="sym-1263959"></a>

## Verse::VReturnSlot::VReturnSlot

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 24 · function

```
Verse::VReturnSlot::VReturnSlot(FAllocationContext Context,ReturnSlotType ReturnSlot)
```

Передаёт управление Set с аргументами Context, ReturnSlot. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Set(Context, ReturnSlot)
```

<a id="sym-1263960"></a>

## Verse::VReturnSlot::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 29 · function

```
VValue Verse::VReturnSlot::Get(FAllocationContext Context)
```

AST · строки 29–46

```
31 Если (Kind == EReturnKind::RestValue)
33   Если (RestValue)
35     Возвращает RestValue->Get(Context)
37   Иначе
39     Возвращает VValue()
42 Иначе
44   Возвращает Value.Get()
```

<a id="sym-1263961"></a>

## Verse::VReturnSlot::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 48 · function

```
void Verse::VReturnSlot::Set(FAllocationContext Context,VRestValue * InRestValue)
```

AST · строки 48–52

```
50 Записывает в RestValue значение InRestValue
51 Записывает в Kind значение EReturnKind::RestValue
```

<a id="sym-1263962"></a>

## Verse::VReturnSlot::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 54 · function

```
void Verse::VReturnSlot::SetTransactionally(FAllocationContext Context,VRestValue * InRestValue)
```

AST · строки 54–58

```
56 Вызывает AutoRTFM::Assign(RestValue, InRestValue)
57 Вызывает AutoRTFM::Assign(Kind, EReturnKind::RestValue)
```

<a id="sym-1263963"></a>

## Verse::VReturnSlot::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 60 · function

```
void Verse::VReturnSlot::Set(FAllocationContext Context,VValue InValue)
```

AST · строки 60–64

```
62 Вызывает Value.Set(Context, InValue)
63 Записывает в Kind значение EReturnKind::Value
```

<a id="sym-1263964"></a>

## Verse::VReturnSlot::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 66 · function

```
void Verse::VReturnSlot::SetTransactionally(FAllocationContext Context,VValue InValue)
```

AST · строки 66–70

```
68 Вызывает Value.SetTransactionally(Context, InValue)
69 Вызывает AutoRTFM::Assign(Kind, EReturnKind::Value)
```

<a id="sym-1263965"></a>

## Verse::VReturnSlot::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 72 · function

```
void Verse::VReturnSlot::Reset()
```

AST · строки 72–77

```
74 Вызывает EffectToken.Reset(0)
75 Записывает в Kind значение EReturnKind::RestValue
76 Записывает в RestValue значение nullptr
```

<a id="sym-1263966"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMReturnSlot.h, строка 80 · function

```
void Verse::Visit(TVisitor & Visitor,VReturnSlot & Value)
```

AST · строки 80–87

```
82 Вызывает Visitor.Visit(Value.EffectToken, TEXT("ReturnEffectToken"))
83 Если (Value.Kind == EReturnKind::Value)
85   Вызывает Visitor.Visit(Value.Value, TEXT("ReturnSlot"))
```

<a id="sym-1263967"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 10 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogVerseRuntimeError,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1263968"></a>

## Verse::GetRuntimeDiagnosticInfo

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 62 · prototype

```
UE_API const SRuntimeDiagnosticInfo & Verse::GetRuntimeDiagnosticInfo(const ERuntimeDiagnostic Diagnostic)
```

[Разбор связанной реализации](symbols-1250.md#sym-1250000)

<a id="sym-1263969"></a>

## Verse::AsFormattedString

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 64 · prototype

```
UE_API FString Verse::AsFormattedString(const ERuntimeDiagnostic & Diagnostic,const FText & MessageText)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250001)

<a id="sym-1263970"></a>

## Verse::RaiseVerseRuntimeError

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 66 · prototype

```
UE_API void Verse::RaiseVerseRuntimeError(const Verse::ERuntimeDiagnostic Diagnostic,const FText & MessageText)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1251.md#sym-1250003) · [вариант 2](symbols-1251.md#sym-1250006)

<a id="sym-1263971"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 69 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FVerseUnwindRuntimeErrorHandler,const Verse::ERuntimeDiagnostic,const FText &)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FVerseUnwindRuntimeErrorHandler,const Verse::ERuntimeDiagnostic,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1263972"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/VerseVM/VVMRuntimeError.h, строка 70 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FVerseRuntimeErrorReportHandler,const Verse::ERuntimeDiagnostic,const FText &)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FVerseRuntimeErrorReportHandler,const Verse::ERuntimeDiagnostic,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1263973"></a>

## Verse::FSampledFrame::MarkReferencedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 33 · function

```
void Verse::FSampledFrame::MarkReferencedCells(FMarkStack & MarkStack)
```

AST · строки 33–40

```
35 Вызывает MarkStack.Mark(Frame.Get())
36 Цикл — for (uint32 Index = 0; Index < Callstack.Num(); ++Index)
38   Вызывает MarkStack.MarkNonNull(Callstack[Index].Get())
```

<a id="sym-1263974"></a>

## Verse::FSamplingProfiler::FProcessor::Start

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 48 · prototype

```
void Verse::FSamplingProfiler::FProcessor::Start(FSamplingProfiler * InProfiler)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250015)

<a id="sym-1263975"></a>

## Verse::FSamplingProfiler::FProcessor::Run

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 49 · prototype

```
uint32 Verse::FSamplingProfiler::FProcessor::Run()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250016)

<a id="sym-1263976"></a>

## Verse::FSamplingProfiler::FSamplingProfiler

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 55 · prototype

```
Verse::FSamplingProfiler::FSamplingProfiler()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250017)

<a id="sym-1263977"></a>

## Verse::FSamplingProfiler::Start

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 57 · prototype

```
void Verse::FSamplingProfiler::Start()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250018)

<a id="sym-1263978"></a>

## Verse::FSamplingProfiler::Pause

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 58 · function

```
void Verse::FSamplingProfiler::Pause()
```

Передаёт управление bPauseRequested.store с аргументами true, std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает bPauseRequested.store(true, std::memory_order_seq_cst)
```

<a id="sym-1263979"></a>

## Verse::FSamplingProfiler::Run

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 61 · prototype

```
uint32 Verse::FSamplingProfiler::Run()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250019)

Комментарий исходника

```
FRunnable Interface
```

<a id="sym-1263980"></a>

## Verse::FSamplingProfiler::Stop

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 62 · function

```
void Verse::FSamplingProfiler::Stop()
```

AST · строки 62–66

```
64 Вызывает bStopRequested.store(true, std::memory_order_seq_cst)
65 Вызывает WaitEvent.Notify()
```

<a id="sym-1263981"></a>

## Verse::FSamplingProfiler::Exit

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 67 · prototype

```
void Verse::FSamplingProfiler::Exit()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250022)

<a id="sym-1263982"></a>

## Verse::FSamplingProfiler::Sample

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 70 · prototype

```
void Verse::FSamplingProfiler::Sample(FRunningContext Context,FOp * PC,VFrame * Frame,VTask * Task)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250024)

<a id="sym-1263983"></a>

## Verse::FSamplingProfiler::ForceSampleCurrentContext

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 71 · prototype

```
void Verse::FSamplingProfiler::ForceSampleCurrentContext()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250023)

<a id="sym-1263984"></a>

## Verse::FSamplingProfiler::ProcessSamples

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 72 · prototype

```
void Verse::FSamplingProfiler::ProcessSamples()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250028)

<a id="sym-1263985"></a>

## Verse::FSamplingProfiler::MarkReferencedCells

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 73 · prototype

```
void Verse::FSamplingProfiler::MarkReferencedCells(FMarkStack &)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250027)

<a id="sym-1263986"></a>

## Verse::GetSamplingProfiler

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 95 · prototype

```
FSamplingProfiler * Verse::GetSamplingProfiler()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250012)

<a id="sym-1263987"></a>

## Verse::GetRunningSamplingProfiler

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 96 · prototype

```
FSamplingProfiler * Verse::GetRunningSamplingProfiler()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250013)

<a id="sym-1263988"></a>

## Verse::SetSamplingProfiler

Source/Runtime/CoreUObject/Public/VerseVM/VVMSamplingProfiler.h, строка 97 · prototype

```
void Verse::SetSamplingProfiler(FSamplingProfiler *)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250014)

<a id="sym-1263989"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 24 · prototype

```
VScope & Verse::VScope::New(FAllocationContext,VScope * ParentScope,uint32 NumCaptures)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261914)

<a id="sym-1263990"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 25 · prototype

```
VScope & Verse::VScope::New(FAllocationContext,VArchetype & Archetype)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261915)

<a id="sym-1263991"></a>

## Verse::VScope::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 26 · prototype

```
VScope & Verse::VScope::New(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261916)

<a id="sym-1263992"></a>

## Verse::VScope::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 27 · prototype

```
VScope & Verse::VScope::NewUninitialized(FAllocationContext,uint32 NumCaptures)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261917)

<a id="sym-1263993"></a>

## Verse::VScope::GetRootScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 29 · prototype

```
VScope & Verse::VScope::GetRootScope()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261918)

<a id="sym-1263994"></a>

## Verse::VScope::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 31 · prototype

```
AUTORTFM_DISABLE void Verse::VScope::SerializeLayout(FAllocationContext,VScope * & This,FStructuredArchiveVisitor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263995"></a>

## Verse::VScope::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 32 · prototype

```
AUTORTFM_DISABLE void Verse::VScope::SerializeImpl(FAllocationContext,FStructuredArchiveVisitor &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1263996"></a>

## Verse::VScope::NumBytes

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 35 · prototype

```
size_t Verse::VScope::NumBytes(uint32 NumCaptures)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261913)

<a id="sym-1263997"></a>

## Verse::VScope::VScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMScope.h, строка 37 · prototype

```
Verse::VScope::VScope(FAllocationContext,VScope * ParentScope,uint32 NumCaptures)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261919)

<a id="sym-1263998"></a>

## Verse::FSession::FSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 34 · prototype

```
Verse::FSession::FSession()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1263999"></a>

## Verse::FSession::FSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 36 · prototype

```
Verse::FSession::FSession(const FSession &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264000"></a>

## Verse::FSession::FSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 38 · prototype

```
Verse::FSession::FSession(FSession &&)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

