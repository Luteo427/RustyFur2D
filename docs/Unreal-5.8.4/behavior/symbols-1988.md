# Записи 1987001–1988000

[По модулям](README.md) · [Предыдущий том](symbols-1987.md) · [Следующий том](symbols-1989.md)

<a id="sym-1987001"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_oom.h, строка 26 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987002"></a>

## partition_alloc::internal::PartitionOutOfMemoryWithLotsOfUncommitedPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_oom.h, строка 30 · prototype

```
PA_NOINLINE void partition_alloc::internal::PartitionOutOfMemoryWithLotsOfUncommitedPages(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987003"></a>

## partition_alloc::internal::PartitionOutOfMemoryWithLargeVirtualSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_oom.h, строка 32 · prototype

```
PA_NOINLINE void partition_alloc::internal::PartitionOutOfMemoryWithLargeVirtualSize(size_t virtual_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987004"></a>

## partition_alloc::internal::PartitionSuperPageExtentEntry::IncrementNumberOfNonemptySlotSpans

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 54 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionSuperPageExtentEntry::IncrementNumberOfNonemptySlotSpans()
```

[Разбор связанной реализации](symbols-1988.md#sym-1987064)

<a id="sym-1987005"></a>

## partition_alloc::internal::PartitionSuperPageExtentEntry::DecrementNumberOfNonemptySlotSpans

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 55 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionSuperPageExtentEntry::DecrementNumberOfNonemptySlotSpans()
```

[Разбор связанной реализации](symbols-1988.md#sym-1987065)

<a id="sym-1987006"></a>

## partition_alloc::internal::SuperPagesBeginFromExtent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 73 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagesBeginFromExtent(const PartitionSuperPageExtentEntry<thread_safe> * extent)
```

AST · строки 73–79

```
75 Вызывает PA_DCHECK(0 < extent->number_of_consecutive_super_pages)
76 Объявляет — uintptr_t extent_as_uintptr = reinterpret_cast<uintptr_t>(extent);
77 Вызывает PA_DCHECK(IsManagedByNormalBuckets(extent_as_uintptr))
78 Возвращает base::bits::AlignDown(extent_as_uintptr, kSuperPageAlignment)
```

<a id="sym-1987007"></a>

## partition_alloc::internal::SuperPagesEndFromExtent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 87 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagesEndFromExtent(const PartitionSuperPageExtentEntry<thread_safe> * extent)
```

AST · строки 87–91

```
89 Возвращает SuperPagesBeginFromExtent(extent) + (extent->number_of_consecutive_super_pages * kSuperPageSize)
```

<a id="sym-1987008"></a>

## partition_alloc::internal::SlotSpanMetadata::SlotSpanMetadata

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 185 · prototype

```
PARTITION_ALLOC partition_alloc::internal::SlotSpanMetadata::SlotSpanMetadata(PartitionBucket<thread_safe> * bucket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987009"></a>

## partition_alloc::internal::SlotSpanMetadata::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 189 · prototype

```
partition_alloc::internal::SlotSpanMetadata::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Public API
Note the matching Alloc() functions are in PartitionPage.
```

<a id="sym-1987010"></a>

## partition_alloc::internal::SlotSpanMetadata::PopForAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 191 · prototype

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::SlotSpanMetadata::PopForAlloc(size_t size)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987079)

<a id="sym-1987011"></a>

## partition_alloc::internal::SlotSpanMetadata::Free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 192 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::Free(uintptr_t ptr)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987080)

<a id="sym-1987012"></a>

## partition_alloc::internal::SlotSpanMetadata::AppendFreeList

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 196 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::AppendFreeList(PartitionFreelistEntry * head,PartitionFreelistEntry * tail,size_t number_of_freed)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987081)

Комментарий исходника

```
Appends the passed freelist to the slot-span's freelist. Please note that
the function doesn't increment the tags of the passed freelist entries,
since FreeNoHooks() did it already.
```

<a id="sym-1987013"></a>

## partition_alloc::internal::SlotSpanMetadata::Decommit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 200 · prototype

```
void partition_alloc::internal::SlotSpanMetadata::Decommit(PartitionRoot<thread_safe> * root)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987014"></a>

## partition_alloc::internal::SlotSpanMetadata::DecommitIfPossible

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 201 · prototype

```
void partition_alloc::internal::SlotSpanMetadata::DecommitIfPossible(PartitionRoot<thread_safe> * root)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987015"></a>

## partition_alloc::internal::SlotSpanMetadata::SortFreelist

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 204 · prototype

```
void partition_alloc::internal::SlotSpanMetadata::SortFreelist()
```

Комментарий исходника

```
Sorts the freelist in ascending addresses order.
```

<a id="sym-1987016"></a>

## partition_alloc::internal::SlotSpanMetadata::RegisterEmpty

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 207 · prototype

```
void partition_alloc::internal::SlotSpanMetadata::RegisterEmpty()
```

Комментарий исходника

```
Inserts the slot span into the empty ring, making space for the new slot
span, and potentially shrinking the ring.
```

<a id="sym-1987017"></a>

## partition_alloc::internal::SlotSpanMetadata::ToSlotSpanStart

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 213 · prototype

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SlotSpanMetadata::ToSlotSpanStart(const SlotSpanMetadata * slot_span)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987069)

Комментарий исходника

```
Pointer/address manipulation functions. These must be static as the input
|slot_span| pointer may be the result of an offset calculation and
therefore cannot be trusted. The objective of these functions is to
sanitize this input.
```

<a id="sym-1987018"></a>

## partition_alloc::internal::SlotSpanMetadata::FromAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 215 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::FromAddr(uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987019"></a>

## partition_alloc::internal::SlotSpanMetadata::FromSlotStart

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 216 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::FromSlotStart(uintptr_t slot_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987020"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObject

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 217 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::FromObject(void * object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987021"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObjectInnerAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 218 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::FromObjectInnerAddr(uintptr_t address)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 724](symbols-1988.md#sym-1987074)

<a id="sym-1987022"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObjectInnerPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 220 · prototype

```
PA_ALWAYS_INLINE SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::FromObjectInnerPtr(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987023"></a>

## partition_alloc::internal::SlotSpanMetadata::ToSuperPageExtent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 223 · prototype

```
PA_ALWAYS_INLINE PartitionSuperPageExtentEntry<thread_safe> * partition_alloc::internal::SlotSpanMetadata::ToSuperPageExtent() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987066)

<a id="sym-1987024"></a>

## partition_alloc::internal::SlotSpanMetadata::CanStoreRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 226 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::CanStoreRawSize() const
```

AST · строки 226–226

```
226 Возвращает can_store_raw_size_
```

<a id="sym-1987025"></a>

## partition_alloc::internal::SlotSpanMetadata::SetRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 229 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::SetRawSize(size_t raw_size)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987075)

Комментарий исходника

```
The caller is responsible for ensuring that raw_size can be stored before
calling Set/GetRawSize.
```

<a id="sym-1987026"></a>

## partition_alloc::internal::SlotSpanMetadata::GetRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 230 · prototype

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetRawSize() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987076)

<a id="sym-1987027"></a>

## partition_alloc::internal::SlotSpanMetadata::DirectMapMTETag

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 234 · prototype

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::internal::SlotSpanMetadata::DirectMapMTETag()
```

[Разбор связанной реализации](symbols-1988.md#sym-1987077)

Комментарий исходника

```
Only meaningful when `this` refers to a slot span in a direct map
bucket.
```

<a id="sym-1987028"></a>

## partition_alloc::internal::SlotSpanMetadata::get_freelist_head

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 236 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::SlotSpanMetadata::get_freelist_head() const
```

AST · строки 236–238

```
237 Возвращает freelist_head
```

<a id="sym-1987029"></a>

## partition_alloc::internal::SlotSpanMetadata::SetFreelistHead

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 239 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::SetFreelistHead(PartitionFreelistEntry * new_head)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987078)

<a id="sym-1987030"></a>

## partition_alloc::internal::SlotSpanMetadata::GetUtilizedSlotSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 243 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetUtilizedSlotSize() const
```

AST · строки 243–253

```
249 Если (PA_LIKELY(!CanStoreRawSize()))
250   Возвращает bucket->slot_size
252 Возвращает GetRawSize()
```

<a id="sym-1987031"></a>

## partition_alloc::internal::SlotSpanMetadata::GetSlotSizeForBookkeeping

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 257 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetSlotSizeForBookkeeping() const
```

AST · строки 257–262

```
261 Возвращает bucket->slot_size
```

<a id="sym-1987032"></a>

## partition_alloc::internal::SlotSpanMetadata::GetUsableSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 269 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetUsableSize(PartitionRoot<thread_safe> * root) const
```

AST · строки 269–277

```
276 Возвращает root->AdjustSizeForExtrasSubtract(GetUtilizedSlotSize())
```

<a id="sym-1987033"></a>

## partition_alloc::internal::SlotSpanMetadata::GetProvisionedSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 280 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetProvisionedSize() const
```

AST · строки 280–286

```
281 Объявляет — size_t num_provisioned_slots = bucket->get_slots_per_span() - num_unprovisioned_slots;
283 Объявляет — size_t provisioned_size = num_provisioned_slots * bucket->slot_size;
284 Вызывает PA_DCHECK(provisioned_size <= bucket->get_bytes_per_span())
285 Возвращает provisioned_size
```

<a id="sym-1987034"></a>

## partition_alloc::internal::SlotSpanMetadata::GetFreelistLength

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 289 · function

```
size_t partition_alloc::internal::SlotSpanMetadata::GetFreelistLength() const
```

AST · строки 289–293

```
290 Объявляет — size_t num_provisioned_slots = bucket->get_slots_per_span() - num_unprovisioned_slots;
292 Возвращает num_provisioned_slots - num_allocated_slots
```

<a id="sym-1987035"></a>

## partition_alloc::internal::SlotSpanMetadata::Reset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 295 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::Reset()
```

[Разбор связанной реализации](symbols-1988.md#sym-1987086)

<a id="sym-1987036"></a>

## partition_alloc::internal::SlotSpanMetadata::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 298 · prototype

```
partition_alloc::internal::SlotSpanMetadata::PA_COMPONENT_EXPORT(PARTITION_ALLOC) const
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
TODO(ajwong): Can this be made private?  https://crbug.com/787153
```

<a id="sym-1987037"></a>

## partition_alloc::internal::SlotSpanMetadata::get_sentinel_slot_span_non_const

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 305 · prototype

```
SlotSpanMetadata * partition_alloc::internal::SlotSpanMetadata::get_sentinel_slot_span_non_const()
```

Комментарий исходника

```
The sentinel is not supposed to be modified and hence we mark it as const
under the hood. However, we often store it together with mutable metadata
objects and need a non-const pointer.
You can use this function for this case, but you need to ensure that the
returned object will not be written to.
```

<a id="sym-1987038"></a>

## partition_alloc::internal::SlotSpanMetadata::is_active

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 308 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_active() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987082)

Комментарий исходника

```
Slot span state getters.
```

<a id="sym-1987039"></a>

## partition_alloc::internal::SlotSpanMetadata::is_full

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 309 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_full() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987083)

<a id="sym-1987040"></a>

## partition_alloc::internal::SlotSpanMetadata::is_empty

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 310 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_empty() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987084)

<a id="sym-1987041"></a>

## partition_alloc::internal::SlotSpanMetadata::is_decommitted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 311 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_decommitted() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987085)

<a id="sym-1987042"></a>

## partition_alloc::internal::SlotSpanMetadata::in_empty_cache

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 312 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::in_empty_cache() const
```

AST · строки 312–312

```
312 Возвращает in_empty_cache_
```

<a id="sym-1987043"></a>

## partition_alloc::internal::SlotSpanMetadata::freelist_is_sorted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 313 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::freelist_is_sorted() const
```

AST · строки 313–315

```
314 Возвращает freelist_is_sorted_
```

<a id="sym-1987044"></a>

## partition_alloc::internal::SlotSpanMetadata::set_freelist_sorted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 316 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::set_freelist_sorted()
```

Выполняет присваивание freelist_is_sorted_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–316

```
316 Записывает в freelist_is_sorted_ значение true
```

<a id="sym-1987045"></a>

## partition_alloc::internal::SlotSpanMetadata::SlotSpanMetadata

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 327 · function

```
partition_alloc::internal::SlotSpanMetadata::SlotSpanMetadata()
```

AST · строки 327–336

```
328 Инициализирует — : marked_full(0), num_allocated_slots(0), num_unprovisioned_slots(0), can_store_raw_size_(false), freelist_is_sorted_(true), unused1_(0), in_empty_cache_(0), empty_cache_index_(0), unused2_(0)
336 Пустое тело функции.
```

<a id="sym-1987046"></a>

## partition_alloc::internal::PartitionPage::FromAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 409 · prototype

```
PA_ALWAYS_INLINE PartitionPage * partition_alloc::internal::PartitionPage::FromAddr(uintptr_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987047"></a>

## partition_alloc::internal::offsetof

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 417 · prototype

```
static_assert (==0,"") partition_alloc::internal::offsetof(PartitionPage<ThreadSafe>,slot_span_metadata)
```

[Одноимённые определения макроса](macros.md#macro-2329)

Комментарий исходника

```
Certain functions rely on PartitionPage being either SlotSpanMetadata or
SubsequentPageMetadata, and therefore freely casting between each other.
```

<a id="sym-1987048"></a>

## partition_alloc::internal::offsetof

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 418 · prototype

```
static_assert (==0,"") partition_alloc::internal::offsetof(PartitionPage<ThreadSafe>,subsequent_page_metadata)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1987049"></a>

## partition_alloc::internal::PartitionSuperPageToMetadataArea

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 423 · function

```
PA_ALWAYS_INLINE PartitionPage<thread_safe> * partition_alloc::internal::PartitionSuperPageToMetadataArea(uintptr_t super_page)
```

Границы Ctags · строки 423–433

```
427 Вызывает PA_DCHECK(IsReservationStart(super_page))
428 Вызывает PA_DCHECK(!(super_page & kSuperPageOffsetMask))
431 Возвращает reinterpret_cast<PartitionPage<thread_safe>*>(super_page + SystemPageSize())
```

<a id="sym-1987050"></a>

## partition_alloc::internal::GetSubsequentPageMetadata

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 435 · function

```
PA_ALWAYS_INLINE const SubsequentPageMetadata * partition_alloc::internal::GetSubsequentPageMetadata(const PartitionPage<ThreadSafe> * page)
```

Границы Ctags · строки 435–438

```
437 Возвращает &(page + 1)->subsequent_page_metadata
```

<a id="sym-1987051"></a>

## partition_alloc::internal::GetSubsequentPageMetadata

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 440 · function

```
PA_ALWAYS_INLINE SubsequentPageMetadata * partition_alloc::internal::GetSubsequentPageMetadata(PartitionPage<ThreadSafe> * page)
```

Границы Ctags · строки 440–443

```
442 Возвращает &(page + 1)->subsequent_page_metadata
```

<a id="sym-1987052"></a>

## partition_alloc::internal::PartitionSuperPageToExtent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 447 · function

```
PA_ALWAYS_INLINE PartitionSuperPageExtentEntry<thread_safe> * partition_alloc::internal::PartitionSuperPageToExtent(uintptr_t super_page)
```

AST · строки 447–451

```
449 Возвращает reinterpret_cast<PartitionSuperPageExtentEntry<thread_safe>*>( PartitionSuperPageToMetadataArea<thread_safe>(super_page))
```

<a id="sym-1987053"></a>

## partition_alloc::internal::ReservedStateBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 459 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::ReservedStateBitmapSize()
```

AST · строки 459–461

```
460 Возвращает base::bits::AlignUp(sizeof(AllocationStateMap), PartitionPageSize())
```

<a id="sym-1987054"></a>

## partition_alloc::internal::CommittedStateBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 466 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::CommittedStateBitmapSize()
```

AST · строки 466–468

```
467 Возвращает base::bits::AlignUp(sizeof(AllocationStateMap), SystemPageSize())
```

<a id="sym-1987055"></a>

## partition_alloc::internal::SuperPageStateBitmapAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 472 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPageStateBitmapAddr(uintptr_t super_page)
```

AST · строки 472–478

```
473 Вызывает PA_DCHECK(!(super_page % kSuperPageAlignment))
474 Возвращает super_page + PartitionPageSize() + (IsManagedByNormalBuckets(super_page) ? ReservedTagBitmapSize() + ReservedFreeSlotBitmapSize() : 0)
```

<a id="sym-1987056"></a>

## partition_alloc::internal::SuperPageStateBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 480 · function

```
PA_ALWAYS_INLINE AllocationStateMap * partition_alloc::internal::SuperPageStateBitmap(uintptr_t super_page)
```

Границы Ctags · строки 480–484

```
482 Возвращает reinterpret_cast<AllocationStateMap*>( SuperPageStateBitmapAddr(super_page))
```

<a id="sym-1987057"></a>

## partition_alloc::internal::ReservedStateBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 488 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::ReservedStateBitmapSize()
```

AST · строки 488–490

```
489 Возвращает 0ull
```

<a id="sym-1987058"></a>

## partition_alloc::internal::SuperPageTagBitmapAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 496 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPageTagBitmapAddr(uintptr_t super_page)
```

AST · строки 496–500

```
497 Вызывает PA_DCHECK(IsReservationStart(super_page))
499 Возвращает super_page + PartitionPageSize()
```

<a id="sym-1987059"></a>

## partition_alloc::internal::SuperPagePayloadStartOffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 503 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagePayloadStartOffset(bool is_managed_by_normal_buckets,bool with_quarantine)
```

AST · строки 503–510

```
505 Возвращает PartitionPageSize() + (is_managed_by_normal_buckets ? (ReservedTagBitmapSize() + ReservedFreeSlotBitmapSize()) : 0) + (with_quarantine ? ReservedStateBitmapSize() : 0)
```

<a id="sym-1987060"></a>

## partition_alloc::internal::SuperPagePayloadBegin

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 512 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagePayloadBegin(uintptr_t super_page,bool with_quarantine)
```

AST · строки 512–518

```
514 Вызывает PA_DCHECK(!(super_page % kSuperPageAlignment))
515 Возвращает super_page + SuperPagePayloadStartOffset(IsManagedByNormalBuckets(super_page), with_quarantine)
```

<a id="sym-1987061"></a>

## partition_alloc::internal::SuperPagePayloadEndOffset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 520 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagePayloadEndOffset()
```

AST · строки 520–522

```
521 Возвращает kSuperPageSize - PartitionPageSize()
```

<a id="sym-1987062"></a>

## partition_alloc::internal::SuperPagePayloadEnd

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 524 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SuperPagePayloadEnd(uintptr_t super_page)
```

AST · строки 524–527

```
525 Вызывает PA_DCHECK(!(super_page % kSuperPageAlignment))
526 Возвращает super_page + SuperPagePayloadEndOffset()
```

<a id="sym-1987063"></a>

## partition_alloc::internal::SuperPagePayloadSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 529 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SuperPagePayloadSize(uintptr_t super_page,bool with_quarantine)
```

AST · строки 529–533

```
531 Возвращает SuperPagePayloadEnd(super_page) - SuperPagePayloadBegin(super_page, with_quarantine)
```

<a id="sym-1987064"></a>

## partition_alloc::internal::PartitionSuperPageExtentEntry::IncrementNumberOfNonemptySlotSpans

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 537 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionSuperPageExtentEntry::IncrementNumberOfNonemptySlotSpans()
```

Границы Ctags · строки 537–545

```
538 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
539   Объявляет — uintptr_t super_page = base::bits::AlignDown( reinterpret_cast<uintptr_t>(this), kSuperPageAlignment);
541   Вызывает PA_DCHECK((SuperPagePayloadSize(super_page, root->IsQuarantineAllowed()) / PartitionPageSize()) > number_of_nonempty_slot_spans)
544 Операция — ++number_of_nonempty_slot_spans
```

<a id="sym-1987065"></a>

## partition_alloc::internal::PartitionSuperPageExtentEntry::DecrementNumberOfNonemptySlotSpans

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 549 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionSuperPageExtentEntry::DecrementNumberOfNonemptySlotSpans()
```

Границы Ctags · строки 549–552

```
550 Вызывает PA_DCHECK(number_of_nonempty_slot_spans)
551 Операция — --number_of_nonempty_slot_spans
```

<a id="sym-1987066"></a>

## partition_alloc::internal::SlotSpanMetadata::ToSuperPageExtent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 556 · function

```
PA_ALWAYS_INLINE PartitionSuperPageExtentEntry<thread_safe> * partition_alloc::internal::SlotSpanMetadata::ToSuperPageExtent() const
```

AST · строки 556–559

```
557 Объявляет — uintptr_t super_page = reinterpret_cast<uintptr_t>(this) & kSuperPageBaseMask;
558 Возвращает PartitionSuperPageToExtent<thread_safe>(super_page)
```

<a id="sym-1987067"></a>

## partition_alloc::internal::IsWithinSuperPagePayload

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 565 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::IsWithinSuperPagePayload(uintptr_t address,bool with_quarantine)
```

AST · строки 565–573

```
568 Вызывает PA_DCHECK(!with_quarantine || IsManagedByNormalBuckets(address))
569 Объявляет — uintptr_t super_page = address & kSuperPageBaseMask;
570 Объявляет — uintptr_t payload_start = SuperPagePayloadBegin(super_page, with_quarantine);
571 Объявляет — uintptr_t payload_end = SuperPagePayloadEnd(super_page);
572 Возвращает address >= payload_start && address < payload_end
```

<a id="sym-1987068"></a>

## partition_alloc::internal::PartitionPage::FromAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 586 · function

```
PA_ALWAYS_INLINE PartitionPage<thread_safe> * partition_alloc::internal::PartitionPage::FromAddr(uintptr_t address)
```

AST · строки 586–607

```
587 Объявляет — uintptr_t super_page = address & kSuperPageBaseMask;
589 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
590   Вызывает PA_DCHECK(IsReservationStart(super_page))
591   Объявляет — auto* extent = PartitionSuperPageToExtent<thread_safe>(super_page);
592   Вызывает PA_DCHECK(IsWithinSuperPagePayload(address, IsManagedByNormalBuckets(address) && extent->root->IsQuarantineAllowed()))
597 Объявляет — uintptr_t partition_page_index = (address & kSuperPageOffsetMask) >> PartitionPageShift();
603 Вызывает PA_DCHECK(partition_page_index)
604 Вызывает PA_DCHECK(partition_page_index < NumPartitionPagesPerSuperPage() - 1)
605 Возвращает PartitionSuperPageToMetadataArea<thread_safe>(super_page) + partition_page_index
```

<a id="sym-1987069"></a>

## partition_alloc::internal::SlotSpanMetadata::ToSlotSpanStart

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 613 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::SlotSpanMetadata::ToSlotSpanStart(const SlotSpanMetadata * slot_span)
```

AST · строки 613–634

```
615 Объявляет — uintptr_t pointer_as_uint = reinterpret_cast<uintptr_t>(slot_span);
616 Объявляет — uintptr_t super_page_offset = (pointer_as_uint & kSuperPageOffsetMask);
620 Вызывает PA_DCHECK(super_page_offset > SystemPageSize())
622 Вызывает PA_DCHECK(super_page_offset < SystemPageSize() + (NumPartitionPagesPerSuperPage() * kPageMetadataSize))
625 Объявляет — uintptr_t partition_page_index = (super_page_offset - SystemPageSize()) >> kPageMetadataShift;
630 Вызывает PA_DCHECK(partition_page_index)
631 Вызывает PA_DCHECK(partition_page_index < NumPartitionPagesPerSuperPage() - 1)
632 Объявляет — uintptr_t super_page_base = (pointer_as_uint & kSuperPageBaseMask);
633 Возвращает super_page_base + (partition_page_index << PartitionPageShift())
```

<a id="sym-1987070"></a>

## partition_alloc::internal::SlotSpanMetadata::FromAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 644 · function

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::SlotSpanMetadata::FromAddr(uintptr_t address)
```

AST · строки 644–661

```
645 Объявляет — auto* page = PartitionPage<thread_safe>::FromAddr(address);
646 Вызывает PA_DCHECK(page->is_valid)
650 Обновляет page операцией -= с page->slot_span_metadata_offset
651 Вызывает PA_DCHECK(page->is_valid)
652 Вызывает PA_DCHECK(!page->slot_span_metadata_offset)
653 Объявляет — auto* slot_span = &page->slot_span_metadata;
655 Вызывает PA_DCHECK(PartitionRoot<thread_safe>::IsValidSlotSpan(slot_span))
659 Вызывает PA_DCHECK(slot_span->bucket->slot_size)
660 Возвращает slot_span
```

<a id="sym-1987071"></a>

## partition_alloc::internal::SlotSpanMetadata::FromSlotStart

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 669 · function

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::SlotSpanMetadata::FromSlotStart(uintptr_t slot_start)
```

AST · строки 669–677

```
670 Объявляет — auto* slot_span = FromAddr(slot_start);
671 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
673   Объявляет — uintptr_t slot_span_start = ToSlotSpanStart(slot_span);
674   Вызывает PA_DCHECK(!((slot_start - slot_span_start) % slot_span->bucket->slot_size))
676 Возвращает slot_span
```

<a id="sym-1987072"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObject

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 685 · function

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::SlotSpanMetadata::FromObject(void * object)
```

AST · строки 685–697

```
686 Объявляет — uintptr_t object_addr = ObjectPtr2Addr(object);
687 Объявляет — auto* slot_span = FromAddr(object_addr);
688 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
691   Объявляет — uintptr_t slot_span_start = ToSlotSpanStart(slot_span);
692   Объявляет — auto* root = PartitionRoot<thread_safe>::FromSlotSpan(slot_span);
693   Вызывает PA_DCHECK((object_addr - slot_span_start) % slot_span->bucket->slot_size == root->flags.extras_offset)
696 Возвращает slot_span
```

<a id="sym-1987073"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObjectInnerAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 706 · function

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::SlotSpanMetadata::FromObjectInnerAddr(uintptr_t address)
```

AST · строки 706–720

```
707 Объявляет — auto* slot_span = FromAddr(address);
708 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
710   Объявляет — uintptr_t slot_span_start = ToSlotSpanStart(slot_span);
711   Объявляет — auto* root = PartitionRoot<thread_safe>::FromSlotSpan(slot_span);
712   Объявляет — uintptr_t shift_from_slot_start = (address - slot_span_start) % slot_span->bucket->slot_size;
714   Вызывает PA_DCHECK(shift_from_slot_start >= root->flags.extras_offset)
716   Вызывает PA_DCHECK(shift_from_slot_start <= root->flags.extras_offset + slot_span->GetUsableSize(root))
719 Возвращает slot_span
```

<a id="sym-1987074"></a>

## partition_alloc::internal::SlotSpanMetadata::FromObjectInnerPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 723 · function

```
PA_ALWAYS_INLINE SlotSpanMetadata<thread_safe> * partition_alloc::internal::SlotSpanMetadata::FromObjectInnerPtr(void * ptr)
```

AST · строки 723–725

```
724 Возвращает FromObjectInnerAddr(ObjectInnerPtr2Addr(ptr))
```

<a id="sym-1987075"></a>

## partition_alloc::internal::SlotSpanMetadata::SetRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 728 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::SetRawSize(size_t raw_size)
```

AST · строки 728–734

```
730 Вызывает PA_DCHECK(CanStoreRawSize())
731 Объявляет — auto* subsequent_page_metadata = GetSubsequentPageMetadata( reinterpret_cast<PartitionPage<thread_safe>*>(this));
733 Записывает в subsequent_page_metadata->raw_size значение raw_size
```

<a id="sym-1987076"></a>

## partition_alloc::internal::SlotSpanMetadata::GetRawSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 737 · function

```
PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpanMetadata::GetRawSize() const
```

AST · строки 737–742

```
738 Вызывает PA_DCHECK(CanStoreRawSize())
739 Объявляет — const auto* subsequent_page_metadata = GetSubsequentPageMetadata( reinterpret_cast<const PartitionPage<thread_safe>*>(this));
741 Возвращает subsequent_page_metadata->raw_size
```

<a id="sym-1987077"></a>

## partition_alloc::internal::SlotSpanMetadata::DirectMapMTETag

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 746 · function

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::internal::SlotSpanMetadata::DirectMapMTETag()
```

AST · строки 746–751

```
747 Вызывает PA_DCHECK(bucket->is_direct_mapped())
748 Объявляет — auto* subsequent_page_metadata = GetSubsequentPageMetadata( reinterpret_cast<PartitionPage<thread_safe>*>(this));
750 Возвращает &subsequent_page_metadata->direct_map_tag
```

<a id="sym-1987078"></a>

## partition_alloc::internal::SlotSpanMetadata::SetFreelistHead

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 754 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::SetFreelistHead(PartitionFreelistEntry * new_head)
```

AST · строки 754–768

```
756 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
759   Объявляет — uintptr_t new_head_untagged = UntagPtr(new_head);
760   Вызывает PA_DCHECK(!new_head || (reinterpret_cast<uintptr_t>(this) & kSuperPageBaseMask) == (new_head_untagged & kSuperPageBaseMask))
764 Записывает в freelist_head значение new_head
767 Записывает в freelist_is_sorted_ значение false
```

<a id="sym-1987079"></a>

## partition_alloc::internal::SlotSpanMetadata::PopForAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 772 · function

```
PA_ALWAYS_INLINE PartitionFreelistEntry * partition_alloc::internal::SlotSpanMetadata::PopForAlloc(size_t size)
```

AST · строки 772–782

```
775 Вызывает PA_DCHECK(size == bucket->slot_size)
776 Объявляет — PartitionFreelistEntry* result = freelist_head;
779 Записывает в freelist_head значение freelist_head->GetNext(size)
780 Операция — num_allocated_slots++
781 Возвращает result
```

<a id="sym-1987080"></a>

## partition_alloc::internal::SlotSpanMetadata::Free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 785 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::Free(uintptr_t slot_start)
```

Границы Ctags · строки 785–814

```
788 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
789   Объявляет — auto* root = PartitionRoot<thread_safe>::FromSlotSpan(this);
790   Вызывает root->lock_.AssertAcquired()
793 Объявляет — auto* entry = static_cast<internal::PartitionFreelistEntry*>( SlotStartAddr2Ptr(slot_start));
796 Вызывает PA_CHECK(entry != freelist_head)
798 Вызывает PA_DCHECK(!freelist_head || entry != freelist_head->GetNext(bucket->slot_size))
800 Вызывает entry->SetNext(freelist_head)
801 Вызывает SetFreelistHead(entry)
803 Вызывает PA_CHECK(num_allocated_slots)
804 Операция — --num_allocated_slots
807 Если (PA_UNLIKELY(marked_full || num_allocated_slots == 0))
808   Вызывает FreeSlowPath(1)
809 Иначе
812   Вызывает PA_DCHECK(!CanStoreRawSize())
```

<a id="sym-1987081"></a>

## partition_alloc::internal::SlotSpanMetadata::AppendFreeList

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 817 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::AppendFreeList(PartitionFreelistEntry * head,PartitionFreelistEntry * tail,size_t number_of_freed)
```

Границы Ctags · строки 817–859

```
823 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
824   Объявляет — auto* root = PartitionRoot<thread_safe>::FromSlotSpan(this);
825   Вызывает root->lock_.AssertAcquired()
826   Вызывает PA_DCHECK(!tail->GetNext(bucket->slot_size))
827   Вызывает PA_DCHECK(number_of_freed)
828   Вызывает PA_DCHECK(num_allocated_slots)
829   Если (CanStoreRawSize())
830     Вызывает PA_DCHECK(number_of_freed == 1)
833   Объявляет — size_t number_of_entries = 0;
834   Цикл — for (auto* entry = head; entry; entry = entry->GetNext(bucket->slot_size), ++number_of_entries)
836     Объявляет — uintptr_t untagged_entry = UntagPtr(entry);
838     Вызывает PA_DCHECK(ToSlotSpanStart(this) <= untagged_entry)
839     Вызывает PA_DCHECK(untagged_entry < ToSlotSpanStart(this) + bucket->get_bytes_per_span())
842   Вызывает PA_DCHECK(number_of_entries == number_of_freed)
846 Вызывает tail->SetNext(freelist_head)
847 Вызывает SetFreelistHead(head)
848 Вызывает PA_DCHECK(num_allocated_slots >= number_of_freed)
849 Обновляет num_allocated_slots операцией -= с number_of_freed
852 Если (PA_UNLIKELY(marked_full || num_allocated_slots == 0))
853   Вызывает FreeSlowPath(number_of_freed)
854 Иначе
857   Вызывает PA_DCHECK(!CanStoreRawSize())
```

<a id="sym-1987082"></a>

## partition_alloc::internal::SlotSpanMetadata::is_active

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 862 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_active() const
```

AST · строки 862–871

```
863 Вызывает PA_DCHECK(this != get_sentinel_slot_span())
864 Объявляет — bool ret = (num_allocated_slots > 0 && (freelist_head || num_unprovisioned_slots));
866 Если (ret)
867   Вызывает PA_DCHECK(!marked_full)
868   Вызывает PA_DCHECK(num_allocated_slots < bucket->get_slots_per_span())
870 Возвращает ret
```

<a id="sym-1987083"></a>

## partition_alloc::internal::SlotSpanMetadata::is_full

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 874 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_full() const
```

AST · строки 874–883

```
875 Вызывает PA_DCHECK(this != get_sentinel_slot_span())
876 Объявляет — bool ret = (num_allocated_slots == bucket->get_slots_per_span());
877 Если (ret)
878   Вызывает PA_DCHECK(!freelist_head)
879   Вызывает PA_DCHECK(!num_unprovisioned_slots)
882 Возвращает ret
```

<a id="sym-1987084"></a>

## partition_alloc::internal::SlotSpanMetadata::is_empty

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 886 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_empty() const
```

AST · строки 886–893

```
887 Вызывает PA_DCHECK(this != get_sentinel_slot_span())
888 Объявляет — bool ret = (!num_allocated_slots && freelist_head);
889 Если (ret)
890   Вызывает PA_DCHECK(!marked_full)
892 Возвращает ret
```

<a id="sym-1987085"></a>

## partition_alloc::internal::SlotSpanMetadata::is_decommitted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 896 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::SlotSpanMetadata::is_decommitted() const
```

AST · строки 896–905

```
897 Вызывает PA_DCHECK(this != get_sentinel_slot_span())
898 Объявляет — bool ret = (!num_allocated_slots && !freelist_head);
899 Если (ret)
900   Вызывает PA_DCHECK(!marked_full)
901   Вызывает PA_DCHECK(!num_unprovisioned_slots)
902   Вызывает PA_DCHECK(!in_empty_cache_)
904 Возвращает ret
```

<a id="sym-1987086"></a>

## partition_alloc::internal::SlotSpanMetadata::Reset

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 908 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::SlotSpanMetadata::Reset()
```

AST · строки 908–917

```
909 Вызывает PA_DCHECK(is_decommitted())
911 Записывает в num_unprovisioned_slots значение bucket->get_slots_per_span()
912 Вызывает PA_DCHECK(num_unprovisioned_slots)
914 Вызывает ToSuperPageExtent()->IncrementNumberOfNonemptySlotSpans()
916 Записывает в next_slot_span значение nullptr
```

<a id="sym-1987087"></a>

## partition_alloc::internal::StateBitmapFromAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 922 · function

```
PA_ALWAYS_INLINE AllocationStateMap * partition_alloc::internal::StateBitmapFromAddr(uintptr_t address)
```

Границы Ctags · строки 922–926

```
923 Вызывает PA_DCHECK(IsManagedByNormalBuckets(address))
924 Объявляет — uintptr_t super_page = address & kSuperPageBaseMask;
925 Возвращает SuperPageStateBitmap(super_page)
```

<a id="sym-1987088"></a>

## partition_alloc::internal::IterateSlotSpans

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_page.h, строка 932 · function

```
void partition_alloc::internal::IterateSlotSpans(uintptr_t super_page,bool with_quarantine,Callback callback)
```

AST · строки 932–973

```
935 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
936   Вызывает PA_DCHECK(!(super_page % kSuperPageAlignment))
937   Объявляет — auto* extent_entry = PartitionSuperPageToExtent<thread_safe>(super_page);
938   Вызывает extent_entry->root->lock_.AssertAcquired()
941 Операция — using Page = PartitionPage<thread_safe>;
942 Операция — using SlotSpan = SlotSpanMetadata<thread_safe>;
943 Объявляет — auto* const first_page = Page::FromAddr(SuperPagePayloadBegin(super_page, with_quarantine));
945 Объявляет — auto* const last_page = Page::FromAddr(SuperPagePayloadEnd(super_page) - PartitionPageSize());
947 Объявляет — Page* page;
948 Объявляет — SlotSpan* slot_span;
949 Цикл — for (page = first_page; page <= last_page;)
950   Вызывает PA_DCHECK(!page->slot_span_metadata_offset)
951   Если (!page->is_valid)
952     Если (page->has_valid_span_after_this)
955       Операция — ++page
956       Переходит к следующей итерации — continue;
960     Выходит из ближайшего цикла или switch — break;
962   Записывает в slot_span значение &page->slot_span_metadata
963   Если (callback(slot_span))
964     Завершает вызов без значения
965   Обновляет page операцией += с slot_span->bucket->get_pages_per_slot_span()
968 Вызывает PA_DCHECK(page > first_page)
971 Вызывает PA_DCHECK(page == reinterpret_cast<Page*>(slot_span) + slot_span->bucket->get_pages_per_slot_span())
```

<a id="sym-1987089"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_ref_count.h, строка 39 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Special-purpose atomic reference count class used by BackupRefPtrImpl.
The least significant bit of the count is reserved for tracking the liveness
state of an allocation: it's set when the allocation is created and cleared
on free(). So the count can be:

1 for an allocation that is just returned from Alloc()
2 * k + 1 for a "live" allocation with k references
2 * k for an allocation with k dangling references after Free()

This protects against double-free's, as we check whether the reference count
is odd in |ReleaseFromAllocator()|, and if not we have a double-free.
```

<a id="sym-1987090"></a>

## partition_alloc::internal::RecordAllocOrFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_root.h, строка 114 · prototype

```
void partition_alloc::internal::RecordAllocOrFree(uintptr_t addr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987091"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_root.h, строка 124 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987092"></a>

## partition_alloc::PartitionOptions::PartitionOptions

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_root.h, строка 200 · function

```
partition_alloc::PartitionOptions::PartitionOptions(AlignedAlloc aligned_alloc,ThreadCache thread_cache,Quarantine quarantine,Cookie cookie,BackupRefPtr backup_ref_ptr,BackupRefPtrZapping backup_ref_ptr_zapping,UseConfigurablePool use_configurable_pool)
```

AST · строки 200–213

```
207 Инициализирует — : aligned_alloc(aligned_alloc), thread_cache(thread_cache), quarantine(quarantine), cookie(cookie), backup_ref_ptr(backup_ref_ptr), backup_ref_ptr_zapping(backup_ref_ptr_zapping), use_configurable_pool(use_configurable_pool)
213 Пустое тело функции.
```

<a id="sym-1987093"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_root.h, строка 227 · function

```
struct:PA_ALIGNAS (64) partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Never instantiate a PartitionRoot directly, instead use
PartitionAllocator.
```

<a id="sym-1987094"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_stats.h, строка 105 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Interface that is passed to PartitionDumpStats and
PartitionDumpStats for using the memory statistics.
```

<a id="sym-1987095"></a>

## partition_alloc::NormalBucketPartitionTagPointer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 35 · function

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::NormalBucketPartitionTagPointer(uintptr_t addr)
```

Границы Ctags · строки 35–48

```
36 Объявляет — uintptr_t bitmap_base = internal::SuperPageTagBitmapAddr(addr & internal::kSuperPageBaseMask);
38 Объявляет — const size_t bitmap_end_offset = internal::PartitionPageSize() + internal::ReservedTagBitmapSize();
40 Вызывает PA_DCHECK((addr & internal::kSuperPageOffsetMask) >= bitmap_end_offset)
41 Объявляет — uintptr_t offset_in_super_page = (addr & internal::kSuperPageOffsetMask) - bitmap_end_offset;
43 Объявляет — size_t offset_in_bitmap = offset_in_super_page >> internal::tag_bitmap::kBytesPerPartitionTagShift << internal::tag_bitmap::kPartitionTagSizeShift;
47 Возвращает reinterpret_cast<PartitionTag*>(bitmap_base + offset_in_bitmap)
```

<a id="sym-1987096"></a>

## partition_alloc::DirectMapPartitionTagPointer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 50 · function

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::DirectMapPartitionTagPointer(uintptr_t addr)
```

Границы Ctags · строки 50–57

```
51 Объявляет — uintptr_t first_super_page = internal::GetDirectMapReservationStart(addr);
52 Операция — PA_DCHECK(first_super_page) << "not managed by a direct map: " << addr
53 Объявляет — auto* subsequent_page_metadata = GetSubsequentPageMetadata( internal::PartitionSuperPageToMetadataArea<internal::ThreadSafe>( first_super_page));
56 Возвращает &subsequent_page_metadata->direct_map_tag
```

<a id="sym-1987097"></a>

## partition_alloc::PartitionTagPointer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 59 · function

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::PartitionTagPointer(uintptr_t addr)
```

Границы Ctags · строки 59–65

```
61 Если (PA_UNLIKELY(internal::IsManagedByDirectMap(addr)))
62   Возвращает DirectMapPartitionTagPointer(addr)
64 Возвращает NormalBucketPartitionTagPointer(addr)
```

<a id="sym-1987098"></a>

## partition_alloc::PartitionTagPointer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 67 · function

```
PA_ALWAYS_INLINE PartitionTag * partition_alloc::PartitionTagPointer(const void * ptr)
```

Границы Ctags · строки 67–72

```
71 Возвращает PartitionTagPointer(UntagPtr(ptr))
```

<a id="sym-1987099"></a>

## partition_alloc::internal::DirectMapPartitionTagSetValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 76 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::DirectMapPartitionTagSetValue(uintptr_t addr,PartitionTag value)
```

AST · строки 76–79

```
78 Записывает в *DirectMapPartitionTagPointer(addr) значение value
```

<a id="sym-1987100"></a>

## partition_alloc::internal::NormalBucketPartitionTagSetValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 81 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::NormalBucketPartitionTagSetValue(uintptr_t slot_start,size_t size,PartitionTag value)
```

AST · строки 81–94

```
84 Вызывает PA_DCHECK((size % tag_bitmap::kBytesPerPartitionTag) == 0)
85 Вызывает PA_DCHECK((slot_start % tag_bitmap::kBytesPerPartitionTag) == 0)
86 Объявляет — size_t tag_count = size >> tag_bitmap::kBytesPerPartitionTagShift;
87 Объявляет — PartitionTag* tag_ptr = NormalBucketPartitionTagPointer(slot_start);
88 Если (sizeof(PartitionTag) == 1)
89   Вызывает memset(tag_ptr, value, tag_count)
90 Иначе
91   Цикл с условием — while (tag_count-- > 0)
92     Записывает в *tag_ptr++ значение value
```

<a id="sym-1987101"></a>

## partition_alloc::internal::PartitionTagGetValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 96 · function

```
PA_ALWAYS_INLINE PartitionTag partition_alloc::internal::PartitionTagGetValue(void * ptr)
```

AST · строки 96–98

```
97 Возвращает *PartitionTagPointer(ptr)
```

<a id="sym-1987102"></a>

## partition_alloc::internal::PartitionTagIncrementValue

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag.h, строка 100 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionTagIncrementValue(uintptr_t slot_start,size_t size)
```

AST · строки 100–118

```
102 Объявляет — PartitionTag tag = *PartitionTagPointer(slot_start);
103 Объявляет — PartitionTag new_tag = tag;
104 Операция — ++new_tag
105 Обновляет new_tag операцией += с !new_tag
106 Ветка препроцессора — #if BUILDFLAG(PA_DCHECK_IS_ON)
107   Вызывает PA_DCHECK(internal::IsManagedByNormalBuckets(slot_start))
110   Объявляет — size_t tag_count = size >> tag_bitmap::kBytesPerPartitionTagShift;
111   Объявляет — PartitionTag* tag_ptr = PartitionTagPointer(slot_start);
112   Цикл с условием — while (tag_count-- > 0)
113     Вызывает PA_DCHECK(tag == *tag_ptr)
114     Операция — tag_ptr++
117 Вызывает NormalBucketPartitionTagSetValue(slot_start, size, new_tag)
```

<a id="sym-1987103"></a>

## partition_alloc::internal::tag_bitmap::CeilCountOfUnits

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 50 · function

```
size_t partition_alloc::internal::tag_bitmap::CeilCountOfUnits(size_t size,size_t unit_size)
```

AST · строки 50–52

```
51 Возвращает (size + unit_size - 1) / unit_size
```

<a id="sym-1987104"></a>

## partition_alloc::internal::NumPartitionPagesPerTagBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 74 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::NumPartitionPagesPerTagBitmap()
```

AST · строки 74–78

```
75 Возвращает tag_bitmap::CeilCountOfUnits( kSuperPageSize / PartitionPageSize() - 2, tag_bitmap::kBytesPerPartitionTagRatio + 1)
```

<a id="sym-1987105"></a>

## partition_alloc::internal::NumSystemPagesPerTagBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 85 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::NumSystemPagesPerTagBitmap()
```

AST · строки 85–90

```
86 Возвращает tag_bitmap::CeilCountOfUnits( kSuperPageSize / SystemPageSize() - 2 * PartitionPageSize() / SystemPageSize(), tag_bitmap::kBytesPerPartitionTagRatio + 1)
```

<a id="sym-1987106"></a>

## partition_alloc::internal::ActualTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 93 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::ActualTagBitmapSize()
```

AST · строки 93–95

```
94 Возвращает NumSystemPagesPerTagBitmap() * SystemPageSize()
```

<a id="sym-1987107"></a>

## partition_alloc::internal::ReservedTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 99 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::ReservedTagBitmapSize()
```

AST · строки 99–101

```
100 Возвращает PartitionPageSize() * NumPartitionPagesPerTagBitmap()
```

<a id="sym-1987108"></a>

## partition_alloc::internal::ActualTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 104 · prototype

```
static_assert (<=ReservedTagBitmapSize (),"kActualTagBitmapSize should be smaller than or equal to ""kReservedTagBitmapSize.") partition_alloc::internal::ActualTagBitmapSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987109"></a>

## partition_alloc::internal::ReservedTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 107 · prototype

```
static_assert (-ActualTagBitmapSize ()<PartitionPageSize (),"Unused space in the tag bitmap should be smaller than ""PartitionPageSize()") partition_alloc::internal::ReservedTagBitmapSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987110"></a>

## partition_alloc::internal::SlotSpansSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 116 · function

```
PAGE_ALLOCATOR_CONSTANTS_DECLARE_CONSTEXPR PA_ALWAYS_INLINE size_t partition_alloc::internal::SlotSpansSize()
```

AST · строки 116–118

```
117 Возвращает kSuperPageSize - 2 * PartitionPageSize() - ReservedTagBitmapSize()
```

<a id="sym-1987111"></a>

## partition_alloc::internal::ActualTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 120 · prototype

```
static_assert (* tag_bitmap::kBytesPerPartitionTagRatio>=SlotSpansSize (),"bitmap is large enough to cover slot spans") partition_alloc::internal::ActualTagBitmapSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987112"></a>

## partition_alloc::internal::ActualTagBitmapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tag_bitmap.h, строка 123 · prototype

```
static_assert ((-PartitionPageSize ())* tag_bitmap::kBytesPerPartitionTagRatio<SlotSpansSize (),"any smaller bitmap wouldn't suffice to cover slots spans") partition_alloc::internal::ActualTagBitmapSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987113"></a>

## partition_alloc::internal::__anon2c8615ea0111::FastTlsGet

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tls.h, строка 37 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::__anon2c8615ea0111::FastTlsGet(PartitionTlsKey index)
```

AST · строки 37–62

```
55 Объявляет — intptr_t result;
56 Операция — static_assert(sizeof index <= sizeof(intptr_t));
57 Операция — asm("movq %%gs:(,%1,8), %0;" : "=r"(result) : "r"(static_cast<intptr_t>(index)))
61 Возвращает reinterpret_cast<void*>(result)
```

<a id="sym-1987114"></a>

## partition_alloc::internal::PartitionTlsCreate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tls.h, строка 67 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::PartitionTlsCreate(PartitionTlsKey * key,void (* destructor)(void *))
```

AST · строки 67–70

```
69 Возвращает !pthread_key_create(key, destructor)
```

<a id="sym-1987115"></a>

## partition_alloc::internal::PartitionTlsGet

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tls.h, строка 72 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::PartitionTlsGet(PartitionTlsKey key)
```

AST · строки 72–79

```
73 Ветка препроцессора — #if BUILDFLAG(IS_MAC) && defined(ARCH_CPU_X86_64)
74   Вызывает PA_DCHECK(pthread_getspecific(key) == FastTlsGet(key))
75   Возвращает FastTlsGet(key)
76   Ветка препроцессора — #else
77     Возвращает pthread_getspecific(key)
```

<a id="sym-1987116"></a>

## partition_alloc::internal::PartitionTlsSet

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/partition_tls.h, строка 81 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::PartitionTlsSet(PartitionTlsKey key,void * value)
```

AST · строки 81–84

```
82 Объявляет — int ret = pthread_setspecific(key, value);
83 Вызывает PA_DCHECK(!ret)
```

<a id="sym-1987117"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/random.h, строка 20 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns a random value. The generator's internal state is initialized with
`base::RandUint64` which is very unpredictable, but which is expensive due to
the need to call into the kernel. Therefore this generator uses a fast,
entirely user-space function after initialization.
```

<a id="sym-1987118"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/random.h, строка 27 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Sets the seed for the random number generator to a known value, to cause the
RNG to generate a predictable sequence of outputs. May be called multiple
times.
```

<a id="sym-1987119"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/reservation_offset_table.h, строка 67 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
The main purpose of the reservation offset table is to easily locate the
direct map reservation start address for any given address. There is one
entry in the table for each super page.

When PartitionAlloc reserves an address region it is always aligned to
super page boundary. However, in 32-bit mode, the size may not be aligned
super-page-aligned, so it may look like this:
|<--------- actual reservation size --------->|
+----------+----------+-----+-----------+-----+ - - - +
|SuperPage0|SuperPage1| ... |SuperPage K|SuperPage K+1|
+----------+----------+-----+-----------+-----+ - - -.+
|<-X->|<-Y*)->|

The table entries for reserved super pages say how many pages away from the
reservation the super page is:
+----------+----------+-----+-----------+-------------+
|Entry for |Entry for | ... |Entry for  |Entry for    |
|SuperPage0|SuperPage1|     |SuperPage K|SuperPage K+1|
+----------+----------+-----+-----------+-------------+
|     0    |    1     | ... |     K     |   K + 1     |
+----------+----------+-----+-----------+-------------+

For an address Z, the reservation start can be found using this formula:
((Z >> kSuperPageShift) - (the entry for Z)) << kSuperPageShift

kOffsetTagNotAllocated is a special tag denoting that the super page isn't
allocated by PartitionAlloc and kOffsetTagNormalBuckets denotes that it is
used for a normal-bucket allocation, not for a direct-map allocation.

*) In 32-bit mode, Y is not used by PartitionAlloc, and cannot be used
until X is unreserved, because PartitionAlloc always uses kSuperPageSize
alignment when reserving address spaces. One can use check "is in pool?"
to further determine which part of the super page is used by
PartitionAlloc. This isn't a problem in 64-bit mode, where allocation
granularity is kSuperPageSize.
```

<a id="sym-1987120"></a>

## partition_alloc::internal::ReverseFourBytes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/reverse_bytes.h, строка 19 · function

```
uint32_t partition_alloc::internal::ReverseFourBytes(uint32_t value)
```

AST · строки 19–26

```
20 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
21   Возвращает value >> 24 | (value >> 8 & 0xff00) | (value & 0xff00) << 8 | value << 24
23   Ветка препроцессора — #else
24     Возвращает __builtin_bswap32(value)
```

<a id="sym-1987121"></a>

## partition_alloc::internal::ReverseEightBytes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/reverse_bytes.h, строка 28 · function

```
uint64_t partition_alloc::internal::ReverseEightBytes(uint64_t value)
```

AST · строки 28–37

```
29 Ветка препроцессора — #if defined(COMPILER_MSVC) && !defined(__clang__)
30   Возвращает value >> 56 | (value >> 40 & 0xff00) | (value >> 24 & 0xff0000) | (value >> 8 & 0xff000000) | (value & 0xff000000) << 8 | (value & 0xff0000) << 24 | (value & 0xff00) << 40 | (value & 0xff) << 56
34   Ветка препроцессора — #else
35     Возвращает __builtin_bswap64(value)
```

<a id="sym-1987122"></a>

## partition_alloc::internal::ReverseBytes

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/reverse_bytes.h, строка 39 · function

```
uintptr_t partition_alloc::internal::ReverseBytes(uintptr_t value)
```

AST · строки 39–44

```
40 Если (sizeof(uintptr_t) == 4)
41   Возвращает ReverseFourBytes(static_cast<uint32_t>(value))
43 Возвращает ReverseEightBytes(static_cast<uint64_t>(value))
```

<a id="sym-1987123"></a>

## allocator_shim::InitializeDefaultDispatchToMacAllocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 20 · prototype

```
void allocator_shim::InitializeDefaultDispatchToMacAllocator()
```

Комментарий исходника

```
This initializes AllocatorDispatch::default_dispatch by saving pointers to
the functions in the current default malloc zone. This must be called before
the default malloc zone is changed to have its intended effect.
```

<a id="sym-1987124"></a>

## allocator_shim::StoreFunctionsForDefaultZone

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 23 · prototype

```
void allocator_shim::StoreFunctionsForDefaultZone()
```

Комментарий исходника

```
Saves the function pointers currently used by the default zone.
```

<a id="sym-1987125"></a>

## allocator_shim::StoreFunctionsForAllZones

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 26 · prototype

```
void allocator_shim::StoreFunctionsForAllZones()
```

Комментарий исходника

```
Same as StoreFunctionsForDefaultZone, but for all malloc zones.
```

<a id="sym-1987126"></a>

## allocator_shim::ReplaceFunctionsForStoredZones

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 30 · prototype

```
void allocator_shim::ReplaceFunctionsForStoredZones(const MallocZoneFunctions * functions)
```

Комментарий исходника

```
For all malloc zones that have been stored, replace their functions with
|functions|.
```

<a id="sym-1987127"></a>

## allocator_shim::UncheckedMallocMac

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 35 · prototype

```
bool allocator_shim::UncheckedMallocMac(size_t size,void ** result)
```

Комментарий исходника

```
Calls the original implementation of malloc/calloc prior to interception.
```

<a id="sym-1987128"></a>

## allocator_shim::UncheckedCallocMac

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 36 · prototype

```
bool allocator_shim::UncheckedCallocMac(size_t num_items,size_t size,void ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987129"></a>

## allocator_shim::InterceptAllocationsMac

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 42 · prototype

```
BASE_EXPORT void allocator_shim::InterceptAllocationsMac()
```

Комментарий исходника

```
Intercepts calls to default and purgeable malloc zones. Intercepts Core
Foundation and Objective-C allocations.
Has no effect on the default malloc zone if the allocator shim already
performs that interception.
```

<a id="sym-1987130"></a>

## allocator_shim::UninterceptMallocZonesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 46 · prototype

```
BASE_EXPORT void allocator_shim::UninterceptMallocZonesForTesting()
```

Комментарий исходника

```
Updates all malloc zones to use their original functions.
Also calls ClearAllMallocZonesForTesting.
```

<a id="sym-1987131"></a>

## allocator_shim::AreMallocZonesIntercepted

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 50 · prototype

```
bool allocator_shim::AreMallocZonesIntercepted()
```

Комментарий исходника

```
Returns true if allocations are successfully being intercepted for all malloc
zones.
```

<a id="sym-1987132"></a>

## allocator_shim::PeriodicallyShimNewMallocZones

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 54 · prototype

```
BASE_EXPORT void allocator_shim::PeriodicallyShimNewMallocZones()
```

Комментарий исходника

```
Periodically checks for, and shims new malloc zones. Stops checking after 1
minute.
```

<a id="sym-1987133"></a>

## allocator_shim::ShimNewMallocZones

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 57 · prototype

```
BASE_EXPORT void allocator_shim::ShimNewMallocZones()
```

Комментарий исходника

```
Exposed for testing.
```

<a id="sym-1987134"></a>

## allocator_shim::ReplaceZoneFunctions

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_interception_mac.h, строка 58 · prototype

```
BASE_EXPORT void allocator_shim::ReplaceZoneFunctions(ChromeMallocZone * zone,const MallocZoneFunctions * functions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987135"></a>

## allocator_shim::SetCallNewHandlerOnMallocFailure

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 137 · prototype

```
BASE_EXPORT void allocator_shim::SetCallNewHandlerOnMallocFailure(bool value)
```

Комментарий исходника

```
When true makes malloc behave like new, w.r.t calling the new_handler if
the allocation fails (see set_new_mode() in Windows).
```

<a id="sym-1987136"></a>

## allocator_shim::UncheckedAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 141 · prototype

```
BASE_EXPORT void * allocator_shim::UncheckedAlloc(size_t size)
```

Комментарий исходника

```
Allocates |size| bytes or returns nullptr. It does NOT call the new_handler,
regardless of SetCallNewHandlerOnMallocFailure().
```

<a id="sym-1987137"></a>

## allocator_shim::UncheckedFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 144 · prototype

```
BASE_EXPORT void allocator_shim::UncheckedFree(void * ptr)
```

Комментарий исходника

```
Frees memory allocated with UncheckedAlloc().
```

<a id="sym-1987138"></a>

## allocator_shim::InsertAllocatorDispatch

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 150 · prototype

```
BASE_EXPORT void allocator_shim::InsertAllocatorDispatch(AllocatorDispatch * dispatch)
```

Комментарий исходника

```
Inserts |dispatch| in front of the allocator chain. This method is
thread-safe w.r.t concurrent invocations of InsertAllocatorDispatch().
The callers have responsibility for inserting a single dispatch no more
than once.
```

<a id="sym-1987139"></a>

## allocator_shim::RemoveAllocatorDispatchForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 155 · prototype

```
BASE_EXPORT void allocator_shim::RemoveAllocatorDispatchForTesting(AllocatorDispatch * dispatch)
```

Комментарий исходника

```
Test-only. Rationale: (1) lack of use cases; (2) dealing safely with a
removal of arbitrary elements from a singly linked list would require a lock
in malloc(), which we really don't want.
```

<a id="sym-1987140"></a>

## allocator_shim::ConfigurePartitionAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 162 · prototype

```
BASE_EXPORT void allocator_shim::ConfigurePartitionAlloc()
```

Комментарий исходника

```
Configures the allocator for the caller's allocation domain. Allocations that
take place prior to this configuration step will succeed, but will not
benefit from its one-time mitigations. As such, this function must be called
as early as possible during startup.
```

<a id="sym-1987141"></a>

## allocator_shim::InitializeDefaultAllocatorPartitionRoot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 167 · prototype

```
void allocator_shim::InitializeDefaultAllocatorPartitionRoot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987142"></a>

## allocator_shim::InitializeAllocatorShim

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 170 · prototype

```
BASE_EXPORT void allocator_shim::InitializeAllocatorShim()
```

Комментарий исходника

```
On macOS, the allocator shim needs to be turned on during runtime.
```

<a id="sym-1987143"></a>

## allocator_shim::EnablePartitionAllocMemoryReclaimer

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 174 · prototype

```
BASE_EXPORT void allocator_shim::EnablePartitionAllocMemoryReclaimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987144"></a>

## allocator_shim::ConfigurePartitions

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 187 · prototype

```
BASE_EXPORT void allocator_shim::ConfigurePartitions(EnableBrp enable_brp,EnableBrpZapping enable_brp_zapping,SplitMainPartition split_main_partition,UseDedicatedAlignedPartition use_dedicated_aligned_partition,AlternateBucketDistribution use_alternate_bucket_distribution)
```

Комментарий исходника

```
If |thread_cache_on_non_quarantinable_partition| is specified, the
thread-cache will be enabled on the non-quarantinable partition. The
thread-cache on the main (malloc) partition will be disabled.
```

<a id="sym-1987145"></a>

## allocator_shim::EnablePCScan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim.h, строка 195 · prototype

```
BASE_EXPORT void allocator_shim::EnablePCScan(partition_alloc::internal::PCScan::InitConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987146"></a>

## allocator_shim::internal::PartitionAllocSetCallNewHandlerOnMallocFailure

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 14 · prototype

```
void allocator_shim::internal::PartitionAllocSetCallNewHandlerOnMallocFailure(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987147"></a>

## allocator_shim::internal::PartitionAllocMalloc::Allocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 18 · prototype

```
partition_alloc::ThreadSafePartitionRoot * allocator_shim::internal::PartitionAllocMalloc::Allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987148"></a>

## allocator_shim::internal::PartitionAllocMalloc::OriginalAllocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 20 · prototype

```
partition_alloc::ThreadSafePartitionRoot * allocator_shim::internal::PartitionAllocMalloc::OriginalAllocator()
```

Комментарий исходника

```
May return |nullptr|, will never return the same pointer as |Allocator()|.
```

<a id="sym-1987149"></a>

## allocator_shim::internal::PartitionAllocMalloc::AlignedAllocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 22 · prototype

```
partition_alloc::ThreadSafePartitionRoot * allocator_shim::internal::PartitionAllocMalloc::AlignedAllocator()
```

Комментарий исходника

```
May return the same pointer as |Allocator()|.
```

<a id="sym-1987150"></a>

## allocator_shim::internal::PartitionMalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 25 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionMalloc(const AllocatorDispatch *,size_t size,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987151"></a>

## allocator_shim::internal::PartitionMallocUnchecked

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 29 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionMallocUnchecked(const AllocatorDispatch *,size_t size,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987152"></a>

## allocator_shim::internal::PartitionCalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 33 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionCalloc(const AllocatorDispatch *,size_t n,size_t size,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987153"></a>

## allocator_shim::internal::PartitionMemalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 38 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionMemalign(const AllocatorDispatch *,size_t alignment,size_t size,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987154"></a>

## allocator_shim::internal::PartitionAlignedAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 43 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionAlignedAlloc(const AllocatorDispatch * dispatch,size_t size,size_t alignment,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987155"></a>

## allocator_shim::internal::PartitionAlignedRealloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 48 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionAlignedRealloc(const AllocatorDispatch * dispatch,void * address,size_t size,size_t alignment,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987156"></a>

## allocator_shim::internal::PartitionRealloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 54 · prototype

```
BASE_EXPORT void * allocator_shim::internal::PartitionRealloc(const AllocatorDispatch *,void * address,size_t size,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987157"></a>

## allocator_shim::internal::PartitionFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 59 · prototype

```
BASE_EXPORT void allocator_shim::internal::PartitionFree(const AllocatorDispatch *,void * object,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987158"></a>

## allocator_shim::internal::PartitionGetSizeEstimate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_default_dispatch_to_partition_alloc.h, строка 63 · prototype

```
BASE_EXPORT size_t allocator_shim::internal::PartitionGetSizeEstimate(const AllocatorDispatch *,void * address,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987159"></a>

## operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 34 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new(size_t size)
```

Возвращает результат ShimCppNew с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает ShimCppNew(size)
```

<a id="sym-1987160"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 38 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 38–40

```
39 Вызывает ShimCppDelete(p)
```

<a id="sym-1987161"></a>

## operator new[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 42 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new[](size_t size)
```

Возвращает результат ShimCppNew с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает ShimCppNew(size)
```

<a id="sym-1987162"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 46 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 46–48

```
47 Вызывает ShimCppDelete(p)
```

<a id="sym-1987163"></a>

## operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 50 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new(size_t size,const std::nothrow_t &)
```

Возвращает результат ShimCppNewNoThrow с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ShimCppNewNoThrow(size)
```

<a id="sym-1987164"></a>

## operator new[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 55 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new[](size_t size,const std::nothrow_t &)
```

Возвращает результат ShimCppNewNoThrow с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ShimCppNewNoThrow(size)
```

<a id="sym-1987165"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 60 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p,const std::nothrow_t &)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 60–63

```
62 Вызывает ShimCppDelete(p)
```

<a id="sym-1987166"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 65 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p,const std::nothrow_t &)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 65–68

```
67 Вызывает ShimCppDelete(p)
```

<a id="sym-1987167"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 70 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p,size_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 70–72

```
71 Вызывает ShimCppDelete(p)
```

<a id="sym-1987168"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 74 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p,size_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 74–76

```
75 Вызывает ShimCppDelete(p)
```

<a id="sym-1987169"></a>

## operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 78 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new(std::size_t size,std::align_val_t alignment)
```

AST · строки 78–81

```
80 Возвращает ShimCppAlignedNew(size, static_cast<size_t>(alignment))
```

<a id="sym-1987170"></a>

## operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 83 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new(std::size_t size,std::align_val_t alignment,const std::nothrow_t &)
```

AST · строки 83–87

```
86 Возвращает ShimCppAlignedNew(size, static_cast<size_t>(alignment))
```

<a id="sym-1987171"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 89 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p,std::align_val_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 89–92

```
91 Вызывает ShimCppDelete(p)
```

<a id="sym-1987172"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 94 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p,std::size_t size,std::align_val_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 94–98

```
97 Вызывает ShimCppDelete(p)
```

<a id="sym-1987173"></a>

## operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 100 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete(void * p,std::align_val_t,const std::nothrow_t &)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 100–104

```
103 Вызывает ShimCppDelete(p)
```

<a id="sym-1987174"></a>

## operator new[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 106 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new[](std::size_t size,std::align_val_t alignment)
```

AST · строки 106–109

```
108 Возвращает ShimCppAlignedNew(size, static_cast<size_t>(alignment))
```

<a id="sym-1987175"></a>

## operator new[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 111 · function

```
SHIM_CPP_SYMBOLS_EXPORT void * operator new[](std::size_t size,std::align_val_t alignment,const std::nothrow_t &)
```

AST · строки 111–115

```
114 Возвращает ShimCppAlignedNew(size, static_cast<size_t>(alignment))
```

<a id="sym-1987176"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 117 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p,std::align_val_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 117–120

```
119 Вызывает ShimCppDelete(p)
```

<a id="sym-1987177"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 122 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p,std::size_t size,std::align_val_t)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 122–126

```
125 Вызывает ShimCppDelete(p)
```

<a id="sym-1987178"></a>

## operator delete[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_cpp_symbols.h, строка 128 · function

```
SHIM_CPP_SYMBOLS_EXPORT void operator delete[](void * p,std::align_val_t,const std::nothrow_t &)
```

Передаёт управление ShimCppDelete с аргументами p. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 128–132

```
131 Вызывает ShimCppDelete(p)
```

<a id="sym-1987179"></a>

## __anon9f7d9cdd0111::GlibcMallocHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 43 · function

```
void * __anon9f7d9cdd0111::GlibcMallocHook(size_t size,const void * caller)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987180"></a>

## __anon9f7d9cdd0111::GlibcReallocHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 47 · function

```
void * __anon9f7d9cdd0111::GlibcReallocHook(void * ptr,size_t size,const void * caller)
```

Возвращает результат ShimRealloc с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает ShimRealloc(ptr, size, nullptr)
```

<a id="sym-1987181"></a>

## __anon9f7d9cdd0111::GlibcFreeHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 51 · function

```
void __anon9f7d9cdd0111::GlibcFreeHook(void * ptr,const void * caller)
```

Возвращает результат ShimFree с аргументами ptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает ShimFree(ptr, nullptr)
```

<a id="sym-1987182"></a>

## __anon9f7d9cdd0111::GlibcMemalignHook

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 55 · function

```
void * __anon9f7d9cdd0111::GlibcMemalignHook(size_t align,size_t size,const void * caller)
```

Возвращает результат ShimMemalign с аргументами align, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает ShimMemalign(align, size, nullptr)
```

<a id="sym-1987183"></a>

## __libc_malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 79 · function

```
SHIM_ALWAYS_EXPORT void * __libc_malloc(size_t size)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987184"></a>

## __libc_free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 83 · function

```
SHIM_ALWAYS_EXPORT void __libc_free(void * ptr)
```

Передаёт управление ShimFree с аргументами ptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает ShimFree(ptr, nullptr)
```

<a id="sym-1987185"></a>

## __libc_realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 87 · function

```
SHIM_ALWAYS_EXPORT void * __libc_realloc(void * ptr,size_t size)
```

Возвращает результат ShimRealloc с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает ShimRealloc(ptr, size, nullptr)
```

<a id="sym-1987186"></a>

## __libc_calloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 91 · function

```
SHIM_ALWAYS_EXPORT void * __libc_calloc(size_t n,size_t size)
```

Возвращает результат ShimCalloc с аргументами n, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает ShimCalloc(n, size, nullptr)
```

<a id="sym-1987187"></a>

## __libc_cfree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 95 · function

```
SHIM_ALWAYS_EXPORT void __libc_cfree(void * ptr)
```

Возвращает результат ShimFree с аргументами ptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает ShimFree(ptr, nullptr)
```

<a id="sym-1987188"></a>

## __libc_memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 99 · function

```
SHIM_ALWAYS_EXPORT void * __libc_memalign(size_t align,size_t s)
```

Возвращает результат ShimMemalign с аргументами align, s, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–101

```
100 Возвращает ShimMemalign(align, s, nullptr)
```

<a id="sym-1987189"></a>

## __libc_valloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 103 · function

```
SHIM_ALWAYS_EXPORT void * __libc_valloc(size_t size)
```

Возвращает результат ShimValloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает ShimValloc(size, nullptr)
```

<a id="sym-1987190"></a>

## __libc_pvalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 107 · function

```
SHIM_ALWAYS_EXPORT void * __libc_pvalloc(size_t size)
```

Возвращает результат ShimPvalloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает ShimPvalloc(size)
```

<a id="sym-1987191"></a>

## __posix_memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_glibc_weak_symbols.h, строка 111 · function

```
SHIM_ALWAYS_EXPORT int __posix_memalign(void ** r,size_t a,size_t s)
```

Возвращает результат ShimPosixMemalign с аргументами r, a, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает ShimPosixMemalign(r, a, s)
```

<a id="sym-1987192"></a>

## malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 36 · function

```
SHIM_ALWAYS_EXPORT void * malloc(size_t size)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987193"></a>

## free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 40 · function

```
SHIM_ALWAYS_EXPORT void free(void * ptr)
```

Передаёт управление ShimFree с аргументами ptr, nullptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 40–42

```
41 Вызывает ShimFree(ptr, nullptr)
```

<a id="sym-1987194"></a>

## realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 44 · function

```
SHIM_ALWAYS_EXPORT void * realloc(void * ptr,size_t size)
```

Возвращает результат ShimRealloc с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает ShimRealloc(ptr, size, nullptr)
```

<a id="sym-1987195"></a>

## calloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 48 · function

```
SHIM_ALWAYS_EXPORT void * calloc(size_t n,size_t size)
```

Возвращает результат ShimCalloc с аргументами n, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает ShimCalloc(n, size, nullptr)
```

<a id="sym-1987196"></a>

## cfree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 52 · function

```
SHIM_ALWAYS_EXPORT void cfree(void * ptr)
```

Передаёт управление ShimFree с аргументами ptr, nullptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 52–54

```
53 Вызывает ShimFree(ptr, nullptr)
```

<a id="sym-1987197"></a>

## memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 56 · function

```
SHIM_ALWAYS_EXPORT void * memalign(size_t align,size_t s)
```

Возвращает результат ShimMemalign с аргументами align, s, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает ShimMemalign(align, s, nullptr)
```

<a id="sym-1987198"></a>

## aligned_alloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 60 · function

```
SHIM_ALWAYS_EXPORT void * aligned_alloc(size_t align,size_t s)
```

Возвращает результат ShimMemalign с аргументами align, s, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает ShimMemalign(align, s, nullptr)
```

<a id="sym-1987199"></a>

## valloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 64 · function

```
SHIM_ALWAYS_EXPORT void * valloc(size_t size)
```

Возвращает результат ShimValloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает ShimValloc(size, nullptr)
```

<a id="sym-1987200"></a>

## pvalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 68 · function

```
SHIM_ALWAYS_EXPORT void * pvalloc(size_t size)
```

Возвращает результат ShimPvalloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает ShimPvalloc(size)
```

<a id="sym-1987201"></a>

## posix_memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 72 · function

```
SHIM_ALWAYS_EXPORT int posix_memalign(void ** r,size_t a,size_t s)
```

Возвращает результат ShimPosixMemalign с аргументами r, a, s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–74

```
73 Возвращает ShimPosixMemalign(r, a, s)
```

<a id="sym-1987202"></a>

## malloc_size

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 76 · function

```
SHIM_ALWAYS_EXPORT size_t malloc_size(const void * address)
```

Возвращает результат ShimGetSizeEstimate с аргументами address, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–78

```
77 Возвращает ShimGetSizeEstimate(address, nullptr)
```

<a id="sym-1987203"></a>

## malloc_usable_size

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_libc_symbols.h, строка 80 · function

```
SHIM_ALWAYS_EXPORT size_t malloc_usable_size(void * address)
```

Возвращает результат ShimGetSizeEstimate с аргументами address, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–82

```
81 Возвращает ShimGetSizeEstimate(address, nullptr)
```

<a id="sym-1987204"></a>

## __wrap_calloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 25 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_calloc(size_t n,size_t size)
```

Возвращает результат ShimCalloc с аргументами n, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает ShimCalloc(n, size, nullptr)
```

<a id="sym-1987205"></a>

## __wrap_free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 29 · function

```
SHIM_ALWAYS_EXPORT void __wrap_free(void * ptr)
```

Передаёт управление ShimFree с аргументами ptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 29–31

```
30 Вызывает ShimFree(ptr, nullptr)
```

<a id="sym-1987206"></a>

## __wrap_malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 33 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_malloc(size_t size)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987207"></a>

## __wrap_memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 37 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_memalign(size_t align,size_t size)
```

Возвращает результат ShimMemalign с аргументами align, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает ShimMemalign(align, size, nullptr)
```

<a id="sym-1987208"></a>

## __wrap_posix_memalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 41 · function

```
SHIM_ALWAYS_EXPORT int __wrap_posix_memalign(void ** res,size_t align,size_t size)
```

Возвращает результат ShimPosixMemalign с аргументами res, align, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–45

```
44 Возвращает ShimPosixMemalign(res, align, size)
```

<a id="sym-1987209"></a>

## __wrap_pvalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 47 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_pvalloc(size_t size)
```

Возвращает результат ShimPvalloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает ShimPvalloc(size)
```

<a id="sym-1987210"></a>

## __wrap_realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 51 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_realloc(void * address,size_t size)
```

Возвращает результат ShimRealloc с аргументами address, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает ShimRealloc(address, size, nullptr)
```

<a id="sym-1987211"></a>

## __wrap_valloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 55 · function

```
SHIM_ALWAYS_EXPORT void * __wrap_valloc(size_t size)
```

Возвращает результат ShimValloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–57

```
56 Возвращает ShimValloc(size, nullptr)
```

<a id="sym-1987212"></a>

## __wrap_malloc_usable_size

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 59 · function

```
SHIM_ALWAYS_EXPORT size_t __wrap_malloc_usable_size(void * address)
```

Возвращает результат ShimGetSizeEstimate с аргументами address, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает ShimGetSizeEstimate(address, nullptr)
```

<a id="sym-1987213"></a>

## __wrap_strdup

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 66 · prototype

```
char * __wrap_strdup(const char * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1988.md#sym-1987215) · [строка 116](symbols-1988.md#sym-1987219)

<a id="sym-1987214"></a>

## __real_realpath

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 70 · prototype

```
char * __real_realpath(const char * path,char * resolved_path)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-1988.md#sym-1987215)

<a id="sym-1987215"></a>

## __wrap_realpath

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 72 · function

```
SHIM_ALWAYS_EXPORT char * __wrap_realpath(const char * path,char * resolved_path)
```

AST · строки 72–81

```
74 Если (resolved_path)
75   Возвращает __real_realpath(path, resolved_path)
77 Объявляет — char buffer[kPathMaxSize];
78 Если (!__real_realpath(path, buffer))
79   Возвращает nullptr
80 Возвращает __wrap_strdup(buffer)
```

<a id="sym-1987216"></a>

## __wrap_strdup

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 85 · function

```
SHIM_ALWAYS_EXPORT char * __wrap_strdup(const char * str)
```

AST · строки 85–91

```
86 Объявляет — std::size_t length = std::strlen(str) + 1;
87 Объявляет — void* buffer = ShimMalloc(length, nullptr);
88 Если (!buffer)
89   Возвращает nullptr
90 Возвращает reinterpret_cast<char*>(std::memcpy(buffer, str, length))
```

<a id="sym-1987217"></a>

## __wrap_strndup

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 93 · function

```
SHIM_ALWAYS_EXPORT char * __wrap_strndup(const char * str,size_t n)
```

AST · строки 93–101

```
94 Объявляет — std::size_t length = std::min(std::strlen(str), n);
95 Объявляет — char* buffer = reinterpret_cast<char*>(ShimMalloc(length + 1, nullptr));
96 Если (!buffer)
97   Возвращает nullptr
98 Вызывает std::memcpy(buffer, str, length)
99 Записывает в buffer[length] значение '\0'
100 Возвращает buffer
```

<a id="sym-1987218"></a>

## __real_getcwd

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 105 · prototype

```
char * __real_getcwd(char * buffer,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 109](symbols-1988.md#sym-1987219)

<a id="sym-1987219"></a>

## __wrap_getcwd

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 107 · function

```
SHIM_ALWAYS_EXPORT char * __wrap_getcwd(char * buffer,size_t size)
```

AST · строки 107–117

```
108 Если (buffer)
109   Возвращает __real_getcwd(buffer, size)
111 Если (!size)
112   Записывает в size значение kPathMaxSize
113 Объявляет — char local_buffer[size];
114 Если (!__real_getcwd(local_buffer, size))
115   Возвращает nullptr
116 Возвращает __wrap_strdup(local_buffer)
```

<a id="sym-1987220"></a>

## __wrap_vasprintf

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 123 · function

```
SHIM_ALWAYS_EXPORT int __wrap_vasprintf(char ** strp,const char * fmt,va_list va_args)
```

AST · строки 123–146

```
126 Объявляет — constexpr int kInitialSize = 128;
127 Записывает в *strp значение static_cast<char*>( malloc(kInitialSize))
130 Объявляет — int actual_size = vsnprintf(*strp, kInitialSize, fmt, va_args);
131 Если (actual_size < 0)
132   Возвращает actual_size
133 Записывает в *strp значение static_cast<char*>(realloc(*strp, static_cast<size_t>(actual_size + 1)))
142 Если (actual_size >= kInitialSize)
143   Возвращает vsnprintf(*strp, static_cast<size_t>(actual_size + 1), fmt, va_args)
145 Возвращает actual_size
```

<a id="sym-1987221"></a>

## __wrap_asprintf

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_linker_wrapped_symbols.h, строка 148 · function

```
SHIM_ALWAYS_EXPORT int __wrap_asprintf(char ** strp,const char * fmt,...)
```

AST · строки 148–154

```
149 Объявляет — va_list va_args;
150 Вызывает va_start(va_args, fmt)
151 Объявляет — int retval = vasprintf(strp, fmt, va_args);
152 Вызывает va_end(va_args)
153 Возвращает retval
```

<a id="sym-1987222"></a>

## partition_alloc::PartitionAllocMallocHookOnBeforeForkInParent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 28 · prototype

```
void partition_alloc::PartitionAllocMallocHookOnBeforeForkInParent()
```

Комментарий исходника

```
Defined in base/allocator/partition_allocator/partition_root.cc
```

<a id="sym-1987223"></a>

## partition_alloc::PartitionAllocMallocHookOnAfterForkInParent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 29 · prototype

```
void partition_alloc::PartitionAllocMallocHookOnAfterForkInParent()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 79](symbols-1988.md#sym-1987231)

<a id="sym-1987224"></a>

## partition_alloc::PartitionAllocMallocHookOnAfterForkInChild

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 30 · prototype

```
void partition_alloc::PartitionAllocMallocHookOnAfterForkInChild()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1988.md#sym-1987237)

<a id="sym-1987225"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionEnumerator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 40 · function

```
kern_return_t allocator_shim::__anon65e2d7bd0111::MallocIntrospectionEnumerator(task_t task,void *,unsigned type_mask,vm_address_t zone_address,memory_reader_t reader,vm_range_recorder_t recorder)
```

AST · строки 40–49

```
48 Возвращает KERN_FAILURE
```

<a id="sym-1987226"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionGoodSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 51 · function

```
size_t allocator_shim::__anon65e2d7bd0111::MallocIntrospectionGoodSize(malloc_zone_t * zone,size_t size)
```

Возвращает результат partition_alloc::internal::base::bits::AlignUp с аргументами  size, partition_alloc::internal::kAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
52 Возвращает partition_alloc::internal::base::bits::AlignUp( size, partition_alloc::internal::kAlignment)
```

<a id="sym-1987227"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionCheck

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 56 · function

```
boolean_t allocator_shim::__anon65e2d7bd0111::MallocIntrospectionCheck(malloc_zone_t * zone)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–60

```
59 Возвращает true
```

<a id="sym-1987228"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionPrint

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 62 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionPrint(malloc_zone_t * zone,boolean_t verbose)
```

AST · строки 62–65

```
62 Пустое тело функции.
```

<a id="sym-1987229"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionLog

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 67 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionLog(malloc_zone_t * zone,void * address)
```

AST · строки 67–70

```
67 Пустое тело функции.
```

<a id="sym-1987230"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionForceLock

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 72 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionForceLock(malloc_zone_t * zone)
```

Передаёт управление partition_alloc::PartitionAllocMallocHookOnBeforeForkInParent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает partition_alloc::PartitionAllocMallocHookOnBeforeForkInParent()
```

<a id="sym-1987231"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionForceUnlock

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 77 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionForceUnlock(malloc_zone_t * zone)
```

Передаёт управление partition_alloc::PartitionAllocMallocHookOnAfterForkInParent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает partition_alloc::PartitionAllocMallocHookOnAfterForkInParent()
```

<a id="sym-1987232"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionStatistics

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 82 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionStatistics(malloc_zone_t * zone,malloc_statistics_t * stats)
```

AST · строки 82–90

```
86 Записывает в stats->blocks_in_use значение 0
87 Записывает в stats->size_in_use значение 0
88 Записывает в stats->max_size_in_use значение 0
89 Записывает в stats->size_allocated значение 0
```

<a id="sym-1987233"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionZoneLocked

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 92 · function

```
boolean_t allocator_shim::__anon65e2d7bd0111::MallocIntrospectionZoneLocked(malloc_zone_t * zone)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–96

```
95 Возвращает false
```

<a id="sym-1987234"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionEnableDischargeChecking

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 98 · function

```
boolean_t allocator_shim::__anon65e2d7bd0111::MallocIntrospectionEnableDischargeChecking(malloc_zone_t * zone)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-1987235"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionDisableDischargeChecking

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 103 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionDisableDischargeChecking(malloc_zone_t * zone)
```

AST · строки 103–105

```
103 Пустое тело функции.
```

<a id="sym-1987236"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionDischarge

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 107 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionDischarge(malloc_zone_t * zone,void * memory)
```

AST · строки 107–109

```
107 Пустое тело функции.
```

<a id="sym-1987237"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionReinitLock

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 117 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionReinitLock(malloc_zone_t * zone)
```

Передаёт управление partition_alloc::PartitionAllocMallocHookOnAfterForkInChild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает partition_alloc::PartitionAllocMallocHookOnAfterForkInChild()
```

<a id="sym-1987238"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionPrintTask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 122 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionPrintTask(task_t task,unsigned level,vm_address_t zone_address,memory_reader_t reader,print_task_printer_t printer)
```

AST · строки 122–130

```
126 Пустое тело функции.
```

<a id="sym-1987239"></a>

## allocator_shim::__anon65e2d7bd0111::MallocIntrospectionTaskStatistics

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 132 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocIntrospectionTaskStatistics(task_t task,vm_address_t zone_address,memory_reader_t reader,malloc_statistics_t * stats)
```

AST · строки 132–142

```
138 Записывает в stats->blocks_in_use значение 0
139 Записывает в stats->size_in_use значение 0
140 Записывает в stats->max_size_in_use значение 0
141 Записывает в stats->size_allocated значение 0
```

<a id="sym-1987240"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 146 · function

```
size_t allocator_shim::__anon65e2d7bd0111::MallocZoneSize(malloc_zone_t * zone,const void * ptr)
```

Возвращает результат ShimGetSizeEstimate с аргументами ptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–148

```
147 Возвращает ShimGetSizeEstimate(ptr, nullptr)
```

<a id="sym-1987241"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneMalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 150 · function

```
void * allocator_shim::__anon65e2d7bd0111::MallocZoneMalloc(malloc_zone_t * zone,size_t size)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–152

```
151 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987242"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneCalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 154 · function

```
void * allocator_shim::__anon65e2d7bd0111::MallocZoneCalloc(malloc_zone_t * zone,size_t n,size_t size)
```

Возвращает результат ShimCalloc с аргументами n, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–156

```
155 Возвращает ShimCalloc(n, size, nullptr)
```

<a id="sym-1987243"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneValloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 158 · function

```
void * allocator_shim::__anon65e2d7bd0111::MallocZoneValloc(malloc_zone_t * zone,size_t size)
```

Возвращает результат ShimValloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает ShimValloc(size, nullptr)
```

<a id="sym-1987244"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 162 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocZoneFree(malloc_zone_t * zone,void * ptr)
```

Возвращает результат ShimFree с аргументами ptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–164

```
163 Возвращает ShimFree(ptr, nullptr)
```

<a id="sym-1987245"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneRealloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 166 · function

```
void * allocator_shim::__anon65e2d7bd0111::MallocZoneRealloc(malloc_zone_t * zone,void * ptr,size_t size)
```

Возвращает результат ShimRealloc с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает ShimRealloc(ptr, size, nullptr)
```

<a id="sym-1987246"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneDestroy

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 170 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocZoneDestroy(malloc_zone_t * zone)
```

AST · строки 170–172

```
170 Пустое тело функции.
```

<a id="sym-1987247"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneMemalign

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 174 · function

```
void * allocator_shim::__anon65e2d7bd0111::MallocZoneMemalign(malloc_zone_t * zone,size_t alignment,size_t size)
```

Возвращает результат ShimMemalign с аргументами alignment, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает ShimMemalign(alignment, size, nullptr)
```

<a id="sym-1987248"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneFreeDefiniteSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 178 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocZoneFreeDefiniteSize(malloc_zone_t * zone,void * ptr,size_t size)
```

Возвращает результат ShimFreeDefiniteSize с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает ShimFreeDefiniteSize(ptr, size, nullptr)
```

<a id="sym-1987249"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneBatchMalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 182 · function

```
unsigned allocator_shim::__anon65e2d7bd0111::MallocZoneBatchMalloc(malloc_zone_t * zone,size_t size,void ** results,unsigned num_requested)
```

Возвращает результат ShimBatchMalloc с аргументами size, results, num_requested, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–187

```
186 Возвращает ShimBatchMalloc(size, results, num_requested, nullptr)
```

<a id="sym-1987250"></a>

## allocator_shim::__anon65e2d7bd0111::MallocZoneBatchFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 189 · function

```
void allocator_shim::__anon65e2d7bd0111::MallocZoneBatchFree(malloc_zone_t * zone,void ** to_be_freed,unsigned num)
```

Возвращает результат ShimBatchFree с аргументами to_be_freed, num, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–193

```
192 Возвращает ShimBatchFree(to_be_freed, num, nullptr)
```

<a id="sym-1987251"></a>

## allocator_shim::__anon65e2d7bd0111::GetDefaultMallocZone

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 198 · function

```
malloc_zone_t * allocator_shim::__anon65e2d7bd0111::GetDefaultMallocZone()
```

AST · строки 198–207

```
201 Объявляет — unsigned int zone_count = 0;
202 Объявляет — vm_address_t* zones = nullptr;
203 Объявляет — kern_return_t result = malloc_get_all_zones(mach_task_self(), nullptr, &zones, &zone_count);
205 Операция — MACH_CHECK(result == KERN_SUCCESS, result) << "malloc_get_all_zones"
206 Возвращает reinterpret_cast<malloc_zone_t*>(zones[0])
```

<a id="sym-1987252"></a>

## allocator_shim::__anon65e2d7bd0111::IsAlreadyRegistered

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 209 · function

```
bool allocator_shim::__anon65e2d7bd0111::IsAlreadyRegistered()
```

AST · строки 209–265

```
233 Объявляет — vm_address_t* zones = nullptr;
234 Объявляет — unsigned int zone_count = 0;
239 Объявляет — kern_return_t result = malloc_get_all_zones(mach_task_self(), nullptr, &zones, &zone_count);
241 Операция — MACH_CHECK(result == KERN_SUCCESS, result) << "malloc_get_all_zones"
244 Цикл — for (unsigned int i = 0; i < zone_count; i++)
245   Объявляет — malloc_zone_t* zone = reinterpret_cast<malloc_zone_t*>(zones[i]);
249   Если (zone->zone_name && (strcmp(zone->zone_name, partition_alloc::kPartitionAllocZoneName) == 0))
257     Вызывает RAW_LOG(ERROR, "Trying to load the allocator multiple times. This is *not* " "supported.")
260     Возвращает true
264 Возвращает false
```

<a id="sym-1987253"></a>

## allocator_shim::__anon65e2d7bd0111::InitializeZone

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 267 · function

```
void allocator_shim::__anon65e2d7bd0111::InitializeZone()
```

AST · строки 267–313

```
268 Записывает в g_mac_malloc_introspection.enumerator значение MallocIntrospectionEnumerator
269 Записывает в g_mac_malloc_introspection.good_size значение MallocIntrospectionGoodSize
270 Записывает в g_mac_malloc_introspection.check значение MallocIntrospectionCheck
271 Записывает в g_mac_malloc_introspection.print значение MallocIntrospectionPrint
272 Записывает в g_mac_malloc_introspection.log значение MallocIntrospectionLog
273 Записывает в g_mac_malloc_introspection.force_lock значение MallocIntrospectionForceLock
274 Записывает в g_mac_malloc_introspection.force_unlock значение MallocIntrospectionForceUnlock
275 Записывает в g_mac_malloc_introspection.statistics значение MallocIntrospectionStatistics
276 Записывает в g_mac_malloc_introspection.zone_locked значение MallocIntrospectionZoneLocked
277 Записывает в g_mac_malloc_introspection.enable_discharge_checking значение MallocIntrospectionEnableDischargeChecking
279 Записывает в g_mac_malloc_introspection.disable_discharge_checking значение MallocIntrospectionDisableDischargeChecking
281 Записывает в g_mac_malloc_introspection.discharge значение MallocIntrospectionDischarge
282 Записывает в g_mac_malloc_introspection.enumerate_discharged_pointers значение MallocIntrospectionEnumerateDischargedPointers
284 Записывает в g_mac_malloc_introspection.reinit_lock значение MallocIntrospectionReinitLock
285 Записывает в g_mac_malloc_introspection.print_task значение MallocIntrospectionPrintTask
286 Записывает в g_mac_malloc_introspection.task_statistics значение MallocIntrospectionTaskStatistics
297 Записывает в g_mac_malloc_zone.version значение partition_alloc::kZoneVersion
298 Записывает в g_mac_malloc_zone.zone_name значение partition_alloc::kPartitionAllocZoneName
299 Записывает в g_mac_malloc_zone.introspect значение &g_mac_malloc_introspection
300 Записывает в g_mac_malloc_zone.size значение MallocZoneSize
301 Записывает в g_mac_malloc_zone.malloc значение MallocZoneMalloc
302 Записывает в g_mac_malloc_zone.calloc значение MallocZoneCalloc
303 Записывает в g_mac_malloc_zone.valloc значение MallocZoneValloc
304 Записывает в g_mac_malloc_zone.free значение MallocZoneFree
305 Записывает в g_mac_malloc_zone.realloc значение MallocZoneRealloc
306 Записывает в g_mac_malloc_zone.destroy значение MallocZoneDestroy
307 Записывает в g_mac_malloc_zone.batch_malloc значение MallocZoneBatchMalloc
308 Записывает в g_mac_malloc_zone.batch_free значение MallocZoneBatchFree
309 Записывает в g_mac_malloc_zone.memalign значение MallocZoneMemalign
310 Записывает в g_mac_malloc_zone.free_definite_size значение MallocZoneFreeDefiniteSize
311 Записывает в g_mac_malloc_zone.pressure_relief значение nullptr
312 Записывает в g_mac_malloc_zone.claimed_address значение nullptr
```

<a id="sym-1987254"></a>

## allocator_shim::__anon65e2d7bd0111::InitializeDefaultMallocZoneWithPartitionAlloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_default_zone.h, строка 328 · function

```
void allocator_shim::__anon65e2d7bd0111::InitializeDefaultMallocZoneWithPartitionAlloc()
```

AST · строки 328–376

```
329 Если (IsAlreadyRegistered())
330   Завершает вызов без значения
335 Записывает в std::ignore значение malloc_default_zone()
336 Записывает в std::ignore значение malloc_default_purgeable_zone()
339 Вызывает InitializeDefaultAllocatorPartitionRoot()
342 Вызывает InitializeZone()
344 Объявляет — malloc_zone_t* system_default_zone = GetDefaultMallocZone();
345 Если (strcmp(system_default_zone->zone_name, partition_alloc::kDelegatingZoneName) == 0)
350   Вызывает malloc_zone_register(&g_mac_malloc_zone)
351   Вызывает malloc_zone_unregister(system_default_zone)
352   Завершает вызов без значения
366 Вызывает malloc_zone_register(&g_mac_malloc_zone)
367 Вызывает malloc_zone_unregister(system_default_zone)
372 Вызывает malloc_zone_register(system_default_zone)
375 Вызывает CHECK_EQ(GetDefaultMallocZone(), &g_mac_malloc_zone)
```

<a id="sym-1987255"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 17 · function

```
MallocZoneFunctions allocator_shim::MallocZoneFunctionsToReplaceDefault()
```

AST · строки 17–58

```
18 Объявляет — MallocZoneFunctions new_functions;
19 Вызывает memset(&new_functions, 0, sizeof(MallocZoneFunctions))
20 Записывает в new_functions.size значение [](malloc_zone_t* zone, const void* ptr) -> size_t { return ShimGetSizeEstimate(ptr, zone); }
23 Записывает в new_functions.malloc значение [](malloc_zone_t* zone, size_t size) -> void* { return ShimMalloc(size, zone); }
26 Записывает в new_functions.calloc значение [](malloc_zone_t* zone, size_t n, size_t size) -> void* { return ShimCalloc(n, size, zone); }
30 Записывает в new_functions.valloc значение [](malloc_zone_t* zone, size_t size) -> void* { return ShimValloc(size, zone); }
33 Записывает в new_functions.free значение [](malloc_zone_t* zone, void* ptr) { ShimFree(ptr, zone); }
36 Записывает в new_functions.realloc значение [](malloc_zone_t* zone, void* ptr, size_t size) -> void* { return ShimRealloc(ptr, size, zone); }
40 Записывает в new_functions.batch_malloc значение [](struct _malloc_zone_t* zone, size_t size, void** results, unsigned num_requested) -> unsigned { return ShimBatchMalloc(size, results, num_requested, zone); }
45 Записывает в new_functions.batch_free значение [](struct _malloc_zone_t* zone, void** to_be_freed, unsigned num_to_be_freed) -> void { ShimBatchFree(to_be_freed, num_to_be_freed, zone); }
49 Записывает в new_functions.memalign значение [](malloc_zone_t* zone, size_t alignment, size_t size) -> void* { return ShimMemalign(alignment, size, zone); }
53 Записывает в new_functions.free_definite_size значение [](malloc_zone_t* zone, void* ptr, size_t size) { ShimFreeDefiniteSize(ptr, size, zone); }
57 Возвращает new_functions
```

<a id="sym-1987256"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60102

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 20 · function

```
size_t allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60102(malloc_zone_t* zone, const void* ptr)
```

Лямбда AST · строки 20–22

```
20 Захват лямбды — []
21 Возвращает ShimGetSizeEstimate(ptr, zone)
```

<a id="sym-1987257"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60202

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 23 · function

```
void * allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60202(malloc_zone_t* zone, size_t size)
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — []
24 Возвращает ShimMalloc(size, zone)
```

<a id="sym-1987258"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60302

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 27 · function

```
void * allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60302(malloc_zone_t* zone, size_t n, size_t size)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает ShimCalloc(n, size, zone)
```

<a id="sym-1987259"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60402

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 30 · function

```
void * allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60402(malloc_zone_t* zone, size_t size)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — []
31 Возвращает ShimValloc(size, zone)
```

<a id="sym-1987260"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60502

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 33 · function

```
allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60502(malloc_zone_t* zone, void* ptr)
```

Лямбда AST · строки 33–35

```
33 Захват лямбды — []
34 Вызывает ShimFree(ptr, zone)
```

<a id="sym-1987261"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60602

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 37 · function

```
void * allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60602(malloc_zone_t* zone, void* ptr, size_t size)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает ShimRealloc(ptr, size, zone)
```

<a id="sym-1987262"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60702

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 42 · function

```
unsigned allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60702(struct _malloc_zone_t* zone, size_t size, void** results, unsigned num_requested)
```

Лямбда AST · строки 42–44

```
40 Захват лямбды — []
43 Возвращает ShimBatchMalloc(size, results, num_requested, zone)
```

<a id="sym-1987263"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60802

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 46 · function

```
void allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60802(struct _malloc_zone_t* zone, void** to_be_freed, unsigned num_to_be_freed)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Вызывает ShimBatchFree(to_be_freed, num_to_be_freed, zone)
```

<a id="sym-1987264"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60902

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 50 · function

```
void * allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60902(malloc_zone_t* zone, size_t alignment, size_t size)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает ShimMemalign(alignment, size, zone)
```

<a id="sym-1987265"></a>

## allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60a02

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_mac_symbols.h, строка 54 · function

```
allocator_shim::MallocZoneFunctionsToReplaceDefault::__anon07757be60a02(malloc_zone_t* zone, void* ptr, size_t size)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Вызывает ShimFreeDefiniteSize(ptr, size, zone)
```

<a id="sym-1987266"></a>

## operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 25 · function

```
SHIM_ALWAYS_EXPORT void * operator new(size_t size,const std::nothrow_t &)
```

Возвращает результат ShimCppNewNoThrow с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает ShimCppNewNoThrow(size)
```

<a id="sym-1987267"></a>

## operator new[]

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 30 · function

```
SHIM_ALWAYS_EXPORT void * operator new[](size_t size,const std::nothrow_t &)
```

Возвращает результат ShimCppNewNoThrow с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ShimCppNewNoThrow(size)
```

<a id="sym-1987268"></a>

## _set_new_mode

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 52 · function

```
int _set_new_mode(int flag)
```

AST · строки 52–62

```
55 Записывает в allocator_shim::g_is_win_shim_layer_initialized значение true
56 Объявляет — int old_mode = win_new_mode;
57 Записывает в win_new_mode значение flag
59 Вызывает allocator_shim::SetCallNewHandlerOnMallocFailure(win_new_mode != 0)
61 Возвращает old_mode
```

<a id="sym-1987269"></a>

## _query_new_mode

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 65 · function

```
int _query_new_mode()
```

AST · строки 65–67

```
66 Возвращает win_new_mode
```

<a id="sym-1987270"></a>

## malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 70 · function

```
void * malloc(size_t size)
```

Возвращает результат ShimMalloc с аргументами size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает ShimMalloc(size, nullptr)
```

<a id="sym-1987271"></a>

## free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 74 · function

```
void free(void * ptr)
```

Передаёт управление ShimFree с аргументами ptr, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает ShimFree(ptr, nullptr)
```

<a id="sym-1987272"></a>

## realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 78 · function

```
void * realloc(void * ptr,size_t size)
```

Возвращает результат ShimRealloc с аргументами ptr, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает ShimRealloc(ptr, size, nullptr)
```

<a id="sym-1987273"></a>

## calloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 82 · function

```
void * calloc(size_t n,size_t size)
```

Возвращает результат ShimCalloc с аргументами n, size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает ShimCalloc(n, size, nullptr)
```

<a id="sym-1987274"></a>

## _msize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 87 · function

```
size_t _msize(void * memblock)
```

Возвращает результат ShimGetSizeEstimate с аргументами memblock, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает ShimGetSizeEstimate(memblock, nullptr)
```

<a id="sym-1987275"></a>

## _aligned_malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 91 · function

```
void * _aligned_malloc(size_t size,size_t alignment)
```

Возвращает результат ShimAlignedMalloc с аргументами size, alignment, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает ShimAlignedMalloc(size, alignment, nullptr)
```

<a id="sym-1987276"></a>

## _aligned_realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 95 · function

```
void * _aligned_realloc(void * address,size_t size,size_t alignment)
```

Возвращает результат ShimAlignedRealloc с аргументами address, size, alignment, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–99

```
98 Возвращает ShimAlignedRealloc(address, size, alignment, nullptr)
```

<a id="sym-1987277"></a>

## _aligned_free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 101 · function

```
void _aligned_free(void * address)
```

Передаёт управление ShimAlignedFree с аргументами address, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает ShimAlignedFree(address, nullptr)
```

<a id="sym-1987278"></a>

## _recalloc_base

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 106 · function

```
void * _recalloc_base(void * block,size_t count,size_t size)
```

AST · строки 106–122

```
109 Объявляет — const size_t old_block_size = (block != nullptr) ? _msize(block) : 0;
110 Объявляет — base::CheckedNumeric<size_t> new_block_size_checked = count;
111 Обновляет new_block_size_checked операцией *= с size
112 Объявляет — const size_t new_block_size = new_block_size_checked.ValueOrDie();
114 Объявляет — void* const new_block = realloc(block, new_block_size);
116 Если (new_block != nullptr && old_block_size < new_block_size)
117   Вызывает memset(static_cast<char*>(new_block) + old_block_size, 0, new_block_size - old_block_size)
121 Возвращает new_block
```

<a id="sym-1987279"></a>

## _malloc_base

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 124 · function

```
void * _malloc_base(size_t size)
```

Возвращает результат malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает malloc(size)
```

<a id="sym-1987280"></a>

## _calloc_base

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 128 · function

```
void * _calloc_base(size_t n,size_t size)
```

Возвращает результат calloc с аргументами n, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает calloc(n, size)
```

<a id="sym-1987281"></a>

## _free_base

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 132 · function

```
void _free_base(void * block)
```

Передаёт управление free с аргументами block. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает free(block)
```

<a id="sym-1987282"></a>

## _recalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 136 · function

```
void * _recalloc(void * block,size_t count,size_t size)
```

Возвращает результат _recalloc_base с аргументами block, count, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–138

```
137 Возвращает _recalloc_base(block, count, size)
```

<a id="sym-1987283"></a>

## _aligned_recalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 143 · function

```
void * _aligned_recalloc(void * address,size_t num,size_t size,size_t alignment)
```

AST · строки 143–149

```
147 Операция — CHECK(false) << "This routine has not been implemented"
148 Вызывает __builtin_unreachable()
```

<a id="sym-1987284"></a>

## _aligned_msize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 151 · function

```
size_t _aligned_msize(void * address,size_t alignment,size_t offset)
```

AST · строки 151–154

```
152 Операция — CHECK(false) << "This routine has not been implemented"
153 Вызывает __builtin_unreachable()
```

<a id="sym-1987285"></a>

## _aligned_offset_malloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 156 · function

```
void * _aligned_offset_malloc(size_t size,size_t alignment,size_t offset)
```

AST · строки 156–161

```
159 Операция — CHECK(false) << "This routine has not been implemented"
160 Вызывает __builtin_unreachable()
```

<a id="sym-1987286"></a>

## _aligned_offset_realloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 163 · function

```
void * _aligned_offset_realloc(void * address,size_t size,size_t alignment,size_t offset)
```

AST · строки 163–169

```
167 Операция — CHECK(false) << "This routine has not been implemented"
168 Вызывает __builtin_unreachable()
```

<a id="sym-1987287"></a>

## _aligned_offset_recalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/allocator_shim_override_ucrt_symbols_win.h, строка 171 · function

```
void * _aligned_offset_recalloc(void * address,size_t num,size_t size,size_t alignment,size_t offset)
```

AST · строки 171–178

```
176 Операция — CHECK(false) << "This routine has not been implemented"
177 Вызывает __builtin_unreachable()
```

<a id="sym-1987288"></a>

## allocator_shim::StoreZoneFunctions

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 55 · prototype

```
BASE_EXPORT void allocator_shim::StoreZoneFunctions(const ChromeMallocZone * zone,MallocZoneFunctions * functions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987289"></a>

## allocator_shim::StoreMallocZone

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 82 · prototype

```
BASE_EXPORT bool allocator_shim::StoreMallocZone(ChromeMallocZone * zone)
```

Комментарий исходника

```
The array g_malloc_zones stores all information about malloc zones before
they are shimmed. This information needs to be accessed during dispatch back
into the zone, and additional zones may be added later in the execution fo
the program, so the array needs to be both thread-safe and high-performance.

We begin by creating an array of MallocZoneFunctions of fixed size. We will
never modify the container, which provides thread-safety to iterators.  When
we want to add a MallocZoneFunctions to the container, we:
1. Fill in all the fields.
2. Update the total zone count.
3. Insert a memory barrier.
4. Insert our shim.

Each MallocZoneFunctions is uniquely identified by |context|, which is a
pointer to the original malloc zone. When we wish to dispatch back to the
original malloc zones, we iterate through the array, looking for a matching
|context|.

Most allocations go through the default allocator. We will ensure that the
default allocator is stored as the first MallocZoneFunctions.

Returns whether the zone was successfully stored.
```

<a id="sym-1987290"></a>

## allocator_shim::IsMallocZoneAlreadyStored

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 83 · prototype

```
BASE_EXPORT bool allocator_shim::IsMallocZoneAlreadyStored(ChromeMallocZone * zone)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987291"></a>

## allocator_shim::DoesMallocZoneNeedReplacing

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 84 · prototype

```
BASE_EXPORT bool allocator_shim::DoesMallocZoneNeedReplacing(ChromeMallocZone * zone,const MallocZoneFunctions * functions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987292"></a>

## allocator_shim::GetMallocZoneCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 88 · prototype

```
BASE_EXPORT int allocator_shim::GetMallocZoneCountForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987293"></a>

## allocator_shim::ClearAllMallocZonesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 89 · prototype

```
BASE_EXPORT void allocator_shim::ClearAllMallocZonesForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987294"></a>

## allocator_shim::GetFunctionsForZone

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/malloc_zone_functions_mac.h, строка 91 · function

```
MallocZoneFunctions & allocator_shim::GetFunctionsForZone(void * zone)
```

Границы Ctags · строки 91–97

```
92 Цикл — for (unsigned int i = 0; i < kMaxZoneCount; ++i)
93   Если (g_malloc_zones[i].context == zone)
94     Возвращает g_malloc_zones[i]
96 Вызывает PA_IMMEDIATE_CRASH()
```

<a id="sym-1987295"></a>

## allocator_shim::WinHeapMalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 24 · prototype

```
void * allocator_shim::WinHeapMalloc(size_t size)
```

Комментарий исходника

```
Thin wrappers to implement the standard C allocation semantics on the
CRT's Windows heap.
```

<a id="sym-1987296"></a>

## allocator_shim::WinHeapFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 25 · prototype

```
void allocator_shim::WinHeapFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987297"></a>

## allocator_shim::WinHeapRealloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 26 · prototype

```
void * allocator_shim::WinHeapRealloc(void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987298"></a>

## allocator_shim::WinHeapGetSizeEstimate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 30 · prototype

```
size_t allocator_shim::WinHeapGetSizeEstimate(void * ptr)
```

Комментарий исходника

```
Returns a lower-bound estimate for the full amount of memory consumed by the
the allocation |ptr|.
```

<a id="sym-1987299"></a>

## allocator_shim::WinCallNewHandler

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 34 · prototype

```
bool allocator_shim::WinCallNewHandler(size_t size)
```

Комментарий исходника

```
Call the new handler, if one has been set.
Returns true on successfully calling the handler, false otherwise.
```

<a id="sym-1987300"></a>

## allocator_shim::WinHeapAlignedMalloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 38 · prototype

```
BASE_EXPORT void * allocator_shim::WinHeapAlignedMalloc(size_t size,size_t alignment)
```

Комментарий исходника

```
Wrappers to implement the interface for the _aligned_* functions on top of
the CRT's Windows heap. Exported for tests.
```

<a id="sym-1987301"></a>

## allocator_shim::WinHeapAlignedRealloc

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 39 · prototype

```
BASE_EXPORT void * allocator_shim::WinHeapAlignedRealloc(void * ptr,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987302"></a>

## allocator_shim::WinHeapAlignedFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/shim/winheap_stubs_win.h, строка 42 · prototype

```
BASE_EXPORT void allocator_shim::WinHeapAlignedFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987303"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/spinning_mutex.h, строка 65 · function

```
class:PA_LOCKABLE partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
The behavior of this class depends on whether PA_HAS_FAST_MUTEX is defined.
1. When it is defined:

Simple spinning lock. It will spin in user space a set number of times before
going into the kernel to sleep.

This is intended to give "the best of both worlds" between a SpinLock and
base::Lock:
- SpinLock: Inlined fast path, no external function calls, just
compare-and-swap. Short waits do not go into the kernel. Good behavior in
low contention cases.
- base::Lock: Good behavior in case of contention.

We don't rely on base::Lock which we could make spin (by calling Try() in a
loop), as performance is below a custom spinlock as seen on high-level
benchmarks. Instead this implements a simple non-recursive mutex on top of
the futex() syscall on Linux, SRWLock on Windows, os_unfair_lock on macOS,
and pthread_mutex on POSIX. The main difference between this and a libc
implementation is that it only supports the simplest path: private (to a
process), non-recursive mutexes with no priority inheritance, no timed waits.

As an interesting side-effect to be used in the allocator, this code does not
make any allocations, locks are small with a constexpr constructor and no
destructor.

2. Otherwise: This is a simple SpinLock, in the sense that it does not have
any awareness of other threads' behavior.
```

<a id="sym-1987304"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 16 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987305"></a>

## partition_alloc::internal::ReinitPCScanMetadataAllocatorForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 18 · prototype

```
void partition_alloc::internal::ReinitPCScanMetadataAllocatorForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987306"></a>

## partition_alloc::internal::MetadataAllocator::MetadataAllocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 27 · prototype

```
partition_alloc::internal::MetadataAllocator::MetadataAllocator()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987307"></a>

## partition_alloc::internal::MetadataAllocator::MetadataAllocator

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 30 · function

```
partition_alloc::internal::MetadataAllocator::MetadataAllocator(const MetadataAllocator<U> &)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1987308"></a>

## partition_alloc::internal::MetadataAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 33 · function

```
MetadataAllocator & partition_alloc::internal::MetadataAllocator::operator =(const MetadataAllocator<U> &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 33–35

```
34 Возвращает *this
```

<a id="sym-1987309"></a>

## partition_alloc::internal::MetadataAllocator::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 38 · function

```
bool partition_alloc::internal::MetadataAllocator::operator ==(const MetadataAllocator<U> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–40

```
39 Возвращает true
```

<a id="sym-1987310"></a>

## partition_alloc::internal::MetadataAllocator::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 43 · function

```
bool partition_alloc::internal::MetadataAllocator::operator !=(const MetadataAllocator<U> & o)
```

AST · строки 43–45

```
44 Возвращает !operator==(o)
```

<a id="sym-1987311"></a>

## partition_alloc::internal::MetadataAllocator::allocate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 47 · function

```
value_type * partition_alloc::internal::MetadataAllocator::allocate(size_t size)
```

AST · строки 47–51

```
48 Возвращает static_cast<value_type*>( PCScanMetadataAllocator().AllocWithFlagsNoHooks( 0, size * sizeof(value_type), PartitionPageSize()))
```

<a id="sym-1987312"></a>

## partition_alloc::internal::MetadataAllocator::deallocate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 53 · function

```
void partition_alloc::internal::MetadataAllocator::deallocate(value_type * ptr,size_t size)
```

AST · строки 53–55

```
54 Вызывает PCScanMetadataAllocator().FreeNoHooks(ptr)
```

<a id="sym-1987313"></a>

## partition_alloc::internal::AllocatedOnPCScanMetadataPartition::operator new

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 60 · function

```
void * partition_alloc::internal::AllocatedOnPCScanMetadataPartition::operator new(size_t size)
```

AST · строки 60–63

```
61 Возвращает PCScanMetadataAllocator().AllocWithFlagsNoHooks(0, size, PartitionPageSize())
```

<a id="sym-1987314"></a>

## partition_alloc::internal::AllocatedOnPCScanMetadataPartition::operator delete

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 64 · function

```
void partition_alloc::internal::AllocatedOnPCScanMetadataPartition::operator delete(void * ptr)
```

AST · строки 64–66

```
65 Вызывает PCScanMetadataAllocator().FreeNoHooks(ptr)
```

<a id="sym-1987315"></a>

## partition_alloc::internal::MakePCScanMetadata

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 70 · function

```
T * partition_alloc::internal::MakePCScanMetadata(Args &&...args)
```

AST · строки 70–75

```
71 Объявляет — auto* memory = static_cast<T*>(PCScanMetadataAllocator().AllocWithFlagsNoHooks( 0, sizeof(T), PartitionPageSize()));
74 Возвращает new (memory) T(std::forward<Args>(args)...)
```

<a id="sym-1987316"></a>

## partition_alloc::internal::PCScanMetadataDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/metadata_allocator.h, строка 78 · function

```
void partition_alloc::internal::PCScanMetadataDeleter::operator ()(void * ptr) const
```

AST · строки 78–80

```
79 Вызывает PCScanMetadataAllocator().FreeNoHooks(ptr)
```

<a id="sym-1987317"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan.h, строка 29 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987318"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan.h, строка 43 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
PCScan (Probabilistic Conservative Scanning) is the algorithm that eliminates
use-after-free bugs by verifying that there are no pointers in memory which
point to explicitly freed objects before actually releasing their memory. If
PCScan is enabled for a partition, freed objects are not immediately returned
to the allocator, but are stored in a quarantine. When the quarantine reaches
a certain threshold, a concurrent PCScan task gets posted. The task scans the
entire heap, looking for dangling pointers (those that point to the
quarantine entries). After scanning, the unvisited quarantine entries are
unreachable and therefore can be safely reclaimed.

The driver class encapsulates the entire PCScan infrastructure.
```

<a id="sym-1987319"></a>

## partition_alloc::internal::PCScanInternal::Instance

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 43 · function

```
PCScanInternal & partition_alloc::internal::PCScanInternal::Instance()
```

Границы Ctags · строки 43–48

```
46 Объявляет — static internal::base::NoDestructor<PCScanInternal> instance;
47 Возвращает *instance
```

<a id="sym-1987320"></a>

## partition_alloc::internal::PCScanInternal::PCScanInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 50 · prototype

```
partition_alloc::internal::PCScanInternal::PCScanInternal(const PCScanInternal &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987321"></a>

## partition_alloc::internal::PCScanInternal::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 51 · prototype

```
PCScanInternal & partition_alloc::internal::PCScanInternal::operator =(const PCScanInternal &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987322"></a>

## partition_alloc::internal::PCScanInternal::~PCScanInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 53 · prototype

```
partition_alloc::internal::PCScanInternal::~PCScanInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987323"></a>

## partition_alloc::internal::PCScanInternal::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 55 · prototype

```
void partition_alloc::internal::PCScanInternal::Initialize(PCScan::InitConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987324"></a>

## partition_alloc::internal::PCScanInternal::is_initialized

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 56 · function

```
bool partition_alloc::internal::PCScanInternal::is_initialized() const
```

AST · строки 56–56

```
56 Возвращает is_initialized_
```

<a id="sym-1987325"></a>

## partition_alloc::internal::PCScanInternal::PerformScan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 58 · prototype

```
void partition_alloc::internal::PCScanInternal::PerformScan(PCScan::InvocationMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987326"></a>

## partition_alloc::internal::PCScanInternal::PerformScanIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 59 · prototype

```
void partition_alloc::internal::PCScanInternal::PerformScanIfNeeded(PCScan::InvocationMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987327"></a>

## partition_alloc::internal::PCScanInternal::PerformDelayedScan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 60 · prototype

```
void partition_alloc::internal::PCScanInternal::PerformDelayedScan(base::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987328"></a>

## partition_alloc::internal::PCScanInternal::JoinScan

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 61 · prototype

```
void partition_alloc::internal::PCScanInternal::JoinScan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987329"></a>

## partition_alloc::internal::PCScanInternal::CurrentPCScanTask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 63 · prototype

```
TaskHandle partition_alloc::internal::PCScanInternal::CurrentPCScanTask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987330"></a>

## partition_alloc::internal::PCScanInternal::SetCurrentPCScanTask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 64 · prototype

```
void partition_alloc::internal::PCScanInternal::SetCurrentPCScanTask(TaskHandle task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987331"></a>

## partition_alloc::internal::PCScanInternal::ResetCurrentPCScanTask

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 65 · prototype

```
void partition_alloc::internal::PCScanInternal::ResetCurrentPCScanTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987332"></a>

## partition_alloc::internal::PCScanInternal::RegisterScannableRoot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 67 · prototype

```
void partition_alloc::internal::PCScanInternal::RegisterScannableRoot(Root *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987333"></a>

## partition_alloc::internal::PCScanInternal::RegisterNonScannableRoot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 68 · prototype

```
void partition_alloc::internal::PCScanInternal::RegisterNonScannableRoot(Root *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987334"></a>

## partition_alloc::internal::PCScanInternal::scannable_roots

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 70 · function

```
RootsMap & partition_alloc::internal::PCScanInternal::scannable_roots()
```

Границы Ctags · строки 70–70

```
70 Возвращает scannable_roots_
```

<a id="sym-1987335"></a>

## partition_alloc::internal::PCScanInternal::scannable_roots

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 71 · function

```
const RootsMap & partition_alloc::internal::PCScanInternal::scannable_roots() const
```

Границы Ctags · строки 71–71

```
71 Возвращает scannable_roots_
```

<a id="sym-1987336"></a>

## partition_alloc::internal::PCScanInternal::nonscannable_roots

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 73 · function

```
RootsMap & partition_alloc::internal::PCScanInternal::nonscannable_roots()
```

Границы Ctags · строки 73–73

```
73 Возвращает nonscannable_roots_
```

<a id="sym-1987337"></a>

## partition_alloc::internal::PCScanInternal::nonscannable_roots

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 74 · function

```
const RootsMap & partition_alloc::internal::PCScanInternal::nonscannable_roots() const
```

Границы Ctags · строки 74–74

```
74 Возвращает nonscannable_roots_
```

<a id="sym-1987338"></a>

## partition_alloc::internal::PCScanInternal::RegisterNewSuperPage

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 76 · prototype

```
void partition_alloc::internal::PCScanInternal::RegisterNewSuperPage(Root * root,uintptr_t super_page_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987339"></a>

## partition_alloc::internal::PCScanInternal::SetProcessName

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 78 · prototype

```
void partition_alloc::internal::PCScanInternal::SetProcessName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987340"></a>

## partition_alloc::internal::PCScanInternal::process_name

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 79 · function

```
const char * partition_alloc::internal::PCScanInternal::process_name() const
```

AST · строки 79–79

```
79 Возвращает process_name_
```

<a id="sym-1987341"></a>

## partition_alloc::internal::PCScanInternal::CalculateTotalHeapSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 82 · prototype

```
size_t partition_alloc::internal::PCScanInternal::CalculateTotalHeapSize() const
```

Комментарий исходника

```
Get size of all committed pages from scannable and nonscannable roots.
```

<a id="sym-1987342"></a>

## partition_alloc::internal::PCScanInternal::simd_support

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 84 · function

```
SimdSupport partition_alloc::internal::PCScanInternal::simd_support() const
```

AST · строки 84–84

```
84 Возвращает simd_support_
```

<a id="sym-1987343"></a>

## partition_alloc::internal::PCScanInternal::EnableStackScanning

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 86 · prototype

```
void partition_alloc::internal::PCScanInternal::EnableStackScanning()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987344"></a>

## partition_alloc::internal::PCScanInternal::DisableStackScanning

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 87 · prototype

```
void partition_alloc::internal::PCScanInternal::DisableStackScanning()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987345"></a>

## partition_alloc::internal::PCScanInternal::IsStackScanningEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 88 · prototype

```
bool partition_alloc::internal::PCScanInternal::IsStackScanningEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987346"></a>

## partition_alloc::internal::PCScanInternal::EnableImmediateFreeing

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 90 · function

```
void partition_alloc::internal::PCScanInternal::EnableImmediateFreeing()
```

Выполняет присваивание immediate_freeing_enabled_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в immediate_freeing_enabled_ значение true
```

<a id="sym-1987347"></a>

## partition_alloc::internal::PCScanInternal::IsImmediateFreeingEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 91 · function

```
bool partition_alloc::internal::PCScanInternal::IsImmediateFreeingEnabled() const
```

AST · строки 91–91

```
91 Возвращает immediate_freeing_enabled_
```

<a id="sym-1987348"></a>

## partition_alloc::internal::PCScanInternal::NotifyThreadCreated

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 93 · prototype

```
void partition_alloc::internal::PCScanInternal::NotifyThreadCreated(void * stack_top)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987349"></a>

## partition_alloc::internal::PCScanInternal::NotifyThreadDestroyed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 94 · prototype

```
void partition_alloc::internal::PCScanInternal::NotifyThreadDestroyed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987350"></a>

## partition_alloc::internal::PCScanInternal::GetCurrentThreadStackTop

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 96 · prototype

```
void * partition_alloc::internal::PCScanInternal::GetCurrentThreadStackTop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987351"></a>

## partition_alloc::internal::PCScanInternal::WriteProtectionEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 98 · prototype

```
bool partition_alloc::internal::PCScanInternal::WriteProtectionEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987352"></a>

## partition_alloc::internal::PCScanInternal::ProtectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 99 · prototype

```
void partition_alloc::internal::PCScanInternal::ProtectPages(uintptr_t begin,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987353"></a>

## partition_alloc::internal::PCScanInternal::UnprotectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 100 · prototype

```
void partition_alloc::internal::PCScanInternal::UnprotectPages(uintptr_t begin,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987354"></a>

## partition_alloc::internal::PCScanInternal::ClearRootsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 102 · prototype

```
void partition_alloc::internal::PCScanInternal::ClearRootsForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987355"></a>

## partition_alloc::internal::PCScanInternal::ReinitForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 103 · prototype

```
void partition_alloc::internal::PCScanInternal::ReinitForTesting(PCScan::InitConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987356"></a>

## partition_alloc::internal::PCScanInternal::FinishScanForTesting

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 104 · prototype

```
void partition_alloc::internal::PCScanInternal::FinishScanForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987357"></a>

## partition_alloc::internal::PCScanInternal::RegisterStatsReporter

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 106 · prototype

```
void partition_alloc::internal::PCScanInternal::RegisterStatsReporter(partition_alloc::StatsReporter * reporter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987358"></a>

## partition_alloc::internal::PCScanInternal::GetReporter

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 107 · prototype

```
partition_alloc::StatsReporter & partition_alloc::internal::PCScanInternal::GetReporter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987359"></a>

## partition_alloc::internal::PCScanInternal::PCScanInternal

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_internal.h, строка 121 · prototype

```
partition_alloc::internal::PCScanInternal::PCScanInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987360"></a>

## partition_alloc::internal::QuarantineData::QuarantineData

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_scheduling.h, строка 24 · prototype

```
partition_alloc::internal::QuarantineData::QuarantineData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987361"></a>

## partition_alloc::internal::QuarantineData::MinimumScanningThresholdReached

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_scheduling.h, строка 26 · function

```
bool partition_alloc::internal::QuarantineData::MinimumScanningThresholdReached() const
```

AST · строки 26–29

```
27 Возвращает current_size.load(std::memory_order_relaxed) > kQuarantineSizeMinLimit
```

<a id="sym-1987362"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/pcscan_scheduling.h, строка 36 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987363"></a>

## partition_alloc::internal::RacefulWorklist::Node::Node

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 22 · function

```
partition_alloc::internal::RacefulWorklist::Node::Node(const T & value)
```

AST · строки 22–22

```
22 Инициализирует — : value(value)
22 Пустое тело функции.
```

<a id="sym-1987364"></a>

## partition_alloc::internal::RacefulWorklist::Node::Node

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 23 · function

```
partition_alloc::internal::RacefulWorklist::Node::Node(const Node & other)
```

AST · строки 23–27

```
24 Инициализирует — : value(other.value), is_being_visited( other.is_being_visited.load(std::memory_order_relaxed)), is_visited(other.is_visited.load(std::memory_order_relaxed))
27 Пустое тело функции.
```

<a id="sym-1987365"></a>

## partition_alloc::internal::RacefulWorklist::RandomizedView::RandomizedView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 38 · function

```
partition_alloc::internal::RacefulWorklist::RandomizedView::RandomizedView(RacefulWorklist & worklist)
```

AST · строки 38–43

```
39 Инициализирует — : worklist_(worklist), offset_(0)
40 Если (worklist.data_.size() > 0)
41   Записывает в offset_ значение static_cast<size_t>( internal::base::RandGenerator(worklist.data_.size()))
```

<a id="sym-1987366"></a>

## partition_alloc::internal::RacefulWorklist::RandomizedView::RandomizedView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 45 · prototype

```
partition_alloc::internal::RacefulWorklist::RandomizedView::RandomizedView(const RandomizedView &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987367"></a>

## partition_alloc::internal::RacefulWorklist::RandomizedView::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 46 · prototype

```
const RandomizedView & partition_alloc::internal::RacefulWorklist::RandomizedView::operator =(const RandomizedView &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987368"></a>

## partition_alloc::internal::RacefulWorklist::RandomizedView::Visit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 49 · prototype

```
void partition_alloc::internal::RacefulWorklist::RandomizedView::Visit(Function f)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987377)

<a id="sym-1987369"></a>

## partition_alloc::internal::RacefulWorklist::RacefulWorklist

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 56 · prototype

```
partition_alloc::internal::RacefulWorklist::RacefulWorklist()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987370"></a>

## partition_alloc::internal::RacefulWorklist::RacefulWorklist

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 58 · prototype

```
partition_alloc::internal::RacefulWorklist::RacefulWorklist(const RacefulWorklist &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987371"></a>

## partition_alloc::internal::RacefulWorklist::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 59 · prototype

```
RacefulWorklist & partition_alloc::internal::RacefulWorklist::operator =(const RacefulWorklist &)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987372"></a>

## partition_alloc::internal::RacefulWorklist::Push

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 61 · function

```
void partition_alloc::internal::RacefulWorklist::Push(const T & t)
```

AST · строки 61–61

```
61 Вызывает data_.push_back(Node(t))
```

<a id="sym-1987373"></a>

## partition_alloc::internal::RacefulWorklist::Push

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 64 · function

```
void partition_alloc::internal::RacefulWorklist::Push(It begin,It end)
```

AST · строки 64–67

```
65 Вызывает std::transform(begin, end, std::back_inserter(data_), [](const T& t) { return Node(t); })
```

<a id="sym-1987374"></a>

## partition_alloc::internal::RacefulWorklist::Push::__anondb197e4c0102

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 66 · function

```
partition_alloc::internal::RacefulWorklist::Push::__anondb197e4c0102(const T& t)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Возвращает Node(t)
```

<a id="sym-1987375"></a>

## partition_alloc::internal::RacefulWorklist::VisitNonConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 70 · prototype

```
void partition_alloc::internal::RacefulWorklist::VisitNonConcurrently(Function) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987376)

<a id="sym-1987376"></a>

## partition_alloc::internal::RacefulWorklist::VisitNonConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 79 · function

```
void partition_alloc::internal::RacefulWorklist::VisitNonConcurrently(Function f) const
```

AST · строки 79–82

```
80 Перебор — for (const auto& t : data_)
81   Вызывает f(t.value)
```

<a id="sym-1987377"></a>

## partition_alloc::internal::RacefulWorklist::RandomizedView::Visit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/raceful_worklist.h, строка 86 · function

```
void partition_alloc::internal::RacefulWorklist::RandomizedView::Visit(Function f)
```

Границы Ctags · строки 86–138

```
87 Объявляет — auto& data = worklist_.data_;
88 Объявляет — std::vector<typename Underlying::iterator, MetadataAllocator<typename Underlying::iterator>> to_revisit;
94 Если (worklist_.fully_visited_.load(std::memory_order_acquire))
95   Завершает вызов без значения
97 Объявляет — const auto offset_it = std::next(data.begin(), offset_);
100 Цикл — for (auto it = offset_it; it != data.end(); ++it)
101   Если (it->is_visited.load(std::memory_order_relaxed))
102     Переходит к следующей итерации — continue;
103   Если (it->is_being_visited.load(std::memory_order_relaxed))
104     Вызывает to_revisit.push_back(it)
105     Переходит к следующей итерации — continue;
107   Вызывает it->is_being_visited.store(true, std::memory_order_relaxed)
108   Вызывает f(it->value)
109   Вызывает it->is_visited.store(true, std::memory_order_relaxed)
113 Цикл — for (auto it = data.begin(); it != offset_it; ++it)
114   Если (it->is_visited.load(std::memory_order_relaxed))
115     Переходит к следующей итерации — continue;
116   Если (it->is_being_visited.load(std::memory_order_relaxed))
117     Вызывает to_revisit.push_back(it)
118     Переходит к следующей итерации — continue;
120   Вызывает it->is_being_visited.store(true, std::memory_order_relaxed)
121   Вызывает f(it->value)
122   Вызывает it->is_visited.store(true, std::memory_order_relaxed)
126 Перебор — for (auto it : to_revisit)
127   Если (PA_LIKELY(it->is_visited.load(std::memory_order_relaxed)))
128     Переходит к следующей итерации — continue;
132   Вызывает it->is_being_visited.store(true, std::memory_order_relaxed)
133   Вызывает f(it->value)
134   Вызывает it->is_visited.store(true, std::memory_order_relaxed)
137 Вызывает worklist_.fully_visited_.store(true, std::memory_order_release)
```

<a id="sym-1987378"></a>

## partition_alloc::internal::ScanLoop::ScanLoop

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 48 · function

```
partition_alloc::internal::ScanLoop::ScanLoop(SimdSupport simd_type)
```

AST · строки 48–48

```
48 Инициализирует — : simd_type_(simd_type)
48 Пустое тело функции.
```

<a id="sym-1987379"></a>

## partition_alloc::internal::ScanLoop::ScanLoop

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 50 · prototype

```
partition_alloc::internal::ScanLoop::ScanLoop(const ScanLoop &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987380"></a>

## partition_alloc::internal::ScanLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 51 · prototype

```
ScanLoop & partition_alloc::internal::ScanLoop::operator =(const ScanLoop &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987381"></a>

## partition_alloc::internal::ScanLoop::Run

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 56 · prototype

```
void partition_alloc::internal::ScanLoop::Run(uintptr_t begin,uintptr_t end)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987388)

Комментарий исходника

```
Scan input range. Assumes the range is properly aligned. Please note that
the function doesn't MTE-tag the input range as it assumes that MTE is
disabled when function is called. See DisableMTEScope for details.
```

<a id="sym-1987382"></a>

## partition_alloc::internal::ScanLoop::derived

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 59 · function

```
const Derived & partition_alloc::internal::ScanLoop::derived() const
```

Границы Ctags · строки 59–59

```
59 Возвращает static_cast<const Derived&>(*this)
```

<a id="sym-1987383"></a>

## partition_alloc::internal::ScanLoop::derived

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 60 · function

```
Derived & partition_alloc::internal::ScanLoop::derived()
```

Границы Ctags · строки 60–60

```
60 Возвращает static_cast<Derived&>(*this)
```

<a id="sym-1987384"></a>

## partition_alloc::internal::ScanLoop::RunAVX2

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 63 · prototype

```
void partition_alloc::internal::ScanLoop::RunAVX2(uintptr_t,uintptr_t)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987390)

<a id="sym-1987385"></a>

## partition_alloc::internal::ScanLoop::RunSSE4

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 64 · prototype

```
void partition_alloc::internal::ScanLoop::RunSSE4(uintptr_t,uintptr_t)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987391)

<a id="sym-1987386"></a>

## partition_alloc::internal::ScanLoop::RunNEON

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 67 · prototype

```
void partition_alloc::internal::ScanLoop::RunNEON(uintptr_t,uintptr_t)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987392)

<a id="sym-1987387"></a>

## partition_alloc::internal::ScanLoop::RunUnvectorized

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 70 · prototype

```
void partition_alloc::internal::ScanLoop::RunUnvectorized(uintptr_t,uintptr_t)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987389)

<a id="sym-1987388"></a>

## partition_alloc::internal::ScanLoop::Run

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 76 · function

```
void partition_alloc::internal::ScanLoop::Run(uintptr_t begin,uintptr_t end)
```

AST · строки 76–90

```
80 Ветка препроцессора — #if defined(ARCH_CPU_X86_64)
81   Если (simd_type_ == SimdSupport::kAVX2)
82     Возвращает RunAVX2(begin, end)
83   Если (simd_type_ == SimdSupport::kSSE41)
84     Возвращает RunSSE4(begin, end)
85   Ветка препроцессора — #elif defined(PA_STARSCAN_NEON_SUPPORTED)
86     Если (simd_type_ == SimdSupport::kNEON)
87       Возвращает RunNEON(begin, end)
89 Возвращает RunUnvectorized(begin, end)
```

<a id="sym-1987389"></a>

## partition_alloc::internal::ScanLoop::RunUnvectorized

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 93 · function

```
void partition_alloc::internal::ScanLoop::RunUnvectorized(uintptr_t begin,uintptr_t end)
```

AST · строки 93–118

```
94 Вызывает PA_SCAN_DCHECK(!(begin % sizeof(uintptr_t)))
95 Вызывает PA_SCAN_DCHECK(!(end % sizeof(uintptr_t)))
96 Ветка препроцессора — #if defined(PA_HAS_64_BITS_POINTERS)
99   Объявляет — const uintptr_t mask = Derived::RegularPoolMask() & kPtrUntagMask;
100   Объявляет — const uintptr_t base = Derived::RegularPoolBase();
102 Цикл — for (; begin < end; begin += sizeof(uintptr_t))
108   Объявляет — const uintptr_t maybe_ptr = *reinterpret_cast<uintptr_t*>(begin);
109   Ветка препроцессора — #if defined(PA_HAS_64_BITS_POINTERS)
110     Если (PA_LIKELY((maybe_ptr & mask) != base))
111       Переходит к следующей итерации — continue;
112     Ветка препроцессора — #else
113       Если (!maybe_ptr)
114         Переходит к следующей итерации — continue;
116   Вызывает derived().CheckPointer(maybe_ptr)
```

<a id="sym-1987390"></a>

## partition_alloc::internal::ScanLoop::RunAVX2

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 122 · function

```
void partition_alloc::internal::ScanLoop::RunAVX2(uintptr_t begin,uintptr_t end)
```

AST · строки 122–161

```
124 Объявляет — static constexpr size_t kAlignmentRequirement = 32;
125 Объявляет — static constexpr size_t kWordsInVector = 4;
126 Объявляет — static constexpr size_t kBytesInVector = kWordsInVector * sizeof(uintptr_t);
127 Вызывает PA_SCAN_DCHECK(!(begin % kAlignmentRequirement))
132 Объявляет — const __m256i vbase = _mm256_set1_epi64x(derived().RegularPoolBase());
135 Объявляет — const __m256i regular_pool_mask = _mm256_set1_epi64x(derived().RegularPoolMask() & kPtrUntagMask);
138 Операция — static_assert(sizeof(__m256i) == kBytesInVector);
139 Цикл — for (; begin <= (end - kBytesInVector); begin += kBytesInVector)
141   Объявляет — const __m256i maybe_ptrs = _mm256_load_si256(reinterpret_cast<__m256i*>(begin));
143   Объявляет — const __m256i vand = _mm256_and_si256(maybe_ptrs, regular_pool_mask);
144   Объявляет — const __m256i vcmp = _mm256_cmpeq_epi64(vand, vbase);
145   Объявляет — const int mask = _mm256_movemask_pd(_mm256_castsi256_pd(vcmp));
146   Если (PA_LIKELY(!mask))
147     Переходит к следующей итерации — continue;
150   Если (mask & 0b0001)
151     Вызывает derived().CheckPointer(_mm256_extract_epi64(maybe_ptrs, 0))
152   Если (mask & 0b0010)
153     Вызывает derived().CheckPointer(_mm256_extract_epi64(maybe_ptrs, 1))
154   Если (mask & 0b0100)
155     Вызывает derived().CheckPointer(_mm256_extract_epi64(maybe_ptrs, 2))
156   Если (mask & 0b1000)
157     Вызывает derived().CheckPointer(_mm256_extract_epi64(maybe_ptrs, 3))
160 Вызывает RunUnvectorized(begin, end)
```

<a id="sym-1987391"></a>

## partition_alloc::internal::ScanLoop::RunSSE4

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 164 · function

```
void partition_alloc::internal::ScanLoop::RunSSE4(uintptr_t begin,uintptr_t end)
```

AST · строки 164–202

```
167 Объявляет — static constexpr size_t kAlignmentRequirement = 16;
168 Объявляет — static constexpr size_t kWordsInVector = 2;
169 Объявляет — static constexpr size_t kBytesInVector = kWordsInVector * sizeof(uintptr_t);
170 Вызывает PA_SCAN_DCHECK(!(begin % kAlignmentRequirement))
171 Объявляет — const __m128i vbase = _mm_set1_epi64x(derived().RegularPoolBase());
174 Объявляет — const __m128i regular_pool_mask = _mm_set1_epi64x(derived().RegularPoolMask() & kPtrUntagMask);
177 Операция — static_assert(sizeof(__m128i) == kBytesInVector);
178 Цикл — for (; begin <= (end - kBytesInVector); begin += kBytesInVector)
180   Объявляет — const __m128i maybe_ptrs = _mm_loadu_si128(reinterpret_cast<__m128i*>(begin));
182   Объявляет — const __m128i vand = _mm_and_si128(maybe_ptrs, regular_pool_mask);
183   Объявляет — const __m128i vcmp = _mm_cmpeq_epi64(vand, vbase);
184   Объявляет — const int mask = _mm_movemask_pd(_mm_castsi128_pd(vcmp));
185   Если (PA_LIKELY(!mask))
186     Переходит к следующей итерации — continue;
189   Если (mask & 0b01)
190     Вызывает derived().CheckPointer(_mm_cvtsi128_si64(maybe_ptrs))
192   Если (mask & 0b10)
195     Объявляет — static constexpr int kSecondWordMask = (3 << 2) | (2 << 0);
196     Объявляет — const __m128i shuffled = _mm_shuffle_epi32(maybe_ptrs, kSecondWordMask);
197     Вызывает derived().CheckPointer(_mm_cvtsi128_si64(shuffled))
201 Вызывает RunUnvectorized(begin, end)
```

<a id="sym-1987392"></a>

## partition_alloc::internal::ScanLoop::RunNEON

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/scan_loop.h, строка 207 · function

```
void partition_alloc::internal::ScanLoop::RunNEON(uintptr_t begin,uintptr_t end)
```

AST · строки 207–235

```
208 Объявляет — static constexpr size_t kAlignmentRequirement = 16;
209 Объявляет — static constexpr size_t kWordsInVector = 2;
210 Объявляет — static constexpr size_t kBytesInVector = kWordsInVector * sizeof(uintptr_t);
211 Вызывает PA_SCAN_DCHECK(!(begin % kAlignmentRequirement))
212 Объявляет — const uint64x2_t vbase = vdupq_n_u64(derived().RegularPoolBase());
215 Объявляет — const uint64x2_t regular_pool_mask = vdupq_n_u64(derived().RegularPoolMask() & kPtrUntagMask);
218 Цикл — for (; begin <= (end - kBytesInVector); begin += kBytesInVector)
220   Объявляет — const uint64x2_t maybe_ptrs = vld1q_u64(reinterpret_cast<uint64_t*>(begin));
221   Объявляет — const uint64x2_t vand = vandq_u64(maybe_ptrs, regular_pool_mask);
222   Объявляет — const uint64x2_t vcmp = vceqq_u64(vand, vbase);
223   Объявляет — const uint32_t max = vmaxvq_u32(vreinterpretq_u32_u64(vcmp));
224   Если (PA_LIKELY(!max))
225     Переходит к следующей итерации — continue;
228   Если (vgetq_lane_u64(vcmp, 0))
229     Вызывает derived().CheckPointer(vgetq_lane_u64(maybe_ptrs, 0))
230   Если (vgetq_lane_u64(vcmp, 1))
231     Вызывает derived().CheckPointer(vgetq_lane_u64(maybe_ptrs, 1))
234 Вызывает RunUnvectorized(begin, end)
```

<a id="sym-1987393"></a>

## partition_alloc::internal::StarScanSnapshot::ViewBase::VisitConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 24 · prototype

```
void partition_alloc::internal::StarScanSnapshot::ViewBase::VisitConcurrently(Function)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987405)

<a id="sym-1987394"></a>

## partition_alloc::internal::StarScanSnapshot::ViewBase::VisitNonConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 27 · prototype

```
void partition_alloc::internal::StarScanSnapshot::ViewBase::VisitNonConcurrently(Function)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987406)

<a id="sym-1987395"></a>

## partition_alloc::internal::StarScanSnapshot::ViewBase::ViewBase

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 30 · function

```
partition_alloc::internal::StarScanSnapshot::ViewBase::ViewBase(SuperPagesWorklist & worklist)
```

AST · строки 30–30

```
30 Инициализирует — : worklist_(worklist)
30 Пустое тело функции.
```

<a id="sym-1987396"></a>

## partition_alloc::internal::StarScanSnapshot::ClearingView::ClearingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 38 · prototype

```
partition_alloc::internal::StarScanSnapshot::ClearingView::ClearingView(StarScanSnapshot & snapshot)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987407)

<a id="sym-1987397"></a>

## partition_alloc::internal::StarScanSnapshot::ScanningView::ScanningView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 42 · prototype

```
partition_alloc::internal::StarScanSnapshot::ScanningView::ScanningView(StarScanSnapshot & snapshot)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987408)

<a id="sym-1987398"></a>

## partition_alloc::internal::StarScanSnapshot::SweepingView::SweepingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 46 · prototype

```
partition_alloc::internal::StarScanSnapshot::SweepingView::SweepingView(StarScanSnapshot & snapshot)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987409)

<a id="sym-1987399"></a>

## partition_alloc::internal::StarScanSnapshot::UnprotectingView::UnprotectingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 50 · prototype

```
partition_alloc::internal::StarScanSnapshot::UnprotectingView::UnprotectingView(StarScanSnapshot & snapshot)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987410)

<a id="sym-1987400"></a>

## partition_alloc::internal::StarScanSnapshot::Create

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 53 · prototype

```
std::unique_ptr<StarScanSnapshot> partition_alloc::internal::StarScanSnapshot::Create(const PCScanInternal &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987401"></a>

## partition_alloc::internal::StarScanSnapshot::StarScanSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 55 · prototype

```
partition_alloc::internal::StarScanSnapshot::StarScanSnapshot(const StarScanSnapshot &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987402"></a>

## partition_alloc::internal::StarScanSnapshot::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 56 · prototype

```
StarScanSnapshot & partition_alloc::internal::StarScanSnapshot::operator =(const StarScanSnapshot &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987403"></a>

## partition_alloc::internal::StarScanSnapshot::~StarScanSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 58 · prototype

```
partition_alloc::internal::StarScanSnapshot::~StarScanSnapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987404"></a>

## partition_alloc::internal::StarScanSnapshot::StarScanSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 61 · prototype

```
partition_alloc::internal::StarScanSnapshot::StarScanSnapshot(const PCScanInternal &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987405"></a>

## partition_alloc::internal::StarScanSnapshot::ViewBase::VisitConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 70 · function

```
void partition_alloc::internal::StarScanSnapshot::ViewBase::VisitConcurrently(Function f)
```

Границы Ctags · строки 70–73

```
71 Объявляет — SuperPagesWorklist::RandomizedView view(worklist_);
72 Вызывает view.Visit(std::move(f))
```

<a id="sym-1987406"></a>

## partition_alloc::internal::StarScanSnapshot::ViewBase::VisitNonConcurrently

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 76 · function

```
void partition_alloc::internal::StarScanSnapshot::ViewBase::VisitNonConcurrently(Function f)
```

Границы Ctags · строки 76–78

```
77 Вызывает worklist_.VisitNonConcurrently(std::move(f))
```

<a id="sym-1987407"></a>

## partition_alloc::internal::StarScanSnapshot::ClearingView::ClearingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 80 · function

```
partition_alloc::internal::StarScanSnapshot::ClearingView::ClearingView(StarScanSnapshot & snapshot)
```

Границы Ctags · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1987408"></a>

## partition_alloc::internal::StarScanSnapshot::ScanningView::ScanningView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 83 · function

```
partition_alloc::internal::StarScanSnapshot::ScanningView::ScanningView(StarScanSnapshot & snapshot)
```

Границы Ctags · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1987409"></a>

## partition_alloc::internal::StarScanSnapshot::SweepingView::SweepingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 86 · function

```
partition_alloc::internal::StarScanSnapshot::SweepingView::SweepingView(StarScanSnapshot & snapshot)
```

Границы Ctags · строки 86–87

```
87 Пустое тело функции.
```

<a id="sym-1987410"></a>

## partition_alloc::internal::StarScanSnapshot::UnprotectingView::UnprotectingView

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/snapshot.h, строка 89 · function

```
partition_alloc::internal::StarScanSnapshot::UnprotectingView::UnprotectingView(StarScanSnapshot & snapshot)
```

Границы Ctags · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-1987411"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stack/stack.h, строка 17 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns the current stack pointer.
TODO(bikineev,1202644): Remove this once base/stack_util.h lands.
```

<a id="sym-1987412"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stack/stack.h, строка 19 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Returns the top of the stack using system API.
```

<a id="sym-1987413"></a>

## partition_alloc::internal::StackVisitor::VisitStack

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stack/stack.h, строка 24 · prototype

```
void partition_alloc::internal::StackVisitor::VisitStack(uintptr_t * stack_ptr,uintptr_t * stack_top)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987414"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stack/stack.h, строка 30 · function

```
meta:class partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Abstraction over the stack. Supports handling of:
- native stack;
- SafeStack: https://releases.llvm.org/10.0.0/tools/clang/docs/SafeStack.html
```

<a id="sym-1987415"></a>

## partition_alloc::internal::StateBitmap::StateBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 90 · prototype

```
partition_alloc::internal::StateBitmap::StateBitmap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987416"></a>

## partition_alloc::internal::StateBitmap::Allocate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 93 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::Allocate(uintptr_t address)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987443)

Комментарий исходника

```
Sets the bits corresponding to |address| as allocated.
```

<a id="sym-1987417"></a>

## partition_alloc::internal::StateBitmap::Quarantine

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 98 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::Quarantine(uintptr_t address,Epoch epoch)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987444)

Комментарий исходника

```
Sets the bits corresponding to |address| as quarantined. Must be called
only once, in which case returns |true|. Otherwise, if the object was
already quarantined or freed before, returns |false|.
```

<a id="sym-1987418"></a>

## partition_alloc::internal::StateBitmap::MarkQuarantinedAsReachable

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 102 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::MarkQuarantinedAsReachable(uintptr_t address,Epoch epoch)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987445)

Комментарий исходника

```
Marks ("promotes") quarantined object. Returns |true| on success, otherwise
|false| if the object was marked before.
```

<a id="sym-1987419"></a>

## partition_alloc::internal::StateBitmap::Free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 106 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::Free(uintptr_t address)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987446)

Комментарий исходника

```
Sets the bits corresponding to |address| as freed.
```

<a id="sym-1987420"></a>

## partition_alloc::internal::StateBitmap::IsAllocated

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 109 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsAllocated(uintptr_t address) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987447)

Комментарий исходника

```
Getters that check object state.
```

<a id="sym-1987421"></a>

## partition_alloc::internal::StateBitmap::IsQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 110 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsQuarantined(uintptr_t address) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987448)

<a id="sym-1987422"></a>

## partition_alloc::internal::StateBitmap::IsFreed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 111 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsFreed(uintptr_t address) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987449)

<a id="sym-1987423"></a>

## partition_alloc::internal::StateBitmap::IterateAllocated

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 118 · prototype

```
void partition_alloc::internal::StateBitmap::IterateAllocated(Callback) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987459)

Комментарий исходника

```
Iterate objects depending on their state.

The callback is of type
void(uintptr_t object_start)
```

<a id="sym-1987424"></a>

## partition_alloc::internal::StateBitmap::IterateQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 122 · prototype

```
void partition_alloc::internal::StateBitmap::IterateQuarantined(Callback) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987460)

Комментарий исходника

```
The callback is of type
void(uintptr_t object_start)
```

<a id="sym-1987425"></a>

## partition_alloc::internal::StateBitmap::IterateQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 127 · prototype

```
void partition_alloc::internal::StateBitmap::IterateQuarantined(size_t epoch,Callback) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987461)

<a id="sym-1987426"></a>

## partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 131 · prototype

```
void partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantined(size_t epoch,Callback) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987462)

Комментарий исходника

```
The callback is of type
void(uintptr_t object_start)
```

<a id="sym-1987427"></a>

## partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantinedAndFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 137 · prototype

```
void partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantinedAndFree(size_t epoch,Callback)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987463)

Комментарий исходника

```
The callback is of type
void(uintptr_t object_start)
The function is similar as above, but it also frees (clears) the iterated
bits.
```

<a id="sym-1987428"></a>

## partition_alloc::internal::StateBitmap::Clear

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 139 · prototype

```
void partition_alloc::internal::StateBitmap::Clear()
```

[Разбор связанной реализации](symbols-1988.md#sym-1987464)

<a id="sym-1987429"></a>

## partition_alloc::internal::StateBitmap::AsAtomicCell

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 142 · function

```
std::atomic<CellType> & partition_alloc::internal::StateBitmap::AsAtomicCell(size_t cell_index)
```

Границы Ctags · строки 142–144

```
143 Возвращает reinterpret_cast<std::atomic<CellType>&>(bitmap_[cell_index])
```

<a id="sym-1987430"></a>

## partition_alloc::internal::StateBitmap::AsAtomicCell

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 145 · function

```
const std::atomic<CellType> & partition_alloc::internal::StateBitmap::AsAtomicCell(size_t cell_index) const
```

Границы Ctags · строки 145–147

```
146 Возвращает reinterpret_cast<const std::atomic<CellType>&>(bitmap_[cell_index])
```

<a id="sym-1987431"></a>

## partition_alloc::internal::StateBitmap::GetBits

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 149 · prototype

```
PA_ALWAYS_INLINE unsigned partition_alloc::internal::StateBitmap::GetBits(uintptr_t address) const
```

[Одноимённые определения макроса](macros.md#macro-611)

Употребления имени в той же области · [строка 300](symbols-1988.md#sym-1987447) · [строка 316](symbols-1988.md#sym-1987449)

<a id="sym-1987432"></a>

## partition_alloc::internal::StateBitmap::FilterQuarantine::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 152 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::FilterQuarantine::operator ()(CellType cell) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987433"></a>

## partition_alloc::internal::StateBitmap::FilterUnmarkedQuarantine::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 157 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::FilterUnmarkedQuarantine::operator ()(CellType cell) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987434"></a>

## partition_alloc::internal::StateBitmap::FilterAllocated::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 162 · prototype

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::FilterAllocated::operator ()(CellType cell) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987435"></a>

## partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::SimpleCallbackForwarder

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 168 · function

```
PA_ALWAYS_INLINE partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::SimpleCallbackForwarder(size_t epoch)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1987436"></a>

## partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 171 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::operator ()(Callback,uintptr_t pointer,CellType bits) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987456)

<a id="sym-1987437"></a>

## partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::QuarantineCallbackForwarder

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 179 · function

```
PA_ALWAYS_INLINE partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::QuarantineCallbackForwarder(size_t epoch)
```

Границы Ctags · строки 179–180

```
180 Пустое тело функции.
```

<a id="sym-1987438"></a>

## partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 183 · prototype

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::operator ()(Callback,uintptr_t pointer,CellType bits) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987457)

<a id="sym-1987439"></a>

## partition_alloc::internal::StateBitmap::IterateImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 193 · prototype

```
void partition_alloc::internal::StateBitmap::IterateImpl(size_t epoch,Callback)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987458)

<a id="sym-1987440"></a>

## partition_alloc::internal::StateBitmap::LoadCell

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 195 · prototype

```
PA_ALWAYS_INLINE CellType partition_alloc::internal::StateBitmap::LoadCell(size_t cell_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987441"></a>

## partition_alloc::internal::StateBitmap::AllocationIndexAndBit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 197 · prototype

```
PA_ALWAYS_INLINE std::pair<size_t,size_t> partition_alloc::internal::StateBitmap::AllocationIndexAndBit(uintptr_t)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987451)

<a id="sym-1987442"></a>

## partition_alloc::internal::StateBitmap::StateBitmap

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 206 · prototype

```
partition_alloc::internal::StateBitmap::StateBitmap()
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987443"></a>

## partition_alloc::internal::StateBitmap::Allocate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 210 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::Allocate(uintptr_t address)
```

AST · строки 210–217

```
212 Вызывает PA_SCAN_DCHECK(IsFreed(address))
213 Объявляет — auto [cell_index, object_bit] = AllocationIndexAndBit(address);
214 Объявляет — const CellType mask = static_cast<CellType>(State::kAlloced) << object_bit;
215 Объявляет — auto& cell = AsAtomicCell(cell_index);
216 Вызывает cell.fetch_or(mask, std::memory_order_relaxed)
```

<a id="sym-1987444"></a>

## partition_alloc::internal::StateBitmap::Quarantine

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 221 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::Quarantine(uintptr_t address,Epoch epoch)
```

AST · строки 221–240

```
227 Операция — static_assert((~static_cast<CellType>(State::kQuarantined1) & kStateMask) == (static_cast<CellType>(State::kQuarantined2) & kStateMask), "kQuarantined1 must be inverted kQuarantined2");
230 Объявляет — const State quarantine_state = epoch & 0b1 ? State::kQuarantined1 : State::kQuarantined2;
232 Объявляет — auto [cell_index, object_bit] = AllocationIndexAndBit(address);
233 Объявляет — const CellType mask = ~(static_cast<CellType>(quarantine_state) << object_bit);
235 Объявляет — auto& cell = AsAtomicCell(cell_index);
236 Объявляет — const CellType cell_before = cell.fetch_and(mask, std::memory_order_relaxed);
238 Возвращает __builtin_popcount(static_cast<unsigned>((cell_before >> object_bit) & kStateMask)) != 1
```

<a id="sym-1987445"></a>

## partition_alloc::internal::StateBitmap::MarkQuarantinedAsReachable

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 245 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::MarkQuarantinedAsReachable(uintptr_t address,Epoch epoch)
```

AST · строки 245–278

```
246 Операция — static_assert((~static_cast<CellType>(State::kQuarantined1) & kStateMask) == (static_cast<CellType>(State::kQuarantined2) & kStateMask), "kQuarantined1 must be inverted kQuarantined2");
249 Объявляет — const State quarantine_state_old = epoch & 0b1 ? State::kQuarantined2 : State::kQuarantined1;
251 Объявляет — auto [cell_index, object_bit] = AllocationIndexAndBit(address);
252 Объявляет — const CellType clear_mask = ~(static_cast<CellType>(State::kAlloced) << object_bit);
254 Объявляет — const CellType set_mask_old = static_cast<CellType>(quarantine_state_old) << object_bit;
256 Объявляет — const CellType xor_mask = static_cast<CellType>(0b11) << object_bit;
257 Объявляет — auto& cell = AsAtomicCell(cell_index);
258 Объявляет — CellType expected = (cell.load(std::memory_order_relaxed) & clear_mask) | set_mask_old;
260 Объявляет — CellType desired = expected ^ xor_mask;
261 Цикл с условием — while (PA_UNLIKELY(!cell.compare_exchange_weak(expected, desired, std::memory_order_relaxed, std::memory_order_relaxed)))
265   Если ((expected & set_mask_old) == 0)
268     Вызывает PA_SCAN_DCHECK( ((expected >> object_bit) & kStateMask) == (~static_cast<CellType>(quarantine_state_old) & kStateMask))
271     Возвращает false
275   Записывает в desired значение expected ^ xor_mask
277 Возвращает true
```

<a id="sym-1987446"></a>

## partition_alloc::internal::StateBitmap::Free

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 282 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::Free(uintptr_t address)
```

AST · строки 282–294

```
287 Операция — static_assert((~static_cast<CellType>(State::kAlloced) & kStateMask) == (static_cast<CellType>(State::kFreed) & kStateMask), "kFreed must be inverted kAlloced");
290 Объявляет — auto [cell_index, object_bit] = AllocationIndexAndBit(address);
291 Объявляет — const CellType mask = ~(static_cast<CellType>(State::kAlloced) << object_bit);
292 Объявляет — auto& cell = AsAtomicCell(cell_index);
293 Вызывает cell.fetch_and(mask, std::memory_order_relaxed)
```

<a id="sym-1987447"></a>

## partition_alloc::internal::StateBitmap::IsAllocated

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 298 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsAllocated(uintptr_t address) const
```

AST · строки 298–301

```
300 Возвращает GetBits(address) == static_cast<unsigned>(State::kAlloced)
```

<a id="sym-1987448"></a>

## partition_alloc::internal::StateBitmap::IsQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 305 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsQuarantined(uintptr_t address) const
```

AST · строки 305–310

```
309 Возвращает __builtin_popcount(GetBits(address)) == 1
```

<a id="sym-1987449"></a>

## partition_alloc::internal::StateBitmap::IsFreed

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 314 · function

```
PA_ALWAYS_INLINE bool partition_alloc::internal::StateBitmap::IsFreed(uintptr_t address) const
```

AST · строки 314–317

```
316 Возвращает GetBits(address) == static_cast<unsigned>(State::kFreed)
```

<a id="sym-1987450"></a>

## partition_alloc::internal::StateBitmap::LoadCell

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 322 · function

```
PA_ALWAYS_INLINE typename StateBitmap<PageSize,PageAlignment,AllocationAlignment>::CellType partition_alloc::internal::StateBitmap::LoadCell(size_t cell_index) const
```

AST · строки 322–325

```
324 Возвращает AsAtomicCell(cell_index).load(std::memory_order_relaxed)
```

<a id="sym-1987451"></a>

## partition_alloc::internal::StateBitmap::AllocationIndexAndBit

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 330 · function

```
PA_ALWAYS_INLINE std::pair<size_t,size_t> partition_alloc::internal::StateBitmap::AllocationIndexAndBit(uintptr_t address)
```

AST · строки 330–338

```
331 Объявляет — const uintptr_t offset_in_page = address & kPageOffsetMask;
332 Объявляет — const size_t allocation_number = (offset_in_page / kAllocationAlignment) * kBitsNeededForAllocation;
334 Объявляет — const size_t cell_index = allocation_number / kBitsPerCell;
335 Вызывает PA_SCAN_DCHECK(kBitmapSize > cell_index)
336 Объявляет — const size_t bit = allocation_number % kBitsPerCell;
337 Возвращает {cell_index, bit}
```

<a id="sym-1987452"></a>

## partition_alloc::internal::StateBitmap::GetBits

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 341 · function

```
unsigned partition_alloc::internal::StateBitmap::GetBits(uintptr_t address) const
```

AST · строки 341–345

```
343 Объявляет — auto [cell_index, object_bit] = AllocationIndexAndBit(address);
344 Возвращает (LoadCell(cell_index) >> object_bit) & kStateMask
```

<a id="sym-1987453"></a>

## partition_alloc::internal::StateBitmap::FilterQuarantine::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 349 · function

```
bool partition_alloc::internal::StateBitmap::FilterQuarantine::operator ()(CellType bits) const
```

AST · строки 349–351

```
350 Возвращает __builtin_popcount(bits) == 1
```

<a id="sym-1987454"></a>

## partition_alloc::internal::StateBitmap::FilterUnmarkedQuarantine::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 355 · function

```
bool partition_alloc::internal::StateBitmap::FilterUnmarkedQuarantine::operator ()(CellType bits) const
```

AST · строки 355–362

```
361 Возвращает bits - (epoch & 0b01) == 0b01
```

<a id="sym-1987455"></a>

## partition_alloc::internal::StateBitmap::FilterAllocated::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 366 · function

```
bool partition_alloc::internal::StateBitmap::FilterAllocated::operator ()(CellType bits) const
```

AST · строки 366–368

```
367 Возвращает bits == 0b11
```

<a id="sym-1987456"></a>

## partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 374 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::SimpleCallbackForwarder::operator ()(Callback callback,uintptr_t pointer,CellType bits) const
```

Передаёт управление callback с аргументами pointer. Сам вызов записан как отдельная инструкция.

AST · строки 374–378

```
377 Вызывает callback(pointer)
```

<a id="sym-1987457"></a>

## partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 384 · function

```
PA_ALWAYS_INLINE void partition_alloc::internal::StateBitmap::QuarantineCallbackForwarder::operator ()(Callback callback,uintptr_t pointer,CellType bits) const
```

AST · строки 384–388

```
387 Вызывает callback(pointer, !is_unmarked(bits))
```

<a id="sym-1987458"></a>

## partition_alloc::internal::StateBitmap::IterateImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 396 · function

```
void partition_alloc::internal::StateBitmap::IterateImpl(size_t epoch,Callback callback)
```

AST · строки 396–434

```
400 Объявляет — Filter filter{epoch};
401 Объявляет — CallbackForwarder callback_forwarder{epoch};
402 Объявляет — const uintptr_t base = reinterpret_cast<uintptr_t>(this) & kPageBaseMask;
403 Цикл — for (size_t cell_index = 0; cell_index < kBitmapSize; ++cell_index)
404   Объявляет — CellType value = LoadCell(cell_index);
405   Цикл с условием — while (value)
406     Объявляет — const size_t trailing_zeroes = static_cast<size_t>(base::bits::CountTrailingZeroBits(value) & ~0b1);
408     Объявляет — const size_t clear_value_mask = ~(static_cast<CellType>(kStateMask) << trailing_zeroes);
410     Объявляет — const CellType bits = (value >> trailing_zeroes) & kStateMask;
411     Если (!filter(bits))
413       Обновляет value операцией &= с clear_value_mask
414       Переходит к следующей итерации — continue;
416     Объявляет — const size_t object_number = (cell_index * kBitsPerCell) + trailing_zeroes;
418     Объявляет — const uintptr_t object_address = base + (object_number * kAllocationAlignment / kBitsNeededForAllocation);
422     Вызывает callback_forwarder(callback, object_address, bits)
424     Если (Clear)
426       Вызывает AsAtomicCell(cell_index) .fetch_and(clear_value_mask, std::memory_order_relaxed)
431     Обновляет value операцией &= с clear_value_mask
```

<a id="sym-1987459"></a>

## partition_alloc::internal::StateBitmap::IterateAllocated

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 439 · function

```
void partition_alloc::internal::StateBitmap::IterateAllocated(Callback callback) const
```

AST · строки 439–444

```
441 Вызывает const_cast<StateBitmap*>(this) ->IterateImpl<FilterAllocated, SimpleCallbackForwarder, Callback, false>( 0, std::move(callback))
```

<a id="sym-1987460"></a>

## partition_alloc::internal::StateBitmap::IterateQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 449 · function

```
void partition_alloc::internal::StateBitmap::IterateQuarantined(Callback callback) const
```

AST · строки 449–454

```
451 Вызывает const_cast<StateBitmap*>(this) ->IterateImpl<FilterQuarantine, SimpleCallbackForwarder, Callback, false>( 0, std::move(callback))
```

<a id="sym-1987461"></a>

## partition_alloc::internal::StateBitmap::IterateQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 459 · function

```
void partition_alloc::internal::StateBitmap::IterateQuarantined(size_t epoch,Callback callback) const
```

AST · строки 459–465

```
462 Вызывает const_cast<StateBitmap*>(this) ->IterateImpl<FilterQuarantine, QuarantineCallbackForwarder, Callback, false>(epoch, std::move(callback))
```

<a id="sym-1987462"></a>

## partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantined

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 470 · function

```
void partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantined(size_t epoch,Callback callback) const
```

AST · строки 470–474

```
471 Вызывает const_cast<StateBitmap*>(this) ->IterateImpl<FilterUnmarkedQuarantine, SimpleCallbackForwarder, Callback, false>(epoch, std::move(callback))
```

<a id="sym-1987463"></a>

## partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantinedAndFree

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 479 · function

```
void partition_alloc::internal::StateBitmap::IterateUnmarkedQuarantinedAndFree(size_t epoch,Callback callback)
```

AST · строки 479–482

```
480 Вызывает IterateImpl<FilterUnmarkedQuarantine, SimpleCallbackForwarder, Callback, true>(epoch, std::move(callback))
```

<a id="sym-1987464"></a>

## partition_alloc::internal::StateBitmap::Clear

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/state_bitmap.h, строка 485 · function

```
void partition_alloc::internal::StateBitmap::Clear()
```

AST · строки 485–487

```
486 Вызывает std::fill(bitmap_.begin(), bitmap_.end(), '\0')
```

<a id="sym-1987465"></a>

## partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterBeginEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 84 · prototype

```
void partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterBeginEventFromCurrentThread(IdType id)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987492)

<a id="sym-1987466"></a>

## partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterEndEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 85 · prototype

```
void partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterEndEventFromCurrentThread(IdType id)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987493)

<a id="sym-1987467"></a>

## partition_alloc::internal::StatsCollector::DeferredTraceEventMap::get_underlying_map_unsafe

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 87 · function

```
const UnderlyingMap & partition_alloc::internal::StatsCollector::DeferredTraceEventMap::get_underlying_map_unsafe() const
```

Границы Ctags · строки 87–87

```
87 Возвращает events_
```

<a id="sym-1987468"></a>

## partition_alloc::internal::StatsCollector::Scope::Scope

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 97 · function

```
partition_alloc::internal::StatsCollector::Scope::Scope(StatsCollector & stats,IdType<context> type)
```

AST · строки 97–100

```
98 Инициализирует — : stats_(stats), type_(type)
99 Вызывает stats_.RegisterBeginEventFromCurrentThread(type)
```

<a id="sym-1987469"></a>

## partition_alloc::internal::StatsCollector::Scope::Scope

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 102 · prototype

```
partition_alloc::internal::StatsCollector::Scope::Scope(const Scope &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987470"></a>

## partition_alloc::internal::StatsCollector::Scope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 103 · prototype

```
Scope & partition_alloc::internal::StatsCollector::Scope::operator =(const Scope &)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987471"></a>

## partition_alloc::internal::StatsCollector::Scope::~Scope

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 105 · function

```
partition_alloc::internal::StatsCollector::Scope::~Scope()
```

Передаёт управление stats_.RegisterEndEventFromCurrentThread с аргументами type_. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает stats_.RegisterEndEventFromCurrentThread(type_)
```

<a id="sym-1987472"></a>

## partition_alloc::internal::StatsCollector::StatsCollector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 115 · prototype

```
partition_alloc::internal::StatsCollector::StatsCollector(const char * process_name,size_t quarantine_last_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987473"></a>

## partition_alloc::internal::StatsCollector::StatsCollector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 117 · prototype

```
partition_alloc::internal::StatsCollector::StatsCollector(const StatsCollector &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987474"></a>

## partition_alloc::internal::StatsCollector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 118 · prototype

```
StatsCollector & partition_alloc::internal::StatsCollector::operator =(const StatsCollector &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987475"></a>

## partition_alloc::internal::StatsCollector::~StatsCollector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 120 · prototype

```
partition_alloc::internal::StatsCollector::~StatsCollector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987476"></a>

## partition_alloc::internal::StatsCollector::IncreaseSurvivedQuarantineSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 122 · function

```
void partition_alloc::internal::StatsCollector::IncreaseSurvivedQuarantineSize(size_t size)
```

Передаёт управление survived_quarantine_size_.fetch_add с аргументами size, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 122–124

```
123 Вызывает survived_quarantine_size_.fetch_add(size, std::memory_order_relaxed)
```

<a id="sym-1987477"></a>

## partition_alloc::internal::StatsCollector::survived_quarantine_size

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 125 · function

```
size_t partition_alloc::internal::StatsCollector::survived_quarantine_size() const
```

Возвращает результат survived_quarantine_size_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает survived_quarantine_size_.load(std::memory_order_relaxed)
```

<a id="sym-1987478"></a>

## partition_alloc::internal::StatsCollector::IncreaseSweptSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 129 · function

```
void partition_alloc::internal::StatsCollector::IncreaseSweptSize(size_t size)
```

AST · строки 129–129

```
129 Обновляет swept_size_ операцией += с size
```

<a id="sym-1987479"></a>

## partition_alloc::internal::StatsCollector::swept_size

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 130 · function

```
size_t partition_alloc::internal::StatsCollector::swept_size() const
```

AST · строки 130–130

```
130 Возвращает swept_size_
```

<a id="sym-1987480"></a>

## partition_alloc::internal::StatsCollector::IncreaseDiscardedQuarantineSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 132 · function

```
void partition_alloc::internal::StatsCollector::IncreaseDiscardedQuarantineSize(size_t size)
```

AST · строки 132–134

```
133 Обновляет discarded_quarantine_size_ операцией += с size
```

<a id="sym-1987481"></a>

## partition_alloc::internal::StatsCollector::GetOverallTime

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 136 · prototype

```
base::TimeDelta partition_alloc::internal::StatsCollector::GetOverallTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987482"></a>

## partition_alloc::internal::StatsCollector::ReportTracesAndHists

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 137 · prototype

```
void partition_alloc::internal::StatsCollector::ReportTracesAndHists(partition_alloc::StatsReporter & reporter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987483"></a>

## partition_alloc::internal::StatsCollector::ToUMAString

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 143 · prototype

```
MetadataString partition_alloc::internal::StatsCollector::ToUMAString(ScannerId id) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987494)

<a id="sym-1987484"></a>

## partition_alloc::internal::StatsCollector::ToUMAString

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 144 · prototype

```
MetadataString partition_alloc::internal::StatsCollector::ToUMAString(MutatorId id) const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987495)

<a id="sym-1987485"></a>

## partition_alloc::internal::StatsCollector::RegisterBeginEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 146 · function

```
void partition_alloc::internal::StatsCollector::RegisterBeginEventFromCurrentThread(MutatorId id)
```

Передаёт управление mutator_trace_events_.RegisterBeginEventFromCurrentThread с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 146–148

```
147 Вызывает mutator_trace_events_.RegisterBeginEventFromCurrentThread(id)
```

<a id="sym-1987486"></a>

## partition_alloc::internal::StatsCollector::RegisterEndEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 149 · function

```
void partition_alloc::internal::StatsCollector::RegisterEndEventFromCurrentThread(MutatorId id)
```

Передаёт управление mutator_trace_events_.RegisterEndEventFromCurrentThread с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 149–151

```
150 Вызывает mutator_trace_events_.RegisterEndEventFromCurrentThread(id)
```

<a id="sym-1987487"></a>

## partition_alloc::internal::StatsCollector::RegisterBeginEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 152 · function

```
void partition_alloc::internal::StatsCollector::RegisterBeginEventFromCurrentThread(ScannerId id)
```

Передаёт управление scanner_trace_events_.RegisterBeginEventFromCurrentThread с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 152–154

```
153 Вызывает scanner_trace_events_.RegisterBeginEventFromCurrentThread(id)
```

<a id="sym-1987488"></a>

## partition_alloc::internal::StatsCollector::RegisterEndEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 155 · function

```
void partition_alloc::internal::StatsCollector::RegisterEndEventFromCurrentThread(ScannerId id)
```

Передаёт управление scanner_trace_events_.RegisterEndEventFromCurrentThread с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 155–157

```
156 Вызывает scanner_trace_events_.RegisterEndEventFromCurrentThread(id)
```

<a id="sym-1987489"></a>

## partition_alloc::internal::StatsCollector::GetTimeImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 160 · prototype

```
base::TimeDelta partition_alloc::internal::StatsCollector::GetTimeImpl(const DeferredTraceEventMap<context> & event_map,IdType<context> id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987490"></a>

## partition_alloc::internal::StatsCollector::ReportTracesAndHistsImpl

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 164 · prototype

```
void partition_alloc::internal::StatsCollector::ReportTracesAndHistsImpl(partition_alloc::StatsReporter & reporter,const DeferredTraceEventMap<context> & event_map) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987491"></a>

## partition_alloc::internal::StatsCollector::ReportSurvivalRate

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 168 · prototype

```
void partition_alloc::internal::StatsCollector::ReportSurvivalRate(partition_alloc::StatsReporter & reporter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987492"></a>

## partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterBeginEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 182 · function

```
void partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterBeginEventFromCurrentThread(IdType id)
```

Границы Ctags · строки 182–191

```
183 Объявляет — std::lock_guard<std::mutex> lock(mutex_);
184 Объявляет — const auto tid = base::PlatformThread::CurrentId();
185 Объявляет — const auto now = base::TimeTicks::Now();
186 Объявляет — auto& event_array = events_[tid];
187 Объявляет — auto& event = event_array[static_cast<size_t>(id)];
188 Вызывает PA_DCHECK(event.start_time.is_null())
189 Вызывает PA_DCHECK(event.end_time.is_null())
190 Записывает в event.start_time значение now
```

<a id="sym-1987493"></a>

## partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterEndEventFromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 195 · function

```
void partition_alloc::internal::StatsCollector::DeferredTraceEventMap::RegisterEndEventFromCurrentThread(IdType id)
```

Границы Ctags · строки 195–204

```
196 Объявляет — std::lock_guard<std::mutex> lock(mutex_);
197 Объявляет — const auto tid = base::PlatformThread::CurrentId();
198 Объявляет — const auto now = base::TimeTicks::Now();
199 Объявляет — auto& event_array = events_[tid];
200 Объявляет — auto& event = event_array[static_cast<size_t>(id)];
201 Вызывает PA_DCHECK(!event.start_time.is_null())
202 Вызывает PA_DCHECK(event.end_time.is_null())
203 Записывает в event.end_time значение now
```

<a id="sym-1987494"></a>

## partition_alloc::internal::StatsCollector::ToUMAString

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 206 · function

```
StatsCollector::MetadataString partition_alloc::internal::StatsCollector::ToUMAString(ScannerId id) const
```

AST · строки 206–222

```
208 Вызывает PA_DCHECK(process_name_)
209 Объявляет — const MetadataString process_name = process_name_;
210 Выбор ветви — switch (id)
211   Ветка ScannerId::kClear
212     Возвращает "PA.PCScan." + process_name + ".Scanner.Clear"
213   Ветка ScannerId::kScan
214     Возвращает "PA.PCScan." + process_name + ".Scanner.Scan"
215   Ветка ScannerId::kSweep
216     Возвращает "PA.PCScan." + process_name + ".Scanner.Sweep"
217   Ветка ScannerId::kOverall
218     Возвращает "PA.PCScan." + process_name + ".Scanner"
219   Ветка ScannerId::kNumIds
220     Вызывает __builtin_unreachable()
```

<a id="sym-1987495"></a>

## partition_alloc::internal::StatsCollector::ToUMAString

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_collector.h, строка 224 · function

```
StatsCollector::MetadataString partition_alloc::internal::StatsCollector::ToUMAString(MutatorId id) const
```

AST · строки 224–240

```
226 Вызывает PA_DCHECK(process_name_)
227 Объявляет — const MetadataString process_name = process_name_;
228 Выбор ветви — switch (id)
229   Ветка MutatorId::kClear
230     Возвращает "PA.PCScan." + process_name + ".Mutator.Clear"
231   Ветка MutatorId::kScanStack
232     Возвращает "PA.PCScan." + process_name + ".Mutator.ScanStack"
233   Ветка MutatorId::kScan
234     Возвращает "PA.PCScan." + process_name + ".Mutator.Scan"
235   Ветка MutatorId::kOverall
236     Возвращает "PA.PCScan." + process_name + ".Mutator"
237   Ветка MutatorId::kNumIds
238     Вызывает __builtin_unreachable()
```

<a id="sym-1987496"></a>

## partition_alloc::StatsReporter::ReportTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_reporter.h, строка 18 · function

```
void partition_alloc::StatsReporter::ReportTraceEvent(internal::StatsCollector::ScannerId id,internal::base::PlatformThreadId tid,int64_t start_time_ticks_internal_value,int64_t end_time_ticks_internal_value)
```

AST · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-1987497"></a>

## partition_alloc::StatsReporter::ReportTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_reporter.h, строка 22 · function

```
void partition_alloc::StatsReporter::ReportTraceEvent(internal::StatsCollector::MutatorId id,internal::base::PlatformThreadId tid,int64_t start_time_ticks_internal_value,int64_t end_time_ticks_internal_value)
```

AST · строки 22–25

```
25 Пустое тело функции.
```

<a id="sym-1987498"></a>

## partition_alloc::StatsReporter::ReportSurvivedQuarantineSize

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_reporter.h, строка 27 · function

```
void partition_alloc::StatsReporter::ReportSurvivedQuarantineSize(size_t survived_size)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1987499"></a>

## partition_alloc::StatsReporter::ReportSurvivedQuarantinePercent

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_reporter.h, строка 29 · function

```
void partition_alloc::StatsReporter::ReportSurvivedQuarantinePercent(double survivied_rate)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1987500"></a>

## partition_alloc::StatsReporter::ReportStats

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/stats_reporter.h, строка 31 · function

```
void partition_alloc::StatsReporter::ReportStats(const char * stats_name,int64_t sample_in_usec)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1987501"></a>

## partition_alloc::internal::WriteProtector::~WriteProtector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 24 · prototype

```
partition_alloc::internal::WriteProtector::~WriteProtector()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987502"></a>

## partition_alloc::internal::WriteProtector::ProtectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 26 · prototype

```
void partition_alloc::internal::WriteProtector::ProtectPages(uintptr_t begin,size_t length)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987503"></a>

## partition_alloc::internal::WriteProtector::UnprotectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 27 · prototype

```
void partition_alloc::internal::WriteProtector::UnprotectPages(uintptr_t begin,size_t length)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987504"></a>

## partition_alloc::internal::WriteProtector::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 29 · prototype

```
bool partition_alloc::internal::WriteProtector::IsEnabled() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987505"></a>

## partition_alloc::internal::WriteProtector::SupportedClearType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 31 · prototype

```
PCScan::ClearType partition_alloc::internal::WriteProtector::SupportedClearType() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987506"></a>

## partition_alloc::internal::NoWriteProtector::ProtectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 36 · function

```
void partition_alloc::internal::NoWriteProtector::ProtectPages(uintptr_t,size_t)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1987507"></a>

## partition_alloc::internal::NoWriteProtector::UnprotectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 37 · function

```
void partition_alloc::internal::NoWriteProtector::UnprotectPages(uintptr_t,size_t)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1987508"></a>

## partition_alloc::internal::NoWriteProtector::SupportedClearType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 38 · prototype

```
PCScan::ClearType partition_alloc::internal::NoWriteProtector::SupportedClearType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987509"></a>

## partition_alloc::internal::NoWriteProtector::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 39 · prototype

```
bool partition_alloc::internal::NoWriteProtector::IsEnabled() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987510)

<a id="sym-1987510"></a>

## partition_alloc::internal::NoWriteProtector::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 42 · function

```
bool partition_alloc::internal::NoWriteProtector::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–44

```
43 Возвращает false
```

<a id="sym-1987511"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::UserFaultFDWriteProtector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 49 · prototype

```
partition_alloc::internal::UserFaultFDWriteProtector::UserFaultFDWriteProtector()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987512"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::UserFaultFDWriteProtector

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 51 · prototype

```
partition_alloc::internal::UserFaultFDWriteProtector::UserFaultFDWriteProtector(const UserFaultFDWriteProtector &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987513"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 52 · prototype

```
UserFaultFDWriteProtector & partition_alloc::internal::UserFaultFDWriteProtector::operator =(const UserFaultFDWriteProtector &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987514"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::ProtectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 55 · prototype

```
void partition_alloc::internal::UserFaultFDWriteProtector::ProtectPages(uintptr_t,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987515"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::UnprotectPages

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 56 · prototype

```
void partition_alloc::internal::UserFaultFDWriteProtector::UnprotectPages(uintptr_t,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987516"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::SupportedClearType

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 58 · prototype

```
PCScan::ClearType partition_alloc::internal::UserFaultFDWriteProtector::SupportedClearType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987517"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 60 · prototype

```
bool partition_alloc::internal::UserFaultFDWriteProtector::IsEnabled() const
```

[Разбор связанной реализации](symbols-1988.md#sym-1987519)

<a id="sym-1987518"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::IsSupported

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 63 · prototype

```
bool partition_alloc::internal::UserFaultFDWriteProtector::IsSupported() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1988.md#sym-1987519)

<a id="sym-1987519"></a>

## partition_alloc::internal::UserFaultFDWriteProtector::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/starscan/write_protector.h, строка 68 · function

```
bool partition_alloc::internal::UserFaultFDWriteProtector::IsEnabled() const
```

Возвращает результат IsSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает IsSupported()
```

<a id="sym-1987520"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 35 · prototype

```
partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Разбор связанной реализации](symbols-1987.md#sym-1986395)

Комментарий исходника

```
Changes the memory tagging mode for the calling thread.
```

<a id="sym-1987521"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 50 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Changes the memory tagging mode for all threads in the current process.
```

<a id="sym-1987522"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 55 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Gets the memory tagging mode for the calling thread.
```

<a id="sym-1987523"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 61 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Called by the partition allocator after initial startup, this detects MTE
support in the current CPU and replaces the active tagging intrinsics with
MTE versions if needed.
```

<a id="sym-1987524"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 79 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987525"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 81 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987526"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 83 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987527"></a>

## partition_alloc::internal::TagMemoryRangeIncrement

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 92 · function

```
PA_ALWAYS_INLINE T * partition_alloc::internal::TagMemoryRangeIncrement(T * ptr,size_t size)
```

AST · строки 92–98

```
93 Ветка препроцессора — #if defined(PA_HAS_MEMORY_TAGGING)
94   Возвращает reinterpret_cast<T*>(global_tag_memory_range_increment_fn(ptr, size))
95   Ветка препроцессора — #else
96     Возвращает ptr
```

<a id="sym-1987528"></a>

## partition_alloc::internal::TagMemoryRangeIncrement

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 99 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::TagMemoryRangeIncrement(uintptr_t ptr,size_t size)
```

AST · строки 99–101

```
100 Возвращает TagMemoryRangeIncrement(reinterpret_cast<void*>(ptr), size)
```

<a id="sym-1987529"></a>

## partition_alloc::internal::TagMemoryRangeRandomly

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 108 · function

```
PA_ALWAYS_INLINE T * partition_alloc::internal::TagMemoryRangeRandomly(T * ptr,size_t size,uint64_t mask=0u)
```

AST · строки 108–117

```
111 Ветка препроцессора — #if defined(PA_HAS_MEMORY_TAGGING)
112   Возвращает reinterpret_cast<T*>( global_tag_memory_range_randomly_fn(ptr, size, mask))
114   Ветка препроцессора — #else
115     Возвращает ptr
```

<a id="sym-1987530"></a>

## partition_alloc::internal::TagMemoryRangeRandomly

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 118 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::TagMemoryRangeRandomly(uintptr_t ptr,size_t size,uint64_t mask=0u)
```

AST · строки 118–122

```
121 Возвращает TagMemoryRangeRandomly(reinterpret_cast<void*>(ptr), size, mask)
```

<a id="sym-1987531"></a>

## partition_alloc::internal::TagPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 126 · function

```
PA_ALWAYS_INLINE T * partition_alloc::internal::TagPtr(T * ptr)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(PA_HAS_MEMORY_TAGGING)
128   Возвращает reinterpret_cast<T*>(global_remask_void_ptr_fn(ptr))
129   Ветка препроцессора — #else
130     Возвращает ptr
```

<a id="sym-1987532"></a>

## partition_alloc::internal::TagAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 136 · function

```
PA_ALWAYS_INLINE void * partition_alloc::internal::TagAddr(uintptr_t address)
```

AST · строки 136–138

```
137 Возвращает TagPtr(reinterpret_cast<void*>(address))
```

<a id="sym-1987533"></a>

## partition_alloc::internal::UntagAddr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 141 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::internal::UntagAddr(uintptr_t address)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(PA_HAS_MEMORY_TAGGING)
143   Возвращает address & internal::kPtrUntagMask
144   Ветка препроцессора — #else
145     Возвращает address
```

<a id="sym-1987534"></a>

## partition_alloc::UntagPtr

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/tagging.h, строка 153 · function

```
PA_ALWAYS_INLINE uintptr_t partition_alloc::UntagPtr(T * ptr)
```

AST · строки 153–155

```
154 Возвращает internal::UntagAddr(reinterpret_cast<uintptr_t>(ptr))
```

<a id="sym-1987535"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/thread_cache.h, строка 72 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987536"></a>

## partition_alloc::internal::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/thread_cache.h, строка 80 · prototype

```
partition_alloc::internal::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

<a id="sym-1987537"></a>

## partition_alloc::PA_COMPONENT_EXPORT

Source/ThirdParty/WebRTC/5414/Include/base/allocator/partition_allocator/thread_cache.h, строка 102 · function

```
meta:class partition_alloc::PA_COMPONENT_EXPORT(PARTITION_ALLOC)
```

[Одноимённые определения макроса](macros.md#macro-1629)

Комментарий исходника

```
Global registry of all ThreadCache instances.

This class cannot allocate in the (Un)registerThreadCache() functions, as
they are called from ThreadCache constructor, which is from within the
allocator. However the other members can allocate.
```

<a id="sym-1987538"></a>

## base::AtExitManager::AtExitManager

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 36 · prototype

```
base::AtExitManager::AtExitManager()
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается AtExitManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1987539"></a>

## base::AtExitManager::AtExitManager

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 37 · prototype

```
base::AtExitManager::AtExitManager(const AtExitManager &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987540"></a>

## base::AtExitManager::operator =

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 38 · prototype

```
AtExitManager & base::AtExitManager::operator =(const AtExitManager &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987541"></a>

## base::AtExitManager::~AtExitManager

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 42 · prototype

```
base::AtExitManager::~AtExitManager()
```

Комментарий исходника

```
The dtor calls all the registered callbacks. Do not try to register more
callbacks after this point.
```

<a id="sym-1987542"></a>

## base::AtExitManager::RegisterCallback

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 46 · prototype

```
void base::AtExitManager::RegisterCallback(AtExitCallbackType func,void * param)
```

Комментарий исходника

```
Registers the specified function to be called at exit. The prototype of
the callback function is void func(void*).
```

<a id="sym-1987543"></a>

## base::AtExitManager::RegisterTask

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 49 · prototype

```
void base::AtExitManager::RegisterTask(base::OnceClosure task)
```

Комментарий исходника

```
Registers the specified task to be called at exit.
```

<a id="sym-1987544"></a>

## base::AtExitManager::ProcessCallbacksNow

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 53 · prototype

```
void base::AtExitManager::ProcessCallbacksNow()
```

Комментарий исходника

```
Calls the functions registered with RegisterCallback in LIFO order. It
is possible to register new callbacks after calling this function.
```

<a id="sym-1987545"></a>

## base::AtExitManager::DisableAllAtExitManagers

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 57 · prototype

```
void base::AtExitManager::DisableAllAtExitManagers()
```

Комментарий исходника

```
Disable all registered at-exit callbacks. This is used only in a single-
process mode.
```

<a id="sym-1987546"></a>

## base::AtExitManager::AtExitManager

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 64 · prototype

```
base::AtExitManager::AtExitManager(bool shadow)
```

Комментарий исходника

```
This constructor will allow this instance of AtExitManager to be created
even if one already exists.  This should only be used for testing!
AtExitManagers are kept on a global stack, and it will be removed during
destruction.  This allows you to shadow another AtExitManager.
```

<a id="sym-1987547"></a>

## base::AtExitManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 69 · prototype

```
base::stack<base::OnceClosure> stack_ base::AtExitManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1987548"></a>

## base::AtExitManager::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 72 · prototype

```
bool processing_callbacks_ base::AtExitManager::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1987549"></a>

## base::ShadowingAtExitManager::ShadowingAtExitManager

Source/ThirdParty/WebRTC/5414/Include/base/at_exit.h, строка 82 · function

```
base::ShadowingAtExitManager::ShadowingAtExitManager()
```

AST · строки 82–82

```
82 Инициализирует — : AtExitManager(true)
82 Пустое тело функции.
```

<a id="sym-1987550"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 17 · function

```
base::AtomicRefCount::AtomicRefCount()
```

AST · строки 17–17

```
17 Инициализирует — : ref_count_(0)
17 Пустое тело функции.
```

<a id="sym-1987551"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 18 · function

```
base::AtomicRefCount::AtomicRefCount(int initial_value)
```

AST · строки 18–19

```
19 Инициализирует — : ref_count_(initial_value)
19 Пустое тело функции.
```

<a id="sym-1987552"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 23 · function

```
int base::AtomicRefCount::Increment()
```

Возвращает результат Increment с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Increment(1)
```

<a id="sym-1987553"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 27 · function

```
int base::AtomicRefCount::Increment(int increment)
```

Возвращает результат ref_count_.fetch_add с аргументами increment, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает ref_count_.fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1987554"></a>

## base::AtomicRefCount::Decrement

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 34 · function

```
bool base::AtomicRefCount::Decrement()
```

AST · строки 34–40

```
39 Возвращает ref_count_.fetch_sub(1, std::memory_order_acq_rel) != 1
```

<a id="sym-1987555"></a>

## base::AtomicRefCount::IsOne

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 48 · function

```
bool base::AtomicRefCount::IsOne() const
```

AST · строки 48–48

```
48 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-1987556"></a>

## base::AtomicRefCount::IsZero

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 53 · function

```
bool base::AtomicRefCount::IsZero() const
```

AST · строки 53–55

```
54 Возвращает ref_count_.load(std::memory_order_acquire) == 0
```

<a id="sym-1987557"></a>

## base::AtomicRefCount::SubtleRefCountForDebug

Source/ThirdParty/WebRTC/5414/Include/base/atomic_ref_count.h, строка 59 · function

```
int base::AtomicRefCount::SubtleRefCountForDebug() const
```

Возвращает результат ref_count_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает ref_count_.load(std::memory_order_relaxed)
```

<a id="sym-1987558"></a>

## base::AtomicSequenceNumber::AtomicSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/base/atomic_sequence_num.h, строка 17 · prototype

```
base::AtomicSequenceNumber::AtomicSequenceNumber()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987559"></a>

## base::AtomicSequenceNumber::AtomicSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/base/atomic_sequence_num.h, строка 18 · prototype

```
base::AtomicSequenceNumber::AtomicSequenceNumber(const AtomicSequenceNumber &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987560"></a>

## base::AtomicSequenceNumber::operator =

Source/ThirdParty/WebRTC/5414/Include/base/atomic_sequence_num.h, строка 19 · prototype

```
AtomicSequenceNumber & base::AtomicSequenceNumber::operator =(const AtomicSequenceNumber &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987561"></a>

## base::AtomicSequenceNumber::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/atomic_sequence_num.h, строка 23 · function

```
int base::AtomicSequenceNumber::GetNext()
```

Возвращает результат seq_.fetch_add с аргументами 1, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает seq_.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1987562"></a>

## base::subtle::NoBarrier_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 71 · prototype

```
Atomic32 base::subtle::NoBarrier_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987592)

Комментарий исходника

```
Atomically execute:
result = *ptr;
if (*ptr == old_value)
*ptr = new_value;
return result;

I.e., replace "*ptr" with "new_value" if "*ptr" used to be "old_value".
Always return the old value of "*ptr"

This routine implies no memory barriers.
```

<a id="sym-1987563"></a>

## base::subtle::NoBarrier_AtomicExchange

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 77 · prototype

```
Atomic32 base::subtle::NoBarrier_AtomicExchange(volatile Atomic32 * ptr,Atomic32 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987593)

Комментарий исходника

```
Atomically store new_value into *ptr, returning the previous value held in
*ptr.  This routine implies no memory barriers.
```

<a id="sym-1987564"></a>

## base::subtle::NoBarrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 81 · prototype

```
Atomic32 base::subtle::NoBarrier_AtomicIncrement(volatile Atomic32 * ptr,Atomic32 increment)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987594)

Комментарий исходника

```
Atomically increment *ptr by "increment".  Returns the new value of
*ptr with the increment applied.  This routine implies no memory barriers.
```

<a id="sym-1987565"></a>

## base::subtle::Barrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 83 · prototype

```
Atomic32 base::subtle::Barrier_AtomicIncrement(volatile Atomic32 * ptr,Atomic32 increment)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987595)

<a id="sym-1987566"></a>

## base::subtle::Acquire_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 94 · prototype

```
Atomic32 base::subtle::Acquire_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987596)

Комментарий исходника

```
These following lower-level operations are typically useful only to people
implementing higher-level synchronization operations like spinlocks,
mutexes, and condition-variables.  They combine CompareAndSwap(), a load, or
a store with appropriate memory-ordering instructions.  "Acquire" operations
ensure that no later memory access can be reordered ahead of the operation.
"Release" operations ensure that no previous memory access can be reordered
after the operation.  "Barrier" operations have both "Acquire" and "Release"
semantics.
```

<a id="sym-1987567"></a>

## base::subtle::Release_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 97 · prototype

```
Atomic32 base::subtle::Release_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987597)

<a id="sym-1987568"></a>

## base::subtle::NoBarrier_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 101 · prototype

```
void base::subtle::NoBarrier_Store(volatile Atomic32 * ptr,Atomic32 value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987598)

<a id="sym-1987569"></a>

## base::subtle::Release_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 102 · prototype

```
void base::subtle::Release_Store(volatile Atomic32 * ptr,Atomic32 value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987599)

<a id="sym-1987570"></a>

## base::subtle::NoBarrier_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 104 · prototype

```
Atomic32 base::subtle::NoBarrier_Load(volatile const Atomic32 * ptr)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987600)

<a id="sym-1987571"></a>

## base::subtle::Acquire_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 105 · prototype

```
Atomic32 base::subtle::Acquire_Load(volatile const Atomic32 * ptr)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987601)

<a id="sym-1987572"></a>

## base::subtle::NoBarrier_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 109 · prototype

```
Atomic64 base::subtle::NoBarrier_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987602)

<a id="sym-1987573"></a>

## base::subtle::NoBarrier_AtomicExchange

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 112 · prototype

```
Atomic64 base::subtle::NoBarrier_AtomicExchange(volatile Atomic64 * ptr,Atomic64 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987603)

<a id="sym-1987574"></a>

## base::subtle::NoBarrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 113 · prototype

```
Atomic64 base::subtle::NoBarrier_AtomicIncrement(volatile Atomic64 * ptr,Atomic64 increment)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987604)

<a id="sym-1987575"></a>

## base::subtle::Barrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 114 · prototype

```
Atomic64 base::subtle::Barrier_AtomicIncrement(volatile Atomic64 * ptr,Atomic64 increment)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987605)

<a id="sym-1987576"></a>

## base::subtle::Acquire_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 116 · prototype

```
Atomic64 base::subtle::Acquire_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987606)

<a id="sym-1987577"></a>

## base::subtle::Release_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 119 · prototype

```
Atomic64 base::subtle::Release_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987607)

<a id="sym-1987578"></a>

## base::subtle::NoBarrier_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 122 · prototype

```
void base::subtle::NoBarrier_Store(volatile Atomic64 * ptr,Atomic64 value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987608)

<a id="sym-1987579"></a>

## base::subtle::Release_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 123 · prototype

```
void base::subtle::Release_Store(volatile Atomic64 * ptr,Atomic64 value)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987609)

<a id="sym-1987580"></a>

## base::subtle::NoBarrier_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 124 · prototype

```
Atomic64 base::subtle::NoBarrier_Load(volatile const Atomic64 * ptr)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987610)

<a id="sym-1987581"></a>

## base::subtle::Acquire_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops.h, строка 125 · prototype

```
Atomic64 base::subtle::Acquire_Load(volatile const Atomic64 * ptr)
```

[Разбор связанной реализации](symbols-1988.md#sym-1987611)

<a id="sym-1987582"></a>

## base::subtle::NoBarrier_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 30 · function

```
AtomicWord base::subtle::NoBarrier_CompareAndSwap(volatile AtomicWord * ptr,AtomicWord old_value,AtomicWord new_value)
```

AST · строки 30–35

```
33 Возвращает NoBarrier_CompareAndSwap( reinterpret_cast<volatile Atomic32*>(ptr), old_value, new_value)
```

<a id="sym-1987583"></a>

## base::subtle::NoBarrier_AtomicExchange

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 37 · function

```
AtomicWord base::subtle::NoBarrier_AtomicExchange(volatile AtomicWord * ptr,AtomicWord new_value)
```

AST · строки 37–41

```
39 Возвращает NoBarrier_AtomicExchange( reinterpret_cast<volatile Atomic32*>(ptr), new_value)
```

<a id="sym-1987584"></a>

## base::subtle::NoBarrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 43 · function

```
AtomicWord base::subtle::NoBarrier_AtomicIncrement(volatile AtomicWord * ptr,AtomicWord increment)
```

AST · строки 43–47

```
45 Возвращает NoBarrier_AtomicIncrement( reinterpret_cast<volatile Atomic32*>(ptr), increment)
```

<a id="sym-1987585"></a>

## base::subtle::Barrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 49 · function

```
AtomicWord base::subtle::Barrier_AtomicIncrement(volatile AtomicWord * ptr,AtomicWord increment)
```

AST · строки 49–53

```
51 Возвращает Barrier_AtomicIncrement( reinterpret_cast<volatile Atomic32*>(ptr), increment)
```

<a id="sym-1987586"></a>

## base::subtle::Acquire_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 55 · function

```
AtomicWord base::subtle::Acquire_CompareAndSwap(volatile AtomicWord * ptr,AtomicWord old_value,AtomicWord new_value)
```

AST · строки 55–60

```
58 Возвращает base::subtle::Acquire_CompareAndSwap( reinterpret_cast<volatile Atomic32*>(ptr), old_value, new_value)
```

<a id="sym-1987587"></a>

## base::subtle::Release_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 62 · function

```
AtomicWord base::subtle::Release_CompareAndSwap(volatile AtomicWord * ptr,AtomicWord old_value,AtomicWord new_value)
```

AST · строки 62–67

```
65 Возвращает base::subtle::Release_CompareAndSwap( reinterpret_cast<volatile Atomic32*>(ptr), old_value, new_value)
```

<a id="sym-1987588"></a>

## base::subtle::NoBarrier_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 69 · function

```
void base::subtle::NoBarrier_Store(volatile AtomicWord * ptr,AtomicWord value)
```

AST · строки 69–72

```
70 Вызывает NoBarrier_Store( reinterpret_cast<volatile Atomic32*>(ptr), value)
```

<a id="sym-1987589"></a>

## base::subtle::Release_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 74 · function

```
void base::subtle::Release_Store(volatile AtomicWord * ptr,AtomicWord value)
```

AST · строки 74–77

```
75 Возвращает base::subtle::Release_Store( reinterpret_cast<volatile Atomic32*>(ptr), value)
```

<a id="sym-1987590"></a>

## base::subtle::NoBarrier_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 79 · function

```
AtomicWord base::subtle::NoBarrier_Load(volatile const AtomicWord * ptr)
```

AST · строки 79–82

```
80 Возвращает NoBarrier_Load( reinterpret_cast<volatile const Atomic32*>(ptr))
```

<a id="sym-1987591"></a>

## base::subtle::Acquire_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_atomicword_compat.h, строка 84 · function

```
AtomicWord base::subtle::Acquire_Load(volatile const AtomicWord * ptr)
```

AST · строки 84–87

```
85 Возвращает base::subtle::Acquire_Load( reinterpret_cast<volatile const Atomic32*>(ptr))
```

<a id="sym-1987592"></a>

## base::subtle::NoBarrier_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 50 · function

```
Atomic32 base::subtle::NoBarrier_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

AST · строки 50–59

```
53 Вызывает ((AtomicLocation32)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_relaxed, std::memory_order_relaxed)
58 Возвращает old_value
```

<a id="sym-1987593"></a>

## base::subtle::NoBarrier_AtomicExchange

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 61 · function

```
Atomic32 base::subtle::NoBarrier_AtomicExchange(volatile Atomic32 * ptr,Atomic32 new_value)
```

AST · строки 61–65

```
63 Возвращает ((AtomicLocation32)ptr) ->exchange(new_value, std::memory_order_relaxed)
```

<a id="sym-1987594"></a>

## base::subtle::NoBarrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 67 · function

```
Atomic32 base::subtle::NoBarrier_AtomicIncrement(volatile Atomic32 * ptr,Atomic32 increment)
```

AST · строки 67–72

```
69 Возвращает increment + ((AtomicLocation32)ptr) ->fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1987595"></a>

## base::subtle::Barrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 74 · function

```
Atomic32 base::subtle::Barrier_AtomicIncrement(volatile Atomic32 * ptr,Atomic32 increment)
```

AST · строки 74–77

```
76 Возвращает increment + ((AtomicLocation32)ptr)->fetch_add(increment)
```

<a id="sym-1987596"></a>

## base::subtle::Acquire_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 79 · function

```
Atomic32 base::subtle::Acquire_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

AST · строки 79–88

```
82 Вызывает ((AtomicLocation32)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_acquire, std::memory_order_acquire)
87 Возвращает old_value
```

<a id="sym-1987597"></a>

## base::subtle::Release_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 90 · function

```
Atomic32 base::subtle::Release_CompareAndSwap(volatile Atomic32 * ptr,Atomic32 old_value,Atomic32 new_value)
```

AST · строки 90–99

```
93 Вызывает ((AtomicLocation32)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_release, std::memory_order_relaxed)
98 Возвращает old_value
```

<a id="sym-1987598"></a>

## base::subtle::NoBarrier_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 101 · function

```
void base::subtle::NoBarrier_Store(volatile Atomic32 * ptr,Atomic32 value)
```

AST · строки 101–103

```
102 Вызывает ((AtomicLocation32)ptr)->store(value, std::memory_order_relaxed)
```

<a id="sym-1987599"></a>

## base::subtle::Release_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 105 · function

```
void base::subtle::Release_Store(volatile Atomic32 * ptr,Atomic32 value)
```

AST · строки 105–107

```
106 Вызывает ((AtomicLocation32)ptr)->store(value, std::memory_order_release)
```

<a id="sym-1987600"></a>

## base::subtle::NoBarrier_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 109 · function

```
Atomic32 base::subtle::NoBarrier_Load(volatile const Atomic32 * ptr)
```

AST · строки 109–111

```
110 Возвращает ((AtomicLocation32)ptr)->load(std::memory_order_relaxed)
```

<a id="sym-1987601"></a>

## base::subtle::Acquire_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 113 · function

```
Atomic32 base::subtle::Acquire_Load(volatile const Atomic32 * ptr)
```

AST · строки 113–115

```
114 Возвращает ((AtomicLocation32)ptr)->load(std::memory_order_acquire)
```

<a id="sym-1987602"></a>

## base::subtle::NoBarrier_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 123 · function

```
Atomic64 base::subtle::NoBarrier_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

AST · строки 123–132

```
126 Вызывает ((AtomicLocation64)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_relaxed, std::memory_order_relaxed)
131 Возвращает old_value
```

<a id="sym-1987603"></a>

## base::subtle::NoBarrier_AtomicExchange

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 134 · function

```
Atomic64 base::subtle::NoBarrier_AtomicExchange(volatile Atomic64 * ptr,Atomic64 new_value)
```

AST · строки 134–138

```
136 Возвращает ((AtomicLocation64)ptr) ->exchange(new_value, std::memory_order_relaxed)
```

<a id="sym-1987604"></a>

## base::subtle::NoBarrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 140 · function

```
Atomic64 base::subtle::NoBarrier_AtomicIncrement(volatile Atomic64 * ptr,Atomic64 increment)
```

AST · строки 140–145

```
142 Возвращает increment + ((AtomicLocation64)ptr) ->fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1987605"></a>

## base::subtle::Barrier_AtomicIncrement

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 147 · function

```
Atomic64 base::subtle::Barrier_AtomicIncrement(volatile Atomic64 * ptr,Atomic64 increment)
```

AST · строки 147–150

```
149 Возвращает increment + ((AtomicLocation64)ptr)->fetch_add(increment)
```

<a id="sym-1987606"></a>

## base::subtle::Acquire_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 152 · function

```
Atomic64 base::subtle::Acquire_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

AST · строки 152–161

```
155 Вызывает ((AtomicLocation64)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_acquire, std::memory_order_acquire)
160 Возвращает old_value
```

<a id="sym-1987607"></a>

## base::subtle::Release_CompareAndSwap

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 163 · function

```
Atomic64 base::subtle::Release_CompareAndSwap(volatile Atomic64 * ptr,Atomic64 old_value,Atomic64 new_value)
```

AST · строки 163–172

```
166 Вызывает ((AtomicLocation64)ptr) ->compare_exchange_strong(old_value, new_value, std::memory_order_release, std::memory_order_relaxed)
171 Возвращает old_value
```

<a id="sym-1987608"></a>

## base::subtle::NoBarrier_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 174 · function

```
void base::subtle::NoBarrier_Store(volatile Atomic64 * ptr,Atomic64 value)
```

AST · строки 174–176

```
175 Вызывает ((AtomicLocation64)ptr)->store(value, std::memory_order_relaxed)
```

<a id="sym-1987609"></a>

## base::subtle::Release_Store

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 178 · function

```
void base::subtle::Release_Store(volatile Atomic64 * ptr,Atomic64 value)
```

AST · строки 178–180

```
179 Вызывает ((AtomicLocation64)ptr)->store(value, std::memory_order_release)
```

<a id="sym-1987610"></a>

## base::subtle::NoBarrier_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 182 · function

```
Atomic64 base::subtle::NoBarrier_Load(volatile const Atomic64 * ptr)
```

AST · строки 182–184

```
183 Возвращает ((AtomicLocation64)ptr)->load(std::memory_order_relaxed)
```

<a id="sym-1987611"></a>

## base::subtle::Acquire_Load

Source/ThirdParty/WebRTC/5414/Include/base/atomicops_internals_portable.h, строка 186 · function

```
Atomic64 base::subtle::Acquire_Load(volatile const Atomic64 * ptr)
```

AST · строки 186–188

```
187 Возвращает ((AtomicLocation64)ptr)->load(std::memory_order_acquire)
```

<a id="sym-1987612"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/WebRTC/5414/Include/base/auto_reset.h, строка 27 · function

```
base::AutoReset::AutoReset(T * scoped_variable,U && new_value)
```

AST · строки 27–30

```
28 Инициализирует — : scoped_variable_(scoped_variable), original_value_( std::exchange(*scoped_variable_, std::forward<U>(new_value)))
30 Пустое тело функции.
```

<a id="sym-1987613"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/WebRTC/5414/Include/base/auto_reset.h, строка 32 · function

```
base::AutoReset::AutoReset(AutoReset && other)
```

AST · строки 32–34

```
33 Инициализирует — : scoped_variable_(std::exchange(other.scoped_variable_, nullptr)), original_value_(std::move(other.original_value_))
34 Пустое тело функции.
```

<a id="sym-1987614"></a>

## base::AutoReset::operator =

Source/ThirdParty/WebRTC/5414/Include/base/auto_reset.h, строка 36 · function

```
AutoReset & base::AutoReset::operator =(AutoReset && rhs)
```

Границы Ctags · строки 36–40

```
37 Записывает в scoped_variable_ значение std::exchange(rhs.scoped_variable_, nullptr)
38 Записывает в original_value_ значение std::move(rhs.original_value_)
39 Возвращает *this
```

<a id="sym-1987615"></a>

## base::AutoReset::~AutoReset

Source/ThirdParty/WebRTC/5414/Include/base/auto_reset.h, строка 42 · function

```
base::AutoReset::~AutoReset()
```

AST · строки 42–45

```
43 Если (scoped_variable_)
44   Записывает в *scoped_variable_ значение std::move(original_value_)
```

<a id="sym-1987616"></a>

## base::internal::BarrierCallbackInfo::BarrierCallbackInfo

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 29 · function

```
base::internal::BarrierCallbackInfo::BarrierCallbackInfo(size_t num_callbacks,OnceCallback<void (DoneArg)> done_callback)
```

AST · строки 29–34

```
31 Инициализирует — : num_callbacks_left_(num_callbacks), done_callback_(std::move(done_callback))
33 Вызывает results_.reserve(num_callbacks)
```

<a id="sym-1987617"></a>

## base::internal::BarrierCallbackInfo::Run

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 36 · function

```
void base::internal::BarrierCallbackInfo::Run(T t)
```

Границы Ctags · строки 36–47

```
37 Объявляет — base::ReleasableAutoLock lock(&mutex_);
38 Вызывает DCHECK_NE(num_callbacks_left_, 0U)
39 Вызывает results_.push_back(std::move(t))
40 Операция — --num_callbacks_left_
42 Если (num_callbacks_left_ == 0)
43   Объявляет — std::vector<base::remove_cvref_t<T>> results = std::move(results_);
44   Вызывает lock.Release()
45   Вызывает std::move(done_callback_).Run(std::move(results))
```

<a id="sym-1987618"></a>

## base::internal::BarrierCallbackInfo::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 51 · prototype

```
size_t num_callbacks_left_ base::internal::BarrierCallbackInfo::GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1987619"></a>

## base::internal::BarrierCallbackInfo::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 52 · prototype

```
std::vector<base::remove_cvref_t<T>> results_ base::internal::BarrierCallbackInfo::GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1987620"></a>

## base::internal::ShouldNeverRun

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 57 · function

```
void base::internal::ShouldNeverRun(T t)
```

Передаёт управление CHECK с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает CHECK(false)
```

<a id="sym-1987621"></a>

## base::BarrierCallback

Source/ThirdParty/WebRTC/5414/Include/base/barrier_callback.h, строка 104 · function

```
RepeatingCallback<void (T)> base::BarrierCallback(size_t num_callbacks,CallbackType<void (DoneArg)> done_callback)
```

AST · строки 104–116

```
107 Если (num_callbacks == 0)
108   Вызывает std::move(done_callback).Run({})
109   Возвращает BindRepeating(&internal::ShouldNeverRun<T>)
112 Возвращает BindRepeating( &internal::BarrierCallbackInfo<T, DoneArg>::Run, std::make_unique<internal::BarrierCallbackInfo<T, DoneArg>>( num_callbacks, std::move(done_callback)))
```

<a id="sym-1987622"></a>

## base::BarrierClosure

Source/ThirdParty/WebRTC/5414/Include/base/barrier_closure.h, строка 23 · prototype

```
BASE_EXPORT RepeatingClosure base::BarrierClosure(size_t num_closures,OnceClosure done_closure)
```

Комментарий исходника

```
BarrierClosure executes |done_closure| after it has been invoked
|num_closures| times.

If |num_closures| is 0, |done_closure| is executed immediately.

BarrierClosure is thread-safe - the count of remaining closures is
maintained as a base::AtomicRefCount. |done_closure| will be run on
the thread that calls the final Run() on the returned closures.

|done_closure| is also cleared on the final calling thread.
```

<a id="sym-1987623"></a>

## base::Base64Encode

Source/ThirdParty/WebRTC/5414/Include/base/base64.h, строка 21 · prototype

```
BASE_EXPORT std::string base::Base64Encode(span<const uint8_t> input)
```

Комментарий исходника

```
Encodes the input binary data in base64.
```

<a id="sym-1987624"></a>

## base::Base64EncodeAppend

Source/ThirdParty/WebRTC/5414/Include/base/base64.h, строка 24 · prototype

```
BASE_EXPORT void base::Base64EncodeAppend(span<const uint8_t> input,std::string * output)
```

Комментарий исходника

```
Encodes the input binary data in base64 and appends it to the output.
```

<a id="sym-1987625"></a>

## base::Base64Encode

Source/ThirdParty/WebRTC/5414/Include/base/base64.h, строка 28 · prototype

```
BASE_EXPORT void base::Base64Encode(StringPiece input,std::string * output)
```

Комментарий исходника

```
Encodes the input string in base64.
```

<a id="sym-1987626"></a>

## base::Base64Decode

Source/ThirdParty/WebRTC/5414/Include/base/base64.h, строка 33 · prototype

```
BASE_EXPORT bool base::Base64Decode(StringPiece input,std::string * output)
```

Комментарий исходника

```
Decodes the base64 input string.  Returns true if successful and false
otherwise. The output string is only modified if successful. The decoding can
be done in-place.
```

<a id="sym-1987627"></a>

## base::Base64Decode

Source/ThirdParty/WebRTC/5414/Include/base/base64.h, строка 36 · prototype

```
BASE_EXPORT absl::optional<std::vector<uint8_t>> base::Base64Decode(StringPiece input)
```

Комментарий исходника

```
Decodes the base64 input string. Returns `absl::nullopt` if unsuccessful.
```

<a id="sym-1987628"></a>

## base::Base64UrlEncode

Source/ThirdParty/WebRTC/5414/Include/base/base64url.h, строка 28 · prototype

```
BASE_EXPORT void base::Base64UrlEncode(const StringPiece & input,Base64UrlEncodePolicy policy,std::string * output)
```

Комментарий исходника

```
Encodes the |input| string in base64url, defined in RFC 4648:
https://tools.ietf.org/html/rfc4648#section-5

The |policy| defines whether padding should be included or omitted from the
encoded |*output|. |input| and |*output| may reference the same storage.
```

<a id="sym-1987629"></a>

## base::Base64UrlDecode

Source/ThirdParty/WebRTC/5414/Include/base/base64url.h, строка 48 · prototype

```
BASE_EXPORT bool base::Base64UrlDecode(const StringPiece & input,Base64UrlDecodePolicy policy,std::string * output)
```

Комментарий исходника

```
Decodes the |input| string in base64url, defined in RFC 4648:
https://tools.ietf.org/html/rfc4648#section-5

The |policy| defines whether padding will be required, ignored or disallowed
altogether. |input| and |*output| may reference the same storage.
```

<a id="sym-1987630"></a>

## base::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 25 · function

```
void base::ReadBigEndian(const uint8_t buf[],T * out)
```

AST · строки 25–36

```
26 Операция — static_assert(std::is_integral<T>::value, "T has to be an integral type.");
29 Объявляет — typename std::make_unsigned<T>::type unsigned_result = buf[0];
30 Цикл — for (size_t i = 1; i < sizeof(T); ++i)
31   Обновляет unsigned_result операцией <<= с 8
33   Обновляет unsigned_result операцией |= с buf[i]
35 Записывает в *out значение unsigned_result
```

<a id="sym-1987631"></a>

## base::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 41 · function

```
void base::WriteBigEndian(char buf[],T val)
```

AST · строки 41–48

```
42 Операция — static_assert(std::is_integral<T>::value, "T has to be an integral type.");
43 Объявляет — auto unsigned_val = static_cast<typename std::make_unsigned<T>::type>(val);
44 Цикл — for (size_t i = 0; i < sizeof(T); ++i)
45   Записывает в buf[sizeof(T) - i - 1] значение static_cast<char>(unsigned_val & 0xFF)
46   Обновляет unsigned_val операцией >>= с 8
```

<a id="sym-1987632"></a>

## base::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 52 · function

```
void base::ReadBigEndian(const uint8_t buf[],uint8_t * out)
```

AST · строки 52–54

```
53 Записывает в *out значение buf[0]
```

<a id="sym-1987633"></a>

## base::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 57 · function

```
void base::WriteBigEndian(char buf[],uint8_t val)
```

AST · строки 57–59

```
58 Записывает в buf[0] значение static_cast<char>(val)
```

<a id="sym-1987634"></a>

## base::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 62 · function

```
void base::ReadBigEndian(const uint8_t buf[],int8_t * out)
```

AST · строки 62–64

```
63 Записывает в *out значение static_cast<int8_t>(buf[0])
```

<a id="sym-1987635"></a>

## base::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 67 · function

```
void base::WriteBigEndian(char buf[],int8_t val)
```

AST · строки 67–69

```
68 Записывает в buf[0] значение static_cast<char>(val)
```

<a id="sym-1987636"></a>

## base::BigEndianReader::FromStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 75 · prototype

```
BigEndianReader base::BigEndianReader::FromStringPiece(base::StringPiece string_piece)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987637"></a>

## base::BigEndianReader::BigEndianReader

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 77 · prototype

```
base::BigEndianReader::BigEndianReader(const uint8_t * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987638"></a>

## base::BigEndianReader::BigEndianReader

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 78 · prototype

```
base::BigEndianReader::BigEndianReader(base::span<const uint8_t> buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987639"></a>

## base::BigEndianReader::ptr

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 80 · function

```
const uint8_t * base::BigEndianReader::ptr() const
```

AST · строки 80–80

```
80 Возвращает ptr_
```

<a id="sym-1987640"></a>

## base::BigEndianReader::remaining

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 81 · function

```
size_t base::BigEndianReader::remaining() const
```

AST · строки 81–81

```
81 Возвращает static_cast<size_t>(end_ - ptr_)
```

<a id="sym-1987641"></a>

## base::BigEndianReader::Skip

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 83 · prototype

```
bool base::BigEndianReader::Skip(size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987642"></a>

## base::BigEndianReader::ReadBytes

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 84 · prototype

```
bool base::BigEndianReader::ReadBytes(void * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987643"></a>

## base::BigEndianReader::ReadPiece

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 86 · prototype

```
bool base::BigEndianReader::ReadPiece(base::StringPiece * out,size_t len)
```

Комментарий исходника

```
Creates a StringPiece in |out| that points to the underlying buffer.
```

<a id="sym-1987644"></a>

## base::BigEndianReader::ReadSpan

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 87 · prototype

```
bool base::BigEndianReader::ReadSpan(base::span<const uint8_t> * out,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987645"></a>

## base::BigEndianReader::ReadU8

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 89 · prototype

```
bool base::BigEndianReader::ReadU8(uint8_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987646"></a>

## base::BigEndianReader::ReadU16

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 90 · prototype

```
bool base::BigEndianReader::ReadU16(uint16_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987647"></a>

## base::BigEndianReader::ReadU32

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 91 · prototype

```
bool base::BigEndianReader::ReadU32(uint32_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987648"></a>

## base::BigEndianReader::ReadU64

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 92 · prototype

```
bool base::BigEndianReader::ReadU64(uint64_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987649"></a>

## base::BigEndianReader::ReadU8LengthPrefixed

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 105 · prototype

```
bool base::BigEndianReader::ReadU8LengthPrefixed(base::StringPiece * out)
```

Комментарий исходника

```
Reads a length-prefixed region:
1. reads a big-endian length L from the buffer;
2. sets |*out| to a StringPiece over the next L many bytes
of the buffer (beyond the end of the bytes encoding the length); and
3. skips the main reader past this L-byte substring.

Fails if reading a U8 or U16 fails, or if the parsed length is greater
than the number of bytes remaining in the stream.

On failure, leaves the stream at the same position
as before the call.
```

<a id="sym-1987650"></a>

## base::BigEndianReader::ReadU16LengthPrefixed

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 106 · prototype

```
bool base::BigEndianReader::ReadU16LengthPrefixed(base::StringPiece * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987651"></a>

## base::BigEndianReader::Read

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 111 · prototype

```
bool base::BigEndianReader::Read(T * v)
```

Комментарий исходника

```
Hidden to promote type safety.
```

<a id="sym-1987652"></a>

## base::BigEndianReader::ReadLengthPrefixed

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 113 · prototype

```
bool base::BigEndianReader::ReadLengthPrefixed(base::StringPiece * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987653"></a>

## base::BigEndianWriter::BigEndianWriter

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 123 · prototype

```
base::BigEndianWriter::BigEndianWriter(char * buf,size_t len)
```

Вхождение вызова · строки 123–123

```
123 В теле другой функции вызывается BigEndianWriter(char* buf, size_t len). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1987654"></a>

## base::BigEndianWriter::ptr

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 125 · function

```
char * base::BigEndianWriter::ptr() const
```

AST · строки 125–125

```
125 Возвращает ptr_
```

<a id="sym-1987655"></a>

## base::BigEndianWriter::remaining

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 126 · function

```
size_t base::BigEndianWriter::remaining() const
```

AST · строки 126–126

```
126 Возвращает static_cast<size_t>(end_ - ptr_)
```

<a id="sym-1987656"></a>

## base::BigEndianWriter::Skip

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 128 · prototype

```
bool base::BigEndianWriter::Skip(size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987657"></a>

## base::BigEndianWriter::WriteBytes

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 129 · prototype

```
bool base::BigEndianWriter::WriteBytes(const void * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987658"></a>

## base::BigEndianWriter::WriteU8

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 130 · prototype

```
bool base::BigEndianWriter::WriteU8(uint8_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987659"></a>

## base::BigEndianWriter::WriteU16

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 131 · prototype

```
bool base::BigEndianWriter::WriteU16(uint16_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987660"></a>

## base::BigEndianWriter::WriteU32

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 132 · prototype

```
bool base::BigEndianWriter::WriteU32(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987661"></a>

## base::BigEndianWriter::WriteU64

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 133 · prototype

```
bool base::BigEndianWriter::WriteU64(uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987662"></a>

## base::BigEndianWriter::Write

Source/ThirdParty/WebRTC/5414/Include/base/big_endian.h, строка 138 · prototype

```
bool base::BigEndianWriter::Write(T v)
```

Комментарий исходника

```
Hidden to promote type safety.
```

<a id="sym-1987663"></a>

## base::bit_cast

Source/ThirdParty/WebRTC/5414/Include/base/bit_cast.h, строка 28 · function

```
Dest base::bit_cast(const Source & source)
```

AST · строки 28–44

```
29 Ветка препроцессора — #if HAS_BUILTIN(__builtin_bit_cast)
31   Возвращает __builtin_bit_cast(Dest, source)
32   Ветка препроцессора — #else
33     Операция — static_assert(sizeof(Dest) == sizeof(Source), "bit_cast requires source and destination to be the same size");
35     Операция — static_assert(std::is_trivially_copyable_v<Dest>, "bit_cast requires the destination type to be copyable");
37     Операция — static_assert(std::is_trivially_copyable_v<Source>, "bit_cast requires the source type to be copyable");
40     Объявляет — Dest dest;
41     Вызывает memcpy(&dest, &source, sizeof(dest))
42     Возвращает dest
```

<a id="sym-1987664"></a>

## base::bits::IsPowerOfTwo

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 27 · function

```
bool base::bits::IsPowerOfTwo(T value)
```

AST · строки 27–35

```
34 Возвращает value > 0 && (value & (value - 1)) == 0
```

<a id="sym-1987665"></a>

## base::bits::AlignDown

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 39 · function

```
T base::bits::AlignDown(T size,T alignment)
```

AST · строки 39–42

```
40 Вызывает DCHECK(IsPowerOfTwo(alignment))
41 Возвращает size & ~(alignment - 1)
```

<a id="sym-1987666"></a>

## base::bits::AlignDown

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 47 · function

```
T * base::bits::AlignDown(T * ptr,uintptr_t alignment)
```

AST · строки 47–50

```
48 Возвращает reinterpret_cast<T*>( AlignDown(reinterpret_cast<uintptr_t>(ptr), alignment))
```

<a id="sym-1987667"></a>

## base::bits::AlignUp

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 54 · function

```
T base::bits::AlignUp(T size,T alignment)
```

AST · строки 54–57

```
55 Вызывает DCHECK(IsPowerOfTwo(alignment))
56 Возвращает (size + alignment - 1) & ~(alignment - 1)
```

<a id="sym-1987668"></a>

## base::bits::AlignUp

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 62 · function

```
T * base::bits::AlignUp(T * ptr,uintptr_t alignment)
```

AST · строки 62–65

```
63 Возвращает reinterpret_cast<T*>( AlignUp(reinterpret_cast<uintptr_t>(ptr), alignment))
```

<a id="sym-1987669"></a>

## base::bits::CountLeadingZeroBits

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 91 · function

```
ALWAYS_INLINE typename std::enable_if<std::is_unsigned<T>::value && sizeof (T)<=8,int>::type base::bits::CountLeadingZeroBits(T value)
```

AST · строки 91–98

```
92 Операция — static_assert(bits > 0, "invalid instantiation");
93 Возвращает LIKELY(value) ? bits == 64 ? __builtin_clzll(static_cast<uint64_t>(value)) : __builtin_clz(static_cast<uint32_t>(value)) - (32 - bits) : bits
```

<a id="sym-1987670"></a>

## base::bits::CountTrailingZeroBits

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 104 · function

```
ALWAYS_INLINE typename std::enable_if<std::is_unsigned<T>::value && sizeof (T)<=8,int>::type base::bits::CountTrailingZeroBits(T value)
```

AST · строки 104–109

```
105 Возвращает LIKELY(value) ? bits == 64 ? __builtin_ctzll(static_cast<uint64_t>(value)) : __builtin_ctz(static_cast<uint32_t>(value)) : bits
```

<a id="sym-1987671"></a>

## base::bits::Log2Floor

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 118 · function

```
int base::bits::Log2Floor(uint32_t n)
```

AST · строки 118–120

```
119 Возвращает 31 - CountLeadingZeroBits(n)
```

<a id="sym-1987672"></a>

## base::bits::Log2Ceiling

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 123 · function

```
int base::bits::Log2Ceiling(uint32_t n)
```

AST · строки 123–128

```
127 Возвращает (n ? 32 : -1) - CountLeadingZeroBits(n - 1)
```

<a id="sym-1987673"></a>

## base::bits::LeftmostBit

Source/ThirdParty/WebRTC/5414/Include/base/bits.h, строка 133 · function

```
T base::bits::LeftmostBit()
```

AST · строки 133–138

```
134 Операция — static_assert(std::is_integral<T>::value, "This function can only be used with integral types.");
136 Объявляет — T one(1u);
137 Возвращает one << ((CHAR_BIT * sizeof(T) - 1))
```

<a id="sym-1987674"></a>

## base::GetBuildTime

Source/ThirdParty/WebRTC/5414/Include/base/build_time.h, строка 26 · prototype

```
Time BASE_EXPORT base::GetBuildTime()
```

Комментарий исходника

```
GetBuildTime returns the time at which the current binary was built,
rounded down to 5:00:00am at the start of the day in UTC.

This uses a generated file, which doesn't trigger a rebuild when the time
changes. It will, however, be updated whenever //build/util/LASTCHANGE
changes.

This value should only be considered accurate to within a day.
It will always be in the past.

Note: If the build is not official (i.e. is_official_build = false)
this time will be set to 5:00:00am on the most recent first Sunday
of a month.
```

<a id="sym-1987675"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 92 · prototype

```
base::CallbackListSubscription::CallbackListSubscription()
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается CallbackListSubscription(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1987676"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 93 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(CallbackListSubscription && subscription)
```

Вхождение вызова · строки 93–93

```
93 В теле другой функции вызывается CallbackListSubscription(CallbackListSubscription&& subscription). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1987677"></a>

## base::CallbackListSubscription::operator =

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 94 · prototype

```
CallbackListSubscription & base::CallbackListSubscription::operator =(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987678"></a>

## base::CallbackListSubscription::~CallbackListSubscription

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 95 · prototype

```
base::CallbackListSubscription::~CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987679"></a>

## base::CallbackListSubscription::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 97 · function

```
base::CallbackListSubscription::operator bool() const
```

Границы Ctags · строки 97–97

```
97 Возвращает !!closure_
```

<a id="sym-1987680"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 103 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(base::OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987681"></a>

## base::CallbackListSubscription::Run

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 105 · prototype

```
void base::CallbackListSubscription::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987682"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 141 · prototype

```
base::internal::CallbackListBase::CallbackListBase()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987683"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 142 · prototype

```
base::internal::CallbackListBase::CallbackListBase(const CallbackListBase &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987684"></a>

## base::internal::CallbackListBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 143 · prototype

```
CallbackListBase & base::internal::CallbackListBase::operator =(const CallbackListBase &)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987685"></a>

## base::internal::CallbackListBase::~CallbackListBase

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 145 · function

```
base::internal::CallbackListBase::~CallbackListBase()
```

Передаёт управление CHECK с аргументами !iterating_. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает CHECK(!iterating_)
```

<a id="sym-1987686"></a>

## base::internal::CallbackListBase::Add

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 152 · function

```
CallbackListSubscription base::internal::CallbackListBase::Add(CallbackType cb)
```

AST · строки 152–157

```
153 Вызывает DCHECK(!cb.is_null())
154 Возвращает CallbackListSubscription(base::BindOnce( &CallbackListBase::CancelCallback, weak_ptr_factory_.GetWeakPtr(), callbacks_.insert(callbacks_.end(), std::move(cb))))
```

<a id="sym-1987687"></a>

## base::internal::CallbackListBase::AddUnsafe

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 165 · function

```
void base::internal::CallbackListBase::AddUnsafe(CallbackType cb)
```

AST · строки 165–168

```
166 Вызывает DCHECK(!cb.is_null())
167 Вызывает callbacks_.push_back(std::move(cb))
```

<a id="sym-1987688"></a>

## base::internal::CallbackListBase::set_removal_callback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 172 · function

```
void base::internal::CallbackListBase::set_removal_callback(const RepeatingClosure & removal_callback)
```

Выполняет присваивание removal_callback_ из removal_callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–174

```
173 Записывает в removal_callback_ значение removal_callback
```

<a id="sym-1987689"></a>

## base::internal::CallbackListBase::empty

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 178 · function

```
bool base::internal::CallbackListBase::empty() const
```

AST · строки 178–181

```
179 Возвращает ranges::all_of( callbacks_, [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1987690"></a>

## base::internal::CallbackListBase::empty::__anona709374d0102

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 180 · function

```
base::internal::CallbackListBase::empty::__anona709374d0102(const auto& callback)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Возвращает callback.is_null()
```

<a id="sym-1987691"></a>

## base::internal::CallbackListBase::Notify

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 200 · function

```
void base::internal::CallbackListBase::Notify(RunArgs &&...args)
```

AST · строки 200–243

```
201 Если (empty())
202   Завершает вызов без значения
205 Объявляет — AutoReset<bool> iterating(&iterating_, true);
210 Объявляет — const auto next_valid = [this](const auto it) { return std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); }); };
215 Цикл — for (auto it = next_valid(callbacks_.begin()); it != callbacks_.end(); it = next_valid(it)) // NOTE: Intentionally does not call std::forward<RunArgs>(args)..., // since that would allow move-only arguments.
219   Вызывает static_cast<CallbackListImpl*>(this)->RunCallback(it++, args...)
226 Если (iterating_)
227   Завершает вызов без значения
231 Объявляет — const size_t erased_callbacks = EraseIf(callbacks_, [](const auto& cb) { return cb.is_null(); });
240 Если (removal_callback_ && (erased_callbacks || IsOnceCallback<CallbackType>::value))
242   Вызывает removal_callback_.Run()
```

<a id="sym-1987692"></a>

## base::internal::CallbackListBase::Notify::__anona709374d0202

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 210 · function

```
base::internal::CallbackListBase::Notify::__anona709374d0202(const auto it)
```

Лямбда AST · строки 210–214

```
210 Захват лямбды — [this]
211 Возвращает std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1987693"></a>

## base::internal::CallbackListBase::Notify::__anona709374d0202::__anona709374d0302

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 211 · function

```
base::internal::CallbackListBase::Notify::__anona709374d0202::__anona709374d0302(const auto& callback)
```

Лямбда AST · строки 211–213

```
211 Захват лямбды — []
212 Возвращает callback.is_null()
```

<a id="sym-1987694"></a>

## base::internal::CallbackListBase::Notify::__anona709374d0402

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 232 · function

```
base::internal::CallbackListBase::Notify::__anona709374d0402(const auto& cb)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает cb.is_null()
```

<a id="sym-1987695"></a>

## base::internal::CallbackListBase::CancelCallback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 253 · function

```
void base::internal::CallbackListBase::CancelCallback(const typename Callbacks::iterator & it)
```

AST · строки 253–268

```
254 Если (static_cast<CallbackListImpl*>(this)->CancelNullCallback(it))
255   Завершает вызов без значения
257 Если (iterating_)
262   Вызывает it->Reset()
263 Иначе
264   Вызывает callbacks_.erase(it)
265   Если (removal_callback_)
266     Вызывает removal_callback_.Run()
```

<a id="sym-1987696"></a>

## base::OnceCallbackList::RunCallback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 291 · function

```
void base::OnceCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

AST · строки 291–299

```
294 Вызывает null_callbacks_.splice(null_callbacks_.end(), this->callbacks_, it)
298 Вызывает std::move(*it).Run(args...)
```

<a id="sym-1987697"></a>

## base::OnceCallbackList::CancelNullCallback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 303 · function

```
bool base::OnceCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 303–309

```
304 Если (it->is_null())
305   Вызывает null_callbacks_.erase(it)
306   Возвращает true
308 Возвращает false
```

<a id="sym-1987698"></a>

## base::RepeatingCallbackList::RunCallback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 326 · function

```
void base::RepeatingCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

Передаёт управление it->Run с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 326–330

```
329 Вызывает it->Run(args...)
```

<a id="sym-1987699"></a>

## base::RepeatingCallbackList::CancelNullCallback

Source/ThirdParty/WebRTC/5414/Include/base/callback_list.h, строка 334 · function

```
bool base::RepeatingCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 334–340

```
338 Вызывает DCHECK(!it->is_null())
339 Возвращает false
```

<a id="sym-1987700"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 63 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987701"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 64 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(const CancelableCallbackImpl &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987702"></a>

## base::internal::CancelableCallbackImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 65 · prototype

```
CancelableCallbackImpl & base::internal::CancelableCallbackImpl::operator =(const CancelableCallbackImpl &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987703"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 68 · function

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(CallbackType callback)
```

AST · строки 68–71

```
69 Инициализирует — : callback_(std::move(callback))
70 Вызывает DCHECK(callback_)
```

<a id="sym-1987704"></a>

## base::internal::CancelableCallbackImpl::~CancelableCallbackImpl

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 73 · prototype

```
base::internal::CancelableCallbackImpl::~CancelableCallbackImpl()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987705"></a>

## base::internal::CancelableCallbackImpl::Cancel

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 76 · function

```
void base::internal::CancelableCallbackImpl::Cancel()
```

AST · строки 76–79

```
77 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
78 Вызывает callback_.Reset()
```

<a id="sym-1987706"></a>

## base::internal::CancelableCallbackImpl::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 82 · function

```
bool base::internal::CancelableCallbackImpl::IsCancelled() const
```

Возвращает результат callback_.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает callback_.is_null()
```

<a id="sym-1987707"></a>

## base::internal::CancelableCallbackImpl::Reset

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 88 · function

```
void base::internal::CancelableCallbackImpl::Reset(CallbackType callback)
```

AST · строки 88–93

```
89 Вызывает DCHECK(callback)
91 Вызывает Cancel()
92 Записывает в callback_ значение std::move(callback)
```

<a id="sym-1987708"></a>

## base::internal::CancelableCallbackImpl::callback

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 96 · function

```
CallbackType base::internal::CancelableCallbackImpl::callback() const
```

AST · строки 96–102

```
97 Если (!callback_)
98   Возвращает CallbackType()
99 Объявляет — CallbackType forwarder;
100 Вызывает MakeForwarder(&forwarder)
101 Возвращает forwarder
```

<a id="sym-1987709"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 106 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(RepeatingCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 106–110

```
107 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
108 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardRepeating;
109 Записывает в *out значение BindRepeating(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1987710"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 113 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(OnceCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 113–117

```
114 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
115 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardOnce;
116 Записывает в *out значение BindOnce(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1987711"></a>

## base::internal::CancelableCallbackImpl::ForwardRepeating

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 120 · function

```
void base::internal::CancelableCallbackImpl::ForwardRepeating(Args...args)
```

AST · строки 120–122

```
121 Вызывает callback_.Run(std::forward<Args>(args)...)
```

<a id="sym-1987712"></a>

## base::internal::CancelableCallbackImpl::ForwardOnce

Source/ThirdParty/WebRTC/5414/Include/base/cancelable_callback.h, строка 125 · function

```
void base::internal::CancelableCallbackImpl::ForwardOnce(Args...args)
```

AST · строки 125–128

```
126 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
127 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1987713"></a>

## logging::CheckError::Check

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 61 · prototype

```
CheckError logging::CheckError::Check(const char * file,int line,const char * condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987714"></a>

## logging::CheckError::CheckOp

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 62 · prototype

```
CheckError logging::CheckError::CheckOp(const char * file,int line,CheckOpResult * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987715"></a>

## logging::CheckError::DCheck

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 64 · prototype

```
CheckError logging::CheckError::DCheck(const char * file,int line,const char * condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987716"></a>

## logging::CheckError::DCheckOp

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 65 · prototype

```
CheckError logging::CheckError::DCheckOp(const char * file,int line,CheckOpResult * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987717"></a>

## logging::CheckError::PCheck

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 67 · prototype

```
CheckError logging::CheckError::PCheck(const char * file,int line,const char * condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987718"></a>

## logging::CheckError::PCheck

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 68 · prototype

```
CheckError logging::CheckError::PCheck(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987719"></a>

## logging::CheckError::DPCheck

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 70 · prototype

```
CheckError logging::CheckError::DPCheck(const char * file,int line,const char * condition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987720"></a>

## logging::CheckError::NotImplemented

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 72 · prototype

```
CheckError logging::CheckError::NotImplemented(const char * file,int line,const char * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987721"></a>

## logging::CheckError::NotReached

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 76 · prototype

```
CheckError logging::CheckError::NotReached(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987722"></a>

## logging::CheckError::stream

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 79 · prototype

```
std::ostream & logging::CheckError::stream()
```

Комментарий исходника

```
Stream for adding optional details to the error message.
```

<a id="sym-1987723"></a>

## logging::CheckError::~CheckError

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 81 · prototype

```
NOMERGE NOT_TAIL_CALLED logging::CheckError::~CheckError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987724"></a>

## logging::CheckError::CheckError

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 83 · prototype

```
logging::CheckError::CheckError(const CheckError &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987725"></a>

## logging::CheckError::operator =

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 84 · prototype

```
CheckError & logging::CheckError::operator =(const CheckError &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987726"></a>

## logging::CheckError::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 87 · function

```
std::ostream & logging::CheckError::operator <<(T && streamed_type)
```

Границы Ctags · строки 87–89

```
88 Возвращает stream() << streamed_type
```

<a id="sym-1987727"></a>

## logging::CheckError::CheckError

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 92 · prototype

```
logging::CheckError::CheckError(LogMessage * log_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987728"></a>

## logging::VoidifyStream::VoidifyStream

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 100 · prototype

```
logging::VoidifyStream::VoidifyStream()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987729"></a>

## logging::VoidifyStream::VoidifyStream

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 101 · function

```
logging::VoidifyStream::VoidifyStream(bool ignored)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1987730"></a>

## logging::VoidifyStream::operator &

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 104 · function

```
void logging::VoidifyStream::operator &(std::ostream &)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1987731"></a>

## logging::VoidifyStream::operator &

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 105 · function

```
void logging::VoidifyStream::operator &(CheckError &&)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1987732"></a>

## logging::CheckFailure

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 119 · function

```
IMMEDIATE_CRASH_ALWAYS_INLINE void logging::CheckFailure()
```

Передаёт управление base::ImmediateCrash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает base::ImmediateCrash()
```

<a id="sym-1987733"></a>

## logging::RawCheck

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 164 · prototype

```
BASE_EXPORT void logging::RawCheck(const char * message)
```

Комментарий исходника

```
Async signal safe checking mechanism.
```

<a id="sym-1987734"></a>

## logging::RawError

Source/ThirdParty/WebRTC/5414/Include/base/check.h, строка 165 · prototype

```
BASE_EXPORT void logging::RawError(const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987735"></a>

## base::internal::check_is_test_impl

Source/ThirdParty/WebRTC/5414/Include/base/check_is_test.h, строка 40 · prototype

```
BASE_EXPORT void base::internal::check_is_test_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987736"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 40 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(int v)
```

Комментарий исходника

```
Functions for turning check operand values into strings.
Caller takes ownership of the returned string.
```

<a id="sym-1987737"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 41 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(unsigned v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987738"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 42 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987739"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 43 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(unsigned long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987740"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 44 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987741"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 45 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987742"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 46 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(const void * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987743"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 47 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(std::nullptr_t v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987744"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 48 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987745"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 49 · prototype

```
BASE_EXPORT char * logging::CheckOpValueStr(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987746"></a>

## logging::StreamValToStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 52 · prototype

```
BASE_EXPORT char * logging::StreamValToStr(const void * v,void (* stream_func)(std::ostream &,const void *))
```

Комментарий исходника

```
Convert a streamable value to string out-of-line to avoid <sstream>.
```

<a id="sym-1987747"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 67 · function

```
logging::CheckOpValueStr(const T & v)
```

AST · строки 67–83

```
68 Объявляет — auto f = [](std::ostream& s, const void* p) { s << *reinterpret_cast<const T*>(p); };
75 Ветка препроцессора — #if SUPPORTS_BUILTIN_ADDRESSOF
76   Объявляет — const void* vp = const_cast<const void*>( reinterpret_cast<const volatile void*>(__builtin_addressof(v)));
78   Ветка препроцессора — #else
79     Объявляет — const void* vp = reinterpret_cast<const void*>( const_cast<const char*>(&reinterpret_cast<const volatile char&>(v)));
82 Возвращает StreamValToStr(vp, f)
```

<a id="sym-1987748"></a>

## logging::CheckOpValueStr::__anon683de8e10102

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 68 · function

```
logging::CheckOpValueStr::__anon683de8e10102(std::ostream& s, const void* p)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — []
69 Операция — s << *reinterpret_cast<const T*>(p)
```

<a id="sym-1987749"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 93 · function

```
logging::CheckOpValueStr(const T & v)
```

AST · строки 93–96

```
95 Возвращает CheckOpValueStr(v.ToString())
```

<a id="sym-1987750"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 107 · function

```
std::enable_if<std::is_function<typename std::remove_pointer<T>::type>::value,char * >::type logging::CheckOpValueStr(const T & v)
```

AST · строки 107–109

```
108 Возвращает CheckOpValueStr(reinterpret_cast<const void*>(v))
```

<a id="sym-1987751"></a>

## logging::CheckOpValueStr

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 118 · function

```
logging::CheckOpValueStr(const T & v)
```

AST · строки 118–121

```
119 Возвращает CheckOpValueStr( static_cast<typename std::underlying_type<T>::type>(v))
```

<a id="sym-1987752"></a>

## logging::CheckOpResult::CheckOpResult

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 127 · function

```
logging::CheckOpResult::CheckOpResult()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1987753"></a>

## logging::CheckOpResult::CheckOpResult

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 132 · prototype

```
BASE_EXPORT logging::CheckOpResult::CheckOpResult(const char * expr_str,char * v1_str,char * v2_str)
```

Комментарий исходника

```
A non-success result. expr_str is something like "foo != bar". v1_str and
v2_str are the stringified run-time values of foo and bar. Takes ownership
of v1_str and v2_str.
```

<a id="sym-1987754"></a>

## logging::CheckOpResult::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/check_op.h, строка 135 · function

```
logging::CheckOpResult::operator bool() const
```

Возвращает результат применения оператора ! к message_.

Границы Ctags · строки 135–135

```
135 Возвращает !message_
```

<a id="sym-1987755"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 51 · prototype

```
base::CommandLine::CommandLine(NoProgram no_program)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987756"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 54 · prototype

```
base::CommandLine::CommandLine(const FilePath & program)
```

Комментарий исходника

```
Construct a new command line with |program| as argv[0].
```

<a id="sym-1987757"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 57 · prototype

```
base::CommandLine::CommandLine(int argc,const CharType * const * argv)
```

Комментарий исходника

```
Construct a new command line from an argument list.
```

<a id="sym-1987758"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 58 · prototype

```
base::CommandLine::CommandLine(const StringVector & argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987759"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 60 · prototype

```
base::CommandLine::CommandLine(const CommandLine & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987760"></a>

## base::CommandLine::operator =

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 61 · prototype

```
CommandLine & base::CommandLine::operator =(const CommandLine & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987761"></a>

## base::CommandLine::~CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 63 · prototype

```
base::CommandLine::~CommandLine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1987762"></a>

## base::CommandLine::set_slash_is_not_a_switch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 73 · prototype

```
void base::CommandLine::set_slash_is_not_a_switch()
```

Комментарий исходника

```
By default this class will treat command-line arguments beginning with
slashes as switches on Windows, but not other platforms.

If this behavior is inappropriate for your application, you can call this
function BEFORE initializing the current process' global command line
object and the behavior will be the same as Posix systems (only hyphens
begin switches, everything else will be an arg).
```

<a id="sym-1987763"></a>

## base::CommandLine::InitUsingArgvForTesting

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 80 · prototype

```
void base::CommandLine::InitUsingArgvForTesting(int argc,const char * const * argv)
```

Комментарий исходника

```
Normally when the CommandLine singleton is initialized it gets the command
line via the GetCommandLineW API and then uses the shell32 API
CommandLineToArgvW to parse the command line and convert it back to
argc and argv. Tests who don't want this dependency on shell32 and need
to honor the arguments passed in should use this function.
```

<a id="sym-1987764"></a>

## base::CommandLine::Init

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 89 · prototype

```
bool base::CommandLine::Init(int argc,const char * const * argv)
```

Комментарий исходника

```
Initialize the current process CommandLine singleton. On Windows, ignores
its arguments (we instead parse GetCommandLineW() directly) because we
don't trust the CRT's parsing of the command line, but it still must be
called to set up the command line. Returns false if initialization has
already occurred, and true otherwise. Only the caller receiving a 'true'
return value should take responsibility for calling Reset.
```

<a id="sym-1987765"></a>

## base::CommandLine::Reset

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 96 · prototype

```
void base::CommandLine::Reset()
```

Комментарий исходника

```
Destroys the current process CommandLine singleton. This is necessary if
you want to reset the base library to its initial state (for example, in an
outer library that needs to be able to terminate, and be re-initialized).
If Init is called only once, as in main(), Reset() is not necessary.
Do not call this in tests. Use base::test::ScopedCommandLine instead.
```

<a id="sym-1987766"></a>

## base::CommandLine::ForCurrentProcess

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 101 · prototype

```
CommandLine * base::CommandLine::ForCurrentProcess()
```

Комментарий исходника

```
Get the singleton CommandLine representing the current process's
command line. Note: returned value is mutable, but not thread safe;
only mutate if you know what you're doing!
```

<a id="sym-1987767"></a>

## base::CommandLine::InitializedForCurrentProcess

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 104 · prototype

```
bool base::CommandLine::InitializedForCurrentProcess()
```

Комментарий исходника

```
Returns true if the CommandLine has been initialized for the given process.
```

<a id="sym-1987768"></a>

## base::CommandLine::FromString

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 107 · prototype

```
CommandLine base::CommandLine::FromString(StringPieceType command_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987769"></a>

## base::CommandLine::InitFromArgv

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 111 · prototype

```
void base::CommandLine::InitFromArgv(int argc,const CharType * const * argv)
```

Комментарий исходника

```
Initialize from an argv vector.
```

<a id="sym-1987770"></a>

## base::CommandLine::InitFromArgv

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 112 · prototype

```
void base::CommandLine::InitFromArgv(const StringVector & argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987771"></a>

## base::CommandLine::GetCommandLineString

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 119 · prototype

```
StringType base::CommandLine::GetCommandLineString() const
```

Комментарий исходника

```
Constructs and returns the represented command line string.
CAUTION! This should be avoided on POSIX because quoting behavior is
unclear.
CAUTION! If writing a command line to the Windows registry, use
GetCommandLineStringForShell() instead.
```

<a id="sym-1987772"></a>

## base::CommandLine::GetCommandLineStringForShell

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 131 · prototype

```
StringType base::CommandLine::GetCommandLineStringForShell() const
```

Комментарий исходника

```
Returns the command-line string in the proper format for the Windows shell,
ending with the argument placeholder "--single-argument %1". The single-
argument switch prevents unexpected parsing of arguments from other
software that cannot be trusted to escape double quotes when substituting
into a placeholder (e.g., "%1" insert sequences populated by the Windows
shell).
NOTE: this must be used to generate the command-line string for the shell
even if this command line was parsed from a string with the proper syntax,
because the --single-argument switch is not preserved during parsing.
```

<a id="sym-1987773"></a>

## base::CommandLine::GetCommandLineStringWithUnsafeInsertSequences

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 138 · prototype

```
StringType base::CommandLine::GetCommandLineStringWithUnsafeInsertSequences() const
```

Комментарий исходника

```
Returns the represented command-line string. Allows the use of unsafe
Windows insert sequences like "%1". Only use this method if
GetCommandLineStringForShell() is not adequate AND the processor inserting
the arguments is known to do so securely (i.e., is not the Windows shell).
If in doubt, do not use.
```

<a id="sym-1987774"></a>

## base::CommandLine::GetArgumentsString

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 144 · prototype

```
StringType base::CommandLine::GetArgumentsString() const
```

Комментарий исходника

```
Constructs and returns the represented arguments string.
CAUTION! This should be avoided on POSIX because quoting behavior is
unclear.
```

<a id="sym-1987775"></a>

## base::CommandLine::argv

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 147 · function

```
const StringVector & base::CommandLine::argv() const
```

Границы Ctags · строки 147–147

```
147 Возвращает argv_
```

<a id="sym-1987776"></a>

## base::CommandLine::GetProgram

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 150 · prototype

```
FilePath base::CommandLine::GetProgram() const
```

Комментарий исходника

```
Get and Set the program part of the command line string (the first item).
```

<a id="sym-1987777"></a>

## base::CommandLine::SetProgram

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 151 · prototype

```
void base::CommandLine::SetProgram(const FilePath & program)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987778"></a>

## base::CommandLine::HasSwitch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 158 · prototype

```
bool base::CommandLine::HasSwitch(StringPiece switch_string) const
```

Комментарий исходника

```
Returns true if this command line contains the given switch.
Switch names must be lowercase.
The second override provides an optimized version to avoid inlining codegen
at every callsite to find the length of the constant and construct a
StringPiece.
```

<a id="sym-1987779"></a>

## base::CommandLine::HasSwitch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 159 · prototype

```
bool base::CommandLine::HasSwitch(const char switch_constant[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987780"></a>

## base::CommandLine::GetSwitchValueASCII

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 164 · prototype

```
std::string base::CommandLine::GetSwitchValueASCII(StringPiece switch_string) const
```

Комментарий исходника

```
Returns the value associated with the given switch. If the switch has no
value or isn't present, this method returns the empty string.
Switch names must be lowercase.
```

<a id="sym-1987781"></a>

## base::CommandLine::GetSwitchValuePath

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 165 · prototype

```
FilePath base::CommandLine::GetSwitchValuePath(StringPiece switch_string) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987782"></a>

## base::CommandLine::GetSwitchValueNative

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 166 · prototype

```
StringType base::CommandLine::GetSwitchValueNative(StringPiece switch_string) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1987783"></a>

## base::CommandLine::GetSwitches

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 169 · function

```
const SwitchMap & base::CommandLine::GetSwitches() const
```

Границы Ctags · строки 169–169

```
169 Возвращает switches_
```

<a id="sym-1987784"></a>

## base::CommandLine::AppendSwitch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 173 · prototype

```
void base::CommandLine::AppendSwitch(StringPiece switch_string)
```

Комментарий исходника

```
Append a switch [with optional value] to the command line.
Note: Switches will precede arguments regardless of appending order.
```

<a id="sym-1987785"></a>

## base::CommandLine::AppendSwitchPath

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 174 · prototype

```
void base::CommandLine::AppendSwitchPath(StringPiece switch_string,const FilePath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987786"></a>

## base::CommandLine::AppendSwitchNative

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 175 · prototype

```
void base::CommandLine::AppendSwitchNative(StringPiece switch_string,StringPieceType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987787"></a>

## base::CommandLine::AppendSwitchASCII

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 176 · prototype

```
void base::CommandLine::AppendSwitchASCII(StringPiece switch_string,StringPiece value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987788"></a>

## base::CommandLine::RemoveSwitch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 180 · prototype

```
void base::CommandLine::RemoveSwitch(const base::StringPiece switch_key_without_prefix)
```

Комментарий исходника

```
Removes the switch that matches |switch_key_without_prefix|, regardless of
prefix and value. If no such switch is present, this has no effect.
```

<a id="sym-1987789"></a>

## base::CommandLine::CopySwitchesFrom

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 184 · prototype

```
void base::CommandLine::CopySwitchesFrom(const CommandLine & source,const char * const switches[],size_t count)
```

Комментарий исходника

```
Copy a set of switches (and any values) from another command line.
Commonly used when launching a subprocess.
```

<a id="sym-1987790"></a>

## base::CommandLine::GetArgs

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 189 · prototype

```
StringVector base::CommandLine::GetArgs() const
```

Комментарий исходника

```
Get the remaining arguments to the command.
```

<a id="sym-1987791"></a>

## base::CommandLine::AppendArg

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 195 · prototype

```
void base::CommandLine::AppendArg(StringPiece value)
```

Комментарий исходника

```
Append an argument to the command line. Note that the argument is quoted
properly such that it is interpreted as one argument to the target command.
AppendArg is primarily for ASCII; non-ASCII input is interpreted as UTF-8.
Note: Switches will precede arguments regardless of appending order.
```

<a id="sym-1987792"></a>

## base::CommandLine::AppendArgPath

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 196 · prototype

```
void base::CommandLine::AppendArgPath(const FilePath & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987793"></a>

## base::CommandLine::AppendArgNative

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 197 · prototype

```
void base::CommandLine::AppendArgNative(StringPieceType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1987794"></a>

## base::CommandLine::AppendArguments

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 201 · prototype

```
void base::CommandLine::AppendArguments(const CommandLine & other,bool include_program)
```

Комментарий исходника

```
Append the switches and arguments from another command line to this one.
If |include_program| is true, include |other|'s program as well.
```

<a id="sym-1987795"></a>

## base::CommandLine::PrependWrapper

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 205 · prototype

```
void base::CommandLine::PrependWrapper(StringPieceType wrapper)
```

Комментарий исходника

```
Insert a command before the current command.
Common for debuggers, like "gdb --args".
```

<a id="sym-1987796"></a>

## base::CommandLine::ParseFromString

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 210 · prototype

```
void base::CommandLine::ParseFromString(StringPieceType command_line)
```

Комментарий исходника

```
Initialize by parsing the given command line string.
The program name is assumed to be the first item in the string.
```

<a id="sym-1987797"></a>

## base::CommandLine::HasSingleArgumentSwitch

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 215 · function

```
bool base::CommandLine::HasSingleArgumentSwitch() const
```

AST · строки 215–215

```
215 Возвращает has_single_argument_switch_
```

<a id="sym-1987798"></a>

## base::CommandLine::SetDuplicateSwitchHandler

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 219 · prototype

```
void base::CommandLine::SetDuplicateSwitchHandler(std::unique_ptr<DuplicateSwitchHandler>)
```

Комментарий исходника

```
Sets a delegate that's called when we encounter a duplicate switch
```

<a id="sym-1987799"></a>

## base::CommandLine::CommandLine

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 224 · prototype

```
base::CommandLine::CommandLine()
```

Явное объявление · строки 224–224

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1987800"></a>

## base::CommandLine::AppendSwitchesAndArguments

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 231 · prototype

```
void base::CommandLine::AppendSwitchesAndArguments(const StringVector & argv)
```

Комментарий исходника

```
Append switches and arguments, keeping switches before arguments.
```

<a id="sym-1987801"></a>

## base::CommandLine::GetArgumentsStringInternal

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 236 · prototype

```
StringType base::CommandLine::GetArgumentsStringInternal(bool allow_unsafe_insert_sequences) const
```

Комментарий исходника

```
Internal version of GetArgumentsString to support allowing unsafe insert
sequences in rare cases (see
GetCommandLineStringWithUnsafeInsertSequences).
```

<a id="sym-1987802"></a>

## base::CommandLine::ParseAsSingleArgument

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 249 · prototype

```
void base::CommandLine::ParseAsSingleArgument(const StringType & single_arg_switch_string)
```

Комментарий исходника

```
Initializes by parsing |raw_command_line_string_|, treating everything
after |single_arg_switch_string| + <a single character> as the command
line's single argument, and dropping any arguments previously parsed. The
command line must contain |single_arg_switch_string|, and the argument, if
present, must be separated from |single_arg_switch_string| by one
character.
NOTE: the single-argument switch is not preserved after parsing;
GetCommandLineStringForShell() must be used to reproduce the original
command-line string with single-argument switch.
```

<a id="sym-1987803"></a>

## base::DuplicateSwitchHandler::ResolveDuplicate

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 278 · prototype

```
void base::DuplicateSwitchHandler::ResolveDuplicate(base::StringPiece key,CommandLine::StringPieceType new_value,CommandLine::StringType & out_value)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1987804"></a>

## base::DuplicateSwitchHandler::~DuplicateSwitchHandler

Source/ThirdParty/WebRTC/5414/Include/base/command_line.h, строка 281 · prototype

```
base::DuplicateSwitchHandler::~DuplicateSwitchHandler()
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987805"></a>

## AnalyzerNoReturn

Source/ThirdParty/WebRTC/5414/Include/base/compiler_specific.h, строка 328 · function

```
bool AnalyzerNoReturn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–330

```
329 Возвращает false
```

<a id="sym-1987806"></a>

## AnalyzerAssumeTrue

Source/ThirdParty/WebRTC/5414/Include/base/compiler_specific.h, строка 332 · function

```
bool AnalyzerAssumeTrue(bool arg)
```

AST · строки 332–336

```
335 Возвращает arg || AnalyzerNoReturn()
```

<a id="sym-1987807"></a>

## base::internal::ReversedAdapter::ReversedAdapter

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 23 · function

```
base::internal::ReversedAdapter::ReversedAdapter(T & t)
```

AST · строки 23–23

```
23 Инициализирует — : t_(t)
23 Пустое тело функции.
```

<a id="sym-1987808"></a>

## base::internal::ReversedAdapter::ReversedAdapter

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 24 · function

```
base::internal::ReversedAdapter::ReversedAdapter(const ReversedAdapter & ra)
```

AST · строки 24–24

```
24 Инициализирует — : t_(ra.t_)
24 Пустое тело функции.
```

<a id="sym-1987809"></a>

## base::internal::ReversedAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 25 · prototype

```
ReversedAdapter & base::internal::ReversedAdapter::operator =(const ReversedAdapter &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1987810"></a>

## base::internal::ReversedAdapter::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 27 · function

```
Iterator base::internal::ReversedAdapter::begin() const
```

Возвращает результат std::rbegin с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает std::rbegin(t_)
```

<a id="sym-1987811"></a>

## base::internal::ReversedAdapter::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 28 · function

```
Iterator base::internal::ReversedAdapter::end() const
```

Возвращает результат std::rend с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает std::rend(t_)
```

<a id="sym-1987812"></a>

## base::Reversed

Source/ThirdParty/WebRTC/5414/Include/base/containers/adapters.h, строка 46 · function

```
internal::ReversedAdapter<T> base::Reversed(T & t)
```

AST · строки 46–48

```
47 Возвращает internal::ReversedAdapter<T>(t)
```

<a id="sym-1987813"></a>

## base::BufferIterator::BufferIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 65 · function

```
base::BufferIterator::BufferIterator()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1987814"></a>

## base::BufferIterator::BufferIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 66 · function

```
base::BufferIterator::BufferIterator(B * data,size_t size)
```

AST · строки 66–67

```
67 Инициализирует — : BufferIterator(make_span(data, size))
67 Пустое тело функции.
```

<a id="sym-1987815"></a>

## base::BufferIterator::BufferIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 68 · function

```
base::BufferIterator::BufferIterator(span<B> buffer)
```

AST · строки 68–69

```
69 Инициализирует — : buffer_(buffer), remaining_(buffer)
69 Пустое тело функции.
```

<a id="sym-1987816"></a>

## base::BufferIterator::~BufferIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 70 · function

```
base::BufferIterator::~BufferIterator()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1987817"></a>

## base::BufferIterator::MutableObject

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 77 · function

```
T * base::BufferIterator::MutableObject()
```

AST · строки 77–84

```
78 Объявляет — size_t size = sizeof(T);
79 Если (size > remaining_.size())
80   Возвращает nullptr
81 Объявляет — T* t = reinterpret_cast<T*>(remaining_.data());
82 Записывает в remaining_ значение remaining_.subspan(size)
83 Возвращает t
```

<a id="sym-1987818"></a>

## base::BufferIterator::Object

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 90 · function

```
const T * base::BufferIterator::Object()
```

AST · строки 90–92

```
91 Возвращает MutableObject<const T>()
```

<a id="sym-1987819"></a>

## base::BufferIterator::CopyObject

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 98 · function

```
absl::optional<T> base::BufferIterator::CopyObject()
```

AST · строки 98–105

```
99 Объявляет — absl::optional<T> t;
100 Если (remaining_.size() >= sizeof(T))
101   Вызывает memcpy(&t.emplace(), remaining_.data(), sizeof(T))
102   Записывает в remaining_ значение remaining_.subspan(sizeof(T))
104 Возвращает t
```

<a id="sym-1987820"></a>

## base::BufferIterator::MutableSpan

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 113 · function

```
span<T> base::BufferIterator::MutableSpan(size_t count)
```

AST · строки 113–122

```
114 Объявляет — size_t size;
115 Если (!CheckMul(sizeof(T), count).AssignIfValid(&size))
116   Возвращает span<T>()
117 Если (size > remaining_.size())
118   Возвращает span<T>()
119 Объявляет — auto result = span<T>(reinterpret_cast<T*>(remaining_.data()), count);
120 Записывает в remaining_ значение remaining_.subspan(size)
121 Возвращает result
```

<a id="sym-1987821"></a>

## base::BufferIterator::Span

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 128 · function

```
span<const T> base::BufferIterator::Span(size_t count)
```

AST · строки 128–130

```
129 Возвращает MutableSpan<const T>(count)
```

<a id="sym-1987822"></a>

## base::BufferIterator::Seek

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 133 · function

```
void base::BufferIterator::Seek(size_t to)
```

AST · строки 133–133

```
133 Записывает в remaining_ значение buffer_.subspan(to)
```

<a id="sym-1987823"></a>

## base::BufferIterator::TruncateTo

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 137 · function

```
void base::BufferIterator::TruncateTo(size_t size)
```

AST · строки 137–137

```
137 Записывает в remaining_ значение remaining_.first(size)
```

<a id="sym-1987824"></a>

## base::BufferIterator::total_size

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 140 · function

```
size_t base::BufferIterator::total_size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает buffer_.size()
```

<a id="sym-1987825"></a>

## base::BufferIterator::position

Source/ThirdParty/WebRTC/5414/Include/base/containers/buffer_iterator.h, строка 143 · function

```
size_t base::BufferIterator::position() const
```

AST · строки 143–147

```
144 Вызывает DCHECK(buffer_.data() <= remaining_.data())
145 Вызывает DCHECK(remaining_.data() <= buffer_.data() + buffer_.size())
146 Возвращает static_cast<size_t>(remaining_.data() - buffer_.data())
```

<a id="sym-1987826"></a>

## base::CheckedContiguousIterator::CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 38 · prototype

```
base::CheckedContiguousIterator::CheckedContiguousIterator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987827"></a>

## base::CheckedContiguousIterator::CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 40 · function

```
base::CheckedContiguousIterator::CheckedContiguousIterator(T * start,const T * end)
```

AST · строки 40–41

```
41 Инициализирует — : CheckedContiguousIterator(start, start, end)
41 Пустое тело функции.
```

<a id="sym-1987828"></a>

## base::CheckedContiguousIterator::CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 43 · function

```
base::CheckedContiguousIterator::CheckedContiguousIterator(const T * start,T * current,const T * end)
```

AST · строки 43–47

```
44 Инициализирует — : start_(start), current_(current), end_(end)
45 Вызывает CHECK_LE(start, current)
46 Вызывает CHECK_LE(current, end)
```

<a id="sym-1987829"></a>

## base::CheckedContiguousIterator::CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 49 · prototype

```
base::CheckedContiguousIterator::CheckedContiguousIterator(const CheckedContiguousIterator & other)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987830"></a>

## base::CheckedContiguousIterator::CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 60 · function

```
base::CheckedContiguousIterator::CheckedContiguousIterator(const CheckedContiguousIterator<U> & other)
```

AST · строки 60–67

```
61 Инициализирует — : start_(other.start_), current_(other.current_), end_(other.end_)
65 Вызывает DCHECK_LE(other.start_, other.current_)
66 Вызывает DCHECK_LE(other.current_, other.end_)
```

<a id="sym-1987831"></a>

## base::CheckedContiguousIterator::~CheckedContiguousIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 69 · prototype

```
base::CheckedContiguousIterator::~CheckedContiguousIterator()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987832"></a>

## base::CheckedContiguousIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 71 · prototype

```
CheckedContiguousIterator & base::CheckedContiguousIterator::operator =(const CheckedContiguousIterator & other)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1987833"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 74 · function

```
bool base::operator ==(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 74–78

```
76 Вызывает lhs.CheckComparable(rhs)
77 Возвращает lhs.current_ == rhs.current_
```

<a id="sym-1987834"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 80 · function

```
bool base::operator !=(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 80–84

```
82 Вызывает lhs.CheckComparable(rhs)
83 Возвращает lhs.current_ != rhs.current_
```

<a id="sym-1987835"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 86 · function

```
bool base::operator <(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 86–90

```
88 Вызывает lhs.CheckComparable(rhs)
89 Возвращает lhs.current_ < rhs.current_
```

<a id="sym-1987836"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 92 · function

```
bool base::operator <=(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 92–96

```
94 Вызывает lhs.CheckComparable(rhs)
95 Возвращает lhs.current_ <= rhs.current_
```

<a id="sym-1987837"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 97 · function

```
bool base::operator >(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 97–101

```
99 Вызывает lhs.CheckComparable(rhs)
100 Возвращает lhs.current_ > rhs.current_
```

<a id="sym-1987838"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 103 · function

```
bool base::operator >=(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 103–107

```
105 Вызывает lhs.CheckComparable(rhs)
106 Возвращает lhs.current_ >= rhs.current_
```

<a id="sym-1987839"></a>

## base::CheckedContiguousIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 109 · function

```
CheckedContiguousIterator & base::CheckedContiguousIterator::operator ++()
```

Границы Ctags · строки 109–113

```
110 Вызывает CHECK_NE(current_, end_)
111 Операция — ++current_
112 Возвращает *this
```

<a id="sym-1987840"></a>

## base::CheckedContiguousIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 115 · function

```
CheckedContiguousIterator base::CheckedContiguousIterator::operator ++(int)
```

AST · строки 115–119

```
116 Объявляет — CheckedContiguousIterator old = *this;
117 Операция — ++*this
118 Возвращает old
```

<a id="sym-1987841"></a>

## base::CheckedContiguousIterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 121 · function

```
CheckedContiguousIterator & base::CheckedContiguousIterator::operator --()
```

Границы Ctags · строки 121–125

```
122 Вызывает CHECK_NE(current_, start_)
123 Операция — --current_
124 Возвращает *this
```

<a id="sym-1987842"></a>

## base::CheckedContiguousIterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 127 · function

```
CheckedContiguousIterator base::CheckedContiguousIterator::operator --(int)
```

AST · строки 127–131

```
128 Объявляет — CheckedContiguousIterator old = *this;
129 Операция — --*this
130 Возвращает old
```

<a id="sym-1987843"></a>

## base::CheckedContiguousIterator::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 133 · function

```
CheckedContiguousIterator & base::CheckedContiguousIterator::operator +=(difference_type rhs)
```

Границы Ctags · строки 133–141

```
134 Если (rhs > 0)
135   Вызывает CHECK_LE(rhs, end_ - current_)
136 Иначе
137   Вызывает CHECK_LE(-rhs, current_ - start_)
139 Обновляет current_ операцией += с rhs
140 Возвращает *this
```

<a id="sym-1987844"></a>

## base::CheckedContiguousIterator::operator +

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 143 · function

```
CheckedContiguousIterator base::CheckedContiguousIterator::operator +(difference_type rhs) const
```

AST · строки 143–147

```
144 Объявляет — CheckedContiguousIterator it = *this;
145 Обновляет it операцией += с rhs
146 Возвращает it
```

<a id="sym-1987845"></a>

## base::CheckedContiguousIterator::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 149 · function

```
CheckedContiguousIterator & base::CheckedContiguousIterator::operator -=(difference_type rhs)
```

Границы Ctags · строки 149–157

```
150 Если (rhs < 0)
151   Вызывает CHECK_LE(-rhs, end_ - current_)
152 Иначе
153   Вызывает CHECK_LE(rhs, current_ - start_)
155 Обновляет current_ операцией -= с rhs
156 Возвращает *this
```

<a id="sym-1987846"></a>

## base::CheckedContiguousIterator::operator -

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 159 · function

```
CheckedContiguousIterator base::CheckedContiguousIterator::operator -(difference_type rhs) const
```

AST · строки 159–163

```
160 Объявляет — CheckedContiguousIterator it = *this;
161 Обновляет it операцией -= с rhs
162 Возвращает it
```

<a id="sym-1987847"></a>

## base::operator -

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 165 · function

```
difference_type base::operator -(const CheckedContiguousIterator & lhs,const CheckedContiguousIterator & rhs)
```

AST · строки 165–170

```
168 Вызывает lhs.CheckComparable(rhs)
169 Возвращает lhs.current_ - rhs.current_
```

<a id="sym-1987848"></a>

## base::CheckedContiguousIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 172 · function

```
reference base::CheckedContiguousIterator::operator *() const
```

AST · строки 172–175

```
173 Вызывает CHECK_NE(current_, end_)
174 Возвращает *current_
```

<a id="sym-1987849"></a>

## base::CheckedContiguousIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 177 · function

```
pointer base::CheckedContiguousIterator::operator ->() const
```

AST · строки 177–180

```
178 Вызывает CHECK_NE(current_, end_)
179 Возвращает current_
```

<a id="sym-1987850"></a>

## base::CheckedContiguousIterator::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 182 · function

```
reference base::CheckedContiguousIterator::operator [](difference_type rhs) const
```

AST · строки 182–186

```
183 Вызывает CHECK_GE(rhs, 0)
184 Вызывает CHECK_LT(rhs, end_ - current_)
185 Возвращает current_[rhs]
```

<a id="sym-1987851"></a>

## base::CheckedContiguousIterator::IsRangeMoveSafe

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 188 · function

```
bool base::CheckedContiguousIterator::IsRangeMoveSafe(const CheckedContiguousIterator & from_begin,const CheckedContiguousIterator & from_end,const CheckedContiguousIterator & to)
```

AST · строки 188–202

```
192 Если (from_end < from_begin)
193   Возвращает false
194 Объявляет — const auto from_begin_uintptr = get_uintptr(from_begin.current_);
195 Объявляет — const auto from_end_uintptr = get_uintptr(from_end.current_);
196 Объявляет — const auto to_begin_uintptr = get_uintptr(to.current_);
197 Объявляет — const auto to_end_uintptr = get_uintptr((to + std::distance(from_begin, from_end)).current_);
200 Возвращает to_begin_uintptr >= from_end_uintptr || to_end_uintptr <= from_begin_uintptr
```

<a id="sym-1987852"></a>

## base::CheckedContiguousIterator::CheckComparable

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 205 · function

```
void base::CheckedContiguousIterator::CheckComparable(const CheckedContiguousIterator & other) const
```

AST · строки 205–208

```
206 Вызывает CHECK_EQ(start_, other.start_)
207 Вызывает CHECK_EQ(end_, other.end_)
```

<a id="sym-1987853"></a>

## std::pointer_traits::pointer_to

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 253 · function

```
pointer std::pointer_traits::pointer_to(element_type & r)
```

Возвращает результат pointer с аргументами &r, &r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает pointer(&r, &r)
```

<a id="sym-1987854"></a>

## std::pointer_traits::to_address

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_iterators.h, строка 257 · function

```
element_type * std::pointer_traits::to_address(pointer p)
```

AST · строки 257–259

```
258 Возвращает p.current_
```

<a id="sym-1987855"></a>

## base::CheckedContiguousRange::CheckedContiguousRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 75 · prototype

```
base::CheckedContiguousRange::CheckedContiguousRange()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987856"></a>

## base::CheckedContiguousRange::CheckedContiguousRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 85 · function

```
base::CheckedContiguousRange::CheckedContiguousRange(Container && container)
```

AST · строки 85–86

```
86 Инициализирует — : container_(&container)
86 Пустое тело функции.
```

<a id="sym-1987857"></a>

## base::CheckedContiguousRange::CheckedContiguousRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 98 · function

```
base::CheckedContiguousRange::CheckedContiguousRange(CheckedContiguousRange<Container> range)
```

AST · строки 98–100

```
100 Инициализирует — : container_(range.container_)
100 Пустое тело функции.
```

<a id="sym-1987858"></a>

## base::CheckedContiguousRange::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 102 · function

```
iterator base::CheckedContiguousRange::begin() const
```

AST · строки 102–104

```
103 Возвращает iterator(data(), data(), data() + size())
```

<a id="sym-1987859"></a>

## base::CheckedContiguousRange::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 106 · function

```
iterator base::CheckedContiguousRange::end() const
```

AST · строки 106–108

```
107 Возвращает iterator(data(), data() + size(), data() + size())
```

<a id="sym-1987860"></a>

## base::CheckedContiguousRange::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 110 · function

```
const_iterator base::CheckedContiguousRange::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает begin()
```

<a id="sym-1987861"></a>

## base::CheckedContiguousRange::cend

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 112 · function

```
const_iterator base::CheckedContiguousRange::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает end()
```

<a id="sym-1987862"></a>

## base::CheckedContiguousRange::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 114 · function

```
reverse_iterator base::CheckedContiguousRange::rbegin() const
```

AST · строки 114–116

```
115 Возвращает reverse_iterator(end())
```

<a id="sym-1987863"></a>

## base::CheckedContiguousRange::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 118 · function

```
reverse_iterator base::CheckedContiguousRange::rend() const
```

AST · строки 118–120

```
119 Возвращает reverse_iterator(begin())
```

<a id="sym-1987864"></a>

## base::CheckedContiguousRange::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 122 · function

```
const_reverse_iterator base::CheckedContiguousRange::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает rbegin()
```

<a id="sym-1987865"></a>

## base::CheckedContiguousRange::crend

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 124 · function

```
const_reverse_iterator base::CheckedContiguousRange::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает rend()
```

<a id="sym-1987866"></a>

## base::CheckedContiguousRange::front

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 126 · function

```
reference base::CheckedContiguousRange::front() const
```

AST · строки 126–126

```
126 Возвращает *begin()
```

<a id="sym-1987867"></a>

## base::CheckedContiguousRange::back

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 128 · function

```
reference base::CheckedContiguousRange::back() const
```

AST · строки 128–128

```
128 Возвращает *(end() - 1)
```

<a id="sym-1987868"></a>

## base::CheckedContiguousRange::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 130 · function

```
reference base::CheckedContiguousRange::operator [](size_type idx) const
```

AST · строки 130–133

```
131 Вызывает CHECK(idx < size())
132 Возвращает *(begin() + static_cast<difference_type>(idx))
```

<a id="sym-1987869"></a>

## base::CheckedContiguousRange::data

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 135 · function

```
pointer base::CheckedContiguousRange::data() const
```

AST · строки 135–137

```
136 Возвращает container_ ? std::data(*container_) : nullptr
```

<a id="sym-1987870"></a>

## base::CheckedContiguousRange::cdata

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 139 · function

```
const_pointer base::CheckedContiguousRange::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает data()
```

<a id="sym-1987871"></a>

## base::CheckedContiguousRange::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 141 · function

```
size_type base::CheckedContiguousRange::size() const
```

AST · строки 141–143

```
142 Возвращает container_ ? std::size(*container_) : 0
```

<a id="sym-1987872"></a>

## base::CheckedContiguousRange::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 145 · function

```
bool base::CheckedContiguousRange::empty() const
```

AST · строки 145–147

```
146 Возвращает container_ ? std::empty(*container_) : true
```

<a id="sym-1987873"></a>

## base::MakeCheckedContiguousRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 160 · function

```
auto base::MakeCheckedContiguousRange(ContiguousContainer && container)
```

AST · строки 160–164

```
162 Возвращает CheckedContiguousRange<std::remove_reference_t<ContiguousContainer>>( std::forward<ContiguousContainer>(container))
```

<a id="sym-1987874"></a>

## base::MakeCheckedContiguousConstRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/checked_range.h, строка 167 · function

```
auto base::MakeCheckedContiguousConstRange(ContiguousContainer && container)
```

AST · строки 167–172

```
169 Возвращает CheckedContiguousConstRange< std::remove_reference_t<ContiguousContainer>>( std::forward<ContiguousContainer>(container))
```

<a id="sym-1987875"></a>

## base::internal::circular_deque_const_iterator::circular_deque_const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 141 · function

```
base::internal::circular_deque_const_iterator::circular_deque_const_iterator()
```

AST · строки 141–145

```
141 Инициализирует — : parent_deque_(nullptr), index_(0)
142 Ветка препроцессора — #if DCHECK_IS_ON()
143   Записывает в created_generation_ значение 0
```

<a id="sym-1987876"></a>

## base::internal::circular_deque_const_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 148 · function

```
const T & base::internal::circular_deque_const_iterator::operator *() const
```

Границы Ctags · строки 148–152

```
149 Вызывает CheckUnstableUsage()
150 Вызывает parent_deque_->CheckValidIndex(index_)
151 Возвращает parent_deque_->buffer_[index_]
```

<a id="sym-1987877"></a>

## base::internal::circular_deque_const_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 153 · function

```
const T * base::internal::circular_deque_const_iterator::operator ->() const
```

AST · строки 153–157

```
154 Вызывает CheckUnstableUsage()
155 Вызывает parent_deque_->CheckValidIndex(index_)
156 Возвращает &parent_deque_->buffer_[index_]
```

<a id="sym-1987878"></a>

## base::internal::circular_deque_const_iterator::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 158 · function

```
const value_type & base::internal::circular_deque_const_iterator::operator [](difference_type i) const
```

Границы Ctags · строки 158–158

```
158 Возвращает *(*this + i)
```

<a id="sym-1987879"></a>

## base::internal::circular_deque_const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 161 · function

```
circular_deque_const_iterator & base::internal::circular_deque_const_iterator::operator ++()
```

Границы Ctags · строки 161–164

```
162 Вызывает Increment()
163 Возвращает *this
```

<a id="sym-1987880"></a>

## base::internal::circular_deque_const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 165 · function

```
circular_deque_const_iterator base::internal::circular_deque_const_iterator::operator ++(int)
```

AST · строки 165–169

```
166 Объявляет — circular_deque_const_iterator ret = *this;
167 Вызывает Increment()
168 Возвращает ret
```

<a id="sym-1987881"></a>

## base::internal::circular_deque_const_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 170 · function

```
circular_deque_const_iterator & base::internal::circular_deque_const_iterator::operator --()
```

Границы Ctags · строки 170–173

```
171 Вызывает Decrement()
172 Возвращает *this
```

<a id="sym-1987882"></a>

## base::internal::circular_deque_const_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 174 · function

```
circular_deque_const_iterator base::internal::circular_deque_const_iterator::operator --(int)
```

AST · строки 174–178

```
175 Объявляет — circular_deque_const_iterator ret = *this;
176 Вызывает Decrement()
177 Возвращает ret
```

<a id="sym-1987883"></a>

## base::internal::operator +

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 181 · function

```
circular_deque_const_iterator base::internal::operator +(const circular_deque_const_iterator & iter,difference_type offset)
```

AST · строки 181–187

```
184 Объявляет — circular_deque_const_iterator ret = iter;
185 Вызывает ret.Add(offset)
186 Возвращает ret
```

<a id="sym-1987884"></a>

## base::internal::circular_deque_const_iterator::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 188 · function

```
circular_deque_const_iterator & base::internal::circular_deque_const_iterator::operator +=(difference_type offset)
```

Границы Ctags · строки 188–191

```
189 Вызывает Add(offset)
190 Возвращает *this
```

<a id="sym-1987885"></a>

## base::internal::operator -

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 192 · function

```
circular_deque_const_iterator base::internal::operator -(const circular_deque_const_iterator & iter,difference_type offset)
```

AST · строки 192–198

```
195 Объявляет — circular_deque_const_iterator ret = iter;
196 Вызывает ret.Add(-offset)
197 Возвращает ret
```

<a id="sym-1987886"></a>

## base::internal::circular_deque_const_iterator::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 199 · function

```
circular_deque_const_iterator & base::internal::circular_deque_const_iterator::operator -=(difference_type offset)
```

Границы Ctags · строки 199–202

```
200 Вызывает Add(-offset)
201 Возвращает *this
```

<a id="sym-1987887"></a>

## base::internal::operator -

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 204 · function

```
std::ptrdiff_t base::internal::operator -(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

Границы Ctags · строки 204–208

```
206 Вызывает lhs.CheckComparable(rhs)
207 Возвращает lhs.OffsetFromBegin() - rhs.OffsetFromBegin()
```

<a id="sym-1987888"></a>

## base::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 211 · function

```
bool base::internal::operator ==(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 211–215

```
213 Вызывает lhs.CheckComparable(rhs)
214 Возвращает lhs.index_ == rhs.index_
```

<a id="sym-1987889"></a>

## base::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 216 · function

```
bool base::internal::operator !=(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 216–219

```
218 Возвращает !(lhs == rhs)
```

<a id="sym-1987890"></a>

## base::internal::operator <

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 220 · function

```
bool base::internal::operator <(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 220–224

```
222 Вызывает lhs.CheckComparable(rhs)
223 Возвращает lhs.OffsetFromBegin() < rhs.OffsetFromBegin()
```

<a id="sym-1987891"></a>

## base::internal::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 225 · function

```
bool base::internal::operator <=(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 225–228

```
227 Возвращает !(lhs > rhs)
```

<a id="sym-1987892"></a>

## base::internal::operator >

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 229 · function

```
bool base::internal::operator >(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 229–233

```
231 Вызывает lhs.CheckComparable(rhs)
232 Возвращает lhs.OffsetFromBegin() > rhs.OffsetFromBegin()
```

<a id="sym-1987893"></a>

## base::internal::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 234 · function

```
bool base::internal::operator >=(const circular_deque_const_iterator & lhs,const circular_deque_const_iterator & rhs)
```

AST · строки 234–237

```
236 Возвращает !(lhs < rhs)
```

<a id="sym-1987894"></a>

## base::internal::circular_deque_const_iterator::circular_deque_const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 242 · function

```
base::internal::circular_deque_const_iterator::circular_deque_const_iterator(const circular_deque<T> * parent,size_t index)
```

AST · строки 242–247

```
243 Инициализирует — : parent_deque_(parent), index_(index)
244 Ветка препроцессора — #if DCHECK_IS_ON()
245   Записывает в created_generation_ значение parent->generation_
```

<a id="sym-1987895"></a>

## base::internal::circular_deque_const_iterator::OffsetFromBegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 251 · function

```
size_t base::internal::circular_deque_const_iterator::OffsetFromBegin() const
```

AST · строки 251–255

```
252 Если (index_ >= parent_deque_->begin_)
253   Возвращает index_ - parent_deque_->begin_
254 Возвращает parent_deque_->buffer_.capacity() - parent_deque_->begin_ + index_
```

<a id="sym-1987896"></a>

## base::internal::circular_deque_const_iterator::Increment

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 258 · function

```
void base::internal::circular_deque_const_iterator::Increment()
```

AST · строки 258–264

```
259 Вызывает CheckUnstableUsage()
260 Вызывает parent_deque_->CheckValidIndex(index_)
261 Операция — index_++
262 Если (index_ == parent_deque_->buffer_.capacity())
263   Записывает в index_ значение 0
```

<a id="sym-1987897"></a>

## base::internal::circular_deque_const_iterator::Decrement

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 265 · function

```
void base::internal::circular_deque_const_iterator::Decrement()
```

AST · строки 265–272

```
266 Вызывает CheckUnstableUsage()
267 Вызывает parent_deque_->CheckValidIndexOrEnd(index_)
268 Если (index_ == 0)
269   Записывает в index_ значение parent_deque_->buffer_.capacity() - 1
270 Иначе
271   Операция — index_--
```

<a id="sym-1987898"></a>

## base::internal::circular_deque_const_iterator::Add

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 273 · function

```
void base::internal::circular_deque_const_iterator::Add(difference_type delta)
```

AST · строки 273–293

```
274 Вызывает CheckUnstableUsage()
275 Ветка препроцессора — #if DCHECK_IS_ON()
276   Если (delta <= 0)
277     Вызывает parent_deque_->CheckValidIndexOrEnd(index_)
278   Иначе
279     Вызывает parent_deque_->CheckValidIndex(index_)
285 Если (delta == 0)
286   Завершает вызов без значения
288 Объявляет — difference_type new_offset = OffsetFromBegin() + delta;
289 Вызывает DCHECK(new_offset >= 0 && new_offset <= static_cast<difference_type>(parent_deque_->size()))
291 Записывает в index_ значение (new_offset + parent_deque_->begin_) % parent_deque_->buffer_.capacity()
```

<a id="sym-1987899"></a>

## base::internal::circular_deque_const_iterator::CheckUnstableUsage

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 296 · function

```
void base::internal::circular_deque_const_iterator::CheckUnstableUsage() const
```

AST · строки 296–303

```
297 Вызывает DCHECK(parent_deque_)
301 Операция — DCHECK(created_generation_ == parent_deque_->generation_) << "circular_deque iterator dereferenced after mutation."
```

<a id="sym-1987900"></a>

## base::internal::circular_deque_const_iterator::CheckComparable

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 304 · function

```
void base::internal::circular_deque_const_iterator::CheckComparable(const circular_deque_const_iterator & other) const
```

AST · строки 304–311

```
305 Вызывает DCHECK(parent_deque_ == other.parent_deque_)
310 Вызывает DCHECK(created_generation_ == other.created_generation_)
```

<a id="sym-1987901"></a>

## base::internal::circular_deque_const_iterator::CheckUnstableUsage

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 313 · function

```
void base::internal::circular_deque_const_iterator::CheckUnstableUsage() const
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1987902"></a>

## base::internal::circular_deque_const_iterator::CheckComparable

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 314 · function

```
void base::internal::circular_deque_const_iterator::CheckComparable(const circular_deque_const_iterator &) const
```

AST · строки 314–314

```
314 Пустое тело функции.
```

<a id="sym-1987903"></a>

## base::internal::circular_deque_iterator::circular_deque_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 347 · function

```
base::internal::circular_deque_iterator::circular_deque_iterator()
```

AST · строки 347–347

```
347 Инициализирует — : circular_deque_const_iterator<T>()
347 Пустое тело функции.
```

<a id="sym-1987904"></a>

## base::internal::circular_deque_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 350 · function

```
T & base::internal::circular_deque_iterator::operator *() const
```

Границы Ctags · строки 350–350

```
350 Возвращает const_cast<T&>(base::operator*())
```

<a id="sym-1987905"></a>

## base::internal::circular_deque_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 351 · function

```
T * base::internal::circular_deque_iterator::operator ->() const
```

AST · строки 351–351

```
351 Возвращает const_cast<T*>(base::operator->())
```

<a id="sym-1987906"></a>

## base::internal::circular_deque_iterator::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 352 · function

```
T & base::internal::circular_deque_iterator::operator [](difference_type i)
```

Границы Ctags · строки 352–354

```
353 Возвращает const_cast<T&>(base::operator[](i))
```

<a id="sym-1987907"></a>

## base::internal::operator +

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 357 · function

```
circular_deque_iterator base::internal::operator +(const circular_deque_iterator & iter,difference_type offset)
```

AST · строки 357–362

```
359 Объявляет — circular_deque_iterator ret = iter;
360 Вызывает ret.Add(offset)
361 Возвращает ret
```

<a id="sym-1987908"></a>

## base::internal::circular_deque_iterator::operator +=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 363 · function

```
circular_deque_iterator & base::internal::circular_deque_iterator::operator +=(difference_type offset)
```

Границы Ctags · строки 363–366

```
364 Вызывает base::Add(offset)
365 Возвращает *this
```

<a id="sym-1987909"></a>

## base::internal::operator -

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 367 · function

```
circular_deque_iterator base::internal::operator -(const circular_deque_iterator & iter,difference_type offset)
```

AST · строки 367–372

```
369 Объявляет — circular_deque_iterator ret = iter;
370 Вызывает ret.Add(-offset)
371 Возвращает ret
```

<a id="sym-1987910"></a>

## base::internal::circular_deque_iterator::operator -=

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 373 · function

```
circular_deque_iterator & base::internal::circular_deque_iterator::operator -=(difference_type offset)
```

Границы Ctags · строки 373–376

```
374 Вызывает base::Add(-offset)
375 Возвращает *this
```

<a id="sym-1987911"></a>

## base::internal::circular_deque_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 379 · function

```
circular_deque_iterator & base::internal::circular_deque_iterator::operator ++()
```

Границы Ctags · строки 379–382

```
380 Вызывает base::Increment()
381 Возвращает *this
```

<a id="sym-1987912"></a>

## base::internal::circular_deque_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 383 · function

```
circular_deque_iterator base::internal::circular_deque_iterator::operator ++(int)
```

AST · строки 383–387

```
384 Объявляет — circular_deque_iterator ret = *this;
385 Вызывает base::Increment()
386 Возвращает ret
```

<a id="sym-1987913"></a>

## base::internal::circular_deque_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 388 · function

```
circular_deque_iterator & base::internal::circular_deque_iterator::operator --()
```

Границы Ctags · строки 388–391

```
389 Вызывает base::Decrement()
390 Возвращает *this
```

<a id="sym-1987914"></a>

## base::internal::circular_deque_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 392 · function

```
circular_deque_iterator base::internal::circular_deque_iterator::operator --(int)
```

AST · строки 392–396

```
393 Объявляет — circular_deque_iterator ret = *this;
394 Вызывает base::Decrement()
395 Возвращает ret
```

<a id="sym-1987915"></a>

## base::internal::circular_deque_iterator::circular_deque_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 399 · function

```
base::internal::circular_deque_iterator::circular_deque_iterator(const circular_deque<T> * parent,size_t index)
```

AST · строки 399–400

```
400 Инициализирует — : circular_deque_const_iterator<T>(parent, index)
400 Пустое тело функции.
```

<a id="sym-1987916"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 427 · prototype

```
base::circular_deque::circular_deque()
```

Явное объявление · строки 427–427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1987917"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 430 · function

```
base::circular_deque::circular_deque(size_type count)
```

Передаёт управление resize с аргументами count. Сам вызов записан как отдельная инструкция.

AST · строки 430–430

```
430 Вызывает resize(count)
```

<a id="sym-1987918"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 431 · function

```
base::circular_deque::circular_deque(size_type count,const T & value)
```

Передаёт управление resize с аргументами count, value. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает resize(count, value)
```

<a id="sym-1987919"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 435 · function

```
base::circular_deque::circular_deque(InputIterator first,InputIterator last)
```

Передаёт управление assign с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 435–437

```
436 Вызывает assign(first, last)
```

<a id="sym-1987920"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 440 · function

```
base::circular_deque::circular_deque(const circular_deque & other)
```

AST · строки 440–442

```
440 Инициализирует — : buffer_(other.size() + 1)
441 Вызывает assign(other.begin(), other.end())
```

<a id="sym-1987921"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 443 · function

```
base::circular_deque::circular_deque(circular_deque && other)
```

AST · строки 443–449

```
444 Инициализирует — : buffer_(std::move(other.buffer_)), begin_(other.begin_), end_(other.end_)
447 Записывает в other.begin_ значение 0
448 Записывает в other.end_ значение 0
```

<a id="sym-1987922"></a>

## base::circular_deque::circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 451 · function

```
base::circular_deque::circular_deque(std::initializer_list<value_type> init)
```

Передаёт управление assign с аргументами init. Сам вызов записан как отдельная инструкция.

AST · строки 451–451

```
451 Вызывает assign(init)
```

<a id="sym-1987923"></a>

## base::circular_deque::~circular_deque

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 453 · function

```
base::circular_deque::~circular_deque()
```

Передаёт управление DestructRange с аргументами begin_, end_. Сам вызов записан как отдельная инструкция.

AST · строки 453–453

```
453 Вызывает DestructRange(begin_, end_)
```

<a id="sym-1987924"></a>

## base::circular_deque::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 460 · function

```
circular_deque & base::circular_deque::operator =(const circular_deque & other)
```

Границы Ctags · строки 460–467

```
461 Если (&other == this)
462   Возвращает *this
464 Вызывает reserve(other.size())
465 Вызывает assign(other.begin(), other.end())
466 Возвращает *this
```

<a id="sym-1987925"></a>

## base::circular_deque::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 468 · function

```
circular_deque & base::circular_deque::operator =(circular_deque && other)
```

Границы Ctags · строки 468–484

```
469 Если (&other == this)
470   Возвращает *this
474 Вызывает ClearRetainCapacity()
475 Записывает в buffer_ значение std::move(other.buffer_)
476 Записывает в begin_ значение other.begin_
477 Записывает в end_ значение other.end_
479 Записывает в other.begin_ значение 0
480 Записывает в other.end_ значение 0
482 Вызывает IncrementGeneration()
483 Возвращает *this
```

<a id="sym-1987926"></a>

## base::circular_deque::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 485 · function

```
circular_deque & base::circular_deque::operator =(std::initializer_list<value_type> ilist)
```

Границы Ctags · строки 485–489

```
486 Вызывает reserve(ilist.size())
487 Вызывает assign(std::begin(ilist), std::end(ilist))
488 Возвращает *this
```

<a id="sym-1987927"></a>

## base::circular_deque::assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 491 · function

```
void base::circular_deque::assign(size_type count,const value_type & value)
```

AST · строки 491–497

```
492 Вызывает ClearRetainCapacity()
493 Вызывает reserve(count)
494 Цикл — for (size_t i = 0; i < count; i++)
495   Вызывает emplace_back(value)
496 Вызывает IncrementGeneration()
```

<a id="sym-1987928"></a>

## base::circular_deque::assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 503 · function

```
std::enable_if<::base::internal::is_iterator<InputIterator>::value,void>::type base::circular_deque::assign(InputIterator first,InputIterator last)
```

AST · строки 503–511

```
507 Вызывает ClearRetainCapacity()
508 Цикл — for (; first != last; ++first)
509   Вызывает emplace_back(*first)
510 Вызывает IncrementGeneration()
```

<a id="sym-1987929"></a>

## base::circular_deque::assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 513 · function

```
void base::circular_deque::assign(std::initializer_list<value_type> value)
```

AST · строки 513–516

```
514 Вызывает reserve(std::distance(value.begin(), value.end()))
515 Вызывает assign(value.begin(), value.end())
```

<a id="sym-1987930"></a>

## base::circular_deque::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 523 · function

```
const value_type & base::circular_deque::at(size_type i) const
```

Границы Ctags · строки 523–529

```
524 Вызывает DCHECK(i < size())
525 Объявляет — size_t right_size = buffer_.capacity() - begin_;
526 Если (begin_ <= end_ || i < right_size)
527   Возвращает buffer_[begin_ + i]
528 Возвращает buffer_[i - right_size]
```

<a id="sym-1987931"></a>

## base::circular_deque::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 530 · function

```
value_type & base::circular_deque::at(size_type i)
```

Границы Ctags · строки 530–532

```
531 Возвращает const_cast<value_type&>(std::as_const(*this).at(i))
```

<a id="sym-1987932"></a>

## base::circular_deque::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 534 · function

```
value_type & base::circular_deque::operator [](size_type i)
```

Границы Ctags · строки 534–536

```
535 Возвращает const_cast<value_type&>(std::as_const(*this)[i])
```

<a id="sym-1987933"></a>

## base::circular_deque::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 538 · function

```
const value_type & base::circular_deque::operator [](size_type i) const
```

Возвращает результат at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 538–538

```
538 Возвращает at(i)
```

<a id="sym-1987934"></a>

## base::circular_deque::front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 540 · function

```
value_type & base::circular_deque::front()
```

Границы Ctags · строки 540–543

```
541 Вызывает DCHECK(!empty())
542 Возвращает buffer_[begin_]
```

<a id="sym-1987935"></a>

## base::circular_deque::front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 544 · function

```
const value_type & base::circular_deque::front() const
```

Границы Ctags · строки 544–547

```
545 Вызывает DCHECK(!empty())
546 Возвращает buffer_[begin_]
```

<a id="sym-1987936"></a>

## base::circular_deque::back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 549 · function

```
value_type & base::circular_deque::back()
```

Границы Ctags · строки 549–552

```
550 Вызывает DCHECK(!empty())
551 Возвращает *(--end())
```

<a id="sym-1987937"></a>

## base::circular_deque::back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 553 · function

```
const value_type & base::circular_deque::back() const
```

Границы Ctags · строки 553–556

```
554 Вызывает DCHECK(!empty())
555 Возвращает *(--end())
```

<a id="sym-1987938"></a>

## base::circular_deque::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 561 · function

```
iterator base::circular_deque::begin()
```

Возвращает результат iterator с аргументами this, begin_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает iterator(this, begin_)
```

<a id="sym-1987939"></a>

## base::circular_deque::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 562 · function

```
const_iterator base::circular_deque::begin() const
```

Возвращает результат const_iterator с аргументами this, begin_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает const_iterator(this, begin_)
```

<a id="sym-1987940"></a>

## base::circular_deque::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 563 · function

```
const_iterator base::circular_deque::cbegin() const
```

Возвращает результат const_iterator с аргументами this, begin_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает const_iterator(this, begin_)
```

<a id="sym-1987941"></a>

## base::circular_deque::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 565 · function

```
iterator base::circular_deque::end()
```

Возвращает результат iterator с аргументами this, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает iterator(this, end_)
```

<a id="sym-1987942"></a>

## base::circular_deque::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 566 · function

```
const_iterator base::circular_deque::end() const
```

Возвращает результат const_iterator с аргументами this, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает const_iterator(this, end_)
```

<a id="sym-1987943"></a>

## base::circular_deque::cend

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 567 · function

```
const_iterator base::circular_deque::cend() const
```

Возвращает результат const_iterator с аргументами this, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает const_iterator(this, end_)
```

<a id="sym-1987944"></a>

## base::circular_deque::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 569 · function

```
reverse_iterator base::circular_deque::rbegin()
```

AST · строки 569–569

```
569 Возвращает reverse_iterator(end())
```

<a id="sym-1987945"></a>

## base::circular_deque::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 570 · function

```
const_reverse_iterator base::circular_deque::rbegin() const
```

AST · строки 570–572

```
571 Возвращает const_reverse_iterator(end())
```

<a id="sym-1987946"></a>

## base::circular_deque::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 573 · function

```
const_reverse_iterator base::circular_deque::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–573

```
573 Возвращает rbegin()
```

<a id="sym-1987947"></a>

## base::circular_deque::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 575 · function

```
reverse_iterator base::circular_deque::rend()
```

AST · строки 575–575

```
575 Возвращает reverse_iterator(begin())
```

<a id="sym-1987948"></a>

## base::circular_deque::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 576 · function

```
const_reverse_iterator base::circular_deque::rend() const
```

AST · строки 576–578

```
577 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1987949"></a>

## base::circular_deque::crend

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 579 · function

```
const_reverse_iterator base::circular_deque::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает rend()
```

<a id="sym-1987950"></a>

## base::circular_deque::reserve

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 592 · function

```
void base::circular_deque::reserve(size_type new_capacity)
```

AST · строки 592–595

```
593 Если (new_capacity > capacity())
594   Вызывает SetCapacityTo(new_capacity)
```

<a id="sym-1987951"></a>

## base::circular_deque::capacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 597 · function

```
size_type base::circular_deque::capacity() const
```

AST · строки 597–600

```
599 Возвращает buffer_.capacity() == 0 ? 0 : buffer_.capacity() - 1
```

<a id="sym-1987952"></a>

## base::circular_deque::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 602 · function

```
void base::circular_deque::shrink_to_fit()
```

AST · строки 602–611

```
603 Если (empty())
606   Если (buffer_.capacity())
607     Записывает в buffer_ значение VectorBuffer()
608 Иначе
609   Вызывает SetCapacityTo(size())
```

<a id="sym-1987953"></a>

## base::circular_deque::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 617 · function

```
void base::circular_deque::clear()
```

AST · строки 617–622

```
620 Вызывает ClearRetainCapacity()
621 Записывает в buffer_ значение VectorBuffer()
```

<a id="sym-1987954"></a>

## base::circular_deque::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 624 · function

```
bool base::circular_deque::empty() const
```

Результат определяет оператор == для левого операнда begin_ и правого операнда end_.

AST · строки 624–624

```
624 Возвращает begin_ == end_
```

<a id="sym-1987955"></a>

## base::circular_deque::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 626 · function

```
size_type base::circular_deque::size() const
```

AST · строки 626–630

```
627 Если (begin_ <= end_)
628   Возвращает end_ - begin_
629 Возвращает buffer_.capacity() - begin_ + end_
```

<a id="sym-1987956"></a>

## base::circular_deque::resize

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 643 · function

```
void base::circular_deque::resize(size_type count)
```

AST · строки 643–661

```
645 Если (count > size())
650   Вызывает ExpandCapacityIfNecessary(count - size())
651   Цикл с условием — while (size() < count)
652     Вызывает emplace_back()
653 Иначе
653   Если (count < size())
654     Объявляет — size_t new_end = (begin_ + count) % buffer_.capacity();
655     Вызывает DestructRange(new_end, end_)
656     Записывает в end_ значение new_end
658     Вызывает ShrinkCapacityIfNecessary()
660 Вызывает IncrementGeneration()
```

<a id="sym-1987957"></a>

## base::circular_deque::resize

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 662 · function

```
void base::circular_deque::resize(size_type count,const value_type & value)
```

AST · строки 662–676

```
664 Если (count > size())
665   Вызывает ExpandCapacityIfNecessary(count - size())
666   Цикл с условием — while (size() < count)
667     Вызывает emplace_back(value)
668 Иначе
668   Если (count < size())
669     Объявляет — size_t new_end = (begin_ + count) % buffer_.capacity();
670     Вызывает DestructRange(new_end, end_)
671     Записывает в end_ значение new_end
673     Вызывает ShrinkCapacityIfNecessary()
675 Вызывает IncrementGeneration()
```

<a id="sym-1987958"></a>

## base::circular_deque::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 692 · function

```
void base::circular_deque::insert(const_iterator pos,size_type count,const T & value)
```

AST · строки 692–712

```
693 Вызывает ValidateIterator(pos)
696 Если (pos == begin())
697   Вызывает ExpandCapacityIfNecessary(count)
698   Цикл — for (size_t i = 0; i < count; i++)
699     Вызывает push_front(value)
700   Завершает вызов без значения
703 Объявляет — iterator insert_cur(this, pos.index_);
704 Объявляет — iterator insert_end;
705 Вызывает MakeRoomFor(count, &insert_cur, &insert_end)
706 Цикл с условием — while (insert_cur < insert_end)
707   Операция — new (&buffer_[insert_cur.index_]) T(value)
708   Операция — ++insert_cur
711 Вызывает IncrementGeneration()
```

<a id="sym-1987959"></a>

## base::circular_deque::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 719 · function

```
std::enable_if<::base::internal::is_iterator<InputIterator>::value,void>::type base::circular_deque::insert(const_iterator pos,InputIterator first,InputIterator last)
```

AST · строки 719–753

```
720 Вызывает ValidateIterator(pos)
722 Объявляет — const difference_type inserted_items_signed = std::distance(first, last);
723 Если (inserted_items_signed == 0)
724   Завершает вызов без значения
725 Вызывает CHECK(inserted_items_signed > 0)
726 Объявляет — const size_type inserted_items = static_cast<size_type>(inserted_items_signed);
730 Объявляет — iterator insert_cur;
731 Объявляет — iterator insert_end;
732 Если (pos == begin())
735   Вызывает ExpandCapacityIfNecessary(inserted_items)
736   Записывает в insert_end значение begin()
737   Записывает в begin_ значение (begin_ + buffer_.capacity() - inserted_items) % buffer_.capacity()
739   Записывает в insert_cur значение begin()
740 Иначе
741   Записывает в insert_cur значение iterator(this, pos.index_)
742   Вызывает MakeRoomFor(inserted_items, &insert_cur, &insert_end)
746 Цикл с условием — while (insert_cur < insert_end)
747   Операция — new (&buffer_[insert_cur.index_]) T(*first)
748   Операция — ++insert_cur
749   Операция — ++first
752 Вызывает IncrementGeneration()
```

<a id="sym-1987960"></a>

## base::circular_deque::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 757 · function

```
iterator base::circular_deque::insert(const_iterator pos,const T & value)
```

Возвращает результат emplace с аргументами pos, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–759

```
758 Возвращает emplace(pos, value)
```

<a id="sym-1987961"></a>

## base::circular_deque::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 760 · function

```
iterator base::circular_deque::insert(const_iterator pos,T && value)
```

AST · строки 760–762

```
761 Возвращает emplace(pos, std::move(value))
```

<a id="sym-1987962"></a>

## base::circular_deque::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 764 · function

```
iterator base::circular_deque::emplace(const_iterator pos,Args &&...args)
```

AST · строки 764–782

```
765 Вызывает ValidateIterator(pos)
768 Если (pos == cbegin())
769   Вызывает emplace_front(std::forward<Args>(args)...)
770   Возвращает begin()
774 Вызывает IncrementGeneration()
776 Объявляет — iterator insert_begin(this, pos.index_);
777 Объявляет — iterator insert_end;
778 Вызывает MakeRoomFor(1, &insert_begin, &insert_end)
779 Операция — new (&buffer_[insert_begin.index_]) T(std::forward<Args>(args)...)
781 Возвращает insert_begin
```

<a id="sym-1987963"></a>

## base::circular_deque::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 790 · function

```
iterator base::circular_deque::erase(const_iterator pos)
```

Возвращает результат erase с аргументами pos, pos + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–790

```
790 Возвращает erase(pos, pos + 1)
```

<a id="sym-1987964"></a>

## base::circular_deque::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 791 · function

```
iterator base::circular_deque::erase(const_iterator first,const_iterator last)
```

AST · строки 791–836

```
792 Вызывает ValidateIterator(first)
793 Вызывает ValidateIterator(last)
795 Вызывает IncrementGeneration()
798 Если (first.index_ == last.index_)
801   Возвращает iterator(this, first.index_)
802 Иначе
802   Если (first.index_ < last.index_)
804     Вызывает buffer_.DestructRange(&buffer_[first.index_], &buffer_[last.index_])
805   Иначе
807     Вызывает buffer_.DestructRange(&buffer_[first.index_], &buffer_[buffer_.capacity()])
809     Вызывает buffer_.DestructRange(&buffer_[0], &buffer_[last.index_])
812 Если (first.index_ == begin_)
815   Записывает в begin_ значение last.index_
816   Возвращает iterator(this, last.index_)
821 Объявляет — iterator move_src(this, last.index_);
822 Объявляет — iterator move_src_end = end();
823 Объявляет — iterator move_dest(this, first.index_);
824 Цикл — for (; move_src < move_src_end; move_src++, move_dest++)
825   Вызывает buffer_.MoveRange(&buffer_[move_src.index_], &buffer_[move_src.index_ + 1], &buffer_[move_dest.index_])
830 Записывает в end_ значение move_dest.index_
835 Возвращает iterator(this, first.index_)
```

<a id="sym-1987965"></a>

## base::circular_deque::push_front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 841 · function

```
void base::circular_deque::push_front(const T & value)
```

Передаёт управление emplace_front с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 841–841

```
841 Вызывает emplace_front(value)
```

<a id="sym-1987966"></a>

## base::circular_deque::push_front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 842 · function

```
void base::circular_deque::push_front(T && value)
```

AST · строки 842–842

```
842 Вызывает emplace_front(std::move(value))
```

<a id="sym-1987967"></a>

## base::circular_deque::push_back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 844 · function

```
void base::circular_deque::push_back(const T & value)
```

Передаёт управление emplace_back с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 844–844

```
844 Вызывает emplace_back(value)
```

<a id="sym-1987968"></a>

## base::circular_deque::push_back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 845 · function

```
void base::circular_deque::push_back(T && value)
```

AST · строки 845–845

```
845 Вызывает emplace_back(std::move(value))
```

<a id="sym-1987969"></a>

## base::circular_deque::emplace_front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 848 · function

```
reference base::circular_deque::emplace_front(Args &&...args)
```

AST · строки 848–857

```
849 Вызывает ExpandCapacityIfNecessary(1)
850 Если (begin_ == 0)
851   Записывает в begin_ значение buffer_.capacity() - 1
852 Иначе
853   Операция — begin_--
854 Вызывает IncrementGeneration()
855 Операция — new (&buffer_[begin_]) T(std::forward<Args>(args)...)
856 Возвращает front()
```

<a id="sym-1987970"></a>

## base::circular_deque::emplace_back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 860 · function

```
reference base::circular_deque::emplace_back(Args &&...args)
```

AST · строки 860–869

```
861 Вызывает ExpandCapacityIfNecessary(1)
862 Операция — new (&buffer_[end_]) T(std::forward<Args>(args)...)
863 Если (end_ == buffer_.capacity() - 1)
864   Записывает в end_ значение 0
865 Иначе
866   Операция — end_++
867 Вызывает IncrementGeneration()
868 Возвращает back()
```

<a id="sym-1987971"></a>

## base::circular_deque::pop_front

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 871 · function

```
void base::circular_deque::pop_front()
```

AST · строки 871–885

```
872 Вызывает DCHECK(size())
873 Вызывает buffer_.DestructRange(&buffer_[begin_], &buffer_[begin_ + 1])
874 Операция — begin_++
875 Если (begin_ == buffer_.capacity())
876   Записывает в begin_ значение 0
878 Вызывает ShrinkCapacityIfNecessary()
884 Вызывает IncrementGeneration()
```

<a id="sym-1987972"></a>

## base::circular_deque::pop_back

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 886 · function

```
void base::circular_deque::pop_back()
```

AST · строки 886–898

```
887 Вызывает DCHECK(size())
888 Если (end_ == 0)
889   Записывает в end_ значение buffer_.capacity() - 1
890 Иначе
891   Операция — end_--
892 Вызывает buffer_.DestructRange(&buffer_[end_], &buffer_[end_ + 1])
894 Вызывает ShrinkCapacityIfNecessary()
897 Вызывает IncrementGeneration()
```

<a id="sym-1987973"></a>

## base::circular_deque::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 903 · function

```
void base::circular_deque::swap(circular_deque & other)
```

AST · строки 903–908

```
904 Вызывает std::swap(buffer_, other.buffer_)
905 Вызывает std::swap(begin_, other.begin_)
906 Вызывает std::swap(end_, other.end_)
907 Вызывает IncrementGeneration()
```

<a id="sym-1987974"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 910 · function

```
void base::swap(circular_deque & lhs,circular_deque & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 910–910

```
910 Вызывает lhs.swap(rhs)
```

<a id="sym-1987975"></a>

## base::circular_deque::MoveBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 919 · function

```
void base::circular_deque::MoveBuffer(VectorBuffer & from_buf,size_t from_begin,size_t from_end,VectorBuffer * to_buf,size_t * to_begin,size_t * to_end)
```

AST · строки 919–946

```
925 Объявляет — size_t from_capacity = from_buf.capacity();
927 Записывает в *to_begin значение 0
928 Если (from_begin < from_end)
930   Вызывает from_buf.MoveRange(&from_buf[from_begin], &from_buf[from_end], to_buf->begin())
932   Записывает в *to_end значение from_end - from_begin
933 Иначе
933   Если (from_begin > from_end)
935     Вызывает from_buf.MoveRange(&from_buf[from_begin], &from_buf[from_capacity], to_buf->begin())
937     Объявляет — size_t right_size = from_capacity - from_begin;
939     Вызывает from_buf.MoveRange(&from_buf[0], &from_buf[from_end], &(*to_buf)[right_size])
941     Записывает в *to_end значение right_size + from_end
942   Иначе
944     Записывает в *to_end значение 0
```

<a id="sym-1987976"></a>

## base::circular_deque::SetCapacityTo

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 950 · function

```
void base::circular_deque::SetCapacityTo(size_t new_capacity)
```

AST · строки 950–956

```
953 Объявляет — VectorBuffer new_buffer(new_capacity + 1);
954 Вызывает MoveBuffer(buffer_, begin_, end_, &new_buffer, &begin_, &end_)
955 Записывает в buffer_ значение std::move(new_buffer)
```

<a id="sym-1987977"></a>

## base::circular_deque::ExpandCapacityIfNecessary

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 957 · function

```
void base::circular_deque::ExpandCapacityIfNecessary(size_t additional_elts)
```

AST · строки 957–971

```
958 Объявляет — size_t min_new_capacity = size() + additional_elts;
959 Если (capacity() >= min_new_capacity)
960   Завершает вызов без значения
962 Записывает в min_new_capacity значение std::max(min_new_capacity, internal::kCircularBufferInitialCapacity)
968 Объявляет — size_t new_capacity = std::max(min_new_capacity, capacity() + capacity() / 4);
970 Вызывает SetCapacityTo(new_capacity)
```

<a id="sym-1987978"></a>

## base::circular_deque::ShrinkCapacityIfNecessary

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 973 · function

```
void base::circular_deque::ShrinkCapacityIfNecessary()
```

AST · строки 973–992

```
975 Если (capacity() <= internal::kCircularBufferInitialCapacity)
976   Завершает вызов без значения
979 Объявляет — size_t sz = size();
980 Объявляет — size_t empty_spaces = capacity() - sz;
981 Если (empty_spaces < sz)
982   Завершает вызов без значения
986 Объявляет — size_t new_capacity = std::max(internal::kCircularBufferInitialCapacity, sz + sz / 4);
988 Если (new_capacity < capacity())
990   Вызывает SetCapacityTo(new_capacity)
```

<a id="sym-1987979"></a>

## base::circular_deque::ClearRetainCapacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 995 · function

```
void base::circular_deque::ClearRetainCapacity()
```

AST · строки 995–1002

```
998 Вызывает DestructRange(begin_, end_)
999 Записывает в begin_ значение 0
1000 Записывает в end_ значение 0
1001 Вызывает IncrementGeneration()
```

<a id="sym-1987980"></a>

## base::circular_deque::DestructRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1007 · function

```
void base::circular_deque::DestructRange(size_t begin,size_t end)
```

AST · строки 1007–1016

```
1008 Если (end == begin)
1009   Завершает вызов без значения
1010 Иначе
1010   Если (end > begin)
1011     Вызывает buffer_.DestructRange(&buffer_[begin], &buffer_[end])
1012   Иначе
1013     Вызывает buffer_.DestructRange(&buffer_[begin], &buffer_[buffer_.capacity()])
1014     Вызывает buffer_.DestructRange(&buffer_[0], &buffer_[end])
```

<a id="sym-1987981"></a>

## base::circular_deque::MakeRoomFor

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1022 · function

```
void base::circular_deque::MakeRoomFor(size_t count,iterator * insert_begin,iterator * insert_end)
```

AST · строки 1022–1051

```
1023 Если (count == 0)
1024   Записывает в *insert_end значение *insert_begin
1025   Завершает вызов без значения
1029 Объявляет — size_t begin_offset = insert_begin->OffsetFromBegin();
1030 Вызывает ExpandCapacityIfNecessary(count)
1032 Записывает в insert_begin->index_ значение (begin_ + begin_offset) % buffer_.capacity()
1033 Записывает в *insert_end значение iterator(this, (insert_begin->index_ + count) % buffer_.capacity())
1037 Объявляет — iterator src = end();
1038 Записывает в end_ значение (end_ + count) % buffer_.capacity()
1039 Объявляет — iterator dest = end();
1043 Цикл с условием — while (true)
1044   Если (src == *insert_begin)
1045     Выходит из ближайшего цикла или switch — break;
1046   Операция — --src
1047   Операция — --dest
1048   Вызывает buffer_.MoveRange(&buffer_[src.index_], &buffer_[src.index_ + 1], &buffer_[dest.index_])
```

<a id="sym-1987982"></a>

## base::circular_deque::CheckValidIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1057 · function

```
void base::circular_deque::CheckValidIndex(size_t i) const
```

AST · строки 1057–1062

```
1058 Если (begin_ <= end_)
1059   Вызывает DCHECK(i >= begin_ && i < end_)
1060 Иначе
1061   Вызывает DCHECK((i >= begin_ && i < buffer_.capacity()) || i < end_)
```

<a id="sym-1987983"></a>

## base::circular_deque::CheckValidIndexOrEnd

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1065 · function

```
void base::circular_deque::CheckValidIndexOrEnd(size_t i) const
```

AST · строки 1065–1068

```
1066 Если (i != end_)
1067   Вызывает CheckValidIndex(i)
```

<a id="sym-1987984"></a>

## base::circular_deque::ValidateIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1070 · function

```
void base::circular_deque::ValidateIterator(const const_iterator & i) const
```

AST · строки 1070–1073

```
1071 Вызывает DCHECK(i.parent_deque_ == this)
1072 Вызывает i.CheckUnstableUsage()
```

<a id="sym-1987985"></a>

## base::circular_deque::IncrementGeneration

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1076 · function

```
void base::circular_deque::IncrementGeneration()
```

AST · строки 1076–1076

```
1076 Операция — generation_++
```

<a id="sym-1987986"></a>

## base::circular_deque::CheckValidIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1079 · function

```
void base::circular_deque::CheckValidIndex(size_t) const
```

AST · строки 1079–1079

```
1079 Пустое тело функции.
```

<a id="sym-1987987"></a>

## base::circular_deque::CheckValidIndexOrEnd

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1080 · function

```
void base::circular_deque::CheckValidIndexOrEnd(size_t) const
```

AST · строки 1080–1080

```
1080 Пустое тело функции.
```

<a id="sym-1987988"></a>

## base::circular_deque::ValidateIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1081 · function

```
void base::circular_deque::ValidateIterator(const const_iterator & i) const
```

AST · строки 1081–1081

```
1081 Пустое тело функции.
```

<a id="sym-1987989"></a>

## base::circular_deque::IncrementGeneration

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1082 · function

```
void base::circular_deque::IncrementGeneration()
```

AST · строки 1082–1082

```
1082 Пустое тело функции.
```

<a id="sym-1987990"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1108 · function

```
size_t base::Erase(circular_deque<T> & container,const Value & value)
```

AST · строки 1108–1113

```
1109 Объявляет — auto it = ranges::remove(container, value);
1110 Объявляет — size_t removed = std::distance(it, container.end());
1111 Вызывает container.erase(it, container.end())
1112 Возвращает removed
```

<a id="sym-1987991"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/circular_deque.h, строка 1116 · function

```
size_t base::EraseIf(circular_deque<T> & container,Predicate pred)
```

AST · строки 1116–1121

```
1117 Объявляет — auto it = ranges::remove_if(container, pred);
1118 Объявляет — size_t removed = std::distance(it, container.end());
1119 Вызывает container.erase(it, container.end())
1120 Возвращает removed
```

<a id="sym-1987992"></a>

## base::internal::ContainsImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 30 · function

```
decltype(container.contains (value)) base::internal::ContainsImpl(const Container & container,const Value & value,priority_tag<2>)
```

Возвращает результат container.contains с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–35

```
34 Возвращает container.contains(value)
```

<a id="sym-1987993"></a>

## base::internal::ContainsImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 41 · function

```
decltype(container.find (value)!=container.end ()) base::internal::ContainsImpl(const Container & container,const Value & value,priority_tag<1>)
```

AST · строки 41–46

```
45 Возвращает container.find(value) != container.end()
```

<a id="sym-1987994"></a>

## base::internal::ContainsImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 52 · function

```
decltype(container.find (value)!=Container::npos) base::internal::ContainsImpl(const Container & container,const Value & value,priority_tag<1>)
```

AST · строки 52–57

```
56 Возвращает container.find(value) != Container::npos
```

<a id="sym-1987995"></a>

## base::internal::ContainsImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 63 · function

```
bool base::internal::ContainsImpl(const Container & container,const Value & value,priority_tag<0>)
```

AST · строки 63–72

```
66 Операция — static_assert( !HasKeyType<Container>::value, "Error: About to perform linear search on an associative container. " "Either use a more generic comparator (e.g. std::less<>) or, if a linear " "search is desired, provide an explicit projection parameter.");
71 Возвращает ranges::find(container, value) != ranges::end(container)
```

<a id="sym-1987996"></a>

## base::Contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 80 · function

```
bool base::Contains(const Container & container,const Value & value)
```

AST · строки 80–82

```
81 Возвращает internal::ContainsImpl(container, value, internal::priority_tag<2>())
```

<a id="sym-1987997"></a>

## base::Contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/contains.h, строка 88 · function

```
bool base::Contains(const Container & container,const Value & value,Proj proj)
```

AST · строки 88–93

```
91 Возвращает ranges::find(container, value, std::move(proj)) != ranges::end(container)
```

<a id="sym-1987998"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_deque.h, строка 24 · function

```
size_t base::Erase(std::deque<T,Allocator> & container,const Value & value)
```

AST · строки 24–29

```
25 Объявляет — auto it = std::remove(container.begin(), container.end(), value);
26 Объявляет — size_t removed = std::distance(it, container.end());
27 Вызывает container.erase(it, container.end())
28 Возвращает removed
```

<a id="sym-1987999"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_deque.h, строка 32 · function

```
size_t base::EraseIf(std::deque<T,Allocator> & container,Predicate pred)
```

AST · строки 32–37

```
33 Объявляет — auto it = std::remove_if(container.begin(), container.end(), pred);
34 Объявляет — size_t removed = std::distance(it, container.end());
35 Вызывает container.erase(it, container.end())
36 Возвращает removed
```

<a id="sym-1988000"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_forward_list.h, строка 23 · function

```
size_t base::EraseIf(std::forward_list<T,Allocator> & container,Predicate pred)
```

AST · строки 23–30

```
27 Объявляет — size_t old_size = std::distance(container.begin(), container.end());
28 Вызывает container.remove_if(pred)
29 Возвращает old_size - std::distance(container.begin(), container.end())
```

