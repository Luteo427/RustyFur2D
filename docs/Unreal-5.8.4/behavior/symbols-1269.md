# Записи 1268001–1269000

[По модулям](README.md) · [Предыдущий том](symbols-1268.md) · [Следующий том](symbols-1270.md)

<a id="sym-1268001"></a>

## FD3D12LinkedAdapterObject::FD3D12LinkedAdapterObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 306 · function

```
FD3D12LinkedAdapterObject::FD3D12LinkedAdapterObject()
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-1268002"></a>

## FD3D12LinkedAdapterObject::FLinkedObjects::FLinkedObjects

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 312 · function

```
FD3D12LinkedAdapterObject::FLinkedObjects::FLinkedObjects()
```

AST · строки 312–314

```
313 Инициализирует — : Objects(InPlace, nullptr)
314 Пустое тело функции.
```

<a id="sym-1268003"></a>

## TD3D12DualLinkedObjectIterator::TD3D12DualLinkedObjectIterator

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 332 · function

```
TD3D12DualLinkedObjectIterator::TD3D12DualLinkedObjectIterator(FD3D12LinkedAdapterObject<typename ObjectType0::LinkedObjectType> * InObject0,FD3D12LinkedAdapterObject<typename ObjectType1::LinkedObjectType> * InObject1)
```

AST · строки 332–341

```
333 Инициализирует — : GPUIterator(0)
335 Объявляет — const FRHIGPUMask GPUMask = InObject0->GetLinkedObjectsGPUMask();
336 Вызывает check(GPUMask == InObject1->GetLinkedObjectsGPUMask())
338 Записывает в GPUIterator значение FRHIGPUMask::FIterator(GPUMask)
339 Записывает в Object0 значение static_cast<ObjectType0*>(InObject0->GetLinkedObject(*GPUIterator))
340 Записывает в Object1 значение static_cast<ObjectType1*>(InObject1->GetLinkedObject(*GPUIterator))
```

<a id="sym-1268004"></a>

## TD3D12DualLinkedObjectIterator::operator ++

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 343 · function

```
TD3D12DualLinkedObjectIterator & TD3D12DualLinkedObjectIterator::operator ++()
```

Границы Ctags · строки 343–356

```
345 Если (++GPUIterator)
347   Записывает в Object0 значение static_cast<ObjectType0*>(Object0->GetLinkedObject(*GPUIterator))
348   Записывает в Object1 значение static_cast<ObjectType1*>(Object1->GetLinkedObject(*GPUIterator))
350 Иначе
352   Записывает в Object0 значение nullptr
353   Записывает в Object1 значение nullptr
355 Возвращает *this
```

<a id="sym-1268005"></a>

## TD3D12DualLinkedObjectIterator::operator bool

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 358 · function

```
TD3D12DualLinkedObjectIterator::operator bool() const
```

Границы Ctags · строки 358–358

```
358 Возвращает static_cast<bool>(GPUIterator)
```

<a id="sym-1268006"></a>

## TD3D12DualLinkedObjectIterator::operator !

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 359 · function

```
bool TD3D12DualLinkedObjectIterator::operator !() const
```

Возвращает результат применения оператора ! к GPUIterator.

AST · строки 359–359

```
359 Возвращает !GPUIterator
```

<a id="sym-1268007"></a>

## TD3D12DualLinkedObjectIterator::GetFirst

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 361 · function

```
ObjectType0 * TD3D12DualLinkedObjectIterator::GetFirst() const
```

AST · строки 361–361

```
361 Возвращает Object0
```

<a id="sym-1268008"></a>

## TD3D12DualLinkedObjectIterator::GetSecond

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 362 · function

```
ObjectType1 * TD3D12DualLinkedObjectIterator::GetSecond() const
```

AST · строки 362–362

```
362 Возвращает Object1
```

<a id="sym-1268009"></a>

## TD3D12DualLinkedObjectIterator::GetGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 363 · function

```
uint32 TD3D12DualLinkedObjectIterator::GetGPUIndex() const
```

AST · строки 363–363

```
363 Возвращает *GPUIterator
```

<a id="sym-1268010"></a>

## TD3D12ObjectPool::~TD3D12ObjectPool

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 381 · function

```
TD3D12ObjectPool::~TD3D12ObjectPool()
```

Передаёт управление CleanupResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 381–384

```
383 Вызывает CleanupResources()
```

<a id="sym-1268011"></a>

## TD3D12ObjectPool::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 386 · function

```
void TD3D12ObjectPool::CleanupResources()
```

AST · строки 386–392

```
388 Цикл с условием — while (TObjectType* Object = TLockFreePointerListUnordered<TObjectType, PLATFORM_CACHE_LINE_SIZE>::Pop())
390   Операция — delete Object
```

<a id="sym-1268012"></a>

## RoundUpToNextMultiple

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 67 · function

```
t_A RoundUpToNextMultiple(const t_A & a,const t_B & b)
```

AST · строки 67–70

```
69 Возвращает ((a - 1) / b + 1) * b
```

<a id="sym-1268013"></a>

## D3D12RHI_ShouldCreateWithWarp

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 76 · function

```
bool D3D12RHI_ShouldCreateWithWarp()
```

AST · строки 76–81

```
79 Объявляет — static bool bCreateWithWarp = FParse::Param(FCommandLine::Get(), TEXT("warp"));
80 Возвращает bCreateWithWarp
```

<a id="sym-1268014"></a>

## D3D12RHI_AllowSoftwareFallback

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 83 · function

```
bool D3D12RHI_AllowSoftwareFallback()
```

AST · строки 83–87

```
85 Объявляет — static bool bAllowSoftwareRendering = FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"));
86 Возвращает bAllowSoftwareRendering
```

<a id="sym-1268015"></a>

## D3D12RHI_ShouldAllowAsyncResourceCreation

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 89 · function

```
bool D3D12RHI_ShouldAllowAsyncResourceCreation()
```

AST · строки 89–93

```
91 Объявляет — static bool bAllowAsyncResourceCreation = !FParse::Param(FCommandLine::Get(), TEXT("nod3dasync"));
92 Возвращает bAllowAsyncResourceCreation
```

<a id="sym-1268016"></a>

## D3D12RHI_ShouldForceCompatibility

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 95 · function

```
bool D3D12RHI_ShouldForceCompatibility()
```

AST · строки 95–102

```
98 Объявляет — static bool bForceCompatibility = FParse::Param(FCommandLine::Get(), TEXT("d3dcompat")) || FParse::Param(FCommandLine::Get(), TEXT("d3d12compat"));
101 Возвращает bForceCompatibility
```

<a id="sym-1268017"></a>

## D3D12RHI_IsRenderDocPresent

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 104 · function

```
bool D3D12RHI_IsRenderDocPresent(ID3D12Device * Device)
```

AST · строки 104–117

```
106 Объявляет — IID RenderDocID;
107 Если (SUCCEEDED(IIDFromString(L"{A7AA6116-9C8D-4BBA-9083-B4D816B71B78}", &RenderDocID)))
109   Объявляет — TRefCountPtr<IUnknown> RenderDoc;
110   Если (SUCCEEDED(Device->QueryInterface(RenderDocID, (void**)RenderDoc.GetInitReference())))
112     Возвращает true
116 Возвращает false
```

<a id="sym-1268018"></a>

## FD3D12DynamicRHI::GetD3DRHI

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 167 · function

```
FD3D12DynamicRHI * FD3D12DynamicRHI::GetD3DRHI()
```

AST · строки 167–167

```
167 Возвращает SingleD3DRHI
```

<a id="sym-1268019"></a>

## FD3D12DynamicRHI::TerminateOnOutOfMemory

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 169 · prototype

```
void FD3D12DynamicRHI::TerminateOnOutOfMemory(ID3D12Device * InDevice,HRESULT D3DResult,bool bCreatingTextures)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269471)

<a id="sym-1268020"></a>

## FD3D12DynamicRHI::OutputGPUCrashReport

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 172 · prototype

```
void FD3D12DynamicRHI::OutputGPUCrashReport(FTextBuilder & ErrorMessage)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269476)

Комментарий исходника

```
Dump & Log all the information we have on a GPU crash (NvAfterMath, DRED, Breadcrumbs, ...)
```

<a id="sym-1268021"></a>

## FD3D12DynamicRHI::IsInInterruptThread

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 176 · prototype

```
bool FD3D12DynamicRHI::IsInInterruptThread() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269150)

Комментарий исходника

```
Returns true if the calling thread is the interrupt thread
(or acting as the interrupt thread when D3D12_USE_INTERRUPT_THREAD is zero).
```

<a id="sym-1268022"></a>

## FD3D12DynamicRHI::HandleFailedD3D12Result

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 179 · prototype

```
void FD3D12DynamicRHI::HandleFailedD3D12Result(HRESULT D3DResult,ID3D12Device * Device,bool bCreatingTextures,const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269481)

Комментарий исходника

```
Main crash function for handling D3D API errors
```

<a id="sym-1268023"></a>

## FD3D12DynamicRHI::DumpActiveBreadcrumbs

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 184 · prototype

```
void FD3D12DynamicRHI::DumpActiveBreadcrumbs(FRHIBreadcrumbState::EVerbosity Verbosity)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269474)

Комментарий исходника

```
Prints the active breadcrumb tree to the log.
Can only be called on the interrupt thread.
```

<a id="sym-1268024"></a>

## FD3D12DynamicRHI::TerminateOnGPUCrash

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 189 · prototype

```
void FD3D12DynamicRHI::TerminateOnGPUCrash(TOptional<HRESULT> D3DResult)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269480)

Комментарий исходника

```
Calls OutputGpuCrashReport, and also forces a quit.
```

<a id="sym-1268025"></a>

## FD3D12DynamicRHI::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 212 · prototype

```
FD3D12DynamicRHI::FRIEND_ENUM_CLASS_FLAGS(EQueueStatus)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1268026"></a>

## FD3D12DynamicRHI::FlushBatchedPayloads

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 223 · prototype

```
void FD3D12DynamicRHI::FlushBatchedPayloads(FD3D12Queue::FPayloadArray & PayloadsToHandDown)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269142)

Комментарий исходника

```
Ensures all prior batched command lists have reached the driver ID3D12Queue object.
```

<a id="sym-1268027"></a>

## FD3D12DynamicRHI::UpdateReservedResources

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 226 · prototype

```
void FD3D12DynamicRHI::UpdateReservedResources(FD3D12Payload * Payload)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269141)

Комментарий исходника

```
Executes reserved resource commit operations and cross-queue sync when required
```

<a id="sym-1268028"></a>

## FD3D12DynamicRHI::ProcessSubmissionQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 231 · prototype

```
FProcessResult FD3D12DynamicRHI::ProcessSubmissionQueue()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269135)

<a id="sym-1268029"></a>

## FD3D12DynamicRHI::ProcessInterruptQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 232 · prototype

```
FProcessResult FD3D12DynamicRHI::ProcessInterruptQueue()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269152)

<a id="sym-1268030"></a>

## FD3D12DynamicRHI::UpdateMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 237 · prototype

```
void FD3D12DynamicRHI::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266545)

<a id="sym-1268031"></a>

## FD3D12DynamicRHI::FlushRaytracingValidationMessages

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 240 · prototype

```
void FD3D12DynamicRHI::FlushRaytracingValidationMessages()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267928)

<a id="sym-1268032"></a>

## FD3D12DynamicRHI::DeferredDelete

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 245 · function

```
void FD3D12DynamicRHI::DeferredDelete(Args &&...InArgs)
```

AST · строки 245–249

```
247 Объявляет — FScopeLock Lock(&ObjectsToDeleteCS);
248 Вызывает ObjectsToDelete.Emplace(Forward<Args>(InArgs)...)
```

<a id="sym-1268033"></a>

## FD3D12DynamicRHI::SubmitCommands

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 251 · prototype

```
void FD3D12DynamicRHI::SubmitCommands(TConstArrayView<struct FD3D12FinalizedCommands * > Commands)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269132)

<a id="sym-1268034"></a>

## FD3D12DynamicRHI::SubmitPayloads

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 252 · prototype

```
void FD3D12DynamicRHI::SubmitPayloads(TArray<FD3D12Payload * > && Payloads)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269133)

<a id="sym-1268035"></a>

## FD3D12DynamicRHI::ProcessInterruptQueueUntil

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 256 · prototype

```
void FD3D12DynamicRHI::ProcessInterruptQueueUntil(FGraphEvent * GraphEvent)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269148)

Комментарий исходника

```
Processes the interrupt queue on the calling thread, until the specified GraphEvent is signaled.
If the GraphEvent is nullptr, processes the queue until no further progress is made.
```

<a id="sym-1268036"></a>

## FD3D12DynamicRHI::ProcessInterruptQueueOnGPUCrash

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 259 · prototype

```
void FD3D12DynamicRHI::ProcessInterruptQueueOnGPUCrash(HRESULT D3DResult)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269149)

Комментарий исходника

```
Called when the GPU has crashed. This function will not return.
```

<a id="sym-1268037"></a>

## FD3D12DynamicRHI::FD3D12TimingArray::CreateNew

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 263 · function

```
FD3D12Timing * FD3D12DynamicRHI::FD3D12TimingArray::CreateNew(FD3D12Queue & Queue)
```

AST · строки 263–266

```
265 Возвращает Emplace_GetRef(MakeUnique<FD3D12Timing>(Queue)).Get()
```

<a id="sym-1268038"></a>

## FD3D12DynamicRHI::ProcessTimestamps

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 270 · prototype

```
void FD3D12DynamicRHI::ProcessTimestamps(FD3D12TimingArray const & TimingPerQueue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269160)

<a id="sym-1268039"></a>

## FD3D12DynamicRHI::InitializeSubmissionPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 272 · prototype

```
void FD3D12DynamicRHI::InitializeSubmissionPipe()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269126)

<a id="sym-1268040"></a>

## FD3D12DynamicRHI::ShutdownSubmissionPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 273 · prototype

```
void FD3D12DynamicRHI::ShutdownSubmissionPipe()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269128)

<a id="sym-1268041"></a>

## FD3D12DynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 276 · prototype

```
void FD3D12DynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FD3D12Payload &)> ModifyPayloadCallback={})
```

[Разбор связанной реализации](symbols-1268.md#sym-1267921)

Комментарий исходника

```
Inserts a task graph task which is executed once all previously submitted GPU work has completed (across all queues, device and adapters).
```

<a id="sym-1268042"></a>

## FD3D12DynamicRHI::ForEachQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 281 · prototype

```
void FD3D12DynamicRHI::ForEachQueue(TFunctionRef<void (FD3D12Queue &)> Callback)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267914)

Комментарий исходника

```
Enumerates all queues across all devices and active adapters
```

<a id="sym-1268043"></a>

## FD3D12DynamicRHI::FD3D12DynamicRHI

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 284 · prototype

```
FD3D12DynamicRHI::FD3D12DynamicRHI(TSharedPtr<FD3D12Adapter> & InChosenAdapter,bool bInPixEventEnabled)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267911)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1268044"></a>

## FD3D12DynamicRHI::~FD3D12DynamicRHI

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 287 · prototype

```
FD3D12DynamicRHI::~FD3D12DynamicRHI()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267913)

Комментарий исходника

```
Destructor
```

<a id="sym-1268045"></a>

## FD3D12DynamicRHI::Init

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 290 · prototype

```
void FD3D12DynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269981)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1268046"></a>

## FD3D12DynamicRHI::PostInit

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 291 · prototype

```
void FD3D12DynamicRHI::PostInit()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267912)

<a id="sym-1268047"></a>

## FD3D12DynamicRHI::Shutdown

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 292 · prototype

```
void FD3D12DynamicRHI::Shutdown()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267916)

<a id="sym-1268048"></a>

## FD3D12DynamicRHI::GetName

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 293 · function

```
const TCHAR * FD3D12DynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "D3D12". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает TEXT("D3D12")
```

<a id="sym-1268049"></a>

## FD3D12DynamicRHI::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 296 · function

```
TReturnType * FD3D12DynamicRHI::ResourceCast(TRHIType * Resource)
```

Границы Ctags · строки 296–299

```
298 Возвращает static_cast<TReturnType*>(Resource)
```

<a id="sym-1268050"></a>

## FD3D12DynamicRHI::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 302 · function

```
const TReturnType * FD3D12DynamicRHI::ResourceCast(const TRHIType * Resource)
```

Границы Ctags · строки 302–305

```
304 Возвращает static_cast<const TReturnType*>(Resource)
```

<a id="sym-1268051"></a>

## FD3D12DynamicRHI::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 308 · function

```
TReturnType * FD3D12DynamicRHI::ResourceCast(TRHIType * Resource,uint32 GPUIndex)
```

Границы Ctags · строки 308–312

```
310 Объявляет — TReturnType* Object = ResourceCast<TRHIType, TReturnType>(Resource);
311 Возвращает Object ? static_cast<TReturnType*>(Object->GetLinkedObject(GPUIndex)) : nullptr
```

<a id="sym-1268052"></a>

## FD3D12DynamicRHI::ResourceCast

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 315 · function

```
const TReturnType * FD3D12DynamicRHI::ResourceCast(const TRHIType * Resource,uint32 GPUIndex)
```

Границы Ctags · строки 315–319

```
317 Объявляет — const TReturnType* Object = ResourceCast<const TRHIType, const TReturnType>(Resource);
318 Возвращает Object ? static_cast<const TReturnType*>(Object->GetLinkedObject(GPUIndex)) : nullptr
```

<a id="sym-1268053"></a>

## FD3D12DynamicRHI::QueueSupportsTileMapping

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 321 · function

```
bool FD3D12DynamicRHI::QueueSupportsTileMapping(ED3D12QueueType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 321–321

```
321 Возвращает true
```

<a id="sym-1268054"></a>

## FD3D12DynamicRHI::CreateCommandContext

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 323 · prototype

```
FD3D12CommandContext * FD3D12DynamicRHI::CreateCommandContext(FD3D12Device * InParent,ED3D12QueueType InQueueType,bool InIsDefaultContext)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267918)

<a id="sym-1268055"></a>

## FD3D12DynamicRHI::CreateCommandQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 324 · prototype

```
void FD3D12DynamicRHI::CreateCommandQueue(FD3D12Device * Device,const D3D12_COMMAND_QUEUE_DESC & Desc,TRefCountPtr<ID3D12CommandQueue> & OutCommandQueue)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267919)

<a id="sym-1268056"></a>

## FD3D12DynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 326 · prototype

```
void FD3D12DynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267926)

<a id="sym-1268057"></a>

## FD3D12DynamicRHI::RHIEndFrame

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 327 · prototype

```
void FD3D12DynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267929)

<a id="sym-1268058"></a>

## FD3D12DynamicRHI::RHICreateSamplerState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 329 · prototype

```
FSamplerStateRHIRef FD3D12DynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268957)

<a id="sym-1268059"></a>

## FD3D12DynamicRHI::RHICreateRasterizerState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 330 · prototype

```
FRasterizerStateRHIRef FD3D12DynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268962)

<a id="sym-1268060"></a>

## FD3D12DynamicRHI::RHICreateDepthStencilState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 331 · prototype

```
FDepthStencilStateRHIRef FD3D12DynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268965)

<a id="sym-1268061"></a>

## FD3D12DynamicRHI::RHICreateBlendState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 332 · prototype

```
FBlendStateRHIRef FD3D12DynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268968)

<a id="sym-1268062"></a>

## FD3D12DynamicRHI::RHICreateVertexDeclaration

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 333 · prototype

```
FVertexDeclarationRHIRef FD3D12DynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269686)

<a id="sym-1268063"></a>

## FD3D12DynamicRHI::RHICreatePixelShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 334 · prototype

```
FPixelShaderRHIRef FD3D12DynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268932)

<a id="sym-1268064"></a>

## FD3D12DynamicRHI::RHICreateVertexShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 335 · prototype

```
FVertexShaderRHIRef FD3D12DynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268929)

<a id="sym-1268065"></a>

## FD3D12DynamicRHI::RHICreateMeshShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 336 · prototype

```
FMeshShaderRHIRef FD3D12DynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268930)

<a id="sym-1268066"></a>

## FD3D12DynamicRHI::RHICreateAmplificationShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 337 · prototype

```
FAmplificationShaderRHIRef FD3D12DynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268931)

<a id="sym-1268067"></a>

## FD3D12DynamicRHI::RHICreateGeometryShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 338 · prototype

```
FGeometryShaderRHIRef FD3D12DynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268933)

<a id="sym-1268068"></a>

## FD3D12DynamicRHI::RHICreateComputeShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 339 · prototype

```
FComputeShaderRHIRef FD3D12DynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268934)

<a id="sym-1268069"></a>

## FD3D12DynamicRHI::RHICreateWorkGraphShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 340 · prototype

```
FWorkGraphShaderRHIRef FD3D12DynamicRHI::RHICreateWorkGraphShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268935)

<a id="sym-1268070"></a>

## FD3D12DynamicRHI::RHICreateGPUFence

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 341 · prototype

```
FGPUFenceRHIRef FD3D12DynamicRHI::RHICreateGPUFence(const FName & Name)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267352)

<a id="sym-1268071"></a>

## FD3D12DynamicRHI::RHICreateStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 342 · prototype

```
FStagingBufferRHIRef FD3D12DynamicRHI::RHICreateStagingBuffer()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267353)

<a id="sym-1268072"></a>

## FD3D12DynamicRHI::RHILockStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 343 · prototype

```
void * FD3D12DynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267354)

<a id="sym-1268073"></a>

## FD3D12DynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 344 · prototype

```
void FD3D12DynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267355)

<a id="sym-1268074"></a>

## FD3D12DynamicRHI::RHICreateBoundShaderState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 345 · prototype

```
FBoundShaderStateRHIRef FD3D12DynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268940)

<a id="sym-1268075"></a>

## FD3D12DynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 346 · prototype

```
FGraphicsPipelineStateRHIRef FD3D12DynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268973)

<a id="sym-1268076"></a>

## FD3D12DynamicRHI::RHICreateComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 347 · prototype

```
FComputePipelineStateRHIRef FD3D12DynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268077"></a>

## FD3D12DynamicRHI::RHICreateWorkGraphPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 348 · prototype

```
FWorkGraphPipelineStateRHIRef FD3D12DynamicRHI::RHICreateWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269888)

<a id="sym-1268078"></a>

## FD3D12DynamicRHI::RHICreateTransition

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 349 · prototype

```
void FD3D12DynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266547)

<a id="sym-1268079"></a>

## FD3D12DynamicRHI::RHIReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 350 · prototype

```
void FD3D12DynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266548)

<a id="sym-1268080"></a>

## FD3D12DynamicRHI::RHICreateUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 351 · prototype

```
FUniformBufferRHIRef FD3D12DynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269441)

<a id="sym-1268081"></a>

## FD3D12DynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 352 · prototype

```
void FD3D12DynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269444)

<a id="sym-1268082"></a>

## FD3D12DynamicRHI::RHICreateBufferInitializer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 354 · prototype

```
FRHIBufferInitializer FD3D12DynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266493)

<a id="sym-1268083"></a>

## FD3D12DynamicRHI::RHIReplaceResources

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 356 · prototype

```
void FD3D12DynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268626)

<a id="sym-1268084"></a>

## FD3D12DynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 357 · prototype

```
void FD3D12DynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268628)

<a id="sym-1268085"></a>

## FD3D12DynamicRHI::RHILockBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 359 · prototype

```
void * FD3D12DynamicRHI::RHILockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266500)

<a id="sym-1268086"></a>

## FD3D12DynamicRHI::RHILockBufferMGPU

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 360 · prototype

```
void * FD3D12DynamicRHI::RHILockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266501)

<a id="sym-1268087"></a>

## FD3D12DynamicRHI::RHIUnlockBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 361 · prototype

```
void FD3D12DynamicRHI::RHIUnlockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266502)

<a id="sym-1268088"></a>

## FD3D12DynamicRHI::RHIUpdateAllocationTags

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 363 · prototype

```
void FD3D12DynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266488)

<a id="sym-1268089"></a>

## FD3D12DynamicRHI::RHIUnlockBufferMGPU

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 365 · prototype

```
void FD3D12DynamicRHI::RHIUnlockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266503)

<a id="sym-1268090"></a>

## FD3D12DynamicRHI::RHICreateTextureReference

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 366 · prototype

```
FTextureReferenceRHIRef FD3D12DynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269334)

<a id="sym-1268091"></a>

## FD3D12DynamicRHI::RHIUpdateTextureReference

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 367 · prototype

```
void FD3D12DynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269336)

<a id="sym-1268092"></a>

## FD3D12DynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 368 · prototype

```
FRHICalcTextureSizeResult FD3D12DynamicRHI::RHICalcTexturePlatformSize(const FRHITextureDesc & Desc,uint32 FirstMipIndex)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269195)

<a id="sym-1268093"></a>

## FD3D12DynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 369 · prototype

```
void FD3D12DynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269196)

<a id="sym-1268094"></a>

## FD3D12DynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 370 · prototype

```
bool FD3D12DynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269197)

<a id="sym-1268095"></a>

## FD3D12DynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 371 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269221)

<a id="sym-1268096"></a>

## FD3D12DynamicRHI::RHICreateTextureInitializer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 373 · prototype

```
FRHITextureInitializer FD3D12DynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269214)

<a id="sym-1268097"></a>

## FD3D12DynamicRHI::RHIComputeMemorySize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 375 · prototype

```
uint32 FD3D12DynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269223)

<a id="sym-1268098"></a>

## FD3D12DynamicRHI::RHIGetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 377 · prototype

```
void FD3D12DynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267917)

<a id="sym-1268099"></a>

## FD3D12DynamicRHI::RHILockTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 379 · prototype

```
FRHILockTextureResult FD3D12DynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269249)

<a id="sym-1268100"></a>

## FD3D12DynamicRHI::RHIUnlockTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 380 · prototype

```
void FD3D12DynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269250)

<a id="sym-1268101"></a>

## FD3D12DynamicRHI::RHIUpdateTexture2D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 382 · prototype

```
void FD3D12DynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269251)

<a id="sym-1268102"></a>

## FD3D12DynamicRHI::RHIUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 383 · prototype

```
void FD3D12DynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269259)

<a id="sym-1268103"></a>

## FD3D12DynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 384 · prototype

```
FUpdateTexture3DData FD3D12DynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269252)

<a id="sym-1268104"></a>

## FD3D12DynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 385 · prototype

```
void FD3D12DynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269253)

<a id="sym-1268105"></a>

## FD3D12DynamicRHI::RHIEndMultiUpdateTexture3D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 386 · prototype

```
void FD3D12DynamicRHI::RHIEndMultiUpdateTexture3D(FRHICommandListBase & RHICmdList,TArray<FUpdateTexture3DData> & UpdateDataArray)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269258)

<a id="sym-1268106"></a>

## FD3D12DynamicRHI::RHIBindDebugLabelName

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 387 · prototype

```
void FD3D12DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269263)

<a id="sym-1268107"></a>

## FD3D12DynamicRHI::RHIBindDebugLabelName

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 388 · prototype

```
void FD3D12DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266504)

<a id="sym-1268108"></a>

## FD3D12DynamicRHI::RHIReadSurfaceData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 389 · prototype

```
void FD3D12DynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268550)

<a id="sym-1268109"></a>

## FD3D12DynamicRHI::RHIReadSurfaceData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 390 · prototype

```
void FD3D12DynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268549)

<a id="sym-1268110"></a>

## FD3D12DynamicRHI::RHIMapStagingSurface

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 391 · prototype

```
void FD3D12DynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268553)

<a id="sym-1268111"></a>

## FD3D12DynamicRHI::RHIUnmapStagingSurface

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 392 · prototype

```
void FD3D12DynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268554)

<a id="sym-1268112"></a>

## FD3D12DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 393 · prototype

```
void FD3D12DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268556)

<a id="sym-1268113"></a>

## FD3D12DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 394 · prototype

```
void FD3D12DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268555)

<a id="sym-1268114"></a>

## FD3D12DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 395 · prototype

```
void FD3D12DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268558)

<a id="sym-1268115"></a>

## FD3D12DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 396 · prototype

```
void FD3D12DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268559)

<a id="sym-1268116"></a>

## FD3D12DynamicRHI::RHICreateRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 397 · prototype

```
FRenderQueryRHIRef FD3D12DynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267865)

<a id="sym-1268117"></a>

## FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 398 · prototype

```
void FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267867)

<a id="sym-1268118"></a>

## FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 399 · prototype

```
void FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267873)

<a id="sym-1268119"></a>

## FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 400 · prototype

```
void FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267870)

<a id="sym-1268120"></a>

## FD3D12DynamicRHI::RHIGetRenderQueryResult

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 401 · prototype

```
bool FD3D12DynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267875)

<a id="sym-1268121"></a>

## FD3D12DynamicRHI::RHIGetViewportNextPresentGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 402 · prototype

```
uint32 FD3D12DynamicRHI::RHIGetViewportNextPresentGPUIndex(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269833)

<a id="sym-1268122"></a>

## FD3D12DynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 403 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269834)

<a id="sym-1268123"></a>

## FD3D12DynamicRHI::RHIAliasTextureResources

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 405 · prototype

```
void FD3D12DynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SrcTexture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269269)

<a id="sym-1268124"></a>

## FD3D12DynamicRHI::RHICreateAliasedTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 406 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269272)

<a id="sym-1268125"></a>

## FD3D12DynamicRHI::RHIGetDisplaysInformation

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 408 · prototype

```
void FD3D12DynamicRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270108)

<a id="sym-1268126"></a>

## FD3D12DynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 409 · prototype

```
uint64 FD3D12DynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268970)

<a id="sym-1268127"></a>

## FD3D12DynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 410 · prototype

```
uint64 FD3D12DynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268971)

<a id="sym-1268128"></a>

## FD3D12DynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 411 · prototype

```
bool FD3D12DynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268972)

<a id="sym-1268129"></a>

## FD3D12DynamicRHI::RHICreateViewport

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 412 · prototype

```
FViewportRHIRef FD3D12DynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269828)

<a id="sym-1268130"></a>

## FD3D12DynamicRHI::RHIResizeViewport

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 413 · prototype

```
void FD3D12DynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269829)

<a id="sym-1268131"></a>

## FD3D12DynamicRHI::RHIEndDrawingViewport

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 414 · prototype

```
void FD3D12DynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269831)

<a id="sym-1268132"></a>

## FD3D12DynamicRHI::RHIHandleDisplayChange

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 416 · prototype

```
void FD3D12DynamicRHI::RHIHandleDisplayChange()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269961)

<a id="sym-1268133"></a>

## FD3D12DynamicRHI::RHITick

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 418 · prototype

```
void FD3D12DynamicRHI::RHITick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269830)

<a id="sym-1268134"></a>

## FD3D12DynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 419 · prototype

```
void FD3D12DynamicRHI::RHIBlockUntilGPUIdle()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266952)

<a id="sym-1268135"></a>

## FD3D12DynamicRHI::RHIGetAvailableResolutions

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 420 · prototype

```
bool FD3D12DynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269993)

<a id="sym-1268136"></a>

## FD3D12DynamicRHI::RHIGetAvailableResolutionsForDisplay

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 421 · prototype

```
bool FD3D12DynamicRHI::RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269994)

<a id="sym-1268137"></a>

## FD3D12DynamicRHI::RHIGetSupportedResolution

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 422 · prototype

```
void FD3D12DynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267961)

<a id="sym-1268138"></a>

## FD3D12DynamicRHI::RHIGetNativeDevice

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 423 · prototype

```
void * FD3D12DynamicRHI::RHIGetNativeDevice()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267958)

<a id="sym-1268139"></a>

## FD3D12DynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 424 · prototype

```
void * FD3D12DynamicRHI::RHIGetNativeGraphicsQueue()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267959)

<a id="sym-1268140"></a>

## FD3D12DynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 425 · prototype

```
void * FD3D12DynamicRHI::RHIGetNativeComputeQueue()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267960)

<a id="sym-1268141"></a>

## FD3D12DynamicRHI::RHIGetDefaultContext

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 426 · prototype

```
class:IRHICommandContext * FD3D12DynamicRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267920)

<a id="sym-1268142"></a>

## FD3D12DynamicRHI::RHIGetCommandContext

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 427 · prototype

```
IRHIComputeContext * FD3D12DynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266546)

<a id="sym-1268143"></a>

## FD3D12DynamicRHI::RHIFinalizeContexts

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 428 · prototype

```
FRHIFinalizeContextsResult FD3D12DynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269129)

<a id="sym-1268144"></a>

## FD3D12DynamicRHI::RHISubmitCommandLists

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 429 · prototype

```
void FD3D12DynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269131)

<a id="sym-1268145"></a>

## FD3D12DynamicRHI::RHIProcessDeleteQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 430 · prototype

```
void FD3D12DynamicRHI::RHIProcessDeleteQueue()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267924)

<a id="sym-1268146"></a>

## FD3D12DynamicRHI::RHIGetSuspendedLock

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 433 · function

```
FRWLock * FD3D12DynamicRHI::RHIGetSuspendedLock()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 433–433

```
433 Возвращает nullptr
```

<a id="sym-1268147"></a>

## FD3D12DynamicRHI::RHIRunOnQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 435 · prototype

```
void FD3D12DynamicRHI::RHIRunOnQueue(ED3D12RHIRunOnQueueType QueueType,TFunction<void (ID3D12CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267965)

<a id="sym-1268148"></a>

## FD3D12DynamicRHI::RHIFlushResourceBarriers

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 436 · prototype

```
void FD3D12DynamicRHI::RHIFlushResourceBarriers(FRHICommandListBase & RHICmdList,uint32 InGPUIndex)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267956)

<a id="sym-1268149"></a>

## FD3D12DynamicRHI::RHIUpdateResourceResidency

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 440 · prototype

```
void FD3D12DynamicRHI::RHIUpdateResourceResidency(FRHICommandListBase & RHICmdList,uint32 InGPUIndex,FRHIResource * InResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267957)

Комментарий исходника

```
Allows external plugins to add the given FRHIResource's residency handle to the current RHICmdList's context.
This ensures resources used by external plugins and made resident before the work begins on the GPU.
```

<a id="sym-1268150"></a>

## FD3D12DynamicRHI::RHICreateTransientResourceAllocator

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 442 · prototype

```
IRHITransientResourceAllocator * FD3D12DynamicRHI::RHICreateTransientResourceAllocator()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266549)

<a id="sym-1268151"></a>

## FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 444 · prototype

```
void FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267350)

<a id="sym-1268152"></a>

## FD3D12DynamicRHI::RHICreateShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 447 · prototype

```
FShaderResourceViewRHIRef FD3D12DynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268898)

Комментарий исходника

```
SRV / UAV creation functions
```

<a id="sym-1268153"></a>

## FD3D12DynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 448 · prototype

```
FUnorderedAccessViewRHIRef FD3D12DynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269433)

<a id="sym-1268154"></a>

## FD3D12DynamicRHI::RHICreateResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 450 · prototype

```
FRHIResourceCollectionRef FD3D12DynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268577)

<a id="sym-1268155"></a>

## FD3D12DynamicRHI::RHIUpdateResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 451 · prototype

```
void FD3D12DynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268579)

<a id="sym-1268156"></a>

## FD3D12DynamicRHI::RHICreateDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 453 · prototype

```
FDescriptorRangeRHIRef FD3D12DynamicRHI::RHICreateDescriptorRange(FRHICommandListBase & RHICmdList,const FRHIDescriptorRangeDesc & Desc,TConstArrayView<FRHIDescriptorResource> InitialResources)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267111)

<a id="sym-1268157"></a>

## FD3D12DynamicRHI::RHIUpdateDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 454 · prototype

```
void FD3D12DynamicRHI::RHIUpdateDescriptorRange(FRHICommandListBase & RHICmdList,FRHIDescriptorRange * Range,uint32 StartIndex,TConstArrayView<FRHIDescriptorResource> Resources)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267114)

<a id="sym-1268158"></a>

## FD3D12DynamicRHI::RHIGetAdapterDescs

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 458 · prototype

```
TArray<FD3D12MinimalAdapterDesc> FD3D12DynamicRHI::RHIGetAdapterDescs() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267933)

Комментарий исходника

```
ID3D12DynamicRHI interface.
```

<a id="sym-1268159"></a>

## FD3D12DynamicRHI::RHIIsPixEnabled

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 459 · prototype

```
bool FD3D12DynamicRHI::RHIIsPixEnabled() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267934)

<a id="sym-1268160"></a>

## FD3D12DynamicRHI::RHIGetCommandQueue

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 460 · prototype

```
ID3D12CommandQueue * FD3D12DynamicRHI::RHIGetCommandQueue() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267935)

<a id="sym-1268161"></a>

## FD3D12DynamicRHI::RHIGetDevice_NoMGPU

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 461 · prototype

```
ID3D12Device * FD3D12DynamicRHI::RHIGetDevice_NoMGPU() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267936)

<a id="sym-1268162"></a>

## FD3D12DynamicRHI::RHIGetDevice

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 462 · prototype

```
ID3D12Device * FD3D12DynamicRHI::RHIGetDevice(uint32 InIndex) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267937)

<a id="sym-1268163"></a>

## FD3D12DynamicRHI::RHIGetDeviceNodeMask

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 463 · prototype

```
uint32 FD3D12DynamicRHI::RHIGetDeviceNodeMask(uint32 InIndex) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267938)

<a id="sym-1268164"></a>

## FD3D12DynamicRHI::RHIGetGraphicsCommandList

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 464 · prototype

```
ID3D12GraphicsCommandList * FD3D12DynamicRHI::RHIGetGraphicsCommandList(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267939)

<a id="sym-1268165"></a>

## FD3D12DynamicRHI::RHIGetSingletonViewport

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 465 · prototype

```
FRHIViewport * FD3D12DynamicRHI::RHIGetSingletonViewport() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267940)

<a id="sym-1268166"></a>

## FD3D12DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 466 · prototype

```
DXGI_FORMAT FD3D12DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267941)

<a id="sym-1268167"></a>

## FD3D12DynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 467 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269266)

<a id="sym-1268168"></a>

## FD3D12DynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 468 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269267)

<a id="sym-1268169"></a>

## FD3D12DynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 469 · prototype

```
FTextureRHIRef FD3D12DynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269268)

<a id="sym-1268170"></a>

## FD3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 470 · prototype

```
ID3D12Resource * FD3D12DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267942)

<a id="sym-1268171"></a>

## FD3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 471 · prototype

```
uint32 FD3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267943)

<a id="sym-1268172"></a>

## FD3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 472 · prototype

```
int64 FD3D12DynamicRHI::RHIGetResourceMemorySize(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267944)

<a id="sym-1268173"></a>

## FD3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 473 · prototype

```
bool FD3D12DynamicRHI::RHIIsResourcePlaced(FRHIBuffer * InBuffer) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267945)

<a id="sym-1268174"></a>

## FD3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 474 · prototype

```
ID3D12Resource * FD3D12DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267946)

<a id="sym-1268175"></a>

## FD3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 475 · prototype

```
uint32 FD3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267947)

<a id="sym-1268176"></a>

## FD3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 476 · prototype

```
int64 FD3D12DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267948)

<a id="sym-1268177"></a>

## FD3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 477 · prototype

```
bool FD3D12DynamicRHI::RHIIsResourcePlaced(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267949)

<a id="sym-1268178"></a>

## FD3D12DynamicRHI::RHIGetRenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 478 · prototype

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex=0,int32 InArraySliceIndex=0) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267950)

<a id="sym-1268179"></a>

## FD3D12DynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 479 · prototype

```
void FD3D12DynamicRHI::RHIFinishExternalComputeWork(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex,ID3D12GraphicsCommandList * InCommandList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267951)

<a id="sym-1268180"></a>

## FD3D12DynamicRHI::RHITransitionResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 480 · prototype

```
void FD3D12DynamicRHI::RHITransitionResource(FRHICommandList & RHICmdList,FRHITexture * InTexture,D3D12_RESOURCE_STATES InState,uint32 InSubResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267952)

<a id="sym-1268181"></a>

## FD3D12DynamicRHI::RHISignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 481 · prototype

```
void FD3D12DynamicRHI::RHISignalManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267953)

<a id="sym-1268182"></a>

## FD3D12DynamicRHI::RHIWaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 482 · prototype

```
void FD3D12DynamicRHI::RHIWaitManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267954)

<a id="sym-1268183"></a>

## FD3D12DynamicRHI::RHIVerifyResult

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 483 · prototype

```
void FD3D12DynamicRHI::RHIVerifyResult(ID3D12Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,FString Message=FString ()) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267955)

<a id="sym-1268184"></a>

## FD3D12DynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 487 · prototype

```
FRayTracingAccelerationStructureSize FD3D12DynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268388)

<a id="sym-1268185"></a>

## FD3D12DynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 488 · prototype

```
FRayTracingAccelerationStructureSize FD3D12DynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268393)

<a id="sym-1268186"></a>

## FD3D12DynamicRHI::RHICalcRayTracingClusterOperationSize

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 489 · prototype

```
FRayTracingClusterOperationSize FD3D12DynamicRHI::RHICalcRayTracingClusterOperationSize(const FRayTracingClusterOperationInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268488)

<a id="sym-1268187"></a>

## FD3D12DynamicRHI::RHIGetRayTracingGeometryOfflineMetadata

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 491 · prototype

```
FRayTracingAccelerationStructureOfflineMetadata FD3D12DynamicRHI::RHIGetRayTracingGeometryOfflineMetadata(const FRayTracingGeometryOfflineDataHeader & OfflineDataHeader)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268394)

<a id="sym-1268188"></a>

## FD3D12DynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 493 · prototype

```
FRayTracingGeometryRHIRef FD3D12DynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268396)

<a id="sym-1268189"></a>

## FD3D12DynamicRHI::RHICreateRayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 494 · prototype

```
FRayTracingSceneRHIRef FD3D12DynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268397)

<a id="sym-1268190"></a>

## FD3D12DynamicRHI::RHICreateRayTracingShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 495 · prototype

```
FRayTracingShaderRHIRef FD3D12DynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268936)

<a id="sym-1268191"></a>

## FD3D12DynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 496 · prototype

```
FRayTracingPipelineStateRHIRef FD3D12DynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268395)

<a id="sym-1268192"></a>

## FD3D12DynamicRHI::RHICreateShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 498 · prototype

```
FShaderBindingTableRHIRef FD3D12DynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268398)

<a id="sym-1268193"></a>

## FD3D12DynamicRHI::RHICreateShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 501 · prototype

```
FShaderBundleRHIRef FD3D12DynamicRHI::RHICreateShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268938)

<a id="sym-1268194"></a>

## FD3D12DynamicRHI::HandleGpuTimeout

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 503 · prototype

```
void FD3D12DynamicRHI::HandleGpuTimeout(FD3D12Payload * Payload,double SecondsSinceSubmission)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267963)

<a id="sym-1268195"></a>

## FD3D12DynamicRHI::IsQuadBufferStereoEnabled

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 505 · prototype

```
bool FD3D12DynamicRHI::IsQuadBufferStereoEnabled() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269985)

<a id="sym-1268196"></a>

## FD3D12DynamicRHI::DisableQuadBufferStereo

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 506 · prototype

```
void FD3D12DynamicRHI::DisableQuadBufferStereo()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269986)

<a id="sym-1268197"></a>

## FD3D12DynamicRHI::LockBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 508 · prototype

```
void * FD3D12DynamicRHI::LockBuffer(FRHICommandListBase & RHICmdList,FD3D12Buffer * Buffer,uint32 BufferSize,EBufferUsageFlags BufferUsage,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266495)

<a id="sym-1268198"></a>

## FD3D12DynamicRHI::UnlockBuffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 509 · prototype

```
void FD3D12DynamicRHI::UnlockBuffer(FRHICommandListBase & RHICmdList,FD3D12Buffer * Buffer,EBufferUsageFlags BufferUsage)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266498)

<a id="sym-1268199"></a>

## FD3D12DynamicRHI::BeginUpdateTexture3D_ComputeShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 511 · function

```
bool FD3D12DynamicRHI::BeginUpdateTexture3D_ComputeShader(FUpdateTexture3DData & UpdateData,FD3D12UpdateTexture3DData * UpdateDataD3D12)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 511–515

```
514 Возвращает false
```

<a id="sym-1268200"></a>

## FD3D12DynamicRHI::EndUpdateTexture3D_ComputeShader

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 516 · function

```
void FD3D12DynamicRHI::EndUpdateTexture3D_ComputeShader(FRHIComputeCommandList & RHICmdList,FUpdateTexture3DData & UpdateData,FD3D12UpdateTexture3DData * UpdateDataD3D12)
```

AST · строки 516–519

```
517 Пустое тело функции.
```

<a id="sym-1268201"></a>

## FD3D12DynamicRHI::BeginUpdateTexture3D_Internal

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 521 · prototype

```
FUpdateTexture3DData FD3D12DynamicRHI::BeginUpdateTexture3D_Internal(FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269260)

<a id="sym-1268202"></a>

## FD3D12DynamicRHI::EndUpdateTexture3D_Internal

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 522 · prototype

```
void FD3D12DynamicRHI::EndUpdateTexture3D_Internal(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269261)

<a id="sym-1268203"></a>

## FD3D12DynamicRHI::CreateVirtualTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 527 · prototype

```
void * FD3D12DynamicRHI::CreateVirtualTexture(ETextureCreateFlags InFlags,D3D12_RESOURCE_DESC & ResourceDesc,const struct FD3D12TextureLayout & TextureLayout,FD3D12Resource ** ppResource,FPlatformMemory::FPlatformVirtualMemoryBlock & RawTextureBlock,ED3D12Access InitialD3D12Access)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268204"></a>

## FD3D12DynamicRHI::DestroyVirtualTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 534 · prototype

```
void FD3D12DynamicRHI::DestroyVirtualTexture(ETextureCreateFlags InFlags,void * RawTextureMemory,FPlatformMemory::FPlatformVirtualMemoryBlock & RawTextureBlock,uint64 CommittedTextureSize)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268205"></a>

## FD3D12DynamicRHI::HandleSpecialLock

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 536 · function

```
bool FD3D12DynamicRHI::HandleSpecialLock(FRHILockTextureResult & Result,FD3D12Texture * InTexture,const FRHILockTextureArgs & Arguments)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 536–536

```
536 Возвращает false
```

<a id="sym-1268206"></a>

## FD3D12DynamicRHI::HandleSpecialUnlock

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 537 · function

```
bool FD3D12DynamicRHI::HandleSpecialUnlock(FRHICommandListBase & RHICmdList,FD3D12Texture * InTexture,const FRHILockTextureArgs & Arguments)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 537–537

```
537 Возвращает false
```

<a id="sym-1268207"></a>

## FD3D12DynamicRHI::GetAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 539 · function

```
FD3D12Adapter & FD3D12DynamicRHI::GetAdapter()
```

Границы Ctags · строки 539–539

```
539 Возвращает *ChosenAdapter
```

<a id="sym-1268208"></a>

## FD3D12DynamicRHI::GetAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 540 · function

```
const FD3D12Adapter & FD3D12DynamicRHI::GetAdapter() const
```

Границы Ctags · строки 540–540

```
540 Возвращает *ChosenAdapter
```

<a id="sym-1268209"></a>

## FD3D12DynamicRHI::HasAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 542 · function

```
bool FD3D12DynamicRHI::HasAdapter() const
```

Возвращает результат ChosenAdapter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает ChosenAdapter.IsValid()
```

<a id="sym-1268210"></a>

## FD3D12DynamicRHI::IsPixEventEnabled

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 544 · function

```
bool FD3D12DynamicRHI::IsPixEventEnabled() const
```

AST · строки 544–544

```
544 Возвращает bPixEventEnabled
```

<a id="sym-1268211"></a>

## FD3D12DynamicRHI::ForEachDevice

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 547 · prototype

```
void FD3D12DynamicRHI::ForEachDevice(ID3D12Device * inDevice,const PerDeviceFunction & pfPerDeviceFunction)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269448)

<a id="sym-1268212"></a>

## FD3D12DynamicRHI::GetAmdAgsContext

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 549 · function

```
AGSContext * FD3D12DynamicRHI::GetAmdAgsContext()
```

AST · строки 549–549

```
549 Возвращает AmdAgsContext
```

<a id="sym-1268213"></a>

## FD3D12DynamicRHI::SetAmdSupportedExtensionFlags

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 550 · function

```
void FD3D12DynamicRHI::SetAmdSupportedExtensionFlags(uint32 Flags)
```

Выполняет присваивание AmdSupportedExtensionFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 550–550

```
550 Записывает в AmdSupportedExtensionFlags значение Flags
```

<a id="sym-1268214"></a>

## FD3D12DynamicRHI::GetAmdSupportedExtensionFlags

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 551 · function

```
uint32 FD3D12DynamicRHI::GetAmdSupportedExtensionFlags() const
```

AST · строки 551–551

```
551 Возвращает AmdSupportedExtensionFlags
```

<a id="sym-1268215"></a>

## FD3D12DynamicRHI::GetIntelExtensionContext

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 553 · function

```
INTCExtensionContext * FD3D12DynamicRHI::GetIntelExtensionContext()
```

AST · строки 553–553

```
553 Возвращает IntelExtensionContext
```

<a id="sym-1268216"></a>

## FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 603 · prototype

```
void FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout(bool bValue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269193)

<a id="sym-1268217"></a>

## FD3D12DynamicRHI::GetResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 605 · prototype

```
FD3D12ResourceDesc FD3D12DynamicRHI::GetResourceDesc(const FRHITextureDesc & CreateInfo) const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269194)

<a id="sym-1268218"></a>

## FD3D12DynamicRHI::CreateTextureInternal

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 616 · prototype

```
FCreateTextureInternalResult FD3D12DynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,ID3D12ResourceAllocator * ResourceAllocator=nullptr)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269201)

Комментарий исходника

```
Per-platform D3D12Texture creation.
```

<a id="sym-1268219"></a>

## FD3D12DynamicRHI::CreateD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 619 · function

```
FD3D12Texture * FD3D12DynamicRHI::CreateD3D12Texture(const FRHITextureCreateDesc & CreateDesc,ID3D12ResourceAllocator * ResourceAllocator)
```

AST · строки 619–626

```
621 Вызывает check(CreateDesc.BulkData == nullptr)
623 Объявляет — FCreateTextureInternalResult CreateResult = CreateTextureInternal(CreateDesc, ResourceAllocator);
624 Вызывает checkSlow(CreateResult.CreateD3D12Access == CreateResult.DesiredD3D12Access)
625 Возвращает CreateResult.Texture
```

<a id="sym-1268220"></a>

## FD3D12DynamicRHI::CreateNewD3D12Texture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 628 · prototype

```
FD3D12Texture * FD3D12DynamicRHI::CreateNewD3D12Texture(const FRHITextureCreateDesc & CreateDesc,class FD3D12Device * Device)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269199)

<a id="sym-1268221"></a>

## FD3D12DynamicRHI::CreateBufferInternal

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 636 · prototype

```
FCreateBufferInternalResult FD3D12DynamicRHI::CreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc,bool bHasInitialData,ID3D12ResourceAllocator * ResourceAllocator)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266489)

<a id="sym-1268222"></a>

## FD3D12DynamicRHI::CreateD3D12Buffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 638 · function

```
FD3D12Buffer * FD3D12DynamicRHI::CreateD3D12Buffer(FRHICommandListBase * RHICmdList,const FRHIBufferCreateDesc & CreateDesc,ID3D12ResourceAllocator * ResourceAllocator=nullptr)
```

AST · строки 638–642

```
640 Объявляет — FCreateBufferInternalResult CreateResult = CreateBufferInternal(CreateDesc, false, ResourceAllocator);
641 Возвращает CreateResult.Buffer
```

<a id="sym-1268223"></a>

## FD3D12DynamicRHI::CreateD3D12Buffer

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 644 · function

```
FD3D12Buffer * FD3D12DynamicRHI::CreateD3D12Buffer(const FRHIBufferCreateDesc & CreateDesc,ID3D12ResourceAllocator * ResourceAllocator)
```

Возвращает результат CreateD3D12Buffer с аргументами nullptr, CreateDesc, ResourceAllocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает CreateD3D12Buffer(nullptr, CreateDesc, ResourceAllocator)
```

<a id="sym-1268224"></a>

## FD3D12DynamicRHI::SetupDisplayHDRMetaData

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 649 · prototype

```
bool FD3D12DynamicRHI::SetupDisplayHDRMetaData()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269960)

<a id="sym-1268225"></a>

## FD3D12DynamicRHI::CreateTextureFromResource

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 653 · prototype

```
FD3D12Texture * FD3D12DynamicRHI::CreateTextureFromResource(bool bTextureArray,bool bCubeTexture,EPixelFormat Format,ETextureCreateFlags TexCreateFlags,const FClearValueBinding & ClearValueBinding,ID3D12Resource * Resource)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269264)

<a id="sym-1268226"></a>

## FD3D12DynamicRHI::CreateAliasedD3D12Texture2D

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 655 · prototype

```
FD3D12Texture * FD3D12DynamicRHI::CreateAliasedD3D12Texture2D(FD3D12Texture * SourceTexture)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269270)

<a id="sym-1268227"></a>

## FD3D12DynamicRHI::GetBestSupportedMSAASetting

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 666 · prototype

```
void FD3D12DynamicRHI::GetBestSupportedMSAASetting(DXGI_FORMAT PlatformFormat,uint32 MSAACount,uint32 & OutBestMSAACount,uint32 & OutMSAAQualityLevels)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267962)

Комментарий исходника

```
Gets the best supported MSAA settings from the provided MSAA count to check against.

@param PlatformFormat		The format of the texture being created
@param MSAACount				The MSAA count to check against.
@param OutBestMSAACount		The best MSAA count that is suppored.  Could be smaller than MSAACount if it is not supported
@param OutMSAAQualityLevels	The number MSAA quality levels for the best msaa count supported
```

<a id="sym-1268228"></a>

## FD3D12DynamicRHI::GetStagingTexture

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 676 · prototype

```
TRefCountPtr<FD3D12Resource> FD3D12DynamicRHI::GetStagingTexture(FRHITexture * TextureRHI,FIntRect InRect,FIntRect & OutRect,FReadSurfaceDataFlags InFlags,D3D12_PLACED_SUBRESOURCE_FOOTPRINT & readBackHeapDesc,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268546)

Комментарий исходника

```
Returns a pointer to a texture resource that can be used for CPU reads.
Note: the returned resource could be the original texture or a new temporary texture.
@param TextureRHI - Source texture to create a staging texture from.
@param InRect - rectangle to 'stage'.
@param StagingRectOUT - parameter is filled with the rectangle to read from the returned texture.
@return The CPU readable Texture object.
```

<a id="sym-1268229"></a>

## FD3D12DynamicRHI::ReadSurfaceDataNoMSAARaw

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 678 · prototype

```
void FD3D12DynamicRHI::ReadSurfaceDataNoMSAARaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268548)

<a id="sym-1268230"></a>

## FD3D12DynamicRHI::ReadSurfaceDataMSAARaw

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 680 · prototype

```
void FD3D12DynamicRHI::ReadSurfaceDataMSAARaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268551)

<a id="sym-1268231"></a>

## FD3D12DynamicRHI::GetRHIDevice

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 683 · prototype

```
FD3D12Device * FD3D12DynamicRHI::GetRHIDevice(uint32 GPUIndex) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267915)

Комментарий исходника

```
This should only be called by Dynamic RHI member functions
```

<a id="sym-1268232"></a>

## FD3D12DynamicRHI::SetupD3D12Debug

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 685 · prototype

```
void FD3D12DynamicRHI::SetupD3D12Debug()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267964)

<a id="sym-1268233"></a>

## FD3D12DynamicRHI::ProcessDeferredDeletionQueue_Platform

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 691 · prototype

```
void FD3D12DynamicRHI::ProcessDeferredDeletionQueue_Platform()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269998)

<a id="sym-1268234"></a>

## FD3D12DynamicRHI::InitializeDeviceAgnosticVendorAPI

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 694 · prototype

```
void FD3D12DynamicRHI::InitializeDeviceAgnosticVendorAPI()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269980)

<a id="sym-1268235"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 698 · prototype

```
ENUM_CLASS_FLAGS(FD3D12DynamicRHI::EQueueStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1268236"></a>

## FD3D12DynamicRHIModule::FD3D12DynamicRHIModule

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 705 · function

```
FD3D12DynamicRHIModule::FD3D12DynamicRHIModule()
```

AST · строки 705–707

```
706 Пустое тело функции.
```

<a id="sym-1268237"></a>

## FD3D12DynamicRHIModule::~FD3D12DynamicRHIModule

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 709 · prototype

```
FD3D12DynamicRHIModule::~FD3D12DynamicRHIModule()
```

Явное объявление · строки 709–709

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268238"></a>

## FD3D12DynamicRHIModule::SupportsDynamicReloading

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 712 · function

```
bool FD3D12DynamicRHIModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 712–712

```
712 Возвращает false
```

<a id="sym-1268239"></a>

## FD3D12DynamicRHIModule::StartupModule

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 713 · prototype

```
void FD3D12DynamicRHIModule::StartupModule()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269972)

<a id="sym-1268240"></a>

## FD3D12DynamicRHIModule::ShutdownModule

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 714 · prototype

```
void FD3D12DynamicRHIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269973)

<a id="sym-1268241"></a>

## FD3D12DynamicRHIModule::IsSupported

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 717 · function

```
bool FD3D12DynamicRHIModule::IsSupported()
```

Возвращает результат IsSupported с аргументами ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–717

```
717 Возвращает IsSupported(ERHIFeatureLevel::SM5)
```

<a id="sym-1268242"></a>

## FD3D12DynamicRHIModule::IsSupported

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 718 · prototype

```
bool FD3D12DynamicRHIModule::IsSupported(ERHIFeatureLevel::Type RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269966)

<a id="sym-1268243"></a>

## FD3D12DynamicRHIModule::CreateRHI

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 719 · prototype

```
FDynamicRHI * FD3D12DynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269971)

<a id="sym-1268244"></a>

## FD3D12DynamicRHIModule::FindAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 731 · prototype

```
void FD3D12DynamicRHIModule::FindAdapter()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269970)

Комментарий исходника

```
set MaxSupportedFeatureLevel and ChosenAdapter
```

<a id="sym-1268245"></a>

## FScopedResourceBarrier::FScopedResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 746 · function

```
FScopedResourceBarrier::FScopedResourceBarrier(FD3D12ContextCommon & InContext,const FD3D12Resource * InResource,ED3D12Access InBeforeD3D12Access,ED3D12Access InDesiredD3D12Access,uint32 InSubresource)
```

AST · строки 746–772

```
752 Инициализирует — : Context(InContext) , pResource(InResource) , BeforeD3D12Access(InBeforeD3D12Access) , DesiredD3D12Access(InDesiredD3D12Access) , Subresource (InSubresource) , bRestoreState(false)
759 Вызывает check(IsValidAccess(DesiredD3D12Access))
760 Вызывает check(DesiredD3D12Access != ED3D12Access::Unknown)
762 Объявляет — const bool bBeforED3D12AccessIsKnown = BeforeD3D12Access != ED3D12Access::Unknown;
763 Если (!pResource->RequiresResourceStateTracking() || bBeforED3D12AccessIsKnown)
765   Записывает в BeforeD3D12Access значение bBeforED3D12AccessIsKnown ? BeforeD3D12Access : pResource->GetDefaultAccess()
766   Вызывает check(IsValidAccess(BeforeD3D12Access))
767   Вызывает check(BeforeD3D12Access != ED3D12Access::Unknown)
769   Вызывает Context.AddBarrier(pResource, BeforeD3D12Access, DesiredD3D12Access, Subresource)
770   Записывает в bRestoreState значение true
```

<a id="sym-1268246"></a>

## FScopedResourceBarrier::FScopedResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 774 · function

```
FScopedResourceBarrier::FScopedResourceBarrier(FD3D12ContextCommon & InContext,const FD3D12Resource * InResource,ED3D12Access InDesiredD3D12Access,uint32 InSubresource)
```

AST · строки 774–785

```
779 Инициализирует — : FScopedResourceBarrier( InContext, InResource, ED3D12Access::Unknown, InDesiredD3D12Access, InSubresource)
785 Пустое тело функции.
```

<a id="sym-1268247"></a>

## FScopedResourceBarrier::~FScopedResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 787 · function

```
FScopedResourceBarrier::~FScopedResourceBarrier()
```

AST · строки 787–793

```
789 Если (bRestoreState)
791   Вызывает Context.AddBarrier(pResource, DesiredD3D12Access, BeforeD3D12Access, Subresource)
```

<a id="sym-1268248"></a>

## LexToString

Source/Runtime/D3D12RHI/Private/D3D12RHIPrivate.h, строка 797 · prototype

```
const TCHAR * LexToString(DXGI_FORMAT Format)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267966)

Комментарий исходника

```
Returns the given format as a string. Unsupported formats are treated as DXGI_FORMAT_UNKNOWN.
```

<a id="sym-1268249"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 33 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAGS)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-1268250"></a>

## GetRayTracingAccelerationStructureBuildFlags

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 153 · prototype

```
ERayTracingAccelerationStructureFlags GetRayTracingAccelerationStructureBuildFlags(const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268389)

<a id="sym-1268251"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 156 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS_EX)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-1268252"></a>

## RegisterD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 160 · function

```
void RegisterD3D12RayTracingGeometry(FD3D12RayTracingGeometry * Geometry)
```

Границы Ctags · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1268253"></a>

## UnregisterD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 161 · function

```
void UnregisterD3D12RayTracingGeometry(FD3D12RayTracingGeometry * Geometry)
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1268254"></a>

## FD3D12RayTracingGeometryTracker::GetGeometrySize

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 170 · function

```
uint64 FD3D12RayTracingGeometryTracker::GetGeometrySize(FD3D12RayTracingGeometry & Geometry)
```

AST · строки 170–180

```
172 Если (Geometry.AccelerationStructureCompactedSize != 0)
174   Возвращает Geometry.AccelerationStructureCompactedSize
176 Иначе
178   Возвращает Geometry.SizeInfo.ResultSize
```

<a id="sym-1268255"></a>

## FD3D12RayTracingGeometryTracker::Add

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 182 · function

```
void FD3D12RayTracingGeometryTracker::Add(FD3D12RayTracingGeometry * Geometry)
```

AST · строки 182–191

```
184 Объявляет — uint64 BLASSize = GetGeometrySize(*Geometry);
186 Объявляет — FScopeLock Lock(&CS);
187 Вызывает Geometries.Add(Geometry)
188 Обновляет TotalBLASSize операцией += с BLASSize
190 Записывает в MaxTotalBLASSize значение FMath::Max(MaxTotalBLASSize, TotalBLASSize)
```

<a id="sym-1268256"></a>

## FD3D12RayTracingGeometryTracker::Remove

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 193 · function

```
void FD3D12RayTracingGeometryTracker::Remove(FD3D12RayTracingGeometry * Geometry)
```

AST · строки 193–201

```
195 Объявляет — uint64 BLASSize = GetGeometrySize(*Geometry);
197 Объявляет — FScopeLock Lock(&CS);
198 Вызывает Geometries.Remove(Geometry)
200 Обновляет TotalBLASSize операцией -= с BLASSize
```

<a id="sym-1268257"></a>

## GetD3D12RayTracingGeometryTracker

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 204 · function

```
FD3D12RayTracingGeometryTracker & GetD3D12RayTracingGeometryTracker()
```

Границы Ctags · строки 204–208

```
206 Объявляет — static FD3D12RayTracingGeometryTracker Instance;
207 Возвращает Instance
```

<a id="sym-1268258"></a>

## DumpRayTracingGeometries

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 216 · function

```
void DumpRayTracingGeometries(EDumpRayTracingGeometryMode Mode,int32 NumEntriesToShow,const FString & NameFilter,bool bCSV,FBufferedOutputDevice & BufferedOutput)
```

AST с фрагментами · строки 216–342

```
218 Объявляет — FD3D12RayTracingGeometryTracker& Tracker = GetD3D12RayTracingGeometryTracker();
219 Объявляет — FScopeLock Lock(&Tracker.CS);
221 Объявляет — auto GetGeometrySize = [](FD3D12RayTracingGeometry& Geometry) { if (Geometry.AccelerationStructureCompactedSize != 0) { return Geometry.AccelerationStructureCompactedSize; } else { return Geometry.SizeInfo.ResultSize; } };
233 Объявляет — TArray<FD3D12RayTracingGeometry*> Geometries = Tracker.Geometries.Array();
234 Вызывает Geometries.Sort([GetGeometrySize](FD3D12RayTracingGeometry& A, FD3D12RayTracingGeometry& B) { return GetGeometrySize(A) > GetGeometrySize(B); })
239 Объявляет — FName CategoryName("D3D12RayTracing");
240 Объявляет — uint64 TotalSizeBytes = 0;
241 Объявляет — uint64 TopSizeBytes = 0;
242 Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Tracked FD3D12RayTracingGeometry objects"))
244 Если (NumEntriesToShow < 0 || NumEntriesToShow > Geometries.Num())
246   Записывает в NumEntriesToShow значение Geometries.Num()
249 Если (NumEntriesToShow != Geometries.Num())
251   Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Showing %d out of %d"), NumEntriesToShow, Geometries.Num())
254 Объявляет — auto ShouldShow = [&NameFilter](FD3D12RayTracingGeometry* Entry) { if (NameFilter.IsEmpty()) { return true; } FString DebugName = Entry->DebugName.ToString(); if (DebugName.Find(NameFilter, ESearchCase::IgnoreCase) != INDEX_NONE) { return true; } else { return false; } };
272 Объявляет — FArchive* CSVFile{ nullptr };
273 Если (bCSV)
275   Объявляет — const FString Filename = FString::Printf(TEXT("%sd3d12DumpRayTracingGeometries-%s.csv"), *FPaths::ProfilingDir(), *FDateTime::Now().ToString());
276   Записывает в CSVFile значение IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead)
278   Объявляет — const TCHAR* Header = TEXT("Name,Size (MBs),Prims,Segments,Compaction,Update,MarkedForDelete\n");
279   Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(Header), FPlatformString::Strlen(Header))
282 Объявляет — int32 ShownEntries = 0;
283 Цикл — for (int32 i=0; i< Geometries.Num(); ++i)
285   Объявляет — FD3D12RayTracingGeometry* Geometry = Geometries[i];
286   Объявляет — uint64 SizeBytes = GetGeometrySize(*Geometry);
288   Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(Geometry->Initializer);
290   Если (ShownEntries < NumEntriesToShow && ShouldShow(Geometry))
292     Если (bCSV)
294       Объявляет — const FString Row = FString::Printf(TEXT("%s,%.3f,%d,%d,%d,%d,%d\n"), !Geometry->DebugName.IsNone() ? *Geometry->DebugName.ToString() : TEXT("*UNKNOWN*"), SizeBytes / double(1 << 20), Geometry->Initializer.TotalPrimitiveCount, Geometry->Initializer.Segments.Num(), (int32)EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction), (int32)EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate), !Geometry->IsValid());
302       Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
304     Иначе
306       Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Name: %s - Size: %.3f MB - Prims: %d - Segments: %d -  Compaction: %d - Update: %d"), !Geometry->DebugName.IsNone() ? *Geometry->DebugName.ToString() : TEXT("*UNKNOWN*"), SizeBytes / double(1 << 20), Geometry->Initializer.TotalPrimitiveCount, Geometry->Initializer.Segments.Num(), (int32)EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction), (int32)EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
314     Обновляет TopSizeBytes операцией += с SizeBytes
315     Операция — ++ShownEntries
318   Обновляет TotalSizeBytes операцией += с SizeBytes
321 Если (bCSV)
323   Операция — delete CSVFile
324   Записывает в CSVFile значение nullptr
326 Иначе
328   Объявляет — double TotalSizeF = double(TotalSizeBytes) / double(1 << 20);
329   Объявляет — double TopSizeF = double(TopSizeBytes) / double(1 << 20);
331   Если (ShownEntries != Geometries.Num() && ShownEntries)
333     Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Use command `D3D12.DumpRayTracingGeometries all/N [name]` to dump all or N objects. ") TEXT("Optionally add 'name' to filter entries, such as 'skm_'."))
336     Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Shown %d entries. Size: %.3f MB (%.2f%% of total)"), ShownEntries, TopSizeF, 100.0 * TopSizeF / TotalSizeF)
340   Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Total size: %.3f MB"), TotalSizeF)
```

<a id="sym-1268259"></a>

## DumpRayTracingGeometries::__anon801d06550102

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 222 · function

```
DumpRayTracingGeometries::__anon801d06550102(FD3D12RayTracingGeometry& Geometry)
```

Лямбда AST · строки 222–231

```
221 Захват лямбды — []
223 Если (Geometry.AccelerationStructureCompactedSize != 0)
225   Возвращает Geometry.AccelerationStructureCompactedSize
227 Иначе
229   Возвращает Geometry.SizeInfo.ResultSize
```

<a id="sym-1268260"></a>

## DumpRayTracingGeometries::__anon801d06550202

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 235 · function

```
DumpRayTracingGeometries::__anon801d06550202(FD3D12RayTracingGeometry& A, FD3D12RayTracingGeometry& B)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [GetGeometrySize]
236 Возвращает GetGeometrySize(A) > GetGeometrySize(B)
```

<a id="sym-1268261"></a>

## DumpRayTracingGeometries::__anon801d06550302

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 255 · function

```
DumpRayTracingGeometries::__anon801d06550302(FD3D12RayTracingGeometry* Entry)
```

Лямбда AST · строки 255–270

```
254 Захват лямбды — [&NameFilter]
256 Если (NameFilter.IsEmpty())
258   Возвращает true
261 Объявляет — FString DebugName = Entry->DebugName.ToString();
262 Если (DebugName.Find(NameFilter, ESearchCase::IgnoreCase) != INDEX_NONE)
264   Возвращает true
266 Иначе
268   Возвращает false
```

<a id="sym-1268262"></a>

## __anon801d06550402

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 348 · function

```
__anon801d06550402(const TArray<FString>& Args, UWorld*, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 348–378

```
347 Захват лямбды — []
350 Объявляет — EDumpRayTracingGeometryMode Mode = EDumpRayTracingGeometryMode::Top;
351 Объявляет — int32 NumEntriesToShow = 50;
352 Объявляет — bool bCSV = false;
354 Объявляет — FString NameFilter;
356 Если (Args.Num())
358   Если (Args[0] == TEXT("all"))
360     Записывает в Mode значение EDumpRayTracingGeometryMode::All
361     Записывает в NumEntriesToShow значение -1
363   Иначе
363     Если (FCString::IsNumeric(*Args[0]))
365       Записывает в Mode значение EDumpRayTracingGeometryMode::Top
366       Вызывает LexFromString(NumEntriesToShow, *Args[0])
369   Если (Args.Num() > 1)
371     Записывает в NameFilter значение Args[1]
375 Объявляет — FBufferedOutputDevice BufferedOutput;
376 Вызывает DumpRayTracingGeometries(Mode, NumEntriesToShow, NameFilter, bCSV, BufferedOutput)
377 Вызывает BufferedOutput.RedirectTo(OutputDevice)
```

<a id="sym-1268263"></a>

## __anon801d06550502

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 385 · function

```
__anon801d06550502(const TArray<FString>& Args, UWorld*, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 385–395

```
384 Захват лямбды — []
387 Объявляет — EDumpRayTracingGeometryMode Mode = EDumpRayTracingGeometryMode::All;
388 Объявляет — int32 NumEntriesToShow = -1;
389 Объявляет — bool bCSV = true;
390 Объявляет — FString NameFilter;
392 Объявляет — FBufferedOutputDevice BufferedOutput;
393 Вызывает DumpRayTracingGeometries(Mode, NumEntriesToShow, NameFilter, bCSV, BufferedOutput)
394 Вызывает BufferedOutput.RedirectTo(OutputDevice)
```

<a id="sym-1268264"></a>

## RegisterD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 397 · function

```
void RegisterD3D12RayTracingGeometry(FD3D12RayTracingGeometry * Geometry)
```

AST · строки 397–400

```
399 Вызывает GetD3D12RayTracingGeometryTracker().Add(Geometry)
```

<a id="sym-1268265"></a>

## UnregisterD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 401 · function

```
void UnregisterD3D12RayTracingGeometry(FD3D12RayTracingGeometry * Geometry)
```

AST · строки 401–404

```
403 Вызывает GetD3D12RayTracingGeometryTracker().Remove(Geometry)
```

<a id="sym-1268266"></a>

## ShouldRunRayTracingGPUValidation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 412 · function

```
bool ShouldRunRayTracingGPUValidation()
```

AST · строки 412–417

```
415 Объявляет — const bool bSupportsWaveOps = GRHISupportsWaveOperations && RHISupportsWaveOperations(GMaxRHIShaderPlatform);
416 Возвращает GD3D12RayTracingGPUValidation && bSupportsWaveOps
```

<a id="sym-1268267"></a>

## TranslateRayTracingAccelerationStructureFlags

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 419 · function

```
D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS TranslateRayTracingAccelerationStructureFlags(ERayTracingAccelerationStructureFlags Flags)
```

AST · строки 419–441

```
421 Объявляет — uint32 Result = {};
423 Объявляет — auto HandleFlag = [&Flags, &Result](ERayTracingAccelerationStructureFlags Engine, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS Native) { if (EnumHasAllFlags(Flags, Engine)) { Result |= (uint32)Native; EnumRemoveFlags(Flags, Engine); } };
432 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::AllowUpdate, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_UPDATE)
433 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::AllowCompaction, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_ALLOW_COMPACTION)
434 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::FastTrace, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE)
435 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::FastBuild, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_BUILD)
436 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::MinimizeMemory, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_MINIMIZE_MEMORY)
438 Вызывает checkf(!EnumHasAnyFlags(Flags, Flags), TEXT("Some ERayTracingAccelerationStructureFlags entries were not handled"))
440 Возвращает D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS(Result)
```

<a id="sym-1268268"></a>

## TranslateRayTracingAccelerationStructureFlags::__anon801d06550602

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 424 · function

```
TranslateRayTracingAccelerationStructureFlags::__anon801d06550602(ERayTracingAccelerationStructureFlags Engine, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS Native)
```

Лямбда AST · строки 424–430

```
423 Захват лямбды — [&Flags, &Result]
425 Если (EnumHasAllFlags(Flags, Engine))
427   Обновляет Result операцией |= с (uint32)Native
428   Вызывает EnumRemoveFlags(Flags, Engine)
```

<a id="sym-1268269"></a>

## TranslateRayTracingVertexElementType

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 443 · function

```
DXGI_FORMAT TranslateRayTracingVertexElementType(EVertexElementType Type)
```

AST · строки 443–461

```
445 Выбор ветви — switch (Type)
447   Ветка VET_Float4
451   Ветка VET_Float3
452     Возвращает DXGI_FORMAT_R32G32B32_FLOAT
453   Ветка VET_Float2
454     Возвращает DXGI_FORMAT_R32G32_FLOAT
455   Ветка VET_Float1
456     Возвращает DXGI_FORMAT_R32_FLOAT
457   Ветка VET_Half2
458     Возвращает DXGI_FORMAT_R16G16_FLOAT
460 Возвращает DXGI_FORMAT_UNKNOWN
```

<a id="sym-1268270"></a>

## TranslateSegmentToGeometryFlags

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 463 · function

```
D3D12_RAYTRACING_GEOMETRY_FLAGS TranslateSegmentToGeometryFlags(const FRayTracingGeometrySegment & Segment)
```

AST · строки 463–479

```
465 Объявляет — D3D12_RAYTRACING_GEOMETRY_FLAGS Flags = D3D12_RAYTRACING_GEOMETRY_FLAG_NONE;
467 Если (Segment.bForceOpaque)
470   Обновляет Flags операцией |= с D3D12_RAYTRACING_GEOMETRY_FLAG_OPAQUE
473 Если (!Segment.bAllowDuplicateAnyHitShaderInvocation)
476   Обновляет Flags операцией |= с D3D12_RAYTRACING_GEOMETRY_FLAG_NO_DUPLICATE_ANYHIT_INVOCATION
478 Возвращает Flags
```

<a id="sym-1268271"></a>

## FDXILLibrary::FDXILLibrary

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 486 · prototype

```
FDXILLibrary FDXILLibrary::FDXILLibrary()
```

Явное объявление · строки 486–486

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268272"></a>

## FDXILLibrary::InitFromDXIL

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 488 · function

```
void FDXILLibrary::InitFromDXIL(const void * Bytecode,uint32 BytecodeLength,const LPCWSTR * InEntryNames,const LPCWSTR * InExportNames,uint32 NumEntryNames)
```

AST · строки 488–512

```
490 Вызывает check(NumEntryNames != 0)
491 Вызывает check(InEntryNames)
492 Вызывает check(InExportNames)
494 Вызывает EntryNames.SetNum(NumEntryNames)
495 Вызывает ExportNames.SetNum(NumEntryNames)
496 Вызывает ExportDesc.SetNum(NumEntryNames)
498 Цикл — for (uint32 EntryIndex = 0; EntryIndex < NumEntryNames; ++EntryIndex)
500   Записывает в EntryNames[EntryIndex] значение InEntryNames[EntryIndex]
501   Записывает в ExportNames[EntryIndex] значение InExportNames[EntryIndex]
503   Записывает в ExportDesc[EntryIndex].ExportToRename значение *(EntryNames[EntryIndex])
504   Записывает в ExportDesc[EntryIndex].Flags значение D3D12_EXPORT_FLAG_NONE
505   Записывает в ExportDesc[EntryIndex].Name значение *(ExportNames[EntryIndex])
508 Записывает в Desc.DXILLibrary.pShaderBytecode значение Bytecode
509 Записывает в Desc.DXILLibrary.BytecodeLength значение BytecodeLength
510 Записывает в Desc.NumExports значение ExportDesc.Num()
511 Записывает в Desc.pExports значение ExportDesc.GetData()
```

<a id="sym-1268273"></a>

## FDXILLibrary::InitFromDXIL

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 514 · function

```
void FDXILLibrary::InitFromDXIL(const D3D12_SHADER_BYTECODE & ShaderBytecode,LPCWSTR * InEntryNames,LPCWSTR * InExportNames,uint32 NumEntryNames)
```

Передаёт управление InitFromDXIL с аргументами ShaderBytecode.pShaderBytecode, ShaderBytecode.BytecodeLength, InEntryNames, InExportNames, NumEntryNames. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает InitFromDXIL(ShaderBytecode.pShaderBytecode, ShaderBytecode.BytecodeLength, InEntryNames, InExportNames, NumEntryNames)
```

<a id="sym-1268274"></a>

## FDXILLibrary::GetSubobject

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 519 · function

```
D3D12_STATE_SUBOBJECT FDXILLibrary::GetSubobject() const
```

AST · строки 519–525

```
521 Объявляет — D3D12_STATE_SUBOBJECT Subobject = {};
522 Записывает в Subobject.Type значение D3D12_STATE_SUBOBJECT_TYPE_DXIL_LIBRARY
523 Записывает в Subobject.pDesc значение &Desc
524 Возвращает Subobject
```

<a id="sym-1268275"></a>

## CreateRayTracingStateObject

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 537 · function

```
TRefCountPtr<ID3D12StateObject> CreateRayTracingStateObject(ID3D12Device5 * RayTracingDevice,const TArrayView<const FDXILLibrary * > & ShaderLibraries,const TArrayView<LPCWSTR> & Exports,uint32 MaxAttributeSizeInBytes,uint32 MaxPayloadSizeInBytes,const TArrayView<const D3D12_HIT_GROUP_DESC> & HitGroups,const ID3D12RootSignature * GlobalRootSignature,const TArrayView<ID3D12RootSignature * > & LocalRootSignatures,const TArrayView<uint32> & LocalRootSignatureAssociations,const TArrayView<D3D12_EXISTING_COLLECTION_DESC> & ExistingCollections,D3D12_STATE_OBJECT_TYPE StateObjectType)
```

AST · строки 537–718

```
551 Вызывает checkf((LocalRootSignatureAssociations.Num() == 0 && LocalRootSignatures.Num() == 1) || (LocalRootSignatureAssociations.Num() == Exports.Num()), TEXT("There must be exactly one local root signature association per export."))
555 Объявляет — TRefCountPtr<ID3D12StateObject> Result;
563 Объявляет — static constexpr uint32 NumRequiredSubobjects = 5;
565 Объявляет — TArray<D3D12_STATE_SUBOBJECT> Subobjects;
566 Вызывает Subobjects.SetNumUninitialized(NumRequiredSubobjects + ShaderLibraries.Num() + HitGroups.Num() + LocalRootSignatures.Num() + Exports.Num() + ExistingCollections.Num() )
574 Объявляет — TArray<D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION> ExportAssociations;
575 Вызывает ExportAssociations.SetNumUninitialized(Exports.Num())
577 Объявляет — uint32 Index = 0;
579 Объявляет — const uint32 NumExports = Exports.Num();
583 Перебор — for (const FDXILLibrary* Library : ShaderLibraries)
585   Записывает в Subobjects[Index++] значение Library->GetSubobject()
590 Объявляет — D3D12_RAYTRACING_SHADER_CONFIG ShaderConfig = {};
591 Записывает в ShaderConfig.MaxAttributeSizeInBytes значение MaxAttributeSizeInBytes
592 Вызывает check(ShaderConfig.MaxAttributeSizeInBytes <= RAY_TRACING_MAX_ALLOWED_ATTRIBUTE_SIZE)
593 Записывает в ShaderConfig.MaxPayloadSizeInBytes значение MaxPayloadSizeInBytes
595 Объявляет — const uint32 ShaderConfigIndex = Index;
596 Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_SHADER_CONFIG, &ShaderConfig}
600 Объявляет — D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION ShaderConfigAssociation = {};
601 Записывает в ShaderConfigAssociation.NumExports значение Exports.Num()
602 Записывает в ShaderConfigAssociation.pExports значение Exports.GetData()
603 Записывает в ShaderConfigAssociation.pSubobjectToAssociate значение &Subobjects[ShaderConfigIndex]
604 Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_SUBOBJECT_TO_EXPORTS_ASSOCIATION, &ShaderConfigAssociation }
608 Перебор — for (const D3D12_HIT_GROUP_DESC& HitGroupDesc : HitGroups)
610   Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_HIT_GROUP, &HitGroupDesc }
615 Объявляет — D3D12_RAYTRACING_PIPELINE_CONFIG PipelineConfig = {};
616 Записывает в PipelineConfig.MaxTraceRecursionDepth значение RAY_TRACING_MAX_ALLOWED_RECURSION_DEPTH
617 Объявляет — const uint32 PipelineConfigIndex = Index;
618 Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_RAYTRACING_PIPELINE_CONFIG, &PipelineConfig }
622 Объявляет — D3D12_STATE_OBJECT_CONFIG StateObjectConfig = {};
623 Если (GRHISupportsRayTracingPSOAdditions)
625   Записывает в StateObjectConfig.Flags значение D3D12_STATE_OBJECT_FLAG_ALLOW_STATE_OBJECT_ADDITIONS
627 Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_STATE_OBJECT_CONFIG, &StateObjectConfig }
631 Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_GLOBAL_ROOT_SIGNATURE, &GlobalRootSignature }
635 Объявляет — const uint32 LocalRootSignatureBaseIndex = Index;
636 Цикл — for (int32 SignatureIndex = 0; SignatureIndex < LocalRootSignatures.Num(); ++SignatureIndex)
638   Вызывает checkf(LocalRootSignatures[SignatureIndex], TEXT("All local root signatures must be valid"))
639   Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_LOCAL_ROOT_SIGNATURE, &LocalRootSignatures[SignatureIndex] }
644 Цикл — for (int32 ExportIndex = 0; ExportIndex < Exports.Num(); ++ExportIndex)
647   Объявляет — const int32 LocalRootSignatureIndex = LocalRootSignatureAssociations.Num() != 0 ? LocalRootSignatureAssociations[ExportIndex] : 0;
651   Объявляет — D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION& Association = ExportAssociations[ExportIndex];
652   Записывает в Association значение D3D12_SUBOBJECT_TO_EXPORTS_ASSOCIATION{}
653   Записывает в Association.NumExports значение 1
654   Записывает в Association.pExports значение &Exports[ExportIndex]
656   Вызывает check(LocalRootSignatureIndex < LocalRootSignatures.Num())
657   Записывает в Association.pSubobjectToAssociate значение &Subobjects[LocalRootSignatureBaseIndex + LocalRootSignatureIndex]
659   Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_SUBOBJECT_TO_EXPORTS_ASSOCIATION, &ExportAssociations[ExportIndex] }
664 Цикл — for (int32 CollectionIndex = 0; CollectionIndex < ExistingCollections.Num(); ++CollectionIndex)
666   Записывает в Subobjects[Index++] значение D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_EXISTING_COLLECTION, &ExistingCollections[CollectionIndex] }
671 Вызывает checkf(Index == Subobjects.Num(), TEXT("All pipeline subobjects must be initialized."))
675 Объявляет — D3D12_STATE_OBJECT_DESC Desc = {};
676 Записывает в Desc.NumSubobjects значение Index
677 Записывает в Desc.pSubobjects значение &Subobjects[0]
678 Записывает в Desc.Type значение StateObjectType
680 Ветка препроцессора — #if WITH_NVAPI
681   Объявляет — bool bReorderingDisabled = false;
682   Объявляет — bool bClusterOpsDisabled = false;
683   Если (IsRHIDeviceNVIDIA())
686     Объявляет — NvAPI_Status NvapiStatus = NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread(RayTracingDevice, UE_HLSL_SLOT_NV_SHADER_EXTN, UE_HLSL_SPACE_NV_SHADER_EXTN);
687     Записывает в bReorderingDisabled значение bClusterOpsDisabled = ensureMsgf(NvapiStatus == NVAPI_OK, TEXT("NVAPI ERROR %d on setup extensions\n"), NvapiStatus)
691 Объявляет — HRESULT hr = RayTracingDevice->CreateStateObject(&Desc, IID_PPV_ARGS(Result.GetInitReference()));
692 Если (FAILED(hr))
696   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Failed to create raytracing RTPSO - add '-d3ddebug' to the command line to get more info on RTPSO compilation errors from the debug device")
699   Если (hr == DXGI_ERROR_DEVICE_REMOVED || hr == DXGI_ERROR_DEVICE_HUNG)
701     Вызывает VERIFYD3D12RESULT_EX(hr, RayTracingDevice)
705 Ветка препроцессора — #if WITH_NVAPI
706   Если (bReorderingDisabled && bClusterOpsDisabled)
709     Объявляет — NvAPI_Status NvapiStatus = NvAPI_D3D12_SetNvShaderExtnSlotSpaceLocalThread(RayTracingDevice, ~0u, 0);
710     Вызывает checkf(NvapiStatus == NVAPI_OK, TEXT("NVAPI ERROR %d on clear extensions\n"), NvapiStatus)
714 Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingCreatedPipelines)
715 Вызывает INC_DWORD_STAT_BY(STAT_D3D12RayTracingCompiledShaders, NumExports)
717 Возвращает Result
```

<a id="sym-1268276"></a>

## GetShaderHash64

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 720 · function

```
uint64 GetShaderHash64(FRHIRayTracingShader * ShaderRHI)
```

AST · строки 720–723

```
722 Возвращает ShaderRHI->GetHash().Hash
```

<a id="sym-1268277"></a>

## GenerateShaderName

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 727 · function

```
FString GenerateShaderName(const TCHAR * Prefix,uint64 Hash)
```

AST · строки 727–730

```
729 Возвращает FString::Printf(TEXT("%s_%016llx"), Prefix, Hash)
```

<a id="sym-1268278"></a>

## GenerateShaderName

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 732 · function

```
FString GenerateShaderName(FRHIRayTracingShader * ShaderRHI)
```

AST · строки 732–737

```
734 Объявляет — const FD3D12RayTracingShader* Shader = FD3D12DynamicRHI::ResourceCast(ShaderRHI);
735 Объявляет — uint64 ShaderHash = GetShaderHash64(ShaderRHI);
736 Возвращает GenerateShaderName(*(Shader->EntryPoint), ShaderHash)
```

<a id="sym-1268279"></a>

## GetShaderIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 739 · function

```
FD3D12ShaderIdentifier GetShaderIdentifier(ID3D12StateObjectProperties * PipelineProperties,const TCHAR * ExportName)
```

AST · строки 739–748

```
741 Объявляет — const void* ShaderIdData = PipelineProperties->GetShaderIdentifier(ExportName);
742 Вызывает checkf(ShaderIdData, TEXT("Couldn't find requested export in the ray tracing shader pipeline"))
744 Объявляет — FD3D12ShaderIdentifier Result;
745 Вызывает Result.SetData(ShaderIdData)
747 Возвращает Result
```

<a id="sym-1268280"></a>

## GetShaderIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 750 · function

```
FD3D12ShaderIdentifier GetShaderIdentifier(ID3D12StateObject * StateObject,const TCHAR * ExportName)
```

AST · строки 750–757

```
752 Объявляет — TRefCountPtr<ID3D12StateObjectProperties> PipelineProperties;
753 Объявляет — HRESULT QueryInterfaceResult = StateObject->QueryInterface(IID_PPV_ARGS(PipelineProperties.GetInitReference()));
754 Вызывает checkf(SUCCEEDED(QueryInterfaceResult), TEXT("Failed to query pipeline properties from the ray tracing pipeline state object. Result=%08x"), QueryInterfaceResult)
756 Возвращает GetShaderIdentifier(PipelineProperties, ExportName)
```

<a id="sym-1268281"></a>

## FD3D12RayTracingCompactionRequestHandler::FD3D12RayTracingCompactionRequestHandler

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 759 · function

```
FD3D12RayTracingCompactionRequestHandler::FD3D12RayTracingCompactionRequestHandler(FD3D12Device * Device)
```

AST · строки 759–781

```
760 Инициализирует — : FD3D12DeviceChild(Device)
762 Объявляет — const size_t BufferSize = GD3D12RayTracingMaxBatchedCompaction * sizeof(uint64);
764 Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(BufferSize, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
766 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("PostBuildInfoBuffer"), BufferSize, 0, BUF_UnorderedAccess | BUF_SourceCopy) .SetInitialState(ERHIAccess::UAVCompute) .SetGPUMask(FRHIGPUMask::FromIndex(GetParentDevice()->GetGPUIndex()));
771 Записывает в PostBuildInfoBuffer значение GetParentDevice()->GetParentAdapter()->CreateRHIBuffer( ResourceDesc, 8, CreateDesc, ED3D12ResourceStateMode::MultiState, ED3D12Access::UAVCompute )
778 Вызывает SetD3D12ResourceName(PostBuildInfoBuffer->GetResource(), TEXT("PostBuildInfoBuffer"))
780 Записывает в PostBuildInfoStagingBuffer значение RHICreateStagingBuffer()
```

<a id="sym-1268282"></a>

## FD3D12RayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 783 · function

```
void FD3D12RayTracingCompactionRequestHandler::RequestCompact(FD3D12RayTracingGeometry * InRTGeometry)
```

AST · строки 783–794

```
785 Объявляет — uint32 GPUIndex = GetParentDevice()->GetGPUIndex();
786 Вызывает check(InRTGeometry->PerGPUData[GPUIndex].AccelerationStructureBuffer)
787 Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(InRTGeometry->Initializer);
788 Вызывает check(EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction) && EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
792 Объявляет — FScopeLock Lock(&CS);
793 Вызывает PendingRequests.Add(InRTGeometry)
```

<a id="sym-1268283"></a>

## FD3D12RayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 796 · function

```
bool FD3D12RayTracingCompactionRequestHandler::ReleaseRequest(FD3D12RayTracingGeometry * InRTGeometry)
```

AST · строки 796–819

```
798 Объявляет — FScopeLock Lock(&CS);
801 Если (PendingRequests.Remove(InRTGeometry) <= 0)
804   Цикл — for (int32 BLASIndex = 0; BLASIndex < ActiveBLASGPUAddresses.Num(); ++BLASIndex)
806     Если (ActiveRequests[BLASIndex] == InRTGeometry)
808       Записывает в ActiveRequests[BLASIndex] значение nullptr
809       Возвращает true
813   Возвращает false
815 Иначе
817   Возвращает true
```

<a id="sym-1268284"></a>

## FD3D12RayTracingCompactionRequestHandler::Update

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 821 · function

```
void FD3D12RayTracingCompactionRequestHandler::Update(FD3D12CommandContext & Context)
```

AST · строки 821–916

```
823 Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT/Compaction"))
824 Объявляет — FScopeLock Lock(&CS);
827 Объявляет — uint32 GPUIndex = GetParentDevice()->GetGPUIndex();
829 Если (ActiveBLASGPUAddresses.Num() > 0)
832   Если (PostBuildInfoBufferReadbackSyncPoint && !PostBuildInfoBufferReadbackSyncPoint->IsComplete())
834     Завершает вызов без значения
838   Объявляет — uint64* SizesAfterCompaction = (uint64*)PostBuildInfoStagingBuffer->Lock(0, ActiveBLASGPUAddresses.Num() * sizeof(uint64));
839   Цикл — for (int32 BLASIndex = 0; BLASIndex < ActiveBLASGPUAddresses.Num(); ++BLASIndex)
841     Если (ActiveRequests[BLASIndex] != nullptr)
843       Вызывает ActiveRequests[BLASIndex]->CompactAccelerationStructure(Context, GPUIndex, SizesAfterCompaction[BLASIndex])
846   Вызывает PostBuildInfoStagingBuffer->Unlock()
849   Записывает в PostBuildInfoBufferReadbackSyncPoint значение nullptr
850   Вызывает ActiveRequests.Empty(ActiveRequests.Num())
851   Вызывает ActiveBLASGPUAddresses.Empty(ActiveBLASGPUAddresses.Num())
855 Перебор — for (FD3D12RayTracingGeometry* RTGeometry : PendingRequests)
857   Вызывает ActiveRequests.Add(RTGeometry)
859   Объявляет — FD3D12ResourceLocation& ResourceLocation = RTGeometry->PerGPUData[GPUIndex].AccelerationStructureBuffer.GetReference()->ResourceLocation;
860   Вызывает ActiveBLASGPUAddresses.Add(ResourceLocation.GetGPUVirtualAddress())
862   Вызывает Context.UpdateResidency(ResourceLocation.GetResource())
865   Если (ActiveRequests.Num() >= GD3D12RayTracingMaxBatchedCompaction)
867     Выходит из ближайшего цикла или switch — break;
872 Если (ActiveRequests.Num() > 0)
875   Вызывает PendingRequests.RemoveAt(0, ActiveRequests.Num(), EAllowShrinking::No)
877   Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC PostBuildInfoDesc = {};
878   Записывает в PostBuildInfoDesc.DestBuffer значение PostBuildInfoBuffer->ResourceLocation.GetGPUVirtualAddress()
879   Записывает в PostBuildInfoDesc.InfoType значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_COMPACTED_SIZE
886   Вызывает Context.AddGlobalBarrier( ED3D12Access::BVHWrite, ED3D12Access::BVHRead)
890   Вызывает Context.UpdateResidency(PostBuildInfoBuffer->GetResource())
893   Вызывает Context.FlushResourceBarriers()
896   Вызывает Context.RayTracingCommandList()->EmitRaytracingAccelerationStructurePostbuildInfo(&PostBuildInfoDesc, ActiveBLASGPUAddresses.Num(), ActiveBLASGPUAddresses.GetData())
899   Вызывает Context.AddBarrier( PostBuildInfoBuffer->GetResource(), ED3D12Access::UAVCompute, ED3D12Access::CopySrc, 0)
905   Вызывает Context.RHICopyToStagingBuffer(PostBuildInfoBuffer, PostBuildInfoStagingBuffer, 0, sizeof(uint64) * ActiveBLASGPUAddresses.Num())
907   Вызывает Context.AddBarrier( PostBuildInfoBuffer->GetResource(), ED3D12Access::CopySrc, ED3D12Access::UAVCompute, 0)
914   Записывает в PostBuildInfoBufferReadbackSyncPoint значение Context.GetContextSyncPoint()
```

<a id="sym-1268285"></a>

## FD3D12RayTracingPipelineCache::FD3D12RayTracingPipelineCache

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 926 · function

```
FD3D12RayTracingPipelineCache FD3D12RayTracingPipelineCache::FD3D12RayTracingPipelineCache(FD3D12Adapter * Adapter)
```

AST · строки 926–945

```
927 Инициализирует — : FD3D12AdapterChild(Adapter) , DefaultLocalRootSignature(Adapter)
931 Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT/PipelineCache"))
932 Объявляет — D3D12_VERSIONED_ROOT_SIGNATURE_DESC LocalRootSignatureDesc = {};
933 Если (GetParentAdapter()->GetRootSignatureVersion() >= D3D_ROOT_SIGNATURE_VERSION_1_1)
935   Записывает в LocalRootSignatureDesc.Version значение D3D_ROOT_SIGNATURE_VERSION_1_1
936   Обновляет LocalRootSignatureDesc.Desc_1_1.Flags операцией |= с D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE
938 Иначе
940   Записывает в LocalRootSignatureDesc.Version значение D3D_ROOT_SIGNATURE_VERSION_1_0
941   Обновляет LocalRootSignatureDesc.Desc_1_0.Flags операцией |= с D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE
944 Вызывает DefaultLocalRootSignature.Init(LocalRootSignatureDesc, RS_RayTracingLocal)
```

<a id="sym-1268286"></a>

## FD3D12RayTracingPipelineCache::~FD3D12RayTracingPipelineCache

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 947 · function

```
FD3D12RayTracingPipelineCache::~FD3D12RayTracingPipelineCache()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 947–950

```
949 Вызывает Reset()
```

<a id="sym-1268287"></a>

## FD3D12RayTracingPipelineCache::FKey::operator ==

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 960 · function

```
bool FD3D12RayTracingPipelineCache::FKey::operator ==(const FKey & Other) const
```

AST · строки 960–967

```
962 Возвращает ShaderHash == Other.ShaderHash && MaxAttributeSizeInBytes == Other.MaxAttributeSizeInBytes && MaxPayloadSizeInBytes == Other.MaxPayloadSizeInBytes && GlobalRootSignature == Other.GlobalRootSignature && LocalRootSignature == Other.LocalRootSignature
```

<a id="sym-1268288"></a>

## FD3D12RayTracingPipelineCache::GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 969 · function

```
uint32 FD3D12RayTracingPipelineCache::GetTypeHash(const FKey & Key)
```

AST · строки 969–972

```
971 Возвращает Key.ShaderHash
```

<a id="sym-1268289"></a>

## FD3D12RayTracingPipelineCache::FEntry::FEntry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 987 · prototype

```
FD3D12RayTracingPipelineCache::FEntry::FEntry()
```

Явное объявление · строки 987–987

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268290"></a>

## FD3D12RayTracingPipelineCache::FEntry::FEntry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 988 · prototype

```
FD3D12RayTracingPipelineCache::FEntry::FEntry(FEntry && Other)
```

Явное объявление · строки 988–988

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268291"></a>

## FD3D12RayTracingPipelineCache::FEntry::FEntry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 990 · prototype

```
FD3D12RayTracingPipelineCache::FEntry::FEntry(const FEntry &)
```

Явное объявление · строки 990–990

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1268292"></a>

## FD3D12RayTracingPipelineCache::FEntry::operator =

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 991 · prototype

```
FEntry & FD3D12RayTracingPipelineCache::FEntry::operator =(const FEntry &)
```

Явное объявление · строки 991–991

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1268293"></a>

## FD3D12RayTracingPipelineCache::FEntry::operator =

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 992 · prototype

```
FEntry & FD3D12RayTracingPipelineCache::FEntry::operator =(FEntry && Other)
```

Явное объявление · строки 992–992

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1268294"></a>

## FD3D12RayTracingPipelineCache::FEntry::GetCollectionDesc

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 994 · function

```
D3D12_EXISTING_COLLECTION_DESC FD3D12RayTracingPipelineCache::FEntry::GetCollectionDesc()
```

AST · строки 994–1007

```
996 Вызывает check(bDeserialized || (CompileEvent.IsValid() && CompileEvent->IsComplete()))
997 Вызывает check(StateObject)
998 Если (StateObject == nullptr)
1000   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Trying to add a raytracing state collection which failed to compile to a RTPSO collection.")
1003 Объявляет — D3D12_EXISTING_COLLECTION_DESC Result = {};
1004 Записывает в Result.pExistingCollection значение StateObject
1006 Возвращает Result
```

<a id="sym-1268295"></a>

## FD3D12RayTracingPipelineCache::FEntry::GetPrimaryExportNameChars

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1009 · function

```
const TCHAR * FD3D12RayTracingPipelineCache::FEntry::GetPrimaryExportNameChars()
```

AST · строки 1009–1013

```
1011 Вызывает checkf(ExportNames.Num()!=0, TEXT("This ray tracing shader collection does not export any symbols."))
1012 Возвращает *(ExportNames[0])
```

<a id="sym-1268296"></a>

## FD3D12RayTracingPipelineCache::GetCollectionTypeName

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1033 · function

```
const TCHAR * FD3D12RayTracingPipelineCache::GetCollectionTypeName(ECollectionType Type)
```

AST · строки 1033–1050

```
1035 Выбор ветви — switch (Type)
1037   Ветка ECollectionType::Unknown
1038     Возвращает TEXT("Unknown")
1039   Ветка ECollectionType::RayGen
1040     Возвращает TEXT("RayGen")
1041   Ветка ECollectionType::Miss
1042     Возвращает TEXT("Miss")
1043   Ветка ECollectionType::HitGroup
1044     Возвращает TEXT("HitGroup")
1045   Ветка ECollectionType::Callable
1046     Возвращает TEXT("Callable")
1047   Ветка default
1048     Возвращает TEXT("")
```

<a id="sym-1268297"></a>

## FD3D12RayTracingPipelineCache::FShaderCompileTask::FShaderCompileTask

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1058 · function

```
FShaderCompileTask FD3D12RayTracingPipelineCache::FShaderCompileTask::FShaderCompileTask(FEntry & InEntry,FKey InCacheKey,FD3D12Device * InDevice,ECollectionType InCollectionType,bool bInRequired)
```

AST · строки 1058–1071

```
1064 Инициализирует — : Entry(InEntry) , CacheKey(InCacheKey) , Device(InDevice) , RayTracingDevice(InDevice->GetParentAdapter()->GetD3DDevice5()) , CollectionType(InCollectionType) , bRequired(bInRequired)
1070 Пустое тело функции.
```

<a id="sym-1268298"></a>

## FD3D12RayTracingPipelineCache::FShaderCompileTask::GetSubsequentsMode

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1073 · function

```
ESubsequentsMode::Type FD3D12RayTracingPipelineCache::FShaderCompileTask::GetSubsequentsMode()
```

AST · строки 1073–1073

```
1073 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1268299"></a>

## FD3D12RayTracingPipelineCache::FShaderCompileTask::DoTask

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1075 · function

```
void FD3D12RayTracingPipelineCache::FShaderCompileTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1075–1184

```
1077 Вызывает SCOPE_CYCLE_COUNTER(STAT_RTPSO_CompileShader)
1078 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderCompileTask)
1080 Объявляет — uint64 CompileTimeCycles = 0;
1081 Обновляет CompileTimeCycles операцией -= с FPlatformTime::Cycles64()
1083 Объявляет — FD3D12RayTracingShader* Shader = Entry.Shader;
1085 Объявляет — static constexpr uint32 MaxEntryPoints = 3;
1086 Объявляет — TArray<LPCWSTR, TFixedAllocator<MaxEntryPoints>> OriginalEntryPoints;
1087 Объявляет — TArray<LPCWSTR, TFixedAllocator<MaxEntryPoints>> RenamedEntryPoints;
1089 Объявляет — const uint32 NumHitGroups = CollectionType == ECollectionType::HitGroup ? 1 : 0;
1090 Объявляет — const uint64 ShaderHash = CacheKey.ShaderHash;
1091 Объявляет — ID3D12RootSignature* GlobalRootSignature = CacheKey.GlobalRootSignature;
1092 Объявляет — ID3D12RootSignature* LocalRootSignature = CacheKey.LocalRootSignature;
1093 Объявляет — const uint32 DefaultLocalRootSignatureIndex = 0;
1094 Объявляет — uint32 MaxAttributeSizeInBytes = CacheKey.MaxAttributeSizeInBytes;
1095 Объявляет — uint32 MaxPayloadSizeInBytes = CacheKey.MaxPayloadSizeInBytes;
1097 Объявляет — D3D12_HIT_GROUP_DESC HitGroupDesc = {};
1099 Если (CollectionType == ECollectionType::HitGroup)
1101   Записывает в HitGroupDesc.HitGroupExport значение Entry.GetPrimaryExportNameChars()
1102   Записывает в HitGroupDesc.Type значение Shader->IntersectionEntryPoint.IsEmpty() ? D3D12_HIT_GROUP_TYPE_TRIANGLES : D3D12_HIT_GROUP_TYPE_PROCEDURAL_PRIMITIVE
1105   Объявляет — const FString& ExportName = Entry.ExportNames.Add_GetRef(GenerateShaderName(TEXT("CHS"), ShaderHash));
1107   Записывает в HitGroupDesc.ClosestHitShaderImport значение *ExportName
1109   Вызывает OriginalEntryPoints.Add(*(Shader->EntryPoint))
1110   Вызывает RenamedEntryPoints.Add(*ExportName)
1113   Если (!Shader->AnyHitEntryPoint.IsEmpty())
1115     Объявляет — const FString& ExportName = Entry.ExportNames.Add_GetRef(GenerateShaderName(TEXT("AHS"), ShaderHash));
1117     Записывает в HitGroupDesc.AnyHitShaderImport значение *ExportName
1119     Вызывает OriginalEntryPoints.Add(*(Shader->AnyHitEntryPoint))
1120     Вызывает RenamedEntryPoints.Add(*ExportName)
1123   Если (!Shader->IntersectionEntryPoint.IsEmpty())
1125     Объявляет — const FString& ExportName = Entry.ExportNames.Add_GetRef(GenerateShaderName(TEXT("IS"), ShaderHash));
1127     Записывает в HitGroupDesc.IntersectionShaderImport значение *ExportName
1129     Вызывает OriginalEntryPoints.Add(*(Shader->IntersectionEntryPoint))
1130     Вызывает RenamedEntryPoints.Add(*ExportName)
1133 Иначе
1135   Вызывает checkf(CollectionType == ECollectionType::Miss || CollectionType == ECollectionType::RayGen || CollectionType == ECollectionType::Callable, TEXT("Unexpected RT shader collection type"))
1137   Вызывает OriginalEntryPoints.Add(*(Shader->EntryPoint))
1138   Вызывает RenamedEntryPoints.Add(Entry.GetPrimaryExportNameChars())
1143 Вызывает check(Entry.ExportNames.Num() <= Entry.MaxExports)
1145 Объявляет — FDXILLibrary Library;
1146 Вызывает Library.InitFromDXIL(Shader->GetShaderBytecode(), OriginalEntryPoints.GetData(), RenamedEntryPoints.GetData(), OriginalEntryPoints.Num())
1148 Объявляет — const FDXILLibrary* LibraryPtr = &Library;
1150 Записывает в Entry.StateObject значение CreateRayTracingStateObject( RayTracingDevice, MakeArrayView(&LibraryPtr, 1), RenamedEntryPoints, MaxAttributeSizeInBytes, MaxPayloadSizeInBytes, MakeArrayView(&HitGroupDesc, NumHitGroups), GlobalRootSignature, MakeArrayView(&LocalRootSignature, 1), {}, // LocalRootSignatureAssociations (single RS will be used for all exports since this is null) {}, // ExistingCollections D3D12_STATE_OBJECT_TYPE_COLLECTION)
1163 Если (Entry.StateObject)
1165   Вызывает Device->GetRayTracingPipelineInfo(Entry.StateObject, &Entry.PipelineInfo)
1168   Записывает в Entry.Identifier значение GetShaderIdentifier(Entry.StateObject, Entry.GetPrimaryExportNameChars())
1170 Иначе
1170   Если (bRequired)
1172     Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Failed to create a required RTPSO pipeline state collection")
1175 Обновляет CompileTimeCycles операцией += с FPlatformTime::Cycles64()
1177 Записывает в Entry.CompileTimeMS значение float(FPlatformTime::ToMilliseconds64(CompileTimeCycles))
1179 Если (Entry.CompileTimeMS >= 1000.0f)
1182   Вызывает UE_LOGF(LogD3D12RHI, Log, "Compiled %ls for RTPSO in %.2f ms.", OriginalEntryPoints[0], Entry.CompileTimeMS)
```

<a id="sym-1268300"></a>

## FD3D12RayTracingPipelineCache::FShaderCompileTask::GetStatId

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1186 · function

```
TStatId FD3D12RayTracingPipelineCache::FShaderCompileTask::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_RTPSO_CompileShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1186–1189

```
1188 Возвращает GET_STATID(STAT_RTPSO_CompileShader)
```

<a id="sym-1268301"></a>

## FD3D12RayTracingPipelineCache::FShaderCompileTask::GetDesiredThread

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1191 · function

```
ENamedThreads::Type FD3D12RayTracingPipelineCache::FShaderCompileTask::GetDesiredThread()
```

AST · строки 1191–1194

```
1193 Возвращает ENamedThreads::AnyHiPriThreadHiPriTask
```

<a id="sym-1268302"></a>

## FD3D12RayTracingPipelineCache::GetOrCompileShader

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1204 · function

```
FEntry * FD3D12RayTracingPipelineCache::GetOrCompileShader(FD3D12Device * Device,FD3D12RayTracingShader * Shader,ID3D12RootSignature * GlobalRootSignature,uint32 MaxAttributeSizeInBytes,uint32 MaxPayloadSizeInBytes,bool bRequired,ECollectionType CollectionType,FGraphEventArray & CompletionList,bool * bOutCacheHit=nullptr)
```

AST · строки 1204–1309

```
1215 Объявляет — FScopeLock Lock(&CriticalSection);
1217 Объявляет — const uint64 ShaderHash = GetShaderHash64(Shader);
1219 Объявляет — ID3D12RootSignature* LocalRootSignature = nullptr;
1220 Если (CollectionType == ECollectionType::RayGen)
1223   Записывает в LocalRootSignature значение DefaultLocalRootSignature.GetRootSignature()
1225 Иначе
1228   Записывает в LocalRootSignature значение Shader->LocalRootSignature->GetRootSignature()
1231 Объявляет — FKey CacheKey;
1232 Записывает в CacheKey.ShaderHash значение ShaderHash
1233 Записывает в CacheKey.MaxAttributeSizeInBytes значение MaxAttributeSizeInBytes
1234 Записывает в CacheKey.MaxPayloadSizeInBytes значение MaxPayloadSizeInBytes
1235 Записывает в CacheKey.GlobalRootSignature значение GlobalRootSignature
1236 Записывает в CacheKey.LocalRootSignature значение LocalRootSignature
1238 Объявляет — FEntry*& FindResult = Cache.FindOrAdd(CacheKey);
1240 Если (FindResult)
1242   Если (bOutCacheHit)
1242     Записывает в *bOutCacheHit значение true
1244 Иначе
1246   Если (bOutCacheHit)
1246     Записывает в *bOutCacheHit значение false
1248   Если (FindResult == nullptr)
1250     Записывает в FindResult значение new FEntry
1253   Объявляет — FEntry& Entry = *FindResult;
1255   Записывает в Entry.CollectionType значение CollectionType
1256   Записывает в Entry.Shader значение Shader
1258   Если (Shader->bPrecompiledPSO)
1260     Объявляет — D3D12_SHADER_BYTECODE Bytecode = Shader->GetShaderBytecode();
1261     Записывает в Entry.StateObject значение Device->DeserializeRayTracingStateObject(Bytecode, GlobalRootSignature)
1262     Если (Entry.StateObject)
1264       Вызывает Device->GetRayTracingPipelineInfo(Entry.StateObject, &Entry.PipelineInfo)
1267     Вызывает checkf(Entry.StateObject != nullptr, TEXT("Failed to deserialize RTPSO"))
1269     Вызывает Entry.ExportNames.Add(Shader->EntryPoint)
1270     Записывает в Entry.Identifier значение GetShaderIdentifier(Entry.StateObject, *Shader->EntryPoint)
1271     Записывает в Entry.bDeserialized значение true
1273   Иначе
1276     Вызывает Entry.ExportNames.Add(GenerateShaderName(GetCollectionTypeName(CollectionType), ShaderHash))
1277     Вызывает checkf(Entry.ExportNames.Num() == 1, TEXT("Primary export name must always be first."))
1281     Записывает в Entry.CompileEvent значение TGraphTask<FShaderCompileTask>::CreateTask().ConstructAndDispatchWhenReady( Entry, CacheKey, Device, CollectionType, bRequired )
1291 Если (FindResult->CompileEvent.IsValid())
1293   Если (!FindResult->CompileEvent->IsComplete())
1295     Вызывает CompletionList.Add(FindResult->CompileEvent)
1298 Иначе
1302   Если (bRequired && FindResult->StateObject == nullptr)
1304     Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Failed to create a required RTPSO collection")
1308 Возвращает FindResult
```

<a id="sym-1268303"></a>

## FD3D12RayTracingPipelineCache::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1311 · function

```
void FD3D12RayTracingPipelineCache::Reset()
```

AST · строки 1311–1321

```
1313 Объявляет — FScopeLock Lock(&CriticalSection);
1315 Перебор — for (auto It : Cache)
1317   Операция — delete It.Value
1320 Вызывает Cache.Reset()
```

<a id="sym-1268304"></a>

## FD3D12RayTracingPipelineCache::GetGlobalRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1323 · function

```
ID3D12RootSignature * FD3D12RayTracingPipelineCache::GetGlobalRootSignature(const FRHIShaderBindingLayout & ShaderBindingLayout)
```

AST · строки 1323–1328

```
1325 Объявляет — FD3D12Adapter* Adapter = GetParentAdapter();
1326 Объявляет — const FD3D12RootSignature* RootSignature = Adapter->GetGlobalRayTracingRootSignature(ShaderBindingLayout);
1327 Возвращает RootSignature->GetRootSignature()
```

<a id="sym-1268305"></a>

## AreBindlessResourcesEnabledForRayTracing

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1337 · function

```
bool AreBindlessResourcesEnabledForRayTracing(FD3D12Adapter * Adapter)
```

AST · строки 1337–1347

```
1339 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1340   Объявляет — FD3D12BindlessDescriptorManager& Manager = Adapter->GetDevice(0)->GetBindlessDescriptorManager();
1341   Если (IsBindlessEnabledForRayTracing(Manager.GetConfiguration()))
1343     Возвращает true
1346 Возвращает false
```

<a id="sym-1268306"></a>

## FD3D12RayTracingShaderBindingTableInternal::WriteData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1353 · function

```
void FD3D12RayTracingShaderBindingTableInternal::WriteData(uint32 WriteOffset,const void * InData,uint32 InDataSize)
```

AST · строки 1353–1361

```
1355 Ветка препроцессора — #if DO_CHECK && DO_GUARD_SLOW
1356   Вызывает Data.RangeCheck(WriteOffset)
1357   Вызывает Data.RangeCheck(WriteOffset + InDataSize - 1)
1360 Вызывает FMemory::Memcpy(Data.GetData() + WriteOffset, InData, InDataSize)
```

<a id="sym-1268307"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1363 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareData(uint32 Offset,const void * InData,uint32 InDataSize)
```

AST · строки 1363–1392

```
1365 Ветка препроцессора — #if DO_CHECK
1366   Объявляет — const uint8* CurrentData = Data.GetData() + Offset;
1367   Объявляет — const uint8* InBytes = static_cast<const uint8*>(InData);
1369   Если (FMemory::Memcmp(CurrentData, InBytes, InDataSize) != 0)
1372     Объявляет — uint32 FirstDiff = 0;
1373     Цикл — for (uint32 i = 0; i < InDataSize; ++i)
1375       Если (CurrentData[i] != InBytes[i])
1377         Записывает в FirstDiff значение i
1378         Выходит из ближайшего цикла или switch — break;
1382     Объявляет — const int32 BytesToDump = FMath::Min<int32>(64, InDataSize - FirstDiff);
1384     Вызывает UE_LOGF(LogD3D12RHI, Error, "CompareData mismatch at buffer offset %u + %u (absolute byte %u), comparing %u bytes. Dumping %d bytes from first diff:", Offset, FirstDiff, Offset + FirstDiff, InDataSize, BytesToDump)
1386     Вызывает UE_LOGF(LogD3D12RHI, Error, "  Current:  %ls", *BytesToHex(CurrentData + FirstDiff, BytesToDump))
1387     Вызывает UE_LOGF(LogD3D12RHI, Error, "  Expected: %ls", *BytesToHex(InBytes + FirstDiff, BytesToDump))
1389     Вызывает ensureMsgf(false, TEXT("SBT CompareData mismatch detected. See above log messages for byte offset and hex dump details."))
```

<a id="sym-1268308"></a>

## FD3D12RayTracingShaderBindingTableInternal::WriteLocalShaderRecord

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1394 · function

```
void FD3D12RayTracingShaderBindingTableInternal::WriteLocalShaderRecord(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

AST · строки 1394–1403

```
1396 Вызывает checkfSlow(OffsetWithinRecord % 4 == 0, TEXT("SBT record parameters must be written on DWORD-aligned boundary"))
1397 Вызывает checkfSlow(InDataSize % 4 == 0, TEXT("SBT record parameters must be DWORD-aligned"))
1398 Вызывает checkfSlow(OffsetWithinRecord + InDataSize <= LocalRecordSizeUnaligned, TEXT("SBT record write request is out of bounds"))
1400 Объявляет — const uint32 WriteOffset = ShaderTableOffset + LocalRecordStride * RecordIndex + OffsetWithinRecord;
1402 Вызывает WriteData(WriteOffset, InData, InDataSize)
```

<a id="sym-1268309"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderRecord

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1405 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderRecord(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

AST · строки 1405–1409

```
1407 Объявляет — const uint32 Offset = ShaderTableOffset + LocalRecordStride * RecordIndex + OffsetWithinRecord;
1408 Вызывает CompareData(Offset, InData, InDataSize)
```

<a id="sym-1268310"></a>

## FD3D12RayTracingShaderBindingTableInternal::UE_NONCOPYABLE

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1413 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::UE_NONCOPYABLE(FD3D12RayTracingShaderBindingTableInternal)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1268311"></a>

## FD3D12RayTracingShaderBindingTableInternal::FD3D12RayTracingShaderBindingTableInternal

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1420 · function

```
FD3D12RayTracingShaderBindingTableInternal::FD3D12RayTracingShaderBindingTableInternal(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer,FD3D12Device * InDevice)
```

AST · строки 1420–1508

```
1421 Инициализирует — : UniqueId(NextUniqueId++)
1423 Вызывает checkf(Initializer.LocalBindingDataSize <= 4096, TEXT("The maximum size of a local root signature is 4KB."))
1424 Вызывает check(Initializer.ShaderBindingMode != ERayTracingShaderBindingMode::Disabled)
1426 Записывает в Device значение InDevice
1428 Записывает в Lifetime значение Initializer.Lifetime
1429 Записывает в HitGroupIndexingMode значение Initializer.HitGroupIndexingMode
1430 Записывает в ShaderBindingMode значение Initializer.ShaderBindingMode
1431 Записывает в NumShaderSlotsPerGeometrySegment значение Initializer.NumShaderSlotsPerGeometrySegment
1433 Объявляет — const uint32 NumHitGroupSlots = Initializer.HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow ? Initializer.NumGeometrySegments * Initializer.NumShaderSlotsPerGeometrySegment : 1;
1435 Записывает в NumMissRecords значение Initializer.NumMissShaderSlots
1436 Записывает в NumHitRecords значение NumHitGroupSlots
1437 Записывает в NumCallableRecords значение Initializer.NumCallableShaderSlots
1439 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
1441   Вызывает checkf(Initializer.LocalBindingDataSize >= sizeof(FD3D12HitGroupSystemParameters), TEXT("All local root signatures are expected to contain ray tracing system root parameters"))
1443   Записывает в LocalRecordSizeUnaligned значение ShaderIdentifierSize + Initializer.LocalBindingDataSize
1444   Записывает в LocalRecordStride значение RoundUpToNextMultiple(LocalRecordSizeUnaligned, D3D12_RAYTRACING_SHADER_RECORD_BYTE_ALIGNMENT)
1448   Объявляет — const bool bNeedsDescriptorCache = (NumHitGroupSlots + Initializer.NumCallableShaderSlots + Initializer.NumMissShaderSlots) * Initializer.LocalBindingDataSize != 0;
1450   Если (bNeedsDescriptorCache)
1454     Если (GD3D12ExplicitViewDescriptorHeapOverflowReported)
1456       Записывает в GD3D12ExplicitViewDescriptorHeapSize значение GD3D12ExplicitViewDescriptorHeapSize * 2
1457       Записывает в GD3D12ExplicitViewDescriptorHeapOverflowReported значение 0
1462     Объявляет — const uint32 NumViewDescriptors = FMath::Min(D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_1, GD3D12ExplicitViewDescriptorHeapSize);
1463     Объявляет — const uint32 NumSamplerDescriptors = D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE;
1465     Записывает в DescriptorCache значение new FD3D12ExplicitDescriptorCache(Device, MaxBindingWorkers)
1466     Вызывает DescriptorCache->Init(0, NumViewDescriptors, NumSamplerDescriptors, ERHIBindlessConfiguration::RayTracing)
1469   Объявляет — uint32 TotalDataSize = 0;
1471   Записывает в HitGroupShaderTableOffset значение TotalDataSize
1472   Обновляет TotalDataSize операцией += с NumHitGroupSlots * LocalRecordStride
1473   Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
1475   Записывает в CallableShaderTableOffset значение TotalDataSize
1476   Обновляет TotalDataSize операцией += с Initializer.NumCallableShaderSlots * LocalRecordStride
1477   Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
1479   Записывает в MissShaderTableOffset значение TotalDataSize
1480   Обновляет TotalDataSize операцией += с Initializer.NumMissShaderSlots * LocalRecordStride
1481   Записывает в TotalDataSize значение RoundUpToNextMultiple(TotalDataSize, D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
1483   Вызывает Data.SetNumZeroed(TotalDataSize)
1484   Ветка препроцессора — #if DO_CHECK
1485     Записывает в bWasDefaultMissShaderSet значение false
1487   Вызывает SetDefaultHitGroupIdentifier(FD3D12ShaderIdentifier::Null)
1488   Вызывает SetDefaultMissShaderIdentifier(FD3D12ShaderIdentifier::Null)
1489   Вызывает SetDefaultCallableShaderIdentifier(FD3D12ShaderIdentifier::Null)
1492   Вызывает Data.SetAllowCPUAccess(true)
1495 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && Initializer.NumGeometrySegments > 0)
1498   Вызывает check(HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow)
1500   Объявляет — const uint32 ParameterBufferSize = Initializer.NumGeometrySegments * sizeof(FD3D12HitGroupSystemParameters);
1501   Вызывает InlineGeometryParameterData.SetNumZeroed(ParameterBufferSize)
1504 Если (Lifetime == ERayTracingShaderBindingTableLifetime::Persistent)
1506   Вызывает HitRecordData.SetNum(NumHitRecords)
```

<a id="sym-1268312"></a>

## FD3D12RayTracingShaderBindingTableInternal::~FD3D12RayTracingShaderBindingTableInternal

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1510 · function

```
FD3D12RayTracingShaderBindingTableInternal::~FD3D12RayTracingShaderBindingTableInternal()
```

AST · строки 1510–1528

```
1513 Цикл — for (int32 RecordIndex = 0; RecordIndex <= WorkerData[0].MaxUsedHitRecordIndex; ++RecordIndex)
1515   Вызывает ClearHitRecordData(0, RecordIndex)
1518 Операция — delete DescriptorCache
1519 Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
1520   Перебор — for (FWorkerThreadData& ThisWorkerData : WorkerData)
1522     Перебор — for (FD3D12ConstantBufferView* CBV : ThisWorkerData.LooseParameterCBVs)
1524       Операция — delete CBV
```

<a id="sym-1268313"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetLocalShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1531 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 1531–1534

```
1533 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1268314"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetLocalShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1536 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const void * InData,uint32 InDataSize)
```

Передаёт управление WriteLocalShaderRecord с аргументами ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 1536–1539

```
1538 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize)
```

<a id="sym-1268315"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1542 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 1542–1545

```
1544 Вызывает CompareLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1268316"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1547 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareLocalShaderParameters(uint32 ShaderTableOffset,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const void * InData,uint32 InDataSize)
```

Передаёт управление CompareLocalShaderRecord с аргументами ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize. Сам вызов записан как отдельная инструкция.

AST · строки 1547–1550

```
1549 Вызывает CompareLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, InData, InDataSize)
```

<a id="sym-1268317"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetMissShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1553 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetMissShaderParameters(uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 1553–1557

```
1555 Объявляет — const uint32 ShaderTableOffset = MissShaderTableOffset;
1556 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1268318"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetCallableShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1560 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetCallableShaderParameters(uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 1560–1564

```
1562 Объявляет — const uint32 ShaderTableOffset = CallableShaderTableOffset;
1563 Вызывает WriteLocalShaderRecord(ShaderTableOffset, RecordIndex, ShaderIdentifierSize + InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1268319"></a>

## FD3D12RayTracingShaderBindingTableInternal::CopyLocalShaderParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1566 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CopyLocalShaderParameters(uint32 InShaderTableOffset,uint32 InDestRecordIndex,uint32 InSourceRecordIndex,uint32 InOffsetWithinRootSignature)
```

AST · строки 1566–1578

```
1568 Объявляет — const uint32 BaseOffset = InShaderTableOffset + ShaderIdentifierSize + InOffsetWithinRootSignature;
1569 Объявляет — const uint32 DestOffset = BaseOffset + LocalRecordStride * InDestRecordIndex;
1570 Объявляет — const uint32 SourceOffset = BaseOffset + LocalRecordStride * InSourceRecordIndex;
1571 Объявляет — const uint32 CopySize = LocalRecordStride - ShaderIdentifierSize - InOffsetWithinRootSignature;
1572 Вызывает checkSlow(CopySize <= LocalRecordStride)
1574 Вызывает FMemory::Memcpy( Data.GetData() + DestOffset, Data.GetData() + SourceOffset, CopySize)
```

<a id="sym-1268320"></a>

## FD3D12RayTracingShaderBindingTableInternal::CopyHitGroupParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1580 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CopyHitGroupParameters(uint32 InDestRecordIndex,uint32 InSourceRecordIndex,uint32 InOffsetWithinRootSignature)
```

AST · строки 1580–1584

```
1582 Объявляет — const uint32 ShaderTableOffset = HitGroupShaderTableOffset;
1583 Вызывает CopyLocalShaderParameters(ShaderTableOffset, InDestRecordIndex, InSourceRecordIndex, InOffsetWithinRootSignature)
```

<a id="sym-1268321"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetMissIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1586 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetMissIdentifier(uint32 RecordIndex,const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1586–1596

```
1588 Объявляет — const uint32 WriteOffset = MissShaderTableOffset + RecordIndex * LocalRecordStride;
1589 Ветка препроцессора — #if DO_CHECK
1590   Если (RecordIndex == 0)
1592     Записывает в bWasDefaultMissShaderSet значение true
1595 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1268322"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetCallableIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1598 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetCallableIdentifier(uint32 RecordIndex,const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1598–1602

```
1600 Объявляет — const uint32 WriteOffset = CallableShaderTableOffset + RecordIndex * LocalRecordStride;
1601 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1268323"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetDefaultHitGroupIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1604 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetDefaultHitGroupIdentifier(const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1604–1608

```
1606 Объявляет — const uint32 WriteOffset = HitGroupShaderTableOffset;
1607 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1268324"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetHitGroupSystemParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1610 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetHitGroupSystemParameters(uint32 RecordIndex,const FD3D12HitGroupSystemParameters & SystemParameters)
```

AST · строки 1610–1615

```
1612 Объявляет — const uint32 OffsetWithinRootSignature = 0;
1613 Объявляет — const uint32 ShaderTableOffset = HitGroupShaderTableOffset;
1614 Вызывает SetLocalShaderParameters(ShaderTableOffset, RecordIndex, OffsetWithinRootSignature, SystemParameters)
```

<a id="sym-1268325"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareHitGroupSystemParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1617 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareHitGroupSystemParameters(uint32 RecordIndex,const FD3D12HitGroupSystemParameters & SystemParameters)
```

AST · строки 1617–1622

```
1619 Объявляет — const uint32 OffsetWithinRootSignature = 0;
1620 Объявляет — const uint32 ShaderTableOffset = HitGroupShaderTableOffset;
1621 Вызывает CompareLocalShaderParameters(ShaderTableOffset, RecordIndex, OffsetWithinRootSignature, SystemParameters)
```

<a id="sym-1268326"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetHitGroupIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1624 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetHitGroupIdentifier(uint32 RecordIndex,const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1624–1631

```
1626 Вызывает checkfSlow(ShaderIdentifier.IsValid(), TEXT("Shader identifier must be initialized FD3D12RayTracingPipelineState::GetShaderIdentifier() before use."))
1627 Вызывает checkSlow(sizeof(ShaderIdentifier.Data) >= ShaderIdentifierSize)
1629 Объявляет — const uint32 WriteOffset = HitGroupShaderTableOffset + RecordIndex * LocalRecordStride;
1630 Вызывает WriteData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1268327"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareHitGroupIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1633 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareHitGroupIdentifier(uint32 RecordIndex,const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1633–1640

```
1635 Вызывает checkfSlow(ShaderIdentifier.IsValid(), TEXT("Shader identifier must be initialized FD3D12RayTracingPipelineState::GetShaderIdentifier() before use."))
1636 Вызывает checkSlow(sizeof(ShaderIdentifier.Data) >= ShaderIdentifierSize)
1638 Объявляет — const uint32 WriteOffset = HitGroupShaderTableOffset + RecordIndex * LocalRecordStride;
1639 Вызывает CompareData(WriteOffset, ShaderIdentifier.Data, ShaderIdentifierSize)
```

<a id="sym-1268328"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetDefaultMissShaderIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1642 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetDefaultMissShaderIdentifier(const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1642–1653

```
1645 Цикл — for (uint32 Index = 0; Index < NumMissRecords; ++Index)
1647   Вызывает SetMissIdentifier(Index, ShaderIdentifier)
1650 Ветка препроцессора — #if DO_CHECK
1651   Записывает в bWasDefaultMissShaderSet значение false
```

<a id="sym-1268329"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetDefaultCallableShaderIdentifier

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1655 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetDefaultCallableShaderIdentifier(const FD3D12ShaderIdentifier & ShaderIdentifier)
```

AST · строки 1655–1661

```
1657 Цикл — for (uint32 Index = 0; Index < NumCallableRecords; ++Index)
1659   Вызывает SetCallableIdentifier(Index, ShaderIdentifier)
```

<a id="sym-1268330"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetInlineGeometryParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1663 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetInlineGeometryParameters(uint32 InlineRecordIndex,const FD3D12HitGroupSystemParameters & SystemParameters)
```

AST · строки 1663–1668

```
1665 Объявляет — const uint32 DataSize = sizeof(FD3D12HitGroupSystemParameters);
1666 Объявляет — const uint32 WriteOffset = DataSize * InlineRecordIndex;
1667 Вызывает FMemory::Memcpy(&InlineGeometryParameterData[WriteOffset], &SystemParameters, DataSize)
```

<a id="sym-1268331"></a>

## FD3D12RayTracingShaderBindingTableInternal::CompareInlineGeometryParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1670 · function

```
void FD3D12RayTracingShaderBindingTableInternal::CompareInlineGeometryParameters(uint32 InlineRecordIndex,const FD3D12HitGroupSystemParameters & SystemParameters)
```

AST · строки 1670–1676

```
1672 Объявляет — const uint32 DataSize = sizeof(FD3D12HitGroupSystemParameters);
1673 Объявляет — const uint32 WriteOffset = DataSize * InlineRecordIndex;
1674 Объявляет — const void* CurrentData = InlineGeometryParameterData.GetData() + WriteOffset;
1675 Вызывает ensure(FMemory::Memcmp(CurrentData, &SystemParameters, DataSize) == 0)
```

<a id="sym-1268332"></a>

## FD3D12RayTracingShaderBindingTableInternal::GetInlineBindingDataSizeAndStride

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1678 · function

```
FRHISizeAndStride FD3D12RayTracingShaderBindingTableInternal::GetInlineBindingDataSizeAndStride() const
```

AST · строки 1678–1681

```
1680 Возвращает FRHISizeAndStride { (uint64)InlineGeometryParameterData.Num(), sizeof(FD3D12HitGroupSystemParameters) }
```

<a id="sym-1268333"></a>

## FD3D12RayTracingShaderBindingTableInternal::Commit

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1683 · function

```
void FD3D12RayTracingShaderBindingTableInternal::Commit(FD3D12CommandContext & Context,FRHIBuffer * InInlineBindingDataBuffer)
```

AST · строки 1683–1824

```
1685 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderTableCommit)
1687 Вызывает check(IsInRHIThread() || !IsRunningRHIInSeparateThread())
1688 Вызывает checkf(bIsDirty, TEXT("bIsDirty should be checked before calling Commit()"))
1690 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1693   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MergeWorkerData)
1695   Цикл — for (uint32 WorkerIndex = 1; WorkerIndex < MaxBindingWorkers; ++WorkerIndex)
1697     Перебор — for (FD3D12Resource* Resource : WorkerData[WorkerIndex].DynamicReferencedResources)
1699       Вызывает AddDynamicReferencedResource(0, Resource)
1701     Цикл — for (auto Iter = WorkerData[WorkerIndex].PersistentReferencedResources.CreateIterator(); Iter; ++Iter)
1703       Вызывает UpdatePersistentReferencedResource(0, Iter.Key(), Iter.Value())
1705     Вызывает WorkerData[WorkerIndex].DynamicReferencedResources.Empty()
1706     Вызывает WorkerData[WorkerIndex].DynamicReferencedResourceSet.Empty()
1707     Вызывает WorkerData[WorkerIndex].PersistentReferencedResources.Empty()
1708     Вызывает WorkerData[WorkerIndex].LastTrackedBaseShaderResources.Empty()
1714   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildUsedResourceSet)
1716   Вызывает ReferencedResources.Empty(WorkerData[0].PersistentReferencedResources.Num() + WorkerData[0].DynamicReferencedResources.Num())
1719   Цикл — for (auto Iter = WorkerData[0].PersistentReferencedResources.CreateIterator(); Iter; ++Iter)
1721     Вызывает ReferencedResources.Add(Iter.Key())
1725   Вызывает ReferencedResources.Append(WorkerData[0].DynamicReferencedResources)
1726   Вызывает WorkerData[0].DynamicReferencedResources.Empty()
1727   Вызывает WorkerData[0].DynamicReferencedResourceSet.Empty()
1728   Вызывает WorkerData[0].LastTrackedBaseShaderResources.Empty()
1733 Цикл — for (uint32 WorkerIndex = 1; WorkerIndex < MaxBindingWorkers; ++WorkerIndex)
1735   Записывает в WorkerData[0].MaxUsedHitRecordIndex значение FMath::Max(WorkerData[0].MaxUsedHitRecordIndex, WorkerData[WorkerIndex].MaxUsedHitRecordIndex)
1736   Записывает в WorkerData[WorkerIndex].MaxUsedHitRecordIndex значение 0
1740 Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxBindingWorkers; ++WorkerIndex)
1742   Вызывает WorkerData[WorkerIndex].ShaderRecordCache.Empty()
1745 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
1747 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
1749   Вызывает checkf(Data.Num(), TEXT("Shader table is expected to be initialized before copying to GPU."))
1750   Ветка препроцессора — #if DO_CHECK
1757   Объявляет — const uint32 BufferSize = Data.GetResourceDataSize();
1759   Объявляет — D3D12_RESOURCE_DESC BufferDesc = CD3DX12_RESOURCE_DESC::Buffer(BufferSize, D3D12_RESOURCE_FLAG_NONE, D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT);
1761   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("ShaderBindingTable"), BufferSize, 0, BUF_Static) .SetInitialState(ERHIAccess::CopyDest) .SetGPUMask(FRHIGPUMask::FromIndex(Device->GetGPUIndex()));
1766   Объявляет — ID3D12ResourceAllocator* ResourceAllocator = nullptr;
1767   Записывает в Buffer значение Adapter->CreateRHIBuffer( BufferDesc, BufferDesc.Alignment, CreateDesc, ED3D12ResourceStateMode::MultiState, ED3D12Access::CopyDest, /*bHasInitialData*/ true )
1777   Вызывает Context.BatchedSyncPoints.ToWait.Emplace(Buffer->UploadResourceDataViaCopyQueue(Context, &Data))
1780   Вызывает Context.AddBarrier( Buffer->GetResource(), ED3D12Access::CopyDest, ED3D12Access::SRVCompute, 0)
1788 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && WorkerData[0].MaxUsedHitRecordIndex >= 0)
1790   Вызывает check(InInlineBindingDataBuffer)
1792   Объявляет — FD3D12Buffer* D3D12InlineBindingDataBuffer = FD3D12DynamicRHI::ResourceCast(InInlineBindingDataBuffer, Device->GetGPUIndex());
1794   Объявляет — uint32 MaxUsedInlineRecordIndex = WorkerData[0].MaxUsedHitRecordIndex / NumShaderSlotsPerGeometrySegment;
1795   Объявляет — uint32 MaxUsedInlineGeometryParamaterDataSize = (MaxUsedInlineRecordIndex + 1) * sizeof(FD3D12HitGroupSystemParameters);
1797   Объявляет — FD3D12ResourceLocation UploadResourceLocation(Device);
1798   Объявляет — void* MappedUploadMemory = Adapter->GetUploadHeapAllocator(Device->GetGPUIndex()).AllocUploadResource(MaxUsedInlineGeometryParamaterDataSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, UploadResourceLocation);
1799   Вызывает FMemory::Memcpy(MappedUploadMemory, InlineGeometryParameterData.GetData(), MaxUsedInlineGeometryParamaterDataSize)
1801   Объявляет — FD3D12Resource* SourceResource = UploadResourceLocation.GetResource();
1802   Объявляет — FD3D12Resource* DestResource = D3D12InlineBindingDataBuffer->ResourceLocation.GetResource();
1804   Вызывает Context.FlushResourceBarriers()
1805   Вызывает Context.UpdateResidency(DestResource)
1806   Вызывает Context.UpdateResidency(SourceResource)
1808   Вызывает Context.CopyBufferRegionChecked( DestResource->GetResource(), DestResource->GetName(), D3D12InlineBindingDataBuffer->ResourceLocation.GetOffsetFromBaseOfResource(), SourceResource->GetResource(), SourceResource->GetName(), UploadResourceLocation.GetOffsetFromBaseOfResource(), MaxUsedInlineGeometryParamaterDataSize )
1816   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1819     Вызывает check(ShaderBindingMode != ERayTracingShaderBindingMode::Inline || ReferencedResources.IsEmpty())
1823 Записывает в bIsDirty значение false
```

<a id="sym-1268334"></a>

## FD3D12RayTracingShaderBindingTableInternal::GetShaderTableAddress

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1826 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12RayTracingShaderBindingTableInternal::GetShaderTableAddress() const
```

AST · строки 1826–1830

```
1828 Вызывает checkf(!bIsDirty, TEXT("Shader table update is pending, therefore GPU address is not available. Use Commit() to upload data and acquire a valid GPU buffer address."))
1829 Возвращает Buffer->ResourceLocation.GetGPUVirtualAddress()
```

<a id="sym-1268335"></a>

## FD3D12RayTracingShaderBindingTableInternal::GetDispatchRaysDesc

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1832 · function

```
D3D12_DISPATCH_RAYS_DESC FD3D12RayTracingShaderBindingTableInternal::GetDispatchRaysDesc(FD3D12Device * InDevice,const FD3D12ShaderIdentifier & RayGenShaderIdentifier,FD3D12Resource * & OutRayGenUploadResource) const
```

AST · строки 1832–1877

```
1834 Вызывает check(Device == InDevice)
1837 Вызывает check(ShaderIdentifierSize == sizeof(FD3D12ShaderIdentifier))
1838 Объявляет — FD3D12ResourceLocation UploadResourceLocation(Device);
1839 Объявляет — void* RayGenGPUData = Device->GetDefaultFastAllocator().Allocate(RayGenRecordStride, 256, &UploadResourceLocation);
1840 Вызывает FMemory::Memcpy(RayGenGPUData, &RayGenShaderIdentifier, ShaderIdentifierSize)
1841 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS RayGenStartShaderIdentifierAddress = UploadResourceLocation.GetGPUVirtualAddress();
1842 Записывает в OutRayGenUploadResource значение UploadResourceLocation.GetResource()
1844 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS ShaderTableAddress = GetShaderTableAddress();
1846 Объявляет — D3D12_DISPATCH_RAYS_DESC Desc = {};
1848 Записывает в Desc.RayGenerationShaderRecord.StartAddress значение RayGenStartShaderIdentifierAddress
1849 Записывает в Desc.RayGenerationShaderRecord.SizeInBytes значение RayGenRecordStride
1851 Записывает в Desc.MissShaderTable.StartAddress значение ShaderTableAddress + MissShaderTableOffset
1852 Записывает в Desc.MissShaderTable.StrideInBytes значение LocalRecordStride
1853 Записывает в Desc.MissShaderTable.SizeInBytes значение LocalRecordStride * NumMissRecords
1856 Если (NumCallableRecords)
1858   Записывает в Desc.CallableShaderTable.StartAddress значение ShaderTableAddress + CallableShaderTableOffset
1859   Записывает в Desc.CallableShaderTable.StrideInBytes значение LocalRecordStride
1860   Записывает в Desc.CallableShaderTable.SizeInBytes значение NumCallableRecords * LocalRecordStride
1863 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow)
1865   Записывает в Desc.HitGroupTable.StartAddress значение ShaderTableAddress + HitGroupShaderTableOffset
1866   Записывает в Desc.HitGroupTable.StrideInBytes значение LocalRecordStride
1867   Записывает в Desc.HitGroupTable.SizeInBytes значение NumHitRecords * LocalRecordStride
1869 Иначе
1871   Записывает в Desc.HitGroupTable.StartAddress значение ShaderTableAddress + HitGroupShaderTableOffset
1872   Записывает в Desc.HitGroupTable.StrideInBytes значение 0
1873   Записывает в Desc.HitGroupTable.SizeInBytes значение D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT
1876 Возвращает Desc
```

<a id="sym-1268336"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::FRecordUpdateUniformBufferListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1929 · function

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::FRecordUpdateUniformBufferListener(FD3D12RayTracingShaderBindingTableInternal & InShaderTable)
```

AST · строки 1929–1931

```
1929 Инициализирует — : ShaderTable(InShaderTable)
1930 Пустое тело функции.
```

<a id="sym-1268337"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::~FRecordUpdateUniformBufferListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1933 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::~FRecordUpdateUniformBufferListener()
```

Явное объявление · строки 1933–1933

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268338"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::Init

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1935 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::Init(uint32 WorkerIndex,FD3D12UniformBuffer * InUniformBuffer,uint32 InShaderTableOffset,uint32 InRecordIndex,uint32 InOffsetWithinRootSignature)
```

AST · строки 1935–1950

```
1937 Записывает в UniformBuffer значение InUniformBuffer
1938 Записывает в ShaderTableOffset значение InShaderTableOffset
1939 Записывает в RecordIndex значение InRecordIndex
1940 Записывает в OffsetWithinRootSignature значение InOffsetWithinRootSignature
1941 Вызывает UniformBuffer->AddUpdateListener(this)
1943 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1944   Записывает в CurrentResource значение UniformBuffer->ResourceLocation.GetResource()
1945   Если (CurrentResource)
1947     Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, 1)
```

<a id="sym-1268339"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1952 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::Reset(uint32 WorkerIndex)
```

AST · строки 1952–1966

```
1954 Вызывает check(UniformBuffer)
1955 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1956   Если (CurrentResource)
1958     Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, -1)
1961   Записывает в CurrentResource значение nullptr
1964 Вызывает UniformBuffer->RemoveUpdateListener(this)
1965 Записывает в UniformBuffer значение nullptr
```

<a id="sym-1268340"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::RemoveListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1968 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::RemoveListener(FD3D12UniformBuffer * InUpdatedUniformBuffer)
```

AST · строки 1968–1974

```
1970 Вызывает check(UniformBuffer == InUpdatedUniformBuffer)
1971 Вызывает ShaderTable.RemoveUpdateUniformBufferListener(RecordIndex, this)
```

<a id="sym-1268341"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::UniformBufferUpdated

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 1976 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateUniformBufferListener::UniformBufferUpdated(const FD3D12ContextArray & Contexts,FD3D12UniformBuffer * InUpdatedUniformBuffer)
```

AST · строки 1976–2003

```
1978 Вызывает check(UniformBuffer == InUpdatedUniformBuffer)
1979 Вызывает ShaderTable.SetLocalShaderParameters(ShaderTableOffset, RecordIndex, OffsetWithinRootSignature, InUpdatedUniformBuffer->ResourceLocation.GetGPUVirtualAddress())
1980 Записывает в ShaderTable.bIsDirty значение true
1982 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1983   Объявляет — FD3D12Resource* NewResource = UniformBuffer->ResourceLocation.GetResource();
1986   Если (NewResource != CurrentResource)
1990     Если (CurrentResource)
1992       Вызывает ShaderTable.UpdatePersistentReferencedResource(0, CurrentResource, -1)
1994     Если (NewResource)
1996       Вызывает ShaderTable.UpdatePersistentReferencedResource(0, NewResource, 1)
1998     Записывает в CurrentResource значение NewResource
2002 Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingUBRecordUpdate)
```

<a id="sym-1268342"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::~FRecordUpdateRayTracingGeometryListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2014 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::~FRecordUpdateRayTracingGeometryListener()
```

Явное объявление · строки 2014–2014

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268343"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::Init

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2016 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::Init(FD3D12RayTracingShaderBindingTableInternal * InShaderTable,const FD3D12RayTracingGeometry * InGeometry,uint32 InRecordIndex,uint32 InUserData,uint32 InSegmentIndex)
```

AST · строки 2016–2027

```
2018 Вызывает check(Geometry == nullptr)
2020 Записывает в ShaderTable значение InShaderTable
2021 Записывает в Geometry значение InGeometry
2022 Записывает в RecordIndex значение InRecordIndex
2023 Записывает в UserData значение InUserData
2024 Записывает в SegmentIndex значение InSegmentIndex
2026 Вызывает Geometry->AddUpdateListener(this)
```

<a id="sym-1268344"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2029 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::Reset()
```

AST · строки 2029–2036

```
2031 Записывает в ShaderTable значение nullptr
2032 Записывает в Geometry значение nullptr
2033 Записывает в RecordIndex значение 0
2034 Записывает в UserData значение 0
2035 Записывает в SegmentIndex значение 0
```

<a id="sym-1268345"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::RemoveListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2038 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::RemoveListener(FD3D12RayTracingGeometry * InGeometry)
```

AST · строки 2038–2042

```
2040 Вызывает check(Geometry == InGeometry)
2041 Вызывает ShaderTable->RemoveUpdateRayTracingGeometryListener(RecordIndex, this)
```

<a id="sym-1268346"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::HitGroupParametersUpdated

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2044 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateRayTracingGeometryListener::HitGroupParametersUpdated(FD3D12RayTracingGeometry * InGeometry)
```

AST · строки 2044–2062

```
2046 Вызывает check(InGeometry == Geometry)
2048 Объявляет — uint32 GPUIndex = ShaderTable->Device->GetGPUIndex();
2049 Объявляет — FD3D12HitGroupSystemParameters SystemParameters = Geometry->PerGPUData[GPUIndex].HitGroupSystemParameters[SegmentIndex];
2050 Записывает в SystemParameters.RootConstants.UserData значение UserData
2052 Объявляет — uint32 InlineRecordIndex = ShaderTable->GetInlineRecordIndex(RecordIndex);
2054 Если (EnumHasAnyFlags(ShaderTable->ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2056   Вызывает ShaderTable->SetHitGroupSystemParameters(RecordIndex, SystemParameters)
2058 Если (EnumHasAnyFlags(ShaderTable->ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && InlineRecordIndex != INDEX_NONE)
2060   Вызывает ShaderTable->SetInlineGeometryParameters(InlineRecordIndex, SystemParameters)
```

<a id="sym-1268347"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::FRecordUpdateShaderResourceRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2073 · function

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::FRecordUpdateShaderResourceRenameListener(FD3D12RayTracingShaderBindingTableInternal & InShaderTable)
```

AST · строки 2073–2075

```
2073 Инициализирует — : ShaderTable(InShaderTable)
2074 Пустое тело функции.
```

<a id="sym-1268348"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::~FRecordUpdateShaderResourceRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2076 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::~FRecordUpdateShaderResourceRenameListener()
```

Явное объявление · строки 2076–2076

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268349"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::Init

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2078 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::Init(uint32 WorkerIndex,uint32 InRecordIndex,FD3D12BaseShaderResource * InShaderResource)
```

AST · строки 2078–2089

```
2080 Записывает в RecordIndex значение InRecordIndex
2081 Записывает в ShaderResource значение InShaderResource
2082 Записывает в CurrentResource значение InShaderResource->ResourceLocation.GetResource()
2084 Вызывает ShaderResource->AddRenameListener(this)
2085 Если (CurrentResource)
2087   Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, 1)
```

<a id="sym-1268350"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2091 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::Reset(uint32 WorkerIndex)
```

AST · строки 2091–2103

```
2093 Вызывает check(ShaderResource)
2094 Если (CurrentResource)
2096   Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, -1)
2097   Вызывает ShaderTable.AddLastTrackedBaseShaderResource(WorkerIndex, ShaderResource)
2099 Вызывает ShaderResource->RemoveRenameListener(this)
2100 Записывает в ShaderResource значение nullptr
2101 Записывает в RecordIndex значение 0
2102 Записывает в CurrentResource значение 0
```

<a id="sym-1268351"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2105 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateShaderResourceRenameListener::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 2105–2124

```
2107 Вызывает check(InRenamedResource == ShaderResource)
2108 Объявляет — FD3D12Resource* NewResource = InNewResourceLocation->GetResource();
2111 Если (NewResource != CurrentResource)
2114   Если (CurrentResource)
2116     Вызывает ShaderTable.UpdatePersistentReferencedResource(0, CurrentResource, -1)
2118   Если (NewResource)
2120     Вызывает ShaderTable.UpdatePersistentReferencedResource(0, NewResource, 1)
2122   Записывает в CurrentResource значение NewResource
```

<a id="sym-1268352"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::FRecordUpdateTextureReferenceReplaceListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2134 · function

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::FRecordUpdateTextureReferenceReplaceListener(FD3D12RayTracingShaderBindingTableInternal & InShaderTable)
```

AST · строки 2134–2136

```
2134 Инициализирует — : ShaderTable(InShaderTable)
2135 Пустое тело функции.
```

<a id="sym-1268353"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::~FRecordUpdateTextureReferenceReplaceListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2137 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::~FRecordUpdateTextureReferenceReplaceListener()
```

Явное объявление · строки 2137–2137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268354"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::Init

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2139 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::Init(uint32 WorkerIndex,uint32 InRecordIndex,FD3D12RHITextureReference * InTextureReference)
```

AST · строки 2139–2153

```
2141 Записывает в RecordIndex значение InRecordIndex
2142 Записывает в TextureReference значение InTextureReference
2143 Вызывает TextureReference->AddReplaceListener(this)
2146 Объявляет — FD3D12Texture* ReferencedTexture = FD3D12DynamicRHI::ResourceCast(TextureReference->GetReferencedTexture());
2147 Вызывает ReferencedTexture->AddRenameListener(this)
2149 Записывает в CurrentResource значение ReferencedTexture->ResourceLocation.GetResource()
2150 Вызывает check(CurrentResource)
2152 Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, 1)
```

<a id="sym-1268355"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2155 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::Reset(uint32 WorkerIndex)
```

AST · строки 2155–2169

```
2157 Вызывает check(TextureReference && CurrentResource)
2158 Вызывает ShaderTable.UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, -1)
2160 Объявляет — FD3D12Texture* ReferencedTexture = FD3D12DynamicRHI::ResourceCast(TextureReference->GetReferencedTexture());
2161 Вызывает ReferencedTexture->RemoveRenameListener(this)
2162 Вызывает TextureReference->RemoveReplaceListener(this)
2164 Вызывает ShaderTable.AddLastTrackedBaseShaderResource(WorkerIndex, ReferencedTexture)
2166 Записывает в TextureReference значение nullptr
2167 Записывает в RecordIndex значение 0
2168 Записывает в CurrentResource значение 0
```

<a id="sym-1268356"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::TextureReplaced

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2171 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::TextureReplaced(FD3D12ContextArray const & Contexts,FD3D12RHITextureReference * InTextureReference,FD3D12Texture * CurrentTexture,FD3D12Texture * NewTexture)
```

AST · строки 2171–2187

```
2173 Вызывает check(TextureReference == InTextureReference)
2174 Объявляет — FD3D12Resource* NewResource = NewTexture->ResourceLocation.GetResource();
2177 Если (NewResource != CurrentResource)
2179   Вызывает ShaderTable.UpdatePersistentReferencedResource(0, CurrentResource, -1)
2180   Вызывает ShaderTable.UpdatePersistentReferencedResource(0, NewResource, 1)
2181   Записывает в CurrentResource значение NewResource
2185 Вызывает CurrentTexture->RemoveRenameListener(this)
2186 Вызывает NewTexture->AddRenameListener(this)
```

<a id="sym-1268357"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2189 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordUpdateTextureReferenceReplaceListener::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 2189–2202

```
2191 Объявляет — FD3D12Texture* ReferencedTexture = FD3D12DynamicRHI::ResourceCast(TextureReference->GetReferencedTexture());
2192 Вызывает check(InRenamedResource == ReferencedTexture)
2193 Объявляет — FD3D12Resource* NewResource = InNewResourceLocation->GetResource();
2196 Если (NewResource != CurrentResource)
2198   Вызывает ShaderTable.UpdatePersistentReferencedResource(0, CurrentResource, -1)
2199   Вызывает ShaderTable.UpdatePersistentReferencedResource(0, NewResource, 1)
2200   Записывает в CurrentResource значение NewResource
```

<a id="sym-1268358"></a>

## FD3D12RayTracingShaderBindingTableInternal::FRecordData::Reset

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2216 · function

```
void FD3D12RayTracingShaderBindingTableInternal::FRecordData::Reset()
```

AST · строки 2216–2229

```
2218 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2219   Вызывает ReferencedShaderResourceListeners.Empty()
2220   Вызывает ReferencedTextureReferenceListeners.Empty()
2222 Вызывает UpdateGeometryListener.Reset()
2223 Вызывает UpdateUniformBufferListeners.Empty()
2224 Ветка препроцессора — #if DO_CHECK
2225   Вызывает LooseParameterData.Empty()
2228 Записывает в State значение EState::Uninitialized
```

<a id="sym-1268359"></a>

## FD3D12RayTracingShaderBindingTableInternal::GetInlineRecordIndex

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2246 · function

```
uint32 FD3D12RayTracingShaderBindingTableInternal::GetInlineRecordIndex(uint32 RecordIndex) const
```

AST · строки 2246–2250

```
2249 Возвращает (RecordIndex % NumShaderSlotsPerGeometrySegment == 0) ? RecordIndex / NumShaderSlotsPerGeometrySegment : INDEX_NONE
```

<a id="sym-1268360"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetHitGroupGeometrySystemParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2252 · function

```
void FD3D12RayTracingShaderBindingTableInternal::SetHitGroupGeometrySystemParameters(uint32 WorkerIndex,ERayTracingLocalShaderBindingType BindingType,uint32 RecordIndex,const FD3D12RayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,uint32 UserData)
```

AST · строки 2252–2334

```
2254 Объявляет — FD3D12HitGroupSystemParameters SystemParameters;
2256 Если (Geometry != nullptr)
2258   Записывает в SystemParameters значение Geometry->PerGPUData[Device->GetGPUIndex()].HitGroupSystemParameters[GeometrySegmentIndex]
2260 Иначе
2262   Вызывает FMemory::Memset(&SystemParameters, 0, sizeof(SystemParameters))
2265 Записывает в SystemParameters.RootConstants.UserData значение UserData
2267 Записывает в WorkerData[WorkerIndex].MaxUsedHitRecordIndex значение FMath::Max(WorkerData[WorkerIndex].MaxUsedHitRecordIndex, (int32)RecordIndex)
2269 Объявляет — uint32 InlineRecordIndex = GetInlineRecordIndex(RecordIndex);
2271 Если (Lifetime == ERayTracingShaderBindingTableLifetime::Transient)
2273   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2275     Вызывает SetHitGroupSystemParameters(RecordIndex, SystemParameters)
2277   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && InlineRecordIndex != INDEX_NONE)
2279     Вызывает SetInlineGeometryParameters(InlineRecordIndex, SystemParameters)
2282 Иначе
2284   Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2285   Объявляет — bool bSetData = BindingType != ERayTracingLocalShaderBindingType::Validation;
2289   Если (RecordData.State == FRecordData::EState::Persistent && BindingType == ERayTracingLocalShaderBindingType::Transient)
2291     Записывает в bSetData значение false
2294   Если (bSetData)
2296     Вызывает check(RecordData.State != FRecordData::EState::Persistent || BindingType == ERayTracingLocalShaderBindingType::Transient)
2298     Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2300       Вызывает SetHitGroupSystemParameters(RecordIndex, SystemParameters)
2302     Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && InlineRecordIndex != INDEX_NONE)
2304       Вызывает SetInlineGeometryParameters(InlineRecordIndex, SystemParameters)
2308     Если (BindingType == ERayTracingLocalShaderBindingType::Persistent)
2310       Если (Geometry != nullptr)
2312         Вызывает HitRecordData[RecordIndex].UpdateGeometryListener.Init(this, Geometry, RecordIndex, UserData, GeometrySegmentIndex)
2314       Записывает в RecordData.State значение FRecordData::EState::Persistent
2316     Иначе
2318       Записывает в RecordData.State значение FRecordData::EState::Transient
2321   Иначе
2323     Вызывает check(RecordData.State == FRecordData::EState::Persistent)
2324     Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2326       Вызывает CompareHitGroupSystemParameters(RecordIndex, SystemParameters)
2328     Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && InlineRecordIndex != INDEX_NONE)
2330       Вызывает CompareInlineGeometryParameters(InlineRecordIndex, SystemParameters)
```

<a id="sym-1268361"></a>

## FD3D12RayTracingShaderBindingTableInternal::AddLastTrackedBaseShaderResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2337 · function

```
void FD3D12RayTracingShaderBindingTableInternal::AddLastTrackedBaseShaderResource(uint32 WorkerIndex,FD3D12BaseShaderResource * BaseShaderResource)
```

AST · строки 2337–2340

```
2339 Вызывает WorkerData[WorkerIndex].LastTrackedBaseShaderResources.Add(BaseShaderResource)
```

<a id="sym-1268362"></a>

## FD3D12RayTracingShaderBindingTableInternal::UpdatePersistentReferencedResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2342 · function

```
void FD3D12RayTracingShaderBindingTableInternal::UpdatePersistentReferencedResource(uint32 WorkerIndex,FD3D12Resource * Resource,int32 Count)
```

AST · строки 2342–2358

```
2344 Вызывает check(Resource)
2347 Объявляет — int32& ReferenceCount = WorkerData[WorkerIndex].PersistentReferencedResources.FindOrAdd(Resource);
2348 Обновляет ReferenceCount операцией += с Count
2350 Если (WorkerIndex == 0)
2352   Вызывает check(ReferenceCount >= 0)
2353   Если (ReferenceCount == 0)
2355     Вызывает WorkerData[WorkerIndex].PersistentReferencedResources.Remove(Resource)
```

<a id="sym-1268363"></a>

## FD3D12RayTracingShaderBindingTableInternal::AddDynamicReferencedResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2360 · function

```
void FD3D12RayTracingShaderBindingTableInternal::AddDynamicReferencedResource(uint32 WorkerIndex,FD3D12Resource * Resource)
```

AST · строки 2360–2368

```
2362 Объявляет — bool bIsAlreadyInSet = false;
2363 Вызывает WorkerData[WorkerIndex].DynamicReferencedResourceSet.Add(Resource, &bIsAlreadyInSet)
2364 Если (!bIsAlreadyInSet)
2366   Вызывает WorkerData[WorkerIndex].DynamicReferencedResources.Add(Resource)
```

<a id="sym-1268364"></a>

## FD3D12RayTracingShaderBindingTableInternal::AddReferencedShaderResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2371 · function

```
void FD3D12RayTracingShaderBindingTableInternal::AddReferencedShaderResource(uint32 WorkerIndex,uint32 RecordIndex,ERayTracingLocalShaderBindingType BindingType,FD3D12BaseShaderResource * ShaderResource)
```

AST · строки 2371–2396

```
2373 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2374   Если (BindingType == ERayTracingLocalShaderBindingType::Transient || Lifetime != ERayTracingShaderBindingTableLifetime::Persistent)
2376     Вызывает AddDynamicReferencedResource(WorkerIndex, ShaderResource->GetResource())
2378   Иначе
2378     Если (BindingType == ERayTracingLocalShaderBindingType::Persistent)
2381       Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2382       Перебор — for (FRecordUpdateShaderResourceRenameListener* Listener : RecordData.ReferencedShaderResourceListeners)
2384         Если (Listener->ShaderResource == ShaderResource)
2386           Завершает вызов без значения
2391       Объявляет — FRecordUpdateShaderResourceRenameListener* Listener = new FRecordUpdateShaderResourceRenameListener(*this);
2392       Вызывает Listener->Init(WorkerIndex, RecordIndex, ShaderResource)
2393       Вызывает RecordData.ReferencedShaderResourceListeners.Add(Listener)
```

<a id="sym-1268365"></a>

## FD3D12RayTracingShaderBindingTableInternal::AddReferencedTexture

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2398 · function

```
void FD3D12RayTracingShaderBindingTableInternal::AddReferencedTexture(uint32 WorkerIndex,uint32 RecordIndex,ERayTracingLocalShaderBindingType BindingType,FRHITexture * RHITexture)
```

AST · строки 2398–2436

```
2400 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2401   Если (BindingType == ERayTracingLocalShaderBindingType::Transient || Lifetime != ERayTracingShaderBindingTableLifetime::Persistent)
2403     Объявляет — FD3D12Texture* Texture = FD3D12CommandContext::RetrieveTexture(RHITexture, Device->GetGPUIndex());
2404     Вызывает AddDynamicReferencedResource(WorkerIndex, Texture->ResourceLocation.GetResource())
2406   Иначе
2406     Если (BindingType == ERayTracingLocalShaderBindingType::Persistent)
2409       Если (FRHITextureReference* TextureReferenceRHI = RHITexture->GetTextureReference())
2411         Объявляет — FD3D12RHITextureReference* TextureReference = FD3D12CommandContext::RetrieveObject<FD3D12RHITextureReference>(TextureReferenceRHI, Device->GetGPUIndex());
2414         Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2415         Перебор — for (FRecordUpdateTextureReferenceReplaceListener* Listener : RecordData.ReferencedTextureReferenceListeners)
2417           Если (Listener->TextureReference == TextureReference)
2419             Завершает вызов без значения
2424         Объявляет — FRecordUpdateTextureReferenceReplaceListener* Listener = new FRecordUpdateTextureReferenceReplaceListener(*this);
2425         Вызывает Listener->Init(WorkerIndex, RecordIndex, TextureReference)
2426         Вызывает RecordData.ReferencedTextureReferenceListeners.Add(Listener)
2428       Иначе
2431         Объявляет — FD3D12Texture* Texture = FD3D12CommandContext::RetrieveTexture(RHITexture, Device->GetGPUIndex());
2432         Вызывает AddReferencedShaderResource(WorkerIndex, RecordIndex, BindingType, Texture)
```

<a id="sym-1268366"></a>

## FD3D12RayTracingShaderBindingTableInternal::AddReferencedUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2438 · function

```
void FD3D12RayTracingShaderBindingTableInternal::AddReferencedUniformBuffer(uint32 WorkerIndex,uint32 RecordIndex,uint32 ShaderTableOffset,uint32 InOffsetWithinRootSignature,ERayTracingLocalShaderBindingType BindingType,FD3D12UniformBuffer * UniformBuffer)
```

AST с фрагментами · строки 2438–2460

```
2440 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2441   Если (BindingType == ERayTracingLocalShaderBindingType::Transient || Lifetime != ERayTracingShaderBindingTableLifetime::Persistent)
2443     Вызывает AddDynamicReferencedResource(WorkerIndex, UniformBuffer->ResourceLocation.GetResource())
2445   Фрагмент с неоднозначным синтаксисом — else
2447 Если (Lifetime == ERayTracingShaderBindingTableLifetime::Persistent && BindingType == ERayTracingLocalShaderBindingType::Persistent)
2449   Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2451   Перебор — for (FRecordUpdateUniformBufferListener* Listener : RecordData.UpdateUniformBufferListeners)
2453     Вызывает check(Listener->UniformBuffer != UniformBuffer)
2456   Объявляет — FRecordUpdateUniformBufferListener* Listener = new FRecordUpdateUniformBufferListener(*this);
2457   Вызывает Listener->Init(WorkerIndex, UniformBuffer, ShaderTableOffset, RecordIndex, InOffsetWithinRootSignature)
2458   Вызывает RecordData.UpdateUniformBufferListeners.Add(Listener)
```

<a id="sym-1268367"></a>

## FD3D12RayTracingShaderBindingTableInternal::SetLooseParameterData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2462 · function

```
FD3D12ConstantBufferView * FD3D12RayTracingShaderBindingTableInternal::SetLooseParameterData(uint32 WorkerIndex,uint32 RecordIndex,ERayTracingLocalShaderBindingType BindingType,const void * LooseParameterData,uint32 LooseParameterDataSize,D3D12_GPU_VIRTUAL_ADDRESS & OutGPUVirtualAddress)
```

AST с фрагментами · строки 2462–2558

```
2474 Объявляет — FD3D12ConstantBufferView* ConstantBufferView = nullptr;
2476 Если (BindingType == ERayTracingLocalShaderBindingType::Validation)
2478   Ветка препроцессора — #if DO_CHECK
2479     Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2480     Вызывает check(RecordData.LooseParameterData.Num() == LooseParameterDataSize)
2481     Вызывает check(FMemory::Memcmp(RecordData.LooseParameterData.GetData(), LooseParameterData, LooseParameterDataSize) == 0)
2482     Вызывает check(RecordData.LooseParameterResourceLocation)
2483     Записывает в OutGPUVirtualAddress значение RecordData.LooseParameterResourceLocation->GetGPUVirtualAddress()
2486 Иначе
2489   Объявляет — FD3D12ResourceLocation ResourceLocation(Device);
2490   Объявляет — FD3D12UploadHeapAllocator& Allocator = Device->GetParentAdapter()->GetUploadHeapAllocator(Device->GetGPUIndex());
2491   Объявляет — void* MappedData = Allocator.AllocUploadResource(LooseParameterDataSize, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT, ResourceLocation);
2492   Вызывает FMemory::Memcpy(MappedData, LooseParameterData, LooseParameterDataSize)
2493   Записывает в OutGPUVirtualAddress значение ResourceLocation.GetGPUVirtualAddress()
2495   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
2500     Вызывает check(Lifetime == ERayTracingShaderBindingTableLifetime::Transient)
2501     Записывает в ConstantBufferView значение new FD3D12ConstantBufferView(Device, nullptr)
2502     Вызывает ConstantBufferView->CreateView(&ResourceLocation, 0, Align(LooseParameterDataSize, D3D12_CONSTANT_BUFFER_DATA_PLACEMENT_ALIGNMENT))
2503     Вызывает WorkerData[WorkerIndex].LooseParameterCBVs.Add(ConstantBufferView)
2506   Если (Lifetime == ERayTracingShaderBindingTableLifetime::Persistent)
2509     Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2510     Если (BindingType == ERayTracingLocalShaderBindingType::Persistent)
2512       Вызывает check(RecordData.LooseParameterResourceLocation == nullptr)
2513       Записывает в RecordData.LooseParameterResourceLocation значение new FD3D12ResourceLocation(Device)
2514       Вызывает FD3D12ResourceLocation::TransferOwnership(*RecordData.LooseParameterResourceLocation, ResourceLocation)
2516       Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2517         Вызывает UpdatePersistentReferencedResource(WorkerIndex, RecordData.LooseParameterResourceLocation->GetResource(), 1)
2520       Ветка препроцессора — #if DO_CHECK
2521         Вызывает RecordData.LooseParameterData.SetNum(LooseParameterDataSize)
2522         Вызывает FMemory::Memcpy(RecordData.LooseParameterData.GetData(), LooseParameterData, LooseParameterDataSize)
2527     Иначе
2527       Если (RecordData.LooseParameterResourceLocation)
2529         Ветка препроцессора — #if DO_CHECK
2530           Вызывает check(RecordData.LooseParameterData.Num() == LooseParameterDataSize)
2531           Вызывает check(FMemory::Memcmp(RecordData.LooseParameterData.GetData(), LooseParameterData, LooseParameterDataSize) == 0)
2534         Объявляет — FD3D12Resource* CurrentResource = RecordData.LooseParameterResourceLocation->GetResource();
2536         Вызывает RecordData.LooseParameterResourceLocation->Clear()
2537         Вызывает FD3D12ResourceLocation::TransferOwnership(*RecordData.LooseParameterResourceLocation, ResourceLocation)
2539         Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2540           Объявляет — FD3D12Resource* NewResource = RecordData.LooseParameterResourceLocation->GetResource();
2541           Если (CurrentResource != NewResource)
2543             Вызывает UpdatePersistentReferencedResource(WorkerIndex, CurrentResource, -1)
2544             Вызывает UpdatePersistentReferencedResource(WorkerIndex, NewResource, 1)
2549   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2550     Операция — else { AddDynamicReferencedResource(WorkerIndex, ResourceLocation.GetResource()); }
2557 Возвращает ConstantBufferView
```

<a id="sym-1268368"></a>

## FD3D12RayTracingShaderBindingTableInternal::ClearHitRecordData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2560 · function

```
void FD3D12RayTracingShaderBindingTableInternal::ClearHitRecordData(uint32 WorkerIndex,uint32 RecordIndex)
```

AST · строки 2560–2605

```
2562 Если (Lifetime != ERayTracingShaderBindingTableLifetime::Persistent)
2564   Завершает вызов без значения
2567 Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2569 Перебор — for (FRecordUpdateUniformBufferListener* Listener : RecordData.UpdateUniformBufferListeners)
2571   Вызывает Listener->Reset(WorkerIndex)
2572   Операция — delete Listener
2575 Если (RecordData.LooseParameterResourceLocation)
2577   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2578     Вызывает UpdatePersistentReferencedResource(WorkerIndex, RecordData.LooseParameterResourceLocation->GetResource(), -1)
2580   Операция — delete RecordData.LooseParameterResourceLocation
2581   Записывает в RecordData.LooseParameterResourceLocation значение nullptr
2584 Если (RecordData.UpdateGeometryListener.Geometry)
2586   Вызывает RecordData.UpdateGeometryListener.Geometry->RemoveUpdateListener(&RecordData.UpdateGeometryListener)
2589 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
2590   Перебор — for (FRecordUpdateShaderResourceRenameListener* Listener : RecordData.ReferencedShaderResourceListeners)
2592     Вызывает Listener->Reset(WorkerIndex)
2593     Операция — delete Listener
2596   Перебор — for (FRecordUpdateTextureReferenceReplaceListener* Listener : RecordData.ReferencedTextureReferenceListeners)
2598     Вызывает Listener->Reset(WorkerIndex)
2599     Операция — delete Listener
2604 Вызывает RecordData.Reset()
```

<a id="sym-1268369"></a>

## FD3D12RayTracingShaderBindingTableInternal::RemoveUpdateUniformBufferListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2607 · function

```
void FD3D12RayTracingShaderBindingTableInternal::RemoveUpdateUniformBufferListener(uint32 RecordIndex,FRecordUpdateUniformBufferListener * Listener)
```

AST · строки 2607–2625

```
2609 Объявляет — bool bFound = false;
2610 Цикл — for (int32 Index = 0; Index < HitRecordData[RecordIndex].UpdateUniformBufferListeners.Num(); ++Index)
2612   Если (HitRecordData[RecordIndex].UpdateUniformBufferListeners[Index] == Listener)
2614     Вызывает HitRecordData[RecordIndex].UpdateUniformBufferListeners.RemoveAt(Index)
2617     Вызывает Listener->Reset(0)
2618     Операция — delete Listener
2620     Записывает в bFound значение true
2621     Выходит из ближайшего цикла или switch — break;
2624 Вызывает check(bFound)
```

<a id="sym-1268370"></a>

## FD3D12RayTracingShaderBindingTableInternal::RemoveUpdateRayTracingGeometryListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2627 · function

```
void FD3D12RayTracingShaderBindingTableInternal::RemoveUpdateRayTracingGeometryListener(uint32 RecordIndex,FRecordUpdateRayTracingGeometryListener * Listener)
```

AST · строки 2627–2632

```
2629 Объявляет — FRecordData& RecordData = HitRecordData[RecordIndex];
2630 Вызывает check(&RecordData.UpdateGeometryListener == Listener && RecordData.UpdateGeometryListener.Geometry != nullptr)
2631 Вызывает RecordData.UpdateGeometryListener.Reset()
```

<a id="sym-1268371"></a>

## FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::FShaderRecordCacheKey

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2642 · prototype

```
FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::FShaderRecordCacheKey()
```

Явное объявление · строки 2642–2642

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268372"></a>

## FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::FShaderRecordCacheKey

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2643 · function

```
FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::FShaderRecordCacheKey(uint32 InNumUniformBuffers,FRHIUniformBuffer * const * InUniformBuffers,uint32 InShaderIndex)
```

AST · строки 2643–2653

```
2645 Записывает в ShaderIndex значение InShaderIndex
2647 Вызывает check(InNumUniformBuffers <= MaxUniformBuffers)
2648 Записывает в NumUniformBuffers значение FMath::Min(MaxUniformBuffers, InNumUniformBuffers)
2650 Объявляет — const uint64 DataSizeInBytes = sizeof(FRHIUniformBuffer*) * NumUniformBuffers;
2651 Вызывает FMemory::Memcpy(UniformBuffers, InUniformBuffers, DataSizeInBytes)
2652 Записывает в Hash значение FShaderHash::HashBuffer(UniformBuffers, DataSizeInBytes).Hash
```

<a id="sym-1268373"></a>

## FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::operator ==

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2655 · function

```
bool FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey::operator ==(const FShaderRecordCacheKey & Other) const
```

AST · строки 2655–2667

```
2657 Если (Hash != Other.Hash)
2657   Возвращает false
2658 Если (ShaderIndex != Other.ShaderIndex)
2658   Возвращает false
2659 Если (NumUniformBuffers != Other.NumUniformBuffers)
2659   Возвращает false
2661 Цикл — for (uint32 BufferIndex = 0; BufferIndex < NumUniformBuffers; ++BufferIndex)
2663   Если (UniformBuffers[BufferIndex] != Other.UniformBuffers[BufferIndex])
2663     Возвращает false
2666 Возвращает true
```

<a id="sym-1268374"></a>

## FD3D12RayTracingShaderBindingTableInternal::GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2669 · function

```
uint32 FD3D12RayTracingShaderBindingTableInternal::GetTypeHash(const FShaderRecordCacheKey & Key)
```

Возвращает результат uint32 с аргументами Key.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2669–2672

```
2671 Возвращает uint32(Key.Hash)
```

<a id="sym-1268375"></a>

## FD3D12RayTracingShaderBindingTableInternal::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2675 · function

```
void FD3D12RayTracingShaderBindingTableInternal::UpdateResidency(FD3D12CommandContext & CommandContext) const
```

AST · строки 2675–2693

```
2678 Объявляет — bool bWasAlreadyInSet = false;
2679 Вызывает CommandContext.RayTracingShaderTables.FindOrAdd(UniqueId, bWasAlreadyInSet)
2680 Если (bWasAlreadyInSet)
2682   Завершает вызов без значения
2685 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderTableUpdateResidency)
2687 Перебор — for (FD3D12Resource* Resource : ReferencedResources)
2689   Вызывает CommandContext.UpdateResidency(Resource)
2692 Вызывает CommandContext.UpdateResidency(Buffer->GetResource())
```

<a id="sym-1268376"></a>

## CreateSpecializedStateObjects

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2730 · function

```
void CreateSpecializedStateObjects(ID3D12Device5 * RayTracingDevice,ID3D12RootSignature * GlobalRootSignature,uint32 MaxAttributeSizeInBytes,uint32 MaxPayloadSizeInBytes,const FD3D12RayTracingShaderLibrary & RayGenShaders,const TArray<FD3D12RayTracingPipelineCache::FEntry * > & UniqueShaderCollections,const TMap<FShaderHash,int32> & RayGenShaderIndexByHash,TArray<TRefCountPtr<ID3D12StateObject>> & OutSpecializedStateObjects,TArray<int32> & OutSpecializationIndices)
```

AST · строки 2730–2861

```
2741 Объявляет — static constexpr uint32 MaxSpecializationBuckets = FD3D12RayTracingPipelineInfo::MaxPerformanceGroups;
2743 Если (RayGenShaders.Shaders.Num() <= 1)
2746   Завершает вызов без значения
2750 Вызывает OutSpecializationIndices.Reserve(RayGenShaders.Shaders.Num())
2751 Цикл — for (int32 It = 0; It < RayGenShaders.Shaders.Num(); ++It)
2753   Вызывает OutSpecializationIndices.Add(INDEX_NONE)
2756 Операция — struct FRayGenShaderSpecialization { D3D12_EXISTING_COLLECTION_DESC Desc = {}; int32 ShaderIndex = INDEX_NONE; }
2761 Объявляет — TArray<FRayGenShaderSpecialization> RayGenShaderCollectionBuckets[MaxSpecializationBuckets];
2762 Объявляет — TArray<D3D12_EXISTING_COLLECTION_DESC> ShaderCollectionDescs;
2767 Объявляет — uint32 MaxPerformanceGroupRGS = 0;
2768 Объявляет — uint32 MinPerformanceGroupRGS = MaxSpecializationBuckets - 1;
2769 Объявляет — uint32 MaxPerformanceGroupOther = 0;
2770 Объявляет — uint32 MinPerformanceGroupOther = MaxSpecializationBuckets - 1;
2771 Объявляет — int32 LastRayGenShaderCollectionIndex = INDEX_NONE;
2773 Цикл — for (int32 EntryIndex = 0; EntryIndex < UniqueShaderCollections.Num(); ++EntryIndex)
2775   Объявляет — FD3D12RayTracingPipelineCache::FEntry* Entry = UniqueShaderCollections[EntryIndex];
2777   Объявляет — const uint32 Group = FMath::Min<uint32>(Entry->PipelineInfo.PerformanceGroup, MaxSpecializationBuckets);
2779   Если (Entry->CollectionType == FD3D12RayTracingPipelineCache::ECollectionType::RayGen)
2781     Записывает в MaxPerformanceGroupRGS значение FMath::Max<uint32>(MaxPerformanceGroupRGS, Group)
2782     Записывает в MinPerformanceGroupRGS значение FMath::Min<uint32>(MinPerformanceGroupRGS, Group)
2783     Записывает в LastRayGenShaderCollectionIndex значение EntryIndex
2785   Иначе
2787     Вызывает checkf(EntryIndex > LastRayGenShaderCollectionIndex, TEXT("Ray generation shaders are expected to be first in the UniqueShaderCollections list."))
2789     Записывает в MaxPerformanceGroupOther значение FMath::Max<uint32>(MaxPerformanceGroupOther, Group)
2790     Записывает в MinPerformanceGroupOther значение FMath::Min<uint32>(MinPerformanceGroupOther, Group)
2793     Вызывает ShaderCollectionDescs.Add(Entry->GetCollectionDesc())
2797 Если (MinPerformanceGroupRGS == MaxPerformanceGroupRGS)
2800   Завершает вызов без значения
2804 Цикл — for (int32 EntryIndex = 0; EntryIndex <= LastRayGenShaderCollectionIndex; ++EntryIndex)
2806   Объявляет — FD3D12RayTracingPipelineCache::FEntry* Entry = UniqueShaderCollections[EntryIndex];
2808   Вызывает check(Entry->CollectionType == FD3D12RayTracingPipelineCache::ECollectionType::RayGen)
2811   Объявляет — const uint32 SpecializationBucket = FMath::Min<uint32>(Entry->PipelineInfo.PerformanceGroup, MinPerformanceGroupOther);
2814   Если (SpecializationBucket > 0)
2816     Объявляет — FRayGenShaderSpecialization Specialization;
2817     Записывает в Specialization.Desc значение Entry->GetCollectionDesc()
2818     Записывает в Specialization.ShaderIndex значение RayGenShaderIndexByHash.FindChecked(Entry->Shader->GetHash())
2819     Вызывает RayGenShaderCollectionBuckets[SpecializationBucket].Add(Specialization)
2823 Вызывает OutSpecializedStateObjects.Reserve(MaxSpecializationBuckets)
2825 Объявляет — const uint32 ShaderCollectionDescsSize = ShaderCollectionDescs.Num();
2827 Перебор — for (const TArray<FRayGenShaderSpecialization>& SpecializationBucket : RayGenShaderCollectionBuckets)
2829   Если (SpecializationBucket.IsEmpty())
2831     Переходит к следующей итерации — continue;
2834   Объявляет — const int32 SpecializationIndex = OutSpecializedStateObjects.Num();
2836   Перебор — for (const FRayGenShaderSpecialization& Specialization : SpecializationBucket)
2839     Вызывает ShaderCollectionDescs.Add(Specialization.Desc)
2840     Записывает в OutSpecializationIndices[Specialization.ShaderIndex] значение SpecializationIndex
2843   Объявляет — TRefCountPtr<ID3D12StateObject> SpecializedPSO = CreateRayTracingStateObject( RayTracingDevice, {}, // Libraries, {}, // LibraryExports, MaxAttributeSizeInBytes, MaxPayloadSizeInBytes, {}, // HitGroups GlobalRootSignature, {}, // LocalRootSignatures {}, // LocalRootSignatureAssociations, ShaderCollectionDescs, D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE);
2856   Вызывает OutSpecializedStateObjects.Add(SpecializedPSO)
2859   Вызывает ShaderCollectionDescs.SetNum(ShaderCollectionDescsSize)
```

<a id="sym-1268377"></a>

## FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2863 · function

```
FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState(FD3D12Device * Device,const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 2863–3241

```
2863 Инициализирует — : FRHIRayTracingPipelineState(Initializer), Device(Device)
2867 Вызывает SCOPE_CYCLE_COUNTER(STAT_RTPSO_CreatePipeline)
2868 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RTPSO_CreatePipeline)
2870 Вызывает checkf(Initializer.GetRayGenTable().Num() > 0 || Initializer.bPartial, TEXT("Ray tracing pipelines must have at leat one ray generation shader."))
2871 Вызывает checkf(Initializer.bPartial || Initializer.GetHitGroupTable().Num() > 0, TEXT("Ray tracing pipelines must have at leat one hit shader."))
2873 Объявляет — uint64 TotalCreationTime = 0;
2874 Объявляет — uint64 CompileTime = 0;
2875 Объявляет — uint64 LinkTime = 0;
2876 Объявляет — uint32 NumCacheHits = 0;
2878 Обновляет TotalCreationTime операцией -= с FPlatformTime::Cycles64()
2880 Объявляет — ID3D12Device5* RayTracingDevice = Device->GetParentAdapter()->GetD3DDevice5();
2882 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerHitGroups = Initializer.GetHitGroupTable();
2883 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerMissShaders = Initializer.GetMissTable();
2884 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerRayGenShaders = Initializer.GetRayGenTable();
2885 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerCallableShaders = Initializer.GetCallableTable();
2887 Объявляет — FRHIShaderBindingLayout ShaderBindingLayout = Initializer.ShaderBindingLayout ? *Initializer.ShaderBindingLayout : FRHIShaderBindingLayout();
2889 Объявляет — const uint32 MaxTotalShaders = InitializerRayGenShaders.Num() + InitializerMissShaders.Num() + InitializerHitGroups.Num() + InitializerCallableShaders.Num();
2890 Вызывает checkf(MaxTotalShaders >= 1, TEXT("Ray tracing pipelines are expected to contain at least one shader"))
2892 Объявляет — FD3D12RayTracingPipelineCache* PipelineCache = Device->GetRayTracingPipelineCache();
2896 Записывает в GlobalRootSignature значение PipelineCache->GetGlobalRootSignature(ShaderBindingLayout)
2898 Объявляет — const FD3D12RayTracingPipelineState* BasePipeline = GRHISupportsRayTracingPSOAdditions ? FD3D12DynamicRHI::ResourceCast(Initializer.BasePipeline.GetReference()) : nullptr;
2902 Если (BasePipeline)
2904   Записывает в PipelineShaderHashes значение BasePipeline->PipelineShaderHashes
2906 Вызывает PipelineShaderHashes.Reserve(MaxTotalShaders)
2908 Объявляет — TArray<FD3D12RayTracingPipelineCache::FEntry*> UniqueShaderCollections;
2909 Вызывает UniqueShaderCollections.Reserve(MaxTotalShaders)
2911 Объявляет — FGraphEventArray CompileCompletionList;
2912 Вызывает CompileCompletionList.Reserve(MaxTotalShaders)
2916 Объявляет — auto AddShaderCollection = [Device, ShaderBindingLayoutHash = ShaderBindingLayout.GetHash(), GlobalRootSignature = this->GlobalRootSignature, PipelineCache, &UniqueShaderHashes = this->PipelineShaderHashes, &UniqueShaderCollections, &Initializer, &NumCacheHits, &CompileTime, &CompileCompletionList] (FD3D12RayTracingShader* Shader, FD3D12RayTracingPipelineCache::ECollectionType CollectionType) { // verify that that the same shader binding layout is used for all shaders in the RTPSO or not sampling any resources uint32 TotalResourceCount = Shader->ResourceCounts.NumCBs + Shader->ResourceCounts.NumSRVs + Shader->ResourceCounts.NumUAVs + Shader->ResourceCounts.NumSamplers; if (TotalResourceCount != 0 && Shader->ShaderBindingLayoutHash != ShaderBindingLayoutHash) { UE_LOGF(LogD3D12RHI, Warning, "Raytracing shader with with entry point %ls, name %ls and ShaderBindingLayout hash %u doesn't match the RTPSO ShaderBindingLayout hash %u.", *Shader->EntryPoint, Shader->GetShaderName(), Shader->ShaderBindingLayoutHash, ShaderBindingLayoutHash); ensure(false); } bool bIsAlreadyInSet = false; const uint64 ShaderHash = GetShaderHash64(Shader); UniqueShaderHashes.Add(ShaderHash, &bIsAlreadyInSet); bool bCacheHit = false; CompileTime -= FPlatformTime::Cycles64(); FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = PipelineCache->GetOrCompileShader( Device, Shader, GlobalRootSignature, Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, !Initializer.bPartial, //< partial PSOs are not required CollectionType, CompileCompletionList, &bCacheHit); CompileTime += FPlatformTime::Cycles64(); if (!bIsAlreadyInSet) { UniqueShaderCollections.Add(ShaderCacheEntry); if (bCacheHit) NumCacheHits++; } return ShaderCacheEntry; };
2960 Объявляет — TArray<FD3D12RayTracingPipelineCache::FEntry*> RayGenShaderEntries;
2962 Вызывает RayGenShaders.Reserve(InitializerRayGenShaders.Num())
2963 Вызывает RayGenShaderEntries.Reserve(InitializerRayGenShaders.Num())
2964 Объявляет — TMap<FShaderHash, int32> RayGenShaderIndexByHash;
2966 Вызывает checkf(UniqueShaderCollections.Num() == 0, TEXT("Ray generation shaders are expected to be first in the UniqueShaderCollections list."))
2968 Перебор — for (FRHIRayTracingShader* ShaderRHI : InitializerRayGenShaders)
2970   Объявляет — FD3D12RayTracingShader* Shader = FD3D12DynamicRHI::ResourceCast(ShaderRHI);
2971   Вызывает checkf(!Shader->UsesGlobalUniformBuffer(), TEXT("Global uniform buffers are not implemented for ray generation shaders"))
2973   Объявляет — FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = AddShaderCollection(Shader, FD3D12RayTracingPipelineCache::ECollectionType::RayGen);
2975   Вызывает RayGenShaderEntries.Add(ShaderCacheEntry)
2976   Вызывает RayGenShaderIndexByHash.Add(Shader->GetHash(), RayGenShaders.Shaders.Num())
2977   Вызывает RayGenShaders.Shaders.Add(Shader)
2980 Записывает в MaxHitGroupViewDescriptors значение 0
2981 Записывает в MaxLocalRootSignatureSize значение 0
2986 Объявляет — TArray<FD3D12RayTracingPipelineCache::FEntry*> MissShaderEntries;
2987 Вызывает MissShaders.Reserve(InitializerMissShaders.Num())
2988 Вызывает MissShaderEntries.Reserve(InitializerMissShaders.Num())
2990 Перебор — for (FRHIRayTracingShader* ShaderRHI : InitializerMissShaders)
2992   Объявляет — FD3D12RayTracingShader* Shader = FD3D12DynamicRHI::ResourceCast(ShaderRHI);
2994   Вызывает checkf(Shader, TEXT("A valid ray tracing shader must be provided for all elements in the FRayTracingPipelineStateInitializer miss shader table."))
2995   Вызывает checkf(!Shader->UsesGlobalUniformBuffer(), TEXT("Global uniform buffers are not implemented for ray tracing miss shaders"))
2997   Объявляет — const uint32 ShaderViewDescriptors = Shader->ResourceCounts.NumSRVs + Shader->ResourceCounts.NumUAVs;
2998   Записывает в MaxHitGroupViewDescriptors значение FMath::Max(MaxHitGroupViewDescriptors, ShaderViewDescriptors)
2999   Записывает в MaxLocalRootSignatureSize значение FMath::Max(MaxLocalRootSignatureSize, Shader->LocalRootSignature->GetTotalRootSignatureSizeInBytes())
3001   Объявляет — FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = AddShaderCollection(Shader, FD3D12RayTracingPipelineCache::ECollectionType::Miss);
3003   Вызывает MissShaderEntries.Add(ShaderCacheEntry)
3004   Вызывает MissShaders.Shaders.Add(Shader)
3009 Объявляет — TArray<FD3D12RayTracingPipelineCache::FEntry*> HitGroupEntries;
3010 Вызывает HitGroupShaders.Reserve(InitializerHitGroups.Num())
3011 Вызывает HitGroupEntries.Reserve(InitializerHitGroups.Num())
3013 Перебор — for (FRHIRayTracingShader* ShaderRHI : InitializerHitGroups)
3015   Объявляет — FD3D12RayTracingShader* Shader = FD3D12DynamicRHI::ResourceCast(ShaderRHI);
3017   Вызывает checkf(Shader, TEXT("A valid ray tracing hit group shader must be provided for all elements in the FRayTracingPipelineStateInitializer hit group table."))
3019   Объявляет — const uint32 ShaderViewDescriptors = Shader->ResourceCounts.NumSRVs + Shader->ResourceCounts.NumUAVs;
3020   Записывает в MaxHitGroupViewDescriptors значение FMath::Max(MaxHitGroupViewDescriptors, ShaderViewDescriptors)
3021   Записывает в MaxLocalRootSignatureSize значение FMath::Max(MaxLocalRootSignatureSize, Shader->LocalRootSignature->GetTotalRootSignatureSizeInBytes())
3023   Объявляет — FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = AddShaderCollection(Shader, FD3D12RayTracingPipelineCache::ECollectionType::HitGroup);
3025   Вызывает HitGroupEntries.Add(ShaderCacheEntry)
3026   Вызывает HitGroupShaders.Shaders.Add(Shader)
3031 Объявляет — TArray<FD3D12RayTracingPipelineCache::FEntry*> CallableShaderEntries;
3032 Вызывает CallableShaders.Reserve(InitializerCallableShaders.Num())
3033 Вызывает CallableShaderEntries.Reserve(InitializerCallableShaders.Num())
3035 Перебор — for (FRHIRayTracingShader* ShaderRHI : InitializerCallableShaders)
3037   Объявляет — FD3D12RayTracingShader* Shader = FD3D12DynamicRHI::ResourceCast(ShaderRHI);
3039   Вызывает checkf(Shader, TEXT("A valid ray tracing shader must be provided for all elements in the FRayTracingPipelineStateInitializer callable shader table."))
3040   Вызывает checkf(!Shader->UsesGlobalUniformBuffer(), TEXT("Global uniform buffers are not implemented for ray tracing callable shaders"))
3042   Объявляет — const uint32 ShaderViewDescriptors = Shader->ResourceCounts.NumSRVs + Shader->ResourceCounts.NumUAVs;
3043   Записывает в MaxHitGroupViewDescriptors значение FMath::Max(MaxHitGroupViewDescriptors, ShaderViewDescriptors)
3044   Записывает в MaxLocalRootSignatureSize значение FMath::Max(MaxLocalRootSignatureSize, Shader->LocalRootSignature->GetTotalRootSignatureSizeInBytes())
3046   Объявляет — FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = AddShaderCollection(Shader, FD3D12RayTracingPipelineCache::ECollectionType::Callable);
3048   Вызывает CallableShaderEntries.Add(ShaderCacheEntry)
3049   Вызывает CallableShaders.Shaders.Add(Shader)
3052 Вызывает check(Initializer.GetMaxLocalBindingDataSize() >= MaxLocalRootSignatureSize)
3056 Обновляет CompileTime операцией -= с FPlatformTime::Cycles64()
3058 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(CompileCompletionList)
3060 Обновляет CompileTime операцией += с FPlatformTime::Cycles64()
3062 Если (Initializer.bPartial)
3065   Завершает вызов без значения
3068 Объявляет — TArray<D3D12_EXISTING_COLLECTION_DESC> UniqueShaderCollectionDescs;
3069 Вызывает UniqueShaderCollectionDescs.Reserve(MaxTotalShaders)
3070 Перебор — for (FD3D12RayTracingPipelineCache::FEntry* Entry : UniqueShaderCollections)
3072   Вызывает UniqueShaderCollectionDescs.Add(Entry->GetCollectionDesc())
3077 Обновляет LinkTime операцией -= с FPlatformTime::Cycles64()
3080 Если (BasePipeline && GRayTracingSpecializeStateObjects == 0)
3082   Если (UniqueShaderCollectionDescs.Num() == 0)
3085     Записывает в StateObject значение BasePipeline->StateObject.GetReference()
3087   Иначе
3090     Объявляет — TArray<D3D12_STATE_SUBOBJECT> Subobjects;
3092     Объявляет — int32 SubobjectIndex = 0;
3093     Вызывает Subobjects.Reserve(UniqueShaderCollectionDescs.Num() + 1)
3095     Объявляет — D3D12_STATE_OBJECT_CONFIG StateObjectConfig = {};
3096     Записывает в StateObjectConfig.Flags значение D3D12_STATE_OBJECT_FLAG_ALLOW_STATE_OBJECT_ADDITIONS
3097     Вызывает Subobjects.Add(D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_STATE_OBJECT_CONFIG, &StateObjectConfig })
3099     Перебор — for (const D3D12_EXISTING_COLLECTION_DESC& Collection : UniqueShaderCollectionDescs)
3101       Вызывает Subobjects.Add(D3D12_STATE_SUBOBJECT{ D3D12_STATE_SUBOBJECT_TYPE_EXISTING_COLLECTION, &Collection })
3104     Объявляет — D3D12_STATE_OBJECT_DESC Desc = {};
3105     Записывает в Desc.Type значение D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE
3106     Записывает в Desc.NumSubobjects значение Subobjects.Num()
3107     Записывает в Desc.pSubobjects значение Subobjects.GetData()
3109     Объявляет — ID3D12Device7* Device7 = Device->GetParentAdapter()->GetD3DDevice7();
3111     Вызывает VERIFYD3D12RESULT(Device7->AddToStateObject(&Desc, BasePipeline->StateObject.GetReference(), IID_PPV_ARGS(StateObject.GetInitReference())))
3116 Иначе
3118   Записывает в StateObject значение CreateRayTracingStateObject( RayTracingDevice, {}, // Libraries, {}, // LibraryExports, Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, {}, // HitGroups GlobalRootSignature, {}, // LocalRootSignatures {}, // LocalRootSignatureAssociations, UniqueShaderCollectionDescs, D3D12_STATE_OBJECT_TYPE_RAYTRACING_PIPELINE)
3131   Если (StateObject == nullptr)
3133     Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Failed to a create raytracing pipeline state")
3137 Если (GRayTracingSpecializeStateObjects != 0 && Initializer.GetRayGenTable().Num() > 1)
3139   Вызывает CreateSpecializedStateObjects( RayTracingDevice, GlobalRootSignature, Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, RayGenShaders, UniqueShaderCollections, RayGenShaderIndexByHash, SpecializedStateObjects, // out param SpecializationIndices // out param )
3152 Обновляет LinkTime операцией += с FPlatformTime::Cycles64()
3154 Объявляет — HRESULT QueryInterfaceResult = StateObject->QueryInterface(IID_PPV_ARGS(PipelineProperties.GetInitReference()));
3155 Вызывает checkf(SUCCEEDED(QueryInterfaceResult), TEXT("Failed to query pipeline properties from the ray tracing pipeline state object. Result=%08x"), QueryInterfaceResult)
3159 Вызывает check(HitGroupEntries.Num() == InitializerHitGroups.Num())
3161 Объявляет — auto GetEntryShaderIdentifier = [Properties = PipelineProperties.GetReference()](FD3D12RayTracingPipelineCache::FEntry* Entry) -> FD3D12ShaderIdentifier { if (Entry->Identifier.IsValid()) { return Entry->Identifier; } else { return GetShaderIdentifier(Properties, Entry->GetPrimaryExportNameChars()); } };
3173 Вызывает HitGroupShaders.Identifiers.SetNumUninitialized(InitializerHitGroups.Num())
3174 Цикл — for (int32 HitGroupIndex = 0; HitGroupIndex < HitGroupEntries.Num(); ++HitGroupIndex)
3176   Записывает в HitGroupShaders.Identifiers[HitGroupIndex] значение GetEntryShaderIdentifier(HitGroupEntries[HitGroupIndex])
3179 Вызывает RayGenShaders.Identifiers.SetNumUninitialized(RayGenShaderEntries.Num())
3180 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < RayGenShaderEntries.Num(); ++ShaderIndex)
3182   Записывает в RayGenShaders.Identifiers[ShaderIndex] значение GetEntryShaderIdentifier(RayGenShaderEntries[ShaderIndex])
3185 Вызывает MissShaders.Identifiers.SetNumUninitialized(MissShaderEntries.Num())
3186 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < MissShaderEntries.Num(); ++ShaderIndex)
3188   Записывает в MissShaders.Identifiers[ShaderIndex] значение GetEntryShaderIdentifier(MissShaderEntries[ShaderIndex])
3191 Вызывает CallableShaders.Identifiers.SetNumUninitialized(CallableShaderEntries.Num())
3192 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < CallableShaderEntries.Num(); ++ShaderIndex)
3194   Записывает в CallableShaders.Identifiers[ShaderIndex] значение GetEntryShaderIdentifier(CallableShaderEntries[ShaderIndex])
3197 Записывает в PipelineStackSize значение PipelineProperties->GetPipelineStackSize()
3199 Обновляет TotalCreationTime операцией += с FPlatformTime::Cycles64()
3203 Ветка препроцессора — #if !NO_LOGGING
3206   Вызывает ShaderStats.Reserve(UniqueShaderCollections.Num())
3207   Перебор — for (FD3D12RayTracingPipelineCache::FEntry* Entry : UniqueShaderCollections)
3209     Объявляет — FShaderStats Stats;
3210     Записывает в Stats.Name значение *(Entry->Shader->EntryPoint)
3211     Записывает в Stats.ShaderSize значение Entry->Shader->Code.Num()
3212     Записывает в Stats.CompileTimeMS значение Entry->CompileTimeMS
3214     Ветка препроцессора — #if PLATFORM_WINDOWS
3215       Если (Entry->Shader->GetFrequency() == SF_RayGen)
3217         Записывает в Stats.StackSize значение uint32(PipelineProperties->GetShaderStackSize(*(Entry->ExportNames[0])))
3221     Вызывает ShaderStats.Add(Stats)
3224   Вызывает ShaderStats.Sort([](const FShaderStats& A, const FShaderStats& B) { return B.CompileTimeMS < A.CompileTimeMS; })
3226   Объявляет — const double TotalCreationTimeMS = 1000.0 * FPlatformTime::ToSeconds64(TotalCreationTime);
3228   Объявляет — const double CreationTimeWarningThresholdMS = 10.0;
3229   Объявляет — const double BackgroundCreatingTimeWarningThresholdMS = 1000.0;
3230   Если (TotalCreationTimeMS > (Initializer.bBackgroundCompilation ? CreationTimeWarningThresholdMS : BackgroundCreatingTimeWarningThresholdMS))
3232     Объявляет — const double CompileTimeMS = 1000.0 * FPlatformTime::ToSeconds64(CompileTime);
3233     Объявляет — const double LinkTimeMS = 1000.0 * FPlatformTime::ToSeconds64(LinkTime);
3234     Объявляет — const uint32 NumUniqueShaders = UniqueShaderCollections.Num();
3235     Вызывает UE_LOGF(LogD3D12RHI, Log, "Creating RTPSO with %d shaders (%d cached, %d new) took %.2f ms. Compile time %.2f ms, link time %.2f ms.", PipelineShaderHashes.Num(), NumCacheHits, NumUniqueShaders - NumCacheHits, (float)TotalCreationTimeMS, (float)CompileTimeMS, (float)LinkTimeMS)
```

<a id="sym-1268378"></a>

## FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550702

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 2920 · function

```
FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550702(FD3D12RayTracingShader* Shader, FD3D12RayTracingPipelineCache::ECollectionType CollectionType)
```

Лямбда AST · строки 2920–2956

```
2916 Захват лямбды — [Device, ShaderBindingLayoutHash = ShaderBindingLayout.GetHash(), GlobalRootSignature = this->GlobalRootSignature, PipelineCache, &UniqueShaderHashes = this->PipelineShaderHashes, &UniqueShaderCollections, &Initializer, &NumCacheHits, &CompileTime, &CompileCompletionList]
2922 Объявляет — uint32 TotalResourceCount = Shader->ResourceCounts.NumCBs + Shader->ResourceCounts.NumSRVs + Shader->ResourceCounts.NumUAVs + Shader->ResourceCounts.NumSamplers;
2923 Если (TotalResourceCount != 0 && Shader->ShaderBindingLayoutHash != ShaderBindingLayoutHash)
2925   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Raytracing shader with with entry point %ls, name %ls and ShaderBindingLayout hash %u doesn't match the RTPSO ShaderBindingLayout hash %u.", *Shader->EntryPoint, Shader->GetShaderName(), Shader->ShaderBindingLayoutHash, ShaderBindingLayoutHash)
2927   Вызывает ensure(false)
2930 Объявляет — bool bIsAlreadyInSet = false;
2931 Объявляет — const uint64 ShaderHash = GetShaderHash64(Shader);
2932 Вызывает UniqueShaderHashes.Add(ShaderHash, &bIsAlreadyInSet)
2934 Объявляет — bool bCacheHit = false;
2936 Обновляет CompileTime операцией -= с FPlatformTime::Cycles64()
2938 Объявляет — FD3D12RayTracingPipelineCache::FEntry* ShaderCacheEntry = PipelineCache->GetOrCompileShader( Device, Shader, GlobalRootSignature, Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes, !Initializer.bPartial, //< partial PSOs are not required CollectionType, CompileCompletionList, &bCacheHit);
2946 Обновляет CompileTime операцией += с FPlatformTime::Cycles64()
2948 Если (!bIsAlreadyInSet)
2950   Вызывает UniqueShaderCollections.Add(ShaderCacheEntry)
2952   Если (bCacheHit)
2952     Операция — NumCacheHits++
2955 Возвращает ShaderCacheEntry
```

<a id="sym-1268379"></a>

## FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550802

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3162 · function

```
FD3D12ShaderIdentifier FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550802(FD3D12RayTracingPipelineCache::FEntry* Entry)
```

Лямбда AST · строки 3162–3171

```
3161 Захват лямбды — [Properties = PipelineProperties.GetReference()]
3163 Если (Entry->Identifier.IsValid())
3165   Возвращает Entry->Identifier
3167 Иначе
3169   Возвращает GetShaderIdentifier(Properties, Entry->GetPrimaryExportNameChars())
```

<a id="sym-1268380"></a>

## FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550902

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3224 · function

```
FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState::__anon801d06550902(const FShaderStats& A, const FShaderStats& B)
```

Лямбда AST · строки 3224–3224

```
3224 Захват лямбды — []
3224 Возвращает B.CompileTimeMS < A.CompileTimeMS
```

<a id="sym-1268381"></a>

## FD3D12RayTracingShaderBindingTable::FD3D12RayTracingShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3249 · function

```
FD3D12RayTracingShaderBindingTable FD3D12RayTracingShaderBindingTable::FD3D12RayTracingShaderBindingTable(FRHICommandListBase & RHICmdList,FD3D12Adapter * Adapter,const FRayTracingShaderBindingTableInitializer & InInitializer)
```

AST · строки 3249–3260

```
3250 Инициализирует — : FRHIShaderBindingTable(InInitializer), FD3D12AdapterChild(Adapter)
3252 Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingAllocatedSBT)
3254 Вызывает checkf(Initializer.NumMissShaderSlots >= 1, TEXT("Need at least 1 miss shader slot."))
3256 Перебор — for (FD3D12Device* Device : Adapter->GetDevices())
3258   Вызывает InitForDevice(RHICmdList, Device)
```

<a id="sym-1268382"></a>

## FD3D12RayTracingShaderBindingTable::~FD3D12RayTracingShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3262 · function

```
FD3D12RayTracingShaderBindingTable::~FD3D12RayTracingShaderBindingTable()
```

AST · строки 3262–3271

```
3264 Перебор — for (auto& Table : ShaderTablesPerGPU)
3266   Операция — delete Table
3267   Записывает в Table значение nullptr
3270 Вызывает DEC_DWORD_STAT(STAT_D3D12RayTracingAllocatedSBT)
```

<a id="sym-1268383"></a>

## FD3D12RayTracingShaderBindingTable::GetTableForDevice

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3273 · function

```
FD3D12RayTracingShaderBindingTableInternal * FD3D12RayTracingShaderBindingTable::GetTableForDevice(FD3D12Device * Device)
```

AST · строки 3273–3277

```
3275 Объявляет — const uint32 GPUIndex = Device->GetGPUIndex();
3276 Возвращает ShaderTablesPerGPU[GPUIndex]
```

<a id="sym-1268384"></a>

## FD3D12RayTracingShaderBindingTable::GetInlineBindingDataSizeAndStride

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3279 · function

```
FRHISizeAndStride FD3D12RayTracingShaderBindingTable::GetInlineBindingDataSizeAndStride() const
```

AST · строки 3279–3287

```
3282 Если (ShaderTablesPerGPU[0])
3284   Возвращает ShaderTablesPerGPU[0]->GetInlineBindingDataSizeAndStride()
3286 Возвращает FRHISizeAndStride{0,0}
```

<a id="sym-1268385"></a>

## FD3D12RayTracingShaderBindingTable::InitForDevice

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3291 · function

```
void FD3D12RayTracingShaderBindingTable::InitForDevice(FRHICommandListBase & RHICmdList,FD3D12Device * Device)
```

AST · строки 3291–3300

```
3293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShaderTableInit)
3294 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12CreateShaderTable)
3296 Объявляет — const uint32 GPUIndex = Device->GetGPUIndex();
3298 Вызывает check(ShaderTablesPerGPU[GPUIndex] == nullptr)
3299 Записывает в ShaderTablesPerGPU[GPUIndex] значение new FD3D12RayTracingShaderBindingTableInternal(RHICmdList, Initializer, Device)
```

<a id="sym-1268386"></a>

## FD3D12Device::InitRayTracing

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3305 · function

```
void FD3D12Device::InitRayTracing()
```

AST · строки 3305–3313

```
3307 Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6)
3309   Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT"))
3310   Вызывает check(RayTracingPipelineCache == nullptr)
3311   Записывает в RayTracingPipelineCache значение new FD3D12RayTracingPipelineCache(GetParentAdapter())
```

<a id="sym-1268387"></a>

## FD3D12Device::CleanupRayTracing

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3315 · function

```
void FD3D12Device::CleanupRayTracing()
```

AST · строки 3315–3328

```
3317 Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6)
3319   Операция — delete RayTracingPipelineCache
3320   Записывает в RayTracingPipelineCache значение nullptr
3322   Перебор — for (FD3D12Queue& Queue : Queues)
3324     Операция — delete Queue.RayTracingDispatchRaysDescBuffer
3325     Записывает в Queue.RayTracingDispatchRaysDescBuffer значение nullptr
```

<a id="sym-1268388"></a>

## FD3D12DynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3330 · function

```
FRayTracingAccelerationStructureSize FD3D12DynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

AST · строки 3330–3352

```
3332 Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS BuildInputs = {};
3333 Записывает в BuildInputs.Type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL
3334 Записывает в BuildInputs.DescsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
3335 Записывает в BuildInputs.NumDescs значение Initializer.MaxNumInstances
3336 Записывает в BuildInputs.Flags значение TranslateRayTracingAccelerationStructureFlags(Initializer.BuildFlags)
3338 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
3340 Объявляет — FRayTracingAccelerationStructureSize SizeInfo = {};
3341 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; ++GPUIndex)
3343   Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO PrebuildInfo = {};
3344   Вызывает Adapter.GetDevice(GPUIndex)->GetRaytracingAccelerationStructurePrebuildInfo(&BuildInputs, &PrebuildInfo)
3346   Записывает в SizeInfo.ResultSize значение FMath::Max(SizeInfo.ResultSize, PrebuildInfo.ResultDataMaxSizeInBytes)
3347   Записывает в SizeInfo.BuildScratchSize значение FMath::Max(SizeInfo.BuildScratchSize, PrebuildInfo.ScratchDataSizeInBytes)
3348   Записывает в SizeInfo.UpdateScratchSize значение FMath::Max(SizeInfo.UpdateScratchSize, PrebuildInfo.UpdateScratchDataSizeInBytes)
3351 Возвращает SizeInfo
```

<a id="sym-1268389"></a>

## GetRayTracingAccelerationStructureBuildFlags

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3354 · function

```
ERayTracingAccelerationStructureFlags GetRayTracingAccelerationStructureBuildFlags(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 3354–3389

```
3356 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = ERayTracingAccelerationStructureFlags::None;
3358 Если (Initializer.bFastBuild)
3360   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastBuild
3362 Иначе
3364   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastTrace
3367 Если (Initializer.bAllowUpdate)
3369   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
3372 Если (!Initializer.bFastBuild && !Initializer.bAllowUpdate && Initializer.bAllowCompaction && GD3D12RayTracingAllowCompaction && (uint32(GD3D12RayTracingCompactionMinPrimitiveCount) < Initializer.TotalPrimitiveCount))
3374   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction)
3377 Если (GRayTracingDebugForceBuildMode == 1)
3379   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastBuild)
3380   Вызывает EnumRemoveFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastTrace)
3382 Иначе
3382   Если (GRayTracingDebugForceBuildMode == 2)
3384     Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastTrace)
3385     Вызывает EnumRemoveFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastBuild)
3388 Возвращает BuildFlags
```

<a id="sym-1268390"></a>

## GeometryUsesLinearSweptSpheres

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3391 · function

```
bool GeometryUsesLinearSweptSpheres(const FRayTracingGeometryInitializer & Initializer)
```

Результат определяет оператор == для левого операнда Initializer.GeometryType и правого операнда RTGT_LinearSweptSpheres.

AST · строки 3391–3394

```
3393 Возвращает Initializer.GeometryType == RTGT_LinearSweptSpheres
```

<a id="sym-1268391"></a>

## TranslateRayTracingGeometryDescs

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3396 · function

```
void TranslateRayTracingGeometryDescs(const FRayTracingGeometryInitializer & Initializer,TArrayView<D3D12_RAYTRACING_GEOMETRY_DESC> Output)
```

AST · строки 3396–3466

```
3398 Вызывает check(Output.Num() == Initializer.Segments.Num())
3399 Вызывает check(!GeometryUsesLinearSweptSpheres(Initializer))
3401 Объявляет — uint32 ComputedPrimitiveCountForValidation = 0;
3403 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
3405   Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
3407   Вызывает checkf(Segment.VertexBuffer, TEXT("Position vertex buffer is required for ray tracing geometry."))
3408   Вызывает checkf(Segment.VertexBufferStride, TEXT("Non-zero position vertex buffer stride is required."))
3409   Вызывает checkf(Segment.VertexBufferStride % 4 == 0, TEXT("Position vertex buffer stride must be aligned to 4 bytes for ByteAddressBuffer loads to work."))
3411   Вызывает checkf(Segment.MaxVertices != 0 || Segment.NumPrimitives == 0, TEXT("FRayTracingGeometrySegment.MaxVertices for '%s' must contain number of positions in the vertex buffer or maximum index buffer value+1 if index buffer is provided."), *Initializer.DebugName.ToString())
3415   Объявляет — D3D12_RAYTRACING_GEOMETRY_DESC& Desc = Output[SegmentIndex];
3416   Записывает в Desc значение {}
3418   Записывает в Desc.Flags значение TranslateSegmentToGeometryFlags(Segment)
3420   Выбор ветви — switch (Initializer.GeometryType)
3422     Ветка RTGT_Triangles
3423       Вызывает checkf(Segment.VertexBufferElementType == VET_Float3 || Segment.VertexBufferElementType == VET_Float4, TEXT("Only float3/4 vertex buffers are currently implemented."))
3425       Вызывает checkf(Segment.VertexBufferStride >= 12, TEXT("Only deinterleaved float3 position vertex buffers are currently implemented."))
3427       Записывает в Desc.Type значение D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES
3428       Записывает в Desc.Triangles.VertexFormat значение TranslateRayTracingVertexElementType(Segment.VertexBufferElementType)
3429       Вызывает checkf(Desc.Triangles.VertexFormat != DXGI_FORMAT_UNKNOWN, TEXT("Unknown vertex format %d - not currently implemented"), int(Desc.Triangles.VertexFormat))
3431       Если (Initializer.IndexBuffer)
3433         Объявляет — uint32 IndexStride = Initializer.IndexBuffer->GetStride();
3434         Вызывает check(Initializer.IndexBuffer->GetSize() >= (Segment.FirstPrimitive + Segment.NumPrimitives) * FD3D12RayTracingGeometry::IndicesPerTriangle * IndexStride + Initializer.IndexBufferOffset)
3439         Записывает в Desc.Triangles.IndexFormat значение DXGI_FORMAT_R32_UINT
3440         Записывает в Desc.Triangles.IndexCount значение Segment.NumPrimitives * FD3D12RayTracingGeometry::IndicesPerTriangle
3441         Записывает в Desc.Triangles.VertexCount значение Segment.MaxVertices
3443       Иначе
3446         Вызывает checkf(Initializer.Segments.Num() == 1, TEXT("Non-indexed geometry with multiple segments is not implemented."))
3447         Записывает в Desc.Triangles.IndexFormat значение DXGI_FORMAT_UNKNOWN
3448         Записывает в Desc.Triangles.VertexCount значение FMath::Min<uint32>(Segment.MaxVertices, Initializer.TotalPrimitiveCount * 3)
3450       Выходит из ближайшего цикла или switch — break;
3452     Ветка RTGT_Procedural
3453       Вызывает checkf(Segment.VertexBufferStride >= (2 * sizeof(FVector3f)), TEXT("Procedural geometry vertex buffer must contain at least 2xFloat3 that defines 3D bounding boxes of primitives."))
3455       Записывает в Desc.Type значение D3D12_RAYTRACING_GEOMETRY_TYPE_PROCEDURAL_PRIMITIVE_AABBS
3456       Записывает в Desc.AABBs.AABBCount значение Segment.NumPrimitives
3457       Выходит из ближайшего цикла или switch — break;
3458     Ветка default
3459       Вызывает checkf(false, TEXT("Unexpected ray tracing geometry type"))
3460       Выходит из ближайшего цикла или switch — break;
3463   Обновляет ComputedPrimitiveCountForValidation операцией += с Segment.NumPrimitives
3465 Вызывает check(ComputedPrimitiveCountForValidation == Initializer.TotalPrimitiveCount)
```

<a id="sym-1268392"></a>

## TranslateRayTracingGeometryDescsEx

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3468 · function

```
void TranslateRayTracingGeometryDescsEx(const FRayTracingGeometryInitializer & Initializer,TArrayView<NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX> Output)
```

AST · строки 3468–3523

```
3470 Вызывает check(GeometryUsesLinearSweptSpheres(Initializer))
3471 Вызывает check(Output.Num() == Initializer.Segments.Num())
3473 Объявляет — uint32 ComputedPrimitiveCountForValidation = 0;
3475 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
3477   Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
3479   Вызывает checkf(Segment.VertexBuffer, TEXT("Position vertex buffer is required for ray tracing geometry."))
3480   Вызывает checkf(Segment.VertexBufferStride, TEXT("Non-zero position vertex buffer stride is required."))
3481   Вызывает checkf(Segment.VertexBufferStride % 4 == 0, TEXT("Position vertex buffer stride must be aligned to 4 bytes for ByteAddressBuffer loads to work."))
3483   Вызывает checkf(Segment.MaxVertices != 0 || Segment.NumPrimitives == 0, TEXT("FRayTracingGeometrySegment.MaxVertices for '%s' must contain number of positions in the vertex buffer or maximum index buffer value+1 if index buffer is provided."), *Initializer.DebugName.ToString())
3487   Объявляет — NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX& Desc = Output[SegmentIndex];
3488   Записывает в Desc значение {}
3490   Записывает в Desc.flags значение TranslateSegmentToGeometryFlags(Segment)
3494   Записывает в Desc.type значение NVAPI_D3D12_RAYTRACING_GEOMETRY_TYPE_LSS_EX
3496   Вызывает checkf(Segment.VertexBufferStride >= sizeof(FVector4f), TEXT("LSS vertex buffer must contain at least float4 that defines control point."))
3498   Объявляет — uint32 IndexStride = Initializer.IndexBuffer->GetStride();
3499   Вызывает check(Initializer.IndexBuffer->GetSize() >= (Segment.FirstPrimitive + Segment.NumPrimitives) * FD3D12RayTracingGeometry::IndicesPerLinearSweptSphere * IndexStride + Initializer.IndexBufferOffset)
3502   Записывает в Desc.lss значение {}
3503   Записывает в Desc.lss.vertexCount значение Segment.MaxVertices
3504   Записывает в Desc.lss.indexCount значение Segment.NumPrimitives * FD3D12RayTracingGeometry::IndicesPerLinearSweptSphere
3505   Записывает в Desc.lss.primitiveCount значение Segment.NumPrimitives
3506   Записывает в Desc.lss.vertexPositionBuffer.StartAddress значение 0
3507   Записывает в Desc.lss.vertexPositionBuffer.StrideInBytes значение 4 * sizeof(float)
3508   Записывает в Desc.lss.vertexPositionFormat значение DXGI_FORMAT_R32G32B32_FLOAT
3509   Записывает в Desc.lss.vertexRadiusBuffer.StartAddress значение 3 * sizeof(float)
3510   Записывает в Desc.lss.vertexRadiusBuffer.StrideInBytes значение 4 * sizeof(float)
3511   Записывает в Desc.lss.vertexRadiusFormat значение DXGI_FORMAT_R32_FLOAT
3512   Записывает в Desc.lss.indexFormat значение DXGI_FORMAT_R32_UINT
3513   Записывает в Desc.lss.indexBuffer.StartAddress значение 0
3514   Записывает в Desc.lss.indexBuffer.StrideInBytes значение sizeof(uint32)
3515   Записывает в Desc.lss.endcapMode значение NVAPI_D3D12_RAYTRACING_LSS_ENDCAP_MODE_NONE
3516   Записывает в Desc.lss.primitiveFormat значение NVAPI_D3D12_RAYTRACING_LSS_PRIMITIVE_FORMAT_LIST
3519   Обновляет ComputedPrimitiveCountForValidation операцией += с Segment.NumPrimitives
3522 Вызывает check(ComputedPrimitiveCountForValidation == Initializer.TotalPrimitiveCount)
```

<a id="sym-1268393"></a>

## FD3D12DynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3527 · function

```
FRayTracingAccelerationStructureSize FD3D12DynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

AST с фрагментами · строки 3527–3641

```
3530 Объявляет — const bool bHasOfflineMetadata = Initializer.OfflineDataHeader.IsValid();
3532 Если (bHasOfflineMetadata)
3534   Объявляет — FRayTracingAccelerationStructureOfflineMetadata OfflineBvhMetadata = RHIGetRayTracingGeometryOfflineMetadata(Initializer.OfflineDataHeader);
3536   Объявляет — FRayTracingAccelerationStructureSize SizeInfo = {};
3537   Записывает в SizeInfo.ResultSize значение Align(OfflineBvhMetadata.Size, GRHIRayTracingAccelerationStructureAlignment)
3539   Возвращает SizeInfo
3543 Объявляет — FRayTracingAccelerationStructureSize SizeInfo = {};
3545 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = GetRayTracingAccelerationStructureBuildFlags(Initializer);
3547 Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS PrebuildDescInputs = {};
3549 Объявляет — TArray<D3D12_RAYTRACING_GEOMETRY_DESC, TInlineAllocator<32>> GeometryDescs;
3550 Ветка препроцессора — #if WITH_NVAPI
3551   Объявляет — TArray<NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX, TInlineAllocator<1>> GeometryDescsEx;
3552   Если (GeometryUsesLinearSweptSpheres(Initializer))
3554     Вызывает GeometryDescsEx.SetNumUninitialized(Initializer.Segments.Num())
3555     Вызывает TranslateRayTracingGeometryDescsEx(Initializer, GeometryDescsEx)
3557   Фрагмент с неоднозначным синтаксисом — else
3560 Вызывает GeometryDescs.SetNumUninitialized(Initializer.Segments.Num())
3561 Вызывает TranslateRayTracingGeometryDescs(Initializer, GeometryDescs)
3564 Записывает в PrebuildDescInputs.Type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL
3565 Записывает в PrebuildDescInputs.DescsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
3566 Записывает в PrebuildDescInputs.NumDescs значение GeometryDescs.Num()
3567 Записывает в PrebuildDescInputs.pGeometryDescs значение GeometryDescs.GetData()
3568 Записывает в PrebuildDescInputs.Flags значение TranslateRayTracingAccelerationStructureFlags(BuildFlags)
3570 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
3574 Объявляет — static const DXGI_FORMAT ValidIndexBufferFormats[] = { DXGI_FORMAT_R16_UINT, DXGI_FORMAT_R32_UINT };
3575 Объявляет — static const DXGI_FORMAT NullIndexBufferFormats[] = { DXGI_FORMAT_UNKNOWN };
3577 Объявляет — TArrayView<const DXGI_FORMAT> IndexFormats = Initializer.IndexBuffer.IsValid() ? MakeArrayView(ValidIndexBufferFormats) : MakeArrayView(NullIndexBufferFormats);
3581 Перебор — for (DXGI_FORMAT IndexFormat : IndexFormats)
3583   Перебор — for (D3D12_RAYTRACING_GEOMETRY_DESC& GeometryDesc : GeometryDescs)
3585     Если (GeometryDesc.Type == D3D12_RAYTRACING_GEOMETRY_TYPE_TRIANGLES)
3587       Записывает в GeometryDesc.Triangles.IndexFormat значение IndexFormat
3590   Ветка препроцессора — #if WITH_NVAPI
3591     Перебор — for (NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX& GeometryDescEx : GeometryDescsEx)
3593       Вызывает check(GeometryDescEx.type == NVAPI_D3D12_RAYTRACING_GEOMETRY_TYPE_LSS_EX)
3594       Записывает в GeometryDescEx.lss.indexFormat значение IndexFormat
3599   Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; ++GPUIndex)
3601     Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO PrebuildInfo = {};
3603     Ветка препроцессора — #if WITH_NVAPI
3604       Если (GeometryUsesLinearSweptSpheres(Initializer))
3606         Объявляет — NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_EX InputsEx = {};
3607         Записывает в InputsEx.type значение PrebuildDescInputs.Type
3608         Записывает в InputsEx.flags значение static_cast<NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS_EX>(PrebuildDescInputs.Flags)
3609         Записывает в InputsEx.descsLayout значение PrebuildDescInputs.DescsLayout
3610         Записывает в InputsEx.geometryDescStrideInBytes значение sizeof(NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX)
3611         Записывает в InputsEx.instanceDescs значение 0ULL
3612         Записывает в InputsEx.numDescs значение GeometryDescsEx.Num()
3613         Записывает в InputsEx.pGeometryDescs значение GeometryDescsEx.GetData()
3615         Объявляет — NVAPI_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_EX_PARAMS PrebuildParams = {};
3616         Записывает в PrebuildParams.version значение NVAPI_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_EX_PARAMS_VER
3617         Записывает в PrebuildParams.pDesc значение &InputsEx
3618         Записывает в PrebuildParams.pInfo значение &PrebuildInfo
3620         Объявляет — ID3D12Device5* RayTracingDevice = Adapter.GetD3DDevice5();
3621         Объявляет — NvAPI_Status status = NvAPI_D3D12_GetRaytracingAccelerationStructurePrebuildInfoEx(RayTracingDevice, &PrebuildParams);
3622         Вызывает check(status == NVAPI_OK)
3624       Фрагмент с неоднозначным синтаксисом — else
3627     Вызывает Adapter.GetDevice(GPUIndex)->GetRaytracingAccelerationStructurePrebuildInfo(&PrebuildDescInputs, &PrebuildInfo)
3630     Записывает в SizeInfo.ResultSize значение FMath::Max(SizeInfo.ResultSize, PrebuildInfo.ResultDataMaxSizeInBytes)
3631     Записывает в SizeInfo.BuildScratchSize значение FMath::Max(SizeInfo.BuildScratchSize, PrebuildInfo.ScratchDataSizeInBytes)
3632     Записывает в SizeInfo.UpdateScratchSize значение FMath::Max(SizeInfo.UpdateScratchSize, PrebuildInfo.UpdateScratchDataSizeInBytes)
3636 Записывает в SizeInfo.ResultSize значение Align(SizeInfo.ResultSize, GRHIRayTracingAccelerationStructureAlignment)
3637 Записывает в SizeInfo.BuildScratchSize значение Align(SizeInfo.BuildScratchSize, GRHIRayTracingScratchBufferAlignment)
3638 Записывает в SizeInfo.UpdateScratchSize значение Align(FMath::Max(1ULL, SizeInfo.UpdateScratchSize), GRHIRayTracingScratchBufferAlignment)
3640 Возвращает SizeInfo
```

<a id="sym-1268394"></a>

## FD3D12DynamicRHI::RHIGetRayTracingGeometryOfflineMetadata

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3643 · function

```
FRayTracingAccelerationStructureOfflineMetadata FD3D12DynamicRHI::RHIGetRayTracingGeometryOfflineMetadata(const FRayTracingGeometryOfflineDataHeader & OfflineDataHeader)
```

AST · строки 3643–3656

```
3645 Операция — static_assert(sizeof(FD3D12RayTracingOfflineBvhHeader) <= sizeof(FRayTracingGeometryOfflineDataHeader), "FRayTracingGeometryOfflineDataHeader must be large enough to fit FOfflineBVHHeader");
3647 Объявляет — FD3D12RayTracingOfflineBvhHeader BvhHeader;
3648 Вызывает FMemory::Memcpy(&BvhHeader, &OfflineDataHeader, sizeof(BvhHeader))
3650 Объявляет — FRayTracingAccelerationStructureOfflineMetadata Metadata;
3651 Записывает в Metadata.Size значение BvhHeader.Size
3652 Записывает в Metadata.SerializedSize значение BvhHeader.SerializedSize
3653 Записывает в Metadata.SerializedOffset значение 0
3655 Возвращает Metadata
```

<a id="sym-1268395"></a>

## FD3D12DynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3658 · function

```
FRayTracingPipelineStateRHIRef FD3D12DynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 3658–3664

```
3660 Объявляет — FD3D12Device* Device = GetAdapter().GetDevice(0);
3661 Объявляет — FD3D12RayTracingPipelineState* Result = new FD3D12RayTracingPipelineState(Device, Initializer);
3663 Возвращает Result
```

<a id="sym-1268396"></a>

## FD3D12DynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3666 · function

```
FRayTracingGeometryRHIRef FD3D12DynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 3666–3670

```
3668 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
3669 Возвращает new FD3D12RayTracingGeometry(RHICmdList, &Adapter, Initializer)
```

<a id="sym-1268397"></a>

## FD3D12DynamicRHI::RHICreateRayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3672 · function

```
FRayTracingSceneRHIRef FD3D12DynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 3672–3679

```
3674 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateRayTracingScene)
3676 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
3678 Возвращает new FD3D12RayTracingScene(&Adapter, MoveTemp(Initializer))
```

<a id="sym-1268398"></a>

## FD3D12DynamicRHI::RHICreateShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3681 · function

```
FShaderBindingTableRHIRef FD3D12DynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

AST · строки 3681–3688

```
3683 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateRayTracingScene)
3685 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
3687 Возвращает new FD3D12RayTracingShaderBindingTable(RHICmdList, &Adapter, Initializer)
```

<a id="sym-1268399"></a>

## CreateRayTracingBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3696 · function

```
TRefCountPtr<FD3D12Buffer> CreateRayTracingBuffer(FD3D12Adapter * Adapter,uint32 GPUIndex,uint64 Size,ERayTracingBufferType Type,const FDebugName & DebugName)
```

AST · строки 3696–3757

```
3698 Объявляет — FString DebugNameString = DebugName.ToString();
3700 Вызывает checkf(Size != 0, TEXT("Attempting to create ray tracing %s buffer of zero size. Debug name: %s"), Type == ERayTracingBufferType::AccelerationStructure ? TEXT("AccelerationStructure") : TEXT("Scratch"), *DebugNameString)
3704 Объявляет — TRefCountPtr<FD3D12Buffer> Result;
3706 Объявляет — ID3D12ResourceAllocator* ResourceAllocator = nullptr;
3707 Объявляет — FRHIGPUMask GPUMask = FRHIGPUMask::FromIndex(GPUIndex);
3708 Объявляет — bool bHasInitialData = false;
3710 Если (Type == ERayTracingBufferType::AccelerationStructure)
3712   Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(Size, D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE);
3713   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(*DebugNameString, Size, 0, BUF_AccelerationStructure) .SetInitialState(ERHIAccess::BVHWrite) .SetGPUMask(GPUMask);
3719   Записывает в Result значение Adapter->CreateRHIBuffer( ResourceDesc, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT, CreateDesc, ED3D12ResourceStateMode::SingleState, ED3D12Access::BVHRead | ED3D12Access::BVHWrite )
3727 Иначе
3727   Если (Type == ERayTracingBufferType::Scratch)
3732     Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = CD3DX12_RESOURCE_DESC::Buffer(Size, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
3733     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(*DebugNameString, Size, 0, BUF_UnorderedAccess) .SetInitialState(ERHIAccess::UAVCompute) .SetGPUMask(GPUMask);
3738     Записывает в Result значение Adapter->CreateRHIBuffer( ResourceDesc, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT, CreateDesc, ED3D12ResourceStateMode::Default, ED3D12Access::UAVCompute )
3748     Объявляет — ID3D12Pageable* HeapResource = Result->GetResource()->GetPageable();
3749     Вызывает Adapter->SetResidencyPriority(HeapResource, D3D12_RESIDENCY_PRIORITY_HIGH, GPUIndex, Size)
3751   Иначе
3753     Вызывает checkNoEntry()
3756 Возвращает Result
```

<a id="sym-1268400"></a>

## GetGeometryInitializerDebugString

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3759 · function

```
FString GetGeometryInitializerDebugString(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 3759–3781

```
3761 Объявляет — TStringBuilder<128> Result;
3763 Операция — Result << "DebugName=" << Initializer.DebugName.ToString()
3764 Операция — Result << " NumSegments=" << Initializer.Segments.Num()
3765 Операция — Result << " NumPrims=" << Initializer.TotalPrimitiveCount
3766 Если (Initializer.IndexBuffer)
3768   Операция — Result << " IndexStride=" << Initializer.IndexBuffer->GetStride()
3770 Иначе
3772   Операция — Result << " NonIndexed"
3775 Если (Initializer.OfflineData)
3777   Операция — Result << " HasOfflineData"
3780 Возвращает Result.ToString()
```

<a id="sym-1268401"></a>

## FD3D12RayTracingGeometry::FD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3783 · function

```
FD3D12RayTracingGeometry::FD3D12RayTracingGeometry(FRHICommandListBase & RHICmdList,FD3D12Adapter * Adapter,const FRayTracingGeometryInitializer & InInitializer)
```

AST · строки 3783–3931

```
3784 Инициализирует — : FRHIRayTracingGeometry(InInitializer), FD3D12AdapterChild(Adapter)
3786 Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingAllocatedBLAS)
3788 Объявляет — static const FName NAME_BLAS("BLAS");
3790 Записывает в DebugName значение !Initializer.DebugName.IsNone() ? Initializer.DebugName : NAME_BLAS
3791 Записывает в OwnerName значение Initializer.OwnerName
3793 Вызывает PerGPUData.SetNum(GNumExplicitGPUsForRendering)
3795 Вызывает RegisterD3D12RayTracingGeometry(this)
3797 Вызывает checkf(Initializer.Segments.Num() > 0, TEXT("Ray tracing geometry must be initialized with at least one segment."))
3799 Вызывает SetDirty(FRHIGPUMask::All(), true)
3801 Объявляет — const bool bHasOfflineMetadata = Initializer.OfflineDataHeader.IsValid();
3802 Объявляет — FRayTracingAccelerationStructureOfflineMetadata OfflineBvhMetadata;
3804 Если (bHasOfflineMetadata)
3806   Записывает в OfflineBvhMetadata значение RHIGetRayTracingGeometryOfflineMetadata(InInitializer.OfflineDataHeader)
3809 Объявляет — const void* SourceData = nullptr;
3811 Если (Initializer.OfflineData != nullptr)
3813   Вызывает checkf(bHasOfflineMetadata, TEXT("OfflineData provided in Initializer has data but OfflineDataHeader is not valid."))
3815   Записывает в SourceData значение Initializer.OfflineData->GetResourceData()
3817   Объявляет — const uint32 SourceDataSize = Initializer.OfflineData->GetResourceDataSize();
3818   Вызывает checkf(SourceDataSize >= OfflineBvhMetadata.SerializedSize, TEXT("OfflineData provided in Initializer has %u bytes but FD3D12RayTracingGeometry expected %u bytes."), SourceDataSize, OfflineBvhMetadata.SerializedSize)
3821 Если (SourceData != nullptr)
3823   Вызывает checkf(!InInitializer.bAllowUpdate, TEXT("FD3D12RayTracingGeometry doesn't support updating BVH created using offline data."))
3827 Если (SourceData != nullptr)
3829   Записывает в SizeInfo.ResultSize значение OfflineBvhMetadata.Size
3830   Записывает в SizeInfo.BuildScratchSize значение 0
3831   Записывает в SizeInfo.UpdateScratchSize значение 0
3833   Записывает в AccelerationStructureCompactedSize значение OfflineBvhMetadata.Size
3834   Ветка препроцессора — #if WITH_NVAPI
3835     Вызывает check(!GeometryUsesLinearSweptSpheres(Initializer))
3838 Иначе
3841   Записывает в SizeInfo значение RHICalcRayTracingGeometrySize(Initializer)
3844 Вызывает checkf(SizeInfo.ResultSize != 0, TEXT("Unexpected acceleration structure buffer size (0).\nGeometry initializer details:\n%s"), *GetGeometryInitializerDebugString(Initializer))
3851 Если (Initializer.Type == ERayTracingGeometryInitializerType::StreamingDestination)
3853   Завершает вызов без значения
3857 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; PerGPUState.AccelerationStructureBuffer = CreateRayTracingBuffer(Adapter, GPUIndex, SizeInfo.ResultSize, ERayTracingBufferType::AccelerationStructure, DebugName); PerGPUState.AccelerationStructureBuffer->SetOwnerName(OwnerName); INC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); INC_MEMORY_STAT_BY(STAT_D3D12RayTracingBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); if (Initializer.bAllowUpdate) { INC_MEMORY_STAT_BY(STAT_D3D12RayTracingDynamicBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); } else { INC_MEMORY_STAT_BY(STAT_D3D12RayTracingStaticBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); } })
3876 Выбор ветви — switch (Initializer.GeometryType)
3878   Ветка RTGT_Triangles
3878     Вызывает INC_DWORD_STAT_BY(STAT_D3D12RayTracingTrianglesBLAS , Initializer.TotalPrimitiveCount)
3878     Выходит из ближайшего цикла или switch — break;
3879   Ветка RTGT_Procedural
3879     Вызывает INC_DWORD_STAT_BY(STAT_D3D12RayTracingProceduralPrimitivesBLAS, Initializer.TotalPrimitiveCount)
3879     Выходит из ближайшего цикла или switch — break;
3880   Ветка RTGT_LinearSweptSpheres
3880     Вызывает INC_DWORD_STAT_BY(STAT_D3D12RayTracingLinearSweptSpheresBLAS , Initializer.TotalPrimitiveCount)
3880     Выходит из ближайшего цикла или switch — break;
3883 Объявляет — const bool bForRendering = Initializer.Type == ERayTracingGeometryInitializerType::Rendering;
3884 Если (SourceData != nullptr)
3886   Объявляет — FD3D12Device* Device = Adapter->GetDevice(0);
3888   Объявляет — FD3D12ResourceLocation SrcResourceLoc(Device);
3889   Объявляет — uint8* DstDataBase = (uint8*)Adapter->GetUploadHeapAllocator(0).AllocUploadResource(OfflineBvhMetadata.SerializedSize, 256, SrcResourceLoc);
3890   Вызывает FMemory::Memcpy(DstDataBase, SourceData, OfflineBvhMetadata.SerializedSize)
3892   Вызывает RHICmdList.EnqueueLambda([this, SrcResourceLoc = MoveTemp(SrcResourceLoc), bForRendering](FRHICommandListBase& ExecutingCmdList) { FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; FD3D12Buffer* AccelerationStructure = PerGPUState.AccelerationStructureBuffer; Context.RayTracingCommandList()->CopyRaytracingAccelerationStructure( AccelerationStructure->ResourceLocation.GetGPUVirtualAddress(), SrcResourceLoc.GetGPUVirtualAddress(), D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_DESERIALIZE ); Context.UpdateResidency(SrcResourceLoc.GetResource()); Context.UpdateResidency(AccelerationStructure->GetResource()); Context.ConditionalSplitCommandList(); if (bForRendering) { RegisterAsRenameListener(GPUIndex); SetupHitGroupSystemParameters(GPUIndex); } }); SetDirty(FRHIGPUMask::All(), false); })
3921   Вызывает Initializer.OfflineData->Discard()
3923 Иначе
3926   Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { RegisterAsRenameListener(GPUIndex); })
```

<a id="sym-1268402"></a>

## FD3D12RayTracingGeometry::FD3D12RayTracingGeometry::__anon801d06550a02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3893 · function

```
FD3D12RayTracingGeometry::FD3D12RayTracingGeometry::__anon801d06550a02(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 3893–3919

```
3892 Захват лямбды — [this, SrcResourceLoc = MoveTemp(SrcResourceLoc), bForRendering]
3894 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; FD3D12Buffer* AccelerationStructure = PerGPUState.AccelerationStructureBuffer; Context.RayTracingCommandList()->CopyRaytracingAccelerationStructure( AccelerationStructure->ResourceLocation.GetGPUVirtualAddress(), SrcResourceLoc.GetGPUVirtualAddress(), D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_DESERIALIZE ); Context.UpdateResidency(SrcResourceLoc.GetResource()); Context.UpdateResidency(AccelerationStructure->GetResource()); Context.ConditionalSplitCommandList(); if (bForRendering) { RegisterAsRenameListener(GPUIndex); SetupHitGroupSystemParameters(GPUIndex); } })
3918 Вызывает SetDirty(FRHIGPUMask::All(), false)
```

<a id="sym-1268403"></a>

## FD3D12RayTracingGeometry::Swap

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3933 · function

```
void FD3D12RayTracingGeometry::Swap(FD3D12RayTracingGeometry & Other)
```

AST · строки 3933–3962

```
3935 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { ::Swap(PerGPUData[GPUIndex].AccelerationStructureBuffer, Other.PerGPUData[GPUIndex].AccelerationStructureBuffer); ::Swap(PerGPUData[GPUIndex].bIsAccelerationStructureDirty, Other.PerGPUData[GPUIndex].bIsAccelerationStructureDirty); })
3940 Вызывает ::Swap(AccelerationStructureCompactedSize, Other.AccelerationStructureCompactedSize)
3942 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { UnregisterAsRenameListener(GPUIndex); })
3947 Записывает в Initializer значение Other.Initializer
3949 Записывает в DebugName значение !Initializer.DebugName.IsNone() ? Initializer.DebugName : FName("BLAS")
3951 Вызывает checkf(Initializer.Segments.Num() > 0, TEXT("Ray tracing geometry must be initialized with at least one segment."))
3953 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { RegisterAsRenameListener(GPUIndex); SetupHitGroupSystemParameters(GPUIndex); })
3959 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
3960   Операция — ++ResourceGeneration
```

<a id="sym-1268404"></a>

## FD3D12RayTracingGeometry::ReleaseUnderlyingResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 3964 · function

```
void FD3D12RayTracingGeometry::ReleaseUnderlyingResource()
```

AST · строки 3964–4037

```
3966 Вызывает UnregisterD3D12RayTracingGeometry(this)
3969 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; if (PerGPUState.bHasPendingCompactionRequests) { check(PerGPUState.AccelerationStructureBuffer); FD3D12Device* Device = PerGPUState.AccelerationStructureBuffer.GetReference()->GetParentDevice(); bool bRequestFound = Device->GetRayTracingCompactionRequestHandler()->ReleaseRequest(this); check(bRequestFound); PerGPUState.bHasPendingCompactionRequests = false; } })
3983 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; PerGPUState.HitGroupSystemIndexBufferSRV.Reset(); PerGPUState.HitGroupSystemSegmentVertexBufferSRVs.Empty(); UnregisterAsRenameListener(GPUIndex); })
3992 Перебор — for (FPerGPUState& GPUState : PerGPUData)
3994   Если (GPUState.AccelerationStructureBuffer)
3996     Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, GPUState.AccelerationStructureBuffer->GetSize())
3997     Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingBLASMemory, GPUState.AccelerationStructureBuffer->GetSize())
3999     Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = GetRayTracingAccelerationStructureBuildFlags(Initializer);
4000     Если (EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
4002       Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingDynamicBLASMemory, GPUState.AccelerationStructureBuffer->GetSize())
4004     Иначе
4006       Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingStaticBLASMemory, GPUState.AccelerationStructureBuffer->GetSize())
4011 Если (Initializer.Type != ERayTracingGeometryInitializerType::StreamingSource)
4013   Выбор ветви — switch (Initializer.GeometryType)
4015     Ветка RTGT_Triangles
4015       Вызывает DEC_DWORD_STAT_BY(STAT_D3D12RayTracingTrianglesBLAS , Initializer.TotalPrimitiveCount)
4015       Выходит из ближайшего цикла или switch — break;
4016     Ветка RTGT_Procedural
4016       Вызывает DEC_DWORD_STAT_BY(STAT_D3D12RayTracingProceduralPrimitivesBLAS, Initializer.TotalPrimitiveCount)
4016       Выходит из ближайшего цикла или switch — break;
4017     Ветка RTGT_LinearSweptSpheres
4017       Вызывает DEC_DWORD_STAT_BY(STAT_D3D12RayTracingLinearSweptSpheresBLAS , Initializer.TotalPrimitiveCount)
4017       Выходит из ближайшего цикла или switch — break;
4020   Вызывает DEC_DWORD_STAT(STAT_D3D12RayTracingAllocatedBLAS)
4024 Перебор — for (FPerGPUState& GPUState : PerGPUData)
4026   Вызывает GPUState.AccelerationStructureBuffer.SafeRelease()
4027   Вызывает GPUState.HitGroupSystemParameters.Empty()
4030 Записывает в Initializer значение {}
4032 Записывает в AccelerationStructureCompactedSize значение 0
4034 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
4035   Операция — ++ResourceGeneration
```

<a id="sym-1268405"></a>

## FD3D12RayTracingGeometry::~FD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4039 · function

```
FD3D12RayTracingGeometry::~FD3D12RayTracingGeometry()
```

AST · строки 4039–4050

```
4043 Перебор — for (ID3D12RayTracingGeometryUpdateListener* UpdateListener : UpdateListeners)
4045   Вызывает UpdateListener->RemoveListener(this)
4047 Вызывает UpdateListeners.Empty()
4049 Вызывает ReleaseUnderlyingResource()
```

<a id="sym-1268406"></a>

## FD3D12RayTracingGeometry::AllocateBufferSRVs

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4052 · function

```
bool FD3D12RayTracingGeometry::AllocateBufferSRVs(uint32 InGPUIndex)
```

AST с фрагментами · строки 4052–4169

```
4054 Объявляет — bool bAnyBuffersUpdated = false;
4056 Объявляет — FPerGPUState& PerGPUState = PerGPUData[InGPUIndex];
4059 Если (Initializer.IndexBuffer && (Initializer.GeometryType == RTGT_Triangles || Initializer.GeometryType == RTGT_LinearSweptSpheres) #if !DO_CHECK // if checks are not enabled then simply early out when HitGroupSystemIndexBufferSRV is already created because we don't support updating them && PerGPUState.HitGroupSystemIndexBufferSRV == nullptr #endif )
4066   Вызывает checkf((Initializer.IndexBufferOffset % RHI_RAW_VIEW_ALIGNMENT) == 0, TEXT("The byte offset of raw views must be a multiple of %d (specified offset: %d)."), RHI_RAW_VIEW_ALIGNMENT, Initializer.IndexBufferOffset)
4068   Объявляет — FD3D12Buffer* IndexBuffer = FD3D12DynamicRHI::ResourceCast(Initializer.IndexBuffer.GetReference());
4073   Объявляет — uint32 MaxPrimitiveCount = 0;
4074   Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
4076     Записывает в MaxPrimitiveCount значение FMath::Max(MaxPrimitiveCount, Segment.FirstPrimitive + Segment.NumPrimitives)
4079   Объявляет — const uint32 PerPrimitiveIndexCount = (Initializer.GeometryType == RTGT_Triangles) ? IndicesPerTriangle : IndicesPerLinearSweptSphere;
4081   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
4082   Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
4083   Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
4084   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
4085   Записывает в SRVDesc.Buffer.FirstElement значение (Initializer.IndexBufferOffset + IndexBuffer->ResourceLocation.GetOffsetFromBaseOfResource()) >> 2u
4086   Записывает в SRVDesc.Buffer.NumElements значение FMath::Max((uint32)1, ((MaxPrimitiveCount * PerPrimitiveIndexCount * IndexBuffer->GetStride()) + 3) >> 2u)
4087   Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
4088   Записывает в SRVDesc.Buffer.StructureByteStride значение 0
4090   Ветка препроцессора — #if DO_CHECK
4091     Если (PerGPUState.HitGroupSystemIndexBufferSRV)
4094       Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC CurrentSRVDesc = PerGPUState.HitGroupSystemIndexBufferSRV->GetD3DDesc();
4095       Вызывает check(SRVDesc.Buffer.FirstElement == CurrentSRVDesc.Buffer.FirstElement && SRVDesc.Buffer.NumElements == CurrentSRVDesc.Buffer.NumElements && IndexBuffer == PerGPUState.HitGroupSystemIndexBufferSRV->GetShaderResource())
4099     Фрагмент с неоднозначным синтаксисом — else
4102   Записывает в PerGPUState.HitGroupSystemIndexBufferSRV значение MakeShared<FD3D12ShaderResourceView>(GetParentAdapter()->GetDevice(InGPUIndex), InGPUIndex > 0 ? PerGPUData[0].HitGroupSystemIndexBufferSRV.Get() : nullptr, ERHIDescriptorType::BufferSRV)
4103   Вызывает PerGPUState.HitGroupSystemIndexBufferSRV->CreateView(IndexBuffer, SRVDesc, FD3D12ShaderResourceView::EFlags::None)
4105   Записывает в bAnyBuffersUpdated значение true
4109 Если (PerGPUState.HitGroupSystemSegmentVertexBufferSRVs.Num() != Initializer.Segments.Num())
4111   Вызывает PerGPUState.HitGroupSystemSegmentVertexBufferSRVs.SetNum(Initializer.Segments.Num())
4114 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
4116   Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
4117   Вызывает checkf((Segment.VertexBufferOffset % RHI_RAW_VIEW_ALIGNMENT) == 0, TEXT("The byte offset of raw views must be a multiple of %d (specified offset: %d)."), RHI_RAW_VIEW_ALIGNMENT, Segment.VertexBufferOffset)
4119   Объявляет — FD3D12Buffer* VertexBuffer = FD3D12DynamicRHI::ResourceCast(Segment.VertexBuffer.GetReference());
4121   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc = {};
4122   Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
4123   Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
4124   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
4125   Записывает в SRVDesc.Buffer.FirstElement значение (Segment.VertexBufferOffset + VertexBuffer->ResourceLocation.GetOffsetFromBaseOfResource()) >> 2u
4126   Если (Initializer.GeometryType == RTGT_Procedural)
4128     Записывает в SRVDesc.Buffer.NumElements значение ((Segment.NumPrimitives * Segment.VertexBufferStride) + 3) / 4
4130   Иначе
4132     Записывает в SRVDesc.Buffer.NumElements значение FMath::Max((uint32)1, ((Segment.MaxVertices * Segment.VertexBufferStride) + 3) / 4)
4134   Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
4135   Записывает в SRVDesc.Buffer.StructureByteStride значение 0
4137   Объявляет — bool bCreateNewSRV = true;
4138   Объявляет — FD3D12ShaderResourceView* CurrentVertexBufferSRV = SegmentIndex < PerGPUState.HitGroupSystemSegmentVertexBufferSRVs.Num() ? PerGPUState.HitGroupSystemSegmentVertexBufferSRVs[SegmentIndex].Get() : nullptr;
4139   Если (CurrentVertexBufferSRV)
4141     Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC CurrentSRVDesc = CurrentVertexBufferSRV->GetD3DDesc();
4142     Если (SRVDesc.Buffer.FirstElement == CurrentSRVDesc.Buffer.FirstElement && SRVDesc.Buffer.NumElements == CurrentSRVDesc.Buffer.NumElements && CurrentVertexBufferSRV->GetShaderResource() == VertexBuffer)
4146       Записывает в bCreateNewSRV значение false
4150   Если (bCreateNewSRV)
4152     Объявляет — FD3D12ShaderResourceView* FirstLinkedObject = nullptr;
4153     Если (InGPUIndex > 0)
4155       Если (PerGPUData[0].HitGroupSystemSegmentVertexBufferSRVs.Num() > SegmentIndex)
4157         Записывает в FirstLinkedObject значение PerGPUData[0].HitGroupSystemSegmentVertexBufferSRVs[SegmentIndex].Get()
4160     Объявляет — TSharedPtr<FD3D12ShaderResourceView> VertexBufferSRV = MakeShared<FD3D12ShaderResourceView>(GetParentAdapter()->GetDevice(InGPUIndex), FirstLinkedObject, ERHIDescriptorType::BufferSRV);
4161     Вызывает VertexBufferSRV->CreateView(VertexBuffer, SRVDesc, FD3D12ShaderResourceView::EFlags::None)
4162     Записывает в PerGPUState.HitGroupSystemSegmentVertexBufferSRVs[SegmentIndex] значение VertexBufferSRV
4164     Записывает в bAnyBuffersUpdated значение true
4168 Возвращает bAnyBuffersUpdated
```

<a id="sym-1268407"></a>

## FD3D12RayTracingGeometry::RegisterAsRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4171 · function

```
void FD3D12RayTracingGeometry::RegisterAsRenameListener(uint32 InGPUIndex)
```

AST · строки 4171–4203

```
4173 Ветка препроцессора — #if !ENABLE_RESIDENCY_MANAGEMENT
4174   Если (AreBindlessResourcesEnabledForRayTracing(GetParentAdapter()))
4176     Завершает вызов без значения
4180 Объявляет — FPerGPUState& PerGPUState = PerGPUData[InGPUIndex];
4182 Вызывает check(!PerGPUState.bRegisteredAsRenameListener)
4184 Объявляет — FD3D12Buffer* IndexBuffer = FD3D12DynamicRHI::ResourceCast(Initializer.IndexBuffer.GetReference(), InGPUIndex);
4185 Если (IndexBuffer)
4187   Вызывает IndexBuffer->AddRenameListener(this)
4190 Объявляет — TArray<FD3D12Buffer*, TInlineAllocator<1>> UniqueVertexBuffers;
4191 Вызывает UniqueVertexBuffers.Reserve(Initializer.Segments.Num())
4192 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
4194   Объявляет — FD3D12Buffer* VertexBuffer = FD3D12DynamicRHI::ResourceCast(Segment.VertexBuffer.GetReference(), InGPUIndex);
4195   Если (VertexBuffer && !UniqueVertexBuffers.Contains(VertexBuffer))
4197     Вызывает VertexBuffer->AddRenameListener(this)
4198     Вызывает UniqueVertexBuffers.Add(VertexBuffer)
4202 Записывает в PerGPUState.bRegisteredAsRenameListener значение true
```

<a id="sym-1268408"></a>

## FD3D12RayTracingGeometry::UnregisterAsRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4205 · function

```
void FD3D12RayTracingGeometry::UnregisterAsRenameListener(uint32 InGPUIndex)
```

AST · строки 4205–4237

```
4207 Объявляет — FPerGPUState& PerGPUState = PerGPUData[InGPUIndex];
4209 Если (!PerGPUState.bRegisteredAsRenameListener)
4211   Завершает вызов без значения
4214 Ветка препроцессора — #if !ENABLE_RESIDENCY_MANAGEMENT
4215   Вызывает check(!AreBindlessResourcesEnabledForRayTracing(GetParentAdapter()))
4218 Объявляет — FD3D12Buffer* IndexBuffer = FD3D12DynamicRHI::ResourceCast(Initializer.IndexBuffer.GetReference(), InGPUIndex);
4219 Если (IndexBuffer)
4221   Вызывает IndexBuffer->RemoveRenameListener(this)
4224 Объявляет — TArray<FD3D12Buffer*, TInlineAllocator<1>> UniqueVertexBuffers;
4225 Вызывает UniqueVertexBuffers.Reserve(Initializer.Segments.Num())
4226 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
4228   Объявляет — FD3D12Buffer* VertexBuffer = FD3D12DynamicRHI::ResourceCast(Segment.VertexBuffer.GetReference(), InGPUIndex);
4229   Если (VertexBuffer && !UniqueVertexBuffers.Contains(VertexBuffer))
4231     Вызывает VertexBuffer->RemoveRenameListener(this)
4232     Вызывает UniqueVertexBuffers.Add(VertexBuffer)
4236 Записывает в PerGPUState.bRegisteredAsRenameListener значение false
```

<a id="sym-1268409"></a>

## FD3D12RayTracingGeometry::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4239 · function

```
void FD3D12RayTracingGeometry::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST · строки 4239–4262

```
4243 Вызывает check(InNewResourceLocation != nullptr)
4245 Ветка препроцессора — #if !ENABLE_RESIDENCY_MANAGEMENT
4246   Вызывает check(!AreBindlessResourcesEnabledForRayTracing(GetParentAdapter()))
4250 Объявляет — uint32 GPUIndex = InRenamedResource->GetParentDevice()->GetGPUIndex();
4251 Если (!AreBindlessResourcesEnabledForRayTracing(GetParentAdapter()))
4253   Если (BuffersValid(GPUIndex))
4255     Вызывает SetupHitGroupSystemParameters(GPUIndex)
4259 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
4260   Операция — ++ResourceGeneration
```

<a id="sym-1268410"></a>

## FD3D12RayTracingGeometry::BuffersValid

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4264 · function

```
bool FD3D12RayTracingGeometry::BuffersValid(uint32 GPUIndex) const
```

AST · строки 4264–4285

```
4266 Если (Initializer.IndexBuffer)
4268   Объявляет — const FD3D12Buffer* IndexBuffer = FD3D12DynamicRHI::ResourceCast(Initializer.IndexBuffer.GetReference(), GPUIndex);
4269   Если (!IndexBuffer->ResourceLocation.IsValid())
4271     Возвращает false
4275 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
4277   Объявляет — const FD3D12Buffer* VertexBuffer = FD3D12DynamicRHI::ResourceCast(Segment.VertexBuffer.GetReference(), GPUIndex);
4278   Если (!VertexBuffer->ResourceLocation.IsValid())
4280     Возвращает false
4284 Возвращает true
```

<a id="sym-1268411"></a>

## FD3D12RayTracingGeometry::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4287 · function

```
void FD3D12RayTracingGeometry::UpdateResidency(FD3D12CommandContext & CommandContext)
```

AST · строки 4287–4304

```
4289 Если (Initializer.IndexBuffer)
4291   Объявляет — FD3D12Buffer* IndexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Initializer.IndexBuffer.GetReference());
4292   Вызывает CommandContext.UpdateResidency(IndexBuffer->GetResource())
4295 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
4297   Объявляет — const FBufferRHIRef& RHIVertexBuffer = Segment.VertexBuffer;
4298   Объявляет — FD3D12Buffer* VertexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(RHIVertexBuffer.GetReference());
4299   Вызывает CommandContext.UpdateResidency(VertexBuffer->ResourceLocation.GetResource())
4302 Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4303 Вызывает CommandContext.UpdateResidency(PerGPUData[GPUIndex].AccelerationStructureBuffer->GetResource())
```

<a id="sym-1268412"></a>

## FD3D12RayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4306 · function

```
void FD3D12RayTracingGeometry::SetupHitGroupSystemParameters(uint32 InGPUIndex)
```

AST · строки 4306–4363

```
4308 Объявляет — bool bBindless = AreBindlessResourcesEnabledForRayTracing(GetParentAdapter());
4310 Объявляет — bool bAnyBuffersUpdated = true;
4311 Вызывает check(BuffersValid(InGPUIndex))
4312 Если (bBindless)
4314   Записывает в bAnyBuffersUpdated значение AllocateBufferSRVs(InGPUIndex)
4317 Если (bAnyBuffersUpdated)
4319   Объявляет — FPerGPUState& PerGPUState = PerGPUData[InGPUIndex];
4321   Объявляет — TArray<FD3D12HitGroupSystemParameters>& HitGroupSystemParametersForThisGPU = PerGPUState.HitGroupSystemParameters;
4322   Вызывает HitGroupSystemParametersForThisGPU.Reset(Initializer.Segments.Num())
4324   Объявляет — FD3D12Buffer* IndexBuffer = FD3D12DynamicRHI::ResourceCast(Initializer.IndexBuffer.GetReference(), InGPUIndex);
4325   Объявляет — const uint32 IndexStride = IndexBuffer ? IndexBuffer->GetStride() : 0;
4326   Объявляет — const uint32 LocalIndicesPerPrimitive = Initializer.GeometryType == RTGT_LinearSweptSpheres ? IndicesPerLinearSweptSphere : IndicesPerTriangle;
4327   Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
4329     Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
4330     Объявляет — FD3D12Buffer* VertexBuffer = FD3D12DynamicRHI::ResourceCast(Segment.VertexBuffer.GetReference(), InGPUIndex);
4332     Объявляет — FD3D12HitGroupSystemParameters SystemParameters = {};
4333     Вызывает SystemParameters.RootConstants.SetVertexAndIndexStride(Segment.VertexBufferStride, IndexStride)
4334     Если (bBindless)
4336       Записывает в SystemParameters.BindlessHitGroupSystemVertexBuffer значение PerGPUState.HitGroupSystemSegmentVertexBufferSRVs[SegmentIndex]->GetBindlessHandle().GetIndex()
4338     Иначе
4340       Записывает в SystemParameters.VertexBuffer значение VertexBuffer->ResourceLocation.GetGPUVirtualAddress() + Segment.VertexBufferOffset
4343     Если (IndexBuffer != nullptr)
4345       Если (bBindless)
4347         Записывает в SystemParameters.BindlessHitGroupSystemIndexBuffer значение PerGPUState.HitGroupSystemIndexBufferSRV->GetBindlessHandle().GetIndex()
4349       Иначе
4351         Записывает в SystemParameters.IndexBuffer значение IndexBuffer->ResourceLocation.GetGPUVirtualAddress()
4353       Записывает в SystemParameters.RootConstants.IndexBufferOffsetInBytes значение Initializer.IndexBufferOffset + IndexStride * Segment.FirstPrimitive * LocalIndicesPerPrimitive
4354       Записывает в SystemParameters.RootConstants.FirstPrimitive значение Segment.FirstPrimitive
4357     Вызывает HitGroupSystemParametersForThisGPU.Add(SystemParameters)
4361   Вызывает HitGroupParamatersUpdated()
```

<a id="sym-1268413"></a>

## FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDesc

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4365 · function

```
void FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDesc(FD3D12CommandContext & CommandContext,EAccelerationStructureBuildMode BuildMode,D3D12_GPU_VIRTUAL_ADDRESS ScratchBufferAddress,D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC & OutDesc,TArrayView<D3D12_RAYTRACING_GEOMETRY_DESC> & OutGeometryDescs) const
```

AST · строки 4365–4496

```
4367 Вызывает check(!GeometryUsesLinearSweptSpheres(Initializer))
4369 Если (Initializer.IndexBuffer)
4371   Вызывает checkf(Initializer.IndexBuffer->GetStride() == 2 || Initializer.IndexBuffer->GetStride() == 4, TEXT("Index buffer must be 16 or 32 bit."))
4374 Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4375 Объявляет — const uint32 IndexStride = Initializer.IndexBuffer ? Initializer.IndexBuffer->GetStride() : 0;
4376 Объявляет — const bool bIsUpdate = BuildMode == EAccelerationStructureBuildMode::Update;
4379 Вызывает check(OutGeometryDescs.Num() == Initializer.Segments.Num())
4380 Вызывает checkf(BuffersValid(GPUIndex), TEXT("Index & vertex buffers should be valid (not streamed out) when building the acceleration structure '%s' (owner '%s')"), DebugName.IsNone() ? TEXT("UNKNOWN") : *DebugName.ToString(), OwnerName.IsNone() ? TEXT("UNKNOWN") : *OwnerName.ToString())
4384 Объявляет — FD3D12Buffer* IndexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Initializer.IndexBuffer.GetReference());
4386 Объявляет — const TArray<FD3D12HitGroupSystemParameters>& HitGroupSystemParametersForThisGPU = PerGPUData[GPUIndex].HitGroupSystemParameters;
4387 Вызывает check(HitGroupSystemParametersForThisGPU.Num() == Initializer.Segments.Num())
4389 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = GetRayTracingAccelerationStructureBuildFlags(Initializer);
4392 Вызывает TranslateRayTracingGeometryDescs(Initializer, OutGeometryDescs)
4395 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
4397   Объявляет — D3D12_RAYTRACING_GEOMETRY_DESC& Desc = OutGeometryDescs[SegmentIndex];
4399   Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
4400   Объявляет — const FD3D12HitGroupSystemParameters& SystemParameters = HitGroupSystemParametersForThisGPU[SegmentIndex];
4402   Объявляет — FD3D12Buffer* VertexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Segment.VertexBuffer.GetReference());
4404   Выбор ветви — switch (Initializer.GeometryType)
4406     Ветка RTGT_Triangles
4407       Вызывает check(Desc.Triangles.VertexFormat == TranslateRayTracingVertexElementType(Segment.VertexBufferElementType))
4409       Вызывает checkf(Segment.VertexBufferElementType == VET_Float3 || Segment.VertexBufferElementType == VET_Float4, TEXT("Only VET_Float3 and Float4 are currently implemented and tested. Other formats will be supported in the future."))
4412       Если (!Segment.bEnabled)
4414         Записывает в Desc.Triangles.IndexCount значение 0
4417       Вызывает checkf(Desc.Triangles.Transform3x4 == D3D12_GPU_VIRTUAL_ADDRESS(0), TEXT("BLAS geometry transforms are not supported!"))
4419       Если (IndexBuffer)
4421         Вызывает check(Desc.Triangles.IndexCount <= Segment.NumPrimitives * FD3D12RayTracingGeometry::IndicesPerTriangle)
4423         Записывает в Desc.Triangles.IndexFormat значение (IndexStride == 4 ? DXGI_FORMAT_R32_UINT : DXGI_FORMAT_R16_UINT)
4424         Записывает в Desc.Triangles.IndexBuffer значение IndexBuffer->ResourceLocation.GetGPUVirtualAddress() + SystemParameters.RootConstants.IndexBufferOffsetInBytes
4426       Иначе
4429         Вызывает checkf(Initializer.Segments.Num() == 1, TEXT("Non-indexed geometry with multiple segments is not implemented."))
4430         Вызывает check(Desc.Triangles.IndexFormat == DXGI_FORMAT_UNKNOWN)
4431         Вызывает check(Desc.Triangles.IndexCount == 0)
4432         Вызывает check(Desc.Triangles.IndexBuffer == D3D12_GPU_VIRTUAL_ADDRESS(0))
4435       Записывает в Desc.Triangles.VertexBuffer.StartAddress значение VertexBuffer->ResourceLocation.GetGPUVirtualAddress() + Segment.VertexBufferOffset
4436       Записывает в Desc.Triangles.VertexBuffer.StrideInBytes значение Segment.VertexBufferStride
4437       Выходит из ближайшего цикла или switch — break;
4439     Ветка RTGT_Procedural
4440       Записывает в Desc.AABBs.AABBCount значение Segment.NumPrimitives
4441       Записывает в Desc.AABBs.AABBs.StartAddress значение VertexBuffer->ResourceLocation.GetGPUVirtualAddress() + Segment.VertexBufferOffset
4442       Записывает в Desc.AABBs.AABBs.StrideInBytes значение Segment.VertexBufferStride
4443       Выходит из ближайшего цикла или switch — break;
4445     Ветка default
4446       Вызывает checkf(false, TEXT("Unexpected ray tracing geometry type"))
4447       Выходит из ближайшего цикла или switch — break;
4451 Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS LocalBuildFlags = TranslateRayTracingAccelerationStructureFlags(BuildFlags);
4453 Если (bIsUpdate)
4455   Вызывает checkf(EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate), TEXT("Acceleration structure must be created with FRayTracingGeometryInitializer::bAllowUpdate=true to perform refit / update."))
4458   Обновляет LocalBuildFlags операцией |= с D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE
4461 Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS PrebuildDescInputs = {};
4463 Записывает в PrebuildDescInputs.Type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL
4464 Записывает в PrebuildDescInputs.DescsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
4465 Записывает в PrebuildDescInputs.NumDescs значение OutGeometryDescs.Num()
4466 Записывает в PrebuildDescInputs.pGeometryDescs значение OutGeometryDescs.GetData()
4467 Записывает в PrebuildDescInputs.Flags значение LocalBuildFlags
4469 Ветка препроцессора — #if DO_CHECK
4470   Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO PrebuildInfo = {};
4472   Вызывает CommandContext.GetParentDevice()->GetRaytracingAccelerationStructurePrebuildInfo(&PrebuildDescInputs, &PrebuildInfo)
4475   Вызывает check(PrebuildInfo.ResultDataMaxSizeInBytes <= SizeInfo.ResultSize)
4477   Если (bIsUpdate)
4479     Вызывает check(PrebuildInfo.UpdateScratchDataSizeInBytes <= SizeInfo.UpdateScratchSize)
4481   Иначе
4483     Вызывает check(PrebuildInfo.ScratchDataSizeInBytes <= SizeInfo.BuildScratchSize)
4487 Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC BuildDesc = {};
4488 Записывает в BuildDesc.Inputs значение PrebuildDescInputs
4489 Записывает в BuildDesc.DestAccelerationStructureData значение PerGPUData[GPUIndex].AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress()
4490 Записывает в BuildDesc.ScratchAccelerationStructureData значение ScratchBufferAddress
4491 Записывает в BuildDesc.SourceAccelerationStructureData значение bIsUpdate ? PerGPUData[GPUIndex].AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress() : D3D12_GPU_VIRTUAL_ADDRESS(0)
4495 Записывает в OutDesc значение BuildDesc
```

<a id="sym-1268414"></a>

## FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDescEx

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4499 · function

```
void FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDescEx(FD3D12CommandContext & CommandContext,EAccelerationStructureBuildMode BuildMode,D3D12_GPU_VIRTUAL_ADDRESS ScratchBufferAddress,NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX & OutDescEx,TArrayView<NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX> & OutGeometryDescsEx) const
```

AST · строки 4499–4604

```
4501 Вызывает check(GeometryUsesLinearSweptSpheres(GetInitializer()))
4502 Если (Initializer.IndexBuffer)
4504   Вызывает checkf(Initializer.IndexBuffer->GetStride() == 2 || Initializer.IndexBuffer->GetStride() == 4, TEXT("Index buffer must be 16 or 32 bit."))
4507 Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4508 Объявляет — const uint32 IndexStride = Initializer.IndexBuffer ? Initializer.IndexBuffer->GetStride() : 0;
4509 Объявляет — const bool bIsUpdate = BuildMode == EAccelerationStructureBuildMode::Update;
4512 Вызывает check(OutGeometryDescsEx.Num() == Initializer.Segments.Num())
4513 Вызывает checkf(BuffersValid(GPUIndex), TEXT("Index & vertex buffers should be valid (not streamed out) when building the acceleration structure '%s' (owner '%s')"), DebugName.IsNone() ? TEXT("UNKNOWN") : *DebugName.ToString(), OwnerName.IsNone() ? TEXT("UNKNOWN") : *OwnerName.ToString())
4517 Объявляет — FD3D12Buffer* IndexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Initializer.IndexBuffer.GetReference());
4519 Объявляет — const TArray<FD3D12HitGroupSystemParameters>& HitGroupSystemParametersForThisGPU = PerGPUData[GPUIndex].HitGroupSystemParameters;
4520 Вызывает check(HitGroupSystemParametersForThisGPU.Num() == Initializer.Segments.Num())
4522 Вызывает TranslateRayTracingGeometryDescsEx(Initializer, OutGeometryDescsEx)
4524 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = GetRayTracingAccelerationStructureBuildFlags(Initializer);
4525 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Initializer.Segments.Num(); ++SegmentIndex)
4527   Объявляет — NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX& Desc = OutGeometryDescsEx[SegmentIndex];
4528   Объявляет — const FRayTracingGeometrySegment& Segment = Initializer.Segments[SegmentIndex];
4529   Объявляет — const FD3D12HitGroupSystemParameters& SystemParameters = HitGroupSystemParametersForThisGPU[SegmentIndex];
4531   Объявляет — FD3D12Buffer* VertexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Segment.VertexBuffer.GetReference());
4533   Вызывает check(Desc.type == NVAPI_D3D12_RAYTRACING_GEOMETRY_TYPE_LSS_EX)
4535   Записывает в Desc.lss.indexCount значение Segment.bEnabled ? Segment.NumPrimitives * IndicesPerLinearSweptSphere : 0
4537   Вызывает check(IndexBuffer != nullptr)
4539   Записывает в Desc.lss.indexFormat значение (IndexStride == 4 ? DXGI_FORMAT_R32_UINT : DXGI_FORMAT_R16_UINT)
4540   Записывает в Desc.lss.indexBuffer.StartAddress значение IndexBuffer->ResourceLocation.GetGPUVirtualAddress() + SystemParameters.RootConstants.IndexBufferOffsetInBytes
4541   Записывает в Desc.lss.indexBuffer.StrideInBytes значение sizeof(uint32)
4542   Записывает в Desc.lss.vertexPositionBuffer.StartAddress значение VertexBuffer->ResourceLocation.GetGPUVirtualAddress() + Segment.VertexBufferOffset
4543   Записывает в Desc.lss.vertexPositionBuffer.StrideInBytes значение Segment.VertexBufferStride
4544   Записывает в Desc.lss.vertexRadiusBuffer.StartAddress значение Desc.lss.vertexPositionBuffer.StartAddress + 3 * sizeof(float)
4545   Записывает в Desc.lss.vertexRadiusBuffer.StrideInBytes значение Segment.VertexBufferStride
4548 Объявляет — NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS_EX LocalBuildFlagsEx = static_cast<NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAGS_EX>(TranslateRayTracingAccelerationStructureFlags(BuildFlags));
4550 Если (bIsUpdate)
4552   Вызывает checkf(EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate), TEXT("Acceleration structure must be created with FRayTracingGeometryInitializer::bAllowUpdate=true to perform refit / update."))
4555   Обновляет LocalBuildFlagsEx операцией |= с NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE_EX
4558 Ветка препроцессора — #if DO_CHECK
4559   Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO PrebuildInfo = {};
4561   Объявляет — NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_EX InputsEx = {};
4562   Записывает в InputsEx.type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL
4563   Записывает в InputsEx.flags значение LocalBuildFlagsEx
4564   Записывает в InputsEx.descsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
4565   Записывает в InputsEx.geometryDescStrideInBytes значение sizeof(NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX)
4566   Записывает в InputsEx.instanceDescs значение 0ULL
4567   Записывает в InputsEx.numDescs значение OutGeometryDescsEx.Num()
4568   Записывает в InputsEx.pGeometryDescs значение OutGeometryDescsEx.GetData()
4570   Объявляет — NVAPI_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_EX_PARAMS PrebuildParams = {};
4571   Записывает в PrebuildParams.version значение NVAPI_GET_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO_EX_PARAMS_VER
4572   Записывает в PrebuildParams.pDesc значение &InputsEx
4573   Записывает в PrebuildParams.pInfo значение &PrebuildInfo
4575   Объявляет — ID3D12Device5* RayTracingDevice = CommandContext.GetParentDevice()->GetParentAdapter()->GetD3DDevice5();
4576   Объявляет — NvAPI_Status status = NvAPI_D3D12_GetRaytracingAccelerationStructurePrebuildInfoEx(RayTracingDevice, &PrebuildParams);
4577   Вызывает check(status == NVAPI_OK)
4580   Вызывает check(PrebuildInfo.ResultDataMaxSizeInBytes <= SizeInfo.ResultSize)
4582   Если (bIsUpdate)
4584     Вызывает check(PrebuildInfo.UpdateScratchDataSizeInBytes <= SizeInfo.UpdateScratchSize)
4586   Иначе
4588     Вызывает check(PrebuildInfo.ScratchDataSizeInBytes <= SizeInfo.BuildScratchSize)
4592 Записывает в OutDescEx.inputs.flags значение LocalBuildFlagsEx
4593 Записывает в OutDescEx.inputs.type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL
4594 Записывает в OutDescEx.inputs.numDescs значение OutGeometryDescsEx.Num()
4595 Записывает в OutDescEx.inputs.descsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
4596 Записывает в OutDescEx.inputs.geometryDescStrideInBytes значение sizeof(NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX)
4597 Записывает в OutDescEx.inputs.pGeometryDescs значение OutGeometryDescsEx.GetData()
4599 Записывает в OutDescEx.destAccelerationStructureData значение PerGPUData[GPUIndex].AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress()
4600 Записывает в OutDescEx.scratchAccelerationStructureData значение ScratchBufferAddress
4601 Записывает в OutDescEx.sourceAccelerationStructureData значение bIsUpdate ? PerGPUData[GPUIndex].AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress() : D3D12_GPU_VIRTUAL_ADDRESS(0)
```

<a id="sym-1268415"></a>

## ShouldCompactAfterBuild

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4607 · function

```
bool ShouldCompactAfterBuild(ERayTracingAccelerationStructureFlags BuildFlags)
```

AST · строки 4607–4611

```
4609 Возвращает EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction | ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
```

<a id="sym-1268416"></a>

## FD3D12RayTracingGeometry::CompactAccelerationStructure

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4613 · function

```
void FD3D12RayTracingGeometry::CompactAccelerationStructure(FD3D12CommandContext & CommandContext,uint32 InGPUIndex,uint64 InSizeAfterCompaction)
```

AST · строки 4613–4661

```
4615 Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT/CompactBLAS"))
4617 Объявляет — FPerGPUState& PerGPUState = PerGPUData[InGPUIndex];
4620 Вызывает check(PerGPUState.bHasPendingCompactionRequests)
4621 Записывает в PerGPUState.bHasPendingCompactionRequests значение false
4623 Вызывает ensureMsgf(InSizeAfterCompaction > 0, TEXT("Compacted acceleration structure size is expected to be non-zero. This error suggests that GPU readback synchronization is broken."))
4624 Если (InSizeAfterCompaction == 0)
4626   Завершает вызов без значения
4629 Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4630 Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4631 Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingStaticBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4633 Вызывает UnregisterD3D12RayTracingGeometry(this)
4636 Объявляет — TRefCountPtr<FD3D12Buffer> OldAccelerationStructure = PerGPUState.AccelerationStructureBuffer;
4638 Записывает в PerGPUState.AccelerationStructureBuffer значение CreateRayTracingBuffer(CommandContext.GetParentAdapter(), InGPUIndex, InSizeAfterCompaction, ERayTracingBufferType::AccelerationStructure, DebugName)
4639 Вызывает PerGPUState.AccelerationStructureBuffer->SetOwnerName(OwnerName)
4641 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4642 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12RayTracingBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4643 Вызывает INC_MEMORY_STAT_BY(STAT_D3D12RayTracingStaticBLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize())
4645 Вызывает CommandContext.UpdateResidency(OldAccelerationStructure->GetResource())
4646 Вызывает CommandContext.UpdateResidency(PerGPUState.AccelerationStructureBuffer->GetResource())
4648 Вызывает CommandContext.RayTracingCommandList()->CopyRaytracingAccelerationStructure( PerGPUState.AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress(), OldAccelerationStructure->ResourceLocation.GetGPUVirtualAddress(), D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_COMPACT )
4654 Записывает в AccelerationStructureCompactedSize значение InSizeAfterCompaction
4656 Вызывает RegisterD3D12RayTracingGeometry(this)
4658 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
4659   Операция — ++ResourceGeneration
```

<a id="sym-1268417"></a>

## FD3D12RayTracingScene::FD3D12RayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4663 · function

```
FD3D12RayTracingScene::FD3D12RayTracingScene(FD3D12Adapter * Adapter,FRayTracingSceneInitializer InInitializer)
```

AST · строки 4663–4674

```
4664 Инициализирует — : FD3D12AdapterChild(Adapter), Initializer(MoveTemp(InInitializer))
4666 Вызывает PerGPUData.SetNum(GNumExplicitGPUsForRendering)
4668 Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingAllocatedTLAS)
4670 Вызывает checkf(Initializer.Lifetime == RTSL_SingleFrame, TEXT("Only single-frame ray tracing scenes are currently implemented."))
4673 Записывает в SizeInfo значение RHICalcRayTracingSceneSize(Initializer)
```

<a id="sym-1268418"></a>

## FD3D12RayTracingScene::~FD3D12RayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4676 · function

```
FD3D12RayTracingScene::~FD3D12RayTracingScene()
```

AST · строки 4676–4681

```
4678 Вызывает ReleaseBuffer()
4680 Вызывает DEC_DWORD_STAT(STAT_D3D12RayTracingAllocatedTLAS)
```

<a id="sym-1268419"></a>

## FD3D12RayTracingScene::ReleaseBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4683 · function

```
void FD3D12RayTracingScene::ReleaseBuffer()
```

AST · строки 4683–4695

```
4685 Перебор — for (FPerGPUState& GPUState : PerGPUData)
4687   Если (GPUState.AccelerationStructureBuffer)
4689     Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, GPUState.AccelerationStructureBuffer->GetSize())
4690     Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingTLASMemory, GPUState.AccelerationStructureBuffer->GetSize())
4693   Записывает в GPUState.AccelerationStructureBuffer значение nullptr
```

<a id="sym-1268420"></a>

## FD3D12RayTracingScene::BindBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4697 · function

```
void FD3D12RayTracingScene::BindBuffer(FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

AST · строки 4697–4718

```
4699 Вызывает check(SizeInfo.ResultSize + InBufferOffset <= InBuffer->GetSize())
4701 Вызывает FOREACH_GPU(GPUIndex < (uint32)PerGPUData.Num(), { FPerGPUState& PerGPUState = PerGPUData[GPUIndex]; if (PerGPUState.AccelerationStructureBuffer) { DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); DEC_MEMORY_STAT_BY(STAT_D3D12RayTracingTLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); } PerGPUState.AccelerationStructureBuffer = FD3D12CommandContext::RetrieveObject<FD3D12Buffer>(InBuffer, GPUIndex); INC_MEMORY_STAT_BY(STAT_D3D12RayTracingUsedVideoMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); INC_MEMORY_STAT_BY(STAT_D3D12RayTracingTLASMemory, PerGPUState.AccelerationStructureBuffer->GetSize()); })
4717 Записывает в BufferOffset значение InBufferOffset
```

<a id="sym-1268421"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4721 · function

```
void FD3D12RayTracingScene::UpdateResidencyTracking(FD3D12CommandContext & CommandContext)
```

AST · строки 4721–4894

```
4723 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateTLASResidency)
4725 Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4727 Объявляет — FPerGPUState& GPUState = PerGPUData[GPUIndex];
4730 Объявляет — TSet<FRHIRayTracingGeometry*> CurrentGeometrySet;
4731 Вызывает CurrentGeometrySet.Reserve(ReferencedGeometries.Num())
4732 Перебор — for (const TRefCountPtr<FRHIRayTracingGeometry>& GeomRef : ReferencedGeometries)
4734   Вызывает CurrentGeometrySet.Add(GeomRef.GetReference())
4738 Объявляет — auto IncrementRefCounts = [](TMap<const FD3D12Resource*, int32>& RefCounts, TConstArrayView<const FD3D12Resource*> Resources) { for (const FD3D12Resource* Resource : Resources) { ++RefCounts.FindOrAdd(Resource, 0); } };
4746 Объявляет — auto DecrementRefCounts = [](TMap<const FD3D12Resource*, int32>& RefCounts, TConstArrayView<const FD3D12Resource*> Resources) { for (const FD3D12Resource* Resource : Resources) { int32& RefCount = RefCounts.FindChecked(Resource); if (--RefCount == 0) { RefCounts.Remove(Resource); } } };
4759 Цикл — for (auto It = GPUState.TrackedGeometries.CreateIterator(); It; ++It)
4761   Если (!CurrentGeometrySet.Contains(It.Key()))
4763     Вызывает DecrementRefCounts(GPUState.ResourceRefCounts, MakeConstArrayView(&It.Value().CachedASResource, 1))
4764     Вызывает DecrementRefCounts(GPUState.DispatchResourceRefCounts, It.Value().CachedDispatchResources)
4765     Вызывает It.RemoveCurrent()
4770 Объявляет — auto ResolveGeometryResources = [&CommandContext, GPUIndex](FD3D12RayTracingGeometry* Geometry, FGeometryResidencyInfo& OutResidencyInfo) { OutResidencyInfo.CachedASResource = Geometry->PerGPUData[GPUIndex].AccelerationStructureBuffer->GetResource(); OutResidencyInfo.CachedDispatchResources.Reset(); if (GRHIGlobals.RayTracing.SupportsShaders || GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT) { if (Geometry->Initializer.IndexBuffer) { FD3D12Buffer* IndexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Geometry->Initializer.IndexBuffer.GetReference()); OutResidencyInfo.CachedDispatchResources.Add(IndexBuffer->GetResource()); } for (const FRayTracingGeometrySegment& Segment : Geometry->Initializer.Segments) { if (Segment.VertexBuffer) { FD3D12Buffer* VertexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Segment.VertexBuffer.GetReference()); OutResidencyInfo.CachedDispatchResources.Add(VertexBuffer->GetResource()); } } } };
4797 Цикл — for (int32 Index = 0; Index < ReferencedGeometries.Num(); ++Index)
4799   Объявляет — FRHIRayTracingGeometry* GeometryRHI = ReferencedGeometries[Index];
4800   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(GeometryRHI);
4802   Вызывает checkf(!Geometry->IsDirty(GPUIndex), TEXT("Acceleration structures for all geometries must be built before building the top level acceleration structure for the scene."))
4805   Если (GRHIGlobals.RayTracing.SupportsShaders || GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT)
4807     Вызывает checkf(Geometry->BuffersValid(GPUIndex), TEXT("Index and vertex buffers for all geometries must be valid (streamed in) when adding geometry to the top level acceleration structure for the scene"))
4811   Объявляет — FGeometryResidencyInfo* ExistingInfo = GPUState.TrackedGeometries.Find(GeometryRHI);
4813   Если (!ExistingInfo)
4816     Объявляет — FGeometryResidencyInfo Info;
4817     Записывает в Info.ResourceGeneration значение Geometry->ResourceGeneration
4818     Вызывает ResolveGeometryResources(Geometry, Info)
4820     Вызывает IncrementRefCounts(GPUState.ResourceRefCounts, MakeConstArrayView(&Info.CachedASResource, 1))
4821     Вызывает IncrementRefCounts(GPUState.DispatchResourceRefCounts, Info.CachedDispatchResources)
4823     Вызывает GPUState.TrackedGeometries.Add(GeometryRHI, MoveTemp(Info))
4825   Иначе
4825     Если (ExistingInfo->ResourceGeneration != Geometry->ResourceGeneration)
4828       Вызывает DecrementRefCounts(GPUState.ResourceRefCounts, MakeConstArrayView(&ExistingInfo->CachedASResource, 1))
4829       Вызывает DecrementRefCounts(GPUState.DispatchResourceRefCounts, ExistingInfo->CachedDispatchResources)
4831       Записывает в ExistingInfo->ResourceGeneration значение Geometry->ResourceGeneration
4832       Вызывает ResolveGeometryResources(Geometry, *ExistingInfo)
4834       Вызывает IncrementRefCounts(GPUState.ResourceRefCounts, MakeConstArrayView(&ExistingInfo->CachedASResource, 1))
4835       Вызывает IncrementRefCounts(GPUState.DispatchResourceRefCounts, ExistingInfo->CachedDispatchResources)
4842 Объявляет — Experimental::TSherwoodSet<FD3D12ResidencyHandle*> UniqueResidencyHandles;
4844 Объявляет — auto AddUniqueResource = [&UniqueResidencyHandles](const FD3D12Resource* Resource, TArray<const FD3D12Resource*>& OutResources) { bool bShouldTrackResidency = false; if (Resource->NeedsDeferredResidencyUpdate()) { // Resources whose residency handles might change dynamically must always be tracked bShouldTrackResidency = true; } else { // Resources that share *all* residency handles with what's already tracked don't need to be added to be tracked separately for (FD3D12ResidencyHandle* ResidencyHandle : Resource->GetResidencyHandles()) { if (D3DX12Residency::IsInitialized(ResidencyHandle)) { bool bIsAlreadyInSet = false; UniqueResidencyHandles.Add(ResidencyHandle, &bIsAlreadyInSet); if (!bIsAlreadyInSet) { bShouldTrackResidency = true; } } } } if (bShouldTrackResidency) { OutResources.Add(Resource); } };
4876 Вызывает GPUState.ResourcesToMakeResident.Reset(GPUState.ResourceRefCounts.Num() + ReferencedBuffers.Num())
4877 Перебор — for (const auto& Pair : GPUState.ResourceRefCounts)
4879   Вызывает AddUniqueResource(Pair.Key, GPUState.ResourcesToMakeResident)
4882 Перебор — for (FRHIBuffer* ReferencedBuffer : ReferencedBuffers)
4884   Объявляет — FD3D12Buffer* Buffer = CommandContext.RetrieveObject<FD3D12Buffer>(ReferencedBuffer);
4885   Вызывает AddUniqueResource(Buffer->GetResource(), GPUState.ResourcesToMakeResident)
4888 Вызывает GPUState.DispatchResourcesToMakeResident.Reset(GPUState.DispatchResourceRefCounts.Num())
4889 Перебор — for (const auto& Pair : GPUState.DispatchResourceRefCounts)
4891   Вызывает AddUniqueResource(Pair.Key, GPUState.DispatchResourcesToMakeResident)
```

<a id="sym-1268422"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550b02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4739 · function

```
FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550b02(TMap<const FD3D12Resource*, int32>& RefCounts, TConstArrayView<const FD3D12Resource*> Resources)
```

Лямбда AST · строки 4739–4744

```
4738 Захват лямбды — []
4740 Перебор — for (const FD3D12Resource* Resource : Resources)
4742   Операция — ++RefCounts.FindOrAdd(Resource, 0)
```

<a id="sym-1268423"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550c02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4747 · function

```
FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550c02(TMap<const FD3D12Resource*, int32>& RefCounts, TConstArrayView<const FD3D12Resource*> Resources)
```

Лямбда AST · строки 4747–4756

```
4746 Захват лямбды — []
4748 Перебор — for (const FD3D12Resource* Resource : Resources)
4750   Объявляет — int32& RefCount = RefCounts.FindChecked(Resource);
4751   Если (--RefCount == 0)
4753     Вызывает RefCounts.Remove(Resource)
```

<a id="sym-1268424"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550d02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4772 · function

```
FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550d02(FD3D12RayTracingGeometry* Geometry, FGeometryResidencyInfo& OutResidencyInfo)
```

Лямбда AST · строки 4772–4794

```
4770 Захват лямбды — [&CommandContext, GPUIndex]
4773 Записывает в OutResidencyInfo.CachedASResource значение Geometry->PerGPUData[GPUIndex].AccelerationStructureBuffer->GetResource()
4775 Вызывает OutResidencyInfo.CachedDispatchResources.Reset()
4777 Если (GRHIGlobals.RayTracing.SupportsShaders || GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT)
4779   Если (Geometry->Initializer.IndexBuffer)
4781     Объявляет — FD3D12Buffer* IndexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Geometry->Initializer.IndexBuffer.GetReference());
4782     Вызывает OutResidencyInfo.CachedDispatchResources.Add(IndexBuffer->GetResource())
4785   Перебор — for (const FRayTracingGeometrySegment& Segment : Geometry->Initializer.Segments)
4787     Если (Segment.VertexBuffer)
4789       Объявляет — FD3D12Buffer* VertexBuffer = CommandContext.RetrieveObject<FD3D12Buffer>(Segment.VertexBuffer.GetReference());
4790       Вызывает OutResidencyInfo.CachedDispatchResources.Add(VertexBuffer->GetResource())
```

<a id="sym-1268425"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550e02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4845 · function

```
FD3D12RayTracingScene::UpdateResidencyTracking::__anon801d06550e02(const FD3D12Resource* Resource, TArray<const FD3D12Resource*>& OutResources)
```

Лямбда AST · строки 4845–4874

```
4844 Захват лямбды — [&UniqueResidencyHandles]
4846 Объявляет — bool bShouldTrackResidency = false;
4848 Если (Resource->NeedsDeferredResidencyUpdate())
4851   Записывает в bShouldTrackResidency значение true
4853 Иначе
4856   Перебор — for (FD3D12ResidencyHandle* ResidencyHandle : Resource->GetResidencyHandles())
4858     Если (D3DX12Residency::IsInitialized(ResidencyHandle))
4860       Объявляет — bool bIsAlreadyInSet = false;
4861       Вызывает UniqueResidencyHandles.Add(ResidencyHandle, &bIsAlreadyInSet)
4862       Если (!bIsAlreadyInSet)
4864         Записывает в bShouldTrackResidency значение true
4870 Если (bShouldTrackResidency)
4872   Вызывает OutResources.Add(Resource)
```

<a id="sym-1268426"></a>

## FD3D12RayTracingScene::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4897 · function

```
void FD3D12RayTracingScene::UpdateResidency(FD3D12CommandContext & CommandContext,bool bIncludeDispatchResources) const
```

AST · строки 4897–4915

```
4899 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
4900   Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4901   Объявляет — const FPerGPUState& PerGPUState = PerGPUData[GPUIndex];
4902   Вызывает CommandContext.UpdateResidency(PerGPUState.AccelerationStructureBuffer->GetResource())
4903   Перебор — for (const FD3D12Resource* Resource : PerGPUState.ResourcesToMakeResident)
4905     Вызывает CommandContext.UpdateResidency(Resource)
4907   Если (bIncludeDispatchResources)
4909     Перебор — for (const FD3D12Resource* Resource : PerGPUState.DispatchResourcesToMakeResident)
4911       Вызывает CommandContext.UpdateResidency(Resource)
```

<a id="sym-1268427"></a>

## PrepareAccelerationStructureBuild

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 4917 · function

```
void PrepareAccelerationStructureBuild(FD3D12CommandContext & CommandContext,FD3D12RayTracingScene & Scene,FD3D12Buffer * ScratchBuffer,uint32 ScratchBufferOffset,FD3D12Buffer * InstanceBuffer,uint32 InstanceBufferOffset,uint32 NumInstances,EAccelerationStructureBuildMode BuildMode,D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC & OutBuildDesc)
```

AST с фрагментами · строки 4917–5075

```
4926 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareAccelerationStructureBuild_TopLevel)
4928 Вызывает check(InstanceBuffer != nullptr)
4929 Вызывает checkf(NumInstances <= Scene.Initializer.MaxNumInstances, TEXT("NumInstances must be less or equal to MaxNumInstances"))
4931 Объявляет — const bool bIsUpdate = BuildMode == EAccelerationStructureBuildMode::Update;
4933 Если (bIsUpdate)
4935   Вызывает checkf(NumInstances == Scene.NumInstances, TEXT("Number of instances used to update TLAS must match the number used to build."))
4937 Иначе
4939   Записывает в Scene.NumInstances значение NumInstances
4942 Объявляет — const uint32 GPUIndex = CommandContext.GetGPUIndex();
4943 Объявляет — FD3D12Adapter* Adapter = CommandContext.GetParentAdapter();
4945 Объявляет — TRefCountPtr<FD3D12Buffer> AutoScratchBuffer;
4946 Если (ScratchBuffer == nullptr)
4948   Объявляет — const uint64 ScratchBufferSize = bIsUpdate ? Scene.SizeInfo.UpdateScratchSize : Scene.SizeInfo.BuildScratchSize;
4950   Объявляет — static const FName ScratchBufferName("AutoBuildScratchTLAS");
4951   Записывает в AutoScratchBuffer значение CreateRayTracingBuffer(Adapter, GPUIndex, ScratchBufferSize, ERayTracingBufferType::Scratch, ScratchBufferName)
4952   Записывает в ScratchBuffer значение AutoScratchBuffer.GetReference()
4953   Записывает в ScratchBufferOffset значение 0
4956 Если (bIsUpdate)
4958   Вызывает checkf(ScratchBuffer, TEXT("TLAS update requires scratch buffer of at least %lld bytes."), Scene.SizeInfo.UpdateScratchSize)
4960 Иначе
4962   Вызывает checkf(ScratchBuffer, TEXT("TLAS build requires scratch buffer of at least %lld bytes."), Scene.SizeInfo.BuildScratchSize)
4966 Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS BuildInputs;
4967 Записывает в BuildInputs значение {}
4968 Записывает в BuildInputs.Type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL
4969 Записывает в BuildInputs.DescsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
4970 Записывает в BuildInputs.NumDescs значение NumInstances
4971 Записывает в BuildInputs.Flags значение TranslateRayTracingAccelerationStructureFlags(Scene.Initializer.BuildFlags)
4973 Объявляет — D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO PrebuildInfo = {};
4975 Вызывает CommandContext.GetParentDevice()->GetRaytracingAccelerationStructurePrebuildInfo(&BuildInputs, &PrebuildInfo)
4977 Вызывает checkf(PrebuildInfo.ResultDataMaxSizeInBytes <= Scene.SizeInfo.ResultSize, TEXT("TLAS build result buffer now requires %lld bytes, but only %lld was calculated in the constructor."), PrebuildInfo.ResultDataMaxSizeInBytes, Scene.SizeInfo.ResultSize)
4981 Вызывает checkf(PrebuildInfo.ScratchDataSizeInBytes <= Scene.SizeInfo.BuildScratchSize, TEXT("TLAS build scratch buffer now requires %lld bytes, but only %lld was calculated in the constructor."), PrebuildInfo.ScratchDataSizeInBytes, Scene.SizeInfo.BuildScratchSize)
4985 Если (bIsUpdate)
4987   Вызывает checkf(PrebuildInfo.UpdateScratchDataSizeInBytes <= Scene.SizeInfo.UpdateScratchSize, TEXT("TLAS update scratch buffer now requires %lld bytes, but only %lld was calculated in the constructor."), PrebuildInfo.UpdateScratchDataSizeInBytes, Scene.SizeInfo.UpdateScratchSize)
4991   Вызывает checkf(ScratchBufferOffset + PrebuildInfo.UpdateScratchDataSizeInBytes <= ScratchBuffer->GetSize(), TEXT("TLAS scratch buffer size is %d bytes with offset %d (%d bytes available), but the update requires %lld bytes (NumInstances = %d)."), ScratchBuffer->GetSize(), ScratchBufferOffset, ScratchBuffer->GetSize() - ScratchBufferOffset, PrebuildInfo.UpdateScratchDataSizeInBytes, NumInstances)
4996 Иначе
4998   Вызывает checkf(ScratchBufferOffset + PrebuildInfo.ScratchDataSizeInBytes <= ScratchBuffer->GetSize(), TEXT("TLAS scratch buffer size is %d bytes with offset %d (%d bytes available), but the build requires %lld bytes (NumInstances = %d)."), ScratchBuffer->GetSize(), ScratchBufferOffset, ScratchBuffer->GetSize() - ScratchBufferOffset, PrebuildInfo.ScratchDataSizeInBytes, NumInstances)
5005 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
5006   Вызывает Scene.UpdateResidencyTracking(CommandContext)
5011 Объявляет — TRefCountPtr<FD3D12Buffer>& AccelerationStructureBuffer = Scene.PerGPUData[GPUIndex].AccelerationStructureBuffer;
5012 Вызывает checkf(AccelerationStructureBuffer.IsValid(), TEXT("Acceleration structure buffer must be set for this scene using RHIBindAccelerationStructureMemory() before build command is issued."))
5015 Вызывает CommandContext.UpdateResidency(InstanceBuffer->GetResource())
5016 Вызывает CommandContext.UpdateResidency(ScratchBuffer->GetResource())
5018 Вызывает Scene.UpdateResidency(CommandContext, false)
5020 Если (ShouldRunRayTracingGPUValidation())
5022   Вызывает RHI_BREADCRUMB_EVENT(CommandContext, "RTSceneValidation")
5024   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(&CommandContext);
5025   Объявляет — uint32 InstanceBufferStride = GRHIRayTracingInstanceDescriptorSize;
5026   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO: Validation related to SBT needs to be done somewhere else since SBT is not known when in BuildAccelerationStructure uint32 TotalHitGroupSlots = Scene.Initializer.NumTotalSegments;
5029   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FRayTracingValidateSceneBuildParamsCS::Dispatch(RHICmdList, TotalHitGroupSlots, NumInstances, InstanceBuffer, InstanceBufferOffset, InstanceBufferStride);
5036 Объявляет — const D3D12_GPU_VIRTUAL_ADDRESS BufferAddress = AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress() + Scene.BufferOffset;
5037 Объявляет — D3D12_GPU_VIRTUAL_ADDRESS ScratchAddress = ScratchBuffer->ResourceLocation.GetGPUVirtualAddress() + ScratchBufferOffset;
5039 Вызывает checkf(BufferAddress % GRHIRayTracingAccelerationStructureAlignment == 0, TEXT("TLAS buffer (plus offset) must be aligned to %d bytes."), GRHIRayTracingAccelerationStructureAlignment)
5043 Вызывает checkf(ScratchAddress % GRHIRayTracingScratchBufferAlignment == 0, TEXT("TLAS scratch buffer (plus offset) must be aligned to %d bytes."), GRHIRayTracingScratchBufferAlignment)
5047 Записывает в OutBuildDesc.Inputs значение {}
5048 Записывает в OutBuildDesc.Inputs.Type значение D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL
5049 Записывает в OutBuildDesc.Inputs.DescsLayout значение D3D12_ELEMENTS_LAYOUT_ARRAY
5050 Записывает в OutBuildDesc.Inputs.NumDescs значение NumInstances
5051 Записывает в OutBuildDesc.Inputs.InstanceDescs значение InstanceBuffer->ResourceLocation.GetGPUVirtualAddress() + InstanceBufferOffset
5052 Записывает в OutBuildDesc.Inputs.Flags значение TranslateRayTracingAccelerationStructureFlags(Scene.Initializer.BuildFlags)
5054 Если (bIsUpdate)
5056   Вызывает checkf(EnumHasAllFlags(Scene.Initializer.BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate), TEXT("Acceleration structure must be created with FRayTracingGeometryInitializer::bAllowUpdate=true to perform refit / update."))
5059   Обновляет OutBuildDesc.Inputs.Flags операцией |= с D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE
5062 Записывает в OutBuildDesc.DestAccelerationStructureData значение BufferAddress
5063 Записывает в OutBuildDesc.ScratchAccelerationStructureData значение ScratchAddress
5064 Записывает в OutBuildDesc.SourceAccelerationStructureData значение bIsUpdate ? BufferAddress : D3D12_GPU_VIRTUAL_ADDRESS(0)
5066 Если (bIsUpdate)
5068   Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingUpdatedTLAS)
5070 Иначе
5072   Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingBuiltTLAS)
```

<a id="sym-1268428"></a>

## FD3D12CommandContext::BuildAccelerationStructuresInternal

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5077 · function

```
void FD3D12CommandContext::BuildAccelerationStructuresInternal(TConstArrayView<D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC> BuildDescs)
```

AST · строки 5077–5084

```
5079 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12::BuildRaytracingAccelerationStructure)
5080 Перебор — for (const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC& Desc : BuildDescs)
5082   Вызывает GraphicsCommandList4()->BuildRaytracingAccelerationStructure(&Desc, 0, nullptr)
```

<a id="sym-1268429"></a>

## FD3D12CommandContext::BuildAccelerationStructuresInternalEx

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5087 · function

```
void FD3D12CommandContext::BuildAccelerationStructuresInternalEx(const TArrayView<NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX> DescArray)
```

AST · строки 5087–5098

```
5089 Перебор — for (const NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX& Desc : DescArray)
5091   Объявляет — NVAPI_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_EX_PARAMS Params = { 0 };
5092   Записывает в Params.version значение NVAPI_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_EX_PARAMS_VER
5093   Записывает в Params.pDesc значение &Desc
5095   Объявляет — NvAPI_Status status = NvAPI_D3D12_BuildRaytracingAccelerationStructureEx(GraphicsCommandList4().Get(), &Params);
5096   Вызывает check(status == NVAPI_OK)
```

<a id="sym-1268430"></a>

## FD3D12CommandContext::UnregisterAccelerationStructuresInternalMGPU

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5102 · function

```
void FD3D12CommandContext::UnregisterAccelerationStructuresInternalMGPU(TConstArrayView<FRayTracingGeometryBuildParams> Params,FRHIGPUMask GPUMask)
```

AST · строки 5102–5116

```
5108 Перебор — for (uint32 GPUIndex : GPUMask)
5110   Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
5112     Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(P.Geometry.GetReference());
5113     Вызывает Geometry->UnregisterAsRenameListener(GPUIndex)
```

<a id="sym-1268431"></a>

## FD3D12CommandContext::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5119 · function

```
void FD3D12CommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST с фрагментами · строки 5119–5294

```
5121 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAccelerationStructure_BottomLevel)
5122 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12BuildBLAS)
5123 Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT/BLAS"))
5125 Вызывает checkf(ScratchBufferRange.Buffer != nullptr, TEXT("BuildAccelerationStructures requires valid scratch buffer"))
5128 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
5130   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(P.Geometry.GetReference());
5131   Вызывает Geometry->UnregisterAsRenameListener(GetGPUIndex())
5133   Если (P.Segments.Num())
5135     Вызывает checkf(P.Segments.Num() == Geometry->Initializer.Segments.Num(), TEXT("If updated segments are provided, they must exactly match existing geometry segments. Only vertex buffer bindings may change."))
5138     Цикл — for (int32 i = 0; i < P.Segments.Num(); ++i)
5140       Вызывает checkf(P.Segments[i].VertexBuffer != nullptr, TEXT("Segments used to build/update ray tracing geometry must have a valid VertexBuffer."))
5142       Вызывает checkf(P.Segments[i].MaxVertices <= Geometry->Initializer.Segments[i].MaxVertices, TEXT("Maximum number of vertices in a segment (%u) must not be larger than what was declared during FRHIRayTracingGeometry creation (%u), as this controls BLAS memory allocation."), P.Segments[i].MaxVertices, Geometry->Initializer.Segments[i].MaxVertices )
5147       Записывает в Geometry->Initializer.Segments[i].VertexBuffer значение P.Segments[i].VertexBuffer
5148       Записывает в Geometry->Initializer.Segments[i].VertexBufferElementType значение P.Segments[i].VertexBufferElementType
5149       Записывает в Geometry->Initializer.Segments[i].VertexBufferStride значение P.Segments[i].VertexBufferStride
5150       Записывает в Geometry->Initializer.Segments[i].VertexBufferOffset значение P.Segments[i].VertexBufferOffset
5153     Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
5154       Операция — ++Geometry->ResourceGeneration
5159 Вызывает FlushResourceBarriers()
5161 Объявляет — const uint32 GPUIndex = GetGPUIndex();
5164 Объявляет — TArray<D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, TInlineAllocator<32>> BuildDescs;
5165 Вызывает BuildDescs.Reserve(Params.Num())
5167 Ветка препроцессора — #if WITH_NVAPI
5168   Объявляет — TArray<NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX, TInlineAllocator<32>> BuildDescsEx;
5169   Вызывает BuildDescsEx.Reserve(Params.Num())
5172 Объявляет — uint32 ScratchBufferSize = ScratchBufferRange.Size ? ScratchBufferRange.Size : ScratchBufferRange.Buffer->GetSize();
5174 Вызывает checkf(ScratchBufferSize + ScratchBufferRange.Offset <= ScratchBufferRange.Buffer->GetSize(), TEXT("BLAS scratch buffer range size is %lld bytes with offset %lld, but the buffer only has %d bytes. "), ScratchBufferRange.Size, ScratchBufferRange.Offset, ScratchBufferRange.Buffer->GetSize())
5179 Объявляет — const uint64 ScratchAlignment = GRHIRayTracingAccelerationStructureAlignment;
5180 Объявляет — FD3D12Buffer* ScratchBuffer = FD3D12DynamicRHI::ResourceCast(ScratchBufferRange.Buffer, GPUIndex);
5181 Объявляет — uint32 ScratchBufferOffset = ScratchBufferRange.Offset;
5183 Вызывает UpdateResidency(ScratchBuffer->GetResource())
5185 Объявляет — FMemMark Mark(FMemStack::Get());
5187 Цикл — for (int32 i = 0; i < Params.Num(); i++)
5189   Объявляет — const FRayTracingGeometryBuildParams& P = Params[i];
5191   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(P.Geometry.GetReference());
5192   Вызывает Geometry->SetDirty(GetGPUMask(), true)
5195   Вызывает Geometry->UnregisterAsRenameListener(GPUIndex)
5196   Вызывает Geometry->RegisterAsRenameListener(GPUIndex)
5199   Вызывает Geometry->SetupHitGroupSystemParameters(GPUIndex)
5201   Если (Geometry->IsDirty(GPUIndex))
5203     Объявляет — uint64 ScratchBufferRequiredSize = P.BuildMode == EAccelerationStructureBuildMode::Update ? Geometry->SizeInfo.UpdateScratchSize : Geometry->SizeInfo.BuildScratchSize;
5204     Вызывает checkf(ScratchBufferRequiredSize + ScratchBufferOffset <= ScratchBufferSize, TEXT("BLAS scratch buffer size is %d bytes with offset %d (%d bytes available), but the build requires %lld bytes. "), ScratchBufferSize, ScratchBufferOffset, ScratchBufferSize - ScratchBufferOffset, ScratchBufferRequiredSize)
5208     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS ScratchBufferAddress = ScratchBuffer->ResourceLocation.GetGPUVirtualAddress() + ScratchBufferOffset;
5210     Записывает в ScratchBufferOffset значение Align(ScratchBufferOffset + ScratchBufferRequiredSize, ScratchAlignment)
5212     Вызывает checkf(ScratchBufferAddress % GRHIRayTracingAccelerationStructureAlignment == 0, TEXT("BLAS scratch buffer (plus offset) must be aligned to %d bytes."), GRHIRayTracingAccelerationStructureAlignment)
5216     Ветка препроцессора — #if WITH_NVAPI
5217       Если (GeometryUsesLinearSweptSpheres(Geometry->GetInitializer()))
5219         Объявляет — const uint32 NumGeometryDescs = Geometry->GetInitializer().Segments.Num();
5220         Объявляет — NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX* LocalGeometryDescsMemoryEx = (NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX*)FMemStack::Get().Alloc(NumGeometryDescs * sizeof(NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX), alignof(NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX));
5221         Объявляет — TArrayView<NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX> LocalGeometryDescsEx = MakeArrayView(LocalGeometryDescsMemoryEx, NumGeometryDescs);
5223         Объявляет — NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX& BuildDescEx = BuildDescsEx.AddZeroed_GetRef();
5224         Вызывает Geometry->CreateAccelerationStructureBuildDescEx(*this, P.BuildMode, ScratchBufferAddress, BuildDescEx, LocalGeometryDescsEx)
5226       Фрагмент с неоднозначным синтаксисом — else
5230     Объявляет — const uint32 NumGeometryDescs = Geometry->GetInitializer().Segments.Num();
5231     Объявляет — D3D12_RAYTRACING_GEOMETRY_DESC* LocalGeometryDescsMemory = (D3D12_RAYTRACING_GEOMETRY_DESC*)FMemStack::Get().Alloc(NumGeometryDescs * sizeof(D3D12_RAYTRACING_GEOMETRY_DESC), alignof(D3D12_RAYTRACING_GEOMETRY_DESC));
5232     Объявляет — TArrayView<D3D12_RAYTRACING_GEOMETRY_DESC> LocalGeometryDescs = MakeArrayView(LocalGeometryDescsMemory, NumGeometryDescs);
5234     Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC& BuildDesc = BuildDescs.AddZeroed_GetRef();
5235     Вызывает Geometry->CreateAccelerationStructureBuildDesc(*this, P.BuildMode, ScratchBufferAddress, BuildDesc, LocalGeometryDescs)
5238     Вызывает Geometry->UpdateResidency(*this)
5240     Если (P.BuildMode == EAccelerationStructureBuildMode::Update)
5242       Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingUpdatedBLAS)
5244     Иначе
5246       Вызывает INC_DWORD_STAT(STAT_D3D12RayTracingBuiltBLAS)
5251 Если (ShouldRunRayTracingGPUValidation())
5253   Вызывает RHI_BREADCRUMB_EVENT(*this, "RTGeometryValidation")
5255   Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
5256   Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
5258     Вызывает FRayTracingValidateGeometryBuildParamsCS::Dispatch(RHICmdList, P)
5263 Вызывает BuildAccelerationStructuresInternal(BuildDescs)
5264 Ветка препроцессора — #if WITH_NVAPI
5265   Вызывает BuildAccelerationStructuresInternalEx(BuildDescsEx)
5268 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
5270   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(P.Geometry.GetReference());
5272   Если (Geometry->IsDirty(GPUIndex))
5274     Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(Geometry->Initializer);
5275     Если (ShouldCompactAfterBuild(GeometryBuildFlags))
5277       Вызывает GetParentDevice()->GetRayTracingCompactionRequestHandler()->RequestCompact(Geometry)
5278       Записывает в Geometry->PerGPUData[GPUIndex].bHasPendingCompactionRequests значение true
5281     Вызывает Geometry->SetDirty(GetGPUMask(), false)
5293 Вызывает AddGlobalBarrier(ED3D12Access::BVHWrite, ED3D12Access::BVHRead)
```

<a id="sym-1268432"></a>

## FD3D12CommandContext::RHIBuildAccelerationStructures

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5296 · function

```
void FD3D12CommandContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 5296–5348

```
5298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAccelerationStructures_TopLevel)
5299 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12BuildTLAS)
5301 Объявляет — TArray<D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC, TInlineAllocator<8>> BuildDescs;
5302 Вызывает BuildDescs.Reserve(Params.Num())
5304 Перебор — for (const FRayTracingSceneBuildParams& SceneBuildParams : Params)
5306   Объявляет — FD3D12RayTracingScene* Scene = FD3D12DynamicRHI::ResourceCast(SceneBuildParams.Scene);
5307   Объявляет — FD3D12Buffer* ScratchBuffer = RetrieveObject<FD3D12Buffer>(SceneBuildParams.ScratchBuffer);
5308   Объявляет — FD3D12Buffer* InstanceBuffer = RetrieveObject<FD3D12Buffer>(SceneBuildParams.InstanceBuffer);
5310   Вызывает Scene->SetReferencedResources(SceneBuildParams.ReferencedGeometries, SceneBuildParams.ReferencedBuffers)
5312   Объявляет — D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC& BuildDesc = BuildDescs.AddDefaulted_GetRef();
5314   Вызывает PrepareAccelerationStructureBuild( *this, *Scene, ScratchBuffer, SceneBuildParams.ScratchBufferOffset, InstanceBuffer, SceneBuildParams.InstanceBufferOffset, SceneBuildParams.NumInstances, SceneBuildParams.BuildMode, BuildDesc )
5326 Вызывает AddGlobalBarrier(ED3D12Access::BVHWrite, ED3D12Access::BVHRead)
5328 Вызывает FlushResourceBarriers()
5330 Вызывает BuildAccelerationStructuresInternal(BuildDescs)
5334 Вызывает AddGlobalBarrier(ED3D12Access::BVHWrite, ED3D12Access::BVHRead)
5336 Перебор — for (const FRayTracingSceneBuildParams& SceneBuildParams : Params)
5338   Объявляет — FD3D12RayTracingScene* Scene = FD3D12DynamicRHI::ResourceCast(SceneBuildParams.Scene);
5339   Объявляет — FD3D12Buffer* ScratchBuffer = RetrieveObject<FD3D12Buffer>(SceneBuildParams.ScratchBuffer);
5340   Объявляет — FD3D12Buffer* InstanceBuffer = RetrieveObject<FD3D12Buffer>(SceneBuildParams.InstanceBuffer);
5342   Записывает в Scene->bBuilt значение true
5344   Ветка препроцессора — #if D3D12_RHI_SUPPORT_RAYTRACING_SCENE_DEBUGGING
5345     Вызывает D3D12RayTracingSceneDebugUpdate(*Scene, InstanceBuffer, SceneBuildParams.InstanceBufferOffset, *this)
```

<a id="sym-1268433"></a>

## FD3D12CommandContext::RHIBindAccelerationStructureMemory

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5350 · function

```
void FD3D12CommandContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * InScene,FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

AST · строки 5350–5354

```
5352 Объявляет — FD3D12RayTracingScene* Scene = FD3D12DynamicRHI::ResourceCast(InScene);
5353 Вызывает Scene->BindBuffer(InBuffer, InBufferOffset)
```

<a id="sym-1268434"></a>

## FD3D12CommandContext::RHICommitShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5356 · function

```
void FD3D12CommandContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 5356–5366

```
5358 Объявляет — FD3D12RayTracingShaderBindingTable* SBT = FD3D12DynamicRHI::ResourceCast(InSBT);
5359 Вызывает check(SBT)
5361 Объявляет — FD3D12RayTracingShaderBindingTableInternal* ShaderTableForDevice = SBT->GetTableForDevice(GetParentDevice());
5362 Если (ShaderTableForDevice->bIsDirty)
5364   Вызывает ShaderTableForDevice->Commit(*this, InlineBindingDataBuffer)
```

<a id="sym-1268435"></a>

## FD3D12RayTracingGlobalResourceBinder::FD3D12RayTracingGlobalResourceBinder

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5372 · function

```
FD3D12RayTracingGlobalResourceBinder::FD3D12RayTracingGlobalResourceBinder(FD3D12CommandContext & InCommandContext,FD3D12ExplicitDescriptorCache & InDescriptorCache)
```

AST · строки 5372–5376

```
5373 Инициализирует — : CommandContext(InCommandContext) , DescriptorCache(InDescriptorCache)
5375 Пустое тело функции.
```

<a id="sym-1268436"></a>

## FD3D12RayTracingGlobalResourceBinder::SetUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5378 · function

```
void FD3D12RayTracingGlobalResourceBinder::SetUniformBuffer(uint32 BaseSlotIndex,uint32 DescriptorIndex,FD3D12UniformBuffer * UniformBuffer)
```

AST · строки 5378–5381

```
5379 Пустое тело функции.
```

<a id="sym-1268437"></a>

## FD3D12RayTracingGlobalResourceBinder::SetRootCBV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5383 · function

```
void FD3D12RayTracingGlobalResourceBinder::SetRootCBV(uint32 BaseSlotIndex,uint32 DescriptorIndex,D3D12_GPU_VIRTUAL_ADDRESS Address)
```

AST · строки 5383–5386

```
5385 Вызывает CommandContext.GraphicsCommandList()->SetComputeRootConstantBufferView(BaseSlotIndex + DescriptorIndex, Address)
```

<a id="sym-1268438"></a>

## FD3D12RayTracingGlobalResourceBinder::SetRootSRV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5388 · function

```
void FD3D12RayTracingGlobalResourceBinder::SetRootSRV(uint32 BaseSlotIndex,uint32 DescriptorIndex,D3D12_GPU_VIRTUAL_ADDRESS Address)
```

AST · строки 5388–5391

```
5390 Вызывает CommandContext.GraphicsCommandList()->SetComputeRootShaderResourceView(BaseSlotIndex + DescriptorIndex, Address)
```

<a id="sym-1268439"></a>

## FD3D12RayTracingGlobalResourceBinder::SetRootDescriptorTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5393 · function

```
void FD3D12RayTracingGlobalResourceBinder::SetRootDescriptorTable(uint32 SlotIndex,D3D12_GPU_DESCRIPTOR_HANDLE DescriptorTable)
```

AST · строки 5393–5396

```
5395 Вызывает CommandContext.GraphicsCommandList()->SetComputeRootDescriptorTable(SlotIndex, DescriptorTable)
```

<a id="sym-1268440"></a>

## FD3D12RayTracingGlobalResourceBinder::SetLooseParameterData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5398 · function

```
FD3D12ConstantBufferView * FD3D12RayTracingGlobalResourceBinder::SetLooseParameterData(const void * Data,uint32 DataSize,D3D12_GPU_VIRTUAL_ADDRESS & OutGPUVirtualAddress)
```

AST · строки 5398–5402

```
5400 Вызывает checkf(0, TEXT("Loose parameters are not implemented for global ray tracing shaders (raygen, miss, callable)"))
5401 Возвращает nullptr
```

<a id="sym-1268441"></a>

## FD3D12RayTracingGlobalResourceBinder::AddReferencedShaderResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5404 · function

```
void FD3D12RayTracingGlobalResourceBinder::AddReferencedShaderResource(FD3D12BaseShaderResource * ShaderResource)
```

AST · строки 5404–5407

```
5406 Вызывает CommandContext.UpdateResidency(ShaderResource->GetResource())
```

<a id="sym-1268442"></a>

## FD3D12RayTracingGlobalResourceBinder::AddReferencedTexture

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5409 · function

```
void FD3D12RayTracingGlobalResourceBinder::AddReferencedTexture(FRHITexture * RHITexture)
```

AST · строки 5409–5413

```
5411 Объявляет — FD3D12Texture* Texture = FD3D12CommandContext::RetrieveTexture(RHITexture, CommandContext.GetGPUIndex());
5412 Вызывает CommandContext.UpdateResidency(Texture->ResourceLocation.GetResource())
```

<a id="sym-1268443"></a>

## FD3D12RayTracingGlobalResourceBinder::AddReferencedUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5415 · function

```
void FD3D12RayTracingGlobalResourceBinder::AddReferencedUniformBuffer(uint32 BaseSlotIndex,uint32 DescriptorIndex,FD3D12UniformBuffer * UniformBuffer)
```

AST · строки 5415–5418

```
5417 Вызывает CommandContext.UpdateResidency(UniformBuffer->ResourceLocation.GetResource())
```

<a id="sym-1268444"></a>

## FD3D12RayTracingGlobalResourceBinder::SupportsBindlessUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5420 · function

```
bool FD3D12RayTracingGlobalResourceBinder::SupportsBindlessUniformBuffers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5420–5423

```
5422 Возвращает true
```

<a id="sym-1268445"></a>

## FD3D12RayTracingGlobalResourceBinder::AddRayTracingSceneReference

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5425 · function

```
void FD3D12RayTracingGlobalResourceBinder::AddRayTracingSceneReference(FD3D12RayTracingScene * D3D12RayTracingScene)
```

Передаёт управление D3D12RayTracingScene->UpdateResidency с аргументами CommandContext, true. Сам вызов записан как отдельная инструкция.

AST · строки 5425–5428

```
5427 Вызывает D3D12RayTracingScene->UpdateResidency(CommandContext, true)
```

<a id="sym-1268446"></a>

## FD3D12RayTracingGlobalResourceBinder::GetDevice

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5430 · function

```
FD3D12Device * FD3D12RayTracingGlobalResourceBinder::GetDevice()
```

Возвращает результат CommandContext.GetParentDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5430–5433

```
5432 Возвращает CommandContext.GetParentDevice()
```

<a id="sym-1268447"></a>

## FD3D12RayTracingGlobalResourceBinder::GetValidationTracker

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5436 · function

```
RHIValidation::FTracker * FD3D12RayTracingGlobalResourceBinder::GetValidationTracker()
```

AST · строки 5436–5439

```
5438 Возвращает CommandContext.Tracker
```

<a id="sym-1268448"></a>

## FD3D12RayTracingLocalResourceBinder::FD3D12RayTracingLocalResourceBinder

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5449 · function

```
FD3D12RayTracingLocalResourceBinder::FD3D12RayTracingLocalResourceBinder(FD3D12Device & InDevice,FD3D12RayTracingShaderBindingTableInternal & InShaderTable,const FD3D12RootSignature & InRootSignature,ERayTracingLocalShaderBindingType InBindingType,uint32 InRecordIndex,uint32 InWorkerIndex,ERayTracingBindingType RTBindingType)
```

AST · строки 5449–5484

```
5457 Инициализирует — : Device(InDevice) , ShaderTable(InShaderTable) , DescriptorCache(*InShaderTable.DescriptorCache) , RootSignature(InRootSignature) , BindingType(InBindingType) , RecordIndex(InRecordIndex) , WorkerIndex(InWorkerIndex)
5465 Вызывает check(InShaderTable.DescriptorCache != nullptr)
5466 Вызывает check(WorkerIndex < InShaderTable.MaxBindingWorkers)
5467 Вызывает check(WorkerIndex < uint32(DescriptorCache.WorkerData.Num()))
5468 Вызывает check(RecordIndex != ~0u)
5470 Выбор ветви — switch (RTBindingType)
5472   Ветка ERayTracingBindingType::CallableShader
5473     Записывает в ShaderTableOffset значение InShaderTable.CallableShaderTableOffset
5474     Выходит из ближайшего цикла или switch — break;
5475   Ветка ERayTracingBindingType::HitGroup
5476     Записывает в ShaderTableOffset значение InShaderTable.HitGroupShaderTableOffset
5477     Выходит из ближайшего цикла или switch — break;
5478   Ветка ERayTracingBindingType::MissShader
5479     Записывает в ShaderTableOffset значение InShaderTable.MissShaderTableOffset
5480     Выходит из ближайшего цикла или switch — break;
5481   Ветка default
5482     Вызывает checkNoEntry()
```

<a id="sym-1268449"></a>

## FD3D12RayTracingLocalResourceBinder::ComputeOffsetWithinRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5486 · function

```
uint32 FD3D12RayTracingLocalResourceBinder::ComputeOffsetWithinRootSignature(uint32 BaseSlotIndex,uint32 DescriptorIndex)
```

AST · строки 5486–5491

```
5488 Объявляет — const uint32 BindOffsetBase = RootSignature.GetBindSlotOffsetInBytes(BaseSlotIndex);
5489 Объявляет — const uint32 DescriptorSize = uint32(sizeof(D3D12_GPU_VIRTUAL_ADDRESS));
5490 Возвращает BindOffsetBase + DescriptorIndex * DescriptorSize
```

<a id="sym-1268450"></a>

## FD3D12RayTracingLocalResourceBinder::SetRootDescriptor

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5493 · function

```
void FD3D12RayTracingLocalResourceBinder::SetRootDescriptor(uint32 BaseSlotIndex,uint32 DescriptorIndex,D3D12_GPU_VIRTUAL_ADDRESS Address)
```

AST · строки 5493–5504

```
5495 Объявляет — const uint32 OffsetWithinRootSignature = ComputeOffsetWithinRootSignature(BaseSlotIndex, DescriptorIndex);
5496 Если (BindingType == ERayTracingLocalShaderBindingType::Validation)
5498   Вызывает ShaderTable.CompareLocalShaderParameters(ShaderTableOffset, RecordIndex, OffsetWithinRootSignature, Address)
5500 Иначе
5502   Вызывает ShaderTable.SetLocalShaderParameters(ShaderTableOffset, RecordIndex, OffsetWithinRootSignature, Address)
```

<a id="sym-1268451"></a>

## FD3D12RayTracingLocalResourceBinder::SetRootCBV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5506 · function

```
void FD3D12RayTracingLocalResourceBinder::SetRootCBV(uint32 BaseSlotIndex,uint32 DescriptorIndex,D3D12_GPU_VIRTUAL_ADDRESS Address)
```

Передаёт управление SetRootDescriptor с аргументами BaseSlotIndex, DescriptorIndex, Address. Сам вызов записан как отдельная инструкция.

AST · строки 5506–5509

```
5508 Вызывает SetRootDescriptor(BaseSlotIndex, DescriptorIndex, Address)
```

<a id="sym-1268452"></a>

## FD3D12RayTracingLocalResourceBinder::SetRootSRV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5511 · function

```
void FD3D12RayTracingLocalResourceBinder::SetRootSRV(uint32 BaseSlotIndex,uint32 DescriptorIndex,D3D12_GPU_VIRTUAL_ADDRESS Address)
```

Передаёт управление SetRootDescriptor с аргументами BaseSlotIndex, DescriptorIndex, Address. Сам вызов записан как отдельная инструкция.

AST · строки 5511–5514

```
5513 Вызывает SetRootDescriptor(BaseSlotIndex, DescriptorIndex, Address)
```

<a id="sym-1268453"></a>

## FD3D12RayTracingLocalResourceBinder::SetRootDescriptorTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5516 · function

```
void FD3D12RayTracingLocalResourceBinder::SetRootDescriptorTable(uint32 SlotIndex,D3D12_GPU_DESCRIPTOR_HANDLE DescriptorTable)
```

AST · строки 5516–5527

```
5518 Объявляет — const uint32 BindOffset = RootSignature.GetBindSlotOffsetInBytes(SlotIndex);
5519 Если (BindingType == ERayTracingLocalShaderBindingType::Validation)
5521   Вызывает ShaderTable.CompareLocalShaderParameters(ShaderTableOffset, RecordIndex, BindOffset, DescriptorTable)
5523 Иначе
5525   Вызывает ShaderTable.SetLocalShaderParameters(ShaderTableOffset, RecordIndex, BindOffset, DescriptorTable)
```

<a id="sym-1268454"></a>

## FD3D12RayTracingLocalResourceBinder::SetLooseParameterData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5529 · function

```
FD3D12ConstantBufferView * FD3D12RayTracingLocalResourceBinder::SetLooseParameterData(const void * Data,uint32 DataSize,D3D12_GPU_VIRTUAL_ADDRESS & OutGPUVirtualAddress)
```

AST · строки 5529–5533

```
5531 Записывает в bHasLooseParameterData значение true
5532 Возвращает ShaderTable.SetLooseParameterData(WorkerIndex, RecordIndex, BindingType, Data, DataSize, OutGPUVirtualAddress)
```

<a id="sym-1268455"></a>

## FD3D12RayTracingLocalResourceBinder::AddReferencedShaderResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5535 · function

```
void FD3D12RayTracingLocalResourceBinder::AddReferencedShaderResource(FD3D12BaseShaderResource * ShaderResource)
```

Передаёт управление ShaderTable.AddReferencedShaderResource с аргументами WorkerIndex, RecordIndex, BindingType, ShaderResource. Сам вызов записан как отдельная инструкция.

AST · строки 5535–5538

```
5537 Вызывает ShaderTable.AddReferencedShaderResource(WorkerIndex, RecordIndex, BindingType, ShaderResource)
```

<a id="sym-1268456"></a>

## FD3D12RayTracingLocalResourceBinder::AddReferencedTexture

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5540 · function

```
void FD3D12RayTracingLocalResourceBinder::AddReferencedTexture(FRHITexture * RHITexture)
```

Передаёт управление ShaderTable.AddReferencedTexture с аргументами WorkerIndex, RecordIndex, BindingType, RHITexture. Сам вызов записан как отдельная инструкция.

AST · строки 5540–5543

```
5542 Вызывает ShaderTable.AddReferencedTexture(WorkerIndex, RecordIndex, BindingType, RHITexture)
```

<a id="sym-1268457"></a>

## FD3D12RayTracingLocalResourceBinder::AddReferencedUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5545 · function

```
void FD3D12RayTracingLocalResourceBinder::AddReferencedUniformBuffer(uint32 BaseSlotIndex,uint32 DescriptorIndex,FD3D12UniformBuffer * UniformBuffer)
```

AST · строки 5545–5549

```
5547 Объявляет — const uint32 OffsetWithinRootSignature = ComputeOffsetWithinRootSignature(BaseSlotIndex, DescriptorIndex);
5548 Вызывает ShaderTable.AddReferencedUniformBuffer(WorkerIndex, RecordIndex, ShaderTableOffset, OffsetWithinRootSignature, BindingType, UniformBuffer)
```

<a id="sym-1268458"></a>

## FD3D12RayTracingLocalResourceBinder::AddRayTracingSceneReference

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5551 · function

```
void FD3D12RayTracingLocalResourceBinder::AddRayTracingSceneReference(FD3D12RayTracingScene * D3D12RayTracingScene)
```

AST · строки 5551–5554

```
5553 Вызывает checkf(false, TEXT("Unexpected RayTracingScene reference in local shader bindings"))
```

<a id="sym-1268459"></a>

## FD3D12RayTracingLocalResourceBinder::GetDevice

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5556 · function

```
FD3D12Device * FD3D12RayTracingLocalResourceBinder::GetDevice()
```

Применяет унарный оператор & к Device и возвращает результат.

AST · строки 5556–5559

```
5558 Возвращает &Device
```

<a id="sym-1268460"></a>

## FD3D12RayTracingLocalResourceBinder::GetValidationTracker

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5562 · function

```
RHIValidation::FTracker * FD3D12RayTracingLocalResourceBinder::GetValidationTracker()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 5562–5567

```
5566 Возвращает nullptr
```

<a id="sym-1268461"></a>

## FD3D12RayTracingLocalResourceBinder::SupportsBindlessUniformBuffers

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5570 · function

```
bool FD3D12RayTracingLocalResourceBinder::SupportsBindlessUniformBuffers()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 5570–5573

```
5572 Возвращает false
```

<a id="sym-1268462"></a>

## SetRayTracingShaderResources

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5590 · function

```
bool SetRayTracingShaderResources(const FD3D12RayTracingShader * Shader,const FD3D12RootSignature * RootSignature,uint32 InNumBindlessParameters,FRHIShaderParameterResource const * BindlessParameters,uint32 InNumTextures,FRHITexture * const * Textures,uint32 InNumSRVs,FRHIShaderResourceView * const * SRVs,uint32 InNumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 InNumSamplers,FRHISamplerState * const * Samplers,uint32 InNumUAVs,FRHIUnorderedAccessView * const * UAVs,uint32 InLooseParameterDataSize,const void * InLooseParameterData,ResourceBinderType & Binder)
```

AST с фрагментами · строки 5590–6017

```
5602 Вызывает check(Shader && RootSignature)
5604 Операция — struct FBindings { FBindings(ResourceBinderType& InBinder, uint32 InGPUIndex, const FD3D12ShaderData* ShaderData) : Binder(InBinder) , GPUIndex(InGPUIndex) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , bBindlessResources(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources)) , bBindlessSamplers(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers)) #endif { } ResourceBinderType& Binder; uint32 GPUIndex; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING const bool bBindlessResources; const bool bBindlessSamplers; #endif #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS D3D12_CPU_DESCRIPTOR_HANDLE LocalCBVs[MAX_CBS]; #endif D3D12_GPU_VIRTUAL_ADDRESS RemoteCBVs[MAX_CBS]; FD3D12UniformBuffer* UniformBuffers[MAX_CBS] = {}; D3D12_CPU_DESCRIPTOR_HANDLE LocalSRVs[MAX_SRVS]; D3D12_CPU_DESCRIPTOR_HANDLE LocalUAVs[MAX_UAVS]; D3D12_CPU_DESCRIPTOR_HANDLE LocalSamplers[MAX_SAMPLERS]; #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS uint32 CBVVersions[MAX_CBS]; #endif uint32 SRVVersions[MAX_SRVS]; uint32 UAVVersions[MAX_SRVS]; uint32 SamplerVersions[MAX_SRVS]; TArray<FD3D12RayTracingScene*, TInlineAllocator<1>> ReferencedRayTracingScenes; uint64 BoundSRVMask = 0; uint64 BoundCBVMask = 0; uint64 BoundUAVMask = 0; uint64 BoundSamplerMask = 0; void SetUAV(FRHIUnorderedAccessView* RHIUAV, uint8 Index) { FD3D12UnorderedAccessView* UAV = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(RHIUAV, GPUIndex); check(UAV != nullptr); #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bBindlessResources) #endif { FD3D12OfflineDescriptor Descriptor = UAV->GetOfflineCpuHandle(); LocalUAVs[Index] = Descriptor; UAVVersions[Index] = Descriptor.GetVersion(); BoundUAVMask |= 1ull << Index; } Binder.AddReferencedShaderResource(UAV->GetShaderResource()); } void SetSRV(FRHIShaderResourceView* RHISRV, uint8 Index) { FD3D12ShaderResourceView* SRV = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(RHISRV, GPUIndex); check(SRV != nullptr); #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bBindlessResources) #endif { FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle(); LocalSRVs[Index] = Descriptor; SRVVersions[Index] = Descriptor.GetVersion(); BoundSRVMask |= 1ull << Index; } Binder.AddReferencedShaderResource(SRV->GetShaderResource()); FD3D12RayTracingScene* ReferencedRayTracingScene = SRV->GetRayTracingScene(); if (ReferencedRayTracingScene) { ReferencedRayTracingScenes.Add(ReferencedRayTracingScene); } } void SetTexture(FRHITexture* RHITexture, uint8 Index) { FD3D12ShaderResourceView* SRV = FD3D12CommandContext::RetrieveTexture(RHITexture, GPUIndex)->GetShaderResourceView(); if (!ensure(SRV)) { SRV = FD3D12CommandContext::RetrieveTexture(GBlackTexture->TextureRHI, GPUIndex)->GetShaderResourceView(); } check(SRV != nullptr); #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bBindlessResources) #endif { FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle(); LocalSRVs[Index] = Descriptor; SRVVersions[Index] = Descriptor.GetVersion(); BoundSRVMask |= 1ull << Index; } Binder.AddReferencedTexture(RHITexture); } void SetResourceCollection(FRHIResourceCollection* ResourceCollection, uint8 Index) { FD3D12ResourceCollection* D3D12ResourceCollection = FD3D12CommandContext::RetrieveObject<FD3D12ResourceCollection>(ResourceCollection, GPUIndex); FD3D12ShaderResourceView* SRV = D3D12ResourceCollection ? D3D12ResourceCollection->GetShaderResourceView() : nullptr; check(SRV != nullptr); #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bBindlessResources) #endif { FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle(); LocalSRVs[Index] = Descriptor; SRVVersions[Index] = Descriptor.GetVersion(); } BoundSRVMask |= 1ull << Index; Binder.AddReferencedShaderResource(SRV->GetShaderResource()); // Ensure all member SRVs referenced by the collection buffer are resident. for (FD3D12ShaderResourceView* MemberSRV : D3D12ResourceCollection->AllSrvs) { Binder.AddReferencedShaderResource(MemberSRV->GetShaderResource()); if (FD3D12RayTracingScene* ReferencedRayTracingScene = MemberSRV->GetRayTracingScene()) { ReferencedRayTracingScenes.Add(ReferencedRayTracingScene); } } // Resolve texture references to their current textures and ensure residency. for (FD3D12RHITextureReference* TextureReference : D3D12ResourceCollection->AllTextureReferences) { if (TextureReference) { Binder.AddReferencedTexture(TextureReference); } } } void SetSampler(FRHISamplerState* RHISampler, uint8 Index) { FD3D12SamplerState* Sampler = FD3D12CommandContext::RetrieveObject<FD3D12SamplerState>(RHISampler, GPUIndex); check(Sampler != nullptr); #if PLATFORM_SUPPORTS_BINDLESS_RENDERING if (!bBindlessSamplers) #endif { FD3D12OfflineDescriptor Descriptor = Sampler->OfflineDescriptor; LocalSamplers[Index] = Descriptor; SamplerVersions[Index] = Descriptor.GetVersion(); BoundSamplerMask |= 1ull << Index; } } }
5768 Объявляет — FBindings Bindings(Binder, Binder.GetDevice()->GetGPUIndex(), Shader);
5770 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5771   Цикл — for (uint32 BindlessParameterIndex = 0; BindlessParameterIndex < InNumBindlessParameters; ++BindlessParameterIndex)
5773     Объявляет — const FRHIShaderParameterResource& ShaderParameterResource = BindlessParameters[BindlessParameterIndex];
5774     Если (FRHIResource* Resource = ShaderParameterResource.Resource)
5776       Выбор ветви — switch (ShaderParameterResource.Type)
5778         Ветка FRHIShaderParameterResource::EType::Texture
5779           Вызывает Bindings.SetTexture(static_cast<FRHITexture*>(Resource), BindlessParameterIndex)
5780           Выходит из ближайшего цикла или switch — break;
5781         Ветка FRHIShaderParameterResource::EType::ResourceView
5782           Вызывает Bindings.SetSRV(static_cast<FRHIShaderResourceView*>(Resource), BindlessParameterIndex)
5783           Выходит из ближайшего цикла или switch — break;
5784         Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
5785           Вызывает Bindings.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource), BindlessParameterIndex)
5786           Выходит из ближайшего цикла или switch — break;
5787         Ветка FRHIShaderParameterResource::EType::Sampler
5788           Вызывает Bindings.SetSampler(static_cast<FRHISamplerState*>(Resource), BindlessParameterIndex)
5789           Выходит из ближайшего цикла или switch — break;
5790         Ветка FRHIShaderParameterResource::EType::ResourceCollection
5791           Вызывает Bindings.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource), BindlessParameterIndex)
5792           Выходит из ближайшего цикла или switch — break;
5793         Ветка FRHIShaderParameterResource::EType::UniformBuffer
5795           Вызывает checkf(ResourceBinderType::SupportsBindlessUniformBuffers(), TEXT("Bindless uniform buffers are not supported for local ray tracing shader bindings."))
5797           Если (ResourceBinderType::SupportsBindlessUniformBuffers())
5799             Объявляет — FD3D12UniformBuffer* UniformBuffer = FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Resource, Bindings.GPUIndex);
5800             Если (UniformBuffer->ResourceLocation.GetGPUVirtualAddress())
5802               Вызывает Binder.AddReferencedUniformBuffer(0, 0, UniformBuffer)
5806           Вызывает UE::RHI::Private::SetAllUniformBufferResourcesForBindless(Bindings, static_cast<FRHIUniformBuffer*>(Resource))
5807           Выходит из ближайшего цикла или switch — break;
5814 Цикл — for (uint32 TextureIndex = 0; TextureIndex < InNumTextures; ++TextureIndex)
5816   Объявляет — FRHITexture* Resource = Textures[TextureIndex];
5817   Если (Resource)
5819     Вызывает Bindings.SetTexture(Resource, TextureIndex)
5823 Цикл — for (uint32 SRVIndex = 0; SRVIndex < InNumSRVs; ++SRVIndex)
5825   Объявляет — FRHIShaderResourceView* Resource = SRVs[SRVIndex];
5826   Если (Resource)
5828     Вызывает Bindings.SetSRV(Resource, SRVIndex)
5832 Цикл — for (uint32 CBVIndex = 0; CBVIndex < InNumUniformBuffers; ++CBVIndex)
5834   Объявляет — FRHIUniformBuffer* Resource = UniformBuffers[CBVIndex];
5835   Если (Resource)
5837     Объявляет — FD3D12UniformBuffer* CBV = FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Resource, Bindings.GPUIndex);
5838     Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
5839       Объявляет — FD3D12OfflineDescriptor Descriptor = CBV->View->GetOfflineCpuHandle();
5840       Записывает в Bindings.LocalCBVs[CBVIndex] значение Descriptor
5841       Записывает в Bindings.CBVVersions[CBVIndex] значение Descriptor.GetVersion()
5843     Записывает в Bindings.RemoteCBVs[CBVIndex] значение CBV->ResourceLocation.GetGPUVirtualAddress()
5844     Обновляет Bindings.BoundCBVMask операцией |= с 1ull << CBVIndex
5846     Записывает в Bindings.UniformBuffers[CBVIndex] значение CBV
5850 Цикл — for (uint32 SamplerIndex = 0; SamplerIndex < InNumSamplers; ++SamplerIndex)
5852   Объявляет — FRHISamplerState* Resource = Samplers[SamplerIndex];
5853   Если (Resource)
5855     Вызывает Bindings.SetSampler(Resource, SamplerIndex)
5859 Цикл — for (uint32 UAVIndex = 0; UAVIndex < InNumUAVs; ++UAVIndex)
5861   Объявляет — FRHIUnorderedAccessView* Resource = UAVs[UAVIndex];
5862   Если (Resource)
5864     Вызывает Bindings.SetUAV(Resource, UAVIndex)
5869 Объявляет — uint32 DirtyUniformBuffers = ~(0u);
5870 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( Bindings , *Shader , DirtyUniformBuffers , UniformBuffers #if ENABLE_RHI_VALIDATION , Binder.GetValidationTracker() #endif )
5883 Если (Shader->UsesGlobalUniformBuffer())
5885   Вызывает checkf(InLooseParameterDataSize && InLooseParameterData, TEXT("Shader uses global uniform buffer, but the required loose parameter data is not provided."))
5888 Если (InLooseParameterData && Shader->UsesGlobalUniformBuffer())
5890   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS LooseParameterGPUVirtualAddress = 0;
5891   Объявляет — FD3D12ConstantBufferView* ConstantBufferView = Binder.SetLooseParameterData(InLooseParameterData, InLooseParameterDataSize, LooseParameterGPUVirtualAddress);
5893   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
5894     Записывает в Bindings.LocalCBVs[LooseParameterCBVIndex] значение ConstantBufferView->GetOfflineCpuHandle()
5896   Записывает в Bindings.RemoteCBVs[LooseParameterCBVIndex] значение LooseParameterGPUVirtualAddress
5898   Обновляет Bindings.BoundCBVMask операцией |= с 1ull << LooseParameterCBVIndex
5903 Объявляет — auto IsCompleteBinding = [](uint32 ExpectedCount, uint64 BoundMask) { if (ExpectedCount > 64) return false; // Bound resource mask can't be represented by uint64 // All bits of the mask [0..ExpectedCount) are expected to be set uint64 ExpectedMask = ExpectedCount == 64 ? ~0ull : ((1ull << ExpectedCount) - 1); return (ExpectedMask & BoundMask) == ExpectedMask; };
5911 Вызывает check(IsCompleteBinding(Shader->ResourceCounts.NumSRVs , Bindings.BoundSRVMask))
5912 Вызывает check(IsCompleteBinding(Shader->ResourceCounts.NumUAVs , Bindings.BoundUAVMask))
5913 Вызывает check(IsCompleteBinding(Shader->ResourceCounts.NumCBs , Bindings.BoundCBVMask))
5914 Вызывает check(IsCompleteBinding(Shader->ResourceCounts.NumSamplers, Bindings.BoundSamplerMask))
5916 Объявляет — FD3D12ExplicitDescriptorCache& DescriptorCache = Binder.DescriptorCache;
5917 Объявляет — const uint32 WorkerIndex = Binder.WorkerIndex;
5919 Объявляет — const uint32 NumSRVs = Shader->ResourceCounts.NumSRVs;
5920 Если (NumSRVs)
5922   Объявляет — const int32 DescriptorTableBaseIndex = DescriptorCache.AllocateDeduplicated(Bindings.SRVVersions, Bindings.LocalSRVs, NumSRVs, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, WorkerIndex);
5923   Если (DescriptorTableBaseIndex < 0)
5925     Возвращает false
5928   Объявляет — const uint32 BindSlot = RootSignature->SRVRDTBindSlot(SF_Compute);
5929   Вызывает check(BindSlot != 0xFF)
5931   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = DescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
5932   Вызывает Binder.SetRootDescriptorTable(BindSlot, ResourceDescriptorTableBaseGPU)
5935 Объявляет — const uint32 NumUAVs = Shader->ResourceCounts.NumUAVs;
5936 Если (NumUAVs)
5938   Объявляет — const int32 DescriptorTableBaseIndex = DescriptorCache.AllocateDeduplicated(Bindings.UAVVersions, Bindings.LocalUAVs, NumUAVs, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, WorkerIndex);
5939   Если (DescriptorTableBaseIndex < 0)
5941     Возвращает false
5944   Объявляет — const uint32 BindSlot = RootSignature->UAVRDTBindSlot(SF_Compute);
5945   Вызывает check(BindSlot != 0xFF)
5947   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = DescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
5948   Вызывает Binder.SetRootDescriptorTable(BindSlot, ResourceDescriptorTableBaseGPU)
5951 Объявляет — const uint32 NumCBVs = Shader->ResourceCounts.NumCBs;
5952 Если (Shader->ResourceCounts.NumCBs)
5954   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
5955     Если (!EnumHasAllFlags(Shader->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources))
5957       Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
5961         Вызывает checkf(false, TEXT("RT CBV descriptor tables are not supported while residency management is enabled."))
5963       Объявляет — const uint32 DescriptorTableBaseIndex = DescriptorCache.AllocateDeduplicated(Bindings.CBVVersions, Bindings.LocalCBVs, NumCBVs, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, WorkerIndex);
5964       Объявляет — const uint32 BindSlot = RootSignature->CBVRDTBindSlot(SF_Compute);
5965       Вызывает check(BindSlot != 0xFF)
5967       Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = DescriptorCache.ViewHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
5968       Вызывает Binder.SetRootDescriptorTable(BindSlot, ResourceDescriptorTableBaseGPU)
5970     Фрагмент с неоднозначным синтаксисом — else
5973   Вызывает checkf(RootSignature->CBVRDTBindSlot(SF_Compute) == 0xFF, TEXT("Root CBV descriptor tables are not implemented for ray tracing shaders."))
5975   Объявляет — const uint32 BindSlot = RootSignature->CBVRDBaseBindSlot(SF_Compute);
5976   Вызывает check(BindSlot != 0xFF)
5978   Цикл — for (uint32 i = 0; i < Shader->ResourceCounts.NumCBs; ++i)
5980     Объявляет — const uint64 SlotMask = (1ull << i);
5981     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS BufferAddress = (Bindings.BoundCBVMask & SlotMask) ? Bindings.RemoteCBVs[i] : 0;
5982     Вызывает Binder.SetRootCBV(BindSlot, i, BufferAddress)
5985     Если (Bindings.UniformBuffers[i])
5987       Вызывает Binder.AddReferencedUniformBuffer(BindSlot, i, Bindings.UniformBuffers[i])
5995 Объявляет — const uint32 NumSamplers = Shader->ResourceCounts.NumSamplers;
5996 Если (NumSamplers)
5998   Объявляет — const int32 DescriptorTableBaseIndex = DescriptorCache.AllocateDeduplicated(Bindings.SamplerVersions, Bindings.LocalSamplers, NumSamplers, D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, WorkerIndex);
5999   Если (DescriptorTableBaseIndex < 0)
6001     Возвращает false
6004   Объявляет — const uint32 BindSlot = RootSignature->SamplerRDTBindSlot(SF_Compute);
6005   Вызывает check(BindSlot != 0xFF)
6007   Объявляет — const D3D12_GPU_DESCRIPTOR_HANDLE ResourceDescriptorTableBaseGPU = DescriptorCache.SamplerHeap.GetDescriptorGPU(DescriptorTableBaseIndex);
6008   Вызывает Binder.SetRootDescriptorTable(BindSlot, ResourceDescriptorTableBaseGPU)
6011 Перебор — for (FD3D12RayTracingScene* RayTracingScene : Bindings.ReferencedRayTracingScenes)
6013   Вызывает Binder.AddRayTracingSceneReference(RayTracingScene)
6016 Возвращает true
```

<a id="sym-1268463"></a>

## SetRayTracingShaderResources::FBindings::FBindings

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5606 · function

```
SetRayTracingShaderResources::FBindings::FBindings(ResourceBinderType & InBinder,uint32 InGPUIndex,const FD3D12ShaderData * ShaderData)
```

AST · строки 5606–5614

```
5607 Инициализирует — : Binder(InBinder) , GPUIndex(InGPUIndex) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , bBindlessResources(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources)) , bBindlessSamplers(EnumHasAnyFlags(ShaderData->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers))
5613 Пустое тело функции.
```

<a id="sym-1268464"></a>

## SetRayTracingShaderResources::FBindings::SetUAV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5647 · function

```
void SetRayTracingShaderResources::FBindings::SetUAV(FRHIUnorderedAccessView * RHIUAV,uint8 Index)
```

AST с фрагментами · строки 5647–5663

```
5649 Объявляет — FD3D12UnorderedAccessView* UAV = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(RHIUAV, GPUIndex);
5650 Вызывает check(UAV != nullptr)
5652 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5653   Если (!bBindlessResources)
5653     Операция — 
5656 Объявляет — FD3D12OfflineDescriptor Descriptor = UAV->GetOfflineCpuHandle();
5657 Записывает в LocalUAVs[Index] значение Descriptor
5658 Записывает в UAVVersions[Index] значение Descriptor.GetVersion()
5659 Обновляет BoundUAVMask операцией |= с 1ull << Index
5662 Вызывает Binder.AddReferencedShaderResource(UAV->GetShaderResource())
```

<a id="sym-1268465"></a>

## SetRayTracingShaderResources::FBindings::SetSRV

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5665 · function

```
void SetRayTracingShaderResources::FBindings::SetSRV(FRHIShaderResourceView * RHISRV,uint8 Index)
```

AST с фрагментами · строки 5665–5687

```
5667 Объявляет — FD3D12ShaderResourceView* SRV = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(RHISRV, GPUIndex);
5668 Вызывает check(SRV != nullptr)
5670 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5671   Если (!bBindlessResources)
5671     Операция — 
5674 Объявляет — FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle();
5675 Записывает в LocalSRVs[Index] значение Descriptor
5676 Записывает в SRVVersions[Index] значение Descriptor.GetVersion()
5677 Обновляет BoundSRVMask операцией |= с 1ull << Index
5680 Вызывает Binder.AddReferencedShaderResource(SRV->GetShaderResource())
5682 Объявляет — FD3D12RayTracingScene* ReferencedRayTracingScene = SRV->GetRayTracingScene();
5683 Если (ReferencedRayTracingScene)
5685   Вызывает ReferencedRayTracingScenes.Add(ReferencedRayTracingScene)
```

<a id="sym-1268466"></a>

## SetRayTracingShaderResources::FBindings::SetTexture

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5689 · function

```
void SetRayTracingShaderResources::FBindings::SetTexture(FRHITexture * RHITexture,uint8 Index)
```

AST с фрагментами · строки 5689–5709

```
5691 Объявляет — FD3D12ShaderResourceView* SRV = FD3D12CommandContext::RetrieveTexture(RHITexture, GPUIndex)->GetShaderResourceView();
5692 Если (!ensure(SRV))
5694   Записывает в SRV значение FD3D12CommandContext::RetrieveTexture(GBlackTexture->TextureRHI, GPUIndex)->GetShaderResourceView()
5696 Вызывает check(SRV != nullptr)
5698 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5699   Если (!bBindlessResources)
5699     Операция — 
5702 Объявляет — FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle();
5703 Записывает в LocalSRVs[Index] значение Descriptor
5704 Записывает в SRVVersions[Index] значение Descriptor.GetVersion()
5705 Обновляет BoundSRVMask операцией |= с 1ull << Index
5708 Вызывает Binder.AddReferencedTexture(RHITexture)
```

<a id="sym-1268467"></a>

## SetRayTracingShaderResources::FBindings::SetResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5711 · function

```
void SetRayTracingShaderResources::FBindings::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint8 Index)
```

AST с фрагментами · строки 5711–5750

```
5713 Объявляет — FD3D12ResourceCollection* D3D12ResourceCollection = FD3D12CommandContext::RetrieveObject<FD3D12ResourceCollection>(ResourceCollection, GPUIndex);
5714 Объявляет — FD3D12ShaderResourceView* SRV = D3D12ResourceCollection ? D3D12ResourceCollection->GetShaderResourceView() : nullptr;
5716 Вызывает check(SRV != nullptr)
5718 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5719   Если (!bBindlessResources)
5719     Операция — 
5722 Объявляет — FD3D12OfflineDescriptor Descriptor = SRV->GetOfflineCpuHandle();
5723 Записывает в LocalSRVs[Index] значение Descriptor
5724 Записывает в SRVVersions[Index] значение Descriptor.GetVersion()
5727 Обновляет BoundSRVMask операцией |= с 1ull << Index
5729 Вызывает Binder.AddReferencedShaderResource(SRV->GetShaderResource())
5732 Перебор — for (FD3D12ShaderResourceView* MemberSRV : D3D12ResourceCollection->AllSrvs)
5734   Вызывает Binder.AddReferencedShaderResource(MemberSRV->GetShaderResource())
5736   Если (FD3D12RayTracingScene* ReferencedRayTracingScene = MemberSRV->GetRayTracingScene())
5738     Вызывает ReferencedRayTracingScenes.Add(ReferencedRayTracingScene)
5743 Перебор — for (FD3D12RHITextureReference* TextureReference : D3D12ResourceCollection->AllTextureReferences)
5745   Если (TextureReference)
5747     Вызывает Binder.AddReferencedTexture(TextureReference)
```

<a id="sym-1268468"></a>

## SetRayTracingShaderResources::FBindings::SetSampler

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5752 · function

```
void SetRayTracingShaderResources::FBindings::SetSampler(FRHISamplerState * RHISampler,uint8 Index)
```

AST с фрагментами · строки 5752–5766

```
5754 Объявляет — FD3D12SamplerState* Sampler = FD3D12CommandContext::RetrieveObject<FD3D12SamplerState>(RHISampler, GPUIndex);
5755 Вызывает check(Sampler != nullptr)
5757 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
5758   Если (!bBindlessSamplers)
5758     Операция — 
5761 Объявляет — FD3D12OfflineDescriptor Descriptor = Sampler->OfflineDescriptor;
5762 Записывает в LocalSamplers[Index] значение Descriptor
5763 Записывает в SamplerVersions[Index] значение Descriptor.GetVersion()
5764 Обновляет BoundSamplerMask операцией |= с 1ull << Index
```

<a id="sym-1268469"></a>

## SetRayTracingShaderResources::__anon801d06550f02

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 5904 · function

```
SetRayTracingShaderResources::__anon801d06550f02(uint32 ExpectedCount, uint64 BoundMask)
```

Лямбда AST · строки 5904–5910

```
5903 Захват лямбды — []
5905 Если (ExpectedCount > 64)
5905   Возвращает false
5908 Объявляет — uint64 ExpectedMask = ExpectedCount == 64 ? ~0ull : ((1ull << ExpectedCount) - 1);
5909 Возвращает (ExpectedMask & BoundMask) == ExpectedMask
```

<a id="sym-1268470"></a>

## SetRayTracingShaderResources

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6020 · function

```
bool SetRayTracingShaderResources(const FD3D12RayTracingShader * Shader,const FD3D12RootSignature * RootSignature,const FRayTracingShaderBindings & ResourceBindings,ResourceBinderType & Binder)
```

AST · строки 6020–6050

```
6026 Операция — static_assert( sizeof(ResourceBindings.SRVs) / sizeof(*ResourceBindings.SRVs) == MAX_SRVS, "Ray Tracing Shader Bindings SRV array size must match D3D12 RHI Limit");
6029 Операция — static_assert( sizeof(ResourceBindings.UniformBuffers) / sizeof(*ResourceBindings.UniformBuffers) == MAX_CBS, "Ray Tracing Shader Bindings Uniform Buffer array size must match D3D12 RHI Limit");
6032 Операция — static_assert( sizeof(ResourceBindings.Samplers) / sizeof(*ResourceBindings.Samplers) == MAX_SAMPLERS, "Ray Tracing Shader Bindings Sampler array size must match D3D12 RHI Limit");
6035 Операция — static_assert( sizeof(ResourceBindings.UAVs) / sizeof(*ResourceBindings.UAVs) == MAX_UAVS, "Ray Tracing Shader Bindings UAV array size must match D3D12 RHI Limit");
6039 Возвращает SetRayTracingShaderResources( Shader, RootSignature, ResourceBindings.BindlessParameters.Num(), ResourceBindings.BindlessParameters.GetData(), UE_ARRAY_COUNT(ResourceBindings.Textures), ResourceBindings.Textures, UE_ARRAY_COUNT(ResourceBindings.SRVs), ResourceBindings.SRVs, UE_ARRAY_COUNT(ResourceBindings.UniformBuffers), ResourceBindings.UniformBuffers, UE_ARRAY_COUNT(ResourceBindings.Samplers), ResourceBindings.Samplers, UE_ARRAY_COUNT(ResourceBindings.UAVs), ResourceBindings.UAVs, 0, nullptr, // loose parameters Binder)
```

<a id="sym-1268471"></a>

## DispatchRays

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6052 · function

```
void DispatchRays(FD3D12CommandContext & CommandContext,const FRayTracingShaderBindings & GlobalBindings,const FD3D12RayTracingPipelineState * Pipeline,uint32 RayGenShaderIndex,FD3D12RayTracingShaderBindingTableInternal * OptShaderTable,const D3D12_DISPATCH_RAYS_DESC & DispatchDesc,ED3D12QueueType QueueType,FD3D12Resource * RayGenUploadResource=nullptr,FD3D12Buffer * ArgumentBuffer=nullptr,uint32 ArgumentOffset=0)
```

AST · строки 6052–6272

```
6062 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12DispatchRays)
6066 Объявляет — FD3D12Device* Device = CommandContext.GetParentDevice();
6067 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
6069 Объявляет — FD3D12Buffer* DispatchRaysDescBuffer = nullptr;
6071 Если (ArgumentBuffer)
6076   Записывает в DispatchRaysDescBuffer значение Device->GetRayTracingDispatchRaysDescBuffer(QueueType)
6077   Объявляет — FD3D12Resource* DispatchRaysDescBufferResource = DispatchRaysDescBuffer->GetResource();
6079   Вызывает CommandContext.AddBarrier( DispatchRaysDescBufferResource, ED3D12Access::IndirectArgs, ED3D12Access::CopyDest, 0)
6085   Вызывает CommandContext.AddBarrier( ArgumentBuffer->GetResource(), ED3D12Access::SRVGraphicsNonPixel | ED3D12Access::IndirectArgs, ED3D12Access::CopySrc, 0)
6091   Вызывает CommandContext.FlushResourceBarriers()
6094   Объявляет — uint32 DispatchRayDescSize = sizeof(D3D12_DISPATCH_RAYS_DESC);
6095   Объявляет — uint32 SBTPartSize = offsetof(D3D12_DISPATCH_RAYS_DESC, Width);
6096   Объявляет — uint32 IndirectDimensionSize = DispatchRayDescSize - SBTPartSize;
6097   Операция — static_assert((sizeof(D3D12_DISPATCH_RAYS_DESC) - offsetof(D3D12_DISPATCH_RAYS_DESC, Width)) == sizeof(uint32) * 4, "Assume 4 uints at the end of the struct to store the dimension + alignment overhead");
6099   Объявляет — uint32 BaseRayDescBufferOffset = DispatchRaysDescBuffer->ResourceLocation.GetOffsetFromBaseOfResource();
6102   Объявляет — FD3D12ResourceLocation UploadResourceLocation(Device);
6103   Объявляет — void* Data = Device->GetDefaultFastAllocator().Allocate(DispatchRayDescSize, 256, &UploadResourceLocation);
6104   Вызывает FMemory::Memcpy(Data, &DispatchDesc, SBTPartSize)
6106   Вызывает CommandContext.UpdateResidency(DispatchRaysDescBufferResource)
6107   Вызывает CommandContext.UpdateResidency(UploadResourceLocation.GetResource())
6108   Вызывает CommandContext.UpdateResidency(ArgumentBuffer->GetResource())
6111   Вызывает CommandContext.CopyBufferRegionChecked( DispatchRaysDescBufferResource->GetResource(), DispatchRaysDescBufferResource->GetName(), BaseRayDescBufferOffset, UploadResourceLocation.GetResource()->GetResource(), UploadResourceLocation.GetResource()->GetName(), UploadResourceLocation.GetOffsetFromBaseOfResource(), SBTPartSize )
6120   Вызывает CommandContext.CopyBufferRegionChecked( DispatchRaysDescBufferResource->GetResource(), DispatchRaysDescBufferResource->GetName(), BaseRayDescBufferOffset + SBTPartSize, ArgumentBuffer->GetResource()->GetResource(), ArgumentBuffer->GetResource()->GetName(), ArgumentBuffer->ResourceLocation.GetOffsetFromBaseOfResource() + ArgumentOffset, IndirectDimensionSize )
6128   Вызывает CommandContext.AddBarrier( DispatchRaysDescBufferResource, ED3D12Access::CopyDest, ED3D12Access::IndirectArgs, 0)
6134   Вызывает CommandContext.AddBarrier( ArgumentBuffer->GetResource(), ED3D12Access::CopySrc, ED3D12Access::SRVGraphicsNonPixel | ED3D12Access::IndirectArgs, 0)
6140   Вызывает CommandContext.FlushResourceBarriers()
6146 Вызывает CommandContext.StateCache.TransitionComputeState(ED3D12PipelineType::RayTracing)
6148 Вызывает CommandContext.GraphicsCommandList()
6150 Объявляет — FD3D12RayTracingShader* RayGenShader = Pipeline->RayGenShaders.Shaders[RayGenShaderIndex];
6152 Объявляет — const FRHIShaderBindingLayout& ShaderBindingLayout = CommandContext.GetShaderBindingLayout();
6153 Вызывает check(RayGenShader->ShaderBindingLayoutHash == ShaderBindingLayout.GetHash())
6155 Объявляет — const TArray<FRHIUniformBuffer*>& StaticUniformBuffers = CommandContext.GetStaticUniformBuffers();
6157 Объявляет — const FD3D12RootSignature* GlobalRTRootSignature = Adapter->GetGlobalRayTracingRootSignature(ShaderBindingLayout);
6159 Объявляет — bool bResourcesBound = false;
6160 Если (OptShaderTable && OptShaderTable->DescriptorCache)
6162   Объявляет — FD3D12ExplicitDescriptorCache* DescriptorCache = OptShaderTable->DescriptorCache;
6163   Вызывает check(DescriptorCache != nullptr)
6165   Объявляет — UE::TScopeLock Lock(OptShaderTable->DispatchMutex);
6166   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetRayTracingShaderResources)
6168   Вызывает CommandContext.SetExplicitDescriptorCache(*DescriptorCache)
6169   Вызывает CommandContext.GraphicsCommandList()->SetComputeRootSignature(Pipeline->GlobalRootSignature)
6171   Объявляет — FD3D12RayTracingGlobalResourceBinder ResourceBinder(CommandContext, *DescriptorCache);
6172   Записывает в bResourcesBound значение SetRayTracingShaderResources(RayGenShader, GlobalRTRootSignature, GlobalBindings, ResourceBinder)
6174   Вызывает OptShaderTable->UpdateResidency(CommandContext)
6176 Иначе
6178   Объявляет — FD3D12ExplicitDescriptorCache TransientDescriptorCache(CommandContext.GetParentDevice(), FD3D12RayTracingShaderBindingTableInternal::MaxBindingWorkers);
6179   Вызывает TransientDescriptorCache.Init(0, MAX_SRVS + MAX_UAVS, MAX_SAMPLERS, ERHIBindlessConfiguration::RayTracing)
6181   Вызывает CommandContext.SetExplicitDescriptorCache(TransientDescriptorCache)
6182   Вызывает CommandContext.GraphicsCommandList()->SetComputeRootSignature(Pipeline->GlobalRootSignature)
6184   Объявляет — FD3D12RayTracingGlobalResourceBinder ResourceBinder(CommandContext, TransientDescriptorCache);
6185   Записывает в bResourcesBound значение SetRayTracingShaderResources(RayGenShader, GlobalRTRootSignature, GlobalBindings, ResourceBinder)
6187   Если (OptShaderTable)
6189     Вызывает OptShaderTable->UpdateResidency(CommandContext)
6194 Вызывает CommandContext.BindDiagnosticBuffer(GlobalRTRootSignature, ED3D12PipelineType::Compute)
6196 Объявляет — int8 StaticShaderBindingSlot = GlobalRTRootSignature->GetStaticShaderBindingSlot();
6197 Если (StaticShaderBindingSlot >= 0)
6199   Цикл — for (uint32 Index = 0; Index < ShaderBindingLayout.GetNumUniformBufferEntries(); ++Index)
6201     Объявляет — const FRHIUniformBufferShaderBindingLayout& LayoutEntry = ShaderBindingLayout.GetUniformBufferEntry(Index);
6202     Объявляет — const uint32 RootParameterSlotIndex = uint32(StaticShaderBindingSlot) + LayoutEntry.CBVResourceIndex;
6204     Объявляет — FRHIUniformBuffer* UniformBuffer = StaticUniformBuffers[Index];
6205     Вызывает checkf(UniformBuffer, TEXT("Static uniform buffer at index %d is referenced in the shader binding layout but not provided in the last RHISetStaticUniformBuffers() command"), Index)
6207     Объявляет — FD3D12UniformBuffer* D3D12UniformBuffer = FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(UniformBuffer, Device->GetGPUIndex());
6208     Если (D3D12UniformBuffer->ResourceLocation.GetGPUVirtualAddress())
6210       Объявляет — const FD3D12ResourceLocation& ResourceLocation = D3D12UniformBuffer->ResourceLocation;
6211       Вызывает CommandContext.GraphicsCommandList()->SetComputeRootConstantBufferView(RootParameterSlotIndex, ResourceLocation.GetGPUVirtualAddress())
6213       Вызывает CommandContext.UpdateResidency(ResourceLocation.GetResource())
6218 Если (bResourcesBound)
6221   Если (RayGenUploadResource)
6223     Вызывает CommandContext.UpdateResidency(RayGenUploadResource)
6226   Вызывает CommandContext.FlushResourceBarriers()
6228   Объявляет — ID3D12StateObject* RayTracingStateObject = nullptr;
6231   Если (GRayTracingAllowSpecializedStateObjects && !Pipeline->SpecializedStateObjects.IsEmpty() && !Pipeline->SpecializationIndices.IsEmpty())
6235     Объявляет — int32 SpecializationIndex = Pipeline->SpecializationIndices[RayGenShaderIndex];
6236     Если (SpecializationIndex != INDEX_NONE)
6238       Записывает в RayTracingStateObject значение Pipeline->SpecializedStateObjects[SpecializationIndex]
6243   Если (!RayTracingStateObject)
6245     Записывает в RayTracingStateObject значение Pipeline->StateObject.GetReference()
6248   Вызывает Pipeline->FrameCounter.Set(CommandContext.GetFrameFenceCounter())
6250   Вызывает CommandContext.RayTracingCommandList()->SetPipelineState1(RayTracingStateObject)
6252   Если (DispatchRaysDescBuffer)
6254     Объявляет — ID3D12CommandSignature* CommandSignature = Adapter->GetDispatchRaysIndirectCommandSignature();
6255     Вызывает CommandContext.RayTracingCommandList()->ExecuteIndirect( CommandSignature, 1, DispatchRaysDescBuffer->ResourceLocation.GetResource()->GetResource(), DispatchRaysDescBuffer->ResourceLocation.GetOffsetFromBaseOfResource(), nullptr, 0 )
6264   Иначе
6266     Вызывает CommandContext.RayTracingCommandList()->DispatchRays(&DispatchDesc)
6271 Вызывает CommandContext.UnsetExplicitDescriptorCache()
```

<a id="sym-1268472"></a>

## FD3D12CommandContext::RHIRayTraceDispatch

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6274 · function

```
void FD3D12CommandContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * RayGenShaderRHI,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST с фрагментами · строки 6274–6302

```
6278 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIRayTraceDispatch)
6280 Объявляет — const FD3D12RayTracingPipelineState* Pipeline = FD3D12DynamicRHI::ResourceCast(InRayTracingPipelineState);
6281 Объявляет — FD3D12RayTracingShaderBindingTable* SBT = FD3D12DynamicRHI::ResourceCast(InSBT);
6283 Объявляет — FD3D12RayTracingShaderBindingTableInternal* ShaderTableForDevice = SBT->GetTableForDevice(GetParentDevice());
6284 Вызывает checkf(!ShaderTableForDevice->bIsDirty, TEXT("The shader table contains pending modifications. CommitRayTracingBindings must be called after SetRayTracingBindings"))
6286 Объявляет — FD3D12RayTracingShader* RayGenShader = FD3D12DynamicRHI::ResourceCast(RayGenShaderRHI);
6287 Объявляет — const int32 RayGenShaderIndex = Pipeline->RayGenShaders.Find(RayGenShader->GetHash());
6288 Вызывает checkf(RayGenShaderIndex != INDEX_NONE, TEXT("RayGen shader '%s' is not present in the given ray tracing pipeline. ") TEXT("All RayGen shaders must be declared when creating RTPSO."), *(RayGenShader->EntryPoint))
6293 Объявляет — const FD3D12ShaderIdentifier& RayGenShaderIdentifier = Pipeline->RayGenShaders.Identifiers[RayGenShaderIndex];
6294 Объявляет — FD3D12Resource* RayGenUploadResource = nullptr;
6295 Объявляет — D3D12_DISPATCH_RAYS_DESC DispatchDesc = ShaderTableForDevice->GetDispatchRaysDesc(GetParentDevice(), RayGenShaderIdentifier, RayGenUploadResource);
6297 Записывает в DispatchDesc.Width значение Width
6298 Записывает в DispatchDesc.Height значение Height
6299 Записывает в DispatchDesc.Depth значение 1
6301 Вызывает DispatchRays(*this, GlobalResourceBindings, Pipeline, RayGenShaderIndex, ShaderTableForDevice, DispatchDesc, QueueType, RayGenUploadResource)
```

<a id="sym-1268473"></a>

## FD3D12CommandContext::RHIRayTraceDispatchIndirect

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6304 · function

```
void FD3D12CommandContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * RayGenShaderRHI,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 6304–6325

```
6308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIRayTraceDispatchIndirect)
6309 Вызывает checkf(GRHISupportsRayTracingDispatchIndirect, TEXT("RHIRayTraceDispatchIndirect may not be used because DXR 1.1 is not supported on this machine."))
6311 Объявляет — const FD3D12RayTracingPipelineState* Pipeline = FD3D12DynamicRHI::ResourceCast(InRayTracingPipelineState);
6312 Объявляет — FD3D12RayTracingShaderBindingTable* SBT = FD3D12DynamicRHI::ResourceCast(InSBT);
6314 Объявляет — FD3D12RayTracingShaderBindingTableInternal* ShaderTableForDevice = SBT->GetTableForDevice(GetParentDevice());
6315 Вызывает checkf(!ShaderTableForDevice->bIsDirty, TEXT("The shader table contains pending modifications. CommitRayTracingBindings must be called after SetRayTracingBindings"))
6317 Объявляет — FD3D12RayTracingShader* RayGenShader = FD3D12DynamicRHI::ResourceCast(RayGenShaderRHI);
6318 Объявляет — const int32 RayGenShaderIndex = Pipeline->RayGenShaders.Find(RayGenShader->GetHash());
6319 Вызывает checkf(RayGenShaderIndex != INDEX_NONE, TEXT("RayGen shader is not present in the given ray tracing pipeline. All RayGen shaders must be declared when creating RTPSO."))
6321 Объявляет — const FD3D12ShaderIdentifier& RayGenShaderIdentifier = Pipeline->RayGenShaders.Identifiers[RayGenShaderIndex];
6322 Объявляет — FD3D12Resource* RayGenUploadResource = nullptr;
6323 Объявляет — D3D12_DISPATCH_RAYS_DESC DispatchDesc = ShaderTableForDevice->GetDispatchRaysDesc(GetParentDevice(), RayGenShaderIdentifier, RayGenUploadResource);
6324 Вызывает DispatchRays(*this, GlobalResourceBindings, Pipeline, RayGenShaderIndex, ShaderTableForDevice, DispatchDesc, QueueType, RayGenUploadResource, RetrieveObject<FD3D12Buffer>(ArgumentBuffer), ArgumentOffset)
```

<a id="sym-1268474"></a>

## SetRayTracingHitGroup

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6327 · function

```
void SetRayTracingHitGroup(FD3D12Device * Device,FD3D12RayTracingShaderBindingTableInternal * ShaderTable,uint32 RecordIndex,FD3D12RayTracingPipelineState * Pipeline,uint32 HitGroupIndex,const FD3D12RayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData,ERayTracingLocalShaderBindingType BindingType,uint32 WorkerIndex)
```

AST · строки 6327–6439

```
6338 Объявляет — const uint32 GPUIndex = Device->GetGPUIndex();
6341 Если (ShaderTable->HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Disallow)
6343   Вызывает check(RecordIndex == 0 && Pipeline)
6344   Если (Pipeline)
6346     Вызывает ShaderTable->SetHitGroupIdentifier(RecordIndex, Pipeline->HitGroupShaders.Identifiers[HitGroupIndex])
6348   Завершает вызов без значения
6351 Вызывает checkf(RecordIndex < ShaderTable->NumHitRecords, TEXT("Hit group record index is invalid. Make sure that NumGeometrySegments and NumShaderSlotsPerGeometrySegment is correct in FRayTracingShaderBindingTableInitializer."))
6353 Ветка препроцессора — #if DO_CHECK
6354   Если (Geometry != nullptr)
6356     Объявляет — const uint32 NumGeometrySegments = Geometry->GetNumSegments();
6357     Вызывает checkf(GeometrySegmentIndex < NumGeometrySegments, TEXT("Segment %d is out of range for ray tracing geometry '%s' that contains %d segments"), GeometrySegmentIndex, Geometry->DebugName.IsNone() ? TEXT("UNKNOWN") : *Geometry->DebugName.ToString(), NumGeometrySegments)
6361     Если (ShaderTable->Lifetime == ERayTracingShaderBindingTableLifetime::Persistent && BindingType == ERayTracingLocalShaderBindingType::Persistent)
6363       Цикл — for (uint32 UBIndex = 0; UBIndex < NumUniformBuffers; ++UBIndex)
6365         Объявляет — FRHIUniformBuffer* Resource = UniformBuffers[UBIndex];
6366         Если (Resource)
6368           Объявляет — FD3D12UniformBuffer* UB = FD3D12CommandContext::RetrieveObject<FD3D12UniformBuffer>(Resource, 0);
6369           Вызывает checkf(UB->UniformBufferUsage == UniformBuffer_MultiFrame, TEXT("Trying to bind non multiframe uniform buffer to persistent SBT: %s"), *Resource->GetLayout().GetDebugName())
6376 Вызывает ShaderTable->SetHitGroupGeometrySystemParameters(WorkerIndex, BindingType, RecordIndex, Geometry, GeometrySegmentIndex, UserData)
6378 Если (EnumHasAnyFlags(ShaderTable->ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO) && Pipeline)
6380   Объявляет — const FD3D12RayTracingShader* Shader = Pipeline->HitGroupShaders.Shaders[HitGroupIndex];
6382   Объявляет — FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey CacheKey;
6385   Объявляет — const bool bCanUseRecordCache = GRayTracingCacheShaderRecords && LooseParameterDataSize == 0 // loose parameters end up in unique constant buffers, so SBT records can't be shared && NumUniformBuffers > 0 // there is no benefit from cache if no resources are being bound && NumUniformBuffers <= CacheKey.MaxUniformBuffers && (BindingType == ERayTracingLocalShaderBindingType::Transient || ShaderTable->Lifetime == ERayTracingShaderBindingTableLifetime::Transient);
6391   Объявляет — ERayTracingLocalShaderBindingType RTPSOBindingType = BindingType;
6392   Если (bCanUseRecordCache)
6394     Записывает в CacheKey значение FD3D12RayTracingShaderBindingTableInternal::FShaderRecordCacheKey(NumUniformBuffers, UniformBuffers, HitGroupIndex)
6396     Объявляет — uint32* ExistingRecordIndex = ShaderTable->WorkerData[WorkerIndex].ShaderRecordCache.Find(CacheKey);
6397     Если (ExistingRecordIndex)
6400       Объявляет — const uint32 OffsetFromRootSignatureStart = sizeof(FD3D12HitGroupSystemParameters);
6401       Вызывает ShaderTable->SetHitGroupIdentifier(RecordIndex, Pipeline->HitGroupShaders.Identifiers[HitGroupIndex])
6402       Вызывает ShaderTable->CopyHitGroupParameters(RecordIndex, *ExistingRecordIndex, OffsetFromRootSignatureStart)
6404       Ветка препроцессора — #if DO_CHECK
6406         Записывает в RTPSOBindingType значение ERayTracingLocalShaderBindingType::Validation
6407         Ветка препроцессора — #else
6408           Завершает вызов без значения
6413   Объявляет — FD3D12RayTracingLocalResourceBinder ResourceBinder(*Device, *ShaderTable, *(Shader->LocalRootSignature), RTPSOBindingType, RecordIndex, WorkerIndex, ERayTracingBindingType::HitGroup);
6414   Объявляет — const bool bResourcesBound = SetRayTracingShaderResources(Shader, Shader->LocalRootSignature, 0, nullptr, // BindlessParameters 0, nullptr, // Textures 0, nullptr, // SRVs NumUniformBuffers, UniformBuffers, 0, nullptr, // Samplers 0, nullptr, // UAVs LooseParameterDataSize, LooseParameterData, ResourceBinder);
6424   Если (bCanUseRecordCache && bResourcesBound)
6426     Вызывает ShaderTable->WorkerData[WorkerIndex].ShaderRecordCache.FindOrAdd(CacheKey, RecordIndex)
6429   Объявляет — FD3D12ShaderIdentifier ShaderIdentifier = bResourcesBound ? Pipeline->HitGroupShaders.Identifiers[HitGroupIndex] : FD3D12ShaderIdentifier::Null;
6430   Если (RTPSOBindingType != ERayTracingLocalShaderBindingType::Validation)
6432     Вызывает ShaderTable->SetHitGroupIdentifier(RecordIndex, ShaderIdentifier)
6434   Иначе
6436     Вызывает ShaderTable->CompareHitGroupIdentifier(RecordIndex, ShaderIdentifier)
```

<a id="sym-1268475"></a>

## SetRayTracingCallableShader

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6441 · function

```
void SetRayTracingCallableShader(FD3D12Device * Device,FD3D12RayTracingShaderBindingTableInternal * ShaderTable,uint32 RecordIndex,FD3D12RayTracingPipelineState * Pipeline,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData,uint32 WorkerIndex)
```

AST · строки 6441–6479

```
6450 Вызывает checkf(RecordIndex < ShaderTable->NumCallableRecords, TEXT("Callable shader record index is invalid. Make sure that NumCallableShaderSlots is correct in FRayTracingShaderBindingTableInitializer."))
6452 Объявляет — const uint32 UserDataOffset = offsetof(FD3D12HitGroupSystemParameters, RootConstants) + offsetof(FHitGroupSystemRootConstants, UserData);
6453 Вызывает ShaderTable->SetCallableShaderParameters(RecordIndex, UserDataOffset, UserData)
6455 Объявляет — const FD3D12ShaderIdentifier* ShaderIdentifier = &FD3D12ShaderIdentifier::Null;
6457 Если (ShaderIndexInPipeline != INDEX_NONE)
6459   Объявляет — const FD3D12RayTracingShader* Shader = Pipeline->CallableShaders.Shaders[ShaderIndexInPipeline];
6461   Объявляет — FD3D12RayTracingLocalResourceBinder ResourceBinder(*Device, *ShaderTable, *(Shader->LocalRootSignature), ERayTracingLocalShaderBindingType::Transient, RecordIndex, WorkerIndex, ERayTracingBindingType::CallableShader);
6462   Объявляет — const bool bResourcesBound = SetRayTracingShaderResources(Shader, Shader->LocalRootSignature, 0, nullptr, // BindlessParameters 0, nullptr, // Textures 0, nullptr, // SRVs NumUniformBuffers, UniformBuffers, 0, nullptr, // Samplers 0, nullptr, // UAVs LooseParameterDataSize, LooseParameterData, // Loose parameters ResourceBinder);
6472   Если (bResourcesBound)
6474     Записывает в ShaderIdentifier значение &Pipeline->CallableShaders.Identifiers[ShaderIndexInPipeline]
6478 Вызывает ShaderTable->SetCallableIdentifier(RecordIndex, *ShaderIdentifier)
```

<a id="sym-1268476"></a>

## SetRayTracingMissShader

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6481 · function

```
void SetRayTracingMissShader(FD3D12Device * Device,FD3D12RayTracingShaderBindingTableInternal * ShaderTable,uint32 RecordIndex,FD3D12RayTracingPipelineState * Pipeline,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData,uint32 WorkerIndex)
```

AST · строки 6481–6512

```
6490 Вызывает checkf(RecordIndex < ShaderTable->NumMissRecords, TEXT("Miss shader record index is invalid. Make sure that NumMissShaderSlots is correct in FRayTracingShaderBindingTableInitializer."))
6492 Объявляет — const uint32 UserDataOffset = offsetof(FD3D12HitGroupSystemParameters, RootConstants) + offsetof(FHitGroupSystemRootConstants, UserData);
6493 Вызывает ShaderTable->SetMissShaderParameters(RecordIndex, UserDataOffset, UserData)
6495 Объявляет — const FD3D12RayTracingShader* Shader = Pipeline->MissShaders.Shaders[ShaderIndexInPipeline];
6497 Объявляет — FD3D12RayTracingLocalResourceBinder ResourceBinder(*Device, *ShaderTable, *(Shader->LocalRootSignature), ERayTracingLocalShaderBindingType::Transient, RecordIndex, WorkerIndex, ERayTracingBindingType::MissShader);
6498 Объявляет — const bool bResourcesBound = SetRayTracingShaderResources(Shader, Shader->LocalRootSignature, 0, nullptr, // BindlessParameters 0, nullptr, // Textures 0, nullptr, // SRVs NumUniformBuffers, UniformBuffers, 0, nullptr, // Samplers 0, nullptr, // UAVs LooseParameterDataSize, LooseParameterData, // Loose parameters ResourceBinder);
6508 Вызывает ShaderTable->SetMissIdentifier(RecordIndex, bResourcesBound ? Pipeline->MissShaders.Identifiers[ShaderIndexInPipeline] : FD3D12ShaderIdentifier::Null)
```

<a id="sym-1268477"></a>

## FD3D12CommandContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6514 · function

```
void FD3D12CommandContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIRayTracingPipelineState * InPipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 6514–6619

```
6519 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHISetBindingsOnShaderBindingTable)
6520 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12SetBindingsOnShaderBindingTable)
6522 Объявляет — FD3D12RayTracingShaderBindingTable* SBT = FD3D12DynamicRHI::ResourceCast(InSBT);
6523 Объявляет — FD3D12RayTracingPipelineState* Pipeline = FD3D12DynamicRHI::ResourceCast(InPipeline);
6527 Вызывает check(Pipeline == nullptr || Pipeline->MaxLocalRootSignatureSize <= SBT->GetInitializer().LocalBindingDataSize)
6529 Объявляет — FD3D12RayTracingShaderBindingTableInternal* ShaderTableForDevice = SBT->GetTableForDevice(GetParentDevice());
6531 Объявляет — FGraphEventArray TaskList;
6533 Объявляет — const uint32 NumWorkerThreads = FMath::Max<uint32>(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
6534 Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, FD3D12RayTracingShaderBindingTableInternal::MaxBindingWorkers) : 1;
6538 Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
6543 Объявляет — TArray<FTaskContext, TInlineAllocator<FD3D12RayTracingShaderBindingTableInternal::MaxBindingWorkers>> TaskContexts;
6544 Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
6546   Вызывает TaskContexts.Add(FTaskContext{WorkerIndex})
6549 Объявляет — auto BindingTask = [Bindings, Device = Device, ShaderTableForDevice, Pipeline, BindingType](const FTaskContext& Context, int32 CurrentIndex) { const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex]; if (BindingType == ERayTracingBindingType::HitGroup) { if (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear) { //UE_LOGF(LogD3D12RHI, Log, "Set hit record data for RecordIndex %d on SBT %#016llx with mode: %d", Binding.RecordIndex, ShaderTableForDevice, Binding.BindingType); const FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(Binding.Geometry); SetRayTracingHitGroup(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Geometry, Binding.SegmentIndex, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Binding.BindingType, Context.WorkerIndex); } else { //UE_LOGF(LogD3D12RHI, Log, "Clear hit record data for RecordIndex %d on SBT %#016llx", Binding.RecordIndex, ShaderTableForDevice); ShaderTableForDevice->ClearHitRecordData(Context.WorkerIndex, Binding.RecordIndex); } } else if (BindingType == ERayTracingBindingType::CallableShader) { check(Binding.BindingType == ERayTracingLocalShaderBindingType::Transient); SetRayTracingCallableShader(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex); } else if (BindingType == ERayTracingBindingType::MissShader) { check(Binding.BindingType == ERayTracingLocalShaderBindingType::Transient); SetRayTracingMissShader(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex); } else { checkNoEntry(); } };
6614 Объявляет — const int32 ItemsPerTask = 1024;
6616 Вызывает ParallelForWithExistingTaskContext(TEXT("RHISetBindingsOnShaderBindingTable_ParallelFor"), MakeArrayView(TaskContexts), NumBindings, ItemsPerTask, BindingTask)
6618 Записывает в ShaderTableForDevice->bIsDirty значение true
```

<a id="sym-1268478"></a>

## FD3D12CommandContext::RHISetBindingsOnShaderBindingTable::__anon801d06551002

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6550 · function

```
FD3D12CommandContext::RHISetBindingsOnShaderBindingTable::__anon801d06551002(const FTaskContext& Context, int32 CurrentIndex)
```

Лямбда AST · строки 6550–6609

```
6549 Захват лямбды — [Bindings, Device = Device, ShaderTableForDevice, Pipeline, BindingType]
6551 Объявляет — const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex];
6553 Если (BindingType == ERayTracingBindingType::HitGroup)
6555   Если (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear)
6559     Объявляет — const FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(Binding.Geometry);
6560     Вызывает SetRayTracingHitGroup(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Geometry, Binding.SegmentIndex, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Binding.BindingType, Context.WorkerIndex)
6572   Иначе
6576     Вызывает ShaderTableForDevice->ClearHitRecordData(Context.WorkerIndex, Binding.RecordIndex)
6579 Иначе
6579   Если (BindingType == ERayTracingBindingType::CallableShader)
6581     Вызывает check(Binding.BindingType == ERayTracingLocalShaderBindingType::Transient)
6582     Вызывает SetRayTracingCallableShader(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex)
6592   Иначе
6592     Если (BindingType == ERayTracingBindingType::MissShader)
6594       Вызывает check(Binding.BindingType == ERayTracingLocalShaderBindingType::Transient)
6595       Вызывает SetRayTracingMissShader(Device, ShaderTableForDevice, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex)
6605     Иначе
6607       Вызывает checkNoEntry()
```

<a id="sym-1268479"></a>

## TranslateClusterOperationFlags

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6628 · function

```
NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAGS TranslateClusterOperationFlags(const ERayTracingClusterOperationFlags & Flags)
```

AST · строки 6628–6656

```
6630 Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAGS Result = NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAG_NONE;
6632 Объявляет — const bool bFastTrace = EnumHasAnyFlags(Flags, ERayTracingClusterOperationFlags::FAST_TRACE);
6633 Объявляет — const bool bFastBuild = EnumHasAnyFlags(Flags, ERayTracingClusterOperationFlags::FAST_BUILD);
6635 Если (bFastTrace)
6637   Обновляет Result операцией |= с NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAG_FAST_TRACE
6640 Если (!bFastTrace && bFastBuild)
6642   Обновляет Result операцией |= с NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAG_FAST_BUILD
6645 Если (EnumHasAnyFlags(Flags, ERayTracingClusterOperationFlags::ALLOW_OMM))
6647   Обновляет Result операцией |= с NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAG_ALLOW_OMM
6650 Если (EnumHasAnyFlags(Flags, ERayTracingClusterOperationFlags::NO_OVERLAP))
6652   Обновляет Result операцией |= с NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_FLAG_NO_OVERLAP
6655 Возвращает Result
```

<a id="sym-1268480"></a>

## TranslateClusterOperationMode

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6658 · function

```
NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE TranslateClusterOperationMode(const ERayTracingClusterOperationMode & Mode)
```

AST · строки 6658–6682

```
6660 Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE Result = NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE_IMPLICIT_DESTINATIONS;
6662 Выбор ветви — switch (Mode)
6664   Ветка ERayTracingClusterOperationMode::IMPLICIT_DESTINATIONS
6665     Записывает в Result значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE_IMPLICIT_DESTINATIONS
6666     Выходит из ближайшего цикла или switch — break;
6668   Ветка ERayTracingClusterOperationMode::EXPLICIT_DESTINATIONS
6669     Записывает в Result значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE_EXPLICIT_DESTINATIONS
6670     Выходит из ближайшего цикла или switch — break;
6672   Ветка ERayTracingClusterOperationMode::GET_SIZES
6673     Записывает в Result значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MODE_GET_SIZES
6674     Выходит из ближайшего цикла или switch — break;
6676   Ветка default
6677     Вызывает checkNoEntry()
6678     Выходит из ближайшего цикла или switch — break;
6681 Возвращает Result
```

<a id="sym-1268481"></a>

## TranslateCLASBuildOperationVertexFormat

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6684 · function

```
DXGI_FORMAT TranslateCLASBuildOperationVertexFormat(const FRayTracingClusterOperationCLASInitializer & Initializer)
```

AST · строки 6684–6698

```
6686 Объявляет — DXGI_FORMAT Format = DXGI_FORMAT_UNKNOWN;
6687 Выбор ветви — switch (Initializer.VertexFormat)
6689   Ветка VET_Float3
6690     Записывает в Format значение DXGI_FORMAT_R32G32B32_FLOAT
6691     Выходит из ближайшего цикла или switch — break;
6692   Ветка default
6693     Вызывает checkNoEntry()
6694     Выходит из ближайшего цикла или switch — break;
6696 Вызывает check(Format != DXGI_FORMAT_UNKNOWN)
6697 Возвращает Format
```

<a id="sym-1268482"></a>

## TranslateClusterTriangleDesc

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6700 · function

```
NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUT_TRIANGLES_DESC TranslateClusterTriangleDesc(const FRayTracingClusterOperationCLASInitializer & Initializer)
```

AST · строки 6700–6712

```
6702 Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUT_TRIANGLES_DESC TriangleDesc = {};
6703 Записывает в TriangleDesc.vertexFormat значение TranslateCLASBuildOperationVertexFormat(Initializer)
6704 Записывает в TriangleDesc.maxGeometryIndexValue значение Initializer.MaxGeometryIndex
6705 Записывает в TriangleDesc.maxUniqueGeometryCountPerArg значение Initializer.MaxUniqueGeometryCount
6706 Записывает в TriangleDesc.maxTriangleCountPerArg значение Initializer.MaxTriangleCount
6707 Записывает в TriangleDesc.maxVertexCountPerArg значение Initializer.MaxVertexCount
6708 Записывает в TriangleDesc.maxTotalTriangleCount значение Initializer.MaxTotalTriangleCount
6709 Записывает в TriangleDesc.maxTotalVertexCount значение Initializer.MaxTotalVertexCount
6710 Записывает в TriangleDesc.minPositionTruncateBitCount значение Initializer.MinPositionTruncateBitCount
6711 Возвращает TriangleDesc
```

<a id="sym-1268483"></a>

## TranslateMoveOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6716 · function

```
uint32 TranslateMoveOperation(const FRayTracingClusterOperationMoveInitializer & Initializer,NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS & Inputs)
```

AST · строки 6716–6738

```
6718 Записывает в Inputs.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_TYPE_MOVE_CLUSTER_OBJECT
6719 Записывает в Inputs.movesDesc.maxBytesMoved значение Initializer.MaxBytes
6721 Выбор ветви — switch (Initializer.Type)
6723   Ветка ERayTracingClusterOperationMoveType::BOTTOM_LEVEL
6724     Записывает в Inputs.movesDesc.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MOVE_TYPE_BOTTOM_LEVEL_ACCELERATION_STRUCTURE
6725     Выходит из ближайшего цикла или switch — break;
6726   Ветка ERayTracingClusterOperationMoveType::CLUSTER_LEVEL
6727     Записывает в Inputs.movesDesc.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MOVE_TYPE_CLUSTER_LEVEL_ACCELERATION_STRUCTURE
6728     Выходит из ближайшего цикла или switch — break;
6729   Ветка ERayTracingClusterOperationMoveType::TEMPLATE
6730     Записывает в Inputs.movesDesc.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_MOVE_TYPE_TEMPLATE
6731     Выходит из ближайшего цикла или switch — break;
6732   Ветка default
6733     Вызывает checkNoEntry()
6736 Вызывает check(sizeof(RAYTRACING_CLUSTER_OPS_MOVE_DESC) == sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_MOVE_ARGS))
6737 Возвращает sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_MOVE_ARGS)
```

<a id="sym-1268484"></a>

## TranslateCLASBuildOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6740 · function

```
uint32 TranslateCLASBuildOperation(const FRayTracingClusterOperationCLASInitializer & Initializer,NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS & Inputs)
```

AST · строки 6740–6747

```
6742 Записывает в Inputs.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_TYPE_BUILD_CLAS_FROM_TRIANGLES
6743 Записывает в Inputs.trianglesDesc значение TranslateClusterTriangleDesc(Initializer)
6745 Операция — static_assert(sizeof(RAYTRACING_CLUSTER_OPS_BUILD_CLAS_DESC) == sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_TRIANGLE_CLUSTER_ARGS));
6746 Возвращает sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_TRIANGLE_CLUSTER_ARGS)
```

<a id="sym-1268485"></a>

## TranslateCLASTemplateBuildOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6749 · function

```
uint32 TranslateCLASTemplateBuildOperation(const FRayTracingClusterOperationCLASInitializer & Initializer,NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS & Inputs)
```

AST · строки 6749–6756

```
6751 Записывает в Inputs.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_TYPE_BUILD_CLUSTER_TEMPLATES_FROM_TRIANGLES
6752 Записывает в Inputs.trianglesDesc значение TranslateClusterTriangleDesc(Initializer)
6754 Операция — static_assert(sizeof(RAYTRACING_CLUSTER_OPS_BUILD_CLAS_TEMPLATE_DESC) == sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_TRIANGLE_TEMPLATE_ARGS));
6755 Возвращает sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_TRIANGLE_TEMPLATE_ARGS)
```

<a id="sym-1268486"></a>

## TranslateCLASTemplateInstantiateOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6758 · function

```
uint32 TranslateCLASTemplateInstantiateOperation(const FRayTracingClusterOperationCLASInitializer & Initializer,NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS & Inputs)
```

AST · строки 6758–6765

```
6760 Записывает в Inputs.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_TYPE_INSTANTIATE_CLUSTER_TEMPLATES
6761 Записывает в Inputs.trianglesDesc значение TranslateClusterTriangleDesc(Initializer)
6763 Операция — static_assert(sizeof(RAYTRACING_CLUSTER_OPS_INSTANTIATE_CLAS_TEMPLATE_DESC) == sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_INSTANTIATE_TEMPLATE_ARGS));
6764 Возвращает sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_INSTANTIATE_TEMPLATE_ARGS)
```

<a id="sym-1268487"></a>

## TranslateBLASBuildOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6767 · function

```
uint32 TranslateBLASBuildOperation(const FRayTracingClusterOperationBLASInitializer & Initializer,NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS & Inputs)
```

AST · строки 6767–6775

```
6769 Записывает в Inputs.type значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_TYPE_BUILD_BLAS_FROM_CLAS
6770 Записывает в Inputs.clasDesc.maxTotalClasCount значение Initializer.MaxTotalCLASCount
6771 Записывает в Inputs.clasDesc.maxClasCountPerArg значение Initializer.MaxCLASPerBLASCount
6773 Вызывает check(sizeof(RAYTRACING_CLUSTER_OPS_BUILD_BLAS_DESC) == sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_CLUSTER_ARGS))
6774 Возвращает sizeof(NVAPI_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_MULTI_INDIRECT_CLUSTER_ARGS)
```

<a id="sym-1268488"></a>

## FD3D12DynamicRHI::RHICalcRayTracingClusterOperationSize

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6782 · function

```
FRayTracingClusterOperationSize FD3D12DynamicRHI::RHICalcRayTracingClusterOperationSize(const FRayTracingClusterOperationInitializer & Initializer)
```

AST · строки 6782–6836

```
6784 Ветка препроцессора — #if WITH_NVAPI
6785   Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS Inputs = {};
6786   Записывает в Inputs.maxArgCount значение Initializer.MaxResultCount
6787   Записывает в Inputs.mode значение TranslateClusterOperationMode(Initializer.Mode)
6788   Записывает в Inputs.flags значение TranslateClusterOperationFlags(Initializer.Flags)
6790   Выбор ветви — switch (Initializer.Type)
6792     Ветка ERayTracingClusterOperationType::MOVE
6793       Вызывает TranslateMoveOperation(Initializer.Operation.Move, Inputs)
6794       Выходит из ближайшего цикла или switch — break;
6796     Ветка ERayTracingClusterOperationType::CLAS_BUILD
6797       Вызывает TranslateCLASBuildOperation(Initializer.Operation.CLAS, Inputs)
6798       Выходит из ближайшего цикла или switch — break;
6800     Ветка ERayTracingClusterOperationType::CLAS_BUILD_TEMPLATES
6801       Вызывает TranslateCLASTemplateBuildOperation(Initializer.Operation.CLAS, Inputs)
6802       Выходит из ближайшего цикла или switch — break;
6804     Ветка ERayTracingClusterOperationType::CLAS_INSTANTIATE_TEMPLATES
6805       Вызывает TranslateCLASTemplateInstantiateOperation(Initializer.Operation.CLAS, Inputs)
6806       Выходит из ближайшего цикла или switch — break;
6808     Ветка ERayTracingClusterOperationType::BLAS_BUILD
6809       Вызывает TranslateBLASBuildOperation(Initializer.Operation.BLAS, Inputs)
6810       Выходит из ближайшего цикла или switch — break;
6812     Ветка default
6813       Вызывает checkNoEntry()
6814       Выходит из ближайшего цикла или switch — break;
6817   Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_REQUIREMENTS_INFO Info = {};
6819   Объявляет — NVAPI_GET_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_REQUIREMENTS_INFO_PARAMS Params;
6820   Записывает в Params.version значение NVAPI_GET_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_REQUIREMENTS_INFO_PARAMS_VER
6821   Записывает в Params.pInput значение &Inputs
6822   Записывает в Params.pInfo значение &Info
6824   Объявляет — NvAPI_Status Result = NvAPI_D3D12_GetRaytracingMultiIndirectClusterOperationRequirementsInfo(GetAdapter().GetD3DDevice5(), &Params);
6825   Вызывает check(Result == NVAPI_OK)
6827   Объявляет — FRayTracingClusterOperationSize Size = {};
6828   Записывает в Size.ResultMaxSizeInBytes значение Info.resultDataMaxSizeInBytes
6829   Записывает в Size.ScratchSizeInBytes значение Info.scratchDataSizeInBytes
6831   Возвращает Size
6832   Ветка препроцессора — #else
6833     Вызывает checkNoEntry()
6834     Возвращает {}
```

<a id="sym-1268489"></a>

## FD3D12CommandContext::RHIExecuteMultiIndirectClusterOperation

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.cpp, строка 6841 · function

```
void FD3D12CommandContext::RHIExecuteMultiIndirectClusterOperation(const FRayTracingClusterOperationParams & Params)
```

AST · строки 6841–6978

```
6843 Ветка препроцессора — #if WITH_NVAPI
6844   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExecuteMultiIndirectClusterOperation)
6845   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D12ClusterOperation)
6846   Вызывает LLM_SCOPE_BYNAME(TEXT("FD3D12RT/ClusterOperation"))
6849   Если (Params.Initializer.MaxResultCount == 0)
6849     Завершает вызов без значения
6852   Вызывает checkf(Params.Resources.In.ResultCount != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid result count input buffer"))
6853   Вызывает checkf(Params.Resources.In.Descriptors != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid descriptors input buffer"))
6855   Вызывает checkf(Params.Resources.In.Scratch != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid scratch input buffer"))
6857   Вызывает checkf(Params.Resources.InOut.Addresses != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid addresses input/output buffer"))
6859   Если (Params.Initializer.Mode == ERayTracingClusterOperationMode::IMPLICIT_DESTINATIONS)
6861     Вызывает checkf(Params.Resources.Out.AccelerationStructures != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid acceleration structures output buffer"))
6863   Если (Params.Initializer.Mode == ERayTracingClusterOperationMode::GET_SIZES)
6865     Вызывает checkf(Params.Resources.Out.Sizes != nullptr, TEXT("ExecuteMultiIndirectClusterOperation requires a valid sizes output buffer when in GET_SIZES mode"))
6868   Объявляет — uint32 DescriptorStride = 0;
6870   Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_INPUTS Inputs = {};
6871   Записывает в Inputs.maxArgCount значение Params.Initializer.MaxResultCount
6872   Записывает в Inputs.mode значение TranslateClusterOperationMode(Params.Initializer.Mode)
6873   Записывает в Inputs.flags значение TranslateClusterOperationFlags(Params.Initializer.Flags)
6875   Выбор ветви — switch (Params.Initializer.Type)
6877     Ветка ERayTracingClusterOperationType::MOVE
6878       Записывает в DescriptorStride значение TranslateMoveOperation(Params.Initializer.Operation.Move, Inputs)
6879       Выходит из ближайшего цикла или switch — break;
6881     Ветка ERayTracingClusterOperationType::CLAS_BUILD
6882       Записывает в DescriptorStride значение TranslateCLASBuildOperation(Params.Initializer.Operation.CLAS, Inputs)
6883       Выходит из ближайшего цикла или switch — break;
6885     Ветка ERayTracingClusterOperationType::CLAS_BUILD_TEMPLATES
6886       Записывает в DescriptorStride значение TranslateCLASTemplateBuildOperation(Params.Initializer.Operation.CLAS, Inputs)
6887       Выходит из ближайшего цикла или switch — break;
6889     Ветка ERayTracingClusterOperationType::CLAS_INSTANTIATE_TEMPLATES
6890       Записывает в DescriptorStride значение TranslateCLASTemplateInstantiateOperation(Params.Initializer.Operation.CLAS, Inputs)
6891       Выходит из ближайшего цикла или switch — break;
6893     Ветка ERayTracingClusterOperationType::BLAS_BUILD
6894       Записывает в DescriptorStride значение TranslateBLASBuildOperation(Params.Initializer.Operation.BLAS, Inputs)
6895       Выходит из ближайшего цикла или switch — break;
6897     Ветка default
6898       Вызывает checkNoEntry()
6899       Выходит из ближайшего цикла или switch — break;
6903   Объявляет — FD3D12Buffer* InResultCount = FD3D12DynamicRHI::ResourceCast(Params.Resources.In.ResultCount, GetGPUIndex());
6904   Объявляет — FD3D12Buffer* InDescriptors = FD3D12DynamicRHI::ResourceCast(Params.Resources.In.Descriptors, GetGPUIndex());
6906   Объявляет — FD3D12Buffer* InScratch = FD3D12DynamicRHI::ResourceCast(Params.Resources.In.Scratch, GetGPUIndex());
6909   Объявляет — FD3D12Buffer* InOutAddresses = FD3D12DynamicRHI::ResourceCast(Params.Resources.InOut.Addresses, GetGPUIndex());
6912   Объявляет — FD3D12Buffer* OutAccelerationStructures = FD3D12DynamicRHI::ResourceCast(Params.Resources.Out.AccelerationStructures, GetGPUIndex());
6913   Объявляет — FD3D12Buffer* OutSizes = (Params.Resources.Out.Sizes != nullptr) ? FD3D12DynamicRHI::ResourceCast(Params.Resources.Out.Sizes, GetGPUIndex()) : nullptr;
6916   Вызывает UpdateResidency(InResultCount->GetResource())
6917   Вызывает UpdateResidency(InDescriptors->GetResource())
6920   Перебор — for (FRHIBuffer* InAdditionalResource : Params.Resources.In.AdditionalResources)
6922     Объявляет — FD3D12Buffer* Resource = FD3D12DynamicRHI::ResourceCast(InAdditionalResource, GetGPUIndex());
6923     Если (Resource)
6925       Вызывает UpdateResidency(Resource->GetResource())
6929   Вызывает UpdateResidency(InScratch->GetResource())
6930   Вызывает UpdateResidency(InOutAddresses->GetResource())
6931   Если (OutAccelerationStructures)
6931     Вызывает UpdateResidency(OutAccelerationStructures->GetResource())
6932   Если (OutSizes)
6932     Вызывает UpdateResidency(OutSizes->GetResource())
6934   Вызывает FlushResourceBarriers()
6937   Объявляет — NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_DESC Desc = {};
6938   Записывает в Desc.inputs значение Inputs
6941   Записывает в Desc.addressResolutionFlags значение NVAPI_D3D12_RAYTRACING_MULTI_INDIRECT_CLUSTER_OPERATION_ADDRESS_RESOLUTION_FLAG_NONE
6944   Записывает в Desc.indirectArgCount значение InResultCount->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.In.ResultCountOffsetInBytes
6945   Записывает в Desc.indirectArgArray.StartAddress значение InDescriptors->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.In.DescriptorsOffsetInBytes
6946   Записывает в Desc.indirectArgArray.StrideInBytes значение DescriptorStride
6947   Записывает в Desc.batchScratchData значение InScratch->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.In.ScratchOffsetInBytes
6950   Записывает в Desc.destinationAddressArray.StartAddress значение InOutAddresses->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.InOut.AddressesOffsetInBytes
6951   Записывает в Desc.destinationAddressArray.StrideInBytes значение sizeof(uint64)
6954   Если (OutAccelerationStructures)
6956     Записывает в Desc.batchResultData значение OutAccelerationStructures->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.Out.AccelerationStructuresOffsetInBytes
6958   Если (OutSizes)
6960     Записывает в Desc.resultSizeArray.StartAddress значение OutSizes->ResourceLocation.GetGPUVirtualAddress() + Params.Resources.Out.SizesOffsetInBytes
6961     Записывает в Desc.resultSizeArray.StrideInBytes значение sizeof(uint32)
6964   Объявляет — NVAPI_RAYTRACING_EXECUTE_MULTI_INDIRECT_CLUSTER_OPERATION_PARAMS ClusterOpParams = {};
6965   Записывает в ClusterOpParams.version значение NVAPI_RAYTRACING_EXECUTE_MULTI_INDIRECT_CLUSTER_OPERATION_PARAMS_VER
6966   Записывает в ClusterOpParams.pDesc значение &Desc
6969   Объявляет — NvAPI_Status Result = NvAPI_D3D12_RaytracingExecuteMultiIndirectClusterOperation(GraphicsCommandList4().Get(), &ClusterOpParams);
6970   Вызывает check(Result == NVAPI_OK)
6973   Вызывает AddGlobalBarrier(ED3D12Access::UAVCompute, ED3D12Access::UAVCompute)
6975   Ветка препроцессора — #else
6976     Вызывает checkNoEntry()
```

<a id="sym-1268490"></a>

## ID3D12RayTracingGeometryUpdateListener::RemoveListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 21 · prototype

```
void ID3D12RayTracingGeometryUpdateListener::RemoveListener(FD3D12RayTracingGeometry * InGeometry)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268491"></a>

## ID3D12RayTracingGeometryUpdateListener::HitGroupParametersUpdated

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 22 · prototype

```
void ID3D12RayTracingGeometryUpdateListener::HitGroupParametersUpdated(FD3D12RayTracingGeometry * InGeometry)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268492"></a>

## FD3D12ShaderIdentifier::operator ==

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 32 · function

```
bool FD3D12ShaderIdentifier::operator ==(const FD3D12ShaderIdentifier & Other) const
```

AST · строки 32–38

```
34 Возвращает Data[0] == Other.Data[0] && Data[1] == Other.Data[1] && Data[2] == Other.Data[2] && Data[3] == Other.Data[3]
```

<a id="sym-1268493"></a>

## FD3D12ShaderIdentifier::operator !=

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 40 · function

```
bool FD3D12ShaderIdentifier::operator !=(const FD3D12ShaderIdentifier & Other) const
```

AST · строки 40–43

```
42 Возвращает !(*this == Other)
```

<a id="sym-1268494"></a>

## FD3D12ShaderIdentifier::IsValid

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 45 · function

```
bool FD3D12ShaderIdentifier::IsValid() const
```

AST · строки 45–48

```
47 Возвращает *this != FD3D12ShaderIdentifier()
```

<a id="sym-1268495"></a>

## FD3D12ShaderIdentifier::SetData

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 50 · function

```
void FD3D12ShaderIdentifier::SetData(const void * InData)
```

AST · строки 50–53

```
52 Вызывает FMemory::Memcpy(Data, InData, sizeof(Data))
```

<a id="sym-1268496"></a>

## FD3D12RayTracingShaderLibrary::Reserve

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 58 · function

```
void FD3D12RayTracingShaderLibrary::Reserve(uint32 NumShaders)
```

AST · строки 58–62

```
60 Вызывает Shaders.Reserve(NumShaders)
61 Вызывает Identifiers.Reserve(NumShaders)
```

<a id="sym-1268497"></a>

## FD3D12RayTracingShaderLibrary::Find

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 64 · function

```
int32 FD3D12RayTracingShaderLibrary::Find(FShaderHash Hash) const
```

AST · строки 64–75

```
66 Цикл — for (int32 Index = 0; Index < Shaders.Num(); ++Index)
68   Если (Hash == Shaders[Index]->GetHash())
70     Возвращает Index
74 Возвращает INDEX_NONE
```

<a id="sym-1268498"></a>

## FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 86 · prototype

```
FD3D12RayTracingPipelineState FD3D12RayTracingPipelineState::FD3D12RayTracingPipelineState(FD3D12Device * Device,const FRayTracingPipelineStateInitializer & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268499"></a>

## FD3D12RayTracingGeometry::FD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 131 · prototype

```
FD3D12RayTracingGeometry::FD3D12RayTracingGeometry(FRHICommandListBase & RHICmdList,FD3D12Adapter * Adapter,const FRayTracingGeometryInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268401)

<a id="sym-1268500"></a>

## FD3D12RayTracingGeometry::~FD3D12RayTracingGeometry

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 132 · prototype

```
FD3D12RayTracingGeometry::~FD3D12RayTracingGeometry()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268405)

<a id="sym-1268501"></a>

## FD3D12RayTracingGeometry::GetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 134 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12RayTracingGeometry::GetGPUVirtualAddress(uint64 GPUIndex) const
```

AST · строки 134–139

```
136 Вызывает checkf(PerGPUData[GPUIndex].AccelerationStructureBuffer, TEXT("Trying to get address of acceleration structure '%s' without allocated memory."), *DebugName.ToString())
138 Возвращает PerGPUData[GPUIndex].AccelerationStructureBuffer->ResourceLocation.GetGPUVirtualAddress()
```

<a id="sym-1268502"></a>

## FD3D12RayTracingGeometry::GetAccelerationStructureAddress

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 142 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingAccelerationStructureAddress FD3D12RayTracingGeometry::GetAccelerationStructureAddress(uint64 GPUIndex) const
```

Возвращает результат GetGPUVirtualAddress с аргументами GPUIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–146

```
145 Возвращает GetGPUVirtualAddress(GPUIndex)
```

<a id="sym-1268503"></a>

## FD3D12RayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 148 · prototype

```
void FD3D12RayTracingGeometry::SetupHitGroupSystemParameters(uint32 InGPUIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268412)

<a id="sym-1268504"></a>

## FD3D12RayTracingGeometry::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 149 · prototype

```
void FD3D12RayTracingGeometry::UpdateResidency(FD3D12CommandContext & CommandContext)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268411)

<a id="sym-1268505"></a>

## FD3D12RayTracingGeometry::CompactAccelerationStructure

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 150 · prototype

```
void FD3D12RayTracingGeometry::CompactAccelerationStructure(FD3D12CommandContext & CommandContext,uint32 InGPUIndex,uint64 InSizeAfterCompaction)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268416)

<a id="sym-1268506"></a>

## FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDesc

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 151 · prototype

```
void FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDesc(FD3D12CommandContext & CommandContext,EAccelerationStructureBuildMode BuildMode,D3D12_GPU_VIRTUAL_ADDRESS ScratchBufferAddress,D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC & OutDesc,TArrayView<D3D12_RAYTRACING_GEOMETRY_DESC> & OutGeometryDescs) const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268413)

<a id="sym-1268507"></a>

## FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDescEx

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 154 · prototype

```
void FD3D12RayTracingGeometry::CreateAccelerationStructureBuildDescEx(FD3D12CommandContext & CommandContext,EAccelerationStructureBuildMode BuildMode,D3D12_GPU_VIRTUAL_ADDRESS ScratchBufferAddress,NVAPI_D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC_EX & OutDescEx,TArrayView<NVAPI_D3D12_RAYTRACING_GEOMETRY_DESC_EX> & OutGeometryDescsEx) const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268414)

<a id="sym-1268508"></a>

## FD3D12RayTracingGeometry::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 159 · prototype

```
void FD3D12RayTracingGeometry::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268409)

Комментарий исходника

```
Implement FD3D12ShaderResourceRenameListener interface
```

<a id="sym-1268509"></a>

## FD3D12RayTracingGeometry::AllocateBufferSRVs

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 161 · prototype

```
bool FD3D12RayTracingGeometry::AllocateBufferSRVs(uint32 InGPUIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268406)

<a id="sym-1268510"></a>

## FD3D12RayTracingGeometry::RegisterAsRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 163 · prototype

```
void FD3D12RayTracingGeometry::RegisterAsRenameListener(uint32 InGPUIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268407)

<a id="sym-1268511"></a>

## FD3D12RayTracingGeometry::UnregisterAsRenameListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 164 · prototype

```
void FD3D12RayTracingGeometry::UnregisterAsRenameListener(uint32 InGPUIndex)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268408)

<a id="sym-1268512"></a>

## FD3D12RayTracingGeometry::Swap

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 166 · prototype

```
void FD3D12RayTracingGeometry::Swap(FD3D12RayTracingGeometry & Other)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268403)

<a id="sym-1268513"></a>

## FD3D12RayTracingGeometry::ReleaseUnderlyingResource

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 168 · prototype

```
void FD3D12RayTracingGeometry::ReleaseUnderlyingResource()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268404)

<a id="sym-1268514"></a>

## FD3D12RayTracingGeometry::SetDirty

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 170 · function

```
void FD3D12RayTracingGeometry::SetDirty(FRHIGPUMask GPUMask,bool bState)
```

AST · строки 170–176

```
172 Перебор — for (uint32 GPUIndex : GPUMask)
174   Записывает в PerGPUData[GPUIndex].bIsAccelerationStructureDirty значение bState
```

<a id="sym-1268515"></a>

## FD3D12RayTracingGeometry::IsDirty

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 177 · function

```
bool FD3D12RayTracingGeometry::IsDirty(uint32 GPUIndex) const
```

AST · строки 177–180

```
179 Возвращает PerGPUData[GPUIndex].bIsAccelerationStructureDirty
```

<a id="sym-1268516"></a>

## FD3D12RayTracingGeometry::BuffersValid

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 181 · prototype

```
bool FD3D12RayTracingGeometry::BuffersValid(uint32 GPUIndex) const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268410)

<a id="sym-1268517"></a>

## FD3D12RayTracingGeometry::AddUpdateListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 211 · function

```
void FD3D12RayTracingGeometry::AddUpdateListener(ID3D12RayTracingGeometryUpdateListener * InUpdateListener) const
```

AST · строки 211–216

```
213 Объявляет — FScopeLock Lock(&UpdateListenersCS);
214 Вызывает check(!UpdateListeners.Contains(InUpdateListener))
215 Вызывает UpdateListeners.Add(InUpdateListener)
```

<a id="sym-1268518"></a>

## FD3D12RayTracingGeometry::RemoveUpdateListener

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 218 · function

```
void FD3D12RayTracingGeometry::RemoveUpdateListener(ID3D12RayTracingGeometryUpdateListener * InUpdateListener) const
```

AST · строки 218–224

```
220 Объявляет — FScopeLock Lock(&UpdateListenersCS);
221 Объявляет — uint32 Removed = UpdateListeners.Remove(InUpdateListener);
223 Вызывает checkf(Removed == 1, TEXT("Should have exactly one registered listener during remove (same listener shouldn't registered twice and we shouldn't call this if not registered"))
```

<a id="sym-1268519"></a>

## FD3D12RayTracingGeometry::HasListeners

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 226 · function

```
bool FD3D12RayTracingGeometry::HasListeners() const
```

AST · строки 226–230

```
228 Объявляет — FScopeLock Lock(&UpdateListenersCS);
229 Возвращает UpdateListeners.Num() != 0
```

<a id="sym-1268520"></a>

## FD3D12RayTracingGeometry::HitGroupParamatersUpdated

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 232 · function

```
void FD3D12RayTracingGeometry::HitGroupParamatersUpdated()
```

AST · строки 232–239

```
234 Объявляет — FScopeLock Lock(&UpdateListenersCS);
235 Перебор — for (ID3D12RayTracingGeometryUpdateListener* UpdateListener : UpdateListeners)
237   Вызывает UpdateListener->HitGroupParametersUpdated(this)
```

<a id="sym-1268521"></a>

## FD3D12RayTracingScene::FD3D12RayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 250 · prototype

```
FD3D12RayTracingScene::FD3D12RayTracingScene(FD3D12Adapter * Adapter,FRayTracingSceneInitializer Initializer)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268417)

<a id="sym-1268522"></a>

## FD3D12RayTracingScene::~FD3D12RayTracingScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 251 · prototype

```
FD3D12RayTracingScene::~FD3D12RayTracingScene()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268418)

<a id="sym-1268523"></a>

## FD3D12RayTracingScene::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 253 · function

```
const FRayTracingSceneInitializer & FD3D12RayTracingScene::GetInitializer() const
```

Границы Ctags · строки 253–253

```
253 Возвращает Initializer
```

<a id="sym-1268524"></a>

## FD3D12RayTracingScene::BindBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 255 · prototype

```
void FD3D12RayTracingScene::BindBuffer(FRHIBuffer * Buffer,uint32 BufferOffset)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268420)

<a id="sym-1268525"></a>

## FD3D12RayTracingScene::ReleaseBuffer

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 256 · prototype

```
void FD3D12RayTracingScene::ReleaseBuffer()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268419)

<a id="sym-1268526"></a>

## FD3D12RayTracingScene::UpdateResidencyTracking

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 299 · prototype

```
void FD3D12RayTracingScene::UpdateResidencyTracking(FD3D12CommandContext & CommandContext)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268421)

<a id="sym-1268527"></a>

## FD3D12RayTracingScene::UpdateResidency

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 302 · prototype

```
void FD3D12RayTracingScene::UpdateResidency(FD3D12CommandContext & CommandContext,bool bIncludeDispatchResources) const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268426)

<a id="sym-1268528"></a>

## FD3D12RayTracingCompactionRequestHandler::FD3D12RayTracingCompactionRequestHandler

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 314 · prototype

```
FD3D12RayTracingCompactionRequestHandler FD3D12RayTracingCompactionRequestHandler::FD3D12RayTracingCompactionRequestHandler(FD3D12Device * Device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268529"></a>

## FD3D12RayTracingCompactionRequestHandler::~FD3D12RayTracingCompactionRequestHandler

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 315 · function

```
FD3D12RayTracingCompactionRequestHandler::~FD3D12RayTracingCompactionRequestHandler()
```

AST · строки 315–318

```
317 Вызывает check(PendingRequests.IsEmpty())
```

<a id="sym-1268530"></a>

## FD3D12RayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 320 · prototype

```
void FD3D12RayTracingCompactionRequestHandler::RequestCompact(FD3D12RayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268282)

<a id="sym-1268531"></a>

## FD3D12RayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 321 · prototype

```
bool FD3D12RayTracingCompactionRequestHandler::ReleaseRequest(FD3D12RayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268283)

<a id="sym-1268532"></a>

## FD3D12RayTracingCompactionRequestHandler::Update

Source/Runtime/D3D12RHI/Private/D3D12RayTracing.h, строка 323 · prototype

```
void FD3D12RayTracingCompactionRequestHandler::Update(FD3D12CommandContext & InCommandContext)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268284)

<a id="sym-1268533"></a>

## __anon9809e53c0102

Source/Runtime/D3D12RHI/Private/D3D12RayTracingDebug.cpp, строка 16 · function

```
__anon9809e53c0102
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Записывает в GRayTracingSerializeSceneNextFrame значение true
```

<a id="sym-1268534"></a>

## DebugSerializeScene

Source/Runtime/D3D12RHI/Private/D3D12RayTracingDebug.cpp, строка 18 · function

```
void DebugSerializeScene(const FD3D12RayTracingScene & Scene,FD3D12Buffer * InstanceBuffer,uint32 InstanceBufferOffset,FD3D12CommandContext & CommandContext)
```

AST · строки 18–351

```
22 Объявляет — const FRayTracingSceneInitializer& SceneInitializer = Scene.GetInitializer();
24 Объявляет — FString Name = SceneInitializer.DebugName.ToString();
25 Объявляет — FString Filename = FString::Printf(TEXT("Scene_%s"), *Name);
26 Объявляет — FString RootPath = FPaths::ScreenShotDir();
27 Объявляет — FString OutputFilename = RootPath + Filename + TEXT(".uehwrtscene");
29 Объявляет — TArray<uint8> OutputBuffer;
33 Объявляет — static constexpr uint64 SceneHeaderMagic = 0x72ffa3376f48683b;
34 Объявляет — static constexpr uint64 SceneHeaderVersion = 1;
35 Объявляет — static constexpr uint64 BlasHeaderMagic = 0x47226e42ad539683;
36 Объявляет — static constexpr uint64 BufferHeaderMagic = 0x7330d54d0195a6de;
37 Объявляет — static constexpr uint64 StringTableHeaderMagic = 0xe8f1516d6537c909;
40 Объявляет — static constexpr uint32 AlignmentRequirement = 16;
44 Операция — struct FSceneHeader { uint64 Magic = SceneHeaderMagic; uint64 Version = SceneHeaderVersion; // Section offsets struct FOffsets { // GPU-relevant data uint32 Instances = 0; uint32 Geometries = 0; uint32 Buffers = 0; // Misc data that can be skipped when uploading to GPU uint32 Strings = 0; } Offsets; uint32 NumInstances = 0; uint32 NumGeometries = 0; uint32 NumBuffers = 0; uint32 NumStrings = 0; }
65 Операция — static_assert(sizeof(FSceneHeader) % AlignmentRequirement == 0, "Serialized scene data must be vector-aligned");
67 Операция — struct FGeometryHeader { uint64 Magic = BlasHeaderMagic; uint32 IndexBuffer = 0; uint32 NumSegments = 0; uint32 NameString = 0; uint32 OwnerString = 0; uint64 Padding[1] = {}; }
76 Операция — static_assert(sizeof(FGeometryHeader) % AlignmentRequirement == 0, "Serialized scene data must be vector-aligned");
78 Операция — struct FBufferHeader { uint64 Magic = BufferHeaderMagic; uint32 SizeInBytes = 0; uint32 StrideInBytes = 0; }
84 Операция — static_assert(sizeof(FBufferHeader) % AlignmentRequirement == 0, "Serialized scene data must be vector-aligned");
86 Операция — struct FSegmentHeader { uint32 VertexBuffer = 0; uint32 VertexType = 0; // EVertexElementType uint32 VertexBufferOffset = 0; uint32 VertexBufferStride = 0; uint32 MaxVertices = 0; uint32 FirstPrimitive = 0; uint32 NumPrimitives = 0; uint8 bForceOpaque = 0; uint8 bAllowDuplicateAnyHitShaderInvocation = 0; uint8 bEnabled = 0; uint8 Padding[1] = {}; }
100 Операция — static_assert(sizeof(FSegmentHeader) % AlignmentRequirement == 0, "Serialized scene data must be vector-aligned");
104 Объявляет — TMap<D3D12_GPU_VIRTUAL_ADDRESS, uint32> GeometryMap;
105 Объявляет — TMap<FRHIBuffer*, uint32> BufferMap;
106 Объявляет — TMap<FString, uint32> StringMap;
109 Вызывает GeometryMap.Add(0, 0)
110 Вызывает BufferMap.Add(nullptr, 0)
111 Вызывает StringMap.Add(FString(), 0)
113 Операция — enum EAlignmentMode { Unaligned, AlignBeginning, CheckBeginning, }
122 Объявляет — auto Serialize = [&OutputBuffer](const void* Data, uint32 NumBytes, EAlignmentMode AlignmentMode = EAlignmentMode::Unaligned) -> uint32 { if (AlignmentMode == EAlignmentMode::CheckBeginning) { checkf(OutputBuffer.Num() % AlignmentRequirement == 0, TEXT("Serialized scene data must be vector-aligned")); } else if (AlignmentMode == EAlignmentMode::AlignBeginning) { uint32 Remainder = OutputBuffer.Num() % AlignmentRequirement; if (Remainder != 0) { uint32 NumPaddingBytes = AlignmentRequirement - Remainder; OutputBuffer.AddZeroed(NumPaddingBytes); } } uint32 DataOffset = OutputBuffer.Num(); OutputBuffer.Append(reinterpret_cast<const uint8*>(Data), NumBytes); return DataOffset; };
143 Объявляет — FSceneHeader SceneHeader;
145 Вызывает checkf(OutputBuffer.Num() == 0, TEXT("Scene header must be written into the buffer first"))
146 Вызывает Serialize(&SceneHeader, sizeof(SceneHeader), EAlignmentMode::AlignBeginning)
148 Объявляет — const int32 NumReferencedGeometries = Scene.ReferencedGeometries.Num();
149 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < NumReferencedGeometries; ++GeometryIndex)
151   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(Scene.ReferencedGeometries[GeometryIndex].GetReference());
152   Объявляет — TRefCountPtr<FD3D12Buffer> BlasBuffer = Geometry->PerGPUData[0].AccelerationStructureBuffer;
153   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Address = BlasBuffer->ResourceLocation.GetGPUVirtualAddress();
154   Вызывает GeometryMap.FindOrAdd(Address, GeometryMap.Num())
158 Записывает в SceneHeader.NumInstances значение Scene.NumInstances
162 Объявляет — FStagingBufferRHIRef StatingBuffer = RHICreateStagingBuffer();
164 Вызывает check(sizeof(D3D12_RAYTRACING_INSTANCE_DESC) == GRHIRayTracingInstanceDescriptorSize)
166 Объявляет — const uint32 InstanceBufferSize = FMath::Min(InstanceBuffer->GetSize() - InstanceBufferOffset, SceneHeader.NumInstances * GRHIRayTracingInstanceDescriptorSize);
167 Вызывает check(InstanceBufferSize == SceneHeader.NumInstances * GRHIRayTracingInstanceDescriptorSize)
169 Если (SceneHeader.NumInstances != 0)
171   Вызывает CommandContext.RHICopyToStagingBuffer(InstanceBuffer, StatingBuffer, InstanceBufferOffset, InstanceBufferSize)
172   Вызывает CommandContext.FlushCommands(ED3D12FlushFlags::WaitForCompletion)
174   Объявляет — D3D12_RAYTRACING_INSTANCE_DESC* InstanceDescs = (D3D12_RAYTRACING_INSTANCE_DESC*)StatingBuffer->Lock(0, InstanceBufferSize);
175   Вызывает check(InstanceDescs)
177   Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < SceneHeader.NumInstances; ++InstanceIndex)
179     Объявляет — D3D12_RAYTRACING_INSTANCE_DESC& Desc = InstanceDescs[InstanceIndex];
180     Объявляет — uint32* FoundIndex = GeometryMap.Find(Desc.AccelerationStructure);
181     Если (FoundIndex)
183       Записывает в Desc.AccelerationStructure значение *FoundIndex
185     Иначе
187       Записывает в Desc.AccelerationStructure значение 0
191   Записывает в SceneHeader.Offsets.Instances значение Serialize(InstanceDescs, SceneHeader.NumInstances * GRHIRayTracingInstanceDescriptorSize, EAlignmentMode::AlignBeginning)
192   Вызывает checkf(SceneHeader.Offsets.Instances% AlignmentRequirement == 0, TEXT("Serialized scene data must be vector-aligned"))
194   Вызывает StatingBuffer->Unlock()
201 Вызывает check(1 + NumReferencedGeometries == GeometryMap.Num())
202 Записывает в SceneHeader.NumGeometries значение GeometryMap.Num()
204 Объявляет — const FGeometryHeader NullHeader;
205 Записывает в SceneHeader.Offsets.Geometries значение Serialize(&NullHeader, sizeof(NullHeader), EAlignmentMode::AlignBeginning)
206 Вызывает checkf(SceneHeader.Offsets.Geometries % AlignmentRequirement == 0, TEXT("Serialized scene data must be vector-aligned"))
208 Цикл — for (int32 GeometryIndex = 0; GeometryIndex < NumReferencedGeometries; ++GeometryIndex)
210   Объявляет — FGeometryHeader GeometryHeader;
212   Объявляет — FD3D12RayTracingGeometry* Geometry = FD3D12DynamicRHI::ResourceCast(Scene.ReferencedGeometries[GeometryIndex].GetReference());
214   Объявляет — FString DebugName = Geometry->DebugName.ToString();
215   Объявляет — FString OwnerName = Geometry->OwnerName.ToString();
217   Записывает в GeometryHeader.NameString значение StringMap.FindOrAdd(DebugName, StringMap.Num())
218   Записывает в GeometryHeader.OwnerString значение StringMap.FindOrAdd(OwnerName, StringMap.Num())
220   Объявляет — TRefCountPtr<FD3D12Buffer> BlasBuffer = Geometry->PerGPUData[0].AccelerationStructureBuffer;
222   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS Address = BlasBuffer->ResourceLocation.GetGPUVirtualAddress();
223   Объявляет — const uint32& FoundId = GeometryMap.FindChecked(Address);
224   Вызывает check(FoundId == GeometryIndex + 1)
228   Объявляет — const FRayTracingGeometryInitializer& GeometryInitializer = Geometry->GetInitializer();
230   Записывает в GeometryHeader.IndexBuffer значение BufferMap.FindOrAdd(GeometryInitializer.IndexBuffer, BufferMap.Num())
234   Записывает в GeometryHeader.NumSegments значение GeometryInitializer.Segments.Num()
236   Вызывает Serialize(&GeometryHeader, sizeof(GeometryHeader), EAlignmentMode::CheckBeginning)
238   Цикл — for (uint32 SegmentIndex = 0; SegmentIndex < GeometryHeader.NumSegments; ++SegmentIndex)
240     Объявляет — const FRayTracingGeometrySegment& Segment = GeometryInitializer.Segments[SegmentIndex];
242     Операция — static_assert(VET_Float3 == 3 && VET_Float4 == 4, "Change in EVertexElementType invalidates the serialized data. Update HeaderVersion and this assert.");
244     Объявляет — FSegmentHeader SegmentHeader = {};
246     Объявляет — uint32& VertexBufferId = BufferMap.FindOrAdd(Segment.VertexBuffer, BufferMap.Num());
248     Записывает в SegmentHeader.VertexBuffer значение VertexBufferId
249     Записывает в SegmentHeader.VertexType значение uint32(Segment.VertexBufferElementType)
250     Записывает в SegmentHeader.VertexBufferOffset значение Segment.VertexBufferOffset
251     Записывает в SegmentHeader.VertexBufferStride значение Segment.VertexBufferStride
252     Записывает в SegmentHeader.MaxVertices значение Segment.MaxVertices
253     Записывает в SegmentHeader.FirstPrimitive значение Segment.FirstPrimitive
254     Записывает в SegmentHeader.NumPrimitives значение Segment.NumPrimitives
255     Записывает в SegmentHeader.bForceOpaque значение Segment.bForceOpaque
256     Записывает в SegmentHeader.bAllowDuplicateAnyHitShaderInvocation значение Segment.bAllowDuplicateAnyHitShaderInvocation
257     Записывает в SegmentHeader.bEnabled значение Segment.bEnabled
259     Вызывает Serialize(&SegmentHeader, sizeof(SegmentHeader), EAlignmentMode::CheckBeginning)
267 Объявляет — const FBufferHeader NullHeader;
268 Записывает в SceneHeader.Offsets.Buffers значение Serialize(&NullHeader, sizeof(NullHeader), EAlignmentMode::AlignBeginning)
269 Вызывает checkf(SceneHeader.Offsets.Buffers % AlignmentRequirement == 0, TEXT("Serialized scene data must be vector-aligned"))
271 Записывает в SceneHeader.NumBuffers значение BufferMap.Num()
273 Перебор — for (const TPair<FRHIBuffer*, uint32>& It : BufferMap)
275   Объявляет — FRHIBuffer* Buffer = It.Key;
276   Если (Buffer == nullptr)
278     Переходит к следующей итерации — continue;
281   Объявляет — FBufferHeader BufferHeader;
283   Объявляет — uint32 NumPaddingBytes = 0;
284   Объявляет — uint32 BufferSizeInBytes = 0;
288   Записывает в BufferSizeInBytes значение Buffer->GetSize()
290   Объявляет — uint32 SizeRemainder = BufferSizeInBytes % AlignmentRequirement;
291   Записывает в NumPaddingBytes значение SizeRemainder ? AlignmentRequirement - SizeRemainder : 0
293   Записывает в BufferHeader.StrideInBytes значение Buffer->GetStride()
294   Записывает в BufferHeader.SizeInBytes значение BufferSizeInBytes + NumPaddingBytes
296   Вызывает Serialize(&BufferHeader, sizeof(BufferHeader), EAlignmentMode::CheckBeginning)
298   Объявляет — FStagingBufferRHIRef StatingBuffer = RHICreateStagingBuffer();
300   Вызывает CommandContext.RHICopyToStagingBuffer(Buffer, StatingBuffer, 0, BufferSizeInBytes)
301   Вызывает CommandContext.FlushCommands(ED3D12FlushFlags::WaitForCompletion)
303   Объявляет — void* BufferData = StatingBuffer->Lock(0, BufferSizeInBytes);
304   Вызывает check(BufferData)
306   Вызывает Serialize(BufferData, BufferSizeInBytes, EAlignmentMode::CheckBeginning)
308   Если (NumPaddingBytes)
310     Вызывает OutputBuffer.AddZeroed(NumPaddingBytes)
313   Вызывает StatingBuffer->Unlock()
320 Записывает в SceneHeader.NumStrings значение StringMap.Num()
322 Записывает в SceneHeader.Offsets.Strings значение OutputBuffer.Num()
324 Перебор — for (const TPair<FString, uint32>& It : StringMap)
326   Объявляет — auto StringAnsi = StringCast<ANSICHAR>(*It.Key);
328   Объявляет — uint32 Len = StringAnsi.Length();
329   Вызывает Serialize(&Len, sizeof(Len), EAlignmentMode::Unaligned)
331   Если (Len)
333     Объявляет — ANSICHAR* Chars = const_cast<ANSICHAR*>(StringAnsi.Get());
334     Вызывает Serialize(Chars, Len, EAlignmentMode::Unaligned)
341 Вызывает FMemory::Memcpy(OutputBuffer.GetData(), &SceneHeader, sizeof(SceneHeader))
345 Объявляет — FArchive* OutputFile = IFileManager::Get().CreateDebugFileWriter(*OutputFilename);
346 Если (OutputFile)
348   Вызывает OutputFile->Serialize(OutputBuffer.GetData(), OutputBuffer.Num())
349   Операция — delete OutputFile
```

<a id="sym-1268535"></a>

## DebugSerializeScene::__anon9809e53c0202

Source/Runtime/D3D12RHI/Private/D3D12RayTracingDebug.cpp, строка 123 · function

```
uint32 DebugSerializeScene::__anon9809e53c0202(const void* Data, uint32 NumBytes, EAlignmentMode AlignmentMode = EAlignmentMode::Unaligned)
```

Лямбда AST · строки 123–141

```
122 Захват лямбды — [&OutputBuffer]
124 Если (AlignmentMode == EAlignmentMode::CheckBeginning)
126   Вызывает checkf(OutputBuffer.Num() % AlignmentRequirement == 0, TEXT("Serialized scene data must be vector-aligned"))
128 Иначе
128   Если (AlignmentMode == EAlignmentMode::AlignBeginning)
130     Объявляет — uint32 Remainder = OutputBuffer.Num() % AlignmentRequirement;
131     Если (Remainder != 0)
133       Объявляет — uint32 NumPaddingBytes = AlignmentRequirement - Remainder;
134       Вызывает OutputBuffer.AddZeroed(NumPaddingBytes)
138 Объявляет — uint32 DataOffset = OutputBuffer.Num();
139 Вызывает OutputBuffer.Append(reinterpret_cast<const uint8*>(Data), NumBytes)
140 Возвращает DataOffset
```

<a id="sym-1268536"></a>

## D3D12RayTracingSceneDebugUpdate

Source/Runtime/D3D12RHI/Private/D3D12RayTracingDebug.cpp, строка 353 · function

```
void D3D12RayTracingSceneDebugUpdate(const FD3D12RayTracingScene & Scene,FD3D12Buffer * InstanceBuffer,uint32 InstanceBufferOffset,FD3D12CommandContext & CommandContext)
```

AST · строки 353–362

```
355 Если (GRayTracingSerializeSceneNextFrame)
359   Вызывает DebugSerializeScene(Scene, InstanceBuffer, InstanceBufferOffset, CommandContext)
360   Записывает в GRayTracingSerializeSceneNextFrame значение false
```

<a id="sym-1268537"></a>

## D3D12RayTracingSceneDebugUpdate

Source/Runtime/D3D12RHI/Private/D3D12RayTracingDebug.h, строка 11 · prototype

```
void D3D12RayTracingSceneDebugUpdate(const FD3D12RayTracingScene & Scene,FD3D12Buffer * InstanceBuffer,uint32 InstanceBufferOffset,FD3D12CommandContext & CommandContext)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268536)

<a id="sym-1268538"></a>

## D3D12RT_ComputeBytesPerPixel

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 16 · function

```
uint32 D3D12RT_ComputeBytesPerPixel(DXGI_FORMAT Format)
```

AST · строки 16–111

```
18 Объявляет — uint32 BytesPerPixel = 0;
20 Выбор ветви — switch (Format)
22   Ветка DXGI_FORMAT_R8G8_TYPELESS
23   Ветка DXGI_FORMAT_R8G8_UNORM
24   Ветка DXGI_FORMAT_R8G8_UINT
25   Ветка DXGI_FORMAT_R8G8_SNORM
26   Ветка DXGI_FORMAT_R8G8_SINT
27   Ветка DXGI_FORMAT_R16_TYPELESS
28   Ветка DXGI_FORMAT_R16_FLOAT
29   Ветка DXGI_FORMAT_D16_UNORM
30   Ветка DXGI_FORMAT_R16_UNORM
31   Ветка DXGI_FORMAT_R16_UINT
32   Ветка DXGI_FORMAT_R16_SNORM
33   Ветка DXGI_FORMAT_R16_SINT
34   Ветка DXGI_FORMAT_B5G6R5_UNORM
35   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
36     Записывает в BytesPerPixel значение 2
37     Выходит из ближайшего цикла или switch — break;
38   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
39   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
40   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
41   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
42   Ветка DXGI_FORMAT_R24G8_TYPELESS
43   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
44   Ветка DXGI_FORMAT_R11G11B10_FLOAT
45   Ветка DXGI_FORMAT_R16G16_UNORM
46   Ветка DXGI_FORMAT_R32_UINT
47   Ветка DXGI_FORMAT_R32_TYPELESS
48   Ветка DXGI_FORMAT_R32_FLOAT
49   Ветка DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
50   Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
51   Ветка DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
52   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
53   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
54   Ветка DXGI_FORMAT_R10G10B10A2_UINT
55   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
56   Ветка DXGI_FORMAT_R8G8B8A8_UINT
57   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
58   Ветка DXGI_FORMAT_R8G8B8A8_SINT
59   Ветка DXGI_FORMAT_R16G16_TYPELESS
60   Ветка DXGI_FORMAT_R16G16_FLOAT
61   Ветка DXGI_FORMAT_R16G16_UINT
62   Ветка DXGI_FORMAT_R16G16_SNORM
63   Ветка DXGI_FORMAT_R16G16_SINT
64   Ветка DXGI_FORMAT_D32_FLOAT
65   Ветка DXGI_FORMAT_R32_SINT
66   Ветка DXGI_FORMAT_R9G9B9E5_SHAREDEXP
67     Записывает в BytesPerPixel значение 4
68     Выходит из ближайшего цикла или switch — break;
69   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
70   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
71   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
72   Ветка DXGI_FORMAT_R16G16B16A16_UINT
73   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
74   Ветка DXGI_FORMAT_R16G16B16A16_SINT
75   Ветка DXGI_FORMAT_R32G32_TYPELESS
76   Ветка DXGI_FORMAT_R32G32_FLOAT
77   Ветка DXGI_FORMAT_R32G32_UINT
78   Ветка DXGI_FORMAT_R32G32_SINT
79     Записывает в BytesPerPixel значение 8
80     Выходит из ближайшего цикла или switch — break;
81   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
82   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
83   Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
84     Записывает в BytesPerPixel значение 8
85     Выходит из ближайшего цикла или switch — break;
86   Ветка DXGI_FORMAT_R8_TYPELESS
87   Ветка DXGI_FORMAT_R8_UNORM
88   Ветка DXGI_FORMAT_R8_UINT
89   Ветка DXGI_FORMAT_R8_SNORM
90   Ветка DXGI_FORMAT_R8_SINT
91   Ветка DXGI_FORMAT_A8_UNORM
92   Ветка DXGI_FORMAT_R1_UNORM
93     Записывает в BytesPerPixel значение 1
94     Выходит из ближайшего цикла или switch — break;
95   Ветка DXGI_FORMAT_R32G32B32A32_UINT
96   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
97   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
98   Ветка DXGI_FORMAT_R32G32B32A32_SINT
99     Записывает в BytesPerPixel значение 16
100     Выходит из ближайшего цикла или switch — break;
101   Ветка default
103     Вызывает check(0)
104     Выходит из ближайшего цикла или switch — break;
108 Вызывает check(BytesPerPixel == UE::DXGIUtilities::GetFormatSizeInBytes(Format) )
110 Возвращает BytesPerPixel
```

<a id="sym-1268539"></a>

## ConvertTypelessToUnorm

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 113 · function

```
DXGI_FORMAT ConvertTypelessToUnorm(DXGI_FORMAT Format)
```

AST · строки 113–132

```
121 Выбор ветви — switch (Format)
123   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
124     Возвращает DXGI_FORMAT_R8G8B8A8_UNORM
126   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
127     Возвращает DXGI_FORMAT_B8G8R8A8_UNORM
129   Ветка default
130     Возвращает Format
```

<a id="sym-1268540"></a>

## GetDefaultRect

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 134 · function

```
FResolveRect GetDefaultRect(const FResolveRect & Rect,uint32 DefaultWidth,uint32 DefaultHeight)
```

AST · строки 134–144

```
136 Если (Rect.X1 >= 0 && Rect.X2 >= 0 && Rect.Y1 >= 0 && Rect.Y2 >= 0)
138   Возвращает Rect
140 Иначе
142   Возвращает FResolveRect(0, 0, DefaultWidth, DefaultHeight)
```

<a id="sym-1268541"></a>

## FD3D12CommandContext::ResolveTextureUsingShader

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 147 · function

```
void FD3D12CommandContext::ResolveTextureUsingShader(FD3D12Texture * SourceTexture,FD3D12Texture * DestTexture,FD3D12RenderTargetView * DestTextureRTV,FD3D12DepthStencilView * DestTextureDSV,const D3D12_RESOURCE_DESC & ResolveTargetDesc,const FResolveRect & SourceRect,const FResolveRect & DestRect,typename TPixelShader::FParameter PixelShaderParameter)
```

AST · строки 147–272

```
159 Объявляет — D3D12_VIEWPORT SavedViewports[D3D12_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE];
160 Объявляет — uint32 NumSavedViewports = StateCache.GetNumViewports();
161 Вызывает StateCache.GetViewports(&NumSavedViewports, SavedViewports)
163 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
165 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
166 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
169 Вызывает ClearShaderResources(DestTexture, EShaderParameterTypeMask::SRVMask | EShaderParameterTypeMask::UAVMask)
174 Объявляет — const bool bClearDestTexture = DestRect.X1 == 0 && DestRect.Y1 == 0 && (uint64)DestRect.X2 == ResolveTargetDesc.Width && DestRect.Y2 == ResolveTargetDesc.Height;
180 Если (ResolveTargetDesc.Flags & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)
183   Если (bClearDestTexture)
185     Вызывает FlushResourceBarriers()
187     Вызывает GraphicsCommandList()->ClearDepthStencilView(DestTextureDSV->GetOfflineCpuHandle(), D3D12_CLEAR_FLAG_DEPTH | D3D12_CLEAR_FLAG_STENCIL, 0, 0, 0, nullptr)
188     Вызывает UpdateResidency(DestTextureDSV->GetResource())
192   Объявляет — FD3D12RenderTargetView* NullRTV = nullptr;
193   Вызывает StateCache.SetRenderTargets(1, &NullRTV, DestTextureDSV)
195   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<true, CF_Always>::GetRHI()
197   Если (DestTexture)
199     Записывает в GraphicsPSOInit.DepthStencilTargetFormat значение DestTexture->GetFormat()
200     Записывает в GraphicsPSOInit.DepthStencilTargetFlag значение DestTexture->GetFlags()
201     Записывает в GraphicsPSOInit.NumSamples значение DestTexture->GetNumSamples()
204 Иначе
207   Если (bClearDestTexture)
209     Вызывает FlushResourceBarriers()
211     Объявляет — FLinearColor ClearColor(0, 0, 0, 0);
212     Вызывает GraphicsCommandList()->ClearRenderTargetView(DestTextureRTV->GetOfflineCpuHandle(), (float*)&ClearColor, 0, nullptr)
213     Вызывает UpdateResidency(DestTextureRTV->GetResource())
217   Вызывает StateCache.SetRenderTargets(1, &DestTextureRTV, nullptr)
219   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
221   Если (DestTexture)
223     Записывает в GraphicsPSOInit.RenderTargetFormats[0] значение DestTexture->GetFormat()
224     Записывает в GraphicsPSOInit.RenderTargetFlags[0] значение DestTexture->GetFlags()
225     Записывает в GraphicsPSOInit.NumSamples значение DestTexture->GetNumSamples()
230 Объявляет — TRHICommandList_RecursiveHazardous<FD3D12CommandContext> RHICmdList(this);
232 Вызывает ([&ResolveTargetDesc, &GraphicsPSOInit, &SourceRect, &DestRect, &PixelShaderParameter, &SourceTexture](auto& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, ResolveTextureUsingShader); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (uint32)ResolveTargetDesc.Width, ResolveTargetDesc.Height, 1.0f); // Set the vertex and pixel shader auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FResolveVS> ResolveVertexShader(ShaderMap); TShaderMapRef<TPixelShader> ResolvePixelShader(ShaderMap); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = ResolveVertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = ResolvePixelShader.GetPixelShader(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); RHICmdList.SetBlendFactor(FLinearColor::White); SetShaderParametersLegacyVS(RHICmdList, ResolveVertexShader, SourceRect, DestRect, ResolveTargetDesc.Width, ResolveTargetDesc.Height); SetShaderParametersLegacyPS(RHICmdList, ResolvePixelShader, PixelShaderParameter); const uint32 TextureIndex = ResolvePixelShader->UnresolvedSurface.GetBaseIndex(); RHICmdList.RunOnContext([TextureIndex, SourceTexture](FD3D12CommandContext& Context) { // Set the source texture. Context.StateCache.SetShaderResourceView(SF_Pixel, SourceTexture->GetShaderResourceView(), TextureIndex); }); RHICmdList.DrawPrimitive(0, 2, 1); })(RHICmdList)
266 Вызывает ClearShaderResources(SourceTexture, EShaderParameterTypeMask::SRVMask | EShaderParameterTypeMask::UAVMask)
270 Вызывает StateCache.SetViewports(NumSavedViewports, SavedViewports)
```

<a id="sym-1268542"></a>

## FD3D12CommandContext::ResolveTextureUsingShader::__anona3705c680102

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 233 · function

```
FD3D12CommandContext::ResolveTextureUsingShader::__anona3705c680102(auto& RHICmdList)
```

Лямбда AST · строки 233–263

```
232 Захват лямбды — [&ResolveTargetDesc, &GraphicsPSOInit, &SourceRect, &DestRect, &PixelShaderParameter, &SourceTexture]
234 Вызывает SCOPED_DRAW_EVENT(RHICmdList, ResolveTextureUsingShader)
236 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (uint32)ResolveTargetDesc.Width, ResolveTargetDesc.Height, 1.0f)
239 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
240 Объявляет — TShaderMapRef<FResolveVS> ResolveVertexShader(ShaderMap);
241 Объявляет — TShaderMapRef<TPixelShader> ResolvePixelShader(ShaderMap);
243 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение ResolveVertexShader.GetVertexShader()
244 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ResolvePixelShader.GetPixelShader()
245 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
246 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
248 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
249 Вызывает RHICmdList.SetBlendFactor(FLinearColor::White)
251 Вызывает SetShaderParametersLegacyVS(RHICmdList, ResolveVertexShader, SourceRect, DestRect, ResolveTargetDesc.Width, ResolveTargetDesc.Height)
252 Вызывает SetShaderParametersLegacyPS(RHICmdList, ResolvePixelShader, PixelShaderParameter)
254 Объявляет — const uint32 TextureIndex = ResolvePixelShader->UnresolvedSurface.GetBaseIndex();
256 Вызывает RHICmdList.RunOnContext([TextureIndex, SourceTexture](FD3D12CommandContext& Context) { // Set the source texture. Context.StateCache.SetShaderResourceView(SF_Pixel, SourceTexture->GetShaderResourceView(), TextureIndex); })
262 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
```

<a id="sym-1268543"></a>

## FD3D12CommandContext::ResolveTextureUsingShader::__anona3705c680102::__anona3705c680202

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 257 · function

```
FD3D12CommandContext::ResolveTextureUsingShader::__anona3705c680102::__anona3705c680202(FD3D12CommandContext& Context)
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [TextureIndex, SourceTexture]
259 Вызывает Context.StateCache.SetShaderResourceView(SF_Pixel, SourceTexture->GetShaderResourceView(), TextureIndex)
```

<a id="sym-1268544"></a>

## GetPlaneFormat

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 274 · function

```
DXGI_FORMAT GetPlaneFormat(DXGI_FORMAT InFormat,uint32 InPlaneSlice)
```

AST · строки 274–291

```
278 Если (InFormat == DXGI_FORMAT_R32G8X24_TYPELESS || InFormat == DXGI_FORMAT_R24G8_TYPELESS)
280   Если (InPlaneSlice == 0)
282     Возвращает DXGI_FORMAT_R32_TYPELESS
284   Если (InPlaneSlice == 1)
286     Возвращает DXGI_FORMAT_R8_TYPELESS
290 Возвращает InFormat
```

<a id="sym-1268545"></a>

## FD3D12CommandContext::ResolveTexture

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 293 · function

```
void FD3D12CommandContext::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

AST · строки 293–365

```
295 Объявляет — uint32 GPUIndex = GetGPUIndex();
297 Объявляет — FD3D12Texture* SourceTexture = GetD3D12TextureFromRHITexture(Info.SourceTexture, GPUIndex);
298 Объявляет — FD3D12Resource* SourceResource = SourceTexture->GetResource();
299 Объявляет — const FRHITextureDesc& SourceDesc = SourceTexture->GetDesc();
301 Объявляет — FD3D12Texture* DestTexture = GetD3D12TextureFromRHITexture(Info.DestTexture, GPUIndex);
302 Объявляет — FD3D12Resource* DestResource = DestTexture->GetResource();
303 Объявляет — const FRHITextureDesc& DestDesc = DestTexture->GetDesc();
305 Если (SourceDesc.Format == PF_DepthStencil)
307   Вызывает ResolveTextureUsingShader<FResolveDepthPS>( SourceTexture, DestTexture, DestTexture->GetRenderTargetView(0, -1), DestTexture->GetDepthStencilView(FExclusiveDepthStencil::DepthWrite_StencilWrite), DestResource->GetDesc(), GetDefaultRect(Info.ResolveRect, SourceDesc.Extent.X, SourceDesc.Extent.Y), GetDefaultRect(Info.ResolveRect, DestDesc.Extent.X, DestDesc.Extent.Y), FDummyResolveParameter() )
318 Иначе
320   Объявляет — const DXGI_FORMAT DestFormatTypeless = ConvertTypelessToUnorm((DXGI_FORMAT)GPixelFormats[DestDesc.Format].PlatformFormat);
322   Объявляет — int32 ArraySliceBegin = Info.ArraySlice;
323   Объявляет — int32 ArraySliceEnd = Info.ArraySlice + 1;
325   Если (Info.ArraySlice < 0)
327     Записывает в ArraySliceBegin значение 0
328     Записывает в ArraySliceEnd значение SourceDesc.ArraySize
331   Цикл — for (int32 ArraySlice = ArraySliceBegin; ArraySlice < ArraySliceEnd; ArraySlice++)
333     Объявляет — int32 DestSubresource = CalcSubresource(Info.MipLevel, ArraySlice, DestDesc.NumMips);
334     Объявляет — int32 SourceSubresource = CalcSubresource(Info.MipLevel, ArraySlice, SourceDesc.NumMips);
340     Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierSrc( *this, SourceTexture->GetResource(), ED3D12Access::RTV, ED3D12Access::ResolveSrc, SourceSubresource);
348     Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrierDst( *this, DestTexture->GetResource(), ED3D12Access::ResolveDst, DestSubresource);
354     Вызывает FlushResourceBarriers()
355     Вызывает GraphicsCommandList()->ResolveSubresource(DestResource->GetResource(), DestSubresource, SourceTexture->GetResource()->GetResource(), SourceSubresource, DestFormatTypeless)
359 Вызывает UpdateResidency(SourceTexture->GetResource())
360 Вызывает UpdateResidency(DestTexture->GetResource())
362 Вызывает ConditionalSplitCommandList()
364 Вызывает DEBUG_EXECUTE_COMMAND_LIST(this)
```

<a id="sym-1268546"></a>

## FD3D12DynamicRHI::GetStagingTexture

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 367 · function

```
TRefCountPtr<FD3D12Resource> FD3D12DynamicRHI::GetStagingTexture(FRHITexture * TextureRHI,FIntRect InRect,FIntRect & StagingRectOUT,FReadSurfaceDataFlags InFlags,D3D12_PLACED_SUBRESOURCE_FOOTPRINT & ReadbackHeapDesc,uint32 GPUIndex)
```

AST · строки 367–495

```
369 Объявляет — FD3D12Device* Device = GetRHIDevice(GPUIndex);
370 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
371 Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
373 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
375 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, GPUIndex);
376 Объявляет — D3D12_RESOURCE_DESC const& SourceDesc = Texture->GetResource()->GetDesc();
378 Объявляет — bool bRequiresTempStagingTexture = Texture->GetResource()->GetHeapType() != D3D12_HEAP_TYPE_READBACK;
379 Если (bRequiresTempStagingTexture == false)
387   Вызывает Texture->GetReadBackHeapDesc(ReadbackHeapDesc, InFlags.GetMip())
388   Записывает в StagingRectOUT значение InRect
391   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
393   Возвращает (Texture->GetResource())
395 Иначе
398   Объявляет — int32 SizeX = InRect.Width();
399   Объявляет — int32 SizeY = InRect.Height();
401   Объявляет — D3D12_BOX Rect;
402   Записывает в Rect.left значение InRect.Min.X
403   Записывает в Rect.top значение InRect.Min.Y
404   Записывает в Rect.right значение InRect.Max.X
405   Записывает в Rect.bottom значение InRect.Max.Y
406   Записывает в Rect.back значение 1
407   Записывает в Rect.front значение 0
410   Объявляет — TRefCountPtr<FD3D12Resource> TempTexture2D;
412   Объявляет — const uint32 PlaneSlice = 0;
413   Объявляет — const DXGI_FORMAT DestFormat = GetPlaneFormat(SourceDesc.Format, PlaneSlice);
415   Объявляет — const uint32 BlockBytes = D3D12RT_ComputeBytesPerPixel(DestFormat);
416   Объявляет — const uint32 XBytesAligned = Align((uint32)SourceDesc.Width * BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
417   Объявляет — const uint32 MipBytesAligned = XBytesAligned * SourceDesc.Height;
418   Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Node, Node, MipBytesAligned, TempTexture2D.GetInitReference(), nullptr))
421   Записывает в StagingRectOUT.Min значение FIntPoint::ZeroValue
422   Записывает в StagingRectOUT.Max значение FIntPoint(SizeX, SizeY)
425   Объявляет — uint32 Subresource = 0;
426   Если (Texture->GetDesc().IsTextureCube())
428     Объявляет — uint32 D3DFace = GetD3D12CubeFace(InFlags.GetCubeFace());
429     Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), InFlags.GetArrayIndex() * 6 + D3DFace, TextureRHI->GetNumMips())
431   Иначе
433     Объявляет — const bool bIsTextureArray = Texture->GetDesc().IsTextureArray();
434     Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), bIsTextureArray ? InFlags.GetArrayIndex() : 0, TextureRHI->GetNumMips())
437   Объявляет — const bool bSubrect = (Rect.left != 0 || Rect.top != 0 || Rect.right != SourceDesc.Width || Rect.bottom != SourceDesc.Height);
439   Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT DestFootprint{};
440   Записывает в DestFootprint.Footprint.Depth значение 1
441   Записывает в DestFootprint.Footprint.Height значение SourceDesc.Height
442   Записывает в DestFootprint.Footprint.Width значение SourceDesc.Width
443   Записывает в DestFootprint.Footprint.Format значение DestFormat
444   Записывает в DestFootprint.Footprint.RowPitch значение XBytesAligned
445   Вызывает check((DestFootprint.Footprint.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT) == 0)
447   Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(TempTexture2D->GetResource(), DestFootprint);
448   Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(Texture->GetResource()->GetResource(), Subresource);
451   Записывает в ReadbackHeapDesc значение DestFootprint
454   Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc, EResourceTransitionFlags::IgnoreAfterState))
456   Вызывает RHICmdList.EnqueueLambda( [Texture, GPUIndex, Rect, bSubrect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture2D = CopyTemp(TempTexture2D)](FRHICommandList& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); //FScopedResourceBarrier ScopeResourceBarrierSource(Context, Texture->GetResource(), &Texture->ResourceLocation, D3D12_RESOURCE_STATE_COPY_SOURCE, SourceCopyLocation.SubresourceIndex); Context.FlushResourceBarriers(); // Upload heap doesn't need to transition const D3D12_BOX* RectPtr = nullptr; // API prefers NULL for entire texture. if (bSubrect) { // ..Sub rectangle required, use the D3D12_BOX. RectPtr = &Rect; } Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, RectPtr, Texture->GetFormat(), TempTexture2D->GetName(), // DestName Texture->GetName() // SourceName ); Context.UpdateResidency(Texture->GetResource()); Context.UpdateResidency(TempTexture2D); })
487   Вызывает RHICmdList.TransitionInternal(FRHITransitionInfo(TextureRHI, ERHIAccess::CopySrc, ERHIAccess::Unknown, EResourceTransitionFlags::IgnoreAfterState))
491   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
493   Возвращает TempTexture2D
```

<a id="sym-1268547"></a>

## FD3D12DynamicRHI::GetStagingTexture::__anona3705c680302

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 458 · function

```
FD3D12DynamicRHI::GetStagingTexture::__anona3705c680302(FRHICommandList& ExecutingCmdList)
```

Лямбда AST · строки 458–485

```
457 Захват лямбды — [Texture, GPUIndex, Rect, bSubrect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture2D = CopyTemp(TempTexture2D)]
459 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
462 Вызывает Context.FlushResourceBarriers()
465 Объявляет — const D3D12_BOX* RectPtr = nullptr;
466 Если (bSubrect)
469   Записывает в RectPtr значение &Rect
472 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, RectPtr, Texture->GetFormat(), TempTexture2D->GetName(), // DestName Texture->GetName() // SourceName )
483 Вызывает Context.UpdateResidency(Texture->GetResource())
484 Вызывает Context.UpdateResidency(TempTexture2D)
```

<a id="sym-1268548"></a>

## FD3D12DynamicRHI::ReadSurfaceDataNoMSAARaw

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 497 · function

```
void FD3D12DynamicRHI::ReadSurfaceDataNoMSAARaw(FRHITexture * TextureRHI,FIntRect InRect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 497–546

```
499 Объявляет — const uint32 GPUIndex = InFlags.GetGPUIndex();
501 Объявляет — const uint32 SizeX = InRect.Width();
502 Объявляет — const uint32 SizeY = InRect.Height();
505 Объявляет — FIntRect StagingRect;
506 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT readBackHeapDesc;
507 Объявляет — TRefCountPtr<FD3D12Resource> TempTexture2D = GetStagingTexture(TextureRHI, InRect, StagingRect, InFlags, readBackHeapDesc, GPUIndex);
509 Объявляет — uint32 BytesPerPixel = GPixelFormats[TextureRHI->GetFormat()].BlockBytes;
512 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * BytesPerPixel)
514 Объявляет — uint32 BytesPerLine = BytesPerPixel * InRect.Width();
515 Объявляет — const uint32 XBytesAligned = Align((uint32)readBackHeapDesc.Footprint.Width * BytesPerPixel, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
516 Объявляет — uint64 SrcStart = readBackHeapDesc.Offset + StagingRect.Min.X * BytesPerPixel + StagingRect.Min.Y * XBytesAligned;
519 Объявляет — void* pData;
520 Объявляет — D3D12_RANGE ReadRange = { SrcStart, SrcStart + XBytesAligned * (SizeY - 1) + BytesPerLine };
521 Вызывает VERIFYD3D12RESULT(TempTexture2D->GetResource()->Map(0, &ReadRange, &pData))
523 Объявляет — uint8* DestPtr = OutData.GetData();
524 Объявляет — uint8* SrcPtr = (uint8*)pData + SrcStart;
525 Цикл — for (uint32 Y = 0; Y < SizeY; Y++)
527   Вызывает memcpy(DestPtr, SrcPtr, BytesPerLine)
528   Обновляет DestPtr операцией += с BytesPerLine
529   Обновляет SrcPtr операцией += с XBytesAligned
532 Вызывает TempTexture2D->GetResource()->Unmap(0, nullptr)
534 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
537   Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, GPUIndex);
538   Если (TempTexture2D != Texture->GetResource())
540     Вызывает check(TempTexture2D.GetRefCount() == 1)
543     Вызывает MemoryTrace_Free(TempTexture2D->GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1268549"></a>

## FD3D12DynamicRHI::RHIReadSurfaceData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 548 · function

```
void FD3D12DynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 548–589

```
550 Объявляет — TArray<uint8> OutDataRaw;
552 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, InFlags.GetGPUIndex());
555 Объявляет — D3D12_RESOURCE_DESC const& TextureDesc = Texture->GetResource()->GetDesc();
557 Вызывает check(TextureDesc.SampleDesc.Count >= 1)
559 Если (TextureDesc.SampleDesc.Count == 1)
561   Вызывает ReadSurfaceDataNoMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
563 Иначе
565   Вызывает ReadSurfaceDataMSAARaw(TextureRHI, InRect, OutDataRaw, InFlags)
568 Объявляет — const uint32 SizeX = InRect.Width() * TextureDesc.SampleDesc.Count;
569 Объявляет — const uint32 SizeY = InRect.Height();
572 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
574 Объявляет — uint32 BytesPerPixel = D3D12RT_ComputeBytesPerPixel(TextureDesc.Format);
575 Объявляет — uint32 SrcPitch = SizeX * BytesPerPixel;
580 Объявляет — EPixelFormat Format = TextureRHI->GetFormat();
581 Вызывает check( GPixelFormats[Format].PlatformFormat == TextureDesc.Format )
582 Вызывает check( GPixelFormats[Format].BlockBytes == D3D12RT_ComputeBytesPerPixel(TextureDesc.Format) )
584 Если ( ! ConvertRAWSurfaceDataToFLinearColor(Format, SizeX, SizeY, OutDataRaw.GetData(), SrcPitch, OutData.GetData(), InFlags) )
586   Вызывает checkf(0, TEXT("Unsupported surface format!"))
587   Вызывает OutData.Empty()
```

<a id="sym-1268550"></a>

## FD3D12DynamicRHI::RHIReadSurfaceData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 591 · function

```
void FD3D12DynamicRHI::RHIReadSurfaceData(FRHITexture * InRHITexture,FIntRect InRect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 591–668

```
593 Если ( InRect.Width() == 0 || InRect.Height() == 0 )
595   Вызывает OutData.Empty()
596   Завершает вызов без значения
599 Если (!ensure(InRHITexture))
601   Вызывает OutData.SetNumUninitialized(InRect.Width() * InRect.Height())
602   Вызывает FMemory::Memzero(OutData.GetData(), sizeof(FColor) * OutData.Num())
603   Завершает вызов без значения
606 Объявляет — const uint32 GPUIndex = InFlags.GetGPUIndex();
607 Объявляет — TArray<uint8> OutDataRaw;
610 Объявляет — FD3D12Texture* DestTexture2D = FD3D12CommandContext::RetrieveTexture(InRHITexture, GPUIndex);
613 Объявляет — FD3D12ResourceDesc const& TextureDesc = DestTexture2D->GetResource()->GetDesc();
615 Вызывает check(TextureDesc.SampleDesc.Count >= 1)
617 Если (TextureDesc.SampleDesc.Count == 1)
619   Вызывает ReadSurfaceDataNoMSAARaw(DestTexture2D, InRect, OutDataRaw, InFlags)
621 Иначе
623   Вызывает ReadSurfaceDataMSAARaw(DestTexture2D, InRect, OutDataRaw, InFlags)
626 Объявляет — const uint32 SizeX = InRect.Width() * TextureDesc.SampleDesc.Count;
627 Объявляет — const uint32 SizeY = InRect.Height();
630 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
633 Объявляет — EPixelFormat PixelFormat = DestTexture2D->GetFormat();
635 Вызывает check( PixelFormat != PF_Unknown )
636 Вызывает check( PixelFormat == TextureDesc.PixelFormat || TextureDesc.PixelFormat == PF_Unknown )
638 Объявляет — const FPixelFormatInfo & FormatInfo = GPixelFormats[PixelFormat];
640 Объявляет — uint32 BytesPerPixel = FormatInfo.BlockBytes;
641 Объявляет — uint32 SrcPitch = SizeX * BytesPerPixel;
646 Объявляет — DXGI_FORMAT DXGIFormat = TextureDesc.Format;
648 Если ( DXGIFormat == DXGI_FORMAT_UNKNOWN )
652   Записывает в DXGIFormat значение (DXGI_FORMAT) FormatInfo.PlatformFormat
654 Иначе
657   Вызывает check( ConvertTypelessToUnorm((DXGI_FORMAT)FormatInfo.PlatformFormat) == ConvertTypelessToUnorm(DXGIFormat) )
658   Вызывает check( FormatInfo.BlockBytes == D3D12RT_ComputeBytesPerPixel(DXGIFormat) )
663 Если ( ! ConvertDXGIToFColor(DXGIFormat, SizeX, SizeY, OutDataRaw.GetData(), SrcPitch, OutData.GetData(), InFlags) )
665   Вызывает checkf(0, TEXT("Unsupported surface format!"))
666   Вызывает OutData.Empty()
```

<a id="sym-1268551"></a>

## FD3D12DynamicRHI::ReadSurfaceDataMSAARaw

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 670 · function

```
void FD3D12DynamicRHI::ReadSurfaceDataMSAARaw(FRHITexture * TextureRHI,FIntRect InRect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 670–848

```
672 Объявляет — const uint32 GPUIndex = InFlags.GetGPUIndex();
673 Объявляет — FD3D12Device* Device = GetRHIDevice(GPUIndex);
674 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
675 Объявляет — const FRHIGPUMask NodeMask = Device->GetGPUMask();
677 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, GPUIndex);
679 Объявляет — const uint32 SizeX = InRect.Width();
680 Объявляет — const uint32 SizeY = InRect.Height();
683 Объявляет — D3D12_RESOURCE_DESC const& TextureDesc = Texture->GetResource()->GetDesc();
685 Объявляет — uint32 BytesPerPixel = D3D12RT_ComputeBytesPerPixel(TextureDesc.Format);
687 Объявляет — const uint32 NumSamples = TextureDesc.SampleDesc.Count;
690 Объявляет — D3D12_BOX Rect;
691 Записывает в Rect.left значение InRect.Min.X
692 Записывает в Rect.top значение InRect.Min.Y
693 Записывает в Rect.right значение InRect.Max.X
694 Записывает в Rect.bottom значение InRect.Max.Y
695 Записывает в Rect.back значение 1
696 Записывает в Rect.front значение 0
699 Объявляет — D3D12_RESOURCE_DESC NonMSAADesc;
700 Вызывает ZeroMemory(&NonMSAADesc, sizeof(NonMSAADesc))
701 Записывает в NonMSAADesc.Dimension значение D3D12_RESOURCE_DIMENSION_TEXTURE2D
702 Записывает в NonMSAADesc.Width значение SizeX
703 Записывает в NonMSAADesc.Height значение SizeY
704 Записывает в NonMSAADesc.MipLevels значение 1
705 Записывает в NonMSAADesc.DepthOrArraySize значение 1
706 Записывает в NonMSAADesc.Format значение TextureDesc.Format
707 Записывает в NonMSAADesc.SampleDesc.Count значение 1
708 Записывает в NonMSAADesc.SampleDesc.Quality значение 0
709 Записывает в NonMSAADesc.Flags значение D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET
710 Объявляет — TRefCountPtr<FD3D12Resource> NonMSAATexture2D;
712 Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_DEFAULT, NodeMask.GetNative(), NodeMask.GetNative());
713 Вызывает VERIFYD3D12RESULT( Adapter->CreateCommittedResource( NonMSAADesc, NodeMask, HeapProps, ED3D12Access::RTV, nullptr, NonMSAATexture2D.GetInitReference(), nullptr))
723 Объявляет — FD3D12ResourceLocation ResourceLocation(Device);
724 Вызывает ResourceLocation.AsStandAlone(NonMSAATexture2D)
726 Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc = {};
729 Записывает в RTVDesc.Format значение ConvertTypelessToUnorm(NonMSAADesc.Format)
731 Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2D
732 Записывает в RTVDesc.Texture2D.MipSlice значение 0
734 Объявляет — FD3D12RenderTargetView NonMSAARTV(Device, nullptr);
735 Вызывает NonMSAARTV.CreateView(&ResourceLocation, RTVDesc)
738 Объявляет — TRefCountPtr<FD3D12Resource> StagingTexture2D;
740 Объявляет — const uint32 PlaneSlice = 0;
741 Объявляет — const DXGI_FORMAT DestFormat = GetPlaneFormat(TextureDesc.Format, PlaneSlice);
743 Объявляет — const uint32 BlockBytes = D3D12RT_ComputeBytesPerPixel(DestFormat);
744 Объявляет — const uint32 XBytesAligned = Align(SizeX * BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
745 Объявляет — const uint32 MipBytesAligned = XBytesAligned * SizeY;
746 Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, NodeMask, NodeMask, MipBytesAligned, StagingTexture2D.GetInitReference(), nullptr))
749 Объявляет — uint32 Subresource = 0;
750 Если (Texture->GetDesc().IsTextureCube())
752   Объявляет — uint32 D3DFace = GetD3D12CubeFace(InFlags.GetCubeFace());
753   Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), InFlags.GetArrayIndex() * 6 + D3DFace, TextureRHI->GetNumMips())
755 Иначе
757   Объявляет — const bool bIsTextureArray = Texture->GetDesc().IsTextureArray();
758   Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), bIsTextureArray ? InFlags.GetArrayIndex() : 0, TextureRHI->GetNumMips())
763 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT DestFootprint{};
764 Записывает в DestFootprint.Footprint.Depth значение 1
765 Записывает в DestFootprint.Footprint.Height значение SizeY
766 Записывает в DestFootprint.Footprint.Width значение SizeX
767 Записывает в DestFootprint.Footprint.Format значение DestFormat
768 Записывает в DestFootprint.Footprint.RowPitch значение XBytesAligned
769 Вызывает check((DestFootprint.Footprint.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT) == 0)
771 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(StagingTexture2D->GetResource(), DestFootprint);
772 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(NonMSAATexture2D->GetResource(), Subresource);
775 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * NumSamples * BytesPerPixel)
777 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
780 Цикл — for (uint32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
782   Вызывает RHICmdList.EnqueueLambda( [Texture, GPUIndex, SampleIndex, InRect, Rect, NonMSAADesc, NonMSAATexture2D, NonMSAARTV, StagingTexture2D, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation)](FRHICommandListBase& ExecutingCmdList) mutable { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); // Resolve the sample to the non-MSAA render target. Context.ResolveTextureUsingShader<FResolveSingleSamplePS>( ResourceCast(Texture->GetTexture2D()), NULL, &NonMSAARTV, NULL, NonMSAADesc, FResolveRect(InRect.Min.X, InRect.Min.Y, InRect.Max.X, InRect.Max.Y), FResolveRect(0, 0, InRect.Width(), InRect.Height()), SampleIndex ); FScopedResourceBarrier ScopeResourceBarrierSource( Context, NonMSAATexture2D, ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex); // Upload heap doesn't need to transition // Copy the resolved sample data to the staging texture. Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), StagingTexture2D->GetName(), // DestName Texture->GetName() // SourceName ); Context.UpdateResidency(StagingTexture2D); Context.UpdateResidency(NonMSAATexture2D); })
823   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
826   Объявляет — void* pData;
827   Вызывает VERIFYD3D12RESULT(StagingTexture2D->GetResource()->Map(0, nullptr, &pData))
830   Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; Y++)
832     Объявляет — uint8* SrcPtr = (uint8*)pData + (Y - InRect.Min.Y) * XBytesAligned + InRect.Min.X * BytesPerPixel;
833     Объявляет — uint8* DestPtr = &OutData[(Y - InRect.Min.Y) * SizeX * NumSamples * BytesPerPixel + SampleIndex * BytesPerPixel];
835     Цикл — for (int32 X = InRect.Min.X; X < InRect.Max.X; X++)
837       Цикл — for (uint32 i = 0; i < BytesPerPixel; ++i)
839         Записывает в *DestPtr++ значение *SrcPtr++
842       Обновляет DestPtr операцией += с (NumSamples - 1) * BytesPerPixel
846   Вызывает StagingTexture2D->GetResource()->Unmap(0, nullptr)
```

<a id="sym-1268552"></a>

## FD3D12DynamicRHI::ReadSurfaceDataMSAARaw::__anona3705c680402

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 784 · function

```
FD3D12DynamicRHI::ReadSurfaceDataMSAARaw::__anona3705c680402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 784–820

```
783 Захват лямбды — [Texture, GPUIndex, SampleIndex, InRect, Rect, NonMSAADesc, NonMSAATexture2D, NonMSAARTV, StagingTexture2D, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation)]
785 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
788 Вызывает Context.ResolveTextureUsingShader<FResolveSingleSamplePS>( ResourceCast(Texture->GetTexture2D()), NULL, &NonMSAARTV, NULL, NonMSAADesc, FResolveRect(InRect.Min.X, InRect.Min.Y, InRect.Max.X, InRect.Max.Y), FResolveRect(0, 0, InRect.Width(), InRect.Height()), SampleIndex )
799 Объявляет — FScopedResourceBarrier ScopeResourceBarrierSource( Context, NonMSAATexture2D, ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex);
807 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), StagingTexture2D->GetName(), // DestName Texture->GetName() // SourceName )
818 Вызывает Context.UpdateResidency(StagingTexture2D)
819 Вызывает Context.UpdateResidency(NonMSAATexture2D)
```

<a id="sym-1268553"></a>

## FD3D12DynamicRHI::RHIMapStagingSurface

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 850 · function

```
void FD3D12DynamicRHI::RHIMapStagingSurface(FRHITexture * TextureRHI,FRHIGPUFence * FenceRHI,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

AST · строки 850–888

```
852 Объявляет — FD3D12Texture* DestTexture = ResourceCast(TextureRHI, GPUIndex);
854 Вызывает check(DestTexture)
855 Объявляет — FD3D12Resource* Texture = DestTexture->GetResource();
857 Объявляет — DXGI_FORMAT Format = (DXGI_FORMAT)GPixelFormats[DestTexture->GetFormat()].PlatformFormat;
859 Объявляет — uint32 BytesPerPixel = D3D12RT_ComputeBytesPerPixel(Format);
861 Если (FenceRHI && !FenceRHI->Poll())
863   Вызывает ResourceCast(FenceRHI)->Wait(FRHICommandListImmediate::Get(), FRHIGPUMask::FromIndex(GPUIndex))
866 Объявляет — void* pData;
867 Объявляет — D3D12_RANGE ReadRange = { 0, Texture->GetDesc().Width };
869 Вызывает VERIFYD3D12RESULT_EX( Texture->GetResource()->Map(0, &ReadRange, &pData), GetAdapter().GetD3DDevice() )
874 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT ReadBackHeapDesc;
875 Вызывает DestTexture->GetReadBackHeapDesc(ReadBackHeapDesc, 0)
876 Записывает в OutData значение pData
877 Записывает в OutWidth значение ReadBackHeapDesc.Footprint.RowPitch / BytesPerPixel
878 Записывает в OutHeight значение ReadBackHeapDesc.Footprint.Height
881 Если (ReadBackHeapDesc.Footprint.Format != DXGI_FORMAT_UNKNOWN)
883   Вызывает check(OutWidth != 0)
884   Вызывает check(OutHeight != 0)
887 Вызывает check(OutData)
```

<a id="sym-1268554"></a>

## FD3D12DynamicRHI::RHIUnmapStagingSurface

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 890 · function

```
void FD3D12DynamicRHI::RHIUnmapStagingSurface(FRHITexture * TextureRHI,uint32 GPUIndex)
```

AST · строки 890–897

```
892 Объявляет — FD3D12Texture* DestTexture = ResourceCast(TextureRHI, GPUIndex);
894 Объявляет — ID3D12Resource* Texture = DestTexture->GetResource()->GetResource();
896 Вызывает Texture->Unmap(0, nullptr)
```

<a id="sym-1268555"></a>

## FD3D12DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 899 · function

```
void FD3D12DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 899–905

```
901 Объявляет — FReadSurfaceDataFlags ReadFlags(RCM_MinMax, CubeFace);
902 Вызывает ReadFlags.SetArrayIndex(ArrayIndex)
903 Вызывает ReadFlags.SetMip(MipIndex)
904 Вызывает RHIReadSurfaceFloatData(TextureRHI, InRect, OutData, ReadFlags)
```

<a id="sym-1268556"></a>

## FD3D12DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 907 · function

```
void FD3D12DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 907–1031

```
909 Объявляет — const uint32 GPUIndex = InFlags.GetGPUIndex();
910 Объявляет — FD3D12Device* Device = GetRHIDevice(GPUIndex);
911 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
912 Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
914 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, GPUIndex);
916 Объявляет — const uint32 SizeX = InRect.Width();
917 Объявляет — const uint32 SizeY = InRect.Height();
920 Объявляет — D3D12_RESOURCE_DESC const& TextureDesc = Texture->GetResource()->GetDesc();
922 Если ( ! ensure(TextureDesc.Format == GPixelFormats[PF_FloatRGBA].PlatformFormat) )
924   Вызывает OutData.Empty()
925   Завершает вызов без значения
929 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
932 Объявляет — D3D12_BOX Rect;
933 Записывает в Rect.left значение InRect.Min.X
934 Записывает в Rect.top значение InRect.Min.Y
935 Записывает в Rect.right значение InRect.Max.X
936 Записывает в Rect.bottom значение InRect.Max.Y
937 Записывает в Rect.back значение 1
938 Записывает в Rect.front значение 0
941 Объявляет — TRefCountPtr<FD3D12Resource> TempTexture2D;
943 Объявляет — const uint32 PlaneSlice = 0;
944 Объявляет — const DXGI_FORMAT DestFormat = GetPlaneFormat(TextureDesc.Format, PlaneSlice);
946 Объявляет — const uint32 BlockBytes = D3D12RT_ComputeBytesPerPixel(DestFormat);
947 Объявляет — const uint32 XBytesAligned = Align((uint32)TextureDesc.Width * BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
948 Объявляет — const uint32 MipBytesAligned = XBytesAligned * TextureDesc.Height;
949 Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Node, Node, MipBytesAligned, TempTexture2D.GetInitReference(), nullptr))
952 Объявляет — bool bIsTextureCube = Texture->GetDesc().IsTextureCube();
955 Объявляет — uint32 Subresource = 0;
956 Если (bIsTextureCube)
958   Объявляет — uint32 D3DFace = GetD3D12CubeFace(InFlags.GetCubeFace());
959   Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), InFlags.GetArrayIndex() * 6 + D3DFace, TextureDesc.MipLevels)
961 Иначе
963   Объявляет — const bool bIsTextureArray = Texture->GetDesc().IsTextureArray();
964   Записывает в Subresource значение CalcSubresource(InFlags.GetMip(), bIsTextureArray ? InFlags.GetArrayIndex() : 0, TextureDesc.MipLevels)
967 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT DestFootprint{};
968 Записывает в DestFootprint.Footprint.Depth значение 1
969 Записывает в DestFootprint.Footprint.Height значение TextureDesc.Height
970 Записывает в DestFootprint.Footprint.Width значение TextureDesc.Width
971 Записывает в DestFootprint.Footprint.Format значение DestFormat
972 Записывает в DestFootprint.Footprint.RowPitch значение XBytesAligned
973 Вызывает check((DestFootprint.Footprint.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT) == 0)
975 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(TempTexture2D->GetResource(), DestFootprint);
976 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(Texture->GetResource()->GetResource(), Subresource);
978 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
979 Вызывает RHICmdList.EnqueueLambda( [Texture, GPUIndex, Rect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture2D = CopyTemp(TempTexture2D)](FRHICommandListBase& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FScopedResourceBarrier ConditionalScopeResourceBarrier( Context, Texture->GetResource(), ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex); // Don't need to transition upload heaps Context.FlushResourceBarriers(); Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), TempTexture2D->GetName(), // DestName Texture->GetName() // SourceName ); Context.UpdateResidency(Texture->GetResource()); Context.UpdateResidency(TempTexture2D); })
1008 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1011 Объявляет — void* pData;
1012 Объявляет — D3D12_RANGE Range = { 0, MipBytesAligned };
1013 Вызывает VERIFYD3D12RESULT(TempTexture2D->GetResource()->Map(0, &Range, &pData))
1015 Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; Y++)
1017   Объявляет — FFloat16Color* SrcPtr = (FFloat16Color*)((uint8*)pData + (Y - InRect.Min.Y) * XBytesAligned);
1018   Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX;
1019   Вызывает check(Index + ((int32)SizeX - 1) < OutData.Num())
1020   Объявляет — FFloat16Color* DestColor = &OutData[Index];
1021   Объявляет — FFloat16* DestPtr = (FFloat16*)(DestColor);
1022   Вызывает FMemory::Memcpy(DestPtr, SrcPtr, SizeX * sizeof(FFloat16) * 4)
1025 Вызывает TempTexture2D->GetResource()->Unmap(0, nullptr)
1027 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
1029   Вызывает MemoryTrace_Free(TempTexture2D->GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1268557"></a>

## FD3D12DynamicRHI::RHIReadSurfaceFloatData::__anona3705c680502

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 981 · function

```
FD3D12DynamicRHI::RHIReadSurfaceFloatData::__anona3705c680502(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 981–1005

```
980 Захват лямбды — [Texture, GPUIndex, Rect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture2D = CopyTemp(TempTexture2D)]
982 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
984 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrier( Context, Texture->GetResource(), ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex);
991 Вызывает Context.FlushResourceBarriers()
992 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), TempTexture2D->GetName(), // DestName Texture->GetName() // SourceName )
1003 Вызывает Context.UpdateResidency(Texture->GetResource())
1004 Вызывает Context.UpdateResidency(TempTexture2D)
```

<a id="sym-1268558"></a>

## FD3D12DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 1033 · function

```
void FD3D12DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 1033–1036

```
1035 Вызывает RHIRead3DSurfaceFloatData(TextureRHI, InRect, ZMinMax, OutData, FReadSurfaceDataFlags(RCM_MinMax))
```

<a id="sym-1268559"></a>

## FD3D12DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 1038 · function

```
void FD3D12DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 1038–1195

```
1040 Объявляет — const uint32 GPUIndex = InFlags.GetGPUIndex();
1041 Объявляет — FD3D12Device* Device = GetRHIDevice(GPUIndex);
1042 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
1043 Объявляет — const FRHIGPUMask Node = Device->GetGPUMask();
1045 Объявляет — FD3D12Texture* Texture = GetD3D12TextureFromRHITexture(TextureRHI, GPUIndex);
1047 Объявляет — const uint32 SizeX = InRect.Width();
1048 Объявляет — const uint32 SizeY = InRect.Height();
1049 Объявляет — const uint32 SizeZ = ZMinMax.Y - ZMinMax.X;
1052 Объявляет — D3D12_RESOURCE_DESC const& TextureDesc = Texture->GetResource()->GetDesc();
1053 Объявляет — bool bIsRGBAFmt = TextureDesc.Format == GPixelFormats[PF_FloatRGBA].PlatformFormat;
1054 Объявляет — bool bIsR16FFmt = TextureDesc.Format == GPixelFormats[PF_R16F].PlatformFormat;
1055 Объявляет — bool bIsR32FFmt = TextureDesc.Format == GPixelFormats[PF_R32_FLOAT].PlatformFormat;
1056 Если ( ! ensure(bIsRGBAFmt || bIsR16FFmt || bIsR32FFmt) )
1058   Вызывает OutData.Empty()
1059   Завершает вызов без значения
1063 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * SizeZ)
1066 Объявляет — D3D12_BOX Rect;
1067 Записывает в Rect.left значение InRect.Min.X
1068 Записывает в Rect.top значение InRect.Min.Y
1069 Записывает в Rect.right значение InRect.Max.X
1070 Записывает в Rect.bottom значение InRect.Max.Y
1071 Записывает в Rect.back значение ZMinMax.Y
1072 Записывает в Rect.front значение ZMinMax.X
1075 Объявляет — TRefCountPtr<FD3D12Resource> TempTexture3D;
1076 Объявляет — const uint32 BlockBytes = GPixelFormats[TextureRHI->GetFormat()].BlockBytes;
1077 Объявляет — const uint32 XBytesAligned = Align(TextureDesc.Width * BlockBytes, FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
1078 Объявляет — const uint32 DepthBytesAligned = XBytesAligned * TextureDesc.Height;
1079 Объявляет — const uint32 MipBytesAligned = DepthBytesAligned * TextureDesc.DepthOrArraySize;
1080 Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer(D3D12_HEAP_TYPE_READBACK, Node, Node, MipBytesAligned, TempTexture3D.GetInitReference(), nullptr))
1083 Объявляет — uint32 Subresource = 0;
1084 Объявляет — uint32 BytesPerPixel = D3D12RT_ComputeBytesPerPixel(TextureDesc.Format);
1085 Объявляет — D3D12_SUBRESOURCE_FOOTPRINT DestSubresource;
1086 Записывает в DestSubresource.Depth значение TextureDesc.DepthOrArraySize
1087 Записывает в DestSubresource.Height значение TextureDesc.Height
1088 Записывает в DestSubresource.Width значение TextureDesc.Width
1089 Записывает в DestSubresource.Format значение TextureDesc.Format
1090 Записывает в DestSubresource.RowPitch значение XBytesAligned
1091 Вызывает check(DestSubresource.RowPitch % FD3D12_TEXTURE_DATA_PITCH_ALIGNMENT == 0)
1093 Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT PlacedTexture3D = { 0 };
1094 Записывает в PlacedTexture3D.Offset значение 0
1095 Записывает в PlacedTexture3D.Footprint значение DestSubresource
1097 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(TempTexture3D->GetResource(), PlacedTexture3D);
1098 Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(Texture->GetResource()->GetResource(), Subresource);
1100 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1101 Вызывает RHICmdList.EnqueueLambda( [Texture, GPUIndex, Rect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture3D = CopyTemp(TempTexture3D)](FRHICommandListBase& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); FScopedResourceBarrier ConditionalScopeResourceBarrier( Context, Texture->GetResource(), ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex); // Don't need to transition upload heaps Context.FlushResourceBarriers(); Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), TempTexture3D->GetName(), // DestName Texture->GetName() // SourceName ); Context.UpdateResidency(Texture->GetResource()); Context.UpdateResidency(TempTexture3D); })
1130 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
1133 Объявляет — void* pData;
1134 Вызывает VERIFYD3D12RESULT(TempTexture3D->GetResource()->Map(0, nullptr, &pData))
1137 Если (bIsRGBAFmt)
1140   Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
1142     Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
1144       Объявляет — const FFloat16Color* SrcPtr = (const FFloat16Color*)((const uint8*)pData + (Y - InRect.Min.Y) * XBytesAligned + (Z - ZMinMax.X) * DepthBytesAligned);
1145       Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY;
1146       Вызывает check(Index < OutData.Num())
1147       Объявляет — FFloat16Color* DestPtr = &OutData[Index];
1148       Вызывает FMemory::Memcpy(DestPtr, SrcPtr, SizeX * sizeof(FFloat16Color))
1152 Иначе
1152   Если (bIsR16FFmt)
1155     Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
1157       Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
1159         Объявляет — const FFloat16* SrcPtr = (const FFloat16*)((const uint8*)pData + (Y - InRect.Min.Y) * XBytesAligned + (Z - ZMinMax.X) * DepthBytesAligned);
1160         Цикл — for (int32 X = InRect.Min.X; X < InRect.Max.X; ++X)
1162           Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY + X;
1163           Вызывает check(Index < OutData.Num())
1164           Записывает в OutData[Index].R значение SrcPtr[X]
1165           Записывает в OutData[Index].A значение FFloat16(1.0f)
1170   Иначе
1170     Если (bIsR32FFmt)
1173       Цикл — for (int32 Z = ZMinMax.X; Z < ZMinMax.Y; ++Z)
1175         Цикл — for (int32 Y = InRect.Min.Y; Y < InRect.Max.Y; ++Y)
1177           Объявляет — const float* SrcPtr = (const float*)((const uint8*)pData + (Y - InRect.Min.Y) * XBytesAligned + (Z - ZMinMax.X) * DepthBytesAligned);
1178           Цикл — for (int32 X = InRect.Min.X; X < InRect.Max.X; ++X)
1180             Объявляет — int32 Index = (Y - InRect.Min.Y) * SizeX + (Z - ZMinMax.X) * SizeX * SizeY + X;
1181             Вызывает check(Index < OutData.Num())
1182             Записывает в OutData[Index].R значение FFloat16(SrcPtr[X])
1183             Записывает в OutData[Index].A значение FFloat16(1.0f)
1188     Иначе
1191       Вызывает check(0)
1194 Вызывает TempTexture3D->GetResource()->Unmap(0, nullptr)
```

<a id="sym-1268560"></a>

## FD3D12DynamicRHI::RHIRead3DSurfaceFloatData::__anona3705c680602

Source/Runtime/D3D12RHI/Private/D3D12RenderTarget.cpp, строка 1103 · function

```
FD3D12DynamicRHI::RHIRead3DSurfaceFloatData::__anona3705c680602(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 1103–1127

```
1102 Захват лямбды — [Texture, GPUIndex, Rect, DestCopyLocation = MoveTemp(DestCopyLocation), SourceCopyLocation = MoveTemp(SourceCopyLocation), TempTexture3D = CopyTemp(TempTexture3D)]
1104 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
1106 Объявляет — FScopedResourceBarrier ConditionalScopeResourceBarrier( Context, Texture->GetResource(), ED3D12Access::CopySrc, SourceCopyLocation.SubresourceIndex);
1113 Вызывает Context.FlushResourceBarriers()
1114 Вызывает Context.CopyTextureRegionChecked( &DestCopyLocation, 0, 0, 0, Texture->GetFormat(), &SourceCopyLocation, &Rect, Texture->GetFormat(), TempTexture3D->GetName(), // DestName Texture->GetName() // SourceName )
1125 Вызывает Context.UpdateResidency(Texture->GetResource())
1126 Вызывает Context.UpdateResidency(TempTexture3D)
```

<a id="sym-1268561"></a>

## D3DX12Residency::Initialize

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 56 · function

```
void D3DX12Residency::Initialize(FD3D12ResidencyHandle & Object,ID3D12Pageable * pResource,uint64 ObjectSize,class FD3D12GPUObject * GPUObject)
```

AST · строки 56–65

```
58 Если (GEnableResidencyManagement)
60   Ветка препроцессора — #if DO_CHECK
61     Записывает в Object.GPUObject значение GPUObject
63   Вызывает Object.Initialize(pResource, ObjectSize, 0, GD3D12StartResourceResident ? ManagedObject::RESIDENCY_STATUS::RESIDENT : ManagedObject::RESIDENCY_STATUS::EVICTED)
```

<a id="sym-1268562"></a>

## D3DX12Residency::IsInitialized

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 68 · function

```
bool D3DX12Residency::IsInitialized(FD3D12ResidencyHandle & Object)
```

AST · строки 68–75

```
70 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
71   Возвращает GEnableResidencyManagement && Object.IsInitialized()
72   Ветка препроцессора — #else
73     Возвращает false
```

<a id="sym-1268563"></a>

## D3DX12Residency::IsInitialized

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 77 · function

```
bool D3DX12Residency::IsInitialized(FD3D12ResidencyHandle * pObject)
```

AST · строки 77–84

```
79 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
80   Возвращает GEnableResidencyManagement && pObject && IsInitialized(*pObject)
81   Ветка препроцессора — #else
82     Возвращает false
```

<a id="sym-1268564"></a>

## D3DX12Residency::BeginTrackingObject

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 86 · function

```
void D3DX12Residency::BeginTrackingObject(ResidencyManager & ResidencyManager,FD3D12ResidencyHandle & Object)
```

AST · строки 86–94

```
88 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
89   Если (GEnableResidencyManagement)
91     Вызывает ResidencyManager.BeginTrackingObject(&Object)
```

<a id="sym-1268565"></a>

## D3DX12Residency::EndTrackingObject

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 96 · function

```
void D3DX12Residency::EndTrackingObject(ResidencyManager & ResidencyManager,FD3D12ResidencyHandle & Object)
```

AST · строки 96–104

```
98 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
99   Если (GEnableResidencyManagement)
101     Вызывает ResidencyManager.EndTrackingObject(&Object)
```

<a id="sym-1268566"></a>

## D3DX12Residency::InitializeResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 107 · function

```
void D3DX12Residency::InitializeResidencyManager(ResidencyManager & ResidencyManager,ID3D12Device * Device,uint32 GPUIndex,IDXGIAdapter3 * Adapter,uint32 MaxLatency)
```

AST · строки 107–114

```
109 Если (GEnableResidencyManagement)
111   Вызывает ResidencyManager.SetStartEvicted(!GD3D12StartResourceResident)
112   Вызывает VERIFYD3D12RESULT(ResidencyManager.Initialize(Device, GPUIndex, Adapter, MaxLatency))
```

<a id="sym-1268567"></a>

## D3DX12Residency::DestroyResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 117 · function

```
void D3DX12Residency::DestroyResidencyManager(ResidencyManager & ResidencyManager)
```

AST · строки 117–125

```
119 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
120   Если (GEnableResidencyManagement)
122     Вызывает ResidencyManager.Destroy()
```

<a id="sym-1268568"></a>

## D3DX12Residency::CreateResidencySet

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 127 · function

```
ResidencySet * D3DX12Residency::CreateResidencySet(ResidencyManager & ResidencyManager)
```

AST · строки 127–134

```
129 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
130   Возвращает GEnableResidencyManagement ? ResidencyManager.CreateResidencySet() : nullptr
131   Ветка препроцессора — #else
132     Возвращает nullptr
```

<a id="sym-1268569"></a>

## D3DX12Residency::DestroyResidencySet

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 136 · function

```
void D3DX12Residency::DestroyResidencySet(ResidencyManager & ResidencyManager,ResidencySet * pSet)
```

AST · строки 136–144

```
138 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
139   Если (GEnableResidencyManagement && pSet)
141     Вызывает ResidencyManager.DestroyResidencySet(pSet)
```

<a id="sym-1268570"></a>

## D3DX12Residency::Open

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 146 · function

```
void D3DX12Residency::Open(ResidencySet * pSet)
```

AST с фрагментами · строки 146–164

```
148 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
149   Если (GEnableResidencyManagement && pSet)
151     Объявляет — const HRESULT hr = pSet->Open();
152     Если (FAILED(hr))
154       Объявляет — FString Message;
155       Если (hr == E_FAIL)
157         Записывает в Message значение TEXT("No command list slot was available. Too many residency sets are open concurrently. \
								    Consider raising MAX_NUM_CONCURRENT_CMD_LISTS in d3dx12residency.h")
160       Вызывает VerifyD3D12Result(hr, "pSet->Open()", __FILE__, __LINE__, nullptr, Message)
```

<a id="sym-1268571"></a>

## D3DX12Residency::Close

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 166 · function

```
void D3DX12Residency::Close(ResidencySet * pSet)
```

AST · строки 166–174

```
168 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
169   Если (GEnableResidencyManagement && pSet)
171     Вызывает VERIFYD3D12RESULT(pSet->Close())
```

<a id="sym-1268572"></a>

## D3DX12Residency::Insert

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 176 · function

```
void D3DX12Residency::Insert(ResidencySet & Set,FD3D12ResidencyHandle & Object)
```

AST · строки 176–185

```
178 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
179   Если (GEnableResidencyManagement)
181     Вызывает check(Object.IsInitialized())
182     Вызывает Set.Insert(&Object)
```

<a id="sym-1268573"></a>

## D3DX12Residency::Insert

Source/Runtime/D3D12RHI/Private/D3D12Residency.h, строка 187 · function

```
void D3DX12Residency::Insert(ResidencySet & Set,FD3D12ResidencyHandle * pObject)
```

AST · строки 187–196

```
189 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
190   Если (GEnableResidencyManagement)
192     Вызывает check(pObject && pObject->IsInitialized())
193     Вызывает Set.Insert(pObject)
```

<a id="sym-1268574"></a>

## FD3D12ResourceCollection::FD3D12ResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 11 · function

```
FD3D12ResourceCollection::FD3D12ResourceCollection(FD3D12Device * InParent,FD3D12Buffer * InBuffer,TConstArrayView<FRHIResourceCollectionMember> InMembers,FD3D12ResourceCollection * FirstLinkedObject)
```

AST · строки 11–61

```
12 Инициализирует — : FRHIResourceCollection(InMembers) , FD3D12DeviceChild(InParent) , Buffer(InBuffer->GetLinkedObject(InParent->GetGPUIndex()))
16 Объявляет — const uint32 GpuIndex = InParent->GetGPUIndex();
18 Перебор — for (const FRHIResourceCollectionMember& Member : InMembers)
20   Выбор ветви — switch (Member.Type)
22     Ветка FRHIResourceCollectionMember::EType::Texture
24       Если (FRHITextureReference* TextureReferenceRHI = static_cast<FRHITexture*>(Member.Resource)->GetTextureReference())
26         Объявляет — FD3D12RHITextureReference* TextureReference = FD3D12CommandContext::RetrieveObject<FD3D12RHITextureReference>(TextureReferenceRHI, GpuIndex);
27         Вызывает AllTextureReferences.Emplace(TextureReference)
29       Иначе
31         Объявляет — FD3D12Texture* Texture = FD3D12CommandContext::RetrieveTexture(static_cast<FRHITexture*>(Member.Resource), GpuIndex);
32         Вызывает AllSrvs.Emplace(Texture->GetShaderResourceView())
35       Выходит из ближайшего цикла или switch — break;
36     Ветка FRHIResourceCollectionMember::EType::TextureReference
38       Объявляет — FD3D12RHITextureReference* TextureReference = FD3D12CommandContext::RetrieveObject<FD3D12RHITextureReference>(Member.Resource, GpuIndex);
39       Вызывает AllTextureReferences.Emplace(TextureReference)
41       Выходит из ближайшего цикла или switch — break;
42     Ветка FRHIResourceCollectionMember::EType::ShaderResourceView
44       Объявляет — FD3D12ShaderResourceView_RHI* ShaderResourceView = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(Member.Resource, GpuIndex);
45       Вызывает AllSrvs.Emplace(ShaderResourceView)
47       Выходит из ближайшего цикла или switch — break;
51 Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
52 Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
53 Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
54 Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
55 Записывает в SRVDesc.Buffer.FirstElement значение InBuffer->ResourceLocation.GetOffsetFromBaseOfResource() / 4
56 Записывает в SRVDesc.Buffer.NumElements значение UE::RHICore::CalculateResourceCollectionMemorySize(InMembers) / 4
57 Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
59 Записывает в BufferSRV значение MakeShared<FD3D12ShaderResourceView>(InParent, FirstLinkedObject ? FirstLinkedObject->BufferSRV.Get() : nullptr, ERHIDescriptorType::BufferSRV)
60 Вызывает BufferSRV->CreateView(InBuffer, SRVDesc, FD3D12ShaderResourceView::EFlags::None)
```

<a id="sym-1268575"></a>

## FD3D12ResourceCollection::~FD3D12ResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 63 · prototype

```
FD3D12ResourceCollection::~FD3D12ResourceCollection()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1268576"></a>

## FD3D12ResourceCollection::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 65 · function

```
FRHIDescriptorHandle FD3D12ResourceCollection::GetBindlessHandle() const
```

Возвращает результат BufferSRV->GetBindlessHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает BufferSRV->GetBindlessHandle()
```

<a id="sym-1268577"></a>

## FD3D12DynamicRHI::RHICreateResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 70 · function

```
FRHIResourceCollectionRef FD3D12DynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 70–82

```
72 Объявляет — FRHIBuffer* RHIBuffer = UE::RHICore::CreateResourceCollectionBuffer(RHICmdList, InMembers);
73 Объявляет — FD3D12Buffer* Buffer = ResourceCast(RHIBuffer);
75 Объявляет — FRHIViewDesc::FBufferSRV::FInitializer ViewDesc = FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Raw);
76 Объявляет — FShaderResourceViewRHIRef ShaderResourceView = RHICmdList.CreateShaderResourceView(Buffer, ViewDesc);
78 Возвращает GetAdapter().CreateLinkedObject<FD3D12ResourceCollection>(FRHIGPUMask::All(), [Buffer, InMembers](FD3D12Device* Device, FD3D12ResourceCollection* FirstLinkedObject) { return new FD3D12ResourceCollection(Device, Buffer, InMembers, FirstLinkedObject); })
```

<a id="sym-1268578"></a>

## FD3D12DynamicRHI::RHICreateResourceCollection::__anonabe3ee750102

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 79 · function

```
FD3D12DynamicRHI::RHICreateResourceCollection::__anonabe3ee750102(FD3D12Device* Device, FD3D12ResourceCollection* FirstLinkedObject)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [Buffer, InMembers]
80 Возвращает new FD3D12ResourceCollection(Device, Buffer, InMembers, FirstLinkedObject)
```

<a id="sym-1268579"></a>

## FD3D12DynamicRHI::RHIUpdateResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 84 · function

```
void FD3D12DynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 84–140

```
86 Объявляет — TConstArrayView<FRHIResourceCollectionMember> MemberUpdates = UE::RHICore::GetValidResourceCollectionUpdateList(InResourceCollection, InStartIndex, InMemberUpdates);
87 Если (MemberUpdates.IsEmpty())
89   Завершает вызов без значения
92 Объявляет — FD3D12ResourceCollection* ResourceCollection = ResourceCast(InResourceCollection);
93 Объявляет — TConstArrayView<FRHIResourceCollectionMember> CommandMemberUpdates = RHICmdList.IsTopOfPipe() ? RHICmdList.AllocArray(MemberUpdates) : MemberUpdates;
95 Вызывает RHICmdList.EnqueueLambda([ResourceCollection, InStartIndex, CommandMemberUpdates](FRHICommandListBase& RHICmdList) { const uint32 UploadSize = CommandMemberUpdates.Num() * sizeof(uint32); const uint32 DestOffset = (InStartIndex + 1) * sizeof(uint32); ResourceCollection->UpdateMembers(InStartIndex, CommandMemberUpdates); for (FD3D12Buffer::FLinkedObjectIterator BufferIt(ResourceCollection->Buffer); BufferIt; ++BufferIt) { FD3D12Buffer& Buffer = *BufferIt; FD3D12Device* Device = Buffer.GetParentDevice(); FD3D12UploadHeapAllocator& Allocator = Device->GetParentAdapter()->GetUploadHeapAllocator(Device->GetGPUIndex()); FD3D12ResourceLocation UploadResourceLocation(Device); uint32* UploadData = reinterpret_cast<uint32*>(Allocator.AllocUploadResource(UploadSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, UploadResourceLocation)); UE::RHICore::FillResourceCollectionUpdateMemory(UploadData, CommandMemberUpdates); FD3D12CommandContext& Context = FD3D12CommandContext::Get(RHICmdList, Device->GetGPUIndex()); FD3D12Resource* SourceResource = UploadResourceLocation.GetResource(); FD3D12Resource* DestResource = Buffer.ResourceLocation.GetResource(); // Clear the resource if still bound to make sure the SRVs are rebound again on next operation (and get correct resource transitions enqueued) Context.ConditionalClearShaderResource(&Buffer.ResourceLocation, EShaderParameterTypeMask::SRVMask); FScopedResourceBarrier ScopeResourceBarrierDest(Context, DestResource, ED3D12Access::CopyDest, 0); // Don't need to transition upload heaps Context.FlushResourceBarriers(); Context.UpdateResidency(DestResource); Context.UpdateResidency(SourceResource); Context.CopyBufferRegionChecked( DestResource->GetResource(), DestResource->GetName(), Buffer.ResourceLocation.GetOffsetFromBaseOfResource() + DestOffset, SourceResource->GetResource(), SourceResource->GetName(), UploadResourceLocation.GetOffsetFromBaseOfResource(), UploadSize ); Context.ConditionalSplitCommandList(); } })
```

<a id="sym-1268580"></a>

## FD3D12DynamicRHI::RHIUpdateResourceCollection::__anonabe3ee750202

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.cpp, строка 96 · function

```
FD3D12DynamicRHI::RHIUpdateResourceCollection::__anonabe3ee750202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 96–139

```
95 Захват лямбды — [ResourceCollection, InStartIndex, CommandMemberUpdates]
97 Объявляет — const uint32 UploadSize = CommandMemberUpdates.Num() * sizeof(uint32);
98 Объявляет — const uint32 DestOffset = (InStartIndex + 1) * sizeof(uint32);
100 Вызывает ResourceCollection->UpdateMembers(InStartIndex, CommandMemberUpdates)
102 Цикл — for (FD3D12Buffer::FLinkedObjectIterator BufferIt(ResourceCollection->Buffer); BufferIt; ++BufferIt)
104   Объявляет — FD3D12Buffer& Buffer = *BufferIt;
105   Объявляет — FD3D12Device* Device = Buffer.GetParentDevice();
106   Объявляет — FD3D12UploadHeapAllocator& Allocator = Device->GetParentAdapter()->GetUploadHeapAllocator(Device->GetGPUIndex());
108   Объявляет — FD3D12ResourceLocation UploadResourceLocation(Device);
109   Объявляет — uint32* UploadData = reinterpret_cast<uint32*>(Allocator.AllocUploadResource(UploadSize, D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT, UploadResourceLocation));
111   Вызывает UE::RHICore::FillResourceCollectionUpdateMemory(UploadData, CommandMemberUpdates)
113   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(RHICmdList, Device->GetGPUIndex());
115   Объявляет — FD3D12Resource* SourceResource = UploadResourceLocation.GetResource();
116   Объявляет — FD3D12Resource* DestResource = Buffer.ResourceLocation.GetResource();
119   Вызывает Context.ConditionalClearShaderResource(&Buffer.ResourceLocation, EShaderParameterTypeMask::SRVMask)
121   Объявляет — FScopedResourceBarrier ScopeResourceBarrierDest(Context, DestResource, ED3D12Access::CopyDest, 0);
124   Вызывает Context.FlushResourceBarriers()
126   Вызывает Context.UpdateResidency(DestResource)
127   Вызывает Context.UpdateResidency(SourceResource)
129   Вызывает Context.CopyBufferRegionChecked( DestResource->GetResource(), DestResource->GetName(), Buffer.ResourceLocation.GetOffsetFromBaseOfResource() + DestOffset, SourceResource->GetResource(), SourceResource->GetName(), UploadResourceLocation.GetOffsetFromBaseOfResource(), UploadSize )
137   Вызывает Context.ConditionalSplitCommandList()
```

<a id="sym-1268581"></a>

## FD3D12ResourceCollection::FD3D12ResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.h, строка 19 · prototype

```
FD3D12ResourceCollection::FD3D12ResourceCollection(FD3D12Device * InParent,FD3D12Buffer * InBuffer,TConstArrayView<FRHIResourceCollectionMember> InMembers,FD3D12ResourceCollection * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268574)

<a id="sym-1268582"></a>

## FD3D12ResourceCollection::~FD3D12ResourceCollection

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.h, строка 20 · prototype

```
FD3D12ResourceCollection::~FD3D12ResourceCollection()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268575)

<a id="sym-1268583"></a>

## FD3D12ResourceCollection::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.h, строка 22 · prototype

```
FRHIDescriptorHandle FD3D12ResourceCollection::GetBindlessHandle() const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268576)

<a id="sym-1268584"></a>

## FD3D12ResourceCollection::GetShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12ResourceCollection.h, строка 24 · function

```
FD3D12ShaderResourceView * FD3D12ResourceCollection::GetShaderResourceView() const
```

Возвращает результат BufferSRV.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает BufferSRV.Get()
```

<a id="sym-1268585"></a>

## ID3D12ResourceAllocator::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 28 · function

```
void ID3D12ResourceAllocator::AllocateTexture(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,EPixelFormat InUEFormat,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 28–59

```
41 Объявляет — FD3D12ResourceDesc Desc = InDesc;
42 Объявляет — bool b4KAligment = FD3D12Texture::CanBe4KAligned(Desc, InUEFormat);
43 Записывает в Desc.Alignment значение b4KAligment ? D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT : D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
46 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Info = FD3D12DynamicRHI::GetD3DRHI()->GetAdapter().GetDevice(GPUIndex)->GetResourceAllocationInfo(Desc);
47 Вызывает AllocateResource( GPUIndex, InHeapType, Desc, Info.SizeInBytes, Info.Alignment, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InClearValue, InName, ResourceLocation)
```

<a id="sym-1268586"></a>

## FD3D12ResourceDesc::GetCastableFormats

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 62 · function

```
TArray<DXGI_FORMAT,TInlineAllocator<4>> FD3D12ResourceDesc::GetCastableFormats() const
```

AST · строки 62–77

```
64 Объявляет — TArray<DXGI_FORMAT, TInlineAllocator<4>> Result;
66 Если (UAVPixelFormat != PF_Unknown)
69   Вызывает Result.Emplace(UE::DXGIUtilities::FindShaderResourceFormat(Format, true))
70   Вызывает Result.Emplace(UE::DXGIUtilities::FindShaderResourceFormat(Format, false))
73   Вызывает Result.Emplace((DXGI_FORMAT)GPixelFormats[UAVPixelFormat].PlatformFormat)
76 Возвращает Result
```

<a id="sym-1268587"></a>

## FD3D12Resource::FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 89 · function

```
FD3D12Resource::FD3D12Resource(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,ID3D12Resource * InResource,ED3D12Access InInitialD3D12Access,const FD3D12ResourceDesc & InDesc,FD3D12Heap * InHeap,D3D12_HEAP_TYPE InHeapType)
```

AST · строки 89–107

```
95 Инициализирует — : FD3D12Resource( ParentDevice, VisibleNodes, InResource, InInitialD3D12Access, ED3D12ResourceStateMode::Default, ED3D12Access::Unknown, InDesc, InHeap, InHeapType)
106 Пустое тело функции.
```

<a id="sym-1268588"></a>

## FD3D12Resource::FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 109 · function

```
FD3D12Resource::FD3D12Resource(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,ID3D12Resource * InResource,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,FD3D12ResourceDesc const & InDesc,FD3D12Heap * InHeap,D3D12_HEAP_TYPE InHeapType)
```

AST с фрагментами · строки 109–176

```
118 Инициализирует — : FD3D12DeviceChild(ParentDevice) , FD3D12MultiNodeGPUObject(ParentDevice->GetGPUMask(), VisibleNodes) , Resource(InResource) , Heap(InHeap) , Desc(InDesc) , HeapType(InHeapType) , PlaneCount(UE::DXGIUtilities::GetPlaneCount(Desc.Format)) , bRequiresResourceStateTracking(true) , bRequiresResidencyTracking(bool(ENABLE_RESIDENCY_MANAGEMENT)) , bDepthStencil(false) , bDeferDelete(true)
130 Ветка препроцессора — #if UE_BUILD_DEBUG
131   Вызывает FPlatformAtomics::InterlockedIncrement(&TotalResourceCount)
134 Объявляет — D3D12_HEAP_DESC HeapDesc = {};
135 Объявляет — D3D12_HEAP_PROPERTIES* HeapProps = nullptr;
136 Если (InHeap)
138   Записывает в HeapDesc значение InHeap->GetHeapDesc()
139   Записывает в HeapProps значение &HeapDesc.Properties
142 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
147   Объявляет — const bool bShouldTrackResource = (GNumExplicitGPUsForRendering == 1) || IsGPUOnly(InHeapType, HeapProps);
148   Записывает в bRequiresResidencyTracking значение !Desc.bExternal && !Desc.bBackBuffer && bShouldTrackResource
152 Фрагмент с неоднозначным синтаксисом — if (Resource #if PLATFORM_WINDOWS && Desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER #endif ) { GPUVirtualAddress = Resource->GetGPUVirtualAddress();
```

<a id="sym-1268589"></a>

## FD3D12Resource::~FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 178 · function

```
FD3D12Resource::~FD3D12Resource()
```

AST · строки 178–212

```
180 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
181   Если (D3DX12Residency::IsInitialized(ResidencyHandle))
183     Вызывает D3DX12Residency::EndTrackingObject(GetParentDevice()->GetResidencyManager(), *ResidencyHandle)
185   Операция — delete ResidencyHandle
188 Ветка препроцессора — #if NV_AFTERMATH
189   Вызывает UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterResource(AftermathHandle)
192 Если (Desc.bBackBuffer)
195   Объявляет — FScopeLock Lock(&FD3D12Viewport::DXGIBackBufferLock);
196   Вызывает Resource.SafeRelease()
200 Если (ReservedResourceData.IsValid() && ReservedResourceData->NumCommittedTiles > 0)
202   Объявляет — bool bBuffer = Desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER;
203   Объявляет — const uint64 DecommitBytes = GRHIGlobals.ReservedResources.TileSizeInBytes * ReservedResourceData->NumCommittedTiles;
204   Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(DecommitBytes, bBuffer, false /* Decommit */)
207   Перебор — for (const TRefCountPtr<FD3D12Heap>& BackingHeap : ReservedResourceData->BackingHeaps)
209     Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12ReservedResourcePhysical, BackingHeap->GetHeapDesc().SizeInBytes)
```

<a id="sym-1268590"></a>

## FD3D12Resource::CommitReservedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 223 · function

```
void FD3D12Resource::CommitReservedResource(ID3D12CommandQueue * D3DCommandQueue,uint64 RequiredCommitSizeInBytes)
```

AST с фрагментами · строки 223–611

```
225 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CommitReservedResource)
227 Объявляет — static constexpr uint64 TileSizeInBytes = GRHIGlobals.ReservedResources.TileSizeInBytes;
228 Операция — static_assert(TileSizeInBytes == 65536, "Reserved resource tiles are expected to always be 64KB");
230 Вызывает check(Desc.bReservedResource)
231 Вызывает check(ReservedResourceData.IsValid())
232 Вызывает LLM_REALLOC_SCOPE(ReservedResourceData.Get())
233 Вызывает UE_MEMSCOPE_PTR(ReservedResourceData.Get())
235 Вызывает checkf(GRHIGlobals.ReservedResources.Supported, TEXT("Current RHI does not support reserved resources"))
238 Если (Desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D)
240   Вызывает checkf(GRHIGlobals.ReservedResources.SupportsVolumeTextures, TEXT("Current RHI does not support reserved volume textures"))
244 Объявляет — uint32 D3DResourceNumTiles = 0;
245 Объявляет — D3D12_PACKED_MIP_INFO PackedMipDesc = {};
246 Объявляет — D3D12_TILE_SHAPE TileShape = {};
247 Объявляет — const uint32 FirstSubresource = 0;
249 Объявляет — const bool bBuffer = Desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER;
251 Объявляет — const uint32 NumSubresources = SubresourceCount;
252 Объявляет — const uint32 NumMipLevels = GetMipLevels();
253 Объявляет — const uint32 NumArraySlices = GetArraySize();
255 Объявляет — uint32 NumSubresourceTilings = NumMipLevels;
256 Объявляет — TArray<D3D12_SUBRESOURCE_TILING, TInlineAllocator<16>> MipTilingInfo;
258 Вызывает check(NumSubresourceTilings >= 1)
259 Вызывает MipTilingInfo.SetNum(NumSubresourceTilings)
261 Объявляет — ID3D12Device* D3DDevice = GetParentDevice()->GetDevice();
262 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
264 Вызывает D3DDevice->GetResourceTiling(GetResource(), &D3DResourceNumTiles, &PackedMipDesc, &TileShape, &NumSubresourceTilings, FirstSubresource, MipTilingInfo.GetData())
266 Если (bBuffer)
269   Записывает в PackedMipDesc.NumStandardMips значение 1
272 Вызывает check(MipTilingInfo.Num() == PackedMipDesc.NumStandardMips + PackedMipDesc.NumPackedMips)
274 Объявляет — const uint32 NumPackedTilesPerArraySlice = PackedMipDesc.NumTilesForPackedMips;
275 Объявляет — const uint32 NumTotalPackedMipTiles = NumPackedTilesPerArraySlice * NumArraySlices;
276 Объявляет — const uint32 NumTotalStandardMipTiles = D3DResourceNumTiles - NumTotalPackedMipTiles;
278 Объявляет — const uint64 TotalSize = D3DResourceNumTiles * TileSizeInBytes;
280 Записывает в RequiredCommitSizeInBytes значение FMath::Min<uint64>(RequiredCommitSizeInBytes, TotalSize)
281 Записывает в RequiredCommitSizeInBytes значение AlignArbitrary(RequiredCommitSizeInBytes, TileSizeInBytes)
283 Объявляет — const uint64 MaxHeapSize = uint64(CVarD3D12ReservedResourceHeapSizeMB.GetValueOnAnyThread()) * 1024 * 1024;
284 Объявляет — const uint64 NumHeaps = FMath::DivideAndRoundUp(TotalSize, MaxHeapSize);
286 Вызывает ReservedResourceData->BackingHeaps.Reserve(NumHeaps)
288 Объявляет — const uint32 MaxTilesPerHeap = uint32(MaxHeapSize / TileSizeInBytes);
292 Объявляет — const bool bRenderOrDepthTarget = EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
293 Объявляет — const bool bHighPriorityResource = bRenderOrDepthTarget || EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
294 Объявляет — const uint32 GPUIndex = GetParentDevice()->GetGPUIndex();
296 Объявляет — D3D12_HEAP_PROPERTIES BackingHeapProps = {};
297 Записывает в BackingHeapProps.Type значение D3D12_HEAP_TYPE_DEFAULT
298 Записывает в BackingHeapProps.CPUPageProperty значение D3D12_CPU_PAGE_PROPERTY_UNKNOWN
299 Записывает в BackingHeapProps.MemoryPoolPreference значение D3D12_MEMORY_POOL_UNKNOWN
300 Записывает в BackingHeapProps.CreationNodeMask значение GetGPUMask().GetNative()
301 Записывает в BackingHeapProps.VisibleNodeMask значение GetVisibilityMask().GetNative()
303 Объявляет — uint32 NumStandardTilesPerArraySlice = 0;
304 Объявляет — uint32 NumTotalTiles = 0;
306 Если (bBuffer)
308   Записывает в NumTotalTiles значение NumStandardTilesPerArraySlice = D3DResourceNumTiles
309   Вызывает checkf(D3DResourceNumTiles == MipTilingInfo[0].WidthInTiles, TEXT("Reserved buffers are expected to have trivial tiling configuration: single 1D subresource that contains all tiles."))
312 Иначе
314   Записывает в NumStandardTilesPerArraySlice значение NumTotalStandardMipTiles / NumArraySlices
315   Записывает в NumTotalTiles значение (NumStandardTilesPerArraySlice + NumPackedTilesPerArraySlice) * NumArraySlices
318 Объявляет — const uint32 NumTotalTilesPerArraySlice = NumStandardTilesPerArraySlice + NumPackedTilesPerArraySlice;
320 Вызывает checkf(D3DResourceNumTiles == NumTotalTiles, TEXT("D3D resource size in tiles: %d, computed size in tiles: %d"), D3DResourceNumTiles, NumTotalTiles)
324 Объявляет — const uint32 NumRequiredCommitTiles = RequiredCommitSizeInBytes / TileSizeInBytes;
326 Объявляет — auto GetTiledResourceCoordinate = [&MipTilingInfo, &PackedMipDesc, D3DResourceNumTiles, NumTotalTilesPerArraySlice, NumSubresources, MaxTilesPerHeap] (uint32 OffsetInTiles, uint32 NumTiles) -> D3D12_TILED_RESOURCE_COORDINATE { check(OffsetInTiles < D3DResourceNumTiles); const uint32 ArraySliceIndex = OffsetInTiles / NumTotalTilesPerArraySlice; const uint32 TileIndexInArraySlice = OffsetInTiles % NumTotalTilesPerArraySlice; const uint32 NumTotalMips = MipTilingInfo.Num(); uint32 MipLevel = 0; { uint32 NextMipTileThreshold = 0; while (MipLevel < PackedMipDesc.NumStandardMips) { const D3D12_SUBRESOURCE_TILING& CurrentMipTiling = MipTilingInfo[MipLevel]; NextMipTileThreshold += CurrentMipTiling.WidthInTiles * CurrentMipTiling.HeightInTiles * CurrentMipTiling.DepthInTiles; if (TileIndexInArraySlice < NextMipTileThreshold) { break; } MipLevel += 1; } } D3D12_TILED_RESOURCE_COORDINATE ResourceCoordinate = {}; // Coordinates are in tiles, not pixels ResourceCoordinate.Subresource = MipLevel + ArraySliceIndex * NumTotalMips; const D3D12_SUBRESOURCE_TILING& CurrentMipTiling = MipTilingInfo[MipLevel]; if (MipLevel < PackedMipDesc.NumStandardMips) { // Standard mip level case check(CurrentMipTiling.StartTileIndexInOverallResource != ~0u) const uint32 NumTilesPerVolumeSlice = CurrentMipTiling.WidthInTiles * CurrentMipTiling.HeightInTiles; const uint32 TileIndexInMipLevel = TileIndexInArraySlice - CurrentMipTiling.StartTileIndexInOverallResource; ResourceCoordinate.X = TileIndexInMipLevel % CurrentMipTiling.WidthInTiles; ResourceCoordinate.Y = (TileIndexInMipLevel / CurrentMipTiling.WidthInTiles) % CurrentMipTiling.HeightInTiles; ResourceCoordinate.Z = TileIndexInMipLevel / NumTilesPerVolumeSlice; } else { // Packed mip level case checkf(NumTiles <= MaxTilesPerHeap, TEXT("Reserved texture packed mip level requires tiles: %d, maximum supported tiles: %d. ") TEXT("Increase d3d12.ReservedResourceHeapSizeMB or avoid packed mips by using a larger texture dimensions."), NumTiles, MaxTilesPerHeap); // Entire packed mip chain must be covered in one map operation, so mapping origin is always 0 ResourceCoordinate.X = 0; ResourceCoordinate.Y = 0; ResourceCoordinate.Z = 0; } return ResourceCoordinate; };
391 Объявляет — TArray<FD3D12UpdateTileMappingsParams> MappingParams;
392 Объявляет — TArray<FD3D12ResidencyHandle*> UsedResidencyHandles;
394 Объявляет — const uint32 NumPreviousCommittedTiles = ReservedResourceData->NumCommittedTiles;
395 Если (ReservedResourceData->NumCommittedTiles > NumRequiredCommitTiles)
397   Вызывает check(!ReservedResourceData->BackingHeaps.IsEmpty())
400   Цикл с условием — while (ReservedResourceData->NumCommittedTiles > NumRequiredCommitTiles)
402     Объявляет — TRefCountPtr<FD3D12Heap>& LastHeap = ReservedResourceData->BackingHeaps.Last();
403     Объявляет — const uint32 NumTotalTilesInHeap = LastHeap->GetHeapDesc().SizeInBytes / TileSizeInBytes;
405     Вызывает check(ReservedResourceData->NumSlackTiles <= NumTotalTilesInHeap)
406     Объявляет — const uint32 NumUsedTilesInHeap = NumTotalTilesInHeap - ReservedResourceData->NumSlackTiles;
408     Вызывает check(NumUsedTilesInHeap <= ReservedResourceData->NumCommittedTiles)
409     Объявляет — const uint32 HeapFirstTile = ReservedResourceData->NumCommittedTiles - NumUsedTilesInHeap;
411     Объявляет — const uint32 RegionEnd = ReservedResourceData->NumCommittedTiles;
412     Объявляет — const uint32 RegionBegin = FMath::Max(HeapFirstTile, NumRequiredCommitTiles);
414     Объявляет — D3D12_TILE_REGION_SIZE RegionSize = {};
415     Записывает в RegionSize.UseBox значение false
416     Записывает в RegionSize.NumTiles значение RegionEnd - RegionBegin
419     Объявляет — D3D12_TILED_RESOURCE_COORDINATE ResourceCoordinate = GetTiledResourceCoordinate(RegionBegin, RegionSize.NumTiles);
421     Объявляет — FD3D12UpdateTileMappingsParams Params = {};
422     Записывает в Params.RangeFlags значение D3D12_TILE_RANGE_FLAG_NULL
423     Записывает в Params.Coord значение ResourceCoordinate
424     Записывает в Params.Size значение RegionSize
425     Вызывает MappingParams.Add(Params)
427     Если (HeapFirstTile == RegionBegin)
430       Вызывает DEC_MEMORY_STAT_BY(STAT_D3D12ReservedResourcePhysical, LastHeap->GetHeapDesc().SizeInBytes)
431       Вызывает LastHeap->DeferDelete()
432       Вызывает ReservedResourceData->BackingHeaps.Pop()
433       Объявляет — int32 NumResidencyHandles = ReservedResourceData->NumResidencyHandlesPerHeap.Last();
434       Вызывает ReservedResourceData->NumResidencyHandlesPerHeap.Pop()
435       Цикл с условием — while (NumResidencyHandles != 0)
437         Вызывает ReservedResourceData->ResidencyHandles.Pop()
438         Операция — --NumResidencyHandles
441       Записывает в ReservedResourceData->NumSlackTiles значение 0
443     Иначе
446       Обновляет ReservedResourceData->NumSlackTiles операцией += с RegionSize.NumTiles
447       Вызывает check(ReservedResourceData->NumSlackTiles <= NumTotalTilesInHeap)
450     Вызывает check(ReservedResourceData->NumCommittedTiles >= RegionSize.NumTiles)
451     Обновляет ReservedResourceData->NumCommittedTiles операцией -= с RegionSize.NumTiles
454 Иначе
456   Объявляет — bool bForceGetGPUAddress = false;
458   Вызывает LLM_IF_ENABLED(bForceGetGPUAddress=true)
459   Цикл с условием — while (ReservedResourceData->NumCommittedTiles < NumRequiredCommitTiles)
461     Объявляет — const uint32 NumRemainingTiles = NumRequiredCommitTiles - ReservedResourceData->NumCommittedTiles;
463     Объявляет — ID3D12Heap* D3DHeap = nullptr;
465     Объявляет — uint32 HeapRangeStartOffsetInTiles = 0;
467     Объявляет — D3D12_TILE_REGION_SIZE RegionSize = {};
468     Записывает в RegionSize.UseBox значение false
470     Если (ReservedResourceData->NumSlackTiles)
474       Объявляет — const TRefCountPtr<FD3D12Heap>& LastHeap = ReservedResourceData->BackingHeaps.Last();
475       Объявляет — const uint32 NumTotalTilesInHeap = LastHeap->GetHeapDesc().SizeInBytes / TileSizeInBytes;
477       Записывает в RegionSize.NumTiles значение FMath::Min(ReservedResourceData->NumSlackTiles, NumRemainingTiles)
478       Записывает в HeapRangeStartOffsetInTiles значение NumTotalTilesInHeap - ReservedResourceData->NumSlackTiles
480       Записывает в D3DHeap значение LastHeap->GetHeap()
482       Вызывает check(RegionSize.NumTiles <= ReservedResourceData->NumSlackTiles)
483       Обновляет ReservedResourceData->NumSlackTiles операцией -= с RegionSize.NumTiles
485       Вызывает UsedResidencyHandles.Append(LastHeap->GetResidencyHandles())
487     Иначе
491       Записывает в RegionSize.NumTiles значение FMath::Min(MaxTilesPerHeap, NumRemainingTiles)
492       Записывает в HeapRangeStartOffsetInTiles значение 0
494       Ветка препроцессора — #if NAME_OBJECTS
495         Объявляет — const int32 HeapIndex = ReservedResourceData->BackingHeaps.Num();
496         Объявляет — FString HeapName = FString::Printf(TEXT("%s.Heap[%d]"), DebugName.IsValid() ? *DebugName.ToString() : TEXT("UNKNOWN"), HeapIndex);
497         Объявляет — const TCHAR* HeapNameChars = *HeapName;
498         Ветка препроцессора — #else
499           Объявляет — const TCHAR* HeapNameChars = TEXT("ReservedResourceBackingHeap");
502       Объявляет — const D3D12_HEAP_FLAGS TextureHeapFlags = bRenderOrDepthTarget ? D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES : D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES;
506       Объявляет — const D3D12_HEAP_FLAGS HeapFlags = bBuffer ? D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS : TextureHeapFlags;
508       Операция — static_assert((D3D12_HEAP_FLAG_DENY_BUFFERS | D3D12_HEAP_FLAG_DENY_RT_DS_TEXTURES) == D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES);
509       Операция — static_assert((D3D12_HEAP_FLAG_DENY_BUFFERS | D3D12_HEAP_FLAG_DENY_NON_RT_DS_TEXTURES) == D3D12_HEAP_FLAG_ALLOW_ONLY_RT_DS_TEXTURES);
511       Объявляет — const uint32 ThisHeapSize = RegionSize.NumTiles * TileSizeInBytes;
512       Объявляет — D3D12_HEAP_DESC NewHeapDesc = {};
513       Записывает в NewHeapDesc.Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
514       Записывает в NewHeapDesc.Flags значение HeapFlags
515       Записывает в NewHeapDesc.SizeInBytes значение ThisHeapSize
516       Записывает в NewHeapDesc.Properties значение BackingHeapProps
518       Вызывает VERIFYD3D12RESULT(D3DDevice->CreateHeap(&NewHeapDesc, IID_PPV_ARGS(&D3DHeap)))
519       Вызывает INC_MEMORY_STAT_BY(STAT_D3D12ReservedResourcePhysical, NewHeapDesc.SizeInBytes)
521       Если (bHighPriorityResource)
523         Вызывает Adapter->SetResidencyPriority(D3DHeap, D3D12_RESIDENCY_PRIORITY_HIGH, GPUIndex, NewHeapDesc.SizeInBytes)
526       Объявляет — TRefCountPtr<FD3D12Heap> NewHeap = new FD3D12Heap(GetParentDevice(), GetVisibilityMask());
527       Вызывает NewHeap->SetHeap(D3DHeap, HeapNameChars, true /*bTrack*/, bForceGetGPUAddress)
528       Вызывает NewHeap->BeginTrackingResidency(ThisHeapSize)
530       Объявляет — TConstArrayView<FD3D12ResidencyHandle*> HeapResidencyHandles = NewHeap->GetResidencyHandles();
531       Вызывает ReservedResourceData->ResidencyHandles.Append(HeapResidencyHandles)
532       Вызывает ReservedResourceData->NumResidencyHandlesPerHeap.Add(HeapResidencyHandles.Num())
533       Вызывает ReservedResourceData->BackingHeaps.Add(MoveTemp(NewHeap))
535       Вызывает UsedResidencyHandles.Append(HeapResidencyHandles)
539     Объявляет — D3D12_TILED_RESOURCE_COORDINATE ResourceCoordinate = GetTiledResourceCoordinate(ReservedResourceData->NumCommittedTiles, RegionSize.NumTiles);
541     Объявляет — FD3D12UpdateTileMappingsParams Params = {};
542     Записывает в Params.RangeFlags значение D3D12_TILE_RANGE_FLAG_NONE
543     Записывает в Params.Coord значение ResourceCoordinate
544     Записывает в Params.Size значение RegionSize
545     Записывает в Params.Heap значение D3DHeap
546     Записывает в Params.HeapOffsetInTiles значение HeapRangeStartOffsetInTiles
547     Вызывает MappingParams.Add(Params)
549     Обновляет ReservedResourceData->NumCommittedTiles операцией += с RegionSize.NumTiles
553 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
554   Объявляет — FD3D12ResidencyManager& ResidencyManager = GetParentDevice()->GetResidencyManager();
556   Если (GEnableResidencyManagement && !UsedResidencyHandles.IsEmpty())
558     Объявляет — HRESULT HR = S_OK;
560     Объявляет — FD3D12ResidencySet* ResidencySet = ResidencyManager.CreateResidencySet();
561     Записывает в HR значение ResidencySet->Open()
562     Вызывает checkf(SUCCEEDED(HR), TEXT("Failed to open residency set. Error code: 0x%08x."), uint32(HR))
564     Перебор — for (FD3D12ResidencyHandle* Handle : UsedResidencyHandles)
566       Если (D3DX12Residency::IsInitialized(Handle))
568         Вызывает ResidencySet->Insert(Handle)
572     Записывает в HR значение ResidencySet->Close()
573     Вызывает checkf(SUCCEEDED(HR), TEXT("Failed to close residency set. Error code: 0x%08x."), uint32(HR))
577     Записывает в HR значение ResidencyManager.MakeResident(D3DCommandQueue, MoveTemp(ResidencySet))
578     Вызывает checkf(SUCCEEDED(HR), TEXT("Failed to process residency set. Error code: 0x%08x."), uint32(HR))
582 Перебор — for (const FD3D12UpdateTileMappingsParams& Params : MappingParams)
584   Вызывает D3DCommandQueue->UpdateTileMappings(GetResource(), 1 /*NumRegions*/, &Params.Coord, &Params.Size, Params.Heap, 1 /*NumRanges*/, &Params.RangeFlags, &Params.HeapOffsetInTiles, &Params.Size.NumTiles, D3D12_TILE_MAPPING_FLAG_NONE)
593 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
594   Если (GEnableResidencyManagement && !UsedResidencyHandles.IsEmpty())
598     Вызывает ResidencyManager.SignalFence(D3DCommandQueue)
602 Вызывает checkf(ReservedResourceData->NumCommittedTiles == NumRequiredCommitTiles, TEXT("Reserved resource was not fully processed while committing physical memory. Expected to process tiles: %d, actually processed: %d"), D3DResourceNumTiles, ReservedResourceData->NumCommittedTiles)
606 Если (ReservedResourceData->NumCommittedTiles != NumPreviousCommittedTiles)
608   Объявляет — int64 CommitDeltaInBytes = TileSizeInBytes * FMath::Abs((int32)ReservedResourceData->NumCommittedTiles - (int32)NumPreviousCommittedTiles);
609   Вызывает UE::RHICore::UpdateReservedResourceStatsOnCommit(CommitDeltaInBytes, bBuffer, ReservedResourceData->NumCommittedTiles > NumPreviousCommittedTiles)
```

<a id="sym-1268591"></a>

## FD3D12Resource::CommitReservedResource::__anon576bd13c0102

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 328 · function

```
D3D12_TILED_RESOURCE_COORDINATE FD3D12Resource::CommitReservedResource::__anon576bd13c0102(uint32 OffsetInTiles, uint32 NumTiles)
```

Лямбда AST с фрагментами · строки 328–389

```
326 Захват лямбды — [&MipTilingInfo, &PackedMipDesc, D3DResourceNumTiles, NumTotalTilesPerArraySlice, NumSubresources, MaxTilesPerHeap]
329 Вызывает check(OffsetInTiles < D3DResourceNumTiles)
331 Объявляет — const uint32 ArraySliceIndex = OffsetInTiles / NumTotalTilesPerArraySlice;
332 Объявляет — const uint32 TileIndexInArraySlice = OffsetInTiles % NumTotalTilesPerArraySlice;
333 Объявляет — const uint32 NumTotalMips = MipTilingInfo.Num();
335 Объявляет — uint32 MipLevel = 0;
338 Объявляет — uint32 NextMipTileThreshold = 0;
339 Цикл с условием — while (MipLevel < PackedMipDesc.NumStandardMips)
341   Объявляет — const D3D12_SUBRESOURCE_TILING& CurrentMipTiling = MipTilingInfo[MipLevel];
342   Обновляет NextMipTileThreshold операцией += с CurrentMipTiling.WidthInTiles * CurrentMipTiling.HeightInTiles * CurrentMipTiling.DepthInTiles
344   Если (TileIndexInArraySlice < NextMipTileThreshold)
346     Выходит из ближайшего цикла или switch — break;
349   Обновляет MipLevel операцией += с 1
353 Объявляет — D3D12_TILED_RESOURCE_COORDINATE ResourceCoordinate = {};
355 Записывает в ResourceCoordinate.Subresource значение MipLevel + ArraySliceIndex * NumTotalMips
357 Объявляет — const D3D12_SUBRESOURCE_TILING& CurrentMipTiling = MipTilingInfo[MipLevel];
359 Если (MipLevel < PackedMipDesc.NumStandardMips)
363   Вызывает check(CurrentMipTiling.StartTileIndexInOverallResource != ~0u)
365   Объявляет — const uint32 NumTilesPerVolumeSlice = CurrentMipTiling.WidthInTiles * CurrentMipTiling.HeightInTiles;
367   Объявляет — const uint32 TileIndexInMipLevel = TileIndexInArraySlice - CurrentMipTiling.StartTileIndexInOverallResource;
369   Записывает в ResourceCoordinate.X значение TileIndexInMipLevel % CurrentMipTiling.WidthInTiles
370   Записывает в ResourceCoordinate.Y значение (TileIndexInMipLevel / CurrentMipTiling.WidthInTiles) % CurrentMipTiling.HeightInTiles
371   Записывает в ResourceCoordinate.Z значение TileIndexInMipLevel / NumTilesPerVolumeSlice
373 Иначе
377   Вызывает checkf(NumTiles <= MaxTilesPerHeap, TEXT("Reserved texture packed mip level requires tiles: %d, maximum supported tiles: %d. ") TEXT("Increase d3d12.ReservedResourceHeapSizeMB or avoid packed mips by using a larger texture dimensions."), NumTiles, MaxTilesPerHeap)
383   Записывает в ResourceCoordinate.X значение 0
384   Записывает в ResourceCoordinate.Y значение 0
385   Записывает в ResourceCoordinate.Z значение 0
388 Возвращает ResourceCoordinate
```

<a id="sym-1268592"></a>

## FD3D12Resource::GetPageable

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 613 · function

```
ID3D12Pageable * FD3D12Resource::GetPageable()
```

AST · строки 613–623

```
615 Если (IsPlacedResource())
617   Возвращает (ID3D12Pageable*)(GetHeap()->GetHeap())
619 Иначе
621   Возвращает (ID3D12Pageable*)GetResource()
```

<a id="sym-1268593"></a>

## FD3D12Resource::StartTrackingForResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 625 · function

```
void FD3D12Resource::StartTrackingForResidency()
```

AST · строки 625–647

```
627 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
629   Если (!bRequiresResidencyTracking)
631     Завершает вызов без значения
634   Вызывает checkf(!Desc.bBackBuffer, TEXT("Residency tracking is not expected for back buffers"))
635   Вызывает checkf(!Desc.bExternal, TEXT("Residency tracking is not expected for externally-owned resources"))
637   Если (!IsPlacedResource() && !IsReservedResource())
639     Вызывает checkf(!ResidencyHandle, TEXT("Residency tracking is already initialzied for this resource"))
640     Записывает в ResidencyHandle значение new FD3D12ResidencyHandle
642     Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO Info = GetParentDevice()->GetResourceAllocationInfoUncached(Desc);
643     Вызывает D3DX12Residency::Initialize(*ResidencyHandle, Resource.GetReference(), Info.SizeInBytes, this)
644     Вызывает D3DX12Residency::BeginTrackingObject(GetParentDevice()->GetResidencyManager(), *ResidencyHandle)
```

<a id="sym-1268594"></a>

## FD3D12Resource::DeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 649 · function

```
void FD3D12Resource::DeferDelete()
```

AST · строки 649–652

```
651 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(this)
```

<a id="sym-1268595"></a>

## FD3D12Heap::FD3D12Heap

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 658 · function

```
FD3D12Heap::FD3D12Heap(FD3D12Device * Parent,FRHIGPUMask VisibleNodes,HeapId InTraceParentHeapId)
```

AST · строки 658–663

```
658 Инициализирует — : FD3D12DeviceChild(Parent), FD3D12MultiNodeGPUObject(Parent->GetGPUMask(), VisibleNodes), TraceParentHeapId(InTraceParentHeapId)
662 Пустое тело функции.
```

<a id="sym-1268596"></a>

## FD3D12Heap::~FD3D12Heap

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 665 · function

```
FD3D12Heap::~FD3D12Heap()
```

AST · строки 665–693

```
667 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
668   Если (GPUVirtualAddress != 0)
670     Вызывает MemoryTrace_UnmarkAllocAsHeap(GPUVirtualAddress, TraceHeapId)
671     Вызывает MemoryTrace_Free(GPUVirtualAddress, EMemoryTraceRootHeap::VideoMemory)
675 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
676   Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
677   Если (GPUVirtualAddress != 0 && bTrack)
679     Вызывает Adapter->ReleaseTrackedHeap(this)
683 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
684   Если (D3DX12Residency::IsInitialized(ResidencyHandle))
686     Вызывает D3DX12Residency::EndTrackingObject(GetParentDevice()->GetResidencyManager(), *ResidencyHandle)
688   Операция — delete ResidencyHandle
692 Вызывает Heap.SafeRelease()
```

<a id="sym-1268597"></a>

## FD3D12Heap::DeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 695 · function

```
void FD3D12Heap::DeferDelete()
```

AST · строки 695–701

```
698 Вызывает AddRef()
700 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(this)
```

<a id="sym-1268598"></a>

## FD3D12Heap::SetHeap

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 703 · function

```
void FD3D12Heap::SetHeap(ID3D12Heap * HeapIn,const TCHAR * const InName,bool bInTrack,bool bForceGetGPUAddress)
```

AST · строки 703–747

```
705 Записывает в *Heap.GetInitReference() значение HeapIn
706 Записывает в bTrack значение bInTrack
707 Записывает в HeapName значение InName
708 Записывает в HeapDesc значение Heap->GetDesc()
710 Вызывает SetD3D12ObjectName(HeapIn, InName)
712 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
713   Объявляет — const bool bMultiGPUEnabled = (GNumExplicitGPUsForRendering > 1);
714   Записывает в bRequiresResidencyTracking значение !bMultiGPUEnabled || IsGPUOnly(HeapDesc.Properties.Type, &HeapDesc.Properties)
719 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
720 Если ((bForceGetGPUAddress || Adapter->IsTrackingAllAllocations()) && !(HeapDesc.Flags & D3D12_HEAP_FLAG_DENY_BUFFERS) && HeapDesc.Properties.Type == D3D12_HEAP_TYPE_DEFAULT)
724   Объявляет — uint64 HeapSize = HeapDesc.SizeInBytes;
725   Объявляет — TRefCountPtr<ID3D12Resource> TempResource;
726   Объявляет — const D3D12_RESOURCE_DESC BufDesc = CD3DX12_RESOURCE_DESC::Buffer(HeapSize, D3D12_RESOURCE_FLAG_NONE);
727   Вызывает VERIFYD3D12RESULT(Adapter->GetD3DDevice()->CreatePlacedResource(Heap, 0, &BufDesc, D3D12_RESOURCE_STATE_COMMON, nullptr, IID_PPV_ARGS(TempResource.GetInitReference())))
728   Записывает в GPUVirtualAddress значение TempResource->GetGPUVirtualAddress()
729   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
730     Записывает в TraceHeapId значение MemoryTrace_HeapSpec(TraceParentHeapId, *(FString(InName) + TEXT(" D3D12Heap")))
732     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel))
734       Объявляет — const D3D12_RESOURCE_DESC ResourceDesc = TempResource->GetDesc();
735       Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO Info = Adapter->GetD3DDevice()->GetResourceAllocationInfo(0, 1, &ResourceDesc);
736       Вызывает MemoryTrace_Alloc(GPUVirtualAddress, Info.SizeInBytes, Info.Alignment, EMemoryTraceRootHeap::VideoMemory)
737       Вызывает MemoryTrace_MarkAllocAsHeap(GPUVirtualAddress, TraceHeapId)
740   Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
741     Если (bTrack)
743       Вызывает Adapter->TrackHeapAllocation(this)
```

<a id="sym-1268599"></a>

## FD3D12Heap::DisallowTrackingResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 749 · function

```
void FD3D12Heap::DisallowTrackingResidency()
```

AST · строки 749–755

```
751 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
752   Вызывает checkf(ResidencyHandle == nullptr, TEXT("Can't disallow residency tracking after it has started. Call this function instead of BeginTrackingResidency()."))
753   Записывает в bRequiresResidencyTracking значение false
```

<a id="sym-1268600"></a>

## FD3D12Heap::BeginTrackingResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 757 · function

```
void FD3D12Heap::BeginTrackingResidency(uint64 Size)
```

AST · строки 757–766

```
759 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
760   Вызывает checkf(bRequiresResidencyTracking, TEXT("Residency tracking is not expected for this resource"))
761   Вызывает checkf(!ResidencyHandle, TEXT("Residency tracking is already initialzied for this resource"))
762   Записывает в ResidencyHandle значение new FD3D12ResidencyHandle
763   Вызывает D3DX12Residency::Initialize(*ResidencyHandle, Heap.GetReference(), Size, this)
764   Вызывает D3DX12Residency::BeginTrackingObject(GetParentDevice()->GetResidencyManager(), *ResidencyHandle)
```

<a id="sym-1268601"></a>

## GetRayTracingResourceFlags

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 772 · function

```
D3D12_RESOURCE_FLAGS GetRayTracingResourceFlags(ED3D12Access InDefaultD3D12Access)
```

AST · строки 772–782

```
774 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
775   Если (EnumHasAnyFlags(InDefaultD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
777     Возвращает D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS | D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE
781 Возвращает D3D12_RESOURCE_FLAG_NONE
```

<a id="sym-1268602"></a>

## FD3D12Adapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 784 · function

```
HRESULT FD3D12Adapter::CreateCommittedResource(const FD3D12ResourceDesc & InDesc,FRHIGPUMask CreationNode,const D3D12_HEAP_PROPERTIES & HeapProps,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult)
```

AST · строки 784–885

```
796 Если (!ppOutResource)
798   Возвращает E_POINTER
801 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateCommittedResource)
803 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
805 Объявляет — TRefCountPtr<ID3D12Resource> pResource;
806 Объявляет — const bool bRequiresInitialization = (InDesc.Flags & (D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)) != 0;
807 Объявляет — D3D12_HEAP_FLAGS HeapFlags = (bHeapNotZeroedSupported && !bRequiresInitialization) ? FD3D12_HEAP_FLAG_CREATE_NOT_ZEROED : D3D12_HEAP_FLAG_NONE;
809 Вызывает CA_SUPPRESS(6286)
810 Объявляет — const bool bShouldTrackResource = (GNumExplicitGPUsForRendering == 1) || IsGPUOnly(HeapProps.Type);
812 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
813   Если (!GD3D12StartResourceResident && bShouldTrackResource)
815     Обновляет HeapFlags операцией |= с D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
819 Объявляет — FD3D12ResourceDesc LocalDesc = InDesc;
820 Если (InDesc.Flags & D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS)
822   Обновляет HeapFlags операцией |= с D3D12_HEAP_FLAG_SHARED
825   Если (InDesc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
827     Обновляет LocalDesc.Flags операцией &= с ~D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
831 Обновляет LocalDesc.Flags операцией |= с GetRayTracingResourceFlags(InDefaultD3D12Access)
833 Ветка препроцессора — #if D3D12_WITH_CUSTOM_TEXTURE_LAYOUT
834   Вызывает ApplyCustomTextureLayout(LocalDesc, *this)
837 Объявляет — HRESULT hr = Barriers->CreateCommittedResource( *this, HeapProps, HeapFlags, LocalDesc, InInitialD3D12Access, ClearValue, pResource);
847 Если (SUCCEEDED(hr))
850   Записывает в *ppOutResource значение new FD3D12Resource( GetDevice(CreationNode.ToIndex()), CreationNode, pResource, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, LocalDesc, nullptr, HeapProps.Type)
860   Вызывает (*ppOutResource)->AddRef()
863   Вызывает SetD3D12ResourceName(*ppOutResource, Name)
865   Если (bShouldTrackResource)
867     Вызывает (*ppOutResource)->StartTrackingForResidency()
871   Вызывает TraceMemoryAllocation(*ppOutResource)
873 Иначе
875   Вызывает UE_LOGF(LogD3D12RHI, Display, "D3D12 CreateCommittedResource failed with params:\n\tHeap Type: %d\n\tHeap Flags: %d\n\tResource Dimension: %d\n\tResource Width: %llu\n\tResource Height: %u\n\tArray Size: %u\n\tMip Levels: %u\n\tFormat: %d\n\tResource Flags: %d", HeapProps.Type, HeapFlags, LocalDesc.Dimension, LocalDesc.Width, LocalDesc.Height, LocalDesc.DepthOrArraySize, LocalDesc.MipLevels, LocalDesc.PixelFormat, LocalDesc.Flags)
878   Если (bVerifyHResult)
880     Вызывает VERIFYD3D12RESULT_EX(hr, RootDevice)
884 Возвращает hr
```

<a id="sym-1268603"></a>

## FD3D12Adapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 887 · function

```
HRESULT FD3D12Adapter::CreateReservedResource(const FD3D12ResourceDesc & InDesc,FRHIGPUMask CreationNode,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult)
```

AST · строки 887–969

```
898 Если (!ppOutResource)
900   Возвращает E_POINTER
903 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateReservedResource)
905 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
907 Объявляет — TRefCountPtr<ID3D12Resource> pResource;
909 Объявляет — FD3D12ResourceDesc LocalDesc = InDesc;
911 Вызывает checkf(LocalDesc.bReservedResource, TEXT("FD3D12ResourceDesc is expected to be initialized as a reserved resource. See FD3D12DynamicRHI::GetResourceDesc()."))
914 Если (LocalDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE1D || LocalDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D || LocalDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D)
918   Вызывает checkf(LocalDesc.Layout == D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE, TEXT("Reserved textures are expected to have layout %d (64KB_UNDEFINED_SWIZZLE), but have %d. See FD3D12DynamicRHI::GetResourceDesc()."), uint32(D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE), uint32(LocalDesc.Layout))
923 Вызывает checkf(LocalDesc.Alignment == 0 || LocalDesc.Alignment == 65536, TEXT("Reserved resources must use either 64KB alignment or 0 (unspecified/default), but have %d. See FD3D12DynamicRHI::GetResourceDesc()."), uint32(LocalDesc.Alignment))
927 Обновляет LocalDesc.Flags операцией |= с GetRayTracingResourceFlags(InDefaultD3D12Access)
929 Объявляет — HRESULT hr = Barriers->CreateReservedResource( *this, LocalDesc, InInitialD3D12Access, ClearValue, pResource);
937 Если (SUCCEEDED(hr))
940   Записывает в *ppOutResource значение new FD3D12Resource( GetDevice(CreationNode.ToIndex()), CreationNode, pResource, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, LocalDesc, nullptr /*Heap*/, D3D12_HEAP_TYPE_DEFAULT)
950   Вызывает (*ppOutResource)->AddRef()
953   Вызывает SetD3D12ResourceName(*ppOutResource, Name)
957 Иначе
959   Вызывает UE_LOGF(LogD3D12RHI, Display, "D3D12 CreateReservedResource failed with params:\n\tResource Dimension: %d\n\tResource Width: %llu\n\tResource Height: %u\n\tFormat: %d\n\tResource Flags: %d", LocalDesc.Dimension, LocalDesc.Width, LocalDesc.Height, LocalDesc.PixelFormat, LocalDesc.Flags)
962   Если (bVerifyHResult)
964     Вызывает VERIFYD3D12RESULT_EX(hr, RootDevice)
968 Возвращает hr
```

<a id="sym-1268604"></a>

## FD3D12Adapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 971 · function

```
HRESULT FD3D12Adapter::CreatePlacedResource(const FD3D12ResourceDesc & InDesc,FD3D12Heap * BackingHeap,uint64 HeapOffset,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * ClearValue,FD3D12Resource ** ppOutResource,const TCHAR * Name,bool bVerifyHResult)
```

AST · строки 971–1056

```
983 Если (!ppOutResource)
985   Возвращает E_POINTER
988 Объявляет — ID3D12Heap* Heap = BackingHeap->GetHeap();
990 Объявляет — TRefCountPtr<ID3D12Resource> pResource;
991 Объявляет — HRESULT hr = Barriers->CreatePlacedResource( *this, Heap, HeapOffset, InDesc, InInitialD3D12Access, ClearValue, pResource);
1001 Если (SUCCEEDED(hr))
1003   Объявляет — FD3D12Device* Device = BackingHeap->GetParentDevice();
1004   Объявляет — const D3D12_HEAP_DESC HeapDesc = Heap->GetDesc();
1007   Записывает в *ppOutResource значение new FD3D12Resource(Device, Device->GetVisibilityMask(), pResource, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InDesc, BackingHeap, HeapDesc.Properties.Type)
1017   Ветка препроцессора — #if PLATFORM_WINDOWS
1018     Если (IsTrackingAllAllocations() && BackingHeap->GetHeapDesc().Properties.Type == D3D12_HEAP_TYPE_DEFAULT)
1021       Если (InDesc.Dimension != D3D12_RESOURCE_DIMENSION_BUFFER)
1023         Вызывает check(BackingHeap->GetGPUVirtualAddress() != 0)
1024         Вызывает (*ppOutResource)->SetGPUVirtualAddress(BackingHeap->GetGPUVirtualAddress() + HeapOffset)
1026       Иначе
1028         Вызывает check((*ppOutResource)->GetGPUVirtualAddress() != 0)
1029         Вызывает check((*ppOutResource)->GetGPUVirtualAddress() == BackingHeap->GetGPUVirtualAddress() + HeapOffset)
1034   Если (!BackingHeap->GetIsTransient())
1036     Вызывает TraceMemoryAllocation(*ppOutResource)
1040   Вызывает SetD3D12ResourceName(*ppOutResource, Name)
1042   Вызывает (*ppOutResource)->AddRef()
1044 Иначе
1046   Вызывает UE_LOGF(LogD3D12RHI, Display, "D3D12 CreatePlacedResource failed with params:\n\tHeap Type: %d\n\tHeap Flags: %d\n\tResource Dimension: %d\n\tResource Width: %llu\n\tResource Height: %u\n\tFormat: %d\n\tResource Flags: %d", BackingHeap->GetHeapDesc().Properties.Type, BackingHeap->GetHeapDesc().Flags, InDesc.Dimension, InDesc.Width, InDesc.Height, InDesc.PixelFormat, InDesc.Flags)
1049   Если (bVerifyHResult)
1051     Вызывает VERIFYD3D12RESULT_EX(hr, RootDevice)
1055 Возвращает hr
```

<a id="sym-1268605"></a>

## FD3D12Adapter::TraceMemoryAllocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1058 · function

```
void FD3D12Adapter::TraceMemoryAllocation(FD3D12Resource * Resource)
```

AST · строки 1058–1073

```
1060 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
1062   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel))
1064     Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO Info = Resource->GetParentDevice()->GetResourceAllocationInfo(Resource->GetDesc());
1065     Объявляет — D3D12_GPU_VIRTUAL_ADDRESS GPUAddress = Resource->GetGPUVirtualAddress();
1067     Если (IsTrackingAllAllocations() && GPUAddress != 0)
1069       Вызывает MemoryTrace_Alloc(GPUAddress, Info.SizeInBytes, Info.Alignment, EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1268606"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1075 · function

```
HRESULT FD3D12Adapter::CreateBuffer(D3D12_HEAP_TYPE HeapType,FRHIGPUMask CreationNode,FRHIGPUMask VisibleNodes,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags)
```

AST · строки 1075–1096

```
1084 Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(HeapType, CreationNode.GetNative(), VisibleNodes.GetNative());
1085 Объявляет — const ED3D12Access InitialD3D12Access = DetermineInitialBufferD3D12Access(HeapProps.Type, &HeapProps);
1086 Возвращает CreateBuffer( HeapProps, CreationNode, InitialD3D12Access, ED3D12ResourceStateMode::Default, ED3D12Access::Unknown, HeapSize, ppOutResource, Name, Flags)
```

<a id="sym-1268607"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1098 · function

```
HRESULT FD3D12Adapter::CreateBuffer(D3D12_HEAP_TYPE HeapType,FRHIGPUMask CreationNode,FRHIGPUMask VisibleNodes,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode ResourceStateMode,ED3D12Access InDefaultD3D12Access,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags)
```

AST · строки 1098–1121

```
1110 Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(HeapType, CreationNode.GetNative(), VisibleNodes.GetNative());
1111 Возвращает CreateBuffer( HeapProps, CreationNode, InInitialD3D12Access, ResourceStateMode, InDefaultD3D12Access, HeapSize, ppOutResource, Name, Flags)
```

<a id="sym-1268608"></a>

## FD3D12Adapter::CreateBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1123 · function

```
HRESULT FD3D12Adapter::CreateBuffer(const D3D12_HEAP_PROPERTIES & HeapProps,FRHIGPUMask CreationNode,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode ResourceStateMode,ED3D12Access InDefaultD3D12Access,uint64 HeapSize,FD3D12Resource ** ppOutResource,const TCHAR * Name,D3D12_RESOURCE_FLAGS Flags)
```

AST · строки 1123–1150

```
1134 Если (!ppOutResource)
1136   Возвращает E_POINTER
1139 Объявляет — const D3D12_RESOURCE_DESC BufDesc = CD3DX12_RESOURCE_DESC::Buffer(HeapSize, Flags);
1140 Возвращает CreateCommittedResource( BufDesc, CreationNode, HeapProps, InInitialD3D12Access, ResourceStateMode, InDefaultD3D12Access, nullptr, ppOutResource, Name)
```

<a id="sym-1268609"></a>

## FD3D12Adapter::CreateUAVAliasResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1153 · function

```
void FD3D12Adapter::CreateUAVAliasResourceDesc(const FD3D12ResourceLocation & Location)
```

AST · строки 1153–1174

```
1155 Объявляет — FD3D12Resource* SourceResource = Location.GetResource();
1157 Объявляет — const FD3D12ResourceDesc& SourceDesc = SourceResource->GetDesc();
1158 Объявляет — const EPixelFormat SourceFormat = SourceDesc.PixelFormat;
1159 Объявляет — const EPixelFormat AliasTextureFormat = SourceDesc.UAVPixelFormat;
1161 Если (ensure(SourceFormat != PF_Unknown) && (SourceFormat != AliasTextureFormat))
1163   Объявляет — D3D12_RESOURCE_DESC AliasTextureDesc = SourceDesc;
1164   Записывает в AliasTextureDesc.Format значение (DXGI_FORMAT)GPixelFormats[AliasTextureFormat].PlatformFormat
1165   Записывает в AliasTextureDesc.Width значение SourceDesc.Width / GPixelFormats[SourceFormat].BlockSizeX
1166   Записывает в AliasTextureDesc.Height значение SourceDesc.Height / GPixelFormats[SourceFormat].BlockSizeY
1168   Записывает в AliasTextureDesc.Layout значение SourceResource->GetResource()->GetDesc().Layout
1170   Вызывает EnumAddFlags(AliasTextureDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
1172   Вызывает SourceResource->SetUAVAccessResourceDesc(AliasTextureDesc)
```

<a id="sym-1268610"></a>

## FD3D12ResourceLocation::FD3D12ResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1181 · function

```
FD3D12ResourceLocation::FD3D12ResourceLocation(FD3D12Device * Parent)
```

AST · строки 1181–1186

```
1182 Инициализирует — : FD3D12DeviceChild(Parent) , Allocator(nullptr)
1185 Вызывает FMemory::Memzero(AllocatorData)
```

<a id="sym-1268611"></a>

## FD3D12ResourceLocation::~FD3D12ResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1188 · function

```
FD3D12ResourceLocation::~FD3D12ResourceLocation()
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1191

```
1190 Вызывает ReleaseResource()
```

<a id="sym-1268612"></a>

## FD3D12ResourceLocation::Clear

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1193 · function

```
void FD3D12ResourceLocation::Clear()
```

AST · строки 1193–1196

```
1195 Вызывает InternalClear<true>()
```

<a id="sym-1268613"></a>

## FD3D12ResourceLocation::InternalClear

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1198 · prototype

```
void FD3D12ResourceLocation::InternalClear()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268615)

<a id="sym-1268614"></a>

## FD3D12ResourceLocation::InternalClear

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1199 · prototype

```
void FD3D12ResourceLocation::InternalClear()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268615)

<a id="sym-1268615"></a>

## FD3D12ResourceLocation::InternalClear

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1202 · function

```
void FD3D12ResourceLocation::InternalClear()
```

AST · строки 1202–1220

```
1204 Если (bReleaseResource)
1206   Вызывает ReleaseResource()
1210 Записывает в Type значение ResourceLocationType::eUndefined
1211 Записывает в UnderlyingResource значение nullptr
1212 Записывает в MappedBaseAddress значение nullptr
1213 Записывает в GPUVirtualAddress значение 0
1214 Записывает в Size значение 0
1215 Записывает в OffsetFromBaseOfResource значение 0
1216 Вызывает FMemory::Memzero(AllocatorData)
1218 Записывает в Allocator значение nullptr
1219 Записывает в AllocatorType значение AT_Unknown
```

<a id="sym-1268616"></a>

## FD3D12ResourceLocation::TransferOwnership

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1222 · function

```
void FD3D12ResourceLocation::TransferOwnership(FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

AST · строки 1222–1257

```
1225 Вызывает check(!Destination.bTransient && !Source.bTransient)
1228 Объявляет — FD3D12BaseShaderResource* DstOwner = Destination.Owner;
1229 Объявляет — FD3D12BaseShaderResource* SrcOwner = Source.Owner;
1232 Вызывает Destination.Clear()
1234 Если (Source.GetAllocatorType() == FD3D12ResourceLocation::AT_Pool)
1237   Вызывает Source.GetPoolAllocator()->TransferOwnership(Source, Destination)
1239 Иначе
1241   Вызывает FMemory::Memmove(&Destination, &Source, sizeof(FD3D12ResourceLocation))
1245 Ветка препроцессора — #if !PLATFORM_WINDOWS && ENABLE_LOW_LEVEL_MEM_TRACKER
1246   Если (Source.GetType() == ResourceLocationType::eSubAllocation)
1248     Вызывает FLowLevelMemTracker::Get().OnLowLevelAllocMoved(ELLMTracker::Default, Destination.GetAddressForLLMTracking(), Source.GetAddressForLLMTracking())
1253 Вызывает Source.InternalClear<false>()
1255 Записывает в Destination.Owner значение DstOwner
1256 Записывает в Source.Owner значение SrcOwner
```

<a id="sym-1268617"></a>

## FD3D12ResourceLocation::Alias

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1260 · function

```
void FD3D12ResourceLocation::Alias(FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

AST · строки 1260–1274

```
1263 Вызывает check(Source.GetAllocatorType() != FD3D12ResourceLocation::AT_Pool)
1265 Вызывает check(Source.GetResource() != nullptr)
1266 Вызывает Destination.Clear()
1268 Вызывает FMemory::Memmove(&Destination, &Source, sizeof(FD3D12ResourceLocation))
1269 Вызывает Destination.SetType(ResourceLocationType::eAliased)
1270 Вызывает Source.SetType(ResourceLocationType::eAliased)
1273 Вызывает Source.GetResource()->AddRef()
```

<a id="sym-1268618"></a>

## FD3D12ResourceLocation::ReferenceNode

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1277 · function

```
void FD3D12ResourceLocation::ReferenceNode(FD3D12Device * DestinationDevice,FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

AST · строки 1277–1295

```
1279 Вызывает check(Source.GetResource() != nullptr)
1280 Вызывает Destination.Clear()
1282 Вызывает FMemory::Memmove(&Destination, &Source, sizeof(FD3D12ResourceLocation))
1283 Вызывает Destination.SetType(ResourceLocationType::eNodeReference)
1285 Записывает в Destination.Parent значение DestinationDevice
1288 Вызывает Source.GetResource()->AddRef()
1290 Если (Source.GetAllocatorType() == FD3D12ResourceLocation::AT_Pool)
1292   Вызывает Source.GetPoolAllocatorPrivateData().PoolData.AddAlias( &Destination.GetPoolAllocatorPrivateData().PoolData)
```

<a id="sym-1268619"></a>

## FD3D12ResourceLocation::ReleaseResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1297 · function

```
void FD3D12ResourceLocation::ReleaseResource()
```

AST с фрагментами · строки 1297–1400

```
1299 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
1300   Если (IsTransient())
1302     Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
1303     Если (Adapter->IsTrackingAllAllocations())
1305       Объявляет — bool bDefragFree = false;
1306       Вызывает Adapter->ReleaseTrackedAllocationData(this, bDefragFree)
1311 Выбор ветви — switch (Type)
1313   Ветка ResourceLocationType::eStandAlone
1315     Объявляет — bool bIncrement = false;
1316     Вызывает UpdateStandAloneStats(bIncrement)
1321     Если (GNumExplicitGPUsForRendering > 1 && UnderlyingResource->GetRefCount() > 1)
1323       Вызывает check(UnderlyingResource->GetRefCount() <= GNumExplicitGPUsForRendering)
1324       Вызывает UnderlyingResource->Release()
1326     Иначе
1328       Вызывает check(UnderlyingResource->GetRefCount() == 1)
1330       Если (UnderlyingResource->ShouldDeferDelete())
1332         Вызывает UnderlyingResource->DeferDelete()
1334       Иначе
1336         Вызывает UnderlyingResource->Release()
1339     Выходит из ближайшего цикла или switch — break;
1341   Ветка ResourceLocationType::eSubAllocation
1343     Вызывает check(Allocator != nullptr)
1344     Если (AllocatorType == AT_Pool)
1348       Цикл — for (FRHIPoolAllocationData* Alias = GetPoolAllocatorPrivateData().PoolData.GetFirstAlias(); Alias; Alias = GetPoolAllocatorPrivateData().PoolData.GetFirstAlias())
1352         Вызывает Alias->RemoveAlias()
1355       Вызывает PoolAllocator->DeallocateResource(*this)
1357     Иначе
1359       Вызывает Allocator->Deallocate(*this)
1361     Выходит из ближайшего цикла или switch — break;
1363   Ветка ResourceLocationType::eNodeReference
1364   Ветка ResourceLocationType::eAliased
1366     Если (GetAllocatorType() == FD3D12ResourceLocation::AT_Pool)
1368       Вызывает GetPoolAllocatorPrivateData().PoolData.RemoveAlias()
1371     Если (UnderlyingResource->ShouldDeferDelete() && UnderlyingResource->GetRefCount() == 1)
1373       Вызывает UnderlyingResource->DeferDelete()
1375     Иначе
1377       Вызывает UnderlyingResource->Release()
1379     Выходит из ближайшего цикла или switch — break;
1381   Ветка ResourceLocationType::eHeapAliased
1383     Вызывает check(UnderlyingResource->GetRefCount() == 1)
1384     Если (UnderlyingResource->ShouldDeferDelete())
1386       Вызывает UnderlyingResource->DeferDelete()
1388     Иначе
1390       Вызывает UnderlyingResource->Release()
1392     Выходит из ближайшего цикла или switch — break;
1394   Ветка ResourceLocationType::eFastAllocation
1395   Ветка ResourceLocationType::eUndefined
1396   Ветка default
1398     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1268620"></a>

## FD3D12ResourceLocation::UpdateStandAloneStats

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1402 · function

```
void FD3D12ResourceLocation::UpdateStandAloneStats(bool bIncrement)
```

AST · строки 1402–1467

```
1404 Если (UnderlyingResource->GetHeapType() == D3D12_HEAP_TYPE_DEFAULT)
1406   Объявляет — FD3D12ResourceDesc Desc = UnderlyingResource->GetDesc();
1407   Объявляет — bool bIsBuffer = (Desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER);
1408   Объявляет — bool bIsRenderTarget = (Desc.Flags & D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET || Desc.Flags & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL);
1409   Объявляет — bool bIsUAV = (Desc.Flags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) > 0;
1411   Если (bIsBuffer)
1414     Обновляет Desc.Flags операцией &= с ~D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS
1418   Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Info = UnderlyingResource->GetParentDevice()->GetResourceAllocationInfoUncached(Desc);
1420   Объявляет — int64 SizeInBytes = bIncrement ? Info.SizeInBytes : -(int64)Info.SizeInBytes;
1421   Объявляет — int32 Count = bIncrement ? 1 : -1;
1423   Если (bIsBuffer)
1425     Если (bIsUAV)
1427       Вызывает INC_DWORD_STAT_BY(STAT_D3D12UAVBufferStandAloneCount, Count)
1428       Вызывает INC_MEMORY_STAT_BY(STAT_D3D12UAVBufferStandAloneAllocated, SizeInBytes)
1430     Иначе
1432       Вызывает INC_DWORD_STAT_BY(STAT_D3D12BufferStandAloneCount, Count)
1433       Вызывает INC_MEMORY_STAT_BY(STAT_D3D12BufferStandAloneAllocated, SizeInBytes)
1436   Иначе
1438     Если (bIsRenderTarget)
1440       Вызывает INC_DWORD_STAT_BY(STAT_D3D12RenderTargetStandAloneCount, Count)
1441       Вызывает INC_MEMORY_STAT_BY(STAT_D3D12RenderTargetStandAloneAllocated, SizeInBytes)
1443     Иначе
1443       Если (bIsUAV)
1445         Вызывает INC_DWORD_STAT_BY(STAT_D3D12UAVTextureStandAloneCount, Count)
1446         Вызывает INC_MEMORY_STAT_BY(STAT_D3D12UAVTextureStandAloneAllocated, SizeInBytes)
1448       Иначе
1450         Вызывает INC_DWORD_STAT_BY(STAT_D3D12TextureStandAloneCount, Count)
1451         Вызывает INC_MEMORY_STAT_BY(STAT_D3D12TextureStandAloneAllocated, SizeInBytes)
1456   Если (bIncrement)
1458     Объявляет — bool bCollectCallstack = true;
1459     Вызывает UnderlyingResource->GetParentDevice()->GetParentAdapter()->TrackAllocationData(this, Info.SizeInBytes, bCollectCallstack)
1461   Иначе
1463     Объявляет — bool bDefragFree = false;
1464     Вызывает UnderlyingResource->GetParentDevice()->GetParentAdapter()->ReleaseTrackedAllocationData(this, bDefragFree)
```

<a id="sym-1268621"></a>

## FD3D12ResourceLocation::SetResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1469 · function

```
void FD3D12ResourceLocation::SetResource(FD3D12Resource * Value)
```

AST · строки 1469–1476

```
1471 Вызывает check(UnderlyingResource == nullptr)
1473 Записывает в GPUVirtualAddress значение Value->GetGPUVirtualAddress()
1475 Записывает в UnderlyingResource значение Value
```

<a id="sym-1268622"></a>

## FD3D12ResourceLocation::AsStandAlone

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1479 · function

```
void FD3D12ResourceLocation::AsStandAlone(FD3D12Resource * Resource,uint64 InSize,bool bInIsTransient,const D3D12_HEAP_PROPERTIES * CustomHeapProperties)
```

AST · строки 1479–1495

```
1481 Вызывает SetType(FD3D12ResourceLocation::ResourceLocationType::eStandAlone)
1482 Вызывает SetResource(Resource)
1483 Вызывает SetSize(InSize)
1485 Если (IsCPUAccessible(Resource->GetHeapType(), CustomHeapProperties))
1487   Объявляет — D3D12_RANGE range = { 0, IsCPUWritable(Resource->GetHeapType()) ? 0 : InSize };
1488   Вызывает SetMappedBaseAddress(Resource->Map(&range))
1490 Вызывает SetGPUVirtualAddress(Resource->GetGPUVirtualAddress())
1491 Вызывает SetTransient(bInIsTransient)
1493 Объявляет — bool bIncrement = true;
1494 Вызывает UpdateStandAloneStats(bIncrement)
```

<a id="sym-1268623"></a>

## FD3D12ResourceLocation::OnAllocationMoved

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1498 · function

```
bool FD3D12ResourceLocation::OnAllocationMoved(FD3D12ContextArray const & Contexts,FRHIPoolAllocationData * InNewData,ED3D12Access & OutD3D12Access)
```

AST · строки 1498–1624

```
1504 Объявляет — FRHIPoolAllocationData& AllocationData = GetPoolAllocatorPrivateData().PoolData;
1505 Вызывает check(InNewData == &AllocationData)
1506 Вызывает check(AllocationData.IsAllocated())
1507 Вызывает check(AllocationData.GetSize() == Size)
1508 Вызывает check(Type == ResourceLocationType::eSubAllocation)
1509 Вызывает check(GetMappedBaseAddress() == nullptr)
1512 Объявляет — FD3D12Resource* CurrentResource = GetResource();
1513 Объявляет — FD3D12PoolAllocator* NewAllocator = GetPoolAllocator();
1515 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CurrentResource->GetName(), FName("FD3D12ResourceLocation::OnAllocationMoved"), NAME_None)
1518 Объявляет — const bool bTrackingAllAllocations = GetParentDevice()->GetParentAdapter()->IsTrackingAllAllocations();
1519 Объявляет — const bool bMemoryTrace = bTrackingAllAllocations || GPUVirtualAddress != 0;
1522 Если (NewAllocator->GetAllocationStrategy() == EResourceAllocationStrategy::kManualSubAllocation)
1524   Вызывает check(!CurrentResource->IsPlacedResource())
1525   Объявляет — D3D12_GPU_VIRTUAL_ADDRESS OldGPUAddress = GPUVirtualAddress;
1526   Записывает в OffsetFromBaseOfResource значение AllocationData.GetOffset()
1527   Записывает в UnderlyingResource значение NewAllocator->GetBackingResource(*this)
1528   Записывает в GPUVirtualAddress значение UnderlyingResource->GetGPUVirtualAddress() + OffsetFromBaseOfResource
1530   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
1531     Если (bMemoryTrace)
1533       Вызывает MemoryTrace_ReallocFree(OldGPUAddress, EMemoryTraceRootHeap::VideoMemory)
1534       Вызывает MemoryTrace_ReallocAlloc(GPUVirtualAddress, AllocationData.GetSize(), AllocationData.GetAlignment(), EMemoryTraceRootHeap::VideoMemory)
1538 Иначе
1540   Вызывает check(CurrentResource->IsPlacedResource())
1541   Вызывает check(OffsetFromBaseOfResource == 0)
1543   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
1544     Если (bMemoryTrace)
1547       Вызывает MemoryTrace_Free(GPUVirtualAddress, EMemoryTraceRootHeap::VideoMemory)
1551   Объявляет — FD3D12HeapAndOffset HeapAndOffset = NewAllocator->GetBackingHeapAndAllocationOffsetInBytes(*this);
1553   Записывает в OutD3D12Access значение ED3D12Access::Unknown
1554   Объявляет — ED3D12ResourceStateMode ResourceStateMode;
1555   Если (CurrentResource->RequiresResourceStateTracking())
1559     Записывает в OutD3D12Access значение ED3D12Access::CopyDest
1560     Записывает в ResourceStateMode значение ED3D12ResourceStateMode::MultiState
1562   Иначе
1564     Записывает в OutD3D12Access значение CurrentResource->GetDefaultAccess()
1565     Записывает в ResourceStateMode значение ED3D12ResourceStateMode::Default
1569   Объявляет — D3D12_CLEAR_VALUE* ClearValue = nullptr;
1571   Объявляет — FName Name = CurrentResource->GetName();
1573   Объявляет — FD3D12Resource* NewResource = nullptr;
1574   Объявляет — FD3D12Adapter* const Adapter = CurrentResource->GetParentDevice()->GetParentAdapter();
1575   Вызывает VERIFYD3D12RESULT( Adapter->CreatePlacedResource( CurrentResource->GetDesc(), HeapAndOffset.Heap, HeapAndOffset.Offset, OutD3D12Access, ResourceStateMode, OutD3D12Access, ClearValue, &NewResource, *Name.ToString()))
1587   Записывает в UnderlyingResource значение NewResource
1588   Записывает в GPUVirtualAddress значение UnderlyingResource->GetGPUVirtualAddress() + OffsetFromBaseOfResource
1592 Цикл — for (FRHIPoolAllocationData* OtherAlias = AllocationData.GetFirstAlias(); OtherAlias; OtherAlias = OtherAlias->GetNext())
1594   Объявляет — FD3D12ResourceLocation* OtherResourceLocation = (FD3D12ResourceLocation*)OtherAlias->GetOwner();
1596   Записывает в OtherResourceLocation->OffsetFromBaseOfResource значение OffsetFromBaseOfResource
1597   Записывает в OtherResourceLocation->UnderlyingResource значение UnderlyingResource
1598   Записывает в OtherResourceLocation->GPUVirtualAddress значение GPUVirtualAddress
1602 Вызывает Owner->ResourceRenamed(Contexts)
1604 Если (OutD3D12Access == ED3D12Access::Unknown)
1606   Объявляет — FD3D12Texture* CurrentResourceRHITexture = nullptr;
1608   Если (CurrentResource->GetDesc().Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
1610     Объявляет — FD3D12Buffer* CurrentResourceRHIBuffer = (FD3D12Buffer*)Owner;
1611     Записывает в OutD3D12Access значение ConvertToD3D12Access(CurrentResourceRHIBuffer->GetTrackedAccess_Unsafe())
1613   Иначе
1615     Записывает в CurrentResourceRHITexture значение (FD3D12Texture*)Owner
1616     Записывает в OutD3D12Access значение ConvertToD3D12Access(CurrentResourceRHITexture->GetTrackedAccess_Unsafe())
1620 Вызывает check(IsValidAccess(OutD3D12Access))
1621 Вызывает check(OutD3D12Access != ED3D12Access::Unknown)
1623 Возвращает true
```

<a id="sym-1268624"></a>

## FD3D12ResourceLocation::UnlockPoolData

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1627 · function

```
void FD3D12ResourceLocation::UnlockPoolData()
```

AST · строки 1627–1633

```
1629 Если (AllocatorType == AT_Pool)
1631   Вызывает GetPoolAllocatorPrivateData().PoolData.Unlock()
```

<a id="sym-1268625"></a>

## FD3D12ResourceLocation::IsStandaloneOrPooledPlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1635 · function

```
bool FD3D12ResourceLocation::IsStandaloneOrPooledPlacedResource() const
```

AST · строки 1635–1640

```
1637 Объявляет — bool bStandalone = Type == ResourceLocationType::eStandAlone;
1638 Объявляет — bool bPoolPlacedResource = (!bStandalone && AllocatorType == AT_Pool) ? PoolAllocator->GetAllocationStrategy() == EResourceAllocationStrategy::kPlacedResource : false;
1639 Возвращает bStandalone || bPoolPlacedResource
```

<a id="sym-1268626"></a>

## FD3D12DynamicRHI::RHIReplaceResources

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1642 · function

```
void FD3D12DynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 1642–1696

```
1644 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FD3D12DynamicRHI::RHIReplaceResources"), [ReplaceInfos = MoveTemp(ReplaceInfos)](FD3D12ContextArray const& Contexts) { for (FRHIResourceReplaceInfo const& Info : ReplaceInfos) { switch (Info.GetType()) { default: checkNoEntry(); break; case FRHIResourceReplaceInfo::EType::Buffer: { FD3D12Buffer* Dst = ResourceCast(Info.GetBuffer().Dst); FD3D12Buffer* Src = ResourceCast(Info.GetBuffer().Src); if (Src) { // The source buffer should not have any associated views. check(!Src->HasLinkedViews()); Dst->TakeOwnership(*Src); } else { Dst->ReleaseOwnership(); } Dst->ResourceRenamed(Contexts); } break; #if D3D12_RHI_RAYTRACING case FRHIResourceReplaceInfo::EType::RTGeometry: { FD3D12RayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src); FD3D12RayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst); if (Src) { Dst->Swap(*Src); } else { Dst->ReleaseUnderlyingResource(); } } break; #endif // D3D12_RHI_RAYTRACING } } } )
```

<a id="sym-1268627"></a>

## FD3D12DynamicRHI::RHIReplaceResources::__anon576bd13c0202

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1646 · function

```
FD3D12DynamicRHI::RHIReplaceResources::__anon576bd13c0202(FD3D12ContextArray const& Contexts)
```

Лямбда AST · строки 1646–1694

```
1645 Захват лямбды — [ReplaceInfos = MoveTemp(ReplaceInfos)]
1647 Перебор — for (FRHIResourceReplaceInfo const& Info : ReplaceInfos)
1649   Выбор ветви — switch (Info.GetType())
1651     Ветка default
1652       Вызывает checkNoEntry()
1653       Выходит из ближайшего цикла или switch — break;
1655     Ветка FRHIResourceReplaceInfo::EType::Buffer
1657       Объявляет — FD3D12Buffer* Dst = ResourceCast(Info.GetBuffer().Dst);
1658       Объявляет — FD3D12Buffer* Src = ResourceCast(Info.GetBuffer().Src);
1660       Если (Src)
1663         Вызывает check(!Src->HasLinkedViews())
1664         Вызывает Dst->TakeOwnership(*Src)
1666       Иначе
1668         Вызывает Dst->ReleaseOwnership()
1671       Вызывает Dst->ResourceRenamed(Contexts)
1673       Выходит из ближайшего цикла или switch — break;
1675     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1676       Ветка FRHIResourceReplaceInfo::EType::RTGeometry
1678         Объявляет — FD3D12RayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src);
1679         Объявляет — FD3D12RayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst);
1681         Если (Src)
1683           Вызывает Dst->Swap(*Src)
1685         Иначе
1687           Вызывает Dst->ReleaseUnderlyingResource()
1690         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1268628"></a>

## FD3D12DynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1698 · function

```
void FD3D12DynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

AST с фрагментами · строки 1698–1730

```
1700 Вызывает RHICmdList.EnqueueLambda([AddressesPtr, Resources, GPUIndex](FRHICommandListBase&) { TRACE_CPUPROFILER_EVENT_SCOPE(RHIWriteResourceGPUAddresses); for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex) { const FRHIResource* Resource = Resources[ResourceIndex]; if (Resource->GetType() == RRT_Buffer) { const FD3D12Buffer* Buffer = ResourceCast(static_cast<const FRHIBuffer*>(Resource), GPUIndex); AddressesPtr[ResourceIndex] = Buffer->GetGPUVirtualAddress(); } else if (Resource->GetType() == RRT_Texture) { unimplemented(); } #if D3D12_RHI_RAYTRACING else if (Resource->GetType() == RRT_RayTracingGeometry) { const FD3D12RayTracingGeometry* RayTracingGeometry = ResourceCast(static_cast<const FRHIRayTracingGeometry*>(Resource)); AddressesPtr[ResourceIndex] = RayTracingGeometry->GetGPUVirtualAddress(GPUIndex); } #endif else { checkNoEntry(); } } })
```

<a id="sym-1268629"></a>

## FD3D12DynamicRHI::RHIWriteResourceGPUAddresses::__anon576bd13c0302

Source/Runtime/D3D12RHI/Private/D3D12Resources.cpp, строка 1701 · function

```
FD3D12DynamicRHI::RHIWriteResourceGPUAddresses::__anon576bd13c0302(FRHICommandListBase&)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1268629)

<a id="sym-1268630"></a>

## ApplyCustomTextureLayout

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 47 · prototype

```
void ApplyCustomTextureLayout(FD3D12ResourceDesc & TextureLayout,FD3D12Adapter & Adapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268631"></a>

## FD3D12PendingResourceBarrier::FD3D12PendingResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 64 · function

```
FD3D12PendingResourceBarrier::FD3D12PendingResourceBarrier(FD3D12Resource * Resource,D3D12_RESOURCE_STATES State,uint32 SubResource)
```

AST · строки 64–68

```
65 Инициализирует — : Resource(Resource) , State(State) , SubResource(SubResource)
68 Пустое тело функции.
```

<a id="sym-1268632"></a>

## FD3D12Heap::FD3D12Heap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 74 · prototype

```
FD3D12Heap::FD3D12Heap(FD3D12Device * Parent,FRHIGPUMask VisibleNodes,HeapId InTraceParentHeapId=EMemoryTraceRootHeap::VideoMemory)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268595)

<a id="sym-1268633"></a>

## FD3D12Heap::~FD3D12Heap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 75 · prototype

```
FD3D12Heap::~FD3D12Heap()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268596)

<a id="sym-1268634"></a>

## FD3D12Heap::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 77 · function

```
ID3D12Heap * FD3D12Heap::GetHeap() const
```

Возвращает результат Heap.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Heap.GetReference()
```

<a id="sym-1268635"></a>

## FD3D12Heap::SetHeap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 78 · prototype

```
void FD3D12Heap::SetHeap(ID3D12Heap * HeapIn,const TCHAR * const InName,bool bTrack=true,bool bForceGetGPUAddress=false)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268598)

<a id="sym-1268636"></a>

## FD3D12Heap::BeginTrackingResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 80 · prototype

```
void FD3D12Heap::BeginTrackingResidency(uint64 Size)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268600)

<a id="sym-1268637"></a>

## FD3D12Heap::DisallowTrackingResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 81 · prototype

```
void FD3D12Heap::DisallowTrackingResidency()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268599)

<a id="sym-1268638"></a>

## FD3D12Heap::DeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 83 · prototype

```
void FD3D12Heap::DeferDelete()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268597)

<a id="sym-1268639"></a>

## FD3D12Heap::GetName

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 85 · function

```
FName FD3D12Heap::GetName() const
```

AST · строки 85–85

```
85 Возвращает HeapName
```

<a id="sym-1268640"></a>

## FD3D12Heap::GetHeapDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 86 · function

```
D3D12_HEAP_DESC FD3D12Heap::GetHeapDesc() const
```

AST · строки 86–86

```
86 Возвращает HeapDesc
```

<a id="sym-1268641"></a>

## FD3D12Heap::GetResidencyHandles

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 87 · function

```
TConstArrayView<FD3D12ResidencyHandle * > FD3D12Heap::GetResidencyHandles()
```

AST с фрагментами · строки 87–100

```
89 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
90   Если (bRequiresResidencyTracking)
92     Вызывает checkf(ResidencyHandle, TEXT("Resource requires residency tracking, but BeginTrackingResidency() was not called."))
93     Возвращает MakeArrayView(&ResidencyHandle, 1)
95   Фрагмент с неоднозначным синтаксисом — else
98 Возвращает {}
```

<a id="sym-1268642"></a>

## FD3D12Heap::GetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 101 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12Heap::GetGPUVirtualAddress() const
```

AST · строки 101–101

```
101 Возвращает GPUVirtualAddress
```

<a id="sym-1268643"></a>

## FD3D12Heap::SetIsTransient

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 102 · function

```
void FD3D12Heap::SetIsTransient(bool bInIsTransient)
```

Выполняет присваивание bIsTransient из bInIsTransient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в bIsTransient значение bInIsTransient
```

<a id="sym-1268644"></a>

## FD3D12Heap::GetIsTransient

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 103 · function

```
bool FD3D12Heap::GetIsTransient() const
```

AST · строки 103–103

```
103 Возвращает bIsTransient
```

<a id="sym-1268645"></a>

## TZeroedStruct::TZeroedStruct

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 126 · function

```
TZeroedStruct::TZeroedStruct()
```

AST · строки 126–129

```
128 Вызывает FMemory::Memzero(this, sizeof(T))
```

<a id="sym-1268646"></a>

## FD3D12ResourceDesc::FD3D12ResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 134 · function

```
FD3D12ResourceDesc::FD3D12ResourceDesc()
```

AST · строки 134–137

```
134 Инициализирует — : TZeroedStruct<FD3D12ResourceDesc>()
136 Пустое тело функции.
```

<a id="sym-1268647"></a>

## FD3D12ResourceDesc::FD3D12ResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 138 · function

```
FD3D12ResourceDesc::FD3D12ResourceDesc(const CD3DX12_RESOURCE_DESC & Other)
```

AST · строки 138–142

```
139 Инициализирует — : TZeroedStruct<FD3D12ResourceDesc>() , D3D12_RESOURCE_DESC(Other)
141 Пустое тело функции.
```

<a id="sym-1268648"></a>

## FD3D12ResourceDesc::FD3D12ResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 145 · function

```
FD3D12ResourceDesc::FD3D12ResourceDesc(const D3D12_RESOURCE_DESC & Other)
```

AST · строки 145–149

```
146 Инициализирует — : TZeroedStruct<FD3D12ResourceDesc>() , D3D12_RESOURCE_DESC(Other)
148 Пустое тело функции.
```

<a id="sym-1268649"></a>

## FD3D12ResourceDesc::NeedsUAVAliasWorkarounds

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 169 · function

```
bool FD3D12ResourceDesc::NeedsUAVAliasWorkarounds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-1268650"></a>

## FD3D12ResourceDesc::SupportsUncompressedUAV

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 170 · function

```
bool FD3D12ResourceDesc::SupportsUncompressedUAV() const
```

Результат определяет оператор != для левого операнда UAVPixelFormat и правого операнда PF_Unknown.

AST · строки 170–170

```
170 Возвращает UAVPixelFormat != PF_Unknown
```

<a id="sym-1268651"></a>

## FD3D12ResourceDesc::GetCastableFormats

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 172 · prototype

```
TArray<DXGI_FORMAT,TInlineAllocator<4>> FD3D12ResourceDesc::GetCastableFormats() const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268586)

<a id="sym-1268652"></a>

## FD3D12ResourceDesc::NeedsUAVAliasWorkarounds

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 174 · function

```
bool FD3D12ResourceDesc::NeedsUAVAliasWorkarounds() const
```

Результат определяет оператор != для левого операнда UAVPixelFormat и правого операнда PF_Unknown.

AST · строки 174–174

```
174 Возвращает UAVPixelFormat != PF_Unknown
```

<a id="sym-1268653"></a>

## FD3D12ResourceDesc::SupportsUncompressedUAV

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 175 · function

```
bool FD3D12ResourceDesc::SupportsUncompressedUAV() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-1268654"></a>

## FD3D12Resource::FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 240 · prototype

```
FD3D12Resource::FD3D12Resource()
```

Явное объявление · строки 240–240

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1268655"></a>

## FD3D12Resource::FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 241 · prototype

```
FD3D12Resource::FD3D12Resource(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,ID3D12Resource * InResource,ED3D12Access InInitialD3D12Access,FD3D12ResourceDesc const & InDesc,FD3D12Heap * InHeap=nullptr,D3D12_HEAP_TYPE InHeapType=D3D12_HEAP_TYPE_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268656"></a>

## FD3D12Resource::FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 249 · prototype

```
FD3D12Resource::FD3D12Resource(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,ID3D12Resource * InResource,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,FD3D12ResourceDesc const & InDesc,FD3D12Heap * InHeap,D3D12_HEAP_TYPE InHeapType)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268588)

<a id="sym-1268657"></a>

## FD3D12Resource::~FD3D12Resource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 259 · prototype

```
FD3D12Resource::~FD3D12Resource()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268589)

<a id="sym-1268658"></a>

## FD3D12Resource::operator ID3D12Resource&

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 261 · function

```
FD3D12Resource::operator ID3D12Resource&()
```

Границы Ctags · строки 261–261

```
261 Возвращает *Resource
```

<a id="sym-1268659"></a>

## FD3D12Resource::GetResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 263 · function

```
ID3D12Resource * FD3D12Resource::GetResource() const
```

Возвращает результат Resource.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает Resource.GetReference()
```

<a id="sym-1268660"></a>

## FD3D12Resource::GetUAVAccessResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 266 · function

```
const D3D12_RESOURCE_DESC * FD3D12Resource::GetUAVAccessResourceDesc() const
```

Возвращает результат UAVAccessResourceDesc.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает UAVAccessResourceDesc.Get()
```

<a id="sym-1268661"></a>

## FD3D12Resource::SetUAVAccessResourceDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 271 · function

```
void FD3D12Resource::SetUAVAccessResourceDesc(const D3D12_RESOURCE_DESC & InUAVAccessResourceDesc)
```

AST · строки 271–274

```
273 Записывает в UAVAccessResourceDesc значение MakeUnique<D3D12_RESOURCE_DESC>(InUAVAccessResourceDesc)
```

<a id="sym-1268662"></a>

## FD3D12Resource::Map

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 277 · function

```
void * FD3D12Resource::Map(const D3D12_RANGE * ReadRange=nullptr)
```

AST · строки 277–292

```
279 Если (NumMapCalls == 0)
281   Вызывает check(Resource)
282   Вызывает check(ResourceBaseAddress == nullptr)
283   Вызывает VERIFYD3D12RESULT(Resource->Map(0, ReadRange, &ResourceBaseAddress))
285 Иначе
287   Вызывает check(ResourceBaseAddress)
289 Операция — ++NumMapCalls
291 Возвращает ResourceBaseAddress
```

<a id="sym-1268663"></a>

## FD3D12Resource::Unmap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 294 · function

```
void FD3D12Resource::Unmap()
```

AST · строки 294–306

```
296 Вызывает check(Resource)
297 Вызывает check(ResourceBaseAddress)
298 Вызывает check(NumMapCalls > 0)
300 Операция — --NumMapCalls
301 Если (NumMapCalls == 0)
303   Вызывает Resource->Unmap(0, nullptr)
304   Записывает в ResourceBaseAddress значение nullptr
```

<a id="sym-1268664"></a>

## FD3D12Resource::GetPageable

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 308 · prototype

```
ID3D12Pageable * FD3D12Resource::GetPageable()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268592)

<a id="sym-1268665"></a>

## FD3D12Resource::GetDesc

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 309 · function

```
const FD3D12ResourceDesc & FD3D12Resource::GetDesc() const
```

Границы Ctags · строки 309–309

```
309 Возвращает Desc
```

<a id="sym-1268666"></a>

## FD3D12Resource::GetHeapType

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 310 · function

```
D3D12_HEAP_TYPE FD3D12Resource::GetHeapType() const
```

AST · строки 310–310

```
310 Возвращает HeapType
```

<a id="sym-1268667"></a>

## FD3D12Resource::GetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 311 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12Resource::GetGPUVirtualAddress() const
```

AST · строки 311–311

```
311 Возвращает GPUVirtualAddress
```

<a id="sym-1268668"></a>

## FD3D12Resource::SetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 312 · function

```
void FD3D12Resource::SetGPUVirtualAddress(D3D12_GPU_VIRTUAL_ADDRESS Value)
```

Выполняет присваивание GPUVirtualAddress из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–312

```
312 Записывает в GPUVirtualAddress значение Value
```

<a id="sym-1268669"></a>

## FD3D12Resource::GetResourceBaseAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 313 · function

```
void * FD3D12Resource::GetResourceBaseAddress() const
```

AST · строки 313–313

```
313 Вызывает check(ResourceBaseAddress)
313 Возвращает ResourceBaseAddress
```

<a id="sym-1268670"></a>

## FD3D12Resource::GetMipLevels

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 314 · function

```
uint16 FD3D12Resource::GetMipLevels() const
```

AST · строки 314–314

```
314 Возвращает Desc.MipLevels
```

<a id="sym-1268671"></a>

## FD3D12Resource::GetArraySize

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 315 · function

```
uint16 FD3D12Resource::GetArraySize() const
```

AST · строки 315–315

```
315 Возвращает (Desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D) ? 1 : Desc.DepthOrArraySize
```

<a id="sym-1268672"></a>

## FD3D12Resource::GetPlaneCount

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 316 · function

```
uint8 FD3D12Resource::GetPlaneCount() const
```

AST · строки 316–316

```
316 Возвращает PlaneCount
```

<a id="sym-1268673"></a>

## FD3D12Resource::GetSubresourceCount

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 317 · function

```
uint16 FD3D12Resource::GetSubresourceCount() const
```

AST · строки 317–317

```
317 Возвращает SubresourceCount
```

<a id="sym-1268674"></a>

## FD3D12Resource::GetInitialAccess

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 318 · function

```
ED3D12Access FD3D12Resource::GetInitialAccess() const
```

AST · строки 318–318

```
318 Возвращает InitialD3D12Access
```

<a id="sym-1268675"></a>

## FD3D12Resource::GetDefaultAccess

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 319 · function

```
ED3D12Access FD3D12Resource::GetDefaultAccess() const
```

AST · строки 319–319

```
319 Возвращает DefaultD3D12Access
```

<a id="sym-1268676"></a>

## FD3D12Resource::GetCompressedState

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 321 · function

```
D3D12_RESOURCE_STATES FD3D12Resource::GetCompressedState() const
```

AST · строки 321–321

```
321 Возвращает CompressedState
```

<a id="sym-1268677"></a>

## FD3D12Resource::SetCompressedState

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 322 · function

```
void FD3D12Resource::SetCompressedState(D3D12_RESOURCE_STATES State)
```

Выполняет присваивание CompressedState из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–322

```
322 Записывает в CompressedState значение State
```

<a id="sym-1268678"></a>

## FD3D12Resource::RequiresResourceStateTracking

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 324 · function

```
bool FD3D12Resource::RequiresResourceStateTracking() const
```

AST · строки 324–324

```
324 Возвращает bRequiresResourceStateTracking
```

<a id="sym-1268679"></a>

## FD3D12Resource::IsBackBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 326 · function

```
bool FD3D12Resource::IsBackBuffer() const
```

AST · строки 326–326

```
326 Возвращает Desc.bBackBuffer
```

<a id="sym-1268680"></a>

## FD3D12Resource::SetName

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 328 · function

```
void FD3D12Resource::SetName(const TCHAR * Name)
```

AST · строки 328–337

```
332 Если (DebugName != Name)
334   Записывает в DebugName значение FName(Name)
335   Вызывает SetD3D12ObjectName(GetResource(), Name)
```

<a id="sym-1268681"></a>

## FD3D12Resource::GetName

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 339 · function

```
FName FD3D12Resource::GetName() const
```

AST · строки 339–342

```
341 Возвращает DebugName
```

<a id="sym-1268682"></a>

## FD3D12Resource::DoNotDeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 344 · function

```
void FD3D12Resource::DoNotDeferDelete()
```

Выполняет присваивание bDeferDelete из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–347

```
346 Записывает в bDeferDelete значение false
```

<a id="sym-1268683"></a>

## FD3D12Resource::ShouldDeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 349 · function

```
bool FD3D12Resource::ShouldDeferDelete() const
```

AST · строки 349–349

```
349 Возвращает bDeferDelete
```

<a id="sym-1268684"></a>

## FD3D12Resource::DeferDelete

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 350 · prototype

```
void FD3D12Resource::DeferDelete()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268594)

<a id="sym-1268685"></a>

## FD3D12Resource::IsReservedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 352 · function

```
bool FD3D12Resource::IsReservedResource() const
```

Возвращает результат ReservedResourceData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает ReservedResourceData.IsValid()
```

<a id="sym-1268686"></a>

## FD3D12Resource::IsPlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 353 · function

```
bool FD3D12Resource::IsPlacedResource() const
```

AST · строки 353–353

```
353 Возвращает Heap.GetReference() != nullptr
```

<a id="sym-1268687"></a>

## FD3D12Resource::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 354 · function

```
FD3D12Heap * FD3D12Resource::GetHeap() const
```

AST · строки 354–354

```
354 Возвращает Heap
```

<a id="sym-1268688"></a>

## FD3D12Resource::IsDepthStencilResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 355 · function

```
bool FD3D12Resource::IsDepthStencilResource() const
```

AST · строки 355–355

```
355 Возвращает bDepthStencil
```

<a id="sym-1268689"></a>

## FD3D12Resource::GetCommittedReservedResourceSize

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 357 · function

```
uint64 FD3D12Resource::GetCommittedReservedResourceSize() const
```

AST · строки 357–361

```
359 Вызывает check(IsReservedResource())
360 Возвращает ReservedResourceData->NumCommittedTiles * (uint64)GRHIGlobals.ReservedResources.TileSizeInBytes
```

<a id="sym-1268690"></a>

## FD3D12Resource::NeedsDeferredResidencyUpdate

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 363 · function

```
bool FD3D12Resource::NeedsDeferredResidencyUpdate() const
```

Возвращает результат IsReservedResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает IsReservedResource()
```

<a id="sym-1268691"></a>

## FD3D12Resource::StartTrackingForResidency

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 365 · prototype

```
void FD3D12Resource::StartTrackingForResidency()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268593)

<a id="sym-1268692"></a>

## FD3D12Resource::IsResident

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 367 · function

```
bool FD3D12Resource::IsResident() const
```

AST · строки 367–398

```
369 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
371   Если (NeedsDeferredResidencyUpdate())
375     Возвращает true
378   Объявляет — TConstArrayView<FD3D12ResidencyHandle*> ResidencyHandles = GetResidencyHandles();
379   Если (ResidencyHandles.IsEmpty())
382     Возвращает true
387   Перебор — for (FD3D12ResidencyHandle* Handle : ResidencyHandles)
389     Если (Handle->ResidencyStatus == FD3D12ResidencyHandle::RESIDENCY_STATUS::RESIDENT)
391       Возвращает true
394   Возвращает false
395   Ветка препроцессора — #else // ENABLE_RESIDENCY_MANAGEMENT
396     Возвращает true
```

<a id="sym-1268693"></a>

## FD3D12Resource::GetResidencyHandles

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 400 · function

```
TConstArrayView<FD3D12ResidencyHandle * > FD3D12Resource::GetResidencyHandles() const
```

AST · строки 400–423

```
402 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
403   Если (!bRequiresResidencyTracking)
405     Возвращает {}
407   Иначе
407     Если (IsPlacedResource())
409       Возвращает Heap->GetResidencyHandles()
411     Иначе
411       Если (IsReservedResource())
413         Возвращает ReservedResourceData->ResidencyHandles
415       Иначе
417         Вызывает checkf(ResidencyHandle, TEXT("Resource requires residency tracking, but StartTrackingForResidency() was not called."))
418         Возвращает MakeArrayView(&ResidencyHandle, 1)
420   Ветка препроцессора — #else // ENABLE_RESIDENCY_MANAGEMENT
421     Возвращает {}
```

<a id="sym-1268694"></a>

## FD3D12Resource::GetBackingHeapsGpuAddresses

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 426 · function

```
void FD3D12Resource::GetBackingHeapsGpuAddresses(TLambda && Lambda) const
```

AST · строки 426–435

```
428 Если (IsReservedResource())
430   Перебор — for (TRefCountPtr<FD3D12Heap>& BackingHeap: ReservedResourceData->BackingHeaps)
432     Вызывает Lambda(BackingHeap->GetGPUVirtualAddress(), BackingHeap->GetGPUVirtualAddress(), BackingHeap->GetHeapDesc().SizeInBytes)
```

<a id="sym-1268695"></a>

## FD3D12Resource::FD3D12ResourceTypeHelper::FD3D12ResourceTypeHelper

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 439 · function

```
FD3D12Resource::FD3D12ResourceTypeHelper::FD3D12ResourceTypeHelper(const FD3D12ResourceDesc & Desc,D3D12_HEAP_TYPE HeapType)
```

AST · строки 439–448

```
439 Инициализирует — : bSRV(!EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)), bDSV(EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL)), bRTV(EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)), bUAV(EnumHasAnyFlags(Desc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)), bWritable(bDSV || bRTV || bUAV), bSRVOnly(bSRV && !bWritable), bBuffer(Desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER), bReadBackResource(HeapType == D3D12_HEAP_TYPE_READBACK)
448 Пустое тело функции.
```

<a id="sym-1268696"></a>

## FD3D12Resource::FD3D12ResourceTypeHelper::GetOptimalInitialD3D12Access

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 450 · function

```
ED3D12Access FD3D12Resource::FD3D12ResourceTypeHelper::GetOptimalInitialD3D12Access(ED3D12Access InD3D12Access,bool bAccurateWriteableStates) const
```

AST · строки 450–485

```
454 Если (!bSRVOnly && InD3D12Access != ED3D12Access::Unknown)
456   Возвращает InD3D12Access
459 Если (bSRVOnly)
461   Возвращает ED3D12Access::SRVGraphics
463 Иначе
463   Если (bBuffer && !bUAV)
465     Возвращает (bReadBackResource) ? ED3D12Access::CopyDest : ED3D12Access::GenericRead
467   Иначе
467     Если (bWritable && bAccurateWriteableStates)
469       Если (bDSV)
471         Возвращает ED3D12Access::DSVWrite
473       Иначе
473         Если (bRTV)
475           Возвращает ED3D12Access::RTV
477         Иначе
477           Если (bUAV)
479             Вызывает check(InD3D12Access != ED3D12Access::Unknown)
480             Возвращает ED3D12Access::UAVMask
484 Возвращает ED3D12Access::Common
```

<a id="sym-1268697"></a>

## FD3D12Resource::CommitReservedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 499 · prototype

```
void FD3D12Resource::CommitReservedResource(ID3D12CommandQueue * D3DCommandQueue,uint64 RequiredCommitSizeInBytes)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268590)

Комментарий исходника

```
Note: RequiredCommitSizeInBytes is clamped to the maximum size of the resource.
Use UINT64_MAX to commit the entire resource.
```

<a id="sym-1268698"></a>

## FD3D12Resource::InitializeResourceState

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 502 · function

```
void FD3D12Resource::InitializeResourceState(const D3D12_HEAP_PROPERTIES * InHeapProps,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access)
```

AST · строки 502–542

```
508 Вызывает check(IsValidAccess(InDefaultD3D12Access))
509 Вызывает check(IsValidAccess(InInitialD3D12Access))
511 Записывает в SubresourceCount значение GetMipLevels() * GetArraySize() * GetPlaneCount()
513 Если (InResourceStateMode == ED3D12ResourceStateMode::SingleState)
516   Вызывает check(InInitialD3D12Access != ED3D12Access::Unknown)
517   Вызывает check(InDefaultD3D12Access != ED3D12Access::Unknown)
519   Ветка препроцессора — #if UE_BUILD_DEBUG
520     Вызывает FPlatformAtomics::InterlockedIncrement(&NoStateTrackingResourceCount)
522   Записывает в InitialD3D12Access значение InInitialD3D12Access
523   Записывает в DefaultD3D12Access значение InDefaultD3D12Access
524   Записывает в bRequiresResourceStateTracking значение false
526 Иначе
528   Вызывает DetermineResourceStates(InHeapProps, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access)
531 Если (bRequiresResourceStateTracking)
533   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
535     Вызывает check(!EnumHasAnyFlags(InInitialD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite) || !EnumHasAnyFlags(InDefaultD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
539   Вызывает check(InInitialD3D12Access != ED3D12Access::Unknown)
540   Записывает в InitialD3D12Access значение InInitialD3D12Access
```

<a id="sym-1268699"></a>

## FD3D12Resource::DetermineResourceStates

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 544 · function

```
void FD3D12Resource::DetermineResourceStates(const D3D12_HEAP_PROPERTIES * InHeapProps,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access)
```

AST · строки 544–582

```
550 Объявляет — const FD3D12ResourceTypeHelper Type(Desc, HeapType);
552 Записывает в bDepthStencil значение Type.bDSV
554 Ветка препроцессора — #ifdef PLATFORM_SUPPORTS_RESOURCE_COMPRESSION
555   Вызывает SetCompressedState(D3D12_RESOURCE_STATE_COMMON)
558 Если (!Type.bWritable && InResourceStateMode != ED3D12ResourceStateMode::MultiState)
560   Записывает в bRequiresResourceStateTracking значение false
562   Ветка препроцессора — #if UE_BUILD_DEBUG
563     Вызывает FPlatformAtomics::InterlockedIncrement(&NoStateTrackingResourceCount)
565   Если (InDefaultD3D12Access != ED3D12Access::Unknown)
567     Записывает в DefaultD3D12Access значение InDefaultD3D12Access
569   Иначе
569     Если (Type.bBuffer)
571       Записывает в DefaultD3D12Access значение DetermineInitialBufferD3D12Access(HeapType, InHeapProps)
573     Иначе
575       Вызывает check(Type.bSRVOnly)
576       Записывает в DefaultD3D12Access значение ED3D12Access::SRVGraphics
579   Вызывает check(InInitialD3D12Access != ED3D12Access::Unknown)
580   Записывает в InitialD3D12Access значение InInitialD3D12Access
```

<a id="sym-1268700"></a>

## FD3D12BuddyAllocatorPrivateData::Init

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 592 · function

```
void FD3D12BuddyAllocatorPrivateData::Init()
```

AST · строки 592–596

```
594 Записывает в Offset значение 0
595 Записывает в Order значение 0
```

<a id="sym-1268701"></a>

## FD3D12PoolAllocatorPrivateData::Init

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 603 · function

```
void FD3D12PoolAllocatorPrivateData::Init()
```

Передаёт управление PoolData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает PoolData.Reset()
```

<a id="sym-1268702"></a>

## FD3D12ResourceLocation::FD3D12ResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 636 · prototype

```
FD3D12ResourceLocation::FD3D12ResourceLocation(FD3D12Device * Parent)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268610)

<a id="sym-1268703"></a>

## FD3D12ResourceLocation::FD3D12ResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 637 · function

```
FD3D12ResourceLocation::FD3D12ResourceLocation(FD3D12ResourceLocation && Other)
```

AST · строки 637–641

```
638 Инициализирует — : FD3D12ResourceLocation(Other.GetParentDevice())
640 Вызывает TransferOwnership(*this, Other)
```

<a id="sym-1268704"></a>

## FD3D12ResourceLocation::~FD3D12ResourceLocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 643 · prototype

```
FD3D12ResourceLocation::~FD3D12ResourceLocation()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268611)

<a id="sym-1268705"></a>

## FD3D12ResourceLocation::Clear

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 645 · prototype

```
void FD3D12ResourceLocation::Clear()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268612)

<a id="sym-1268706"></a>

## FD3D12ResourceLocation::TransferOwnership

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 648 · prototype

```
void FD3D12ResourceLocation::TransferOwnership(FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268616)

Комментарий исходника

```
Transfers the contents of 1 resource location to another, destroying the original but preserving the underlying resource
```

<a id="sym-1268707"></a>

## FD3D12ResourceLocation::SetOwner

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 651 · function

```
void FD3D12ResourceLocation::SetOwner(FD3D12BaseShaderResource * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 651–651

```
651 Записывает в Owner значение InOwner
```

<a id="sym-1268708"></a>

## FD3D12ResourceLocation::SetType

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 652 · function

```
void FD3D12ResourceLocation::SetType(ResourceLocationType Value)
```

Выполняет присваивание Type из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 652–652

```
652 Записывает в Type значение Value
```

<a id="sym-1268709"></a>

## FD3D12ResourceLocation::SetResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 653 · prototype

```
void FD3D12ResourceLocation::SetResource(FD3D12Resource * Value)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268621)

<a id="sym-1268710"></a>

## FD3D12ResourceLocation::SetAllocator

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 655 · function

```
void FD3D12ResourceLocation::SetAllocator(FD3D12BaseAllocatorType * Value)
```

AST · строки 655–655

```
655 Записывает в Allocator значение Value
655 Записывает в AllocatorType значение AT_Default
```

<a id="sym-1268711"></a>

## FD3D12ResourceLocation::SetPoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 656 · function

```
void FD3D12ResourceLocation::SetPoolAllocator(FD3D12PoolAllocator * Value)
```

AST · строки 656–656

```
656 Записывает в PoolAllocator значение Value
656 Записывает в AllocatorType значение AT_Pool
```

<a id="sym-1268712"></a>

## FD3D12ResourceLocation::ClearAllocator

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 658 · function

```
void FD3D12ResourceLocation::ClearAllocator()
```

AST · строки 658–658

```
658 Записывает в Allocator значение nullptr
658 Записывает в AllocatorType значение AT_Unknown
```

<a id="sym-1268713"></a>

## FD3D12ResourceLocation::SetMappedBaseAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 660 · function

```
void FD3D12ResourceLocation::SetMappedBaseAddress(void * Value)
```

Выполняет присваивание MappedBaseAddress из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–660

```
660 Записывает в MappedBaseAddress значение Value
```

<a id="sym-1268714"></a>

## FD3D12ResourceLocation::SetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 661 · function

```
void FD3D12ResourceLocation::SetGPUVirtualAddress(D3D12_GPU_VIRTUAL_ADDRESS Value)
```

Выполняет присваивание GPUVirtualAddress из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 661–661

```
661 Записывает в GPUVirtualAddress значение Value
```

<a id="sym-1268715"></a>

## FD3D12ResourceLocation::SetOffsetFromBaseOfResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 662 · function

```
void FD3D12ResourceLocation::SetOffsetFromBaseOfResource(uint64 Value)
```

Выполняет присваивание OffsetFromBaseOfResource из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 662–662

```
662 Записывает в OffsetFromBaseOfResource значение Value
```

<a id="sym-1268716"></a>

## FD3D12ResourceLocation::SetSize

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 663 · function

```
void FD3D12ResourceLocation::SetSize(uint64 Value)
```

Выполняет присваивание Size из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 663–663

```
663 Записывает в Size значение Value
```

<a id="sym-1268717"></a>

## FD3D12ResourceLocation::GetType

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 666 · function

```
ResourceLocationType FD3D12ResourceLocation::GetType() const
```

AST · строки 666–666

```
666 Возвращает Type
```

<a id="sym-1268718"></a>

## FD3D12ResourceLocation::GetAllocatorType

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 667 · function

```
EAllocatorType FD3D12ResourceLocation::GetAllocatorType() const
```

AST · строки 667–667

```
667 Возвращает AllocatorType
```

<a id="sym-1268719"></a>

## FD3D12ResourceLocation::GetAllocator

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 668 · function

```
FD3D12BaseAllocatorType * FD3D12ResourceLocation::GetAllocator()
```

AST · строки 668–668

```
668 Вызывает check(AT_Default == AllocatorType)
668 Возвращает Allocator
```

<a id="sym-1268720"></a>

## FD3D12ResourceLocation::GetPoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 669 · function

```
FD3D12PoolAllocator * FD3D12ResourceLocation::GetPoolAllocator()
```

AST · строки 669–669

```
669 Вызывает check(AT_Pool == AllocatorType)
669 Возвращает PoolAllocator
```

<a id="sym-1268721"></a>

## FD3D12ResourceLocation::GetResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 670 · function

```
FD3D12Resource * FD3D12ResourceLocation::GetResource() const
```

AST · строки 670–670

```
670 Возвращает UnderlyingResource
```

<a id="sym-1268722"></a>

## FD3D12ResourceLocation::GetMappedBaseAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 671 · function

```
void * FD3D12ResourceLocation::GetMappedBaseAddress() const
```

AST · строки 671–671

```
671 Возвращает MappedBaseAddress
```

<a id="sym-1268723"></a>

## FD3D12ResourceLocation::GetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 672 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12ResourceLocation::GetGPUVirtualAddress() const
```

AST · строки 672–672

```
672 Возвращает GPUVirtualAddress
```

<a id="sym-1268724"></a>

## FD3D12ResourceLocation::GetOffsetFromBaseOfResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 673 · function

```
uint64 FD3D12ResourceLocation::GetOffsetFromBaseOfResource() const
```

AST · строки 673–673

```
673 Возвращает OffsetFromBaseOfResource
```

<a id="sym-1268725"></a>

## FD3D12ResourceLocation::GetSize

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 674 · function

```
uint64 FD3D12ResourceLocation::GetSize() const
```

AST · строки 674–674

```
674 Возвращает Size
```

<a id="sym-1268726"></a>

## FD3D12ResourceLocation::GetBuddyAllocatorPrivateData

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 675 · function

```
FD3D12BuddyAllocatorPrivateData & FD3D12ResourceLocation::GetBuddyAllocatorPrivateData()
```

Границы Ctags · строки 675–675

```
675 Возвращает AllocatorData.BuddyAllocatorPrivateData
```

<a id="sym-1268727"></a>

## FD3D12ResourceLocation::GetPoolAllocatorPrivateData

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 676 · function

```
FD3D12PoolAllocatorPrivateData & FD3D12ResourceLocation::GetPoolAllocatorPrivateData()
```

Границы Ctags · строки 676–676

```
676 Возвращает AllocatorData.PoolAllocatorPrivateData
```

<a id="sym-1268728"></a>

## FD3D12ResourceLocation::OnAllocationMoved

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 679 · prototype

```
bool FD3D12ResourceLocation::OnAllocationMoved(FD3D12ContextArray const & Contexts,FRHIPoolAllocationData * InNewData,ED3D12Access & OutRHIAccess)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268623)

Комментарий исходника

```
Pool allocation specific functions
```

<a id="sym-1268729"></a>

## FD3D12ResourceLocation::UnlockPoolData

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 680 · prototype

```
void FD3D12ResourceLocation::UnlockPoolData()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268624)

<a id="sym-1268730"></a>

## FD3D12ResourceLocation::IsValid

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 682 · function

```
bool FD3D12ResourceLocation::IsValid() const
```

Результат определяет оператор != для левого операнда Type и правого операнда ResourceLocationType::eUndefined.

AST · строки 682–682

```
682 Возвращает Type != ResourceLocationType::eUndefined
```

<a id="sym-1268731"></a>

## FD3D12ResourceLocation::AsStandAlone

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 684 · prototype

```
void FD3D12ResourceLocation::AsStandAlone(FD3D12Resource * Resource,uint64 InSize=0,bool bInIsTransient=false,const D3D12_HEAP_PROPERTIES * CustomHeapProperties=nullptr)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268622)

<a id="sym-1268732"></a>

## FD3D12ResourceLocation::IsStandaloneOrPooledPlacedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 685 · prototype

```
bool FD3D12ResourceLocation::IsStandaloneOrPooledPlacedResource() const
```

[Разбор связанной реализации](symbols-1269.md#sym-1268625)

<a id="sym-1268733"></a>

## FD3D12ResourceLocation::AsHeapAliased

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 687 · function

```
void FD3D12ResourceLocation::AsHeapAliased(FD3D12Resource * Resource)
```

AST · строки 687–701

```
689 Вызывает check(Resource->GetHeapType() != D3D12_HEAP_TYPE_READBACK)
691 Вызывает SetType(FD3D12ResourceLocation::ResourceLocationType::eHeapAliased)
692 Вызывает SetResource(Resource)
693 Вызывает SetSize(0)
695 Если (IsCPUWritable(Resource->GetHeapType()))
697   Объявляет — D3D12_RANGE range = { 0, 0 };
698   Вызывает SetMappedBaseAddress(Resource->Map(&range))
700 Вызывает SetGPUVirtualAddress(Resource->GetGPUVirtualAddress())
```

<a id="sym-1268734"></a>

## FD3D12ResourceLocation::AsFastAllocation

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 704 · function

```
void FD3D12ResourceLocation::AsFastAllocation(FD3D12Resource * Resource,uint32 BufferSize,D3D12_GPU_VIRTUAL_ADDRESS GPUBase,void * CPUBase,uint64 ResourceOffsetBase,uint64 Offset,bool bMultiFrame=false)
```

AST · строки 704–724

```
706 Если (bMultiFrame)
708   Вызывает Resource->AddRef()
709   Вызывает SetType(ResourceLocationType::eMultiFrameFastAllocation)
711 Иначе
713   Вызывает SetType(ResourceLocationType::eFastAllocation)
715 Вызывает SetResource(Resource)
716 Вызывает SetSize(BufferSize)
717 Вызывает SetOffsetFromBaseOfResource(ResourceOffsetBase + Offset)
719 Если (CPUBase != nullptr)
721   Вызывает SetMappedBaseAddress((uint8*)CPUBase + Offset)
723 Вызывает SetGPUVirtualAddress(GPUBase + Offset)
```

<a id="sym-1268735"></a>

## FD3D12ResourceLocation::Alias

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 730 · prototype

```
void FD3D12ResourceLocation::Alias(FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268617)

Комментарий исходника

```
XR plugins alias textures so this allows 2+ resource locations to reference the same underlying
resource. We should avoid this as much as possible as it requires expensive reference counting and
it complicates the resource ownership model.
```

<a id="sym-1268736"></a>

## FD3D12ResourceLocation::ReferenceNode

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 733 · prototype

```
void FD3D12ResourceLocation::ReferenceNode(FD3D12Device * NodeDevice,FD3D12ResourceLocation & Destination,FD3D12ResourceLocation & Source)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268618)

<a id="sym-1268737"></a>

## FD3D12ResourceLocation::IsAliased

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 734 · function

```
bool FD3D12ResourceLocation::IsAliased() const
```

AST · строки 734–738

```
736 Возвращает (Type == ResourceLocationType::eAliased) || (Type == ResourceLocationType::eHeapAliased)
```

<a id="sym-1268738"></a>

## FD3D12ResourceLocation::SetTransient

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 740 · function

```
void FD3D12ResourceLocation::SetTransient(bool bInTransient)
```

Выполняет присваивание bTransient из bInTransient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 740–743

```
742 Записывает в bTransient значение bInTransient
```

<a id="sym-1268739"></a>

## FD3D12ResourceLocation::IsTransient

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 744 · function

```
bool FD3D12ResourceLocation::IsTransient() const
```

AST · строки 744–747

```
746 Возвращает bTransient
```

<a id="sym-1268740"></a>

## FD3D12ResourceLocation::GetAddressForLLMTracking

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 750 · function

```
void * FD3D12ResourceLocation::GetAddressForLLMTracking() const
```

AST · строки 750–753

```
752 Возвращает (uint8*)this + 1
```

<a id="sym-1268741"></a>

## FD3D12ResourceLocation::InternalClear

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 758 · prototype

```
void FD3D12ResourceLocation::InternalClear()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268615)

<a id="sym-1268742"></a>

## FD3D12ResourceLocation::ReleaseResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 760 · prototype

```
void FD3D12ResourceLocation::ReleaseResource()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268619)

<a id="sym-1268743"></a>

## FD3D12ResourceLocation::UpdateStandAloneStats

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 761 · prototype

```
void FD3D12ResourceLocation::UpdateStandAloneStats(bool bIncrement)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268620)

<a id="sym-1268744"></a>

## ID3D12ResourceAllocator::AllocateTexture

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 797 · prototype

```
void ID3D12ResourceAllocator::AllocateTexture(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,EPixelFormat InUEFormat,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268585)

Комментарий исходника

```
Helper function for textures to compute the correct size and alignment
```

<a id="sym-1268745"></a>

## ID3D12ResourceAllocator::AllocateResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 810 · prototype

```
void ID3D12ResourceAllocator::AllocateResource(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,uint64 InSize,uint32 InAllocationAlignment,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268746"></a>

## FD3D12LockedResource::FD3D12LockedResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 826 · function

```
FD3D12LockedResource::FD3D12LockedResource(FD3D12Device * Device)
```

AST · строки 826–829

```
827 Инициализирует — : FD3D12DeviceChild(Device) , ResourceLocation(Device)
829 Пустое тело функции.
```

<a id="sym-1268747"></a>

## FD3D12LockedResource::Reset

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 831 · function

```
void FD3D12LockedResource::Reset()
```

AST · строки 831–839

```
833 Вызывает ResourceLocation.Clear()
834 Записывает в bLocked значение false
835 Записывает в bLockedForReadOnly значение false
836 Записывает в LockOffset значение 0
837 Записывает в LockSize значение 0
838 Вызывает FMemory::Memzero(Footprint)
```

<a id="sym-1268748"></a>

## FD3D12ShaderResourceRenameListener::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 853 · prototype

```
void FD3D12ShaderResourceRenameListener::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268749"></a>

## FD3D12BaseShaderResource::GetResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 865 · function

```
FD3D12Resource * FD3D12BaseShaderResource::GetResource() const
```

Возвращает результат ResourceLocation.GetResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–865

```
865 Возвращает ResourceLocation.GetResource()
```

<a id="sym-1268750"></a>

## FD3D12BaseShaderResource::AddRenameListener

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 867 · function

```
void FD3D12BaseShaderResource::AddRenameListener(FD3D12ShaderResourceRenameListener * InRenameListener)
```

AST · строки 867–872

```
869 Объявляет — FScopeLock Lock(&RenameListenersCS);
870 Вызывает check(!RenameListeners.Contains(InRenameListener))
871 Вызывает RenameListeners.Add(InRenameListener)
```

<a id="sym-1268751"></a>

## FD3D12BaseShaderResource::RemoveRenameListener

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 874 · function

```
void FD3D12BaseShaderResource::RemoveRenameListener(FD3D12ShaderResourceRenameListener * InRenameListener)
```

AST · строки 874–880

```
876 Объявляет — FScopeLock Lock(&RenameListenersCS);
877 Объявляет — uint32 Removed = RenameListeners.Remove(InRenameListener);
879 Вызывает checkf(Removed == 1, TEXT("Should have exactly one registered listener during remove (same listener shouldn't registered twice and we shouldn't call this if not registered"))
```

<a id="sym-1268752"></a>

## FD3D12BaseShaderResource::HasLinkedViews

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 882 · function

```
bool FD3D12BaseShaderResource::HasLinkedViews() const
```

AST · строки 882–886

```
884 Объявляет — FScopeLock Lock(&RenameListenersCS);
885 Возвращает RenameListeners.Num() != 0
```

<a id="sym-1268753"></a>

## FD3D12BaseShaderResource::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 888 · function

```
void FD3D12BaseShaderResource::ResourceRenamed(FD3D12ContextArray const & Contexts)
```

AST · строки 888–895

```
890 Объявляет — FScopeLock Lock(&RenameListenersCS);
891 Перебор — for (FD3D12ShaderResourceRenameListener* RenameListener : RenameListeners)
893   Вызывает RenameListener->ResourceRenamed(Contexts, this, &ResourceLocation)
```

<a id="sym-1268754"></a>

## FD3D12BaseShaderResource::GetGPUVirtualAddress

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 897 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12BaseShaderResource::GetGPUVirtualAddress() const
```

Возвращает результат ResourceLocation.GetGPUVirtualAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–900

```
899 Возвращает ResourceLocation.GetGPUVirtualAddress()
```

<a id="sym-1268755"></a>

## FD3D12BaseShaderResource::FD3D12BaseShaderResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 905 · function

```
FD3D12BaseShaderResource::FD3D12BaseShaderResource(FD3D12Device * InParent)
```

AST · строки 905–910

```
906 Инициализирует — : FD3D12DeviceChild(InParent) , ResourceLocation(InParent)
909 Вызывает ResourceLocation.SetOwner(this)
```

<a id="sym-1268756"></a>

## FD3D12BaseShaderResource::~FD3D12BaseShaderResource

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 912 · function

```
FD3D12BaseShaderResource::~FD3D12BaseShaderResource()
```

AST · строки 912–915

```
914 Вызывает check(!HasLinkedViews())
```

<a id="sym-1268757"></a>

## ID3D12UniformBufferUpdateListener::RemoveListener

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 923 · prototype

```
void ID3D12UniformBufferUpdateListener::RemoveListener(FD3D12UniformBuffer * InUniformBufferToRemove)
```

Явное объявление · строки 923–923

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268758"></a>

## ID3D12UniformBufferUpdateListener::UniformBufferUpdated

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 924 · prototype

```
void ID3D12UniformBufferUpdateListener::UniformBufferUpdated(const FD3D12ContextArray & Contexts,FD3D12UniformBuffer * InUpdatedUniformBuffer)
```

Явное объявление · строки 924–924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1268759"></a>

## FD3D12UniformBuffer::FD3D12UniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 942 · function

```
FD3D12UniformBuffer::FD3D12UniformBuffer(class FD3D12Device * InParent,const FRHIUniformBufferLayout * InLayout,EUniformBufferUsage InUniformBufferUsage)
```

AST · строки 942–948

```
943 Инициализирует — : FRHIUniformBuffer(InLayout) , FD3D12DeviceChild(InParent) , ResourceLocation(InParent) , UniformBufferUsage(InUniformBufferUsage)
947 Пустое тело функции.
```

<a id="sym-1268760"></a>

## FD3D12UniformBuffer::~FD3D12UniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 950 · prototype

```
FD3D12UniformBuffer::~FD3D12UniformBuffer()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269446)

<a id="sym-1268761"></a>

## FD3D12UniformBuffer::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 952 · prototype

```
FRHIDescriptorHandle FD3D12UniformBuffer::GetBindlessHandle() const
```

[Разбор связанной реализации](symbols-1270.md#sym-1269447)

<a id="sym-1268762"></a>

## FD3D12UniformBuffer::GetResourceTable

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 956 · function

```
TArray<TRefCountPtr<FRHIResource>> & FD3D12UniformBuffer::GetResourceTable()
```

Границы Ctags · строки 956–956

```
956 Возвращает ResourceTable
```

<a id="sym-1268763"></a>

## FD3D12UniformBuffer::AddUpdateListener

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 958 · function

```
void FD3D12UniformBuffer::AddUpdateListener(ID3D12UniformBufferUpdateListener * InUpdateListener)
```

AST · строки 958–963

```
960 Объявляет — FScopeLock Lock(&UpdateListenersCS);
961 Вызывает check(!UpdateListeners.Contains(InUpdateListener))
962 Вызывает UpdateListeners.Add(InUpdateListener)
```

<a id="sym-1268764"></a>

## FD3D12UniformBuffer::RemoveUpdateListener

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 965 · function

```
void FD3D12UniformBuffer::RemoveUpdateListener(ID3D12UniformBufferUpdateListener * InUpdateListener)
```

AST · строки 965–971

```
967 Объявляет — FScopeLock Lock(&UpdateListenersCS);
970 Вызывает UpdateListeners.Remove(InUpdateListener)
```

<a id="sym-1268765"></a>

## FD3D12UniformBuffer::HasListeners

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 973 · function

```
bool FD3D12UniformBuffer::HasListeners() const
```

AST · строки 973–977

```
975 Объявляет — FScopeLock Lock(&UpdateListenersCS);
976 Возвращает UpdateListeners.Num() != 0
```

<a id="sym-1268766"></a>

## FD3D12UniformBuffer::UniformBufferUpdated

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 979 · function

```
void FD3D12UniformBuffer::UniformBufferUpdated(const FD3D12ContextArray & Contexts)
```

AST · строки 979–986

```
981 Объявляет — FScopeLock Lock(&UpdateListenersCS);
982 Перебор — for (ID3D12UniformBufferUpdateListener* UpdateListener : UpdateListeners)
984   Вызывает UpdateListener->UniformBufferUpdated(Contexts, this)
```

<a id="sym-1268767"></a>

## FD3D12Buffer::FD3D12Buffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 992 · function

```
FD3D12Buffer::FD3D12Buffer(FD3D12Device * InParent,const FRHIBufferCreateDesc & InCreateDesc)
```

AST · строки 992–997

```
993 Инициализирует — : FRHIBuffer(InCreateDesc) , FD3D12BaseShaderResource(InParent) , LockedData(InParent)
996 Пустое тело функции.
```

<a id="sym-1268768"></a>

## FD3D12Buffer::~FD3D12Buffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 999 · prototype

```
FD3D12Buffer::~FD3D12Buffer()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266472)

<a id="sym-1268769"></a>

## FD3D12Buffer::UploadResourceData

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1001 · prototype

```
void FD3D12Buffer::UploadResourceData(FD3D12CommandContext & CommandContext,ED3D12Access DestinationD3D12Access,FD3D12ResourceLocation & DestinationResourceLocation,const FD3D12ResourceLocation & SourceResourceLocation,uint32 Size)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266473)

<a id="sym-1268770"></a>

## FD3D12Buffer::UploadResourceDataViaCopyQueue

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1008 · prototype

```
FD3D12SyncPointRef FD3D12Buffer::UploadResourceDataViaCopyQueue(FD3D12CommandContext & OwningContext,FResourceArrayUploadInterface * InResourceArray)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266477)

<a id="sym-1268771"></a>

## FD3D12Buffer::GetResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1012 · function

```
bool FD3D12Buffer::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 1012–1029

```
1014 Записывает в OutResourceInfo значение FRHIResourceInfo{}
1015 Записывает в OutResourceInfo.Name значение GetName()
1016 Записывает в OutResourceInfo.Type значение GetType()
1017 Если (ResourceLocation.GetResource() && ResourceLocation.GetResource()->IsReservedResource())
1019   Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение ResourceLocation.GetResource()->GetCommittedReservedResourceSize()
1021 Иначе
1023   Записывает в OutResourceInfo.VRamAllocation.AllocationSize значение ResourceLocation.GetSize()
1025 Записывает в OutResourceInfo.IsTransient значение ResourceLocation.IsTransient()
1026 Записывает в OutResourceInfo.bResident значение GetResource() && GetResource()->IsResident()
1028 Возвращает true
```

<a id="sym-1268772"></a>

## FD3D12Buffer::Rename

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1032 · prototype

```
void FD3D12Buffer::Rename(FD3D12ContextArray const & Contexts,FD3D12ResourceLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266481)

<a id="sym-1268773"></a>

## FD3D12Buffer::RenameLDAChain

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1033 · prototype

```
void FD3D12Buffer::RenameLDAChain(FD3D12ContextArray const & Contexts,FD3D12ResourceLocation & NewLocation)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266482)

<a id="sym-1268774"></a>

## FD3D12Buffer::TakeOwnership

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1035 · prototype

```
void FD3D12Buffer::TakeOwnership(FD3D12Buffer & Other)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266483)

<a id="sym-1268775"></a>

## FD3D12Buffer::ReleaseOwnership

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1036 · prototype

```
void FD3D12Buffer::ReleaseOwnership()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266484)

<a id="sym-1268776"></a>

## FD3D12Buffer::AddRef

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1039 · function

```
void FD3D12Buffer::AddRef() const
```

Передаёт управление FRHIResource::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1039–1042

```
1041 Вызывает FRHIResource::AddRef()
```

<a id="sym-1268777"></a>

## FD3D12Buffer::Release

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1043 · function

```
FReturnedRefCountValue FD3D12Buffer::Release() const
```

AST · строки 1043–1046

```
1045 Возвращает FReturnedRefCountValue{ FRHIResource::Release() }
```

<a id="sym-1268778"></a>

## FD3D12Buffer::GetRefCount

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1047 · function

```
FReturnedRefCountValue FD3D12Buffer::GetRefCount() const
```

AST · строки 1047–1050

```
1049 Возвращает FReturnedRefCountValue{ FRHIResource::GetRefCount() }
```

<a id="sym-1268779"></a>

## FD3D12Buffer::GetResourceDescAndAlignment

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1052 · prototype

```
void FD3D12Buffer::GetResourceDescAndAlignment(const FRHIBufferCreateDesc & CreateDesc,D3D12_RESOURCE_DESC & ResourceDesc,uint32 & Alignment)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266485)

<a id="sym-1268780"></a>

## FD3D12Buffer::UpdateAllocationTags

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1056 · prototype

```
void FD3D12Buffer::UpdateAllocationTags() const
```

[Разбор связанной реализации](symbols-1267.md#sym-1266486)

<a id="sym-1268781"></a>

## D3D12BufferStats::UpdateBufferStats

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1065 · prototype

```
void D3D12BufferStats::UpdateBufferStats(FD3D12Buffer & Buffer,bool bAllocating)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269119)

<a id="sym-1268782"></a>

## FD3D12StagingBuffer::FD3D12StagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1074 · function

```
FD3D12StagingBuffer::FD3D12StagingBuffer(FD3D12Device * InDevice)
```

AST · строки 1074–1078

```
1075 Инициализирует — : FRHIStagingBuffer() , ResourceLocation(InDevice) , ShadowBufferSize(0)
1078 Пустое тело функции.
```

<a id="sym-1268783"></a>

## FD3D12StagingBuffer::SafeRelease

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1081 · function

```
void FD3D12StagingBuffer::SafeRelease()
```

Передаёт управление ResourceLocation.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает ResourceLocation.Clear()
```

<a id="sym-1268784"></a>

## FD3D12StagingBuffer::Lock

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1086 · prototype

```
void * FD3D12StagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267357)

<a id="sym-1268785"></a>

## FD3D12StagingBuffer::Unlock

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1087 · prototype

```
void FD3D12StagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267358)

<a id="sym-1268786"></a>

## FD3D12StagingBuffer::GetGPUSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1088 · function

```
uint64 FD3D12StagingBuffer::GetGPUSizeBytes() const
```

AST · строки 1088–1088

```
1088 Возвращает ShadowBufferSize
```

<a id="sym-1268787"></a>

## FD3D12ShaderBundle::FD3D12ShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1101 · function

```
FD3D12ShaderBundle::FD3D12ShaderBundle(FD3D12Device * InDevice,const FShaderBundleCreateInfo & CreateInfo)
```

AST · строки 1101–1105

```
1102 Инициализирует — : FRHIShaderBundle(CreateInfo) , FD3D12DeviceChild(InDevice)
1104 Пустое тело функции.
```

<a id="sym-1268788"></a>

## FD3D12GPUFence::FD3D12GPUFence

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1111 · prototype

```
FD3D12GPUFence::FD3D12GPUFence(FName InName)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267345)

<a id="sym-1268789"></a>

## FD3D12GPUFence::Clear

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1113 · prototype

```
void FD3D12GPUFence::Clear()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267346)

<a id="sym-1268790"></a>

## FD3D12GPUFence::Poll

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1114 · prototype

```
bool FD3D12GPUFence::Poll() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267347)

<a id="sym-1268791"></a>

## FD3D12GPUFence::Poll

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1115 · prototype

```
bool FD3D12GPUFence::Poll(FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267348)

<a id="sym-1268792"></a>

## FD3D12GPUFence::Wait

Source/Runtime/D3D12RHI/Private/D3D12Resources.h, строка 1116 · prototype

```
void FD3D12GPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267349)

<a id="sym-1268793"></a>

## MakeStaticSampler

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 32 · function

```
D3D12_STATIC_SAMPLER_DESC MakeStaticSampler(D3D12_FILTER Filter,D3D12_TEXTURE_ADDRESS_MODE WrapMode,uint32 Register,uint32 Space)
```

AST · строки 32–51

```
34 Объявляет — D3D12_STATIC_SAMPLER_DESC Result = {};
36 Записывает в Result.Filter значение Filter
37 Записывает в Result.AddressU значение WrapMode
38 Записывает в Result.AddressV значение WrapMode
39 Записывает в Result.AddressW значение WrapMode
40 Записывает в Result.MipLODBias значение 0.0f
41 Записывает в Result.MaxAnisotropy значение 1
42 Записывает в Result.ComparisonFunc значение D3D12_COMPARISON_FUNC_NEVER
43 Записывает в Result.BorderColor значение D3D12_STATIC_BORDER_COLOR_TRANSPARENT_BLACK
44 Записывает в Result.MinLOD значение 0.0f
45 Записывает в Result.MaxLOD значение D3D12_FLOAT32_MAX
46 Записывает в Result.ShaderRegister значение Register
47 Записывает в Result.RegisterSpace значение Space
48 Записывает в Result.ShaderVisibility значение D3D12_SHADER_VISIBILITY_ALL
50 Возвращает Result
```

<a id="sym-1268794"></a>

## GetD3D12ShaderVisibility

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 64 · function

```
D3D12_SHADER_VISIBILITY GetD3D12ShaderVisibility(EShaderVisibility Visibility)
```

AST · строки 64–87

```
66 Выбор ветви — switch (Visibility)
68   Ветка SV_Vertex
69     Возвращает D3D12_SHADER_VISIBILITY_VERTEX
70   Ветка SV_Geometry
71     Возвращает D3D12_SHADER_VISIBILITY_GEOMETRY
72   Ветка SV_Pixel
73     Возвращает D3D12_SHADER_VISIBILITY_PIXEL
74   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
75     Ветка SV_Mesh
76       Возвращает D3D12_SHADER_VISIBILITY_MESH
77     Ветка SV_Amplification
78       Возвращает D3D12_SHADER_VISIBILITY_AMPLIFICATION
80   Ветка SV_All
81     Возвращает D3D12_SHADER_VISIBILITY_ALL
83   Ветка default
84     Вызывает check(false)
85     Возвращает static_cast<D3D12_SHADER_VISIBILITY>(-1)
86 Операция — ;
```

<a id="sym-1268795"></a>

## GetD3D12RootSignatureDenyFlag

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 89 · function

```
D3D12_ROOT_SIGNATURE_FLAGS GetD3D12RootSignatureDenyFlag(EShaderVisibility Visibility)
```

AST · строки 89–112

```
91 Выбор ветви — switch (Visibility)
93   Ветка SV_Vertex
94     Возвращает D3D12_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS
95   Ветка SV_Geometry
96     Возвращает D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS
97   Ветка SV_Pixel
98     Возвращает D3D12_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS
99   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
100     Ветка SV_Mesh
101       Возвращает GRHISupportsMeshShadersTier0 ? D3D12_ROOT_SIGNATURE_FLAG_DENY_MESH_SHADER_ROOT_ACCESS : D3D12_ROOT_SIGNATURE_FLAG_NONE
102     Ветка SV_Amplification
103       Возвращает GRHISupportsMeshShadersTier0 ? D3D12_ROOT_SIGNATURE_FLAG_DENY_AMPLIFICATION_SHADER_ROOT_ACCESS : D3D12_ROOT_SIGNATURE_FLAG_NONE
105   Ветка SV_All
106     Возвращает D3D12_ROOT_SIGNATURE_FLAG_NONE
108   Ветка default
109     Вызывает check(false)
110     Возвращает static_cast<D3D12_ROOT_SIGNATURE_FLAGS>(-1)
111 Операция — ;
```

<a id="sym-1268796"></a>

## IsLocalRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 114 · function

```
bool IsLocalRootSignature(ERootSignatureType InRootSignatureType)
```

AST · строки 114–125

```
116 Выбор ветви — switch (InRootSignatureType)
118   Ветка RS_RayTracingLocal
119   Ветка RS_WorkGraphLocalCompute
120   Ветка RS_WorkGraphLocalRaster
121     Возвращает true
122   Ветка default
123     Возвращает false
```

<a id="sym-1268797"></a>

## GetBindingSpace

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 127 · function

```
uint32 GetBindingSpace(ERootSignatureType InRootSignatureType,bool bInIsPixelShader)
```

AST · строки 127–149

```
129 Выбор ветви — switch (InRootSignatureType)
131   Ветка RS_RayTracingGlobal
132     Возвращает UE_HLSL_SPACE_RAY_TRACING_GLOBAL
133   Ветка RS_RayTracingLocal
134     Возвращает UE_HLSL_SPACE_RAY_TRACING_LOCAL
135   Ветка RS_WorkGraphGlobal
136     Возвращает UE_HLSL_SPACE_WORK_GRAPH_GLOBAL
137   Ветка RS_WorkGraphLocalCompute
138     Возвращает UE_HLSL_SPACE_WORK_GRAPH_LOCAL
139   Ветка RS_WorkGraphLocalRaster
142     Возвращает bInIsPixelShader ? UE_HLSL_SPACE_WORK_GRAPH_LOCAL_PIXEL : UE_HLSL_SPACE_WORK_GRAPH_LOCAL
143   Ветка default
144     Выходит из ближайшего цикла или switch — break;
148 Возвращает UE_HLSL_SPACE_DEFAULT
```

<a id="sym-1268798"></a>

## GetBindingSpace

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 151 · function

```
uint32 GetBindingSpace(ERootSignatureType InRootSignatureType,EShaderVisibility InVisibility)
```

Возвращает результат GetBindingSpace с аргументами InRootSignatureType, InVisibility == SV_Pixel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает GetBindingSpace(InRootSignatureType, InVisibility == SV_Pixel)
```

<a id="sym-1268799"></a>

## GetBindingSpace

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 156 · function

```
uint32 GetBindingSpace(ERootSignatureType InRootSignatureType,EShaderFrequency InFrequency)
```

Возвращает результат GetBindingSpace с аргументами InRootSignatureType, InFrequency == SF_Pixel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает GetBindingSpace(InRootSignatureType, InFrequency == SF_Pixel)
```

<a id="sym-1268800"></a>

## FD3D12RootSignatureDesc::FD3D12RootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 162 · function

```
FD3D12RootSignatureDesc::FD3D12RootSignatureDesc(const FD3D12QuantizedBoundShaderState & QBSS,const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier)
```

AST с фрагментами · строки 162–491

```
163 Инициализирует — : RootParametersSize(0)
165 Объявляет — const EShaderVisibility ShaderVisibilityPriorityOrder[] = { SV_Pixel, SV_Vertex, SV_Geometry, #if PLATFORM_SUPPORTS_MESH_SHADERS SV_Mesh, SV_Amplification, #endif SV_All };
176 Объявляет — const D3D12_ROOT_PARAMETER_TYPE RootParameterTypePriorityOrder[] = { D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE, D3D12_ROOT_PARAMETER_TYPE_CBV };
177 Объявляет — uint32 RootParameterCount = 0;
181 Объявляет — const D3D12_DESCRIPTOR_RANGE_FLAGS SRVDescriptorRangeFlags = (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_1) ? D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE : D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE | D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE;
185 Объявляет — const D3D12_DESCRIPTOR_RANGE_FLAGS CBVDescriptorRangeFlags = (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_2) ? D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE : D3D12_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE | D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE;
189 Объявляет — const D3D12_DESCRIPTOR_RANGE_FLAGS UAVDescriptorRangeFlags = (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_2) ? D3D12_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE : D3D12_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE | D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE;
193 Объявляет — const D3D12_DESCRIPTOR_RANGE_FLAGS SamplerDescriptorRangeFlags = (ResourceBindingTier <= D3D12_RESOURCE_BINDING_TIER_1) ? D3D12_DESCRIPTOR_RANGE_FLAG_NONE : D3D12_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE;
197 Объявляет — const D3D12_ROOT_DESCRIPTOR_FLAGS CBVRootDescriptorFlags = D3D12_ROOT_DESCRIPTOR_FLAG_DATA_STATIC;
199 Объявляет — const bool bUseShaderDiagnosticBuffer = D3D12_ALLOW_SHADER_DIAGNOSTIC_BUFFER && QBSS.bUseDiagnosticBuffer && !IsLocalRootSignature(QBSS.RootSignatureType);
203 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
204   Если (QBSS.RootSignatureType == RS_RayTracingLocal)
224     Вызывает check(RootParameterCount == 0 && RootParametersSize == 0)
227     Если (QBSS.bUseDirectlyIndexedResourceHeap)
229       Вызывает check(RootParameterCount < MaxRootParameters)
230       Операция — static_assert(sizeof(FD3D12HitGroupSystemParameters) % 8 == 0, "FD3D12HitGroupSystemParameters structure must be 8-byte aligned");
233       Объявляет — const uint32 NumConstants = sizeof(FD3D12HitGroupSystemParameters) / sizeof(uint32);
234       Вызывает TableSlots[RootParameterCount].InitAsConstants(NumConstants, RAY_TRACING_SYSTEM_ROOTCONSTANT_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
235       Операция — RootParameterCount++
236       Обновляет RootParametersSize операцией += с NumConstants * RootConstantCost
238     Иначе
242       Вызывает check(RootParameterCount < MaxRootParameters)
243       Операция — static_assert(sizeof(FHitGroupSystemRootConstants) % 8 == 0, "FHitGroupSystemRootConstants structure must be 8-byte aligned");
244       Объявляет — const uint32 NumConstants = sizeof(FHitGroupSystemRootConstants) / sizeof(uint32);
245       Вызывает TableSlots[RootParameterCount].InitAsConstants(NumConstants, RAY_TRACING_SYSTEM_ROOTCONSTANT_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
246       Операция — RootParameterCount++
247       Обновляет RootParametersSize операцией += с NumConstants * RootConstantCost
252       Вызывает check(RootParameterCount < MaxRootParameters)
253       Вызывает TableSlots[RootParameterCount].InitAsShaderResourceView(RAY_TRACING_SYSTEM_INDEXBUFFER_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
254       Операция — RootParameterCount++
255       Обновляет RootParametersSize операцией += с RootDescriptorCost
260       Вызывает check(RootParameterCount < MaxRootParameters)
261       Вызывает TableSlots[RootParameterCount].InitAsShaderResourceView(RAY_TRACING_SYSTEM_VERTEXBUFFER_REGISTER, UE_HLSL_SPACE_RAY_TRACING_SYSTEM)
262       Операция — RootParameterCount++
263       Обновляет RootParametersSize операцией += с RootDescriptorCost
269 Объявляет — const uint32 RootDescriptorTableCost = IsLocalRootSignature(QBSS.RootSignatureType) ? RootDescriptorTableCostLocal : RootDescriptorTableCostGlobal;
272 Цикл — for (uint32 RootParameterTypeIndex = 0; RootParameterTypeIndex < UE_ARRAY_COUNT(RootParameterTypePriorityOrder); RootParameterTypeIndex++)
274   Объявляет — const D3D12_ROOT_PARAMETER_TYPE& RootParameterType = RootParameterTypePriorityOrder[RootParameterTypeIndex];
277   Цикл — for (uint32 ShaderVisibilityIndex = 0; ShaderVisibilityIndex < UE_ARRAY_COUNT(ShaderVisibilityPriorityOrder); ShaderVisibilityIndex++)
279     Объявляет — const EShaderVisibility StageVisibility = ShaderVisibilityPriorityOrder[ShaderVisibilityIndex];
280     Объявляет — const FShaderRegisterCounts& Shader = QBSS.RegisterCounts[StageVisibility];
282     Объявляет — const EShaderVisibility Visibility = QBSS.RootSignatureType == RS_WorkGraphLocalRaster ? SV_All : StageVisibility;
283     Объявляет — const uint32 BindingSpace = GetBindingSpace(QBSS.RootSignatureType, StageVisibility);
285     Выбор ветви — switch (RootParameterType)
287       Ветка D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
289         Если (Shader.ShaderResourceCount > 0)
291           Вызывает check(RootParameterCount < MaxRootParameters)
292           Вызывает DescriptorRanges[RootParameterCount].Init(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, Shader.ShaderResourceCount, 0u, BindingSpace, SRVDescriptorRangeFlags)
293           Вызывает TableSlots[RootParameterCount].InitAsDescriptorTable(1, &DescriptorRanges[RootParameterCount], GetD3D12ShaderVisibility(Visibility))
294           Операция — RootParameterCount++
295           Обновляет RootParametersSize операцией += с RootDescriptorTableCost
298         Если (Shader.ConstantBufferCount > MAX_ROOT_CBVS)
300           Вызывает checkf(!IsLocalRootSignature(QBSS.RootSignatureType), TEXT("CBV descriptor tables are not implemented for local root signatures"))
303           Вызывает check(RootParameterCount < MaxRootParameters)
304           Вызывает DescriptorRanges[RootParameterCount].Init(D3D12_DESCRIPTOR_RANGE_TYPE_CBV, Shader.ConstantBufferCount - MAX_ROOT_CBVS, MAX_ROOT_CBVS, BindingSpace, CBVDescriptorRangeFlags)
305           Вызывает TableSlots[RootParameterCount].InitAsDescriptorTable(1, &DescriptorRanges[RootParameterCount], GetD3D12ShaderVisibility(Visibility))
306           Операция — RootParameterCount++
307           Обновляет RootParametersSize операцией += с RootDescriptorTableCost
310         Если (Shader.SamplerCount > 0)
312           Вызывает check(RootParameterCount < MaxRootParameters)
313           Вызывает DescriptorRanges[RootParameterCount].Init(D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER, Shader.SamplerCount, 0u, BindingSpace, SamplerDescriptorRangeFlags)
314           Вызывает TableSlots[RootParameterCount].InitAsDescriptorTable(1, &DescriptorRanges[RootParameterCount], GetD3D12ShaderVisibility(Visibility))
315           Операция — RootParameterCount++
316           Обновляет RootParametersSize операцией += с RootDescriptorTableCost
319         Если (Shader.UnorderedAccessCount > 0)
321           Вызывает check(RootParameterCount < MaxRootParameters)
322           Вызывает DescriptorRanges[RootParameterCount].Init(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, Shader.UnorderedAccessCount, 0u, BindingSpace, UAVDescriptorRangeFlags)
323           Вызывает TableSlots[RootParameterCount].InitAsDescriptorTable(1, &DescriptorRanges[RootParameterCount], GetD3D12ShaderVisibility(Visibility))
324           Операция — RootParameterCount++
325           Обновляет RootParametersSize операцией += с RootDescriptorTableCost
327         Выходит из ближайшего цикла или switch — break;
330       Ветка D3D12_ROOT_PARAMETER_TYPE_CBV
332         Цикл — for (uint32 ShaderRegister = 0; (ShaderRegister < Shader.ConstantBufferCount) && (ShaderRegister < MAX_ROOT_CBVS); ShaderRegister++)
334           Вызывает check(RootParameterCount < MaxRootParameters)
335           Вызывает TableSlots[RootParameterCount].InitAsConstantBufferView(ShaderRegister, BindingSpace, CBVRootDescriptorFlags, GetD3D12ShaderVisibility(Visibility))
336           Операция — RootParameterCount++
337           Обновляет RootParametersSize операцией += с RootDescriptorCost
339         Выходит из ближайшего цикла или switch — break;
342       Ветка default
343         Вызывает check(false)
344         Выходит из ближайшего цикла или switch — break;
349 Объявляет — D3D12_ROOT_SIGNATURE_FLAGS Flags = D3D12_ROOT_SIGNATURE_FLAG_NONE;
351 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
352   Если (QBSS.bUseDirectlyIndexedResourceHeap)
354     Обновляет Flags операцией |= с D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED
357   Если (QBSS.bUseDirectlyIndexedSamplerHeap)
359     Обновляет Flags операцией |= с D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED
363 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
364   Если (IsLocalRootSignature(QBSS.RootSignatureType))
366     Записывает в Flags значение D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE
368   Иначе
368     Если (QBSS.RootSignatureType == RS_RayTracingGlobal)
370       Обновляет Flags операцией |= с FD3D12_ROOT_SIGNATURE_FLAG_GLOBAL_ROOT_SIGNATURE
372     Иначе
372       Если (QBSS.RootSignatureType == RS_Raster)
372         Операция — 
377 Если (QBSS.bAllowIAInputLayout)
379   Обновляет Flags операцией |= с D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT
383 Если (QBSS.ShaderBindingLayout.GetNumUniformBufferEntries() == 0)
385   Цикл — for (uint32 ShaderVisibilityIndex = 0; ShaderVisibilityIndex < UE_ARRAY_COUNT(ShaderVisibilityPriorityOrder); ShaderVisibilityIndex++)
387     Объявляет — const EShaderVisibility Visibility = ShaderVisibilityPriorityOrder[ShaderVisibilityIndex];
388     Объявляет — const FShaderRegisterCounts& Shader = QBSS.RegisterCounts[Visibility];
389     Если ((Shader.ShaderResourceCount == 0) && (Shader.ConstantBufferCount == 0) && (Shader.UnorderedAccessCount == 0) && (Shader.SamplerCount == 0))
395       Записывает в Flags значение (Flags | GetD3D12RootSignatureDenyFlag(Visibility))
401 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS && WITH_AMD_AGS
402   Если (QBSS.bNeedsAgsIntrinsicsSpace)
404     Вызывает check(RootParameterCount < MaxRootParameters)
405     Вызывает TableSlots[RootParameterCount].InitAsUnorderedAccessView(0, AGS_DX12_SHADER_INSTRINSICS_SPACE_ID, D3D12_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE, D3D12_SHADER_VISIBILITY_ALL)
406     Операция — RootParameterCount++
407     Обновляет RootParametersSize операцией += с RootDescriptorCost
412 Если (QBSS.ShaderBindingLayout.GetNumUniformBufferEntries() > 0)
414   Записывает в StaticShaderBindingSlot значение int8(RootParameterCount)
415   Записывает в StaticShaderBindingCount значение 0
416   Цикл — for (uint32 Index = 0; Index < QBSS.ShaderBindingLayout.GetNumUniformBufferEntries(); ++Index)
418     Объявляет — const FRHIUniformBufferShaderBindingLayout& UniformBufferSBLayout = QBSS.ShaderBindingLayout.GetUniformBufferEntry(Index);
420     Вызывает check(RootParameterCount < MaxRootParameters)
421     Вызывает check(UniformBufferSBLayout.RegisterSpace > 0)
422     Вызывает TableSlots[RootParameterCount].InitAsConstantBufferView(UniformBufferSBLayout.CBVResourceIndex, UniformBufferSBLayout.RegisterSpace, CBVRootDescriptorFlags, D3D12_SHADER_VISIBILITY_ALL)
423     Записывает в StaticShaderBindingCount значение FMath::Max(StaticShaderBindingCount, int8(UniformBufferSBLayout.CBVResourceIndex + 1))
425     Операция — RootParameterCount++
426     Обновляет RootParametersSize операцией += с RootDescriptorCost
430 Если (QBSS.bUseRootConstants)
432   Вызывает check(RootParameterCount < MaxRootParameters)
433   Записывает в RootConstantsSlot значение int8(RootParameterCount)
434   Вызывает TableSlots[RootParameterCount].InitAsConstants(4, 0, UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS, D3D12_SHADER_VISIBILITY_ALL)
435   Операция — RootParameterCount++
436   Обновляет RootParametersSize операцией += с RootDescriptorCost
439 Ветка препроцессора — #if WITH_NVAPI
440   Если (QBSS.bNeedsNvIntrinsicsSpace)
442     Вызывает check(RootParameterCount < MaxRootParameters)
445     Вызывает DescriptorRanges[RootParameterCount].Init(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 1, UE_HLSL_SLOT_NV_SHADER_EXTN, UE_HLSL_SPACE_NV_SHADER_EXTN, D3D12_DESCRIPTOR_RANGE_FLAG_NONE, 0)
446     Вызывает TableSlots[RootParameterCount].InitAsDescriptorTable(1, &DescriptorRanges[RootParameterCount])
447     Операция — RootParameterCount++
448     Обновляет RootParametersSize операцией += с RootDescriptorCost
452 Если (bUseShaderDiagnosticBuffer)
454   Вызывает check(RootParameterCount < MaxRootParameters)
455   Записывает в DiagnosticBufferSlot значение int8(RootParameterCount)
456   Вызывает TableSlots[RootParameterCount].InitAsUnorderedAccessView(0, UE_HLSL_SPACE_DIAGNOSTIC, D3D12_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE, D3D12_SHADER_VISIBILITY_ALL)
457   Операция — RootParameterCount++
458   Обновляет RootParametersSize операцией += с RootDescriptorCost
462 Ветка препроцессора — #if !NO_LOGGING
463   Объявляет — const uint32 SizeWarningThreshold = 12;
464   Если (RootParametersSize > SizeWarningThreshold && QBSS.RootSignatureType == RS_Raster)
466     Вызывает UE_LOGF(LogD3D12RHI, Verbose, "Root signature created where the root parameters take up %u DWORDS. Using more than %u DWORDs can negatively impact performance depending on the hardware and root parameter usage.", RootParametersSize, SizeWarningThreshold)
470 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
471   Если (IsLocalRootSignature(QBSS.RootSignatureType))
475     Вызывает RootDesc.Init_1_1(RootParameterCount, TableSlots, 0, nullptr, Flags)
477   Фрагмент с неоднозначным синтаксисом — else
482 Если (ResourceBindingTier > D3D12_RESOURCE_BINDING_TIER_1)
484   Вызывает RootDesc.Init_1_1(RootParameterCount, TableSlots, UE_ARRAY_COUNT(StaticSamplerDescs), StaticSamplerDescs, Flags)
486 Иначе
488   Вызывает RootDesc.Init_1_1(RootParameterCount, TableSlots, 0, nullptr, Flags)
```

<a id="sym-1268801"></a>

## FD3D12RootSignature::InitStaticGraphicsRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 493 · function

```
void FD3D12RootSignature::InitStaticGraphicsRootSignature(EShaderBindingLayoutFlags InFlags)
```

AST · строки 493–517

```
495 Объявляет — D3D12ShaderUtils::FBinaryRootSignatureCreator Creator;
496 Вызывает D3D12ShaderUtils::CreateGfxRootSignature(Creator, InFlags)
497 Вызывает Init(Creator.Finalize(), RS_Raster)
499 Цикл — for (int32 ParameterSlot = 0; ParameterSlot < Creator.Parameters.Num(); ++ParameterSlot)
501   Объявляет — const CD3DX12_ROOT_PARAMETER1 RootParameter = Creator.Parameters[ParameterSlot];
503   Если (RootParameter.ParameterType == D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS && RootParameter.Constants.RegisterSpace == UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS && RootParameter.Constants.ShaderRegister == 0)
507     Записывает в RootConstantsSlot значение int8(ParameterSlot)
510   Если (RootParameter.ParameterType == D3D12_ROOT_PARAMETER_TYPE_UAV && RootParameter.Descriptor.RegisterSpace == UE_HLSL_SPACE_DIAGNOSTIC && RootParameter.Descriptor.ShaderRegister == 0)
514     Записывает в DiagnosticBufferSlot значение int8(ParameterSlot)
```

<a id="sym-1268802"></a>

## FD3D12RootSignature::InitStaticComputeRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 519 · function

```
void FD3D12RootSignature::InitStaticComputeRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

AST · строки 519–543

```
521 Объявляет — D3D12ShaderUtils::FBinaryRootSignatureCreator Creator;
522 Вызывает D3D12ShaderUtils::CreateComputeRootSignature(Creator, InFlags)
523 Вызывает Init(Creator.Finalize(), RS_Raster)
525 Цикл — for (int32 ParameterSlot = 0; ParameterSlot < Creator.Parameters.Num(); ++ParameterSlot)
527   Объявляет — const CD3DX12_ROOT_PARAMETER1 RootParameter = Creator.Parameters[ParameterSlot];
529   Если (RootParameter.ParameterType == D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS && RootParameter.Constants.RegisterSpace == UE_HLSL_SPACE_SHADER_ROOT_CONSTANTS && RootParameter.Constants.ShaderRegister == 0)
533     Записывает в RootConstantsSlot значение int8(ParameterSlot)
536   Если (RootParameter.ParameterType == D3D12_ROOT_PARAMETER_TYPE_UAV && RootParameter.Descriptor.RegisterSpace == UE_HLSL_SPACE_DIAGNOSTIC && RootParameter.Descriptor.ShaderRegister == 0)
540     Записывает в DiagnosticBufferSlot значение int8(ParameterSlot)
```

<a id="sym-1268803"></a>

## FD3D12RootSignature::InitStaticRayTracingGlobalRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 546 · function

```
void FD3D12RootSignature::InitStaticRayTracingGlobalRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

AST · строки 546–551

```
548 Объявляет — D3D12ShaderUtils::FBinaryRootSignatureCreator Creator;
549 Вызывает D3D12ShaderUtils::CreateRayTracingSignature(Creator, false, FD3D12_ROOT_SIGNATURE_FLAG_GLOBAL_ROOT_SIGNATURE, InFlags)
550 Вызывает Init(Creator.Finalize(), RS_RayTracingGlobal)
```

<a id="sym-1268804"></a>

## FD3D12RootSignature::InitStaticRayTracingLocalRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 553 · function

```
void FD3D12RootSignature::InitStaticRayTracingLocalRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

AST · строки 553–558

```
555 Объявляет — D3D12ShaderUtils::FBinaryRootSignatureCreator Creator;
556 Вызывает D3D12ShaderUtils::CreateRayTracingSignature(Creator, true, D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE, InFlags)
557 Вызывает Init(Creator.Finalize(), RS_RayTracingLocal)
```

<a id="sym-1268805"></a>

## FD3D12RootSignature::Init

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 561 · function

```
void FD3D12RootSignature::Init(const FD3D12QuantizedBoundShaderState & InQBSS)
```

AST · строки 561–574

```
564 Объявляет — const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier = GetParentAdapter()->GetResourceBindingTier();
566 Объявляет — FD3D12RootSignatureDesc Desc(InQBSS, ResourceBindingTier);
568 Записывает в RootConstantsSlot значение Desc.GetRootConstantsSlot()
569 Записывает в StaticShaderBindingSlot значение Desc.GetStaticShaderBindingSlot()
570 Записывает в StaticShaderBindingCount значение Desc.GetStaticShaderBindingCount()
571 Записывает в DiagnosticBufferSlot значение Desc.GetDiagnosticBufferSlot()
573 Вызывает Init(Desc.GetDesc(), InQBSS.RootSignatureType)
```

<a id="sym-1268806"></a>

## FD3D12RootSignature::Init

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 576 · function

```
void FD3D12RootSignature::Init(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & InDesc,ERootSignatureType InRootSignatureType)
```

AST · строки 576–598

```
578 Объявляет — ID3D12Device* Device = GetParentAdapter()->GetD3DDevice();
581 Объявляет — TRefCountPtr<ID3DBlob> Error;
582 Объявляет — const D3D_ROOT_SIGNATURE_VERSION MaxRootSignatureVersion = GetParentAdapter()->GetRootSignatureVersion();
583 Объявляет — const HRESULT SerializeHR = D3DX12SerializeVersionedRootSignature(&InDesc, MaxRootSignatureVersion, RootSignatureBlob.GetInitReference(), Error.GetInitReference());
584 Если (Error.GetReference())
586   Вызывает UE_LOGF(LogD3D12RHI, Fatal, "D3DX12SerializeVersionedRootSignature failed with error %ls", ANSI_TO_TCHAR(Error->GetBufferPointer()))
588 Вызывает VERIFYD3D12RESULT(SerializeHR)
591 Вызывает VERIFYD3D12RESULT(Device->CreateRootSignature(FRHIGPUMask::All().GetNative(), RootSignatureBlob->GetBufferPointer(), RootSignatureBlob->GetBufferSize(), IID_PPV_ARGS(RootSignature.GetInitReference())))
596 Вызывает AnalyzeSignature(InDesc, InRootSignatureType)
```

<a id="sym-1268807"></a>

## FD3D12RootSignature::AnalyzeSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 600 · function

```
void FD3D12RootSignature::AnalyzeSignature(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & Desc,ERootSignatureType InRootSignatureType)
```

AST · строки 600–616

```
602 Выбор ветви — switch (Desc.Version)
604   Ветка D3D_ROOT_SIGNATURE_VERSION_1_0
605     Вызывает InternalAnalyzeSignature(Desc.Desc_1_0, InRootSignatureType)
606     Выходит из ближайшего цикла или switch — break;
608   Ветка D3D_ROOT_SIGNATURE_VERSION_1_1
609     Вызывает InternalAnalyzeSignature(Desc.Desc_1_1, InRootSignatureType)
610     Выходит из ближайшего цикла или switch — break;
612   Ветка default
613     Вызывает ensureMsgf(false, TEXT("Invalid root signature version %u"), Desc.Version)
614     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1268808"></a>

## FD3D12RootSignature::InternalAnalyzeSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 619 · function

```
void FD3D12RootSignature::InternalAnalyzeSignature(const RootSignatureDescType & Desc,ERootSignatureType InRootSignatureType)
```

AST · строки 619–829

```
623 Вызывает FMemory::Memset(BindSlotMap, InvalidBindSlotMapIndex, sizeof(BindSlotMap))
624 Записывает в bHasUAVs значение false
625 Записывает в bHasSRVs значение false
626 Записывает в bHasCBVs значение false
627 Записывает в bHasRootCBs значение false
628 Записывает в bHasSamplers значение false
630 Вызывает FMemory::Memset(BindSlotOffsetsInDWORDs, 0, sizeof(BindSlotOffsetsInDWORDs))
631 Записывает в TotalRootSignatureSizeInDWORDs значение 0
634 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
635   Записывает в bUsesDynamicResources значение (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED) != 0
636   Записывает в bUsesDynamicSamplers значение (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_SAMPLER_HEAP_DIRECTLY_INDEXED) != 0
639 Объявляет — const bool bDenyVS = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS) != 0;
640 Объявляет — const bool bDenyGS = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS) != 0;
641 Объявляет — const bool bDenyPS = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS) != 0;
642 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
643   Объявляет — const bool bDenyMS = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_DENY_MESH_SHADER_ROOT_ACCESS) != 0;
644   Объявляет — const bool bDenyAS = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_DENY_AMPLIFICATION_SHADER_ROOT_ACCESS) != 0;
647 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
648   Объявляет — const uint32 RootDescriptorTableCost = (Desc.Flags & D3D12_ROOT_SIGNATURE_FLAG_LOCAL_ROOT_SIGNATURE) ? RootDescriptorTableCostLocal : RootDescriptorTableCostGlobal;
649   Ветка препроцессора — #else
650     Объявляет — const uint32 RootDescriptorTableCost = RootDescriptorTableCostGlobal;
654 Цикл — for (uint32 i = 0; i < Desc.NumParameters; i++)
656   Объявляет — const auto& CurrentParameter = Desc.pParameters[i];
658   Объявляет — uint32 ParameterBindingSpace = ~0u;
660   Выбор ветви — switch (CurrentParameter.ParameterType)
662     Ветка D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
663       Вызывает check(CurrentParameter.DescriptorTable.NumDescriptorRanges == 1)
664       Записывает в ParameterBindingSpace значение CurrentParameter.DescriptorTable.pDescriptorRanges[0].RegisterSpace
665       Записывает в BindSlotOffsetsInDWORDs[i] значение TotalRootSignatureSizeInDWORDs
666       Обновляет TotalRootSignatureSizeInDWORDs операцией += с RootDescriptorTableCost
667       Выходит из ближайшего цикла или switch — break;
668     Ветка D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS
669       Записывает в ParameterBindingSpace значение CurrentParameter.Constants.RegisterSpace
670       Записывает в BindSlotOffsetsInDWORDs[i] значение TotalRootSignatureSizeInDWORDs
671       Обновляет TotalRootSignatureSizeInDWORDs операцией += с RootConstantCost * CurrentParameter.Constants.Num32BitValues
672       Выходит из ближайшего цикла или switch — break;
673     Ветка D3D12_ROOT_PARAMETER_TYPE_CBV
674     Ветка D3D12_ROOT_PARAMETER_TYPE_SRV
675     Ветка D3D12_ROOT_PARAMETER_TYPE_UAV
676       Записывает в ParameterBindingSpace значение CurrentParameter.Descriptor.RegisterSpace
677       Записывает в BindSlotOffsetsInDWORDs[i] значение TotalRootSignatureSizeInDWORDs
678       Обновляет TotalRootSignatureSizeInDWORDs операцией += с RootDescriptorCost
679       Выходит из ближайшего цикла или switch — break;
680     Ветка default
681       Вызывает checkNoEntry()
682       Выходит из ближайшего цикла или switch — break;
685   Объявляет — EShaderFrequency CurrentVisibleSF = SF_NumFrequencies;
686   Выбор ветви — switch (CurrentParameter.ShaderVisibility)
688     Ветка D3D12_SHADER_VISIBILITY_ALL
689       Если (InRootSignatureType == RS_WorkGraphLocalRaster)
693         Если (ParameterBindingSpace == UE_HLSL_SPACE_WORK_GRAPH_LOCAL)
695           Записывает в CurrentVisibleSF значение SF_Mesh
697         Иначе
697           Если (ParameterBindingSpace == UE_HLSL_SPACE_WORK_GRAPH_LOCAL_PIXEL)
699             Записывает в CurrentVisibleSF значение SF_Pixel
702       Выходит из ближайшего цикла или switch — break;
704     Ветка D3D12_SHADER_VISIBILITY_VERTEX
705       Записывает в CurrentVisibleSF значение SF_Vertex
706       Выходит из ближайшего цикла или switch — break;
707     Ветка D3D12_SHADER_VISIBILITY_GEOMETRY
708       Записывает в CurrentVisibleSF значение SF_Geometry
709       Выходит из ближайшего цикла или switch — break;
710     Ветка D3D12_SHADER_VISIBILITY_PIXEL
711       Записывает в CurrentVisibleSF значение SF_Pixel
712       Выходит из ближайшего цикла или switch — break;
714     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
715       Ветка D3D12_SHADER_VISIBILITY_MESH
716         Записывает в CurrentVisibleSF значение SF_Mesh
717         Выходит из ближайшего цикла или switch — break;
718       Ветка D3D12_SHADER_VISIBILITY_AMPLIFICATION
719         Записывает в CurrentVisibleSF значение SF_Amplification
720         Выходит из ближайшего цикла или switch — break;
723     Ветка default
724       Вызывает check(false)
725       Выходит из ближайшего цикла или switch — break;
728   Объявляет — const uint32 BindingSpace = GetBindingSpace(InRootSignatureType, CurrentVisibleSF);
731   Если (ParameterBindingSpace == UE_HLSL_SPACE_STATIC_SHADER_BINDINGS)
733     Если (StaticShaderBindingSlot < 0)
736       Записывает в StaticShaderBindingSlot значение i
737       Записывает в StaticShaderBindingCount значение 0
739     Операция — StaticShaderBindingCount++
742     Вызывает check(i == StaticShaderBindingSlot + CurrentParameter.Descriptor.ShaderRegister)
744     Переходит к следующей итерации — continue;
746   Иначе
746     Если (BindingSpace != ParameterBindingSpace)
749       Переходит к следующей итерации — continue;
754   Записывает в Stage[SF_Vertex].bVisible значение Stage[SF_Vertex].bVisible || (!bDenyVS && HasVisibility(CurrentParameter.ShaderVisibility, D3D12_SHADER_VISIBILITY_VERTEX))
755   Записывает в Stage[SF_Geometry].bVisible значение Stage[SF_Geometry].bVisible || (!bDenyGS && HasVisibility(CurrentParameter.ShaderVisibility, D3D12_SHADER_VISIBILITY_GEOMETRY))
756   Записывает в Stage[SF_Pixel].bVisible значение Stage[SF_Pixel].bVisible || (!bDenyPS && HasVisibility(CurrentParameter.ShaderVisibility, D3D12_SHADER_VISIBILITY_PIXEL))
758   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
759     Записывает в Stage[SF_Mesh].bVisible значение Stage[SF_Mesh].bVisible || (!bDenyMS && HasVisibility(CurrentParameter.ShaderVisibility, D3D12_SHADER_VISIBILITY_MESH))
760     Записывает в Stage[SF_Amplification].bVisible значение Stage[SF_Amplification].bVisible || (!bDenyAS && HasVisibility(CurrentParameter.ShaderVisibility, D3D12_SHADER_VISIBILITY_AMPLIFICATION))
764   Записывает в Stage[SF_Compute].bVisible значение Stage[SF_Compute].bVisible || (CurrentParameter.ShaderVisibility == D3D12_SHADER_VISIBILITY_ALL)
769   Выбор ветви — switch (CurrentParameter.ParameterType)
771     Ветка D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
772       Вызывает check(CurrentParameter.DescriptorTable.NumDescriptorRanges == 1)
774       Объявляет — const auto& CurrentRange = CurrentParameter.DescriptorTable.pDescriptorRanges[0];
775       Вызывает check(CurrentRange.BaseShaderRegister == 0)
776       Вызывает check(CurrentRange.RegisterSpace == BindingSpace)
778       Выбор ветви — switch (CurrentRange.RangeType)
780         Ветка D3D12_DESCRIPTOR_RANGE_TYPE_SRV
781           Вызывает SetMaxSRVCount(CurrentVisibleSF, CurrentRange.NumDescriptors)
782           Вызывает SetSRVRDTBindSlot(CurrentVisibleSF, i)
783           Выходит из ближайшего цикла или switch — break;
784         Ветка D3D12_DESCRIPTOR_RANGE_TYPE_UAV
785           Вызывает SetMaxUAVCount(CurrentVisibleSF, CurrentRange.NumDescriptors)
786           Вызывает SetUAVRDTBindSlot(CurrentVisibleSF, i)
787           Выходит из ближайшего цикла или switch — break;
788         Ветка D3D12_DESCRIPTOR_RANGE_TYPE_CBV
789           Вызывает IncrementMaxCBVCount(CurrentVisibleSF, CurrentRange.NumDescriptors)
790           Вызывает SetCBVRDTBindSlot(CurrentVisibleSF, i)
791           Вызывает UpdateCBVRegisterMaskWithDescriptorRange(CurrentVisibleSF, CurrentRange)
792           Выходит из ближайшего цикла или switch — break;
793         Ветка D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER
794           Вызывает SetMaxSamplerCount(CurrentVisibleSF, CurrentRange.NumDescriptors)
795           Вызывает SetSamplersRDTBindSlot(CurrentVisibleSF, i)
796           Выходит из ближайшего цикла или switch — break;
798         Ветка default
798           Вызывает check(false)
798           Выходит из ближайшего цикла или switch — break;
801       Выходит из ближайшего цикла или switch — break;
803     Ветка D3D12_ROOT_PARAMETER_TYPE_CBV
805       Вызывает check(CurrentParameter.Descriptor.RegisterSpace == BindingSpace)
807       Вызывает IncrementMaxCBVCount(CurrentVisibleSF, 1)
808       Если (CurrentParameter.Descriptor.ShaderRegister == 0)
811         Вызывает SetCBVRDBindSlot(CurrentVisibleSF, i)
814       Вызывает UpdateCBVRegisterMaskWithDescriptor(CurrentVisibleSF, CurrentParameter.Descriptor)
817       Вызывает check(InvalidBindSlotMapIndex != CBVRDBindSlot(CurrentVisibleSF, 0))
818       Вызывает check(i == CBVRDBindSlot(CurrentVisibleSF, 0) + CurrentParameter.Descriptor.ShaderRegister)
820       Выходит из ближайшего цикла или switch — break;
822     Ветка default
824       Вызывает check(false)
825       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1268809"></a>

## FD3D12RootSignatureManager::Destroy

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 831 · function

```
void FD3D12RootSignatureManager::Destroy()
```

AST · строки 831–839

```
833 Цикл — for (auto Iter = RootSignatureMap.CreateIterator(); Iter; ++Iter)
835   Объявляет — FD3D12RootSignature* pRootSignature = Iter.Value();
836   Операция — delete pRootSignature
838 Вызывает RootSignatureMap.Reset()
```

<a id="sym-1268810"></a>

## FD3D12RootSignatureManager::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 841 · function

```
FD3D12RootSignature * FD3D12RootSignatureManager::GetRootSignature(const FD3D12QuantizedBoundShaderState & QBSS)
```

AST · строки 841–855

```
844 Объявляет — FScopeLock Lock(&CS);
846 Объявляет — FD3D12RootSignature** ppRootSignature = RootSignatureMap.Find(QBSS);
847 Если (ppRootSignature == nullptr)
850   Возвращает CreateRootSignature(QBSS)
853 Вызывает check(*ppRootSignature)
854 Возвращает *ppRootSignature
```

<a id="sym-1268811"></a>

## FD3D12RootSignatureManager::CreateRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 857 · function

```
FD3D12RootSignature * FD3D12RootSignatureManager::CreateRootSignature(const FD3D12QuantizedBoundShaderState & QBSS)
```

AST · строки 857–867

```
860 Объявляет — FD3D12RootSignature* pNewRootSignature = new FD3D12RootSignature(GetParentAdapter(), QBSS);
861 Вызывает check(pNewRootSignature)
864 Вызывает RootSignatureMap.Add(QBSS, pNewRootSignature)
866 Возвращает pNewRootSignature
```

<a id="sym-1268812"></a>

## FD3D12RootSignatureManager::GetQuantizedBoundShaderState

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.cpp, строка 869 · function

```
FD3D12QuantizedBoundShaderState FD3D12RootSignatureManager::GetQuantizedBoundShaderState(const FD3D12RootSignature * const RootSignature)
```

AST · строки 869–877

```
871 Объявляет — FScopeLock Lock(&CS);
873 Объявляет — const FD3D12QuantizedBoundShaderState* QBSS = RootSignatureMap.FindKey(const_cast<FD3D12RootSignature*>(RootSignature));
874 Вызывает check(QBSS)
876 Возвращает *QBSS
```

<a id="sym-1268813"></a>

## FD3D12RootSignatureDesc::FD3D12RootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 53 · prototype

```
FD3D12RootSignatureDesc::FD3D12RootSignatureDesc(const FD3D12QuantizedBoundShaderState & QBSS,const D3D12_RESOURCE_BINDING_TIER ResourceBindingTier)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268800)

<a id="sym-1268814"></a>

## FD3D12RootSignatureDesc::GetDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 55 · function

```
const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & FD3D12RootSignatureDesc::GetDesc() const
```

Границы Ctags · строки 55–55

```
55 Возвращает RootDesc
```

<a id="sym-1268815"></a>

## FD3D12RootSignatureDesc::GetRootConstantsSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 59 · function

```
int8 FD3D12RootSignatureDesc::GetRootConstantsSlot() const
```

AST · строки 59–59

```
59 Возвращает RootConstantsSlot
```

<a id="sym-1268816"></a>

## FD3D12RootSignatureDesc::GetDiagnosticBufferSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 60 · function

```
int8 FD3D12RootSignatureDesc::GetDiagnosticBufferSlot() const
```

AST · строки 60–60

```
60 Возвращает DiagnosticBufferSlot
```

<a id="sym-1268817"></a>

## FD3D12RootSignatureDesc::GetStaticShaderBindingSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 61 · function

```
int8 FD3D12RootSignatureDesc::GetStaticShaderBindingSlot() const
```

AST · строки 61–61

```
61 Возвращает StaticShaderBindingSlot
```

<a id="sym-1268818"></a>

## FD3D12RootSignatureDesc::GetStaticShaderBindingCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 62 · function

```
int8 FD3D12RootSignatureDesc::GetStaticShaderBindingCount() const
```

AST · строки 62–62

```
62 Возвращает StaticShaderBindingCount
```

<a id="sym-1268819"></a>

## FD3D12RootSignature::FD3D12RootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 92 · function

```
FD3D12RootSignature::FD3D12RootSignature(FD3D12Adapter * InParent)
```

AST · строки 92–94

```
93 Инициализирует — : FD3D12AdapterChild(InParent)
94 Пустое тело функции.
```

<a id="sym-1268820"></a>

## FD3D12RootSignature::FD3D12RootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 95 · function

```
FD3D12RootSignature::FD3D12RootSignature(FD3D12Adapter * InParent,const FD3D12QuantizedBoundShaderState & InQBSS)
```

AST · строки 95–99

```
96 Инициализирует — : FD3D12AdapterChild(InParent)
98 Вызывает Init(InQBSS)
```

<a id="sym-1268821"></a>

## FD3D12RootSignature::Init

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 101 · prototype

```
void FD3D12RootSignature::Init(const FD3D12QuantizedBoundShaderState & InQBSS)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268805)

<a id="sym-1268822"></a>

## FD3D12RootSignature::Init

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 102 · prototype

```
void FD3D12RootSignature::Init(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & InDesc,ERootSignatureType InRootSignatureType)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268806)

<a id="sym-1268823"></a>

## FD3D12RootSignature::InitStaticGraphicsRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 104 · prototype

```
void FD3D12RootSignature::InitStaticGraphicsRootSignature(EShaderBindingLayoutFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268801)

<a id="sym-1268824"></a>

## FD3D12RootSignature::InitStaticComputeRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 105 · prototype

```
void FD3D12RootSignature::InitStaticComputeRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268802)

<a id="sym-1268825"></a>

## FD3D12RootSignature::InitStaticRayTracingGlobalRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 107 · prototype

```
void FD3D12RootSignature::InitStaticRayTracingGlobalRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268803)

<a id="sym-1268826"></a>

## FD3D12RootSignature::InitStaticRayTracingLocalRootSignatureDesc

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 108 · prototype

```
void FD3D12RootSignature::InitStaticRayTracingLocalRootSignatureDesc(EShaderBindingLayoutFlags InFlags)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268804)

<a id="sym-1268827"></a>

## FD3D12RootSignature::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 111 · function

```
ID3D12RootSignature * FD3D12RootSignature::GetRootSignature() const
```

Возвращает результат RootSignature.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает RootSignature.GetReference()
```

<a id="sym-1268828"></a>

## FD3D12RootSignature::GetRootSignatureBlob

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 112 · function

```
ID3DBlob * FD3D12RootSignature::GetRootSignatureBlob() const
```

Возвращает результат RootSignatureBlob.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает RootSignatureBlob.GetReference()
```

<a id="sym-1268829"></a>

## FD3D12RootSignature::SamplerRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 114 · function

```
uint32 FD3D12RootSignature::SamplerRDTBindSlot(EShaderFrequency ShaderStage) const
```

AST · строки 114–130

```
116 Выбор ветви — switch (ShaderStage)
118   Ветка SF_Vertex
118     Возвращает BindSlotMap[VS_Samplers]
119   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
120     Ветка SF_Mesh
120       Возвращает BindSlotMap[MS_Samplers]
121     Ветка SF_Amplification
121       Возвращает BindSlotMap[AS_Samplers]
123   Ветка SF_Pixel
123     Возвращает BindSlotMap[PS_Samplers]
124   Ветка SF_Geometry
124     Возвращает BindSlotMap[GS_Samplers]
125   Ветка SF_Compute
125     Возвращает BindSlotMap[ALL_Samplers]
127   Ветка default
127     Вызывает check(false)
128     Возвращает UINT_MAX
```

<a id="sym-1268830"></a>

## FD3D12RootSignature::SRVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 132 · function

```
uint32 FD3D12RootSignature::SRVRDTBindSlot(EShaderFrequency ShaderStage) const
```

AST · строки 132–148

```
134 Выбор ветви — switch (ShaderStage)
136   Ветка SF_Vertex
136     Возвращает BindSlotMap[VS_SRVs]
137   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
138     Ветка SF_Mesh
138       Возвращает BindSlotMap[MS_SRVs]
139     Ветка SF_Amplification
139       Возвращает BindSlotMap[AS_SRVs]
141   Ветка SF_Pixel
141     Возвращает BindSlotMap[PS_SRVs]
142   Ветка SF_Geometry
142     Возвращает BindSlotMap[GS_SRVs]
143   Ветка SF_Compute
143     Возвращает BindSlotMap[ALL_SRVs]
145   Ветка default
145     Вызывает check(false)
146     Возвращает UINT_MAX
```

<a id="sym-1268831"></a>

## FD3D12RootSignature::CBVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 150 · function

```
uint32 FD3D12RootSignature::CBVRDTBindSlot(EShaderFrequency ShaderStage) const
```

AST · строки 150–166

```
152 Выбор ветви — switch (ShaderStage)
154   Ветка SF_Vertex
154     Возвращает BindSlotMap[VS_CBVs]
155   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
156     Ветка SF_Mesh
156       Возвращает BindSlotMap[MS_CBVs]
157     Ветка SF_Amplification
157       Возвращает BindSlotMap[AS_CBVs]
159   Ветка SF_Pixel
159     Возвращает BindSlotMap[PS_CBVs]
160   Ветка SF_Geometry
160     Возвращает BindSlotMap[GS_CBVs]
161   Ветка SF_Compute
161     Возвращает BindSlotMap[ALL_CBVs]
163   Ветка default
163     Вызывает check(false)
164     Возвращает UINT_MAX
```

<a id="sym-1268832"></a>

## FD3D12RootSignature::CBVRDBaseBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 168 · function

```
uint32 FD3D12RootSignature::CBVRDBaseBindSlot(EShaderFrequency ShaderStage) const
```

AST · строки 168–186

```
170 Выбор ветви — switch (ShaderStage)
172   Ветка SF_Vertex
172     Возвращает BindSlotMap[VS_RootCBVs]
173   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
174     Ветка SF_Mesh
174       Возвращает BindSlotMap[MS_RootCBVs]
175     Ветка SF_Amplification
175       Возвращает BindSlotMap[AS_RootCBVs]
177   Ветка SF_Pixel
177     Возвращает BindSlotMap[PS_RootCBVs]
178   Ветка SF_Geometry
178     Возвращает BindSlotMap[GS_RootCBVs]
180   Ветка SF_NumFrequencies
181   Ветка SF_Compute
181     Возвращает BindSlotMap[ALL_RootCBVs]
183   Ветка default
183     Вызывает check(false)
184     Возвращает UINT_MAX
```

<a id="sym-1268833"></a>

## FD3D12RootSignature::CBVRDBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 188 · function

```
uint32 FD3D12RootSignature::CBVRDBindSlot(EShaderFrequency ShaderStage,uint32 BufferIndex) const
```

AST · строки 188–192

```
191 Возвращает CBVRDBaseBindSlot(ShaderStage) + BufferIndex
```

<a id="sym-1268834"></a>

## FD3D12RootSignature::UAVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 194 · function

```
uint32 FD3D12RootSignature::UAVRDTBindSlot(EShaderFrequency ShaderStage) const
```

AST · строки 194–211

```
196 Выбор ветви — switch (ShaderStage)
198   Ветка SF_Vertex
198     Возвращает BindSlotMap[VS_UAVs]
199   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
200     Ветка SF_Mesh
200       Возвращает BindSlotMap[MS_UAVs]
201     Ветка SF_Amplification
201       Возвращает BindSlotMap[AS_UAVs]
203   Ветка SF_Pixel
203     Возвращает BindSlotMap[ALL_UAVs]
205   Ветка SF_NumFrequencies
206   Ветка SF_Compute
206     Возвращает BindSlotMap[ALL_UAVs]
208   Ветка default
208     Вызывает check(false)
209     Возвращает UINT_MAX
```

<a id="sym-1268835"></a>

## FD3D12RootSignature::IsValidBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 213 · function

```
bool FD3D12RootSignature::IsValidBindSlot(uint32 BindSlotMapIndex)
```

Результат определяет оператор < для левого операнда BindSlotMapIndex и правого операнда InvalidBindSlotMapIndex.

AST · строки 213–216

```
215 Возвращает BindSlotMapIndex < InvalidBindSlotMapIndex
```

<a id="sym-1268836"></a>

## FD3D12RootSignature::HasUAVs

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 218 · function

```
bool FD3D12RootSignature::HasUAVs() const
```

AST · строки 218–218

```
218 Возвращает bHasUAVs
```

<a id="sym-1268837"></a>

## FD3D12RootSignature::HasSRVs

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 219 · function

```
bool FD3D12RootSignature::HasSRVs() const
```

AST · строки 219–219

```
219 Возвращает bHasSRVs
```

<a id="sym-1268838"></a>

## FD3D12RootSignature::HasCBVs

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 220 · function

```
bool FD3D12RootSignature::HasCBVs() const
```

AST · строки 220–220

```
220 Возвращает bHasCBVs
```

<a id="sym-1268839"></a>

## FD3D12RootSignature::HasRootCBs

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 221 · function

```
bool FD3D12RootSignature::HasRootCBs() const
```

AST · строки 221–221

```
221 Возвращает bHasRootCBs
```

<a id="sym-1268840"></a>

## FD3D12RootSignature::HasTableResources

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 222 · function

```
bool FD3D12RootSignature::HasTableResources() const
```

AST · строки 222–222

```
222 Возвращает bHasUAVs || bHasSRVs
```

<a id="sym-1268841"></a>

## FD3D12RootSignature::HasTableConstants

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 223 · function

```
bool FD3D12RootSignature::HasTableConstants() const
```

AST · строки 223–223

```
223 Возвращает bHasCBVs
```

<a id="sym-1268842"></a>

## FD3D12RootSignature::HasSamplers

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 224 · function

```
bool FD3D12RootSignature::HasSamplers() const
```

AST · строки 224–224

```
224 Возвращает bHasSamplers
```

<a id="sym-1268843"></a>

## FD3D12RootSignature::UsesDynamicResources

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 227 · function

```
bool FD3D12RootSignature::UsesDynamicResources() const
```

AST · строки 227–227

```
227 Возвращает bUsesDynamicResources
```

<a id="sym-1268844"></a>

## FD3D12RootSignature::UsesDynamicSamplers

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 228 · function

```
bool FD3D12RootSignature::UsesDynamicSamplers() const
```

AST · строки 228–228

```
228 Возвращает bUsesDynamicSamplers
```

<a id="sym-1268845"></a>

## FD3D12RootSignature::UsesDynamicResources

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 230 · function

```
bool FD3D12RootSignature::UsesDynamicResources() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1268846"></a>

## FD3D12RootSignature::UsesDynamicSamplers

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 231 · function

```
bool FD3D12RootSignature::UsesDynamicSamplers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 231–231

```
231 Возвращает false
```

<a id="sym-1268847"></a>

## FD3D12RootSignature::HasVS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 234 · function

```
bool FD3D12RootSignature::HasVS() const
```

AST · строки 234–234

```
234 Возвращает Stage[SF_Vertex].bVisible
```

<a id="sym-1268848"></a>

## FD3D12RootSignature::HasMS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 235 · function

```
bool FD3D12RootSignature::HasMS() const
```

AST · строки 235–235

```
235 Возвращает Stage[SF_Mesh].bVisible
```

<a id="sym-1268849"></a>

## FD3D12RootSignature::HasAS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 236 · function

```
bool FD3D12RootSignature::HasAS() const
```

AST · строки 236–236

```
236 Возвращает Stage[SF_Amplification].bVisible
```

<a id="sym-1268850"></a>

## FD3D12RootSignature::HasGS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 237 · function

```
bool FD3D12RootSignature::HasGS() const
```

AST · строки 237–237

```
237 Возвращает Stage[SF_Geometry].bVisible
```

<a id="sym-1268851"></a>

## FD3D12RootSignature::HasPS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 238 · function

```
bool FD3D12RootSignature::HasPS() const
```

AST · строки 238–238

```
238 Возвращает Stage[SF_Pixel].bVisible
```

<a id="sym-1268852"></a>

## FD3D12RootSignature::HasCS

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 239 · function

```
bool FD3D12RootSignature::HasCS() const
```

AST · строки 239–239

```
239 Возвращает Stage[SF_Compute].bVisible
```

<a id="sym-1268853"></a>

## FD3D12RootSignature::MaxSamplerCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 240 · function

```
uint32 FD3D12RootSignature::MaxSamplerCount(uint32 ShaderStage) const
```

AST · строки 240–240

```
240 Вызывает check(ShaderStage != SF_NumFrequencies)
240 Возвращает Stage[ShaderStage].MaxSamplerCount
```

<a id="sym-1268854"></a>

## FD3D12RootSignature::MaxSRVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 241 · function

```
uint32 FD3D12RootSignature::MaxSRVCount(uint32 ShaderStage) const
```

AST · строки 241–241

```
241 Вызывает check(ShaderStage != SF_NumFrequencies)
241 Возвращает Stage[ShaderStage].MaxSRVCount
```

<a id="sym-1268855"></a>

## FD3D12RootSignature::MaxCBVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 242 · function

```
uint32 FD3D12RootSignature::MaxCBVCount(uint32 ShaderStage) const
```

AST · строки 242–242

```
242 Вызывает check(ShaderStage != SF_NumFrequencies)
242 Возвращает Stage[ShaderStage].MaxCBVCount
```

<a id="sym-1268856"></a>

## FD3D12RootSignature::MaxUAVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 243 · function

```
uint32 FD3D12RootSignature::MaxUAVCount(uint32 ShaderStage) const
```

AST · строки 243–243

```
243 Вызывает check(ShaderStage != SF_NumFrequencies)
243 Возвращает Stage[ShaderStage].MaxUAVCount
```

<a id="sym-1268857"></a>

## FD3D12RootSignature::CBVRegisterMask

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 244 · function

```
CBVSlotMask FD3D12RootSignature::CBVRegisterMask(uint32 ShaderStage) const
```

AST · строки 244–244

```
244 Вызывает check(ShaderStage != SF_NumFrequencies)
244 Возвращает Stage[ShaderStage].CBVRegisterMask
```

<a id="sym-1268858"></a>

## FD3D12RootSignature::GetBindSlotOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 246 · function

```
uint32 FD3D12RootSignature::GetBindSlotOffsetInBytes(uint8 BindSlotIndex) const
```

AST · строки 246–246

```
246 Вызывает check(BindSlotIndex < UE_ARRAY_COUNT(BindSlotOffsetsInDWORDs))
246 Возвращает 4 * BindSlotOffsetsInDWORDs[BindSlotIndex]
```

<a id="sym-1268859"></a>

## FD3D12RootSignature::GetTotalRootSignatureSizeInBytes

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 247 · function

```
uint32 FD3D12RootSignature::GetTotalRootSignatureSizeInBytes() const
```

AST · строки 247–247

```
247 Возвращает 4 * TotalRootSignatureSizeInDWORDs
```

<a id="sym-1268860"></a>

## FD3D12RootSignature::GetRootConstantsSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 249 · function

```
int8 FD3D12RootSignature::GetRootConstantsSlot() const
```

AST · строки 249–249

```
249 Возвращает RootConstantsSlot
```

<a id="sym-1268861"></a>

## FD3D12RootSignature::GetStaticShaderBindingSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 250 · function

```
int8 FD3D12RootSignature::GetStaticShaderBindingSlot() const
```

AST · строки 250–250

```
250 Возвращает StaticShaderBindingSlot
```

<a id="sym-1268862"></a>

## FD3D12RootSignature::GetStaticShaderBindingCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 251 · function

```
int8 FD3D12RootSignature::GetStaticShaderBindingCount() const
```

AST · строки 251–251

```
251 Возвращает StaticShaderBindingCount
```

<a id="sym-1268863"></a>

## FD3D12RootSignature::GetDiagnosticBufferSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 254 · function

```
int8 FD3D12RootSignature::GetDiagnosticBufferSlot() const
```

AST · строки 254–254

```
254 Возвращает DiagnosticBufferSlot
```

<a id="sym-1268864"></a>

## FD3D12RootSignature::AnalyzeSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 257 · prototype

```
void FD3D12RootSignature::AnalyzeSignature(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC & Desc,ERootSignatureType InRootSignatureType)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268807)

<a id="sym-1268865"></a>

## FD3D12RootSignature::InternalAnalyzeSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 260 · prototype

```
void FD3D12RootSignature::InternalAnalyzeSignature(const RootSignatureDescType & Desc,ERootSignatureType InRootSignatureType)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268808)

<a id="sym-1268866"></a>

## FD3D12RootSignature::HasVisibility

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 262 · function

```
bool FD3D12RootSignature::HasVisibility(const D3D12_SHADER_VISIBILITY & ParameterVisibility,const D3D12_SHADER_VISIBILITY & Visibility) const
```

AST · строки 262–265

```
264 Возвращает ParameterVisibility == D3D12_SHADER_VISIBILITY_ALL || ParameterVisibility == Visibility
```

<a id="sym-1268867"></a>

## FD3D12RootSignature::SetSamplersRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 267 · function

```
void FD3D12RootSignature::SetSamplersRDTBindSlot(EShaderFrequency SF,uint8 RootParameterIndex)
```

AST · строки 267–291

```
269 Объявляет — uint8* pBindSlot = nullptr;
270 Выбор ветви — switch (SF)
272   Ветка SF_Vertex
272     Записывает в pBindSlot значение &BindSlotMap[VS_Samplers]
272     Выходит из ближайшего цикла или switch — break;
273   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
274     Ветка SF_Mesh
274       Записывает в pBindSlot значение &BindSlotMap[MS_Samplers]
274       Выходит из ближайшего цикла или switch — break;
275     Ветка SF_Amplification
275       Записывает в pBindSlot значение &BindSlotMap[AS_Samplers]
275       Выходит из ближайшего цикла или switch — break;
277   Ветка SF_Pixel
277     Записывает в pBindSlot значение &BindSlotMap[PS_Samplers]
277     Выходит из ближайшего цикла или switch — break;
278   Ветка SF_Geometry
278     Записывает в pBindSlot значение &BindSlotMap[GS_Samplers]
278     Выходит из ближайшего цикла или switch — break;
280   Ветка SF_Compute
281   Ветка SF_NumFrequencies
281     Записывает в pBindSlot значение &BindSlotMap[ALL_Samplers]
281     Выходит из ближайшего цикла или switch — break;
283   Ветка default
283     Вызывает check(false)
284     Завершает вызов без значения
287 Вызывает check(*pBindSlot == InvalidBindSlotMapIndex)
288 Записывает в *pBindSlot значение RootParameterIndex
290 Записывает в bHasSamplers значение true
```

<a id="sym-1268868"></a>

## FD3D12RootSignature::SetSRVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 293 · function

```
void FD3D12RootSignature::SetSRVRDTBindSlot(EShaderFrequency SF,uint8 RootParameterIndex)
```

AST · строки 293–317

```
295 Объявляет — uint8* pBindSlot = nullptr;
296 Выбор ветви — switch (SF)
298   Ветка SF_Vertex
298     Записывает в pBindSlot значение &BindSlotMap[VS_SRVs]
298     Выходит из ближайшего цикла или switch — break;
299   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
300     Ветка SF_Mesh
300       Записывает в pBindSlot значение &BindSlotMap[MS_SRVs]
300       Выходит из ближайшего цикла или switch — break;
301     Ветка SF_Amplification
301       Записывает в pBindSlot значение &BindSlotMap[AS_SRVs]
301       Выходит из ближайшего цикла или switch — break;
303   Ветка SF_Pixel
303     Записывает в pBindSlot значение &BindSlotMap[PS_SRVs]
303     Выходит из ближайшего цикла или switch — break;
304   Ветка SF_Geometry
304     Записывает в pBindSlot значение &BindSlotMap[GS_SRVs]
304     Выходит из ближайшего цикла или switch — break;
306   Ветка SF_Compute
307   Ветка SF_NumFrequencies
307     Записывает в pBindSlot значение &BindSlotMap[ALL_SRVs]
307     Выходит из ближайшего цикла или switch — break;
309   Ветка default
309     Вызывает check(false)
310     Завершает вызов без значения
313 Вызывает check(*pBindSlot == InvalidBindSlotMapIndex)
314 Записывает в *pBindSlot значение RootParameterIndex
316 Записывает в bHasSRVs значение true
```

<a id="sym-1268869"></a>

## FD3D12RootSignature::SetCBVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 319 · function

```
void FD3D12RootSignature::SetCBVRDTBindSlot(EShaderFrequency SF,uint8 RootParameterIndex)
```

AST · строки 319–343

```
321 Объявляет — uint8* pBindSlot = nullptr;
322 Выбор ветви — switch (SF)
324   Ветка SF_Vertex
324     Записывает в pBindSlot значение &BindSlotMap[VS_CBVs]
324     Выходит из ближайшего цикла или switch — break;
325   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
326     Ветка SF_Mesh
326       Записывает в pBindSlot значение &BindSlotMap[MS_CBVs]
326       Выходит из ближайшего цикла или switch — break;
327     Ветка SF_Amplification
327       Записывает в pBindSlot значение &BindSlotMap[AS_CBVs]
327       Выходит из ближайшего цикла или switch — break;
329   Ветка SF_Pixel
329     Записывает в pBindSlot значение &BindSlotMap[PS_CBVs]
329     Выходит из ближайшего цикла или switch — break;
330   Ветка SF_Geometry
330     Записывает в pBindSlot значение &BindSlotMap[GS_CBVs]
330     Выходит из ближайшего цикла или switch — break;
332   Ветка SF_Compute
333   Ветка SF_NumFrequencies
333     Записывает в pBindSlot значение &BindSlotMap[ALL_CBVs]
333     Выходит из ближайшего цикла или switch — break;
335   Ветка default
335     Вызывает check(false)
336     Завершает вызов без значения
339 Вызывает check(*pBindSlot == InvalidBindSlotMapIndex)
340 Записывает в *pBindSlot значение RootParameterIndex
342 Записывает в bHasCBVs значение true
```

<a id="sym-1268870"></a>

## FD3D12RootSignature::SetCBVRDBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 345 · function

```
void FD3D12RootSignature::SetCBVRDBindSlot(EShaderFrequency SF,uint8 RootParameterIndex)
```

AST · строки 345–369

```
347 Объявляет — uint8* pBindSlot = nullptr;
348 Выбор ветви — switch (SF)
350   Ветка SF_Vertex
350     Записывает в pBindSlot значение &BindSlotMap[VS_RootCBVs]
350     Выходит из ближайшего цикла или switch — break;
351   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
352     Ветка SF_Mesh
352       Записывает в pBindSlot значение &BindSlotMap[MS_RootCBVs]
352       Выходит из ближайшего цикла или switch — break;
353     Ветка SF_Amplification
353       Записывает в pBindSlot значение &BindSlotMap[AS_RootCBVs]
353       Выходит из ближайшего цикла или switch — break;
355   Ветка SF_Pixel
355     Записывает в pBindSlot значение &BindSlotMap[PS_RootCBVs]
355     Выходит из ближайшего цикла или switch — break;
356   Ветка SF_Geometry
356     Записывает в pBindSlot значение &BindSlotMap[GS_RootCBVs]
356     Выходит из ближайшего цикла или switch — break;
358   Ветка SF_Compute
359   Ветка SF_NumFrequencies
359     Записывает в pBindSlot значение &BindSlotMap[ALL_RootCBVs]
359     Выходит из ближайшего цикла или switch — break;
361   Ветка default
361     Вызывает check(false)
362     Завершает вызов без значения
365 Вызывает check(*pBindSlot == InvalidBindSlotMapIndex)
366 Записывает в *pBindSlot значение RootParameterIndex
368 Записывает в bHasRootCBs значение true
```

<a id="sym-1268871"></a>

## FD3D12RootSignature::SetUAVRDTBindSlot

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 371 · function

```
void FD3D12RootSignature::SetUAVRDTBindSlot(EShaderFrequency SF,uint8 RootParameterIndex)
```

AST · строки 371–394

```
373 Объявляет — uint8* pBindSlot = nullptr;
374 Выбор ветви — switch (SF)
376   Ветка SF_Vertex
376     Записывает в pBindSlot значение &BindSlotMap[VS_UAVs]
376     Выходит из ближайшего цикла или switch — break;
377   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
378     Ветка SF_Mesh
378       Записывает в pBindSlot значение &BindSlotMap[MS_UAVs]
378       Выходит из ближайшего цикла или switch — break;
379     Ветка SF_Amplification
379       Записывает в pBindSlot значение &BindSlotMap[AS_UAVs]
379       Выходит из ближайшего цикла или switch — break;
381   Ветка SF_Pixel
381     Записывает в pBindSlot значение &BindSlotMap[ALL_UAVs]
381     Выходит из ближайшего цикла или switch — break;
383   Ветка SF_Compute
384   Ветка SF_NumFrequencies
384     Записывает в pBindSlot значение &BindSlotMap[ALL_UAVs]
384     Выходит из ближайшего цикла или switch — break;
386   Ветка default
386     Вызывает check(false)
387     Завершает вызов без значения
390 Вызывает check(*pBindSlot == InvalidBindSlotMapIndex)
391 Записывает в *pBindSlot значение RootParameterIndex
393 Записывает в bHasUAVs значение true
```

<a id="sym-1268872"></a>

## FD3D12RootSignature::SetMaxSamplerCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 396 · function

```
void FD3D12RootSignature::SetMaxSamplerCount(EShaderFrequency SF,uint8 Count)
```

AST · строки 396–410

```
398 Если (SF == SF_NumFrequencies)
401   Цикл — for (uint32 s = SF_Vertex; s <= SF_Compute; s++)
403     Записывает в Stage[s].MaxSamplerCount значение Count
406 Иначе
408   Записывает в Stage[SF].MaxSamplerCount значение Count
```

<a id="sym-1268873"></a>

## FD3D12RootSignature::SetMaxSRVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 412 · function

```
void FD3D12RootSignature::SetMaxSRVCount(EShaderFrequency SF,uint8 Count)
```

AST · строки 412–426

```
414 Если (SF == SF_NumFrequencies)
417   Цикл — for (uint32 s = SF_Vertex; s <= SF_Compute; s++)
419     Записывает в Stage[s].MaxSRVCount значение Count
422 Иначе
424   Записывает в Stage[SF].MaxSRVCount значение Count
```

<a id="sym-1268874"></a>

## FD3D12RootSignature::UpdateCBVRegisterMaskWithDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 430 · function

```
void FD3D12RootSignature::UpdateCBVRegisterMaskWithDescriptorRange(EShaderFrequency SF,const DescriptorRangeType & Range)
```

AST · строки 430–445

```
432 Объявляет — const uint32 StartRegister = Range.BaseShaderRegister;
433 Объявляет — const uint32 EndRegister = StartRegister + Range.NumDescriptors;
434 Объявляет — const uint32 StartStage = (SF == SF_NumFrequencies) ? SF_Vertex : SF;
435 Объявляет — const uint32 EndStage = (SF == SF_NumFrequencies) ? SF_Compute : SF;
436 Цикл — for (uint32 CurrentStage = StartStage; CurrentStage <= EndStage; CurrentStage++)
438   Цикл — for (uint32 Register = StartRegister; Register < EndRegister; Register++)
441     Вызывает check((Stage[CurrentStage].CBVRegisterMask & (1 << Register)) == 0)
442     Обновляет Stage[CurrentStage].CBVRegisterMask операцией |= с (1 << Register)
```

<a id="sym-1268875"></a>

## FD3D12RootSignature::UpdateCBVRegisterMaskWithDescriptor

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 449 · function

```
void FD3D12RootSignature::UpdateCBVRegisterMaskWithDescriptor(EShaderFrequency SF,const DescriptorType & Descriptor)
```

AST · строки 449–460

```
451 Объявляет — const uint32 StartStage = (SF == SF_NumFrequencies) ? SF_Vertex : SF;
452 Объявляет — const uint32 EndStage = (SF == SF_NumFrequencies) ? SF_Compute : SF;
453 Объявляет — const uint32& Register = Descriptor.ShaderRegister;
454 Цикл — for (uint32 CurrentStage = StartStage; CurrentStage <= EndStage; CurrentStage++)
457   Вызывает check((Stage[CurrentStage].CBVRegisterMask & (1 << Register)) == 0)
458   Обновляет Stage[CurrentStage].CBVRegisterMask операцией |= с (1 << Register)
```

<a id="sym-1268876"></a>

## FD3D12RootSignature::SetMaxCBVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 462 · function

```
void FD3D12RootSignature::SetMaxCBVCount(EShaderFrequency SF,uint8 Count)
```

AST · строки 462–476

```
464 Если (SF == SF_NumFrequencies)
467   Цикл — for (uint32 s = SF_Vertex; s <= SF_Compute; s++)
469     Записывает в Stage[s].MaxCBVCount значение Count
472 Иначе
474   Записывает в Stage[SF].MaxCBVCount значение Count
```

<a id="sym-1268877"></a>

## FD3D12RootSignature::IncrementMaxCBVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 478 · function

```
void FD3D12RootSignature::IncrementMaxCBVCount(EShaderFrequency SF,uint8 Count)
```

AST · строки 478–492

```
480 Если (SF == SF_NumFrequencies)
483   Цикл — for (uint32 s = SF_Vertex; s <= SF_Compute; s++)
485     Обновляет Stage[s].MaxCBVCount операцией += с Count
488 Иначе
490   Обновляет Stage[SF].MaxCBVCount операцией += с Count
```

<a id="sym-1268878"></a>

## FD3D12RootSignature::SetMaxUAVCount

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 494 · function

```
void FD3D12RootSignature::SetMaxUAVCount(EShaderFrequency SF,uint8 Count)
```

AST · строки 494–508

```
496 Если (SF == SF_NumFrequencies)
499   Цикл — for (uint32 s = SF_Vertex; s <= SF_Compute; s++)
501     Записывает в Stage[s].MaxUAVCount значение Count
504 Иначе
506   Записывает в Stage[SF].MaxUAVCount значение Count
```

<a id="sym-1268879"></a>

## FD3D12RootSignatureManager::FD3D12RootSignatureManager

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 537 · function

```
FD3D12RootSignatureManager::FD3D12RootSignatureManager(FD3D12Adapter * InParent)
```

AST · строки 537–540

```
538 Инициализирует — : FD3D12AdapterChild(InParent)
539 Пустое тело функции.
```

<a id="sym-1268880"></a>

## FD3D12RootSignatureManager::~FD3D12RootSignatureManager

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 541 · function

```
FD3D12RootSignatureManager::~FD3D12RootSignatureManager()
```

AST · строки 541–544

```
543 Вызывает check(RootSignatureMap.Num() == 0)
```

<a id="sym-1268881"></a>

## FD3D12RootSignatureManager::Destroy

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 545 · prototype

```
void FD3D12RootSignatureManager::Destroy()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268809)

<a id="sym-1268882"></a>

## FD3D12RootSignatureManager::GetRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 547 · prototype

```
FD3D12RootSignature * FD3D12RootSignatureManager::GetRootSignature(const FD3D12QuantizedBoundShaderState & QBSS)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268810)

<a id="sym-1268883"></a>

## FD3D12RootSignatureManager::GetQuantizedBoundShaderState

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 548 · prototype

```
FD3D12QuantizedBoundShaderState FD3D12RootSignatureManager::GetQuantizedBoundShaderState(const FD3D12RootSignature * const RootSignature)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268812)

<a id="sym-1268884"></a>

## FD3D12RootSignatureManager::CreateRootSignature

Source/Runtime/D3D12RHI/Private/D3D12RootSignature.h, строка 552 · prototype

```
FD3D12RootSignature * FD3D12RootSignatureManager::CreateRootSignature(const FD3D12QuantizedBoundShaderState & QBSS)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268811)

<a id="sym-1268885"></a>

## FD3D12ShaderResourceView::FD3D12ShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 6 · function

```
FD3D12ShaderResourceView::FD3D12ShaderResourceView(FD3D12Device * InDevice,FD3D12ShaderResourceView * FirstLinkedObject,ERHIDescriptorType InDescriptorType,FD3D12RayTracingScene * InRayTracingScene)
```

AST · строки 6–10

```
7 Инициализирует — : TD3D12View(InDevice, InDescriptorType, ERHIDescriptorHeapType::Standard, FirstLinkedObject) , RayTracingScene(InRayTracingScene)
9 Пустое тело функции.
```

<a id="sym-1268886"></a>

## FD3D12ShaderResourceView::UpdateResourceInfo

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 12 · function

```
void FD3D12ShaderResourceView::UpdateResourceInfo(const FResourceInfo & InResource,const D3D12_SHADER_RESOURCE_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

AST с фрагментами · строки 12–42

```
14 Записывает в OffsetInBytes значение 0
15 Записывает в StrideInBytes значение 0
16 Записывает в Flags значение InFlags
24 Если (InD3DViewDesc.ViewDimension == D3D12_SRV_DIMENSION_BUFFER)
26   Записывает в StrideInBytes значение InD3DViewDesc.Format == DXGI_FORMAT_UNKNOWN ? InD3DViewDesc.Buffer.StructureByteStride : UE::DXGIUtilities::GetFormatSizeInBytes(InD3DViewDesc.Format)
30   Вызывает check(StrideInBytes > 0)
32   Записывает в OffsetInBytes значение (InD3DViewDesc.Buffer.FirstElement * StrideInBytes) - InResource.ResourceLocation->GetOffsetFromBaseOfResource()
33   Вызывает check((OffsetInBytes % StrideInBytes) == 0)
35 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
36   Объявляет — else if (InD3DViewDesc.ViewDimension == D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE)
38   Записывает в OffsetInBytes значение InD3DViewDesc.RaytracingAccelerationStructure.Location - InResource.ResourceLocation->GetGPUVirtualAddress()
39   Записывает в StrideInBytes значение 1
```

<a id="sym-1268887"></a>

## FD3D12ShaderResourceView::CreateView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 44 · function

```
void FD3D12ShaderResourceView::CreateView(FResourceInfo const & InResource,D3D12_SHADER_RESOURCE_VIEW_DESC const & InD3DViewDesc,EFlags InFlags)
```

AST · строки 44–48

```
46 Вызывает UpdateResourceInfo(InResource, InD3DViewDesc, InFlags)
47 Вызывает TD3D12View::CreateView(InResource, InD3DViewDesc)
```

<a id="sym-1268888"></a>

## FD3D12ShaderResourceView::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 50 · function

```
void FD3D12ShaderResourceView::UpdateView(FD3D12ContextArray const & Contexts,const FResourceInfo & InResource,const D3D12_SHADER_RESOURCE_VIEW_DESC & InD3DViewDesc,EFlags InFlags)
```

AST · строки 50–54

```
52 Вызывает UpdateResourceInfo(InResource, InD3DViewDesc, InFlags)
53 Вызывает TD3D12View::UpdateView(Contexts, InResource, InD3DViewDesc)
```

<a id="sym-1268889"></a>

## FD3D12ShaderResourceView::ResourceRenamed

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 56 · function

```
void FD3D12ShaderResourceView::ResourceRenamed(FD3D12ContextArray const & Contexts,FD3D12BaseShaderResource * InRenamedResource,FD3D12ResourceLocation * InNewResourceLocation)
```

AST с фрагментами · строки 56–77

```
58 Вызывает check(IsInitialized())
65 Если (D3DViewDesc.ViewDimension == D3D12_SRV_DIMENSION_BUFFER)
67   Записывает в D3DViewDesc.Buffer.FirstElement значение (InNewResourceLocation->GetOffsetFromBaseOfResource() + OffsetInBytes) / StrideInBytes
69 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
70   Объявляет — else if (D3DViewDesc.ViewDimension == D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE)
72   Записывает в D3DViewDesc.RaytracingAccelerationStructure.Location значение InNewResourceLocation->GetOffsetFromBaseOfResource() + OffsetInBytes
76 Вызывает TD3D12View::ResourceRenamed(Contexts, InRenamedResource, InNewResourceLocation)
```

<a id="sym-1268890"></a>

## FD3D12ShaderResourceView::UpdateMinLODClamp

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 79 · function

```
void FD3D12ShaderResourceView::UpdateMinLODClamp(FD3D12ContextArray const & Contexts,float MinLODClamp)
```

AST · строки 79–102

```
81 Вызывает check(IsInitialized())
83 Объявляет — FLOAT* pResourceMinLODClamp = nullptr;
85 Выбор ветви — switch (D3DViewDesc.ViewDimension)
87   Ветка default
87     Вызывает checkNoEntry()
87     Завершает вызов без значения
88   Ветка D3D12_SRV_DIMENSION_TEXTURE2D
88     Записывает в pResourceMinLODClamp значение &D3DViewDesc.Texture2D .ResourceMinLODClamp
88     Выходит из ближайшего цикла или switch — break;
89   Ветка D3D12_SRV_DIMENSION_TEXTURE2DARRAY
89     Записывает в pResourceMinLODClamp значение &D3DViewDesc.Texture2DArray .ResourceMinLODClamp
89     Выходит из ближайшего цикла или switch — break;
90   Ветка D3D12_SRV_DIMENSION_TEXTURE3D
90     Записывает в pResourceMinLODClamp значение &D3DViewDesc.Texture3D .ResourceMinLODClamp
90     Выходит из ближайшего цикла или switch — break;
91   Ветка D3D12_SRV_DIMENSION_TEXTURECUBE
91     Записывает в pResourceMinLODClamp значение &D3DViewDesc.TextureCube .ResourceMinLODClamp
91     Выходит из ближайшего цикла или switch — break;
92   Ветка D3D12_SRV_DIMENSION_TEXTURECUBEARRAY
92     Записывает в pResourceMinLODClamp значение &D3DViewDesc.TextureCubeArray.ResourceMinLODClamp
92     Выходит из ближайшего цикла или switch — break;
95 Если (pResourceMinLODClamp && *pResourceMinLODClamp != MinLODClamp)
97   Записывает в *pResourceMinLODClamp значение MinLODClamp
99   Вызывает UpdateDescriptor()
100   Вызывает UpdateBindlessSlot(Contexts)
```

<a id="sym-1268891"></a>

## FD3D12ShaderResourceView::UpdateDescriptor

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 104 · function

```
void FD3D12ShaderResourceView::UpdateDescriptor()
```

AST · строки 104–122

```
106 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
108   Объявляет — ID3D12Resource* TargetResource = D3DViewDesc.ViewDimension != D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE ? GetResource()->GetResource() : nullptr;
111   Ветка препроцессора — #else
112     Объявляет — ID3D12Resource* TargetResource = GetResource()->GetResource();
115 Вызывает GetParentDevice()->GetDevice()->CreateShaderResourceView( TargetResource, &D3DViewDesc, OfflineCpuHandle )
121 Вызывает OfflineCpuHandle.IncrementVersion()
```

<a id="sym-1268892"></a>

## TranslateDesc

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 124 · function

```
FD3D12ShaderResourceView::EFlags TranslateDesc(D3D12_SHADER_RESOURCE_VIEW_DESC & SRVDesc,FD3D12Buffer * Buffer,const FRHIViewDesc::FBufferSRV::FViewInfo & Info)
```

AST · строки 124–167

```
126 Если (!Info.bNullView)
128   Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
130   Если (Info.BufferType == FRHIViewDesc::EBufferType::AccelerationStructure)
132     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
133       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE
134       Записывает в SRVDesc.Format значение DXGI_FORMAT_UNKNOWN
136       Записывает в SRVDesc.RaytracingAccelerationStructure.Location значение Info.OffsetInBytes + Buffer->ResourceLocation.GetGPUVirtualAddress()
137       Ветка препроцессора — #else
138         Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Raytracing not implemented.")
141   Иначе
143     Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_BUFFER
144     Записывает в SRVDesc.Format значение UE::DXGIUtilities::FindShaderResourceFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat), false)
145     Записывает в SRVDesc.Buffer.FirstElement значение (Info.OffsetInBytes + Buffer->ResourceLocation.GetOffsetFromBaseOfResource()) / Info.StrideInBytes
146     Записывает в SRVDesc.Buffer.NumElements значение Info.NumElements
148     Выбор ветви — switch (Info.BufferType)
150       Ветка FRHIViewDesc::EBufferType::Raw
151         Записывает в SRVDesc.Format значение DXGI_FORMAT_R32_TYPELESS
152         Записывает в SRVDesc.Buffer.Flags значение D3D12_BUFFER_SRV_FLAG_RAW
153         Выходит из ближайшего цикла или switch — break;
155       Ветка FRHIViewDesc::EBufferType::Structured
156         Записывает в SRVDesc.Buffer.StructureByteStride значение Info.StrideInBytes
157         Выходит из ближайшего цикла или switch — break;
159       Ветка FRHIViewDesc::EBufferType::Typed
161         Выходит из ближайшего цикла или switch — break;
166 Возвращает FD3D12ShaderResourceView::EFlags::None
```

<a id="sym-1268893"></a>

## TranslateDesc

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 169 · function

```
FD3D12ShaderResourceView::EFlags TranslateDesc(D3D12_SHADER_RESOURCE_VIEW_DESC & SRVDesc,FD3D12Texture * Texture,const FRHIViewDesc::FTextureSRV::FViewInfo & Info)
```

AST · строки 169–248

```
171 Объявляет — FRHITextureDesc const& TextureDesc = Texture->GetDesc();
173 Объявляет — DXGI_FORMAT const ViewFormat = UE::DXGIUtilities::FindShaderResourceFormat(DXGI_FORMAT(GPixelFormats[Info.Format].PlatformFormat), Info.bSRGB);
174 Объявляет — DXGI_FORMAT const BaseFormat = UE::DXGIUtilities::GetPlatformTextureResourceFormat(DXGI_FORMAT(GPixelFormats[TextureDesc.Format].PlatformFormat), TextureDesc.Flags);
176 Записывает в SRVDesc.Format значение ViewFormat
177 Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
179 Объявляет — uint32 const PlaneSlice = UE::DXGIUtilities::GetPlaneSliceFromViewFormat(BaseFormat, ViewFormat);
180 Объявляет — FRHIRange8 const PlaneRange(PlaneSlice, 1);
181 Объявляет — FRHIViewDesc::EDimension ViewDimension = UE::RHICore::AdjustViewInfoDimensionForNarrowing(Info, TextureDesc);
182 Выбор ветви — switch (ViewDimension)
184   Ветка FRHIViewDesc::EDimension::Texture2D
185     Если (TextureDesc.NumSamples > 1)
187       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DMS
189     Иначе
191       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2D
192       Записывает в SRVDesc.Texture2D.MostDetailedMip значение Info.MipRange.First
193       Записывает в SRVDesc.Texture2D.MipLevels значение Info.MipRange.Num
194       Записывает в SRVDesc.Texture2D.PlaneSlice значение PlaneSlice
196     Выходит из ближайшего цикла или switch — break;
198   Ветка FRHIViewDesc::EDimension::Texture2DArray
199     Если (TextureDesc.NumSamples > 1)
201       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DMSARRAY
202       Записывает в SRVDesc.Texture2DMSArray.FirstArraySlice значение Info.ArrayRange.First
203       Записывает в SRVDesc.Texture2DMSArray.ArraySize значение Info.ArrayRange.Num
205     Иначе
207       Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2DARRAY
208       Записывает в SRVDesc.Texture2DArray.FirstArraySlice значение Info.ArrayRange.First
209       Записывает в SRVDesc.Texture2DArray.ArraySize значение Info.ArrayRange.Num
210       Записывает в SRVDesc.Texture2DArray.MostDetailedMip значение Info.MipRange.First
211       Записывает в SRVDesc.Texture2DArray.MipLevels значение Info.MipRange.Num
212       Записывает в SRVDesc.Texture2DArray.PlaneSlice значение PlaneSlice
214     Выходит из ближайшего цикла или switch — break;
216   Ветка FRHIViewDesc::EDimension::Texture3D
217     Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE3D
218     Записывает в SRVDesc.Texture3D.MostDetailedMip значение Info.MipRange.First
219     Записывает в SRVDesc.Texture3D.MipLevels значение Info.MipRange.Num
220     Выходит из ближайшего цикла или switch — break;
222   Ветка FRHIViewDesc::EDimension::TextureCube
223     Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURECUBE
224     Записывает в SRVDesc.TextureCube.MostDetailedMip значение Info.MipRange.First
225     Записывает в SRVDesc.TextureCube.MipLevels значение Info.MipRange.Num
226     Выходит из ближайшего цикла или switch — break;
228   Ветка FRHIViewDesc::EDimension::TextureCubeArray
229     Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURECUBEARRAY
230     Записывает в SRVDesc.TextureCubeArray.MostDetailedMip значение Info.MipRange.First
231     Записывает в SRVDesc.TextureCubeArray.MipLevels значение Info.MipRange.Num
232     Записывает в SRVDesc.TextureCubeArray.First2DArrayFace значение Info.ArrayRange.First * 6
233     Записывает в SRVDesc.TextureCubeArray.NumCubes значение Info.ArrayRange.Num
234     Выходит из ближайшего цикла или switch — break;
236   Ветка default
237     Вызывает checkNoEntry()
238     Выходит из ближайшего цикла или switch — break;
241 Объявляет — FD3D12ShaderResourceView::EFlags Flags = FD3D12ShaderResourceView::EFlags::None;
242 Если (Texture->SkipsFastClearFinalize())
244   Обновляет Flags операцией |= с FD3D12ShaderResourceView::EFlags::SkipFastClearFinalize
247 Возвращает Flags
```

<a id="sym-1268894"></a>

## FD3D12ShaderResourceView_RHI::CreateView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 250 · function

```
void FD3D12ShaderResourceView_RHI::CreateView()
```

AST · строки 250–270

```
252 Если (IsBuffer())
254   Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(GetBuffer());
256   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
257   Объявляет — const EFlags CreateFlags = TranslateDesc(SRVDesc, Buffer, ViewDesc.Buffer.SRV.GetViewInfo(Buffer));
259   Вызывает FD3D12ShaderResourceView::CreateView(Buffer, SRVDesc, CreateFlags)
261 Иначе
263   Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(GetTexture());
265   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
266   Объявляет — const EFlags CreateFlags = TranslateDesc(SRVDesc, Texture, ViewDesc.Texture.SRV.GetViewInfo(Texture));
268   Вызывает FD3D12ShaderResourceView::CreateView(Texture, SRVDesc, CreateFlags)
```

<a id="sym-1268895"></a>

## FD3D12ShaderResourceView_RHI::UpdateView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 272 · function

```
void FD3D12ShaderResourceView_RHI::UpdateView(FD3D12ContextArray const & Contexts)
```

AST · строки 272–292

```
274 Если (IsBuffer())
276   Объявляет — FD3D12Buffer* Buffer = FD3D12DynamicRHI::ResourceCast(GetBuffer());
278   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
279   Объявляет — const EFlags CreateFlags = TranslateDesc(SRVDesc, Buffer, ViewDesc.Buffer.SRV.GetViewInfo(Buffer));
281   Вызывает FD3D12ShaderResourceView::UpdateView(Contexts, Buffer, SRVDesc, CreateFlags)
283 Иначе
285   Объявляет — FD3D12Texture* Texture = FD3D12DynamicRHI::ResourceCast(GetTexture());
287   Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
288   Объявляет — const EFlags CreateFlags = TranslateDesc(SRVDesc, Texture, ViewDesc.Texture.SRV.GetViewInfo(Texture));
290   Вызывает FD3D12ShaderResourceView::UpdateView(Contexts, Texture, SRVDesc, CreateFlags)
```

<a id="sym-1268896"></a>

## GetRayTracingSceneFromViewDesc

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 294 · function

```
FD3D12RayTracingScene * GetRayTracingSceneFromViewDesc(const FRHIViewDesc & InViewDesc)
```

AST · строки 294–304

```
296 Ветка препроцессора — #if RHI_RAYTRACING
297   Если (InViewDesc.Buffer.SRV.BufferType == FRHIViewDesc::EBufferType::AccelerationStructure)
299     Возвращает FD3D12DynamicRHI::ResourceCast(InViewDesc.Buffer.SRV.RayTracingScene)
303 Возвращает nullptr
```

<a id="sym-1268897"></a>

## FD3D12ShaderResourceView_RHI::FD3D12ShaderResourceView_RHI

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 306 · function

```
FD3D12ShaderResourceView_RHI::FD3D12ShaderResourceView_RHI(FD3D12Device * InDevice,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc,FD3D12ShaderResourceView_RHI * FirstLinkedObject)
```

AST · строки 306–310

```
307 Инициализирует — : FRHIShaderResourceView(InResource, InViewDesc) , FD3D12ShaderResourceView(InDevice, FirstLinkedObject, RHIDescriptorTypeFromViewDesc(InViewDesc), GetRayTracingSceneFromViewDesc(InViewDesc))
309 Пустое тело функции.
```

<a id="sym-1268898"></a>

## FD3D12DynamicRHI::RHICreateShaderResourceView

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 318 · function

```
FShaderResourceViewRHIRef FD3D12DynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 318–335

```
320 Объявляет — FRHIGPUMask RelevantGPUs = ViewDesc.IsBuffer() ? FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource))->GetLinkedObjectsGPUMask() : FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource))->GetLinkedObjectsGPUMask();
324 Объявляет — FD3D12ShaderResourceView_RHI* View = GetAdapter().CreateLinkedObject<FD3D12ShaderResourceView_RHI>(RelevantGPUs, [&](FD3D12Device* Device, FD3D12ShaderResourceView_RHI* FirstLinkedObject) { FRHIViewableResource* TargetResource = ViewDesc.IsBuffer() ? static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource), Device->GetGPUIndex())) : static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource), Device->GetGPUIndex())); return new FD3D12ShaderResourceView_RHI(Device, TargetResource, ViewDesc, FirstLinkedObject); });
333 Вызывает View->CreateViews(RHICmdList)
334 Возвращает View
```

<a id="sym-1268899"></a>

## FD3D12DynamicRHI::RHICreateShaderResourceView::__anond519d8dc0102

Source/Runtime/D3D12RHI/Private/D3D12SRV.cpp, строка 325 · function

```
FD3D12DynamicRHI::RHICreateShaderResourceView::__anond519d8dc0102(FD3D12Device* Device, FD3D12ShaderResourceView_RHI* FirstLinkedObject)
```

Лямбда AST · строки 325–331

```
324 Захват лямбды — [&]
326 Объявляет — FRHIViewableResource* TargetResource = ViewDesc.IsBuffer() ? static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHIBuffer* >(Resource), Device->GetGPUIndex())) : static_cast<FRHIViewableResource*>(FD3D12DynamicRHI::ResourceCast(static_cast<FRHITexture*>(Resource), Device->GetGPUIndex()));
330 Возвращает new FD3D12ShaderResourceView_RHI(Device, TargetResource, ViewDesc, FirstLinkedObject)
```

<a id="sym-1268900"></a>

## FD3D12VertexDeclaration::FD3D12VertexDeclaration

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 37 · function

```
FD3D12VertexDeclaration::FD3D12VertexDeclaration(const FD3D12VertexElements & InElements,const uint16 * InStrides,const uint32 InHash,const uint32 InHashNoStrides)
```

AST · строки 37–43

```
38 Инициализирует — : VertexElements(InElements) , Hash(InHash) , HashNoStrides(InHashNoStrides)
42 Вызывает FMemory::Memcpy(StreamStrides.GetData(), InStrides, StreamStrides.Num() * sizeof(StreamStrides[0]))
```

<a id="sym-1268901"></a>

## FD3D12VertexDeclaration::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 45 · prototype

```
bool FD3D12VertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269687)

<a id="sym-1268902"></a>

## FD3D12VertexDeclaration::GetPrecachePSOHash

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 46 · function

```
uint32 FD3D12VertexDeclaration::GetPrecachePSOHash() const
```

AST · строки 46–46

```
46 Возвращает HashNoStrides
```

<a id="sym-1268903"></a>

## ShaderBytecodeHash::operator ==

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 57 · function

```
bool ShaderBytecodeHash::operator ==(const ShaderBytecodeHash & b) const
```

AST · строки 57–60

```
59 Возвращает (Hash[0] == b.Hash[0] && Hash[1] == b.Hash[1])
```

<a id="sym-1268904"></a>

## ShaderBytecodeHash::operator !=

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 62 · function

```
bool ShaderBytecodeHash::operator !=(const ShaderBytecodeHash & b) const
```

AST · строки 62–65

```
64 Возвращает (Hash[0] != b.Hash[0] || Hash[1] != b.Hash[1])
```

<a id="sym-1268905"></a>

## FD3D12ShaderData::GetShaderBytecode

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 86 · function

```
D3D12_SHADER_BYTECODE FD3D12ShaderData::GetShaderBytecode() const
```

AST · строки 86–89

```
88 Возвращает CD3DX12_SHADER_BYTECODE(Code.GetData(), Code.Num())
```

<a id="sym-1268906"></a>

## FD3D12ShaderData::GetBytecodeHash

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 91 · function

```
ShaderBytecodeHash FD3D12ShaderData::GetBytecodeHash() const
```

AST · строки 91–105

```
93 Объявляет — ShaderBytecodeHash Hash;
94 Если (Code.Num() == 0)
96   Записывает в Hash.Hash[0] значение Hash.Hash[1] = 0
98 Иначе
101   Объявляет — const uint8* pData = Code.GetData() + 4;
102   Записывает в Hash значение *reinterpret_cast<const ShaderBytecodeHash*>(pData)
104 Возвращает Hash
```

<a id="sym-1268907"></a>

## FD3D12ShaderData::GetFeatures

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 108 · function

```
EShaderCodeFeatures FD3D12ShaderData::GetFeatures() const
```

AST · строки 108–108

```
108 Возвращает Features
```

<a id="sym-1268908"></a>

## FD3D12ShaderData::GetFeatures

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 110 · function

```
EShaderCodeFeatures FD3D12ShaderData::GetFeatures() const
```

AST · строки 110–110

```
110 Возвращает EShaderCodeFeatures::None
```

<a id="sym-1268909"></a>

## FD3D12ShaderData::UsesDiagnosticBuffer

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 113 · function

```
bool FD3D12ShaderData::UsesDiagnosticBuffer() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceCounts.UsageFlags, EShaderResourceUsageFlags::DiagnosticBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает EnumHasAnyFlags(ResourceCounts.UsageFlags, EShaderResourceUsageFlags::DiagnosticBuffer)
```

<a id="sym-1268910"></a>

## FD3D12ShaderData::UsesGlobalUniformBuffer

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 114 · function

```
bool FD3D12ShaderData::UsesGlobalUniformBuffer() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceCounts.UsageFlags, EShaderResourceUsageFlags::GlobalUniformBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает EnumHasAnyFlags(ResourceCounts.UsageFlags, EShaderResourceUsageFlags::GlobalUniformBuffer)
```

<a id="sym-1268911"></a>

## FD3D12ShaderData::UsesBindlessResources

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 116 · function

```
bool FD3D12ShaderData::UsesBindlessResources() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает EnumHasAnyFlags(ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessResources)
```

<a id="sym-1268912"></a>

## FD3D12ShaderData::UsesBindlessSamplers

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 117 · function

```
bool FD3D12ShaderData::UsesBindlessSamplers() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает EnumHasAnyFlags(ResourceCounts.UsageFlags, EShaderResourceUsageFlags::BindlessSamplers)
```

<a id="sym-1268913"></a>

## FD3D12ShaderData::UsesRootConstants

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 119 · function

```
bool FD3D12ShaderData::UsesRootConstants() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceCounts.UsageFlags, EShaderResourceUsageFlags::RootConstants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает EnumHasAnyFlags(ResourceCounts.UsageFlags, EShaderResourceUsageFlags::RootConstants)
```

<a id="sym-1268914"></a>

## FD3D12ShaderData::InitCommon

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 121 · prototype

```
bool FD3D12ShaderData::InitCommon(TArrayView<const uint8> InCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1268915"></a>

## FD3D12WorkGraphShader::FD3D12WorkGraphShader

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 170 · function

```
FD3D12WorkGraphShader::FD3D12WorkGraphShader(EShaderFrequency InFrequency)
```

AST · строки 170–170

```
170 Инициализирует — : FRHIWorkGraphShader(InFrequency)
170 Пустое тело функции.
```

<a id="sym-1268916"></a>

## FD3D12RayTracingShader::FD3D12RayTracingShader

Source/Runtime/D3D12RHI/Private/D3D12Shader.h, строка 182 · function

```
FD3D12RayTracingShader::FD3D12RayTracingShader(EShaderFrequency InFrequency)
```

AST · строки 182–182

```
182 Инициализирует — : FRHIRayTracingShader(InFrequency)
182 Пустое тело функции.
```

<a id="sym-1268917"></a>

## CanReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 13 · function

```
bool CanReadEntryPoint(const TShaderType & InShader)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 13–13

```
13 Возвращает false
```

<a id="sym-1268918"></a>

## ReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 15 · function

```
void ReadEntryPoint(FBufferReader & InReader,TShaderType & OutShader)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1268919"></a>

## CanReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 18 · function

```
bool CanReadEntryPoint(const FD3D12WorkGraphShader & InShader)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1268920"></a>

## ReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 19 · function

```
void ReadEntryPoint(FBufferReader & InReader,FD3D12WorkGraphShader & OutShader)
```

AST · строки 19–19

```
19 Операция — InReader << OutShader.EntryPoint
```

<a id="sym-1268921"></a>

## CanReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 23 · function

```
bool CanReadEntryPoint(const FD3D12PixelShader & InShader)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1268922"></a>

## ReadEntryPoint

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 24 · function

```
void ReadEntryPoint(FBufferReader & InReader,FD3D12PixelShader & OutShader)
```

AST · строки 24–24

```
24 Операция — InReader << OutShader.EntryPoint
```

<a id="sym-1268923"></a>

## ReadShaderOptionalData

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 28 · function

```
bool ReadShaderOptionalData(FShaderCodeReader & InShaderCode,TShaderType & OutShader)
```

AST · строки 28–105

```
30 Объявляет — const FShaderCodePackedResourceCounts* PackedResourceCounts = InShaderCode.FindOptionalData<FShaderCodePackedResourceCounts>();
31 Если (!PackedResourceCounts)
33   Возвращает false
35 Записывает в OutShader.ResourceCounts значение *PackedResourceCounts
37 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
38   Записывает в OutShader.Debug.ShaderName значение InShaderCode.FindOptionalData(FShaderCodeName::Key)
40   Объявляет — int32 UniformBufferTableSize = 0;
41   Объявляет — const uint8* UniformBufferData = InShaderCode.FindOptionalDataAndSize(FShaderCodeUniformBuffers::Key, UniformBufferTableSize);
42   Если (UniformBufferData && UniformBufferTableSize > 0)
44     Объявляет — FBufferReader UBReader((void*)UniformBufferData, UniformBufferTableSize, false);
45     Объявляет — TArray<FString> Names;
46     Операция — UBReader << Names
47     Вызывает check(OutShader.Debug.UniformBufferNames.Num() == 0)
48     Цикл — for (int32 Index = 0; Index < Names.Num(); ++Index)
50       Вызывает OutShader.Debug.UniformBufferNames.Add(FName(*Names[Index]))
55 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
56   Объявляет — int32 VendorExtensionTableSize = 0;
57   Объявляет — auto* VendorExtensionData = InShaderCode.FindOptionalDataAndSize(FShaderCodeVendorExtension::Key, VendorExtensionTableSize);
58   Если (VendorExtensionData && VendorExtensionTableSize > 0)
60     Объявляет — FBufferReader Ar((void*)VendorExtensionData, VendorExtensionTableSize, false);
61     Операция — Ar << OutShader.VendorExtensions
64     Перебор — for (FShaderCodeVendorExtension& Extension : OutShader.VendorExtensions)
66       Если (Extension.VendorId == EGpuVendorId::Nvidia && Extension.Parameter.Type == EShaderParameterType::UAV)
68         Записывает в Extension.bIsOptional значение true
74 Ветка препроцессора — #if D3D12RHI_NEEDS_SHADER_FEATURE_CHECKS
75   Если (const FShaderCodeFeatures* CodeFeatures = InShaderCode.FindOptionalData<FShaderCodeFeatures>())
77     Записывает в OutShader.Features значение CodeFeatures->CodeFeatures
81 Объявляет — int32 ShaderBindingLayoutSize = 0;
82 Объявляет — auto* ShaderBindingLayoutData = InShaderCode.FindOptionalDataAndSize(FShaderCodeShaderResourceTableDataDesc::Key, ShaderBindingLayoutSize);
83 Если (ShaderBindingLayoutData && ShaderBindingLayoutSize > 0)
85   Вызывает check(ShaderBindingLayoutSize == sizeof(OutShader.ShaderBindingLayoutHash))
86   Объявляет — FBufferReader Ar((void*)ShaderBindingLayoutData, ShaderBindingLayoutSize, false);
87   Операция — Ar << OutShader.ShaderBindingLayoutHash
90 Если (CanReadEntryPoint(OutShader))
92   Объявляет — int32 NameSize = 0;
93   Объявляет — uint8 const* NameData = InShaderCode.FindOptionalDataAndSize(EShaderOptionalDataKey::EntryPoint, NameSize);
94   Если (NameData && NameSize > 0)
96     Объявляет — FBufferReader Reader((void*)NameData, NameSize, false);
97     Вызывает ReadEntryPoint(Reader, OutShader)
101 Вызывает UE::RHICore::SetupShaderCodeValidationData(&OutShader, InShaderCode)
102 Вызывает UE::RHICore::SetupShaderDiagnosticData(&OutShader, InShaderCode)
104 Возвращает true
```

<a id="sym-1268924"></a>

## ValidateShaderIsUsable

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 107 · function

```
bool ValidateShaderIsUsable(FD3D12ShaderData * InShader,EShaderFrequency InFrequency)
```

AST · строки 107–165

```
109 Ветка препроцессора — #if D3D12RHI_NEEDS_SHADER_FEATURE_CHECKS
110   Если ((InFrequency == SF_Mesh || InFrequency == SF_Amplification) && !GRHISupportsMeshShadersTier0)
112     Вызывает UE_LOGF(LogD3D12RHI, Log, "Trying to create Mesh or Amplication shader but RHI doesn't support MeshShaders")
113     Возвращает false
118   Если (EnumHasAnyFlags(InShader->Features, EShaderCodeFeatures::WaveOps) && !GRHISupportsWaveOperations && !IsRayTracingShaderFrequency(InFrequency))
120     Вызывает UE_LOGF(LogD3D12RHI, Log, "Trying to create shader with WaveOps but RHI doesn't support WaveOperations")
121     Возвращает false
124   Если (EnumHasAnyFlags(InShader->Features, EShaderCodeFeatures::BindlessResources | EShaderCodeFeatures::BindlessSamplers))
126     Если (!GRHIGlobals.bSupportsBindless)
128       Вызывает UE_LOGF(LogD3D12RHI, Log, "Trying to create shader with bindless resources or samplers but RHI doesn't support Bindless")
129       Возвращает false
133   Если (InFrequency == SF_Pixel && EnumHasAnyFlags(InShader->Features, EShaderCodeFeatures::StencilRef) && !GRHISupportsStencilRefFromPixelShader)
135     Вызывает UE_LOGF(LogD3D12RHI, Log, "Trying to create pixel shader with stencil ref but RHI doesn't support StencilRefFromPixelShader")
136     Возвращает false
139   Если (EnumHasAnyFlags(InShader->Features, EShaderCodeFeatures::BarycentricsSemantic) && !GRHIGlobals.SupportsBarycentricsSemantic)
141     Вызывает UE_LOGF(LogD3D12RHI, Log, "Trying to create shader with BarycentricsSemantic but RHI doesn't support BarycentricsSemantic")
142     Возвращает false
146 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
148   Объявляет — const EGpuVendorId CurrentVendorId = GetRHIDeviceVendorId();
150   Перебор — for (const FShaderCodeVendorExtension& Extension : InShader->VendorExtensions)
152     Если (Extension.VendorId != CurrentVendorId)
154       Если (Extension.bIsOptional)
156         Переходит к следующей итерации — continue;
159       Возвращает false
164 Возвращает true
```

<a id="sym-1268925"></a>

## InitShaderCommon

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 168 · function

```
bool InitShaderCommon(FShaderCodeReader & ShaderCode,int32 Offset,TShaderType * InShader)
```

AST · строки 168–185

```
170 Если (!ReadShaderOptionalData(ShaderCode, *InShader))
172   Возвращает false
175 Если (!ValidateShaderIsUsable(InShader, InShader->GetFrequency()))
177   Возвращает false
181 Записывает в InShader->Code значение ShaderCode.GetOffsetShaderCode(Offset)
182 Вызывает InShader->SetShaderBundleUsage(EnumHasAnyFlags(InShader->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::ShaderBundle))
184 Возвращает true
```

<a id="sym-1268926"></a>

## InitStandardShaderWithCustomSerialization

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 188 · function

```
TShaderType * InitStandardShaderWithCustomSerialization(TShaderType * InShader,TArrayView<const uint8> InCode,const LambdaType & CustomSerializationLambda)
```

AST · строки 188–209

```
190 Объявляет — FShaderCodeReader ShaderCode(InCode);
192 Объявляет — FMemoryReaderView Ar(InCode, true);
193 Вызывает InShader->SerializeShaderResourceTable(Ar)
195 Объявляет — int32 Offset = Ar.Tell();
197 Вызывает CustomSerializationLambda(Ar, InShader, Offset)
199 Если (!InitShaderCommon(ShaderCode, Offset, InShader))
201   Вызывает InShader->AddRef()
202   Вызывает InShader->Release()
203   Возвращает nullptr
206 Вызывает UE::RHICore::InitStaticUniformBufferSlots(InShader)
208 Возвращает InShader
```

<a id="sym-1268927"></a>

## InitStandardShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 212 · function

```
TShaderType * InitStandardShader(TShaderType * InShader,TArrayView<const uint8> InCode)
```

AST · строки 212–216

```
214 Объявляет — auto CustomSerialization = [](FMemoryReaderView&, TShaderType*, int32&) {};
215 Возвращает InitStandardShaderWithCustomSerialization<TShaderType>(InShader, InCode, CustomSerialization)
```

<a id="sym-1268928"></a>

## InitStandardShader::__anondce723eb0102

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 214 · function

```
InitStandardShader::__anondce723eb0102(FMemoryReaderView&, TShaderType*, int32&)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Пустое тело функции.
```

<a id="sym-1268929"></a>

## FD3D12DynamicRHI::RHICreateVertexShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 218 · function

```
FVertexShaderRHIRef FD3D12DynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 218–221

```
220 Возвращает InitStandardShader(new FD3D12VertexShader(), CreateShaderDesc.Code)
```

<a id="sym-1268930"></a>

## FD3D12DynamicRHI::RHICreateMeshShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 223 · function

```
FMeshShaderRHIRef FD3D12DynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 223–226

```
225 Возвращает InitStandardShader(new FD3D12MeshShader(), CreateShaderDesc.Code)
```

<a id="sym-1268931"></a>

## FD3D12DynamicRHI::RHICreateAmplificationShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 228 · function

```
FAmplificationShaderRHIRef FD3D12DynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 228–231

```
230 Возвращает InitStandardShader(new FD3D12AmplificationShader(), CreateShaderDesc.Code)
```

<a id="sym-1268932"></a>

## FD3D12DynamicRHI::RHICreatePixelShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 233 · function

```
FPixelShaderRHIRef FD3D12DynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 233–236

```
235 Возвращает InitStandardShader(new FD3D12PixelShader(), CreateShaderDesc.Code)
```

<a id="sym-1268933"></a>

## FD3D12DynamicRHI::RHICreateGeometryShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 238 · function

```
FGeometryShaderRHIRef FD3D12DynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 238–241

```
240 Возвращает InitStandardShader(new FD3D12GeometryShader(), CreateShaderDesc.Code)
```

<a id="sym-1268934"></a>

## FD3D12DynamicRHI::RHICreateComputeShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 243 · function

```
FComputeShaderRHIRef FD3D12DynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 243–253

```
245 Объявляет — FD3D12ComputeShader* Shader = InitStandardShader(new FD3D12ComputeShader(), CreateShaderDesc.Code);
246 Если (Shader)
248   Записывает в Shader->RootSignature значение GetAdapter().GetRootSignature(Shader)
249   Вызывает Shader->SetNoDerivativeOps(EnumHasAnyFlags(Shader->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::NoDerivativeOps))
252 Возвращает Shader
```

<a id="sym-1268935"></a>

## FD3D12DynamicRHI::RHICreateWorkGraphShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 255 · function

```
FWorkGraphShaderRHIRef FD3D12DynamicRHI::RHICreateWorkGraphShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 255–265

```
257 Объявляет — FD3D12WorkGraphShader* Shader = InitStandardShader(new FD3D12WorkGraphShader(ShaderFrequency), CreateShaderDesc.Code);
258 Если (Shader)
260   Записывает в Shader->RootSignature значение GetAdapter().GetRootSignature(Shader)
261   Вызывает Shader->SetNoDerivativeOps(EnumHasAnyFlags(Shader->ResourceCounts.UsageFlags, EShaderResourceUsageFlags::NoDerivativeOps))
264 Возвращает Shader
```

<a id="sym-1268936"></a>

## FD3D12DynamicRHI::RHICreateRayTracingShader

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 269 · function

```
FRayTracingShaderRHIRef FD3D12DynamicRHI::RHICreateRayTracingShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

AST · строки 269–308

```
271 Вызывает checkf(GRHISupportsRayTracing && GRHISupportsRayTracingShaders, TEXT("Tried to create RayTracing shader but RHI doesn't support it!"))
273 Объявляет — auto CustomSerialization = [this, ShaderFrequency](FMemoryReaderView& Ar, FD3D12RayTracingShader* Shader, int32& Offset) { Ar << Shader->EntryPoint; Ar << Shader->AnyHitEntryPoint; Ar << Shader->IntersectionEntryPoint; Ar << Shader->RayTracingPayloadType; Ar << Shader->RayTracingPayloadSize; checkf(Shader->RayTracingPayloadType != 0, TEXT("Ray Tracing Shader must not have an empty payload type!")); checkf((FMath::CountBits(Shader->RayTracingPayloadType) == 1 && (ShaderFrequency == SF_RayHitGroup || ShaderFrequency == SF_RayMiss || ShaderFrequency == SF_RayCallable)) || (FMath::CountBits(Shader->RayTracingPayloadType) >= 1 && (ShaderFrequency == SF_RayGen)), TEXT("Ray Tracing Shader has %d bits set, which is not the expected count for shader frequency %d"), FMath::CountBits(Shader->RayTracingPayloadType), int(ShaderFrequency) ); Offset = Ar.Tell(); int32 PrecompiledKey = 0; Ar << PrecompiledKey; if (PrecompiledKey == RayTracingPrecompiledPSOKey) { Offset += sizeof(PrecompiledKey); // Skip the precompiled PSO marker if it's present Shader->bPrecompiledPSO = true; } };
298 Объявляет — FD3D12RayTracingShader* Shader = InitStandardShaderWithCustomSerialization(new FD3D12RayTracingShader(ShaderFrequency), CreateShaderDesc.Code, CustomSerialization);
301 Если (Shader && ShaderFrequency != SF_RayGen)
303   Записывает в Shader->LocalRootSignature значение GetAdapter().GetLocalRootSignature(Shader)
304   Записывает в Shader->LocalBindingDataSize значение Shader->LocalRootSignature->GetTotalRootSignatureSizeInBytes()
307 Возвращает Shader
```

<a id="sym-1268937"></a>

## FD3D12DynamicRHI::RHICreateRayTracingShader::__anondce723eb0202

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 274 · function

```
FD3D12DynamicRHI::RHICreateRayTracingShader::__anondce723eb0202(FMemoryReaderView& Ar, FD3D12RayTracingShader* Shader, int32& Offset)
```

Лямбда AST · строки 274–296

```
273 Захват лямбды — [this, ShaderFrequency]
275 Операция — Ar << Shader->EntryPoint
276 Операция — Ar << Shader->AnyHitEntryPoint
277 Операция — Ar << Shader->IntersectionEntryPoint
278 Операция — Ar << Shader->RayTracingPayloadType
279 Операция — Ar << Shader->RayTracingPayloadSize
281 Вызывает checkf(Shader->RayTracingPayloadType != 0, TEXT("Ray Tracing Shader must not have an empty payload type!"))
282 Вызывает checkf((FMath::CountBits(Shader->RayTracingPayloadType) == 1 && (ShaderFrequency == SF_RayHitGroup || ShaderFrequency == SF_RayMiss || ShaderFrequency == SF_RayCallable)) || (FMath::CountBits(Shader->RayTracingPayloadType) >= 1 && (ShaderFrequency == SF_RayGen)), TEXT("Ray Tracing Shader has %d bits set, which is not the expected count for shader frequency %d"), FMath::CountBits(Shader->RayTracingPayloadType), int(ShaderFrequency) )
287 Записывает в Offset значение Ar.Tell()
289 Объявляет — int32 PrecompiledKey = 0;
290 Операция — Ar << PrecompiledKey
291 Если (PrecompiledKey == RayTracingPrecompiledPSOKey)
293   Обновляет Offset операцией += с sizeof(PrecompiledKey)
294   Записывает в Shader->bPrecompiledPSO значение true
```

<a id="sym-1268938"></a>

## FD3D12DynamicRHI::RHICreateShaderBundle

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 312 · function

```
FShaderBundleRHIRef FD3D12DynamicRHI::RHICreateShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

AST · строки 312–316

```
314 Объявляет — FD3D12ShaderBundle* ShaderBundle = new FD3D12ShaderBundle(GetRHIDevice(0), CreateInfo);
315 Возвращает ShaderBundle
```

<a id="sym-1268939"></a>

## FD3D12CommandContext::RHISetMultipleViewports

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 318 · function

```
void FD3D12CommandContext::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

AST · строки 318–322

```
321 Вызывает StateCache.SetViewports(Count, reinterpret_cast<const D3D12_VIEWPORT*>(Data))
```

<a id="sym-1268940"></a>

## FD3D12DynamicRHI::RHICreateBoundShaderState

Source/Runtime/D3D12RHI/Private/D3D12Shaders.cpp, строка 324 · function

```
FBoundShaderStateRHIRef FD3D12DynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 324–333

```
331 Вызывает checkNoEntry()
332 Возвращает nullptr
```

<a id="sym-1268941"></a>

## TranslateAddressMode

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 20 · function

```
D3D12_TEXTURE_ADDRESS_MODE TranslateAddressMode(ESamplerAddressMode AddressMode)
```

AST · строки 20–29

```
22 Выбор ветви — switch (AddressMode)
24   Ветка AM_Clamp
24     Возвращает D3D12_TEXTURE_ADDRESS_MODE_CLAMP
25   Ветка AM_Mirror
25     Возвращает D3D12_TEXTURE_ADDRESS_MODE_MIRROR
26   Ветка AM_Border
26     Возвращает D3D12_TEXTURE_ADDRESS_MODE_BORDER
27   Ветка default
27     Возвращает D3D12_TEXTURE_ADDRESS_MODE_WRAP
28 Операция — ;
```

<a id="sym-1268942"></a>

## TranslateCullMode

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 31 · function

```
D3D12_CULL_MODE TranslateCullMode(ERasterizerCullMode CullMode)
```

AST · строки 31–39

```
33 Выбор ветви — switch (CullMode)
35   Ветка CM_CW
35     Возвращает D3D12_CULL_MODE_BACK
36   Ветка CM_CCW
36     Возвращает D3D12_CULL_MODE_FRONT
37   Ветка default
37     Возвращает D3D12_CULL_MODE_NONE
38 Операция — ;
```

<a id="sym-1268943"></a>

## ReverseTranslateCullMode

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 41 · function

```
ERasterizerCullMode ReverseTranslateCullMode(D3D12_CULL_MODE CullMode)
```

AST · строки 41–49

```
43 Выбор ветви — switch (CullMode)
45   Ветка D3D12_CULL_MODE_BACK
45     Возвращает CM_CW
46   Ветка D3D12_CULL_MODE_FRONT
46     Возвращает CM_CCW
47   Ветка default
47     Возвращает CM_None
```

<a id="sym-1268944"></a>

## TranslateFillMode

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 51 · function

```
D3D12_FILL_MODE TranslateFillMode(ERasterizerFillMode FillMode)
```

AST · строки 51–58

```
53 Выбор ветви — switch (FillMode)
55   Ветка FM_Wireframe
55     Возвращает D3D12_FILL_MODE_WIREFRAME
56   Ветка default
56     Возвращает D3D12_FILL_MODE_SOLID
57 Операция — ;
```

<a id="sym-1268945"></a>

## ReverseTranslateFillMode

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 60 · function

```
ERasterizerFillMode ReverseTranslateFillMode(D3D12_FILL_MODE FillMode)
```

AST · строки 60–67

```
62 Выбор ветви — switch (FillMode)
64   Ветка D3D12_FILL_MODE_WIREFRAME
64     Возвращает FM_Wireframe
65   Ветка default
65     Возвращает FM_Solid
```

<a id="sym-1268946"></a>

## TranslateCompareFunction

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 69 · function

```
D3D12_COMPARISON_FUNC TranslateCompareFunction(ECompareFunction CompareFunction)
```

AST · строки 69–82

```
71 Выбор ветви — switch (CompareFunction)
73   Ветка CF_Less
73     Возвращает D3D12_COMPARISON_FUNC_LESS
74   Ветка CF_LessEqual
74     Возвращает D3D12_COMPARISON_FUNC_LESS_EQUAL
75   Ветка CF_Greater
75     Возвращает D3D12_COMPARISON_FUNC_GREATER
76   Ветка CF_GreaterEqual
76     Возвращает D3D12_COMPARISON_FUNC_GREATER_EQUAL
77   Ветка CF_Equal
77     Возвращает D3D12_COMPARISON_FUNC_EQUAL
78   Ветка CF_NotEqual
78     Возвращает D3D12_COMPARISON_FUNC_NOT_EQUAL
79   Ветка CF_Never
79     Возвращает D3D12_COMPARISON_FUNC_NEVER
80   Ветка default
80     Возвращает D3D12_COMPARISON_FUNC_ALWAYS
81 Операция — ;
```

<a id="sym-1268947"></a>

## ReverseTranslateCompareFunction

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 84 · function

```
ECompareFunction ReverseTranslateCompareFunction(D3D12_COMPARISON_FUNC CompareFunction)
```

AST · строки 84–97

```
86 Выбор ветви — switch (CompareFunction)
88   Ветка D3D12_COMPARISON_FUNC_LESS
88     Возвращает CF_Less
89   Ветка D3D12_COMPARISON_FUNC_LESS_EQUAL
89     Возвращает CF_LessEqual
90   Ветка D3D12_COMPARISON_FUNC_GREATER
90     Возвращает CF_Greater
91   Ветка D3D12_COMPARISON_FUNC_GREATER_EQUAL
91     Возвращает CF_GreaterEqual
92   Ветка D3D12_COMPARISON_FUNC_EQUAL
92     Возвращает CF_Equal
93   Ветка D3D12_COMPARISON_FUNC_NOT_EQUAL
93     Возвращает CF_NotEqual
94   Ветка D3D12_COMPARISON_FUNC_NEVER
94     Возвращает CF_Never
95   Ветка default
95     Возвращает CF_Always
```

<a id="sym-1268948"></a>

## TranslateSamplerCompareFunction

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 99 · function

```
D3D12_COMPARISON_FUNC TranslateSamplerCompareFunction(ESamplerCompareFunction SamplerComparisonFunction)
```

AST · строки 99–107

```
101 Выбор ветви — switch (SamplerComparisonFunction)
103   Ветка SCF_Less
103     Возвращает D3D12_COMPARISON_FUNC_LESS
104   Ветка SCF_Never
105   Ветка default
105     Возвращает D3D12_COMPARISON_FUNC_NEVER
106 Операция — ;
```

<a id="sym-1268949"></a>

## TranslateStencilOp

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 109 · function

```
D3D12_STENCIL_OP TranslateStencilOp(EStencilOp StencilOp)
```

AST · строки 109–122

```
111 Выбор ветви — switch (StencilOp)
113   Ветка SO_Zero
113     Возвращает D3D12_STENCIL_OP_ZERO
114   Ветка SO_Replace
114     Возвращает D3D12_STENCIL_OP_REPLACE
115   Ветка SO_SaturatedIncrement
115     Возвращает D3D12_STENCIL_OP_INCR_SAT
116   Ветка SO_SaturatedDecrement
116     Возвращает D3D12_STENCIL_OP_DECR_SAT
117   Ветка SO_Invert
117     Возвращает D3D12_STENCIL_OP_INVERT
118   Ветка SO_Increment
118     Возвращает D3D12_STENCIL_OP_INCR
119   Ветка SO_Decrement
119     Возвращает D3D12_STENCIL_OP_DECR
120   Ветка default
120     Возвращает D3D12_STENCIL_OP_KEEP
121 Операция — ;
```

<a id="sym-1268950"></a>

## ReverseTranslateStencilOp

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 124 · function

```
EStencilOp ReverseTranslateStencilOp(D3D12_STENCIL_OP StencilOp)
```

AST · строки 124–137

```
126 Выбор ветви — switch (StencilOp)
128   Ветка D3D12_STENCIL_OP_ZERO
128     Возвращает SO_Zero
129   Ветка D3D12_STENCIL_OP_REPLACE
129     Возвращает SO_Replace
130   Ветка D3D12_STENCIL_OP_INCR_SAT
130     Возвращает SO_SaturatedIncrement
131   Ветка D3D12_STENCIL_OP_DECR_SAT
131     Возвращает SO_SaturatedDecrement
132   Ветка D3D12_STENCIL_OP_INVERT
132     Возвращает SO_Invert
133   Ветка D3D12_STENCIL_OP_INCR
133     Возвращает SO_Increment
134   Ветка D3D12_STENCIL_OP_DECR
134     Возвращает SO_Decrement
135   Ветка default
135     Возвращает SO_Keep
136 Операция — ;
```

<a id="sym-1268951"></a>

## TranslateBlendOp

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 139 · function

```
D3D12_BLEND_OP TranslateBlendOp(EBlendOperation BlendOp)
```

AST · строки 139–149

```
141 Выбор ветви — switch (BlendOp)
143   Ветка BO_Subtract
143     Возвращает D3D12_BLEND_OP_SUBTRACT
144   Ветка BO_Min
144     Возвращает D3D12_BLEND_OP_MIN
145   Ветка BO_Max
145     Возвращает D3D12_BLEND_OP_MAX
146   Ветка BO_ReverseSubtract
146     Возвращает D3D12_BLEND_OP_REV_SUBTRACT
147   Ветка default
147     Возвращает D3D12_BLEND_OP_ADD
148 Операция — ;
```

<a id="sym-1268952"></a>

## ReverseTranslateBlendOp

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 151 · function

```
EBlendOperation ReverseTranslateBlendOp(D3D12_BLEND_OP BlendOp)
```

AST · строки 151–161

```
153 Выбор ветви — switch (BlendOp)
155   Ветка D3D12_BLEND_OP_SUBTRACT
155     Возвращает BO_Subtract
156   Ветка D3D12_BLEND_OP_MIN
156     Возвращает BO_Min
157   Ветка D3D12_BLEND_OP_MAX
157     Возвращает BO_Max
158   Ветка D3D12_BLEND_OP_REV_SUBTRACT
158     Возвращает BO_ReverseSubtract
159   Ветка default
159     Возвращает BO_Add
160 Операция — ;
```

<a id="sym-1268953"></a>

## TranslateBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 163 · function

```
D3D12_BLEND TranslateBlendFactor(EBlendFactor BlendFactor)
```

AST · строки 163–184

```
165 Выбор ветви — switch (BlendFactor)
167   Ветка BF_One
167     Возвращает D3D12_BLEND_ONE
168   Ветка BF_SourceColor
168     Возвращает D3D12_BLEND_SRC_COLOR
169   Ветка BF_InverseSourceColor
169     Возвращает D3D12_BLEND_INV_SRC_COLOR
170   Ветка BF_SourceAlpha
170     Возвращает D3D12_BLEND_SRC_ALPHA
171   Ветка BF_InverseSourceAlpha
171     Возвращает D3D12_BLEND_INV_SRC_ALPHA
172   Ветка BF_DestAlpha
172     Возвращает D3D12_BLEND_DEST_ALPHA
173   Ветка BF_InverseDestAlpha
173     Возвращает D3D12_BLEND_INV_DEST_ALPHA
174   Ветка BF_DestColor
174     Возвращает D3D12_BLEND_DEST_COLOR
175   Ветка BF_InverseDestColor
175     Возвращает D3D12_BLEND_INV_DEST_COLOR
176   Ветка BF_ConstantBlendFactor
176     Возвращает D3D12_BLEND_BLEND_FACTOR
177   Ветка BF_InverseConstantBlendFactor
177     Возвращает D3D12_BLEND_INV_BLEND_FACTOR
178   Ветка BF_Source1Color
178     Возвращает D3D12_BLEND_SRC1_COLOR
179   Ветка BF_InverseSource1Color
179     Возвращает D3D12_BLEND_INV_SRC1_COLOR
180   Ветка BF_Source1Alpha
180     Возвращает D3D12_BLEND_SRC1_ALPHA
181   Ветка BF_InverseSource1Alpha
181     Возвращает D3D12_BLEND_INV_SRC1_ALPHA
182   Ветка default
182     Возвращает D3D12_BLEND_ZERO
183 Операция — ;
```

<a id="sym-1268954"></a>

## ReverseTranslateBlendFactor

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 186 · function

```
EBlendFactor ReverseTranslateBlendFactor(D3D12_BLEND BlendFactor)
```

AST · строки 186–207

```
188 Выбор ветви — switch (BlendFactor)
190   Ветка D3D12_BLEND_ONE
190     Возвращает BF_One
191   Ветка D3D12_BLEND_SRC_COLOR
191     Возвращает BF_SourceColor
192   Ветка D3D12_BLEND_INV_SRC_COLOR
192     Возвращает BF_InverseSourceColor
193   Ветка D3D12_BLEND_SRC_ALPHA
193     Возвращает BF_SourceAlpha
194   Ветка D3D12_BLEND_INV_SRC_ALPHA
194     Возвращает BF_InverseSourceAlpha
195   Ветка D3D12_BLEND_DEST_ALPHA
195     Возвращает BF_DestAlpha
196   Ветка D3D12_BLEND_INV_DEST_ALPHA
196     Возвращает BF_InverseDestAlpha
197   Ветка D3D12_BLEND_DEST_COLOR
197     Возвращает BF_DestColor
198   Ветка D3D12_BLEND_INV_DEST_COLOR
198     Возвращает BF_InverseDestColor
199   Ветка D3D12_BLEND_BLEND_FACTOR
199     Возвращает BF_ConstantBlendFactor
200   Ветка D3D12_BLEND_INV_BLEND_FACTOR
200     Возвращает BF_InverseConstantBlendFactor
201   Ветка D3D12_BLEND_SRC1_COLOR
201     Возвращает BF_Source1Color
202   Ветка D3D12_BLEND_INV_SRC1_COLOR
202     Возвращает BF_InverseSource1Color
203   Ветка D3D12_BLEND_SRC1_ALPHA
203     Возвращает BF_Source1Alpha
204   Ветка D3D12_BLEND_INV_SRC1_ALPHA
204     Возвращает BF_InverseSource1Alpha
205   Ветка default
205     Возвращает BF_Zero
206 Операция — ;
```

<a id="sym-1268955"></a>

## operator ==

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 209 · function

```
bool operator ==(const D3D12_SAMPLER_DESC & lhs,const D3D12_SAMPLER_DESC & rhs)
```

AST · строки 209–212

```
211 Возвращает 0 == memcmp(&lhs, &rhs, sizeof(lhs))
```

<a id="sym-1268956"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 214 · function

```
uint32 GetTypeHash(const D3D12_SAMPLER_DESC & Desc)
```

AST · строки 214–217

```
216 Возвращает Desc.Filter
```

<a id="sym-1268957"></a>

## FD3D12DynamicRHI::RHICreateSamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 219 · function

```
FSamplerStateRHIRef FD3D12DynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 219–227

```
221 Объявляет — FD3D12Adapter* Adapter = &GetAdapter();
223 Возвращает Adapter->CreateLinkedObject<FD3D12SamplerState>(FRHIGPUMask::All(), [&](FD3D12Device* Device, FD3D12SamplerState* FirstLinkedObject) { return Device->CreateSampler(Initializer, FirstLinkedObject); })
```

<a id="sym-1268958"></a>

## FD3D12DynamicRHI::RHICreateSamplerState::__anond5bb55a20102

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 224 · function

```
FD3D12DynamicRHI::RHICreateSamplerState::__anond5bb55a20102(FD3D12Device* Device, FD3D12SamplerState* FirstLinkedObject)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&]
225 Возвращает Device->CreateSampler(Initializer, FirstLinkedObject)
```

<a id="sym-1268959"></a>

## LogSamplerStateWarning

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 229 · function

```
void LogSamplerStateWarning(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 229–244

```
231 Вызывает UE_LOGF(LogD3D12RHI, Warning, "New SamplerState would exceed cache limit: FSamplerStateInitializerRHI(Filter: %d, AddressU: %d, AddressV: %d, AddressW: %d, MipBias: %f, MinMipLevel: %f, MaxMipLevel: %f, MaxAnisotropy: %d, BorderColor: %d, SamplerComparisonFunction: %d)." "An unreferenced SamplerState will be replaced. Try reducing r.ViewTextureMipBias.Quantization and reloading your project to reduce the number of unique samplers when Dynamic Resoluton is active.", Initializer.Filter.GetIntValue(), Initializer.AddressU.GetIntValue(), Initializer.AddressV.GetIntValue(), Initializer.AddressW.GetIntValue(), Initializer.MipBias, Initializer.MinMipLevel, Initializer.MaxMipLevel, Initializer.MaxAnisotropy, Initializer.BorderColor, Initializer.SamplerComparisonFunction.GetIntValue() )
```

<a id="sym-1268960"></a>

## FD3D12Device::CreateSampler

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 246 · function

```
FD3D12SamplerState * FD3D12Device::CreateSampler(const FSamplerStateInitializerRHI & Initializer,FD3D12SamplerState * FirstLinkedObject)
```

AST · строки 246–345

```
248 Объявляет — D3D12_SAMPLER_DESC SamplerDesc;
249 Вызывает FMemory::Memzero(&SamplerDesc, sizeof(D3D12_SAMPLER_DESC))
251 Записывает в SamplerDesc.AddressU значение TranslateAddressMode(Initializer.AddressU)
252 Записывает в SamplerDesc.AddressV значение TranslateAddressMode(Initializer.AddressV)
253 Записывает в SamplerDesc.AddressW значение TranslateAddressMode(Initializer.AddressW)
254 Записывает в SamplerDesc.MipLODBias значение Initializer.MipBias
255 Записывает в SamplerDesc.MaxAnisotropy значение ComputeAnisotropyRT(Initializer.MaxAnisotropy)
256 Записывает в SamplerDesc.MinLOD значение Initializer.MinMipLevel
257 Записывает в SamplerDesc.MaxLOD значение Initializer.MaxMipLevel
260 Объявляет — const bool bComparisonEnabled = Initializer.SamplerComparisonFunction != SCF_Never;
261 Выбор ветви — switch (Initializer.Filter)
263   Ветка SF_AnisotropicLinear
264   Ветка SF_AnisotropicPoint
265     Если (SamplerDesc.MaxAnisotropy == 1)
267       Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR : D3D12_FILTER_MIN_MAG_MIP_LINEAR
269     Иначе
272       Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D12_FILTER_COMPARISON_ANISOTROPIC : D3D12_FILTER_ANISOTROPIC
275     Выходит из ближайшего цикла или switch — break;
276   Ветка SF_Trilinear
277     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR : D3D12_FILTER_MIN_MAG_MIP_LINEAR
278     Выходит из ближайшего цикла или switch — break;
279   Ветка SF_Bilinear
280     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D12_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT : D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT
281     Выходит из ближайшего цикла или switch — break;
282   Ветка SF_Point
283     Записывает в SamplerDesc.Filter значение bComparisonEnabled ? D3D12_FILTER_COMPARISON_MIN_MAG_MIP_POINT : D3D12_FILTER_MIN_MAG_MIP_POINT
284     Выходит из ближайшего цикла или switch — break;
286 Объявляет — const FLinearColor LinearBorderColor = FColor(Initializer.BorderColor);
287 Записывает в SamplerDesc.BorderColor[0] значение LinearBorderColor.R
288 Записывает в SamplerDesc.BorderColor[1] значение LinearBorderColor.G
289 Записывает в SamplerDesc.BorderColor[2] значение LinearBorderColor.B
290 Записывает в SamplerDesc.BorderColor[3] значение LinearBorderColor.A
291 Записывает в SamplerDesc.ComparisonFunc значение TranslateSamplerCompareFunction(Initializer.SamplerComparisonFunction)
293 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FD3D12DynamicRHI_RHICreateSamplerState_LockAndCreate)
294 Объявляет — FScopeLock Lock(&GD3D12SamplerStateCacheLock);
298 Объявляет — const TRefCountPtr<FD3D12SamplerState>* PreviouslyCreated = SamplerCache.FindAndTouch(SamplerDesc);
299 Если (PreviouslyCreated)
301   Возвращает PreviouslyCreated->GetReference()
303 Иначе
306   Вызывает check(SamplerID < 0xffff)
314   Если (SamplerCache.Num() >= D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE)
316     Вызывает LogSamplerStateWarning(Initializer)
318     Объявляет — int32 EntriesTouched = 0;
319     Объявляет — D3D12_SAMPLER_DESC CurrentKey = SamplerCache.GetLeastRecentKey();
321     Цикл с условием — while (SamplerCache.Find(CurrentKey)->GetReference()->GetRefCount() > 1)
323       Вызывает static_cast<void>(SamplerCache.FindAndTouch(CurrentKey))
324       Записывает в CurrentKey значение SamplerCache.GetLeastRecentKey()
326       Операция — EntriesTouched++
327       Вызывает checkf(EntriesTouched < D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE, TEXT("Attempted to create new SamplerState when cache is full, and no unreferenced entries are available for replacement."))
332     Вызывает SamplerCache.Find(CurrentKey)->GetReference()->FreeDescriptor()
333     Вызывает SamplerCache.Remove(CurrentKey)
336   Объявляет — FD3D12SamplerState* NewSampler = new FD3D12SamplerState(this, SamplerDesc, static_cast<uint16>(SamplerID), FirstLinkedObject);
337   Вызывает SamplerCache.Add(SamplerDesc, NewSampler)
339   Операция — SamplerID++
341   Вызывает INC_DWORD_STAT(STAT_UniqueSamplers)
343   Возвращает NewSampler
```

<a id="sym-1268961"></a>

## TranslateRasterizerState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 347 · function

```
void TranslateRasterizerState(const FRasterizerStateInitializerRHI & Initializer,D3D12_RASTERIZER_DESC & OutDesc)
```

AST · строки 347–357

```
349 Вызывает FMemory::Memzero(&OutDesc, sizeof(D3D12_RASTERIZER_DESC))
350 Записывает в OutDesc.CullMode значение TranslateCullMode(Initializer.CullMode)
351 Записывает в OutDesc.FillMode значение TranslateFillMode(Initializer.FillMode)
352 Записывает в OutDesc.SlopeScaledDepthBias значение Initializer.SlopeScaleDepthBias
353 Записывает в OutDesc.FrontCounterClockwise значение true
354 Записывает в OutDesc.DepthBias значение FMath::FloorToInt(Initializer.DepthBias * (float)(1 << 24))
355 Записывает в OutDesc.DepthClipEnable значение Initializer.DepthClipMode == ERasterizerDepthClipMode::DepthClip
356 Записывает в OutDesc.MultisampleEnable значение Initializer.bAllowMSAA
```

<a id="sym-1268962"></a>

## FD3D12DynamicRHI::RHICreateRasterizerState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 359 · function

```
FRasterizerStateRHIRef FD3D12DynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 359–364

```
361 Объявляет — FD3D12RasterizerState* RasterizerState = new FD3D12RasterizerState;
362 Вызывает TranslateRasterizerState(Initializer, RasterizerState->Desc)
363 Возвращает RasterizerState
```

<a id="sym-1268963"></a>

## FD3D12RasterizerState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 366 · function

```
bool FD3D12RasterizerState::GetInitializer(struct FRasterizerStateInitializerRHI & Init)
```

AST · строки 366–375

```
368 Записывает в Init.FillMode значение ReverseTranslateFillMode(Desc.FillMode)
369 Записывает в Init.CullMode значение ReverseTranslateCullMode(Desc.CullMode)
370 Записывает в Init.DepthBias значение Desc.DepthBias / static_cast<float>(1 << 24)
371 Вызывает check(Desc.DepthBias == FMath::FloorToInt(Init.DepthBias * static_cast<float>(1 << 24)))
372 Записывает в Init.SlopeScaleDepthBias значение Desc.SlopeScaledDepthBias
373 Записывает в Init.bAllowMSAA значение !!Desc.MultisampleEnable
374 Возвращает true
```

<a id="sym-1268964"></a>

## TranslateDepthStencilState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 377 · function

```
void TranslateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer,bool bDepthBounds,D3D12_DEPTH_STENCIL_DESC1 & OutDesc)
```

AST · строки 377–407

```
379 Вызывает FMemory::Memzero(&OutDesc, sizeof(D3D12_DEPTH_STENCIL_DESC1))
382 Записывает в OutDesc.DepthEnable значение Initializer.DepthTest != CF_Always || Initializer.bEnableDepthWrite
383 Записывает в OutDesc.DepthWriteMask значение Initializer.bEnableDepthWrite ? D3D12_DEPTH_WRITE_MASK_ALL : D3D12_DEPTH_WRITE_MASK_ZERO
384 Записывает в OutDesc.DepthFunc значение TranslateCompareFunction(Initializer.DepthTest)
387 Записывает в OutDesc.StencilEnable значение Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil
388 Записывает в OutDesc.StencilReadMask значение Initializer.StencilReadMask
389 Записывает в OutDesc.StencilWriteMask значение Initializer.StencilWriteMask
390 Записывает в OutDesc.FrontFace.StencilFunc значение TranslateCompareFunction(Initializer.FrontFaceStencilTest)
391 Записывает в OutDesc.FrontFace.StencilFailOp значение TranslateStencilOp(Initializer.FrontFaceStencilFailStencilOp)
392 Записывает в OutDesc.FrontFace.StencilDepthFailOp значение TranslateStencilOp(Initializer.FrontFaceDepthFailStencilOp)
393 Записывает в OutDesc.FrontFace.StencilPassOp значение TranslateStencilOp(Initializer.FrontFacePassStencilOp)
394 Если (Initializer.bEnableBackFaceStencil)
396   Записывает в OutDesc.BackFace.StencilFunc значение TranslateCompareFunction(Initializer.BackFaceStencilTest)
397   Записывает в OutDesc.BackFace.StencilFailOp значение TranslateStencilOp(Initializer.BackFaceStencilFailStencilOp)
398   Записывает в OutDesc.BackFace.StencilDepthFailOp значение TranslateStencilOp(Initializer.BackFaceDepthFailStencilOp)
399   Записывает в OutDesc.BackFace.StencilPassOp значение TranslateStencilOp(Initializer.BackFacePassStencilOp)
401 Иначе
403   Записывает в OutDesc.BackFace значение OutDesc.FrontFace
406 Записывает в OutDesc.DepthBoundsTestEnable значение bDepthBounds
```

<a id="sym-1268965"></a>

## FD3D12DynamicRHI::RHICreateDepthStencilState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 409 · function

```
FDepthStencilStateRHIRef FD3D12DynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 409–430

```
411 Объявляет — FD3D12DepthStencilState* DepthStencilState = new FD3D12DepthStencilState;
416 Вызывает TranslateDepthStencilState(Initializer, false, DepthStencilState->Desc)
418 Объявляет — const bool bStencilOpIsKeep = Initializer.FrontFaceStencilFailStencilOp == SO_Keep && Initializer.FrontFaceDepthFailStencilOp == SO_Keep && Initializer.FrontFacePassStencilOp == SO_Keep && Initializer.BackFaceStencilFailStencilOp == SO_Keep && Initializer.BackFaceDepthFailStencilOp == SO_Keep && Initializer.BackFacePassStencilOp == SO_Keep;
426 Объявляет — const bool bMayWriteStencil = Initializer.StencilWriteMask != 0 && !bStencilOpIsKeep;
427 Вызывает DepthStencilState->AccessType.SetDepthStencilWrite(Initializer.bEnableDepthWrite, bMayWriteStencil)
429 Возвращает DepthStencilState
```

<a id="sym-1268966"></a>

## FD3D12DepthStencilState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 432 · function

```
bool FD3D12DepthStencilState::GetInitializer(struct FDepthStencilStateInitializerRHI & Init)
```

AST · строки 432–454

```
434 Записывает в Init.bEnableDepthWrite значение Desc.DepthWriteMask != D3D12_DEPTH_WRITE_MASK_ZERO
435 Записывает в Init.DepthTest значение ReverseTranslateCompareFunction(Desc.DepthFunc)
436 Записывает в Init.bEnableFrontFaceStencil значение !!Desc.StencilEnable
437 Записывает в Init.FrontFaceStencilTest значение ReverseTranslateCompareFunction(Desc.FrontFace.StencilFunc)
438 Записывает в Init.FrontFaceStencilFailStencilOp значение ReverseTranslateStencilOp(Desc.FrontFace.StencilFailOp)
439 Записывает в Init.FrontFaceDepthFailStencilOp значение ReverseTranslateStencilOp(Desc.FrontFace.StencilDepthFailOp)
440 Записывает в Init.FrontFacePassStencilOp значение ReverseTranslateStencilOp(Desc.FrontFace.StencilPassOp)
441 Записывает в Init.bEnableBackFaceStencil значение Desc.StencilEnable && (Desc.FrontFace.StencilFunc != Desc.BackFace.StencilFunc || Desc.FrontFace.StencilFailOp != Desc.BackFace.StencilFailOp || Desc.FrontFace.StencilDepthFailOp != Desc.BackFace.StencilDepthFailOp || Desc.FrontFace.StencilPassOp != Desc.BackFace.StencilPassOp)
447 Записывает в Init.BackFaceStencilTest значение ReverseTranslateCompareFunction(Desc.BackFace.StencilFunc)
448 Записывает в Init.BackFaceStencilFailStencilOp значение ReverseTranslateStencilOp(Desc.BackFace.StencilFailOp)
449 Записывает в Init.BackFaceDepthFailStencilOp значение ReverseTranslateStencilOp(Desc.BackFace.StencilDepthFailOp)
450 Записывает в Init.BackFacePassStencilOp значение ReverseTranslateStencilOp(Desc.BackFace.StencilPassOp)
451 Записывает в Init.StencilReadMask значение Desc.StencilReadMask
452 Записывает в Init.StencilWriteMask значение Desc.StencilWriteMask
453 Возвращает true
```

<a id="sym-1268967"></a>

## TranslateBlendState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 456 · function

```
void TranslateBlendState(const FBlendStateInitializerRHI & Initializer,uint32 NumActiveRTs,D3D12_BLEND_DESC & OutDesc)
```

AST · строки 456–489

```
458 Вызывает FMemory::Memzero(&OutDesc, sizeof(D3D12_BLEND_DESC))
459 Записывает в OutDesc.AlphaToCoverageEnable значение Initializer.bUseAlphaToCoverage
460 Записывает в OutDesc.IndependentBlendEnable значение Initializer.bUseIndependentRenderTargetBlendStates
462 Операция — static_assert(MaxSimultaneousRenderTargets <= D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT, "Too many MRTs.");
463 Цикл — for (uint32 RTIdx = 0; RTIdx < MaxSimultaneousRenderTargets; ++RTIdx)
466   Если (RTIdx >= NumActiveRTs)
468     Записывает в OutDesc.RenderTarget[RTIdx] значение D3D12_RENDER_TARGET_BLEND_DESC{}
469     Переходит к следующей итерации — continue;
472   Объявляет — const FBlendStateInitializerRHI::FRenderTarget& Src = Initializer.RenderTargets[RTIdx];
473   Объявляет — D3D12_RENDER_TARGET_BLEND_DESC& Dst = OutDesc.RenderTarget[RTIdx];
474   Записывает в Dst.BlendEnable значение Src.ColorBlendOp != BO_Add || Src.ColorDestBlend != BF_Zero || Src.ColorSrcBlend != BF_One || Src.AlphaBlendOp != BO_Add || Src.AlphaDestBlend != BF_Zero || Src.AlphaSrcBlend != BF_One
477   Записывает в Dst.BlendOp значение TranslateBlendOp(Src.ColorBlendOp)
478   Записывает в Dst.SrcBlend значение TranslateBlendFactor(Src.ColorSrcBlend)
479   Записывает в Dst.DestBlend значение TranslateBlendFactor(Src.ColorDestBlend)
480   Записывает в Dst.BlendOpAlpha значение TranslateBlendOp(Src.AlphaBlendOp)
481   Записывает в Dst.SrcBlendAlpha значение TranslateBlendFactor(Src.AlphaSrcBlend)
482   Записывает в Dst.DestBlendAlpha значение TranslateBlendFactor(Src.AlphaDestBlend)
483   Записывает в Dst.RenderTargetWriteMask значение ((Src.ColorWriteMask & CW_RED) ? D3D12_COLOR_WRITE_ENABLE_RED : 0u) | ((Src.ColorWriteMask & CW_GREEN) ? D3D12_COLOR_WRITE_ENABLE_GREEN : 0u) | ((Src.ColorWriteMask & CW_BLUE) ? D3D12_COLOR_WRITE_ENABLE_BLUE : 0u) | ((Src.ColorWriteMask & CW_ALPHA) ? D3D12_COLOR_WRITE_ENABLE_ALPHA : 0u)
```

<a id="sym-1268968"></a>

## FD3D12DynamicRHI::RHICreateBlendState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 491 · function

```
FBlendStateRHIRef FD3D12DynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 491–498

```
493 Объявляет — FD3D12BlendState* BlendState = new FD3D12BlendState;
496 Вызывает TranslateBlendState(Initializer, MaxSimultaneousRenderTargets, BlendState->Desc)
497 Возвращает BlendState
```

<a id="sym-1268969"></a>

## FD3D12BlendState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 500 · function

```
bool FD3D12BlendState::GetInitializer(class FBlendStateInitializerRHI & Init)
```

AST · строки 500–522

```
502 Цикл — for (int32 Idx = 0; Idx < MaxSimultaneousRenderTargets; ++Idx)
504   Объявляет — const D3D12_RENDER_TARGET_BLEND_DESC& Src = Desc.RenderTarget[Idx];
505   Объявляет — FBlendStateInitializerRHI::FRenderTarget& Dst = Init.RenderTargets[Idx];
507   Записывает в Dst.ColorBlendOp значение ReverseTranslateBlendOp(Src.BlendOp)
508   Записывает в Dst.ColorSrcBlend значение ReverseTranslateBlendFactor(Src.SrcBlend)
509   Записывает в Dst.ColorDestBlend значение ReverseTranslateBlendFactor(Src.DestBlend)
510   Записывает в Dst.AlphaBlendOp значение ReverseTranslateBlendOp(Src.BlendOpAlpha)
511   Записывает в Dst.AlphaSrcBlend значение ReverseTranslateBlendFactor(Src.SrcBlendAlpha)
512   Записывает в Dst.AlphaDestBlend значение ReverseTranslateBlendFactor(Src.DestBlendAlpha)
513   Записывает в Dst.ColorWriteMask значение TEnumAsByte<EColorWriteMask>( ((Src.RenderTargetWriteMask & D3D12_COLOR_WRITE_ENABLE_RED) ? CW_RED : 0) | ((Src.RenderTargetWriteMask & D3D12_COLOR_WRITE_ENABLE_GREEN) ? CW_GREEN : 0) | ((Src.RenderTargetWriteMask & D3D12_COLOR_WRITE_ENABLE_BLUE) ? CW_BLUE : 0) | ((Src.RenderTargetWriteMask & D3D12_COLOR_WRITE_ENABLE_ALPHA) ? CW_ALPHA : 0))
519 Записывает в Init.bUseIndependentRenderTargetBlendStates значение !!Desc.IndependentBlendEnable
520 Записывает в Init.bUseAlphaToCoverage значение !!Desc.AlphaToCoverageEnable
521 Возвращает true
```

<a id="sym-1268970"></a>

## FD3D12DynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 524 · function

```
uint64 FD3D12DynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 524–601

```
526 Если (bDriverCacheAwarePSOPrecaching)
528   Если (IsRHIDeviceNVIDIA())
531     Объявляет — struct FHashKey { uint32 VertexShader; uint32 PixelShader; #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS uint32 GeometryShader; #endif // PLATFORM_SUPPORTS_GEOMETRY_SHADERS #if PLATFORM_SUPPORTS_MESH_SHADERS uint32 MeshShader; #endif // PLATFORM_SUPPORTS_MESH_SHADERS } HashKey;
543     Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
545     Записывает в HashKey.VertexShader значение Initializer.BoundShaderState.GetVertexShader() ? GetTypeHash(Initializer.BoundShaderState.GetVertexShader()->GetHash()) : 0
546     Записывает в HashKey.PixelShader значение Initializer.BoundShaderState.GetPixelShader() ? GetTypeHash(Initializer.BoundShaderState.GetPixelShader()->GetHash()) : 0
547     Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
548       Записывает в HashKey.GeometryShader значение Initializer.BoundShaderState.GetGeometryShader() ? GetTypeHash(Initializer.BoundShaderState.GetGeometryShader()->GetHash()) : 0
550     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
551       Записывает в HashKey.MeshShader значение Initializer.BoundShaderState.GetMeshShader() ? GetTypeHash(Initializer.BoundShaderState.GetMeshShader()->GetHash()) : 0
553     Возвращает CityHash64((const char*)&HashKey, sizeof(FHashKey))
555   Иначе
555     Если (IsRHIDeviceIntel() && GMaxRHIFeatureLevel == ERHIFeatureLevel::SM6)
558       Объявляет — struct FHashKey { uint32 VertexShader; uint32 PixelShader; #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS uint32 GeometryShader; #endif // PLATFORM_SUPPORTS_GEOMETRY_SHADERS #if PLATFORM_SUPPORTS_MESH_SHADERS uint32 MeshShader; #endif // PLATFORM_SUPPORTS_MESH_SHADERS uint32 BlendState; uint8 MultisamplingEnabled; } HashKey;
573       Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
575       Записывает в HashKey.VertexShader значение Initializer.BoundShaderState.GetVertexShader() ? GetTypeHash(Initializer.BoundShaderState.GetVertexShader()->GetHash()) : 0
576       Записывает в HashKey.PixelShader значение Initializer.BoundShaderState.GetPixelShader() ? GetTypeHash(Initializer.BoundShaderState.GetPixelShader()->GetHash()) : 0
577       Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
578         Записывает в HashKey.GeometryShader значение Initializer.BoundShaderState.GetGeometryShader() ? GetTypeHash(Initializer.BoundShaderState.GetGeometryShader()->GetHash()) : 0
580       Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
581         Записывает в HashKey.MeshShader значение Initializer.BoundShaderState.GetMeshShader() ? GetTypeHash(Initializer.BoundShaderState.GetMeshShader()->GetHash()) : 0
583       Объявляет — FBlendStateInitializerRHI BlendStateInitializerRHI;
584       Если (Initializer.BlendState && Initializer.BlendState->GetInitializer(BlendStateInitializerRHI))
586         Записывает в HashKey.BlendState значение GetTypeHash(BlendStateInitializerRHI)
590       Объявляет — FRasterizerStateInitializerRHI RasterizerStateInitializerRHI;
591       Если (Initializer.RasterizerState && Initializer.RasterizerState->GetInitializer(RasterizerStateInitializerRHI))
593         Записывает в HashKey.MultisamplingEnabled значение RasterizerStateInitializerRHI.bAllowMSAA
596       Возвращает CityHash64((const char*)&HashKey, sizeof(FHashKey))
600 Возвращает FDynamicRHI::RHIComputeStatePrecachePSOHash(Initializer)
```

<a id="sym-1268971"></a>

## FD3D12DynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 603 · function

```
uint64 FD3D12DynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 603–672

```
606 Вызывает checkf(Initializer.StatePrecachePSOHash != 0, TEXT("Initializer should have a valid state precache PSO hash set when computing the full initializer PSO hash"))
608 Если (bDriverCacheAwarePSOPrecaching)
610   Если (IsRHIDeviceNVIDIA())
613     Возвращает Initializer.StatePrecachePSOHash
615   Иначе
615     Если (IsRHIDeviceIntel() && GMaxRHIFeatureLevel == ERHIFeatureLevel::SM6)
618       Объявляет — struct FHashKey { uint64 StatePrecachePSOHash; uint8 NumSamples; uint8 NumRenderTargets; FGraphicsPipelineStateInitializer::TRenderTargetFormats RenderTargetFormats; FGraphicsPipelineStateInitializer::TRenderTargetFlags RenderTargetFlags; } HashKey;
628       Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
630       Записывает в HashKey.StatePrecachePSOHash значение Initializer.StatePrecachePSOHash
631       Записывает в HashKey.NumSamples значение Initializer.NumSamples
632       Записывает в HashKey.NumRenderTargets значение Initializer.RenderTargetsEnabled
633       Записывает в HashKey.RenderTargetFormats значение Initializer.RenderTargetFormats
634       Цикл — for (uint32 Index = 0; Index < HashKey.NumRenderTargets; ++Index)
636         Записывает в HashKey.RenderTargetFlags[Index] значение Initializer.RenderTargetFlags[Index] & FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagMask
639       Возвращает CityHash64((const char*)&HashKey, sizeof(FHashKey))
644 Объявляет — struct FNonStateHashKey { uint64 StatePrecachePSOHash; EPrimitiveType PrimitiveType; uint32 RenderTargetsEnabled; FGraphicsPipelineStateInitializer::TRenderTargetFormats RenderTargetFormats; EPixelFormat DepthStencilTargetFormat; uint16 NumSamples; EConservativeRasterization ConservativeRasterization; bool bDepthBounds; EVRSShadingRate ShadingRate; } HashKey;
658 Вызывает FMemory::Memzero(&HashKey, sizeof(FNonStateHashKey))
660 Записывает в HashKey.StatePrecachePSOHash значение Initializer.StatePrecachePSOHash
662 Записывает в HashKey.PrimitiveType значение Initializer.PrimitiveType
663 Записывает в HashKey.RenderTargetsEnabled значение Initializer.RenderTargetsEnabled
664 Записывает в HashKey.RenderTargetFormats значение Initializer.RenderTargetFormats
665 Записывает в HashKey.DepthStencilTargetFormat значение Initializer.DepthStencilTargetFormat
666 Записывает в HashKey.NumSamples значение Initializer.NumSamples
667 Записывает в HashKey.ConservativeRasterization значение Initializer.ConservativeRasterization
668 Записывает в HashKey.bDepthBounds значение Initializer.bDepthBounds
669 Записывает в HashKey.ShadingRate значение Initializer.ShadingRate
671 Возвращает CityHash64((const char*)&HashKey, sizeof(FNonStateHashKey))
```

<a id="sym-1268972"></a>

## FD3D12DynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 674 · function

```
bool FD3D12DynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

AST · строки 674–726

```
677 Если (LHS.PrimitiveType != RHS.PrimitiveType || LHS.bDepthBounds != RHS.bDepthBounds || LHS.MultiViewCount != RHS.MultiViewCount || LHS.ShadingRate != RHS.ShadingRate || LHS.bHasFragmentDensityAttachment != RHS.bHasFragmentDensityAttachment || LHS.RenderTargetsEnabled != RHS.RenderTargetsEnabled || LHS.RenderTargetFormats != RHS.RenderTargetFormats || LHS.DepthStencilTargetFormat != RHS.DepthStencilTargetFormat || LHS.NumSamples != RHS.NumSamples || LHS.ConservativeRasterization != RHS.ConservativeRasterization)
688   Возвращает false
692 Если (LHS.BoundShaderState.GetVertexShader() != RHS.BoundShaderState.GetVertexShader() || LHS.BoundShaderState.GetPixelShader() != RHS.BoundShaderState.GetPixelShader() || LHS.BoundShaderState.GetMeshShader() != RHS.BoundShaderState.GetMeshShader() || LHS.BoundShaderState.GetAmplificationShader() != RHS.BoundShaderState.GetAmplificationShader() || LHS.BoundShaderState.GetGeometryShader() != RHS.BoundShaderState.GetGeometryShader())
698   Возвращает false
702 Объявляет — FD3D12VertexElements LHSVertexElements;
703 Если (LHS.BoundShaderState.VertexDeclarationRHI)
705   Записывает в LHSVertexElements значение ((FD3D12VertexDeclaration*)LHS.BoundShaderState.VertexDeclarationRHI)->VertexElements
707 Объявляет — FD3D12VertexElements RHSVertexElements;
708 Если (RHS.BoundShaderState.VertexDeclarationRHI)
710   Записывает в RHSVertexElements значение ((FD3D12VertexDeclaration*)RHS.BoundShaderState.VertexDeclarationRHI)->VertexElements
712 Если (LHSVertexElements != RHSVertexElements)
714   Возвращает false
718 Если (!MatchRHIState<FRHIBlendState, FBlendStateInitializerRHI>(LHS.BlendState, RHS.BlendState) || !MatchRHIState<FRHIRasterizerState, FRasterizerStateInitializerRHI>(LHS.RasterizerState, RHS.RasterizerState) || !MatchRHIState<FRHIDepthStencilState, FDepthStencilStateInitializerRHI>(LHS.DepthStencilState, RHS.DepthStencilState))
722   Возвращает false
725 Возвращает true
```

<a id="sym-1268973"></a>

## FD3D12DynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 728 · function

```
FGraphicsPipelineStateRHIRef FD3D12DynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 728–775

```
730 Вызывает SCOPE_CYCLE_COUNTER(STAT_PSOGraphicsFindOrCreateTime)
732 Объявляет — FD3D12PipelineStateCache& PSOCache = GetAdapter().GetPSOCache();
733 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
735   Объявляет — uint32 InitializerHash;
736   Объявляет — FD3D12GraphicsPipelineState* Found = PSOCache.FindInRuntimeCache(Initializer, InitializerHash);
737   Если (Found)
739     Ветка препроцессора — #if DO_CHECK
740       Вызывает ensure(FMemory::Memcmp(&Found->PipelineStateInitializer, &Initializer, sizeof(Initializer)) == 0)
742     Возвращает Found
746 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12DynamicRHI::RHICreateGraphicsPipelineState)
748 Объявляет — const FD3D12RootSignature* RootSignature = GetAdapter().GetRootSignature(Initializer.BoundShaderState);
750 Если (!RootSignature || !RootSignature->GetRootSignature())
752   Вызывает UE_LOGF(LogD3D12RHI, Error, "Unexpected null root signature at graphics pipeline creation time")
753   Возвращает nullptr
758 Объявляет — FD3D12LowLevelGraphicsPipelineStateDesc LowLevelDesc;
759 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
760   Записывает в Found значение PSOCache.FindInLoadedCache(Initializer, InitializerHash, RootSignature, LowLevelDesc)
761   Ветка препроцессора — #else
762     Объявляет — FD3D12GraphicsPipelineState* Found = PSOCache.FindInLoadedCache(Initializer, RootSignature, LowLevelDesc);
764 Если (Found)
766   Возвращает Found
770 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
771   Возвращает PSOCache.CreateAndAdd(Initializer, InitializerHash, RootSignature, LowLevelDesc)
772   Ветка препроцессора — #else
773     Возвращает PSOCache.CreateAndAdd(Initializer, RootSignature, LowLevelDesc)
```

<a id="sym-1268974"></a>

## FD3D12DynamicRHI::RHICreateComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 777 · function

```
TRefCountPtr<FRHIComputePipelineState> FD3D12DynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 777–815

```
779 Вызывает SCOPE_CYCLE_COUNTER(STAT_PSOComputeFindOrCreateTime)
781 Вызывает check(Initializer.ComputeShader)
782 Объявляет — FD3D12PipelineStateCache& PSOCache = GetAdapter().GetPSOCache();
783 Объявляет — FD3D12ComputeShader* ComputeShader = FD3D12DynamicRHI::ResourceCast(Initializer.ComputeShader);
786 Объявляет — FD3D12ComputePipelineState* Found;
787 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
788   Записывает в Found значение PSOCache.FindInRuntimeCache(Initializer.ComputeShader)
789   Если (Found)
791     Возвращает Found
795 Объявляет — const FD3D12RootSignature* RootSignature = ComputeShader->RootSignature;
797 Если (!RootSignature || !RootSignature->GetRootSignature())
799   Вызывает UE_LOGF(LogD3D12RHI, Error, "Unexpected null root signature at compute pipeline creation time (shader hash %ls)", *ComputeShader->GetHash().ToString())
800   Возвращает nullptr
804 Объявляет — FD3D12ComputePipelineStateDesc LowLevelDesc;
805 Записывает в Found значение PSOCache.FindInLoadedCache(Initializer, RootSignature, LowLevelDesc)
806 Если (Found)
808   Возвращает Found
811 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12DynamicRHI::RHICreateComputePipelineState)
814 Возвращает PSOCache.CreateAndAdd(Initializer, RootSignature, LowLevelDesc)
```

<a id="sym-1268975"></a>

## FD3D12SamplerState::FD3D12SamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 817 · function

```
FD3D12SamplerState::FD3D12SamplerState(FD3D12Device * InParent,const D3D12_SAMPLER_DESC & Desc,uint16 SamplerID,FD3D12SamplerState * FirstLinkedObject)
```

AST · строки 817–834

```
818 Инициализирует — : FD3D12DeviceChild(InParent) , ID(SamplerID)
821 Объявляет — FD3D12OfflineDescriptorManager& OfflineAllocator = GetParentDevice()->GetOfflineDescriptorManager(ERHIDescriptorHeapType::Sampler);
822 Записывает в OfflineDescriptor значение OfflineAllocator.AllocateHeapSlot()
824 Вызывает GetParentDevice()->CreateSamplerInternal(Desc, OfflineDescriptor)
826 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
827   Если (InParent->GetBindlessDescriptorAllocator().GetConfiguration() != ERHIBindlessConfiguration::Disabled)
829     Записывает в BindlessHandle значение FirstLinkedObject ? FirstLinkedObject->BindlessHandle : InParent->GetBindlessDescriptorAllocator().AllocateDescriptor(ERHIDescriptorType::Sampler)
831     Вызывает InParent->GetBindlessDescriptorManager().InitializeDescriptor(BindlessHandle, this)
```

<a id="sym-1268976"></a>

## FD3D12SamplerState::FreeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 836 · function

```
void FD3D12SamplerState::FreeDescriptor()
```

AST · строки 836–851

```
838 Если (OfflineDescriptor)
840   Объявляет — FD3D12OfflineDescriptorManager& OfflineAllocator = GetParentDevice()->GetOfflineDescriptorManager(ERHIDescriptorHeapType::Sampler);
841   Вызывает OfflineAllocator.FreeHeapSlot(OfflineDescriptor)
843   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
845     Если (BindlessHandle.IsValid() && IsHeadLink())
847       Вызывает GetParentDevice()->GetBindlessDescriptorManager().ImmediateFree(BindlessHandle)
```

<a id="sym-1268977"></a>

## FD3D12SamplerState::~FD3D12SamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 853 · function

```
FD3D12SamplerState::~FD3D12SamplerState()
```

Передаёт управление FreeDescriptor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает FreeDescriptor()
```

<a id="sym-1268978"></a>

## InitializeD3D12PixelFormats

Source/Runtime/D3D12RHI/Private/D3D12State.cpp, строка 858 · function

```
void InitializeD3D12PixelFormats(bool bUseD24)
```

AST · строки 858–949

```
860 Записывает в GPixelFormats[PF_Unknown ].PlatformFormat значение DXGI_FORMAT_UNKNOWN
861 Записывает в GPixelFormats[PF_A32B32G32R32F ].PlatformFormat значение DXGI_FORMAT_R32G32B32A32_FLOAT
862 Записывает в GPixelFormats[PF_B8G8R8A8 ].PlatformFormat значение DXGI_FORMAT_B8G8R8A8_TYPELESS
863 Записывает в GPixelFormats[PF_G8 ].PlatformFormat значение DXGI_FORMAT_R8_UNORM
864 Записывает в GPixelFormats[PF_G16 ].PlatformFormat значение DXGI_FORMAT_R16_UNORM
865 Записывает в GPixelFormats[PF_DXT1 ].PlatformFormat значение DXGI_FORMAT_BC1_TYPELESS
866 Записывает в GPixelFormats[PF_DXT3 ].PlatformFormat значение DXGI_FORMAT_BC2_TYPELESS
867 Записывает в GPixelFormats[PF_DXT5 ].PlatformFormat значение DXGI_FORMAT_BC3_TYPELESS
868 Записывает в GPixelFormats[PF_BC4 ].PlatformFormat значение DXGI_FORMAT_BC4_UNORM
869 Записывает в GPixelFormats[PF_UYVY ].PlatformFormat значение DXGI_FORMAT_UNKNOWN
870 Если (bUseD24)
872   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение DXGI_FORMAT_R24G8_TYPELESS
873   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 4
874   Записывает в GPixelFormats[PF_DepthStencil].Supported значение true
875   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
876   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение DXGI_FORMAT_X24_TYPELESS_G8_UINT
877   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 4
878   Записывает в GPixelFormats[PF_X24_G8].Supported значение true
880 Иначе
882   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение DXGI_FORMAT_R32G8X24_TYPELESS
883   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 5
884   Записывает в GPixelFormats[PF_DepthStencil].Supported значение true
885   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение false
886   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
887   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 5
888   Записывает в GPixelFormats[PF_X24_G8].Supported значение true
890 Записывает в GPixelFormats[PF_ShadowDepth ].PlatformFormat значение DXGI_FORMAT_R16_TYPELESS
891 Записывает в GPixelFormats[PF_ShadowDepth ].BlockBytes значение 2
892 Записывает в GPixelFormats[PF_ShadowDepth ].Supported значение true
893 Записывает в GPixelFormats[PF_R32_FLOAT ].PlatformFormat значение DXGI_FORMAT_R32_FLOAT
894 Записывает в GPixelFormats[PF_G16R16 ].PlatformFormat значение DXGI_FORMAT_R16G16_UNORM
895 Записывает в GPixelFormats[PF_G16R16F ].PlatformFormat значение DXGI_FORMAT_R16G16_FLOAT
896 Записывает в GPixelFormats[PF_G16R16F_FILTER ].PlatformFormat значение DXGI_FORMAT_R16G16_FLOAT
897 Записывает в GPixelFormats[PF_G32R32F ].PlatformFormat значение DXGI_FORMAT_R32G32_FLOAT
898 Записывает в GPixelFormats[PF_A2B10G10R10 ].PlatformFormat значение DXGI_FORMAT_R10G10B10A2_UNORM
899 Записывает в GPixelFormats[PF_A16B16G16R16 ].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UNORM
900 Записывает в GPixelFormats[PF_D24 ].PlatformFormat значение DXGI_FORMAT_R24G8_TYPELESS
901 Записывает в GPixelFormats[PF_R16F ].PlatformFormat значение DXGI_FORMAT_R16_FLOAT
902 Записывает в GPixelFormats[PF_R16F_FILTER ].PlatformFormat значение DXGI_FORMAT_R16_FLOAT
903 Записывает в GPixelFormats[PF_FloatRGB ].PlatformFormat значение DXGI_FORMAT_R11G11B10_FLOAT
904 Записывает в GPixelFormats[PF_FloatRGB ].BlockBytes значение 4
905 Записывает в GPixelFormats[PF_FloatRGBA ].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_FLOAT
906 Записывает в GPixelFormats[PF_FloatRGBA ].BlockBytes значение 8
907 Записывает в GPixelFormats[PF_FloatR11G11B10 ].PlatformFormat значение DXGI_FORMAT_R11G11B10_FLOAT
908 Записывает в GPixelFormats[PF_FloatR11G11B10 ].Supported значение true
909 Записывает в GPixelFormats[PF_FloatR11G11B10 ].BlockBytes значение 4
910 Записывает в GPixelFormats[PF_V8U8 ].PlatformFormat значение DXGI_FORMAT_R8G8_SNORM
911 Записывает в GPixelFormats[PF_BC5 ].PlatformFormat значение DXGI_FORMAT_BC5_UNORM
912 Записывает в GPixelFormats[PF_A1 ].PlatformFormat значение DXGI_FORMAT_R1_UNORM
913 Записывает в GPixelFormats[PF_A8 ].PlatformFormat значение DXGI_FORMAT_A8_UNORM
914 Записывает в GPixelFormats[PF_R32_UINT ].PlatformFormat значение DXGI_FORMAT_R32_UINT
915 Записывает в GPixelFormats[PF_R32_SINT ].PlatformFormat значение DXGI_FORMAT_R32_SINT
916 Записывает в GPixelFormats[PF_R16_UINT ].PlatformFormat значение DXGI_FORMAT_R16_UINT
917 Записывает в GPixelFormats[PF_R16_SINT ].PlatformFormat значение DXGI_FORMAT_R16_SINT
918 Записывает в GPixelFormats[PF_R16G16B16A16_UINT].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UINT
919 Записывает в GPixelFormats[PF_R16G16B16A16_SINT].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_SINT
920 Записывает в GPixelFormats[PF_R5G6B5_UNORM ].PlatformFormat значение DXGI_FORMAT_B5G6R5_UNORM
921 Записывает в GPixelFormats[PF_R5G6B5_UNORM ].Supported значение true
922 Записывает в GPixelFormats[PF_B5G5R5A1_UNORM ].PlatformFormat значение DXGI_FORMAT_B5G5R5A1_UNORM
923 Записывает в GPixelFormats[PF_B5G5R5A1_UNORM ].Supported значение true
924 Записывает в GPixelFormats[PF_R8G8B8A8 ].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_TYPELESS
925 Записывает в GPixelFormats[PF_R8G8B8A8_UINT ].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_UINT
926 Записывает в GPixelFormats[PF_R8G8B8A8_SNORM ].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_SNORM
927 Записывает в GPixelFormats[PF_R8G8 ].PlatformFormat значение DXGI_FORMAT_R8G8_UNORM
928 Записывает в GPixelFormats[PF_R32G32B32A32_UINT].PlatformFormat значение DXGI_FORMAT_R32G32B32A32_UINT
929 Записывает в GPixelFormats[PF_R16G16_UINT ].PlatformFormat значение DXGI_FORMAT_R16G16_UINT
930 Записывает в GPixelFormats[PF_R16G16_SINT ].PlatformFormat значение DXGI_FORMAT_R16G16_SINT
931 Записывает в GPixelFormats[PF_R32G32_UINT ].PlatformFormat значение DXGI_FORMAT_R32G32_UINT
932 Записывает в GPixelFormats[PF_BC6H ].PlatformFormat значение DXGI_FORMAT_BC6H_UF16
933 Записывает в GPixelFormats[PF_BC7 ].PlatformFormat значение DXGI_FORMAT_BC7_TYPELESS
934 Записывает в GPixelFormats[PF_R8_UINT ].PlatformFormat значение DXGI_FORMAT_R8_UINT
935 Записывает в GPixelFormats[PF_R8 ].PlatformFormat значение DXGI_FORMAT_R8_UNORM
936 Записывает в GPixelFormats[PF_R16G16B16A16_UNORM].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UNORM
937 Записывает в GPixelFormats[PF_R16G16B16A16_SNORM].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_SNORM
938 Записывает в GPixelFormats[PF_NV12 ].PlatformFormat значение DXGI_FORMAT_NV12
939 Записывает в GPixelFormats[PF_NV12 ].Supported значение true
940 Записывает в GPixelFormats[PF_G16R16_SNORM ].PlatformFormat значение DXGI_FORMAT_R16G16_SNORM
941 Записывает в GPixelFormats[PF_R8G8_UINT ].PlatformFormat значение DXGI_FORMAT_R8G8_UINT
942 Записывает в GPixelFormats[PF_R32G32B32_UINT ].PlatformFormat значение DXGI_FORMAT_R32G32B32_UINT
943 Записывает в GPixelFormats[PF_R32G32B32_SINT ].PlatformFormat значение DXGI_FORMAT_R32G32B32_SINT
944 Записывает в GPixelFormats[PF_R32G32B32F ].PlatformFormat значение DXGI_FORMAT_R32G32B32_FLOAT
945 Записывает в GPixelFormats[PF_R8_SINT ].PlatformFormat значение DXGI_FORMAT_R8_SINT
946 Записывает в GPixelFormats[PF_R9G9B9EXP5 ].PlatformFormat значение DXGI_FORMAT_R9G9B9E5_SHAREDEXP
947 Записывает в GPixelFormats[PF_P010 ].PlatformFormat значение DXGI_FORMAT_P010
948 Записывает в GPixelFormats[PF_P010 ].Supported значение true
```

<a id="sym-1268979"></a>

## FD3D12SamplerState::FD3D12SamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 19 · prototype

```
FD3D12SamplerState::FD3D12SamplerState()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1268980"></a>

## FD3D12SamplerState::FD3D12SamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 20 · prototype

```
FD3D12SamplerState::FD3D12SamplerState(FD3D12Device * InParent,const D3D12_SAMPLER_DESC & Desc,uint16 SamplerID,FD3D12SamplerState * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268975)

<a id="sym-1268981"></a>

## FD3D12SamplerState::~FD3D12SamplerState

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 21 · prototype

```
FD3D12SamplerState::~FD3D12SamplerState()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268977)

<a id="sym-1268982"></a>

## FD3D12SamplerState::FreeDescriptor

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 23 · prototype

```
void FD3D12SamplerState::FreeDescriptor()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268976)

<a id="sym-1268983"></a>

## FD3D12SamplerState::GetBindlessHandle

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 25 · function

```
FRHIDescriptorHandle FD3D12SamplerState::GetBindlessHandle() const
```

AST · строки 25–25

```
25 Возвращает BindlessHandle
```

<a id="sym-1268984"></a>

## FD3D12RasterizerState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 33 · prototype

```
bool FD3D12RasterizerState::GetInitializer(struct FRasterizerStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268963)

<a id="sym-1268985"></a>

## FD3D12DepthStencilState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 45 · prototype

```
bool FD3D12DepthStencilState::GetInitializer(struct FDepthStencilStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268966)

<a id="sym-1268986"></a>

## FD3D12BlendState::GetInitializer

Source/Runtime/D3D12RHI/Private/D3D12State.h, строка 54 · prototype

```
bool FD3D12BlendState::GetInitializer(class FBlendStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268969)

<a id="sym-1268987"></a>

## operator !=

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 80 · function

```
bool operator !=(D3D12_CPU_DESCRIPTOR_HANDLE lhs,D3D12_CPU_DESCRIPTOR_HANDLE rhs)
```

Результат определяет оператор != для левого операнда lhs.ptr и правого операнда rhs.ptr.

AST · строки 80–83

```
82 Возвращает lhs.ptr != rhs.ptr
```

<a id="sym-1268988"></a>

## FD3D12ToggleStateCacheExecHelper::Exec

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 93 · function

```
bool FD3D12ToggleStateCacheExecHelper::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 93–102

```
95 Если (FParse::Command(&Cmd, TEXT("TOGGLESTATECACHE")))
97   Записывает в GD3D12SkipStateCaching значение !GD3D12SkipStateCaching
98   Вызывает Ar.Log(FString::Printf(TEXT("D3D12 State Caching: %s"), GD3D12SkipStateCaching ? TEXT("OFF") : TEXT("ON")))
99   Возвращает true
101 Возвращает false
```

<a id="sym-1268989"></a>

## FD3D12StateCache::FD3D12StateCache

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 108 · function

```
FD3D12StateCache::FD3D12StateCache(FD3D12CommandContext & Context,FRHIGPUMask Node)
```

AST с фрагментами · строки 108–134

```
109 Инициализирует — : FD3D12DeviceChild(Context.Device) , FD3D12SingleNodeGPUObject(Node) , CmdContext(Context) , DescriptorCache(Context, Node)
114 Объявляет — FD3D12Adapter* Adapter = Parent->GetParentAdapter();
117 Записывает в ResourceBindingTier значение Adapter->GetResourceBindingTier()
119 Объявляет — const uint32 NumSamplerDescriptors = NUM_SAMPLER_DESCRIPTORS;
121 Фрагмент с неоднозначным синтаксисом — checkCode( const int32 MaximumResourceHeapSize = Adapter->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Standard); const int32 MaximumSamplerHeapSize = Adapter->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Sampler); check(GLocalViewHeapSize <= MaximumResourceHeapSize || MaximumResourceHeapSize < 0); check(GOnlineDescriptorHeapSize <= MaximumResourceHeapSize || MaximumResourceHeapSize < 0); check(NumSamplerDescriptors <= MaximumSamplerHeapSize); )
129 Операция — ;
131 Вызывает DescriptorCache.Init(GLocalViewHeapSize, NumSamplerDescriptors)
133 Вызывает ClearState()
```

<a id="sym-1268990"></a>

## FD3D12StateCache::ClearState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 136 · function

```
void FD3D12StateCache::ClearState()
```

AST · строки 136–140

```
138 Записывает в PipelineState значение {}
139 Вызывает DirtyState()
```

<a id="sym-1268991"></a>

## FD3D12StateCache::ClearSRVs

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 142 · function

```
void FD3D12StateCache::ClearSRVs()
```

AST · строки 142–152

```
144 Если (bSRVSCleared)
146   Завершает вызов без значения
149 Вызывает PipelineState.Common.SRVCache.Clear()
151 Записывает в bSRVSCleared значение true
```

<a id="sym-1268992"></a>

## FD3D12StateCache::ClearResourceViewCaches

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 154 · function

```
void FD3D12StateCache::ClearResourceViewCaches(EShaderFrequency ShaderFrequency,FD3D12ResourceLocation * & ResourceLocation,EShaderParameterTypeMask ShaderParameterTypeMask)
```

AST · строки 154–185

```
158 Если (EnumHasAnyFlags(ShaderParameterTypeMask, EShaderParameterTypeMask::SRVMask))
160   Если (PipelineState.Common.SRVCache.MaxBoundIndex[ShaderFrequency] >= 0)
162     Объявляет — auto& CurrentShaderResourceViews = PipelineState.Common.SRVCache.Views[ShaderFrequency];
163     Цикл — for (int32 i = 0; i <= PipelineState.Common.SRVCache.MaxBoundIndex[ShaderFrequency]; ++i)
165       Если (CurrentShaderResourceViews[i] && CurrentShaderResourceViews[i]->GetResourceLocation() == ResourceLocation)
167         Вызывает SetShaderResourceView(ShaderFrequency, nullptr, i)
173 Если (EnumHasAnyFlags(ShaderParameterTypeMask, EShaderParameterTypeMask::UAVMask))
175   Объявляет — auto& CurrentShaderResourceViews = PipelineState.Common.UAVCache.Views[ShaderFrequency];
176   Цикл — for (int32 i = 0; i < MAX_UAVS; ++i)
178     Если (CurrentShaderResourceViews[i] && CurrentShaderResourceViews[i]->GetResourceLocation() == ResourceLocation)
180       Вызывает SetUAV(ShaderFrequency, i, nullptr)
```

<a id="sym-1268993"></a>

## FD3D12StateCache::FlushComputeShaderCache

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 187 · function

```
void FD3D12StateCache::FlushComputeShaderCache(bool bForce)
```

AST · строки 187–194

```
189 Если (bForce)
191   Вызывает CmdContext.AddGlobalBarrier(ED3D12Access::UAVCompute, ED3D12Access::UAVCompute)
192   Вызывает INC_DWORD_STAT(STAT_D3D12UAVBarriers)
```

<a id="sym-1268994"></a>

## FD3D12StateCache::DirtyStateForNewCommandList

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 196 · function

```
void FD3D12StateCache::DirtyStateForNewCommandList()
```

AST · строки 196–240

```
201 Записывает в PipelineState.Common.bNeedSetPSO значение true
202 Записывает в PipelineState.Common.bNeedSetRootConstants значение true
203 Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
204 Записывает в PipelineState.Graphics.bNeedSetRootSignature значение true
205 Записывает в bNeedSetPrimitiveTopology значение true
207 Если (PipelineState.Graphics.VBCache.BoundVBMask)
207   Записывает в bNeedSetVB значение true
210 Вызывает PipelineState.Graphics.IBCache.Clear()
212 Если (PipelineState.Graphics.CurrentNumberOfRenderTargets || PipelineState.Graphics.CurrentDepthStencilTarget)
212   Записывает в bNeedSetRTs значение true
213 Если (PipelineState.Graphics.CurrentNumberOfViewports)
213   Записывает в bNeedSetViewports значение true
214 Если (PipelineState.Graphics.CurrentNumberOfScissorRects)
214   Записывает в bNeedSetScissorRects значение true
216 Если (PipelineState.Graphics.CurrentBlendFactor[0] != D3D12_DEFAULT_BLEND_FACTOR_RED || PipelineState.Graphics.CurrentBlendFactor[1] != D3D12_DEFAULT_BLEND_FACTOR_GREEN || PipelineState.Graphics.CurrentBlendFactor[2] != D3D12_DEFAULT_BLEND_FACTOR_BLUE || PipelineState.Graphics.CurrentBlendFactor[3] != D3D12_DEFAULT_BLEND_FACTOR_ALPHA)
221   Записывает в bNeedSetBlendFactor значение true
224 Если (PipelineState.Graphics.CurrentReferenceStencil != D3D12_DEFAULT_STENCIL_REFERENCE)
224   Записывает в bNeedSetStencilRef значение true
226 Если (PipelineState.Graphics.MinDepth != 0.0 || PipelineState.Graphics.MaxDepth != 1.0)
229   Записывает в bNeedSetDepthBounds значение GSupportsDepthBoundsTest
232 Записывает в bNeedSetShadingRate значение GRHISupportsPipelineVariableRateShading
233 Записывает в bNeedSetShadingRateImage значение GRHISupportsAttachmentVariableRateShading
236 Вызывает PipelineState.Common.SRVCache.DirtyAll()
237 Вызывает PipelineState.Common.UAVCache.DirtyAll()
238 Вызывает PipelineState.Common.CBVCache.DirtyAll()
239 Вызывает PipelineState.Common.SamplerCache.DirtyAll()
```

<a id="sym-1268995"></a>

## FD3D12StateCache::DirtyState

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 242 · function

```
void FD3D12StateCache::DirtyState()
```

AST · строки 242–263

```
245 Записывает в PipelineState.Common.bNeedSetPSO значение true
246 Записывает в PipelineState.Common.bNeedSetRootConstants значение true
247 Записывает в PipelineState.Compute.bNeedSetRootSignature значение true
248 Записывает в PipelineState.Graphics.bNeedSetRootSignature значение true
249 Записывает в bNeedSetVB значение true
250 Записывает в bNeedSetRTs значение true
251 Записывает в bNeedSetViewports значение true
252 Записывает в bNeedSetScissorRects значение true
253 Записывает в bNeedSetPrimitiveTopology значение true
254 Записывает в bNeedSetBlendFactor значение true
255 Записывает в bNeedSetStencilRef значение true
256 Записывает в bNeedSetDepthBounds значение GSupportsDepthBoundsTest
257 Записывает в bNeedSetShadingRate значение GRHISupportsPipelineVariableRateShading
258 Записывает в bNeedSetShadingRateImage значение GRHISupportsAttachmentVariableRateShading
259 Вызывает PipelineState.Common.SRVCache.DirtyAll()
260 Вызывает PipelineState.Common.UAVCache.DirtyAll()
261 Вызывает PipelineState.Common.CBVCache.DirtyAll()
262 Вызывает PipelineState.Common.SamplerCache.DirtyAll()
```

<a id="sym-1268996"></a>

## FD3D12StateCache::DirtyViewDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 265 · function

```
void FD3D12StateCache::DirtyViewDescriptorTables()
```

AST · строки 265–273

```
270 Вызывает PipelineState.Common.SRVCache.DirtyAll()
271 Вызывает PipelineState.Common.UAVCache.DirtyAll()
272 Вызывает PipelineState.Common.CBVCache.DirtyAll(GDescriptorTableCBVSlotMask)
```

<a id="sym-1268997"></a>

## FD3D12StateCache::DirtySamplerDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 275 · function

```
void FD3D12StateCache::DirtySamplerDescriptorTables()
```

Передаёт управление PipelineState.Common.SamplerCache.DirtyAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–281

```
280 Вызывает PipelineState.Common.SamplerCache.DirtyAll()
```

<a id="sym-1268998"></a>

## FD3D12StateCache::SetViewport

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 283 · function

```
void FD3D12StateCache::SetViewport(const D3D12_VIEWPORT & Viewport)
```

AST · строки 283–291

```
285 Если ((PipelineState.Graphics.CurrentNumberOfViewports != 1 || FMemory::Memcmp(&PipelineState.Graphics.CurrentViewport[0], &Viewport, sizeof(D3D12_VIEWPORT))) || GD3D12SkipStateCaching)
287   Вызывает FMemory::Memcpy(&PipelineState.Graphics.CurrentViewport[0], &Viewport, sizeof(D3D12_VIEWPORT))
288   Записывает в PipelineState.Graphics.CurrentNumberOfViewports значение 1
289   Записывает в bNeedSetViewports значение true
```

<a id="sym-1268999"></a>

## FD3D12StateCache::SetViewports

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 293 · function

```
void FD3D12StateCache::SetViewports(uint32 Count,const D3D12_VIEWPORT * const Viewports)
```

AST · строки 293–302

```
295 Вызывает check(Count < UE_ARRAY_COUNT(PipelineState.Graphics.CurrentViewport))
296 Если ((PipelineState.Graphics.CurrentNumberOfViewports != Count || FMemory::Memcmp(&PipelineState.Graphics.CurrentViewport[0], Viewports, sizeof(D3D12_VIEWPORT) * Count)) || GD3D12SkipStateCaching)
298   Вызывает FMemory::Memcpy(&PipelineState.Graphics.CurrentViewport[0], Viewports, sizeof(D3D12_VIEWPORT) * Count)
299   Записывает в PipelineState.Graphics.CurrentNumberOfViewports значение Count
300   Записывает в bNeedSetViewports значение true
```

<a id="sym-1269000"></a>

## ValidateScissorRect

Source/Runtime/D3D12RHI/Private/D3D12StateCache.cpp, строка 304 · function

```
void ValidateScissorRect(const D3D12_VIEWPORT & Viewport,const D3D12_RECT & ScissorRect)
```

AST · строки 304–323

```
306 Объявляет — bool bScissorRectValid = true;
307 Записывает в bScissorRectValid значение bScissorRectValid && ScissorRect.left >= (LONG)FMath::RoundToZero(Viewport.TopLeftX)
308 Записывает в bScissorRectValid значение bScissorRectValid && ScissorRect.top >= (LONG)FMath::RoundToZero(Viewport.TopLeftY)
309 Записывает в bScissorRectValid значение bScissorRectValid && ScissorRect.right <= (LONG)FMath::RoundFromZero(Viewport.TopLeftX + Viewport.Width)
310 Записывает в bScissorRectValid значение bScissorRectValid && ScissorRect.bottom <= (LONG)FMath::RoundFromZero(Viewport.TopLeftY + Viewport.Height)
311 Записывает в bScissorRectValid значение bScissorRectValid && ScissorRect.left <= ScissorRect.right && ScissorRect.top <= ScissorRect.bottom
313 Вызывает ensureMsgf(bScissorRectValid, TEXT("Scissor invalid with current Viewport. Scissor: [left:%li, top:%li, right:%li, bottom:%li]. Viewport: [left:%.2f, top:%.2f, right:%.2f, bottom:%.2f]") , ScissorRect.left , ScissorRect.top , ScissorRect.right , ScissorRect.bottom , Viewport.TopLeftX , Viewport.TopLeftY , Viewport.TopLeftX + Viewport.Width , Viewport.TopLeftY + Viewport.Height)
```

