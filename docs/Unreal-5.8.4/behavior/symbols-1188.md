# Записи 1187001–1188000

[По модулям](README.md) · [Предыдущий том](symbols-1187.md) · [Следующий том](symbols-1189.md)

<a id="sym-1187001"></a>

## UE::FIoQueue::Dequeue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 317 · prototype

```
FIoFileBlockRequest * UE::FIoQueue::Dequeue()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186902)

<a id="sym-1187002"></a>

## UE::FIoQueue::Peek

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 318 · prototype

```
FIoFileBlockRequest * UE::FIoQueue::Peek()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186903)

<a id="sym-1187003"></a>

## UE::FIoQueue::Reprioritize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 319 · prototype

```
void UE::FIoQueue::Reprioritize()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186904)

<a id="sym-1187004"></a>

## UE::FIoQueue::ReprioritizeCancelled

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 320 · function

```
void UE::FIoQueue::ReprioritizeCancelled()
```

Выполняет присваивание bReprioritizeCancelled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–320

```
320 Записывает в bReprioritizeCancelled значение true
```

<a id="sym-1187005"></a>

## UE::FIoQueue::SortByOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 321 · function

```
void UE::FIoQueue::SortByOffset(bool bValue)
```

Выполняет присваивание bSortByOffset из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–321

```
321 Записывает в bSortByOffset значение bValue
```

<a id="sym-1187006"></a>

## UE::FIoQueue::Lock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 323 · function

```
void UE::FIoQueue::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–323

```
323 Вызывает Mutex.Lock()
```

<a id="sym-1187007"></a>

## UE::FIoQueue::Unlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 324 · function

```
void UE::FIoQueue::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 324–324

```
324 Вызывает Mutex.Unlock()
```

<a id="sym-1187008"></a>

## UE::FIoQueue::AddToPrioQueue

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 327 · prototype

```
void UE::FIoQueue::AddToPrioQueue(FIoFileBlockRequest & Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186906)

<a id="sym-1187009"></a>

## UE::FIoQueue::GetByOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 328 · prototype

```
FIoFileBlockRequest * UE::FIoQueue::GetByOffset(bool bDequeue)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186907)

<a id="sym-1187010"></a>

## UE::FIoQueue::GetByOffset

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 329 · prototype

```
FIoFileBlockRequest * UE::FIoQueue::GetByOffset(FPrioQueue & PrioQueue,bool bDequeue)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186908)

<a id="sym-1187011"></a>

## UE::FIoQueue::GetCancelled

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 330 · prototype

```
FIoFileBlockRequest * UE::FIoQueue::GetCancelled(bool bDequeue)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186909)

<a id="sym-1187012"></a>

## UE::FIoFileBlockMemoryPool::FIoFileBlockMemoryPool

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 346 · prototype

```
UE::FIoFileBlockMemoryPool::FIoFileBlockMemoryPool(FPlatformIoDispatcherStats & InStats)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186911)

<a id="sym-1187013"></a>

## UE::FIoFileBlockMemoryPool::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 347 · prototype

```
void UE::FIoFileBlockMemoryPool::Initialize(uint32 FileBlockSize,uint32 PoolSize,uint32 Alignment=4096)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186912)

<a id="sym-1187014"></a>

## UE::FIoFileBlockMemoryPool::Alloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 348 · prototype

```
void * UE::FIoFileBlockMemoryPool::Alloc(FIoBufferHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186913)

<a id="sym-1187015"></a>

## UE::FIoFileBlockMemoryPool::Free

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 349 · prototype

```
bool UE::FIoFileBlockMemoryPool::Free(FIoBufferHandle & Handle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186914)

<a id="sym-1187016"></a>

## UE::FIoFileBlockMemoryPool::AddRef

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 350 · prototype

```
void UE::FIoFileBlockMemoryPool::AddRef(FIoBufferHandle Handle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186915)

<a id="sym-1187017"></a>

## UE::FIoFileBlockMemoryPool::FDeleteByFree::operator ()

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 356 · function

```
void UE::FIoFileBlockMemoryPool::FDeleteByFree::operator ()(void * Ptr) const
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1187018"></a>

## UE::FIoChunkBlockMemoryPool::FIoChunkBlockMemoryPool

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 382 · prototype

```
UE::FIoChunkBlockMemoryPool::FIoChunkBlockMemoryPool()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186916)

<a id="sym-1187019"></a>

## UE::FIoChunkBlockMemoryPool::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 383 · prototype

```
void UE::FIoChunkBlockMemoryPool::Initialize(uint32 MaxBlockCount,uint32 DefaultBlockSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186917)

<a id="sym-1187020"></a>

## UE::FIoChunkBlockMemoryPool::Alloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 384 · prototype

```
void * UE::FIoChunkBlockMemoryPool::Alloc(uint32 BlockSize,FIoBufferHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186918)

<a id="sym-1187021"></a>

## UE::FIoChunkBlockMemoryPool::Realloc

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 385 · prototype

```
void * UE::FIoChunkBlockMemoryPool::Realloc(FIoBufferHandle Handle,uint32 BlockSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186919)

<a id="sym-1187022"></a>

## UE::FIoChunkBlockMemoryPool::Free

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 386 · prototype

```
void UE::FIoChunkBlockMemoryPool::Free(FIoBufferHandle & Handle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186920)

<a id="sym-1187023"></a>

## UE::FIoChunkBlockMemoryPool::IsEmpty

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 387 · function

```
bool UE::FIoChunkBlockMemoryPool::IsEmpty() const
```

Результат определяет оператор == для левого операнда FreeBlock и правого операнда nullptr.

AST · строки 387–387

```
387 Возвращает FreeBlock == nullptr
```

<a id="sym-1187024"></a>

## UE::FIoFileBlockCache::FIoFileBlockCache

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 406 · prototype

```
UE::FIoFileBlockCache::FIoFileBlockCache(FPlatformIoDispatcherStats & Stats)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186921)

<a id="sym-1187025"></a>

## UE::FIoFileBlockCache::~FIoFileBlockCache

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 407 · prototype

```
UE::FIoFileBlockCache::~FIoFileBlockCache()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186922)

<a id="sym-1187026"></a>

## UE::FIoFileBlockCache::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 409 · prototype

```
void UE::FIoFileBlockCache::Initialize(uint64 CacheBlockSize,uint64 CacheSize)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186923)

<a id="sym-1187027"></a>

## UE::FIoFileBlockCache::Get

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 410 · prototype

```
bool UE::FIoFileBlockCache::Get(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186924)

<a id="sym-1187028"></a>

## UE::FIoFileBlockCache::Put

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 411 · prototype

```
void UE::FIoFileBlockCache::Put(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186925)

<a id="sym-1187029"></a>

## UE::FPlatformIoDispatcherRequestMgr::FPlatformIoDispatcherRequestMgr

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 434 · prototype

```
UE::FPlatformIoDispatcherRequestMgr::FPlatformIoDispatcherRequestMgr()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186926)

<a id="sym-1187030"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateScatterGatherRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 435 · prototype

```
FIoPlatformReadRequest & UE::FPlatformIoDispatcherRequestMgr::CreateScatterGatherRequest(FIoFileReadRequestCompleted && OnCompleted,FIoBuffer & Dst,uint64 DstSize,void * UserData,uint32 FileId)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186927)

<a id="sym-1187031"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateDirectReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 441 · prototype

```
FIoPlatformReadRequest & UE::FPlatformIoDispatcherRequestMgr::CreateDirectReadRequest(FIoFileReadRequestCompleted && OnCompleted,FIoBuffer & Dst,uint64 DstSize,uint64 FileOffset,void * UserData)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186928)

<a id="sym-1187032"></a>

## UE::FPlatformIoDispatcherRequestMgr::TryCancelReadRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 447 · prototype

```
bool UE::FPlatformIoDispatcherRequestMgr::TryCancelReadRequest(FIoPlatformReadRequest & ReadRequest,bool & bAnyBlockCancelled)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186929)

<a id="sym-1187033"></a>

## UE::FPlatformIoDispatcherRequestMgr::TryCancelAllReadRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 448 · prototype

```
bool UE::FPlatformIoDispatcherRequestMgr::TryCancelAllReadRequests(FIoFileHandle FileHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186930)

<a id="sym-1187034"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 449 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoPlatformReadRequest & ReadRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186931)

<a id="sym-1187035"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetOrCreateFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 450 · prototype

```
FIoFileBlockRequest & UE::FPlatformIoDispatcherRequestMgr::GetOrCreateFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoBlockKey BlockKey,bool & bCreated)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186932)

<a id="sym-1187036"></a>

## UE::FPlatformIoDispatcherRequestMgr::CreateFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 451 · prototype

```
FIoFileBlockRequest & UE::FPlatformIoDispatcherRequestMgr::CreateFileBlockRequest()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186933)

<a id="sym-1187037"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 452 · prototype

```
FIoFileBlockRequest * UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequest(FIoBlockKey BlockKey)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186934)

<a id="sym-1187038"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 453 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::GetFileBlockRequests(FIoPlatformReadRequest & ReadRequest,FTempArray<FIoFileBlockRequest * > & OutRequests)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186935)

<a id="sym-1187039"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 454 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186936)

<a id="sym-1187040"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 455 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::AddFileBlockRequest(FIoPlatformReadRequest & ReadRequest,FIoBlockKey FileBlockKey)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186937)

<a id="sym-1187041"></a>

## UE::FPlatformIoDispatcherRequestMgr::GetOrCreateEncodedBlockRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 456 · prototype

```
FIoEncodedBlockRequest & UE::FPlatformIoDispatcherRequestMgr::GetOrCreateEncodedBlockRequest(FIoBlockKey BlockKey,bool & bCreated)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186938)

<a id="sym-1187042"></a>

## UE::FPlatformIoDispatcherRequestMgr::Remove

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 457 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::Remove(FIoEncodedBlockRequest & Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186939)

<a id="sym-1187043"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 458 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoFileBlockRequest & Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186940)

<a id="sym-1187044"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 459 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoEncodedBlockRequest & Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186941)

<a id="sym-1187045"></a>

## UE::FPlatformIoDispatcherRequestMgr::Destroy

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 460 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::Destroy(FIoFileBlockLink * Link)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186942)

<a id="sym-1187046"></a>

## UE::FPlatformIoDispatcherRequestMgr::Lock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 462 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 462–462

```
462 Вызывает Mutex.Lock()
```

<a id="sym-1187047"></a>

## UE::FPlatformIoDispatcherRequestMgr::Unlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 463 · function

```
void UE::FPlatformIoDispatcherRequestMgr::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 463–463

```
463 Вызывает Mutex.Unlock()
```

<a id="sym-1187048"></a>

## UE::FPlatformIoDispatcherRequestMgr::AddToLink

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 466 · prototype

```
void UE::FPlatformIoDispatcherRequestMgr::AddToLink(FIoFileBlockLink * Link,FIoBlockKey FileBlockKey)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186943)

<a id="sym-1187049"></a>

## UE::FPlatformIoDispatcherBase::~FPlatformIoDispatcherBase

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 499 · prototype

```
UE::FPlatformIoDispatcherBase::~FPlatformIoDispatcherBase()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186951)

<a id="sym-1187050"></a>

## UE::FPlatformIoDispatcherBase::Init

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 502 · prototype

```
bool UE::FPlatformIoDispatcherBase::Init()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186952)

Комментарий исходника

```
FRunnable
```

<a id="sym-1187051"></a>

## UE::FPlatformIoDispatcherBase::Run

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 503 · prototype

```
uint32 UE::FPlatformIoDispatcherBase::Run()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186953)

<a id="sym-1187052"></a>

## UE::FPlatformIoDispatcherBase::Stop

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 504 · prototype

```
void UE::FPlatformIoDispatcherBase::Stop()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186954)

<a id="sym-1187053"></a>

## UE::FPlatformIoDispatcherBase::Initialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 507 · prototype

```
FIoStatus UE::FPlatformIoDispatcherBase::Initialize()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186955)

Комментарий исходника

```
IIoPlatformFile
```

<a id="sym-1187054"></a>

## UE::FPlatformIoDispatcherBase::ScatterGather

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 508 · prototype

```
FIoFileReadRequest UE::FPlatformIoDispatcherBase::ScatterGather(FIoScatterGatherRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186956)

<a id="sym-1187055"></a>

## UE::FPlatformIoDispatcherBase::ReadDirect

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 509 · prototype

```
FIoFileReadRequest UE::FPlatformIoDispatcherBase::ReadDirect(FIoDirectReadRequestParams && Params,FIoFileReadRequestCompleted && OnCompleted)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186957)

<a id="sym-1187056"></a>

## UE::FPlatformIoDispatcherBase::Tick

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 510 · function

```
bool UE::FPlatformIoDispatcherBase::Tick()
```

AST · строки 510–510

```
510 Вызывает ensure(!bMultithreaded)
510 Возвращает false
```

<a id="sym-1187057"></a>

## UE::FPlatformIoDispatcherBase::UpdatePriority

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 511 · prototype

```
void UE::FPlatformIoDispatcherBase::UpdatePriority(FIoFileReadRequest Request,int32 NewPriority)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186960)

<a id="sym-1187058"></a>

## UE::FPlatformIoDispatcherBase::CancelRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 512 · prototype

```
void UE::FPlatformIoDispatcherBase::CancelRequest(FIoFileReadRequest Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186958)

<a id="sym-1187059"></a>

## UE::FPlatformIoDispatcherBase::CancelAllRequests

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 513 · prototype

```
void UE::FPlatformIoDispatcherBase::CancelAllRequests(FIoFileHandle FileHandle)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186959)

<a id="sym-1187060"></a>

## UE::FPlatformIoDispatcherBase::DeleteRequest

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 514 · prototype

```
void UE::FPlatformIoDispatcherBase::DeleteRequest(FIoFileReadRequest Request)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186961)

<a id="sym-1187061"></a>

## UE::FPlatformIoDispatcherBase::FPlatformIoDispatcherBase

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 517 · prototype

```
UE::FPlatformIoDispatcherBase::FPlatformIoDispatcherBase(FPlatformIoDispatcherCreateParams && Params)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186950)

<a id="sym-1187062"></a>

## UE::FPlatformIoDispatcherBase::OnInitialize

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 518 · prototype

```
FIoStatus UE::FPlatformIoDispatcherBase::OnInitialize()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186962)

<a id="sym-1187063"></a>

## UE::FPlatformIoDispatcherBase::OnIoThreadEntry

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 519 · prototype

```
uint32 UE::FPlatformIoDispatcherBase::OnIoThreadEntry()
```

Явное объявление · строки 519–519

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1187064"></a>

## UE::FPlatformIoDispatcherBase::OnWakeUp

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 520 · prototype

```
void UE::FPlatformIoDispatcherBase::OnWakeUp()
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1187065"></a>

## UE::FPlatformIoDispatcherBase::GetPlatformFileInfo

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 521 · prototype

```
FIoPlatformFileInfo UE::FPlatformIoDispatcherBase::GetPlatformFileInfo(FIoFileHandle FileHandle)
```

Явное объявление · строки 521–521

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1187066"></a>

## UE::FPlatformIoDispatcherBase::GetNextFileId

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 523 · prototype

```
uint32 UE::FPlatformIoDispatcherBase::GetNextFileId()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186963)

<a id="sym-1187067"></a>

## UE::FPlatformIoDispatcherBase::EnqueueCompletedFileBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 525 · prototype

```
void UE::FPlatformIoDispatcherBase::EnqueueCompletedFileBlock(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186964)

<a id="sym-1187068"></a>

## UE::FPlatformIoDispatcherBase::CompleteFileBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 526 · prototype

```
void UE::FPlatformIoDispatcherBase::CompleteFileBlock(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186965)

<a id="sym-1187069"></a>

## UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 527 · prototype

```
void UE::FPlatformIoDispatcherBase::EnqueueBlockToDecode(FIoEncodedBlockRequest & EncodedBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186966)

<a id="sym-1187070"></a>

## UE::FPlatformIoDispatcherBase::ProcessDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 528 · prototype

```
void UE::FPlatformIoDispatcherBase::ProcessDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest,FIoChunkBlockDecodeResult && DecodeResult,FIoChunkBlockDecodeRequest & NextDecodeRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186968)

<a id="sym-1187071"></a>

## UE::FPlatformIoDispatcherBase::ScatterDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 529 · prototype

```
void UE::FPlatformIoDispatcherBase::ScatterDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186969)

<a id="sym-1187072"></a>

## UE::FPlatformIoDispatcherBase::CompleteDecodedBlock

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 530 · prototype

```
void UE::FPlatformIoDispatcherBase::CompleteDecodedBlock(FIoEncodedBlockRequest & EncodedBlockRequest,FIoPlatformReadRequestList & OutCompletedReadRequests)
```

[Разбор связанной реализации](symbols-1187.md#sym-1186970)

<a id="sym-1187073"></a>

## UE::FPlatformIoDispatcherBase::ProcessCompletedFileBlocks

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 532 · prototype

```
bool UE::FPlatformIoDispatcherBase::ProcessCompletedFileBlocks()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186971)

<a id="sym-1187074"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocksToDecode

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 533 · prototype

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocksToDecode()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186972)

<a id="sym-1187075"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocksToComplete

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 534 · prototype

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocksToComplete()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186973)

<a id="sym-1187076"></a>

## UE::FPlatformIoDispatcherBase::ProcessBlocks

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherBase.h, строка 535 · prototype

```
bool UE::FPlatformIoDispatcherBase::ProcessBlocks()
```

[Разбор связанной реализации](symbols-1187.md#sym-1186974)

<a id="sym-1187077"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 10 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued(FIoFileBlockRequest & FileBlockRequest)
```

Передаёт управление Stats.OnReadRequestsQueued с аргументами FileBlockRequest.Size, 1. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Stats.OnReadRequestsQueued(FileBlockRequest.Size, 1)
```

<a id="sym-1187078"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 15 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1187079"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 19 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 19–22

```
21 Вызывает Stats.OnFilesystemReadStarted(FileBlockRequest.FileHandle.Value(), FileBlockRequest.FileOffset, FileBlockRequest.Size)
```

<a id="sym-1187080"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 24 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 24–27

```
26 Вызывает Stats.OnFilesystemReadCompleted(FileBlockRequest.FileHandle.Value(), FileBlockRequest.FileOffset, FileBlockRequest.Size)
```

<a id="sym-1187081"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 29 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCompleted(FIoFileBlockRequest & FileBlockRequest)
```

Передаёт управление Stats.OnReadRequestsCompleted с аргументами FileBlockRequest.Size, 1. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Stats.OnReadRequestsCompleted(FileBlockRequest.Size, 1)
```

<a id="sym-1187082"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 34 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated(uint32 Size)
```

Передаёт управление Stats.OnBufferAllocated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Stats.OnBufferAllocated()
```

<a id="sym-1187083"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 39 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed(uint32 Size)
```

Передаёт управление Stats.OnBufferReleased без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Stats.OnBufferReleased()
```

<a id="sym-1187084"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 44 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit(uint64 Size)
```

Передаёт управление Stats.OnBlockCacheHit с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Stats.OnBlockCacheHit(Size)
```

<a id="sym-1187085"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 49 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss(uint64 Size)
```

Передаёт управление Stats.OnBlockCacheMiss с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Stats.OnBlockCacheMiss(Size)
```

<a id="sym-1187086"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 54 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore(uint64 Size)
```

Передаёт управление Stats.OnBlockCacheStore с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Stats.OnBlockCacheStore(Size)
```

<a id="sym-1187087"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 59 · function

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued(FIoEncodedBlockRequest & EncodedBlockRequest)
```

Передаёт управление Stats.OnDecompressQueued с аргументами EncodedBlockRequest.BlockCompressedSize, EncodedBlockRequest.BlockUncompressedSize. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Stats.OnDecompressQueued(EncodedBlockRequest.BlockCompressedSize, EncodedBlockRequest.BlockUncompressedSize)
```

<a id="sym-1187088"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 64 · function

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted(FIoEncodedBlockRequest & EncodedBlockRequest)
```

Передаёт управление Stats.OnDecompressComplete с аргументами EncodedBlockRequest.BlockCompressedSize, EncodedBlockRequest.BlockUncompressedSize. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Stats.OnDecompressComplete(EncodedBlockRequest.BlockCompressedSize, EncodedBlockRequest.BlockUncompressedSize)
```

<a id="sym-1187089"></a>

## UE::FPlatformIoDispatcherStats::OnBytesScattered

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.cpp, строка 69 · function

```
void UE::FPlatformIoDispatcherStats::OnBytesScattered(int64 BytesScattered)
```

Передаёт управление Stats.OnBytesScattered с аргументами BytesScattered. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Stats.OnBytesScattered(BytesScattered)
```

<a id="sym-1187090"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 20 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187077)

<a id="sym-1187091"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 21 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187078)

<a id="sym-1187092"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 22 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187079)

<a id="sym-1187093"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 23 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187080)

<a id="sym-1187094"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 24 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCompleted(FIoFileBlockRequest & FileBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187081)

<a id="sym-1187095"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 25 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated(uint32 Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187082)

<a id="sym-1187096"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 26 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed(uint32 Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187083)

<a id="sym-1187097"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 27 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit(uint64 Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187084)

<a id="sym-1187098"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 28 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss(uint64 Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187085)

<a id="sym-1187099"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 29 · prototype

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore(uint64 Size)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187086)

<a id="sym-1187100"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 30 · prototype

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued(FIoEncodedBlockRequest & EncodedBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187087)

<a id="sym-1187101"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 31 · prototype

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted(FIoEncodedBlockRequest & EncodedBlockRequest)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187088)

<a id="sym-1187102"></a>

## UE::FPlatformIoDispatcherStats::OnBytesScattered

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 32 · prototype

```
void UE::FPlatformIoDispatcherStats::OnBytesScattered(int64 BytesScattered)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187089)

<a id="sym-1187103"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 43 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestEnqueued(FIoFileBlockRequest & FileBlockRequest)
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1187104"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 44 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockRequestDequeued(FIoFileBlockRequest & FileBlockRequest)
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1187105"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 45 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadStarted(FIoFileBlockRequest & FileBlockRequest)
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1187106"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 46 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockReadCompleted(FIoFileBlockRequest & FileBlockRequest)
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1187107"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 47 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCompleted(FIoFileBlockRequest & FileBlockRequest)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1187108"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 48 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryAllocated(uint32 Size)
```

Границы Ctags · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1187109"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 49 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockMemoryFreed(uint32 Size)
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1187110"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 50 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheHit(uint64 Size)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1187111"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 51 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheMiss(uint64 Size)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1187112"></a>

## UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 52 · function

```
void UE::FPlatformIoDispatcherStats::OnFileBlockCacheStore(uint64 Size)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1187113"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 53 · function

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestEnqueued(FIoEncodedBlockRequest & EncodedBlockRequest)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1187114"></a>

## UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 54 · function

```
void UE::FPlatformIoDispatcherStats::OnDecodeRequestCompleted(FIoEncodedBlockRequest & EncodedBlockRequest)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1187115"></a>

## UE::FPlatformIoDispatcherStats::OnBytesScattered

Source/Runtime/Core/Internal/IO/PlatformIoDispatcherStats.h, строка 55 · function

```
void UE::FPlatformIoDispatcherStats::OnBytesScattered(int64 BytesScattered)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1187116"></a>

## FInstrumentationSafeWinAllocator::Alloc

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 20 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * FInstrumentationSafeWinAllocator::Alloc(SIZE_T Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-1195.md#sym-1194682)

<a id="sym-1187117"></a>

## FInstrumentationSafeWinAllocator::Free

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 21 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void FInstrumentationSafeWinAllocator::Free(void * Data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 56](symbols-1195.md#sym-1194682)

<a id="sym-1187118"></a>

## FInstrumentationSafeWinAllocator::AllocWithGuards

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 22 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * FInstrumentationSafeWinAllocator::AllocWithGuards(SIZE_T Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187119"></a>

## FInstrumentationSafeWinAllocator::FreeWithGuards

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 23 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void FInstrumentationSafeWinAllocator::FreeWithGuards(void * Data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 600](symbols-1188.md#sym-1187263)

<a id="sym-1187120"></a>

## FInstrumentationSafeWinAllocator::Realloc

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 24 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * FInstrumentationSafeWinAllocator::Realloc(void * Data,SIZE_T Size,SIZE_T PreviousSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187121"></a>

## TInstrumentationSafeMallocAllocator::Realloc

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 52 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * TInstrumentationSafeMallocAllocator::Realloc(void * Data,SIZE_T Size,SIZE_T PreviousSize)
```

Возвращает результат realloc с аргументами Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает realloc(Data, Size)
```

<a id="sym-1187122"></a>

## TInstrumentationSafeMallocAllocator::Free

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 56 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void TInstrumentationSafeMallocAllocator::Free(void * Data)
```

Возвращает результат free с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает free(Data)
```

<a id="sym-1187123"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 81 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TInstrumentationSafeAllocator::ForAnyElementType::ForAnyElementType()
```

Границы Ctags · строки 81–84

```
83 Пустое тело функции.
```

<a id="sym-1187124"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 93 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void TInstrumentationSafeAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 93–102

```
95 Если (Data)
97   Вызывает TBaseAllocator::Free(Data)
100 Записывает в Data значение Other.Data
101 Записывает в Other.Data значение nullptr
```

<a id="sym-1187125"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 105 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TInstrumentationSafeAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 105–111

```
107 Если (Data)
109   Вызывает TBaseAllocator::Free(Data)
```

<a id="sym-1187126"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 114 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * TInstrumentationSafeAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 114–117

```
116 Возвращает Data
```

<a id="sym-1187127"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 119 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void TInstrumentationSafeAllocator::ForAnyElementType::ResizeAllocation(SizeType PreviousNumElements,SizeType NumElements,SIZE_T NumBytesPerElement)
```

AST · строки 119–143

```
122 Если (Data || NumElements)
124   Операция — static_assert(sizeof(SizeType) <= sizeof(SIZE_T), "SIZE_T is expected to handle all possible sizes");
127   Объявляет — bool bInvalidResize = NumElements < 0 || NumBytesPerElement < 1 || NumBytesPerElement >(SIZE_T)MAX_int32;
128   Если (sizeof(SizeType) == sizeof(SIZE_T))
130     Записывает в bInvalidResize значение bInvalidResize || (SIZE_T)(USizeType)NumElements > (SIZE_T)TNumericLimits<SizeType>::Max() / NumBytesPerElement
132   Если (UNLIKELY(bInvalidResize))
134     Вызывает UE::Core::Private::OnInvalidSizedHeapAllocatorNum(IndexSize, NumElements, NumBytesPerElement)
137   Записывает в Data значение TBaseAllocator::Realloc(Data, NumElements * NumBytesPerElement, PreviousNumElements * NumBytesPerElement)
138   Если (NumElements)
140     Вызывает checkSlow(Data)
```

<a id="sym-1187128"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 144 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NumElements,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NumElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает DefaultCalculateSlackReserve(NumElements, NumBytesPerElement, true)
```

<a id="sym-1187129"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 148 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NumElements,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 148–151

```
150 Возвращает DefaultCalculateSlackReserve(NumElements, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1187130"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 152 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NumElements,SizeType NumAllocatedElements,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NumElements, NumAllocatedElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает DefaultCalculateSlackShrink(NumElements, NumAllocatedElements, NumBytesPerElement, true)
```

<a id="sym-1187131"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 156 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NumElements,SizeType NumAllocatedElements,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 156–159

```
158 Возвращает DefaultCalculateSlackShrink(NumElements, NumAllocatedElements, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1187132"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 160 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NumElements,SizeType NumAllocatedElements,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NumElements, NumAllocatedElements, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает DefaultCalculateSlackGrow(NumElements, NumAllocatedElements, NumBytesPerElement, true)
```

<a id="sym-1187133"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 164 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NumElements,SizeType NumAllocatedElements,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 164–167

```
166 Возвращает DefaultCalculateSlackGrow(NumElements, NumAllocatedElements, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1187134"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 169 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SIZE_T TInstrumentationSafeAllocator::ForAnyElementType::GetAllocatedSize(SizeType NumAllocatedElements,SIZE_T NumBytesPerElement) const
```

AST · строки 169–172

```
171 Возвращает NumAllocatedElements * NumBytesPerElement
```

<a id="sym-1187135"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 174 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool TInstrumentationSafeAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 174–177

```
176 Возвращает !!Data
```

<a id="sym-1187136"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 179 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SizeType TInstrumentationSafeAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 179–182

```
181 Возвращает 0
```

<a id="sym-1187137"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 185 · prototype

```
TInstrumentationSafeAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187138"></a>

## TInstrumentationSafeAllocator::ForAnyElementType::operator =

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 186 · prototype

```
ForAnyElementType & TInstrumentationSafeAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187139"></a>

## TInstrumentationSafeAllocator::ForElementType::ForElementType

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 197 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES TInstrumentationSafeAllocator::ForElementType::ForElementType()
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-1187140"></a>

## TInstrumentationSafeAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 201 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES ElementType * TInstrumentationSafeAllocator::ForElementType::GetAllocation() const
```

AST · строки 201–204

```
203 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1187141"></a>

## TInstrumentationSafeSparseSetAllocator::GetNumberOfHashBuckets

Source/Runtime/Core/Internal/Instrumentation/Containers.h, строка 225 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 TInstrumentationSafeSparseSetAllocator::GetNumberOfHashBuckets(uint32 NumHashedElements)
```

AST · строки 225–233

```
227 Если (NumHashedElements >= MinNumberOfHashedElements)
229   Возвращает FPlatformMath::RoundUpToPowerOfTwo(NumHashedElements / AverageNumberOfElementsPerHashBucket + BaseNumberOfHashBuckets)
232 Возвращает 1
```

<a id="sym-1187142"></a>

## DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 20 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FMountOperationPak,EMountOperation,const TCHAR *,int32)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Delegate to indicate that a pakfile has been mounted/unmounted
```

<a id="sym-1187143"></a>

## FMountedPakInfo::FMountedPakInfo

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 24 · prototype

```
FMountedPakInfo::FMountedPakInfo()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1187144"></a>

## FMountedPakInfo::FMountedPakInfo

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 25 · function

```
FMountedPakInfo::FMountedPakInfo(const IPakFile * InPakFile,int32 InOrder)
```

AST · строки 25–28

```
26 Инициализирует — : PakFile(InPakFile) , Order(InOrder)
28 Пустое тело функции.
```

<a id="sym-1187145"></a>

## FMountedPakInfo::~FMountedPakInfo

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 30 · prototype

```
FMountedPakInfo::~FMountedPakInfo()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1187146"></a>

## FCoreInternalDelegates::GetOnPakMountOperation

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 41 · prototype

```
FMountOperationPak & FCoreInternalDelegates::GetOnPakMountOperation()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199106)

Комментарий исходника

```
Callback to prompt the pak system to unmount a pak file.
```

<a id="sym-1187147"></a>

## FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate

Source/Runtime/Core/Internal/Misc/CoreDelegatesInternal.h, строка 43 · prototype

```
FCurrentlyMountedPaksDelegate & FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199107)

<a id="sym-1187148"></a>

## UE::FEncryptionKeyManager::FEncryptionKeyManager

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 21 · prototype

```
UE::FEncryptionKeyManager::FEncryptionKeyManager(const FEncryptionKeyManager &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1187149"></a>

## UE::FEncryptionKeyManager::FEncryptionKeyManager

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 22 · prototype

```
UE::FEncryptionKeyManager::FEncryptionKeyManager(FEncryptionKeyManager &&)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1187150"></a>

## UE::FEncryptionKeyManager::operator =

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 23 · prototype

```
FEncryptionKeyManager & UE::FEncryptionKeyManager::operator =(const FEncryptionKeyManager &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187151"></a>

## UE::FEncryptionKeyManager::operator =

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 24 · prototype

```
FEncryptionKeyManager & UE::FEncryptionKeyManager::operator =(FEncryptionKeyManager &&)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187152"></a>

## UE::FEncryptionKeyManager::~FEncryptionKeyManager

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 25 · prototype

```
UE_API UE::FEncryptionKeyManager::~FEncryptionKeyManager()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199448)

<a id="sym-1187153"></a>

## UE::FEncryptionKeyManager::ContainsKey

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 28 · prototype

```
UE_API bool UE::FEncryptionKeyManager::ContainsKey(const FGuid & Id) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199449)

Комментарий исходника

```
Returns whether the specified encrypton key exist or not.
```

<a id="sym-1187154"></a>

## UE::FEncryptionKeyManager::AddKey

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 30 · prototype

```
UE_API void UE::FEncryptionKeyManager::AddKey(const FGuid & Id,const FAES::FAESKey & Key)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199450)

Комментарий исходника

```
Add a new encryption key, ignored if the key already exist.
```

<a id="sym-1187155"></a>

## UE::FEncryptionKeyManager::TryGetKey

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 32 · prototype

```
UE_API bool UE::FEncryptionKeyManager::TryGetKey(const FGuid & Id,FAES::FAESKey & OutKey) const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199451)

Комментарий исходника

```
Try retrieve the encryption key for the specified key ID.
```

<a id="sym-1187156"></a>

## UE::FEncryptionKeyManager::GetAllKeys

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 34 · prototype

```
UE_API TMap<FGuid,FAES::FAESKey> UE::FEncryptionKeyManager::GetAllKeys() const
```

[Разбор связанной реализации](symbols-1200.md#sym-1199452)

Комментарий исходника

```
Returns a map of all available keys
```

<a id="sym-1187157"></a>

## UE::FEncryptionKeyManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 36 · prototype

```
UE::FEncryptionKeyManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FEncryptionKeyAddedDelegate,const FGuid &,const FAES::FAESKey &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FEncryptionKeyAddedDelegate,const FGuid &,const FAES::FAESKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1187158"></a>

## UE::FEncryptionKeyManager::OnKeyAdded

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 38 · function

```
FEncryptionKeyAddedDelegate & UE::FEncryptionKeyManager::OnKeyAdded()
```

Границы Ctags · строки 38–38

```
38 Возвращает KeyAdded
```

<a id="sym-1187159"></a>

## UE::FEncryptionKeyManager::Get

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 40 · prototype

```
UE_API FEncryptionKeyManager & UE::FEncryptionKeyManager::Get()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199453)

Комментарий исходника

```
Returns the single instance of the key manager.
```

<a id="sym-1187160"></a>

## UE::FEncryptionKeyManager::FEncryptionKeyManager

Source/Runtime/Core/Internal/Misc/EncryptionKeyManager.h, строка 43 · prototype

```
UE_API UE::FEncryptionKeyManager::FEncryptionKeyManager()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199447)

<a id="sym-1187161"></a>

## UE::Core::Private::FPlayInEditorLoadingScope::FPlayInEditorLoadingScope

Source/Runtime/Core/Internal/Misc/PlayInEditorLoadingScope.h, строка 13 · prototype

```
UE::Core::Private::FPlayInEditorLoadingScope::FPlayInEditorLoadingScope(int32 PlayInEditorID)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199225)

<a id="sym-1187162"></a>

## UE::Core::Private::FPlayInEditorLoadingScope::~FPlayInEditorLoadingScope

Source/Runtime/Core/Internal/Misc/PlayInEditorLoadingScope.h, строка 14 · prototype

```
UE::Core::Private::FPlayInEditorLoadingScope::~FPlayInEditorLoadingScope()
```

[Разбор связанной реализации](symbols-1200.md#sym-1199226)

<a id="sym-1187163"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRaceDetector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1187164"></a>

## UE::Sanitizer::RaceDetector::ShouldInstrument

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 18 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::ShouldInstrument(FContext & Context)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202080)

Комментарий исходника

```
Returns whether we should instrument depending on the current context state.
```

<a id="sym-1187165"></a>

## UE::Sanitizer::RaceDetector::GetThreadContext

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 20 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FContext * UE::Sanitizer::RaceDetector::GetThreadContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202082)

Комментарий исходника

```
Gets the current thread context, could be nullptr.
```

<a id="sym-1187166"></a>

## UE::Sanitizer::RaceDetector::FreeMemoryRange

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 22 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FreeMemoryRange(void * Ptr,uint64 Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202099)

Комментарий исходника

```
Hints the sanitizer that this memory range is being freed.
```

<a id="sym-1187167"></a>

## UE::Sanitizer::RaceDetector::EnsureCurrentContext

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 25 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FContext & UE::Sanitizer::RaceDetector::EnsureCurrentContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202154)

Комментарий исходника

```
Makes sure the current thread has a context and returns it.
```

<a id="sym-1187168"></a>

## UE::Sanitizer::RaceDetector::ReleaseCurrentContext

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 27 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::ReleaseCurrentContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202155)

Комментарий исходника

```
Releases the current thread context.
```

<a id="sym-1187169"></a>

## UE::Sanitizer::RaceDetector::GetSyncObject

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorInterface.h, строка 29 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FSyncObjectRef UE::Sanitizer::RaceDetector::GetSyncObject(FContext & Context,void * SyncAddr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202098)

Комментарий исходника

```
Returns a sync object for the given address, initialize one if there isn't one already.
```

<a id="sym-1187170"></a>

## UE::Sanitizer::RaceDetector::Platform::InitializePlatform

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 15 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::InitializePlatform()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202316)

Комментарий исходника

```
Performs any platform specific initialization.
```

<a id="sym-1187171"></a>

## UE::Sanitizer::RaceDetector::Platform::CleanupPlatform

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 17 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::CleanupPlatform()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202317)

Комментарий исходника

```
Performs any platform specific cleanup.
```

<a id="sym-1187172"></a>

## UE::Sanitizer::RaceDetector::Platform::InitShadowMemory

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 19 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::InitShadowMemory()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202299)

Комментарий исходника

```
Prepare address space of shadow memory
```

<a id="sym-1187173"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCommandLine

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 21 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES const TCHAR * UE::Sanitizer::RaceDetector::Platform::GetCommandLine()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202306)

Комментарий исходника

```
Returns the command line the process was started with.
```

<a id="sym-1187174"></a>

## UE::Sanitizer::RaceDetector::Platform::GetPageSize

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 23 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetPageSize()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202302)

Комментарий исходника

```
Returns the page size granularity.
```

<a id="sym-1187175"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryBase

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 26 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryBase()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202312)

Комментарий исходника

```
Returns the base address of the shadow memory address space.
Note: InitShadowMemory must have been called before, otherwise this is meaningless.
```

<a id="sym-1187176"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemorySize

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 29 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowMemorySize()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202313)

Комментарий исходника

```
Returns the size of the entire shadow memory address space.
Note: InitShadowMemory must have been called before, otherwise this is meaningless.
```

<a id="sym-1187177"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowClockBase

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 31 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::RaceDetector::Platform::GetShadowClockBase()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202314)

Комментарий исходника

```
Get the base of the shadow memory for clock banks.
```

<a id="sym-1187178"></a>

## UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryUsage

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 33 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::Platform::GetShadowMemoryUsage()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202315)

Комментарий исходника

```
Returns the number of bytes currently mapped in the shadow memory.
```

<a id="sym-1187179"></a>

## UE::Sanitizer::RaceDetector::Platform::IsShadowMemoryMapped

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 35 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsShadowMemoryMapped(UPTRINT Base,UPTRINT Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202305)

Комментарий исходника

```
Returns whether a particular range is already accessible in shadow memory.
```

<a id="sym-1187180"></a>

## UE::Sanitizer::RaceDetector::Platform::MapShadowMemory

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 37 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::MapShadowMemory(UPTRINT Base,UPTRINT Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202310)

Комментарий исходника

```
Maps a range in shadow memory so that it is safe to access.
```

<a id="sym-1187181"></a>

## UE::Sanitizer::RaceDetector::Platform::UnmapShadowMemory

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 39 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::UnmapShadowMemory()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202311)

Комментарий исходника

```
Unmaps the entire range of shadow memory.
```

<a id="sym-1187182"></a>

## UE::Sanitizer::RaceDetector::Platform::IsDebuggerPresent

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 41 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsDebuggerPresent()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202287)

Комментарий исходника

```
Returns whether a debugger is currently attached to our process.
```

<a id="sym-1187183"></a>

## UE::Sanitizer::RaceDetector::Platform::HasShadowMemoryMapped

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 43 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::HasShadowMemoryMapped()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202273)

Комментарий исходника

```
Returns whether there is any page currently mapped in shadow memory.
```

<a id="sym-1187184"></a>

## UE::Sanitizer::RaceDetector::Platform::HideFirstChanceExceptionInVisualStudio

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 45 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::HideFirstChanceExceptionInVisualStudio()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202279)

Комментарий исходника

```
Sends a hint to visual studio to hide first chance exception to reduce noise caused by shadow memory access.
```

<a id="sym-1187185"></a>

## UE::Sanitizer::RaceDetector::Platform::SleepMS

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 47 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SleepMS(uint32 Milliseconds)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202274)

Комментарий исходника

```
Sleeps for the given amount of milliseconds.
```

<a id="sym-1187186"></a>

## UE::Sanitizer::RaceDetector::Platform::CaptureStackBackTrace

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 49 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint16 UE::Sanitizer::RaceDetector::Platform::CaptureStackBackTrace(uint32 FrameToSkip,uint32 FrameToCapture,void ** Backtrace)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202307)

Комментарий исходника

```
Capture the current callstack.
```

<a id="sym-1187187"></a>

## UE::Sanitizer::RaceDetector::Platform::AllocTlsSlot

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 51 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 UE::Sanitizer::RaceDetector::Platform::AllocTlsSlot()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202284)

Комментарий исходника

```
Allocates a Tls index.
```

<a id="sym-1187188"></a>

## UE::Sanitizer::RaceDetector::Platform::FreeTlsSlot

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 53 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::FreeTlsSlot(uint32 Index)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202285)

Комментарий исходника

```
Releases a Tls index.
```

<a id="sym-1187189"></a>

## UE::Sanitizer::RaceDetector::Platform::GetTlsValue

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 55 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::Platform::GetTlsValue(uint32 Index)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202282)

Комментарий исходника

```
Gets the value of the Tls index for the current thread.
```

<a id="sym-1187190"></a>

## UE::Sanitizer::RaceDetector::Platform::SetTlsValue

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 57 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SetTlsValue(uint32 Index,void * Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202283)

Комментарий исходника

```
Sets the value of the Tls index for the current thread.
```

<a id="sym-1187191"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadId

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 59 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadId()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202281)

Комментарий исходника

```
Returns the current thread Id.
```

<a id="sym-1187192"></a>

## UE::Sanitizer::RaceDetector::Platform::PrepareTrampoline

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 62 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::PrepareTrampoline(void * PatchableFunctionAddress,void * TargetFunctionAddress,bool bUseRETBypass)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202275)

Комментарий исходника

```
Rewrites the patchable function prefix with the proper jmp to the target.
```

<a id="sym-1187193"></a>

## UE::Sanitizer::RaceDetector::Platform::CleanupTrampoline

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 64 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::CleanupTrampoline(void * PatchableFunctionAddress)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202276)

Комментарий исходника

```
Rewrites the patchable function prefix back to its original compiled NOPs.
```

<a id="sym-1187194"></a>

## UE::Sanitizer::RaceDetector::Platform::ActivateTrampoline

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 66 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ActivateTrampoline(void * PatchableFunctionAddress)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202277)

Комментарий исходника

```
Rewrites the 2 first bytes of the function to jump at the beginning of the prefix section.
```

<a id="sym-1187195"></a>

## UE::Sanitizer::RaceDetector::Platform::DeactivateTrampoline

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 68 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::DeactivateTrampoline(void * PatchableFunctionAddress,bool bUseRETBypass)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202278)

Комментарий исходника

```
Rewrites the 2 first bytes of the function to either do nothing or do an immediate return (RET bypass).
```

<a id="sym-1187196"></a>

## UE::Sanitizer::RaceDetector::Platform::FlushInstructionCache

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 70 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::FlushInstructionCache()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202280)

Комментарий исходника

```
This needs to be called after trampoline activation or deactivation to make sure it takes effect immediately.
```

<a id="sym-1187197"></a>

## UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadStackLimits

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 72 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::GetCurrentThreadStackLimits(void ** LowLimit,void ** HighLimit)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202288)

Комментарий исходника

```
Get the limits of the stack for the current thread.
```

<a id="sym-1187198"></a>

## UE::Sanitizer::RaceDetector::Platform::IsThreadAlive

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 74 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Platform::IsThreadAlive(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202289)

Комментарий исходника

```
Check if the thread id given is currently alive
```

<a id="sym-1187199"></a>

## UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceLight

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 76 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceLight()
```

Передаёт управление _ReadWriteBarrier без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает _ReadWriteBarrier()
```

<a id="sym-1187200"></a>

## UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceHeavy

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 83 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::AsymmetricThreadFenceHeavy()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202286)

Комментарий исходника

```
The function generates an interprocessor interrupt (IPI) to all processors that are part of the current process affinity.
It guarantees the visibility of write operations performed on one processor to the other processors.
```

<a id="sym-1187201"></a>

## UE::Sanitizer::RaceDetector::Platform::InitSyncObjectAllocator

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 87 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::InitSyncObjectAllocator(SIZE_T ReservedSize,SIZE_T CommitGranularity)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202291)

Комментарий исходника

```
Linear allocator for sync objects — reserves virtual address space, commits in chunks,
decommits the entire region in a single syscall on shadow reset.
```

<a id="sym-1187202"></a>

## UE::Sanitizer::RaceDetector::Platform::ShutdownSyncObjectAllocator

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 88 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::ShutdownSyncObjectAllocator()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202292)

<a id="sym-1187203"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAlloc

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 89 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAlloc(SIZE_T Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202293)

<a id="sym-1187204"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorReset

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 90 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorReset()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202294)

<a id="sym-1187205"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAddRef

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 91 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorAddRef()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202295)

<a id="sym-1187206"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorRelease

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 92 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorRelease()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202296)

<a id="sym-1187207"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetRefCount

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 93 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetRefCount()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202297)

<a id="sym-1187208"></a>

## UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetCommittedSize

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorPlatform.h, строка 94 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES SIZE_T UE::Sanitizer::RaceDetector::Platform::SyncObjectAllocatorGetCommittedSize()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202298)

<a id="sym-1187209"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::UE_NONCOPYABLE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 31 · prototype

```
UE::Sanitizer::RaceDetector::FRWSpinLock::UE_NONCOPYABLE(FRWSpinLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1187210"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::FRWSpinLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 33 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FRWSpinLock::FRWSpinLock()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1187211"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::TryWriteLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 35 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FRWSpinLock::TryWriteLock()
```

AST · строки 35–38

```
37 Возвращает FPlatformAtomics::InterlockedCompareExchange((volatile int32*)&Lock, UINT32_MAX, 0) == 0
```

<a id="sym-1187212"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::WriteLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 40 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FRWSpinLock::WriteLock()
```

AST · строки 40–50

```
42 Цикл с условием — while (!TryWriteLock())
45   Цикл с условием — while (Lock != 0)
47     Вызывает FPlatformProcess::Yield()
```

<a id="sym-1187213"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::WriteUnlock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 52 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FRWSpinLock::WriteUnlock()
```

Выполняет присваивание Lock из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в Lock значение 0
```

<a id="sym-1187214"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::TryReadLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 57 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FRWSpinLock::TryReadLock()
```

AST · строки 57–67

```
59 Объявляет — uint32 LocalValue = Lock;
61 Если (LocalValue >= UINT32_MAX - 1)
63   Возвращает false
66 Возвращает FPlatformAtomics::InterlockedCompareExchange((volatile int32*)&Lock, LocalValue + 1, LocalValue) == LocalValue
```

<a id="sym-1187215"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::ReadUnlock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 69 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FRWSpinLock::ReadUnlock()
```

AST · строки 69–72

```
71 Вызывает FPlatformAtomics::InterlockedDecrement((volatile int32*)&Lock)
```

<a id="sym-1187216"></a>

## UE::Sanitizer::RaceDetector::FRWSpinLock::ReadLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 74 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FRWSpinLock::ReadLock()
```

AST · строки 74–80

```
76 Цикл с условием — while (!TryReadLock())
78   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1187217"></a>

## UE::Sanitizer::RaceDetector::TReadScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 90 · prototype

```
UE::Sanitizer::RaceDetector::TReadScopeLock::UE_NONCOPYABLE(TReadScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1187218"></a>

## UE::Sanitizer::RaceDetector::TReadScopeLock::TReadScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 92 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TReadScopeLock::TReadScopeLock(MutexType & InMutex)
```

Передаёт управление Mutex.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 92–96

```
95 Вызывает Mutex.ReadLock()
```

<a id="sym-1187219"></a>

## UE::Sanitizer::RaceDetector::TReadScopeLock::~TReadScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 98 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TReadScopeLock::~TReadScopeLock()
```

Передаёт управление Mutex.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Mutex.ReadUnlock()
```

<a id="sym-1187220"></a>

## UE::Sanitizer::RaceDetector::TWriteScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 111 · prototype

```
UE::Sanitizer::RaceDetector::TWriteScopeLock::UE_NONCOPYABLE(TWriteScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1187221"></a>

## UE::Sanitizer::RaceDetector::TWriteScopeLock::TWriteScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 113 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TWriteScopeLock::TWriteScopeLock(MutexType & InMutex)
```

Передаёт управление Mutex.WriteLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 113–117

```
116 Вызывает Mutex.WriteLock()
```

<a id="sym-1187222"></a>

## UE::Sanitizer::RaceDetector::TWriteScopeLock::~TWriteScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 119 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TWriteScopeLock::~TWriteScopeLock()
```

Передаёт управление Mutex.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Mutex.WriteUnlock()
```

<a id="sym-1187223"></a>

## UE::Sanitizer::RaceDetector::TRWScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 138 · prototype

```
UE::Sanitizer::RaceDetector::TRWScopeLock::UE_NONCOPYABLE(TRWScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1187224"></a>

## UE::Sanitizer::RaceDetector::TRWScopeLock::TRWScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 140 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TRWScopeLock::TRWScopeLock(MutexType & InMutex,ERWScopeLockType InLockType)
```

Границы Ctags · строки 140–152

```
144 Если (LockType == ERWScopeLockType::SLT_ReadOnly)
146   Вызывает Mutex.ReadLock()
148 Иначе
150   Вызывает Mutex.WriteLock()
```

<a id="sym-1187225"></a>

## UE::Sanitizer::RaceDetector::TRWScopeLock::~TRWScopeLock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 154 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::TRWScopeLock::~TRWScopeLock()
```

AST · строки 154–164

```
156 Если (LockType == ERWScopeLockType::SLT_ReadOnly)
158   Вызывает Mutex.ReadUnlock()
160 Иначе
162   Вызывает Mutex.WriteUnlock()
```

<a id="sym-1187226"></a>

## UE::Sanitizer::RaceDetector::FClockBank::FClockBank

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 180 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FClockBank::FClockBank()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Reset()
```

<a id="sym-1187227"></a>

## UE::Sanitizer::RaceDetector::FClockBank::Acquire

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 185 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FClockBank::Acquire(FClockBank & Other,void * ReturnAddress)
```

AST · строки 185–195

```
187 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Clocks); ++Index)
189   Если (Other.Clocks[Index] > Clocks[Index])
191     Записывает в Clocks[Index] значение Other.Clocks[Index]
192     Записывает в Locations[Index] значение ReturnAddress
```

<a id="sym-1187228"></a>

## UE::Sanitizer::RaceDetector::FClockBank::Release

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 197 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FClockBank::Release(FClockBank & Other,void * ReturnAddress)
```

Передаёт управление Other.Acquire с аргументами *this, ReturnAddress. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает Other.Acquire(*this, ReturnAddress)
```

<a id="sym-1187229"></a>

## UE::Sanitizer::RaceDetector::FClockBank::AcquireRelease

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 202 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FClockBank::AcquireRelease(FClockBank & Other,void * ReturnAddress)
```

AST · строки 202–217

```
204 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Clocks); ++Index)
206   Если (Clocks[Index] > Other.Clocks[Index])
208     Записывает в Other.Clocks[Index] значение Clocks[Index]
209     Записывает в Other.Locations[Index] значение ReturnAddress
211   Иначе
211     Если (Other.Clocks[Index] > Clocks[Index])
213       Записывает в Clocks[Index] значение Other.Clocks[Index]
214       Записывает в Locations[Index] значение ReturnAddress
```

<a id="sym-1187230"></a>

## UE::Sanitizer::RaceDetector::FClockBank::Reset

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 219 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FClockBank::Reset()
```

AST · строки 219–223

```
221 Вызывает memset(Clocks, 0, sizeof(Clocks))
222 Вызывает memset(Locations, 0, sizeof(Locations))
```

<a id="sym-1187231"></a>

## UE::Sanitizer::RaceDetector::FClockBank::Get

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 225 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FClock & UE::Sanitizer::RaceDetector::FClockBank::Get(FContextId ContextId)
```

Возвращает результат индексирования Clocks значением ContextId. Проверка допустимости индекса внутри оператора [] зависит от типа Clocks.

Границы Ctags · строки 225–228

```
227 Возвращает Clocks[ContextId]
```

<a id="sym-1187232"></a>

## UE::Sanitizer::RaceDetector::FClockBank::GetLocation

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 230 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FCallstackLocation UE::Sanitizer::RaceDetector::FClockBank::GetLocation(FContextId ContextId)
```

Возвращает результат FCallstackLocation с аргументами &Locations[ContextId], 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает FCallstackLocation(&Locations[ContextId], 1)
```

<a id="sym-1187233"></a>

## UE::Sanitizer::RaceDetector::INSTRUMENTATION_ENUM_CLASS_FLAGS

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 255 · prototype

```
UE::Sanitizer::RaceDetector::INSTRUMENTATION_ENUM_CLASS_FLAGS(EMemoryAccessType)
```

[Одноимённые определения макроса](macros.md#macro-693)

<a id="sym-1187234"></a>

## UE::Sanitizer::RaceDetector::AccessTypeToString

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 257 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES const TCHAR * UE::Sanitizer::RaceDetector::AccessTypeToString(EMemoryAccessType AccessType)
```

AST · строки 257–273

```
259 Выбор ветви — switch (AccessType & ACCESS_TYPE_ATOMIC_READ_WRITE)
261   Ветка ACCESS_TYPE_READ
262     Возвращает TEXT("Read")
263   Ветка ACCESS_TYPE_WRITE
264     Возвращает TEXT("Write")
265   Ветка ACCESS_TYPE_ATOMIC_READ
266     Возвращает TEXT("AtomicRead")
267   Ветка ACCESS_TYPE_ATOMIC_WRITE
268     Возвращает TEXT("AtomicWrite")
269   Ветка ACCESS_TYPE_ATOMIC_READ_WRITE
270     Возвращает TEXT("AtomicReadWrite")
272 Возвращает TEXT("Unknown")
```

<a id="sym-1187235"></a>

## UE::Sanitizer::RaceDetector::IsReadMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 274 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::IsReadMemoryAccess(EMemoryAccessType AccessType)
```

Возвращает результат EnumHasAnyFlags с аргументами AccessType, EMemoryAccessType::ACCESS_TYPE_READ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает EnumHasAnyFlags(AccessType, EMemoryAccessType::ACCESS_TYPE_READ)
```

<a id="sym-1187236"></a>

## UE::Sanitizer::RaceDetector::IsWriteMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 278 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::IsWriteMemoryAccess(EMemoryAccessType AccessType)
```

Возвращает результат EnumHasAnyFlags с аргументами AccessType, EMemoryAccessType::ACCESS_TYPE_WRITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает EnumHasAnyFlags(AccessType, EMemoryAccessType::ACCESS_TYPE_WRITE)
```

<a id="sym-1187237"></a>

## UE::Sanitizer::RaceDetector::IsAtomicMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 282 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::IsAtomicMemoryAccess(EMemoryAccessType AccessType)
```

Возвращает результат EnumHasAnyFlags с аргументами AccessType, EMemoryAccessType::ACCESS_TYPE_ATOMIC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает EnumHasAnyFlags(AccessType, EMemoryAccessType::ACCESS_TYPE_ATOMIC)
```

<a id="sym-1187238"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 289 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess()
```

AST · строки 289–291

```
290 Пустое тело функции.
```

<a id="sym-1187239"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 295 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess(uint64 InRawValue)
```

Границы Ctags · строки 295–298

```
297 Пустое тело функции.
```

<a id="sym-1187240"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 300 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FMemoryAccess::FMemoryAccess(FContextId InContextId,FClock InClock,uint8 InOffset,uint8 InSize,EMemoryAccessType InAccessType,bool bInAlwaysReport)
```

AST · строки 300–312

```
306 Объявляет — const uint8 AccessValue = (uint8)(((1ull << InSize) - 1ull) << InOffset);
307 Если (bInAlwaysReport)
309   Обновляет InAccessType операцией |= с EMemoryAccessType::ACCESS_TYPE_ALWAYSREPORT
311 Записывает в RawValue значение (uint64)InAccessType << 48 | (uint64)AccessValue << 40 | (uint64)InContextId << 32 | (uint64)InClock
```

<a id="sym-1187241"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::GetOffset

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 314 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint8 UE::Sanitizer::RaceDetector::FMemoryAccess::GetOffset() const
```

AST · строки 314–314

```
314 Возвращает (uint8)FMath::CountTrailingZeros(Access)
```

<a id="sym-1187242"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::GetSize

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 315 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint8 UE::Sanitizer::RaceDetector::FMemoryAccess::GetSize() const
```

AST · строки 315–315

```
315 Возвращает (uint8)FMath::CountBits(Access >> GetOffset())
```

<a id="sym-1187243"></a>

## UE::Sanitizer::RaceDetector::FMemoryAccess::IsValid

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 316 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FMemoryAccess::IsValid() const
```

Результат определяет оператор != для левого операнда AccessType и правого операнда EMemoryAccessType::ACCESS_TYPE_INVALID.

AST · строки 316–316

```
316 Возвращает AccessType != EMemoryAccessType::ACCESS_TYPE_INVALID
```

<a id="sym-1187244"></a>

## UE::Sanitizer::RaceDetector::FHistoryEntryBase::FHistoryEntryBase

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 359 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryEntryBase::FHistoryEntryBase(EHistoryEntryType InType)
```

Границы Ctags · строки 359–362

```
361 Пустое тело функции.
```

<a id="sym-1187245"></a>

## UE::Sanitizer::RaceDetector::FHistoryEntryAccess::FHistoryEntryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 370 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryEntryAccess::FHistoryEntryAccess(void * InPointer,uint64 InRawAccess)
```

Границы Ctags · строки 370–375

```
374 Пустое тело функции.
```

<a id="sym-1187246"></a>

## UE::Sanitizer::RaceDetector::FHistoryEntryFunctionEntry::FHistoryEntryFunctionEntry

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 382 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryEntryFunctionEntry::FHistoryEntryFunctionEntry(void * InReturnAddress)
```

Границы Ctags · строки 382–386

```
385 Пустое тело функции.
```

<a id="sym-1187247"></a>

## UE::Sanitizer::RaceDetector::FHistoryEntryFunctionExit::FHistoryEntryFunctionExit

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 391 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryEntryFunctionExit::FHistoryEntryFunctionExit()
```

Границы Ctags · строки 391–394

```
393 Пустое тело функции.
```

<a id="sym-1187248"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::SAFE_OPERATOR_NEW_DELETE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 399 · prototype

```
UE::Sanitizer::RaceDetector::FHistoryChunk::SAFE_OPERATOR_NEW_DELETE()
```

[Одноимённые определения макроса](macros.md#macro-1759)

<a id="sym-1187249"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::~FHistoryChunk

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 402 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FHistoryChunk::~FHistoryChunk()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202105)

<a id="sym-1187250"></a>

## UE::Sanitizer::RaceDetector::FHistoryChunk::InitStack

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 403 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FHistoryChunk::InitStack()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202104)

<a id="sym-1187251"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::SAFE_OPERATOR_NEW_DELETE

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 422 · function

```
UE::Sanitizer::RaceDetector::FAccessHistory::SAFE_OPERATOR_NEW_DELETE()
```

Границы Ctags · строки 422–429

```
426 Записывает в Tail значение Head = new FHistoryChunk()
427 Вызывает Tail->InitStack()
428 Операция — NumChunks++
```

<a id="sym-1187252"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::~FAccessHistory

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 431 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FAccessHistory::~FAccessHistory()
```

AST · строки 431–451

```
433 Объявляет — TWriteScopeLock Scope(Lock);
435 Цикл с условием — while (Head)
437   Объявляет — FHistoryChunk* ToDelete = Head;
438   Записывает в Head значение Head->Next
439   Операция — delete ToDelete
442 Записывает в NumChunks значение 0
443 Записывает в Head значение Tail = nullptr
445 Цикл с условием — while (Spare)
447   Объявляет — FHistoryChunk* Next = Spare->Next;
448   Операция — delete Spare
449   Записывает в Spare значение Next
```

<a id="sym-1187253"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::HasTooManyChunks

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 475 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FAccessHistory::HasTooManyChunks() const
```

AST · строки 475–480

```
479 Возвращает NumChunks > 2 && NumChunks > GRaceDetectorHistoryLength
```

<a id="sym-1187254"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::TrimChunks

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 482 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FAccessHistory::TrimChunks()
```

AST · строки 482–509

```
484 Если (HasTooManyChunks())
486   Объявляет — TWriteScopeLock Scope(Lock);
488   Цикл с условием — while (HasTooManyChunks())
490     Объявляет — FHistoryChunk* Recycle = Head;
491     Записывает в Head значение Head->Next
492     Записывает в Head->Prev значение nullptr
494     Операция — RecycleCount++
495     Записывает в LastRecycle значение Recycle->LastUsed
497     Записывает в Recycle->Next значение Spare
498     Записывает в Spare значение Recycle
500     Записывает в Spare->StartClock значение 0
501     Записывает в Spare->EndClock значение 0
502     Записывает в Spare->Offset значение 0
503     Записывает в Spare->LastUsed значение 0.0
505     Операция — NumChunks--
506     Операция — NumSpares++
```

<a id="sym-1187255"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::EnsureNewChunk

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 511 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FORCENOINLINE void UE::Sanitizer::RaceDetector::FAccessHistory::EnsureNewChunk()
```

AST · строки 511–535

```
513 Объявляет — FHistoryChunk* NewChunk = nullptr;
514 Если (Spare)
516   Операция — NumSpares--
517   Записывает в NewChunk значение Spare
518   Записывает в Spare значение Spare->Next
519   Записывает в NewChunk->Next значение nullptr
521 Иначе
523   Записывает в NewChunk значение new FHistoryChunk()
526 Вызывает NewChunk->InitStack()
528 Записывает в Tail->LastUsed значение FPlatformTime::Seconds()
529 Записывает в NewChunk->Prev значение Tail
530 Записывает в Tail->Next значение NewChunk
531 Записывает в Tail значение NewChunk
532 Операция — NumChunks++
534 Вызывает TrimChunks()
```

<a id="sym-1187256"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::EmplaceEntry

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 538 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FAccessHistory::EmplaceEntry(ArgsType &&...Args)
```

AST · строки 538–549

```
540 Если (UNLIKELY(Tail->Offset + sizeof(EntryType) > UE_ARRAY_COUNT(Tail->Buffer)))
542   Вызывает EnsureNewChunk()
545 Операция — new (Tail->Buffer + Tail->Offset) EntryType(Forward<ArgsType>(Args)...)
547 Вызывает Platform::AsymmetricThreadFenceLight()
548 Обновляет Tail->Offset операцией += с sizeof(EntryType)
```

<a id="sym-1187257"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::AddFunctionEntry

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 551 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FAccessHistory::AddFunctionEntry(void * InReturnAddress)
```

AST · строки 551–554

```
553 Вызывает EmplaceEntry<FHistoryEntryFunctionEntry>(InReturnAddress)
```

<a id="sym-1187258"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::AddMemoryAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 556 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FAccessHistory::AddMemoryAccess(void * InPointer,const FMemoryAccess & InAccess)
```

AST · строки 556–560

```
558 Вызывает EmplaceEntry<FHistoryEntryAccess>(InPointer, InAccess.RawValue)
559 Записывает в Tail->EndClock значение InAccess.Clock
```

<a id="sym-1187259"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::AddFunctionExit

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 562 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FAccessHistory::AddFunctionExit()
```

AST · строки 562–565

```
564 Вызывает EmplaceEntry<FHistoryEntryFunctionExit>()
```

<a id="sym-1187260"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::ResolveAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 567 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FAccessHistory::ResolveAccess(struct FContext & Context,const void * InAlignedPointer,FMemoryAccess InAccess,FCallstackLocation & OutLocation,FClockRange & OutClockRange)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187267)

<a id="sym-1187261"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::GetOffset

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 569 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::RaceDetector::FAccessHistory::GetOffset() const
```

AST · строки 569–572

```
571 Возвращает Tail->Offset
```

<a id="sym-1187262"></a>

## UE::Sanitizer::RaceDetector::FContext::SAFE_OPERATOR_NEW_DELETE_WITH_GUARDS

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 584 · function

```
UE::Sanitizer::RaceDetector::FContext::SAFE_OPERATOR_NEW_DELETE_WITH_GUARDS()
```

Границы Ctags · строки 584–589

```
588 Пустое тело функции.
```

<a id="sym-1187263"></a>

## UE::Sanitizer::RaceDetector::FContext::~FContext

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 591 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FContext::~FContext()
```

AST · строки 591–603

```
593 Если (AccessHistory)
595   Операция — delete AccessHistory
596   Записывает в AccessHistory значение nullptr
598 Если (ResolvingStack)
600   Вызывает FInstrumentationSafeWinAllocator::FreeWithGuards(ResolvingStack)
601   Записывает в ResolvingStack значение nullptr
```

<a id="sym-1187264"></a>

## UE::Sanitizer::RaceDetector::FContext::CurrentClock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 652 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FClock & UE::Sanitizer::RaceDetector::FContext::CurrentClock()
```

Границы Ctags · строки 652–658

```
656 Объявляет — const FContextId LocalContextId = ContextId;
657 Возвращает LocalContextId == 0 ? StandbyClock : ClockBank.Get(LocalContextId)
```

<a id="sym-1187265"></a>

## UE::Sanitizer::RaceDetector::FContext::IncrementClock

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 660 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FContext::IncrementClock()
```

AST · строки 660–668

```
662 Операция — CurrentClock()++
664 Если (UNLIKELY(DetailedLogDepth || bDetailedLogGlobal))
666   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] Thread is now at clock %u\n"), ThreadId, CurrentClock())
```

<a id="sym-1187266"></a>

## UE::Sanitizer::RaceDetector::FContext::IsValid

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 670 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FContext::IsValid(FContext * Context)
```

AST · строки 670–673

```
672 Возвращает reinterpret_cast<int64>(Context) > 0
```

<a id="sym-1187267"></a>

## UE::Sanitizer::RaceDetector::FAccessHistory::ResolveAccess

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 676 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Sanitizer::RaceDetector::FAccessHistory::ResolveAccess(FContext & Context,const void * InAlignedPointer,FMemoryAccess InAccess,FCallstackLocation & OutLocation,FClockRange & OutClockRange)
```

AST · строки 676–741

```
678 Объявляет — TReadScopeLock Scope(Lock);
681 Вызывает Platform::AsymmetricThreadFenceHeavy()
683 Записывает в OutClockRange.First значение Head ? Head->StartClock : 0
684 Записывает в OutClockRange.Last значение OutClockRange.First
686 Цикл — for (FHistoryChunk* Chunk = Head; Chunk; Chunk = Chunk->Next)
688   Записывает в OutClockRange.Last значение Chunk->EndClock
692   Если ((InAccess.Clock - Chunk->StartClock) <= (Chunk->EndClock - Chunk->StartClock))
694     Объявляет — int32 StackNum = 0;
695     Если (Context.ResolvingStack == nullptr)
699       Записывает в Context.ResolvingStack значение (void**)FInstrumentationSafeWinAllocator::AllocWithGuards(256 * 1024)
702     Объявляет — int32 Offset = 0;
703     Цикл с условием — while (Offset < Chunk->Offset)
705       Объявляет — FHistoryEntryBase* Entry = (FHistoryEntryBase*)(Chunk->Buffer + Offset);
706       Выбор ветви — switch (Entry->Type)
708         Ветка EHistoryEntryType::FunctionEntry
709           Записывает в Context.ResolvingStack[StackNum++] значение ((FHistoryEntryFunctionEntry*)Entry)->ReturnAddress
710           Обновляет Offset операцией += с sizeof(FHistoryEntryFunctionEntry)
711           Выходит из ближайшего цикла или switch — break;
712         Ветка EHistoryEntryType::MemoryAccess
714           Объявляет — FHistoryEntryAccess* MemoryAccessEntry = (FHistoryEntryAccess*)Entry;
715           Если (MemoryAccessEntry->Pointer == InAlignedPointer && MemoryAccessEntry->Access.RawValue == InAccess.RawValue)
718             Записывает в OutLocation значение FCallstackLocation(Context.ResolvingStack, StackNum)
719             Возвращает true
721           Обновляет Offset операцией += с sizeof(FHistoryEntryAccess)
723           Выходит из ближайшего цикла или switch — break;
724         Ветка EHistoryEntryType::FunctionExit
725           Операция — StackNum--
726           Обновляет Offset операцией += с sizeof(FHistoryEntryBase)
727           Выходит из ближайшего цикла или switch — break;
728         Ветка default
729           Вызывает check(false)
732           Записывает в StackNum значение 0
733           Записывает в Offset значение 0
734           Выходит из ближайшего цикла или switch — break;
740 Возвращает false
```

<a id="sym-1187268"></a>

## UE::Sanitizer::RaceDetector::GetThreadContext

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 743 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FContext * UE::Sanitizer::RaceDetector::GetThreadContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202082)

<a id="sym-1187269"></a>

## UE::Sanitizer::RaceDetector::FInstrumentationScope::FInstrumentationScope

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 748 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FInstrumentationScope::FInstrumentationScope()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202148)

<a id="sym-1187270"></a>

## UE::Sanitizer::RaceDetector::FInstrumentationScope::~FInstrumentationScope

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 749 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FInstrumentationScope::~FInstrumentationScope()
```

AST · строки 749–755

```
751 Если (bNeedDecrement)
753   Операция — GetThreadContext()->WinInstrumentationDepth--
```

<a id="sym-1187271"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::operator new

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 761 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::FSyncObject::operator new(SIZE_T Size)
```

AST · строки 761–765

```
763 Вызывает FPlatformAtomics::InterlockedIncrement(&ObjectCount)
764 Возвращает Platform::SyncObjectAllocatorAlloc(Size)
```

<a id="sym-1187272"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::operator delete

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 767 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::operator delete(void * Ptr)
```

Передаёт управление FPlatformAtomics::InterlockedDecrement с аргументами &ObjectCount. Сам вызов записан как отдельная инструкция.

AST · строки 767–771

```
770 Вызывает FPlatformAtomics::InterlockedDecrement(&ObjectCount)
```

<a id="sym-1187273"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquire

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 774 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquire(FContext & Context,AtomicOpType && AtomicOp,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName)
```

AST · строки 774–779

```
776 Объявляет — TWriteScopeLock Scope(Lock);
777 Вызывает SyncAcquireAsSoleOwnerOrReadOwner(Context, ReturnAddress, SyncAddress, OpName)
778 Вызывает AtomicOp()
```

<a id="sym-1187274"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncRelease

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 782 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncRelease(FContext & Context,AtomicOpType && AtomicOp,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName)
```

AST · строки 782–787

```
784 Объявляет — TWriteScopeLock Scope(Lock);
785 Вызывает SyncReleaseAsSoleOwner(Context, ReturnAddress, SyncAddress, OpName)
786 Вызывает AtomicOp()
```

<a id="sym-1187275"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquireRelease

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 790 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquireRelease(FContext & Context,AtomicOpType && AtomicOp,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName)
```

AST · строки 790–800

```
792 Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
794   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s acq_rel of 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, SyncAddress, ReturnAddress)
797 Объявляет — TWriteScopeLock Scope(Lock);
798 Вызывает Context.ClockBank.AcquireRelease(ClockBank, ReturnAddress)
799 Вызывает AtomicOp()
```

<a id="sym-1187276"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncWithFailureSupport

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 803 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncWithFailureSupport(FContext & Context,AtomicOpType && AtomicOp,EMemoryAccessType AccessType,FAtomicMemoryOrder SuccessOrder,FAtomicMemoryOrder FailureOrder,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName,ActualAccessCallbackType && ActualAccessCallback)
```

AST · строки 803–866

```
805 Объявляет — using namespace UE::Instrumentation;
815 Объявляет — TRWScopeLock Scope(Lock, IsAtomicOrderRelease(SuccessOrder) ? ERWScopeLockType::SLT_Write : ERWScopeLockType::SLT_ReadOnly);
816 Объявляет — bool bSucceeded = AtomicOp();
818 Объявляет — FAtomicMemoryOrder Order = bSucceeded ? SuccessOrder : FailureOrder;
819 Объявляет — const TCHAR* OpResult = bSucceeded ? TEXT("success") : TEXT("failure");
821 Вызывает ActualAccessCallback(Order)
823 Если (IsAtomicOrderRelaxed(Order))
825   Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
827     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s %s relaxed of 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, OpResult, SyncAddress, ReturnAddress)
831   Завершает вызов без значения
833 Иначе
833   Если (AccessType == ACCESS_TYPE_ATOMIC_READ_WRITE && IsAtomicOrderAcquireRelease(Order))
835     Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
837       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s %s acq_rel of 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, OpResult, SyncAddress, ReturnAddress)
840     Вызывает Context.ClockBank.AcquireRelease(ClockBank, ReturnAddress)
842   Иначе
842     Если ((AccessType & ACCESS_TYPE_ATOMIC_READ) == ACCESS_TYPE_ATOMIC_READ && IsAtomicOrderAcquire(Order))
844       Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
846         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s %s acquire 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, OpResult, SyncAddress, ReturnAddress)
849       Вызывает Context.ClockBank.Acquire(ClockBank, ReturnAddress)
851     Иначе
851       Если ((AccessType & ACCESS_TYPE_ATOMIC_WRITE) == ACCESS_TYPE_ATOMIC_WRITE && IsAtomicOrderRelease(Order))
853         Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
855           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s %s release 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, OpResult, SyncAddress, ReturnAddress)
858         Вызывает Context.ClockBank.Release(ClockBank, ReturnAddress)
860       Иначе
862         Вызывает checkf(false, TEXT("Unexpected memory order"))
865 Вызывает Context.IncrementClock()
```

<a id="sym-1187277"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncReleaseAsSoleOwner

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 870 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncReleaseAsSoleOwner(FContext & Context,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName)
```

AST · строки 870–878

```
872 Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
874   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s releases 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, SyncAddress, ReturnAddress)
877 Вызывает Context.ClockBank.Release(ClockBank, ReturnAddress)
```

<a id="sym-1187278"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquireAsSoleOwnerOrReadOwner

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 880 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::SyncAcquireAsSoleOwnerOrReadOwner(FContext & Context,void * ReturnAddress,void * SyncAddress,const TCHAR * OpName)
```

AST · строки 880–888

```
882 Если (UNLIKELY(Context.DetailedLogDepth || bDetailedLogGlobal))
884   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[%d] %s acquires 0x%p from function at 0x%p\n"), Context.ThreadId, OpName, SyncAddress, ReturnAddress)
887 Вызывает Context.ClockBank.Acquire(ClockBank, ReturnAddress)
```

<a id="sym-1187279"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::GetObjectCount

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 890 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::FSyncObject::GetObjectCount()
```

AST · строки 890–893

```
892 Возвращает ObjectCount
```

<a id="sym-1187280"></a>

## UE::Sanitizer::RaceDetector::FSyncObject::ResetObjectCount

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 895 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObject::ResetObjectCount()
```

Выполняет присваивание ObjectCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 895–898

```
897 Записывает в ObjectCount значение 0
```

<a id="sym-1187281"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectBank::operator new

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 910 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void * UE::Sanitizer::RaceDetector::FSyncObjectBank::operator new(SIZE_T Size)
```

AST · строки 910–914

```
912 Вызывает FPlatformAtomics::InterlockedIncrement(&ObjectCount)
913 Возвращает Platform::SyncObjectAllocatorAlloc(Size)
```

<a id="sym-1187282"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectBank::operator delete

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 916 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObjectBank::operator delete(void * Ptr)
```

Передаёт управление FPlatformAtomics::InterlockedDecrement с аргументами &ObjectCount. Сам вызов записан как отдельная инструкция.

AST · строки 916–920

```
919 Вызывает FPlatformAtomics::InterlockedDecrement(&ObjectCount)
```

<a id="sym-1187283"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectBank::GetObjectCount

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 922 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint64 UE::Sanitizer::RaceDetector::FSyncObjectBank::GetObjectCount()
```

AST · строки 922–925

```
924 Возвращает ObjectCount
```

<a id="sym-1187284"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectBank::ResetObjectCount

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 927 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::RaceDetector::FSyncObjectBank::ResetObjectCount()
```

Выполняет присваивание ObjectCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 927–930

```
929 Записывает в ObjectCount значение 0
```

<a id="sym-1187285"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectBank::GetSyncObject

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 932 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FSyncObject * UE::Sanitizer::RaceDetector::FSyncObjectBank::GetSyncObject(int32 Index)
```

Границы Ctags · строки 932–944

```
934 Если (SyncObjects[Index] == nullptr)
936   Объявляет — FSyncObject* SyncObject = new FSyncObject();
937   Если (FPlatformAtomics::InterlockedCompareExchangePointer((void**)&SyncObjects[Index], SyncObject, nullptr) != nullptr)
939     Операция — delete SyncObject
943 Возвращает SyncObjects[Index]
```

<a id="sym-1187286"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 955 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef(FSyncObjectBank * InBank,FSyncObject * InSyncObject)
```

Передаёт управление Platform::SyncObjectAllocatorAddRef без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 955–959

```
958 Вызывает Platform::SyncObjectAllocatorAddRef()
```

<a id="sym-1187287"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::~FSyncObjectRef

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 961 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FSyncObjectRef::~FSyncObjectRef()
```

AST · строки 961–967

```
963 Если (Object)
965   Вызывает Platform::SyncObjectAllocatorRelease()
```

<a id="sym-1187288"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 969 · prototype

```
UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef(const FSyncObjectRef &)
```

Явное объявление · строки 969–969

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1187289"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::operator =

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 970 · prototype

```
FSyncObjectRef & UE::Sanitizer::RaceDetector::FSyncObjectRef::operator =(const FSyncObjectRef &)
```

Явное объявление · строки 970–970

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187290"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::operator =

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 971 · prototype

```
FSyncObjectRef & UE::Sanitizer::RaceDetector::FSyncObjectRef::operator =(FSyncObjectRef &&)
```

Явное объявление · строки 971–971

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187291"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 973 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::RaceDetector::FSyncObjectRef::FSyncObjectRef(FSyncObjectRef && Other)
```

Выполняет присваивание Other.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 973–977

```
976 Записывает в Other.Object значение nullptr
```

<a id="sym-1187292"></a>

## UE::Sanitizer::RaceDetector::FSyncObjectRef::operator ->

Source/Runtime/Core/Internal/Sanitizer/RaceDetectorTypes.h, строка 979 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FSyncObject * UE::Sanitizer::RaceDetector::FSyncObjectRef::operator ->() const
```

AST · строки 979–982

```
981 Возвращает Object
```

<a id="sym-1187293"></a>

## UE::Sanitizer::FLocation::FLocation

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 30 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::FLocation::FLocation(const FString & ModuleName,const FString & FunctionName,const FString & Filename,uint32 Line,UPTRINT ProgramCounter)
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-1187294"></a>

## UE::Sanitizer::FLocation::GetAlignment

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 41 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::FLocation::GetAlignment() const
```

AST · строки 41–48

```
43 Если (Filename.Len() == 0)
45   Возвращает ModuleName.Len() - 3 /* Remove 1 space and () for line number */
47 Возвращает Filename.Len() + GetDigits(Line)
```

<a id="sym-1187295"></a>

## UE::Sanitizer::FLocation::ToString

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 50 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FString UE::Sanitizer::FLocation::ToString(int32 Alignment=0) const
```

AST · строки 50–62

```
52 Записывает в Alignment значение FMath::Max(0, Alignment - GetAlignment())
54 Если (Filename.Len() == 0)
57   Возвращает FString::Printf(TEXT("%s:%s %s 0x%p"), *ModuleName, FCString::Spc(Alignment), FunctionName.Len() == 0 ? TEXT("[Unknown Function]") : *FunctionName, (void*)ProgramCounter)
61 Возвращает FString::Printf(TEXT("%s (%d):%s %s 0x%p"), *Filename, Line, FCString::Spc(Alignment), FunctionName.Len() == 0 ? TEXT("[Unknown Function]") : *FunctionName, (void*)ProgramCounter)
```

<a id="sym-1187296"></a>

## UE::Sanitizer::FLocation::GetDigits

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 65 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::FLocation::GetDigits(int32 Value)
```

AST · строки 65–75

```
67 Объявляет — int32 Digits = 0;
68 Тело цикла — do
70   Обновляет Value операцией /= с 10
71   Операция — ++Digits
68 Условие продолжения — (Value != 0)
74 Возвращает Digits
```

<a id="sym-1187297"></a>

## UE::Sanitizer::FFullLocation::Num

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 82 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::FFullLocation::Num() const
```

Возвращает результат Locations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Locations.Num()
```

<a id="sym-1187298"></a>

## UE::Sanitizer::FFullLocation::Reserve

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 87 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void UE::Sanitizer::FFullLocation::Reserve(int32 Size)
```

Передаёт управление Locations.Reserve с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Locations.Reserve(Size)
```

<a id="sym-1187299"></a>

## UE::Sanitizer::FFullLocation::GetAlignment

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 92 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES int32 UE::Sanitizer::FFullLocation::GetAlignment() const
```

AST · строки 92–101

```
94 Объявляет — int32 MaxAlign = 0;
95 Перебор — for (const FLocation& Location : Locations)
97   Записывает в MaxAlign значение FMath::Max(MaxAlign, Location.GetAlignment())
100 Возвращает MaxAlign
```

<a id="sym-1187300"></a>

## UE::Sanitizer::FFullLocation::ToString

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 103 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FString UE::Sanitizer::FFullLocation::ToString(int32 Alignment=0) const
```

AST · строки 103–121

```
105 Если (Alignment == 0)
107   Записывает в Alignment значение GetAlignment()
110 Объявляет — TStringBuilder<4096> Buffer;
111 Цикл — for (int32 Index = 0; Index < Locations.Num();)
113   Объявляет — const FLocation& Location = Locations[Index];
114   Вызывает Buffer.Append(Location.ToString(Alignment))
115   Если (++Index < Locations.Num())
117     Вызывает Buffer.AppendChar(TEXT('\n'))
120 Возвращает Buffer.ToString()
```

<a id="sym-1187301"></a>

## UE::Sanitizer::FCallstackLocation::FCallstackLocation

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 131 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::FCallstackLocation::FCallstackLocation()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1187302"></a>

## UE::Sanitizer::FCallstackLocation::FCallstackLocation

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 135 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UE::Sanitizer::FCallstackLocation::FCallstackLocation(void * const * InCallstack,uint32 NumFrames)
```

Передаёт управление Callstack.Append с аргументами InCallstack, NumFrames. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает Callstack.Append(InCallstack, NumFrames)
```

<a id="sym-1187303"></a>

## UE::Sanitizer::FCallstackLocation::GetFullLocation

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 140 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES FFullLocation UE::Sanitizer::FCallstackLocation::GetFullLocation() const
```

AST с фрагментами · строки 140–173

```
142 Объявляет — FFullLocation Loc;
143 Если (Callstack.IsEmpty())
145   Возвращает Loc
152 Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope AllowOversubscription(false);
154 Цикл — for (int32 Idx = Callstack.Num() - 1; Idx >= 0; --Idx)
156   Объявляет — UPTRINT Frame = (UPTRINT)Callstack[Idx];
158   Объявляет — const bool bIncludeInlineFrames = true;
164   Вызывает FPlatformStackWalk::EnumerateSymbolInfosForProgramCounter(Frame - 1, bIncludeInlineFrames, [&Loc, Frame](FProgramCounterSymbolInfo& SymbolInfo) INSTRUMENTATION_FUNCTION_ATTRIBUTES { Loc.Locations.Emplace(FString(SymbolInfo.ModuleName), FString(SymbolInfo.FunctionName), FString(SymbolInfo.Filename), SymbolInfo.LineNumber, Frame); } )
172 Возвращает Loc
```

<a id="sym-1187304"></a>

## UE::Sanitizer::FCallstackLocation::GetFullLocation::__anon1cacdd4f0102

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 166 · function

```
UE::Sanitizer::FCallstackLocation::GetFullLocation::__anon1cacdd4f0102(FProgramCounterSymbolInfo& SymbolInfo)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [&Loc, Frame]
167 Вызывает Loc.Locations.Emplace(FString(SymbolInfo.ModuleName), FString(SymbolInfo.FunctionName), FString(SymbolInfo.Filename), SymbolInfo.LineNumber, Frame)
```

<a id="sym-1187305"></a>

## UE::Sanitizer::FCallstackLocation::GetHash

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 175 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES uint32 UE::Sanitizer::FCallstackLocation::GetHash() const
```

AST · строки 175–183

```
177 Если (Callstack.IsEmpty())
179   Возвращает 0
182 Возвращает CityHash32((const char*)Callstack.GetData(), sizeof(void*) * Callstack.Num())
```

<a id="sym-1187306"></a>

## UE::Sanitizer::FCallstackLocation::GetLastFrame

Source/Runtime/Core/Internal/Sanitizer/Types.h, строка 185 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES UPTRINT UE::Sanitizer::FCallstackLocation::GetLastFrame() const
```

AST · строки 185–188

```
187 Возвращает Callstack.IsEmpty() ? 0 : (UPTRINT)Callstack.Last()
```

<a id="sym-1187307"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockAllocate

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 106 · prototype

```
void * UE::Curl::Private::CurlDisallowMultithreadedLockAllocate()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203650)

<a id="sym-1187308"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockFree

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 107 · prototype

```
void UE::Curl::Private::CurlDisallowMultithreadedLockFree(void * In)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203651)

<a id="sym-1187309"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockLock

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 108 · prototype

```
void UE::Curl::Private::CurlDisallowMultithreadedLockLock(void * In)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203652)

<a id="sym-1187310"></a>

## UE::Curl::Private::CurlDisallowMultithreadedLockUnlock

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 109 · prototype

```
void UE::Curl::Private::CurlDisallowMultithreadedLockUnlock(void * In)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203653)

<a id="sym-1187311"></a>

## UE::Curl::Private::CurlSetTimeTree

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 110 · prototype

```
void UE::Curl::Private::CurlSetTimeTree(void * Easy,void * Multi,bool bAdded)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203654)

<a id="sym-1187312"></a>

## UE::Curl::Private::CurlMalloc

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 114 · prototype

```
void * UE::Curl::Private::CurlMalloc(size_t Size)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203642)

<a id="sym-1187313"></a>

## UE::Curl::Private::CurlRealloc

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 115 · prototype

```
void * UE::Curl::Private::CurlRealloc(void * Ptr,size_t Size)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203644)

<a id="sym-1187314"></a>

## UE::Curl::Private::CurlFree

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 116 · prototype

```
void UE::Curl::Private::CurlFree(void * Ptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203643)

<a id="sym-1187315"></a>

## UE::Curl::Private::CurlStrdup

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 117 · prototype

```
char * UE::Curl::Private::CurlStrdup(const char * ZeroTerminatedString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203645)

<a id="sym-1187316"></a>

## UE::Curl::Private::CurlCalloc

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 118 · prototype

```
void * UE::Curl::Private::CurlCalloc(size_t NumElems,size_t ElemSize)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203646)

<a id="sym-1187317"></a>

## UE::Curl::Private::CryptoMalloc

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 120 · prototype

```
void * UE::Curl::Private::CryptoMalloc(size_t Size,const char * File,int Line)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203647)

<a id="sym-1187318"></a>

## UE::Curl::Private::CryptoRealloc

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 121 · prototype

```
void * UE::Curl::Private::CryptoRealloc(void * Ptr,const size_t Size,const char * File,int Line)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203648)

<a id="sym-1187319"></a>

## UE::Curl::Private::CryptoFree

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 122 · prototype

```
void UE::Curl::Private::CryptoFree(void * Ptr,const char * File,int Line)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203649)

<a id="sym-1187320"></a>

## UE::Curl::Private::SetCryptoMemoryHooks

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 132 · function

```
void UE::Curl::Private::SetCryptoMemoryHooks(FCurlInitializeData & InitializeData)
```

AST · строки 132–139

```
135 Ветка препроцессора — #if PLATFORM_UNIX && !UE_BUILD_SHIPPING
136   Вызывает CRYPTO_get_mem_functions(&InitializeData.SavedCryptoMalloc, &InitializeData.SavedCryptoRealloc, &InitializeData.SavedCryptoFree)
137   Вызывает CRYPTO_set_mem_functions(CryptoMalloc, CryptoRealloc, CryptoFree)
```

<a id="sym-1187321"></a>

## UE::Curl::Private::UnsetCryptoMemoryHooks

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 141 · function

```
void UE::Curl::Private::UnsetCryptoMemoryHooks(FCurlInitializeData & InitializeData)
```

AST · строки 141–151

```
145 Ветка препроцессора — #if PLATFORM_UNIX && !UE_BUILD_SHIPPING
146   Вызывает CRYPTO_set_mem_functions(InitializeData.SavedCryptoMalloc, InitializeData.SavedCryptoRealloc, InitializeData.SavedCryptoFree)
148 Записывает в InitializeData.SavedCryptoMalloc значение nullptr
149 Записывает в InitializeData.SavedCryptoRealloc значение nullptr
150 Записывает в InitializeData.SavedCryptoFree значение nullptr
```

<a id="sym-1187322"></a>

## UE::Curl::Private::ConditionalInitialize

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 157 · function

```
int UE::Curl::Private::ConditionalInitialize(FCurlInitializeData & InitializeData)
```

AST · строки 157–188

```
159 Если (InitializeData.bInitialized)
161   Возвращает 0
163 Записывает в InitializeData.bInitialized значение true
165 Объявляет — int32 CurlInitFlags = CURL_GLOBAL_ALL;
166 Ветка препроцессора — #if WITH_SSL
169   Вызывает SetCryptoMemoryHooks(InitializeData)
172   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
173   Если (SslModule.GetSslManager().InitializeSsl())
176     Записывает в CurlInitFlags значение CurlInitFlags & ~(CURL_GLOBAL_SSL)
180 Объявляет — CURLcode InitResult = curl_global_init_mem(CurlInitFlags, CurlMalloc, CurlFree, CurlRealloc, CurlStrdup, CurlCalloc);
181 Ветка препроцессора — #if WITH_CURL_INSTRUMENTATION
183   Вызывает curl_set_disallowmultithreadedlock(CurlDisallowMultithreadedLockAllocate, CurlDisallowMultithreadedLockFree, CurlDisallowMultithreadedLockLock, CurlDisallowMultithreadedLockUnlock)
185   Вызывает curl_set_settimetree(CurlSetTimeTree)
187 Возвращает (int)InitResult
```

<a id="sym-1187323"></a>

## UE::Curl::Private::ConditionalShutdown

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 190 · function

```
void UE::Curl::Private::ConditionalShutdown(FCurlInitializeData & InitializeData)
```

AST · строки 190–209

```
192 Если (!InitializeData.bInitialized)
194   Завершает вызов без значения
196 Записывает в InitializeData.bInitialized значение false
198 Вызывает curl_global_cleanup()
200 Вызывает FPlatformHttp::ShutdownPlatformCustomSsl()
202 Ветка препроцессора — #if WITH_SSL
204   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
205   Вызывает SslModule.GetSslManager().ShutdownSsl()
207   Вызывает UnsetCryptoMemoryHooks(InitializeData)
```

<a id="sym-1187324"></a>

## UE::Curl::ConditionalInitialize

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 216 · function

```
int UE::Curl::ConditionalInitialize(FCurlInitializeData & InitializeData)
```

Возвращает результат UE::Curl::Private::ConditionalInitialize с аргументами InitializeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает UE::Curl::Private::ConditionalInitialize(InitializeData)
```

<a id="sym-1187325"></a>

## UE::Curl::ConditionalShutdown

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 220 · function

```
void UE::Curl::ConditionalShutdown(FCurlInitializeData & InitializeData)
```

Передаёт управление UE::Curl::Private::ConditionalShutdown с аргументами InitializeData. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает UE::Curl::Private::ConditionalShutdown(InitializeData)
```

<a id="sym-1187326"></a>

## UE::Curl::ConditionalInitialize

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 240 · function

```
int UE::Curl::ConditionalInitialize(FCurlInitializeData & InitializeData)
```

AST · строки 240–243

```
242 Возвращает 0
```

<a id="sym-1187327"></a>

## UE::Curl::ConditionalShutdown

Source/Runtime/Core/Internal/ThirdParty/UECurl.h, строка 244 · function

```
void UE::Curl::ConditionalShutdown(FCurlInitializeData & InitializeData)
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-1187328"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 21 · prototype

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187333) · [вариант 2](symbols-1195.md#sym-1194414) · [вариант 3](symbols-1202.md#sym-1201559) · [вариант 4](symbols-1202.md#sym-1201578) · [вариант 5](symbols-1202.md#sym-1201989)

<a id="sym-1187329"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 22 · prototype

```
FBacktracer::~FBacktracer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187334) · [вариант 2](symbols-1195.md#sym-1194415) · [вариант 3](symbols-1202.md#sym-1201560) · [вариант 4](symbols-1202.md#sym-1201579) · [вариант 5](symbols-1202.md#sym-1201990)

<a id="sym-1187330"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 23 · prototype

```
FBacktracer * FBacktracer::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187335) · [вариант 2](symbols-1195.md#sym-1194416) · [вариант 3](symbols-1202.md#sym-1201561) · [вариант 4](symbols-1202.md#sym-1201580) · [вариант 5](symbols-1202.md#sym-1201991)

<a id="sym-1187331"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 24 · prototype

```
uint32 FBacktracer::GetBacktraceId(uint64 * StackFrames,uint32 NumStackFrames)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187336) · [вариант 2](symbols-1195.md#sym-1194417)

<a id="sym-1187332"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 25 · prototype

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187337) · [вариант 2](symbols-1195.md#sym-1194418) · [вариант 3](symbols-1202.md#sym-1201992)

<a id="sym-1187333"></a>

## FBacktracer::FBacktracer

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 37 · function

```
FBacktracer::FBacktracer(FMalloc * InMalloc)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 37–42

```
38 Инициализирует — : Malloc(InMalloc) , CallstackTracer(InMalloc)
41 Записывает в Instance значение this
```

<a id="sym-1187334"></a>

## FBacktracer::~FBacktracer

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 45 · function

```
FBacktracer::~FBacktracer()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1187335"></a>

## FBacktracer::Get

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 50 · function

```
FBacktracer * FBacktracer::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 50–53

```
52 Возвращает Instance
```

<a id="sym-1187336"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 56 · function

```
uint32 FBacktracer::GetBacktraceId(uint64 * StackFrames,uint32 NumStackFrames)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 56–84

```
58 Ветка препроцессора — #if !UE_BUILD_SHIPPING
59   Если (NumStackFrames == 0)
61     Возвращает 0
64   Объявляет — FCallstackTracer::FBacktraceEntry BacktraceEntry;
65   Объявляет — uint64 BacktraceId = 0;
66   Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
69     Обновляет BacktraceId операцией += с StackFrames[Index]
70     Обновляет BacktraceId операцией *= с 0x30be8efa499c249dull
74   Записывает в BacktraceEntry.Hash значение BacktraceId
75   Записывает в BacktraceEntry.FrameCount значение NumStackFrames
76   Записывает в BacktraceEntry.Frames значение StackFrames
80   Возвращает CallstackTracer.AddCallstack(BacktraceEntry)
81   Ветка препроцессора — #else
82     Возвращает 0
```

<a id="sym-1187337"></a>

## FBacktracer::GetBacktraceId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 87 · function

```
uint32 FBacktracer::GetBacktraceId(void * ReturnAddress)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_CALLSTACK_TRACE_ENABLED
```

AST · строки 87–116

```
89 Ветка препроцессора — #if !UE_BUILD_SHIPPING
90   Объявляет — uint64 StackFrames[UE_CALLSTACK_TRACE_MAX_FRAMES];
92   Ветка препроцессора — #if UE_CALLSTACK_TRACE_ANDROID_USE_STACK_FRAMES_WALKING
93     Объявляет — uint32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(StackFrames, UE_ARRAY_COUNT(StackFrames));
94     Ветка препроцессора — #else
95       Объявляет — uint32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames));
98   Если (NumStackFrames > 0)
101     Объявляет — uint32 StartFromIndex = 0;
102     Цикл — for (int32 Index = 0; Index < NumStackFrames; Index++)
104       Если (StackFrames[Index] == (uint64)ReturnAddress)
106         Записывает в StartFromIndex значение Index
107         Выходит из ближайшего цикла или switch — break;
111     Возвращает GetBacktraceId(StackFrames + StartFromIndex, NumStackFrames - StartFromIndex)
115 Возвращает 0
```

<a id="sym-1187338"></a>

## Modules_Initialize

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 119 · prototype

```
void Modules_Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1188.md#sym-1187340) · [строка 130](symbols-1195.md#sym-1194421) · [строка 1036](symbols-1202.md#sym-1201588) · [строка 141](symbols-1202.md#sym-1201995)

<a id="sym-1187339"></a>

## CallstackTrace_CreateInternal

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 122 · function

```
void CallstackTrace_CreateInternal(FMalloc * Malloc)
```

AST · строки 122–132

```
124 Если (FBacktracer::Get() != nullptr)
126   Завершает вызов без значения
130 Объявляет — void* Alloc = Malloc->Malloc(sizeof(FBacktracer), alignof(FBacktracer));
131 Операция — new (Alloc) FBacktracer(Malloc)
```

<a id="sym-1187340"></a>

## CallstackTrace_InitializeInternal

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 135 · function

```
void CallstackTrace_InitializeInternal()
```

AST · строки 135–143

```
137 Если (FBacktracer* Instance = FBacktracer::Get())
139   Ветка препроцессора — #if !UE_BUILD_SHIPPING
140     Вызывает Modules_Initialize()
```

<a id="sym-1187341"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 146 · function

```
uint32 CallstackTrace_GetCurrentId()
```

AST · строки 146–160

```
148 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(CallstackChannel))
150   Возвращает 0
153 Объявляет — void* ReturnAddress = PLATFORM_RETURN_ADDRESS_FOR_CALLSTACKTRACING();
154 Если (FBacktracer* Instance = FBacktracer::Get())
156   Возвращает Instance->GetBacktraceId(ReturnAddress)
159 Возвращает 0
```

<a id="sym-1187342"></a>

## CallstackTrace_GetExternalCallstackId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.cpp, строка 163 · function

```
uint32 CallstackTrace_GetExternalCallstackId(uint64 * Frames,uint32 Count)
```

AST · строки 163–171

```
165 Если (FBacktracer* Instance = FBacktracer::Get())
167   Возвращает Instance->GetBacktraceId(Frames, Count)
170 Возвращает 0
```

<a id="sym-1187343"></a>

## CallstackTrace_GetExternalCallstackId

Source/Runtime/Core/Private/Android/AndroidCallstackTrace.h, строка 11 · prototype

```
uint32 CallstackTrace_GetExternalCallstackId(uint64 * Frames,uint32 Count)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187342)

<a id="sym-1187344"></a>

## FAndroidErrorOutputDevice::FAndroidErrorOutputDevice

Source/Runtime/Core/Private/Android/AndroidErrorOutputDevice.cpp, строка 12 · function

```
FAndroidErrorOutputDevice::FAndroidErrorOutputDevice()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1187345"></a>

## FAndroidErrorOutputDevice::Serialize

Source/Runtime/Core/Private/Android/AndroidErrorOutputDevice.cpp, строка 16 · function

```
void FAndroidErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 16–43

```
18 Вызывает FPlatformMisc::LowLevelOutputDebugString(*FOutputDeviceHelper::FormatLogLine(Verbosity, Category, Msg, GPrintLogTimes))
20 Объявляет — static int32 CallCount = 0;
21 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
22 Если (GIsCriticalError == 0 && NewCallCount == 1)
25   Записывает в GIsCriticalError значение 1
27   Вызывает FCString::Strncpy(GErrorExceptionDescription, Msg, UE_ARRAY_COUNT(GErrorExceptionDescription))
29 Иначе
31   Вызывает UE_LOGF(LogAndroid, Error, "Error reentered: %ls", Msg)
34 Если (GIsGuarded)
36   Вызывает UE_DEBUG_BREAK()
38 Иначе
40   Вызывает HandleError()
41   Вызывает FPlatformMisc::RequestExit(true, TEXT("FAndroidErrorOutputDevice::Serialize.!GIsGuarded"))
```

<a id="sym-1187346"></a>

## FAndroidErrorOutputDevice::HandleError

Source/Runtime/Core/Private/Android/AndroidErrorOutputDevice.cpp, строка 45 · function

```
void FAndroidErrorOutputDevice::HandleError()
```

AST · строки 45–71

```
47 Объявляет — static int32 CallCount = 0;
48 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
50 Если (NewCallCount != 1)
52   Вызывает UE_LOGF(LogAndroid, Error, "HandleError re-entered.")
53   Завершает вызов без значения
56 Записывает в GIsGuarded значение 0
57 Записывает в GIsRunning значение 0
58 Записывает в GIsCriticalError значение 1
59 Записывает в GLogConsole значение NULL
60 Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist) - 1] значение 0
63 Ветка препроцессора — #if !NO_LOGGING
64   Вызывает FDebug::LogFormattedMessageWithCallstack(LogAndroid.GetCategoryName(), __FILE__, __LINE__, TEXT("=== Critical error: ==="), GErrorHist, ELogVerbosity::Error)
67 Вызывает GLog->Panic()
69 Вызывает FCoreDelegates::OnHandleSystemError.Broadcast()
70 Вызывает FCoreDelegates::OnShutdownAfterError.Broadcast()
```

<a id="sym-1187347"></a>

## LoadSymbol

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.cpp, строка 17 · function

```
bool LoadSymbol(void * Module,void ** FuncPtr,const char * SymbolName)
```

AST · строки 17–27

```
19 Записывает в *FuncPtr значение dlsym(Module, SymbolName)
20 Если (!*FuncPtr)
22   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Cannot locate symbol `%s` in heapprofd_standalone_client.so"), ANSI_TO_TCHAR(SymbolName))
23   Возвращает false
26 Возвращает true
```

<a id="sym-1187348"></a>

## CreateHeap

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.cpp, строка 29 · function

```
uint32_t CreateHeap(const TCHAR * AllocatorName)
```

AST · строки 29–36

```
31 Объявляет — const int AllocatorNameBufferSize = 256;
32 Объявляет — char AllocatorNameBuffer[AllocatorNameBufferSize] = "epicgames.";
33 Объявляет — const int Len = FCStringAnsi::Strlen(AllocatorNameBuffer);
34 Вызывает FCStringAnsi::Strncpy(AllocatorNameBuffer + Len, TCHAR_TO_ANSI(AllocatorName), AllocatorNameBufferSize - Len)
35 Возвращает AHeapProfileRegisterHeap(AHeapInfoCreate(AllocatorNameBuffer))
```

<a id="sym-1187349"></a>

## AndroidHeapProfiling::Init

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.cpp, строка 40 · function

```
bool AndroidHeapProfiling::Init()
```

AST · строки 40–76

```
42 Ветка препроцессора — #if ANDROID_HEAP_PROFILING_SUPPORTED
43   Объявляет — const int32 OSVersion = android_get_device_api_level();
44   Объявляет — const int32 Android10Level = __ANDROID_API_Q__;
45   Если (OSVersion >= Android10Level)
47     Объявляет — void* HeapprofdClient = dlopen("libheapprofd_standalone_client.so", 0);
48     Если (HeapprofdClient)
50       Объявляет — bool InitSuccessful = LoadSymbol(HeapprofdClient, (void**)(&AHeapInfoCreate), "AHeapInfo_create");
51       Обновляет InitSuccessful операцией &= с LoadSymbol(HeapprofdClient, (void**)(&AHeapProfileRegisterHeap), "AHeapProfile_registerHeap")
52       Обновляет InitSuccessful операцией &= с LoadSymbol(HeapprofdClient, (void**)(&AHeapProfileReportAllocation), "AHeapProfile_reportAllocation")
53       Обновляет InitSuccessful операцией &= с LoadSymbol(HeapprofdClient, (void**)(&AHeapProfileReportFree), "AHeapProfile_reportFree")
55       Если (!InitSuccessful)
57         Вызывает dlclose(HeapprofdClient)
58         Записывает в AHeapInfoCreate значение nullptr
59         Записывает в AHeapProfileRegisterHeap значение nullptr
60         Записывает в AHeapProfileReportAllocation значение nullptr
61         Записывает в AHeapProfileReportFree значение nullptr
64       Возвращает InitSuccessful
66     Иначе
68       Объявляет — const char* Error = dlerror();
69       Объявляет — char ErrorBuf[DEFAULT_STRING_CONVERSION_SIZE];
70       Вызывает FCStringAnsi::Strncpy(ErrorBuf, Error, DEFAULT_STRING_CONVERSION_SIZE)
71       Вызывает FPlatformMisc::LocalPrint(ANSI_TO_TCHAR(ErrorBuf))
75 Возвращает false
```

<a id="sym-1187350"></a>

## CreateHeap

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 13 · prototype

```
uint32_t CreateHeap(const TCHAR * AllocatorName)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187348)

<a id="sym-1187351"></a>

## FMallocProfilingProxy::FMallocProfilingProxy

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 22 · function

```
FMallocProfilingProxy::FMallocProfilingProxy()
```

AST · строки 22–26

```
24 Операция — static_assert(!std::is_same<T, FMallocAnsi>::value, "FMallocProfilingProxy should never be parametrized with FMallocAnsi since FMallocAnsi will be hooked by heapprofd internally");
25 Записывает в HeapId значение CreateHeap(T::GetDescriptiveName())
```

<a id="sym-1187352"></a>

## FMallocProfilingProxy::Malloc

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 28 · function

```
void * FMallocProfilingProxy::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 28–33

```
30 Объявляет — void* Ptr = T::Malloc(Size, Alignment);
31 Вызывает AHeapProfileReportAllocation(HeapId, (uint64_t)Ptr, Size)
32 Возвращает Ptr
```

<a id="sym-1187353"></a>

## FMallocProfilingProxy::TryMalloc

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 35 · function

```
void * FMallocProfilingProxy::TryMalloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 35–44

```
37 Объявляет — void* Ptr = T::Malloc(Size, Alignment);
38 Если (Ptr)
40   Вызывает AHeapProfileReportAllocation(HeapId, (uint64_t)Ptr, Size)
43 Возвращает Ptr
```

<a id="sym-1187354"></a>

## FMallocProfilingProxy::Realloc

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 46 · function

```
void * FMallocProfilingProxy::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 46–61

```
48 Если (Ptr != nullptr)
50   Вызывает AHeapProfileReportFree(HeapId, (uint64_t)Ptr)
53 Записывает в Ptr значение T::Realloc(Ptr, NewSize, Alignment)
55 Если (Ptr != nullptr)
57   Вызывает AHeapProfileReportAllocation(HeapId, (uint64_t)Ptr, NewSize)
60 Возвращает Ptr
```

<a id="sym-1187355"></a>

## FMallocProfilingProxy::TryRealloc

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 63 · function

```
void * FMallocProfilingProxy::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

Возвращает результат Realloc с аргументами Ptr, NewSize, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Realloc(Ptr, NewSize, Alignment)
```

<a id="sym-1187356"></a>

## FMallocProfilingProxy::Free

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 68 · function

```
void FMallocProfilingProxy::Free(void * Ptr)
```

AST · строки 68–72

```
70 Вызывает AHeapProfileReportFree(HeapId, (uint64_t)Ptr)
71 Вызывает T::Free(Ptr)
```

<a id="sym-1187357"></a>

## AndroidHeapProfiling::Init

Source/Runtime/Core/Private/Android/AndroidHeapProfiling.h, строка 82 · prototype

```
bool AndroidHeapProfiling::Init()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187349)

<a id="sym-1187358"></a>

## FJavaClassObject::GetGameActivity

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 8 · function

```
FJavaClassObject FJavaClassObject::GetGameActivity()
```

AST · строки 8–11

```
10 Возвращает {UE::Jni::Class<UE::Jni::FGameActivity>, AndroidJavaEnv::GetGameActivityThis()}
```

<a id="sym-1187359"></a>

## FJavaClassObject::FJavaClassObject

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 13 · function

```
FJavaClassObject::FJavaClassObject(FName ClassName,const char * CtorSig,...)
```

AST · строки 13–33

```
15 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
17 Объявляет — ANSICHAR AnsiClassName[NAME_SIZE];
18 Вызывает ClassName.GetPlainANSIString(AnsiClassName)
20 Записывает в Class значение AndroidJavaEnv::FindJavaClassGlobalRef(AnsiClassName)
21 Вызывает check(Class)
22 Объявляет — jmethodID Constructor = JEnv->GetMethodID(Class, "<init>", CtorSig);
23 Вызывает check(Constructor)
24 Объявляет — va_list Params;
25 Вызывает va_start(Params, CtorSig)
26 Объявляет — auto LocalObject = NewScopedJavaObject(JEnv, JEnv->NewObjectV(Class, Constructor, Params));
27 Вызывает va_end(Params)
28 Вызывает VerifyException()
29 Вызывает check(LocalObject)
32 Записывает в Object значение JEnv->NewGlobalRef(*LocalObject)
```

<a id="sym-1187360"></a>

## FJavaClassObject::FJavaClassObject

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 35 · function

```
FJavaClassObject::FJavaClassObject(jclass LocalClass,jobject LocalObject)
```

AST · строки 35–42

```
37 Вызывает check(LocalClass)
38 Вызывает check(LocalObject)
40 Записывает в Class значение UE::Jni::Env.NewGlobalRef(LocalClass)
41 Записывает в Object значение UE::Jni::Env.NewGlobalRef(LocalObject)
```

<a id="sym-1187361"></a>

## FJavaClassObject::~FJavaClassObject

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 44 · function

```
FJavaClassObject::~FJavaClassObject()
```

AST · строки 44–49

```
46 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
47 Вызывает JEnv->DeleteGlobalRef(Object)
48 Вызывает JEnv->DeleteGlobalRef(Class)
```

<a id="sym-1187362"></a>

## FJavaClassObject::GetClassMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 51 · function

```
FJavaClassMethod FJavaClassObject::GetClassMethod(const char * MethodName,const char * FuncSig)
```

AST · строки 51–61

```
53 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
54 Объявляет — FJavaClassMethod Method;
55 Записывает в Method.Method значение JEnv->GetMethodID(Class, MethodName, FuncSig)
56 Записывает в Method.Name значение MethodName
57 Записывает в Method.Signature значение FuncSig
59 Вызывает checkf(Method.Method, TEXT("Unable to find Java Method %s with Signature %s"), UTF8_TO_TCHAR(MethodName), UTF8_TO_TCHAR(FuncSig))
60 Возвращает Method
```

<a id="sym-1187363"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 64 · function

```
void FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 64–72

```
66 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
67 Объявляет — va_list Params;
68 Вызывает va_start(Params, Method)
69 Вызывает JEnv->CallVoidMethodV(Object, Method.Method, Params)
70 Вызывает va_end(Params)
71 Вызывает VerifyException()
```

<a id="sym-1187364"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 75 · function

```
bool FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 75–84

```
77 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
78 Объявляет — va_list Params;
79 Вызывает va_start(Params, Method)
80 Объявляет — bool RetVal = JEnv->CallBooleanMethodV(Object, Method.Method, Params);
81 Вызывает va_end(Params)
82 Вызывает VerifyException()
83 Возвращает RetVal
```

<a id="sym-1187365"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 87 · function

```
int FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 87–96

```
89 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
90 Объявляет — va_list Params;
91 Вызывает va_start(Params, Method)
92 Объявляет — int RetVal = JEnv->CallIntMethodV(Object, Method.Method, Params);
93 Вызывает va_end(Params)
94 Вызывает VerifyException()
95 Возвращает RetVal
```

<a id="sym-1187366"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 99 · function

```
jobject FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 99–110

```
101 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
102 Объявляет — va_list Params;
103 Вызывает va_start(Params, Method)
104 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
105 Вызывает va_end(Params)
106 Вызывает VerifyException()
107 Объявляет — jobject RetVal = JEnv->NewGlobalRef(val);
108 Вызывает JEnv->DeleteLocalRef(val)
109 Возвращает RetVal
```

<a id="sym-1187367"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 113 · function

```
jobjectArray FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 113–124

```
115 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
116 Объявляет — va_list Params;
117 Вызывает va_start(Params, Method)
118 Объявляет — jobject val = JEnv->CallObjectMethodV(Object, Method.Method, Params);
119 Вызывает va_end(Params)
120 Вызывает VerifyException()
121 Объявляет — jobjectArray RetVal = (jobjectArray)JEnv->NewGlobalRef(val);
122 Вызывает JEnv->DeleteLocalRef(val)
123 Возвращает RetVal
```

<a id="sym-1187368"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 127 · function

```
int64 FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 127–136

```
129 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
130 Объявляет — va_list Params;
131 Вызывает va_start(Params, Method)
132 Объявляет — int64 RetVal = JEnv->CallLongMethodV(Object, Method.Method, Params);
133 Вызывает va_end(Params)
134 Вызывает VerifyException()
135 Возвращает RetVal
```

<a id="sym-1187369"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 139 · function

```
FString FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 139–150

```
141 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
142 Объявляет — va_list Params;
143 Вызывает va_start(Params, Method)
144 Объявляет — jstring RetVal = static_cast<jstring>( JEnv->CallObjectMethodV(Object, Method.Method, Params));
146 Вызывает va_end(Params)
147 Вызывает VerifyException()
148 Объявляет — auto Result = FJavaHelper::FStringFromLocalRef(JEnv, RetVal);
149 Возвращает Result
```

<a id="sym-1187370"></a>

## FJavaClassObject::CallMethod

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 153 · function

```
float FJavaClassObject::CallMethod(FJavaClassMethod Method,...)
```

Границы Ctags · строки 153–162

```
155 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
156 Объявляет — va_list Params;
157 Вызывает va_start(Params, Method)
158 Объявляет — float RetVal = JEnv->CallFloatMethodV(Object, Method.Method, Params);
159 Вызывает va_end(Params)
160 Вызывает VerifyException()
161 Возвращает RetVal
```

<a id="sym-1187371"></a>

## FJavaClassObject::GetJString

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 164 · function

```
FScopedJavaObject<jstring> FJavaClassObject::GetJString(const FString & String)
```

AST · строки 164–168

```
166 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
167 Возвращает FJavaHelper::ToJavaString(JEnv, String)
```

<a id="sym-1187372"></a>

## FJavaClassObject::VerifyException

Source/Runtime/Core/Private/Android/AndroidJava.cpp, строка 170 · function

```
void FJavaClassObject::VerifyException()
```

AST · строки 170–179

```
172 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
173 Если (JEnv->ExceptionCheck())
175   Вызывает JEnv->ExceptionDescribe()
176   Вызывает JEnv->ExceptionClear()
177   Вызывает verify(false && "Java JNI call failed with an exception.")
```

<a id="sym-1187373"></a>

## AndroidJavaEnv::InitializeJavaEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 16 · function

```
void AndroidJavaEnv::InitializeJavaEnv(JavaVM * VM,jint Version,jobject GlobalThis)
```

Передаёт управление InitializeJavaEnv без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает InitializeJavaEnv()
```

<a id="sym-1187374"></a>

## AndroidJavaEnv::InitializeJavaEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 21 · function

```
void AndroidJavaEnv::InitializeJavaEnv()
```

Передаёт управление UE::Jni::Env.Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает UE::Jni::Env.Initialize()
```

<a id="sym-1187375"></a>

## AndroidJavaEnv::GetClassLoader

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 26 · function

```
jobject AndroidJavaEnv::GetClassLoader()
```

AST · строки 26–29

```
28 Возвращает ClassLoader
```

<a id="sym-1187376"></a>

## AndroidJavaEnv::GetJavaEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 31 · function

```
JNIEnv * AndroidJavaEnv::GetJavaEnv(bool bRequireGlobalThis)
```

AST · строки 31–34

```
33 Возвращает UE::Jni::Env
```

<a id="sym-1187377"></a>

## AndroidJavaEnv::FindJavaClass

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 36 · function

```
jclass AndroidJavaEnv::FindJavaClass(const char * name)
```

AST · строки 36–58

```
38 Объявляет — JNIEnv* Env = GetJavaEnv();
39 Если (!Env)
41   Возвращает nullptr
44 Объявляет — jstring ClassNameObj = Env->NewStringUTF(name);
45 Объявляет — jclass FoundClass = UE::Jni::Java::Lang::FClassLoader::loadClass(ClassLoader, ClassNameObj).Leak();
47 Если (Env->ExceptionCheck())
50   Вызывает Env->ExceptionClear()
52   Записывает в FoundClass значение static_cast<jclass>(Env->FindClass(name))
53   Вызывает CheckJavaException()
55 Вызывает Env->DeleteLocalRef(ClassNameObj)
57 Возвращает FoundClass
```

<a id="sym-1187378"></a>

## AndroidJavaEnv::FindJavaClassGlobalRef

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 60 · function

```
jclass AndroidJavaEnv::FindJavaClassGlobalRef(const char * name)
```

AST · строки 60–83

```
62 Объявляет — JNIEnv* Env = GetJavaEnv();
63 Если (!Env)
65   Возвращает nullptr
68 Объявляет — jstring ClassNameObj = Env->NewStringUTF(name);
69 Объявляет — auto FoundClass = UE::Jni::Java::Lang::FClassLoader::loadClass(ClassLoader, ClassNameObj);
71 Если (Env->ExceptionCheck())
74   Вызывает Env->ExceptionClear()
76   Записывает в FoundClass значение NewScopedJavaObject(Env, static_cast<jclass>(Env->FindClass(name)))
77   Вызывает CheckJavaException()
79 Вызывает Env->DeleteLocalRef(ClassNameObj)
81 Объявляет — auto GlobalClass = (jclass)Env->NewGlobalRef(*FoundClass);
82 Возвращает GlobalClass
```

<a id="sym-1187379"></a>

## AndroidJavaEnv::DetachJavaEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 85 · function

```
void AndroidJavaEnv::DetachJavaEnv()
```

Передаёт управление GJavaVM->DetachCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает GJavaVM->DetachCurrentThread()
```

<a id="sym-1187380"></a>

## AndroidJavaEnv::CheckJavaException

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 90 · function

```
bool AndroidJavaEnv::CheckJavaException()
```

AST · строки 90–105

```
92 Объявляет — JNIEnv* Env = GetJavaEnv();
93 Если (!Env)
95   Возвращает true
97 Если (Env->ExceptionCheck())
99   Вызывает Env->ExceptionDescribe()
100   Вызывает Env->ExceptionClear()
101   Вызывает verify(false && "Java JNI call failed with an exception.")
102   Возвращает true
104 Возвращает false
```

<a id="sym-1187381"></a>

## FJavaHelper::FStringFromLocalRef

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 107 · function

```
FString FJavaHelper::FStringFromLocalRef(JNIEnv * Env,jstring JavaString)
```

AST · строки 107–117

```
109 Объявляет — FString ReturnString = FStringFromParam(Env, JavaString);
111 Если (Env && JavaString)
113   Вызывает Env->DeleteLocalRef(JavaString)
116 Возвращает ReturnString
```

<a id="sym-1187382"></a>

## FJavaHelper::FStringFromGlobalRef

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 119 · function

```
FString FJavaHelper::FStringFromGlobalRef(JNIEnv * Env,jstring JavaString)
```

AST · строки 119–129

```
121 Объявляет — FString ReturnString = FStringFromParam(Env, JavaString);
123 Если (Env && JavaString)
125   Вызывает Env->DeleteGlobalRef(JavaString)
128 Возвращает ReturnString
```

<a id="sym-1187383"></a>

## FJavaHelper::FStringFromParam

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 131 · function

```
FString FJavaHelper::FStringFromParam(JNIEnv * Env,jstring JavaString)
```

AST · строки 131–142

```
133 Если (!Env || !JavaString || Env->IsSameObject(JavaString, NULL))
135   Возвращает {}
138 Объявляет — const auto chars = Env->GetStringUTFChars(JavaString, 0);
139 Объявляет — FString ReturnString(UTF8_TO_TCHAR(chars));
140 Вызывает Env->ReleaseStringUTFChars(JavaString, chars)
141 Возвращает ReturnString
```

<a id="sym-1187384"></a>

## FJavaHelper::ToJavaString

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 144 · function

```
FScopedJavaObject<jstring> FJavaHelper::ToJavaString(JNIEnv * Env,const FString & UnrealString)
```

AST · строки 144–148

```
146 Вызывает check(Env)
147 Возвращает NewScopedJavaObject(Env, Env->NewStringUTF(TCHAR_TO_UTF8(*UnrealString)))
```

<a id="sym-1187385"></a>

## FJavaHelper::ToJavaStringArray

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 150 · function

```
FScopedJavaObject<jobjectArray> FJavaHelper::ToJavaStringArray(JNIEnv * Env,const TArray<FStringView> & UnrealStrings)
```

AST · строки 150–166

```
152 Объявляет — jobjectArray ObjectArray = Env->NewObjectArray((jsize)UnrealStrings.Num(), UE::Jni::Class<UE::Jni::Java::Lang::FString>, NULL);
153 Цикл — for (int32 Idx = 0; Idx < UnrealStrings.Num(); ++Idx)
156   Если (UnrealStrings[Idx].GetData())
158     Вызывает Env->SetObjectArrayElement(ObjectArray, Idx, *FScopedJavaObject{Env->NewStringUTF(TCHAR_TO_UTF8(UnrealStrings[Idx].GetData()))})
160   Иначе
162     Вызывает Env->SetObjectArrayElement(ObjectArray, Idx, *FScopedJavaObject{Env->NewStringUTF("")})
165 Возвращает NewScopedJavaObject(Env, ObjectArray)
```

<a id="sym-1187386"></a>

## FJavaHelper::ObjectArrayToFStringTArray

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 168 · function

```
TArray<FString> FJavaHelper::ObjectArrayToFStringTArray(JNIEnv * Env,jobjectArray ObjectArray)
```

AST · строки 168–184

```
170 Объявляет — TArray<FString> ArrayOfStrings;
171 Если (Env && ObjectArray && !Env->IsSameObject(ObjectArray, NULL))
173   Объявляет — jsize Size = Env->GetArrayLength(ObjectArray);
175   Вызывает ArrayOfStrings.Reserve(Size)
177   Цикл — for (jsize Idx = 0; Idx < Size; ++Idx)
179     Объявляет — FString Entry = FStringFromLocalRef(Env, (jstring)Env->GetObjectArrayElement(ObjectArray, Idx));
180     Вызывает ArrayOfStrings.Add(MoveTemp(Entry))
183 Возвращает ArrayOfStrings
```

<a id="sym-1187387"></a>

## UE::Jni::FEnv::FEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 188 · function

```
UE::Jni::FEnv::FEnv()
```

AST · строки 188–216

```
190 Вызывает check(GJavaVM)
192 Если (jint Result = GJavaVM->GetEnv((void**)&Value, JNI_VERSION_1_6); Result == JNI_EDETACHED)
194   Записывает в bAttached значение true
196   Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
197   Объявляет — auto ThreadName = StringCast<char>(*FThreadManager::GetThreadName(ThreadId));
198   Объявляет — JavaVMAttachArgs Args{JNI_VERSION_1_6, ThreadName.Length() ? ThreadName.Get() : FAndroidMisc::GetThreadName(ThreadId)};
200   Если (Result = GJavaVM->AttachCurrentThread(&Value, &Args); Result)
202     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEnv failed to attach thread! Result = %d"), Result)
203     Вызывает check(false)
206 Иначе
208   Записывает в bAttached значение false
210   Если (Result)
212     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEnv failed to get JNI environment! Result = %d"), Result)
213     Вызывает check(false)
```

<a id="sym-1187388"></a>

## UE::Jni::FEnv::~FEnv

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 218 · function

```
UE::Jni::FEnv::~FEnv()
```

AST · строки 218–230

```
220 Если (bAttached)
222   Вызывает check(GJavaVM)
224   Если (jint Result = GJavaVM->DetachCurrentThread())
226     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEnv failed to detach thread! Result = %d"), Result)
227     Вызывает check(false)
```

<a id="sym-1187389"></a>

## UE::Jni::FEnv::FindClass

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 232 · function

```
FScopedJavaObject<jclass> UE::Jni::FEnv::FindClass(const char * ClassName) const
```

AST · строки 232–242

```
234 Объявляет — FScopedJavaObject<jclass> Class = Java::Lang::FClassLoader::loadClass(ClassLoader, *FScopedJavaObject{Value->NewStringUTF(ClassName)});
236 Если (!Class)
238   Вызывает Value->ExceptionClear()
241 Возвращает Class
```

<a id="sym-1187390"></a>

## UE::Jni::FEnv::Register

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 244 · function

```
bool UE::Jni::FEnv::Register(jclass Class,TArrayView<const FMember> Members) const
```

AST · строки 244–314

```
246 Перебор — for (const FMember& Member : Members)
248   Выбор ветви — switch (Member.Type)
250     Ветка FMember::StaticField
252       Вызывает checkf(!*Member.FieldId, TEXT("FEnv::Register called more than once"))
254       Объявляет — jfieldID FieldId = Value->GetStaticFieldID(Class, Member.Name, Member.Signature);
256       Если (!FieldId)
258         Вызывает Value->ExceptionClear()
259         Возвращает false
262       Записывает в *Member.FieldId значение FieldId
264       Выходит из ближайшего цикла или switch — break;
265     Ветка FMember::Field
267       Вызывает checkf(!*Member.FieldId, TEXT("FEnv::Register called more than once"))
269       Объявляет — jfieldID FieldId = Value->GetFieldID(Class, Member.Name, Member.Signature);
271       Если (!FieldId)
273         Вызывает Value->ExceptionClear()
274         Возвращает false
277       Записывает в *Member.FieldId значение FieldId
279       Выходит из ближайшего цикла или switch — break;
280     Ветка FMember::StaticMethod
282       Вызывает checkf(!*Member.MethodId, TEXT("FEnv::Register called more than once"))
284       Объявляет — jmethodID MethodId = Value->GetStaticMethodID(Class, Member.Name, Member.Signature);
286       Если (!MethodId)
288         Вызывает Value->ExceptionClear()
289         Возвращает false
292       Записывает в *Member.MethodId значение MethodId
294       Выходит из ближайшего цикла или switch — break;
295     Ветка FMember::Method
297       Вызывает checkf(!*Member.MethodId, TEXT("FEnv::Register called more than once"))
299       Объявляет — jmethodID MethodId = Value->GetMethodID(Class, Member.Name, Member.Signature);
301       Если (!MethodId)
303         Вызывает Value->ExceptionClear()
304         Возвращает false
307       Записывает в *Member.MethodId значение MethodId
309       Выходит из ближайшего цикла или switch — break;
313 Возвращает true
```

<a id="sym-1187391"></a>

## UE::Jni::FEnv::Register

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 316 · function

```
bool UE::Jni::FEnv::Register(jclass Class,TArrayView<const FNativeMethod> NativeMethods) const
```

AST · строки 316–325

```
318 Если (Value->RegisterNatives(Class, NativeMethods.GetData(), jint(NativeMethods.Num())) < 0)
320   Вызывает Value->ExceptionClear()
321   Возвращает false
324 Возвращает true
```

<a id="sym-1187392"></a>

## UE::Jni::FEnv::Marshal

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 327 · function

```
FScopedJavaObject<Java::Lang::FString * > UE::Jni::FEnv::Marshal(FStringView Param) const
```

AST · строки 327–330

```
329 Возвращает NewScopedJavaObject(Value, Value->NewString(reinterpret_cast<const jchar*>(Param.GetData()), Param.Len()))
```

<a id="sym-1187393"></a>

## UE::Jni::FEnv::Marshal

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 332 · function

```
FString UE::Jni::FEnv::Marshal(Java::Lang::FString * Param) const
```

AST · строки 332–348

```
334 Объявляет — FString String;
336 Если (Param)
338   Если (jsize Len = Value->GetStringLength(Param))
340     Вызывает String.GetCharArray().AddUninitialized(Len + 1)
341     Объявляет — TCHAR* Buffer = String.GetCharArray().GetData();
342     Вызывает Value->GetStringRegion(Param, 0, Len, reinterpret_cast<jchar*>(Buffer))
343     Записывает в Buffer[Len] значение '\0'
347 Возвращает String
```

<a id="sym-1187394"></a>

## UE::Jni::FEnv::Initialize

Source/Runtime/Core/Private/Android/AndroidJavaEnv.cpp, строка 352 · function

```
void UE::Jni::FEnv::Initialize() const
```

AST с фрагментами · строки 352–372

```
354 Объявляет — using namespace Java::Lang;
356 Объявляет — Class<FString> = NewGlobalRef(*FScopedJavaObject<TClass<FString>*>{Value->FindClass(ClassName<FString>.GetData())});
358 Вызывает Initialize<FClassLoader, false>(*FScopedJavaObject<TClass<FClassLoader>*>{Value->FindClass(ClassName<FClassLoader>.GetData())})
360 Объявляет — Class<FGameActivity> = NewGlobalRef(*FScopedJavaObject<TClass<FGameActivity>*>{Value->FindClass(ClassName<FGameActivity>.GetData())});
361 Вызывает Initialize<FGameActivity, false>(Class<FGameActivity>)
363 Записывает в ClassLoader значение NewGlobalRef(*Get<FClassLoader* ()>(*FScopedJavaObject<TClass<FClass>*>{Value->FindClass(ClassName<FClass>.GetData())}, "getClassLoader")(Class<FGameActivity>))
365 Вызывает Initialize<FInteger>()
366 Вызывает Initialize<Java::Util::FHashMap>()
368 Цикл — for (auto* Initialize = &__start_UE_Jni_Initialize; Initialize < &__stop_UE_Jni_Initialize; ++Initialize)
370   Вызывает (this->**Initialize)()
```

<a id="sym-1187395"></a>

## FJavaAndroidMessageBox::FJavaAndroidMessageBox

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 7 · function

```
FJavaAndroidMessageBox::FJavaAndroidMessageBox()
```

AST · строки 7–15

```
8 Инициализирует — : FJavaClassObject(GetClassName(), "()V") , SetCaptionMethod(GetClassMethod("setCaption", "(Ljava/lang/String;)V")) , SetTextMethod(GetClassMethod("setText", "(Ljava/lang/String;)V")) , AddButtonMethod(GetClassMethod("addButton", "(Ljava/lang/String;)V")) , ClearMethod(GetClassMethod("clear", "()V")) , ShowMethod(GetClassMethod("show", "()I"))
14 Пустое тело функции.
```

<a id="sym-1187396"></a>

## FJavaAndroidMessageBox::SetCaption

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 17 · function

```
void FJavaAndroidMessageBox::SetCaption(const FString & Text)
```

AST · строки 17–20

```
19 Вызывает CallMethod<void>(SetCaptionMethod, *GetJString(Text))
```

<a id="sym-1187397"></a>

## FJavaAndroidMessageBox::SetText

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 22 · function

```
void FJavaAndroidMessageBox::SetText(const FString & Text)
```

AST · строки 22–25

```
24 Вызывает CallMethod<void>(SetTextMethod, *GetJString(Text))
```

<a id="sym-1187398"></a>

## FJavaAndroidMessageBox::AddButton

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 27 · function

```
void FJavaAndroidMessageBox::AddButton(const FString & Text)
```

AST · строки 27–30

```
29 Вызывает CallMethod<void>(AddButtonMethod, *GetJString(Text))
```

<a id="sym-1187399"></a>

## FJavaAndroidMessageBox::Clear

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 32 · function

```
void FJavaAndroidMessageBox::Clear()
```

AST · строки 32–35

```
34 Вызывает CallMethod<void>(ClearMethod)
```

<a id="sym-1187400"></a>

## FJavaAndroidMessageBox::Show

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 37 · function

```
int32 FJavaAndroidMessageBox::Show()
```

AST · строки 37–40

```
39 Возвращает CallMethod<int32>(ShowMethod)
```

<a id="sym-1187401"></a>

## FJavaAndroidMessageBox::GetClassName

Source/Runtime/Core/Private/Android/AndroidJavaMessageBox.cpp, строка 42 · function

```
FName FJavaAndroidMessageBox::GetClassName()
```

AST · строки 42–52

```
44 Если (FAndroidMisc::GetAndroidBuildVersion() >= 1)
46   Возвращает FName("com/epicgames/unreal/MessageBox01")
48 Иначе
50   Возвращает FName()
```

<a id="sym-1187402"></a>

## UE::Jni::AndroidProfiling::FProfilerAccessor::nativeOnProfileFinish

Source/Runtime/Core/Private/Android/AndroidJniAndroidProfilingProfilerAccessor.h, строка 17 · prototype

```
void JNICALL UE::Jni::AndroidProfiling::FProfilerAccessor::nativeOnProfileFinish(JNIEnv * env,jclass clazz,jstring ProfileNameJava,jstring ProfileErrorJava,jstring ProfileFilepathJava)
```

[Разбор связанной реализации](symbols-1188.md#sym-1187934)

<a id="sym-1187403"></a>

## MemoryTrace_CreateInternal

Source/Runtime/Core/Private/Android/AndroidMemoryTrace.cpp, строка 11 · prototype

```
FMalloc * MemoryTrace_CreateInternal(FMalloc *,EMemoryTraceInit)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1188.md#sym-1187404)

<a id="sym-1187404"></a>

## MemoryTrace_Create

Source/Runtime/Core/Private/Android/AndroidMemoryTrace.cpp, строка 14 · function

```
FMalloc * MemoryTrace_Create(FMalloc * InMalloc)
```

AST · строки 14–31

```
16 Объявляет — const char* UEEnableMemoryTracing = getenv("UEEnableMemoryTracing");
17 Вызывает __android_log_print(ANDROID_LOG_DEBUG, "UE", "getenv(\"UEEnableMemoryTracing\") == \"%s\"", UEEnableMemoryTracing ? UEEnableMemoryTracing : "nullptr")
21 Объявляет — EMemoryTraceInit Mode = EMemoryTraceInit::Disabled;
22 Если (UEEnableMemoryTracing != nullptr && !strncmp(UEEnableMemoryTracing, "light", 5))
24   Записывает в Mode значение EMemoryTraceInit::Light
26 Иначе
26   Если (UEEnableMemoryTracing != nullptr)
28     Записывает в Mode значение EMemoryTraceInit::Full
30 Возвращает MemoryTrace_CreateInternal(InMalloc, Mode)
```

<a id="sym-1187405"></a>

## Modules_Initialize

Source/Runtime/Core/Private/Android/AndroidModuleDiagnostics.cpp, строка 17 · function

```
void Modules_Initialize()
```

AST с фрагментами · строки 17–94

```
19 Ветка препроцессора — #if !UE_BUILD_SHIPPING
20   Объявляет — using namespace UE::Trace;
22   Объявляет — constexpr uint32 SizeOfSymbolFormatString = 5;
23   Операция — UE_TRACE_LOG(Diagnostics, ModuleInit, ModuleChannel, sizeof(ANSICHAR) * SizeOfSymbolFormatString) << ModuleInit.SymbolFormat("dwarf", SizeOfSymbolFormatString) << ModuleInit.ModuleBaseShift(uint8(0))
27   Объявляет — HeapId ProgramHeapId = MemoryTrace_HeapSpec(EMemoryTraceRootHeap::SystemMemory, TEXT("Program"), EMemoryTraceHeapFlags::NeverFrees);
29   Объявляет — auto IterateCallback = [](struct dl_phdr_info *Info, size_t /*size*/, void *Data) { int32 TotalMemSize = 0; uint64 RealBase = Info->dlpi_addr; bool bRealBaseSet = false; constexpr uint32 GNUSectionNameSize = 4; constexpr uint32 BuildIdSize = 20; uint8 BuildId[BuildIdSize] = {0}; FMemory::Memzero(BuildId, BuildIdSize); bool bBuildIdSet = false; for (int SectionIdx = 0; SectionIdx < Info->dlpi_phnum; SectionIdx++) { TotalMemSize += Info->dlpi_phdr[SectionIdx].p_memsz; uint64 Offset = Info->dlpi_addr + Info->dlpi_phdr[SectionIdx].p_vaddr; uint32 Type = Info->dlpi_phdr[SectionIdx].p_type; if (!bRealBaseSet && Type == PT_LOAD) { RealBase = Offset; bRealBaseSet = true; } if (!bBuildIdSet && Type == PT_NOTE) { ElfW(Nhdr)* Note = (ElfW(Nhdr)*)Offset; char* NoteName = (char*)Note + sizeof(ElfW(Nhdr)); uint8* NoteDesc = (uint8*)Note + sizeof(ElfW(Nhdr)) + Note->n_namesz; if (Note->n_namesz == GNUSectionNameSize && Note->n_type == NT_GNU_BUILD_ID && strcmp(NoteName, ELF_NOTE_GNU) == 0) { FMemory::Memcpy(BuildId, NoteDesc, FMath::Min(BuildIdSize, Note->n_descsz)); bBuildIdSet = true; } } } FString ImageName = FString(Info->dlpi_name); if (ImageName.IsEmpty()) { constexpr bool bRemoveExtension = false; ImageName = FPlatformProcess::ExecutableName(bRemoveExtension); } ImageName = FPaths::GetCleanFilename(ImageName); UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, sizeof(TCHAR) * ImageName.Len() + BuildIdSize) << ModuleLoad.Name(*ImageName, ImageName.Len()) << ModuleLoad.Base(RealBase) << ModuleLoad.Size(TotalMemSize) << ModuleLoad.ImageId(BuildId, BuildIdSize); #if UE_MEMORY_TRACE_ENABLED { UE_TRACE_METADATA_CLEAR_SCOPE(); LLM(UE_MEMSCOPE(ELLMTag::ProgramSize)); MemoryTrace_Alloc(RealBase, TotalMemSize, 1); HeapId ProgramHeapId = *(HeapId*)Data; MemoryTrace_MarkAllocAsHeap(RealBase, ProgramHeapId); MemoryTrace_Alloc(RealBase, TotalMemSize, 1); } #endif // UE_MEMORY_TRACE_ENABLED return 0; };
92   Вызывает dl_iterate_phdr(IterateCallback, &ProgramHeapId)
```

<a id="sym-1187406"></a>

## Modules_Initialize::__anon4be92ada0102

Source/Runtime/Core/Private/Android/AndroidModuleDiagnostics.cpp, строка 30 · function

```
Modules_Initialize::__anon4be92ada0102(struct dl_phdr_info *Info, size_t , void *Data)
```

Лямбда AST с фрагментами · строки 30–91

```
29 Захват лямбды — []
31 Объявляет — int32 TotalMemSize = 0;
32 Объявляет — uint64 RealBase = Info->dlpi_addr;
33 Объявляет — bool bRealBaseSet = false;
35 Объявляет — constexpr uint32 GNUSectionNameSize = 4;
36 Объявляет — constexpr uint32 BuildIdSize = 20;
37 Объявляет — uint8 BuildId[BuildIdSize] = {0};
38 Вызывает FMemory::Memzero(BuildId, BuildIdSize)
39 Объявляет — bool bBuildIdSet = false;
40 Цикл — for (int SectionIdx = 0; SectionIdx < Info->dlpi_phnum; SectionIdx++)
42   Обновляет TotalMemSize операцией += с Info->dlpi_phdr[SectionIdx].p_memsz
44   Объявляет — uint64 Offset = Info->dlpi_addr + Info->dlpi_phdr[SectionIdx].p_vaddr;
45   Объявляет — uint32 Type = Info->dlpi_phdr[SectionIdx].p_type;
47   Если (!bRealBaseSet && Type == PT_LOAD)
49     Записывает в RealBase значение Offset
50     Записывает в bRealBaseSet значение true
52   Если (!bBuildIdSet && Type == PT_NOTE)
54     Операция — ElfW(Nhdr)* Note = (ElfW(Nhdr)*)Offset
55     Объявляет — char* NoteName = (char*)Note + sizeof(ElfW(Nhdr));
56     Объявляет — uint8* NoteDesc = (uint8*)Note + sizeof(ElfW(Nhdr)) + Note->n_namesz;
57     Если (Note->n_namesz == GNUSectionNameSize && Note->n_type == NT_GNU_BUILD_ID && strcmp(NoteName, ELF_NOTE_GNU) == 0)
59       Вызывает FMemory::Memcpy(BuildId, NoteDesc, FMath::Min(BuildIdSize, Note->n_descsz))
60       Записывает в bBuildIdSet значение true
65 Объявляет — FString ImageName = FString(Info->dlpi_name);
66 Если (ImageName.IsEmpty())
68   Объявляет — constexpr bool bRemoveExtension = false;
69   Записывает в ImageName значение FPlatformProcess::ExecutableName(bRemoveExtension)
71 Записывает в ImageName значение FPaths::GetCleanFilename(ImageName)
73 Операция — UE_TRACE_LOG(Diagnostics, ModuleLoad, ModuleChannel, sizeof(TCHAR) * ImageName.Len() + BuildIdSize) << ModuleLoad.Name(*ImageName, ImageName.Len()) << ModuleLoad.Base(RealBase) << ModuleLoad.Size(TotalMemSize) << ModuleLoad.ImageId(BuildId, BuildIdSize)
79 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
81   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
82   Вызывает LLM(UE_MEMSCOPE(ELLMTag::ProgramSize))
83   Вызывает MemoryTrace_Alloc(RealBase, TotalMemSize, 1)
84   Объявляет — HeapId ProgramHeapId = *(HeapId*)Data;
85   Вызывает MemoryTrace_MarkAllocAsHeap(RealBase, ProgramHeapId)
86   Вызывает MemoryTrace_Alloc(RealBase, TotalMemSize, 1)
90 Возвращает 0
```

<a id="sym-1187407"></a>

## dl_unwind_find_exidx

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 60 · prototype

```
__BEGIN_DECLS _Unwind_Ptr dl_unwind_find_exidx(_Unwind_Ptr pc,int * pcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187408"></a>

## find_exidx

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 63 · function

```
__END_DECLS uintptr_t find_exidx(uintptr_t pc,size_t * out_exidx_size)
```

AST · строки 63–68

```
64 Объявляет — int count;
65 Объявляет — uintptr_t start = (uintptr_t)dl_unwind_find_exidx((_Unwind_Ptr)pc, &count);
66 Записывает в *out_exidx_size значение count
67 Возвращает start
```

<a id="sym-1187409"></a>

## prel_to_absolute

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 72 · function

```
uintptr_t prel_to_absolute(uintptr_t place,uint32_t prel_offset)
```

AST · строки 72–74

```
73 Возвращает place + (((int32_t)(prel_offset << 1)) >> 1)
```

<a id="sym-1187410"></a>

## try_get_word

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 76 · function

```
bool try_get_word(uintptr_t ptr,uint32_t * out_value)
```

AST · строки 76–83

```
77 Если (ptr & 3)
78   Записывает в *out_value значение 0xffffffffL
79   Возвращает false
81 Записывает в *out_value значение *(uint32_t*)ptr
82 Возвращает true
```

<a id="sym-1187411"></a>

## try_get_half_word

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 85 · function

```
bool try_get_half_word(uint32_t pc,uint16_t * out_value)
```

AST · строки 85–92

```
86 Объявляет — uint32_t word;
87 Если (try_get_word(pc & ~2, &word))
88   Записывает в *out_value значение pc & 2 ? word >> 16 : word & 0xffff
89   Возвращает true
91 Возвращает false
```

<a id="sym-1187412"></a>

## get_exception_handler

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 94 · function

```
uintptr_t get_exception_handler(uintptr_t pc)
```

AST · строки 94–147

```
95 Если (!pc)
96   Возвращает 0
99 Объявляет — size_t exidx_size;
100 Объявляет — uintptr_t exidx_start = find_exidx(pc, &exidx_size);
102 Объявляет — uintptr_t handler = 0;
103 Объявляет — int32_t handler_index = -1;
104 Если (exidx_start)
105   Объявляет — uint32_t low = 0;
106   Объявляет — uint32_t high = exidx_size;
107   Цикл с условием — while (low < high)
108     Объявляет — uint32_t index = (low + high) / 2;
109     Объявляет — uintptr_t entry = exidx_start + index * 8;
110     Объявляет — uint32_t entry_prel_pc;
111     Если (!try_get_word(entry, &entry_prel_pc))
112       Выходит из ближайшего цикла или switch — break;
114     Объявляет — uintptr_t entry_pc = prel_to_absolute(entry, entry_prel_pc);
115     Если (pc < entry_pc)
116       Записывает в high значение index
117       Переходит к следующей итерации — continue;
119     Если (index + 1 < exidx_size)
120       Объявляет — uintptr_t next_entry = entry + 8;
121       Объявляет — uint32_t next_entry_prel_pc;
122       Если (!try_get_word(next_entry, &next_entry_prel_pc))
123         Выходит из ближайшего цикла или switch — break;
125       Объявляет — uintptr_t next_entry_pc = prel_to_absolute(next_entry, next_entry_prel_pc);
126       Если (pc >= next_entry_pc)
127         Записывает в low значение index + 1
128         Переходит к следующей итерации — continue;
131     Объявляет — uintptr_t entry_handler_ptr = entry + 4;
132     Объявляет — uint32_t entry_handler;
133     Если (!try_get_word(entry_handler_ptr, &entry_handler))
134       Выходит из ближайшего цикла или switch — break;
136     Если (entry_handler & (1L << 31))
137       Записывает в handler значение entry_handler_ptr
138     Иначе
138       Если (entry_handler != EXIDX_CANTUNWIND)
139         Записывает в handler значение prel_to_absolute(entry_handler_ptr, entry_handler)
141     Записывает в handler_index значение index
142     Выходит из ближайшего цикла или switch — break;
146 Возвращает handler
```

<a id="sym-1187413"></a>

## try_next_byte

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 162 · function

```
bool try_next_byte(byte_stream_t * stream,uint8_t * out_value)
```

AST · строки 162–184

```
163 Объявляет — uint8_t result;
164 Выбор ветви — switch (stream->ptr & 3)
165   Ветка 0
166     Если (!try_get_word(stream->ptr, &stream->word))
167       Записывает в *out_value значение 0
168       Возвращает false
170     Записывает в *out_value значение stream->word >> 24
171     Выходит из ближайшего цикла или switch — break;
172   Ветка 1
173     Записывает в *out_value значение stream->word >> 16
174     Выходит из ближайшего цикла или switch — break;
175   Ветка 2
176     Записывает в *out_value значение stream->word >> 8
177     Выходит из ближайшего цикла или switch — break;
178   Ветка default
179     Записывает в *out_value значение stream->word
180     Выходит из ближайшего цикла или switch — break;
182 Обновляет stream->ptr операцией += с 1
183 Возвращает true
```

<a id="sym-1187414"></a>

## set_reg

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 186 · function

```
void set_reg(unwind_state_t * state,uint32_t reg,uint32_t value)
```

AST · строки 186–188

```
187 Записывает в state->gregs[reg] значение value
```

<a id="sym-1187415"></a>

## try_pop_registers

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 190 · function

```
bool try_pop_registers(unwind_state_t * state,uint32_t mask)
```

AST · строки 190–211

```
191 Объявляет — uint32_t sp = state->gregs[R_SP];
192 Объявляет — bool sp_updated = false;
193 Цикл — for (int i = 0; i < 16; i++)
194   Если (mask & (1 << i))
195     Объявляет — uint32_t value;
196     Если (!try_get_word(sp, &value))
197       Возвращает false
199     Если (i == R_SP)
200       Записывает в sp_updated значение true
202     Вызывает set_reg(state, i, value)
203     Обновляет sp операцией += с 4
207 Если (!sp_updated)
208   Вызывает set_reg(state, R_SP, sp)
210 Возвращает true
```

<a id="sym-1187416"></a>

## execute_personality_routine

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 226 · function

```
bool execute_personality_routine(unwind_state_t * state,byte_stream_t * stream,int pr_index)
```

AST · строки 226–384

```
227 Объявляет — size_t size;
228 Выбор ветви — switch (pr_index)
229   Ветка 0
230     Записывает в size значение 3
231     Выходит из ближайшего цикла или switch — break;
232   Ветка 1
233   Ветка 2
234     Объявляет — uint8_t size_byte;
235     Если (!try_next_byte(stream, &size_byte))
236       Возвращает false
238     Записывает в size значение (uint32_t)size_byte * sizeof(uint32_t) + 2
239     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Возвращает false
244 Объявляет — bool pc_was_set = false;
245 Цикл с условием — while (size--)
246   Объявляет — uint8_t op;
247   Если (!try_next_byte(stream, &op))
248     Возвращает false
250   Если ((op & 0xc0) == 0x00)
252     Вызывает set_reg(state, R_SP, state->gregs[R_SP] + ((op & 0x3f) << 2) + 4)
253   Иначе
253     Если ((op & 0xc0) == 0x40)
255       Вызывает set_reg(state, R_SP, state->gregs[R_SP] - ((op & 0x3f) << 2) - 4)
256     Иначе
256       Если ((op & 0xf0) == 0x80)
257         Объявляет — uint8_t op2;
258         Если (!(size--) || !try_next_byte(stream, &op2))
259           Возвращает false
261         Объявляет — uint32_t mask = (((uint32_t)op & 0x0f) << 12) | ((uint32_t)op2 << 4);
262         Если (mask)
264           Если (!try_pop_registers(state, mask))
265             Возвращает false
267           Если (mask & (1 << R_PC))
268             Записывает в pc_was_set значение true
270         Иначе
272           Возвращает false
274       Иначе
274         Если ((op & 0xf0) == 0x90)
275           Если (op != 0x9d && op != 0x9f)
277             Вызывает set_reg(state, R_SP, state->gregs[op & 0x0f])
278           Иначе
281             Возвращает false
283         Иначе
283           Если ((op & 0xf8) == 0xa0)
285             Объявляет — uint32_t mask = (0x0ff0 >> (7 - (op & 0x07))) & 0x0ff0;
286             Если (!try_pop_registers(state, mask))
287               Возвращает false
289           Иначе
289             Если ((op & 0xf8) == 0xa8)
291               Объявляет — uint32_t mask = ((0x0ff0 >> (7 - (op & 0x07))) & 0x0ff0) | 0x4000;
292               Если (!try_pop_registers(state, mask))
293                 Возвращает false
295             Иначе
295               Если (op == 0xb0)
297                 Выходит из ближайшего цикла или switch — break;
298               Иначе
298                 Если (op == 0xb1)
299                   Объявляет — uint8_t op2;
300                   Если (!(size--) || !try_next_byte(stream, &op2))
301                     Возвращает false
303                   Если (op2 != 0x00 && (op2 & 0xf0) == 0x00)
305                     Если (!try_pop_registers(state, op2))
306                       Возвращает false
308                   Иначе
310                     Возвращает false
312                 Иначе
312                   Если (op == 0xb2)
314                     Объявляет — uint32_t value = 0;
315                     Объявляет — uint32_t shift = 0;
316                     Объявляет — uint8_t op2;
317                     Тело цикла — do
318                       Если (!(size--) || !try_next_byte(stream, &op2))
319                         Возвращает false
321                       Обновляет value операцией |= с (op2 & 0x7f) << shift
322                       Обновляет shift операцией += с 7
317                     Условие продолжения — (op2 & 0x80)
324                     Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (value << 2) + 0x204)
325                   Иначе
325                     Если (op == 0xb3)
327                       Объявляет — uint8_t op2;
328                       Если (!(size--) || !try_next_byte(stream, &op2))
329                         Возвращает false
331                       Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op2 & 0x0f) * 8 + 12)
332                     Иначе
332                       Если ((op & 0xf8) == 0xb8)
334                         Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op & 0x07) * 8 + 12)
335                       Иначе
335                         Если ((op & 0xf8) == 0xc0)
337                           Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op & 0x07) * 8 + 8)
338                         Иначе
338                           Если (op == 0xc6)
340                             Объявляет — uint8_t op2;
341                             Если (!(size--) || !try_next_byte(stream, &op2))
342                               Возвращает false
344                             Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op2 & 0x0f) * 8 + 8)
345                           Иначе
345                             Если (op == 0xc7)
346                               Объявляет — uint8_t op2;
347                               Если (!(size--) || !try_next_byte(stream, &op2))
348                                 Возвращает false
350                               Если (op2 != 0x00 && (op2 & 0xf0) == 0x00)
352                                 Вызывает set_reg(state, R_SP, state->gregs[R_SP] + __builtin_popcount(op2) * 4)
353                               Иначе
355                                 Возвращает false
357                             Иначе
357                               Если (op == 0xc8)
360                                 Объявляет — uint8_t op2;
361                                 Если (!(size--) || !try_next_byte(stream, &op2))
362                                   Возвращает false
364                                 Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op2 & 0x0f) * 8 + 8)
365                               Иначе
365                                 Если (op == 0xc9)
367                                   Объявляет — uint8_t op2;
368                                   Если (!(size--) || !try_next_byte(stream, &op2))
369                                     Возвращает false
371                                   Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op2 & 0x0f) * 8 + 8)
372                                 Иначе
372                                   Если ((op == 0xf8) == 0xd0)
374                                     Вызывает set_reg(state, R_SP, state->gregs[R_SP] + (uint32_t)(op & 0x07) * 8 + 8)
375                                   Иначе
377                                     Возвращает false
380 Если (!pc_was_set)
381   Вызывает set_reg(state, R_PC, state->gregs[R_LR])
383 Возвращает true
```

<a id="sym-1187417"></a>

## rewind_pc_arch

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 386 · function

```
uintptr_t rewind_pc_arch(uintptr_t pc)
```

AST · строки 386–420

```
387 Если (pc & 1)
406   Объявляет — uint16_t prev1, prev2;
407   Если (try_get_half_word(pc - 5, &prev1) && ((prev1 & 0xf000) == 0xf000) && try_get_half_word(pc - 3, &prev2) && ((prev2 & 0xe000) == 0xe000))
411     Обновляет pc операцией -= с 4
412   Иначе
413     Обновляет pc операцией -= с 2
415 Иначе
417   Обновляет pc операцией -= с 4
419 Возвращает pc
```

<a id="sym-1187418"></a>

## add_backtrace_entry

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 422 · function

```
backtrace_frame_t * add_backtrace_entry(uintptr_t pc,backtrace_frame_t * backtrace,size_t ignore_depth,size_t max_depth,size_t * ignored_frames,size_t * returned_frames)
```

AST · строки 422–438

```
425 Если (*ignored_frames < ignore_depth)
426   Обновляет *ignored_frames операцией += с 1
427   Возвращает NULL
429 Если (*returned_frames >= max_depth)
430   Возвращает NULL
432 Объявляет — backtrace_frame_t* frame = &backtrace[*returned_frames];
433 Записывает в frame->absolute_pc значение pc
434 Записывает в frame->stack_top значение 0
435 Записывает в frame->stack_size значение 0
436 Обновляет *returned_frames операцией += с 1
437 Возвращает frame
```

<a id="sym-1187419"></a>

## unwind_backtrace_common

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 440 · function

```
ssize_t unwind_backtrace_common(unwind_state_t * state,backtrace_frame_t * backtrace,size_t ignore_depth,size_t max_depth)
```

AST · строки 440–501

```
441 Объявляет — size_t ignored_frames = 0;
442 Объявляет — size_t returned_frames = 0;
444 Цикл — for (size_t index = 0; returned_frames < max_depth; index++)
445   Объявляет — uintptr_t pc = index ? rewind_pc_arch(state->gregs[R_PC]) : state->gregs[R_PC];
446   Объявляет — backtrace_frame_t* frame = add_backtrace_entry(pc, backtrace, ignore_depth, max_depth, &ignored_frames, &returned_frames);
448   Если (frame)
449     Записывает в frame->stack_top значение state->gregs[R_SP]
452   Объявляет — uintptr_t handler = get_exception_handler(pc);
453   Если (!handler)
457     Если (index == 0 && state->gregs[R_LR] && state->gregs[R_LR] != state->gregs[R_PC])
459       Вызывает set_reg(state, R_PC, state->gregs[R_LR])
460       Переходит к следующей итерации — continue;
461     Иначе
462       Выходит из ближайшего цикла или switch — break;
466   Объявляет — byte_stream_t stream;
467   Записывает в stream.ptr значение handler
468   Объявляет — uint8_t pr;
469   Если (!try_next_byte(&stream, &pr))
470     Выходит из ближайшего цикла или switch — break;
472   Если ((pr & 0xf0) != 0x80)
475     Выходит из ближайшего цикла или switch — break;
479   Если (!execute_personality_routine(state, &stream, pr & 0x0f))
480     Выходит из ближайшего цикла или switch — break;
482   Если (frame && state->gregs[R_SP] > frame->stack_top)
483     Записывает в frame->stack_size значение state->gregs[R_SP] - frame->stack_top
485   Если (!state->gregs[R_PC])
486     Выходит из ближайшего цикла или switch — break;
491 Если (returned_frames < max_depth && state->gregs[R_LR] && state->gregs[R_LR] != state->gregs[R_PC] /*&& is_executable_map(map_info_list, state->gregs[R_LR])*/)
497   Вызывает add_backtrace_entry(rewind_pc_arch(state->gregs[R_LR]), backtrace, ignore_depth, max_depth, &ignored_frames, &returned_frames)
500 Возвращает returned_frames
```

<a id="sym-1187420"></a>

## unwind_backtrace_signal_arch

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 503 · function

```
ssize_t unwind_backtrace_signal_arch(void * sigcontext,backtrace_frame_t * backtrace,size_t ignore_depth,size_t max_depth)
```

AST · строки 503–524

```
504 Объявляет — const ucontext_t* uc = (const ucontext_t*)sigcontext;
505 Объявляет — unwind_state_t state;
506 Записывает в state.gregs[0] значение uc->uc_mcontext.arm_r0
507 Записывает в state.gregs[1] значение uc->uc_mcontext.arm_r1
508 Записывает в state.gregs[2] значение uc->uc_mcontext.arm_r2
509 Записывает в state.gregs[3] значение uc->uc_mcontext.arm_r3
510 Записывает в state.gregs[4] значение uc->uc_mcontext.arm_r4
511 Записывает в state.gregs[5] значение uc->uc_mcontext.arm_r5
512 Записывает в state.gregs[6] значение uc->uc_mcontext.arm_r6
513 Записывает в state.gregs[7] значение uc->uc_mcontext.arm_r7
514 Записывает в state.gregs[8] значение uc->uc_mcontext.arm_r8
515 Записывает в state.gregs[9] значение uc->uc_mcontext.arm_r9
516 Записывает в state.gregs[10] значение uc->uc_mcontext.arm_r10
517 Записывает в state.gregs[11] значение uc->uc_mcontext.arm_fp
518 Записывает в state.gregs[12] значение uc->uc_mcontext.arm_ip
519 Записывает в state.gregs[13] значение uc->uc_mcontext.arm_sp
520 Записывает в state.gregs[14] значение uc->uc_mcontext.arm_lr
521 Записывает в state.gregs[15] значение uc->uc_mcontext.arm_pc
523 Возвращает unwind_backtrace_common(&state, backtrace, ignore_depth, max_depth)
```

<a id="sym-1187421"></a>

## unwind_backtrace_signal

Source/Runtime/Core/Private/Android/AndroidPlatformBacktrace.cpp, строка 528 · function

```
int32 unwind_backtrace_signal(void * sigcontext,uint64 * Backtrace,int32 MaxDepth)
```

AST · строки 528–545

```
530 Объявляет — int32 NumFrames = 0;
532 Ветка препроцессора — #if PLATFORM_ANDROID_ARM
533   Объявляет — const int32 BackTraceFramesSize = MaxDepth * sizeof(backtrace_frame_t);
534   Объявляет — backtrace_frame_t* BackTraceFrames = static_cast<backtrace_frame_t*>(FMemory_Alloca(BackTraceFramesSize));
535   Вызывает FPlatformMemory::Memzero(BackTraceFrames, BackTraceFramesSize)
537   Записывает в NumFrames значение unwind_backtrace_signal_arch(sigcontext, BackTraceFrames, 0, MaxDepth)
538   Цикл — for (int32 i = 0; i < NumFrames; ++i)
540     Записывает в Backtrace[i] значение BackTraceFrames[i].absolute_pc
544 Возвращает NumFrames
```

<a id="sym-1187422"></a>

## GetAndroidLibraryBaseAddress

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 27 · prototype

```
int64 GetAndroidLibraryBaseAddress()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187452)

<a id="sym-1187423"></a>

## AndroidThunkCpp_GetMetaDataString

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 29 · prototype

```
FString AndroidThunkCpp_GetMetaDataString(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187424"></a>

## AndroidRelativeToAbsolutePath

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 31 · prototype

```
FString AndroidRelativeToAbsolutePath(bool bUseInternalBasePath,FString RelPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187425"></a>

## SetCrashContextOnGameThread

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 34 · function

```
void SetCrashContextOnGameThread(const FString KeyIn,const FString ValueIn)
```

AST · строки 34–53

```
36 Если (IsInGameThread())
38   Вызывает FGenericCrashContext::SetGameData(KeyIn, ValueIn)
40 Иначе
40   Если (FTaskGraphInterface::IsRunning())
42     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Key = KeyIn, Value = ValueIn]() { FGenericCrashContext::SetGameData(Key, Value); } , TStatId(), NULL, ENamedThreads::GameThread)
49   Иначе
51     Вызывает UE_LOGF(LogAndroid, Log, "Failed to set crash context `%ls` = '%ls'", *KeyIn, *ValueIn)
```

<a id="sym-1187426"></a>

## SetCrashContextOnGameThread::__anond56cde570102

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 44 · function

```
SetCrashContextOnGameThread::__anond56cde570102()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [Key = KeyIn, Value = ValueIn]
45 Вызывает FGenericCrashContext::SetGameData(Key, Value)
```

<a id="sym-1187427"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetStringKey

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 56 · function

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetStringKey(JNIEnv * jenv,jobject thiz,jstring JavaKey,jstring JavaValue)
```

Границы Ctags · строки 56–63

```
58 Объявляет — FString Key, Value;
59 Записывает в Key значение FJavaHelper::FStringFromParam(jenv, JavaKey)
60 Записывает в Value значение FJavaHelper::FStringFromParam(jenv, JavaValue)
62 Вызывает SetCrashContextOnGameThread(Key, Value)
```

<a id="sym-1187428"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetBooleanKey

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 65 · function

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetBooleanKey(JNIEnv * jenv,jobject thiz,jstring JavaKey,jboolean JavaValue)
```

Границы Ctags · строки 65–70

```
67 Объявляет — FString Key;
68 Записывает в Key значение FJavaHelper::FStringFromParam(jenv, JavaKey)
69 Вызывает SetCrashContextOnGameThread(Key, JavaValue ? TEXT("true") : TEXT("false"))
```

<a id="sym-1187429"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetIntegerKey

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 72 · function

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetIntegerKey(JNIEnv * jenv,jobject thiz,jstring JavaKey,jint JavaValue)
```

Границы Ctags · строки 72–77

```
74 Объявляет — FString Key;
75 Записывает в Key значение FJavaHelper::FStringFromParam(jenv, JavaKey)
76 Вызывает SetCrashContextOnGameThread(Key, *TTypeToString<int32>::ToString(JavaValue))
```

<a id="sym-1187430"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetFloatKey

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 79 · function

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetFloatKey(JNIEnv * jenv,jobject thiz,jstring JavaKey,jfloat JavaValue)
```

Границы Ctags · строки 79–84

```
81 Объявляет — FString Key;
82 Записывает в Key значение FJavaHelper::FStringFromParam(jenv, JavaKey)
83 Вызывает SetCrashContextOnGameThread(Key, *TTypeToString<float>::ToString(JavaValue))
```

<a id="sym-1187431"></a>

## UE::Jni::FGameActivity::nativeCrashContextSetDoubleKey

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 86 · function

```
void JNICALL UE::Jni::FGameActivity::nativeCrashContextSetDoubleKey(JNIEnv * jenv,jobject thiz,jstring JavaKey,jdouble JavaValue)
```

Границы Ctags · строки 86–91

```
88 Объявляет — FString Key;
89 Записывает в Key значение FJavaHelper::FStringFromParam(jenv, JavaKey)
90 Вызывает SetCrashContextOnGameThread(Key, *TTypeToString<double>::ToString(JavaValue))
```

<a id="sym-1187432"></a>

## FGenericCrashContext::CleanupPlatformSpecificFiles

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 95 · function

```
void FGenericCrashContext::CleanupPlatformSpecificFiles()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1187433"></a>

## FAndroidCrashInfo::FAndroidCrashInfo

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 101 · function

```
FAndroidCrashInfo::FAndroidCrashInfo()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1187434"></a>

## FAndroidCrashInfo::Init

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 105 · function

```
void FAndroidCrashInfo::Init()
```

AST · строки 105–125

```
107 Если (!bInitialized)
109   Объявляет — FGuid RunGUID = FGuid::NewGuid();
110   Вызывает FCStringAnsi::Strcpy(AppName, TCHAR_TO_UTF8(FApp::GetProjectName()))
111   Объявляет — FString LogPath = FGenericPlatformOutputDevices::GetAbsoluteLogFilename();
112   Записывает в LogPath значение AndroidRelativeToAbsolutePath(false, LogPath)
113   Вызывает FCStringAnsi::Strcpy(AppLogPath, TCHAR_TO_UTF8(*LogPath))
116   Объявляет — FString ReportPath = FPaths::GameAgnosticSavedDir() / TEXT("Crashes");
117   Записывает в ReportPath значение AndroidRelativeToAbsolutePath(true, ReportPath)
118   Вызывает IFileManager::Get().MakeDirectory(*ReportPath, true)
119   Вызывает FCStringAnsi::Strcpy(AndroidCrashReportPath, TCHAR_TO_UTF8(*ReportPath))
121   Вызывает FCStringAnsi::Strcpy(ProjectNameUTF8, TCHAR_TO_UTF8(FApp::GetProjectName()))
122   Вызывает FAndroidCrashContext::GenerateReportDirectoryName(TargetDirectory)
123   Записывает в bInitialized значение true
```

<a id="sym-1187435"></a>

## FAndroidCrashContext::GetGlobalCrashDirectoryPath

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 137 · function

```
const FString FAndroidCrashContext::GetGlobalCrashDirectoryPath()
```

Возвращает результат FString с аргументами GAndroidCrashInfo.TargetDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FString(GAndroidCrashInfo.TargetDirectory)
```

<a id="sym-1187436"></a>

## FAndroidCrashContext::GetGlobalCrashDirectoryPath

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 142 · function

```
void FAndroidCrashContext::GetGlobalCrashDirectoryPath(char (& DirectoryNameOUT)[CrashReportMaxPathSize])
```

Передаёт управление FCStringAnsi::Strncpy с аргументами DirectoryNameOUT, GAndroidCrashInfo.TargetDirectory, CrashReportMaxPathSize. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает FCStringAnsi::Strncpy(DirectoryNameOUT, GAndroidCrashInfo.TargetDirectory, CrashReportMaxPathSize)
```

<a id="sym-1187437"></a>

## FAndroidCrashContext::ItoANSI

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 147 · function

```
const ANSICHAR * FAndroidCrashContext::ItoANSI(uint64 Val,uint64 Base,uint32 Len)
```

AST · строки 147–174

```
149 Объявляет — static ANSICHAR InternalBuffer[64] = { 0 };
151 Объявляет — uint64 i = 62;
152 Объявляет — int32 pad = Len;
153 Записывает в Base значение FMath::Clamp<uint64>(Base, 2, 16)
154 Если (Val)
156   Цикл — for (; Val && i; --i, Val /= Base, --pad)
158     Записывает в InternalBuffer[i] значение "0123456789abcdef"[Val % Base]
161 Иначе
163   Записывает в InternalBuffer[i--] значение '0'
164   Операция — --pad
167 Цикл с условием — while (pad > 0)
169   Записывает в InternalBuffer[i--] значение '0'
170   Операция — --pad
173 Возвращает &InternalBuffer[i + 1]
```

<a id="sym-1187438"></a>

## FAndroidCrashContext::GenerateReportDirectoryName

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 177 · function

```
void FAndroidCrashContext::GenerateReportDirectoryName(char (& DirectoryNameOUT)[CrashReportMaxPathSize])
```

AST · строки 177–190

```
179 Объявляет — FGuid ReportGUID = FGuid::NewGuid();
180 Вызывает FCStringAnsi::Strncpy(DirectoryNameOUT, GAndroidCrashInfo.AndroidCrashReportPath, CrashReportMaxPathSize)
181 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, "/CrashReport-UE-")
182 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, GAndroidCrashInfo.ProjectNameUTF8)
183 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, "-pid-")
184 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, ItoANSI((uint32)getpid(), 10))
185 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, "-")
186 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, ItoANSI(ReportGUID.A, 16, 8))
187 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, ItoANSI(ReportGUID.B, 16, 8))
188 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, ItoANSI(ReportGUID.C, 16, 8))
189 Вызывает FCStringAnsi::StrncatTruncateDest(DirectoryNameOUT, CrashReportMaxPathSize, ItoANSI(ReportGUID.D, 16, 8))
```

<a id="sym-1187439"></a>

## CrashReportFileCopy

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 192 · function

```
void CrashReportFileCopy(const char * DestPath,const char * SourcePath)
```

AST · строки 192–206

```
194 Объявляет — int SourceHandle = open(SourcePath, O_RDONLY);
195 Объявляет — int DestHandle = open(DestPath, O_CREAT | O_WRONLY, S_IRUSR | S_IWUSR);
197 Объявляет — char Data[PATH_MAX] = {};
198 Объявляет — int Bytes = 0;
199 Цикл с условием — while ((Bytes = read(SourceHandle, Data, PATH_MAX)) > 0)
201   Вызывает write(DestHandle, Data, Bytes)
204 Вызывает close(DestHandle)
205 Вызывает close(SourceHandle)
```

<a id="sym-1187440"></a>

## FAndroidCrashContext::StoreCrashInfo

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 208 · function

```
void FAndroidCrashContext::StoreCrashInfo(bool bWriteLog) const
```

AST · строки 208–225

```
210 Объявляет — char FilePath[CrashReportMaxPathSize] = { 0 };
211 Вызывает FCStringAnsi::Strncpy(FilePath, ReportDirectory, CrashReportMaxPathSize)
212 Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, CrashReportMaxPathSize, "/")
213 Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, CrashReportMaxPathSize, FGenericCrashContext::CrashContextRuntimeXMLNameA)
214 Вызывает SerializeAsXML(*FString(FilePath))
216 Если (bWriteLog)
219   Вызывает FCStringAnsi::Strncpy(FilePath, ReportDirectory, CrashReportMaxPathSize)
220   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, CrashReportMaxPathSize, "/")
221   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, CrashReportMaxPathSize, FCStringAnsi::Strlen(GAndroidCrashInfo.AppName) ? GAndroidCrashInfo.AppName : "UE4")
222   Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, CrashReportMaxPathSize, ".log")
223   Вызывает CrashReportFileCopy(FilePath, GAndroidCrashInfo.AppLogPath)
```

<a id="sym-1187441"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 230 · function

```
void FAndroidCrashContext::DumpAllThreadCallstacks(FAsyncThreadBackTrace * BackTrace,int NumThreads) const
```

AST · строки 230–371

```
232 Если (NumThreads == 0)
234   Завершает вызов без значения
237 Объявляет — char FilePath[FAndroidCrashContext::CrashReportMaxPathSize] = { 0 };
238 Вызывает FCStringAnsi::Strncpy(FilePath, ReportDirectory, FAndroidCrashContext::CrashReportMaxPathSize)
239 Вызывает FCStringAnsi::StrncatTruncateDest(FilePath, FAndroidCrashContext::CrashReportMaxPathSize, "/AllThreads.txt")
240 Объявляет — TArray<FCrashStackFrame> CrashStackFrames;
241 Вызывает CrashStackFrames.Empty(32)
242 Объявляет — int DestHandle = open(FilePath, O_CREAT | O_WRONLY, S_IRUSR | S_IWUSR);
243 Если (DestHandle >= 0)
245   Объявляет — int32 CurrentThreadID = FPlatformTLS::GetCurrentThreadId();
246   Объявляет — auto Write = [](int FileHandle, const ANSICHAR* Buffer) { write(FileHandle, Buffer, FCStringAnsi::Strlen(Buffer)); };
250   Объявляет — auto Writeln = [](int FileHandle, const ANSICHAR* Buffer) { write(FileHandle, Buffer, FCStringAnsi::Strlen(Buffer)); write(FileHandle, "\n", 1); };
256   Объявляет — auto CaptureCallstack = [CurrentThreadID](FAsyncThreadBackTrace* BackTrace) { if (CurrentThreadID == BackTrace->ThreadID) { BackTrace->Depth = FPlatformStackWalk::CaptureStackBackTrace(BackTrace->BackTrace, BackTrace->StackTraceMaxDepth); BackTrace->Flag.store(1, std::memory_order_release); } else { FPlatformStackWalk::CaptureThreadStackBackTraceAsync(BackTrace); } };
269   Объявляет — auto WriteThreadEntry = [Writeln, Write, this, DestHandle, &CrashStackFrames](FAsyncThreadBackTrace* BackTrace) { if (BackTrace->Depth) { ANSICHAR Line[256]; Writeln(DestHandle, "<Thread>"); Write(DestHandle, "<CallStack>"); // Write stack GetPortableCallStack(BackTrace->BackTrace, BackTrace->Depth, CrashStackFrames); for (const FCrashStackFrame& CrashStackFrame : CrashStackFrames) { FCStringAnsi::Strncpy(Line, TCHAR_TO_UTF8(*CrashStackFrame.ModuleName), UE_ARRAY_COUNT(Line)); FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), " 0x"); FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), ItoANSI(CrashStackFrame.BaseAddress, (uint64)16, 16)); FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), " + "); FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), ItoANSI(CrashStackFrame.Offset, (uint64)16, 16)); Writeln(DestHandle, Line); } Writeln(DestHandle, "</CallStack>"); Writeln(DestHandle, "<IsCrashed>false</IsCrashed>"); Writeln(DestHandle, "<Registers/>"); // write Thread Id FCStringAnsi::Strncpy(Line, ItoANSI((uint64)BackTrace->ThreadID, (uint64)10), UE_ARRAY_COUNT(Line)); Write(DestHandle, "<ThreadID>"); Write(DestHandle, Line); Writeln(DestHandle, "</ThreadID>"); // write Thread Name Write(DestHandle, "<ThreadName>"); FMemory::Memcpy(Line, BackTrace->ThreadName, FAsyncThreadBackTrace::MaxThreadName); Line[FAsyncThreadBackTrace::MaxThreadName] = 0; Write(DestHandle, Line); Writeln(DestHandle, "</ThreadName>"); Writeln(DestHandle, "</Thread>"); } };
307   Вызывает Writeln(DestHandle, "<Threads>")
309   Объявляет — uint32 CaptureCallstacks = 0;
310   Объявляет — uint32 CallstacksRecorded = 0;
311   Цикл — for (int i = 0; i < NumThreads; ++i)
313     Вызывает BackTrace[i].Flag.store(0, std::memory_order_relaxed)
314     Записывает в BackTrace[i].Depth значение 0
319   Если (CrashingThreadId != GGameThreadId)
321     Записывает в BackTrace[0].ThreadID значение GGameThreadId
322     Вызывает FCStringAnsi::Strcpy(BackTrace[0].ThreadName, "GameThread")
323     Вызывает CaptureCallstack(&BackTrace[0])
324     Операция — ++CaptureCallstacks
327   Вызывает FThreadManager::Get().ForEachThread([CaptureCallstack, BackTrace, &CaptureCallstacks, &NumThreads, &CrashingThreadId = CrashingThreadId](uint32 ThreadID, FRunnableThread* Runnable) { if ((CaptureCallstacks < NumThreads) && (CrashingThreadId != ThreadID)) { FAsyncThreadBackTrace* Trace = &BackTrace[CaptureCallstacks]; Trace->ThreadID = ThreadID; const FString& ThreadName = Runnable->GetThreadName(); FMemory::Memcpy(Trace->ThreadName, TCHAR_TO_UTF8(*ThreadName), FMath::Min(ThreadName.Len() + 1, FAsyncThreadBackTrace::MaxThreadName)); CaptureCallstack(Trace); ++CaptureCallstacks; } })
341   Объявляет — const float PollTime = 0.001f;
342   Объявляет — extern float GThreadCallStackMaxWait;
344   Цикл — for (float CurrentTime = 0; CurrentTime <= GThreadCallStackMaxWait; CurrentTime += PollTime)
346     Записывает в CallstacksRecorded значение 0
347     Цикл — for (int i = 0; i < CaptureCallstacks; ++i)
349       Обновляет CallstacksRecorded операцией += с BackTrace[i].Flag.load(std::memory_order_acquire)
351     Если (CallstacksRecorded == CaptureCallstacks)
353       Выходит из ближайшего цикла или switch — break;
355     Вызывает FPlatformProcess::SleepNoStats(PollTime)
358   Цикл — for (int i = 0; i < CaptureCallstacks; ++i)
360     Вызывает WriteThreadEntry(&BackTrace[i])
363   Вызывает Writeln(DestHandle, "</Threads>")
364   Вызывает close(DestHandle)
366   Если (CallstacksRecorded == 0)
368     Вызывает unlink(FilePath)
```

<a id="sym-1187442"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570202

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 247 · function

```
FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570202(int FileHandle, const ANSICHAR* Buffer)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — []
248 Вызывает write(FileHandle, Buffer, FCStringAnsi::Strlen(Buffer))
```

<a id="sym-1187443"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570302

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 251 · function

```
FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570302(int FileHandle, const ANSICHAR* Buffer)
```

Лямбда AST · строки 251–254

```
250 Захват лямбды — []
252 Вызывает write(FileHandle, Buffer, FCStringAnsi::Strlen(Buffer))
253 Вызывает write(FileHandle, "\n", 1)
```

<a id="sym-1187444"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570402

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 257 · function

```
FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570402(FAsyncThreadBackTrace* BackTrace)
```

Лямбда AST · строки 257–267

```
256 Захват лямбды — [CurrentThreadID]
258 Если (CurrentThreadID == BackTrace->ThreadID)
260   Записывает в BackTrace->Depth значение FPlatformStackWalk::CaptureStackBackTrace(BackTrace->BackTrace, BackTrace->StackTraceMaxDepth)
261   Вызывает BackTrace->Flag.store(1, std::memory_order_release)
263 Иначе
265   Вызывает FPlatformStackWalk::CaptureThreadStackBackTraceAsync(BackTrace)
```

<a id="sym-1187445"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570502

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 270 · function

```
FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570502(FAsyncThreadBackTrace* BackTrace)
```

Лямбда AST · строки 270–305

```
269 Захват лямбды — [Writeln, Write, this, DestHandle, &CrashStackFrames]
271 Если (BackTrace->Depth)
273   Объявляет — ANSICHAR Line[256];
274   Вызывает Writeln(DestHandle, "<Thread>")
275   Вызывает Write(DestHandle, "<CallStack>")
277   Вызывает GetPortableCallStack(BackTrace->BackTrace, BackTrace->Depth, CrashStackFrames)
278   Перебор — for (const FCrashStackFrame& CrashStackFrame : CrashStackFrames)
280     Вызывает FCStringAnsi::Strncpy(Line, TCHAR_TO_UTF8(*CrashStackFrame.ModuleName), UE_ARRAY_COUNT(Line))
281     Вызывает FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), " 0x")
282     Вызывает FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), ItoANSI(CrashStackFrame.BaseAddress, (uint64)16, 16))
283     Вызывает FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), " + ")
284     Вызывает FCStringAnsi::StrncatTruncateDest(Line, UE_ARRAY_COUNT(Line), ItoANSI(CrashStackFrame.Offset, (uint64)16, 16))
285     Вызывает Writeln(DestHandle, Line)
287   Вызывает Writeln(DestHandle, "</CallStack>")
288   Вызывает Writeln(DestHandle, "<IsCrashed>false</IsCrashed>")
289   Вызывает Writeln(DestHandle, "<Registers/>")
291   Вызывает FCStringAnsi::Strncpy(Line, ItoANSI((uint64)BackTrace->ThreadID, (uint64)10), UE_ARRAY_COUNT(Line))
292   Вызывает Write(DestHandle, "<ThreadID>")
293   Вызывает Write(DestHandle, Line)
294   Вызывает Writeln(DestHandle, "</ThreadID>")
297   Вызывает Write(DestHandle, "<ThreadName>")
298   Вызывает FMemory::Memcpy(Line, BackTrace->ThreadName, FAsyncThreadBackTrace::MaxThreadName)
299   Записывает в Line[FAsyncThreadBackTrace::MaxThreadName] значение 0
300   Вызывает Write(DestHandle, Line)
301   Вызывает Writeln(DestHandle, "</ThreadName>")
303   Вызывает Writeln(DestHandle, "</Thread>")
```

<a id="sym-1187446"></a>

## FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570602

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 328 · function

```
FAndroidCrashContext::DumpAllThreadCallstacks::__anond56cde570602(uint32 ThreadID, FRunnableThread* Runnable)
```

Лямбда AST · строки 328–339

```
327 Захват лямбды — [CaptureCallstack, BackTrace, &CaptureCallstacks, &NumThreads, &CrashingThreadId = CrashingThreadId]
329 Если ((CaptureCallstacks < NumThreads) && (CrashingThreadId != ThreadID))
331   Объявляет — FAsyncThreadBackTrace* Trace = &BackTrace[CaptureCallstacks];
332   Записывает в Trace->ThreadID значение ThreadID
333   Объявляет — const FString& ThreadName = Runnable->GetThreadName();
334   Вызывает FMemory::Memcpy(Trace->ThreadName, TCHAR_TO_UTF8(*ThreadName), FMath::Min(ThreadName.Len() + 1, FAsyncThreadBackTrace::MaxThreadName))
336   Вызывает CaptureCallstack(Trace)
337   Операция — ++CaptureCallstacks
```

<a id="sym-1187447"></a>

## FAndroidCrashContext::Initialize

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 373 · function

```
void FAndroidCrashContext::Initialize()
```

Передаёт управление GAndroidCrashInfo.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает GAndroidCrashInfo.Init()
```

<a id="sym-1187448"></a>

## FAndroidCrashContext::FAndroidCrashContext

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 378 · function

```
FAndroidCrashContext::FAndroidCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 378–395

```
379 Инициализирует — : FGenericCrashContext(InType, InErrorMessage) , Signal(0) , Info(NULL) , Context(NULL)
384 Выбор ветви — switch(GetType())
386   Ветка ECrashContextType::AbnormalShutdown
387   Ветка ECrashContextType::Ensure
389     Вызывает GenerateReportDirectoryName(ReportDirectory)
390     Выходит из ближайшего цикла или switch — break;
391   Ветка default
392     Вызывает GetGlobalCrashDirectoryPath(ReportDirectory)
393     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1187449"></a>

## FAndroidCrashContext::SetOverrideCallstack

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 398 · function

```
void FAndroidCrashContext::SetOverrideCallstack(const FString & OverrideCallstackIN)
```

AST · строки 398–410

```
400 Вызывает OverrideCallstack.Reset()
401 Объявляет — TArray<FString> OutArray;
402 Вызывает OverrideCallstackIN.ParseIntoArrayLines(OutArray)
404 Перебор — for (const FString& Line : OutArray)
406   Вызывает AppendEscapedXMLString(OverrideCallstack, *Line)
407   Обновляет OverrideCallstack операцией += с TEXT("&#xA;")
408   Обновляет OverrideCallstack операцией += с LINE_TERMINATOR
```

<a id="sym-1187450"></a>

## FAndroidCrashContext::GetCallstackProperty

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 412 · function

```
const TCHAR * FAndroidCrashContext::GetCallstackProperty() const
```

AST · строки 412–415

```
414 Возвращает *OverrideCallstack
```

<a id="sym-1187451"></a>

## FAndroidCrashContext::CaptureCrashInfo

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 417 · function

```
void FAndroidCrashContext::CaptureCrashInfo()
```

Передаёт управление CapturePortableCallStack с аргументами nullptr, Context. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает CapturePortableCallStack(nullptr, Context)
```

<a id="sym-1187452"></a>

## GetAndroidLibraryBaseAddress

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 422 · function

```
int64 GetAndroidLibraryBaseAddress()
```

AST · строки 422–470

```
424 Объявляет — int64 BaseAddress = 0;
426 Объявляет — const char *LibraryName = "libUnreal.so";
427 Объявляет — int32 LibraryLength = strlen(LibraryName);
430 Объявляет — FILE *file = fopen("/proc/self/maps", "r");
431 Если (file == NULL)
433   Возвращает BaseAddress
436 Объявляет — char LineBuffer[256];
437 Записывает в LineBuffer[255] значение 0
438 Цикл с условием — while (fgets(LineBuffer, 255, file) != NULL)
440   Объявляет — int32 BufferLength = strlen(LineBuffer);
441   Если (BufferLength > 0 && LineBuffer[BufferLength - 1] == '\n')
443     Операция — BufferLength--
444     Записывает в LineBuffer[BufferLength] значение 0
448   Если (BufferLength < LibraryLength || memcmp(LineBuffer + BufferLength - LibraryLength, LibraryName, LibraryLength))
450     Переходит к следующей итерации — continue;
454   Объявляет — int64 StartAddress, EndAddress, Offset;
455   Объявляет — char flags[4];
456   Если (sscanf(LineBuffer, "%llx-%llx %c%c%c%c %llx", &StartAddress, &EndAddress, &flags[0], &flags[1], &flags[2], &flags[3], &Offset) != 7)
458     Переходит к следующей итерации — continue;
462   Если (flags[0] == 'r' && flags[1] == '-' && flags[2] == 'x')
464     Записывает в BaseAddress значение StartAddress - Offset
465     Выходит из ближайшего цикла или switch — break;
468 Вызывает fclose(file)
469 Возвращает BaseAddress
```

<a id="sym-1187453"></a>

## FAndroidCrashContext::AddAndroidCrashProperty

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 472 · function

```
void FAndroidCrashContext::AddAndroidCrashProperty(const FString & Key,const FString & Value)
```

Передаёт управление AdditionalProperties.Add с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает AdditionalProperties.Add(Key, Value)
```

<a id="sym-1187454"></a>

## FAndroidCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 477 · function

```
void FAndroidCrashContext::AddPlatformSpecificProperties() const
```

AST · строки 477–483

```
479 Цикл — for (TMap<FString, FString>::TConstIterator Iter(AdditionalProperties); Iter; ++Iter)
481   Вызывает AddCrashProperty(*Iter.Key(), *Iter.Value())
```

<a id="sym-1187455"></a>

## FAndroidCrashContext::ShouldIncludeInPortableCallStackHash

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 485 · function

```
bool FAndroidCrashContext::ShouldIncludeInPortableCallStackHash(const FCrashStackFrame & Frame) const
```

AST · строки 485–489

```
488 Возвращает Frame.ModuleName == TEXT("libUnreal")
```

<a id="sym-1187456"></a>

## FAndroidCrashContext::GetPortableCallStack

Source/Runtime/Core/Private/Android/AndroidPlatformCrashContext.cpp, строка 491 · function

```
void FAndroidCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

AST · строки 491–523

```
494 Вызывает OutCallStack.Reset(NumStackFrames)
495 Цикл — for (int32 Idx = 0; Idx < NumStackFrames; Idx++)
497   Объявляет — const uint64 StackFrame = StackFrames[Idx];
500   Объявляет — const FStackWalkModuleInfo* FoundModule = nullptr;
502   Объявляет — Dl_info DylibInfo;
503   Объявляет — int32 Result = dladdr((const void*)StackFrame, &DylibInfo);
504   Если (Result != 0)
506     Объявляет — ANSICHAR* DylibPath = (ANSICHAR*)DylibInfo.dli_fname;
507     Объявляет — ANSICHAR* DylibName = FCStringAnsi::Strrchr(DylibPath, '/');
508     Если (DylibName)
510       Обновляет DylibName операцией += с 1
512     Иначе
514       Записывает в DylibName значение DylibPath
516     Вызывает OutCallStack.Add(FCrashStackFrame(FPaths::GetBaseFilename(DylibName), (uint64)DylibInfo.dli_fbase, StackFrame - (uint64)DylibInfo.dli_fbase))
518   Иначе
520     Вызывает OutCallStack.Add(FCrashStackFrame(TEXT("Unknown"), 0, StackFrame))
```

<a id="sym-1187457"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1187458"></a>

## android_fdsan_exchange_owner_tag

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 75 · prototype

```
void android_fdsan_exchange_owner_tag(int fd,uint64_t expected_tag,uint64_t new_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187459"></a>

## android_fdsan_close_with_tag

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 76 · prototype

```
int android_fdsan_close_with_tag(int fd,uint64_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187460"></a>

## UE::Android::Private::FdSanConfig::FdSanConfig

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 84 · function

```
UE::Android::Private::FdSanConfig::FdSanConfig()
```

AST · строки 84–87

```
86 Записывает в bIsEnabled значение !FPlatformMisc::GetConfigRulesVariableAsUtf8("UseFdSan").Equals("false", ESearchCase::IgnoreCase)
```

<a id="sym-1187461"></a>

## UE::Android::Private::ShouldUseFdSan

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 92 · function

```
bool UE::Android::Private::ShouldUseFdSan()
```

AST · строки 92–96

```
94 Объявляет — static FdSanConfig Config;
95 Возвращает Config.bIsEnabled
```

<a id="sym-1187462"></a>

## __anon7bf089e10111::AndroidStatToUEFileData

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 101 · function

```
FFileStatData __anon7bf089e10111::AndroidStatToUEFileData(struct stat & FileInfo)
```

AST · строки 101–119

```
103 Объявляет — const bool bIsDirectory = S_ISDIR(FileInfo.st_mode);
105 Объявляет — int64 FileSize = -1;
106 Если (!bIsDirectory)
108   Записывает в FileSize значение FileInfo.st_size
111 Возвращает FFileStatData( AndroidEpoch + FTimespan::FromSeconds((double)FileInfo.st_ctime), AndroidEpoch + FTimespan::FromSeconds((double)FileInfo.st_atime), AndroidEpoch + FTimespan::FromSeconds((double)FileInfo.st_mtime), FileSize, bIsDirectory, !(FileInfo.st_mode & S_IWUSR) )
```

<a id="sym-1187463"></a>

## __anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 124 · prototype

```
__anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1187464"></a>

## __anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 126 · function

```
__anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd(int32 InFd)
```

Передаёт управление Reset с аргументами InFd. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Reset(InFd)
```

<a id="sym-1187465"></a>

## __anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 131 · prototype

```
__anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd(const FAndroidUniqueFd &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1187466"></a>

## __anon7bf089e10111::FAndroidUniqueFd::operator =

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 132 · prototype

```
FAndroidUniqueFd & __anon7bf089e10111::FAndroidUniqueFd::operator =(const FAndroidUniqueFd &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187467"></a>

## __anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 134 · function

```
__anon7bf089e10111::FAndroidUniqueFd::FAndroidUniqueFd(FAndroidUniqueFd && Other)
```

AST · строки 134–137

```
136 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1187468"></a>

## __anon7bf089e10111::FAndroidUniqueFd::operator =

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 139 · function

```
FAndroidUniqueFd & __anon7bf089e10111::FAndroidUniqueFd::operator =(FAndroidUniqueFd && Other)
```

Границы Ctags · строки 139–157

```
141 Если (this == &Other)
143   Возвращает *this
146 Вызывает Reset()
148 Если (Other.Fd != -1)
150   Записывает в Fd значение Other.Fd
151   Записывает в Other.Fd значение -1
153   Вызывает ExchangeTag(Fd, Other.GetTag(), GetTag())
156 Возвращает *this
```

<a id="sym-1187469"></a>

## __anon7bf089e10111::FAndroidUniqueFd::~FAndroidUniqueFd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 159 · function

```
__anon7bf089e10111::FAndroidUniqueFd::~FAndroidUniqueFd()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Reset()
```

<a id="sym-1187470"></a>

## __anon7bf089e10111::FAndroidUniqueFd::Get

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 164 · function

```
int32 __anon7bf089e10111::FAndroidUniqueFd::Get() const
```

AST · строки 164–167

```
166 Возвращает Fd
```

<a id="sym-1187471"></a>

## __anon7bf089e10111::FAndroidUniqueFd::IsValid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 169 · function

```
bool __anon7bf089e10111::FAndroidUniqueFd::IsValid() const
```

Результат определяет оператор != для левого операнда Fd и правого операнда -1.

AST · строки 169–172

```
171 Возвращает Fd != -1
```

<a id="sym-1187472"></a>

## __anon7bf089e10111::FAndroidUniqueFd::Reset

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 177 · function

```
void __anon7bf089e10111::FAndroidUniqueFd::Reset(int32 NewFd=-1)
```

AST · строки 177–192

```
179 Объявляет — uint64 Tag = GetTag();
181 Если (Fd != -1)
183   Вызывает Close(Fd, Tag)
184   Записывает в Fd значение -1
187 Если (NewFd != -1)
189   Записывает в Fd значение NewFd
190   Вызывает ExchangeTag(Fd, 0, Tag)
```

<a id="sym-1187473"></a>

## __anon7bf089e10111::FAndroidUniqueFd::GetTag

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 194 · function

```
uint64 __anon7bf089e10111::FAndroidUniqueFd::GetTag() const
```

AST · строки 194–198

```
196 Операция — static_assert(sizeof(uint64) == sizeof(void*));
197 Возвращает reinterpret_cast<uint64>(this)
```

<a id="sym-1187474"></a>

## __anon7bf089e10111::FAndroidUniqueFd::Close

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 200 · function

```
int __anon7bf089e10111::FAndroidUniqueFd::Close(int32 Fd,uint64 Tag)
```

AST · строки 200–207

```
202 Если (android_fdsan_close_with_tag && UE::Android::Private::ShouldUseFdSan())
204   Возвращает android_fdsan_close_with_tag(Fd, Tag)
206 Возвращает close(Fd)
```

<a id="sym-1187475"></a>

## __anon7bf089e10111::FAndroidUniqueFd::ExchangeTag

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 209 · function

```
void __anon7bf089e10111::FAndroidUniqueFd::ExchangeTag(int32 Fd,uint64 OldTag,uint64 NewTag)
```

AST · строки 209–215

```
211 Если (android_fdsan_exchange_owner_tag && UE::Android::Private::ShouldUseFdSan())
213   Вызывает android_fdsan_exchange_owner_tag(Fd, OldTag, NewTag)
```

<a id="sym-1187476"></a>

## AndroidJNI_GetJavaAssetManager

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 263 · prototype

```
jobject AndroidJNI_GetJavaAssetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187477"></a>

## AndroidThunkCpp_GetAssetManager

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 264 · prototype

```
AAssetManager * AndroidThunkCpp_GetAssetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187478"></a>

## UE::Jni::FGameActivity::nativeSetObbInfo

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 268 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetObbInfo(JNIEnv * jenv,jobject thiz,jstring ProjectName,jstring PackageName,jint Version,jint PatchVersion,jstring AppType)
```

Границы Ctags · строки 268–276

```
270 Записывает в GAndroidProjectName значение FJavaHelper::FStringFromParam(jenv, ProjectName)
271 Записывает в GPackageName значение FJavaHelper::FStringFromParam(jenv, PackageName)
272 Записывает в GAndroidAppType значение FJavaHelper::FStringFromParam(jenv, AppType)
274 Записывает в GAndroidPackageVersion значение Version
275 Записывает в GAndroidPackagePatchVersion значение PatchVersion
```

<a id="sym-1187479"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeGetObbComment

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 280 · function

```
jstring JNICALL UE::Jni::Asis::FAsisGameActivity::nativeGetObbComment(JNIEnv * jenv,jclass clazz)
```

Границы Ctags · строки 280–283

```
282 Возвращает jenv->NewStringUTF(TCHAR_TO_UTF8(*GLastOBBComment))
```

<a id="sym-1187480"></a>

## GetFileBasePath

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 288 · function

```
const FString & GetFileBasePath()
```

Границы Ctags · строки 288–292

```
290 Объявляет — static FString BasePath = GFilePathBase + FString(FILEBASE_DIRECTORY) + FApp::GetProjectName() + FString("/");
291 Возвращает BasePath
```

<a id="sym-1187481"></a>

## AndroidRelativeToAbsolutePath

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 295 · function

```
FString AndroidRelativeToAbsolutePath(bool bUseInternalBasePath,FString RelPath)
```

AST · строки 295–307

```
297 Если (RelPath.StartsWith(TEXT("../"), ESearchCase::CaseSensitive))
300   Тело цикла — do
301     Вызывает RelPath.RightChopInline(3, EAllowShrinking::No)
300   Условие продолжения — (RelPath.StartsWith(TEXT("../"), ESearchCase::CaseSensitive))
304   Возвращает (bUseInternalBasePath ? GInternalFilePath : GetFileBasePath()) / RelPath
306 Возвращает RelPath
```

<a id="sym-1187482"></a>

## OpenExistingAssetManagerDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 317 · function

```
AAssetDir * OpenExistingAssetManagerDirectory(AAssetManager * AssetManager,const char * AssetPath)
```

AST · строки 317–333

```
319 Объявляет — AAssetDir* Directory = AAssetManager_openDir(AssetManager, AssetPath);
320 Если (UNLIKELY(nullptr == Directory))
322   Возвращает nullptr
325 Объявляет — const char* const AnyFileName = AAssetDir_getNextFileName(Directory);
326 Если (nullptr == AnyFileName)
328   Вызывает AAssetDir_close(Directory)
329   Записывает в Directory значение nullptr
332 Возвращает Directory
```

<a id="sym-1187483"></a>

## FFileHandleAndroid::LogInfo

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 343 · function

```
void FFileHandleAndroid::LogInfo()
```

AST · строки 343–350

```
345 Ветка препроцессора — #if LOG_ANDROID_FILE
346   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("FFileHandleAndroid => Asset = %p, Handle = %d, Bounds = [%d,%d)"), File->Asset, File->Handle.Get(), int32(Start), int32(Start+Length))
```

<a id="sym-1187484"></a>

## FFileHandleAndroid::FileReference::FileReference

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 360 · function

```
FFileHandleAndroid::FileReference::FileReference()
```

AST · строки 360–362

```
360 Инициализирует — : Asset(nullptr)
361 Пустое тело функции.
```

<a id="sym-1187485"></a>

## FFileHandleAndroid::FileReference::FileReference

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 364 · function

```
FFileHandleAndroid::FileReference::FileReference(const FString & path,AAsset * asset)
```

AST · строки 364–367

```
365 Инициализирует — : Path(path), Asset(asset)
366 Пустое тело функции.
```

<a id="sym-1187486"></a>

## FFileHandleAndroid::FileReference::FileReference

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 369 · function

```
FFileHandleAndroid::FileReference::FileReference(const FString & path,FAndroidUniqueFd handle)
```

AST · строки 369–372

```
370 Инициализирует — : Path(path), Asset(nullptr), Handle(MoveTemp(handle))
371 Пустое тело функции.
```

<a id="sym-1187487"></a>

## FFileHandleAndroid::FileReference::~FileReference

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 374 · function

```
FFileHandleAndroid::FileReference::~FileReference()
```

AST · строки 374–380

```
376 Если (nullptr != Asset)
378   Вызывает AAsset_close(Asset)
```

<a id="sym-1187488"></a>

## FFileHandleAndroid::CheckValid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 388 · function

```
void FFileHandleAndroid::CheckValid() const
```

AST · строки 388–391

```
390 Вызывает check(File.IsValid() && File->Handle.IsValid())
```

<a id="sym-1187489"></a>

## FFileHandleAndroid::FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 394 · function

```
FFileHandleAndroid::FFileHandleAndroid()
```

AST · строки 394–398

```
395 Инициализирует — : File(MakeShareable(new FileReference())) , Start(0), Length(0), CurrentOffset(0)
397 Пустое тело функции.
```

<a id="sym-1187490"></a>

## FFileHandleAndroid::FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 401 · function

```
FFileHandleAndroid::FFileHandleAndroid(const FFileHandleAndroid & base,int64 start,int64 length)
```

AST · строки 401–409

```
403 Инициализирует — : File(base.File) , Start(base.Start + start), Length(length) , CurrentOffset(base.Start + start)
407 Вызывает CheckValid()
408 Вызывает LogInfo()
```

<a id="sym-1187491"></a>

## FFileHandleAndroid::FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 412 · function

```
FFileHandleAndroid::FFileHandleAndroid(const FString & path,FAndroidUniqueFd filehandle,int64 filestart,int64 filelength)
```

AST · строки 412–423

```
413 Инициализирует — : File(MakeShareable(new FileReference(path, MoveTemp(filehandle)))) , Start(filestart), Length(filelength), CurrentOffset(0)
416 Вызывает CheckValid()
417 Ветка препроцессора — #if UE_ANDROID_FILE_64
418   Вызывает lseek64(File->Handle.Get(), filestart, SEEK_SET)
419   Ветка препроцессора — #else
420     Вызывает lseek(File->Handle.Get(), filestart, SEEK_SET)
422 Вызывает LogInfo()
```

<a id="sym-1187492"></a>

## FFileHandleAndroid::FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 426 · function

```
FFileHandleAndroid::FFileHandleAndroid(const FString & path,FAndroidUniqueFd filehandle)
```

AST · строки 426–434

```
427 Инициализирует — : File(MakeShareable(new FileReference(path, MoveTemp(filehandle)))) , Start(0), Length(0), CurrentOffset(0)
430 Вызывает CheckValid()
431 Записывает в Length значение __lseek(File->Handle.Get(), 0, SEEK_END)
432 Вызывает __lseek(File->Handle.Get(), 0, SEEK_SET)
433 Вызывает LogInfo()
```

<a id="sym-1187493"></a>

## FFileHandleAndroid::FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 437 · function

```
FFileHandleAndroid::FFileHandleAndroid(const FString & path,AAsset * asset)
```

AST · строки 437–449

```
438 Инициализирует — : File(MakeShareable(new FileReference(path, asset))) , Start(0), Length(0), CurrentOffset(0)
441 Объявляет — off64_t OutStart = Start;
442 Объявляет — off64_t OutLength = Length;
443 Записывает в File->Handle значение FAndroidUniqueFd { AAsset_openFileDescriptor64(File->Asset, &OutStart, &OutLength) }
444 Записывает в Start значение OutStart
445 Записывает в Length значение OutLength
446 Записывает в CurrentOffset значение Start
447 Вызывает CheckValid()
448 Вызывает LogInfo()
```

<a id="sym-1187494"></a>

## FFileHandleAndroid::~FFileHandleAndroid

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 451 · function

```
FFileHandleAndroid::~FFileHandleAndroid()
```

AST · строки 451–453

```
452 Пустое тело функции.
```

<a id="sym-1187495"></a>

## FFileHandleAndroid::Tell

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 455 · function

```
int64 FFileHandleAndroid::Tell()
```

AST · строки 455–461

```
457 Вызывает CheckValid()
458 Объявляет — int64 pos = CurrentOffset;
459 Вызывает check(pos != -1)
460 Возвращает pos - Start
```

<a id="sym-1187496"></a>

## FFileHandleAndroid::Seek

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 463 · function

```
bool FFileHandleAndroid::Seek(int64 NewPosition)
```

AST · строки 463–471

```
465 Вызывает CheckValid()
467 Записывает в CurrentOffset значение NewPosition += Start
468 Вызывает check(NewPosition >= 0)
470 Возвращает true
```

<a id="sym-1187497"></a>

## FFileHandleAndroid::SeekFromEnd

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 473 · function

```
bool FFileHandleAndroid::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 473–480

```
475 Вызывает CheckValid()
476 Вызывает check(NewPositionRelativeToEnd <= 0)
478 Записывает в CurrentOffset значение Start + (Length - NewPositionRelativeToEnd)
479 Возвращает true
```

<a id="sym-1187498"></a>

## FFileHandleAndroid::Read

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 484 · function

```
bool FFileHandleAndroid::Read(uint8 * Destination,int64 BytesToRead)
```

AST с фрагментами · строки 484–544

```
486 Вызывает CheckValid()
487 Ветка препроцессора — #if LOG_ANDROID_FILE
488   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Read => Path = %s, BytesToRead = %d"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(BytesToRead))
493 Вызывает check(BytesToRead >= 0)
494 Вызывает check(Destination)
495 Объявляет — bool bAtEndOfFile = CurrentOffset >= Start + Length;
496 Если (bAtEndOfFile)
499   Возвращает false
502 Объявляет — int64 TotalBytesRead = 0;
503 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, CurrentOffset);
504 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, File->Handle.Get(), CurrentOffset, BytesToRead)
505 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
510 Тело цикла — do
512   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToRead);
514   Записывает в ThisSize значение __pread(File->Handle.Get(), Destination, ThisSize, CurrentOffset)
515   Ветка препроцессора — #if LOG_ANDROID_FILE
516     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Read => Path = %s, ThisSize = %d, destination = %X"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(ThisSize), Destination)
521   Если (ThisSize < 0)
523     Если (errno == EINTR)
526       Переходит к следующей итерации — continue;
528     Возвращает false
530   Иначе
530     Если (ThisSize == 0)
533       Записывает в bAtEndOfFile значение true
534       Выходит из ближайшего цикла или switch — break;
536   Обновляет TotalBytesRead операцией += с ThisSize
537   Обновляет CurrentOffset операцией += с ThisSize
538   Обновляет Destination операцией += с ThisSize
539   Обновляет BytesToRead операцией -= с ThisSize
540   Записывает в bAtEndOfFile значение CurrentOffset >= Start + Length
510 Условие продолжения — (BytesToRead > 0 && !bAtEndOfFile)
543 Возвращает BytesToRead == 0 || bAtEndOfFile
```

<a id="sym-1187499"></a>

## FFileHandleAndroid::ReadAt

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 546 · function

```
bool FFileHandleAndroid::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 546–550

```
548 Объявляет — int64 TrueOffset = Start + Offset;
549 Возвращает ReadInternal(Destination, BytesToRead, TrueOffset)
```

<a id="sym-1187500"></a>

## FFileHandleAndroid::Write

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 552 · function

```
bool FFileHandleAndroid::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 552–605

```
554 Вызывает CheckValid()
555 Если (nullptr != File->Asset)
558   Возвращает false
561 Объявляет — bool bSuccess = true;
562 Цикл с условием — while (BytesToWrite > 0)
564   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToWrite);
565   Вызывает check(Source)
566   Записывает в errno значение EINTR
567   Объявляет — int64 Result = __pwrite(File->Handle.Get(), Source, ThisSize, CurrentOffset);
568   Если (Result <= 0)
570     Если (errno == EINTR)
573       Переходит к следующей итерации — continue;
575     Ветка препроцессора — #if LOG_ANDROID_FILE
576       Объявляет — int32 SaveErrno = errno;
577       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Write => Path = %s, this size = %d, CurrentOffset = %d, Source = %p, Result = %d, errno = %d"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(ThisSize), CurrentOffset, Source, int32(Result), SaveErrno)
582     Записывает в bSuccess значение false
583     Выходит из ближайшего цикла или switch — break;
585   Ветка препроцессора — #if LOG_ANDROID_FILE
586     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Write => Path = %s, this size = %d, CurrentOffset = %d, Source = %p, Result = %d"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(ThisSize), CurrentOffset, Source, int32(Result))
591   Обновляет CurrentOffset операцией += с Result
592   Обновляет Source операцией += с Result
593   Обновляет BytesToWrite операцией -= с Result
597 Записывает в Length значение FMath::Max(Length, CurrentOffset)
598 Ветка препроцессора — #if LOG_ANDROID_FILE
599   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Write => Path = %s, final size %d"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), Length)
604 Возвращает bSuccess
```

<a id="sym-1187501"></a>

## FFileHandleAndroid::Flush

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 607 · function

```
bool FFileHandleAndroid::Flush(const bool bFullFlush=false)
```

AST · строки 607–619

```
609 Вызывает CheckValid()
610 Если (nullptr != File->Asset)
613   Возвращает false
616 Возвращает bFullFlush ? fsync(File->Handle.Get()) == 0 : fdatasync(File->Handle.Get()) == 0
```

<a id="sym-1187502"></a>

## FFileHandleAndroid::Truncate

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 621 · function

```
bool FFileHandleAndroid::Truncate(int64 NewSize)
```

AST · строки 621–639

```
623 Вызывает CheckValid()
624 Если (nullptr != File->Asset)
627   Возвращает false
630 Объявляет — int Result = 0;
631 Тело цикла — do
631   Записывает в Result значение __ftruncate(File->Handle.Get(), NewSize)
631 Условие продолжения — (Result < 0 && errno == EINTR)
632 Если (Result == 0)
634   Объявляет — const int CurrentPos = __lseek(File->Handle.Get(), 0, SEEK_CUR);
635   Записывает в Length значение __lseek(File->Handle.Get(), 0, SEEK_END)
636   Вызывает __lseek(File->Handle.Get(), CurrentPos, SEEK_SET)
638 Возвращает Result == 0
```

<a id="sym-1187503"></a>

## FFileHandleAndroid::Size

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 641 · function

```
int64 FFileHandleAndroid::Size()
```

AST · строки 641–644

```
643 Возвращает Length
```

<a id="sym-1187504"></a>

## FFileHandleAndroid::ReadInternal

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 647 · function

```
bool FFileHandleAndroid::ReadInternal(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST с фрагментами · строки 647–702

```
649 Вызывает CheckValid()
650 Ветка препроцессора — #if LOG_ANDROID_FILE
651   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Read => Path = %s, BytesToRead = %d"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(BytesToRead))
656 Если (BytesToRead < 0 || Offset - Start < 0 || (BytesToRead + Offset - Start) > Size())
658   Возвращает false
661 Если (BytesToRead == 0)
663   Возвращает true
666 Вызывает check(Destination)
668 Объявляет — int64 TotalBytesRead = 0;
669 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, Offset);
670 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, File->Handle.Get(), Offset, BytesToRead)
671 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
676 Цикл с условием — while (BytesToRead > 0)
678   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToRead);
680   Записывает в ThisSize значение __pread(File->Handle.Get(), Destination, ThisSize, Offset)
681   Ветка препроцессора — #if LOG_ANDROID_FILE
682     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("(%d/%d) FFileHandleAndroid:Read => Path = %s, ThisSize = %d, destination = %X"), FAndroidTLS::GetCurrentThreadId(), File->Handle.Get(), *(File->Path), int32(ThisSize), Destination)
687   Если (ThisSize < 0)
689     Возвращает false
691   Иначе
691     Если (ThisSize == 0)
693       Выходит из ближайшего цикла или switch — break;
695   Обновляет TotalBytesRead операцией += с ThisSize
696   Обновляет Offset операцией += с ThisSize
697   Обновляет Destination операцией += с ThisSize
698   Обновляет BytesToRead операцией -= с ThisSize
701 Возвращает BytesToRead == 0
```

<a id="sym-1187505"></a>

## FAndroidFileManifestReader::FAndroidFileManifestReader

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 715 · function

```
FAndroidFileManifestReader::FAndroidFileManifestReader(const FString & InManifestFileName)
```

AST · строки 715–717

```
715 Инициализирует — : ManifestFileName(InManifestFileName), bInitialized(false)
716 Пустое тело функции.
```

<a id="sym-1187506"></a>

## FAndroidFileManifestReader::GetFileTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 719 · function

```
bool FAndroidFileManifestReader::GetFileTimeStamp(const FString & FileName,FDateTime & DateTime)
```

AST · строки 719–742

```
721 Объявляет — FScopeLock Lock(&ManifestEntriesCS);
723 Если ( bInitialized == false )
725   Вызывает Read()
726   Записывает в bInitialized значение true
729 Объявляет — const FDateTime* Result = ManifestEntries.Find( FileName );
730 Если ( Result )
732   Записывает в DateTime значение *Result
733   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
734     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Found time stamp for '%s', %s"), *FileName, *DateTime.ToString())
736   Возвращает true
738 Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
739   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Didn't find time stamp for '%s'"), *FileName)
741 Возвращает false
```

<a id="sym-1187507"></a>

## FAndroidFileManifestReader::SetFileTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 745 · function

```
bool FAndroidFileManifestReader::SetFileTimeStamp(const FString & FileName,const FDateTime & DateTime)
```

AST · строки 745–768

```
747 Объявляет — FScopeLock Lock(&ManifestEntriesCS);
749 Если (bInitialized == false)
751   Вызывает Read()
752   Записывает в bInitialized значение true
755 Объявляет — FDateTime* Result = ManifestEntries.Find( FileName );
756 Если ( Result == NULL )
758   Вызывает ManifestEntries.Add(FileName, DateTime )
760 Иначе
762   Записывает в *Result значение DateTime
764 Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
765   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("SetFileTimeStamp '%s', %s"), *FileName, *DateTime.ToString())
767 Возвращает true
```

<a id="sym-1187508"></a>

## FAndroidFileManifestReader::DeleteFileTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 770 · function

```
bool FAndroidFileManifestReader::DeleteFileTimeStamp(const FString & FileName)
```

AST · строки 770–793

```
772 Объявляет — FScopeLock Lock(&ManifestEntriesCS);
774 Если (bInitialized == false)
776   Вызывает Read()
777   Записывает в bInitialized значение true
780 Объявляет — FDateTime* Result = ManifestEntries.Find(FileName);
781 Если (Result != NULL)
783   Вызывает ManifestEntries.Remove(FileName)
785   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
786     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Deleted timestamp for file '%s' in manifest file '%s'"), *FileName, *ManifestFileName)
789   Возвращает true
792 Возвращает false
```

<a id="sym-1187509"></a>

## FAndroidFileManifestReader::Read

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 796 · function

```
void FAndroidFileManifestReader::Read()
```

AST с фрагментами · строки 796–894

```
798 Объявляет — FScopeLock Lock(&ManifestEntriesCS);
801 Объявляет — static const FString &BasePath = GetFileBasePath();
802 Объявляет — const FString ManifestPath = BasePath + ManifestFileName;
804 Вызывает ManifestEntries.Empty()
806 Объявляет — FString EntireFile;
808 Объявляет — FAndroidUniqueFd Handle { open(TCHAR_TO_UTF8(*ManifestPath), O_RDONLY) };
810 Если (!Handle.IsValid())
812   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
813     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to open file for read '%s'"), *ManifestFileName)
815   Завершает вызов без значения
818 Объявляет — int BytesRead = 0;
820 Объявляет — ANSICHAR Buffer[1024];
821 Тело цикла — do
823   Записывает в BytesRead значение read(Handle.Get(), Buffer, UE_ARRAY_COUNT(Buffer) - 1)
824   Если (BytesRead < 0)
826     Если (errno == EINTR)
829       Переходит к следующей итерации — continue;
831     Выходит из ближайшего цикла или switch — break;
833   Записывает в Buffer[BytesRead] значение '\0'
834   Объявляет — auto Conv = StringCast<TCHAR>(Buffer);
835   Вызывает EntireFile.Append(Conv.Get(), Conv.Length())
821 Условие продолжения — (BytesRead > 0)
840 Если (BytesRead < 0)
842   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
843     Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
844     Объявляет — TCHAR ErrorBuffer[1024];
845     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), LastError)
846     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to read the manifest file '%s' (%u: %s)"), *ManifestFileName, LastError, ErrorBuffer)
848   Завершает вызов без значения
852 Объявляет — TArray<FString> Lines;
853 Вызывает EntireFile.ParseIntoArrayLines(Lines)
855 Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
856   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Loaded manifest file %s"), *ManifestFileName)
857   Перебор — for( const auto& Line : Lines )
859     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Manifest Line %s"), *Line )
862 Перебор — for ( const auto& Line : Lines)
864   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
865     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Processing line '%s' "), *Line)
867   Объявляет — FString Filename;
868   Объявляет — FString DateTimeString;
869   Если ( Line.Split(TEXT("\t"), &Filename, &DateTimeString) )
871     Объявляет — FDateTime ModifiedDate;
872     Если ( FDateTime::ParseIso8601(*DateTimeString, ModifiedDate) )
874       Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
875         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Read time stamp '%s' %s"), *Filename, *ModifiedDate.ToString())
877       Вызывает Filename.ReplaceInline( TEXT("\\"), TEXT("/") )
878       Вызывает ManifestEntries.Emplace( MoveTemp(Filename), ModifiedDate )
880     Иначе
882       Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
883         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to parse date for file '%s' %s"), *Filename, *DateTimeString)
887   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
888     Операция — else { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Unable to split line '%s'"), *Line); }
```

<a id="sym-1187510"></a>

## FAndroidFileManifestReader::Write

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 896 · function

```
void FAndroidFileManifestReader::Write()
```

AST · строки 896–960

```
898 Объявляет — FScopeLock Lock(&ManifestEntriesCS);
901 Объявляет — static const FString &BasePath = GetFileBasePath();
902 Объявляет — const FString ManifestPath = BasePath + ManifestFileName;
905 Объявляет — FAndroidUniqueFd Handle { open(TCHAR_TO_UTF8(*ManifestPath), O_WRONLY | O_CREAT | O_TRUNC, S_IRUSR | S_IWUSR) };
907 Если (!Handle.IsValid())
909   Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
910     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to open file for write '%s'"), *ManifestFileName)
912   Завершает вызов без значения
915 Перебор — for (const auto& Line : ManifestEntries)
917   Объявляет — bool bSuccess = true;
919   Объявляет — const FString RawDateTimeString = Line.Value.ToIso8601();
921   Объявляет — ANSICHAR Buffer[4096] = {0};
922   Вызывает FCStringAnsi::Snprintf( Buffer, UE_ARRAY_COUNT(Buffer), "%s\t%s\r\n", StringCast<UTF8CHAR>(*Line.Key).Get(), StringCast<UTF8CHAR>(*RawDateTimeString).Get())
929   Объявляет — ANSICHAR* Source = Buffer;
930   Объявляет — int64 BytesToWrite = FCStringAnsi::Strlen(Source);
931   Цикл с условием — while (BytesToWrite > 0)
933     Объявляет — int64 Result = write(Handle.Get(), Source, BytesToWrite);
934     Если (Result <= 0)
936       Если (errno == EINTR)
939         Переходит к следующей итерации — continue;
941       Записывает в bSuccess значение false
942       Выходит из ближайшего цикла или switch — break;
945     Обновляет Source операцией += с Result
946     Обновляет BytesToWrite операцией -= с Result
949   Если (!bSuccess)
951     Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
952       Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
953       Объявляет — TCHAR ErrorBuffer[1024];
954       Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), LastError)
955       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to write the manifest file '%s' (%u: %s)"), *ManifestFileName, LastError, ErrorBuffer)
957     Завершает вызов без значения
```

<a id="sym-1187511"></a>

## FZipUnionFile::Entry::Entry

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 979 · function

```
FZipUnionFile::Entry::Entry(TSharedPtr<FFileHandleAndroid> file,const FString & filename,int32 modtime,bool isdir)
```

AST · строки 979–982

```
980 Инициализирует — : File(file), FileName(filename), ModTime(modtime), IsDirectory(isdir)
981 Пустое тело функции.
```

<a id="sym-1187512"></a>

## FZipUnionFile::Directory::Directory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 992 · function

```
FZipUnionFile::Directory::Directory(FEntryMap & Entries,const FString & DirPath)
```

AST · строки 992–1007

```
993 Инициализирует — : Current(Entries.CreateIterator()), Path(DirPath)
995 Если (!Path.IsEmpty())
997   Обновляет Path операцией /= с TEXT("")
1003 Цикл с условием — while (Current && Current.Key() != Path)
1005   Операция — ++Current
```

<a id="sym-1187513"></a>

## FZipUnionFile::Directory::Next

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1009 · function

```
bool FZipUnionFile::Directory::Next()
```

AST · строки 1009–1023

```
1011 Цикл — for (++Current; Current; ++Current)
1013   Если (Current.Key().StartsWith(Path))
1015     Объявляет — int32 i = Current.Key().Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, Path.Len());
1016     Если (i == INDEX_NONE || i == Current.Key().Len() - 1)
1018       Выходит из ближайшего цикла или switch — break;
1022 Возвращает !!Current
```

<a id="sym-1187514"></a>

## FZipUnionFile::FZipUnionFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1026 · function

```
FZipUnionFile::FZipUnionFile()
```

AST · строки 1026–1028

```
1027 Пустое тело функции.
```

<a id="sym-1187515"></a>

## FZipUnionFile::~FZipUnionFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1030 · function

```
FZipUnionFile::~FZipUnionFile()
```

AST · строки 1030–1032

```
1031 Пустое тело функции.
```

<a id="sym-1187516"></a>

## FZipUnionFile::AddPatchFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1034 · function

```
void FZipUnionFile::AddPatchFile(TSharedPtr<FFileHandleAndroid> file)
```

AST · строки 1034–1226

```
1036 Объявляет — int64 FileLength = file->Size();
1039 Вызывает check( FileLength >= kEOCDLen )
1041 Объявляет — int64 ReadAmount = kMaxEOCDSearch;
1042 Если (ReadAmount > FileLength)
1044   Записывает в ReadAmount значение FileLength
1048 Вызывает file->Seek(0)
1049 Объявляет — uint32 Header;
1050 Вызывает verify( file->Read((uint8*)&Header, sizeof(Header)) )
1051 Вызывает check( Header != kEOCDSignature )
1052 Вызывает check( Header == kLFHSignature )
1063 Объявляет — int64 SearchStart = FileLength - ReadAmount;
1064 Объявляет — ByteBuffer Buffer(ReadAmount);
1065 Вызывает verify( file->Seek(SearchStart) )
1066 Вызывает verify( file->Read(Buffer.Data, Buffer.Size) )
1074 Объявляет — int64 EOCDIndex = Buffer.Size - kEOCDLen;
1075 Цикл — for (; EOCDIndex >= 0; --EOCDIndex)
1077   Если (Buffer.GetValue<uint32>(EOCDIndex) == kEOCDSignature)
1079     Выходит из ближайшего цикла или switch — break;
1082 Вызывает check( EOCDIndex >= 0 )
1088 Объявляет — uint16 NumEntries = (Buffer.GetValue<uint16>(EOCDIndex + kEOCDNumEntries));
1089 Объявляет — int64 DirSize = (Buffer.GetValue<uint32>(EOCDIndex + kEOCDSize));
1090 Объявляет — int64 DirOffset = (Buffer.GetValue<uint32>(EOCDIndex + kEOCDFileOffset));
1091 Вызывает check( DirOffset + DirSize <= FileLength )
1092 Вызывает check( NumEntries > 0 )
1094 Объявляет — uint16 CommentLength = (Buffer.GetValue<uint16>(EOCDIndex + kEOCDCommentLen));
1095 Если (CommentLength > 0)
1097   Записывает в GLastOBBComment значение FString(CommentLength, reinterpret_cast<const ANSICHAR*>(Buffer.Data + EOCDIndex + kEOCDCommentStart))
1099 Иначе
1101   Записывает в GLastOBBComment значение FString()
1108 Объявляет — FFileHandleAndroid DirectoryMap(*file, DirOffset, DirSize);
1109 Объявляет — int64 Offset = 0;
1110 Цикл — for (uint16 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
1112   Объявляет — uint32 Signature;
1113   Вызывает verify( DirectoryMap.Seek(Offset) )
1114   Вызывает verify( DirectoryMap.Read((uint8*)&Signature, sizeof(Signature)) )
1117   Если (Signature != kCDESignature)
1120     Выходит из ближайшего цикла или switch — break;
1126   Объявляет — uint16 Method;
1127   Вызывает verify( DirectoryMap.Seek(Offset + kCDEMethod) )
1128   Вызывает verify( DirectoryMap.Read((uint8*)&Method, sizeof(Method)) )
1130   Объявляет — int32 WhenModified;
1131   Вызывает verify( DirectoryMap.Seek(Offset + kCDEModWhen) )
1132   Вызывает verify( DirectoryMap.Read((uint8*)&WhenModified, sizeof(WhenModified)) )
1134   Объявляет — uint32 UncompressedLength;
1135   Вызывает verify( DirectoryMap.Seek(Offset + kCDEUncompLen) )
1136   Вызывает verify( DirectoryMap.Read((uint8*)&UncompressedLength, sizeof(UncompressedLength)) )
1138   Объявляет — uint16 FileNameLen;
1139   Вызывает verify( DirectoryMap.Seek(Offset + kCDENameLen) )
1140   Вызывает verify( DirectoryMap.Read((uint8*)&FileNameLen, sizeof(FileNameLen)) )
1142   Объявляет — uint16 ExtraLen;
1143   Вызывает verify( DirectoryMap.Seek(Offset + kCDEExtraLen) )
1144   Вызывает verify( DirectoryMap.Read((uint8*)&ExtraLen, sizeof(ExtraLen)) )
1146   Объявляет — uint16 CommentLen;
1147   Вызывает verify( DirectoryMap.Seek(Offset + kCDECommentLen) )
1148   Вызывает verify( DirectoryMap.Read((uint8*)&CommentLen, sizeof(CommentLen)) )
1151   Если (Method == kCompressStored)
1153     Объявляет — uint32 LocalOffset;
1154     Вызывает verify( DirectoryMap.Seek(Offset + kCDELocalOffset) )
1155     Вызывает verify( DirectoryMap.Read((uint8*)&LocalOffset, sizeof(LocalOffset)) )
1157     Объявляет — ByteBuffer FileNameBuffer(FileNameLen+1);
1158     Вызывает verify( DirectoryMap.Seek(Offset + kCDELen) )
1159     Вызывает verify( DirectoryMap.Read(FileNameBuffer.Data, FileNameBuffer.Size) )
1160     Записывает в FileNameBuffer.Data[FileNameBuffer.Size-1] значение 0
1161     Объявляет — FString FileName(UTF8_TO_TCHAR(FileNameBuffer.Data));
1163     Вызывает verify( file->Seek(LocalOffset) )
1165     Объявляет — uint32 LocalSignature;
1166     Вызывает verify( file->Read((uint8*)&LocalSignature, sizeof(LocalSignature)) )
1168     Объявляет — uint16 LocalFileNameLen;
1169     Вызывает verify( file->Seek(LocalOffset + kLFHNameLen) )
1170     Вызывает verify( file->Read((uint8*)&LocalFileNameLen, sizeof(LocalFileNameLen)) )
1172     Объявляет — uint16 LocalExtraLen;
1173     Вызывает verify( file->Seek(LocalOffset + kLFHExtraLen) )
1174     Вызывает verify( file->Read((uint8*)&LocalExtraLen, sizeof(LocalExtraLen)) )
1176     Объявляет — int64 EntryOffset = LocalOffset + kLFHLen + LocalFileNameLen + LocalExtraLen;
1179     Ветка препроцессора — #if LOG_ANDROID_FILE
1180       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FUnionZipFile::AddPatchFile.. FILE: '%s'"), *FileName)
1182     Если (FileName.EndsWith(TEXT("/")))
1184       Вызывает check(UncompressedLength == 0)
1186     Иначе
1188       Вызывает Entries.Add( FileName, MakeShareable(new Entry( MakeShareable(new FFileHandleAndroid( *file, EntryOffset, UncompressedLength)), FileName, WhenModified, false)))
1199       Записывает в FileName значение FPaths::GetPath(FileName)
1200       Цикл с условием — while (!FileName.IsEmpty())
1202         Объявляет — FString DirName = FileName + "/";
1203         Если (!Entries.Contains(DirName))
1205           Ветка препроцессора — #if LOG_ANDROID_FILE
1206             Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FUnionZipFile::AddPatchFile.. DIR: '%s'"), *DirName)
1208           Вызывает Entries.Add( DirName, MakeShareable(new Entry( nullptr, DirName, 0, true)) )
1214         Записывает в FileName значение FPaths::GetPath(FileName)
1220   Обновляет Offset операцией += с kCDELen + FileNameLen + ExtraLen + CommentLen
1225 Вызывает Entries.KeySort(TLess<FString>())
```

<a id="sym-1187517"></a>

## FZipUnionFile::HasEntry

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1228 · function

```
bool FZipUnionFile::HasEntry(const FString & Path)
```

Возвращает результат Entries.Contains с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает Entries.Contains(Path)
```

<a id="sym-1187518"></a>

## FZipUnionFile::GetEntry

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1233 · function

```
Entry & FZipUnionFile::GetEntry(const FString & Path)
```

Границы Ctags · строки 1233–1236

```
1235 Возвращает *Entries[Path]
```

<a id="sym-1187519"></a>

## FZipUnionFile::GetEntryLength

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1238 · function

```
int64 FZipUnionFile::GetEntryLength(const FString & Path)
```

AST · строки 1238–1242

```
1240 Объявляет — TSharedPtr<FFileHandleAndroid>& File = Entries[Path]->File;
1241 Возвращает File != nullptr ? File->Size() : 0
```

<a id="sym-1187520"></a>

## FZipUnionFile::GetEntryModTime

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1244 · function

```
int64 FZipUnionFile::GetEntryModTime(const FString & Path)
```

AST · строки 1244–1247

```
1246 Возвращает Entries[Path]->ModTime
```

<a id="sym-1187521"></a>

## FZipUnionFile::OpenDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1249 · function

```
Directory FZipUnionFile::OpenDirectory(const FString & Path)
```

Возвращает результат Directory с аргументами Entries, Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает Directory(Entries, Path)
```

<a id="sym-1187522"></a>

## FZipUnionFile::GetEntryAsset

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1254 · function

```
AAsset * FZipUnionFile::GetEntryAsset(const FString & Path)
```

AST · строки 1254–1257

```
1256 Возвращает Entries[Path]->File->File->Asset
```

<a id="sym-1187523"></a>

## FZipUnionFile::GetEntryRootPath

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1259 · function

```
FString FZipUnionFile::GetEntryRootPath(const FString & Path)
```

AST · строки 1259–1262

```
1261 Возвращает Entries[Path]->File->File->Path
```

<a id="sym-1187524"></a>

## FZipUnionFile::ByteBuffer::ByteBuffer

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1305 · function

```
FZipUnionFile::ByteBuffer::ByteBuffer(int64 size)
```

AST · строки 1305–1308

```
1306 Инициализирует — : Data(new uint8[size]), Size(size)
1307 Пустое тело функции.
```

<a id="sym-1187525"></a>

## FZipUnionFile::ByteBuffer::~ByteBuffer

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1310 · function

```
FZipUnionFile::ByteBuffer::~ByteBuffer()
```

AST · строки 1310–1313

```
1312 Операция — delete[] Data
```

<a id="sym-1187526"></a>

## FZipUnionFile::ByteBuffer::GetValue

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1316 · function

```
T FZipUnionFile::ByteBuffer::GetValue(int64 offset)
```

AST · строки 1316–1319

```
1318 Возвращает *reinterpret_cast<T*>(this->Data + offset)
```

<a id="sym-1187527"></a>

## FAndroidMappedFileRegion::FAndroidMappedFileRegion

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1330 · function

```
FAndroidMappedFileRegion::FAndroidMappedFileRegion(const uint8 * InMappedPtr,const uint8 * InAlignedPtr,size_t InMappedSize,uint64 InAlignedSize,const FString & InDebugFilename,size_t InDebugOffsetIntoFile,FAndroidMappedFileHandle * InParent)
```

AST · строки 1330–1336

```
1331 Инициализирует — : IMappedFileRegion(InMappedPtr, InMappedSize, InDebugFilename, InDebugOffsetIntoFile) , Parent(InParent) , AlignedPtr(InAlignedPtr) , AlignedSize(InAlignedSize)
1335 Пустое тело функции.
```

<a id="sym-1187528"></a>

## FAndroidMappedFileRegion::~FAndroidMappedFileRegion

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1338 · prototype

```
FAndroidMappedFileRegion::~FAndroidMappedFileRegion()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187534)

<a id="sym-1187529"></a>

## FAndroidMappedFileHandle::FAndroidMappedFileHandle

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1346 · function

```
FAndroidMappedFileHandle::FAndroidMappedFileHandle(FAndroidUniqueFd InFileHandle,int64 FileSize,const FString & InFilename)
```

AST · строки 1346–1353

```
1347 Инициализирует — : IMappedFileHandle(FileSize) , MappedPtr(nullptr) , Filename(InFilename) , NumOutstandingRegions(0) , FileHandle(MoveTemp(InFileHandle))
1352 Пустое тело функции.
```

<a id="sym-1187530"></a>

## FAndroidMappedFileHandle::~FAndroidMappedFileHandle

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1355 · function

```
FAndroidMappedFileHandle::~FAndroidMappedFileHandle()
```

AST с фрагментами · строки 1355–1368

```
1358 Вызывает UE_CLOGF( NumOutstandingRegions.load(std::memory_order_relaxed), LogAndroidFile, #if UE_BUILD_SHIPPING Error, #else Fatal, #endif "Cleaning mapped file with alive mapped regions: %ls", *Filename)
```

<a id="sym-1187531"></a>

## FAndroidMappedFileHandle::MapRegion

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1370 · function

```
IMappedFileRegion * FAndroidMappedFileHandle::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 1370–1408

```
1372 Объявляет — const int64 CurrentFileSize = GetCurrentFileSize();
1373 Вызывает check(Offset < CurrentFileSize)
1374 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, CurrentFileSize - Offset)
1375 Вызывает check(BytesToMap > 0)
1377 Объявляет — const int64 AlignedOffset = AlignDown(Offset, FileMappingAlignment);
1379 Объявляет — const int64 AlignedSize = Align(BytesToMap + Offset - AlignedOffset, FileMappingAlignment);
1381 Объявляет — int Protection = PROT_READ;
1382 Объявляет — int InternalFlags = (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EPreloadHint)) ? MAP_POPULATE : 0;
1383 Если (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EFileWritable))
1385   Обновляет Protection операцией |= с PROT_WRITE
1386   Обновляет InternalFlags операцией |= с MAP_SHARED
1388 Иначе
1390   Обновляет InternalFlags операцией |= с MAP_PRIVATE
1393 Объявляет — const uint8* AlignedMapPtr = static_cast<const uint8*>(mmap(nullptr, AlignedSize, Protection, InternalFlags, FileHandle.Get(), AlignedOffset));
1394 Если (AlignedMapPtr == MAP_FAILED || AlignedMapPtr == nullptr)
1396   Ветка препроцессора — #if LOG_ANDROID_FILE
1397     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to mmap region from %s, errno=%s"), *Filename, UTF8_TO_TCHAR(strerror(errno)))
1399   Вызывает UE_LOGF(LogAndroidFile, Warning, "Failed to map memory %ls, error is %d", *Filename, errno)
1400   Возвращает nullptr
1404 Объявляет — const uint8* MapPtr = AlignedMapPtr + Offset - AlignedOffset;
1405 Объявляет — FAndroidMappedFileRegion* Result = new FAndroidMappedFileRegion(MapPtr, AlignedMapPtr, BytesToMap, AlignedSize, Filename, Offset, this);
1406 Вызывает NumOutstandingRegions.fetch_add(1, std::memory_order_relaxed)
1407 Возвращает Result
```

<a id="sym-1187532"></a>

## FAndroidMappedFileHandle::UnMap

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1410 · function

```
void FAndroidMappedFileHandle::UnMap(const FAndroidMappedFileRegion * Region)
```

AST · строки 1410–1421

```
1412 Объявляет — int32 OldNumOutstandingRegions = NumOutstandingRegions.fetch_sub(1, std::memory_order_relaxed);
1413 Вызывает check(OldNumOutstandingRegions > 0)
1415 Объявляет — const int Res = munmap(const_cast<uint8*>(Region->AlignedPtr), Region->AlignedSize);
1416 Ветка препроцессора — #if LOG_ANDROID_FILE
1417   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to unmap region from %s, errno=%s"), *Filename, UTF8_TO_TCHAR(strerror(errno)))
1419 Объявляет — const int64 CurrentFileSize = GetCurrentFileSize();
1420 Вызывает checkf(Res == 0, TEXT("Failed to unmap, error is %d, errno is %d [params: %llx, %lld]"), Res, errno, MappedPtr, CurrentFileSize)
```

<a id="sym-1187533"></a>

## FAndroidMappedFileHandle::GetCurrentFileSize

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1429 · function

```
int64 FAndroidMappedFileHandle::GetCurrentFileSize() const
```

AST · строки 1429–1443

```
1431 Объявляет — struct stat FileInfo;
1432 Записывает в FileInfo.st_size значение -1
1433 Объявляет — const int StatResult = fstat(FileHandle.Get(), &FileInfo);
1434 Если (StatResult == -1)
1436   Объявляет — const int ErrNo = errno;
1437   Ветка препроцессора — #if LOG_ANDROID_FILE
1438     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FAndroidMappedFileHandle fstat failed: ('%s') failed: errno=%d (%s)"), *Filename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1440   Возвращает GetFileSize()
1442 Возвращает FileInfo.st_size
```

<a id="sym-1187534"></a>

## FAndroidMappedFileRegion::~FAndroidMappedFileRegion

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1446 · function

```
FAndroidMappedFileRegion::~FAndroidMappedFileRegion()
```

Передаёт управление Parent->UnMap с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1446–1449

```
1448 Вызывает Parent->UnMap(this)
```

<a id="sym-1187535"></a>

## FAndroidPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1476 · function

```
FAndroidPlatformFile & FAndroidPlatformFile::GetPlatformPhysical()
```

Границы Ctags · строки 1476–1484

```
1478 Ветка препроцессора — #if PLATFORM_USE_PLATFORM_FILE_MANAGED_STORAGE_WRAPPER
1479   Объявляет — static TManagedStoragePlatformFile<FAndroidPlatformFile> AndroidPlatformSingleton;
1480   Ветка препроцессора — #else
1481     Объявляет — static FAndroidPlatformFile AndroidPlatformSingleton;
1483 Возвращает AndroidPlatformSingleton
```

<a id="sym-1187536"></a>

## FAndroidPlatformFile::FAndroidPlatformFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1486 · function

```
FAndroidPlatformFile::FAndroidPlatformFile()
```

AST · строки 1486–1492

```
1487 Инициализирует — : AssetMgr(nullptr)
1489 Ветка препроцессора — #if USE_ANDROID_JNI
1490   Записывает в AssetMgr значение AndroidThunkCpp_GetAssetManager()
```

<a id="sym-1187537"></a>

## FAndroidPlatformFile::GetOverrideLogDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1494 · function

```
const FString * FAndroidPlatformFile::GetOverrideLogDirectory()
```

AST · строки 1494–1497

```
1496 Возвращает GOverrideAndroidLogDir ? &AndroidLogDir : nullptr
```

<a id="sym-1187538"></a>

## FAndroidPlatformFile::Initialize

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1501 · function

```
bool FAndroidPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 1501–1665

```
1503 Ветка препроцессора — #if LOG_ANDROID_FILE
1504   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::Initialize(..)"))
1506 Если (!IPhysicalPlatformFile::Initialize(Inner, CmdLine))
1508   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::Initialize failed"))
1509   Возвращает false
1511 Если (GOBBinAPK)
1514   Объявляет — FZipUnionFile APKZip;
1515   Объявляет — FAndroidUniqueFd Handle { open(TCHAR_TO_UTF8(*GAPKFilename), O_RDONLY) };
1517   Если (!Handle.IsValid())
1519     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::Initialize unable to open APK: %s"), *GAPKFilename)
1520     Возвращает false
1522   Объявляет — FFileHandleAndroid* APKFile = new FFileHandleAndroid(GAPKFilename, MoveTemp(Handle));
1523   Вызывает APKZip.AddPatchFile(MakeShareable(APKFile))
1526   Если (APKZip.HasEntry("assets/main.obb.png"))
1528     Объявляет — auto OBBEntry = APKZip.GetEntry("assets/main.obb.png");
1529     Объявляет — FFileHandleAndroid* OBBFile = static_cast<FFileHandleAndroid*>(new FFileHandleAndroid(*OBBEntry.File, 0, OBBEntry.File->Size()));
1530     Вызывает check(nullptr != OBBFile)
1531     Вызывает ZipResource.AddPatchFile(MakeShareable(OBBFile))
1532     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted main OBB in APK: %s"), *GAPKFilename)
1535     Если (APKZip.HasEntry("assets/patch.obb.png"))
1537       Объявляет — auto patchOBBEntry = APKZip.GetEntry("assets/patch.obb.png");
1538       Объявляет — FFileHandleAndroid* patchOBBFile = static_cast<FFileHandleAndroid*>(new FFileHandleAndroid(*patchOBBEntry.File, 0, patchOBBEntry.File->Size()));
1539       Вызывает check(nullptr != patchOBBFile)
1540       Вызывает ZipResource.AddPatchFile(MakeShareable(patchOBBFile))
1541       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted patch OBB in APK: %s"), *GAPKFilename)
1544   Иначе
1546     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("OBB not found in APK: %s"), *GAPKFilename)
1547     Возвращает false
1550 Иначе
1556   Объявляет — FString OBBDir1 = GOBBFilePathBase + FString(TEXT("/Android/obb/") + GPackageName);
1557   Объявляет — FString OBBDir2 = GOBBFilePathBase + FString(TEXT("/obb/") + GPackageName);
1558   Объявляет — FString MainOBBName = FString::Printf(TEXT("main.%d.%s.obb"), GAndroidPackageVersion, *GPackageName);
1559   Объявляет — FString PatchOBBName = FString::Printf(TEXT("patch.%d.%s.obb"), GAndroidPackageVersion, *GPackageName);
1561   Если (!GOBBMainFilePath.IsEmpty() && FileExists(*GOBBMainFilePath, true))
1563     Вызывает MountOBB(*GOBBMainFilePath)
1564     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted main OBB: %s"), *GOBBMainFilePath)
1566   Иначе
1566     Если (FileExists(*(OBBDir1 / MainOBBName), true))
1568       Записывает в GOBBMainFilePath значение OBBDir1 / MainOBBName
1569       Вызывает MountOBB(*GOBBMainFilePath)
1570       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted main OBB: %s"), *GOBBMainFilePath)
1572     Иначе
1572       Если (FileExists(*(OBBDir2 / MainOBBName), true))
1574         Записывает в GOBBMainFilePath значение OBBDir2 / MainOBBName
1575         Вызывает MountOBB(*GOBBMainFilePath)
1576         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted main OBB: %s"), *GOBBMainFilePath)
1579   Объявляет — bool bHavePatch = false;
1580   Если (!GOBBPatchFilePath.IsEmpty() && FileExists(*GOBBPatchFilePath, true))
1582     Записывает в bHavePatch значение true
1583     Вызывает MountOBB(*GOBBPatchFilePath)
1584     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted patch OBB: %s"), *GOBBPatchFilePath)
1586   Иначе
1586     Если (FileExists(*(OBBDir1 / PatchOBBName), true))
1588       Записывает в bHavePatch значение true
1589       Записывает в GOBBPatchFilePath значение OBBDir1 / PatchOBBName
1590       Вызывает MountOBB(*GOBBPatchFilePath)
1591       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted patch OBB: %s"), *GOBBPatchFilePath)
1593     Иначе
1593       Если (FileExists(*(OBBDir2 / PatchOBBName), true))
1595         Записывает в bHavePatch значение true
1596         Записывает в GOBBPatchFilePath значение OBBDir2 / PatchOBBName
1597         Вызывает MountOBB(*GOBBPatchFilePath)
1598         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted patch OBB: %s"), *GOBBPatchFilePath)
1602   Если (bHavePatch)
1604     Объявляет — int32 OverflowIndex = 1;
1606     Если (!GOBBOverflow1FilePath.IsEmpty() && FileExists(*GOBBOverflow1FilePath, true))
1608       Записывает в OverflowIndex значение 2
1609       Вызывает MountOBB(*GOBBOverflow1FilePath)
1610       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted overflow1 OBB: %s"), *GOBBOverflow1FilePath)
1612     Если (!GOBBOverflow2FilePath.IsEmpty() && FileExists(*GOBBOverflow2FilePath, true))
1614       Записывает в OverflowIndex значение 3
1615       Вызывает MountOBB(*GOBBOverflow2FilePath)
1616       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted overflow2 OBB: %s"), *GOBBOverflow2FilePath)
1619     Цикл с условием — while (OverflowIndex <= ANDROID_MAX_OVERFLOW_FILES)
1621       Объявляет — FString OverflowOBBName = FString::Printf(TEXT("overflow%d.%d.%s.obb"), OverflowIndex, GAndroidPackageVersion, *GPackageName);
1623       Если (FileExists(*(OBBDir1 / OverflowOBBName), true))
1625         Объявляет — FString OBBOverflowFilePath = OBBDir1 / OverflowOBBName;
1626         Вызывает MountOBB(*OBBOverflowFilePath)
1627         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted overflow%d OBB: %s"), OverflowIndex, *OBBOverflowFilePath)
1629       Иначе
1629         Если (FileExists(*(OBBDir2 / OverflowOBBName), true))
1631           Объявляет — FString OBBOverflowFilePath = OBBDir2 / OverflowOBBName;
1632           Вызывает MountOBB(*OBBOverflowFilePath)
1633           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted overflow%d OBB: %s"), OverflowIndex, *OBBOverflowFilePath)
1635         Иначе
1637           Выходит из ближайшего цикла или switch — break;
1640       Операция — OverflowIndex++
1647 Объявляет — FString FileBaseDir = GFilePathBase + FString(FILEBASE_DIRECTORY);
1648 Вызывает mkdir(TCHAR_TO_UTF8(*FileBaseDir), 0777)
1649 Вызывает mkdir(TCHAR_TO_UTF8(*(FileBaseDir + GAndroidProjectName)), 0777)
1654 Объявляет — FString LogBaseDir = GExternalFilePath + FString(FILEBASE_DIRECTORY);
1655 Вызывает mkdir(TCHAR_TO_UTF8(*LogBaseDir), 0777)
1656 Вызывает mkdir(TCHAR_TO_UTF8(*(LogBaseDir + GAndroidProjectName)), 0777)
1657 Вызывает mkdir(TCHAR_TO_UTF8(*(LogBaseDir + GAndroidProjectName + TEXT("/") + GAndroidProjectName)), 0777)
1658 Вызывает mkdir(TCHAR_TO_UTF8(*(LogBaseDir + GAndroidProjectName + TEXT("/") + GAndroidProjectName + TEXT("/Saved"))), 0777)
1659 Вызывает mkdir(TCHAR_TO_UTF8(*(LogBaseDir + GAndroidProjectName + TEXT("/") + GAndroidProjectName + TEXT("/Saved/Logs"))), 0777)
1661 Записывает в AndroidLogDir значение LogBaseDir + GAndroidProjectName + TEXT("/") + GAndroidProjectName + TEXT("/Saved/Logs/")
1664 Возвращает true
```

<a id="sym-1187539"></a>

## FAndroidPlatformFile::FileExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1667 · function

```
bool FAndroidPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 1667–1671

```
1669 Объявляет — const bool bAllowAssets = false;
1670 Возвращает FileExists(Filename, bAllowAssets)
```

<a id="sym-1187540"></a>

## FAndroidPlatformFile::FileExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1673 · function

```
bool FAndroidPlatformFile::FileExists(const TCHAR * Filename,bool bAllowAssets)
```

AST · строки 1673–1677

```
1675 Объявляет — const bool bForceAllowLocal = false;
1676 Возвращает FileExists(Filename, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187541"></a>

## FAndroidPlatformFile::FileExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1679 · function

```
bool FAndroidPlatformFile::FileExists(const TCHAR * Filename,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 1679–1705

```
1681 Ветка препроцессора — #if LOG_ANDROID_FILE
1682   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileExists('%s')"), Filename)
1684 Объявляет — FString LocalPath;
1685 Объявляет — FString AssetPath;
1686 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1688 Объявляет — bool result = false;
1689 Объявляет — struct stat FileInfo;
1690 Если (!LocalPath.IsEmpty() && (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) == 0))
1694   Записывает в result значение S_ISREG(FileInfo.st_mode)
1696 Иначе
1699   Записывает в result значение IsResource(AssetPath) || bAllowAssets && IsAsset(AssetPath)
1701 Ветка препроцессора — #if LOG_ANDROID_FILE
1702   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileExists('%s') => %s\nResolved as %s"), Filename, result ? TEXT("TRUE") : TEXT("FALSE"), *LocalPath)
1704 Возвращает result
```

<a id="sym-1187542"></a>

## FAndroidPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1707 · function

```
FOpenMappedResult FAndroidPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

AST · строки 1707–1717

```
1709 Объявляет — EOpenMappedFlags ActualOpenOptions = EOpenMappedFlags::None;
1710 Если (EnumHasAnyFlags(OpenOptions, EOpenReadFlags::AllowWrite))
1712   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenForWrite
1713   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenExisting
1716 Возвращает OpenMappedEx2(Filename, ActualOpenOptions, MaximumSize)
```

<a id="sym-1187543"></a>

## FAndroidPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1719 · function

```
FOpenMappedResult FAndroidPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

AST · строки 1719–1825

```
1721 Объявляет — FString LocalPath;
1722 Объявляет — FString AssetPath;
1723 Объявляет — const bool bForceAllowLocal = false;
1724 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1726 Объявляет — const FString NormalizedFilename = MoveTemp(LocalPath);
1728 Объявляет — int Flags = O_RDONLY;
1729 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1731   Записывает в Flags значение O_RDWR
1732   Если (!EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1734     Обновляет Flags операцией |= с O_CREAT
1735     Обновляет Flags операцией |= с O_TRUNC
1739 Объявляет — int32 iHandle = -1;
1740 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1742   Записывает в iHandle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP)
1744 Иначе
1746   Записывает в iHandle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags)
1749 Объявляет — FAndroidUniqueFd Handle{ iHandle };
1750 Если (!Handle.IsValid())
1752   Объявляет — const int ErrNo = errno;
1753   Объявляет — FString ErrorStr = FString::Printf(TEXT("FAndroidPlatformFile::OpenMappedEx('%s', Flags=0x%08X) failed: errno=%d (%s)"), *NormalizedFilename, Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1754   Ветка препроцессора — #if LOG_ANDROID_FILE
1755     Вызывает FPlatformMisc::LowLevelOutputDebugString(*ErrorStr)
1757   Возвращает MakeError(MoveTemp(ErrorStr))
1760 Объявляет — struct stat FileInfo;
1761 Записывает в FileInfo.st_size значение -1
1762 Объявляет — const int StatResult = fstat(Handle.Get(), &FileInfo);
1763 Если (StatResult == -1)
1765   Объявляет — const int ErrNo = errno;
1766   Объявляет — FString ErrorStr = FString::Printf(TEXT("FAndroidPlatformFile::OpenMappedEx fstat failed: ('%s', Flags=0x%08X) failed: errno=%d (%s)"), *NormalizedFilename, Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1768   Ветка препроцессора — #if LOG_ANDROID_FILE
1769     Вызывает FPlatformMisc::LowLevelOutputDebugString(*ErrorStr)
1772   Возвращает MakeError(MoveTemp(ErrorStr))
1775 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1777   Если (MaximumSize < 1)
1779     Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1781       Если (FileInfo.st_size < 1)
1783         Возвращает MakeError(TEXT("File size is 0"))
1786       Записывает в MaximumSize значение FileInfo.st_size
1788     Иначе
1790       Возвращает MakeError(TEXT("No maximum size provided."))
1793   Иначе
1793     Если (MaximumSize > FileInfo.st_size)
1795       Объявляет — int TruncResult = 0;
1796       Тело цикла — do
1796         Записывает в TruncResult значение __ftruncate(Handle.Get(), MaximumSize)
1796       Условие продолжения — (TruncResult < 0 && errno == EINTR)
1798       Если (TruncResult == -1)
1800         Объявляет — const int ErrNo = errno;
1801         Объявляет — FString ErrorStr = FString::Printf(TEXT("FAndroidPlatformFile::OpenMappedEx ftruncate failed: ('%s', Flags=0x%08X) failed: errno=%d (%s)"), *NormalizedFilename, Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1803         Ветка препроцессора — #if LOG_ANDROID_FILE
1804           Вызывает FPlatformMisc::LowLevelOutputDebugString(*ErrorStr)
1807         Возвращает MakeError(MoveTemp(ErrorStr))
1811 Иначе
1813   Если (FileInfo.st_size < 1)
1815     Возвращает MakeError(TEXT("File size is 0"))
1818   Если (MaximumSize < 1 || MaximumSize > FileInfo.st_size)
1820     Записывает в MaximumSize значение FileInfo.st_size
1824 Возвращает MakeValue(new FAndroidMappedFileHandle(MoveTemp(Handle), MaximumSize, NormalizedFilename))
```

<a id="sym-1187544"></a>

## FAndroidPlatformFile::FileSize

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1827 · function

```
int64 FAndroidPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 1827–1831

```
1829 Объявляет — const bool bAllowAssets = false;
1830 Возвращает FileSize(Filename, bAllowAssets)
```

<a id="sym-1187545"></a>

## FAndroidPlatformFile::FileSize

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1833 · function

```
int64 FAndroidPlatformFile::FileSize(const TCHAR * Filename,bool bAllowAssets)
```

AST · строки 1833–1837

```
1835 Объявляет — const bool bForceAllowLocal = false;
1836 Возвращает FileSize(Filename, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187546"></a>

## FAndroidPlatformFile::FileSize

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1839 · function

```
int64 FAndroidPlatformFile::FileSize(const TCHAR * Filename,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 1839–1873

```
1841 Ветка препроцессора — #if LOG_ANDROID_FILE
1842   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileSize('%s')"), Filename)
1844 Объявляет — FString LocalPath;
1845 Объявляет — FString AssetPath;
1846 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1848 Объявляет — struct stat FileInfo;
1849 Записывает в FileInfo.st_size значение -1
1850 Если (!LocalPath.IsEmpty() && (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) == 0))
1853   Если (S_ISDIR(FileInfo.st_mode))
1855     Записывает в FileInfo.st_size значение -1
1857   Возвращает FileInfo.st_size
1859 Иначе
1859   Если (IsResource(AssetPath))
1861     Записывает в FileInfo.st_size значение ZipResource.GetEntryLength(AssetPath)
1863   Иначе
1863     Если (bAllowAssets)
1865       Объявляет — AAsset * file = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*AssetPath), AASSET_MODE_UNKNOWN);
1866       Если (nullptr != file)
1868         Записывает в FileInfo.st_size значение AAsset_getLength(file)
1869         Вызывает AAsset_close(file)
1872 Возвращает FileInfo.st_size
```

<a id="sym-1187547"></a>

## FAndroidPlatformFile::DeleteFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1875 · function

```
bool FAndroidPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 1875–1879

```
1877 Объявляет — const bool bForceAllowLocal = false;
1878 Возвращает DeleteFile(Filename, bForceAllowLocal)
```

<a id="sym-1187548"></a>

## FAndroidPlatformFile::DeleteFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1881 · function

```
bool FAndroidPlatformFile::DeleteFile(const TCHAR * Filename,bool bForceAllowLocal)
```

AST · строки 1881–1906

```
1883 Ветка препроцессора — #if LOG_ANDROID_FILE
1884   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DeleteFile('%s')"), Filename)
1886 Объявляет — FString LocalPath;
1887 Объявляет — FString AssetPath;
1888 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1891 Если (IsLocal(LocalPath))
1893   Ветка препроцессора — #if !USE_UTIME
1894     Если (NonUFSManifest.DeleteFileTimeStamp(AssetPath))
1896       Вызывает NonUFSManifest.Write()
1898     Иначе
1898       Если (UFSManifest.DeleteFileTimeStamp(AssetPath))
1900         Вызывает UFSManifest.Write()
1903   Возвращает unlink(TCHAR_TO_UTF8(*LocalPath)) == 0
1905 Возвращает false
```

<a id="sym-1187549"></a>

## FAndroidPlatformFile::IsReadOnly

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1909 · function

```
bool FAndroidPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 1909–1913

```
1911 Объявляет — const bool bForceAllowLocal = false;
1912 Возвращает IsReadOnly(Filename, bForceAllowLocal)
```

<a id="sym-1187550"></a>

## FAndroidPlatformFile::IsReadOnly

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1915 · function

```
bool FAndroidPlatformFile::IsReadOnly(const TCHAR * Filename,bool bForceAllowLocal)
```

AST · строки 1915–1937

```
1917 Ветка препроцессора — #if LOG_ANDROID_FILE
1918   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IsReadOnly('%s')"), Filename)
1920 Объявляет — FString LocalPath;
1921 Объявляет — FString AssetPath;
1922 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1924 Если (IsLocal(LocalPath))
1926   Если (access(TCHAR_TO_UTF8(*LocalPath), W_OK) == -1)
1928     Возвращает errno == EACCES
1931 Иначе
1934   Возвращает IsResource(AssetPath) || IsAsset(AssetPath)
1936 Возвращает false
```

<a id="sym-1187551"></a>

## FAndroidPlatformFile::MoveFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1939 · function

```
bool FAndroidPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 1939–1943

```
1941 Объявляет — const bool bForceAllowLocal = false;
1942 Возвращает MoveFile(To, From, bForceAllowLocal)
```

<a id="sym-1187552"></a>

## FAndroidPlatformFile::MoveFile

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1945 · function

```
bool FAndroidPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From,bool bForceAllowLocal)
```

AST · строки 1945–1970

```
1947 Ветка препроцессора — #if LOG_ANDROID_FILE
1948   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::MoveFile('%s', '%s')"), To, From)
1951 Объявляет — FString ToLocalPath;
1952 Объявляет — FString ToAssetPath;
1953 Вызывает PathToAndroidPaths(ToLocalPath, ToAssetPath, To, bForceAllowLocal)
1954 Объявляет — FString FromLocalPath;
1955 Объявляет — FString FromAssetPath;
1956 Вызывает PathToAndroidPaths(FromLocalPath, FromAssetPath, From, bForceAllowLocal)
1958 Если (IsLocal(FromLocalPath))
1960   Объявляет — bool bSuccess = rename(TCHAR_TO_UTF8(*FromLocalPath), TCHAR_TO_UTF8(*ToLocalPath)) != -1;
1961   Если (!bSuccess)
1963     Ветка препроцессора — #if LOG_ANDROID_FILE
1964       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::MoveFile() - failed = %s"), UTF8_TO_TCHAR(strerror(errno)))
1967   Возвращает bSuccess
1969 Возвращает false
```

<a id="sym-1187553"></a>

## FAndroidPlatformFile::SetReadOnly

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1972 · function

```
bool FAndroidPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 1972–1976

```
1974 Объявляет — const bool bForceAllowLocal = false;
1975 Возвращает SetReadOnly(Filename, bNewReadOnlyValue, bForceAllowLocal)
```

<a id="sym-1187554"></a>

## FAndroidPlatformFile::SetReadOnly

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 1978 · function

```
bool FAndroidPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue,bool bForceAllowLocal)
```

AST · строки 1978–2004

```
1980 Ветка препроцессора — #if LOG_ANDROID_FILE
1981   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::SetReadOnly('%s')"), Filename)
1983 Объявляет — FString LocalPath;
1984 Объявляет — FString AssetPath;
1985 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
1987 Если (IsLocal(LocalPath))
1989   Объявляет — struct stat FileInfo;
1990   Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) != -1)
1992     Если (bNewReadOnlyValue)
1994       Обновляет FileInfo.st_mode операцией &= с ~S_IWUSR
1996     Иначе
1998       Обновляет FileInfo.st_mode операцией |= с S_IWUSR
2000     Возвращает chmod(TCHAR_TO_UTF8(*LocalPath), FileInfo.st_mode) == 0
2003 Возвращает false
```

<a id="sym-1187555"></a>

## FAndroidPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2006 · function

```
FDateTime FAndroidPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 2006–2010

```
2008 Объявляет — const bool bForceAllowLocal = false;
2009 Возвращает GetTimeStamp(Filename, bForceAllowLocal)
```

<a id="sym-1187556"></a>

## FAndroidPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2012 · function

```
FDateTime FAndroidPlatformFile::GetTimeStamp(const TCHAR * Filename,bool bForceAllowLocal)
```

AST · строки 2012–2071

```
2014 Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
2015   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::GetTimeStamp('%s')"), Filename)
2017 Объявляет — FString LocalPath;
2018 Объявляет — FString AssetPath;
2019 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2021 Если (IsLocal(LocalPath))
2024   Ветка препроцессора — #if USE_UTIME
2025     Объявляет — struct stat FileInfo;
2026     Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) == -1)
2028       Возвращает FDateTime::MinValue()
2031     Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_mtime);
2032     Возвращает AndroidEpoch + TimeSinceEpoch
2033     Ветка препроцессора — #else
2034       Объявляет — FDateTime Result;
2035       Если ( NonUFSManifest.GetFileTimeStamp(AssetPath,Result) )
2037         Возвращает Result
2040       Если ( UFSManifest.GetFileTimeStamp( AssetPath, Result ) )
2042         Возвращает Result
2045       Ветка препроцессора — #if LOG_ANDROID_FILE_MANIFEST
2046         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to find time stamp in NonUFSManifest for file '%s'"), Filename)
2050       Если (AssetPath.EndsWith(".pak"))
2053         Объявляет — const bool bPakForceAllowLocal = true;
2054         Возвращает GetAccessTimeStamp(Filename, bPakForceAllowLocal)
2057       Возвращает FDateTime::MinValue()
2061 Иначе
2061   Если (IsResource(AssetPath))
2063     Объявляет — FTimespan TimeSinceEpoch(0, 0, ZipResource.GetEntryModTime(AssetPath));
2064     Возвращает AndroidEpoch + TimeSinceEpoch
2066   Иначе
2069     Возвращает FDateTime::MinValue()
```

<a id="sym-1187557"></a>

## FAndroidPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2073 · function

```
void FAndroidPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

AST · строки 2073–2077

```
2075 Объявляет — const bool bForceAllowLocal = false;
2076 Возвращает SetTimeStamp(Filename, DateTime, bForceAllowLocal)
```

<a id="sym-1187558"></a>

## FAndroidPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2079 · function

```
void FAndroidPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime,bool bForceAllowLocal)
```

AST · строки 2079–2118

```
2081 Ветка препроцессора — #if LOG_ANDROID_FILE
2082   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::SetTimeStamp('%s')"), Filename)
2084 Объявляет — FString LocalPath;
2085 Объявляет — FString AssetPath;
2086 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2089 Если (IsLocal(LocalPath))
2091   Ветка препроцессора — #if USE_UTIME
2093     Объявляет — struct stat FileInfo;
2094     Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) == -1)
2096       Завершает вызов без значения
2099     Объявляет — struct utimbuf Times;
2100     Записывает в Times.actime значение FileInfo.st_atime
2101     Записывает в Times.modtime значение (DateTime - AndroidEpoch).GetTotalSeconds()
2102     Вызывает utime(TCHAR_TO_UTF8(*LocalPath), &Times)
2103     Ветка препроцессора — #else
2105       Объявляет — FDateTime TempDateTime;
2106       Если ( NonUFSManifest.GetFileTimeStamp( AssetPath, TempDateTime ) )
2108         Вызывает NonUFSManifest.SetFileTimeStamp( AssetPath, DateTime )
2109         Вызывает NonUFSManifest.Write()
2111       Иначе
2113         Вызывает UFSManifest.SetFileTimeStamp( AssetPath, DateTime )
2114         Вызывает UFSManifest.Write()
```

<a id="sym-1187559"></a>

## FAndroidPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2120 · function

```
FDateTime FAndroidPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 2120–2124

```
2122 Объявляет — const bool bForceAllowLocal = false;
2123 Возвращает GetAccessTimeStamp(Filename, bForceAllowLocal)
```

<a id="sym-1187560"></a>

## FAndroidPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2126 · function

```
FDateTime FAndroidPlatformFile::GetAccessTimeStamp(const TCHAR * Filename,bool bForceAllowLocal)
```

AST · строки 2126–2151

```
2128 Ветка препроцессора — #if LOG_ANDROID_FILE
2129   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::GetAccessTimeStamp('%s')"), Filename)
2131 Объявляет — FString LocalPath;
2132 Объявляет — FString AssetPath;
2133 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2135 Если (IsLocal(LocalPath))
2137   Объявляет — struct stat FileInfo;
2138   Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) == -1)
2140     Возвращает FDateTime::MinValue()
2143   Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_atime);
2144   Возвращает AndroidEpoch + TimeSinceEpoch
2146 Иначе
2149   Возвращает FDateTime::MinValue()
```

<a id="sym-1187561"></a>

## FAndroidPlatformFile::GetStatData

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2153 · function

```
FFileStatData FAndroidPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 2153–2157

```
2155 Объявляет — const bool bAllowAssets = false;
2156 Возвращает GetStatData(FilenameOrDirectory, bAllowAssets)
```

<a id="sym-1187562"></a>

## FAndroidPlatformFile::GetStatData

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2159 · function

```
FFileStatData FAndroidPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory,bool bAllowAssets)
```

AST · строки 2159–2163

```
2161 Объявляет — const bool bForceAllowLocal = false;
2162 Возвращает GetStatData(FilenameOrDirectory, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187563"></a>

## FAndroidPlatformFile::GetStatData

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2165 · function

```
FFileStatData FAndroidPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 2165–2230

```
2167 Ветка препроцессора — #if LOG_ANDROID_FILE
2168   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::GetStatData('%s')"), FilenameOrDirectory)
2170 Объявляет — FString LocalPath;
2171 Объявляет — FString AssetPath;
2172 Вызывает PathToAndroidPaths(LocalPath, AssetPath, FilenameOrDirectory, bForceAllowLocal)
2174 Если (IsLocal(LocalPath))
2176   Объявляет — struct stat FileInfo;
2177   Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) != -1)
2179     Возвращает AndroidStatToUEFileData(FileInfo)
2182 Иначе
2182   Если (IsResource(AssetPath))
2184     Возвращает FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime ZipResource.GetEntryLength(AssetPath), // FileSize false, // bIsDirectory true // bIsReadOnly )
2193   Иначе
2193     Если (bAllowAssets)
2195       Объявляет — AAsset * file = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*AssetPath), AASSET_MODE_UNKNOWN);
2196       Объявляет — bool isDirectory = false;
2197       Объявляет — bool exists = (nullptr != file);
2198       Объявляет — int64 FileSize = -1;
2199       Если (exists)
2201         Записывает в FileSize значение AAsset_getLength(file)
2202         Вызывает AAsset_close(file)
2204       Иначе
2206         Объявляет — AAssetDir* dir = OpenExistingAssetManagerDirectory(AssetMgr, TCHAR_TO_UTF8(*AssetPath));
2207         Записывает в exists значение (nullptr != dir)
2209         Если (exists)
2211           Записывает в isDirectory значение true
2212           Вызывает AAssetDir_close(dir)
2216       Если (exists)
2218         Возвращает FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime FileSize, // FileSize isDirectory, // bIsDirectory true // bIsReadOnly )
2229 Возвращает FFileStatData()
```

<a id="sym-1187564"></a>

## FAndroidPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2232 · function

```
FString FAndroidPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 2232–2235

```
2234 Возвращает Filename
```

<a id="sym-1187565"></a>

## FAndroidPlatformFile::OpenRead

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2237 · function

```
IFileHandle * FAndroidPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 2237–2241

```
2239 Объявляет — const bool bForceAllowLocal = false;
2240 Возвращает OpenReadInternal(Filename, bForceAllowLocal, bAllowWrite)
```

<a id="sym-1187566"></a>

## FAndroidPlatformFile::OpenReadInternal

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2243 · function

```
IFileHandle * FAndroidPlatformFile::OpenReadInternal(const TCHAR * Filename,bool bForceAllowLocal,bool bAllowWrite)
```

AST · строки 2243–2275

```
2245 Ветка препроцессора — #if LOG_ANDROID_FILE
2246   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::OpenRead('%s')"), Filename)
2248 Объявляет — FString LocalPath;
2249 Объявляет — FString AssetPath;
2250 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2252 Если (IsLocal(LocalPath))
2254   Объявляет — FAndroidUniqueFd Handle { open(TCHAR_TO_UTF8(*LocalPath), O_RDONLY) };
2255   Если (Handle.IsValid())
2257     Возвращает new FFileHandleAndroid(LocalPath, MoveTemp(Handle))
2260 Иначе
2260   Если (IsResource(AssetPath))
2262     Возвращает new FFileHandleAndroid( *ZipResource.GetEntry(AssetPath).File, 0, ZipResource.GetEntry(AssetPath).File->Size())
2266   Иначе
2268     Объявляет — AAsset * asset = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*AssetPath), AASSET_MODE_RANDOM);
2269     Если (nullptr != asset)
2271       Возвращает new FFileHandleAndroid(AssetPath, asset)
2274 Возвращает nullptr
```

<a id="sym-1187567"></a>

## FAndroidPlatformFile::OpenWrite

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2281 · function

```
IFileHandle * FAndroidPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 2281–2285

```
2283 Объявляет — const bool bForceAllowLocal = false;
2284 Возвращает OpenWriteInternal(Filename, bAppend, bAllowRead, bForceAllowLocal)
```

<a id="sym-1187568"></a>

## FAndroidPlatformFile::OpenWriteInternal

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2287 · function

```
IFileHandle * FAndroidPlatformFile::OpenWriteInternal(const TCHAR * Filename,bool bAppend,bool bAllowRead,bool bForceAllowLocal)
```

AST с фрагментами · строки 2287–2327

```
2289 Ветка препроцессора — #if LOG_ANDROID_FILE
2290   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::OpenWrite('%s')"), Filename)
2292 Объявляет — FString LocalPath;
2293 Объявляет — FString AssetPath;
2294 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2296 Объявляет — int Flags = O_CREAT;
2297 Если (!bAppend)
2299   Обновляет Flags операцией |= с O_TRUNC
2301 Если (bAllowRead)
2303   Обновляет Flags операцией |= с O_RDWR
2305 Иначе
2307   Обновляет Flags операцией |= с O_WRONLY
2310 Объявляет — FAndroidUniqueFd Handle { open(TCHAR_TO_UTF8(*LocalPath), Flags, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP) };
2311 Если (Handle.IsValid())
2313   Объявляет — FFileHandleAndroid* FileHandleAndroid = new FFileHandleAndroid(LocalPath, MoveTemp(Handle));
2314   Если (bAppend)
2316     Вызывает FileHandleAndroid->SeekFromEnd(0)
2318   Возвращает FileHandleAndroid
2320 Ветка препроцессора — #if LOG_ANDROID_FILE
2321   Операция — else { FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::OpenWrite('%s') - failed = %s"), Filename, UTF8_TO_TCHAR(strerror(errno))); }
2326 Возвращает nullptr
```

<a id="sym-1187569"></a>

## FAndroidPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2329 · function

```
bool FAndroidPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 2329–2333

```
2331 Объявляет — const bool bAllowAssets = false;
2332 Возвращает DirectoryExists(Directory, bAllowAssets)
```

<a id="sym-1187570"></a>

## FAndroidPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2335 · function

```
bool FAndroidPlatformFile::DirectoryExists(const TCHAR * Directory,bool bAllowAssets)
```

AST · строки 2335–2339

```
2337 Объявляет — const bool bForceAllowLocal = false;
2338 Возвращает DirectoryExists(Directory, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187571"></a>

## FAndroidPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2341 · function

```
bool FAndroidPlatformFile::DirectoryExists(const TCHAR * Directory,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 2341–2390

```
2343 Ветка препроцессора — #if LOG_ANDROID_FILE
2344   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s')"), Directory)
2346 Объявляет — FString LocalPath;
2347 Объявляет — FString AssetPath;
2348 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Directory, bForceAllowLocal)
2350 Объявляет — bool Found = false;
2351 Если (IsLocal(LocalPath))
2353   Ветка препроцессора — #if LOG_ANDROID_FILE
2354     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s') => Check IsLocal: '%s'"), Directory, *(LocalPath + "/"))
2356   Объявляет — struct stat FileInfo;
2357   Если (stat(TCHAR_TO_UTF8(*LocalPath), &FileInfo) != -1)
2359     Записывает в Found значение S_ISDIR(FileInfo.st_mode)
2362 Иначе
2362   Если (IsResource(AssetPath + "/"))
2364     Записывает в Found значение true
2365     Ветка препроцессора — #if LOG_ANDROID_FILE
2366       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s') => Found as resource: '%s'"), Directory, *(AssetPath + "/"))
2369   Иначе
2369     Если (bAllowAssets)
2371       Записывает в Found значение OpenExistingAssetManagerDirectory(AssetMgr, TCHAR_TO_UTF8(*AssetPath)) != nullptr
2372       Ветка препроцессора — #if LOG_ANDROID_FILE
2373         Если (Found)
2375           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s') => Found as asset: '%s'"), Directory, *(AssetPath))
2379 Ветка препроцессора — #if LOG_ANDROID_FILE
2380   Если (Found)
2382     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s') => FOUND"), Directory)
2384   Иначе
2386     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DirectoryExists('%s') => NOT"), Directory)
2389 Возвращает Found
```

<a id="sym-1187572"></a>

## FAndroidPlatformFile::CreateDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2393 · function

```
bool FAndroidPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 2393–2397

```
2395 Объявляет — const bool bForceAllowLocal = false;
2396 Возвращает CreateDirectory(Directory, bForceAllowLocal)
```

<a id="sym-1187573"></a>

## FAndroidPlatformFile::CreateDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2399 · function

```
bool FAndroidPlatformFile::CreateDirectory(const TCHAR * Directory,bool bForceAllowLocal)
```

AST · строки 2399–2414

```
2401 Ветка препроцессора — #if LOG_ANDROID_FILE
2402   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::CreateDirectory('%s')"), Directory)
2404 Объявляет — FString LocalPath;
2405 Объявляет — FString AssetPath;
2406 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Directory, bForceAllowLocal)
2407 Объявляет — uint32 mkdirperms = 0755;
2408 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2411   Записывает в mkdirperms значение 0775
2413 Возвращает (mkdir(TCHAR_TO_UTF8(*LocalPath), mkdirperms) == 0) || (errno == EEXIST)
```

<a id="sym-1187574"></a>

## FAndroidPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2417 · function

```
bool FAndroidPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 2417–2421

```
2419 Объявляет — const bool bForceAllowLocal = false;
2420 Возвращает DeleteDirectory(Directory, bForceAllowLocal)
```

<a id="sym-1187575"></a>

## FAndroidPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2423 · function

```
bool FAndroidPlatformFile::DeleteDirectory(const TCHAR * Directory,bool bForceAllowLocal)
```

AST · строки 2423–2433

```
2425 Ветка препроцессора — #if LOG_ANDROID_FILE
2426   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::DeleteDirectory('%s')"), Directory)
2428 Объявляет — FString LocalPath;
2429 Объявляет — FString AssetPath;
2430 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Directory, bForceAllowLocal)
2432 Возвращает rmdir(TCHAR_TO_UTF8(*LocalPath))
```

<a id="sym-1187576"></a>

## FAndroidPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2435 · function

```
bool FAndroidPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 2435–2439

```
2437 Объявляет — const bool bAllowAssets = false;
2438 Возвращает IterateDirectory(Directory, Visitor, bAllowAssets)
```

<a id="sym-1187577"></a>

## FAndroidPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2441 · function

```
bool FAndroidPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor,bool bAllowAssets)
```

AST · строки 2441–2445

```
2443 Объявляет — const bool bForceAllowLocal = false;
2444 Возвращает IterateDirectory(Directory, Visitor, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187578"></a>

## FAndroidPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2447 · function

```
bool FAndroidPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 2447–2476

```
2449 Объявляет — const FString DirectoryStr = Directory;
2451 Объявляет — auto InternalVisitor = [&](const FString& InLocalPath, struct dirent* InEntry) -> bool { const FString DirPath = DirectoryStr / UTF8_TO_TCHAR(InEntry->d_name); return Visitor.CallShouldVisitAndVisit(*DirPath, InEntry->d_type == DT_DIR); };
2457 Объявляет — auto InternalResourceVisitor = [&](const FString& InResourceName, bool IsDirectory) -> bool { return Visitor.CallShouldVisitAndVisit(*InResourceName, IsDirectory); };
2462 Объявляет — auto InternalAssetVisitor = [&](const char* InAssetPath) -> bool { bool isDirectory = false; AAssetDir* subdir = AAssetManager_openDir(AssetMgr, InAssetPath); if (nullptr != subdir) { isDirectory = true; AAssetDir_close(subdir); } return Visitor.CallShouldVisitAndVisit(UTF8_TO_TCHAR(InAssetPath), isDirectory); };
2475 Возвращает IterateDirectoryCommon(Directory, InternalVisitor, InternalResourceVisitor, InternalAssetVisitor, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187579"></a>

## FAndroidPlatformFile::IterateDirectory::__anon7bf089e10302

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2452 · function

```
bool FAndroidPlatformFile::IterateDirectory::__anon7bf089e10302(const FString& InLocalPath, struct dirent* InEntry)
```

Лямбда AST · строки 2452–2455

```
2451 Захват лямбды — [&]
2453 Объявляет — const FString DirPath = DirectoryStr / UTF8_TO_TCHAR(InEntry->d_name);
2454 Возвращает Visitor.CallShouldVisitAndVisit(*DirPath, InEntry->d_type == DT_DIR)
```

<a id="sym-1187580"></a>

## FAndroidPlatformFile::IterateDirectory::__anon7bf089e10402

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2458 · function

```
bool FAndroidPlatformFile::IterateDirectory::__anon7bf089e10402(const FString& InResourceName, bool IsDirectory)
```

Лямбда AST · строки 2458–2460

```
2457 Захват лямбды — [&]
2459 Возвращает Visitor.CallShouldVisitAndVisit(*InResourceName, IsDirectory)
```

<a id="sym-1187581"></a>

## FAndroidPlatformFile::IterateDirectory::__anon7bf089e10502

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2463 · function

```
bool FAndroidPlatformFile::IterateDirectory::__anon7bf089e10502(const char* InAssetPath)
```

Лямбда AST · строки 2463–2473

```
2462 Захват лямбды — [&]
2464 Объявляет — bool isDirectory = false;
2465 Объявляет — AAssetDir* subdir = AAssetManager_openDir(AssetMgr, InAssetPath);
2466 Если (nullptr != subdir)
2468   Записывает в isDirectory значение true
2469   Вызывает AAssetDir_close(subdir)
2472 Возвращает Visitor.CallShouldVisitAndVisit(UTF8_TO_TCHAR(InAssetPath), isDirectory)
```

<a id="sym-1187582"></a>

## FAndroidPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2478 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 2478–2482

```
2480 Объявляет — const bool bAllowAssets = false;
2481 Возвращает IterateDirectoryStat(Directory, Visitor, bAllowAssets)
```

<a id="sym-1187583"></a>

## FAndroidPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2484 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor,bool bAllowAssets)
```

AST · строки 2484–2488

```
2486 Объявляет — const bool bForceAllowLocal = false;
2487 Возвращает IterateDirectoryStat(Directory, Visitor, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187584"></a>

## FAndroidPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2490 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 2490–2554

```
2492 Объявляет — const FString DirectoryStr = Directory;
2494 Объявляет — auto InternalVisitor = [&](const FString& InLocalPath, struct dirent* InEntry) -> bool { const FString DirPath = DirectoryStr / UTF8_TO_TCHAR(InEntry->d_name); struct stat FileInfo; if (stat(TCHAR_TO_UTF8(*(InLocalPath / UTF8_TO_TCHAR(InEntry->d_name))), &FileInfo) != -1) { return Visitor.CallShouldVisitAndVisit(*DirPath, AndroidStatToUEFileData(FileInfo)); } return true; };
2507 Объявляет — auto InternalResourceVisitor = [&](const FString& InResourceName, bool IsDir) -> bool { return Visitor.CallShouldVisitAndVisit( *InResourceName, FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime IsDir ? -1 : ZipResource.GetEntryLength(InResourceName), // FileSize IsDir, // bIsDirectory true // bIsReadOnly ) ); };
2522 Объявляет — auto InternalAssetVisitor = [&](const char* InAssetPath) -> bool { bool isDirectory = false; AAssetDir* subdir = AAssetManager_openDir(AssetMgr, InAssetPath); if (nullptr != subdir) { isDirectory = true; AAssetDir_close(subdir); } int64 FileSize = -1; if (!isDirectory) { AAsset* file = AAssetManager_open(AssetMgr, InAssetPath, AASSET_MODE_UNKNOWN); FileSize = AAsset_getLength(file); AAssetDir_close(subdir); } return Visitor.CallShouldVisitAndVisit( UTF8_TO_TCHAR(InAssetPath), FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime FileSize, // FileSize isDirectory, // bIsDirectory true // bIsReadOnly ) ); };
2553 Возвращает IterateDirectoryCommon(Directory, InternalVisitor, InternalResourceVisitor, InternalAssetVisitor, bForceAllowLocal, bAllowAssets)
```

<a id="sym-1187585"></a>

## FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10602

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2495 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10602(const FString& InLocalPath, struct dirent* InEntry)
```

Лямбда AST · строки 2495–2505

```
2494 Захват лямбды — [&]
2496 Объявляет — const FString DirPath = DirectoryStr / UTF8_TO_TCHAR(InEntry->d_name);
2498 Объявляет — struct stat FileInfo;
2499 Если (stat(TCHAR_TO_UTF8(*(InLocalPath / UTF8_TO_TCHAR(InEntry->d_name))), &FileInfo) != -1)
2501   Возвращает Visitor.CallShouldVisitAndVisit(*DirPath, AndroidStatToUEFileData(FileInfo))
2504 Возвращает true
```

<a id="sym-1187586"></a>

## FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10702

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2508 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10702(const FString& InResourceName, bool IsDir)
```

Лямбда AST · строки 2508–2520

```
2507 Захват лямбды — [&]
2509 Возвращает Visitor.CallShouldVisitAndVisit( *InResourceName, FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime IsDir ? -1 : ZipResource.GetEntryLength(InResourceName), // FileSize IsDir, // bIsDirectory true // bIsReadOnly ) )
```

<a id="sym-1187587"></a>

## FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10802

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2523 · function

```
bool FAndroidPlatformFile::IterateDirectoryStat::__anon7bf089e10802(const char* InAssetPath)
```

Лямбда AST · строки 2523–2551

```
2522 Захват лямбды — [&]
2524 Объявляет — bool isDirectory = false;
2525 Объявляет — AAssetDir* subdir = AAssetManager_openDir(AssetMgr, InAssetPath);
2526 Если (nullptr != subdir)
2528   Записывает в isDirectory значение true
2529   Вызывает AAssetDir_close(subdir)
2532 Объявляет — int64 FileSize = -1;
2533 Если (!isDirectory)
2535   Объявляет — AAsset* file = AAssetManager_open(AssetMgr, InAssetPath, AASSET_MODE_UNKNOWN);
2536   Записывает в FileSize значение AAsset_getLength(file)
2537   Вызывает AAssetDir_close(subdir)
2540 Возвращает Visitor.CallShouldVisitAndVisit( UTF8_TO_TCHAR(InAssetPath), FFileStatData( FDateTime::MinValue(), // CreationTime FDateTime::MinValue(), // AccessTime FDateTime::MinValue(), // ModificationTime FileSize, // FileSize isDirectory, // bIsDirectory true // bIsReadOnly ) )
```

<a id="sym-1187588"></a>

## FAndroidPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2556 · function

```
bool FAndroidPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (const FString &,struct dirent *)> & Visitor,const TFunctionRef<bool (const FString &,bool)> & ResourceVisitor,const TFunctionRef<bool (const char *)> & AssetVisitor,bool bForceAllowLocal,bool bAllowAssets)
```

AST · строки 2556–2645

```
2558 Ветка препроцессора — #if LOG_ANDROID_FILE
2559   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IterateDirectory('%s')"), Directory)
2561 Объявляет — FString LocalPath;
2562 Объявляет — FString AssetPath;
2563 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Directory, bForceAllowLocal)
2565 Если (IsLocal(LocalPath))
2567   Объявляет — DIR* Handle = opendir(TCHAR_TO_UTF8(*LocalPath));
2568   Если (Handle)
2570     Объявляет — bool Result = true;
2571     Объявляет — struct dirent *Entry;
2572     Цикл с условием — while ((Entry = readdir(Handle)) != nullptr && Result == true)
2574       Если (FCString::Strcmp(UTF8_TO_TCHAR(Entry->d_name), TEXT(".")) && FCString::Strcmp(UTF8_TO_TCHAR(Entry->d_name), TEXT("..")))
2576         Ветка препроцессора — #if LOG_ANDROID_FILE
2577           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IterateDirectory('%s').. LOCAL Visit: '%s'"), Directory, *(FString(Directory) / UTF8_TO_TCHAR(Entry->d_name)))
2579         Записывает в Result значение Visitor(LocalPath, Entry)
2582     Вызывает closedir(Handle)
2583     Возвращает Result
2586 Иначе
2586   Если (IsResource(AssetPath))
2588     Объявляет — FZipUnionFile::Directory ResourceDir = ZipResource.OpenDirectory(AssetPath);
2589     Объявляет — bool Result = true;
2590     Цикл с условием — while (Result && ResourceDir.Next())
2592       Ветка препроцессора — #if LOG_ANDROID_FILE
2593         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IterateDirectory('%s').. RESOURCE Visit: '%s'"), Directory, *ResourceDir.Current.Key())
2595       Объявляет — FString ResourcePath = ResourceDir.Current.Key();
2596       Объявляет — bool IsDirectory = ResourceDir.Current.Value()->IsDirectory;
2597       Если (IsDirectory && ResourcePath.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
2599         Записывает в ResourcePath.GetCharArray()[ResourcePath.Len() - 1] значение 0
2600         Вызывает ResourcePath.TrimToNullTerminator()
2602       Записывает в Result значение ResourceVisitor(ResourcePath, IsDirectory)
2604     Возвращает Result
2606   Иначе
2606     Если (IsResource(AssetPath + "/"))
2608       Объявляет — FZipUnionFile::Directory ResourceDir = ZipResource.OpenDirectory(AssetPath + "/");
2609       Объявляет — bool Result = true;
2610       Цикл с условием — while (Result && ResourceDir.Next())
2612         Ветка препроцессора — #if LOG_ANDROID_FILE
2613           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IterateDirectory('%s').. RESOURCE/ Visit: '%s'"), Directory, *ResourceDir.Current.Key())
2615         Объявляет — FString ResourcePath = ResourceDir.Current.Key();
2616         Объявляет — bool IsDirectory = ResourceDir.Current.Value()->IsDirectory;
2617         Если (IsDirectory && ResourcePath.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
2619           Записывает в ResourcePath.GetCharArray()[ResourcePath.Len() - 1] значение 0
2620           Вызывает ResourcePath.TrimToNullTerminator()
2622         Записывает в Result значение ResourceVisitor(ResourcePath, IsDirectory)
2624       Возвращает Result
2626     Иначе
2626       Если (bAllowAssets)
2628         Объявляет — AAssetDir * dir = AAssetManager_openDir(AssetMgr, TCHAR_TO_UTF8(*AssetPath));
2629         Если (LIKELY(nullptr != dir))
2631           Объявляет — bool Result = true;
2632           Объявляет — const char * fileName = nullptr;
2633           Цикл с условием — while ((fileName = AAssetDir_getNextFileName(dir)) != nullptr && Result == true)
2635             Ветка препроцессора — #if LOG_ANDROID_FILE
2636               Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::IterateDirectory('%s').. ASSET Visit: '%s'"), Directory, UTF8_TO_TCHAR(fileName))
2638             Записывает в Result значение AssetVisitor(fileName)
2640           Вызывает AAssetDir_close(dir)
2641           Возвращает Result
2644 Возвращает false
```

<a id="sym-1187589"></a>

## FAndroidPlatformFile::GetAssetManager

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2648 · function

```
jobject FAndroidPlatformFile::GetAssetManager()
```

Возвращает результат AndroidJNI_GetJavaAssetManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2648–2651

```
2650 Возвращает AndroidJNI_GetJavaAssetManager()
```

<a id="sym-1187590"></a>

## FAndroidPlatformFile::IsAsset

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2654 · function

```
bool FAndroidPlatformFile::IsAsset(const TCHAR * Filename)
```

AST · строки 2654–2677

```
2656 Ветка препроцессора — #if LOG_ANDROID_FILE
2657   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileIsAsset('%s')"), Filename)
2659 Объявляет — FString LocalPath;
2660 Объявляет — FString AssetPath;
2661 Объявляет — const bool bForceAllowLocal = true;
2662 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2664 Если (IsLocal(LocalPath))
2666   Возвращает false
2668 Иначе
2668   Если (IsResource(AssetPath))
2670     Возвращает ZipResource.GetEntryAsset(AssetPath) != nullptr
2672   Иначе
2672     Если (IsAsset(AssetPath))
2674       Возвращает true
2676 Возвращает false
```

<a id="sym-1187591"></a>

## FAndroidPlatformFile::FileStartOffset

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2679 · function

```
int64 FAndroidPlatformFile::FileStartOffset(const TCHAR * Filename)
```

AST · строки 2679–2714

```
2681 Ветка препроцессора — #if LOG_ANDROID_FILE
2682   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileStartOffset('%s')"), Filename)
2684 Объявляет — FString LocalPath;
2685 Объявляет — FString AssetPath;
2686 Объявляет — const bool bForceAllowLocal = true;
2687 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2689 Если (IsLocal(LocalPath))
2691   Возвращает 0
2693 Иначе
2693   Если (IsResource(AssetPath))
2695     Возвращает ZipResource.GetEntry(AssetPath).File->Start
2697   Иначе
2697     Если (IsAsset(AssetPath))
2699       Объявляет — AAsset * file = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*AssetPath), AASSET_MODE_UNKNOWN);
2700       Если (nullptr != file)
2702         Объявляет — off_t start = -1;
2703         Объявляет — off_t length = -1;
2704         Объявляет — int handle = AAsset_openFileDescriptor(file, &start, &length);
2705         Если (handle != -1)
2707           Вызывает close(handle)
2709         Вызывает AAsset_close(file)
2710         Возвращает start
2713 Возвращает -1
```

<a id="sym-1187592"></a>

## FAndroidPlatformFile::FileRootPath

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2716 · function

```
FString FAndroidPlatformFile::FileRootPath(const TCHAR * Filename)
```

AST · строки 2716–2739

```
2718 Ветка препроцессора — #if LOG_ANDROID_FILE
2719   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::FileRootPath('%s')"), Filename)
2721 Объявляет — FString LocalPath;
2722 Объявляет — FString AssetPath;
2723 Объявляет — const bool bForceAllowLocal = true;
2724 Вызывает PathToAndroidPaths(LocalPath, AssetPath, Filename, bForceAllowLocal)
2726 Если (IsLocal(LocalPath))
2728   Возвращает LocalPath
2730 Иначе
2730   Если (IsResource(AssetPath))
2732     Возвращает ZipResource.GetEntryRootPath(AssetPath)
2734   Иначе
2734     Если (IsAsset(AssetPath))
2736       Возвращает AssetPath
2738 Возвращает ""
```

<a id="sym-1187593"></a>

## FAndroidPlatformFile::NormalizePath

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2743 · function

```
FString FAndroidPlatformFile::NormalizePath(const TCHAR * Path)
```

AST · строки 2743–2754

```
2745 Объявляет — FString Result(Path);
2746 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
2750 Вызывает Result.ReplaceInline(TEXT("//"), TEXT("/"), ESearchCase::CaseSensitive)
2752 Вызывает Result.ReplaceInline(TEXT("/./"), TEXT("/"), ESearchCase::CaseSensitive)
2753 Возвращает Result
```

<a id="sym-1187594"></a>

## FAndroidPlatformFile::PathToAndroidPaths

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2756 · function

```
void FAndroidPlatformFile::PathToAndroidPaths(FString & LocalPath,FString & AssetPath,const TCHAR * Path,bool bForceAllowLocal)
```

AST с фрагментами · строки 2756–2810

```
2758 Вызывает LocalPath.Empty()
2759 Вызывает AssetPath.Empty()
2761 Объявляет — FString AndroidPath = NormalizePath(Path);
2762 Ветка препроцессора — #if LOG_ANDROID_FILE
2763   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::PathToAndroidPaths('%s') => AndroidPath = '%s'"), Path, *AndroidPath)
2765 Если (!AndroidPath.IsEmpty())
2770   Если ( #if ANDROID_DISALLOW_LOCAL_FILESYSTEM (bForceAllowLocal && AndroidPath.StartsWith(TEXT("/"), ESearchCase::CaseSensitive)) || #else AndroidPath.StartsWith(TEXT("/"), ESearchCase::CaseSensitive) || #endif AndroidPath.StartsWith(GFontPathBase) || AndroidPath.StartsWith(TEXT("/system/etc/")) || AndroidPath.StartsWith(GInternalFilePath.Left(AndroidPath.Len())) || AndroidPath.StartsWith(GExternalFilePath.Left(AndroidPath.Len())))
2782     Записывает в LocalPath значение AndroidPath
2783     Записывает в AssetPath значение AndroidPath
2785   Иначе
2787     Цикл с условием — while (AndroidPath.StartsWith(TEXT("../"), ESearchCase::CaseSensitive))
2789       Вызывает AndroidPath.RightChopInline(3, EAllowShrinking::No)
2791     Вызывает AndroidPath.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
2792     Если (AndroidPath.Equals(TEXT(".."), ESearchCase::CaseSensitive))
2794       Записывает в AndroidPath значение TEXT("")
2798     Объявляет — static FString BasePath = GetFileBasePath();
2799     Записывает в LocalPath значение BasePath + AndroidPath
2802     Записывает в AssetPath значение AndroidPath
2806 Ветка препроцессора — #if LOG_ANDROID_FILE
2807   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::PathToAndroidPaths('%s') => LocalPath = '%s'"), Path, *LocalPath)
2808   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformFile::PathToAndroidPaths('%s') => AssetPath = '%s'"), Path, *AssetPath)
```

<a id="sym-1187595"></a>

## FAndroidPlatformFile::IsLocal

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2812 · function

```
bool FAndroidPlatformFile::IsLocal(const FString & LocalPath)
```

AST · строки 2812–2815

```
2814 Возвращает !LocalPath.IsEmpty() && access(TCHAR_TO_UTF8(*LocalPath), F_OK) == 0
```

<a id="sym-1187596"></a>

## FAndroidPlatformFile::IsAsset

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2817 · function

```
bool FAndroidPlatformFile::IsAsset(const FString & AssetPath)
```

AST · строки 2817–2826

```
2819 Объявляет — AAsset * file = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*AssetPath), AASSET_MODE_UNKNOWN);
2820 Если (nullptr != file)
2822   Вызывает AAsset_close(file)
2823   Возвращает true
2825 Возвращает false
```

<a id="sym-1187597"></a>

## FAndroidPlatformFile::IsResource

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2828 · function

```
bool FAndroidPlatformFile::IsResource(const FString & ResourcePath)
```

Возвращает результат ZipResource.HasEntry с аргументами ResourcePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2828–2831

```
2830 Возвращает ZipResource.HasEntry(ResourcePath)
```

<a id="sym-1187598"></a>

## FAndroidPlatformFile::FMountOBBVisitor::FMountOBBVisitor

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2838 · function

```
FAndroidPlatformFile::FMountOBBVisitor::FMountOBBVisitor(FAndroidPlatformFile & APF)
```

AST · строки 2838–2841

```
2839 Инициализирует — : AndroidPlatformFile(APF)
2840 Пустое тело функции.
```

<a id="sym-1187599"></a>

## FAndroidPlatformFile::FMountOBBVisitor::~FMountOBBVisitor

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2843 · function

```
FAndroidPlatformFile::FMountOBBVisitor::~FMountOBBVisitor()
```

AST · строки 2843–2845

```
2844 Пустое тело функции.
```

<a id="sym-1187600"></a>

## FAndroidPlatformFile::FMountOBBVisitor::Visit

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2847 · function

```
bool FAndroidPlatformFile::FMountOBBVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 2847–2856

```
2849 Если (FString(FilenameOrDirectory).EndsWith(TEXT(".obb")) || FString(FilenameOrDirectory).EndsWith(TEXT(".obb.png")))
2853   Вызывает AndroidPlatformFile.MountOBB(FilenameOrDirectory)
2855 Возвращает true
```

<a id="sym-1187601"></a>

## FAndroidPlatformFile::MountOBB

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2859 · function

```
void FAndroidPlatformFile::MountOBB(const TCHAR * Filename)
```

AST · строки 2859–2868

```
2861 Объявляет — const bool bForceAllowLocal = true;
2862 Объявляет — const bool bAllowWrite = false;
2864 Объявляет — FFileHandleAndroid* File = static_cast<FFileHandleAndroid*>(OpenReadInternal(Filename, bForceAllowLocal, bAllowWrite));
2865 Вызывает check(nullptr != File)
2866 Вызывает ZipResource.AddPatchFile(MakeShareable(File))
2867 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mounted OBB '%s'"), Filename)
```

<a id="sym-1187602"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2874 · function

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_FILE
```

Возвращает результат FAndroidPlatformFile::GetPlatformPhysical без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2874–2877

```
2876 Возвращает FAndroidPlatformFile::GetPlatformPhysical()
```

<a id="sym-1187603"></a>

## IAndroidPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2879 · function

```
IAndroidPlatformFile & IAndroidPlatformFile::GetPlatformPhysical()
```

Возвращает результат FAndroidPlatformFile::GetPlatformPhysical без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2879–2882

```
2881 Возвращает FAndroidPlatformFile::GetPlatformPhysical()
```

<a id="sym-1187604"></a>

## IAndroidPlatformFile::GetOverrideLogDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2884 · function

```
const FString * IAndroidPlatformFile::GetOverrideLogDirectory()
```

Возвращает результат FAndroidPlatformFile::GetOverrideLogDirectory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2884–2887

```
2886 Возвращает FAndroidPlatformFile::GetOverrideLogDirectory()
```

<a id="sym-1187605"></a>

## IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2889 · function

```
FString IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

Возвращает результат AndroidRelativeToAbsolutePath с аргументами false, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2889–2892

```
2891 Возвращает AndroidRelativeToAbsolutePath(false, Filename)
```

<a id="sym-1187606"></a>

## IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Private/Android/AndroidPlatformFile.cpp, строка 2894 · function

```
FString IAndroidPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Возвращает результат AndroidRelativeToAbsolutePath с аргументами false, Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2894–2897

```
2896 Возвращает AndroidRelativeToAbsolutePath(false, Filename)
```

<a id="sym-1187607"></a>

## UE::HAL::Private::SecondsToTimeSpec

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.cpp, строка 16 · function

```
const struct timespec * UE::HAL::Private::SecondsToTimeSpec(double Seconds,struct timespec & OutTime)
```

AST · строки 16–26

```
18 Если (Seconds != std::numeric_limits<double>::infinity())
20   Объявляет — const double TotalSec = Seconds >= 0.0 ? Seconds : 0.0;
21   Записывает в OutTime.tv_sec значение time_t(TotalSec)
22   Записывает в OutTime.tv_nsec значение long((TotalSec - double(OutTime.tv_sec)) * 1e9)
23   Возвращает &OutTime
25 Возвращает nullptr
```

<a id="sym-1187608"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.cpp, строка 28 · function

```
FORCENOINLINE void UE::HAL::Private::FAndroidManualResetEvent::WaitSlow()
```

AST · строки 28–40

```
30 Объявляет — LowLevelTasks::FOversubscriptionScope _;
32 Цикл — for (;;)
34   Если (State.load(std::memory_order_acquire))
36     Завершает вызов без значения
38   Вызывает syscall(SYS_futex, &State, FUTEX_WAIT_PRIVATE, 0, nullptr, nullptr, 0)
```

<a id="sym-1187609"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.cpp, строка 42 · function

```
FORCENOINLINE bool UE::HAL::Private::FAndroidManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

AST · строки 42–68

```
44 Если (State.load(std::memory_order_acquire))
46   Возвращает true
49 Объявляет — LowLevelTasks::FOversubscriptionScope _(WaitTime > FMonotonicTimeSpan::Zero());
50 Объявляет — struct timespec WaitTimeSpec;
51 Объявляет — const struct timespec* WaitTimeSpecPtr = SecondsToTimeSpec(WaitTime.ToSeconds(), WaitTimeSpec);
54 Если (syscall(SYS_futex, &State, FUTEX_WAIT_PRIVATE, 0, WaitTimeSpecPtr, nullptr, 0) == -1 && errno == ETIMEDOUT)
56   Возвращает false
59 Если (LIKELY(State.load(std::memory_order_acquire)))
61   Возвращает true
67 Возвращает WaitUntilSlow(FMonotonicTimePoint::Now() + WaitTime)
```

<a id="sym-1187610"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.cpp, строка 70 · function

```
FORCENOINLINE bool UE::HAL::Private::FAndroidManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

AST · строки 70–89

```
72 Объявляет — LowLevelTasks::FOversubscriptionScope _;
73 Объявляет — struct timespec WaitTimeSpec;
74 Объявляет — const struct timespec* WaitTimeSpecPtr = SecondsToTimeSpec(WaitTime.ToSeconds(), WaitTimeSpec);
76 Цикл — for (;;)
78   Если (State.load(std::memory_order_acquire))
80     Возвращает true
84   Если (syscall(SYS_futex, &State, FUTEX_WAIT_BITSET_PRIVATE, 0, WaitTimeSpecPtr, nullptr, FUTEX_BITSET_MATCH_ANY) == -1 && errno == ETIMEDOUT)
86     Возвращает false
```

<a id="sym-1187611"></a>

## UE::HAL::Private::FAndroidManualResetEvent::Notify

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.cpp, строка 91 · function

```
void UE::HAL::Private::FAndroidManualResetEvent::Notify()
```

AST · строки 91–97

```
93 Если (State.exchange(1, std::memory_order_release) == 0)
95   Вызывает syscall(SYS_futex, &State, FUTEX_WAKE_PRIVATE, INT_MAX, nullptr, nullptr, 0)
```

<a id="sym-1187612"></a>

## UE::HAL::Private::FAndroidManualResetEvent::FAndroidManualResetEvent

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 17 · prototype

```
UE::HAL::Private::FAndroidManualResetEvent::FAndroidManualResetEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1187613"></a>

## UE::HAL::Private::FAndroidManualResetEvent::FAndroidManualResetEvent

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 18 · prototype

```
UE::HAL::Private::FAndroidManualResetEvent::FAndroidManualResetEvent(const FAndroidManualResetEvent &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1187614"></a>

## UE::HAL::Private::FAndroidManualResetEvent::operator =

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 19 · prototype

```
FAndroidManualResetEvent & UE::HAL::Private::FAndroidManualResetEvent::operator =(const FAndroidManualResetEvent &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1187615"></a>

## UE::HAL::Private::FAndroidManualResetEvent::Reset

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 21 · function

```
void UE::HAL::Private::FAndroidManualResetEvent::Reset()
```

Передаёт управление State.store с аргументами 0, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает State.store(0, std::memory_order_relaxed)
```

<a id="sym-1187616"></a>

## UE::HAL::Private::FAndroidManualResetEvent::Poll

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 26 · function

```
bool UE::HAL::Private::FAndroidManualResetEvent::Poll()
```

AST · строки 26–29

```
28 Возвращает !!State.load(std::memory_order_acquire)
```

<a id="sym-1187617"></a>

## UE::HAL::Private::FAndroidManualResetEvent::Wait

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 31 · function

```
void UE::HAL::Private::FAndroidManualResetEvent::Wait()
```

AST · строки 31–37

```
33 Если (!State.load(std::memory_order_acquire))
35   Вызывает WaitSlow()
```

<a id="sym-1187618"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitFor

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 39 · function

```
bool UE::HAL::Private::FAndroidManualResetEvent::WaitFor(FMonotonicTimeSpan WaitTime)
```

AST · строки 39–42

```
41 Возвращает State.load(std::memory_order_acquire) || WaitForSlow(WaitTime)
```

<a id="sym-1187619"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitUntil

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 44 · function

```
bool UE::HAL::Private::FAndroidManualResetEvent::WaitUntil(FMonotonicTimePoint WaitTime)
```

AST · строки 44–47

```
46 Возвращает State.load(std::memory_order_acquire) || WaitUntilSlow(WaitTime)
```

<a id="sym-1187620"></a>

## UE::HAL::Private::FAndroidManualResetEvent::Notify

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 49 · prototype

```
void UE::HAL::Private::FAndroidManualResetEvent::Notify()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187611)

<a id="sym-1187621"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 52 · prototype

```
void UE::HAL::Private::FAndroidManualResetEvent::WaitSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1188.md#sym-1187617)

<a id="sym-1187622"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 53 · prototype

```
bool UE::HAL::Private::FAndroidManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187623"></a>

## UE::HAL::Private::FAndroidManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Android/AndroidPlatformManualResetEvent.h, строка 54 · prototype

```
bool UE::HAL::Private::FAndroidManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-1188.md#sym-1187609)

<a id="sym-1187624"></a>

## GetNativeHeapAllocatedSize

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 38 · function

```
int64 GetNativeHeapAllocatedSize()
```

AST · строки 38–60

```
40 Объявляет — int64 AllocatedSize = 0;
41 Ветка препроцессора — #if 0 // TODO: this works but sometimes crashes?
42   Объявляет — JNIEnv* Env = NULL;
43   Вызывает GJavaVM->GetEnv((void **)&Env, JNI_CURRENT_VERSION)
44   Объявляет — jint AttachThreadResult = GJavaVM->AttachCurrentThread(&Env, NULL);
46   Если (AttachThreadResult != JNI_ERR)
48     Объявляет — jclass Class = Env->FindClass("android/os/Debug");
49     Если (Class)
51       Объявляет — jmethodID MethodID = Env->GetStaticMethodID(Class, "getNativeHeapAllocatedSize", "()J");
52       Если (MethodID)
54         Записывает в AllocatedSize значение Env->CallStaticLongMethod(Class, MethodID)
59 Возвращает AllocatedSize
```

<a id="sym-1187625"></a>

## SetMmapName

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 72 · function

```
void SetMmapName(const void * Ptr,const size_t Size,const char * Name)
```

Передаёт управление prctl с аргументами PR_SET_VMA, PR_SET_VMA_ANON_NAME, Ptr, Size, Name. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает prctl(PR_SET_VMA, PR_SET_VMA_ANON_NAME, Ptr, Size, Name)
```

<a id="sym-1187626"></a>

## SetMmapName

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 77 · function

```
void SetMmapName(const void *,const size_t,const char *)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1187627"></a>

## FAndroidPlatformMemory::Init

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 80 · function

```
void FAndroidPlatformMemory::Init()
```

AST · строки 80–101

```
84 Объявляет — static bool bInitDone = false;
85 Если (bInitDone)
86   Завершает вызов без значения
87 Записывает в bInitDone значение true
90 Вызывает FGenericPlatformMemory::Init()
92 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
93 Объявляет — FPlatformMemoryStats MemoryStats = GetStats();
94 Вызывает UE_LOGF(LogInit, Log, "Memory total: Physical=%.2fMB (%dGB approx) Available=%.2fMB PageSize=%.1fKB", float((double)MemoryConstants.TotalPhysical/1024.0/1024.0), MemoryConstants.TotalPhysicalGB, float((double)MemoryStats.AvailablePhysical/1024.0/1024.0), float((double)MemoryConstants.PageSize/1024.0) )
100 Вызывает UE_LOGF(LogInit, Log, " - VirtualMemoryAllocator pools will grow at scale %g", GVMAPoolScale)
```

<a id="sym-1187628"></a>

## AndroidPlatformMemory::GetBytesFromStatusLine

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 112 · function

```
uint64 AndroidPlatformMemory::GetBytesFromStatusLine(char * Line)
```

AST · строки 112–146

```
114 Вызывает check(Line)
115 Объявляет — int Len = strlen(Line);
118 Объявляет — const int kSuffixLength = 4;
119 Если (Len <= kSuffixLength)
121   Возвращает 0
125 Объявляет — char * Suffix = &Line[Len - kSuffixLength];
126 Если (strcmp(Suffix, " kB\n") != 0)
129   Возвращает 0
133 Записывает в *Suffix значение 0
136 Цикл — for (const char * NumberBegin = Suffix; NumberBegin >= Line; --NumberBegin)
138   Если (*NumberBegin == ' ')
140     Возвращает static_cast< uint64 >(atol(NumberBegin + 1)) * 1024ULL
145 Возвращает 0
```

<a id="sym-1187629"></a>

## AndroidPlatformMemory::SendMemoryWarningContext

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 149 · function

```
void AndroidPlatformMemory::SendMemoryWarningContext()
```

AST · строки 149–168

```
151 Если (FTaskGraphInterface::IsRunning())
154   Вызывает AsyncTask(ENamedThreads::GameThread, [AndroidMemoryWarningContext = GAndroidMemoryWarningContext]() { if (GMemoryWarningHandler) { // note that we may also call this when recovering from low memory conditions. (i.e. not in low memory state.) GMemoryWarningHandler(AndroidMemoryWarningContext); } })
163 Иначе
165   Объявляет — const FAndroidMemoryWarningContext& Context = GAndroidMemoryWarningContext;
166   Вызывает UE_LOGF(LogAndroid, Warning, "Not calling memory warning handler, received too early. Last Trim Memory State: %d", (int)Context.LastTrimMemoryState)
```

<a id="sym-1187630"></a>

## AndroidPlatformMemory::SendMemoryWarningContext::__anon12a37ada0102

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 155 · function

```
AndroidPlatformMemory::SendMemoryWarningContext::__anon12a37ada0102()
```

Лямбда AST · строки 155–161

```
154 Захват лямбды — [AndroidMemoryWarningContext = GAndroidMemoryWarningContext]
156 Если (GMemoryWarningHandler)
159   Вызывает GMemoryWarningHandler(AndroidMemoryWarningContext)
```

<a id="sym-1187631"></a>

## AndroidThunkCpp_GetMetaDataInt

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 171 · prototype

```
int32 AndroidThunkCpp_GetMetaDataInt(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187632"></a>

## GetPss

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 174 · function

```
bool GetPss(uint64 & PSSOUT,uint64 & SwapPSSOUT)
```

AST · строки 174–204

```
176 Записывает в PSSOUT значение 0
177 Записывает в SwapPSSOUT значение 0
178 Объявляет — int FieldsSetSuccessfully = 0;
180 Если (FILE* SmapsRollup = fopen("/proc/self/smaps_rollup", "r"))
182   Тело цикла — do
184     Объявляет — char LineBuffer[256] = { 0 };
185     Объявляет — char* Line = fgets(LineBuffer, UE_ARRAY_COUNT(LineBuffer), SmapsRollup);
186     Если (Line == nullptr)
188       Выходит из ближайшего цикла или switch — break;
190     Если (strstr(Line, "SwapPss:") == Line)
192       Записывает в SwapPSSOUT значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
193       Операция — ++FieldsSetSuccessfully
195     Иначе
195       Если (strstr(Line, "Pss:") == Line)
197         Записывает в PSSOUT значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
198         Операция — ++FieldsSetSuccessfully
182   Условие продолжения — (FieldsSetSuccessfully < 2)
201   Вызывает fclose(SmapsRollup)
203 Возвращает FieldsSetSuccessfully == 2
```

<a id="sym-1187633"></a>

## FAndroidPlatformMemory::GetStats

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 206 · function

```
FPlatformMemoryStats FAndroidPlatformMemory::GetStats()
```

AST · строки 206–327

```
208 Объявляет — FPlatformMemoryStats MemoryStats;
213 Если (FILE* FileGlobalMemStats = fopen("/proc/meminfo", "r"))
215   Объявляет — int FieldsSetSuccessfully = 0;
216   Объявляет — uint64 MemFree = 0, Cached = 0;
217   Тело цикла — do
219     Объявляет — char LineBuffer[256] = { 0 };
220     Объявляет — char *Line = fgets(LineBuffer, UE_ARRAY_COUNT(LineBuffer), FileGlobalMemStats);
221     Если (Line == nullptr)
223       Выходит из ближайшего цикла или switch — break;
227     Если (strstr(Line, "MemAvailable:") == Line)
229       Записывает в MemoryStats.AvailablePhysical значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
230       Операция — ++FieldsSetSuccessfully
232     Иначе
232       Если (strstr(Line, "SwapFree:") == Line)
234         Записывает в MemoryStats.AvailableVirtual значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
235         Операция — ++FieldsSetSuccessfully
237       Иначе
237         Если (strstr(Line, "MemFree:") == Line)
239           Записывает в MemFree значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
240           Операция — ++FieldsSetSuccessfully
242         Иначе
242           Если (strstr(Line, "Cached:") == Line)
244             Записывает в Cached значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
245             Операция — ++FieldsSetSuccessfully
217   Условие продолжения — (FieldsSetSuccessfully < 4)
250   Если (MemoryStats.AvailablePhysical == 0)
252     Записывает в MemoryStats.AvailablePhysical значение FMath::Min(MemFree + Cached, MemoryStats.TotalPhysical)
255   Вызывает fclose(FileGlobalMemStats)
259 Если (FILE* ProcMemStats = fopen("/proc/self/status", "r"))
261   Объявляет — int FieldsSetSuccessfully = 0;
262   Тело цикла — do
264     Объявляет — char LineBuffer[256] = { 0 };
265     Объявляет — char *Line = fgets(LineBuffer, UE_ARRAY_COUNT(LineBuffer), ProcMemStats);
266     Если (Line == nullptr)
268       Выходит из ближайшего цикла или switch — break;
271     Если (strstr(Line, "VmPeak:") == Line)
273       Записывает в MemoryStats.PeakUsedVirtual значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
274       Операция — ++FieldsSetSuccessfully
276     Иначе
276       Если (strstr(Line, "VmSize:") == Line)
278         Записывает в MemoryStats.UsedVirtual значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
279         Операция — ++FieldsSetSuccessfully
281       Иначе
281         Если (strstr(Line, "VmHWM:") == Line)
283           Записывает в MemoryStats.PeakUsedPhysical значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
284           Операция — ++FieldsSetSuccessfully
286         Иначе
286           Если (strstr(Line, "VmRSS:") == Line)
288             Записывает в MemoryStats.UsedPhysical значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
289             Записывает в MemoryStats.VMRss значение MemoryStats.UsedPhysical
290             Операция — ++FieldsSetSuccessfully
292           Иначе
292             Если (strstr(Line, "RssFile:") == Line)
294               Записывает в MemoryStats.RssFile значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
295               Операция — ++FieldsSetSuccessfully
297             Иначе
297               Если (strstr(Line, "VmSwap:") == Line)
299                 Записывает в MemoryStats.VMSwap значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
300                 Операция — ++FieldsSetSuccessfully
262   Условие продолжения — (FieldsSetSuccessfully < 6)
304   Вызывает fclose(ProcMemStats)
307 Если (GAndroidAddSwapToTotalPhysical)
309   Обновляет MemoryStats.UsedPhysical операцией += с MemoryStats.VMSwap
314 Записывает в MemoryStats.PeakUsedVirtual значение FMath::Max(MemoryStats.PeakUsedVirtual, MemoryStats.UsedVirtual)
315 Записывает в MemoryStats.PeakUsedPhysical значение FMath::Max(MemoryStats.PeakUsedPhysical, MemoryStats.UsedPhysical)
318 Ветка препроцессора — #if USE_ANDROID_JNI
320   Если (GJavaVM && FAndroidMisc::GetAndroidBuildVersion() < 29)
322     Записывает в MemoryStats.UsedPhysical значение static_cast<uint64>(AndroidThunkCpp_GetMetaDataInt(TEXT("unreal.getUsedMemory"))) * 1024ULL
326 Возвращает MemoryStats
```

<a id="sym-1187634"></a>

## FPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 329 · function

```
FGenericPlatformMemoryStats::EMemoryPressureStatus FPlatformMemoryStats::GetMemoryPressureStatus() const
```

AST · строки 329–353

```
332 Объявляет — auto AndroidTRIMToMemPressureStatus = [](FAndroidPlatformMemory::ETrimValues LastTrimMemoryState) { switch (LastTrimMemoryState) { case FAndroidPlatformMemory::ETrimValues::Running_Critical: return FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical; case FAndroidPlatformMemory::ETrimValues::Unknown: return FGenericPlatformMemoryStats::EMemoryPressureStatus::Unknown; case FAndroidPlatformMemory::ETrimValues::Complete: case FAndroidPlatformMemory::ETrimValues::Running_Low: return FGenericPlatformMemoryStats::EMemoryPressureStatus::Warning; case FAndroidPlatformMemory::ETrimValues::Moderate: case FAndroidPlatformMemory::ETrimValues::Background: case FAndroidPlatformMemory::ETrimValues::UI_Hidden: case FAndroidPlatformMemory::ETrimValues::Running_Moderate: default: return FGenericPlatformMemoryStats::EMemoryPressureStatus::Nominal; } };
352 Возвращает AndroidTRIMToMemPressureStatus(AndroidPlatformMemory::GAndroidMemoryWarningContext.LastTrimMemoryState)
```

<a id="sym-1187635"></a>

## FPlatformMemoryStats::GetMemoryPressureStatus::__anon12a37ada0202

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 333 · function

```
FPlatformMemoryStats::GetMemoryPressureStatus::__anon12a37ada0202(FAndroidPlatformMemory::ETrimValues LastTrimMemoryState)
```

Лямбда AST · строки 333–350

```
332 Захват лямбды — []
334 Выбор ветви — switch (LastTrimMemoryState)
336   Ветка FAndroidPlatformMemory::ETrimValues::Running_Critical
337     Возвращает FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical
338   Ветка FAndroidPlatformMemory::ETrimValues::Unknown
339     Возвращает FGenericPlatformMemoryStats::EMemoryPressureStatus::Unknown
340   Ветка FAndroidPlatformMemory::ETrimValues::Complete
341   Ветка FAndroidPlatformMemory::ETrimValues::Running_Low
342     Возвращает FGenericPlatformMemoryStats::EMemoryPressureStatus::Warning
343   Ветка FAndroidPlatformMemory::ETrimValues::Moderate
344   Ветка FAndroidPlatformMemory::ETrimValues::Background
345   Ветка FAndroidPlatformMemory::ETrimValues::UI_Hidden
346   Ветка FAndroidPlatformMemory::ETrimValues::Running_Moderate
347   Ветка default
348     Возвращает FGenericPlatformMemoryStats::EMemoryPressureStatus::Nominal
```

<a id="sym-1187636"></a>

## FAndroidPlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 355 · function

```
uint64 FAndroidPlatformMemory::GetMemoryUsedFast()
```

AST · строки 355–400

```
358 Ветка препроцессора — #if USE_ANDROID_JNI
360   Если (GJavaVM && FAndroidMisc::GetAndroidBuildVersion() < 29)
362     Возвращает static_cast<uint64>(AndroidThunkCpp_GetMetaDataInt(TEXT("unreal.getUsedMemory"))) * 1024ULL
366 Объявляет — uint64 VMRSS = 0;
367 Объявляет — uint64 VMSwap = 0;
369 Если (FILE* ProcMemStats = fopen("/proc/self/status", "r"))
371   Объявляет — int LinesToFind = GAndroidAddSwapToTotalPhysical ? 2 : 1;
372   Цикл с условием — while (1)
374     Объявляет — char LineBuffer[256] = { 0 };
375     Объявляет — char *Line = fgets(LineBuffer, UE_ARRAY_COUNT(LineBuffer), ProcMemStats);
376     Если (Line == nullptr)
378       Выходит из ближайшего цикла или switch — break;
380     Иначе
380       Если (strstr(Line, "VmRSS:") == Line)
382         Записывает в VMRSS значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
383         Операция — LinesToFind--
385       Иначе
385         Если (GAndroidAddSwapToTotalPhysical && strstr(Line, "VmSwap:") == Line)
387           Записывает в VMSwap значение AndroidPlatformMemory::GetBytesFromStatusLine(Line)
388           Операция — LinesToFind--
391     Если (LinesToFind == 0)
393       Выходит из ближайшего цикла или switch — break;
396   Вызывает fclose(ProcMemStats)
399 Возвращает VMRSS + VMSwap
```

<a id="sym-1187637"></a>

## FAndroidPlatformMemory::UpdateOSMemoryStatus

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 403 · function

```
void FAndroidPlatformMemory::UpdateOSMemoryStatus(EOSMemoryStatusCategory OSMemoryStatusCategory,int Value)
```

AST · строки 403–415

```
405 Выбор ветви — switch (OSMemoryStatusCategory)
407   Ветка EOSMemoryStatusCategory::OSTrim
408     Записывает в AndroidPlatformMemory::GAndroidMemoryWarningContext.LastTrimMemoryState значение (FAndroidPlatformMemory::ETrimValues)Value
409     Выходит из ближайшего цикла или switch — break;
410   Ветка default
411     Вызывает checkNoEntry()
414 Вызывает AndroidPlatformMemory::SendMemoryWarningContext()
```

<a id="sym-1187638"></a>

## FAndroidPlatformMemory::GetConstants

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 417 · function

```
const FPlatformMemoryConstants & FAndroidPlatformMemory::GetConstants()
```

Границы Ctags · строки 417–447

```
419 Объявляет — static FPlatformMemoryConstants MemoryConstants;
421 Если (MemoryConstants.TotalPhysical == 0)
424   Объявляет — struct sysinfo SysInfo;
425   Объявляет — unsigned long long MaxPhysicalRAMBytes = 0;
426   Объявляет — unsigned long long MaxVirtualRAMBytes = 0;
428   Если (0 == sysinfo(&SysInfo))
430     Записывает в MaxPhysicalRAMBytes значение static_cast< unsigned long long >(SysInfo.mem_unit) * static_cast< unsigned long long >(SysInfo.totalram)
431     Записывает в MaxVirtualRAMBytes значение MaxPhysicalRAMBytes + static_cast< unsigned long long >(SysInfo.mem_unit) * static_cast< unsigned long long >(SysInfo.totalswap)
436   Записывает в MemoryConstants.TotalPhysical значение MaxPhysicalRAMBytes
437   Записывает в MemoryConstants.TotalVirtual значение MaxVirtualRAMBytes
438   Записывает в MemoryConstants.TotalPhysicalGB значение (MemoryConstants.TotalPhysical + 1024 * 1024 * 1024 - 1) / 1024 / 1024 / 1024
439   Записывает в MemoryConstants.PageSize значение sysconf(_SC_PAGESIZE)
440   Записывает в MemoryConstants.BinnedPageSize значение FMath::Max((SIZE_T)65536, MemoryConstants.PageSize)
441   Записывает в MemoryConstants.BinnedAllocationGranularity значение MemoryConstants.PageSize
442   Записывает в MemoryConstants.OsAllocationGranularity значение MemoryConstants.PageSize
443   Записывает в MemoryConstants.AddressLimit значение FPlatformMath::RoundUpToPowerOfTwo64(MemoryConstants.TotalPhysical)
446 Возвращает MemoryConstants
```

<a id="sym-1187639"></a>

## FAndroidPlatformMemory::GetMemorySizeBucket

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 449 · function

```
EPlatformMemorySizeBucket FAndroidPlatformMemory::GetMemorySizeBucket()
```

Возвращает результат FGenericPlatformMemory::GetMemorySizeBucket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–454

```
453 Возвращает FGenericPlatformMemory::GetMemorySizeBucket()
```

<a id="sym-1187640"></a>

## FAndroidPlatformMemory::BaseAllocator

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 456 · function

```
FMalloc * FAndroidPlatformMemory::BaseAllocator()
```

AST · строки 456–504

```
458 Объявляет — static FMalloc* Instance = nullptr;
459 Если (Instance != nullptr)
461   Возвращает Instance
464 Объявляет — FPlatformMemoryStats Stats = FAndroidPlatformMemory::GetStats();
465 Записывает в FPlatformMemory::ProgramSize значение Stats.UsedPhysical
467 Ветка препроцессора — #if FORCE_ANSI_ALLOCATOR
468   Возвращает (Instance = new FMallocAnsi())
471 Ветка препроцессора — #if !ENABLE_PGO_PROFILE
472   Объявляет — const bool bUseMimalloc = FPlatformMisc::GetConfigRulesVariableAsUtf8("malloctype").Equals("mimalloc");
473   Если (bUseMimalloc)
475     Возвращает (Instance = new FMallocMimalloc())
479 Объявляет — const bool bHeapProfilingSupported = AndroidHeapProfiling::Init();
481 Ветка препроцессора — #if USE_MALLOC_BINNED3
482   Если (bHeapProfilingSupported)
484     Возвращает (Instance = new FMallocProfilingProxy<FMallocBinned3>())
486   Возвращает (Instance = new FMallocBinned3())
487   Ветка препроцессора — #elif USE_MALLOC_BINNED2
488     Если (bHeapProfilingSupported)
490       Возвращает (Instance = new FMallocProfilingProxy<FMallocBinned2>())
492     Возвращает (Instance = new FMallocBinned2())
493     Ветка препроцессора — #else
494       Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
498       Объявляет — uint64 MemoryLimit = FMath::Min<uint64>(uint64(1) << FMath::CeilLogTwo(MemoryConstants.TotalPhysical), 0x100000000);
502       Возвращает (Instance = new FMallocBinned(MemoryConstants.PageSize, MemoryLimit))
```

<a id="sym-1187641"></a>

## FAndroidPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 507 · function

```
void * FAndroidPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

AST · строки 507–584

```
509 Объявляет — void* Ptr;
510 Если (USE_MALLOC_BINNED2)
512   Объявляет — static UE::FPlatformRecursiveMutex Mutex;
513   Объявляет — UE::TUniqueLock Lock(Mutex);
515   Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
517   Объявляет — static uint8* Base = nullptr;
518   Объявляет — static uint8* End = nullptr;
520   Объявляет — static const SIZE_T MinAllocSize = 4 * 1024 * 1024;
522   Если (End - Base < Size)
524     Если (Base)
526       Если (Base < End)
528         Если (munmap(Base, End - Base) != 0)
530           Объявляет — const int ErrNo = errno;
531           Вызывает UE_LOGF(LogHAL, Fatal, "munmap (for trim) (addr=%p, len=%llu) failed with errno = %d (%ls)", Base, End - Base, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
535       Записывает в Base значение nullptr
536       Записывает в End значение nullptr
539     Объявляет — SIZE_T SizeToAlloc = FMath::Max<SIZE_T>(MinAllocSize, Align(Size, MemoryConstants.PageSize) + MemoryConstants.BinnedPageSize);
540     Объявляет — uint8* UnalignedBase = (uint8*)mmap(nullptr, SizeToAlloc, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
541     Вызывает SetMmapName(UnalignedBase, SizeToAlloc, "UE")
542     Записывает в End значение UnalignedBase + SizeToAlloc
543     Записывает в Base значение Align(UnalignedBase, MemoryConstants.BinnedPageSize)
545     Если (Base > UnalignedBase)
547       Если (munmap(UnalignedBase, Base - UnalignedBase) != 0)
549         Объявляет — const int ErrNo = errno;
550         Вызывает UE_LOGF(LogHAL, Fatal, "munmap (for align) (addr=%p, len=%llu) failed with errno = %d (%ls)", UnalignedBase, Base - UnalignedBase, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
557   Записывает в Ptr значение Base
558   Объявляет — uint8* UnalignedBase = Align(Base + Size, MemoryConstants.PageSize);
559   Записывает в Base значение Align(UnalignedBase, MemoryConstants.BinnedPageSize)
561   Если (Base > End)
563     Записывает в Base значение End
566   Если (Base > UnalignedBase)
568     Если (munmap(UnalignedBase, Base - UnalignedBase) != 0)
570       Объявляет — const int ErrNo = errno;
571       Вызывает UE_LOGF(LogHAL, Fatal, "munmap (for tail align) (addr=%p, len=%llu) failed with errno = %d (%ls)", UnalignedBase, Base - UnalignedBase, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
576 Иначе
578   Записывает в Ptr значение mmap(nullptr, Size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0)
579   Вызывает SetMmapName(Ptr, Size, "UE")
582 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
583 Возвращает Ptr
```

<a id="sym-1187642"></a>

## FAndroidPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 586 · function

```
void FAndroidPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

AST · строки 586–595

```
588 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
589 Если (munmap(Ptr, Size) != 0)
591   Объявляет — const int ErrNo = errno;
592   Вызывает UE_LOGF(LogHAL, Fatal, "munmap(addr=%p, len=%llu) failed with errno = %d (%ls)", Ptr, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1187643"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 597 · function

```
size_t FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

Границы Ctags · строки 597–601

```
599 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
600 Возвращает OSPageSize
```

<a id="sym-1187644"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 603 · function

```
size_t FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

Границы Ctags · строки 603–607

```
605 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
606 Возвращает OSPageSize
```

<a id="sym-1187645"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 609 · function

```
FAndroidPlatformMemory::FPlatformVirtualMemoryBlock FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t InSize,size_t InAlignment)
```

Границы Ctags · строки 609–626

```
611 Объявляет — FPlatformVirtualMemoryBlock Result;
612 Записывает в InSize значение Align(InSize, GetVirtualSizeAlignment())
613 Записывает в Result.VMSizeDivVirtualSizeAlignment значение InSize / GetVirtualSizeAlignment()
615 Объявляет — size_t Alignment = FMath::Max(InAlignment, GetVirtualSizeAlignment());
616 Вызывает check(Alignment <= GetVirtualSizeAlignment())
618 Записывает в Result.Ptr значение mmap(nullptr, Result.GetActualSize(), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0)
619 Если (!LIKELY(Result.Ptr != MAP_FAILED))
621   Вызывает FPlatformMemory::OnOutOfMemory(Result.GetActualSize(), InAlignment)
623 Вызывает check(Result.Ptr && IsAligned(Result.Ptr, Alignment))
624 Вызывает SetMmapName(Result.Ptr, Result.GetActualSize(), "UE")
625 Возвращает Result
```

<a id="sym-1187646"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 630 · function

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

Границы Ctags · строки 630–644

```
632 Если (Ptr)
634   Вызывает check(VMSizeDivVirtualSizeAlignment > 0)
635   Если (munmap(Ptr, GetActualSize()) != 0)
638     Вызывает FPlatformMemory::OnOutOfMemory(GetActualSize(), 0)
641   Записывает в Ptr значение nullptr
642   Записывает в VMSizeDivVirtualSizeAlignment значение 0
```

<a id="sym-1187647"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 646 · function

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 646–650

```
648 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
649 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
```

<a id="sym-1187648"></a>

## FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 652 · function

```
void FAndroidPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 652–661

```
654 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
655 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
656 Если (madvise(((uint8*)Ptr) + InOffset, InSize, MADV_DONTNEED) != 0)
659   Вызывает FPlatformMemory::OnOutOfMemory(InSize, 0)
```

<a id="sym-1187649"></a>

## LLMAlloc

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 674 · function

```
void * LLMAlloc(size_t Size)
```

AST · строки 674–691

```
676 Объявляет — void* Ptr = mmap(nullptr, Size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
677 Если (Ptr == MAP_FAILED)
679   Объявляет — const int ErrNo = errno;
680   Вызывает UE_LOGF(LogHAL, Error, "mmap(Size=%llu) failed with errno = %d (%ls)", Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
683 Иначе
685   Вызывает SetMmapName(Ptr, Size, "UE")
687   Обновляет LLMMallocTotal операцией += с Size
690 Возвращает Ptr
```

<a id="sym-1187650"></a>

## LLMFree

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 693 · function

```
void LLMFree(void * Addr,size_t Size)
```

AST · строки 693–702

```
695 Обновляет LLMMallocTotal операцией -= с Size
696 Если (Addr != nullptr && munmap(Addr, Size) != 0)
698   Объявляет — const int ErrNo = errno;
699   Вызывает UE_LOGF(LogHAL, Fatal, "munmap(addr=%p, len=%llu) failed with errno = %d (%ls)", Addr, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1187651"></a>

## FAndroidPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 706 · function

```
bool FAndroidPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

AST · строки 706–716

```
708 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
709   Записывает в OutAllocFunction значение LLMAlloc
710   Записывает в OutFreeFunction значение LLMFree
711   Записывает в OutAlignment значение sysconf(_SC_PAGESIZE)
712   Возвращает true
713   Ветка препроцессора — #else
714     Возвращает false
```

<a id="sym-1187652"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStart

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 732 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeStart()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING
```

AST · строки 732–758

```
734 Если (GAndroidMemoryProbeInterval <= 0.0f)
736   Завершает вызов без значения
739 Если (GAndroidMemoryProbeTicker.IsValid())
741   Завершает вызов без значения
744 Записывает в GAndroidMemoryProbeTickRun значение true
746 Записывает в GAndroidMemoryProbeTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([](float) { if (!GAndroidMemoryProbeTask.IsValid() || GAndroidMemoryProbeTask.IsCompleted()) { GAndroidMemoryProbeTask = UE::Tasks::Launch( TEXT("AndroidMemoryProbeTick"), AndroidMemoryProbeTick, LowLevelTasks::ETaskPriority::BackgroundLow ); } return true; }), GAndroidMemoryProbeInterval)
```

<a id="sym-1187653"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStart::__anon12a37ada0302

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 747 · function

```
FAndroidPlatformMemory::AndroidMemoryProbeStart::__anon12a37ada0302(float)
```

Лямбда AST · строки 747–757

```
746 Захват лямбды — []
748 Если (!GAndroidMemoryProbeTask.IsValid() || GAndroidMemoryProbeTask.IsCompleted())
750   Записывает в GAndroidMemoryProbeTask значение UE::Tasks::Launch( TEXT("AndroidMemoryProbeTick"), AndroidMemoryProbeTick, LowLevelTasks::ETaskPriority::BackgroundLow )
756 Возвращает true
```

<a id="sym-1187654"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStop

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 760 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeStop()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING
```

AST · строки 760–778

```
762 Если (!GAndroidMemoryProbeTicker.IsValid())
764   Завершает вызов без значения
767 Записывает в GAndroidMemoryProbeTickRun значение false
769 Если (GAndroidMemoryProbeTask.IsValid() && !GAndroidMemoryProbeTask.IsCompleted() && GAndroidMemoryProbeTask.IsAwaitable())
771   Вызывает GAndroidMemoryProbeTask.Wait()
774 Записывает в GAndroidMemoryProbeTask значение {}
776 Вызывает FTSTicker::RemoveTicker(GAndroidMemoryProbeTicker)
777 Записывает в GAndroidMemoryProbeTicker значение {}
```

<a id="sym-1187655"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeTick

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 780 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeTick()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING
```

AST · строки 780–831

```
782 Если (!GAndroidMemoryProbeTickRun)
784   Завершает вызов без значения
787 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AndroidMemoryProbeTick2)
789 Объявляет — FILE* Smaps = fopen("/proc/self/smaps", "r");
790 Если (!Smaps)
792   Завершает вызов без значения
795 Объявляет — char LineBuffer[1024] = { 0 };
797 Объявляет — bool bIsProgramSize = false;
798 Объявляет — uint64 ProgramSize = 0;
800 Цикл с условием — while (GAndroidMemoryProbeTickRun)
802   Объявляет — char* LinePtr = fgets(LineBuffer, UE_ARRAY_COUNT(LineBuffer), Smaps);
803   Если (!LinePtr)
805     Выходит из ближайшего цикла или switch — break;
807   Объявляет — FAnsiStringView Line(LinePtr);
809   Если (Line.Contains("-"))
813     Записывает в bIsProgramSize значение FAnsiStringView(Line).EndsWith("/libUnreal.so\n") || // our own .so in case if it's unpacked
				FAnsiStringView(Line).EndsWith("/base.apk\n") ||         // our own .so in case if it's stored with-in .apk FAnsiStringView(Line).EndsWith("[anon:.bss]\n") || FAnsiStringView(Line).EndsWith("[anon:linker_alloc]\n")
819   Иначе
819     Если (bIsProgramSize && Line.StartsWith("Rss:"))
821       Обновляет ProgramSize операцией += с AndroidPlatformMemory::GetBytesFromStatusLine(LinePtr)
825 Вызывает fclose(Smaps)
827 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
828   Вызывает FLowLevelMemTracker::Get().SetProgramSize(ProgramSize)
830 Записывает в FPlatformMemory::ProgramSize значение ProgramSize
```

<a id="sym-1187656"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStart

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 835 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeStart()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING → #else
```

AST · строки 835–837

```
836 Пустое тело функции.
```

<a id="sym-1187657"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeStop

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 839 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeStop()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING → #else
```

AST · строки 839–841

```
840 Пустое тело функции.
```

<a id="sym-1187658"></a>

## FAndroidPlatformMemory::AndroidMemoryProbeTick

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 843 · function

```
void FAndroidPlatformMemory::AndroidMemoryProbeTick()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_BUILD_SHIPPING → #else
```

AST · строки 843–845

```
844 Пустое тело функции.
```

<a id="sym-1187659"></a>

## operator new

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 855 · function

```
void * operator new(std::size_t Size,std::align_val_t Alignment)
```

AST · строки 855–863

```
857 Объявляет — void* Result;
858 Если (UNLIKELY(posix_memalign(&Result, (std::size_t)Alignment, Size) != 0))
860   Записывает в Result значение nullptr
862 Возвращает Result
```

<a id="sym-1187660"></a>

## operator new[]

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 865 · function

```
void * operator new[](std::size_t Size,std::align_val_t Alignment)
```

AST · строки 865–873

```
867 Объявляет — void* Result;
868 Если (UNLIKELY(posix_memalign(&Result, (std::size_t)Alignment, Size) != 0))
870   Записывает в Result значение nullptr
872 Возвращает Result
```

<a id="sym-1187661"></a>

## operator delete

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 875 · function

```
void operator delete(void * Ptr,std::align_val_t)
```

Передаёт управление free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает free(Ptr)
```

<a id="sym-1187662"></a>

## operator delete[]

Source/Runtime/Core/Private/Android/AndroidPlatformMemory.cpp, строка 880 · function

```
void operator delete[](void * Ptr,std::align_val_t)
```

Передаёт управление free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 880–883

```
882 Вызывает free(Ptr)
```

<a id="sym-1187663"></a>

## AndroidThunkCpp_GetAssetManager

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 74 · prototype

```
AAssetManager * AndroidThunkCpp_GetAssetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187664"></a>

## AndroidDefaultLogPriority

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 86 · function

```
android_LogPriority AndroidDefaultLogPriority()
```

AST · строки 86–90

```
88 Объявляет — static const bool bPromoteLogLevel = !UE_BUILD_SHIPPING && (FORCE_ANDROID_LOG_TO_INFO_LEVEL || FPlatformMisc::IsDebuggerPresent());
89 Возвращает bPromoteLogLevel ? ANDROID_LOG_INFO : ANDROID_LOG_DEBUG
```

<a id="sym-1187665"></a>

## AndroidThunkCpp_ForceQuit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 171 · prototype

```
void AndroidThunkCpp_ForceQuit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187666"></a>

## AndroidThunkCpp_SetOrientation

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 173 · prototype

```
void AndroidThunkCpp_SetOrientation(int32 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187667"></a>

## AndroidThunkCpp_HasSharedPreference

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 176 · prototype

```
bool AndroidThunkCpp_HasSharedPreference(const FString & Group,const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187668"></a>

## AndroidThunkCpp_SetSharedPreferenceInt

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 177 · prototype

```
void AndroidThunkCpp_SetSharedPreferenceInt(const FString & Group,const FString & Key,int32 Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187669"></a>

## AndroidThunkCpp_GetSharedPreferenceInt

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 178 · prototype

```
int32 AndroidThunkCpp_GetSharedPreferenceInt(const FString & Group,const FString & Key,int32 DefaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187670"></a>

## AndroidThunkCpp_SetSharedPreferenceString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 179 · prototype

```
void AndroidThunkCpp_SetSharedPreferenceString(const FString & Group,const FString & Key,const FString & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187671"></a>

## AndroidThunkCpp_GetSharedPreferenceStringTypeSafe

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 180 · prototype

```
bool AndroidThunkCpp_GetSharedPreferenceStringTypeSafe(const FString & Group,const FString & Key,FString & OutValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187672"></a>

## AndroidThunkCpp_DeleteSharedPreference

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 181 · prototype

```
void AndroidThunkCpp_DeleteSharedPreference(const FString & Group,const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187673"></a>

## AndroidThunkCpp_DeleteSharedPreferenceGroup

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 182 · prototype

```
void AndroidThunkCpp_DeleteSharedPreferenceGroup(const FString & Group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187674"></a>

## AndroidThunkCpp_GetIntentDataAsString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 183 · prototype

```
FString AndroidThunkCpp_GetIntentDataAsString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187675"></a>

## OverrideCpuThermalSensorFileFromCVar

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 195 · function

```
void OverrideCpuThermalSensorFileFromCVar(IConsoleVariable * Var)
```

AST · строки 195–212

```
197 Объявляет — FString Override = CVarAndroidCPUThermalSensorFilePath.GetValueOnAnyThread();
198 Объявляет — const int32 Len = Override.Len();
199 Если (Len == 0)
201   Завершает вызов без значения
204 Если (Len < UE_ARRAY_COUNT(AndroidCpuThermalSensorFileBuf))
206   Вызывает FCStringAnsi::Strcpy(AndroidCpuThermalSensorFileBuf, TCHAR_TO_ANSI(*Override))
207   Вызывает UE_LOGF(LogAndroid, Display, "Thermal sensor's filepath was set to `%ls`", *Override)
208   Завершает вызов без значения
211 Вызывает UE_LOGF(LogAndroid, Display, "Thermal sensor's filepath is too long, max path is `%zu`", UE_ARRAY_COUNT(AndroidCpuThermalSensorFileBuf))
```

<a id="sym-1187676"></a>

## InitCpuThermalSensor

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 214 · function

```
void InitCpuThermalSensor()
```

AST · строки 214–276

```
216 Вызывает OverrideCpuThermalSensorFileFromCVar(nullptr)
217 Вызывает CVarAndroidCPUThermalSensorFilePath->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OverrideCpuThermalSensorFileFromCVar))
219 Объявляет — uint32 Counter = 0;
220 Объявляет — const uint32 INVALID_INDEX = -1;
221 Объявляет — uint32 CPUSensorIndex = INVALID_INDEX;
222 Цикл с условием — while (true)
224   Объявляет — char Buf[256] = "";
225   Вызывает sprintf(Buf, "/sys/devices/virtual/thermal/thermal_zone%u/type", Counter)
226   Если (FILE* File = fopen(Buf, "r"))
228     Вызывает fgets(Buf, UE_ARRAY_COUNT(Buf), File)
229     Вызывает fclose(File)
230     Объявляет — char* Ptr = Buf;
231     Цикл с условием — while (!iscntrl(*Ptr)) // it appears that zone type string ends up with \n symbol
233       Операция — ++Ptr
235     Записывает в *Ptr значение 0
237     Если (strstr(Buf, "cpu-") && CPUSensorIndex == INVALID_INDEX)
239       Записывает в CPUSensorIndex значение Counter
240       Вызывает FCStringAnsi::Sprintf(AndroidCpuThermalSensorFileBuf, "/sys/devices/virtual/thermal/thermal_zone%u/temp", Counter)
243     Вызывает UE_LOGF(LogAndroid, Display, "Detected thermal sensor `%ls` at /sys/devices/virtual/thermal/thermal_zone%u/temp", ANSI_TO_TCHAR(Buf), Counter)
244     Операция — ++Counter
246   Иначе
248     Выходит из ближайшего цикла или switch — break;
252 Объявляет — TArray<FString> SensorLocations;
253 Вызывает GConfig->GetArray(TEXT("ThermalSensors"), TEXT("SensorLocations"), SensorLocations, GEngineIni)
255 Цикл — for (uint32 i = 0; i < SensorLocations.Num(); ++i)
257   Объявляет — auto ConvertedStr = StringCast<ANSICHAR>(*SensorLocations[i]);
258   Объявляет — const char* SensorFilePath = ConvertedStr.Get();
259   Если (FILE* File = fopen(SensorFilePath, "r"))
261     Вызывает FCStringAnsi::Strcpy(AndroidCpuThermalSensorFileBuf, SensorFilePath)
262     Вызывает UE_LOGF(LogAndroid, Display, "Selecting thermal sensor located at `%ls`", *SensorLocations[i])
263     Вызывает fclose(File)
264     Завершает вызов без значения
268 Если (CPUSensorIndex != INVALID_INDEX)
270   Вызывает UE_LOGF(LogAndroid, Display, "Selecting thermal sensor located at `%ls`", ANSI_TO_TCHAR(AndroidCpuThermalSensorFileBuf))
272 Иначе
274   Вызывает UE_LOGF(LogAndroid, Display, "No CPU thermal sensor was detected. To manually override the sensor path set android.CPUThermalSensorFilePath CVar.")
```

<a id="sym-1187677"></a>

## FAndroidMisc::RequestExit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 278 · function

```
void FAndroidMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST · строки 278–312

```
281 Ветка препроцессора — #if PLATFORM_COMPILER_OPTIMIZATION_PG_PROFILING
283   Объявляет — extern void PGO_WriteFile();
284   Если (!GIsCriticalError)
286     Вызывает PGO_WriteFile()
288     Записывает в Force значение true
292 Вызывает UE_LOGF(LogAndroid, Log, "FAndroidMisc::RequestExit(%i, %ls)", Force, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
294 Если (GLog)
296   Вызывает GLog->Flush()
299 Если (Force)
301   Ветка препроцессора — #if USE_ANDROID_JNI
302     Вызывает AndroidThunkCpp_ForceQuit()
303     Ветка препроцессора — #else
305       Вызывает exit(0)
308 Иначе
310   Вызывает RequestEngineExit(TEXT("Android RequestExit"))
```

<a id="sym-1187678"></a>

## AndroidThunkCpp_RestartApplication

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 314 · prototype

```
void AndroidThunkCpp_RestartApplication(const FString & IntentString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187679"></a>

## FAndroidMisc::RestartApplication

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 316 · function

```
bool FAndroidMisc::RestartApplication()
```

AST · строки 316–324

```
318 Ветка препроцессора — #if USE_ANDROID_JNI
319   Вызывает AndroidThunkCpp_RestartApplication(TEXT(""))
320   Возвращает true
321   Ветка препроцессора — #else
322     Возвращает FGenericPlatformMisc::RestartApplication()
```

<a id="sym-1187680"></a>

## FAndroidMisc::LocalPrint

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 326 · function

```
void FAndroidMisc::LocalPrint(const TCHAR * Message)
```

AST · строки 326–362

```
330 Ветка препроцессора — #if !UE_BUILD_SHIPPING || ENABLE_PGO_PROFILE
331   Объявляет — const int MAX_LOG_LENGTH = 4096;
333   Объявляет — wchar_t MessageBuffer[MAX_LOG_LENGTH];
335   Объявляет — const TCHAR* SourcePtr = Message;
336   Цикл с условием — while (*SourcePtr)
338     Объявляет — wchar_t* WritePtr = MessageBuffer;
339     Объявляет — int32 RemainingSpace = MAX_LOG_LENGTH;
340     Цикл с условием — while (*SourcePtr && --RemainingSpace > 0)
342       Если (*SourcePtr == TEXT('\r'))
345         Если (*(++SourcePtr) == TEXT('\n'))
346           Операция — ++SourcePtr
347         Выходит из ближайшего цикла или switch — break;
349       Иначе
349         Если (*SourcePtr == TEXT('\n'))
351           Операция — ++SourcePtr
352           Выходит из ближайшего цикла или switch — break;
354         Иначе
355           Записывает в *WritePtr++ значение static_cast<wchar_t>(*SourcePtr++)
358     Записывает в *WritePtr значение '\0'
359     Вызывает __android_log_print(AndroidDefaultLogPriority(), "UE", "%ls", MessageBuffer)
```

<a id="sym-1187681"></a>

## EstablishVulkanDeviceSupport

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 365 · prototype

```
void EstablishVulkanDeviceSupport()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187789)

Комментарий исходника

```
Test for device vulkan support.
```

<a id="sym-1187682"></a>

## FAndroidAppEntry::PlatformInit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 369 · prototype

```
void FAndroidAppEntry::PlatformInit()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 377](symbols-1188.md#sym-1187683)

<a id="sym-1187683"></a>

## FAndroidMisc::PlatformPreInit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 372 · function

```
void FAndroidMisc::PlatformPreInit()
```

AST · строки 372–382

```
374 Вызывает FAndroidCrashContext::Initialize()
375 Вызывает FGenericPlatformMisc::PlatformPreInit()
376 Вызывает EstablishVulkanDeviceSupport()
377 Вызывает FAndroidAppEntry::PlatformInit()
378 Ветка препроцессора — #if USE_ANDROID_JNI
380   Вызывает HandleNewIntentUri(AndroidThunkCpp_GetIntentDataAsString())
```

<a id="sym-1187684"></a>

## UE::Jni::FHeadsetReceiver::stateChanged

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 402 · function

```
void JNICALL UE::Jni::FHeadsetReceiver::stateChanged(JNIEnv * jni,jclass clazz,jint state)
```

AST · строки 402–406

```
404 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeHeadsetEvent(%i)"), state)
405 Записывает в HeadPhonesArePluggedIn значение (state == 1)
```

<a id="sym-1187685"></a>

## UE::Jni::FVolumeReceiver::volumeChanged

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 413 · function

```
void JNICALL UE::Jni::FVolumeReceiver::volumeChanged(JNIEnv * jni,jclass clazz,jint volume)
```

AST · строки 413–420

```
415 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeVolumeEvent(%i)"), volume)
416 Вызывает ReceiversLock.Lock()
417 Записывает в CurrentVolume.Volume значение volume
418 Записывает в CurrentVolume.TimeOfChange значение FApp::GetCurrentTime()
419 Вызывает ReceiversLock.Unlock()
```

<a id="sym-1187686"></a>

## UE::Jni::FBatteryReceiver::dispatchEvent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 427 · function

```
void JNICALL UE::Jni::FBatteryReceiver::dispatchEvent(JNIEnv * jni,jclass clazz,jint status,jint level,jint temperature)
```

AST · строки 427–452

```
429 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeBatteryEvent(stat = %i, lvl = %i %, temp = %3.2f \u00B0C)"), status, level, float(temperature)/10.f)
431 Вызывает ReceiversLock.Lock()
432 Объявляет — const bool bWasInLowPowerMode = CurrentBatteryState.Level <= GAndroidLowPowerBatteryThreshold;
434 Объявляет — FAndroidMisc::FBatteryState state;
435 Записывает в state.State значение (FAndroidMisc::EBatteryState)status
436 Записывает в state.Level значение level
437 Записывает в state.Temperature значение float(temperature)/10.f
438 Записывает в CurrentBatteryState значение state
440 Объявляет — const bool bIsInLowPowerMode = CurrentBatteryState.Level <= GAndroidLowPowerBatteryThreshold;
441 Вызывает ReceiversLock.Unlock()
444 Если (bIsInLowPowerMode != bWasInLowPowerMode)
446   Объявляет — FGraphEventRef LowPowerTask = FFunctionGraphTask::CreateAndDispatchWhenReady([=]() { UE_LOGF(LogAndroid, Display, "Low Power Mode Changed: %d", bIsInLowPowerMode); FCoreDelegates::OnLowPowerMode.Broadcast(bIsInLowPowerMode); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1187687"></a>

## UE::Jni::FBatteryReceiver::dispatchEvent::__anon01ed476d0202

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 447 · function

```
UE::Jni::FBatteryReceiver::dispatchEvent::__anon01ed476d0202()
```

Лямбда AST · строки 447–450

```
446 Захват лямбды — [=]
448 Вызывает UE_LOGF(LogAndroid, Display, "Low Power Mode Changed: %d", bIsInLowPowerMode)
449 Вызывает FCoreDelegates::OnLowPowerMode.Broadcast(bIsInLowPowerMode)
```

<a id="sym-1187688"></a>

## InitializeJavaEventReceivers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 474 · function

```
void InitializeJavaEventReceivers()
```

AST · строки 474–522

```
476 Вызывает UE_LOGF(LogAndroid, Log, "InitializeJavaEventReceivers")
479 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
480 Если (nullptr != JEnv)
482   Объявляет — auto CheckJNIExceptions = [&JEnv]() { if (JEnv->ExceptionCheck()) { JEnv->ExceptionDescribe(); JEnv->ExceptionClear(); } };
490   Объявляет — auto GetStaticMethod = [&JEnv, &CheckJNIExceptions](const char* MethodName, jclass Clazz, const char* ClazzName) { jmethodID Method = JEnv->GetStaticMethodID(Clazz, MethodName, "(Landroid/app/Activity;)V"); if (Method == 0) { UE_LOGF(LogAndroid, Error, "Can't find method %ls of class %ls", ANSI_TO_TCHAR(MethodName), ANSI_TO_TCHAR(ClazzName)); } CheckJNIExceptions(); return Method; };
501   Перебор — for (auto& JavaEventReceiver : JavaEventReceivers)
503     Записывает в JavaEventReceiver.Clazz значение AndroidJavaEnv::FindJavaClassGlobalRef(JavaEventReceiver.ClazzName)
504     Если (JavaEventReceiver.Clazz == nullptr)
506       Вызывает UE_LOGF(LogAndroid, Error, "Can't find class for %ls", ANSI_TO_TCHAR(JavaEventReceiver.ClazzName))
507       Переходит к следующей итерации — continue;
509     Если (JNI_OK != JEnv->RegisterNatives(JavaEventReceiver.Clazz, &JavaEventReceiver.Jnim, 1))
511       Вызывает UE_LOGF(LogAndroid, Error, "RegisterNatives failed for %ls on %ls", ANSI_TO_TCHAR(JavaEventReceiver.ClazzName), ANSI_TO_TCHAR(JavaEventReceiver.Jnim.name))
512       Вызывает CheckJNIExceptions()
514     Записывает в JavaEventReceiver.StartReceiver значение GetStaticMethod("startReceiver", JavaEventReceiver.Clazz, JavaEventReceiver.ClazzName)
515     Записывает в JavaEventReceiver.StopReceiver значение GetStaticMethod("stopReceiver", JavaEventReceiver.Clazz, JavaEventReceiver.ClazzName)
518 Иначе
520   Вызывает UE_LOGF(LogAndroid, Warning, "Failed to initialize java event receivers. JNIEnv is not valid.")
```

<a id="sym-1187689"></a>

## InitializeJavaEventReceivers::__anon01ed476d0402

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 483 · function

```
InitializeJavaEventReceivers::__anon01ed476d0402()
```

Лямбда AST · строки 483–489

```
482 Захват лямбды — [&JEnv]
484 Если (JEnv->ExceptionCheck())
486   Вызывает JEnv->ExceptionDescribe()
487   Вызывает JEnv->ExceptionClear()
```

<a id="sym-1187690"></a>

## InitializeJavaEventReceivers::__anon01ed476d0502

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 491 · function

```
InitializeJavaEventReceivers::__anon01ed476d0502(const char* MethodName, jclass Clazz, const char* ClazzName)
```

Лямбда AST · строки 491–499

```
490 Захват лямбды — [&JEnv, &CheckJNIExceptions]
492 Объявляет — jmethodID Method = JEnv->GetStaticMethodID(Clazz, MethodName, "(Landroid/app/Activity;)V");
493 Если (Method == 0)
495   Вызывает UE_LOGF(LogAndroid, Error, "Can't find method %ls of class %ls", ANSI_TO_TCHAR(MethodName), ANSI_TO_TCHAR(ClazzName))
497 Вызывает CheckJNIExceptions()
498 Возвращает Method
```

<a id="sym-1187691"></a>

## EnableJavaEventReceivers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 524 · function

```
void EnableJavaEventReceivers(bool bEnableReceivers)
```

AST · строки 524–539

```
526 Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
527 Если (nullptr != JEnv)
529   Объявляет — extern struct android_app* GNativeAndroidApp;
530   Перебор — for (auto& JavaEventReceiver : JavaEventReceivers)
532     Объявляет — jmethodID methodId = bEnableReceivers ? JavaEventReceiver.StartReceiver : JavaEventReceiver.StopReceiver;
533     Если (methodId != 0)
535       Вызывает JEnv->CallStaticVoidMethod(JavaEventReceiver.Clazz, methodId, GNativeAndroidApp->activity->clazz)
```

<a id="sym-1187692"></a>

## StartTraceMarkers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 549 · function

```
void StartTraceMarkers()
```

AST · строки 549–567

```
551 Если (FAndroidMisc::TraceMarkerFileDescriptor != -1)
553   Вызывает UE_LOGF(LogAndroid, Warning, "Systrace event logging already open.")
554   Завершает вызов без значения
558 Записывает в FAndroidMisc::TraceMarkerFileDescriptor значение open("/sys/kernel/debug/tracing/trace_marker", O_WRONLY)
559 Если (FAndroidMisc::TraceMarkerFileDescriptor == -1)
561   Вызывает UE_LOGF(LogAndroid, Warning, "Trace Marker failed to open; systrace support disabled")
563 Иначе
565   Вызывает UE_LOGF(LogAndroid, Display, "Started systrace events logging.")
```

<a id="sym-1187693"></a>

## StopTraceMarkers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 569 · function

```
void StopTraceMarkers()
```

AST · строки 569–578

```
572 Если (FAndroidMisc::TraceMarkerFileDescriptor != -1)
574   Вызывает close(FAndroidMisc::TraceMarkerFileDescriptor)
575   Записывает в FAndroidMisc::TraceMarkerFileDescriptor значение -1
576   Вызывает UE_LOGF(LogAndroid, Display, "Stopped systrace events logging.")
```

<a id="sym-1187694"></a>

## UpdateTraceMarkersEnable

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 580 · function

```
void UpdateTraceMarkersEnable(IConsoleVariable * Var)
```

AST · строки 580–590

```
582 Если (!GAndroidTraceMarkersEnabled)
584   Вызывает StopTraceMarkers()
586 Иначе
588   Вызывает StartTraceMarkers()
```

<a id="sym-1187695"></a>

## FAndroidMisc::PlatformInit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 593 · function

```
void FAndroidMisc::PlatformInit()
```

AST · строки 593–625

```
600 Объявляет — extern void AndroidSetupDefaultThreadAffinity();
601 Вызывает AndroidSetupDefaultThreadAffinity()
603 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
604   Вызывает InitializeJavaEventReceivers()
605   Записывает в AndroidOnBackgroundBinding значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic(EnableJavaEventReceivers, false)
606   Записывает в AndroidOnForegroundBinding значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(EnableJavaEventReceivers, true)
608   Объявляет — extern void AndroidThunkJava_AddNetworkListener();
609   Вызывает AndroidThunkJava_AddNetworkListener()
612   Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(GetNetworkConnectionType()))
615 Вызывает InitCpuThermalSensor()
617 Вызывает AndroidScudoMemoryTrace::Init()
619 Вызывает FAndroidPlatformMemory::AndroidMemoryProbeStart()
621 Вызывает CSV_METADATA( TEXT("Android_BuildNumber"), *GetDeviceBuildNumber() )
622 Вызывает CSV_METADATA( TEXT("Android_DeviceMake"), *GetDeviceMake() )
623 Вызывает CSV_METADATA( TEXT("Android_DeviceModel"), *GetDeviceModel() )
624 Вызывает CSV_METADATA( TEXT("Android_Version"), *GetAndroidVersion() )
```

<a id="sym-1187696"></a>

## AndroidThunkCpp_DismissSplashScreen

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 627 · prototype

```
void AndroidThunkCpp_DismissSplashScreen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187697"></a>

## FAndroidMisc::PlatformTearDown

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 629 · function

```
void FAndroidMisc::PlatformTearDown()
```

AST · строки 629–648

```
631 Вызывает FAndroidPlatformMemory::AndroidMemoryProbeStop()
633 Ветка препроцессора — #if (STATS || ENABLE_STATNAMEDEVENTS)
634   Вызывает StopTraceMarkers()
637 Объявляет — auto RemoveBinding = [](TMulticastDelegate<void()>& ApplicationLifetimeDelegate, FDelegateHandle& DelegateBinding) { if (DelegateBinding.IsValid()) { ApplicationLifetimeDelegate.Remove(DelegateBinding); DelegateBinding.Reset(); } };
646 Вызывает RemoveBinding(FCoreDelegates::ApplicationWillEnterBackgroundDelegate, AndroidOnBackgroundBinding)
647 Вызывает RemoveBinding(FCoreDelegates::ApplicationHasEnteredForegroundDelegate, AndroidOnForegroundBinding)
```

<a id="sym-1187698"></a>

## FAndroidMisc::PlatformTearDown::__anon01ed476d0602

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 638 · function

```
FAndroidMisc::PlatformTearDown::__anon01ed476d0602(TMulticastDelegate<void()>& ApplicationLifetimeDelegate, FDelegateHandle& DelegateBinding)
```

Лямбда AST · строки 638–644

```
637 Захват лямбды — []
639 Если (DelegateBinding.IsValid())
641   Вызывает ApplicationLifetimeDelegate.Remove(DelegateBinding)
642   Вызывает DelegateBinding.Reset()
```

<a id="sym-1187699"></a>

## FAndroidMisc::UpdateDeviceOrientation

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 650 · function

```
void FAndroidMisc::UpdateDeviceOrientation()
```

AST · строки 650–675

```
652 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAndroidMisc_UpdateDeviceOrientation)
653 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
654   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
655   Если (JEnv)
657     Объявляет — static jmethodID getOrientationMethod = 0;
659     Если (getOrientationMethod == 0)
661       Объявляет — jclass MainClass = AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/GameActivity");
662       Если (MainClass != nullptr)
664         Записывает в getOrientationMethod значение JEnv->GetMethodID(MainClass, "AndroidThunkJava_GetDeviceOrientation", "()I")
665         Вызывает JEnv->DeleteGlobalRef(MainClass)
669     Если (getOrientationMethod != 0)
671       Записывает в DeviceOrientation значение (EDeviceScreenOrientation)JEnv->CallIntMethod(AndroidJavaEnv::GetGameActivityThis(), getOrientationMethod)
```

<a id="sym-1187700"></a>

## FAndroidMisc::PlatformHandleSplashScreen

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 677 · function

```
void FAndroidMisc::PlatformHandleSplashScreen(bool ShowSplashScreen)
```

AST · строки 677–687

```
679 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
680   Если (!ShowSplashScreen)
682     Вызывает AndroidThunkCpp_DismissSplashScreen()
685   Вызывает FAndroidMisc::UpdateDeviceOrientation()
```

<a id="sym-1187701"></a>

## FAndroidMisc::GetEnvironmentVariable

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 689 · function

```
FString FAndroidMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–693

```
692 Возвращает FString()
```

<a id="sym-1187702"></a>

## FAndroidMisc::GetSystemErrorMessage

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 695 · function

```
const TCHAR * FAndroidMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

AST · строки 695–713

```
697 Вызывает check(OutBuffer && BufferCount)
698 Записывает в *OutBuffer значение TEXT('\0')
699 Если (Error == 0)
701   Записывает в Error значение errno
703 Объявляет — char ErrorBuffer[1024];
704 Если (strerror_r(Error, ErrorBuffer, 1024) == 0)
706   Вызывает FCString::Strncpy(OutBuffer, UTF8_TO_TCHAR((const ANSICHAR*)ErrorBuffer), BufferCount)
708 Иначе
710   Записывает в *OutBuffer значение TEXT('\0')
712 Возвращает OutBuffer
```

<a id="sym-1187703"></a>

## FAndroidMisc::GetLastError

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 715 · function

```
uint32 FAndroidMisc::GetLastError()
```

AST · строки 715–718

```
717 Возвращает (uint32)errno
```

<a id="sym-1187704"></a>

## FAndroidMisc::MessageBoxExt

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 720 · function

```
EAppReturnType::Type FAndroidMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 720–810

```
722 Ветка препроцессора — #if USE_ANDROID_JNI
723   Объявляет — FJavaAndroidMessageBox MessageBox;
724   Вызывает MessageBox.SetText(Text)
725   Вызывает MessageBox.SetCaption(Caption)
726   Объявляет — EAppReturnType::Type * ResultValues = nullptr;
727   Объявляет — static EAppReturnType::Type ResultsOk[] = { EAppReturnType::Ok };
729   Объявляет — static EAppReturnType::Type ResultsYesNo[] = { EAppReturnType::Yes, EAppReturnType::No };
731   Объявляет — static EAppReturnType::Type ResultsOkCancel[] = { EAppReturnType::Ok, EAppReturnType::Cancel };
733   Объявляет — static EAppReturnType::Type ResultsYesNoCancel[] = { EAppReturnType::Yes, EAppReturnType::No, EAppReturnType::Cancel };
735   Объявляет — static EAppReturnType::Type ResultsCancelRetryContinue[] = { EAppReturnType::Cancel, EAppReturnType::Retry, EAppReturnType::Continue };
737   Объявляет — static EAppReturnType::Type ResultsYesNoYesAllNoAll[] = { EAppReturnType::Yes, EAppReturnType::No, EAppReturnType::YesAll, EAppReturnType::NoAll };
740   Объявляет — static EAppReturnType::Type ResultsYesNoYesAllNoAllCancel[] = { EAppReturnType::Yes, EAppReturnType::No, EAppReturnType::YesAll, EAppReturnType::NoAll, EAppReturnType::Cancel };
743   Объявляет — static EAppReturnType::Type ResultsYesNoYesAll[] = { EAppReturnType::Yes, EAppReturnType::No, EAppReturnType::YesAll };
748   Выбор ветви — switch (MsgType)
750     Ветка EAppMsgType::Ok
751       Вызывает MessageBox.AddButton(TEXT("Ok"))
752       Записывает в ResultValues значение ResultsOk
753       Выходит из ближайшего цикла или switch — break;
754     Ветка EAppMsgType::YesNo
755       Вызывает MessageBox.AddButton(TEXT("Yes"))
756       Вызывает MessageBox.AddButton(TEXT("No"))
757       Записывает в ResultValues значение ResultsYesNo
758       Выходит из ближайшего цикла или switch — break;
759     Ветка EAppMsgType::OkCancel
760       Вызывает MessageBox.AddButton(TEXT("Ok"))
761       Вызывает MessageBox.AddButton(TEXT("Cancel"))
762       Записывает в ResultValues значение ResultsOkCancel
763       Выходит из ближайшего цикла или switch — break;
764     Ветка EAppMsgType::YesNoCancel
765       Вызывает MessageBox.AddButton(TEXT("Yes"))
766       Вызывает MessageBox.AddButton(TEXT("No"))
767       Вызывает MessageBox.AddButton(TEXT("Cancel"))
768       Записывает в ResultValues значение ResultsYesNoCancel
769       Выходит из ближайшего цикла или switch — break;
770     Ветка EAppMsgType::CancelRetryContinue
771       Вызывает MessageBox.AddButton(TEXT("Cancel"))
772       Вызывает MessageBox.AddButton(TEXT("Retry"))
773       Вызывает MessageBox.AddButton(TEXT("Continue"))
774       Записывает в ResultValues значение ResultsCancelRetryContinue
775       Выходит из ближайшего цикла или switch — break;
776     Ветка EAppMsgType::YesNoYesAllNoAll
777       Вызывает MessageBox.AddButton(TEXT("Yes"))
778       Вызывает MessageBox.AddButton(TEXT("No"))
779       Вызывает MessageBox.AddButton(TEXT("Yes To All"))
780       Вызывает MessageBox.AddButton(TEXT("No To All"))
781       Записывает в ResultValues значение ResultsYesNoYesAllNoAll
782       Выходит из ближайшего цикла или switch — break;
783     Ветка EAppMsgType::YesNoYesAllNoAllCancel
784       Вызывает MessageBox.AddButton(TEXT("Yes"))
785       Вызывает MessageBox.AddButton(TEXT("No"))
786       Вызывает MessageBox.AddButton(TEXT("Yes To All"))
787       Вызывает MessageBox.AddButton(TEXT("No To All"))
788       Вызывает MessageBox.AddButton(TEXT("Cancel"))
789       Записывает в ResultValues значение ResultsYesNoYesAllNoAllCancel
790       Выходит из ближайшего цикла или switch — break;
791     Ветка EAppMsgType::YesNoYesAll
792       Вызывает MessageBox.AddButton(TEXT("Yes"))
793       Вызывает MessageBox.AddButton(TEXT("No"))
794       Вызывает MessageBox.AddButton(TEXT("Yes To All"))
795       Записывает в ResultValues значение ResultsYesNoYesAll
796       Выходит из ближайшего цикла или switch — break;
797     Ветка default
798       Вызывает check(0)
800   Объявляет — int32 Choice = MessageBox.Show();
801   Если (Choice >= 0 && nullptr != ResultValues)
803     Возвращает ResultValues[Choice]
809 Возвращает FGenericPlatformMisc::MessageBoxExt(MsgType, Text, Caption)
```

<a id="sym-1187705"></a>

## FAndroidMisc::HasPlatformFeature

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 812 · function

```
bool FAndroidMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

AST · строки 812–820

```
814 Если (FCString::Stricmp(FeatureName, TEXT("Vulkan")) == 0)
816   Возвращает FAndroidMisc::ShouldUseVulkan()
819 Возвращает FGenericPlatformMisc::HasPlatformFeature(FeatureName)
```

<a id="sym-1187706"></a>

## FixUpStoredValueSectionName

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 822 · function

```
FString FixUpStoredValueSectionName(const FString & InSectionName)
```

AST · строки 822–834

```
825 Если (InSectionName.Contains(TEXT("/")))
828   Возвращает InSectionName.Replace(TEXT("/"), TEXT("___"))
830 Иначе
832   Возвращает InSectionName
```

<a id="sym-1187707"></a>

## FAndroidMisc::SetStoredValue

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 836 · function

```
bool FAndroidMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

AST · строки 836–845

```
838 Ветка препроцессора — #if USE_ANDROID_JNI
839   Объявляет — const FString FixedSectionValue = FixUpStoredValueSectionName(InSectionName);
840   Вызывает AndroidThunkCpp_SetSharedPreferenceString(FixedSectionValue, InKeyName, InValue)
841   Возвращает true
842   Ветка препроцессора — #else
843     Возвращает FGenericPlatformMisc::SetStoredValue(InStoreId, InSectionName, InKeyName, InValue)
```

<a id="sym-1187708"></a>

## FAndroidMisc::GetStoredValue

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 847 · function

```
bool FAndroidMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

AST · строки 847–859

```
849 Ветка препроцессора — #if USE_ANDROID_JNI
850   Объявляет — const FString FixedSectionValue = FixUpStoredValueSectionName(InSectionName);
851   Если (AndroidThunkCpp_GetSharedPreferenceStringTypeSafe(FixedSectionValue, InKeyName, OutValue))
853     Возвращает true
858 Возвращает FGenericPlatformMisc::GetStoredValue(InStoreId, InSectionName, InKeyName, OutValue)
```

<a id="sym-1187709"></a>

## FAndroidMisc::DeleteStoredValue

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 861 · function

```
bool FAndroidMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

AST · строки 861–873

```
863 Объявляет — bool bResult = false;
864 Ветка препроцессора — #if USE_ANDROID_JNI
865   Объявляет — const FString FixedSectionValue = FixUpStoredValueSectionName(InSectionName);
867   Записывает в bResult значение AndroidThunkCpp_HasSharedPreference(FixedSectionValue, InKeyName)
868   Вызывает AndroidThunkCpp_DeleteSharedPreference(FixedSectionValue, InKeyName)
871 Обновляет bResult операцией |= с FGenericPlatformMisc::DeleteStoredValue(InStoreId, InSectionName, InKeyName)
872 Возвращает bResult
```

<a id="sym-1187710"></a>

## FAndroidMisc::DeleteStoredSection

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 875 · function

```
bool FAndroidMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

AST · строки 875–884

```
877 Ветка препроцессора — #if USE_ANDROID_JNI
878   Объявляет — const FString FixedSectionValue = FixUpStoredValueSectionName(InSectionName);
880   Вызывает AndroidThunkCpp_DeleteSharedPreferenceGroup(FixedSectionValue)
883 Возвращает FGenericPlatformMisc::DeleteStoredSection(InStoreId, InSectionName)
```

<a id="sym-1187711"></a>

## FAndroidMisc::GetBillingConfigCountryCode

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 886 · function

```
FString FAndroidMisc::GetBillingConfigCountryCode()
```

AST · строки 886–894

```
888 Ветка препроцессора — #if USE_ANDROID_JNI
889   Объявляет — extern FString AndroidThunkJava_IapGetBillingCountryCode();
890   Возвращает AndroidThunkJava_IapGetBillingCountryCode()
891   Ветка препроцессора — #else
892     Возвращает FString()
```

<a id="sym-1187712"></a>

## FAndroidMisc::GetIsAlternativeBillingOnlyAvailable

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 896 · function

```
bool FAndroidMisc::GetIsAlternativeBillingOnlyAvailable()
```

AST · строки 896–904

```
898 Ветка препроцессора — #if USE_ANDROID_JNI
899   Объявляет — extern bool AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable();
900   Возвращает AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable()
901   Ветка препроцессора — #else
902     Возвращает true
```

<a id="sym-1187713"></a>

## FAndroidMisc::UseRenderThread

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 906 · function

```
bool FAndroidMisc::UseRenderThread()
```

AST · строки 906–951

```
909 Если (!FGenericPlatformMisc::UseRenderThread())
911   Возвращает false
916 Объявляет — const IConsoleVariable *const CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AndroidDisableThreadedRendering"));
917 Если (CVar && CVar->GetInt() != 0)
919   Возвращает false
927 Если (FAndroidMisc::GetGPUFamily() == FString("NVIDIA Tegra") && FPlatformMisc::NumberOfCores() <= 2 && FAndroidMisc::GetGLVersion().StartsWith(TEXT("OpenGL ES 2.")))
929   Возвращает false
933 Если (FAndroidMisc::GetGPUFamily().StartsWith(TEXT("Vivante GC1000")) && FAndroidMisc::GetGLVersion().StartsWith(TEXT("OpenGL ES 2.")))
935   Возвращает false
939 Если (FAndroidMisc::GetDeviceModel() == FString("Kindle Fire"))
941   Возвращает false
945 Если (FAndroidMisc::GetDeviceModel() == FString("GT-I8190L"))
947   Возвращает false
950 Возвращает true
```

<a id="sym-1187714"></a>

## FAndroidMisc::NumberOfCores

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 953 · function

```
int32 FAndroidMisc::NumberOfCores()
```

AST · строки 953–976

```
955 Ветка препроцессора — #if USE_ANDROID_JNI
956   Объявляет — int32 NumberOfCores = android_getCpuCount();
957   Ветка препроцессора — #else
958     Объявляет — int32 NumberOfCores = 0;
961 Объявляет — static int CalculatedNumberOfCores = 0;
962 Если (CalculatedNumberOfCores == 0)
964   Объявляет — pid_t ThreadId = gettid();
965   Объявляет — cpu_set_t cpuset;
966   Вызывает CPU_ZERO(&cpuset)
967   Если (sched_getaffinity(ThreadId, sizeof(cpuset), &cpuset) != -1)
969     Записывает в CalculatedNumberOfCores значение CPU_COUNT(&cpuset)
972   Вызывает UE_LOGF(LogTemp, Log, "%d cores and %d assignable cores", NumberOfCores, CalculatedNumberOfCores)
975 Возвращает !CalculatedNumberOfCores ? NumberOfCores : CalculatedNumberOfCores
```

<a id="sym-1187715"></a>

## FAndroidMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 978 · function

```
int32 FAndroidMisc::NumberOfCoresIncludingHyperthreads()
```

Возвращает результат NumberOfCores без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает NumberOfCores()
```

<a id="sym-1187716"></a>

## FAndroidMisc::GetCPUState

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 986 · function

```
FAndroidMisc::FCPUState & FAndroidMisc::GetCPUState()
```

Границы Ctags · строки 986–1050

```
987 Объявляет — uint64_t UserTime, NiceTime, SystemTime, SoftIRQTime, IRQTime, IdleTime, WallTime, IOWaitTime;
988 Объявляет — int32 Index = 0;
989 Объявляет — ANSICHAR Buffer[500];
991 Записывает в CurrentCPUState.CoreCount значение FMath::Min( FAndroidMisc::NumberOfCores(), FAndroidMisc::FCPUState::MaxSupportedCores)
992 Объявляет — FILE* FileHandle = fopen("/proc/stat", "r");
993 Если (FileHandle)
994   Записывает в CurrentCPUState.ActivatedCoreCount значение 0
995   Цикл — for (size_t n = 0; n < CurrentCPUState.CoreCount; n++)
996     Записывает в CurrentCPUState.Status[n] значение 0
997     Записывает в CurrentCPUState.PreviousUsage[n] значение CurrentCPUState.CurrentUsage[n]
1000   Цикл с условием — while (fgets(Buffer, 100, FileHandle))
1001     Вызывает sscanf(Buffer, "%5s %8lu %8lu %8lu %8lu %8lu %8lu %8lu", CurrentCPUState.Name, &UserTime, &NiceTime, &SystemTime, &IdleTime, &IOWaitTime, &IRQTime, &SoftIRQTime)
1005     Если (0 == strncmp(CurrentCPUState.Name, "cpu", 3))
1006       Записывает в Index значение CurrentCPUState.Name[3] - '0'
1007       Если (Index >= 0 && Index < CurrentCPUState.CoreCount)
1009         Если (CurrentCPUState.Name[5] != '\0')
1011           Записывает в Index значение atol(&CurrentCPUState.Name[3])
1013         Записывает в CurrentCPUState.CurrentUsage[Index].IdleTime значение IdleTime
1014         Записывает в CurrentCPUState.CurrentUsage[Index].NiceTime значение NiceTime
1015         Записывает в CurrentCPUState.CurrentUsage[Index].SystemTime значение SystemTime
1016         Записывает в CurrentCPUState.CurrentUsage[Index].SoftIRQTime значение SoftIRQTime
1017         Записывает в CurrentCPUState.CurrentUsage[Index].IRQTime значение IRQTime
1018         Записывает в CurrentCPUState.CurrentUsage[Index].IOWaitTime значение IOWaitTime
1019         Записывает в CurrentCPUState.CurrentUsage[Index].UserTime значение UserTime
1020         Записывает в CurrentCPUState.CurrentUsage[Index].TotalTime значение UserTime + NiceTime + SystemTime + SoftIRQTime + IRQTime + IdleTime + IOWaitTime
1021         Записывает в CurrentCPUState.Status[Index] значение 1
1022         Операция — CurrentCPUState.ActivatedCoreCount++
1024       Если (Index == CurrentCPUState.CoreCount-1)
1025         Выходит из ближайшего цикла или switch — break;
1028   Вызывает fclose(FileHandle)
1030   Записывает в CurrentCPUState.AverageUtilization значение 0.0
1031   Цикл — for (size_t n = 0; n < CurrentCPUState.CoreCount; n++)
1032     Если (CurrentCPUState.CurrentUsage[n].TotalTime <= CurrentCPUState.PreviousUsage[n].TotalTime)
1033       Переходит к следующей итерации — continue;
1036     Записывает в WallTime значение CurrentCPUState.CurrentUsage[n].TotalTime - CurrentCPUState.PreviousUsage[n].TotalTime
1037     Записывает в IdleTime значение CurrentCPUState.CurrentUsage[n].IdleTime - CurrentCPUState.PreviousUsage[n].IdleTime
1039     Если (!WallTime || WallTime <= IdleTime)
1040       Переходит к следующей итерации — continue;
1042     Записывает в CurrentCPUState.Utilization[n] значение ((double)WallTime - (double)IdleTime) * 100.0 / (double)WallTime
1043     Обновляет CurrentCPUState.AverageUtilization операцией += с CurrentCPUState.Utilization[n]
1045   Обновляет CurrentCPUState.AverageUtilization операцией /= с (double)CurrentCPUState.CoreCount
1046 Иначе
1047   Вызывает FMemory::Memzero(CurrentCPUState)
1049 Возвращает CurrentCPUState
```

<a id="sym-1187717"></a>

## FAndroidMisc::SupportsLocalCaching

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1054 · function

```
bool FAndroidMisc::SupportsLocalCaching()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1054–1064

```
1056 Возвращает true
```

<a id="sym-1187718"></a>

## __anon01ed476d0711::SysGetRandom

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1089 · function

```
int __anon01ed476d0711::SysGetRandom(void * buf,size_t buflen)
```

AST · строки 1089–1101

```
1091 Если (SysGetRandomSupported < 0)
1093   Объявляет — int Ret = syscall(SYS_getrandom, buf, buflen, GRND_NONBLOCK);
1096   Записывает в SysGetRandomSupported значение ((Ret == -1) && (errno == ENOSYS)) ? 0 : 1
1099 Возвращает SysGetRandomSupported ? syscall(SYS_getrandom, buf, buflen, GRND_NONBLOCK) : -1
```

<a id="sym-1187719"></a>

## FAndroidMisc::CreateGuid

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1117 · function

```
void FAndroidMisc::CreateGuid(struct FGuid & Result)
```

AST · строки 1117–1173

```
1119 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGenericPlatformMisc_CreateGuid)
1121 Объявляет — static bool bGetRandomFailed = false;
1122 Объявляет — static bool bProcUUIDFailed = false;
1124 Если (!bGetRandomFailed)
1126   Объявляет — int BytesRead = SysGetRandom(&Result, sizeof(Result));
1128   Если (BytesRead == sizeof(Result))
1136     Записывает в Result[1] значение (Result[1] & 0xffff0fff) | 0x00004000
1137     Записывает в Result[2] значение (Result[2] & 0x3fffffff) | 0x80000000
1138     Завершает вызов без значения
1140   Записывает в bGetRandomFailed значение true
1143 Операция — #define FROM_HEX(_a) ( (_a) <= '9' ? (_a) - '0' : (_a) <= 'F' ? (_a) - 'A' + 10 : (_a) - 'a' + 10 )
1145 Если (!bProcUUIDFailed)
1147   Объявляет — int32 Handle = open("/proc/sys/kernel/random/uuid", O_RDONLY);
1148   Если (Handle != -1)
1150     Объявляет — char LineBuffer[36];
1151     Объявляет — int ReadBytes = read(Handle, LineBuffer, 36);
1152     Вызывает close(Handle)
1153     Если (ReadBytes == 36)
1155       Записывает в Result.A значение FROM_HEX(LineBuffer[0]) << 28 | FROM_HEX(LineBuffer[1]) << 24 | FROM_HEX(LineBuffer[2]) << 20 | FROM_HEX(LineBuffer[3]) << 16 | FROM_HEX(LineBuffer[4]) << 12 | FROM_HEX(LineBuffer[5]) << 8 | FROM_HEX(LineBuffer[6]) << 4 | FROM_HEX(LineBuffer[7])
1157       Записывает в Result.B значение FROM_HEX(LineBuffer[9]) << 28 | FROM_HEX(LineBuffer[10]) << 24 | FROM_HEX(LineBuffer[11]) << 20 | FROM_HEX(LineBuffer[12]) << 16 | FROM_HEX(LineBuffer[14]) << 12 | FROM_HEX(LineBuffer[15]) << 8 | FROM_HEX(LineBuffer[16]) << 4 | FROM_HEX(LineBuffer[17])
1159       Записывает в Result.C значение FROM_HEX(LineBuffer[19]) << 28 | FROM_HEX(LineBuffer[20]) << 24 | FROM_HEX(LineBuffer[21]) << 20 | FROM_HEX(LineBuffer[22]) << 16 | FROM_HEX(LineBuffer[24]) << 12 | FROM_HEX(LineBuffer[25]) << 8 | FROM_HEX(LineBuffer[26]) << 4 | FROM_HEX(LineBuffer[27])
1161       Записывает в Result.D значение FROM_HEX(LineBuffer[28]) << 28 | FROM_HEX(LineBuffer[29]) << 24 | FROM_HEX(LineBuffer[30]) << 20 | FROM_HEX(LineBuffer[31]) << 16 | FROM_HEX(LineBuffer[32]) << 12 | FROM_HEX(LineBuffer[33]) << 8 | FROM_HEX(LineBuffer[34]) << 4 | FROM_HEX(LineBuffer[35])
1163       Завершает вызов без значения
1166   Записывает в bProcUUIDFailed значение true
1169 Операция — #undef FROM_HEX
1172 Вызывает FGenericPlatformMisc::CreateGuid(Result)
```

<a id="sym-1187720"></a>

## DefaultCrashHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1178 · function

```
void DefaultCrashHandler(const FAndroidCrashContext & Context)
```

AST · строки 1178–1203

```
1180 Объявляет — static int32 bHasEntered = 0;
1181 Если (FPlatformAtomics::InterlockedCompareExchange(&bHasEntered, 1, 0) == 0)
1183   Объявляет — const SIZE_T StackTraceSize = 65535;
1184   Объявляет — ANSICHAR StackTrace[StackTraceSize];
1185   Записывает в StackTrace[0] значение 0
1187   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Starting StackWalk..."))
1190   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 0, Context.Context)
1191   Вызывает UE_LOGF(LogAndroid, Error, "\n%ls\n", ANSI_TO_TCHAR(StackTrace))
1193   Если (GLog)
1195     Вызывает GLog->Panic()
1198   Если (GWarn)
1200     Вызывает GWarn->Flush()
```

<a id="sym-1187721"></a>

## SignalToString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1220 · function

```
const char * SignalToString(int32 Signal)
```

AST · строки 1220–1241

```
1222 Выбор ветви — switch (Signal)
1224   Ветка SIGQUIT
1225     Возвращает "SIGQUIT"
1226   Ветка SIGILL
1227     Возвращает "SIGILL"
1228   Ветка SIGFPE
1229     Возвращает "SIGFPE"
1230   Ветка SIGBUS
1231     Возвращает "SIGBUS"
1232   Ветка SIGSEGV
1233     Возвращает "SIGSEGV"
1234   Ветка SIGSYS
1235     Возвращает "SIGSYS"
1236   Ветка SIGABRT
1237     Возвращает "SIGABRT"
1238   Ветка default
1239     Возвращает FAndroidCrashContext::ItoANSI(Signal,16, 16)
```

<a id="sym-1187722"></a>

## FThreadCallstackSignalHandler::Init

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1269 · function

```
void FThreadCallstackSignalHandler::Init()
```

AST · строки 1269–1273

```
1271 Вызывает FSignalHandler<FThreadCallstackSignalHandler>::Init(THREADBACKTRACE_SIGNAL_FWD)
1272 Вызывает HookTargetSignal()
```

<a id="sym-1187723"></a>

## FThreadCallstackSignalHandler::Release

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1275 · function

```
void FThreadCallstackSignalHandler::Release()
```

AST · строки 1275–1279

```
1277 Вызывает RestorePreviousTargetSignalHandler()
1278 Вызывает FSignalHandler<FThreadCallstackSignalHandler>::Release()
```

<a id="sym-1187724"></a>

## FThreadCallstackSignalHandler::OnTargetSignal

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1282 · function

```
void FThreadCallstackSignalHandler::OnTargetSignal(int Signal,siginfo * Info,void * Context)
```

AST · строки 1282–1290

```
1284 Цикл с условием — while (FPlatformAtomics::InterlockedCompareExchange(&handling_signal, 1, 0) != 0)
1286   Вызывает FPlatformProcess::SleepNoStats(0.0f)
1288 Вызывает FSignalHandler<FThreadCallstackSignalHandler>::ForwardSignal(Signal, Info, Context)
1289 Вызывает FPlatformAtomics::AtomicStore(&handling_signal, 0)
```

<a id="sym-1187725"></a>

## FThreadCallstackSignalHandler::HandleTargetSignal

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1292 · function

```
void FThreadCallstackSignalHandler::HandleTargetSignal(int Signal,siginfo * Info,void * Context,uint32 CrashingThreadId)
```

Передаёт управление FPlatformStackWalk::HandleBackTraceSignal с аргументами Info, Context. Сам вызов записан как отдельная инструкция.

AST · строки 1292–1295

```
1294 Вызывает FPlatformStackWalk::HandleBackTraceSignal(Info, Context)
```

<a id="sym-1187726"></a>

## FThreadCallstackSignalHandler::HookTargetSignal

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1297 · function

```
void FThreadCallstackSignalHandler::HookTargetSignal()
```

AST · строки 1297–1307

```
1299 Вызывает check(bSignalHooked == false)
1300 Объявляет — struct sigaction ActionForThread;
1301 Вызывает FMemory::Memzero(ActionForThread)
1302 Вызывает sigfillset(&ActionForThread.sa_mask)
1303 Записывает в ActionForThread.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1304 Записывает в ActionForThread.sa_sigaction значение &OnTargetSignal
1305 Вызывает sigaction(THREAD_CALLSTACK_GENERATOR, &ActionForThread, &PreviousActionForThreadGenerator)
1306 Записывает в bSignalHooked значение true
```

<a id="sym-1187727"></a>

## FThreadCallstackSignalHandler::RestorePreviousTargetSignalHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1309 · function

```
void FThreadCallstackSignalHandler::RestorePreviousTargetSignalHandler()
```

AST · строки 1309–1316

```
1311 Если (bSignalHooked)
1313   Записывает в bSignalHooked значение false
1314   Вызывает sigaction(THREAD_CALLSTACK_GENERATOR, &PreviousActionForThreadGenerator, nullptr)
```

<a id="sym-1187728"></a>

## FAndroidMisc::CodeToString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1323 · function

```
const ANSICHAR * FAndroidMisc::CodeToString(int Signal,int si_code)
```

AST · строки 1323–1382

```
1325 Выбор ветви — switch (Signal)
1327   Ветка SIGILL
1329     Выбор ветви — switch (si_code)
1332       Ветка ILL_ILLOPC
1332         Возвращает "ILL_ILLOPC"
1333       Ветка ILL_ILLOPN
1333         Возвращает "ILL_ILLOPN"
1334       Ветка ILL_ILLADR
1334         Возвращает "ILL_ILLADR"
1335       Ветка ILL_ILLTRP
1335         Возвращает "ILL_ILLTRP"
1336       Ветка ILL_PRVOPC
1336         Возвращает "ILL_PRVOPC"
1337       Ветка ILL_PRVREG
1337         Возвращает "ILL_PRVREG"
1338       Ветка ILL_COPROC
1338         Возвращает "ILL_COPROC"
1339       Ветка ILL_BADSTK
1339         Возвращает "ILL_BADSTK"
1342     Выходит из ближайшего цикла или switch — break;
1343   Ветка SIGFPE
1345     Выбор ветви — switch (si_code)
1348       Ветка FPE_INTDIV
1348         Возвращает "FPE_INTDIV"
1349       Ветка FPE_INTOVF
1349         Возвращает "FPE_INTOVF"
1350       Ветка FPE_FLTDIV
1350         Возвращает "FPE_FLTDIV"
1351       Ветка FPE_FLTOVF
1351         Возвращает "FPE_FLTOVF"
1352       Ветка FPE_FLTUND
1352         Возвращает "FPE_FLTUND"
1353       Ветка FPE_FLTRES
1353         Возвращает "FPE_FLTRES"
1354       Ветка FPE_FLTINV
1354         Возвращает "FPE_FLTINV"
1355       Ветка FPE_FLTSUB
1355         Возвращает "FPE_FLTSUB"
1358     Выходит из ближайшего цикла или switch — break;
1359   Ветка SIGBUS
1361     Выбор ветви — switch (si_code)
1364       Ветка BUS_ADRALN
1364         Возвращает "BUS_ADRALN"
1365       Ветка BUS_ADRERR
1365         Возвращает "BUS_ADRERR"
1366       Ветка BUS_OBJERR
1366         Возвращает "BUS_OBJERR"
1369     Выходит из ближайшего цикла или switch — break;
1370   Ветка SIGSEGV
1372     Выбор ветви — switch (si_code)
1375       Ветка SEGV_MAPERR
1375         Возвращает "SEGV_MAPERR"
1376       Ветка SEGV_ACCERR
1376         Возвращает "SEGV_ACCERR"
1379     Выходит из ближайшего цикла или switch — break;
1381 Возвращает FAndroidCrashContext::ItoANSI(si_code, 10, 0)
```

<a id="sym-1187729"></a>

## FAndroidMisc::GetFatalSignalMessage

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1384 · function

```
FString FAndroidMisc::GetFatalSignalMessage(int Signal,siginfo * Info)
```

AST · строки 1384–1408

```
1386 Объявляет — const int MessageSize = 255;
1387 Объявляет — char AnsiMessage[MessageSize];
1388 Вызывает FCStringAnsi::Strncpy(AnsiMessage, "Caught signal : ", MessageSize)
1389 Вызывает FCStringAnsi::Strcat(AnsiMessage, SignalToString(Signal))
1390 Вызывает FCStringAnsi::Strcat(AnsiMessage, " (")
1391 Вызывает FCStringAnsi::Strcat(AnsiMessage, CodeToString(Signal, Info->si_code))
1392 Вызывает FCStringAnsi::Strcat(AnsiMessage, ")")
1393 Выбор ветви — switch (Signal)
1395   Ветка SIGILL
1396   Ветка SIGFPE
1397   Ветка SIGSEGV
1398   Ветка SIGBUS
1399   Ветка SIGTRAP
1401     Вызывает FCStringAnsi::Strcat(AnsiMessage, " fault address 0x")
1402     Вызывает FCStringAnsi::Strcat(AnsiMessage, FAndroidCrashContext::ItoANSI((uintptr_t)Info->si_addr, 16, 16))
1403     Выходит из ближайшего цикла или switch — break;
1407 Возвращает ANSI_TO_TCHAR(AnsiMessage)
```

<a id="sym-1187730"></a>

## FAndroidMisc::OverrideFatalSignalHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1412 · function

```
void FAndroidMisc::OverrideFatalSignalHandler(void (* FatalSignalHandlerOverrideFunc)(int Signal,struct siginfo * Info,void * Context,uint32 CrashingThreadId))
```

Выполняет присваивание GFatalSignalHandlerOverrideFunc из FatalSignalHandlerOverrideFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1412–1415

```
1414 Записывает в GFatalSignalHandlerOverrideFunc значение FatalSignalHandlerOverrideFunc
```

<a id="sym-1187731"></a>

## FFatalSignalHandler::Init

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1425 · function

```
void FFatalSignalHandler::Init()
```

AST · строки 1425–1429

```
1427 Вызывает FSignalHandler<FFatalSignalHandler>::Init(FATAL_SIGNAL_FWD)
1428 Вызывает HookTargetSignals()
```

<a id="sym-1187732"></a>

## FFatalSignalHandler::Release

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1431 · function

```
void FFatalSignalHandler::Release()
```

AST · строки 1431–1435

```
1433 Вызывает RestorePreviousTargetSignalHandlers()
1434 Вызывает FSignalHandler<FFatalSignalHandler>::Release()
```

<a id="sym-1187733"></a>

## FFatalSignalHandler::IsInFatalSignalHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1437 · function

```
bool FFatalSignalHandler::IsInFatalSignalHandler()
```

AST · строки 1437–1440

```
1439 Возвращает FPlatformAtomics::AtomicRead(&handling_fatal_signal) > 0
```

<a id="sym-1187734"></a>

## FFatalSignalHandler::EnterFatalCrash

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1444 · function

```
void FFatalSignalHandler::EnterFatalCrash()
```

AST · строки 1444–1453

```
1447 Если (FPlatformAtomics::InterlockedIncrement(&handling_fatal_signal) != 1)
1449   Вызывает FPlatformProcess::SleepNoStats(60.0f)
1451   Вызывает _exit(1)
```

<a id="sym-1187735"></a>

## FFatalSignalHandler::OnTargetSignal

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1455 · function

```
void FFatalSignalHandler::OnTargetSignal(int Signal,siginfo * Info,void * Context)
```

AST · строки 1455–1463

```
1457 Вызывает EnterFatalCrash()
1458 Вызывает FSignalHandler<FFatalSignalHandler>::ForwardSignal(Signal, Info, Context)
1459 Вызывает RestorePreviousTargetSignalHandlers()
1462 Вызывает raise(Signal)
```

<a id="sym-1187736"></a>

## FFatalSignalHandler::HandleTargetSignal

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1465 · function

```
void FFatalSignalHandler::HandleTargetSignal(int Signal,siginfo * Info,void * Context,uint32 CrashingThreadId)
```

AST · строки 1465–1491

```
1467 Если (GFatalSignalHandlerOverrideFunc)
1469   Вызывает GFatalSignalHandlerOverrideFunc(Signal, Info, Context, CrashingThreadId)
1471 Иначе
1474   Вызывает FPlatformMallocCrash::Get().SetAsGMalloc()
1476   Объявляет — FString Message = FAndroidMisc::GetFatalSignalMessage(Signal, Info);
1477   Объявляет — FAndroidCrashContext CrashContext(ECrashContextType::Crash, *Message);
1479   Вызывает CrashContext.InitFromSignal(Signal, Info, Context, CrashingThreadId)
1480   Вызывает CrashContext.CaptureCrashInfo()
1481   Если (GCrashHandlerPointer)
1483     Вызывает GCrashHandlerPointer(CrashContext)
1485   Иначе
1488     Вызывает DefaultCrashHandler(CrashContext)
```

<a id="sym-1187737"></a>

## FFatalSignalHandler::HookTargetSignals

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1493 · function

```
void FFatalSignalHandler::HookTargetSignals()
```

AST · строки 1493–1510

```
1495 Вызывает check(PreviousSignalHandlersValid == false)
1497 Объявляет — struct sigaction Action;
1498 Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
1499 Записывает в Action.sa_sigaction значение &OnTargetSignal
1501 Вызывает sigfillset(&Action.sa_mask)
1502 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1504 Цикл — for (int32 i = 0; i < NumTargetSignals; ++i)
1506   Объявляет — int result = sigaction(TargetSignals[i], &Action, &PrevActions[i]);
1507   Вызывает UE_CLOGF(result != 0, LogAndroid, Error, "sigaction(%d) failed to set: %d, errno = %x ", i, result, errno)
1509 Записывает в PreviousSignalHandlersValid значение true
```

<a id="sym-1187738"></a>

## FFatalSignalHandler::RestorePreviousTargetSignalHandlers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1512 · function

```
void FFatalSignalHandler::RestorePreviousTargetSignalHandlers()
```

AST · строки 1512–1523

```
1514 Если (PreviousSignalHandlersValid)
1516   Цикл — for (int32 i = 0; i < NumTargetSignals; ++i)
1518     Объявляет — int result = sigaction(TargetSignals[i], &PrevActions[i], NULL);
1519     Вызывает UE_CLOGF(result != 0, LogAndroid, Error, "sigaction(%d) failed to set prev action: %d, errno = %x ", i, result, errno)
1521   Записывает в PreviousSignalHandlersValid значение false
```

<a id="sym-1187739"></a>

## SetDefaultSignalHandlers

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1535 · function

```
void SetDefaultSignalHandlers()
```

AST · строки 1535–1546

```
1537 Объявляет — struct sigaction Action;
1538 Вызывает FMemory::Memzero(&Action, sizeof(struct sigaction))
1539 Записывает в Action.sa_handler значение SIG_DFL
1540 Вызывает sigemptyset(&Action.sa_mask)
1542 Цикл — for (int32 i = 0; i < NumTargetSignals; ++i)
1544   Вызывает sigaction(TargetSignals[i], &Action, NULL)
```

<a id="sym-1187740"></a>

## FAndroidMisc::IsInSignalHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1548 · function

```
bool FAndroidMisc::IsInSignalHandler()
```

AST · строки 1548–1555

```
1550 Ветка препроцессора — #if ANDROID_HAS_RTSIGNALS
1551   Возвращает FFatalSignalHandler::IsInFatalSignalHandler()
1552   Ветка препроцессора — #else
1553     Возвращает false
```

<a id="sym-1187741"></a>

## FAndroidMisc::TriggerCrashHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1557 · function

```
void FAndroidMisc::TriggerCrashHandler(ECrashContextType InType,const TCHAR * InErrorMessage,const TCHAR * OverrideCallstack)
```

AST · строки 1557–1596

```
1559 Если (InType != ECrashContextType::Crash)
1562   Если (GLog)
1564     Вызывает GLog->Panic()
1566   Если (GWarn)
1568     Вызывает GWarn->Flush()
1570   Если (GError)
1572     Вызывает GError->Flush()
1576 Объявляет — FAndroidCrashContext CrashContext(InType, InErrorMessage);
1578 Если (OverrideCallstack)
1580   Вызывает CrashContext.SetOverrideCallstack(OverrideCallstack)
1582 Иначе
1584   Вызывает CrashContext.CaptureCrashInfo()
1587 Если (GCrashHandlerPointer)
1589   Вызывает GCrashHandlerPointer(CrashContext)
1591 Иначе
1594   Вызывает DefaultCrashHandler(CrashContext)
```

<a id="sym-1187742"></a>

## FAndroidMisc::SetCrashHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1598 · function

```
void FAndroidMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

AST · строки 1598–1616

```
1600 Ветка препроцессора — #if ANDROID_HAS_RTSIGNALS
1601   Вызывает UE_LOGF(LogAndroid, Log, "Setting Crash Handler = %p", CrashHandler)
1603   Записывает в GCrashHandlerPointer значение CrashHandler
1605   Вызывает FFatalSignalHandler::Release()
1606   Вызывает FThreadCallstackSignalHandler::Release()
1608   Если ((PTRINT)CrashHandler == -1)
1610     Завершает вызов без значения
1613   Вызывает FFatalSignalHandler::Init()
1614   Вызывает FThreadCallstackSignalHandler::Init()
```

<a id="sym-1187743"></a>

## FAndroidMisc::GetUseVirtualJoysticks

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1618 · function

```
bool FAndroidMisc::GetUseVirtualJoysticks()
```

AST · строки 1618–1642

```
1621 Если (FParse::Param(FCommandLine::Get(), TEXT("joystick")))
1623   Возвращает false
1627 Если (FAndroidMisc::GetDeviceMake() == FString("Amazon"))
1629   Если (FAndroidMisc::GetDeviceModel().StartsWith(TEXT("AFT")))
1631     Возвращает false
1636 Если (FAndroidMisc::GetDeviceMake() == FString("Oculus"))
1638   Возвращает false
1641 Возвращает true
```

<a id="sym-1187744"></a>

## FAndroidMisc::SupportsTouchInput

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1644 · function

```
bool FAndroidMisc::SupportsTouchInput()
```

AST · строки 1644–1662

```
1647 Если (FAndroidMisc::GetDeviceMake() == FString("Amazon"))
1649   Если (FAndroidMisc::GetDeviceModel().StartsWith(TEXT("AFT")))
1651     Возвращает false
1656 Если (FAndroidMisc::GetDeviceMake() == FString("Oculus"))
1658   Возвращает false
1661 Возвращает true
```

<a id="sym-1187745"></a>

## FAndroidMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1664 · function

```
const TCHAR * FAndroidMisc::GetDefaultDeviceProfileName()
```

AST · строки 1664–1667

```
1666 Возвращает ANDROID_DEFAULT_DEVICE_PROFILE_NAME
```

<a id="sym-1187746"></a>

## AndroidThunkCpp_RegisterForRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1669 · prototype

```
void AndroidThunkCpp_RegisterForRemoteNotifications()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187747"></a>

## AndroidThunkCpp_UnregisterForRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1670 · prototype

```
void AndroidThunkCpp_UnregisterForRemoteNotifications()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187748"></a>

## AndroidThunkCpp_IsAllowedRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1671 · prototype

```
bool AndroidThunkCpp_IsAllowedRemoteNotifications()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187749"></a>

## AndroidThunkCpp_OnAudioFocusChangedListenersUpdated

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1673 · prototype

```
void AndroidThunkCpp_OnAudioFocusChangedListenersUpdated(bool bInHasListeners)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187750"></a>

## FAndroidMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1675 · function

```
void FAndroidMisc::RegisterForRemoteNotifications()
```

AST · строки 1675–1680

```
1677 Ветка препроцессора — #if USE_ANDROID_JNI
1678   Вызывает AndroidThunkCpp_RegisterForRemoteNotifications()
```

<a id="sym-1187751"></a>

## FAndroidMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1682 · function

```
void FAndroidMisc::UnregisterForRemoteNotifications()
```

AST · строки 1682–1687

```
1684 Ветка препроцессора — #if USE_ANDROID_JNI
1685   Вызывает AndroidThunkCpp_UnregisterForRemoteNotifications()
```

<a id="sym-1187752"></a>

## FAndroidMisc::IsAllowedRemoteNotifications

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1689 · function

```
bool FAndroidMisc::IsAllowedRemoteNotifications()
```

AST · строки 1689–1696

```
1691 Ветка препроцессора — #if USE_ANDROID_JNI
1692   Возвращает AndroidThunkCpp_IsAllowedRemoteNotifications()
1693   Ветка препроцессора — #else
1694     Возвращает false
```

<a id="sym-1187753"></a>

## FAndroidMisc::RegisterAudioFocusChangedEventListener

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1698 · function

```
FDelegateHandle FAndroidMisc::RegisterAudioFocusChangedEventListener(const FOnAudioFocusChangedDelegate Callback)
```

AST · строки 1698–1705

```
1700 Если (!FCoreDelegates::AudioFocusChangedDelegate.IsBound())
1702   Вызывает AndroidThunkCpp_OnAudioFocusChangedListenersUpdated(true)
1704 Возвращает FCoreDelegates::AudioFocusChangedDelegate.Add(Callback)
```

<a id="sym-1187754"></a>

## FAndroidMisc::UnregisterAudioFocusChangedEventListener

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1707 · function

```
void FAndroidMisc::UnregisterAudioFocusChangedEventListener(const FDelegateHandle DelegateHandle)
```

AST · строки 1707–1714

```
1709 Вызывает FCoreDelegates::AudioFocusChangedDelegate.Remove(DelegateHandle)
1710 Если (!FCoreDelegates::AudioFocusChangedDelegate.IsBound())
1712   Вызывает AndroidThunkCpp_OnAudioFocusChangedListenersUpdated(false)
```

<a id="sym-1187755"></a>

## UE::Jni::FGameActivity::nativeOnAudioFocusChanged

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1717 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnAudioFocusChanged(JNIEnv * jenv,jobject thiz,jint FocusChange)
```

Границы Ctags · строки 1717–1726

```
1719 Если (FTaskGraphInterface::IsRunning())
1721   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([FocusChange]() { FCoreDelegates::AudioFocusChangedDelegate.Broadcast(static_cast<EAndroidAudioFocusChange>(FocusChange) == EAndroidAudioFocusChange::Gain); }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-1187756"></a>

## UE::Jni::FGameActivity::nativeOnAudioFocusChanged::__anon01ed476d0802

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1722 · function

```
UE::Jni::FGameActivity::nativeOnAudioFocusChanged::__anon01ed476d0802()
```

Лямбда AST · строки 1722–1724

```
1721 Захват лямбды — [FocusChange]
1723 Вызывает FCoreDelegates::AudioFocusChangedDelegate.Broadcast(static_cast<EAndroidAudioFocusChange>(FocusChange) == EAndroidAudioFocusChange::Gain)
```

<a id="sym-1187757"></a>

## HandleNewIntentUri_GameThread

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1730 · function

```
void HandleNewIntentUri_GameThread()
```

AST · строки 1730–1760

```
1732 Объявляет — static FTSTicker::FDelegateHandle ProtocolActivationTickerHandle;
1734 Если (GAndroidBroadcastIntentData && !PendingProtocolActivationUri.IsEmpty())
1736   Если (!ProtocolActivationTickerHandle.IsValid())
1738     Записывает в ProtocolActivationTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [](float) { if (FCoreDelegates::OnActivatedByProtocol.IsBound()) { FCoreDelegates::OnActivatedByProtocol.Broadcast(PendingProtocolActivationUri, PLATFORMUSERID_NONE); PendingProtocolActivationUri.Reset(); ProtocolActivationTickerHandle.Reset(); return false; // remove from ticker } return true; // try again next tick } ))
1755 Иначе
1755   Если (ProtocolActivationTickerHandle.IsValid())
1757     Вызывает FTSTicker::RemoveTicker(ProtocolActivationTickerHandle)
1758     Вызывает ProtocolActivationTickerHandle.Reset()
```

<a id="sym-1187758"></a>

## HandleNewIntentUri_GameThread::__anon01ed476d0902

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1740 · function

```
HandleNewIntentUri_GameThread::__anon01ed476d0902(float)
```

Лямбда AST · строки 1740–1751

```
1739 Захват лямбды — []
1741 Если (FCoreDelegates::OnActivatedByProtocol.IsBound())
1743   Вызывает FCoreDelegates::OnActivatedByProtocol.Broadcast(PendingProtocolActivationUri, PLATFORMUSERID_NONE)
1745   Вызывает PendingProtocolActivationUri.Reset()
1746   Вызывает ProtocolActivationTickerHandle.Reset()
1747   Возвращает false
1750 Возвращает true
```

<a id="sym-1187759"></a>

## FAndroidMisc::GetPendingActivationProtocol

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1762 · function

```
FString FAndroidMisc::GetPendingActivationProtocol()
```

AST · строки 1762–1765

```
1764 Возвращает PendingProtocolActivationUri
```

<a id="sym-1187760"></a>

## FAndroidMisc::HandleNewIntentUri

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1767 · function

```
void FAndroidMisc::HandleNewIntentUri(const FString & IntentUri)
```

AST · строки 1767–1779

```
1769 Записывает в PendingProtocolActivationUri значение IntentUri
1772 Если (!PendingProtocolActivationUri.IsEmpty() && FTaskGraphInterface::IsRunning())
1774   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { HandleNewIntentUri_GameThread(); }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-1187761"></a>

## FAndroidMisc::HandleNewIntentUri::__anon01ed476d0a02

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1775 · function

```
FAndroidMisc::HandleNewIntentUri::__anon01ed476d0a02()
```

Лямбда AST · строки 1775–1777

```
1774 Захват лямбды — []
1776 Вызывает HandleNewIntentUri_GameThread()
```

<a id="sym-1187762"></a>

## FAndroidMisc::GetSystemFontBytes

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1781 · function

```
TArray<uint8> FAndroidMisc::GetSystemFontBytes()
```

AST · строки 1781–1791

```
1783 Ветка препроцессора — #if USE_ANDROID_FILE
1784   Объявляет — TArray<uint8> FontBytes;
1785   Объявляет — static FString FullFontPath = GFontPathBase + FString("DroidSans.ttf");
1786   Вызывает FFileHelper::LoadFileToArray(FontBytes, *FullFontPath)
1787   Возвращает FontBytes
1788   Ветка препроцессора — #else
1789     Возвращает FGenericPlatformMisc::GetSystemFontBytes()
```

<a id="sym-1187763"></a>

## FAndroidMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1793 · function

```
class:IPlatformChunkInstall * FAndroidMisc::GetPlatformChunkInstall()
```

AST · строки 1793–1825

```
1795 Объявляет — static IPlatformChunkInstall* ChunkInstall = nullptr;
1796 Объявляет — static bool bIniChecked = false;
1797 Если (!ChunkInstall || !bIniChecked)
1799   Объявляет — FString ProviderName;
1800   Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = nullptr;
1801   Если (!GEngineIni.IsEmpty())
1803     Объявляет — FString InstallModule;
1804     Вызывает GConfig->GetString(TEXT("StreamingInstall"), TEXT("DefaultProviderName"), InstallModule, GEngineIni)
1805     Объявляет — FModuleStatus Status;
1806     Если (FModuleManager::Get().QueryModule(*InstallModule, Status))
1808       Записывает в PlatformChunkInstallModule значение FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(*InstallModule)
1809       Если (PlatformChunkInstallModule != nullptr)
1812         Записывает в ChunkInstall значение PlatformChunkInstallModule->GetPlatformChunkInstall()
1815     Записывает в bIniChecked значение true
1817   Если (!ChunkInstall)
1820     Записывает в ChunkInstall значение FGenericPlatformMisc::GetPlatformChunkInstall()
1824 Возвращает ChunkInstall
```

<a id="sym-1187764"></a>

## FAndroidMisc::PrepareMobileHaptics

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1827 · function

```
void FAndroidMisc::PrepareMobileHaptics(EMobileHapticsType Type)
```

AST · строки 1827–1829

```
1828 Пустое тело функции.
```

<a id="sym-1187765"></a>

## FAndroidMisc::TriggerMobileHaptics

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1831 · function

```
void FAndroidMisc::TriggerMobileHaptics()
```

AST · строки 1831–1840

```
1833 Ветка препроцессора — #if USE_ANDROID_JNI
1834   Объявляет — extern void AndroidThunkCpp_Vibrate(int32 Intensity, int32 Duration);
1838   Вызывает AndroidThunkCpp_Vibrate(255, 10)
```

<a id="sym-1187766"></a>

## FAndroidMisc::ReleaseMobileHaptics

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1842 · function

```
void FAndroidMisc::ReleaseMobileHaptics()
```

AST · строки 1842–1845

```
1843 Пустое тело функции.
```

<a id="sym-1187767"></a>

## FAndroidMisc::ShareURL

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1847 · function

```
void FAndroidMisc::ShareURL(const FString & URL,const FText & Description,int32 LocationHintX,int32 LocationHintY)
```

AST · строки 1847–1853

```
1849 Ветка препроцессора — #if USE_ANDROID_JNI
1850   Объявляет — extern void AndroidThunkCpp_ShareURL(const FString& URL, const FText& Description, const FText& SharePrompt, int32 LocationHintX, int32 LocationHintY);
1851   Вызывает AndroidThunkCpp_ShareURL(URL, Description, NSLOCTEXT("AndroidMisc", "ShareURL", "Share URL"), LocationHintX, LocationHintY)
```

<a id="sym-1187768"></a>

## FAndroidMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1855 · function

```
FString FAndroidMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

AST · строки 1855–1877

```
1857 Ветка препроцессора — #if USE_ANDROID_JNI
1858   Объявляет — AAssetManager* AssetMgr = AndroidThunkCpp_GetAssetManager();
1859   Объявляет — AAsset* asset = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*RelativePath), AASSET_MODE_BUFFER);
1861   Если (asset)
1863     Объявляет — const void* FileContents = (const ANSICHAR*)AAsset_getBuffer(asset);
1864     Объявляет — int32 FileLength = AAsset_getLength(asset);
1866     Объявляет — TArray<ANSICHAR> TextContents;
1867     Вызывает TextContents.AddUninitialized(FileLength + 1)
1868     Вызывает FMemory::Memcpy(TextContents.GetData(), FileContents, FileLength)
1869     Записывает в TextContents[FileLength] значение 0
1871     Вызывает AAsset_close(asset)
1873     Возвращает FString(ANSI_TO_TCHAR(TextContents.GetData()))
1876 Возвращает FString()
```

<a id="sym-1187769"></a>

## FAndroidMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1879 · function

```
bool FAndroidMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

AST · строки 1879–1897

```
1881 Ветка препроцессора — #if USE_ANDROID_JNI
1882   Если (!FPathViews::IsRelativePath(RelativePath))
1884     Вызывает UE_LOGF(LogAndroid, Warning, "FileExistsInPlatformPackage: expected a relative path, but received %ls", *RelativePath)
1885     Возвращает false
1888   Объявляет — AAssetManager* AssetMgr = AndroidThunkCpp_GetAssetManager();
1889   Объявляет — AAsset* asset = AAssetManager_open(AssetMgr, TCHAR_TO_UTF8(*RelativePath), AASSET_MODE_UNKNOWN);
1890   Если (asset)
1892     Вызывает AAsset_close(asset)
1893     Возвращает true
1896 Возвращает false
```

<a id="sym-1187770"></a>

## FAndroidMisc::SetVersionInfo

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1899 · function

```
void FAndroidMisc::SetVersionInfo(FString InAndroidVersion,int32 InTargetSDKVersion,FString InDeviceMake,FString InDeviceModel,FString InDeviceBuildNumber,FString InOSLanguage,FString InProductName)
```

AST · строки 1899–1910

```
1901 Записывает в AndroidVersion значение InAndroidVersion
1902 Записывает в AndroidMajorVersion значение FCString::Atoi(*InAndroidVersion)
1903 Записывает в TargetSDKVersion значение InTargetSDKVersion
1904 Записывает в DeviceMake значение InDeviceMake
1905 Записывает в DeviceModel значение InDeviceModel
1906 Записывает в DeviceBuildNumber значение InDeviceBuildNumber
1907 Записывает в OSLanguage значение InOSLanguage
1908 Записывает в ProductName значение InProductName
1909 Вызывает UE_LOGF(LogAndroid, Display, "Android Version: %ls, Make: %ls, Model: %ls, BuildNumber: %ls, Language: %ls, Product name: %ls", *AndroidVersion, *DeviceMake, *DeviceModel, *DeviceBuildNumber, *OSLanguage, ProductName.IsEmpty() ? TEXT("[not set]") : *ProductName)
```

<a id="sym-1187771"></a>

## FAndroidMisc::GetAndroidVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1912 · function

```
const FString FAndroidMisc::GetAndroidVersion()
```

AST · строки 1912–1915

```
1914 Возвращает AndroidVersion
```

<a id="sym-1187772"></a>

## FAndroidMisc::GetAndroidMajorVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1917 · function

```
int32 FAndroidMisc::GetAndroidMajorVersion()
```

AST · строки 1917–1920

```
1919 Возвращает AndroidMajorVersion
```

<a id="sym-1187773"></a>

## FAndroidMisc::GetTargetSDKVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1922 · function

```
int32 FAndroidMisc::GetTargetSDKVersion()
```

AST · строки 1922–1925

```
1924 Возвращает TargetSDKVersion
```

<a id="sym-1187774"></a>

## FAndroidMisc::GetDeviceMake

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1927 · function

```
const FString FAndroidMisc::GetDeviceMake()
```

AST · строки 1927–1930

```
1929 Возвращает DeviceMake
```

<a id="sym-1187775"></a>

## FAndroidMisc::GetDeviceModel

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1932 · function

```
const FString FAndroidMisc::GetDeviceModel()
```

AST · строки 1932–1935

```
1934 Возвращает DeviceModel
```

<a id="sym-1187776"></a>

## FAndroidMisc::GetDeviceBuildNumber

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1937 · function

```
const FString FAndroidMisc::GetDeviceBuildNumber()
```

AST · строки 1937–1940

```
1939 Возвращает DeviceBuildNumber
```

<a id="sym-1187777"></a>

## FAndroidMisc::GetOSLanguage

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1942 · function

```
const FString FAndroidMisc::GetOSLanguage()
```

AST · строки 1942–1945

```
1944 Возвращает OSLanguage
```

<a id="sym-1187778"></a>

## FAndroidMisc::GetProductName

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1947 · function

```
const FString FAndroidMisc::GetProductName()
```

AST · строки 1947–1950

```
1949 Возвращает ProductName
```

<a id="sym-1187779"></a>

## FAndroidMisc::GetProjectVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1952 · function

```
const FString FAndroidMisc::GetProjectVersion()
```

Возвращает результат FString::FromInt с аргументами GAndroidPackageVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1952–1954

```
1953 Возвращает FString::FromInt(GAndroidPackageVersion)
```

<a id="sym-1187780"></a>

## FAndroidMisc::GetDefaultLocale

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1956 · function

```
FString FAndroidMisc::GetDefaultLocale()
```

AST · строки 1956–1959

```
1958 Возвращает OSLanguage
```

<a id="sym-1187781"></a>

## FAndroidMisc::GetVolumeButtonsHandledBySystem

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1961 · function

```
bool FAndroidMisc::GetVolumeButtonsHandledBySystem()
```

AST · строки 1961–1964

```
1963 Возвращает VolumeButtonsHandledBySystem
```

<a id="sym-1187782"></a>

## FAndroidMisc::SetVolumeButtonsHandledBySystem

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1966 · function

```
void FAndroidMisc::SetVolumeButtonsHandledBySystem(bool enabled)
```

Выполняет присваивание VolumeButtonsHandledBySystem из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1966–1969

```
1968 Записывает в VolumeButtonsHandledBySystem значение enabled
```

<a id="sym-1187783"></a>

## FAndroidMisc::GetAndroidBuildVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 1972 · function

```
int32 FAndroidMisc::GetAndroidBuildVersion()
```

AST · строки 1972–1996

```
1974 Если (AndroidBuildVersion > 0)
1976   Возвращает AndroidBuildVersion
1978 Если (AndroidBuildVersion <= 0)
1980   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
1981   Если (nullptr != JEnv)
1983     Объявляет — jclass Class = AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/GameActivity");
1984     Если (nullptr != Class)
1986       Объявляет — jfieldID Field = JEnv->GetStaticFieldID(Class, "ANDROID_BUILD_VERSION", "I");
1987       Если (nullptr != Field)
1989         Записывает в AndroidBuildVersion значение JEnv->GetStaticIntField(Class, Field)
1991       Вызывает JEnv->DeleteGlobalRef(Class)
1995 Возвращает AndroidBuildVersion
```

<a id="sym-1187784"></a>

## FAndroidMisc::SetForceUnsupported

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2000 · function

```
void FAndroidMisc::SetForceUnsupported(bool bInOverride)
```

Выполняет присваивание bForceUnsupported из bInOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2000–2003

```
2002 Записывает в bForceUnsupported значение bInOverride
```

<a id="sym-1187785"></a>

## FAndroidMisc::IsSupportedAndroidDevice

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2006 · function

```
bool FAndroidMisc::IsSupportedAndroidDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 2006–2031

```
2008 Объявляет — static bool bChecked = false;
2009 Объявляет — static bool bSupported = true;
2011 Если (!bChecked)
2013   Записывает в bChecked значение true
2015   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
2016   Если (nullptr != JEnv)
2018     Объявляет — jclass Class = AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/GameActivity");
2019     Если (nullptr != Class)
2021       Объявляет — jfieldID Field = JEnv->GetStaticFieldID(Class, "bSupportedDevice", "Z");
2022       Если (nullptr != Field)
2024         Записывает в bSupported значение (bool)JEnv->GetStaticBooleanField(Class, Field)
2026       Вызывает JEnv->DeleteGlobalRef(Class)
2030 Возвращает bForceUnsupported ? false : bSupported
```

<a id="sym-1187786"></a>

## FAndroidMisc::IsSupportedAndroidDevice

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2033 · function

```
bool FAndroidMisc::IsSupportedAndroidDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

Возвращает результат применения оператора ! к bForceUnsupported.

AST · строки 2033–2036

```
2035 Возвращает !bForceUnsupported
```

<a id="sym-1187787"></a>

## AndroidPlatformMisc::AttemptVulkanInit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2081 · function

```
EDeviceVulkanSupportStatus AndroidPlatformMisc::AttemptVulkanInit(void * VulkanLib)
```

AST · строки 2081–2204

```
2083 Если (VulkanLib == nullptr)
2085   Возвращает EDeviceVulkanSupportStatus::NotSupported
2089 Объявляет — PFN_vkCreateInstance vkCreateInstance = (PFN_vkCreateInstance)dlsym(VulkanLib, "vkCreateInstance");
2090 Объявляет — PFN_vkDestroyInstance vkDestroyInstance = (PFN_vkDestroyInstance)dlsym(VulkanLib, "vkDestroyInstance");
2091 Объявляет — PFN_vkEnumeratePhysicalDevices vkEnumeratePhysicalDevices = (PFN_vkEnumeratePhysicalDevices)dlsym(VulkanLib, "vkEnumeratePhysicalDevices");
2092 Объявляет — PFN_vkGetPhysicalDeviceProperties vkGetPhysicalDeviceProperties = (PFN_vkGetPhysicalDeviceProperties)dlsym(VulkanLib, "vkGetPhysicalDeviceProperties");
2093 Объявляет — PFN_vkEnumerateDeviceExtensionProperties vkEnumerateDeviceExtensionProperties = (PFN_vkEnumerateDeviceExtensionProperties)dlsym(VulkanLib, "vkEnumerateDeviceExtensionProperties");
2095 Если (!vkCreateInstance || !vkDestroyInstance || !vkEnumeratePhysicalDevices || !vkGetPhysicalDeviceProperties || !vkEnumerateDeviceExtensionProperties)
2097   Вызывает UE_LOGF(LogAndroid, Log, "Vulkan not supported: vkCreateInstance: 0x%p, vkDestroyInstance: 0x%p, vkEnumeratePhysicalDevices: 0x%p, vkGetPhysicalDeviceProperties: 0x%p, vkEnumerateDeviceExtensionProperties: 0x%p", vkCreateInstance, vkDestroyInstance, vkEnumeratePhysicalDevices, vkGetPhysicalDeviceProperties, vkEnumerateDeviceExtensionProperties)
2098   Возвращает EDeviceVulkanSupportStatus::NotSupported
2103 Объявляет — auto* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
2104 Объявляет — bool bDisableEngineRegistration = (CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0);
2106 Объявляет — FString EngineName = FApp::GetEpicProductIdentifier() + FEngineVersion::Current().ToString(EVersionComponent::Minor);
2107 Объявляет — FTCHARToUTF8 EngineNameConverter(*EngineName);
2108 Объявляет — FTCHARToUTF8 ProjectNameConverter(FApp::GetProjectName());
2110 Объявляет — VkApplicationInfo AppInfo;
2111 Вызывает FMemory::Memzero(AppInfo)
2112 Записывает в AppInfo.sType значение VK_STRUCTURE_TYPE_APPLICATION_INFO
2113 Записывает в AppInfo.pApplicationName значение bDisableEngineRegistration ? nullptr : ProjectNameConverter.Get()
2114 Записывает в AppInfo.applicationVersion значение static_cast<uint32>(BuildSettings::GetCurrentChangelist()) | (BuildSettings::IsLicenseeVersion() ? 0x80000000 : 0)
2115 Записывает в AppInfo.pEngineName значение bDisableEngineRegistration ? nullptr : EngineNameConverter.Get()
2116 Записывает в AppInfo.engineVersion значение FEngineVersion::Current().GetMinor()
2117 Записывает в AppInfo.apiVersion значение UE_VK_API_VERSION
2119 Объявляет — VkInstanceCreateInfo InstInfo;
2120 Вызывает FMemory::Memzero(InstInfo)
2121 Записывает в InstInfo.sType значение VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
2122 Записывает в InstInfo.pNext значение nullptr
2123 Записывает в InstInfo.pApplicationInfo значение &AppInfo
2124 Записывает в InstInfo.enabledExtensionCount значение 0
2125 Записывает в InstInfo.ppEnabledExtensionNames значение nullptr
2127 Объявляет — VkInstance Instance;
2128 Объявляет — VkResult Result = vkCreateInstance(&InstInfo, nullptr, &Instance);
2129 Если (Result != VK_SUCCESS)
2131   Возвращает EDeviceVulkanSupportStatus::NotSupported
2135 Объявляет — uint32 GpuCount = 0;
2136 Записывает в Result значение vkEnumeratePhysicalDevices(Instance, &GpuCount, nullptr)
2137 Если (Result != VK_SUCCESS || GpuCount == 0)
2139   Вызывает vkDestroyInstance(Instance, nullptr)
2140   Возвращает EDeviceVulkanSupportStatus::NotSupported
2143 Объявляет — TArray<VkPhysicalDevice> PhysicalDevices;
2144 Вызывает PhysicalDevices.AddZeroed(GpuCount)
2145 Записывает в Result значение vkEnumeratePhysicalDevices(Instance, &GpuCount, PhysicalDevices.GetData())
2146 Если (Result != VK_SUCCESS)
2148   Вызывает vkDestroyInstance(Instance, nullptr)
2149   Возвращает EDeviceVulkanSupportStatus::NotSupported
2153 Вызывает vkGetPhysicalDeviceProperties(PhysicalDevices[0], &VulkanPhysicalDeviceProperties)
2156 Ветка препроцессора — #if 0
2157   Если (FAndroidPlatformRHIFramePacer::CVarAllowFrameTimestamps.GetValueOnAnyThread() != 0)
2159     Объявляет — bool bHasVKGoogleDisplayTiming = false;
2161     Объявляет — TArray<VkExtensionProperties> ExtensionProps;
2162     Тело цикла — do
2164       Объявляет — uint32 Count = 0;
2165       Записывает в Result значение vkEnumerateDeviceExtensionProperties(PhysicalDevices[0], nullptr, &Count, nullptr)
2166       Вызывает check(Result >= VK_SUCCESS)
2168       Если (Count > 0)
2170         Вызывает ExtensionProps.Empty(Count)
2171         Вызывает ExtensionProps.AddUninitialized(Count)
2172         Записывает в Result значение vkEnumerateDeviceExtensionProperties(PhysicalDevices[0], nullptr, &Count, ExtensionProps.GetData())
2173         Вызывает check(Result >= VK_SUCCESS)
2162     Условие продолжения — (Result == VK_INCOMPLETE)
2176     Вызывает check(Result >= VK_SUCCESS)
2179     Цикл — for (int32 i = 0; i < ExtensionProps.Num(); ++i)
2181       Вызывает UE_LOGF(LogAndroid, Log, "Checking extension: %ls.", ANSI_TO_TCHAR(ExtensionProps[i].extensionName))
2182       Если (!FCStringAnsi::Strcmp(VK_GOOGLE_DISPLAY_TIMING_EXTENSION_NAME, ExtensionProps[i].extensionName))
2184         Записывает в bHasVKGoogleDisplayTiming значение true
2185         Выходит из ближайшего цикла или switch — break;
2189     Если (!bHasVKGoogleDisplayTiming)
2191       Вызывает vkDestroyInstance(Instance, nullptr)
2193       Вызывает UE_LOGF(LogAndroid, Log, "Vulkan not supported, cannot find VK_GOOGLE_display_timing extension.")
2194       Возвращает EDeviceVulkanSupportStatus::NotSupported
2199 Записывает в VulkanVersionString значение FString::Printf(TEXT("%d.%d.%d"), VK_VERSION_MAJOR(VulkanPhysicalDeviceProperties.apiVersion), VK_VERSION_MINOR(VulkanPhysicalDeviceProperties.apiVersion), VK_VERSION_PATCH(VulkanPhysicalDeviceProperties.apiVersion))
2200 Вызывает vkDestroyInstance(Instance, nullptr)
2201 Записывает в VulkanDeviceNameString значение VulkanPhysicalDeviceProperties.deviceName
2203 Возвращает EDeviceVulkanSupportStatus::Supported
```

<a id="sym-1187788"></a>

## FAndroidMisc::HasVulkanDriverSupport

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2209 · function

```
bool FAndroidMisc::HasVulkanDriverSupport()
```

AST · строки 2209–2264

```
2211 Ветка препроцессора — #if !USE_ANDROID_JNI
2212   Записывает в VulkanSupport значение EDeviceVulkanSupportStatus::NotSupported
2213   Записывает в VulkanVersionString значение TEXT("0.0.0")
2214   Ветка препроцессора — #else
2216     Если (VulkanSupport == EDeviceVulkanSupportStatus::Uninitialized)
2219       Записывает в VulkanSupport значение EDeviceVulkanSupportStatus::NotSupported
2220       Записывает в VulkanVersionString значение TEXT("0.0.0")
2223       Объявляет — void* VulkanLib = dlopen("libvulkan.so", RTLD_NOW | RTLD_LOCAL);
2224       Если (VulkanLib != nullptr)
2226         Вызывает UE_LOGF(LogAndroid, Log, "Vulkan library detected, checking for available driver")
2229         Если (FAndroidMisc::GetAndroidBuildVersion() >= 24)
2231           Объявляет — extern int32 AndroidThunkCpp_GetMetaDataInt(const FString& Key);
2232           Объявляет — int32 VulkanVersion = AndroidThunkCpp_GetMetaDataInt(TEXT("android.hardware.vulkan.version"));
2233           Если (VulkanVersion >= UE_VK_API_VERSION)
2236             Записывает в VulkanSupport значение AndroidPlatformMisc::AttemptVulkanInit(VulkanLib)
2239         Иначе
2242           Записывает в VulkanSupport значение AndroidPlatformMisc::AttemptVulkanInit(VulkanLib)
2245         Вызывает dlclose(VulkanLib)
2247         Если (VulkanSupport == EDeviceVulkanSupportStatus::Supported)
2249           Вызывает UE_LOGF(LogAndroid, Log, "VulkanRHI is available, Vulkan capable device detected.")
2250           Возвращает true
2252         Иначе
2254           Вызывает UE_LOGF(LogAndroid, Log, "Vulkan driver NOT available.")
2257       Иначе
2259         Вызывает UE_LOGF(LogAndroid, Log, "Vulkan library NOT detected.")
2263 Возвращает VulkanSupport == EDeviceVulkanSupportStatus::Supported
```

<a id="sym-1187789"></a>

## EstablishVulkanDeviceSupport

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2267 · function

```
void EstablishVulkanDeviceSupport()
```

AST · строки 2267–2275

```
2270 Если (VulkanSupport == EDeviceVulkanSupportStatus::Uninitialized)
2273   Вызывает FAndroidMisc::HasVulkanDriverSupport()
```

<a id="sym-1187790"></a>

## FAndroidMisc::IsDesktopVulkanAvailable

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2277 · function

```
bool FAndroidMisc::IsDesktopVulkanAvailable()
```

AST · строки 2277–2296

```
2279 Объявляет — static int CachedDesktopVulkanAvailable = -1;
2281 Если (CachedDesktopVulkanAvailable == -1)
2283   Записывает в CachedDesktopVulkanAvailable значение 0
2285   Объявляет — bool bSupportsVulkanSM5 = false;
2287   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bSupportsVulkanSM5"), bSupportsVulkanSM5, GEngineIni)
2289   Если (bSupportsVulkanSM5)
2291     Записывает в CachedDesktopVulkanAvailable значение 1
2295 Возвращает CachedDesktopVulkanAvailable == 1
```

<a id="sym-1187791"></a>

## FAndroidMisc::IsVulkanAvailable

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2298 · function

```
bool FAndroidMisc::IsVulkanAvailable()
```

AST · строки 2298–2344

```
2300 Вызывает check(VulkanSupport != EDeviceVulkanSupportStatus::Uninitialized)
2302 Объявляет — static int CachedVulkanAvailable = -1;
2303 Если (CachedVulkanAvailable == -1)
2305   Записывает в CachedVulkanAvailable значение 0
2306   Если (VulkanSupport == EDeviceVulkanSupportStatus::Supported)
2308     Объявляет — bool bSupportsVulkan = false;
2309     Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bSupportsVulkan"), bSupportsVulkan, GEngineIni)
2312     Объявляет — bool bDetectVulkanByDefault = true;
2313     Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bDetectVulkanByDefault"), bDetectVulkanByDefault, GEngineIni)
2314     Объявляет — const bool bDetectVulkanCmdLine = FParse::Param(FCommandLine::Get(), TEXT("detectvulkan"));
2316     Объявляет — const bool bSupportsVulkanSM5 = IsDesktopVulkanAvailable();
2318     Объявляет — const bool bVulkanDisabledCmdLine = FParse::Param(FCommandLine::Get(), TEXT("GL")) || FParse::Param(FCommandLine::Get(), TEXT("OpenGL"));
2320     Если (!FModuleManager::Get().ModuleExists(TEXT("VulkanRHI")))
2322       Вызывает UE_LOGF(LogAndroid, Log, "Vulkan not available as VulkanRHI not present.")
2324     Иначе
2324       Если (!(bSupportsVulkan || bSupportsVulkanSM5))
2326         Вызывает UE_LOGF(LogAndroid, Log, "Vulkan not available as project packaged without bSupportsVulkan or bSupportsVulkanSM5.")
2328       Иначе
2328         Если (bVulkanDisabledCmdLine)
2330           Вызывает UE_LOGF(LogAndroid, Log, "Vulkan API detection is disabled by a command line option.")
2332         Иначе
2332           Если (!bDetectVulkanByDefault && !bDetectVulkanCmdLine)
2334             Вызывает UE_LOGF(LogAndroid, Log, "Vulkan available but detection disabled by bDetectVulkanByDefault=False in AndroidRuntimeSettings. Use -detectvulkan to override.")
2336           Иначе
2338             Записывает в CachedVulkanAvailable значение 1
2343 Возвращает CachedVulkanAvailable == 1
```

<a id="sym-1187792"></a>

## FAndroidMisc::ShouldUseVulkan

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2346 · function

```
bool FAndroidMisc::ShouldUseVulkan()
```

AST · строки 2346–2382

```
2348 Вызывает check(VulkanSupport != EDeviceVulkanSupportStatus::Uninitialized)
2349 Объявляет — static int CachedShouldUseVulkan = -1;
2351 Если (CachedShouldUseVulkan == -1)
2353   Записывает в CachedShouldUseVulkan значение 0
2355   Объявляет — static const auto CVarDisableVulkan = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Android.DisableVulkanSupport"));
2357   Объявляет — const bool bVulkanAvailable = IsVulkanAvailable();
2359   Объявляет — const bool bVulkanDisabledCVar = CVarDisableVulkan->GetValueOnAnyThread() == 1;
2361   Если (bVulkanAvailable && !bVulkanDisabledCVar)
2363     Записывает в CachedShouldUseVulkan значение 1
2364     Вызывает UE_LOGF(LogAndroid, Log, "VulkanRHI will be used!")
2366   Иначе
2368     Вызывает UE_LOGF(LogAndroid, Log, "VulkanRHI will NOT be used:")
2369     Если (!bVulkanAvailable)
2371       Вызывает UE_LOGF(LogAndroid, Log, " ** Vulkan support is not available (Driver, RHI or shaders are missing, or disabled by cmdline, see above logging for details)")
2373     Если (bVulkanDisabledCVar)
2375       Вызывает UE_LOGF(LogAndroid, Log, " ** Vulkan is disabled via console variable.")
2377     Вызывает UE_LOGF(LogAndroid, Log, "OpenGL ES will be used.")
2381 Возвращает CachedShouldUseVulkan == 1
```

<a id="sym-1187793"></a>

## FAndroidMisc::ShouldUseDesktopVulkan

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2384 · function

```
bool FAndroidMisc::ShouldUseDesktopVulkan()
```

AST · строки 2384–2413

```
2386 Объявляет — static int CachedShouldUseDesktopVulkan = -1;
2388 Если (CachedShouldUseDesktopVulkan == -1)
2390   Записывает в CachedShouldUseDesktopVulkan значение 0
2392   Объявляет — const bool bVulkanSM5Enabled = IsDesktopVulkanAvailable();
2394   Объявляет — static const auto CVarDisableVulkanSM5 = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Android.DisableVulkanSM5Support"));
2395   Объявляет — const bool bVulkanSM5Disabled = CVarDisableVulkanSM5->GetValueOnAnyThread() == 1;
2397   Если (bVulkanSM5Enabled && !bVulkanSM5Disabled)
2399     Записывает в CachedShouldUseDesktopVulkan значение 1
2400     Вызывает UE_LOGF(LogAndroid, Log, "Vulkan SM5 RHI will be used!")
2402   Иначе
2402     Если (bVulkanSM5Disabled)
2404       Вызывает UE_LOGF(LogAndroid, Log, "Vulkan SM5 is available but disabled for this device.")
2406     Иначе
2406       Если (!bVulkanSM5Enabled)
2408         Вызывает UE_LOGF(LogAndroid, Log, "** Vulkan SM5 support is not available (Driver, RHI or shaders are missing, or disabled by cmdline, see above logging for details)")
2412 Возвращает CachedShouldUseDesktopVulkan
```

<a id="sym-1187794"></a>

## FAndroidMisc::GetVulkanVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2415 · function

```
FString FAndroidMisc::GetVulkanVersion()
```

AST · строки 2415–2419

```
2417 Вызывает check(VulkanSupport != EDeviceVulkanSupportStatus::Uninitialized)
2418 Возвращает VulkanVersionString
```

<a id="sym-1187795"></a>

## FAndroidMisc::GetVulkanDeviceNameString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2421 · function

```
FString FAndroidMisc::GetVulkanDeviceNameString()
```

AST · строки 2421–2425

```
2423 Вызывает check(VulkanSupport != EDeviceVulkanSupportStatus::Uninitialized)
2424 Возвращает VulkanDeviceNameString
```

<a id="sym-1187796"></a>

## FAndroidMisc::GetVKQualityRecommendation

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2427 · function

```
FString FAndroidMisc::GetVKQualityRecommendation()
```

AST · строки 2427–2449

```
2429 Объявляет — static bool bCachedResult = false;
2430 Объявляет — static FString Result;
2432 Ветка препроцессора — #if USE_ANDROID_JNI
2433   Если (bCachedResult)
2435     Возвращает Result
2438   Если (VulkanSupport == EDeviceVulkanSupportStatus::Supported)
2440     Если (AndroidVKQuality::LoadVkQuality(TCHAR_TO_UTF8(*FAndroidMisc::GetGLVersion()), &AndroidPlatformMisc::VulkanPhysicalDeviceProperties))
2442       Записывает в Result значение AndroidVKQuality::GetVKQualityRecommendation()
2443       Записывает в bCachedResult значение true
2444       Вызывает AndroidVKQuality::UnloadVkQuality()
2448 Возвращает Result
```

<a id="sym-1187797"></a>

## FAndroidMisc::IsExternalMemoryAndroidHardwareBufferExtensionLoaded

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2451 · function

```
bool FAndroidMisc::IsExternalMemoryAndroidHardwareBufferExtensionLoaded()
```

AST · строки 2451–2475

```
2453 Если (GIsRHIInitialized && ShouldUseVulkan())
2455   Объявляет — IVulkanDynamicRHI* RHI = GetIVulkanDynamicRHI();
2456   Объявляет — TArray<FAnsiString> LoadedDeviceExtensions = RHI->RHIGetLoadedDeviceExtensions();
2459   Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION_NAME)))
2461     Вызывает UE_LOGF(LogAndroid, Log, "VK_KHR_SAMPLER_YCBCR_CONVERSION_EXTENSION is not available!")
2463   Иначе
2463     Если (!LoadedDeviceExtensions.Find(FAnsiString(VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION_NAME)))
2465       Вызывает UE_LOGF(LogAndroid, Log, "VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION is not available!")
2467     Иначе
2469       Вызывает UE_LOGF(LogAndroid, Log, "VK_ANDROID_EXTERNAL_MEMORY_ANDROID_HARDWARE_BUFFER_EXTENSION is loaded.")
2470       Возвращает true
2474 Возвращает false
```

<a id="sym-1187798"></a>

## FAndroidMisc::GetConfigRuleVars

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2479 · function

```
const TMap<FString,FString> & FAndroidMisc::GetConfigRuleVars()
```

Границы Ctags · строки 2479–2491

```
2481 Если (!ensure(bConfigRulesReady))
2483   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Configrule vars requested too early. Using empty data."))
2485   Объявляет — static TMap<FString, FString> EmptyCvars;
2486   Возвращает EmptyCvars
2490 Возвращает ConfigRulesVariables
```

<a id="sym-1187799"></a>

## AndroidPlatformMisc::GetErrnoString

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2497 · function

```
const TCHAR * AndroidPlatformMisc::GetErrnoString(int Error,TCHAR (& Buffer)[256])
```

AST · строки 2497–2508

```
2499 Если (Error == 0)
2501   Записывает в Buffer[0] значение TEXT('\0')
2503 Иначе
2505   Вызывает FCString::Snprintf(Buffer, UE_ARRAY_COUNT(Buffer), TEXT("%hs"), strerror(Error))
2507 Возвращает Buffer
```

<a id="sym-1187800"></a>

## AndroidPlatformMisc::FEarlyConfigRuleReader::SetBuffer

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2523 · function

```
void AndroidPlatformMisc::FEarlyConfigRuleReader::SetBuffer(const TArrayView<UTF8CHAR> Buff)
```

AST · строки 2523–2535

```
2526 Если (Buff.NumBytes() <= sizeof(EarlyConfRuleBuff))
2528   Вызывает FMemory::Memcpy(EarlyConfRuleBuff, Buff.GetData(), Buff.NumBytes())
2529   Записывает в EarlyConfRuleBuffSize значение Buff.NumBytes()
2531 Иначе
2533   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed to set configrules from buffer of size %d, buffer would overflow. (max size %zu)"), Buff.NumBytes(), sizeof(EarlyConfRuleBuff))
```

<a id="sym-1187801"></a>

## AndroidPlatformMisc::FEarlyConfigRuleReader::ReadConfigRulesFromSocket

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2537 · function

```
void AndroidPlatformMisc::FEarlyConfigRuleReader::ReadConfigRulesFromSocket()
```

AST с фрагментами · строки 2537–2675

```
2539 Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), TEXT("Start config reader"))
2540 Операция — ON_SCOPE_EXIT { FPlatformMisc::EndNamedEvent(); }
2545 Объявляет — double t0 = FPlatformTime::Seconds();
2546 Объявляет — double tConnected = 0, tVerified = 0, tReceived = 0;
2547 Объявляет — int listenfd = socket(AF_UNIX, SOCK_STREAM, 0);
2548 Объявляет — TCHAR ErrBuf[256];
2549 Если (listenfd < 0)
2551   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed. socket open failed (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
2552   Завершает вызов без значения
2555 Операция — ON_SCOPE_EXIT { close(listenfd); }
2560 Объявляет — struct sockaddr_un addr = { 0 };
2561 Записывает в addr.sun_family значение AF_UNIX
2563 Вызывает memcpy(addr.sun_path, SocketName, sizeof(SocketName) - 1)
2565 Объявляет — int result = -1;
2566 Цикл с условием — while ((FPlatformTime::Seconds() - t0) < SocketReadTimeoutS)
2568   Записывает в result значение connect(listenfd, (struct sockaddr*)&addr, sizeof(addr.sun_family) + sizeof(SocketName) - 1)
2569   Если (result == 0)
2571     Выходит из ближайшего цикла или switch — break;
2574   Если (errno == ECONNREFUSED || errno == ENOENT)
2577     Вызывает FPlatformProcess::SleepNoStats(0.001f)
2579   Иначе
2582     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed. socket connect failed (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
2583     Завершает вызов без значения
2587 Если (result != 0)
2589   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed. Timeout when waiting for early rules. %fs)"), (float)(FPlatformTime::Seconds() - t0))
2590   Завершает вызов без значения
2593 Записывает в tConnected значение FPlatformTime::Seconds()
2600 Объявляет — struct ucred peercred = {};
2601 Объявляет — socklen_t credlen = sizeof(peercred);
2602 Если (getsockopt(listenfd, SOL_SOCKET, SO_PEERCRED, &peercred, &credlen) != 0)
2604   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed to get peer credentials (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
2605   Завершает вызов без значения
2607 Если (peercred.uid != static_cast<uid_t>(getuid()))
2609   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Rejecting socket - peer UID %d does not match ours %d"), peercred.uid, getuid())
2610   Завершает вызов без значения
2613 Записывает в tVerified значение FPlatformTime::Seconds()
2616 Объявляет — double RemainingTime = FMath::Max(0.1, SocketReadTimeoutS - (FPlatformTime::Seconds() - t0));
2617 Объявляет — struct timeval tv = { 0 };
2618 Записывает в tv.tv_sec значение (time_t)(RemainingTime)
2619 Записывает в tv.tv_usec значение ((time_t)(RemainingTime *1000)-((time_t)(RemainingTime) * 1000)) *1000
2620 Если (setsockopt(listenfd, SOL_SOCKET, SO_RCVTIMEO, (char*)&tv, sizeof(tv)))
2622   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed to set socket recv timeout (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
2625 Объявляет — bool bReading = true;
2626 Тело цикла — do
2628   Объявляет — int Remaining = sizeof(EarlyConfRuleBuff) - EarlyConfRuleBuffSize;
2629   Если (Remaining <= 0)
2632     Объявляет — char TestFomo;
2633     Если (recv(listenfd, &TestFomo, sizeof(TestFomo), MSG_DONTWAIT) == 1)
2636       Записывает в EarlyConfRuleBuffSize значение 0
2637       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed. Rejecting early configrules data. Buffer would overflow."))
2639     Записывает в bReading значение false
2640     Выходит из ближайшего цикла или switch — break;
2642   Объявляет — int readamount = recv(listenfd, EarlyConfRuleBuff + EarlyConfRuleBuffSize, Remaining, 0);
2643   Если (readamount > 0)
2645     Обновляет EarlyConfRuleBuffSize операцией += с readamount
2647   Иначе
2647     Если (readamount == 0)
2650       Записывает в bReading значение false
2652     Иначе
2652       Если (errno != EINTR)
2654         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed to receive (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
2655         Записывает в EarlyConfRuleBuffSize значение 0
2656         Записывает в bReading значение false
2626 Условие продолжения — (bReading)
2660 Записывает в tReceived значение FPlatformTime::Seconds()
2662 Если (EarlyConfRuleBuffSize > 0)
2664   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Success. %d bytes, connect=%.1fms verify=%.1fms recv=%.1fms total=%.1fms"), EarlyConfRuleBuffSize, (float)(tConnected - t0) * 1000.0f, (float)(tVerified - tConnected) * 1000.0f, (float)(tReceived - tVerified) * 1000.0f, (float)(tReceived - t0) * 1000.0f)
2671 Иначе
2673   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FEarlyConfigRuleReader: Failed. Did not receive early configrules (%d) %s"), errno, GetErrnoString(errno, ErrBuf))
```

<a id="sym-1187802"></a>

## AndroidPlatformMisc::FEarlyConfigRuleReader::FEarlyConfigRuleReader

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2679 · function

```
AndroidPlatformMisc::FEarlyConfigRuleReader::FEarlyConfigRuleReader(const TArrayView<UTF8CHAR> Utf8Buff)
```

AST · строки 2679–2690

```
2682 Если (Utf8Buff.IsEmpty())
2684   Вызывает ReadConfigRulesFromSocket()
2686 Иначе
2688   Вызывает SetBuffer(Utf8Buff)
```

<a id="sym-1187803"></a>

## AndroidPlatformMisc::FEarlyConfigRuleReader::SetBufferIfEmpty

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2695 · function

```
bool AndroidPlatformMisc::FEarlyConfigRuleReader::SetBufferIfEmpty(const TArrayView<UTF8CHAR> Buff)
```

AST · строки 2695–2704

```
2697 Объявляет — UE::TUniqueLock Lock(EarlyConfigRuleReaderLock);
2698 Если (EarlyConfRuleBuffSize == 0 && Buff.NumBytes() <= sizeof(EarlyConfRuleBuff))
2700   Вызывает SetBuffer(Buff)
2701   Возвращает true
2703 Возвращает false
```

<a id="sym-1187804"></a>

## AndroidPlatformMisc::FEarlyConfigRuleReader::GetBuffer

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2707 · function

```
bool AndroidPlatformMisc::FEarlyConfigRuleReader::GetBuffer(const UTF8CHAR * & BufferOUT,int & BufferSizeOUT) const
```

AST · строки 2707–2717

```
2709 Объявляет — UE::TSharedLock Lock(EarlyConfigRuleReaderLock);
2710 Если (EarlyConfRuleBuffSize > 0)
2712   Записывает в BufferOUT значение &EarlyConfRuleBuff[0]
2713   Записывает в BufferSizeOUT значение EarlyConfRuleBuffSize
2714   Возвращает true
2716 Возвращает false
```

<a id="sym-1187805"></a>

## AndroidPlatformMisc::GetConfigRuleReader

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2722 · function

```
FEarlyConfigRuleReader & AndroidPlatformMisc::GetConfigRuleReader(const TArrayView<UTF8CHAR> Utf8Buff=TArrayView<UTF8CHAR> ())
```

Границы Ctags · строки 2722–2726

```
2724 Объявляет — static FEarlyConfigRuleReader EarlyConfigRuleReader(Utf8Buff);
2725 Возвращает EarlyConfigRuleReader
```

<a id="sym-1187806"></a>

## FAndroidMisc::GetConfigRulesVariableAsUtf8

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2731 · function

```
const FUtf8StringView FAndroidMisc::GetConfigRulesVariableAsUtf8(const FUtf8StringView Key)
```

AST · строки 2731–2765

```
2733 Объявляет — AndroidPlatformMisc::FEarlyConfigRuleReader& EarlyConfigRuleReader = AndroidPlatformMisc::GetConfigRuleReader();
2735 Объявляет — UTF8CHAR const* BuffString;
2736 Объявляет — int BuffSize;
2737 Если (EarlyConfigRuleReader.GetBuffer(BuffString, BuffSize))
2739   Объявляет — FUtf8StringView FoundKey;
2740   Цикл — for (int Position = 0; Position<BuffSize;)
2742     Объявляет — uint8 StrSize = BuffString[Position++];
2744     Если (StrSize + Position > BuffSize)
2746       Выходит из ближайшего цикла или switch — break;
2748     Объявляет — FUtf8StringView FoundStr(&BuffString[Position], StrSize);
2749     Если (!FoundKey.GetData())
2751       Записывает в FoundKey значение FoundStr
2753     Иначе
2755       Если (FoundKey.Equals(Key))
2757         Возвращает FoundStr
2759       Вызывает FoundKey.Reset()
2761     Обновляет Position операцией += с StrSize
2764 Возвращает FUtf8StringView()
```

<a id="sym-1187807"></a>

## FAndroidMisc::AllowThreadHeartBeat

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2767 · function

```
bool FAndroidMisc::AllowThreadHeartBeat()
```

AST · строки 2767–2784

```
2769 Объявляет — static uint32 AllowThreadHeartBeatOnce = -1;
2770 Если (AllowThreadHeartBeatOnce == -1)
2772   Объявляет — const FString* AllowThreadHeartBeatConfigVar = GetConfigRulesVariable(TEXT("EnableThreadHeartBeat"));
2773   Если (AllowThreadHeartBeatConfigVar)
2775     Записывает в AllowThreadHeartBeatOnce значение (uint32)AllowThreadHeartBeatConfigVar->Equals("true", ESearchCase::IgnoreCase)
2777   Иначе
2779     Записывает в AllowThreadHeartBeatOnce значение 0
2783 Возвращает AllowThreadHeartBeatOnce == 1
```

<a id="sym-1187808"></a>

## UE::Jni::FGameActivity::nativeSetConfigRulesVariables

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2787 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetConfigRulesVariables(JNIEnv * jenv,jobject thiz,Java::Lang::TArray<jstring> * KeyValuePairs,Java::Lang::TArray<jbyte> * Utf8Vars)
```

Границы Ctags с фрагментами · строки 2787–2848

```
2789 Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), TEXT("nativeSetConfigRulesVariables"))
2790 Операция — ON_SCOPE_EXIT { FPlatformMisc::EndNamedEvent(); }
2795 Вызывает verify(KeyValuePairs != nullptr)
2796 Объявляет — int32 JArrayCount = jenv->GetArrayLength(KeyValuePairs);
2797 Объявляет — int32 Count = FMath::DivideAndRoundDown(JArrayCount, 2) * 2;
2798 Вызывает UE_CLOGF(JArrayCount != Count, LogAndroid, Log, "nativeSetConfigRulesVariables KV pair array must have an even count.")
2799 Объявляет — int32 Index = 0;
2800 Цикл с условием — while (Index < Count)
2802   Объявляет — auto javaKey = FJavaHelper::FStringFromLocalRef(jenv, (jstring)(jenv->GetObjectArrayElement(KeyValuePairs, Index++)));
2803   Объявляет — auto javaValue = FJavaHelper::FStringFromLocalRef(jenv, (jstring)(jenv->GetObjectArrayElement(KeyValuePairs, Index++)));
2805   Вызывает FAndroidMisc::ConfigRulesVariables.Add(javaKey, javaValue)
2809 Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), TEXT("nativeSetConfigRulesVariables - ECR"))
2810 Операция — ON_SCOPE_EXIT { FPlatformMisc::EndNamedEvent(); }
2815 Объявляет — jboolean isCopy;
2816 Объявляет — jbyte* Utf8bytes = Utf8Vars != nullptr ? jenv->GetByteArrayElements(Utf8Vars, &isCopy) : nullptr;
2817 Операция — static_assert(sizeof(UTF8CHAR) == sizeof(*Utf8bytes), "Size mismatch in cast");
2818 Если (Utf8bytes != nullptr)
2820   Операция — ON_SCOPE_EXIT { jenv->ReleaseByteArrayElements(Utf8Vars, Utf8bytes, JNI_ABORT); }
2825   Объявляет — TArrayView Utf8View(reinterpret_cast<UTF8CHAR*>(Utf8bytes), jenv->GetArrayLength(Utf8Vars));
2826   Объявляет — AndroidPlatformMisc::FEarlyConfigRuleReader& EarlyConfigRuleReader = AndroidPlatformMisc::GetConfigRuleReader(Utf8View);
2831   Если (EarlyConfigRuleReader.SetBufferIfEmpty(Utf8View))
2833     Вызывает UE_LOGF(LogAndroid, Log, "nativeSetConfigRulesVariables set EarlyConfigRuleReader variables")
2835   Иначе
2837     Вызывает UE_LOGF(LogAndroid, Log, "nativeSetConfigRulesVariables ignored EarlyConfigRuleReader variables, already set.")
2840 Если (jenv->ExceptionCheck())
2842   Вызывает UE_LOGF(LogAndroid, Warning, "nativeSetConfigRulesVariables: exception when fetching configrule bytes.")
2843   Вызывает jenv->ExceptionClear()
2847 Записывает в bConfigRulesReady значение true
```

<a id="sym-1187809"></a>

## AndroidThunkCpp_HasMetaDataKey

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2851 · prototype

```
bool AndroidThunkCpp_HasMetaDataKey(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187810"></a>

## UE::Jni::FGameActivity::nativeSetAndroidStartupState

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2856 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetAndroidStartupState(JNIEnv * jenv,jobject thiz,jboolean bDebuggerAttached)
```

Границы Ctags · строки 2856–2863

```
2859 Если (bDebuggerAttached)
2861   Записывает в bDetectedDebugger значение true
```

<a id="sym-1187811"></a>

## FAndroidMisc::UseNewWindowBehavior

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2865 · function

```
bool FAndroidMisc::UseNewWindowBehavior()
```

AST · строки 2865–2872

```
2867 Ветка препроцессора — #if USE_ANDROID_STANDALONE
2868   Возвращает true
2870 Объявляет — static bool bUseNewWindowBehavior = FPlatformMisc::GetConfigRulesVariableAsUtf8("EnableNewBackgroundBehavior").Equals("true");
2871 Возвращает bUseNewWindowBehavior
```

<a id="sym-1187812"></a>

## FAndroidMisc::IsDebuggerPresent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2875 · function

```
bool FAndroidMisc::IsDebuggerPresent()
```

AST · строки 2875–2926

```
2877 Если (GIgnoreDebugger)
2879   Возвращает false
2882 Если (bDetectedDebugger)
2884   Возвращает true
2890 Объявляет — int StatusFile = open("/proc/self/status", O_RDONLY);
2891 Если (StatusFile == -1)
2894   Возвращает false
2897 Объявляет — char Buffer[256];
2898 Объявляет — ssize_t Length = read(StatusFile, Buffer, sizeof(Buffer));
2900 Объявляет — bool bDebugging = false;
2901 Объявляет — const char* TracerString = "TracerPid:\t";
2902 Объявляет — const ssize_t LenTracerString = strlen(TracerString);
2903 Объявляет — int i = 0;
2905 Цикл с условием — while ((Length - i) > LenTracerString)
2908   Если (strncmp(&Buffer[i], TracerString, LenTracerString) == 0)
2911     Записывает в bDebugging значение Buffer[i + LenTracerString] != '0'
2912     Выходит из ближайшего цикла или switch — break;
2914   Операция — ++i
2917 Вызывает close(StatusFile)
2920 Если (bDebugging)
2922   Записывает в bDetectedDebugger значение true
2925 Возвращает bDebugging
```

<a id="sym-1187813"></a>

## WriteTraceMarkerEvent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2931 · function

```
void WriteTraceMarkerEvent(const ANSICHAR * Text,int32 TraceMarkerFileDescriptor)
```

Передаёт управление ATrace_beginSection с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 2931–2934

```
2933 Вызывает ATrace_beginSection(Text)
```

<a id="sym-1187814"></a>

## FAndroidMisc::BeginNamedEvent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2936 · function

```
void FAndroidMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 2936–2946

```
2938 Вызывает FGenericPlatformMisc::BeginNamedEvent(Color, Text)
2939 Если (!ATrace_isEnabled())
2941   Завершает вызов без значения
2944 Объявляет — const int MAX_TRACE_MESSAGE_LENGTH = 256;
2945 Вызывает WriteTraceMarkerEvent(StringCast<ANSICHAR, MAX_TRACE_MESSAGE_LENGTH>(Text).Get(), TraceMarkerFileDescriptor)
```

<a id="sym-1187815"></a>

## FAndroidMisc::BeginNamedEvent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2948 · function

```
void FAndroidMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 2948–2957

```
2950 Вызывает FGenericPlatformMisc::BeginNamedEvent(Color, Text)
2951 Если (!ATrace_isEnabled() )
2953   Завершает вызов без значения
2956 Вызывает WriteTraceMarkerEvent(Text, TraceMarkerFileDescriptor)
```

<a id="sym-1187816"></a>

## FAndroidMisc::EndNamedEvent

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2959 · function

```
void FAndroidMisc::EndNamedEvent()
```

AST · строки 2959–2968

```
2961 Вызывает FGenericPlatformMisc::EndNamedEvent()
2962 Если (!ATrace_isEnabled() )
2964   Завершает вызов без значения
2967 Вызывает ATrace_endSection()
```

<a id="sym-1187817"></a>

## FAndroidMisc::GetVolumeState

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2972 · function

```
int FAndroidMisc::GetVolumeState(double * OutTimeOfChangeInSec)
```

AST · строки 2972–2983

```
2974 Объявляет — int v;
2975 Вызывает ReceiversLock.Lock()
2976 Записывает в v значение CurrentVolume.Volume
2977 Если (OutTimeOfChangeInSec)
2979   Записывает в *OutTimeOfChangeInSec значение CurrentVolume.TimeOfChange
2981 Вызывает ReceiversLock.Unlock()
2982 Возвращает v
```

<a id="sym-1187818"></a>

## FAndroidMisc::GetDeviceVolume

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2985 · function

```
int32 FAndroidMisc::GetDeviceVolume()
```

AST · строки 2985–2991

```
2988 Объявляет — int32 BaseVolume = FAndroidMisc::GetVolumeState();
2989 Объявляет — int32 ScaledVolume = (BaseVolume * 100) / 15;
2990 Возвращает ScaledVolume
```

<a id="sym-1187819"></a>

## FAndroidMisc::GamePersistentDownloadDir

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 2994 · function

```
const TCHAR * FAndroidMisc::GamePersistentDownloadDir()
```

AST · строки 2994–2998

```
2996 Объявляет — extern FString GExternalFilePath;
2997 Возвращает *GExternalFilePath
```

<a id="sym-1187820"></a>

## FAndroidMisc::GetLoginId

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3000 · function

```
FString FAndroidMisc::GetLoginId()
```

AST · строки 3000–3038

```
3002 Объявляет — static FString LoginId;
3005 Если (!LoginId.IsEmpty())
3007   Возвращает LoginId
3011 Объявляет — extern FString GInternalFilePath;
3012 Объявляет — extern FString GExternalFilePath;
3013 Объявляет — FString InternalLoginIdFilename = GInternalFilePath / TEXT("login-identifier.txt");
3014 Если (FPaths::FileExists(InternalLoginIdFilename))
3016   Если (FFileHelper::LoadFileToString(LoginId, *InternalLoginIdFilename))
3018     Возвращает LoginId
3021 Объявляет — FString LoginIdFilename = GExternalFilePath / TEXT("login-identifier.txt");
3022 Если (FPaths::FileExists(LoginIdFilename))
3024   Если (FFileHelper::LoadFileToString(LoginId, *LoginIdFilename))
3026     Вызывает FFileHelper::SaveStringToFile(LoginId, *InternalLoginIdFilename)
3027     Возвращает LoginId
3032 Объявляет — FGuid DeviceGuid;
3033 Вызывает FPlatformMisc::CreateGuid(DeviceGuid)
3034 Записывает в LoginId значение DeviceGuid.ToString()
3035 Вызывает FFileHelper::SaveStringToFile(LoginId, *InternalLoginIdFilename)
3037 Возвращает LoginId
```

<a id="sym-1187821"></a>

## FAndroidMisc::GetDeviceId

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3042 · function

```
FString FAndroidMisc::GetDeviceId()
```

AST · строки 3042–3053

```
3044 Ветка препроцессора — #if GET_DEVICE_ID_UNAVAILABLE
3045   Возвращает FString()
3046   Ветка препроцессора — #else
3047     Объявляет — extern FString AndroidThunkCpp_GetAndroidId();
3048     Объявляет — static FString DeviceId = AndroidThunkCpp_GetAndroidId();
3051     Возвращает DeviceId
```

<a id="sym-1187822"></a>

## FAndroidMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3055 · function

```
FString FAndroidMisc::GetUniqueAdvertisingId()
```

AST · строки 3055–3062

```
3057 Объявляет — extern FString AndroidThunkCpp_GetAdvertisingId();
3058 Объявляет — static FString AdvertisingId = AndroidThunkCpp_GetAdvertisingId();
3061 Возвращает AdvertisingId
```

<a id="sym-1187823"></a>

## FAndroidMisc::GetBatteryState

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3065 · function

```
FAndroidMisc::FBatteryState FAndroidMisc::GetBatteryState()
```

AST · строки 3065–3072

```
3067 Объявляет — FBatteryState CurState;
3068 Вызывает ReceiversLock.Lock()
3069 Записывает в CurState значение CurrentBatteryState
3070 Вызывает ReceiversLock.Unlock()
3071 Возвращает CurState
```

<a id="sym-1187824"></a>

## FAndroidMisc::GetBatteryLevel

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3074 · function

```
int FAndroidMisc::GetBatteryLevel()
```

AST · строки 3074–3078

```
3076 Объявляет — FBatteryState BatteryState = GetBatteryState();
3077 Возвращает BatteryState.Level
```

<a id="sym-1187825"></a>

## FAndroidMisc::IsRunningOnBattery

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3080 · function

```
bool FAndroidMisc::IsRunningOnBattery()
```

AST · строки 3080–3084

```
3082 Объявляет — FBatteryState BatteryState = GetBatteryState();
3083 Возвращает BatteryState.State == BATTERY_STATE_DISCHARGING
```

<a id="sym-1187826"></a>

## FAndroidMisc::IsInLowPowerMode

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3086 · function

```
bool FAndroidMisc::IsInLowPowerMode()
```

AST · строки 3086–3090

```
3088 Объявляет — FBatteryState BatteryState = GetBatteryState();
3089 Возвращает BatteryState.Level <= GAndroidLowPowerBatteryThreshold
```

<a id="sym-1187827"></a>

## FAndroidMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3092 · function

```
float FAndroidMisc::GetDeviceTemperatureLevel()
```

Возвращает результат FAndroidMisc::GetDeviceTemperature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3092–3095

```
3094 Возвращает FAndroidMisc::GetDeviceTemperature()
```

<a id="sym-1187828"></a>

## FAndroidMisc::GetDeviceTemperature

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3097 · function

```
float FAndroidMisc::GetDeviceTemperature()
```

AST · строки 3097–3100

```
3099 Возвращает GetBatteryState().Temperature
```

<a id="sym-1187829"></a>

## FAndroidMisc::GetDeviceThermalState

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3102 · function

```
EDeviceThermalState FAndroidMisc::GetDeviceThermalState()
```

Возвращает результат FAndroidStats::GetThermalStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3102–3105

```
3104 Возвращает FAndroidStats::GetThermalStatus()
```

<a id="sym-1187830"></a>

## FAndroidMisc::AreHeadPhonesPluggedIn

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3107 · function

```
bool FAndroidMisc::AreHeadPhonesPluggedIn()
```

AST · строки 3107–3110

```
3109 Возвращает HeadPhonesArePluggedIn
```

<a id="sym-1187831"></a>

## PrivateGetNetworkConnectionType

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3123 · function

```
ENetworkConnectionType PrivateGetNetworkConnectionType()
```

AST · строки 3123–3140

```
3125 Ветка препроцессора — #if USE_ANDROID_JNI
3126   Объявляет — extern int32 AndroidThunkCpp_GetNetworkConnectionType();
3128   Выбор ветви — switch (AndroidThunkCpp_GetNetworkConnectionType())
3130     Ветка ANDROIDTHUNK_CONNECTION_TYPE_NONE
3130       Возвращает ENetworkConnectionType::None
3131     Ветка ANDROIDTHUNK_CONNECTION_TYPE_AIRPLANEMODE
3131       Возвращает ENetworkConnectionType::AirplaneMode
3132     Ветка ANDROIDTHUNK_CONNECTION_TYPE_ETHERNET
3132       Возвращает ENetworkConnectionType::Ethernet
3133     Ветка ANDROIDTHUNK_CONNECTION_TYPE_CELL
3133       Возвращает ENetworkConnectionType::Cell
3134     Ветка ANDROIDTHUNK_CONNECTION_TYPE_WIFI
3134       Возвращает ENetworkConnectionType::WiFi
3135     Ветка ANDROIDTHUNK_CONNECTION_TYPE_WIMAX
3135       Возвращает ENetworkConnectionType::WiMAX
3136     Ветка ANDROIDTHUNK_CONNECTION_TYPE_BLUETOOTH
3136       Возвращает ENetworkConnectionType::Bluetooth
3139 Возвращает ENetworkConnectionType::Unknown
```

<a id="sym-1187832"></a>

## FAndroidMisc::GetNetworkConnectionType

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3142 · function

```
ENetworkConnectionType FAndroidMisc::GetNetworkConnectionType()
```

AST · строки 3142–3150

```
3144 Если (!bLastConnectionTypeValid)
3146   Записывает в LastNetworkConnectionType значение PrivateGetNetworkConnectionType()
3147   Записывает в bLastConnectionTypeValid значение true
3149 Возвращает LastNetworkConnectionType
```

<a id="sym-1187833"></a>

## FAndroidMisc::HasActiveWiFiConnection

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3153 · function

```
bool FAndroidMisc::HasActiveWiFiConnection()
```

AST · строки 3153–3158

```
3155 Объявляет — ENetworkConnectionType ConnectionType = GetNetworkConnectionType();
3156 Возвращает (ConnectionType == ENetworkConnectionType::WiFi || ConnectionType == ENetworkConnectionType::WiMAX)
```

<a id="sym-1187834"></a>

## UE::Jni::FGameActivity::nativeNetworkChanged

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3160 · function

```
void JNICALL UE::Jni::FGameActivity::nativeNetworkChanged(JNIEnv * jenv,jobject thiz)
```

Границы Ctags · строки 3160–3179

```
3162 Записывает в LastNetworkConnectionType значение PrivateGetNetworkConnectionType()
3163 Записывает в bLastConnectionTypeValid значение true
3165 Если (FTaskGraphInterface::IsRunning())
3167   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { const ENetworkConnectionType ConnectionType = FAndroidMisc::GetNetworkConnectionType(); FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType); FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType)); }, TStatId(), NULL, ENamedThreads::GameThread)
3174 Иначе
3177   Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(LastNetworkConnectionType))
```

<a id="sym-1187835"></a>

## UE::Jni::FGameActivity::nativeNetworkChanged::__anon01ed476d0b02

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3168 · function

```
UE::Jni::FGameActivity::nativeNetworkChanged::__anon01ed476d0b02()
```

Лямбда AST · строки 3168–3172

```
3167 Захват лямбды — []
3169 Объявляет — const ENetworkConnectionType ConnectionType = FAndroidMisc::GetNetworkConnectionType();
3170 Вызывает FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType)
3171 Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType))
```

<a id="sym-1187836"></a>

## FAndroidMisc::GetOnReInitWindowCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3184 · function

```
FAndroidMisc::ReInitWindowCallbackType FAndroidMisc::GetOnReInitWindowCallback()
```

AST · строки 3184–3187

```
3186 Возвращает OnReInitWindowCallback
```

<a id="sym-1187837"></a>

## FAndroidMisc::SetOnReInitWindowCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3189 · function

```
void FAndroidMisc::SetOnReInitWindowCallback(FAndroidMisc::ReInitWindowCallbackType InOnReInitWindowCallback)
```

Выполняет присваивание OnReInitWindowCallback из InOnReInitWindowCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3189–3192

```
3191 Записывает в OnReInitWindowCallback значение InOnReInitWindowCallback
```

<a id="sym-1187838"></a>

## FAndroidMisc::GetOnReleaseWindowCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3196 · function

```
FAndroidMisc::ReleaseWindowCallbackType FAndroidMisc::GetOnReleaseWindowCallback()
```

AST · строки 3196–3199

```
3198 Возвращает OnReleaseWindowCallback
```

<a id="sym-1187839"></a>

## FAndroidMisc::SetOnReleaseWindowCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3201 · function

```
void FAndroidMisc::SetOnReleaseWindowCallback(FAndroidMisc::ReleaseWindowCallbackType InOnReleaseWindowCallback)
```

Выполняет присваивание OnReleaseWindowCallback из InOnReleaseWindowCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3201–3204

```
3203 Записывает в OnReleaseWindowCallback значение InOnReleaseWindowCallback
```

<a id="sym-1187840"></a>

## FAndroidMisc::GetOnPauseCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3208 · function

```
FAndroidMisc::OnPauseCallBackType FAndroidMisc::GetOnPauseCallback()
```

AST · строки 3208–3211

```
3210 Возвращает OnPauseCallback
```

<a id="sym-1187841"></a>

## FAndroidMisc::SetOnPauseCallback

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3213 · function

```
void FAndroidMisc::SetOnPauseCallback(FAndroidMisc::OnPauseCallBackType InOnPauseCallback)
```

Выполняет присваивание OnPauseCallback из InOnPauseCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3213–3216

```
3215 Записывает в OnPauseCallback значение InOnPauseCallback
```

<a id="sym-1187842"></a>

## FAndroidMisc::GetCPUVendor

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3218 · function

```
FString FAndroidMisc::GetCPUVendor()
```

AST · строки 3218–3221

```
3220 Возвращает DeviceMake
```

<a id="sym-1187843"></a>

## FAndroidMisc::GetCPUBrand

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3223 · function

```
FString FAndroidMisc::GetCPUBrand()
```

AST · строки 3223–3226

```
3225 Возвращает DeviceModel
```

<a id="sym-1187844"></a>

## FAndroidMisc::GetCPUChipset

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3228 · function

```
FString FAndroidMisc::GetCPUChipset()
```

AST · строки 3228–3232

```
3230 Объявляет — static const FString *Chipset = FAndroidMisc::GetConfigRulesVariable(TEXT("hardware"));
3231 Возвращает (Chipset == NULL) ? FGenericPlatformMisc::GetCPUChipset() : *Chipset
```

<a id="sym-1187845"></a>

## FAndroidMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3234 · function

```
FString FAndroidMisc::GetPrimaryGPUBrand()
```

Возвращает результат FAndroidMisc::GetGPUFamily без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3234–3237

```
3236 Возвращает FAndroidMisc::GetGPUFamily()
```

<a id="sym-1187846"></a>

## FAndroidMisc::GetOSVersions

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3239 · function

```
void FAndroidMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

AST · строки 3239–3243

```
3241 Записывает в out_OSVersionLabel значение TEXT("Android")
3242 Записывает в out_OSSubVersionLabel значение AndroidVersion
```

<a id="sym-1187847"></a>

## FAndroidMisc::GetOSVersion

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3245 · function

```
FString FAndroidMisc::GetOSVersion()
```

AST · строки 3245–3248

```
3247 Возвращает AndroidVersion
```

<a id="sym-1187848"></a>

## FAndroidMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3250 · function

```
bool FAndroidMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

AST · строки 3250–3273

```
3252 Ветка препроцессора — #if USE_ANDROID_FILE
3253   Объявляет — extern FString GExternalFilePath;
3254   Объявляет — struct statfs FSStat = { 0 };
3255   Объявляет — FTCHARToUTF8 Converter(*GExternalFilePath);
3256   Объявляет — int Err = statfs((ANSICHAR*)Converter.Get(), &FSStat);
3258   Если (Err == 0)
3260     Записывает в TotalNumberOfBytes значение FSStat.f_blocks * FSStat.f_bsize
3261     Записывает в NumberOfFreeBytes значение FSStat.f_bavail * FSStat.f_bsize
3263   Иначе
3265     Объявляет — int ErrNo = errno;
3266     Вызывает UE_LOGF(LogAndroid, Warning, "Unable to statfs('%ls'): errno=%d (%ls)", *GExternalFilePath, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
3269   Возвращает (Err == 0)
3270   Ветка препроцессора — #else
3271     Возвращает false
```

<a id="sym-1187849"></a>

## FAndroidMisc::GetCoreFrequency

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3275 · function

```
uint32 FAndroidMisc::GetCoreFrequency(int32 CoreIndex,ECoreFrequencyProperty CoreFrequencyProperty)
```

AST · строки 3275–3308

```
3277 Объявляет — uint32 ReturnFrequency = 0;
3278 Объявляет — char QueryFile[256];
3279 Объявляет — const char* FreqProperty = nullptr;
3280 Объявляет — static const char* CurrentFrequencyString = "scaling_cur_freq";
3281 Объявляет — static const char* MaxFrequencyString = "cpuinfo_max_freq";
3282 Объявляет — static const char* MinFrequencyString = "cpuinfo_min_freq";
3283 Выбор ветви — switch (CoreFrequencyProperty)
3285   Ветка ECoreFrequencyProperty::MaxFrequency
3286     Записывает в FreqProperty значение MaxFrequencyString
3287     Выходит из ближайшего цикла или switch — break;
3288   Ветка ECoreFrequencyProperty::MinFrequency
3289     Записывает в FreqProperty значение MinFrequencyString
3290     Выходит из ближайшего цикла или switch — break;
3291   Ветка default
3292   Ветка ECoreFrequencyProperty::CurrentFrequency
3293     Записывает в FreqProperty значение CurrentFrequencyString
3294     Выходит из ближайшего цикла или switch — break;
3296 Вызывает sprintf(QueryFile, "/sys/devices/system/cpu/cpu%d/cpufreq/%s", CoreIndex, FreqProperty)
3298 Если (FILE* CoreFreqStateFile = fopen(QueryFile, "r"))
3300   Объявляет — char CurrCoreFreq[32] = { 0 };
3301   Если ( fgets(CurrCoreFreq, UE_ARRAY_COUNT(CurrCoreFreq), CoreFreqStateFile) != nullptr)
3303     Записывает в ReturnFrequency значение atol(CurrCoreFreq)
3305   Вызывает fclose(CoreFreqStateFile)
3307 Возвращает ReturnFrequency
```

<a id="sym-1187850"></a>

## FAndroidMisc::GetCPUTemperature

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3310 · function

```
float FAndroidMisc::GetCPUTemperature()
```

AST · строки 3310–3341

```
3312 Объявляет — float Temp = 0.0f;
3313 Если (*AndroidCpuThermalSensorFileBuf == 0)
3315   Возвращает Temp
3318 Если (FILE* Thermals = fopen(AndroidCpuThermalSensorFileBuf, "r"))
3320   Объявляет — char Buf[256];
3321   Если (fgets(Buf, UE_ARRAY_COUNT(Buf), Thermals))
3324     Объявляет — char* p = Buf;
3325     Объявляет — uint32 Len = 0;
3326     Цикл с условием — while (isdigit(*p))
3328       Операция — ++Len
3329       Операция — ++p
3333     Объявляет — const uint32 StandardLen = 2;
3334     Объявляет — const float Divider = pow(10.0f, (float)(Len - StandardLen));
3335     Записывает в Temp значение (float)atol(Buf) / Divider
3337   Вызывает fclose(Thermals)
3340 Возвращает Temp
```

<a id="sym-1187851"></a>

## FAndroidMisc::Expand16BitIndicesTo32BitOnLoad

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3343 · function

```
bool FAndroidMisc::Expand16BitIndicesTo32BitOnLoad()
```

AST · строки 3343–3346

```
3345 Возвращает (CVarMaliMidgardIndexingBug.GetValueOnAnyThread() > 0)
```

<a id="sym-1187852"></a>

## FAndroidMisc::GetMobilePropagateAlphaSetting

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3348 · function

```
int FAndroidMisc::GetMobilePropagateAlphaSetting()
```

AST · строки 3348–3352

```
3350 Объявляет — extern int GAndroidPropagateAlpha;
3351 Возвращает GAndroidPropagateAlpha
```

<a id="sym-1187853"></a>

## FAndroidMisc::GetSupportedNativeDisplayRefreshRates

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3354 · function

```
TArray<int32> FAndroidMisc::GetSupportedNativeDisplayRefreshRates()
```

AST · строки 3354–3364

```
3356 Объявляет — TArray<int32> Result;
3357 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
3358   Объявляет — extern TArray<int32> AndroidThunkCpp_GetSupportedNativeDisplayRefreshRates();
3359   Записывает в Result значение AndroidThunkCpp_GetSupportedNativeDisplayRefreshRates()
3360   Ветка препроцессора — #else
3361     Вызывает Result.Add(60)
3363 Возвращает Result
```

<a id="sym-1187854"></a>

## FAndroidMisc::SetNativeDisplayRefreshRate

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3366 · function

```
bool FAndroidMisc::SetNativeDisplayRefreshRate(int32 RefreshRate)
```

AST · строки 3366–3374

```
3368 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
3369   Объявляет — extern bool AndroidThunkCpp_SetNativeDisplayRefreshRate(int32 RefreshRate);
3370   Возвращает AndroidThunkCpp_SetNativeDisplayRefreshRate(RefreshRate)
3371   Ветка препроцессора — #else
3372     Возвращает RefreshRate == 60
```

<a id="sym-1187855"></a>

## FAndroidMisc::GetNativeDisplayRefreshRate

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3376 · function

```
int32 FAndroidMisc::GetNativeDisplayRefreshRate()
```

AST · строки 3376–3385

```
3378 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
3379   Объявляет — extern int32 AndroidThunkCpp_GetNativeDisplayRefreshRate();
3380   Возвращает AndroidThunkCpp_GetNativeDisplayRefreshRate()
3381   Ветка препроцессора — #else
3382     Возвращает 60
```

<a id="sym-1187856"></a>

## ValueOutsideThreshold

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3387 · function

```
bool ValueOutsideThreshold(float Value,float BaseLine,float Threshold)
```

AST · строки 3387–3391

```
3389 Возвращает Value > BaseLine * (1.0f + Threshold) || Value < BaseLine * (1.0f - Threshold)
```

<a id="sym-1187857"></a>

## FAndroidMisc::SetMemoryWarningHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3395 · function

```
void FAndroidMisc::SetMemoryWarningHandler(void (* InHandler)(const FGenericMemoryWarningContext & Context))
```

AST · строки 3395–3399

```
3397 Вызывает check(IsInGameThread())
3398 Записывает в GMemoryWarningHandler значение InHandler
```

<a id="sym-1187858"></a>

## FAndroidMisc::HasMemoryWarningHandler

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3401 · function

```
bool FAndroidMisc::HasMemoryWarningHandler()
```

AST · строки 3401–3405

```
3403 Вызывает check(IsInGameThread())
3404 Возвращает GMemoryWarningHandler != nullptr
```

<a id="sym-1187859"></a>

## FAndroidMisc::SupportsBackbufferSampling

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3407 · function

```
bool FAndroidMisc::SupportsBackbufferSampling()
```

AST · строки 3407–3420

```
3409 Объявляет — static int32 CachedAndroidOpenGLSupportsBackbufferSampling = -1;
3411 Если (CachedAndroidOpenGLSupportsBackbufferSampling == -1)
3413   Объявляет — bool bAndroidOpenGLSupportsBackbufferSampling = false;
3414   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bAndroidOpenGLSupportsBackbufferSampling"), bAndroidOpenGLSupportsBackbufferSampling, GEngineIni)
3416   Записывает в CachedAndroidOpenGLSupportsBackbufferSampling значение (bAndroidOpenGLSupportsBackbufferSampling || FAndroidMisc::ShouldUseVulkan()) ? 1 : 0
3419 Возвращает CachedAndroidOpenGLSupportsBackbufferSampling == 1
```

<a id="sym-1187860"></a>

## FAndroidMisc::NonReentrantRequestExit

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3422 · function

```
void FAndroidMisc::NonReentrantRequestExit()
```

AST с фрагментами · строки 3422–3433

```
3424 Ветка препроцессора — #if UE_SET_REQUEST_EXIT_ON_TICK_ONLY
3426   Объявляет — extern bool GShouldRequestExit;
3427   Записывает в GShouldRequestExit значение true
3428   Ветка препроцессора — #else
3429     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsRequestingExit = true;
3431     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1187861"></a>

## FAndroidMisc::RegisterThreadName

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3435 · function

```
void FAndroidMisc::RegisterThreadName(const char * Name,uint32 ThreadId)
```

AST · строки 3435–3442

```
3437 Объявляет — FScopeLock Lock(&AndroidThreadNamesLock);
3438 Если (!AndroidThreadNames.Contains(ThreadId))
3440   Вызывает AndroidThreadNames.Add(ThreadId, Name)
```

<a id="sym-1187862"></a>

## FAndroidMisc::GetThreadName

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3444 · function

```
const char * FAndroidMisc::GetThreadName(uint32 ThreadId)
```

AST · строки 3444–3449

```
3446 Объявляет — FScopeLock Lock(&AndroidThreadNamesLock);
3447 Объявляет — const char** ThreadName = AndroidThreadNames.Find(ThreadId);
3448 Возвращает ThreadName ? *ThreadName : nullptr
```

<a id="sym-1187863"></a>

## FAndroidMisc::SetCellularPreference

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3451 · function

```
void FAndroidMisc::SetCellularPreference(int32 Value)
```

AST · строки 3451–3456

```
3453 Ветка препроцессора — #if USE_ANDROID_JNI
3454   Вызывает AndroidThunkCpp_SetSharedPreferenceInt(TEXT("CellularNetworkPreferences"), TEXT("AllowCellular"), Value)
```

<a id="sym-1187864"></a>

## FAndroidMisc::GetCellularPreference

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3458 · function

```
int32 FAndroidMisc::GetCellularPreference()
```

AST · строки 3458–3465

```
3460 Объявляет — int32 Result = 0;
3461 Ветка препроцессора — #if USE_ANDROID_JNI
3462   Записывает в Result значение AndroidThunkCpp_GetSharedPreferenceInt(TEXT("CellularNetworkPreferences"), TEXT("AllowCellular"), Result)
3464 Возвращает Result
```

<a id="sym-1187865"></a>

## FAndroidMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3467 · function

```
void FAndroidMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

AST · строки 3467–3474

```
3469 Записывает в AllowedDeviceOrientation значение NewAllowedDeviceOrientation
3471 Ветка препроцессора — #if USE_ANDROID_JNI && !USE_ANDROID_STANDALONE
3472   Вызывает AndroidThunkCpp_SetOrientation(GetAndroidScreenOrientation(NewAllowedDeviceOrientation))
```

<a id="sym-1187866"></a>

## FAndroidMisc::GetAndroidScreenOrientation

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3477 · function

```
int32 FAndroidMisc::GetAndroidScreenOrientation(EDeviceScreenOrientation ScreenOrientation)
```

AST · строки 3477–3515

```
3479 Объявляет — EAndroidScreenOrientation AndroidScreenOrientation = EAndroidScreenOrientation::SCREEN_ORIENTATION_UNSPECIFIED;
3480 Выбор ветви — switch (ScreenOrientation)
3482   Ветка EDeviceScreenOrientation::Unknown
3483     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_UNSPECIFIED
3484     Выходит из ближайшего цикла или switch — break;
3485   Ветка EDeviceScreenOrientation::Portrait
3486     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_PORTRAIT
3487     Выходит из ближайшего цикла или switch — break;
3488   Ветка EDeviceScreenOrientation::PortraitUpsideDown
3489     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_REVERSE_PORTRAIT
3490     Выходит из ближайшего цикла или switch — break;
3491   Ветка EDeviceScreenOrientation::LandscapeLeft
3492     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_LANDSCAPE
3493     Выходит из ближайшего цикла или switch — break;
3494   Ветка EDeviceScreenOrientation::LandscapeRight
3495     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_REVERSE_LANDSCAPE
3496     Выходит из ближайшего цикла или switch — break;
3497   Ветка EDeviceScreenOrientation::FaceUp
3498     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_UNSPECIFIED
3499     Выходит из ближайшего цикла или switch — break;
3500   Ветка EDeviceScreenOrientation::FaceDown
3501     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_UNSPECIFIED
3502     Выходит из ближайшего цикла или switch — break;
3503   Ветка EDeviceScreenOrientation::PortraitSensor
3504     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_SENSOR_PORTRAIT
3505     Выходит из ближайшего цикла или switch — break;
3506   Ветка EDeviceScreenOrientation::LandscapeSensor
3507     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_SENSOR_LANDSCAPE
3508     Выходит из ближайшего цикла или switch — break;
3509   Ветка EDeviceScreenOrientation::FullSensor
3510     Записывает в AndroidScreenOrientation значение EAndroidScreenOrientation::SCREEN_ORIENTATION_SENSOR
3511     Выходит из ближайшего цикла или switch — break;
3514 Возвращает static_cast<int32>(AndroidScreenOrientation)
```

<a id="sym-1187867"></a>

## AndroidThunkCpp_ShowConsoleWindow

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3518 · prototype

```
void AndroidThunkCpp_ShowConsoleWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187868"></a>

## FAndroidMisc::ShowConsoleWindow

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3519 · function

```
void FAndroidMisc::ShowConsoleWindow()
```

AST · строки 3519–3524

```
3521 Ветка препроцессора — #if !UE_BUILD_SHIPPING && USE_ANDROID_JNI
3522   Вызывает AndroidThunkCpp_ShowConsoleWindow()
```

<a id="sym-1187869"></a>

## FAndroidMisc::AddNetworkListener

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3526 · function

```
FDelegateHandle FAndroidMisc::AddNetworkListener(FCoreDelegates::FOnNetworkConnectionChanged::FDelegate && InNewDelegate)
```

AST · строки 3526–3538

```
3529 Если (!FCoreDelegates::OnNetworkConnectionChanged.IsBound())
3531   Ветка препроцессора — #if USE_ANDROID_JNI
3532     Объявляет — extern void AndroidThunkJava_AddNetworkListener();
3533     Вызывает AndroidThunkJava_AddNetworkListener()
3537 Возвращает FCoreDelegates::OnNetworkConnectionChanged.Add(MoveTemp(InNewDelegate))
```

<a id="sym-1187870"></a>

## FAndroidMisc::RemoveNetworkListener

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3540 · function

```
bool FAndroidMisc::RemoveNetworkListener(FDelegateHandle Handle)
```

AST · строки 3540–3554

```
3542 Объявляет — bool bSuccess = FCoreDelegates::OnNetworkConnectionChanged.Remove(Handle);
3553 Возвращает bSuccess
```

<a id="sym-1187871"></a>

## FAndroidMisc::GetVirtualKeyboardInputHeight

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3556 · function

```
float FAndroidMisc::GetVirtualKeyboardInputHeight()
```

AST · строки 3556–3564

```
3558 Ветка препроцессора — #if USE_ANDROID_JNI
3559   Объявляет — extern float AndroidThunkCpp_GetMetaDataFloat(const FString& Key);
3560   Возвращает AndroidThunkCpp_GetMetaDataFloat(TEXT("unreal.input.virtualKeyboardInputHeight"))
3561   Ветка препроцессора — #else
3562     Возвращает 0.0f
```

<a id="sym-1187872"></a>

## FAndroidMisc::IsConsoleOpen

Source/Runtime/Core/Private/Android/AndroidPlatformMisc.cpp, строка 3567 · function

```
bool FAndroidMisc::IsConsoleOpen()
```

AST · строки 3567–3570

```
3569 Возвращает GDebugConsoleOpen
```

<a id="sym-1187873"></a>

## __llvm_profile_reset_counters

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 8 · prototype

```
void __llvm_profile_reset_counters(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1188.md#sym-1187878) · [строка 40](symbols-1195.md#sym-1194655)

<a id="sym-1187874"></a>

## __llvm_profile_write_file

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 9 · prototype

```
int __llvm_profile_write_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187875"></a>

## __llvm_profile_set_filename

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 10 · prototype

```
void __llvm_profile_set_filename(char *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1188.md#sym-1187879) · [строка 51](symbols-1195.md#sym-1194656)

<a id="sym-1187876"></a>

## AndroidRelativeToAbsolutePath

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 12 · prototype

```
FString AndroidRelativeToAbsolutePath(bool bUseInternalBasePath,FString RelPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187877"></a>

## PGO_GetOutputDirectory

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 15 · function

```
FString PGO_GetOutputDirectory()
```

AST · строки 15–26

```
17 Объявляет — FString PGOOutputDirectory;
18 Если (FParse::Value(FCommandLine::Get(), TEXT("pgoprofileoutput="), PGOOutputDirectory))
20   Возвращает PGOOutputDirectory
23 Объявляет — FString DefaultPGODir = AndroidRelativeToAbsolutePath(false, FPaths::ProjectSavedDir());
24 Вызывает UE_LOGF(LogAndroid, Warning, "No PGO output destination path specifed, defaulting to %ls", *DefaultPGODir)
25 Возвращает DefaultPGODir
```

<a id="sym-1187878"></a>

## PGO_ResetCounters

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 28 · function

```
void PGO_ResetCounters()
```

AST · строки 28–34

```
32 Вызывает UE_LOGF(LogAndroid, Log, "Resetting PGO counters.")
33 Вызывает __llvm_profile_reset_counters()
```

<a id="sym-1187879"></a>

## PGO_WriteFile

Source/Runtime/Core/Private/Android/AndroidPlatformPGO.cpp, строка 36 · function

```
void PGO_WriteFile()
```

AST · строки 36–56

```
38 Объявляет — static const FString OutputDirectory = PGO_GetOutputDirectory();
39 Объявляет — FString OutputFileName = OutputDirectory + FString::Printf(TEXT("/%d.profraw"), ++PGOFileCounter);
41 Вызывает UE_LOGF(LogAndroid, Log, "Writing out PGO results file: \"%ls\".", *OutputFileName)
42 Вызывает __llvm_profile_set_filename(TCHAR_TO_ANSI(*OutputFileName))
44 Если (__llvm_profile_write_file() != 0)
46   Вызывает UE_LOGF(LogAndroid, Error, "Failed to write PGO output file.")
48 Иначе
50   Вызывает UE_LOGF(LogAndroid, Log, "PGO results file written successfully.")
55 Вызывает PGO_ResetCounters()
```

<a id="sym-1187880"></a>

## FAndroidPlatformProcess::GetDllHandle

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 33 · function

```
void * FAndroidPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

AST · строки 33–50

```
35 Вызывает check(Filename)
38 Объявляет — void* Handle = dlopen(TCHAR_TO_ANSI(Filename), RTLD_NOLOAD | RTLD_LAZY | RTLD_LOCAL);
40 Если (!Handle)
43   Записывает в Handle значение dlopen(TCHAR_TO_ANSI(Filename), RTLD_LAZY | RTLD_LOCAL)
45 Если (!Handle)
47   Вызывает UE_LOGF(LogAndroid, Warning, "dlopen failed: %ls", ANSI_TO_TCHAR(dlerror()))
49 Возвращает Handle
```

<a id="sym-1187881"></a>

## FAndroidPlatformProcess::FreeDllHandle

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 52 · function

```
void FAndroidPlatformProcess::FreeDllHandle(void * DllHandle)
```

AST · строки 52–56

```
54 Вызывает check(DllHandle)
55 Вызывает dlclose(DllHandle)
```

<a id="sym-1187882"></a>

## FAndroidPlatformProcess::GetDllExport

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 58 · function

```
void * FAndroidPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

AST · строки 58–63

```
60 Вызывает check(DllHandle)
61 Вызывает check(ProcName)
62 Возвращает dlsym(DllHandle, TCHAR_TO_ANSI(ProcName))
```

<a id="sym-1187883"></a>

## FAndroidPlatformProcess::ComputerName

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 65 · function

```
const TCHAR * FAndroidPlatformProcess::ComputerName()
```

AST · строки 65–74

```
67 Объявляет — static FString ComputerName;
68 Если (ComputerName.Len() == 0)
70   Записывает в ComputerName значение FAndroidMisc::GetDeviceModel()
73 Возвращает *ComputerName
```

<a id="sym-1187884"></a>

## FAndroidPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 76 · function

```
void FAndroidPlatformProcess::SetThreadAffinityMask(uint64 InAffinityMask)
```

AST · строки 76–88

```
82 Если (FPlatformAffinity::GetNoAffinityMask() != InAffinityMask)
84   Объявляет — pid_t ThreadId = gettid();
85   Объявляет — int AffinityMask = (int)InAffinityMask;
86   Вызывает syscall(__NR_sched_setaffinity, ThreadId, sizeof(AffinityMask), &AffinityMask)
```

<a id="sym-1187885"></a>

## FAndroidPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 90 · function

```
uint32 FAndroidPlatformProcess::GetCurrentProcessId()
```

Возвращает результат getpid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает getpid()
```

<a id="sym-1187886"></a>

## FAndroidPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 95 · function

```
uint32 FAndroidPlatformProcess::GetCurrentCoreNumber()
```

AST · строки 95–100

```
97 Объявляет — unsigned CPU;
98 Объявляет — int Err = syscall(__NR_getcpu, &CPU, nullptr, nullptr);
99 Возвращает (!Err) ? CPU : 0
```

<a id="sym-1187887"></a>

## FAndroidPlatformProcess::BaseDir

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 102 · function

```
const TCHAR * FAndroidPlatformProcess::BaseDir()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает TEXT("")
```

<a id="sym-1187888"></a>

## FAndroidPlatformProcess::ExecutableName

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 107 · function

```
const TCHAR * FAndroidPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST · строки 107–116

```
109 Ветка препроцессора — #if USE_ANDROID_FILE
110   Объявляет — extern FString GAndroidProjectName;
111   Возвращает *GAndroidProjectName
112   Ветка препроцессора — #else
113     Вызывает UE_LOGF(LogAndroid, Fatal, "A sub-platform that doesn't use USE_ANDROID_FILE must implement PlatformProcess::ExecutableName")
114     Возвращает TEXT("")
```

<a id="sym-1187889"></a>

## FAndroidPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 118 · function

```
FRunnableThread * FAndroidPlatformProcess::CreateRunnableThread()
```

AST · строки 118–121

```
120 Возвращает new FRunnableThreadAndroid()
```

<a id="sym-1187890"></a>

## FAndroidPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 123 · function

```
bool FAndroidPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

Результат определяет оператор != для левого операнда URL и правого операнда nullptr.

AST · строки 123–126

```
125 Возвращает URL != nullptr
```

<a id="sym-1187891"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 128 · prototype

```
DECLARE_DELEGATE_OneParam(FAndroidLaunchURLDelegate,const FString &)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (FAndroidLaunchURLDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1187892"></a>

## FAndroidPlatformProcess::LaunchURL

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 132 · function

```
void FAndroidPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST · строки 132–152

```
134 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
136   Если (Error)
138     Записывает в *Error значение TEXT("LaunchURL cancelled by delegate")
140   Завершает вызов без значения
143 Вызывает check(URL)
144 Объявляет — const FString URLWithParams = FString::Printf(TEXT("%s %s"), URL, Parms ? Parms : TEXT("")).TrimEnd();
146 Вызывает OnAndroidLaunchURL.ExecuteIfBound(URLWithParams)
148 Если (Error != nullptr)
150   Записывает в *Error значение TEXT("")
```

<a id="sym-1187893"></a>

## FAndroidPlatformProcess::GetGameBundleId

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 154 · function

```
FString FAndroidPlatformProcess::GetGameBundleId()
```

AST · строки 154–171

```
156 Ветка препроцессора — #if USE_ANDROID_JNI
157   Объявляет — JNIEnv* JEnv = AndroidJavaEnv::GetJavaEnv();
158   Если (nullptr != JEnv)
160     Объявляет — jclass Class = AndroidJavaEnv::FindJavaClassGlobalRef(ANDROID_GAMEACTIVITY_BASE_CLASSPATH);
161     Если (nullptr != Class)
163       Объявляет — jmethodID getAppPackageNameMethodId = JEnv->GetStaticMethodID(Class, "getAppPackageName", "()Ljava/lang/String;");
164       Объявляет — FString PackageName = FJavaHelper::FStringFromLocalRef(JEnv, (jstring)JEnv->CallStaticObjectMethod(Class, getAppPackageNameMethodId, nullptr));
165       Вызывает JEnv->DeleteGlobalRef(Class)
166       Возвращает PackageName
170 Возвращает TEXT("")
```

<a id="sym-1187894"></a>

## FAndroidPlatformProcess::SetThreadName

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 173 · function

```
void FAndroidPlatformProcess::SetThreadName(const TCHAR * ThreadName)
```

AST · строки 173–176

```
175 Вызывает pthread_setname_np(pthread_self(), TCHAR_TO_ANSI(ThreadName))
```

<a id="sym-1187895"></a>

## FAndroidPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 178 · function

```
bool FAndroidPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

AST · строки 178–188

```
180 Операция — (void)(ProcessId)
181 Объявляет — FAndroidMisc::FCPUState& AndroidCPUState = FAndroidMisc::GetCPUState();
182 Записывает в ProcessUsageFraction значение (float)AndroidCPUState.AverageUtilization
184 Записывает в IdleUsageFraction значение 1.0f - (float)AndroidCPUState.AverageUtilization
187 Возвращает AndroidCPUState.CoreCount != 0
```

<a id="sym-1187896"></a>

## AndroidSetAffinityOnThread

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 197 · function

```
void AndroidSetAffinityOnThread()
```

AST · строки 197–207

```
199 Если (IsInActualRenderingThread())
201   Вызывает FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetRenderingThreadMask())
203 Иначе
203   Если (IsInGameThread())
205     Вызывает FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetMainGameMask())
```

<a id="sym-1187897"></a>

## ApplyDefaultThreadAffinity

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 209 · function

```
void ApplyDefaultThreadAffinity(IConsoleVariable * Var)
```

AST · строки 209–250

```
211 Объявляет — FString AffinityCmd = CVarAndroidDefaultThreadAffinity.GetValueOnAnyThread();
213 Объявляет — TArray<FString> Args;
214 Если (AffinityCmd.ParseIntoArrayWS(Args) > 0)
216   Цикл — for (int32 Index = 0; Index + 1 < Args.Num(); Index += 2)
218     Объявляет — uint64 Aff = FParse::HexNumber(*Args[Index + 1]);
219     Если (!Aff)
221       Вызывает UE_LOGF(LogAndroid, Display, "Parsed 0 for affinity, using 0xFFFFFFFFFFFFFFFF instead")
222       Записывает в Aff значение 0xFFFFFFFFFFFFFFFF
225     Если (Args[Index] == TEXT("GT"))
227       Записывает в FAndroidAffinity::GameThreadMask значение Aff
229     Иначе
229       Если (Args[Index] == TEXT("RT"))
231         Записывает в FAndroidAffinity::RenderingThreadMask значение Aff
235   Если (FTaskGraphInterface::IsRunning())
237     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&AndroidSetAffinityOnThread), TStatId(), NULL, ENamedThreads::GetRenderThread())
241     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&AndroidSetAffinityOnThread), TStatId(), NULL, ENamedThreads::GameThread)
245   Иначе
247     Вызывает AndroidSetAffinityOnThread()
```

<a id="sym-1187898"></a>

## AndroidSetupDefaultThreadAffinity

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 252 · function

```
void AndroidSetupDefaultThreadAffinity()
```

AST · строки 252–258

```
254 Вызывает ApplyDefaultThreadAffinity(nullptr)
257 Вызывает CVarAndroidDefaultThreadAffinity->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&ApplyDefaultThreadAffinity))
```

<a id="sym-1187899"></a>

## UE::Jni::FGameActivity::nativeSetAffinityInfo

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 266 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetAffinityInfo(JNIEnv * jenv,jobject thiz,jboolean bEnableAffinity,jint bigCoreMask,jint littleCoreMask)
```

Границы Ctags · строки 266–271

```
268 Записывает в EnableLittleCoreAffinity значение bEnableAffinity
269 Записывает в BigCoreMask значение bigCoreMask
270 Записывает в LittleCoreMask значение littleCoreMask
```

<a id="sym-1187900"></a>

## FAndroidAffinity::GetLittleCoreMask

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 274 · function

```
uint64 FAndroidAffinity::GetLittleCoreMask()
```

AST · строки 274–287

```
276 Объявляет — static int Mask = 0;
277 Если (Mask == 0)
279   Записывает в Mask значение FGenericPlatformAffinity::GetNoAffinityMask()
280   Если (EnableLittleCoreAffinity)
282     Записывает в Mask значение LittleCoreMask
283     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("LittleCore Affinity applying mask: 0x%0x"), Mask)
286 Возвращает Mask
```

<a id="sym-1187901"></a>

## AndroidThreadPriorityToNice

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 289 · function

```
int AndroidThreadPriorityToNice(EThreadPriority NewPriority)
```

AST · строки 289–308

```
291 Объявляет — static const int LOWEST = 19;
292 Объявляет — static const int BACKGROUND = 10;
293 Объявляет — static const int NORMAL = 0;
294 Объявляет — static const int FOREGROUND = -2;
295 Объявляет — static const int URGENT = -8;
297 Объявляет — static const int ThreadPriorityToNiceValue[7] = { NORMAL , // TPri_Normal NORMAL - 2, // TPri_AboveNormal NORMAL + 3, // TPri_BelowNormal NORMAL - 4, // TPri_Highest BACKGROUND, // TPri_Lowest NORMAL+2, // TPri_SlightlyBelowNormal URGENT, // TPri_TimeCritical };
306 Операция — static_assert(UE_ARRAY_COUNT(ThreadPriorityToNiceValue) == EThreadPriority::TPri_Num, "This array is expected to be 1:1 mapping with EThreadPriority.");
307 Возвращает ThreadPriorityToNiceValue[(int)NewPriority]
```

<a id="sym-1187902"></a>

## FRunnableThreadAndroid::SetThreadPriority

Source/Runtime/Core/Private/Android/AndroidPlatformProcess.cpp, строка 311 · function

```
void FRunnableThreadAndroid::SetThreadPriority(pthread_t InThread,EThreadPriority NewPriority)
```

AST · строки 311–345

```
313 Вызывает check((int)NewPriority >= 0 && NewPriority < EThreadPriority::TPri_Num)
314 Записывает в NewPriority значение (EThreadPriority)FMath::Clamp((int)NewPriority, 0, (int)(EThreadPriority::TPri_Num - 1))
317 Объявляет — int32 InitialPolicy;
318 Объявляет — int32 NewPolicy = (NewPriority == EThreadPriority::TPri_Lowest) ? SCHED_BATCH : SCHED_NORMAL;
319 Объявляет — struct sched_param Sched = { };
320 Вызывает pthread_getschedparam(InThread, &InitialPolicy, &Sched)
324 Объявляет — const bool bCanLog = ErrorLogLimit >= 0;
325 Объявляет — bool bErrorEncountered = false;
327 Если (InitialPolicy != NewPolicy && (sched_setscheduler(ThreadID, NewPolicy, &Sched)!=0) && bCanLog)
329   Записывает в bErrorEncountered значение true
330   Вызывает UE_LOGF(LogHAL, Error, "Failed to set %ls thread scheduler, tid %d from %d to %d (errno %d)", *GetThreadName(), ThreadID, InitialPolicy, NewPolicy, errno)
333 Объявляет — int InitialNice = getpriority(PRIO_PROCESS, ThreadID);
334 Объявляет — int NewNice = AndroidThreadPriorityToNice(NewPriority);
335 Если (InitialNice != NewNice && (setpriority(PRIO_PROCESS, ThreadID, NewNice) != 0) && bCanLog)
337   Записывает в bErrorEncountered значение true
338   Вызывает UE_LOGF(LogHAL, Error, "Failed to set %ls thread priority, tid %d from %d to %d (errno %d)", *GetThreadName(), ThreadID, InitialNice, NewNice, errno)
341 Если (bCanLog && bErrorEncountered)
343   Операция — ErrorLogLimit--
```

<a id="sym-1187903"></a>

## XomSignalHandler

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 44 · function

```
void XomSignalHandler(int Sig)
```

Передаёт управление siglongjmp с аргументами XomJmp, Sig. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает siglongjmp(XomJmp, Sig)
```

<a id="sym-1187904"></a>

## FAndroidPlatformStackWalk::InitStackWalking

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 49 · function

```
bool FAndroidPlatformStackWalk::InitStackWalking()
```

AST · строки 49–96

```
51 Если (StackWalkingInitialized)
53   Возвращает true
56 Ветка препроцессора — #if HAS_LIBUNWIND
62   Объявляет — sigset_t SignalSet;
63   Вызывает sigemptyset(&SignalSet)
64   Вызывает sigaddset(&SignalSet, SIGSEGV)
66   Объявляет — struct sigaction SigAction;
67   Объявляет — struct sigaction OldSigAction;
68   Объявляет — sigset_t OldSignalSet;
69   Вызывает memset(&SigAction, 0, sizeof(SigAction))
70   Записывает в SigAction.sa_handler значение XomSignalHandler
71   Записывает в SigAction.sa_mask значение SignalSet
73   Вызывает sigprocmask(SIG_SETMASK, &SigAction.sa_mask, &OldSignalSet)
74   Вызывает sigaction(SIGSEGV, &SigAction, &OldSigAction)
76   Если (sigsetjmp(XomJmp, 1) == 0)
79     Объявляет — const uint32 Depth = 16;
80     Объявляет — void* Stack[Depth];
81     Вызывает unw_backtrace((void**)Stack, Depth)
82     Записывает в DisableStackBacktracing значение false
84   Иначе
87     Вызывает __android_log_print(ANDROID_LOG_DEBUG, "UE", "XOM has been detected")
90   Вызывает sigaction(SIGSEGV, &OldSigAction, nullptr)
91   Вызывает sigprocmask(SIG_SETMASK, &OldSignalSet, nullptr)
93   Записывает в StackWalkingInitialized значение true
95 Возвращает true
```

<a id="sym-1187905"></a>

## FAndroidPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 98 · function

```
void FAndroidPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

AST · строки 98–154

```
100 Объявляет — Dl_info DylibInfo;
101 Объявляет — int32 Result = dladdr((const void*)ProgramCounter, &DylibInfo);
102 Если (Result == 0)
104   Завершает вызов без значения
107 Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
109 Объявляет — int32 Status = 0;
110 Объявляет — ANSICHAR* DemangledName = NULL;
114 Объявляет — size_t DemangledNameLen = 8192;
115 Объявляет — ANSICHAR DemangledNameBuffer[8192] = { 0 };
116 Записывает в DemangledName значение abi::__cxa_demangle(DylibInfo.dli_sname, DemangledNameBuffer, &DemangledNameLen, &Status)
118 Если (DemangledName)
121   Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s ", DemangledName)
123 Иначе
123   Если (DylibInfo.dli_sname)
126     Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s() ", DylibInfo.dli_sname)
128   Иначе
131     Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "[Unknown]() ")
136 Вызывает FCStringAnsi::Strcat(out_SymbolInfo.Filename, "Unknown")
137 Записывает в out_SymbolInfo.LineNumber значение 0
140 Записывает в out_SymbolInfo.OffsetInModule значение ProgramCounter - (uint64)DylibInfo.dli_fbase
143 Объявляет — ANSICHAR* DylibPath = (ANSICHAR*)DylibInfo.dli_fname;
144 Объявляет — ANSICHAR* DylibName = FCStringAnsi::Strrchr(DylibPath, '/');
145 Если (DylibName)
147   Обновляет DylibName операцией += с 1
149 Иначе
151   Записывает в DylibName значение DylibPath
153 Вызывает FCStringAnsi::Strcpy(out_SymbolInfo.ModuleName, DylibName)
```

<a id="sym-1187906"></a>

## AndroidStackWalkHelpers::BacktraceCallback

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 161 · function

```
_Unwind_Reason_Code AndroidStackWalkHelpers::BacktraceCallback(struct _Unwind_Context * Context,void * InDepthPtr)
```

AST · строки 161–178

```
163 Объявляет — uint32* DepthPtr = (uint32*)InDepthPtr;
166 Если (*DepthPtr >= MaxDepth)
168   Возвращает _Unwind_Reason_Code::_URC_END_OF_STACK
171 Объявляет — uint64 ip = (uint64)_Unwind_GetIP(Context);
172 Если (ip)
174   Записывает в BackTrace[*DepthPtr] значение ip
175   Операция — (*DepthPtr)++
177 Возвращает _Unwind_Reason_Code::_URC_NO_REASON
```

<a id="sym-1187907"></a>

## backtrace_signal

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 184 · function

```
int backtrace_signal(void * sigcontext,void ** buffer,int size)
```

AST · строки 184–210

```
186 Объявляет — unw_cursor_t cursor;
187 Объявляет — unw_word_t ip;
188 Объявляет — int n = 0;
190 Если (unw_init_local2(&cursor, (unw_context_t *)sigcontext, 1) < 0)
192   Возвращает 0
195 Тело цикла — do
197   Если (n >= size)
199     Возвращает n
202   Если (unw_get_reg(&cursor, UNW_REG_IP, &ip) < 0)
204     Возвращает n
206   Записывает в buffer[n++] значение (void *)(uintptr_t)ip
195 Условие продолжения — (unw_step(&cursor) > 0)
209 Возвращает n
```

<a id="sym-1187908"></a>

## unwind_backtrace_signal

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 213 · prototype

```
int32 unwind_backtrace_signal(void * sigcontext,uint64 * Backtrace,int32 MaxDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1187909"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 215 · function

```
uint32 FAndroidPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 215–269

```
217 Если (DisableStackBacktracing)
219   Возвращает 0
223 Если (BackTrace == NULL || MaxDepth == 0)
225   Возвращает 0
229 Вызывает FPlatformMemory::Memzero(BackTrace, MaxDepth * sizeof(uint64))
231 Объявляет — auto DefaultUnwindBacktrace = [BackTrace, MaxDepth]() { AndroidStackWalkHelpers::BackTrace = BackTrace; AndroidStackWalkHelpers::MaxDepth = MaxDepth; uint32 Depth = 0; _Unwind_Backtrace(AndroidStackWalkHelpers::BacktraceCallback, &Depth); return Depth; };
240 Ветка препроцессора — #if PLATFORM_ANDROID_ARM
241   Если (Context)
247     Возвращает unwind_backtrace_signal(Context, BackTrace, MaxDepth)
249   Иначе
251     Возвращает DefaultUnwindBacktrace()
253   Ветка препроцессора — #elif HAS_LIBUNWIND
254     Если (Context)
259       Возвращает backtrace_signal(Context, (void**)BackTrace, MaxDepth)
261     Иначе
263       Возвращает unw_backtrace((void**)BackTrace, MaxDepth)
265     Ветка препроцессора — #else
266       Возвращает DefaultUnwindBacktrace()
```

<a id="sym-1187910"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTrace::__anon9afc5d660102

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 232 · function

```
FAndroidPlatformStackWalk::CaptureStackBackTrace::__anon9afc5d660102()
```

Лямбда AST · строки 232–238

```
231 Захват лямбды — [BackTrace, MaxDepth]
233 Записывает в AndroidStackWalkHelpers::BackTrace значение BackTrace
234 Записывает в AndroidStackWalkHelpers::MaxDepth значение MaxDepth
235 Объявляет — uint32 Depth = 0;
236 Вызывает _Unwind_Backtrace(AndroidStackWalkHelpers::BacktraceCallback, &Depth)
237 Возвращает Depth
```

<a id="sym-1187911"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 271 · function

```
uint32 FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(uint64 * BackTrace,uint32 MaxDepth)
```

AST · строки 271–337

```
273 Ветка препроцессора — #if PLATFORM_ANDROID_ARM64 || PLATFORM_ANDROID_X64
274   Объявляет — uint64 StackTopPtr = 0;
277   Объявляет — const bool bIsMainThread = gettid() == getpid();
278   Объявляет — static uint64 StackTopMainThread = 0;
279   Если (bIsMainThread && StackTopMainThread != 0)
281     Записывает в StackTopPtr значение StackTopMainThread
283   Иначе
285     Объявляет — pthread_attr_t ThreadAttr;
286     Вызывает pthread_getattr_np(pthread_self(), &ThreadAttr)
288     Объявляет — void* StackBase;
289     Объявляет — size_t StackSize;
290     Вызывает pthread_attr_getstack(&ThreadAttr, &StackBase, &StackSize)
292     Записывает в StackTopPtr значение (uint64)StackBase + StackSize
294     Если (bIsMainThread)
296       Записывает в StackTopMainThread значение StackTopPtr
300   Операция — struct StackFrame { StackFrame* NextFrame; UPTRINT ReturnPtr; inline UPTRINT GetReturnPtr() { #if PLATFORM_ANDROID_ARM64 register uintptr_t Ptr = ReturnPtr; asm("xpaclri" : "+r"(Ptr)); // this instruction is mapped to NOP on pre-PAC architectures return Ptr; #else return ReturnPtr; #endif } }
317   Объявляет — StackFrame* FrameEnd = (StackFrame*)StackTopPtr;
318   Объявляет — StackFrame* FrameStart = (StackFrame*)__builtin_frame_address(0);
320   Объявляет — uint32 NumStackFrames = 0;
322   Цикл — for (StackFrame* CurrentFrame = FrameStart; NumStackFrames < MaxDepth && CurrentFrame->NextFrame > FrameStart && CurrentFrame->NextFrame <= FrameEnd && ((UPTRINT)CurrentFrame->NextFrame & (sizeof(StackFrame) - 1)) == 0 && // stop at unaligned frame CurrentFrame->GetReturnPtr() != 0; // stop if function ptr is 0 CurrentFrame = CurrentFrame->NextFrame, NumStackFrames++)
330     Записывает в BackTrace[NumStackFrames] значение CurrentFrame->GetReturnPtr()
333   Возвращает NumStackFrames
334   Ветка препроцессора — #else
335     Возвращает 0
```

<a id="sym-1187912"></a>

## FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking::StackFrame::GetReturnPtr

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 305 · function

```
UPTRINT FAndroidPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking::StackFrame::GetReturnPtr()
```

AST · строки 305–314

```
307 Ветка препроцессора — #if PLATFORM_ANDROID_ARM64
308   Объявляет — register uintptr_t Ptr = ReturnPtr;
309   Операция — asm("xpaclri" : "+r"(Ptr))
310   Возвращает Ptr
311   Ветка препроцессора — #else
312     Возвращает ReturnPtr
```

<a id="sym-1187913"></a>

## FAndroidPlatformStackWalk::SymbolInfoToHumanReadableString

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 339 · function

```
bool FAndroidPlatformStackWalk::SymbolInfoToHumanReadableString(const FProgramCounterSymbolInfo & SymbolInfo,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize)
```

AST · строки 339–413

```
341 Объявляет — const int32 MAX_TEMP_SPRINTF = 256;
356 Если (HumanReadableString && HumanReadableStringSize > 0)
358   Объявляет — ANSICHAR StackLine[MAX_SPRINTF] = { 0 };
361   Объявляет — const ANSICHAR* Pos0 = FCStringAnsi::Strrchr(SymbolInfo.ModuleName, '\\');
362   Объявляет — const ANSICHAR* Pos1 = FCStringAnsi::Strrchr(SymbolInfo.ModuleName, '/');
363   Объявляет — const UPTRINT RealPos = FMath::Max((UPTRINT)Pos0, (UPTRINT)Pos1);
364   Объявляет — const ANSICHAR* StrippedModuleName = RealPos > 0 ? (const ANSICHAR*)(RealPos + 1) : SymbolInfo.ModuleName;
367   Объявляет — ANSICHAR PCAddress[MAX_TEMP_SPRINTF] = { 0 };
368   Вызывает FCStringAnsi::Snprintf(PCAddress, MAX_TEMP_SPRINTF, "0x%016llX ", SymbolInfo.ProgramCounter)
369   Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, PCAddress)
372   Объявляет — const bool bHasValidModuleName = FCStringAnsi::Strlen(StrippedModuleName) > 0;
373   Если (bHasValidModuleName)
375     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, StrippedModuleName)
378   Вызывает FCStringAnsi::Snprintf(PCAddress, MAX_TEMP_SPRINTF, "(0x%016llX)", SymbolInfo.OffsetInModule)
379   Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, PCAddress)
380   Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, "!")
383   Объявляет — const bool bHasValidFunctionName = FCStringAnsi::Strlen(SymbolInfo.FunctionName) > 0;
384   Если (bHasValidFunctionName)
386     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, SymbolInfo.FunctionName)
388   Иначе
390     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, "UnknownFunction")
394   Объявляет — const bool bHasValidFilename = FCStringAnsi::Strlen(SymbolInfo.Filename) > 0 && SymbolInfo.LineNumber > 0;
395   Если (bHasValidFilename)
397     Объявляет — ANSICHAR FilenameAndLineNumber[MAX_TEMP_SPRINTF] = { 0 };
398     Вызывает FCStringAnsi::Snprintf(FilenameAndLineNumber, MAX_TEMP_SPRINTF, " [%s:%i]", SymbolInfo.Filename, SymbolInfo.LineNumber)
399     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, FilenameAndLineNumber)
401   Иначе
403     Вызывает FCStringAnsi::StrncatTruncateDest(StackLine, MAX_SPRINTF, " []")
407   Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, StackLine)
410   Возвращает bHasValidFunctionName
412 Возвращает false
```

<a id="sym-1187914"></a>

## InFlightSerialRequest

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 438 · prototype

```
std::atomic<FAsyncThreadBackTrace * > InFlightSerialRequest(nullptr)
```

Комментарий исходника

```
Async stack backtracing capturing works needs to work in two modes:
1. Serial - when we fire a request and wait for it (or time out) before firing next request.
   In case of a time out, serial request uses static SignalThreadStackUserData, so it's possible we can send a second request
   after the one that timed out and first request will be processed at this time, providing a wrong data to the second request.
   To prevent this from happening, we check if there's no serial request in flight before firing one
2. Broadcast - when we fire a bunch of requests one ofter the other and then wait on all of them.
   This mode is not immune to an issue described before, but this is called only in a crash handler, so we are not going to fire a new request afterwards.
```

<a id="sym-1187915"></a>

## FAndroidPlatformStackWalk::HandleBackTraceSignal

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 441 · function

```
void FAndroidPlatformStackWalk::HandleBackTraceSignal(siginfo * Info,void * Context)
```

AST · строки 441–450

```
443 Объявляет — FAsyncThreadBackTrace* BackTrace = (FAsyncThreadBackTrace*)Info->si_value.sival_ptr;
444 Записывает в BackTrace->Depth значение FPlatformStackWalk::CaptureStackBackTrace(BackTrace->BackTrace, BackTrace->StackTraceMaxDepth, Context)
445 Вызывает BackTrace->Flag.store(1, std::memory_order_release)
446 Если (InFlightSerialRequest.load(std::memory_order_relaxed) == BackTrace)
448   Вызывает InFlightSerialRequest.store(nullptr, std::memory_order_release)
```

<a id="sym-1187916"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 455 · function

```
uint32 FAndroidPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

Внешние ветви препроцессора по исходному тексту

```
#if ANDROID_HAS_RTSIGNALS
```

AST с фрагментами · строки 455–504

```
457 Объявляет — static TAtomic<bool> bHasReentered(false);
458 Объявляет — bool bExpected = false;
459 Если (!bHasReentered.CompareExchange(bExpected, true))
461   Возвращает 0
463 Операция — ON_SCOPE_EXIT { bHasReentered = false; }
468 Если (InFlightSerialRequest.load(std::memory_order_acquire) != nullptr)
470   Возвращает 0
473 Записывает в SignalThreadStackUserData.Depth значение 0
474 Записывает в SignalThreadStackUserData.ThreadID значение ThreadId
475 Вызывает SignalThreadStackUserData.Flag.store(0, std::memory_order_release)
477 Объявляет — auto WaitForSignalHandlerToFinishOrCrash = [BackTrace]() { const float PollTime = 0.001f; for (float CurrentTime = 0; CurrentTime <= GThreadCallStackRequestMaxWait; CurrentTime += PollTime) { if (SignalThreadStackUserData.Flag.load(std::memory_order_acquire)) { FMemory::Memcpy(BackTrace, SignalThreadStackUserData.BackTrace, SignalThreadStackUserData.Depth * sizeof(*BackTrace)); return SignalThreadStackUserData.Depth; } FPlatformProcess::SleepNoStats(PollTime); } // Time out return 0; };
496 Вызывает InFlightSerialRequest.store(&SignalThreadStackUserData, std::memory_order_relaxed)
497 Если (CaptureThreadStackBackTraceAsync(&SignalThreadStackUserData))
499   Возвращает WaitForSignalHandlerToFinishOrCrash()
502 Вызывает InFlightSerialRequest.store(nullptr, std::memory_order_relaxed)
503 Возвращает 0
```

<a id="sym-1187917"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTrace::__anon9afc5d660202

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 478 · function

```
FAndroidPlatformStackWalk::CaptureThreadStackBackTrace::__anon9afc5d660202()
```

Лямбда AST · строки 478–494

```
477 Захват лямбды — [BackTrace]
479 Объявляет — const float PollTime = 0.001f;
481 Цикл — for (float CurrentTime = 0; CurrentTime <= GThreadCallStackRequestMaxWait; CurrentTime += PollTime)
483   Если (SignalThreadStackUserData.Flag.load(std::memory_order_acquire))
485     Вызывает FMemory::Memcpy(BackTrace, SignalThreadStackUserData.BackTrace, SignalThreadStackUserData.Depth * sizeof(*BackTrace))
486     Возвращает SignalThreadStackUserData.Depth
489   Вызывает FPlatformProcess::SleepNoStats(PollTime)
493 Возвращает 0
```

<a id="sym-1187918"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTraceAsync

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 506 · function

```
int FAndroidPlatformStackWalk::CaptureThreadStackBackTraceAsync(FAsyncThreadBackTrace * BackTrace)
```

AST · строки 506–527

```
508 Объявляет — sigval UserData;
509 Записывает в UserData.sival_ptr значение BackTrace
511 Объявляет — siginfo_t info;
512 Вызывает memset(&info, 0, sizeof(siginfo_t))
513 Записывает в info.si_signo значение THREAD_CALLSTACK_GENERATOR
514 Записывает в info.si_code значение SI_QUEUE
515 Записывает в info.si_pid значение syscall(SYS_getpid)
516 Записывает в info.si_uid значение syscall(SYS_getuid)
517 Записывает в info.si_value значение UserData
521 Если (syscall(SYS_rt_tgsigqueueinfo, info.si_pid, BackTrace->ThreadID, THREAD_CALLSTACK_GENERATOR, &info) == 0)
523   Возвращает 1
526 Возвращает 0
```

<a id="sym-1187919"></a>

## FAndroidPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/Android/AndroidPlatformStackWalk.cpp, строка 529 · function

```
uint32 FAndroidPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

Внешние ветви препроцессора по исходному тексту

```
#if ANDROID_HAS_RTSIGNALS → #else
```

AST · строки 529–532

```
531 Возвращает 0
```

<a id="sym-1187920"></a>

## UE::Android::FAndroidThermalManagerImpl::FAndroidThermalManagerImpl

Source/Runtime/Core/Private/Android/AndroidPlatformThermal.cpp, строка 54 · function

```
UE::Android::FAndroidThermalManagerImpl::FAndroidThermalManagerImpl()
```

AST · строки 54–57

```
54 Инициализирует — : ActivityClass(FJavaClassObject::GetGameActivity())
56 Записывает в ThermalHeadroomMethod значение ActivityClass.GetClassMethod("AndroidThunkJava_getThermalHeadroom", "(I)F")
```

<a id="sym-1187921"></a>

## UE::Android::FAndroidThermalManagerImpl::Get

Source/Runtime/Core/Private/Android/AndroidPlatformThermal.cpp, строка 60 · function

```
FAndroidThermalManagerImpl & UE::Android::FAndroidThermalManagerImpl::Get()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FAndroidThermalManagerImpl AndroidThermalManager;
63 Возвращает AndroidThermalManager
```

<a id="sym-1187922"></a>

## UE::Android::FAndroidThermalManagerImpl::UpdateAndGetThermalInfo

Source/Runtime/Core/Private/Android/AndroidPlatformThermal.cpp, строка 71 · function

```
const FThermalInfo & UE::Android::FAndroidThermalManagerImpl::UpdateAndGetThermalInfo()
```

Границы Ctags · строки 71–91

```
73 Объявляет — float CurrentTime = (float)FPlatformTime::Seconds();
74 Если (CurrentTime > LastCallTime + CallRateLimitSeconds)
76   Если (ThermalCS.TryLock())
78     Объявляет — float RecentThermalReading = ActivityClass.CallMethod<float>(ThermalHeadroomMethod, PeriodEnumToS[PeriodToRead]);
80     Если (!isnan(RecentThermalReading))
82       Записывает в ThermalInfo.HeadroomForecasts[PeriodToRead] значение RecentThermalReading
85     Записывает в LastCallTime значение CurrentTime
86     Записывает в PeriodToRead значение (FAndroidPlatformThermal::EForecastPeriod)((int)(PeriodToRead+1) % NumPeriods)
87     Вызывает ThermalCS.Unlock()
90 Возвращает ThermalInfo
```

<a id="sym-1187923"></a>

## FAndroidPlatformThermal::GetThermalStress

Source/Runtime/Core/Private/Android/AndroidPlatformThermal.cpp, строка 97 · function

```
float FAndroidPlatformThermal::GetThermalStress(FAndroidPlatformThermal::EForecastPeriod ForecastPeriod)
```

AST · строки 97–106

```
99 Объявляет — int Idx = (int)ForecastPeriod;
100 Если (ensure(Idx >= 0 && Idx < (int)FAndroidPlatformThermal::EForecastPeriod::NUM_FORECASTPERIODS))
102   Объявляет — const UE::Android::FAndroidThermalManagerImpl::FThermalInfo& ThermalInfo = UE::Android::FAndroidThermalManagerImpl::Get().UpdateAndGetThermalInfo();
103   Возвращает ThermalInfo.HeadroomForecasts[ForecastPeriod]
105 Возвращает -1
```

<a id="sym-1187924"></a>

## FAndroidPlatformThermal::GetThermalStress

Source/Runtime/Core/Private/Android/AndroidPlatformThermal.cpp, строка 108 · function

```
float FAndroidPlatformThermal::GetThermalStress(FAndroidPlatformThermal::EForecastPeriod ForecastPeriod)
```

AST · строки 108–108

```
108 Возвращает -1.0
```

<a id="sym-1187925"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidProfiling,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1187926"></a>

## AndroidProfiler::__anonc3dbd65f0102

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 27 · function

```
AndroidProfiler::__anonc3dbd65f0102(const TArray<FString>& Args)
```

Лямбда AST · строки 27–56

```
26 Захват лямбды — []
28 Объявляет — FString CombinedArgs;
29 Перебор — for (const FString& Argument : Args)
31   Обновляет CombinedArgs операцией += с Argument + TEXT(" ")
33 Объявляет — FString ProfileName = FAndroidProfiler::StartCapture(CombinedArgs, [](const FAndroidProfiler::FProfileResults& Results) { if (!Results.FilePath.IsEmpty()) { const FString DestPath = FPaths::ProfilingDir() / FPaths::GetCleanFilename(Results.FilePath); UE_CLOGF(!Results.Error.IsEmpty(), LogAndroidProfiling, Warning, "Profile %ls completed with log: %ls", *Results.ProfileName, *Results.Error); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); // move the file to public path so adb can get to it. bool bFileMoved = PlatformFile.MoveFile(*DestPath, *Results.FilePath); if (!bFileMoved) { // copy the file if the move fails. bFileMoved = PlatformFile.CopyFile(*DestPath, *Results.FilePath); PlatformFile.DeleteFile(*Results.FilePath); } UE_LOGF(LogAndroidProfiling, Log, "Profile %ls complete, retrieve via 'adb pull %ls'", *Results.ProfileName, *DestPath); } else { UE_LOGF(LogAndroidProfiling, Error, "Profile %ls failed: %ls", *Results.ProfileName, *Results.Error); } });
```

<a id="sym-1187927"></a>

## AndroidProfiler::__anonc3dbd65f0102::__anonc3dbd65f0202

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 34 · function

```
AndroidProfiler::__anonc3dbd65f0102::__anonc3dbd65f0202(const FAndroidProfiler::FProfileResults& Results)
```

Лямбда AST · строки 34–55

```
33 Захват лямбды — []
35 Если (!Results.FilePath.IsEmpty())
37   Объявляет — const FString DestPath = FPaths::ProfilingDir() / FPaths::GetCleanFilename(Results.FilePath);
38   Вызывает UE_CLOGF(!Results.Error.IsEmpty(), LogAndroidProfiling, Warning, "Profile %ls completed with log: %ls", *Results.ProfileName, *Results.Error)
39   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
41   Объявляет — bool bFileMoved = PlatformFile.MoveFile(*DestPath, *Results.FilePath);
42   Если (!bFileMoved)
45     Записывает в bFileMoved значение PlatformFile.CopyFile(*DestPath, *Results.FilePath)
46     Вызывает PlatformFile.DeleteFile(*Results.FilePath)
49   Вызывает UE_LOGF(LogAndroidProfiling, Log, "Profile %ls complete, retrieve via 'adb pull %ls'", *Results.ProfileName, *DestPath)
51 Иначе
53   Вызывает UE_LOGF(LogAndroidProfiling, Error, "Profile %ls failed: %ls", *Results.ProfileName, *Results.Error)
```

<a id="sym-1187928"></a>

## AndroidProfiler::InitJNI

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 61 · prototype

```
void AndroidProfiler::InitJNI()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187930)

<a id="sym-1187929"></a>

## AndroidProfiler::IsJNIAvailable

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 63 · function

```
bool AndroidProfiler::IsJNIAvailable()
```

AST · строки 63–67

```
65 Вызывает InitJNI()
66 Возвращает ProfilerAccessorClassId && IssueProfilerCommandMethod && StopProfilerCommandMethod
```

<a id="sym-1187930"></a>

## AndroidProfiler::InitJNI

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 69 · function

```
void AndroidProfiler::InitJNI()
```

AST · строки 69–88

```
71 Объявляет — static bool bInitJNI = false;
72 Если (bInitJNI)
74   Завершает вызов без значения
76 Записывает в bInitJNI значение true
78 Если (JNIEnv* Env = AndroidJavaEnv::GetJavaEnv())
80   Записывает в ProfilerAccessorClassId значение UE::Jni::Class<UE::Jni::AndroidProfiling::FProfilerAccessor>
81   Если (ProfilerAccessorClassId)
83     Записывает в IssueProfilerCommandMethod значение Env->GetStaticMethodID(ProfilerAccessorClassId, "AndroidThunkJava_IssueProfilerCommand", "(Ljava/lang/String;)[Ljava/lang/String;")
84     Записывает в StopProfilerCommandMethod значение Env->GetStaticMethodID(ProfilerAccessorClassId, "AndroidThunkJava_StopProfilerCommand", "(Ljava/lang/String;)Z")
87 Вызывает UE_CLOGF(!IsJNIAvailable(), LogAndroidProfiling, Error, "JNI Could not find ProfilerAccessor class or methods. ProfilerAccessor is not supported when Compile SDK < 35.")
```

<a id="sym-1187931"></a>

## AndroidProfiler::CallProfiler

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 90 · function

```
FString AndroidProfiler::CallProfiler(FString & ProfileNameOUT,const FString & CombinedArgs)
```

AST · строки 90–121

```
92 Если (IsJNIAvailable())
94   Объявляет — JNIEnv* Env = AndroidJavaEnv::GetJavaEnv();
96   Объявляет — auto CombinedArgsJava = FJavaHelper::ToJavaString(Env, CombinedArgs);
97   Объявляет — TArray<FString> ProfilerResults = FJavaHelper::ObjectArrayToFStringTArray(Env, (jobjectArray)Env->CallStaticObjectMethod(ProfilerAccessorClassId, IssueProfilerCommandMethod, *CombinedArgsJava) );
101   Объявляет — const bool bException = AndroidJavaEnv::CheckJavaException();
102   Вызывает UE_CLOGF(bException, LogAndroidProfiling, Error, "Profiler failed due to java exception.")
104   Если (ProfilerResults.Num() == 2)
106     Записывает в ProfileNameOUT значение ProfilerResults[0]
107     Объявляет — const FString& ProfilerMessage = ProfilerResults[1];
108     Вызывает UE_LOGF(LogAndroidProfiling, Log, "Profiler : %ls ", ProfilerMessage.IsEmpty() ? TEXT("profile issued.") : *ProfilerMessage)
109     Возвращает ProfilerMessage
111   Иначе
113     Вызывает UE_LOGF(LogAndroidProfiling, Error, "Profiler failed.")
116 Иначе
118   Вызывает UE_LOGF(LogAndroidProfiling, Error, "Profile failed, java profiler not found.")
120 Возвращает FString()
```

<a id="sym-1187932"></a>

## AndroidProfiler::CancelProfile

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 123 · function

```
bool AndroidProfiler::CancelProfile(const FString & ProfileName)
```

AST · строки 123–133

```
125 Если ( IsJNIAvailable() )
127   Объявляет — JNIEnv* Env = AndroidJavaEnv::GetJavaEnv();
128   Объявляет — auto ProfileNameJava = FJavaHelper::ToJavaString(Env, ProfileName);
129   Возвращает (bool)Env->CallStaticBooleanMethod(ProfilerAccessorClassId, StopProfilerCommandMethod, *ProfileNameJava)
131 Вызывает UE_LOGF(LogAndroidProfiling, Error, "Profile cancel failed, java profiler not found.")
132 Возвращает false
```

<a id="sym-1187933"></a>

## FAndroidProfilerInternal::OnJavaProfileFinish

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 139 · function

```
void FAndroidProfilerInternal::OnJavaProfileFinish(const FAndroidProfiler::FProfileResults & Results)
```

Передаёт управление FAndroidProfiler::OnProfileFinish с аргументами Results. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает FAndroidProfiler::OnProfileFinish(Results)
```

<a id="sym-1187934"></a>

## UE::Jni::AndroidProfiling::FProfilerAccessor::nativeOnProfileFinish

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 146 · function

```
void JNICALL UE::Jni::AndroidProfiling::FProfilerAccessor::nativeOnProfileFinish(JNIEnv * jenv,jclass clazz,jstring ProfileNameJava,jstring ProfileErrorJava,jstring ProfileFilepathJava)
```

Границы Ctags · строки 146–154

```
148 Объявляет — FAndroidProfiler::FProfileResults Results;
149 Записывает в Results.ProfileName значение FJavaHelper::FStringFromParam(jenv, ProfileNameJava)
150 Записывает в Results.Error значение FJavaHelper::FStringFromParam(jenv, ProfileErrorJava)
151 Записывает в Results.FilePath значение FJavaHelper::FStringFromParam(jenv, ProfileFilepathJava)
152 Вызывает UE_LOGF(LogAndroidProfiling, Log, "nativeOnProfileFinish (%ls, %ls, %ls)",*Results.ProfileName, *Results.Error, *Results.FilePath)
153 Вызывает FAndroidProfilerInternal::OnJavaProfileFinish(Results)
```

<a id="sym-1187935"></a>

## FAndroidProfiler::OnProfileFinish

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 157 · function

```
void FAndroidProfiler::OnProfileFinish(const FAndroidProfiler::FProfileResults & Results)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 157–162

```
159 Объявляет — FScopeLock Lock(&ProfilerCS);
160 Объявляет — FAndroidProfiler::FActiveSessions FoundSession = ActiveSessions.FindAndRemoveChecked(Results.ProfileName);
161 Вызывает FoundSession.OnFinish(Results)
```

<a id="sym-1187936"></a>

## FAndroidProfiler::StartCapture

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 164 · function

```
FString FAndroidProfiler::StartCapture(const FString & Args,TUniqueFunction<void (const FAndroidProfiler::FProfileResults & Results)> OnFinish)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 164–183

```
166 Объявляет — FScopeLock Lock(&ProfilerCS);
168 Объявляет — FString ProfileName;
169 Объявляет — FString Message = AndroidProfiler::CallProfiler(ProfileName, Args);
171 Если (!ProfileName.IsEmpty())
173   Вызывает check(!ActiveSessions.Contains(ProfileName))
174   Вызывает ActiveSessions.Add(ProfileName, FAndroidProfiler::FActiveSessions({ MoveTemp(OnFinish) }))
176 Иначе
178   Объявляет — FAndroidProfiler::FProfileResults ProfileNameInProgressError;
179   Записывает в ProfileNameInProgressError.Error значение FString::Printf(TEXT("Unable to launch profile. %s"), *Message)
180   Вызывает OnFinish(ProfileNameInProgressError)
182 Возвращает ProfileName
```

<a id="sym-1187937"></a>

## FAndroidProfiler::StopCapture

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 185 · function

```
void FAndroidProfiler::StopCapture(const FString & ProfileName)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI
```

AST · строки 185–196

```
187 Объявляет — FScopeLock Lock(&ProfilerCS);
188 Если (ActiveSessions.Contains(ProfileName))
190   Вызывает AndroidProfiler::CancelProfile(ProfileName)
192 Иначе
194   Вызывает UE_LOGF(LogAndroidProfiling, Error, "StopCapture ignored, profile %ls is not active.", *ProfileName)
```

<a id="sym-1187938"></a>

## FAndroidProfiler::StartCapture

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 199 · function

```
FString FAndroidProfiler::StartCapture(const FString & Args,TUniqueFunction<void (const FAndroidProfiler::FProfileResults & Results)> OnFinish)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FString()
```

<a id="sym-1187939"></a>

## FAndroidProfiler::StopCapture

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 200 · function

```
void FAndroidProfiler::StopCapture(const FString & ProfileName)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1187940"></a>

## FAndroidProfiler::OnProfileFinish

Source/Runtime/Core/Private/Android/AndroidProfiler.cpp, строка 201 · function

```
void FAndroidProfiler::OnProfileFinish(const FAndroidProfiler::FProfileResults & Results)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_JNI → #else
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1187941"></a>

## MemoryTrace_IsActive

Source/Runtime/Core/Private/Android/AndroidScudoMemoryTrace.cpp, строка 17 · prototype

```
bool MemoryTrace_IsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187942"></a>

## ScudoMemoryTraceHookFn

Source/Runtime/Core/Private/Android/AndroidScudoMemoryTrace.cpp, строка 19 · function

```
void ScudoMemoryTraceHookFn(EScudoEventType EventType,uint64_t Ptr,uint64_t Size,uint32_t Alignment,const void * Frames,uint32_t FrameCount)
```

AST · строки 19–48

```
24 Объявляет — const uint32 ExternalCallstackId = Frames ? CallstackTrace_GetExternalCallstackId((uint64*)Frames, FrameCount) : 0;
26 Выбор ветви — switch (EventType)
28   Ветка EScudoEventType::Alloc
30     Вызывает MemoryTrace_Alloc(Ptr, Size, Alignment, EMemoryTraceRootHeap::SystemMemory, ExternalCallstackId)
31     Выходит из ближайшего цикла или switch — break;
33   Ветка EScudoEventType::Free
35     Вызывает MemoryTrace_Free(Ptr, EMemoryTraceRootHeap::SystemMemory, ExternalCallstackId)
36     Выходит из ближайшего цикла или switch — break;
38   Ветка EScudoEventType::Time
41     Выходит из ближайшего цикла или switch — break;
43   Ветка default
45     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1187943"></a>

## AndroidScudoMemoryTrace::Init

Source/Runtime/Core/Private/Android/AndroidScudoMemoryTrace.cpp, строка 50 · function

```
void AndroidScudoMemoryTrace::Init()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_MEMORY_TRACE_ANDROID_ENABLE_SCUDO_TRACING_SUPPORT
```

AST · строки 50–64

```
52 Если (!MemoryTrace_IsActive())
54   Завершает вызов без значения
58 Объявляет — decltype(&ScudoMemoryTrace_SetHook) SetHookFn = (decltype(&ScudoMemoryTrace_SetHook))dlsym(RTLD_DEFAULT, "ScudoMemoryTrace_SetHook");
60 Если (SetHookFn != nullptr)
62   Вызывает SetHookFn(ScudoMemoryTraceHookFn)
```

<a id="sym-1187944"></a>

## AndroidScudoMemoryTrace::Init

Source/Runtime/Core/Private/Android/AndroidScudoMemoryTrace.cpp, строка 68 · function

```
void AndroidScudoMemoryTrace::Init()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_MEMORY_TRACE_ANDROID_ENABLE_SCUDO_TRACING_SUPPORT → #else
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1187945"></a>

## AndroidScudoMemoryTrace::Init

Source/Runtime/Core/Private/Android/AndroidScudoMemoryTrace.h, строка 7 · prototype

```
void AndroidScudoMemoryTrace::Init()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1188.md#sym-1187943) · [вариант 2](symbols-1188.md#sym-1187944)

Употребления имени в той же области · [строка 617](symbols-1188.md#sym-1187695)

<a id="sym-1187946"></a>

## FSignalHandler::Init

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 39 · function

```
void FSignalHandler::Init(int ForwardingSignal)
```

AST · строки 39–69

```
41 Вызывает check(ForwardingSignalType == -1)
42 Вызывает check(SignalThreadStatus == (int32)ESignalThreadStatus::NotInitialized)
44 Записывает в ForwardingSignalType значение ForwardingSignal
45 Объявляет — pthread_t SignalHandlerThread;
47 Объявляет — pthread_attr_t otherAttr;
48 Вызывает pthread_attr_init(&otherAttr)
49 Вызывает pthread_attr_setdetachstate(&otherAttr, PTHREAD_CREATE_DETACHED)
50 Объявляет — const size_t StackSize = 256 * 1024;
51 Объявляет — bool bStackSizeSuccess = (pthread_attr_setstacksize(&otherAttr, StackSize) == 0);
52 Вызывает UE_CLOGF(!bStackSizeSuccess, LogAndroid, Error, "Failed to set signal thread stack size.")
54 Объявляет — bool bThreadCreated = pthread_create(&SignalHandlerThread, &otherAttr, ThreadFunc, nullptr) == 0;
55 Вызывает UE_CLOGF(!bThreadCreated, LogAndroid, Fatal, "Failed to create signal handler")
57 Цикл с условием — while (FPlatformAtomics::AtomicRead(&SignalThreadStatus) != (int32)ESignalThreadStatus::Ready)
59   Вызывает FPlatformProcess::SleepNoStats(0)
62 Объявляет — struct sigaction ActionForForwardSignal;
64 Вызывает FMemory::Memzero(ActionForForwardSignal)
65 Вызывает sigfillset(&ActionForForwardSignal.sa_mask)
66 Записывает в ActionForForwardSignal.sa_flags значение SA_SIGINFO | SA_RESTART
67 Записывает в ActionForForwardSignal.sa_sigaction значение &OnForwardedTargetSignal
68 Вызывает sigaction(ForwardingSignalType, &ActionForForwardSignal, &PreviousActionForForwardSignal)
```

<a id="sym-1187947"></a>

## FSignalHandler::Release

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 71 · function

```
void FSignalHandler::Release()
```

AST · строки 71–87

```
73 Если (ForwardingSignalType != -1)
75   Вызывает SendExitSignal()
76   Цикл с условием — while (FPlatformAtomics::AtomicRead(&SignalThreadStatus) != (int32)ESignalThreadStatus::Exited)
78     Вызывает FPlatformProcess::SleepNoStats(0)
81   Вызывает sigaction(ForwardingSignalType, &PreviousActionForForwardSignal, nullptr)
83   Записывает в SignalThreadStatus значение (int32)ESignalThreadStatus::NotInitialized
84   Записывает в ForwardingThreadID значение 0xffffffff
85   Записывает в ForwardingSignalType значение -1
```

<a id="sym-1187948"></a>

## FSignalHandler::ForwardSignal

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 89 · function

```
void FSignalHandler::ForwardSignal(int InSignal,siginfo * InInfo,void * InContext)
```

AST · строки 89–111

```
91 Цикл с условием — while (FPlatformAtomics::InterlockedCompareExchange(&SignalThreadStatus, (int32)ESignalThreadStatus::Starting, (int32)ESignalThreadStatus::Ready) != (int32)ESignalThreadStatus::Ready)
93   Вызывает FPlatformProcess::SleepNoStats(0.0f)
95 Записывает в SignalParams.Signal значение InSignal
96 Записывает в SignalParams.ThreadID значение FPlatformTLS::GetCurrentThreadId()
97 Записывает в SignalParams.Info значение InInfo
98 Записывает в SignalParams.Context значение InContext
100 Вызывает FPlatformMisc::MemoryBarrier()
102 Если (SendSignal((int)ESignalType::Signal))
104   Вызывает WaitForSignalHandlerToFinishOrExit()
106 Иначе
109   Вызывает FPlatformAtomics::AtomicStore(&SignalThreadStatus, (int32)ESignalThreadStatus::Ready)
```

<a id="sym-1187949"></a>

## FSignalHandler::ThreadFunc

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 114 · function

```
void * FSignalHandler::ThreadFunc(void * param)
```

AST · строки 114–120

```
116 Записывает в ForwardingThreadID значение FPlatformTLS::GetCurrentThreadId()
117 Вызывает FPlatformAtomics::AtomicStore(&SignalThreadStatus, (int32)ESignalThreadStatus::Ready)
118 Вызывает FPlatformProcess::SleepInfinite()
119 Возвращает nullptr
```

<a id="sym-1187950"></a>

## FSignalHandler::SendSignal

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 122 · function

```
bool FSignalHandler::SendSignal(int SignalType)
```

AST · строки 122–135

```
124 Объявляет — siginfo_t info;
125 Вызывает memset(&info, 0, sizeof(siginfo_t))
126 Записывает в info.si_signo значение ForwardingSignalType
127 Записывает в info.si_code значение SI_QUEUE
128 Записывает в info.si_pid значение syscall(SYS_getpid)
129 Записывает в info.si_uid значение syscall(SYS_getuid)
130 Записывает в info.si_value.sival_int значение SignalType
134 Возвращает syscall(SYS_rt_tgsigqueueinfo, info.si_pid, ForwardingThreadID, ForwardingSignalType, &info) == 0
```

<a id="sym-1187951"></a>

## FSignalHandler::SendExitSignal

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 137 · function

```
bool FSignalHandler::SendExitSignal()
```

AST · строки 137–141

```
140 Возвращает SendSignal((int)ESignalType::Exit)
```

<a id="sym-1187952"></a>

## FSignalHandler::WaitForSignalHandlerToFinishOrExit

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 143 · function

```
void FSignalHandler::WaitForSignalHandlerToFinishOrExit()
```

AST · строки 143–158

```
145 Объявляет — const float PollInterval = 0.01f;
146 Объявляет — float CurrentWaitTime = 0.0f;
148 Цикл с условием — while (FPlatformAtomics::InterlockedCompareExchange(&SignalThreadStatus, (int32)ESignalThreadStatus::Ready, (int32)ESignalThreadStatus::Complete) != (int32)ESignalThreadStatus::Complete)
151   Если (CurrentWaitTime > GAndroidSignalTimeOut)
153     Вызывает exit(0)
155   Вызывает FPlatformProcess::SleepNoStats(PollInterval)
156   Обновляет CurrentWaitTime операцией += с PollInterval
```

<a id="sym-1187953"></a>

## FSignalHandler::OnForwardedTargetSignal

Source/Runtime/Core/Private/Android/AndroidSignals.h, строка 160 · function

```
void FSignalHandler::OnForwardedTargetSignal(int Signal,siginfo * Info,void * Context)
```

AST · строки 160–172

```
162 Вызывает FPlatformAtomics::AtomicStore(&SignalThreadStatus, (int32)ESignalThreadStatus::Busy)
164 Если (Info->si_value.sival_int == (int)ESignalType::Exit)
166   Вызывает FPlatformAtomics::AtomicStore(&SignalThreadStatus, (int32)ESignalThreadStatus::Exited)
167   Вызывает pthread_exit(0)
168   Завершает вызов без значения
170 Вызывает Derived::HandleTargetSignal(SignalParams.Signal, SignalParams.Info, SignalParams.Context, SignalParams.ThreadID)
171 Вызывает FPlatformAtomics::AtomicStore(&SignalThreadStatus, (int32)ESignalThreadStatus::Complete)
```

<a id="sym-1187954"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidStats,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1187955"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 30 · prototype

```
CSV_DEFINE_CATEGORY(AndroidCPU,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1187956"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 31 · prototype

```
CSV_DEFINE_CATEGORY(AndroidMemory,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1187957"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 39 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqMHzGroup0)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187958"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 40 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqPercentageGroup0)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187959"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 47 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqMHzGroup1)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187960"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 48 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqPercentageGroup1)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187961"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 55 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqMHzGroup2)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187962"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 56 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqPercentageGroup2)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187963"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 63 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqMHzGroup3)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187964"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 64 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUFreqPercentageGroup3)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187965"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 73 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,CPUTemp)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187966"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 76 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,ThermalStatus)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187967"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 79 · prototype

```
CSV_DEFINE_STAT(AndroidCPU,ThermalStress)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187968"></a>

## InitGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 105 · prototype

```
void InitGPUStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187969"></a>

## UpdateGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 106 · prototype

```
void UpdateGPUStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187970"></a>

## LogGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 107 · prototype

```
void LogGPUStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1187971"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 129 · prototype

```
CSV_DEFINE_STAT(AndroidMemory,TrimMemoryBackgroundLevel)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187972"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 130 · prototype

```
CSV_DEFINE_STAT(AndroidMemory,TrimMemoryForegroundLevel)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187973"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 132 · prototype

```
CSV_DEFINE_STAT(AndroidMemory,Mem_RSS)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187974"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 133 · prototype

```
CSV_DEFINE_STAT(AndroidMemory,Mem_Swap)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187975"></a>

## CSV_DEFINE_STAT

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 134 · prototype

```
CSV_DEFINE_STAT(AndroidMemory,Mem_TotalUsed)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1187976"></a>

## UE::Android::FCPUStatValues::PushStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 209 · function

```
void UE::Android::FCPUStatValues::PushStats() const
```

AST · строки 209–247

```
211 Ветка препроцессора — #if CSV_PROFILER
212   Вызывает CSV_CUSTOM_STAT_DEFINED(CPUTemp, CPUTemp, ECsvCustomStatOp::Set)
213   Вызывает CSV_CUSTOM_STAT_DEFINED(ThermalStatus, GThermalStatus, ECsvCustomStatOp::Set)
214   Вызывает CSV_CUSTOM_STAT_DEFINED(ThermalStress, Thermals5S, ECsvCustomStatOp::Set)
215   Вызывает CSV_CUSTOM_STAT_DEFINED(TrimMemoryForegroundLevel, GTrimMemoryForegroundLevel, ECsvCustomStatOp::Set)
216   Вызывает CSV_CUSTOM_STAT_DEFINED(TrimMemoryBackgroundLevel, GTrimMemoryBackgroundLevel, ECsvCustomStatOp::Set)
217   Вызывает CSV_CUSTOM_STAT_DEFINED(Mem_Swap, (int)(MemStats.VMSwap / (1024 * 1024)), ECsvCustomStatOp::Set)
218   Вызывает CSV_CUSTOM_STAT_DEFINED(Mem_RSS, (int)(MemStats.VMRss / (1024 * 1024)), ECsvCustomStatOp::Set)
219   Вызывает CSV_CUSTOM_STAT_DEFINED(Mem_TotalUsed, (int)(MemStats.UsedPhysical / (1024 * 1024)), ECsvCustomStatOp::Set)
220   Цикл — for (int32 FrequencyGroupIndex = 0; FrequencyGroupIndex < NumFrequencyGroups; FrequencyGroupIndex++)
222     Объявляет — const FFrequencyGroupStats& Stats = FrequencyGroupStats[FrequencyGroupIndex];
223     Вызывает CSV_CUSTOM_STAT_DEFINED_BY_PTR(GCPUFreqStats[FrequencyGroupIndex], Stats.CurrentFrequency, ECsvCustomStatOp::Set)
224     Объявляет — const float CurrentFrequencyPercentage = ((float)Stats.CurrentFrequency / (float)Stats.MaxFrequency) * 100.0f;
225     Вызывает CSV_CUSTOM_STAT_DEFINED_BY_PTR(GCPUFreqPercentageStats[FrequencyGroupIndex], CurrentFrequencyPercentage, ECsvCustomStatOp::Set)
228 Ветка препроцессора — #if STATS
229   Объявляет — static const FName CPUStatName = GET_STATFNAME(STAT_CPUTemp);
230   Объявляет — static const FName ThermalStatusStatName = GET_STATFNAME(STAT_ThermalStatus);
231   Вызывает SET_FLOAT_STAT_FName(CPUStatName, CPUTemp)
232   Вызывает SET_DWORD_STAT_FName(ThermalStatusStatName, GThermalStatus)
234   Цикл — for (int32 FrequencyGroupIndex = 0; FrequencyGroupIndex < NumFrequencyGroups; FrequencyGroupIndex++)
236     Объявляет — const FFrequencyGroupStats& Stats = FrequencyGroupStats[FrequencyGroupIndex];
237     Объявляет — const float CurrentFrequencyPercentage = ((float)Stats.CurrentFrequency / (float)Stats.MaxFrequency) * 100.0f;
239     Вызывает SET_DWORD_STAT_FName(AndroidFrequencyGroupMaxFreqStats[FrequencyGroupIndex], Stats.MaxFrequency)
240     Вызывает SET_DWORD_STAT_FName(AndroidFrequencyGroupNumCoresStats[FrequencyGroupIndex], Stats.CoreCount)
242     Вызывает SET_DWORD_STAT_FName(AndroidFrequencyGroupCurrentFreqStats[FrequencyGroupIndex], Stats.CurrentFrequency)
243     Вызывает SET_FLOAT_STAT_FName(AndroidFrequencyGroupCurrentFreqPercentageStats[FrequencyGroupIndex], CurrentFrequencyPercentage)
244     Вызывает SET_FLOAT_STAT_FName(AndroidFrequencyGroupMaxCoresUtilizationStats[FrequencyGroupIndex], Stats.MaxSingleCoreUtilization)
```

<a id="sym-1187977"></a>

## UE::Android::FCPUStatValues::Get

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 249 · function

```
FCPUStatValues & UE::Android::FCPUStatValues::Get()
```

Границы Ctags · строки 249–253

```
251 Объявляет — static FCPUStatValues CSVStatValues;
252 Возвращает CSVStatValues
```

<a id="sym-1187978"></a>

## FAndroidStats::OnThermalStatusChanged

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 259 · function

```
void FAndroidStats::OnThermalStatusChanged(int Status)
```

Выполняет присваивание GThermalStatus из Status. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в GThermalStatus значение Status
```

<a id="sym-1187979"></a>

## FAndroidStats::OnTrimMemory

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 264 · function

```
void FAndroidStats::OnTrimMemory(int TrimLevel)
```

AST · строки 264–310

```
267 Операция — enum ETrimLevel { TRIM_MEMORY_BACKGROUND = 40, TRIM_MEMORY_COMPLETE = 80, TRIM_MEMORY_MODERATE = 60, TRIM_MEMORY_RUNNING_CRITICAL = 15, TRIM_MEMORY_RUNNING_LOW = 10, TRIM_MEMORY_RUNNING_MODERATE = 5, TRIM_MEMORY_UI_HIDDEN = 20, }
278 Записывает в GTrimMemoryBackgroundLevel значение 0
279 Записывает в GTrimMemoryForegroundLevel значение 0
281 Выбор ветви — switch (TrimLevel)
283   Ветка TRIM_MEMORY_UI_HIDDEN
284     Записывает в GTrimMemoryBackgroundLevel значение 1
285     Выходит из ближайшего цикла или switch — break;
286   Ветка TRIM_MEMORY_BACKGROUND
287     Записывает в GTrimMemoryBackgroundLevel значение 2
288     Выходит из ближайшего цикла или switch — break;
289   Ветка TRIM_MEMORY_MODERATE
290     Записывает в GTrimMemoryBackgroundLevel значение 3
291     Выходит из ближайшего цикла или switch — break;
292   Ветка TRIM_MEMORY_COMPLETE
293     Записывает в GTrimMemoryBackgroundLevel значение 4
294     Выходит из ближайшего цикла или switch — break;
296   Ветка TRIM_MEMORY_RUNNING_LOW
297     Записывает в GTrimMemoryForegroundLevel значение 1
298     Выходит из ближайшего цикла или switch — break;
299   Ветка TRIM_MEMORY_RUNNING_MODERATE
300     Записывает в GTrimMemoryForegroundLevel значение 2
301     Выходит из ближайшего цикла или switch — break;
302   Ветка TRIM_MEMORY_RUNNING_CRITICAL
303     Записывает в GTrimMemoryForegroundLevel значение 3
304     Выходит из ближайшего цикла или switch — break;
305   Ветка default
306     Записывает в GTrimMemoryForegroundLevel значение -1
307     Записывает в GTrimMemoryBackgroundLevel значение -1
308     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1187980"></a>

## FAndroidStats::Init

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 314 · function

```
void FAndroidStats::Init()
```

Передаёт управление InitGPUStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает InitGPUStats()
```

<a id="sym-1187981"></a>

## FAndroidStats::LogGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 319 · function

```
void FAndroidStats::LogGPUStats()
```

AST · строки 319–322

```
321 Вызывает ::LogGPUStats()
```

<a id="sym-1187982"></a>

## FAndroidStats::GetThermalStatus

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 327 · function

```
EDeviceThermalState FAndroidStats::GetThermalStatus()
```

AST · строки 327–330

```
329 Возвращает static_cast<EDeviceThermalState>(GThermalStatus)
```

<a id="sym-1187983"></a>

## FAndroidStats::UpdateAndroidStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 333 · function

```
void FAndroidStats::UpdateAndroidStats()
```

AST · строки 333–482

```
335 Ветка препроцессора — #if CSV_PROFILER || STATS
336   Вызывает UpdateGPUStats()
337   Вызывает SCOPED_NAMED_EVENT(UpdateAndroidStats, FColor::Green)
339   Если (GAndroidCPUStatsUpdateRate <= 0.0f)
341     Завершает вызов без значения
344   Объявляет — static UE::FMutex CSVStatsLock;
351   Объявляет — UE::TUniqueLock Lock(CSVStatsLock);
352   Вызывает UE::Android::FCPUStatValues::Get().PushStats()
353   Вызывает UE::ThermalStats::GetAndPushStats()
356   Объявляет — static uint64 LastCollectionTime = FPlatformTime::Cycles64();
357   Объявляет — const uint64 CurrentTime = FPlatformTime::Cycles64();
358   Объявляет — const bool bUpdateStats = ((FPlatformTime::ToSeconds64(CurrentTime - LastCollectionTime) >= GAndroidCPUStatsUpdateRate));
360   Объявляет — bool bExpected = false;
361   Если (!bUpdateStats || !GIsStatTaskActive.compare_exchange_weak(bExpected, true))
363     Завершает вызов без значения
365   Записывает в LastCollectionTime значение CurrentTime
368   Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, []() { SCOPED_NAMED_EVENT(UpdateAndroidStats, FColor::Green); constexpr int32 MaxCoresStatsSupport = 16; int32 NumCores = FMath::Min(FAndroidMisc::NumberOfCores(), MaxCoresStatsSupport); ensure(FAndroidMisc::NumberOfCores() <= MaxCoresStatsSupport); struct FFrequencyGroup { uint32 MinFrequency; uint32 MaxFrequency; uint32 CoreCount; }; static uint32 UnInitializedCores = NumCores; static TArray<FFrequencyGroup> FrequencyGroups; static uint32 CoreFrequencyGroupIndex[MaxCoresStatsSupport] = { 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, }; if (UnInitializedCores != 0) { for (int32 CoreIndex = 0; CoreIndex < NumCores; CoreIndex++) { if (CoreFrequencyGroupIndex[CoreIndex] == 0xFFFFFFFF) { uint32 MinFreq = FAndroidMisc::GetCoreFrequency(CoreIndex, FAndroidMisc::ECoreFrequencyProperty::MinFrequency) / 1000; uint32 MaxFreq = FAndroidMisc::GetCoreFrequency(CoreIndex, FAndroidMisc::ECoreFrequencyProperty::MaxFrequency) / 1000; if (MaxFreq > 0) { UnInitializedCores--; int32 FoundIndex = FrequencyGroups.IndexOfByPredicate([&MinFreq, &MaxFreq](const FFrequencyGroup& s) { return s.MinFrequency == MinFreq && s.MaxFrequency == MaxFreq; }); if (FoundIndex == INDEX_NONE) { FFrequencyGroup NewGroup = { MinFreq,MaxFreq, 1 }; CoreFrequencyGroupIndex[CoreIndex] = FrequencyGroups.Add(NewGroup); } else { CoreFrequencyGroupIndex[CoreIndex] = FoundIndex; FrequencyGroups[FoundIndex].CoreCount++; } } } } } auto GetFrequencyGroupCurrentFrequency = [&](int32 FrequencyGroupIdx) { for (int32 CoreIdx = 0; CoreIdx < NumCores; CoreIdx++) { if (CoreFrequencyGroupIndex[CoreIdx] == FrequencyGroupIdx) { return FAndroidMisc::GetCoreFrequency(CoreIdx, FAndroidMisc::ECoreFrequencyProperty::CurrentFrequency) / 1000; } } return 0u; }; check(FrequencyGroups.Num() <= UE::Android::MaxFrequencyGroupStats); #if CSV_PROFILER || STATS { UE::TUniqueLock Lock(CSVStatsLock); UE::Android::FCPUStatValues& CSVStatValues = UE::Android::FCPUStatValues::Get(); CSVStatValues.CPUTemp = FAndroidMisc::GetCPUTemperature(); #if CSV_PROFILER CSVStatValues.Thermals5S = FAndroidPlatformThermal::GetThermalStress(FAndroidPlatformThermal::EForecastPeriod::FIVE_SEC); CSVStatValues.ThermalStatus = GThermalStatus; CSVStatValues.TrimMemoryBackgroundLevel = GTrimMemoryBackgroundLevel; CSVStatValues.TrimMemoryForegroundLevel = GTrimMemoryForegroundLevel; CSVStatValues.MemStats = FAndroidPlatformMemory::GetStats(); #endif //#if CSV_PROFILER } #endif //#if CSV_PROFILER || STATS float MaxSingleCoreUtilization[UE::Android::MaxFrequencyGroupStats] = { 0.0f }; { FAndroidMisc::FCPUState& AndroidCPUState = FAndroidMisc::GetCPUState(); for (int32 CoreIndex = 0; CoreIndex < NumCores; CoreIndex++) { uint32 FrequencyGroupIndex = CoreFrequencyGroupIndex[CoreIndex]; if (FrequencyGroupIndex != 0xFFFFFFFF) { float& MaxCoreUtilization = MaxSingleCoreUtilization[FrequencyGroupIndex]; MaxCoreUtilization = FMath::Max((float)AndroidCPUState.Utilization[CoreIndex], MaxCoreUtilization); } } } { UE::TUniqueLock Lock(CSVStatsLock); UE::Android::FCPUStatValues& CSVStatValues = UE::Android::FCPUStatValues::Get(); CSVStatValues.NumFrequencyGroups = FrequencyGroups.Num(); for (int32 FrequencyGroupIndex = 0; FrequencyGroupIndex < FrequencyGroups.Num(); FrequencyGroupIndex++) { UE::Android::FCPUStatValues::FFrequencyGroupStats& FrequencyGroupStats = CSVStatValues.FrequencyGroupStats[FrequencyGroupIndex]; const FFrequencyGroup& FrequencyGroup = FrequencyGroups[FrequencyGroupIndex]; FrequencyGroupStats.CoreCount = FrequencyGroup.CoreCount; FrequencyGroupStats.MaxFrequency = FrequencyGroup.MaxFrequency; FrequencyGroupStats.CurrentFrequency = GetFrequencyGroupCurrentFrequency(FrequencyGroupIndex); FrequencyGroupStats.MaxSingleCoreUtilization = MaxSingleCoreUtilization[FrequencyGroupIndex]; } } UpdateGPUStats(); GIsStatTaskActive = false; }, UE::Tasks::ETaskPriority::BackgroundLow)
```

<a id="sym-1187984"></a>

## FAndroidStats::UpdateAndroidStats::__anon593eafeb0102

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 369 · function

```
FAndroidStats::UpdateAndroidStats::__anon593eafeb0102()
```

Лямбда AST · строки 369–479

```
368 Захват лямбды — []
370 Вызывает SCOPED_NAMED_EVENT(UpdateAndroidStats, FColor::Green)
372 Объявляет — constexpr int32 MaxCoresStatsSupport = 16;
373 Объявляет — int32 NumCores = FMath::Min(FAndroidMisc::NumberOfCores(), MaxCoresStatsSupport);
374 Вызывает ensure(FAndroidMisc::NumberOfCores() <= MaxCoresStatsSupport)
375 Операция — struct FFrequencyGroup { uint32 MinFrequency; uint32 MaxFrequency; uint32 CoreCount; }
382 Объявляет — static uint32 UnInitializedCores = NumCores;
383 Объявляет — static TArray<FFrequencyGroup> FrequencyGroups;
384 Объявляет — static uint32 CoreFrequencyGroupIndex[MaxCoresStatsSupport] = { 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,0xFFFFFFFF,0xFFFFFFFF, };
391 Если (UnInitializedCores != 0)
393   Цикл — for (int32 CoreIndex = 0; CoreIndex < NumCores; CoreIndex++)
395     Если (CoreFrequencyGroupIndex[CoreIndex] == 0xFFFFFFFF)
397       Объявляет — uint32 MinFreq = FAndroidMisc::GetCoreFrequency(CoreIndex, FAndroidMisc::ECoreFrequencyProperty::MinFrequency) / 1000;
398       Объявляет — uint32 MaxFreq = FAndroidMisc::GetCoreFrequency(CoreIndex, FAndroidMisc::ECoreFrequencyProperty::MaxFrequency) / 1000;
399       Если (MaxFreq > 0)
401         Операция — UnInitializedCores--
402         Объявляет — int32 FoundIndex = FrequencyGroups.IndexOfByPredicate([&MinFreq, &MaxFreq](const FFrequencyGroup& s) { return s.MinFrequency == MinFreq && s.MaxFrequency == MaxFreq; });
403         Если (FoundIndex == INDEX_NONE)
405           Объявляет — FFrequencyGroup NewGroup = { MinFreq,MaxFreq, 1 };
406           Записывает в CoreFrequencyGroupIndex[CoreIndex] значение FrequencyGroups.Add(NewGroup)
408         Иначе
410           Записывает в CoreFrequencyGroupIndex[CoreIndex] значение FoundIndex
411           Операция — FrequencyGroups[FoundIndex].CoreCount++
418 Объявляет — auto GetFrequencyGroupCurrentFrequency = [&](int32 FrequencyGroupIdx) { for (int32 CoreIdx = 0; CoreIdx < NumCores; CoreIdx++) { if (CoreFrequencyGroupIndex[CoreIdx] == FrequencyGroupIdx) { return FAndroidMisc::GetCoreFrequency(CoreIdx, FAndroidMisc::ECoreFrequencyProperty::CurrentFrequency) / 1000; } } return 0u; };
430 Вызывает check(FrequencyGroups.Num() <= UE::Android::MaxFrequencyGroupStats)
431 Ветка препроцессора — #if CSV_PROFILER || STATS
433   Объявляет — UE::TUniqueLock Lock(CSVStatsLock);
434   Объявляет — UE::Android::FCPUStatValues& CSVStatValues = UE::Android::FCPUStatValues::Get();
436   Записывает в CSVStatValues.CPUTemp значение FAndroidMisc::GetCPUTemperature()
437   Ветка препроцессора — #if CSV_PROFILER
438     Записывает в CSVStatValues.Thermals5S значение FAndroidPlatformThermal::GetThermalStress(FAndroidPlatformThermal::EForecastPeriod::FIVE_SEC)
439     Записывает в CSVStatValues.ThermalStatus значение GThermalStatus
440     Записывает в CSVStatValues.TrimMemoryBackgroundLevel значение GTrimMemoryBackgroundLevel
441     Записывает в CSVStatValues.TrimMemoryForegroundLevel значение GTrimMemoryForegroundLevel
442     Записывает в CSVStatValues.MemStats значение FAndroidPlatformMemory::GetStats()
447 Объявляет — float MaxSingleCoreUtilization[UE::Android::MaxFrequencyGroupStats] = { 0.0f };
449 Объявляет — FAndroidMisc::FCPUState& AndroidCPUState = FAndroidMisc::GetCPUState();
450 Цикл — for (int32 CoreIndex = 0; CoreIndex < NumCores; CoreIndex++)
452   Объявляет — uint32 FrequencyGroupIndex = CoreFrequencyGroupIndex[CoreIndex];
453   Если (FrequencyGroupIndex != 0xFFFFFFFF)
455     Объявляет — float& MaxCoreUtilization = MaxSingleCoreUtilization[FrequencyGroupIndex];
456     Записывает в MaxCoreUtilization значение FMath::Max((float)AndroidCPUState.Utilization[CoreIndex], MaxCoreUtilization)
462 Объявляет — UE::TUniqueLock Lock(CSVStatsLock);
463 Объявляет — UE::Android::FCPUStatValues& CSVStatValues = UE::Android::FCPUStatValues::Get();
465 Записывает в CSVStatValues.NumFrequencyGroups значение FrequencyGroups.Num()
466 Цикл — for (int32 FrequencyGroupIndex = 0; FrequencyGroupIndex < FrequencyGroups.Num(); FrequencyGroupIndex++)
468   Объявляет — UE::Android::FCPUStatValues::FFrequencyGroupStats& FrequencyGroupStats = CSVStatValues.FrequencyGroupStats[FrequencyGroupIndex];
469   Объявляет — const FFrequencyGroup& FrequencyGroup = FrequencyGroups[FrequencyGroupIndex];
470   Записывает в FrequencyGroupStats.CoreCount значение FrequencyGroup.CoreCount
471   Записывает в FrequencyGroupStats.MaxFrequency значение FrequencyGroup.MaxFrequency
472   Записывает в FrequencyGroupStats.CurrentFrequency значение GetFrequencyGroupCurrentFrequency(FrequencyGroupIndex)
473   Записывает в FrequencyGroupStats.MaxSingleCoreUtilization значение MaxSingleCoreUtilization[FrequencyGroupIndex]
477 Вызывает UpdateGPUStats()
478 Записывает в GIsStatTaskActive значение false
```

<a id="sym-1187985"></a>

## FAndroidStats::UpdateAndroidStats::__anon593eafeb0102::__anon593eafeb0202

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 402 · function

```
FAndroidStats::UpdateAndroidStats::__anon593eafeb0102::__anon593eafeb0202(const FFrequencyGroup& s)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [&MinFreq, &MaxFreq]
402 Возвращает s.MinFrequency == MinFreq && s.MaxFrequency == MaxFreq
```

<a id="sym-1187986"></a>

## FAndroidStats::UpdateAndroidStats::__anon593eafeb0102::__anon593eafeb0302

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 419 · function

```
FAndroidStats::UpdateAndroidStats::__anon593eafeb0102::__anon593eafeb0302(int32 FrequencyGroupIdx)
```

Лямбда AST · строки 419–428

```
418 Захват лямбды — [&]
420 Цикл — for (int32 CoreIdx = 0; CoreIdx < NumCores; CoreIdx++)
422   Если (CoreFrequencyGroupIndex[CoreIdx] == FrequencyGroupIdx)
424     Возвращает FAndroidMisc::GetCoreFrequency(CoreIdx, FAndroidMisc::ECoreFrequencyProperty::CurrentFrequency) / 1000
427 Возвращает 0u
```

<a id="sym-1187987"></a>

## GPUStatsLogCallback

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 487 · function

```
void GPUStatsLogCallback(uint8_t Level,const char * Message)
```

AST · строки 487–503

```
489 Выбор ветви — switch (static_cast<libGPUCountersLogLevel>(Level))
491   Ветка libGPUCountersLogLevel::Error
493     Вызывает UE_LOGF(LogAndroidStats, Error, "%s", Message)
494     Выходит из ближайшего цикла или switch — break;
496   Ветка libGPUCountersLogLevel::Log
497   Ветка default
499     Вызывает UE_LOGF(LogAndroidStats, Log, "%s", Message)
500     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1187988"></a>

## InitGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 505 · function

```
void InitGPUStats()
```

AST · строки 505–514

```
507 Вызывает UE_LOGF(LogAndroidStats, Log, "HWCPipe: GAndroidHWCPipeStatsEnabled=%d (set on commandline)", GAndroidHWCPipeStatsEnabled)
508 Если (!GAndroidHWCPipeStatsEnabled)
510   Завершает вызов без значения
513 Вызывает libGPUCountersInit(GPUStatsLogCallback)
```

<a id="sym-1187989"></a>

## UpdateGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 516 · function

```
void UpdateGPUStats()
```

Передаёт управление libGPUCountersUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает libGPUCountersUpdate()
```

<a id="sym-1187990"></a>

## LogGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 521 · function

```
void LogGPUStats()
```

Передаёт управление libGPUCountersLog без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает libGPUCountersLog()
```

<a id="sym-1187991"></a>

## InitGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 527 · function

```
void InitGPUStats()
```

AST · строки 527–527

```
527 Пустое тело функции.
```

<a id="sym-1187992"></a>

## UpdateGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 528 · function

```
void UpdateGPUStats()
```

AST · строки 528–528

```
528 Пустое тело функции.
```

<a id="sym-1187993"></a>

## LogGPUStats

Source/Runtime/Core/Private/Android/AndroidStats.cpp, строка 529 · function

```
void LogGPUStats()
```

AST · строки 529–529

```
529 Пустое тело функции.
```

<a id="sym-1187994"></a>

## APPLY_SWAPPY_FUNCTIONS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 78 · prototype

```
DECLARE_SWAPPY_FPTR APPLY_SWAPPY_FUNCTIONS(DEFINE_SWAPPY_FPTR)
```

[Одноимённые определения макроса](macros.md#macro-25)

Употребления имени в той же области · [строка 99](symbols-1188.md#sym-1187995) · [строка 115](symbols-1188.md#sym-1187996)

<a id="sym-1187995"></a>

## LoadSwappy

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 82 · function

```
void LoadSwappy()
```

AST с фрагментами · строки 82–102

```
84 Вызывает check(!SwappyLibHandle)
85 Записывает в SwappyLibHandle значение dlopen("libswappy.so", RTLD_NOW | RTLD_LOCAL)
86 Если (!SwappyLibHandle)
88   Вызывает UE_LOGF(LogAndroid, Log, "Failed to load libswappy.so")
89   Завершает вызов без значения
93 Операция — #define LOAD_SWAPPY_FPTR(func) \ fp##func = (FPTR_##func) dlsym(SwappyLibHandle, #func); \ if (!fp##func) { \ UE_LOG(LogAndroid, Log, TEXT("Failed to load Swappy function " #func)); \ }
99 Вызывает APPLY_SWAPPY_FUNCTIONS(LOAD_SWAPPY_FPTR)
101 Операция — #undef LOAD_SWAPPY_FPTR
```

<a id="sym-1187996"></a>

## UnloadSwappy

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 104 · function

```
void UnloadSwappy()
```

AST с фрагментами · строки 104–117

```
106 Если (!SwappyLibHandle)
108   Завершает вызов без значения
111 Вызывает dlclose(SwappyLibHandle)
112 Записывает в SwappyLibHandle значение 0
114 Операция — #define ZERO_SWAPPY_FPTR(func) fp##func = 0;
115 Вызывает APPLY_SWAPPY_FUNCTIONS(ZERO_SWAPPY_FPTR)
116 Операция — #undef ZERO_SWAPPY_FPTR
```

<a id="sym-1187997"></a>

## Swappy_version

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 121 · function

```
uint32_t Swappy_version()
```

Возвращает результат fpSwappy_version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает fpSwappy_version()
```

<a id="sym-1187998"></a>

## Swappy_setThreadFunctions

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 126 · function

```
void Swappy_setThreadFunctions(const SwappyThreadFunctions * thread_functions)
```

Передаёт управление fpSwappy_setThreadFunctions с аргументами thread_functions. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает fpSwappy_setThreadFunctions(thread_functions)
```

<a id="sym-1187999"></a>

## Swappy_versionString

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 131 · function

```
const char * Swappy_versionString()
```

Возвращает результат fpSwappy_versionString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает fpSwappy_versionString()
```

<a id="sym-1188000"></a>

## SwappyVk_determineDeviceExtensions

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 136 · function

```
void SwappyVk_determineDeviceExtensions(VkPhysicalDevice physicalDevice,uint32_t availableExtensionCount,VkExtensionProperties * pAvailableExtensions,uint32_t * pRequiredExtensionCount,char ** pRequiredExtensions)
```

Передаёт управление fpSwappyVk_determineDeviceExtensions с аргументами physicalDevice, availableExtensionCount, pAvailableExtensions, pRequiredExtensionCount, pRequiredExtensions. Сам вызов записан как отдельная инструкция.

AST · строки 136–142

```
141 Вызывает fpSwappyVk_determineDeviceExtensions(physicalDevice, availableExtensionCount, pAvailableExtensions, pRequiredExtensionCount, pRequiredExtensions)
```

