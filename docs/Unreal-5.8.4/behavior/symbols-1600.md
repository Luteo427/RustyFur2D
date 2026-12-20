# Записи 1599001–1600000

[По модулям](README.md) · [Предыдущий том](symbols-1599.md) · [Следующий том](symbols-1601.md)

<a id="sym-1599001"></a>

## VulkanRHI::FDeviceMemoryManager::FDeviceMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 287 · prototype

```
VulkanRHI::FDeviceMemoryManager::FDeviceMemoryManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598785)

<a id="sym-1599002"></a>

## VulkanRHI::FDeviceMemoryManager::~FDeviceMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 288 · prototype

```
VulkanRHI::FDeviceMemoryManager::~FDeviceMemoryManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598786)

<a id="sym-1599003"></a>

## VulkanRHI::FDeviceMemoryManager::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 290 · prototype

```
void VulkanRHI::FDeviceMemoryManager::Init(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598788)

<a id="sym-1599004"></a>

## VulkanRHI::FDeviceMemoryManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 292 · prototype

```
void VulkanRHI::FDeviceMemoryManager::Deinit()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598794)

<a id="sym-1599005"></a>

## VulkanRHI::FDeviceMemoryManager::GetEvictedMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 294 · prototype

```
uint32 VulkanRHI::FDeviceMemoryManager::GetEvictedMemoryProperties()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598793)

<a id="sym-1599006"></a>

## VulkanRHI::FDeviceMemoryManager::HasUnifiedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 296 · function

```
bool VulkanRHI::FDeviceMemoryManager::HasUnifiedMemory() const
```

AST · строки 296–299

```
298 Возвращает bHasUnifiedMemory
```

<a id="sym-1599007"></a>

## VulkanRHI::FDeviceMemoryManager::SupportsMemoryless

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 301 · function

```
bool VulkanRHI::FDeviceMemoryManager::SupportsMemoryless() const
```

AST · строки 301–304

```
303 Возвращает bSupportsMemoryless
```

<a id="sym-1599008"></a>

## VulkanRHI::FDeviceMemoryManager::GetNumMemoryTypes

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 306 · function

```
uint32 VulkanRHI::FDeviceMemoryManager::GetNumMemoryTypes() const
```

AST · строки 306–309

```
308 Возвращает MemoryProperties.memoryTypeCount
```

<a id="sym-1599009"></a>

## VulkanRHI::FDeviceMemoryManager::SupportsMemoryType

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 311 · prototype

```
bool VulkanRHI::FDeviceMemoryManager::SupportsMemoryType(VkMemoryPropertyFlags Properties) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598795)

<a id="sym-1599010"></a>

## VulkanRHI::FDeviceMemoryManager::GetPrimaryHeapStatus

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 312 · prototype

```
void VulkanRHI::FDeviceMemoryManager::GetPrimaryHeapStatus(uint64 & OutAllocated,uint64 & OutLimit)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598796)

<a id="sym-1599011"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 314 · prototype

```
VkResult VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromProperties(uint32 TypeBits,VkMemoryPropertyFlags Properties,uint32 * OutTypeIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598962)

<a id="sym-1599012"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromPropertiesExcluding

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 315 · prototype

```
VkResult VulkanRHI::FDeviceMemoryManager::GetMemoryTypeFromPropertiesExcluding(uint32 TypeBits,VkMemoryPropertyFlags Properties,uint32 ExcludeTypeIndex,uint32 * OutTypeIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598963)

<a id="sym-1599013"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 316 · prototype

```
const VkPhysicalDeviceMemoryProperties & VulkanRHI::FDeviceMemoryManager::GetMemoryProperties() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598964)

<a id="sym-1599014"></a>

## VulkanRHI::FDeviceMemoryManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 320 · prototype

```
FDeviceMemoryAllocation * VulkanRHI::FDeviceMemoryManager::Alloc(bool bCanFail,VkDeviceSize AllocationSize,uint32 MemoryTypeIndex,void * DedicatedAllocateInfo,float Priority,bool bExternal,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598798)

Комментарий исходника

```
bCanFail means an allocation failing is not a fatal error, just returns nullptr
```

<a id="sym-1599015"></a>

## VulkanRHI::FDeviceMemoryManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 321 · prototype

```
FDeviceMemoryAllocation * VulkanRHI::FDeviceMemoryManager::Alloc(bool bCanFail,VkDeviceSize AllocationSize,uint32 MemoryTypeBits,VkMemoryPropertyFlags MemoryPropertyFlags,void * DedicatedAllocateInfo,float Priority,bool bExternal,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598797)

<a id="sym-1599016"></a>

## VulkanRHI::FDeviceMemoryManager::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 324 · prototype

```
void VulkanRHI::FDeviceMemoryManager::Free(FDeviceMemoryAllocation * & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598799)

Комментарий исходника

```
Sets the Allocation to nullptr
```

<a id="sym-1599017"></a>

## VulkanRHI::FDeviceMemoryManager::GetTotalMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 326 · prototype

```
uint64 VulkanRHI::FDeviceMemoryManager::GetTotalMemory(bool bGPU) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598806)

<a id="sym-1599018"></a>

## VulkanRHI::FDeviceMemoryManager::GetBaseHeapSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 327 · prototype

```
VkDeviceSize VulkanRHI::FDeviceMemoryManager::GetBaseHeapSize(uint32 HeapIndex) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598818)

<a id="sym-1599019"></a>

## VulkanRHI::FDeviceMemoryManager::GetHeapIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 328 · prototype

```
uint32 VulkanRHI::FDeviceMemoryManager::GetHeapIndex(uint32 MemoryTypeIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598820)

<a id="sym-1599020"></a>

## VulkanRHI::FDeviceMemoryManager::UpdateMemoryProperties

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 330 · prototype

```
void VulkanRHI::FDeviceMemoryManager::UpdateMemoryProperties()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598787)

<a id="sym-1599021"></a>

## VulkanRHI::FDeviceMemoryManager::GetRHIMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 331 · function

```
FRHIMemoryStats VulkanRHI::FDeviceMemoryManager::GetRHIMemoryStats() const
```

AST · строки 331–331

```
331 Возвращает MemoryStats
```

<a id="sym-1599022"></a>

## VulkanRHI::FDeviceMemoryManager::FreeInternal

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 334 · prototype

```
void VulkanRHI::FDeviceMemoryManager::FreeInternal(FDeviceMemoryAllocation * Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598800)

<a id="sym-1599023"></a>

## VulkanRHI::FDeviceMemoryManager::TrimMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 335 · prototype

```
void VulkanRHI::FDeviceMemoryManager::TrimMemory(bool bFullTrim)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598801)

<a id="sym-1599024"></a>

## VulkanRHI::FDeviceMemoryManager::GetMemoryDump

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 337 · prototype

```
void VulkanRHI::FDeviceMemoryManager::GetMemoryDump(TArray<FResourceHeapStats> & OutDeviceHeapsStats)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598802)

<a id="sym-1599025"></a>

## VulkanRHI::FDeviceMemoryManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 338 · prototype

```
void VulkanRHI::FDeviceMemoryManager::DumpMemory()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598803)

<a id="sym-1599026"></a>

## VulkanRHI::FDeviceMemoryManager::PrintMemInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 339 · prototype

```
void VulkanRHI::FDeviceMemoryManager::PrintMemInfo() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598790)

<a id="sym-1599027"></a>

## VulkanRHI::FDeviceMemoryManager::FHeapInfo::FHeapInfo

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 357 · function

```
VulkanRHI::FDeviceMemoryManager::FHeapInfo::FHeapInfo()
```

AST · строки 357–361

```
357 Инициализирует — : UsedSize(0), PeakSize(0)
360 Пустое тело функции.
```

<a id="sym-1599028"></a>

## VulkanRHI::FRange::operator <

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 376 · function

```
bool VulkanRHI::FRange::operator <(const FRange & In) const
```

Результат определяет оператор < для левого операнда Offset и правого операнда In.Offset.

AST · строки 376–379

```
378 Возвращает Offset < In.Offset
```

<a id="sym-1599029"></a>

## VulkanRHI::FRange::JoinConsecutiveRanges

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 381 · prototype

```
void VulkanRHI::FRange::JoinConsecutiveRanges(TArray<FRange> & Ranges)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598812)

<a id="sym-1599030"></a>

## VulkanRHI::FRange::InsertAndTryToMerge

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 384 · prototype

```
int32 VulkanRHI::FRange::InsertAndTryToMerge(TArray<FRange> & Ranges,const FRange & Item,int32 ProposedIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598813)

Комментарий исходника

```
Tries to insert the item so it has index ProposedIndex, but may end up merging it with neighbors
```

<a id="sym-1599031"></a>

## VulkanRHI::FRange::AppendAndTryToMerge

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 387 · prototype

```
int32 VulkanRHI::FRange::AppendAndTryToMerge(TArray<FRange> & Ranges,const FRange & Item)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598814)

Комментарий исходника

```
Tries to append the item to the end but may end up merging it with the neighbor
```

<a id="sym-1599032"></a>

## VulkanRHI::FRange::AllocateFromEntry

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 390 · prototype

```
void VulkanRHI::FRange::AllocateFromEntry(TArray<FRange> & Ranges,int32 Index,uint32 SizeToAllocate)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598815)

Комментарий исходника

```
Attempts to allocate from an entry - can remove it if it was used up
```

<a id="sym-1599033"></a>

## VulkanRHI::FRange::SanityCheck

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 393 · prototype

```
void VulkanRHI::FRange::SanityCheck(TArray<FRange> & Ranges)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598816)

Комментарий исходника

```
Sanity checks an array of ranges
```

<a id="sym-1599034"></a>

## VulkanRHI::FRange::Add

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 396 · prototype

```
int32 VulkanRHI::FRange::Add(TArray<FRange> & Ranges,const FRange & Item)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598817)

Комментарий исходника

```
Adds to the array while maintaing the sort.
```

<a id="sym-1599035"></a>

## VulkanRHI::FVulkanAllocation::FVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 418 · prototype

```
VulkanRHI::FVulkanAllocation::FVulkanAllocation()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598882)

<a id="sym-1599036"></a>

## VulkanRHI::FVulkanAllocation::~FVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 419 · prototype

```
VulkanRHI::FVulkanAllocation::~FVulkanAllocation()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598883)

<a id="sym-1599037"></a>

## VulkanRHI::FVulkanAllocation::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 420 · prototype

```
void VulkanRHI::FVulkanAllocation::Init(EVulkanAllocationType Type,EVulkanAllocationMetaType MetaType,uint64 Handle,uint32 InSize,uint32 AlignedOffset,uint32 AllocatorIndex,uint32 AllocationIndex,uint32 BufferId)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598885)

<a id="sym-1599038"></a>

## VulkanRHI::FVulkanAllocation::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 421 · prototype

```
void VulkanRHI::FVulkanAllocation::Free(FVulkanDevice & Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598886)

<a id="sym-1599039"></a>

## VulkanRHI::FVulkanAllocation::Swap

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 422 · prototype

```
void VulkanRHI::FVulkanAllocation::Swap(FVulkanAllocation & Other)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598887)

<a id="sym-1599040"></a>

## VulkanRHI::FVulkanAllocation::Reference

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 423 · prototype

```
void VulkanRHI::FVulkanAllocation::Reference(const FVulkanAllocation & Other)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598888)

<a id="sym-1599041"></a>

## VulkanRHI::FVulkanAllocation::HasAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 424 · prototype

```
bool VulkanRHI::FVulkanAllocation::HasAllocation() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598889)

<a id="sym-1599042"></a>

## VulkanRHI::FVulkanAllocation::Disown

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 426 · prototype

```
void VulkanRHI::FVulkanAllocation::Disown()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598890)

<a id="sym-1599043"></a>

## VulkanRHI::FVulkanAllocation::Own

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 427 · prototype

```
void VulkanRHI::FVulkanAllocation::Own()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598891)

<a id="sym-1599044"></a>

## VulkanRHI::FVulkanAllocation::IsValid

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 428 · prototype

```
bool VulkanRHI::FVulkanAllocation::IsValid() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598892)

<a id="sym-1599045"></a>

## VulkanRHI::FVulkanAllocation::GetType

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 443 · function

```
EVulkanAllocationType VulkanRHI::FVulkanAllocation::GetType() const
```

AST · строки 443–446

```
445 Возвращает (EVulkanAllocationType)Type
```

<a id="sym-1599046"></a>

## VulkanRHI::FVulkanAllocation::SetType

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 447 · function

```
void VulkanRHI::FVulkanAllocation::SetType(EVulkanAllocationType InType)
```

AST · строки 447–450

```
449 Записывает в Type значение (uint8)InType
```

<a id="sym-1599047"></a>

## VulkanRHI::FVulkanAllocation::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 453 · prototype

```
void * VulkanRHI::FVulkanAllocation::GetMappedPointer(FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598893)

Комментарий исходника

```
helper functions
```

<a id="sym-1599048"></a>

## VulkanRHI::FVulkanAllocation::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 454 · prototype

```
void VulkanRHI::FVulkanAllocation::FlushMappedMemory(FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598894)

<a id="sym-1599049"></a>

## VulkanRHI::FVulkanAllocation::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 455 · prototype

```
void VulkanRHI::FVulkanAllocation::InvalidateMappedMemory(FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598895)

<a id="sym-1599050"></a>

## VulkanRHI::FVulkanAllocation::GetBufferHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 456 · prototype

```
VkBuffer VulkanRHI::FVulkanAllocation::GetBufferHandle() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598896)

<a id="sym-1599051"></a>

## VulkanRHI::FVulkanAllocation::GetBufferAlignment

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 457 · prototype

```
uint32 VulkanRHI::FVulkanAllocation::GetBufferAlignment(FVulkanDevice * Device) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598897)

<a id="sym-1599052"></a>

## VulkanRHI::FVulkanAllocation::GetDeviceMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 458 · prototype

```
VkDeviceMemory VulkanRHI::FVulkanAllocation::GetDeviceMemoryHandle(FVulkanDevice * Device) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598898)

<a id="sym-1599053"></a>

## VulkanRHI::FVulkanAllocation::GetSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 459 · prototype

```
FVulkanSubresourceAllocator * VulkanRHI::FVulkanAllocation::GetSubresourceAllocator(FVulkanDevice * Device) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598901)

<a id="sym-1599054"></a>

## VulkanRHI::FVulkanAllocation::GetMemoryPropertyFlags

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 460 · prototype

```
VkMemoryPropertyFlags VulkanRHI::FVulkanAllocation::GetMemoryPropertyFlags(FVulkanDevice * Device) const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598902)

<a id="sym-1599055"></a>

## VulkanRHI::FVulkanAllocation::BindBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 461 · prototype

```
void VulkanRHI::FVulkanAllocation::BindBuffer(FVulkanDevice * Device,VkBuffer Buffer)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598899)

<a id="sym-1599056"></a>

## VulkanRHI::FVulkanAllocation::BindImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 462 · prototype

```
void VulkanRHI::FVulkanAllocation::BindImage(FVulkanDevice * Device,VkImage Image)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598900)

<a id="sym-1599057"></a>

## VulkanRHI::FVulkanAllocationInternal::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 479 · prototype

```
void VulkanRHI::FVulkanAllocationInternal::Init(const FVulkanAllocation & Alloc,FVulkanEvictable * InAllocationOwner,uint32 AllocationOffset,uint32 AllocationSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598884)

<a id="sym-1599058"></a>

## VulkanRHI::FVulkanAllocationInternal::SetLLMTrackerID

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 497 · function

```
void VulkanRHI::FVulkanAllocationInternal::SetLLMTrackerID(uint64 InTrackerID)
```

Выполняет присваивание LLMTrackerID из InTrackerID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–497

```
497 Записывает в LLMTrackerID значение InTrackerID
```

<a id="sym-1599059"></a>

## VulkanRHI::FVulkanAllocationInternal::GetLLMTrackerID

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 498 · function

```
uint64 VulkanRHI::FVulkanAllocationInternal::GetLLMTrackerID()
```

AST · строки 498–498

```
498 Возвращает LLMTrackerID
```

<a id="sym-1599060"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 509 · prototype

```
VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator(EVulkanAllocationType InType,FMemoryManager * InOwner,uint8 InSubResourceAllocatorFlags,FDeviceMemoryAllocation * InDeviceMemoryAllocation,uint32 InMemoryTypeIndex,VkMemoryPropertyFlags InMemoryPropertyFlags,uint32 InAlignment,VkBuffer InBuffer,uint32 InBufferSize,uint32 InBufferId,VkBufferUsageFlags InBufferUsageFlags,int32 InPoolSizeIndex)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598853)

<a id="sym-1599061"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 514 · prototype

```
VulkanRHI::FVulkanSubresourceAllocator::FVulkanSubresourceAllocator(EVulkanAllocationType InType,FMemoryManager * InOwner,uint8 InSubResourceAllocatorFlags,FDeviceMemoryAllocation * InDeviceMemoryAllocation,uint32 InMemoryTypeIndex,uint32 BufferId=0xffffffff)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598854)

<a id="sym-1599062"></a>

## VulkanRHI::FVulkanSubresourceAllocator::~FVulkanSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 517 · prototype

```
VulkanRHI::FVulkanSubresourceAllocator::~FVulkanSubresourceAllocator()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598855)

<a id="sym-1599063"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Destroy

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 519 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::Destroy(FVulkanDevice * Device)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598852)

<a id="sym-1599064"></a>

## VulkanRHI::FVulkanSubresourceAllocator::TryAllocate2

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 520 · prototype

```
bool VulkanRHI::FVulkanSubresourceAllocator::TryAllocate2(FVulkanAllocation & OutAllocation,FVulkanEvictable * Owner,uint32 InSize,uint32 InAlignment,EVulkanAllocationMetaType InMetaType,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598905)

<a id="sym-1599065"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 521 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::Free(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598850)

<a id="sym-1599066"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetAlignment

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 523 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetAlignment() const
```

AST · строки 523–526

```
525 Возвращает Alignment
```

<a id="sym-1599067"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 528 · function

```
void * VulkanRHI::FVulkanSubresourceAllocator::GetMappedPointer()
```

Возвращает результат MemoryAllocation->GetMappedPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает MemoryAllocation->GetMappedPointer()
```

<a id="sym-1599068"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Flush

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 533 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::Flush(VkDeviceSize Offset,VkDeviceSize AllocationSize)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598907)

<a id="sym-1599069"></a>

## VulkanRHI::FVulkanSubresourceAllocator::Invalidate

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 534 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::Invalidate(VkDeviceSize Offset,VkDeviceSize AllocationSize)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598908)

<a id="sym-1599070"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMaxSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 535 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetMaxSize() const
```

AST · строки 535–535

```
535 Возвращает MaxSize
```

<a id="sym-1599071"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetUsedSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 536 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetUsedSize() const
```

AST · строки 536–536

```
536 Возвращает UsedSize
```

<a id="sym-1599072"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMemoryTypeIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 538 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetMemoryTypeIndex() const
```

AST · строки 538–541

```
540 Возвращает MemoryTypeIndex
```

<a id="sym-1599073"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetHandleId

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 543 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetHandleId() const
```

AST · строки 543–546

```
545 Возвращает BufferId
```

<a id="sym-1599074"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMemoryAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 547 · function

```
FDeviceMemoryAllocation * VulkanRHI::FVulkanSubresourceAllocator::GetMemoryAllocation()
```

AST · строки 547–550

```
549 Возвращает MemoryAllocation
```

<a id="sym-1599075"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetType

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 551 · function

```
EVulkanAllocationType VulkanRHI::FVulkanSubresourceAllocator::GetType()
```

AST · строки 551–551

```
551 Возвращает Type
```

<a id="sym-1599076"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetMemoryUsed

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 553 · prototype

```
TArrayView<uint32> VulkanRHI::FVulkanSubresourceAllocator::GetMemoryUsed()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598909)

<a id="sym-1599077"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetNumSubAllocations

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 554 · prototype

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetNumSubAllocations()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598910)

<a id="sym-1599078"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetSubresourceAllocatorFlags

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 556 · function

```
uint8 VulkanRHI::FVulkanSubresourceAllocator::GetSubresourceAllocatorFlags() const
```

AST · строки 556–559

```
558 Возвращает SubresourceAllocatorFlags
```

<a id="sym-1599079"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetId

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 560 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetId() const
```

AST · строки 560–563

```
562 Возвращает BufferId
```

<a id="sym-1599080"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetIsDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 564 · function

```
bool VulkanRHI::FVulkanSubresourceAllocator::GetIsDefragging() const
```

AST · строки 564–567

```
566 Возвращает bIsDefragging
```

<a id="sym-1599081"></a>

## VulkanRHI::FVulkanSubresourceAllocator::SetIsDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 570 · function

```
void VulkanRHI::FVulkanSubresourceAllocator::SetIsDefragging(bool bInIsDefragging)
```

Выполняет присваивание bIsDefragging из bInIsDefragging. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 570–570

```
570 Записывает в bIsDefragging значение bInIsDefragging
```

<a id="sym-1599082"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 571 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::DumpFullHeap()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598911)

<a id="sym-1599083"></a>

## VulkanRHI::FVulkanSubresourceAllocator::DefragTick

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 572 · prototype

```
int32 VulkanRHI::FVulkanSubresourceAllocator::DefragTick(FVulkanDevice & Device,const FVulkanContextArray & Contexts,FVulkanResourceHeap * Heap,uint32 Count)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598914)

<a id="sym-1599084"></a>

## VulkanRHI::FVulkanSubresourceAllocator::CanDefrag

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 573 · prototype

```
bool VulkanRHI::FVulkanSubresourceAllocator::CanDefrag()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598913)

<a id="sym-1599085"></a>

## VulkanRHI::FVulkanSubresourceAllocator::EvictToHost

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 574 · prototype

```
uint64 VulkanRHI::FVulkanSubresourceAllocator::EvictToHost(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598916)

<a id="sym-1599086"></a>

## VulkanRHI::FVulkanSubresourceAllocator::SetFreePending

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 575 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::SetFreePending(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598849)

<a id="sym-1599087"></a>

## VulkanRHI::FVulkanSubresourceAllocator::FreeInternalData

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 576 · prototype

```
void VulkanRHI::FVulkanSubresourceAllocator::FreeInternalData(int32 Index)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598903)

<a id="sym-1599088"></a>

## VulkanRHI::FVulkanSubresourceAllocator::AllocateInternalData

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 577 · prototype

```
int32 VulkanRHI::FVulkanSubresourceAllocator::AllocateInternalData()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598904)

<a id="sym-1599089"></a>

## VulkanRHI::FVulkanSubresourceAllocator::JoinFreeBlocks

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 608 · prototype

```
bool VulkanRHI::FVulkanSubresourceAllocator::JoinFreeBlocks()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598881)

<a id="sym-1599090"></a>

## VulkanRHI::FVulkanSubresourceAllocator::GetAllocatorIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 609 · function

```
uint32 VulkanRHI::FVulkanSubresourceAllocator::GetAllocatorIndex()
```

AST · строки 609–612

```
611 Возвращает AllocatorIndex
```

<a id="sym-1599091"></a>

## VulkanRHI::FVulkanResourceHeap::FVulkanResourceHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 629 · prototype

```
VulkanRHI::FVulkanResourceHeap::FVulkanResourceHeap(FMemoryManager * InOwner,uint32 InMemoryTypeIndex,uint32 InOverridePageSize=0)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598821)

<a id="sym-1599092"></a>

## VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 630 · prototype

```
VulkanRHI::FVulkanResourceHeap::~FVulkanResourceHeap()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598822)

<a id="sym-1599093"></a>

## VulkanRHI::FVulkanResourceHeap::FreePage

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 632 · prototype

```
void VulkanRHI::FVulkanResourceHeap::FreePage(FVulkanSubresourceAllocator * InPage)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598825)

<a id="sym-1599094"></a>

## VulkanRHI::FVulkanResourceHeap::ReleasePage

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 633 · prototype

```
void VulkanRHI::FVulkanResourceHeap::ReleasePage(FVulkanSubresourceAllocator * InPage)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598824)

<a id="sym-1599095"></a>

## VulkanRHI::FVulkanResourceHeap::GetOwner

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 637 · function

```
FMemoryManager * VulkanRHI::FVulkanResourceHeap::GetOwner()
```

AST · строки 637–640

```
639 Возвращает Owner
```

<a id="sym-1599096"></a>

## VulkanRHI::FVulkanResourceHeap::IsHostCachedSupported

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 642 · function

```
bool VulkanRHI::FVulkanResourceHeap::IsHostCachedSupported() const
```

AST · строки 642–645

```
644 Возвращает bIsHostCachedSupported
```

<a id="sym-1599097"></a>

## VulkanRHI::FVulkanResourceHeap::IsLazilyAllocatedSupported

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 647 · function

```
bool VulkanRHI::FVulkanResourceHeap::IsLazilyAllocatedSupported() const
```

AST · строки 647–650

```
649 Возвращает bIsLazilyAllocatedSupported
```

<a id="sym-1599098"></a>

## VulkanRHI::FVulkanResourceHeap::GetMemoryTypeIndex

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 652 · function

```
uint32 VulkanRHI::FVulkanResourceHeap::GetMemoryTypeIndex() const
```

AST · строки 652–655

```
654 Возвращает MemoryTypeIndex
```

<a id="sym-1599099"></a>

## VulkanRHI::FVulkanResourceHeap::EvictOne

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 657 · prototype

```
uint64 VulkanRHI::FVulkanResourceHeap::EvictOne(FVulkanDevice & Device,const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598826)

<a id="sym-1599100"></a>

## VulkanRHI::FVulkanResourceHeap::DefragTick

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 658 · prototype

```
void VulkanRHI::FVulkanResourceHeap::DefragTick(FVulkanDevice & Device,const FVulkanContextArray & Contexts,uint32 Count)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598829)

<a id="sym-1599101"></a>

## VulkanRHI::FVulkanResourceHeap::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 659 · prototype

```
void VulkanRHI::FVulkanResourceHeap::DumpMemory(FResourceHeapStats & Stats)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598831)

<a id="sym-1599102"></a>

## VulkanRHI::FVulkanResourceHeap::SetDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 661 · prototype

```
void VulkanRHI::FVulkanResourceHeap::SetDefragging(FVulkanSubresourceAllocator * Allocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598827)

<a id="sym-1599103"></a>

## VulkanRHI::FVulkanResourceHeap::GetIsDefragging

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 662 · prototype

```
bool VulkanRHI::FVulkanResourceHeap::GetIsDefragging(FVulkanSubresourceAllocator * Allocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598828)

<a id="sym-1599104"></a>

## VulkanRHI::FVulkanResourceHeap::GetPageSizeBucket

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 663 · prototype

```
uint32 VulkanRHI::FVulkanResourceHeap::GetPageSizeBucket(FVulkanPageSizeBucket & BucketOut,EType Type,uint32 AllocationSize,bool bForceSingleAllocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598819)

<a id="sym-1599105"></a>

## VulkanRHI::FVulkanResourceHeap::GetPageSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 670 · prototype

```
uint32 VulkanRHI::FVulkanResourceHeap::GetPageSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1599106"></a>

## VulkanRHI::FVulkanResourceHeap::TryRealloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 689 · prototype

```
bool VulkanRHI::FVulkanResourceHeap::TryRealloc(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,EType Type,uint32 Size,uint32 Alignment,EVulkanAllocationMetaType MetaType)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598833)

<a id="sym-1599107"></a>

## VulkanRHI::FVulkanResourceHeap::AllocateResource

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 690 · prototype

```
bool VulkanRHI::FVulkanResourceHeap::AllocateResource(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,EType Type,uint32 Size,uint32 Alignment,bool bMapAllocation,bool bForceSeparateAllocation,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598834)

<a id="sym-1599108"></a>

## VulkanRHI::FVulkanResourceHeap::AllocateDedicatedImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 691 · prototype

```
bool VulkanRHI::FVulkanResourceHeap::AllocateDedicatedImage(FVulkanAllocation & OutAllocation,FVulkanEvictable * AllocationOwner,VkImage Image,uint32 Size,uint32 Alignment,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598835)

<a id="sym-1599109"></a>

## VulkanRHI::ENUM_CLASS_FLAGS

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 721 · prototype

```
VulkanRHI::ENUM_CLASS_FLAGS(EVulkanAllocationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1599110"></a>

## VulkanRHI::FMemoryManager::FMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 729 · prototype

```
VulkanRHI::FMemoryManager::FMemoryManager(FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598836)

<a id="sym-1599111"></a>

## VulkanRHI::FMemoryManager::~FMemoryManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 730 · prototype

```
VulkanRHI::FMemoryManager::~FMemoryManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598837)

<a id="sym-1599112"></a>

## VulkanRHI::FMemoryManager::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 732 · prototype

```
void VulkanRHI::FMemoryManager::Init()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598838)

<a id="sym-1599113"></a>

## VulkanRHI::FMemoryManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 733 · prototype

```
void VulkanRHI::FMemoryManager::Deinit()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598839)

<a id="sym-1599114"></a>

## VulkanRHI::FMemoryManager::GetDevice

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 735 · function

```
FVulkanDevice & VulkanRHI::FMemoryManager::GetDevice()
```

Границы Ctags · строки 735–738

```
737 Возвращает Device
```

<a id="sym-1599115"></a>

## VulkanRHI::FMemoryManager::CalculateBufferAlignment

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 740 · prototype

```
uint32 VulkanRHI::FMemoryManager::CalculateBufferAlignment(FVulkanDevice & InDevice,EBufferUsageFlags InUEUsage,bool bZeroSize)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598857)

<a id="sym-1599116"></a>

## VulkanRHI::FMemoryManager::CalculateBufferPriority

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 741 · prototype

```
float VulkanRHI::FMemoryManager::CalculateBufferPriority(const VkBufferUsageFlags BufferUsageFlags)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598858)

<a id="sym-1599117"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocation

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 743 · prototype

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocation(FVulkanAllocation & Allocation,EVulkanFreeFlags FreeFlags=EVulkanFreeFlag_None)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598851)

<a id="sym-1599118"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationPooledBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 744 · prototype

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationPooledBuffer(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598845)

<a id="sym-1599119"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 745 · prototype

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationBuffer(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598846)

<a id="sym-1599120"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationImage

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 746 · prototype

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationImage(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598847)

<a id="sym-1599121"></a>

## VulkanRHI::FMemoryManager::FreeVulkanAllocationImageDedicated

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 747 · prototype

```
void VulkanRHI::FMemoryManager::FreeVulkanAllocationImageDedicated(FVulkanAllocation & Allocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598848)

<a id="sym-1599122"></a>

## VulkanRHI::FMemoryManager::AllocateBufferPooled

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 750 · prototype

```
bool VulkanRHI::FMemoryManager::AllocateBufferPooled(FVulkanAllocation & Allocation,FVulkanEvictable * AllocationOwner,uint32 Size,uint32 MinAlignment,VkBufferUsageFlags BufferUsageFlags,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598860)

Комментарий исходника

```
Legacy calls
```

<a id="sym-1599123"></a>

## VulkanRHI::FMemoryManager::AllocateImageMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 751 · prototype

```
bool VulkanRHI::FMemoryManager::AllocateImageMemory(FVulkanAllocation & Allocation,FVulkanEvictable * AllocationOwner,const VkMemoryRequirements & MemoryReqs,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598865)

<a id="sym-1599124"></a>

## VulkanRHI::FMemoryManager::AllocateDedicatedImageMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 752 · prototype

```
bool VulkanRHI::FMemoryManager::AllocateDedicatedImageMemory(FVulkanAllocation & Allocation,FVulkanEvictable * AllocationOwner,VkImage Image,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,bool bForceDedicatedAllocation,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598868)

<a id="sym-1599125"></a>

## VulkanRHI::FMemoryManager::AllocateBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 754 · prototype

```
bool VulkanRHI::FMemoryManager::AllocateBufferMemory(FVulkanAllocation & Allocation,FVulkanEvictable * AllocationOwner,const VkMemoryRequirements & MemoryReqs,VkMemoryPropertyFlags MemoryPropertyFlags,EVulkanAllocationMetaType MetaType,bool bExternal,bool bForceSeparateAllocation,const char * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598866)

<a id="sym-1599126"></a>

## VulkanRHI::FMemoryManager::AllocateBufferMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 758 · prototype

```
bool VulkanRHI::FMemoryManager::AllocateBufferMemory(FVulkanAllocation & OutAllocation,VkBuffer InBuffer,EVulkanAllocationFlags InAllocFlags,const TCHAR * InDebugName,uint32 InForceMinAlignment=1)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598867)

<a id="sym-1599127"></a>

## VulkanRHI::FMemoryManager::RegisterSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 760 · prototype

```
void VulkanRHI::FMemoryManager::RegisterSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598861)

<a id="sym-1599128"></a>

## VulkanRHI::FMemoryManager::UnregisterSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 761 · prototype

```
void VulkanRHI::FMemoryManager::UnregisterSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598862)

<a id="sym-1599129"></a>

## VulkanRHI::FMemoryManager::ReleaseSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 762 · prototype

```
bool VulkanRHI::FMemoryManager::ReleaseSubresourceAllocator(FVulkanSubresourceAllocator * SubresourceAllocator)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598863)

<a id="sym-1599130"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedPages

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 765 · prototype

```
void VulkanRHI::FMemoryManager::ReleaseFreedPages(const FVulkanContextArray & Contexts)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598842)

<a id="sym-1599131"></a>

## VulkanRHI::FMemoryManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 766 · prototype

```
void VulkanRHI::FMemoryManager::DumpMemory(bool bFullDump=true)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598869)

<a id="sym-1599132"></a>

## VulkanRHI::FMemoryManager::AllocUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 769 · prototype

```
void VulkanRHI::FMemoryManager::AllocUniformBuffer(FVulkanAllocation & OutAllocation,uint32 Size)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598876)

<a id="sym-1599133"></a>

## VulkanRHI::FMemoryManager::FreeUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 770 · prototype

```
void VulkanRHI::FMemoryManager::FreeUniformBuffer(FVulkanAllocation & InAllocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598877)

<a id="sym-1599134"></a>

## VulkanRHI::FMemoryManager::HandleOOM

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 772 · prototype

```
void VulkanRHI::FMemoryManager::HandleOOM(bool bCanResume=false,VkResult Result=VK_SUCCESS,uint64 AllocationSize=0,uint32 MemoryTypeIndex=0)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598875)

<a id="sym-1599135"></a>

## VulkanRHI::FMemoryManager::UpdateEvictThreshold

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 773 · prototype

```
bool VulkanRHI::FMemoryManager::UpdateEvictThreshold(bool bLog)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598864)

<a id="sym-1599136"></a>

## VulkanRHI::FMemoryManager::GetPoolTypeForAlloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 829 · function

```
EPoolSizes VulkanRHI::FMemoryManager::GetPoolTypeForAlloc(uint32 Size,uint32 Alignment)
```

AST · строки 829–844

```
831 Объявляет — EPoolSizes PoolSize = EPoolSizes::SizesCount;
832 Если (GVulkanUseBufferBinning != 0)
834   Цикл — for (int32 i = 0; i < (int32)EPoolSizes::SizesCount; ++i)
836     Если (PoolSizes[i] >= Size)
838       Записывает в PoolSize значение (EPoolSizes)i
839       Выходит из ближайшего цикла или switch — break;
843 Возвращает PoolSize
```

<a id="sym-1599137"></a>

## VulkanRHI::FMemoryManager::GetSubresourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 853 · function

```
FVulkanSubresourceAllocator * VulkanRHI::FMemoryManager::GetSubresourceAllocator(const uint32 AllocatorIndex)
```

AST · строки 853–857

```
855 Объявляет — FRWScopeLock ScopedReadLock(AllBufferAllocationsLock, SLT_ReadOnly);
856 Возвращает AllBufferAllocations[AllocatorIndex]
```

<a id="sym-1599138"></a>

## VulkanRHI::FMemoryManager::ReleaseFreedResources

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 865 · prototype

```
void VulkanRHI::FMemoryManager::ReleaseFreedResources(bool bImmediately)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598841)

<a id="sym-1599139"></a>

## VulkanRHI::FMemoryManager::DestroyResourceAllocations

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 866 · prototype

```
void VulkanRHI::FMemoryManager::DestroyResourceAllocations()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598840)

<a id="sym-1599140"></a>

## VulkanRHI::FMemoryManager::ProcessPendingUBFreesNoLock

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 880 · prototype

```
void VulkanRHI::FMemoryManager::ProcessPendingUBFreesNoLock(bool bForce)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598879)

<a id="sym-1599141"></a>

## VulkanRHI::FMemoryManager::ProcessPendingUBFrees

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 881 · prototype

```
void VulkanRHI::FMemoryManager::ProcessPendingUBFrees(bool bForce)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598880)

<a id="sym-1599142"></a>

## VulkanRHI::FStagingBuffer::FStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 887 · prototype

```
VulkanRHI::FStagingBuffer::FStagingBuffer(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598917)

<a id="sym-1599143"></a>

## VulkanRHI::FStagingBuffer::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 889 · prototype

```
VkBuffer VulkanRHI::FStagingBuffer::GetHandle() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598918)

<a id="sym-1599144"></a>

## VulkanRHI::FStagingBuffer::GetMappedPointer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 890 · prototype

```
void * VulkanRHI::FStagingBuffer::GetMappedPointer()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598920)

<a id="sym-1599145"></a>

## VulkanRHI::FStagingBuffer::GetSize

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 891 · prototype

```
uint32 VulkanRHI::FStagingBuffer::GetSize() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598921)

<a id="sym-1599146"></a>

## VulkanRHI::FStagingBuffer::GetDeviceMemoryHandle

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 892 · prototype

```
VkDeviceMemory VulkanRHI::FStagingBuffer::GetDeviceMemoryHandle() const
```

[Разбор связанной реализации](symbols-1599.md#sym-1598922)

<a id="sym-1599147"></a>

## VulkanRHI::FStagingBuffer::FlushMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 893 · prototype

```
void VulkanRHI::FStagingBuffer::FlushMappedMemory()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598923)

<a id="sym-1599148"></a>

## VulkanRHI::FStagingBuffer::InvalidateMappedMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 894 · prototype

```
void VulkanRHI::FStagingBuffer::InvalidateMappedMemory()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598924)

<a id="sym-1599149"></a>

## VulkanRHI::FStagingBuffer::~FStagingBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 909 · prototype

```
VulkanRHI::FStagingBuffer::~FStagingBuffer()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598919)

Комментарий исходника

```
Owner maintains lifetime
```

<a id="sym-1599150"></a>

## VulkanRHI::FStagingBuffer::Destroy

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 911 · prototype

```
void VulkanRHI::FStagingBuffer::Destroy()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598925)

<a id="sym-1599151"></a>

## VulkanRHI::FStagingManager::FStagingManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 919 · prototype

```
VulkanRHI::FStagingManager::FStagingManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598926)

<a id="sym-1599152"></a>

## VulkanRHI::FStagingManager::~FStagingManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 920 · prototype

```
VulkanRHI::FStagingManager::~FStagingManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598927)

<a id="sym-1599153"></a>

## VulkanRHI::FStagingManager::Init

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 922 · function

```
void VulkanRHI::FStagingManager::Init(FVulkanDevice * InDevice)
```

Выполняет присваивание Device из InDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 922–925

```
924 Записывает в Device значение InDevice
```

<a id="sym-1599154"></a>

## VulkanRHI::FStagingManager::Deinit

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 927 · prototype

```
void VulkanRHI::FStagingManager::Deinit()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598928)

<a id="sym-1599155"></a>

## VulkanRHI::FStagingManager::AcquireBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 929 · prototype

```
FStagingBuffer * VulkanRHI::FStagingManager::AcquireBuffer(uint32 Size,VkBufferUsageFlags InUsageFlags=VK_BUFFER_USAGE_TRANSFER_SRC_BIT,VkMemoryPropertyFlagBits InMemoryReadFlags=VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598929)

<a id="sym-1599156"></a>

## VulkanRHI::FStagingManager::ReleaseBuffer

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 932 · prototype

```
void VulkanRHI::FStagingManager::ReleaseBuffer(FVulkanContextCommon * Context,FStagingBuffer * & StagingBuffer)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598930)

Комментарий исходника

```
Sets pointer to nullptr
```

<a id="sym-1599157"></a>

## VulkanRHI::FStagingManager::ProcessPendingFree

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 934 · prototype

```
void VulkanRHI::FStagingManager::ProcessPendingFree(bool bImmediately,bool bFreeToOS)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598934)

<a id="sym-1599158"></a>

## VulkanRHI::FStagingManager::GetMemoryDump

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 936 · prototype

```
void VulkanRHI::FStagingManager::GetMemoryDump(FResourceHeapStats & Stats)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598931)

<a id="sym-1599159"></a>

## VulkanRHI::FStagingManager::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 937 · prototype

```
void VulkanRHI::FStagingManager::DumpMemory()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598932)

<a id="sym-1599160"></a>

## VulkanRHI::FStagingManager::ProcessPendingFreeNoLock

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 956 · prototype

```
void VulkanRHI::FStagingManager::ProcessPendingFreeNoLock(bool bImmediately,bool bFreeToOS)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598933)

<a id="sym-1599161"></a>

## VulkanRHI::FTempBlockAllocator::FTempBlockAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 984 · prototype

```
VulkanRHI::FTempBlockAllocator::FTempBlockAllocator(FVulkanDevice & InDevice,uint32 InBlockSize,uint32 InBlockAlignment,VkBufferUsageFlags InBufferUsage)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598945)

<a id="sym-1599162"></a>

## VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 985 · prototype

```
VulkanRHI::FTempBlockAllocator::~FTempBlockAllocator()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598946)

<a id="sym-1599163"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 987 · prototype

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,FVulkanContextCommon & Context,VkDescriptorBufferBindingInfoEXT & OutBindingInfo,VkDeviceSize & OutOffset)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598950)

<a id="sym-1599164"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 988 · prototype

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,uint32 InAlignment,FVulkanContextCommon * Context,FVulkanAllocation & OutAllocation,VkDescriptorAddressInfoEXT * OutDescriptorAddressInfo=nullptr)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598951)

<a id="sym-1599165"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 989 · prototype

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,FVulkanContextCommon & Context,VkStridedDeviceAddressRegionKHR * OutStridedDeviceAddressRegion)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598952)

<a id="sym-1599166"></a>

## VulkanRHI::FTempBlockAllocator::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 991 · function

```
uint8 * VulkanRHI::FTempBlockAllocator::Alloc(uint32 InSize,uint32 InAlignment,FVulkanContextCommon & Context,FVulkanAllocation & OutAllocation,VkDescriptorAddressInfoEXT * OutDescriptorAddressInfo=nullptr)
```

Возвращает результат Alloc с аргументами InSize, InAlignment, &Context, OutAllocation, OutDescriptorAddressInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–994

```
993 Возвращает Alloc(InSize, InAlignment, &Context, OutAllocation, OutDescriptorAddressInfo)
```

<a id="sym-1599167"></a>

## VulkanRHI::FTempBlockAllocator::FreeReference

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 996 · prototype

```
void VulkanRHI::FTempBlockAllocator::FreeReference(const FVulkanAllocation & InAllocation)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598953)

<a id="sym-1599168"></a>

## VulkanRHI::FTempBlockAllocator::UpdateBlocks

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 998 · prototype

```
void VulkanRHI::FTempBlockAllocator::UpdateBlocks()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598954)

<a id="sym-1599169"></a>

## VulkanRHI::FTempBlockAllocator::AllocBlock

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1001 · prototype

```
FTempMemoryBlock * VulkanRHI::FTempBlockAllocator::AllocBlock()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598948)

<a id="sym-1599170"></a>

## VulkanRHI::FTempBlockAllocator::InternalAlloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1002 · prototype

```
FInternalAlloc VulkanRHI::FTempBlockAllocator::InternalAlloc(uint32 InSize,FVulkanContextCommon * Context)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598949)

<a id="sym-1599171"></a>

## FVulkanCustomMemManager::Alloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1022 · prototype

```
VKAPI_ATTR void * FVulkanCustomMemManager::Alloc(void * UserData,size_t Size,size_t Alignment,VkSystemAllocationScope AllocScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599172"></a>

## FVulkanCustomMemManager::Free

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1023 · prototype

```
VKAPI_ATTR void FVulkanCustomMemManager::Free(void * pUserData,void * pMem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599173"></a>

## FVulkanCustomMemManager::Realloc

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1024 · prototype

```
VKAPI_ATTR void * FVulkanCustomMemManager::Realloc(void * pUserData,void * pOriginal,size_t size,size_t alignment,VkSystemAllocationScope allocScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599174"></a>

## FVulkanCustomMemManager::InternalAllocationNotification

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1025 · prototype

```
VKAPI_ATTR void FVulkanCustomMemManager::InternalAllocationNotification(void * pUserData,size_t size,VkInternalAllocationType allocationType,VkSystemAllocationScope allocationScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599175"></a>

## FVulkanCustomMemManager::InternalFreeNotification

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1026 · prototype

```
VKAPI_ATTR void FVulkanCustomMemManager::InternalFreeNotification(void * pUserData,size_t size,VkInternalAllocationType allocationType,VkSystemAllocationScope allocationScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599176"></a>

## FVulkanCustomMemManager::FVulkanCustomMemManager

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1028 · prototype

```
FVulkanCustomMemManager::FVulkanCustomMemManager()
```

[Разбор связанной реализации](symbols-1599.md#sym-1598955)

<a id="sym-1599177"></a>

## FVulkanCustomMemManager::GetType

Source/Runtime/VulkanRHI/Private/VulkanMemory.h, строка 1043 · prototype

```
FType & FVulkanCustomMemManager::GetType(void * pUserData,VkSystemAllocationScope AllocScope)
```

[Разбор связанной реализации](symbols-1599.md#sym-1598956)

<a id="sym-1599178"></a>

## FVulkanDescriptorPool::FVulkanDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 16 · function

```
FVulkanDescriptorPool::FVulkanDescriptorPool(FVulkanDevice * InDevice,const FVulkanDescriptorSetsLayout & InLayout,uint32 MaxSetsAllocations)
```

AST · строки 16–70

```
17 Инициализирует — : Device(InDevice) , MaxDescriptorSets(0) , NumAllocatedDescriptorSets(0) , PeakAllocatedDescriptorSets(0) , Layout(InLayout) , DescriptorPool(VK_NULL_HANDLE)
24 Вызывает INC_DWORD_STAT(STAT_VulkanNumDescPools)
30 Записывает в MaxDescriptorSets значение MaxSetsAllocations*(VULKAN_HASH_POOLS_WITH_TYPES_USAGE_ID ? 1 : Layout.GetLayouts().Num())
31 Объявляет — TArray<VkDescriptorPoolSize, TFixedAllocator<VK_DESCRIPTOR_TYPE_RANGE_SIZE>> Types;
32 Цикл — for (uint32 TypeIndex = VK_DESCRIPTOR_TYPE_BEGIN_RANGE; TypeIndex <= VK_DESCRIPTOR_TYPE_END_RANGE; ++TypeIndex)
34   Объявляет — VkDescriptorType DescriptorType =(VkDescriptorType)TypeIndex;
35   Объявляет — uint32 NumTypesUsed = Layout.GetTypesUsed(DescriptorType);
36   Если (NumTypesUsed > 0)
38     Объявляет — VkDescriptorPoolSize& Type = Types.AddDefaulted_GetRef();
39     Вызывает FMemory::Memzero(Type)
40     Записывает в Type.type значение DescriptorType
41     Записывает в Type.descriptorCount значение NumTypesUsed * MaxSetsAllocations
46 Объявляет — uint32 NumTypesUsed = Layout.GetTypesUsed(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR);
47 Если (NumTypesUsed > 0)
49   Объявляет — VkDescriptorPoolSize& Type = Types.AddDefaulted_GetRef();
50   Вызывает FMemory::Memzero(Type)
51   Записывает в Type.type значение VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
52   Записывает в Type.descriptorCount значение NumTypesUsed * MaxSetsAllocations
56 Объявляет — VkDescriptorPoolCreateInfo PoolInfo;
57 Вызывает ZeroVulkanStruct(PoolInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO)
60 Записывает в PoolInfo.poolSizeCount значение Types.Num()
61 Записывает в PoolInfo.pPoolSizes значение Types.GetData()
62 Записывает в PoolInfo.maxSets значение MaxDescriptorSets
64 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
65   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanVkCreateDescriptorPool)
67 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorPool(Device->GetHandle(), &PoolInfo, VULKAN_CPU_ALLOCATOR, &DescriptorPool))
69 Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumDescSetsTotal, MaxDescriptorSets)
```

<a id="sym-1599179"></a>

## FVulkanDescriptorPool::~FVulkanDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 72 · function

```
FVulkanDescriptorPool::~FVulkanDescriptorPool()
```

AST · строки 72–82

```
74 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanNumDescSetsTotal, MaxDescriptorSets)
75 Вызывает DEC_DWORD_STAT(STAT_VulkanNumDescPools)
77 Если (DescriptorPool != VK_NULL_HANDLE)
79   Вызывает VulkanRHI::vkDestroyDescriptorPool(Device->GetHandle(), DescriptorPool, VULKAN_CPU_ALLOCATOR)
80   Записывает в DescriptorPool значение VK_NULL_HANDLE
```

<a id="sym-1599180"></a>

## FVulkanDescriptorPool::TrackAddUsage

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 84 · function

```
void FVulkanDescriptorPool::TrackAddUsage(const FVulkanDescriptorSetsLayout & InLayout)
```

AST · строки 84–98

```
87 Цикл — for (uint32 TypeIndex = VK_DESCRIPTOR_TYPE_BEGIN_RANGE; TypeIndex <= VK_DESCRIPTOR_TYPE_END_RANGE; ++TypeIndex)
89   Вызывает ensure(Layout.GetTypesUsed((VkDescriptorType)TypeIndex) == InLayout.GetTypesUsed((VkDescriptorType)TypeIndex))
93 Вызывает ensure(Layout.GetTypesUsed(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR) == InLayout.GetTypesUsed(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR))
96 Обновляет NumAllocatedDescriptorSets операцией += с InLayout.GetLayouts().Num()
97 Записывает в PeakAllocatedDescriptorSets значение FMath::Max(NumAllocatedDescriptorSets, PeakAllocatedDescriptorSets)
```

<a id="sym-1599181"></a>

## FVulkanDescriptorPool::TrackRemoveUsage

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 100 · function

```
void FVulkanDescriptorPool::TrackRemoveUsage(const FVulkanDescriptorSetsLayout & InLayout)
```

AST · строки 100–112

```
102 Цикл — for (uint32 TypeIndex = VK_DESCRIPTOR_TYPE_BEGIN_RANGE; TypeIndex <= VK_DESCRIPTOR_TYPE_END_RANGE; ++TypeIndex)
104   Вызывает check(Layout.GetTypesUsed((VkDescriptorType)TypeIndex) == InLayout.GetTypesUsed((VkDescriptorType)TypeIndex))
108 Вызывает check(Layout.GetTypesUsed(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR) == InLayout.GetTypesUsed(VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR))
111 Обновляет NumAllocatedDescriptorSets операцией -= с InLayout.GetLayouts().Num()
```

<a id="sym-1599182"></a>

## FVulkanDescriptorPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 114 · function

```
void FVulkanDescriptorPool::Reset()
```

AST · строки 114–122

```
116 Если (DescriptorPool != VK_NULL_HANDLE)
118   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkResetDescriptorPool(Device->GetHandle(), DescriptorPool, 0))
121 Записывает в NumAllocatedDescriptorSets значение 0
```

<a id="sym-1599183"></a>

## FVulkanDescriptorPool::AllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 124 · function

```
bool FVulkanDescriptorPool::AllocateDescriptorSets(const VkDescriptorSetAllocateInfo & InDescriptorSetAllocateInfo,VkDescriptorSet * OutSets)
```

AST · строки 124–130

```
126 Объявляет — VkDescriptorSetAllocateInfo DescriptorSetAllocateInfo = InDescriptorSetAllocateInfo;
127 Записывает в DescriptorSetAllocateInfo.descriptorPool значение DescriptorPool
129 Возвращает VK_SUCCESS == VulkanRHI::vkAllocateDescriptorSets(Device->GetHandle(), &DescriptorSetAllocateInfo, OutSets)
```

<a id="sym-1599184"></a>

## FVulkanTypedDescriptorPoolSet::~FVulkanTypedDescriptorPoolSet

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 132 · function

```
FVulkanTypedDescriptorPoolSet::~FVulkanTypedDescriptorPoolSet()
```

AST · строки 132–144

```
134 Цикл — for (FPoolList* Pool = PoolListHead; Pool;)
136   Объявляет — FPoolList* Next = Pool->Next;
138   Операция — delete Pool->Element
139   Операция — delete Pool
141   Записывает в Pool значение Next
143 Записывает в PoolsCount значение 0
```

<a id="sym-1599185"></a>

## FVulkanTypedDescriptorPoolSet::PushNewPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 146 · function

```
FVulkanDescriptorPool * FVulkanTypedDescriptorPoolSet::PushNewPool()
```

AST · строки 146–167

```
149 Объявляет — const uint32 MaxSetsAllocationsBase = 32;
151 Объявляет — const uint32 MaxSetsAllocations = MaxSetsAllocationsBase << FMath::Min(PoolsCount, 2u);
153 Объявляет — auto* NewPool = new FVulkanDescriptorPool(Device, Layout, MaxSetsAllocations);
155 Если (PoolListCurrent)
157   Записывает в PoolListCurrent->Next значение new FPoolList(NewPool)
158   Записывает в PoolListCurrent значение PoolListCurrent->Next
160 Иначе
162   Записывает в PoolListCurrent значение PoolListHead = new FPoolList(NewPool)
164 Операция — ++PoolsCount
166 Возвращает NewPool
```

<a id="sym-1599186"></a>

## FVulkanTypedDescriptorPoolSet::GetFreePool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 169 · function

```
FVulkanDescriptorPool * FVulkanTypedDescriptorPoolSet::GetFreePool(bool bForceNewPool)
```

AST · строки 169–184

```
172 Если (!bForceNewPool)
174   Возвращает PoolListCurrent->Element
177 Если (PoolListCurrent->Next)
179   Записывает в PoolListCurrent значение PoolListCurrent->Next
180   Возвращает PoolListCurrent->Element
183 Возвращает PushNewPool()
```

<a id="sym-1599187"></a>

## FVulkanTypedDescriptorPoolSet::AllocateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 186 · function

```
bool FVulkanTypedDescriptorPoolSet::AllocateDescriptorSets(const FVulkanDescriptorSetsLayout & InLayout,VkDescriptorSet * OutSets)
```

AST · строки 186–207

```
188 Объявляет — const TArray<VkDescriptorSetLayout>& LayoutHandles = InLayout.GetHandles();
190 Если (LayoutHandles.Num() > 0)
192   Объявляет — auto* Pool = PoolListCurrent->Element;
193   Цикл с условием — while (!Pool->AllocateDescriptorSets(InLayout.GetAllocateInfo(), OutSets))
195     Записывает в Pool значение GetFreePool(true)
198   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
200     Вызывает Pool->TrackAddUsage(InLayout)
203   Возвращает true
206 Возвращает true
```

<a id="sym-1599188"></a>

## FVulkanTypedDescriptorPoolSet::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 209 · function

```
void FVulkanTypedDescriptorPoolSet::Reset()
```

AST · строки 209–217

```
211 Цикл — for (FPoolList* Pool = PoolListHead; Pool; Pool = Pool->Next)
213   Вызывает Pool->Element->Reset()
216 Записывает в PoolListCurrent значение PoolListHead
```

<a id="sym-1599189"></a>

## FVulkanDescriptorPoolSetContainer::~FVulkanDescriptorPoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 219 · function

```
FVulkanDescriptorPoolSetContainer::~FVulkanDescriptorPoolSetContainer()
```

AST · строки 219–228

```
221 Перебор — for (auto& Pair : TypedDescriptorPools)
223   Объявляет — FVulkanTypedDescriptorPoolSet* TypedPool = Pair.Value;
224   Операция — delete TypedPool
227 Вызывает TypedDescriptorPools.Reset()
```

<a id="sym-1599190"></a>

## FVulkanDescriptorPoolSetContainer::AcquireTypedPoolSet

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 230 · function

```
FVulkanTypedDescriptorPoolSet * FVulkanDescriptorPoolSetContainer::AcquireTypedPoolSet(const FVulkanDescriptorSetsLayout & Layout)
```

AST · строки 230–243

```
232 Объявляет — const uint32 Hash = VULKAN_HASH_POOLS_WITH_TYPES_USAGE_ID ? Layout.GetTypesUsageID() : GetTypeHash(Layout);
234 Объявляет — FVulkanTypedDescriptorPoolSet* TypedPool = TypedDescriptorPools.FindRef(Hash);
236 Если (!TypedPool)
238   Записывает в TypedPool значение new FVulkanTypedDescriptorPoolSet(Device, Layout)
239   Вызывает TypedDescriptorPools.Add(Hash, TypedPool)
242 Возвращает TypedPool
```

<a id="sym-1599191"></a>

## FVulkanDescriptorPoolSetContainer::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 245 · function

```
void FVulkanDescriptorPoolSetContainer::Reset()
```

AST · строки 245–252

```
247 Перебор — for (auto& Pair : TypedDescriptorPools)
249   Объявляет — FVulkanTypedDescriptorPoolSet* TypedPool = Pair.Value;
250   Вызывает TypedPool->Reset()
```

<a id="sym-1599192"></a>

## FVulkanDescriptorPoolsManager::~FVulkanDescriptorPoolsManager

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 254 · function

```
FVulkanDescriptorPoolsManager::~FVulkanDescriptorPoolsManager()
```

AST · строки 254–262

```
256 Перебор — for (auto* PoolSet : PoolSets)
258   Операция — delete PoolSet
261 Вызывает PoolSets.Reset()
```

<a id="sym-1599193"></a>

## FVulkanDescriptorPoolsManager::AcquirePoolSetContainer

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 264 · function

```
FVulkanDescriptorPoolSetContainer & FVulkanDescriptorPoolsManager::AcquirePoolSetContainer()
```

Границы Ctags · строки 264–281

```
266 Объявляет — FScopeLock ScopeLock(&CS);
268 Перебор — for (auto* PoolSet : PoolSets)
270   Если (PoolSet->IsUnused())
272     Вызывает PoolSet->SetUsed(true)
273     Возвращает *PoolSet
277 Объявляет — FVulkanDescriptorPoolSetContainer* PoolSet = new FVulkanDescriptorPoolSetContainer(Device);
278 Вызывает PoolSets.Add(PoolSet)
280 Возвращает *PoolSet
```

<a id="sym-1599194"></a>

## FVulkanDescriptorPoolsManager::ReleasePoolSet

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 283 · function

```
void FVulkanDescriptorPoolsManager::ReleasePoolSet(FVulkanDescriptorPoolSetContainer & PoolSet)
```

AST · строки 283–287

```
285 Вызывает PoolSet.Reset()
286 Вызывает PoolSet.SetUsed(false)
```

<a id="sym-1599195"></a>

## FVulkanDescriptorPoolsManager::GC

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 289 · function

```
void FVulkanDescriptorPoolsManager::GC()
```

AST · строки 289–320

```
291 Объявляет — FScopeLock ScopeLock(&CS);
294 Цикл — for (int32 Index = PoolSets.Num() - 1; Index >= 0; Index--)
296   Объявляет — auto* PoolSet = PoolSets[Index];
297   Если (PoolSet->IsUnused() && ((int32)(GFrameNumberRenderThread - PoolSet->GetLastFrameUsed()) > GVulkanNumFramesToWaitForResourceDelete))
299     Вызывает PoolSets.RemoveAtSwap(Index, EAllowShrinking::Yes)
301     Если (AsyncDeletionTask)
303       Если (!AsyncDeletionTask->IsDone())
305         Вызывает AsyncDeletionTask->EnsureCompletion()
308       Вызывает AsyncDeletionTask->GetTask().SetPoolSet(PoolSet)
310     Иначе
312       Записывает в AsyncDeletionTask значение new FAsyncTask<FVulkanAsyncPoolSetDeletionWorker>(PoolSet)
315     Вызывает AsyncDeletionTask->StartBackgroundTask()
317     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599196"></a>

## FVulkanPendingComputeState::~FVulkanPendingComputeState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 323 · function

```
FVulkanPendingComputeState::~FVulkanPendingComputeState()
```

AST · строки 323–330

```
325 Цикл — for (auto It = PipelineStates.CreateIterator(); It; ++It)
327   Объявляет — FVulkanCommonPipelineDescriptorState* State = It->Value;
328   Операция — delete State
```

<a id="sym-1599197"></a>

## FVulkanPendingComputeState::PrepareForDispatch

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 332 · function

```
void FVulkanPendingComputeState::PrepareForDispatch(FVulkanCommandListContext & Context)
```

AST · строки 332–360

```
334 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
335   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDispatchCallPrepareTime)
338 Вызывает check(CurrentState)
340 Если (CurrentPipeline->UsesBindless())
342   Вызывает CurrentState->UpdateBindlessDescriptors(Context)
343   Вызывает CurrentPipeline->Bind(Context.GetCommandBuffer())
345 Иначе
347   Объявляет — const bool bHasDescriptorSets = CurrentState->UpdateDescriptorSets(Context);
350   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
351     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPipelineBind)
354   Вызывает CurrentPipeline->Bind(Context.GetCommandBuffer())
355   Если (bHasDescriptorSets)
357     Вызывает CurrentState->BindDescriptorSets(Context.GetCommandBuffer().GetHandle())
```

<a id="sym-1599198"></a>

## FVulkanPendingGfxState::~FVulkanPendingGfxState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 362 · function

```
FVulkanPendingGfxState::~FVulkanPendingGfxState()
```

AST · строки 362–371

```
364 Объявляет — TMap<FVulkanGraphicsPipelineState*, FVulkanGraphicsPipelineDescriptorState*> Temp;
365 Вызывает Swap(Temp, PipelineStates)
366 Перебор — for (auto& Pair : Temp)
368   Объявляет — FVulkanGraphicsPipelineDescriptorState* State = Pair.Value;
369   Операция — delete State
```

<a id="sym-1599199"></a>

## FVulkanPendingGfxState::PrepareForDraw

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 373 · function

```
void FVulkanPendingGfxState::PrepareForDraw(FVulkanCommandListContext & Context)
```

AST · строки 373–483

```
375 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
376   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanDrawCallPrepareTime)
379 Вызывает check(Context.GetCommandBuffer().bHasPipeline)
381 Если (CurrentPipeline->UsesBindless())
383   Вызывает check(!CurrentPipeline->bHasInputAttachments)
384   Вызывает UpdateDynamicStates(Context.GetCommandBuffer())
385   Вызывает CurrentState->UpdateBindlessDescriptors(Context)
387 Иначе
390   Если (CurrentPipeline->bHasInputAttachments)
392     Вызывает UpdateInputAttachments(Context)
395   Объявляет — const bool bHasDescriptorSets = CurrentState->UpdateDescriptorSets(Context);
397   Вызывает UpdateDynamicStates(Context.GetCommandBuffer())
399   Если (bHasDescriptorSets)
401     Вызывает CurrentState->BindDescriptorSets(Context.GetCommandBuffer().GetHandle())
405 Если (bDirtyVertexStreams)
407   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
408     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanBindVertexStreamsTime)
411   Объявляет — const FVulkanVertexInputStateInfo& VertexInputStateInfo = CurrentPipeline->GetVertexInputState();
412   Если (VertexInputStateInfo.AttributesNum == 0)
415     Вызывает check(VertexInputStateInfo.BindingsNum == 0)
416     Завершает вызов без значения
419   Объявляет — struct FTemporaryIA { VkBuffer VertexBuffers[MaxVertexElementCount]; VkDeviceSize VertexOffsets[MaxVertexElementCount]; VkDeviceSize VertexSizes[MaxVertexElementCount]; VkDeviceSize VertexStrides[MaxVertexElementCount]; int32 NumUsed = 0; void Add(VkBuffer InBuffer, VkDeviceSize InOffset, VkDeviceSize InStride) { check(NumUsed < MaxVertexElementCount); VertexBuffers[NumUsed] = InBuffer; VertexOffsets[NumUsed] = InOffset; VertexSizes[NumUsed] = VK_WHOLE_SIZE; VertexStrides[NumUsed] = InStride; ++NumUsed; } } TemporaryIA;
438   Объявляет — const VkVertexInputAttributeDescription* CurrAttribute = nullptr;
439   Цикл — for (uint32 BindingIndex = 0; BindingIndex < VertexInputStateInfo.BindingsNum; BindingIndex++)
441     Объявляет — const VkVertexInputBindingDescription& CurrBinding = VertexInputStateInfo.Bindings[BindingIndex];
443     Объявляет — uint32 StreamIndex = VertexInputStateInfo.BindingToStream.FindChecked(BindingIndex);
444     Объявляет — FVulkanPendingGfxState::FVertexStream& CurrStream = PendingStreams[StreamIndex];
447     Если (CurrStream.Stream == VK_NULL_HANDLE)
450       Ветка препроцессора — #if UE_BUILD_DEBUG
452         Цикл — for (uint32 AttributeIndex = 0; AttributeIndex < VertexInputStateInfo.AttributesNum; AttributeIndex++)
454           Если (VertexInputStateInfo.Attributes[AttributeIndex].binding == CurrBinding.binding)
456             Объявляет — uint64 VertexShaderKey = GetCurrentShaderKey(ShaderStage::Vertex);
457             Объявляет — FVulkanVertexShader* VertexShader = Device.GetShaderFactory().LookupShader<FVulkanVertexShader>(VertexShaderKey);
458             Вызывает UE_LOGF(LogVulkanRHI, Warning, "Missing input assembly binding on location %d in Vertex shader '%ls'", CurrBinding.binding, VertexShader ? *VertexShader->GetDebugName() : TEXT("Null"))
461             Вызывает ensure(0)
465       Переходит к следующей итерации — continue;
468     Вызывает TemporaryIA.Add(CurrStream.Stream, CurrStream.BufferOffset, CurrBinding.stride)
471   Если (TemporaryIA.NumUsed > 0)
478     Вызывает VulkanRHI::vkCmdBindVertexBuffers(Context.GetCommandBuffer().GetHandle(), 0, TemporaryIA.NumUsed, TemporaryIA.VertexBuffers, TemporaryIA.VertexOffsets)
481   Записывает в bDirtyVertexStreams значение false
```

<a id="sym-1599200"></a>

## FVulkanPendingGfxState::PrepareForDraw::FTemporaryIA::Add

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 427 · function

```
void FVulkanPendingGfxState::PrepareForDraw::FTemporaryIA::Add(VkBuffer InBuffer,VkDeviceSize InOffset,VkDeviceSize InStride)
```

AST · строки 427–435

```
429 Вызывает check(NumUsed < MaxVertexElementCount)
430 Записывает в VertexBuffers[NumUsed] значение InBuffer
431 Записывает в VertexOffsets[NumUsed] значение InOffset
432 Записывает в VertexSizes[NumUsed] значение VK_WHOLE_SIZE
433 Записывает в VertexStrides[NumUsed] значение InStride
434 Операция — ++NumUsed
```

<a id="sym-1599201"></a>

## FVulkanPendingGfxState::UpdateDynamicStates

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 485 · function

```
void FVulkanPendingGfxState::UpdateDynamicStates(FVulkanCommandBuffer & CommandBuffer)
```

AST · строки 485–839

```
487 Объявляет — const bool bHasEXTExtendedDynamicState1 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState1 || Device.SupportsShaderObjects();
488 Объявляет — const bool bHasEXTExtendedDynamicState2 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState2 || Device.SupportsShaderObjects();
489 Объявляет — const bool bHasEXTExtendedDynamicState3 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState3 || Device.SupportsShaderObjects();
490 Объявляет — const bool bHasEXTVertexInputDynamicState = Device.GetOptionalExtensions().HasEXTVertexInputDynamicState || Device.SupportsShaderObjects();
492 Объявляет — const bool bNeedsUpdateViewport = !CommandBuffer.bHasViewport || Viewports.Num() != CommandBuffer.CurrentViewports.Num() || (FMemory::Memcmp((const void*)CommandBuffer.CurrentViewports.GetData(), (const void*)Viewports.GetData(), Viewports.Num() * sizeof(VkViewport)) != 0);
495 Если (bNeedsUpdateViewport)
501   Объявляет — TArray<VkViewport, TInlineAllocator<2>> FlippedViewports = Viewports;
502   Перебор — for (VkViewport& FlippedViewport : FlippedViewports)
504     Обновляет FlippedViewport.y операцией += с FlippedViewport.height
505     Записывает в FlippedViewport.height значение -FlippedViewport.height
508   Если (bHasEXTExtendedDynamicState1)
510     Вызывает VulkanRHI::vkCmdSetViewportWithCountEXT(CommandBuffer.GetHandle(), FlippedViewports.Num(), FlippedViewports.GetData())
512   Иначе
514     Вызывает VulkanRHI::vkCmdSetViewport(CommandBuffer.GetHandle(), 0, FlippedViewports.Num(), FlippedViewports.GetData())
517   Записывает в CommandBuffer.CurrentViewports значение Viewports
518   Записывает в CommandBuffer.bHasViewport значение true
521 Объявляет — const bool bNeedsUpdateScissor = !CommandBuffer.bHasScissor || Scissors.Num() != CommandBuffer.CurrentScissors.Num() || (FMemory::Memcmp((const void*)CommandBuffer.CurrentScissors.GetData(), (const void*)Scissors.GetData(), Scissors.Num() * sizeof(VkRect2D)) != 0);
523 Если (bNeedsUpdateScissor)
525   Если (bHasEXTExtendedDynamicState1)
527     Вызывает VulkanRHI::vkCmdSetScissorWithCountEXT(CommandBuffer.GetHandle(), Scissors.Num(), Scissors.GetData())
529   Иначе
531     Вызывает VulkanRHI::vkCmdSetScissor(CommandBuffer.GetHandle(), 0, Scissors.Num(), Scissors.GetData())
534   Записывает в CommandBuffer.CurrentScissors значение Scissors
535   Записывает в CommandBuffer.bHasScissor значение true
538 Объявляет — const bool bNeedsUpdateStencil = !CommandBuffer.bHasStencilRef || (CommandBuffer.CurrentStencilRef != StencilRef);
539 Если (bNeedsUpdateStencil)
541   Вызывает VulkanRHI::vkCmdSetStencilReference(CommandBuffer.GetHandle(), VK_STENCIL_FRONT_AND_BACK, StencilRef)
542   Записывает в CommandBuffer.CurrentStencilRef значение StencilRef
543   Записывает в CommandBuffer.bHasStencilRef значение true
546 Объявляет — const bool bForceUpdate = CommandBuffer.bNeedsFullDynamicStateUpdate;
547 Объявляет — FGfxPipelineDesc* LastDynamicStateUpdate = CommandBuffer.LastDynamicStateUpdate;
548 Объявляет — const FGfxPipelineDesc& NewDynamicState = CurrentPipeline->Desc;
549 Объявляет — const bool bHasMeshShader = (CurrentPipeline->GetVulkanShader(SF_Mesh) != nullptr);
550 Объявляет — const bool bHasGeometryShader = (CurrentPipeline->GetVulkanShader(SF_Geometry) != nullptr);
553 Если (bForceUpdate)
555   Вызывает CommandBuffer.SetUnusedGraphicsDynamicStates()
559 Операция — #define VULKAN_DYNAMIC_STATE_COMPARE(Name) (LastDynamicStateUpdate->Name != NewDynamicState.Name)
560 Операция — #define VULKAN_DYNAMIC_STATE_COMPARE1(Name, ...) VULKAN_DYNAMIC_STATE_COMPARE(Name)
561 Операция — #define VULKAN_DYNAMIC_STATE_COMPARE2(Name, ...) VULKAN_DYNAMIC_STATE_COMPARE(Name) __VA_OPT__( || VULKAN_DYNAMIC_STATE_COMPARE1(__VA_ARGS__))
562 Операция — #define VULKAN_DYNAMIC_STATE_COMPARE3(Name, ...) VULKAN_DYNAMIC_STATE_COMPARE(Name) __VA_OPT__( || VULKAN_DYNAMIC_STATE_COMPARE2(__VA_ARGS__))
564 Операция — #define VULKAN_DYNAMIC_STATE_UPDATE(Name) LastDynamicStateUpdate->Name = NewDynamicState.Name;
565 Операция — #define VULKAN_DYNAMIC_STATE_UPDATE1(Name, ...) VULKAN_DYNAMIC_STATE_UPDATE(Name)
566 Операция — #define VULKAN_DYNAMIC_STATE_UPDATE2(Name, ...) VULKAN_DYNAMIC_STATE_UPDATE(Name) __VA_OPT__( VULKAN_DYNAMIC_STATE_UPDATE1(__VA_ARGS__))
567 Операция — #define VULKAN_DYNAMIC_STATE_UPDATE3(Name, ...) VULKAN_DYNAMIC_STATE_UPDATE(Name) __VA_OPT__( VULKAN_DYNAMIC_STATE_UPDATE2(__VA_ARGS__))
569 Операция — #define VULKAN_DYNAMIC_STATE_BLOCK_START(...) if (bForceUpdate || VULKAN_DYNAMIC_STATE_COMPARE3(__VA_ARGS__)) { VULKAN_DYNAMIC_STATE_UPDATE3(__VA_ARGS__)
570 Операция — #define VULKAN_DYNAMIC_STATE_BLOCK_END() }
574 Если (bHasEXTExtendedDynamicState1)
576   Вызывает check(LastDynamicStateUpdate)
578   Если (!bHasMeshShader)
581     Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(Topology)
582     Вызывает VulkanRHI::vkCmdSetPrimitiveTopologyEXT(CommandBuffer.GetHandle(), (VkPrimitiveTopology)NewDynamicState.Topology)
583     Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
585   Иначе
588     Записывает в LastDynamicStateUpdate->Topology значение VK_PRIMITIVE_TOPOLOGY_MAX_ENUM
592   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(Rasterizer.CullMode)
593   Вызывает VulkanRHI::vkCmdSetCullModeEXT(CommandBuffer.GetHandle(), (VkCullModeFlags)NewDynamicState.Rasterizer.CullMode)
594   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
597   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.bStencilTestEnable)
598   Вызывает VulkanRHI::vkCmdSetStencilTestEnableEXT(CommandBuffer.GetHandle(), NewDynamicState.DepthStencil.bStencilTestEnable ? VK_TRUE : VK_FALSE)
599   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
602   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.FrontFailOp, DepthStencil.FrontPassOp, DepthStencil.FrontDepthFailOp, DepthStencil.FrontCompareOp)
603   Вызывает VulkanRHI::vkCmdSetStencilOpEXT( CommandBuffer.GetHandle(), VK_STENCIL_FACE_FRONT_BIT, (VkStencilOp)NewDynamicState.DepthStencil.FrontFailOp, (VkStencilOp)NewDynamicState.DepthStencil.FrontPassOp, (VkStencilOp)NewDynamicState.DepthStencil.FrontDepthFailOp, (VkCompareOp)NewDynamicState.DepthStencil.FrontCompareOp )
611   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
614   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.BackFailOp, DepthStencil.BackPassOp, DepthStencil.BackDepthFailOp, DepthStencil.BackCompareOp)
615   Вызывает VulkanRHI::vkCmdSetStencilOpEXT( CommandBuffer.GetHandle(), VK_STENCIL_FACE_BACK_BIT, (VkStencilOp)NewDynamicState.DepthStencil.BackFailOp, (VkStencilOp)NewDynamicState.DepthStencil.BackPassOp, (VkStencilOp)NewDynamicState.DepthStencil.BackDepthFailOp, (VkCompareOp)NewDynamicState.DepthStencil.BackCompareOp )
623   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
626   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.DepthCompareOp)
627   Вызывает VulkanRHI::vkCmdSetDepthCompareOpEXT(CommandBuffer.GetHandle(), (VkCompareOp)NewDynamicState.DepthStencil.DepthCompareOp)
628   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
631   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.bDepthTestEnable)
632   Вызывает VulkanRHI::vkCmdSetDepthTestEnableEXT(CommandBuffer.GetHandle(), NewDynamicState.DepthStencil.bDepthTestEnable ? VK_TRUE : VK_FALSE)
633   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
636   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.bDepthBoundsTestEnable)
637   Вызывает VulkanRHI::vkCmdSetDepthBoundsTestEnableEXT(CommandBuffer.GetHandle(), NewDynamicState.DepthStencil.bDepthBoundsTestEnable ? VK_TRUE : VK_FALSE)
638   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
641   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.bDepthWriteEnable)
642   Вызывает VulkanRHI::vkCmdSetDepthWriteEnableEXT(CommandBuffer.GetHandle(), NewDynamicState.DepthStencil.bDepthWriteEnable ? VK_TRUE : VK_FALSE)
643   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
646 Если (bHasEXTExtendedDynamicState2)
650   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(Rasterizer.DepthBiasConstantFactor, Rasterizer.DepthBiasSlopeScale)
651   Объявляет — constexpr float depthBiasClamp = 0.0f;
652   Вызывает VulkanRHI::vkCmdSetDepthBiasEnableEXT(CommandBuffer.GetHandle(), (NewDynamicState.Rasterizer.DepthBiasConstantFactor != 0.0f) ? VK_TRUE : VK_FALSE)
653   Вызывает VulkanRHI::vkCmdSetDepthBias(CommandBuffer.GetHandle(), NewDynamicState.Rasterizer.DepthBiasConstantFactor, depthBiasClamp, NewDynamicState.Rasterizer.DepthBiasSlopeScale)
654   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
657 Если (bHasEXTExtendedDynamicState3)
660   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(Rasterizer.PolygonMode)
661   Вызывает VulkanRHI::vkCmdSetPolygonModeEXT(CommandBuffer.GetHandle(), (VkPolygonMode)NewDynamicState.Rasterizer.PolygonMode)
662   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
665   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(RasterizationSamples)
666   Объявляет — const VkSampleCountFlagBits RasterizationSamples = (VkSampleCountFlagBits)FMath::Max<uint16>(1u, NewDynamicState.RasterizationSamples);
667   Вызывает VulkanRHI::vkCmdSetRasterizationSamplesEXT(CommandBuffer.GetHandle(), RasterizationSamples)
668   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
671   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(UseAlphaToCoverage)
672   Вызывает VulkanRHI::vkCmdSetAlphaToCoverageEnableEXT(CommandBuffer.GetHandle(), NewDynamicState.UseAlphaToCoverage ? VK_TRUE : VK_FALSE)
673   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
678   Если (bForceUpdate || (LastDynamicStateUpdate->ShaderKeyShared != NewDynamicState.ShaderKeyShared) || (LastDynamicStateUpdate->ColorAttachmentStates != NewDynamicState.ColorAttachmentStates))
682     Если (NewDynamicState.ColorAttachmentStates.Num())
684       Вызывает check(NewDynamicState.ColorAttachmentStates.Num() <= MaxSimultaneousRenderTargets)
686       Объявляет — VkBool32 BlendEnabled[MaxSimultaneousRenderTargets];
687       Объявляет — VkColorBlendEquationEXT ColorBlendEquation[MaxSimultaneousRenderTargets];
688       Объявляет — VkColorComponentFlags ColorWriteMask[MaxSimultaneousRenderTargets];
689       Объявляет — uint32 TargetWriteMask = 0xffffffff;
690       Если (const FVulkanShader* PixelShader = CurrentPipeline->GetVulkanShader(SF_Pixel))
692         Записывает в TargetWriteMask значение PixelShader->GetCodeHeader().InOutMask
694       Цикл — for (int32 Index = 0; Index < NewDynamicState.ColorAttachmentStates.Num(); ++Index)
696         Объявляет — const FGfxPipelineDesc::FBlendAttachment& BlendAttachment = NewDynamicState.ColorAttachmentStates[Index];
698         Записывает в BlendEnabled[Index] значение BlendAttachment.bBlend ? VK_TRUE : VK_FALSE
700         Записывает в ColorBlendEquation[Index].colorBlendOp значение (VkBlendOp)BlendAttachment.ColorBlendOp
701         Записывает в ColorBlendEquation[Index].srcColorBlendFactor значение (VkBlendFactor)BlendAttachment.SrcColorBlendFactor
702         Записывает в ColorBlendEquation[Index].dstColorBlendFactor значение (VkBlendFactor)BlendAttachment.DstColorBlendFactor
703         Записывает в ColorBlendEquation[Index].alphaBlendOp значение (VkBlendOp)BlendAttachment.AlphaBlendOp
704         Записывает в ColorBlendEquation[Index].srcAlphaBlendFactor значение (VkBlendFactor)BlendAttachment.SrcAlphaBlendFactor
705         Записывает в ColorBlendEquation[Index].dstAlphaBlendFactor значение (VkBlendFactor)BlendAttachment.DstAlphaBlendFactor
707         Записывает в ColorWriteMask[Index] значение (VkColorComponentFlags)BlendAttachment.ColorWriteMask
708         Если (0 == (TargetWriteMask & 1))
710           Записывает в ColorWriteMask[Index] значение 0
712         Обновляет TargetWriteMask операцией >>= с 1
715       Вызывает VulkanRHI::vkCmdSetColorBlendEnableEXT( CommandBuffer.GetHandle(), 0, NewDynamicState.ColorAttachmentStates.Num(), BlendEnabled)
720       Вызывает VulkanRHI::vkCmdSetColorBlendEquationEXT( CommandBuffer.GetHandle(), 0, NewDynamicState.ColorAttachmentStates.Num(), ColorBlendEquation)
725       Вызывает VulkanRHI::vkCmdSetColorWriteMaskEXT( CommandBuffer.GetHandle(), 0, NewDynamicState.ColorAttachmentStates.Num(), ColorWriteMask)
731     Записывает в LastDynamicStateUpdate->ShaderKeyShared значение NewDynamicState.ShaderKeyShared
732     Записывает в LastDynamicStateUpdate->ColorAttachmentStates значение NewDynamicState.ColorAttachmentStates
736 Если (bHasEXTVertexInputDynamicState)
738   Записывает в bDirtyDynamicVertexInput значение bDirtyDynamicVertexInput || bForceUpdate
740   Если (bDirtyDynamicVertexInput || (LastDynamicStateUpdate->VertexAttributes != NewDynamicState.VertexAttributes) || (LastDynamicStateUpdate->VertexBindings != NewDynamicState.VertexBindings))
744     Если (!bHasMeshShader)
746       Объявляет — TArray<VkVertexInputBindingDescription2EXT, TInlineAllocator<32>> BindingDescription;
747       Перебор — for (const FGfxPipelineDesc::FVertexBinding& SourceBinding : NewDynamicState.VertexBindings)
749         Объявляет — VkVertexInputBindingDescription2EXT& Binding = BindingDescription.AddZeroed_GetRef();
750         Записывает в Binding.sType значение VK_STRUCTURE_TYPE_VERTEX_INPUT_BINDING_DESCRIPTION_2_EXT
751         Вызывает SourceBinding.WriteInto(Binding)
754       Объявляет — TArray<VkVertexInputAttributeDescription2EXT, TInlineAllocator<32>> AttributeDescription;
755       Перебор — for (const FGfxPipelineDesc::FVertexAttribute& SourceAttr : NewDynamicState.VertexAttributes)
757         Объявляет — VkVertexInputAttributeDescription2EXT& Attr = AttributeDescription.AddZeroed_GetRef();
758         Записывает в Attr.sType значение VK_STRUCTURE_TYPE_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_2_EXT
759         Вызывает SourceAttr.WriteInto(Attr)
762       Вызывает VulkanRHI::vkCmdSetVertexInputEXT(CommandBuffer.GetHandle(), BindingDescription.Num(), BindingDescription.GetData(), AttributeDescription.Num(), AttributeDescription.GetData())
766       Записывает в LastDynamicStateUpdate->VertexAttributes значение NewDynamicState.VertexAttributes
767       Записывает в LastDynamicStateUpdate->VertexBindings значение NewDynamicState.VertexBindings
768       Записывает в bDirtyDynamicVertexInput значение false
773   Если (bHasMeshShader || bHasGeometryShader)
775     Записывает в bDirtyDynamicVertexInput значение true
779 Если (Device.SupportsShaderObjects())
781   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.FrontCompareMask)
782   Вызывает VulkanRHI::vkCmdSetStencilCompareMask(CommandBuffer.GetHandle(), VK_STENCIL_FACE_FRONT_BIT, NewDynamicState.DepthStencil.FrontCompareMask)
783   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
785   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.BackCompareMask)
786   Вызывает VulkanRHI::vkCmdSetStencilCompareMask(CommandBuffer.GetHandle(), VK_STENCIL_FACE_BACK_BIT, NewDynamicState.DepthStencil.BackCompareMask)
787   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
789   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.FrontWriteMask)
790   Вызывает VulkanRHI::vkCmdSetStencilWriteMask(CommandBuffer.GetHandle(), VK_STENCIL_FACE_FRONT_BIT, NewDynamicState.DepthStencil.FrontWriteMask)
791   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
793   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(DepthStencil.BackWriteMask)
794   Вызывает VulkanRHI::vkCmdSetStencilWriteMask(CommandBuffer.GetHandle(), VK_STENCIL_FACE_BACK_BIT, NewDynamicState.DepthStencil.BackWriteMask)
795   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
797   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_START(ShadingRate, RenderTargets.bHasFragmentDensityAttachment, Combiner)
799   Если (GRHISupportsPipelineVariableRateShading && (GRHIVariableRateShadingImageDataType == VRSImage_Palette))
801     Объявляет — const bool bNewUsingVariableRateShading = (NewDynamicState.ShadingRate != EVRSShadingRate::VRSSR_1x1) || (NewDynamicState.RenderTargets.bHasFragmentDensityAttachment && NewDynamicState.Combiner != EVRSRateCombiner::VRSRB_Passthrough);
804     Если (bNewUsingVariableRateShading)
806       Объявляет — extern VkFragmentShadingRateCombinerOpKHR GetFragmentCombinerOp(EVRSRateCombiner RateCombiner);
808       Объявляет — const VkExtent2D FragmentSize = Device.GetBestMatchedFragmentSize(NewDynamicState.ShadingRate);
809       Объявляет — VkFragmentShadingRateCombinerOpKHR CombinerOps[2] = { GetFragmentCombinerOp(NewDynamicState.Combiner), VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MAX_KHR // @todo: This needs to be specified too. };
814       Вызывает VulkanRHI::vkCmdSetFragmentShadingRateKHR(CommandBuffer.GetHandle(), &FragmentSize, CombinerOps)
816     Иначе
818       Объявляет — const VkExtent2D FragmentSize = { 1, 1 };
819       Объявляет — const VkFragmentShadingRateCombinerOpKHR CombinerOps[] = { VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR , VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR };
820       Вызывает VulkanRHI::vkCmdSetFragmentShadingRateKHR(CommandBuffer.GetHandle(), &FragmentSize, CombinerOps)
823   Иначе
823     Если (bForceUpdate && Device.GetOptionalExtensionProperties().FragmentShadingRateFeatures.pipelineFragmentShadingRate)
825       Объявляет — const VkExtent2D FragmentSize = { 1, 1 };
826       Объявляет — const VkFragmentShadingRateCombinerOpKHR CombinerOps[] = { VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR , VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR };
827       Вызывает VulkanRHI::vkCmdSetFragmentShadingRateKHR(CommandBuffer.GetHandle(), &FragmentSize, CombinerOps)
830   Вызывает VULKAN_DYNAMIC_STATE_BLOCK_END()
833 Операция — #undef VULKAN_DYNAMIC_STATE_COMPARE
834 Операция — #undef VULKAN_DYNAMIC_STATE_UPDATE
835 Операция — #undef VULKAN_DYNAMIC_STATE_BLOCK_START
836 Операция — #undef VULKAN_DYNAMIC_STATE_BLOCK_END
838 Записывает в CommandBuffer.bNeedsFullDynamicStateUpdate значение false
```

<a id="sym-1599202"></a>

## FVulkanPendingGfxState::UpdateInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 841 · function

```
void FVulkanPendingGfxState::UpdateInputAttachments(FVulkanCommandListContext & Context)
```

AST с фрагментами · строки 841–914

```
843 Объявляет — const FVulkanShader* PixelShader = CurrentPipeline->GetVulkanShader(SF_Pixel);
844 Если (PixelShader)
846   Объявляет — const bool bHasDynamicRendering = Device.GetOptionalExtensions().HasKHRDynamicRendering;
847   Объявляет — const FVulkanShaderHeader& Header = PixelShader->GetCodeHeader();
848   Объявляет — const TArray<FVulkanShaderHeader::FInputAttachmentInfo>& InputAttachmentData = Header.InputAttachmentInfos;
850   Объявляет — auto GetDynamicRenderingInfo = [&Context]() { FVulkanDynamicRenderingInfo* DynamicRenderingInfo = Context.CurrentDynamicRenderingInfo; if (!DynamicRenderingInfo && Context.GetParallelRenderPassInfo()) { DynamicRenderingInfo = Context.GetParallelRenderPassInfo()->DynamicRenderingInfo.Get(); } checkf(DynamicRenderingInfo, TEXT("Missing DynamicRenderingInfo fo input attachments!")); return DynamicRenderingInfo; };
861   Цикл — for (int32 Index = 0; Index < InputAttachmentData.Num(); ++Index)
863     Объявляет — const FVulkanShaderHeader::FInputAttachmentInfo& AttachmentData = InputAttachmentData[Index];
865     Выбор ветви — switch (AttachmentData.Type)
867       Ветка FVulkanShaderHeader::EAttachmentType::Color0
868       Ветка FVulkanShaderHeader::EAttachmentType::Color1
869       Ветка FVulkanShaderHeader::EAttachmentType::Color2
870       Ветка FVulkanShaderHeader::EAttachmentType::Color3
871       Ветка FVulkanShaderHeader::EAttachmentType::Color4
872       Ветка FVulkanShaderHeader::EAttachmentType::Color5
873       Ветка FVulkanShaderHeader::EAttachmentType::Color6
874       Ветка FVulkanShaderHeader::EAttachmentType::Color7
876         Объявляет — const int32 ColorIndex = static_cast<int32>(AttachmentData.Type) - (int32)FVulkanShaderHeader::EAttachmentType::Color0;
877         Объявляет — const FVulkanView* ColorView = nullptr;
878         Если (bHasDynamicRendering)
880           Записывает в ColorView значение GetDynamicRenderingInfo()->ColorAttachmentViews[ColorIndex]
882         Иначе
884           Вызывает check((ColorIndex >= 0) && (ColorIndex < (int32)Context.GetCurrentFramebuffer()->GetNumColorAttachments()))
885           Записывает в ColorView значение Context.GetCurrentFramebuffer()->AttachmentTextureViews[ColorIndex]
888         Вызывает checkf(ColorView, TEXT("Missing view pointer for color attachment %d."), ColorIndex)
889         Вызывает CurrentState->SetInputAttachment(ShaderStage::Pixel, AttachmentData.BindingIndex, ColorView->GetTextureView(), VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL)
891         Выходит из ближайшего цикла или switch — break;
892       Ветка FVulkanShaderHeader::EAttachmentType::Depth
894         Объявляет — const FVulkanView::FTextureView* PartialDepthView = nullptr;
895         Если (bHasDynamicRendering)
897           Объявляет — FVulkanDynamicRenderingInfo* DynamicRenderingInfo = GetDynamicRenderingInfo();
898           Вызывает checkf(DynamicRenderingInfo->PartialDepthAttachmentView, TEXT("Missing PartialDepthAttachmentView for input attachments!"))
899           Записывает в PartialDepthView значение &DynamicRenderingInfo->PartialDepthAttachmentView->GetTextureView()
901         Иначе
903           Записывает в PartialDepthView значение &Context.GetCurrentFramebuffer()->GetPartialDepthTextureView()
906         Вызывает CurrentState->SetInputAttachment(ShaderStage::Pixel, AttachmentData.BindingIndex, *PartialDepthView, VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL)
908         Выходит из ближайшего цикла или switch — break;
909       Ветка default
910         Вызывает checkf(0, TEXT("Unknown attachment type %d."), (int32)AttachmentData.Type)
```

<a id="sym-1599203"></a>

## FVulkanPendingGfxState::UpdateInputAttachments::__anone7c6f90d0102

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 850 · function

```
FVulkanPendingGfxState::UpdateInputAttachments::__anone7c6f90d0102()
```

Лямбда AST · строки 850–859

```
850 Захват лямбды — [&Context]
852 Объявляет — FVulkanDynamicRenderingInfo* DynamicRenderingInfo = Context.CurrentDynamicRenderingInfo;
853 Если (!DynamicRenderingInfo && Context.GetParallelRenderPassInfo())
855   Записывает в DynamicRenderingInfo значение Context.GetParallelRenderPassInfo()->DynamicRenderingInfo.Get()
857 Вызывает checkf(DynamicRenderingInfo, TEXT("Missing DynamicRenderingInfo fo input attachments!"))
858 Возвращает DynamicRenderingInfo
```

<a id="sym-1599204"></a>

## FVulkanGenericDescriptorPool::FVulkanGenericDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 948 · function

```
FVulkanGenericDescriptorPool::FVulkanGenericDescriptorPool(FVulkanDevice * InDevice,uint32 InMaxDescriptorSets,const float PoolSizesRatio[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

AST · строки 948–980

```
949 Инициализирует — : Device(InDevice) , MaxDescriptorSets(InMaxDescriptorSets) , DescriptorPool(VK_NULL_HANDLE)
953 Объявляет — VkDescriptorPoolSize Types[VK_DESCRIPTOR_TYPE_RANGE_SIZE];
954 Вызывает FMemory::Memzero(Types)
956 Цикл — for (uint32 i = 0; i < VK_DESCRIPTOR_TYPE_RANGE_SIZE; ++i)
958   Объявляет — VkDescriptorType DescriptorType = static_cast<VkDescriptorType>(VK_DESCRIPTOR_TYPE_BEGIN_RANGE + i);
960   Объявляет — float MinSize = FMath::Max(DefaultPoolSizes[i]*InMaxDescriptorSets, 4.0f);
961   Записывает в PoolSizes[i] значение (uint32)FMath::Max(PoolSizesRatio[i]*InMaxDescriptorSets, MinSize)
963   Записывает в Types[i].type значение DescriptorType
964   Записывает в Types[i].descriptorCount значение PoolSizes[i]
967 Объявляет — VkDescriptorPoolCreateInfo PoolInfo;
968 Вызывает ZeroVulkanStruct(PoolInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO)
969 Записывает в PoolInfo.poolSizeCount значение VK_DESCRIPTOR_TYPE_RANGE_SIZE
970 Записывает в PoolInfo.pPoolSizes значение Types
971 Записывает в PoolInfo.maxSets значение MaxDescriptorSets
973 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
974   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanVkCreateDescriptorPool)
976 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateDescriptorPool(Device->GetHandle(), &PoolInfo, VULKAN_CPU_ALLOCATOR, &DescriptorPool))
978 Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumDescSetsTotal, MaxDescriptorSets)
979 Вызывает INC_DWORD_STAT(STAT_VulkanNumDescPools)
```

<a id="sym-1599205"></a>

## FVulkanGenericDescriptorPool::~FVulkanGenericDescriptorPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 982 · function

```
FVulkanGenericDescriptorPool::~FVulkanGenericDescriptorPool()
```

AST · строки 982–991

```
984 Если (DescriptorPool != VK_NULL_HANDLE)
986   Вызывает DEC_DWORD_STAT_BY(STAT_VulkanNumDescSetsTotal, MaxDescriptorSets)
987   Вызывает DEC_DWORD_STAT(STAT_VulkanNumDescPools)
989   Вызывает VulkanRHI::vkDestroyDescriptorPool(Device->GetHandle(), DescriptorPool, VULKAN_CPU_ALLOCATOR)
```

<a id="sym-1599206"></a>

## FVulkanGenericDescriptorPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 993 · function

```
void FVulkanGenericDescriptorPool::Reset()
```

AST · строки 993–997

```
995 Вызывает check(DescriptorPool != VK_NULL_HANDLE)
996 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkResetDescriptorPool(Device->GetHandle(), DescriptorPool, 0))
```

<a id="sym-1599207"></a>

## FVulkanGenericDescriptorPool::AllocateDescriptorSet

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 999 · function

```
bool FVulkanGenericDescriptorPool::AllocateDescriptorSet(VkDescriptorSetLayout Layout,VkDescriptorSet & OutSet)
```

AST · строки 999–1010

```
1001 Вызывает check(DescriptorPool != VK_NULL_HANDLE)
1003 Объявляет — VkDescriptorSetAllocateInfo DescriptorSetAllocateInfo;
1004 Вызывает ZeroVulkanStruct(DescriptorSetAllocateInfo, VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO)
1005 Записывает в DescriptorSetAllocateInfo.descriptorPool значение DescriptorPool
1006 Записывает в DescriptorSetAllocateInfo.descriptorSetCount значение 1
1007 Записывает в DescriptorSetAllocateInfo.pSetLayouts значение &Layout
1009 Возвращает (VK_SUCCESS == VulkanRHI::vkAllocateDescriptorSets(Device->GetHandle(), &DescriptorSetAllocateInfo, &OutSet))
```

<a id="sym-1599208"></a>

## FVulkanDescriptorSetCache::FVulkanDescriptorSetCache

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1012 · function

```
FVulkanDescriptorSetCache::FVulkanDescriptorSetCache(FVulkanDevice * InDevice)
```

AST · строки 1012–1018

```
1013 Инициализирует — : Device(InDevice) , PoolAllocRatio(0.0f)
1016 Объявляет — constexpr uint32 ProbePoolMaxNumSets = 128;
1017 Вызывает CachedPools.Add(MakeUnique<FCachedPool>(Device, ProbePoolMaxNumSets, DefaultPoolSizes))
```

<a id="sym-1599209"></a>

## FVulkanDescriptorSetCache::~FVulkanDescriptorSetCache

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1020 · function

```
FVulkanDescriptorSetCache::~FVulkanDescriptorSetCache()
```

AST · строки 1020–1022

```
1021 Пустое тело функции.
```

<a id="sym-1599210"></a>

## FVulkanDescriptorSetCache::UpdateAllocRatio

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1024 · function

```
void FVulkanDescriptorSetCache::UpdateAllocRatio()
```

AST · строки 1024–1028

```
1026 Объявляет — const float FilterParam = ((PoolAllocRatio > 0.0f) ? 2.0f : 0.0f);
1027 Записывает в PoolAllocRatio значение (PoolAllocRatio * FilterParam + CachedPools[0]->CalcAllocRatio()) / (FilterParam + 1.0f)
```

<a id="sym-1599211"></a>

## FVulkanDescriptorSetCache::AddCachedPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1030 · function

```
void FVulkanDescriptorSetCache::AddCachedPool()
```

AST · строки 1030–1056

```
1032 Вызывает check(PoolAllocRatio > 0.0f)
1033 Объявляет — const uint32 MaxDescriptorSets = FMath::RoundFromZero(GDSetCacheTargetSetsPerPool / PoolAllocRatio);
1034 Если (FreePool)
1036   Объявляет — constexpr float MinErrorTolerance = -0.10f;
1037   Объявляет — constexpr float MaxErrorTolerance = 0.50f;
1038   Объявляет — const float Error = ((static_cast<float>(FreePool->GetMaxDescriptorSets()) - static_cast<float>(MaxDescriptorSets)) / static_cast<float>(MaxDescriptorSets));
1039   Если ((Error >= MinErrorTolerance) && (Error <= MaxErrorTolerance))
1041     Вызывает FreePool->Reset()
1042     Вызывает CachedPools.EmplaceAt(0, MoveTemp(FreePool))
1043     Завершает вызов без значения
1047   Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanDescriptorSetCache::AddCachedPool() MaxDescriptorSets Delta/Err: %f. Tolerance: [%f..%f].", Error, MinErrorTolerance, MaxErrorTolerance)
1048   Вызывает FreePool.Reset()
1052 Объявляет — float PoolSizesRatio[VK_DESCRIPTOR_TYPE_RANGE_SIZE];
1053 Вызывает CachedPools[0]->CalcPoolSizesRatio(PoolSizesRatio)
1055 Вызывает CachedPools.EmplaceAt(0, MakeUnique<FCachedPool>(Device, MaxDescriptorSets, PoolSizesRatio))
```

<a id="sym-1599212"></a>

## FVulkanDescriptorSetCache::GetDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1058 · function

```
void FVulkanDescriptorSetCache::GetDescriptorSets(const FVulkanDSetsKey & DSetsKey,const FVulkanDescriptorSetsLayout & SetsLayout,TArray<FVulkanDescriptorSetWriter> & DSWriters,VkDescriptorSet * OutSets)
```

AST · строки 1058–1079

```
1061 Вызывает check(CachedPools.Num() > 0)
1063 Цикл — for (int32 Index = 0; (Index < GDSetCacheMaxPoolLookups) && (Index < CachedPools.Num()); ++Index)
1065   Если (CachedPools[Index]->FindDescriptorSets(DSetsKey, OutSets))
1067     Завершает вызов без значения
1071 Объявляет — bool bFirstTime = true;
1072 Цикл с условием — while (!CachedPools[0]->CreateDescriptorSets(DSetsKey, SetsLayout, DSWriters, OutSets))
1074   Вызывает checkf(bFirstTime, TEXT("FATAL! Failed to create descriptor sets from new pool!"))
1075   Записывает в bFirstTime значение false
1076   Вызывает UpdateAllocRatio()
1077   Вызывает AddCachedPool()
```

<a id="sym-1599213"></a>

## FVulkanDescriptorSetCache::GC

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1081 · function

```
void FVulkanDescriptorSetCache::GC()
```

AST · строки 1081–1094

```
1084 Цикл с условием — while ((CachedPools.Num() > GDSetCacheMaxPoolLookups) && CachedPools.Last()->CanGC())
1086   Объявляет — const uint32 RemoveIndex = (CachedPools.Num() - 1);
1087   Если (FreePool)
1089     Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanDescriptorSetCache::GC() Free Pool is not empty! Too small r.Vulkan.DSetCacheTargetSetsPerPool?")
1091   Записывает в FreePool значение MoveTemp(CachedPools[RemoveIndex])
1092   Вызывает CachedPools.RemoveAt(RemoveIndex, EAllowShrinking::No)
```

<a id="sym-1599214"></a>

## FVulkanDescriptorSetCache::FCachedPool::FCachedPool

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1099 · function

```
FVulkanDescriptorSetCache::FCachedPool::FCachedPool(FVulkanDevice * InDevice,uint32 InMaxDescriptorSets,const float PoolSizes[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

Границы Ctags · строки 1099–1105

```
1104 Вызывает FMemory::Memzero(PoolSizesStatistic, sizeof(PoolSizesStatistic))
```

<a id="sym-1599215"></a>

## FVulkanDescriptorSetCache::FCachedPool::FindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1107 · function

```
bool FVulkanDescriptorSetCache::FCachedPool::FindDescriptorSets(const FVulkanDSetsKey & DSetsKey,VkDescriptorSet * OutSets)
```

Границы Ctags · строки 1107–1119

```
1109 Объявляет — FSetsEntry* SetsEntry = SetsCache.Find(DSetsKey);
1110 Если (!SetsEntry)
1112   Возвращает false
1115 Вызывает FMemory::Memcpy(OutSets, &SetsEntry->Sets, sizeof(VkDescriptorSet) * SetsEntry->NumSets)
1116 Записывает в RecentFrame значение GFrameNumberRenderThread
1118 Возвращает true
```

<a id="sym-1599216"></a>

## FVulkanDescriptorSetCache::FCachedPool::CreateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1121 · function

```
bool FVulkanDescriptorSetCache::FCachedPool::CreateDescriptorSets(const FVulkanDSetsKey & DSetsKey,const FVulkanDescriptorSetsLayout & SetsLayout,TArray<FVulkanDescriptorSetWriter> & DSWriters,VkDescriptorSet * OutSets)
```

Границы Ctags · строки 1121–1178

```
1127 Объявляет — FSetsEntry NewSetEntry{};
1129 Записывает в NewSetEntry.NumSets значение DSWriters.Num()
1130 Вызывает check(NewSetEntry.NumSets <= NewSetEntry.Sets.Num())
1131 Вызывает check(SetsLayout.GetHandles().Num() <= NewSetEntry.NumSets)
1133 Цикл — for (int32 Index = 0; Index < NewSetEntry.NumSets; ++Index)
1135   Объявляет — FVulkanDescriptorSetWriter& DSWriter = DSWriters[Index];
1136   Если (DSWriter.GetNumWrites() == 0)
1138     Записывает в NewSetEntry.Sets[Index] значение VK_NULL_HANDLE
1139     Переходит к следующей итерации — continue;
1141   Если (VkDescriptorSet* FoundSet = SetCache.Find(DSWriter.GetKey()))
1143     Записывает в NewSetEntry.Sets[Index] значение *FoundSet
1144     Переходит к следующей итерации — continue;
1147   Если ((SetCache.Num() == SetCapacity) || !Pool.AllocateDescriptorSet(SetsLayout.GetHandles()[Index], NewSetEntry.Sets[Index]))
1150     Возвращает false
1152   Вызывает SetCache.Emplace(DSWriter.GetKey().CopyDeep(), NewSetEntry.Sets[Index])
1154   Вызывает DSWriter.SetDescriptorSet(NewSetEntry.Sets[Index])
1155   Вызывает DSWriter.CheckAllWritten()
1157   Цикл — for (int32 i = 0; i < VK_DESCRIPTOR_TYPE_RANGE_SIZE; ++i)
1159     Объявляет — VkDescriptorType DescriptorType = static_cast<VkDescriptorType>(VK_DESCRIPTOR_TYPE_BEGIN_RANGE + i);
1160     Обновляет PoolSizesStatistic[i] операцией += с SetsLayout.GetTypesUsed(DescriptorType)
1163   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1164     Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumUpdateDescriptors, DSWriter.GetNumWrites())
1165     Вызывает INC_DWORD_STAT(STAT_VulkanNumDescSets)
1166     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanVkUpdateDS)
1168   Вызывает VulkanRHI::vkUpdateDescriptorSets(Pool.GetDevice()->GetHandle(), DSWriter.GetNumWrites(), DSWriter.GetWriteDescriptors(), 0, nullptr)
1172 Вызывает SetsCache.Emplace(DSetsKey.CopyDeep(), MoveTemp(NewSetEntry))
1174 Вызывает FMemory::Memcpy(OutSets, &NewSetEntry.Sets, sizeof(VkDescriptorSet) * NewSetEntry.NumSets)
1175 Записывает в RecentFrame значение GFrameNumberRenderThread
1177 Возвращает true
```

<a id="sym-1599217"></a>

## FVulkanDescriptorSetCache::FCachedPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1180 · function

```
void FVulkanDescriptorSetCache::FCachedPool::Reset()
```

Границы Ctags · строки 1180–1186

```
1182 Вызывает Pool.Reset()
1183 Вызывает SetsCache.Reset()
1184 Вызывает SetCache.Reset()
1185 Вызывает FMemory::Memzero(PoolSizesStatistic, sizeof(PoolSizesStatistic))
```

<a id="sym-1599218"></a>

## FVulkanDescriptorSetCache::FCachedPool::CanGC

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1188 · function

```
bool FVulkanDescriptorSetCache::FCachedPool::CanGC() const
```

Границы Ctags · строки 1188–1191

```
1190 Возвращает ((int32)(GFrameNumberRenderThread - RecentFrame) > GVulkanNumFramesToWaitForResourceDelete)
```

<a id="sym-1599219"></a>

## FVulkanDescriptorSetCache::FCachedPool::CalcAllocRatio

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1193 · function

```
float FVulkanDescriptorSetCache::FCachedPool::CalcAllocRatio() const
```

Границы Ctags · строки 1193–1202

```
1195 Объявляет — float AllocRatio = (static_cast<float>(SetCache.Num()) / static_cast<float>(Pool.GetMaxDescriptorSets()));
1196 Если (AllocRatio < MinAllocRatio)
1198   Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanDescriptorSetCache::FCachedPool::CalcAllocRatio() Pool Allocation Ratio is too low: %f. Using: %f.", AllocRatio, MinAllocRatio)
1199   Записывает в AllocRatio значение MinAllocRatio
1201 Возвращает AllocRatio
```

<a id="sym-1599220"></a>

## FVulkanDescriptorSetCache::FCachedPool::CalcPoolSizesRatio

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1204 · function

```
void FVulkanDescriptorSetCache::FCachedPool::CalcPoolSizesRatio(float PoolSizesRatio[VK_DESCRIPTOR_TYPE_RANGE_SIZE])
```

Границы Ctags · строки 1204–1211

```
1206 Объявляет — int32 NumSets = FMath::Max(SetCache.Num(), 1);
1207 Цикл — for (uint32 i = 0; i < VK_DESCRIPTOR_TYPE_RANGE_SIZE; ++i)
1209   Записывает в PoolSizesRatio[i] значение PoolSizesStatistic[i]/(float)NumSets
```

<a id="sym-1599221"></a>

## FVulkanPendingGfxState::SetGfxPipeline

Source/Runtime/VulkanRHI/Private/VulkanPendingState.cpp, строка 1213 · function

```
bool FVulkanPendingGfxState::SetGfxPipeline(FVulkanGraphicsPipelineState * InGfxPipeline,bool bForceReset)
```

AST · строки 1213–1242

```
1215 Объявляет — bool bChanged = bForceReset;
1217 Если (InGfxPipeline != CurrentPipeline)
1219   Записывает в CurrentPipeline значение InGfxPipeline
1220   Объявляет — FVulkanGraphicsPipelineDescriptorState** Found = PipelineStates.Find(InGfxPipeline);
1221   Если (Found)
1223     Записывает в CurrentState значение *Found
1224     Вызывает check(CurrentState->GfxPipeline == InGfxPipeline)
1226   Иначе
1228     Записывает в CurrentState значение new FVulkanGraphicsPipelineDescriptorState(Device, InGfxPipeline)
1229     Вызывает PipelineStates.Add(CurrentPipeline, CurrentState)
1232   Записывает в PrimitiveType значение InGfxPipeline->PrimitiveType
1233   Записывает в bChanged значение true
1236 Если (bChanged || bForceReset)
1238   Вызывает CurrentState->Reset()
1241 Возвращает bChanged
```

<a id="sym-1599222"></a>

## FVulkanPendingComputeState::FVulkanPendingComputeState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 23 · function

```
FVulkanPendingComputeState::FVulkanPendingComputeState(FVulkanDevice & InDevice)
```

AST · строки 23–26

```
24 Инициализирует — : Device(InDevice)
25 Пустое тело функции.
```

<a id="sym-1599223"></a>

## FVulkanPendingComputeState::~FVulkanPendingComputeState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 28 · prototype

```
FVulkanPendingComputeState::~FVulkanPendingComputeState()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599196)

<a id="sym-1599224"></a>

## FVulkanPendingComputeState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 30 · function

```
void FVulkanPendingComputeState::Reset()
```

AST · строки 30–34

```
32 Записывает в CurrentPipeline значение nullptr
33 Записывает в CurrentState значение nullptr
```

<a id="sym-1599225"></a>

## FVulkanPendingComputeState::SetComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 36 · function

```
void FVulkanPendingComputeState::SetComputePipeline(FVulkanComputePipeline * InComputePipeline)
```

AST · строки 36–55

```
38 Если (InComputePipeline != CurrentPipeline)
40   Записывает в CurrentPipeline значение InComputePipeline
41   Объявляет — FVulkanComputePipelineDescriptorState** Found = PipelineStates.Find(InComputePipeline);
42   Если (Found)
44     Записывает в CurrentState значение *Found
45     Вызывает check(CurrentState->ComputePipeline == InComputePipeline)
47   Иначе
49     Записывает в CurrentState значение new FVulkanComputePipelineDescriptorState(Device, InComputePipeline)
50     Вызывает PipelineStates.Add(CurrentPipeline, CurrentState)
53   Вызывает CurrentState->Reset()
```

<a id="sym-1599226"></a>

## FVulkanPendingComputeState::PrepareForDispatch

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 57 · prototype

```
void FVulkanPendingComputeState::PrepareForDispatch(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599197)

<a id="sym-1599227"></a>

## FVulkanPendingComputeState::GetCurrentShader

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 59 · function

```
const FVulkanComputeShader * FVulkanPendingComputeState::GetCurrentShader() const
```

AST · строки 59–62

```
61 Возвращает CurrentPipeline ? ResourceCast(CurrentPipeline->GetComputeShader()) : nullptr
```

<a id="sym-1599228"></a>

## FVulkanPendingComputeState::GetUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 64 · function

```
FVulkanPackedUniformBufferState & FVulkanPendingComputeState::GetUniformBuffers(uint8 Stage)
```

Возвращает результат CurrentState->GetUniformBuffers с аргументами Stage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает CurrentState->GetUniformBuffers(Stage)
```

<a id="sym-1599229"></a>

## FVulkanPendingComputeState::SetSamplerStateForUBResource

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 69 · function

```
void FVulkanPendingComputeState::SetSamplerStateForUBResource(uint32 DescriptorSet,uint32 BindingIndex,FVulkanSamplerState * Sampler)
```

Передаёт управление CurrentState->SetSamplerState с аргументами DescriptorSet, BindingIndex, Sampler. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает CurrentState->SetSamplerState(DescriptorSet, BindingIndex, Sampler)
```

<a id="sym-1599230"></a>

## FVulkanPendingComputeState::NotifyDeletedPipeline

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 74 · function

```
void FVulkanPendingComputeState::NotifyDeletedPipeline(FVulkanComputePipeline * Pipeline)
```

Передаёт управление PipelineStates.Remove с аргументами Pipeline. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает PipelineStates.Remove(Pipeline)
```

<a id="sym-1599231"></a>

## FVulkanPendingComputeState::GetCurrentState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 79 · function

```
FVulkanComputePipelineDescriptorState & FVulkanPendingComputeState::GetCurrentState()
```

Границы Ctags · строки 79–82

```
81 Возвращает *CurrentState
```

<a id="sym-1599232"></a>

## FVulkanPendingGfxState::FVulkanPendingGfxState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 99 · function

```
FVulkanPendingGfxState::FVulkanPendingGfxState(FVulkanDevice & InDevice)
```

AST · строки 99–103

```
100 Инициализирует — : Device(InDevice)
102 Вызывает Reset()
```

<a id="sym-1599233"></a>

## FVulkanPendingGfxState::~FVulkanPendingGfxState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 105 · prototype

```
FVulkanPendingGfxState::~FVulkanPendingGfxState()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599198)

<a id="sym-1599234"></a>

## FVulkanPendingGfxState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 107 · function

```
void FVulkanPendingGfxState::Reset()
```

AST · строки 107–123

```
109 Вызывает Viewports.SetNumZeroed(1)
110 Вызывает Scissors.SetNumZeroed(1)
111 Записывает в StencilRef значение 0
112 Записывает в bScissorEnable значение false
114 Записывает в CurrentPipeline значение nullptr
115 Записывает в CurrentState значение nullptr
116 Записывает в bDirtyVertexStreams значение true
117 Записывает в bDirtyDynamicVertexInput значение true
119 Записывает в PrimitiveType значение PT_Num
```

<a id="sym-1599235"></a>

## FVulkanPendingGfxState::GetCurrentShaderKey

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 125 · function

```
const uint64 FVulkanPendingGfxState::GetCurrentShaderKey(EShaderFrequency Frequency) const
```

AST · строки 125–128

```
127 Возвращает (CurrentPipeline ? CurrentPipeline->GetShaderKey(Frequency) : 0)
```

<a id="sym-1599236"></a>

## FVulkanPendingGfxState::GetCurrentShaderKey

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 130 · function

```
const uint64 FVulkanPendingGfxState::GetCurrentShaderKey(ShaderStage::EStage Stage) const
```

AST · строки 130–133

```
132 Возвращает GetCurrentShaderKey(ShaderStage::GetFrequencyForGfxStage(Stage))
```

<a id="sym-1599237"></a>

## FVulkanPendingGfxState::GetCurrentShader

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 135 · function

```
const FVulkanShader * FVulkanPendingGfxState::GetCurrentShader(EShaderFrequency Frequency) const
```

AST · строки 135–138

```
137 Возвращает (CurrentPipeline ? CurrentPipeline->GetVulkanShader(Frequency) : nullptr)
```

<a id="sym-1599238"></a>

## FVulkanPendingGfxState::SetViewport

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 140 · function

```
void FVulkanPendingGfxState::SetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 140–161

```
142 Вызывает Viewports.SetNumZeroed(1)
144 Записывает в Viewports[0].x значение MinX
145 Записывает в Viewports[0].y значение MinY
146 Записывает в Viewports[0].width значение MaxX - MinX
147 Записывает в Viewports[0].height значение MaxY - MinY
148 Записывает в Viewports[0].minDepth значение MinZ
149 Если (MinZ == MaxZ)
152   Записывает в Viewports[0].maxDepth значение MinZ + 1.0f
154 Иначе
156   Записывает в Viewports[0].maxDepth значение MaxZ
159 Вызывает SetScissorRect((uint32)MinX, (uint32)MinY, (uint32)(MaxX - MinX), (uint32)(MaxY - MinY))
160 Записывает в bScissorEnable значение false
```

<a id="sym-1599239"></a>

## FVulkanPendingGfxState::SetMultiViewport

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 163 · function

```
void FVulkanPendingGfxState::SetMultiViewport(const TArrayView<VkViewport> & InViewports)
```

AST · строки 163–177

```
165 Записывает в Viewports значение InViewports
168 Вызывает Scissors.SetNumZeroed(Viewports.Num())
169 Цикл — for (int32 Idx = 0; Idx < Scissors.Num(); ++Idx)
171   Записывает в Scissors[Idx].offset.x значение Viewports[Idx].x
172   Записывает в Scissors[Idx].offset.y значение Viewports[Idx].y
173   Записывает в Scissors[Idx].extent.width значение Viewports[Idx].width
174   Записывает в Scissors[Idx].extent.height значение Viewports[Idx].height
176 Записывает в bScissorEnable значение true
```

<a id="sym-1599240"></a>

## FVulkanPendingGfxState::SetScissor

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 179 · function

```
void FVulkanPendingGfxState::SetScissor(bool bInEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 179–192

```
181 Если (bInEnable)
183   Вызывает SetScissorRect(MinX, MinY, MaxX - MinX, MaxY - MinY)
185 Иначе
187   Вызывает checkf(Viewports.Num() > 0, TEXT("At least one Viewport is expected to be configured."))
188   Вызывает SetScissorRect(Viewports[0].x, Viewports[0].y, Viewports[0].width, Viewports[0].height)
191 Записывает в bScissorEnable значение bInEnable
```

<a id="sym-1599241"></a>

## FVulkanPendingGfxState::SetScissorRect

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 194 · function

```
void FVulkanPendingGfxState::SetScissorRect(uint32 MinX,uint32 MinY,uint32 Width,uint32 Height)
```

AST · строки 194–202

```
196 Вызывает Scissors.SetNumZeroed(1)
198 Записывает в Scissors[0].offset.x значение MinX
199 Записывает в Scissors[0].offset.y значение MinY
200 Записывает в Scissors[0].extent.width значение Width
201 Записывает в Scissors[0].extent.height значение Height
```

<a id="sym-1599242"></a>

## FVulkanPendingGfxState::SetStreamSource

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 204 · function

```
void FVulkanPendingGfxState::SetStreamSource(uint32 StreamIndex,VkBuffer VertexBuffer,uint32 Offset)
```

AST · строки 204–209

```
206 Записывает в PendingStreams[StreamIndex].Stream значение VertexBuffer
207 Записывает в PendingStreams[StreamIndex].BufferOffset значение Offset
208 Записывает в bDirtyVertexStreams значение true
```

<a id="sym-1599243"></a>

## FVulkanPendingGfxState::Bind

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 211 · function

```
void FVulkanPendingGfxState::Bind(FVulkanCommandBuffer & CommandBuffer)
```

Передаёт управление CurrentPipeline->Bind с аргументами CommandBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает CurrentPipeline->Bind(CommandBuffer)
```

<a id="sym-1599244"></a>

## FVulkanPendingGfxState::GetUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 216 · function

```
FVulkanPackedUniformBufferState & FVulkanPendingGfxState::GetUniformBuffers(uint8 Stage)
```

Возвращает результат CurrentState->GetUniformBuffers с аргументами Stage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–219

```
218 Возвращает CurrentState->GetUniformBuffers(Stage)
```

<a id="sym-1599245"></a>

## FVulkanPendingGfxState::PrepareForDraw

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 221 · prototype

```
void FVulkanPendingGfxState::PrepareForDraw(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599199)

<a id="sym-1599246"></a>

## FVulkanPendingGfxState::SetGfxPipeline

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 223 · prototype

```
bool FVulkanPendingGfxState::SetGfxPipeline(FVulkanGraphicsPipelineState * InGfxPipeline,bool bForceReset)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599221)

<a id="sym-1599247"></a>

## FVulkanPendingGfxState::UpdateDynamicStates

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 225 · prototype

```
void FVulkanPendingGfxState::UpdateDynamicStates(FVulkanCommandBuffer & CommandBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599201)

<a id="sym-1599248"></a>

## FVulkanPendingGfxState::SetStencilRef

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 227 · function

```
void FVulkanPendingGfxState::SetStencilRef(uint32 InStencilRef)
```

AST · строки 227–233

```
229 Если (InStencilRef != StencilRef)
231   Записывает в StencilRef значение InStencilRef
```

<a id="sym-1599249"></a>

## FVulkanPendingGfxState::NotifyDeletedPipeline

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 235 · function

```
void FVulkanPendingGfxState::NotifyDeletedPipeline(FVulkanGraphicsPipelineState * Pipeline)
```

Передаёт управление PipelineStates.Remove с аргументами Pipeline. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает PipelineStates.Remove(Pipeline)
```

<a id="sym-1599250"></a>

## FVulkanPendingGfxState::GetCurrentState

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 240 · function

```
FVulkanGraphicsPipelineDescriptorState & FVulkanPendingGfxState::GetCurrentState()
```

Границы Ctags · строки 240–243

```
242 Возвращает *CurrentState
```

<a id="sym-1599251"></a>

## FVulkanPendingGfxState::FVertexStream::FVertexStream

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 262 · function

```
FVulkanPendingGfxState::FVertexStream::FVertexStream()
```

AST · строки 262–266

```
262 Инициализирует — : Stream(VK_NULL_HANDLE), BufferOffset(0)
265 Пустое тело функции.
```

<a id="sym-1599252"></a>

## FVulkanPendingGfxState::UpdateInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanPendingState.h, строка 275 · prototype

```
void FVulkanPendingGfxState::UpdateInputAttachments(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599202)

<a id="sym-1599253"></a>

## GetShaderHash

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 186 · function

```
FShaderHash GetShaderHash(TRHIType * RHIShader)
```

AST · строки 186–198

```
188 Если (RHIShader)
190   Объявляет — const TVulkanType* VulkanShader = ResourceCast<TRHIType>(RHIShader);
191   Объявляет — const FVulkanShader* Shader = static_cast<const FVulkanShader*>(VulkanShader);
192   Вызывает check(Shader)
193   Возвращает Shader->GetCodeHeader().CodeHash
196 Объявляет — FShaderHash Dummy;
197 Возвращает Dummy
```

<a id="sym-1599254"></a>

## GetShaderHashForStage

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 200 · function

```
FShaderHash GetShaderHashForStage(const FGraphicsPipelineStateInitializer & PSOInitializer,ShaderStage::EStage Stage)
```

AST · строки 200–218

```
202 Выбор ветви — switch (Stage)
204   Ветка ShaderStage::Vertex
204     Возвращает GetShaderHash<FRHIVertexShader, FVulkanVertexShader>(PSOInitializer.BoundShaderState.VertexShaderRHI)
205   Ветка ShaderStage::Pixel
205     Возвращает GetShaderHash<FRHIPixelShader, FVulkanPixelShader>(PSOInitializer.BoundShaderState.PixelShaderRHI)
206   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
207     Ветка ShaderStage::Mesh
207       Возвращает GetShaderHash<FRHIMeshShader, FVulkanMeshShader>(PSOInitializer.BoundShaderState.GetMeshShader())
208     Ветка ShaderStage::Task
208       Возвращает GetShaderHash<FRHIAmplificationShader, FVulkanTaskShader>(PSOInitializer.BoundShaderState.GetAmplificationShader())
210   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
211     Ветка ShaderStage::Geometry
211       Возвращает GetShaderHash<FRHIGeometryShader, FVulkanGeometryShader>(PSOInitializer.BoundShaderState.GetGeometryShader())
213   Ветка default
213     Вызывает check(0)
213     Выходит из ближайшего цикла или switch — break;
216 Объявляет — FShaderHash Dummy;
217 Возвращает Dummy
```

<a id="sym-1599255"></a>

## FVulkanPipeline::FVulkanPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 220 · function

```
FVulkanPipeline::FVulkanPipeline(FVulkanDevice * InDevice)
```

AST · строки 220–228

```
221 Инициализирует — : Device(InDevice) , Pipeline(VK_NULL_HANDLE) , Layout(nullptr)
225 Ветка препроцессора — #if !UE_BUILD_SHIPPING
226   Операция — SPipelineCount++
```

<a id="sym-1599256"></a>

## FVulkanPipeline::~FVulkanPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 230 · function

```
FVulkanPipeline::~FVulkanPipeline()
```

AST · строки 230–241

```
232 Ветка препроцессора — #if !UE_BUILD_SHIPPING
233   Операция — SPipelineCount--
235 Если (Pipeline != VK_NULL_HANDLE)
237   Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Pipeline, Pipeline)
238   Записывает в Pipeline значение VK_NULL_HANDLE
```

<a id="sym-1599257"></a>

## FVulkanComputePipeline::FVulkanComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 243 · function

```
FVulkanComputePipeline::FVulkanComputePipeline(FVulkanDevice * InDevice,const FComputePipelineStateInitializer & Initializer)
```

AST · строки 243–250

```
244 Инициализирует — : FVulkanPipeline(InDevice) , FRHIComputePipelineState(Initializer.ComputeShader) , bUsesBindless(ResourceCast(Initializer.ComputeShader)->UsesBindless()) , SpecializationConstants(Initializer.SpecializationConstants)
249 Вызывает INC_DWORD_STAT(STAT_VulkanNumComputePSOs)
```

<a id="sym-1599258"></a>

## FVulkanComputePipeline::~FVulkanComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 252 · function

```
FVulkanComputePipeline::~FVulkanComputePipeline()
```

AST · строки 252–256

```
254 Вызывает Device->NotifyDeletedComputePipeline(this)
255 Вызывает DEC_DWORD_STAT(STAT_VulkanNumComputePSOs)
```

<a id="sym-1599259"></a>

## FVulkanGraphicsPipelineState::~FVulkanGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 258 · function

```
FVulkanGraphicsPipelineState::~FVulkanGraphicsPipelineState()
```

AST · строки 258–274

```
260 Ветка препроцессора — #if !UE_BUILD_SHIPPING
261   Операция — SGraphicsRHICount--
263 Вызывает DEC_DWORD_STAT(STAT_VulkanNumGraphicsPSOs)
265 Вызывает Device->PipelineStateCache->NotifyDeletedGraphicsPSO(this)
267 Цикл — for (int ShaderStageIndex = 0; ShaderStageIndex < ShaderStage::NumGraphicsStages; ShaderStageIndex++)
269   Если (VulkanShaders[ShaderStageIndex] != nullptr)
271     Вызывает VulkanShaders[ShaderStageIndex]->Release()
```

<a id="sym-1599260"></a>

## FVulkanGraphicsPipelineState::GetOrCreateShaderModules

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 276 · function

```
void FVulkanGraphicsPipelineState::GetOrCreateShaderModules(TRefCountPtr<FVulkanShaderModule> (& ShaderModulesOUT)[ShaderStage::NumGraphicsStages],FVulkanShader * const * Shaders)
```

AST · строки 276–287

```
278 Цикл — for (int32 Index = 0; Index < ShaderStage::NumGraphicsStages; ++Index)
280   Вызывает check(!ShaderModulesOUT[Index].IsValid())
281   Объявляет — FVulkanShader* Shader = Shaders[Index];
282   Если (Shader)
284     Записывает в ShaderModulesOUT[Index] значение Shader->GetOrCreateHandle(Desc, Layout, Layout->GetDescriptorSetLayoutHash())
```

<a id="sym-1599261"></a>

## FVulkanGraphicsPipelineState::GetPatchedSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 289 · function

```
FVulkanShader::FSpirvCode FVulkanGraphicsPipelineState::GetPatchedSpirvCode(FVulkanShader * Shader)
```

AST · строки 289–293

```
291 Вызывает check(Shader)
292 Возвращает Shader->GetPatchedSpirvCode(Desc, Layout)
```

<a id="sym-1599262"></a>

## FVulkanGraphicsPipelineState::PurgeShaderModules

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 295 · function

```
void FVulkanGraphicsPipelineState::PurgeShaderModules(FVulkanShader * const * Shaders)
```

AST · строки 295–305

```
297 Цикл — for (int32 Index = 0; Index < ShaderStage::NumGraphicsStages; ++Index)
299   Объявляет — FVulkanShader* Shader = Shaders[Index];
300   Если (Shader)
302     Вызывает Shader->PurgeShaderModules()
```

<a id="sym-1599263"></a>

## FVulkanPipelineStateCacheManager::FVulkanPipelineStateCacheManager

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 307 · function

```
FVulkanPipelineStateCacheManager::FVulkanPipelineStateCacheManager(FVulkanDevice * InDevice)
```

AST · строки 307–330

```
308 Инициализирует — : Device(InDevice) , bEvictImmediately(false) , bPrecompilingCacheLoadedFromFile(false)
312 Записывает в bUseLRU значение (int32)CVarEnableLRU.GetValueOnAnyThread() != 0
313 Записывает в LRUUsedPipelineMax значение CVarLRUPipelineCapacity.GetValueOnAnyThread()
315 Если (InDevice->SupportsGraphicPipelineLibraries())
317   Вызывает CreateVertexInputLibraries()
318   Вызывает CreateEmptyFragmentStageLibrary()
321 Объявляет — constexpr uint32 SpecializationConstantSize = sizeof(uint32);
322 Цикл — for (uint32 MapEntryIndex = 0; MapEntryIndex < MaxNumSpecializationConstants; ++MapEntryIndex)
324   Записывает в SpecializationMapEntries[MapEntryIndex] значение { .constantID = MapEntryIndex, .offset = MapEntryIndex * SpecializationConstantSize, .size = SpecializationConstantSize }
```

<a id="sym-1599264"></a>

## FVulkanPipelineStateCacheManager::~FVulkanPipelineStateCacheManager

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 333 · function

```
FVulkanPipelineStateCacheManager::~FVulkanPipelineStateCacheManager()
```

AST · строки 333–392

```
335 Если (OnShaderPipelineCacheOpenedDelegate.IsValid())
337   Вызывает FShaderPipelineCache::GetCacheOpenedDelegate().Remove(OnShaderPipelineCacheOpenedDelegate)
340 Если (OnShaderPipelineCachePrecompilationCompleteDelegate.IsValid())
342   Вызывает FShaderPipelineCache::GetPrecompilationCompleteDelegate().Remove(OnShaderPipelineCachePrecompilationCompleteDelegate)
344 Вызывает DestroyCache()
347 Если (VertexInputPipelineLibraryVS)
349   Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), VertexInputPipelineLibraryVS, VULKAN_CPU_ALLOCATOR)
350   Записывает в VertexInputPipelineLibraryVS значение VK_NULL_HANDLE
352 Если (VertexInputPipelineLibraryMS)
354   Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), VertexInputPipelineLibraryMS, VULKAN_CPU_ALLOCATOR)
355   Записывает в VertexInputPipelineLibraryMS значение VK_NULL_HANDLE
357 Если (EmptyFragmentStageLibrary)
359   Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), EmptyFragmentStageLibrary, VULKAN_CPU_ALLOCATOR)
360   Записывает в EmptyFragmentStageLibrary значение VK_NULL_HANDLE
362 Перебор — for (auto& Pair : FragmentOutputStatePipelineLibraries)
364   Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), Pair.Value, VULKAN_CPU_ALLOCATOR)
366 Вызывает FragmentOutputStatePipelineLibraries.Empty()
369 Перебор — for (auto& Pair : LayoutMap)
371   Операция — delete Pair.Value
373 Перебор — for (auto& Pair : DSetLayoutMap)
375   Вызывает VulkanRHI::vkDestroyDescriptorSetLayout(Device->GetHandle(), Pair.Value.Handle, VULKAN_CPU_ALLOCATOR)
380 Объявляет — FScopedPipelineCache PipelineCacheExclusive = GlobalPSOCache.Get(EPipelineCacheAccess::Exclusive);
381 Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), PipelineCacheExclusive.Get(), VULKAN_CPU_ALLOCATOR)
385 Объявляет — FScopedPipelineCache PipelineCacheExclusive = CurrentPrecompilingPSOCache.Get(EPipelineCacheAccess::Exclusive);
386 Если (PipelineCacheExclusive.Get() != VK_NULL_HANDLE)
389   Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), PipelineCacheExclusive.Get(), VULKAN_CPU_ALLOCATOR)
```

<a id="sym-1599265"></a>

## FVulkanPipelineStateCacheManager::Load

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 394 · function

```
bool FVulkanPipelineStateCacheManager::Load(const TArray<FString> & CacheFilenames,FPipelineCache & Cache)
```

AST · строки 394–539

```
396 Объявляет — FScopedPipelineCache PipelineCacheExclusive = Cache.Get(EPipelineCacheAccess::Exclusive);
398 Объявляет — bool bResult = false;
400 Перебор — for (const FString& CacheFilename : CacheFilenames)
402   Объявляет — double BeginTime = FPlatformTime::Seconds();
403   Объявляет — FString BinaryCacheFilename = FVulkanPlatform::CreatePSOBinaryCacheFilename(Device, CacheFilename);
404   Объявляет — FString BinaryCacheLoadingFilename = BinaryCacheFilename + TEXT(".temp");
406   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
407   Если (PlatformFile.FileExists(*BinaryCacheLoadingFilename))
409     Вызывает PlatformFile.DeleteFile(*BinaryCacheLoadingFilename)
412   Если (!PlatformFile.FileExists(*BinaryCacheFilename))
414     Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanPipelineStateCacheManager: Binary pipeline cache '%ls' not found.", *BinaryCacheFilename)
415     Переходит к следующей итерации — continue;
417   Если (!PlatformFile.MoveFile(*BinaryCacheLoadingFilename, *BinaryCacheFilename))
419     Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanPipelineStateCacheManager: Failed to rename '%ls' to '%ls' before load. Skipping.", *BinaryCacheFilename, *BinaryCacheLoadingFilename)
420     Переходит к следующей итерации — continue;
423   Объявляет — TArray<uint8> DeviceCache;
424   Если (FFileHelper::LoadFileToArray(DeviceCache, *BinaryCacheLoadingFilename, FILEREAD_Silent))
426     Если (FVulkanPlatform::PSOBinaryCacheMatches(Device, DeviceCache))
428       Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
429       Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
430       Записывает в PipelineCacheInfo.initialDataSize значение DeviceCache.Num()
431       Записывает в PipelineCacheInfo.pInitialData значение DeviceCache.GetData()
433       Объявляет — VkResult LoadResult = VK_SUCCESS;
434       Если (PipelineCacheExclusive.Get() == VK_NULL_HANDLE)
436         Записывает в LoadResult значение VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheExclusive.Get())
438         Если (LoadResult != VK_SUCCESS && !ensure(PipelineCacheExclusive.Get() == VK_NULL_HANDLE))
440           Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanPipelineStateCacheManager: received cache after error.")
441           Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), PipelineCacheExclusive.Get(), VULKAN_CPU_ALLOCATOR)
442           Записывает в PipelineCacheExclusive.Get() значение VK_NULL_HANDLE
445       Иначе
449         Объявляет — VkPipelineCache TempPipelineCache = VK_NULL_HANDLE;
450         Записывает в LoadResult значение VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &TempPipelineCache)
451         Если (LoadResult == VK_SUCCESS)
454           Записывает в LoadResult значение VulkanRHI::vkMergePipelineCaches(Device->GetHandle(), PipelineCacheExclusive.Get(), 1, &TempPipelineCache)
456         Если (TempPipelineCache != VK_NULL_HANDLE)
458           Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), TempPipelineCache, VULKAN_CPU_ALLOCATOR)
462       Если (LoadResult == VK_SUCCESS)
465         Если (!PlatformFile.MoveFile(*BinaryCacheFilename, *BinaryCacheLoadingFilename))
468           Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanPipelineStateCacheManager: Failed to rename back to '%ls' after successful load. '%ls' will be removed.", *BinaryCacheFilename, *BinaryCacheLoadingFilename)
470         Объявляет — double EndTime = FPlatformTime::Seconds();
471         Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanPipelineStateCacheManager: Loaded binary pipeline cache %ls in %.3f seconds", *BinaryCacheFilename, (float)(EndTime - BeginTime))
472         Записывает в bResult значение true
474       Иначе
476         Вызывает UE_LOGF(LogVulkanRHI, Warning, "FVulkanPipelineStateCacheManager: failed to load pipeline cache %ls (VkResult=%d).", *BinaryCacheFilename, (int32)LoadResult)
479     Иначе
481       Вызывает UE_LOGF(LogVulkanRHI, Error, "FVulkanPipelineStateCacheManager: Mismatched binary pipeline cache %ls.", *BinaryCacheFilename)
484   Иначе
486     Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanPipelineStateCacheManager: Binary pipeline cache '%ls' could not be loaded.", *BinaryCacheLoadingFilename)
490   Вызывает PlatformFile.DeleteFile(*BinaryCacheLoadingFilename)
494 Если (CVarEnableLRU.GetValueOnAnyThread() != 0)
496   Перебор — for (const FString& CacheFilename : CacheFilenames)
498     Объявляет — double BeginTime = FPlatformTime::Seconds();
499     Объявляет — FString LruCacheFilename = FVulkanPlatform::CreatePSOBinaryCacheFilename(Device, CacheFilename);
500     Обновляет LruCacheFilename операцией += с TEXT(".lru")
501     Вызывает LruCacheFilename.ReplaceInline(TEXT("TempScanVulkanPSO_"), TEXT("VulkanPSO_"))
503     Объявляет — TArray<uint8> MemFile;
504     Если (FFileHelper::LoadFileToArray(MemFile, *LruCacheFilename, FILEREAD_Silent))
506       Объявляет — FMemoryReader Ar(MemFile);
508       Объявляет — FVulkanLRUCacheFile File;
509       Объявляет — bool Valid = File.Load(Ar);
510       Если (!Valid)
512         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to load lru pipeline cache '%ls'", *LruCacheFilename)
513         Записывает в bResult значение false
516       Цикл — for (int32 Index = 0; Index < File.PipelineSizes.Num(); ++Index)
518         Вызывает LRU2SizeList.Add(File.PipelineSizes[Index].ShaderHash, File.PipelineSizes[Index])
520       Вызывает UE_LOGF(LogVulkanRHI, Display, "Loaded %d LRU size entries for '%ls'", File.PipelineSizes.Num(), *LruCacheFilename)
522     Иначе
524       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to load lru pipeline cache '%ls'", *LruCacheFilename)
525       Записывает в bResult значение false
531 Если (PipelineCacheExclusive.Get() == VK_NULL_HANDLE)
533   Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
534   Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
535   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheExclusive.Get()))
538 Возвращает bResult
```

<a id="sym-1599266"></a>

## FVulkanPipelineStateCacheManager::InitAndLoad

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 541 · function

```
void FVulkanPipelineStateCacheManager::InitAndLoad(const TArray<FString> & CacheFilenames)
```

AST · строки 541–586

```
544 Записывает в CompiledPSOCacheTopFolderPath значение FVulkanPlatform::GetCompiledPSOCacheTopFolderPath()
547 Если (FParse::Param(FCommandLine::Get(), TEXT("ClearVulkanBinaryProgramCache")) || FParse::Param(FCommandLine::Get(), TEXT("clearPSODriverCache")))
550   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager: Clearing pipeline cache on disk")
551   Перебор — for (const FString& CacheFilename : CacheFilenames)
553     Объявляет — FString BinaryCacheFilename = FVulkanPlatform::CreatePSOBinaryCacheFilename(Device, CacheFilename);
554     Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*BinaryCacheFilename)
556   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteDirectoryRecursively(*CompiledPSOCacheTopFolderPath)
559 Если (GEnablePipelineCacheLoadCvar.GetValueOnAnyThread() == 0)
561   Вызывает UE_LOGF(LogVulkanRHI, Display, "Not loading pipeline cache per r.Vulkan.PipelineCacheLoad=0")
563 Иначе
565   Если (!FPipelineFileCacheManager::IsPipelineFileCacheEnabled())
569     Вызывает Load(CacheFilenames, GlobalPSOCache)
574   Записывает в OnShaderPipelineCacheOpenedDelegate значение FShaderPipelineCache::GetCacheOpenedDelegate().AddRaw(this, &FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened)
575   Записывает в OnShaderPipelineCachePrecompilationCompleteDelegate значение FShaderPipelineCache::GetPrecompilationCompleteDelegate().AddRaw(this, &FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete)
578 Объявляет — FScopedPipelineCache PipelineCacheExclusive = GlobalPSOCache.Get(EPipelineCacheAccess::Exclusive);
580 Если (PipelineCacheExclusive.Get() == VK_NULL_HANDLE)
582   Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
583   Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
584   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheExclusive.Get()))
```

<a id="sym-1599267"></a>

## FVulkanPipelineStateCacheManager::Save

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 588 · function

```
void FVulkanPipelineStateCacheManager::Save(const FString & CacheFilename)
```

AST · строки 588–596

```
590 Если (!FPipelineFileCacheManager::IsPipelineFileCacheEnabled())
592   Вызывает SavePSOCache(CacheFilename, GlobalPSOCache)
```

<a id="sym-1599268"></a>

## FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 612 · function

```
void FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

AST · строки 612–685

```
615 Если (CompiledPSOCaches.Contains(VersionGuid))
617   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened attempts to load a cache that was already loaded before %ls %ls", *Name, *VersionGuid.ToString())
618   Завершает вызов без значения
621 Записывает в CurrentPrecompilingPSOCacheGuid значение VersionGuid
623 Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened %ls %d %ls", *Name, Count, *VersionGuid.ToString())
625 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
627 Объявляет — const VkPhysicalDeviceProperties& DeviceProperties = Device->GetDeviceProperties();
628 Объявляет — FString BinaryCacheAppendage = FString::Printf(TEXT(".%x.%x"), DeviceProperties.vendorID, DeviceProperties.deviceID);
630 Записывает в CompiledPSOCacheFolderName значение CompiledPSOCacheTopFolderPath / TEXT("VulkanPSO_") + VersionGuid.ToString() + BinaryCacheAppendage
631 Объявляет — FString TempName = CompiledPSOCacheTopFolderPath / TEXT("TempScanVulkanPSO_") + VersionGuid.ToString() + BinaryCacheAppendage;
634 Объявляет — FScopedPipelineCache PipelineCacheExclusive = CurrentPrecompilingPSOCache.Get(EPipelineCacheAccess::Exclusive);
635 Вызывает checkf(PipelineCacheExclusive.Get() == VK_NULL_HANDLE, TEXT("Trying to open more than one shader pipeline cache"))
637 Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
638 Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
639 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheExclusive.Get()))
642 Если (PlatformFile.FileExists(*CompiledPSOCacheFolderName))
645   Вызывает PlatformFile.DeleteFile(*TempName)
646   Вызывает PlatformFile.MoveFile(*TempName, *CompiledPSOCacheFolderName)
648   Объявляет — TArray<FString> CacheFilenames;
649   Вызывает CacheFilenames.Add(TempName)
652   Если (Load(CacheFilenames, CurrentPrecompilingPSOCache))
654     Записывает в bPrecompilingCacheLoadedFromFile значение true
655     Вызывает PlatformFile.MoveFile(*CompiledPSOCacheFolderName, *TempName)
657     Если (CVarPipelineLRUCacheEvictBinary.GetValueOnAnyThread())
659       Записывает в bEvictImmediately значение true
662   Иначе
664     Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager: PSO cache failed to load, deleting file: %ls", *CompiledPSOCacheFolderName)
665     Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*CompiledPSOCacheFolderName)
668 Иначе
670   Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager: %ls does not exist.", *CompiledPSOCacheFolderName)
675 Если (!bPrecompilingCacheLoadedFromFile || (bEvictImmediately && CVarPipelineLRUCacheEvictBinaryPreloadScreen.GetValueOnAnyThread()))
677   Вызывает ShaderCachePrecompileContext.SetPrecompilationIsSlowTask()
678   Ветка препроцессора — #if PLATFORM_ANDROID
679     Если (GNumRemoteProgramCompileServices)
681       Вызывает FVulkanAndroidPlatform::StartRemoteCompileServices(GNumRemoteProgramCompileServices)
```

<a id="sym-1599269"></a>

## FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 687 · function

```
void FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

AST · строки 687–721

```
689 Вызывает UE_LOGF(LogVulkanRHI, Log, "FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete")
691 Ветка препроцессора — #if PLATFORM_ANDROID
692   Если (FVulkanAndroidPlatform::AreRemoteCompileServicesActive())
694     Вызывает FVulkanAndroidPlatform::StopRemoteCompileServices()
698 Записывает в bEvictImmediately значение false
699 Если (!bPrecompilingCacheLoadedFromFile)
702   Вызывает SavePSOCache(CompiledPSOCacheFolderName, CurrentPrecompilingPSOCache)
705 Если (!CompiledPSOCaches.Contains(CurrentPrecompilingPSOCacheGuid))
707   Вызывает CompiledPSOCaches.Add(CurrentPrecompilingPSOCacheGuid)
710   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanPSOCacheMerge)
711   Объявляет — FScopedPipelineCache GlobalPipelineCacheExclusive = GlobalPSOCache.Get(EPipelineCacheAccess::Exclusive);
712   Объявляет — FScopedPipelineCache CurrentPipelineCacheExclusive = CurrentPrecompilingPSOCache.Get(EPipelineCacheAccess::Exclusive);
713   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMergePipelineCaches(Device->GetHandle(), GlobalPipelineCacheExclusive.Get(), 1, &CurrentPipelineCacheExclusive.Get()))
714   Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), CurrentPipelineCacheExclusive.Get(), VULKAN_CPU_ALLOCATOR)
716   Записывает в CurrentPipelineCacheExclusive.Get() значение VK_NULL_HANDLE
719 Записывает в bPrecompilingCacheLoadedFromFile значение false
720 Записывает в CurrentPrecompilingPSOCacheGuid значение FGuid()
```

<a id="sym-1599270"></a>

## FVulkanPipelineStateCacheManager::SavePSOCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 723 · function

```
void FVulkanPipelineStateCacheManager::SavePSOCache(const FString & CacheFilename,FPipelineCache & Cache)
```

AST · строки 723–791

```
725 Объявляет — FScopedPipelineCache PipelineCacheExclusive = Cache.Get(EPipelineCacheAccess::Exclusive);
726 Объявляет — FScopeLock Lock1(&GraphicsPSOLockedCS);
727 Объявляет — FScopeLock Lock2(&LRUCS);
731 Объявляет — size_t Size = 0;
732 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), PipelineCacheExclusive.Get(), &Size, nullptr))
734 Если (Size >= 16 + VK_UUID_SIZE)
736   Объявляет — TArray<uint8> DeviceCache;
737   Вызывает DeviceCache.AddUninitialized(Size)
738   Объявляет — VkResult Result = VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), PipelineCacheExclusive.Get(), &Size, DeviceCache.GetData());
739   Если (Result == VK_SUCCESS)
741     Объявляет — FString BinaryCacheFilename = FVulkanPlatform::CreatePSOBinaryCacheFilename(Device, CacheFilename);
743     Если (FFileHelper::SaveArrayToFile(DeviceCache, *BinaryCacheFilename))
745       Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanPipelineStateCacheManager: Saved device pipeline cache file '%ls', %d bytes", *BinaryCacheFilename, DeviceCache.Num())
747     Иначе
749       Вызывает UE_LOGF(LogVulkanRHI, Error, "FVulkanPipelineStateCacheManager: Failed to save device pipeline cache file '%ls', %d bytes", *BinaryCacheFilename, DeviceCache.Num())
752   Иначе
752     Если (Result == VK_INCOMPLETE || Result == VK_ERROR_OUT_OF_HOST_MEMORY)
754       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Failed to get Vulkan pipeline cache data. Error %d, %zu bytes", Result, Size)
757       Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), PipelineCacheExclusive.Get(), VULKAN_CPU_ALLOCATOR)
758       Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
759       Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
760       Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &PipelineCacheExclusive.Get()))
762     Иначе
764       Вызывает VERIFYVULKANRESULT(Result)
768 Если (CVarEnableLRU.GetValueOnAnyThread() != 0)
771   Объявляет — TArray<uint8> MemFile;
772   Объявляет — FMemoryWriter Ar(MemFile);
773   Объявляет — FVulkanLRUCacheFile File;
774   Записывает в File.Header.Version значение FVulkanLRUCacheFile::LRU_CACHE_VERSION
775   Записывает в File.Header.SizeOfPipelineSizes значение (int32)sizeof(FVulkanPipelineSize)
776   Вызывает LRU2SizeList.GenerateValueArray(File.PipelineSizes)
777   Вызывает File.Save(Ar)
779   Объявляет — FString LruCacheFilename = FVulkanPlatform::CreatePSOBinaryCacheFilename(Device, CacheFilename);
780   Обновляет LruCacheFilename операцией += с TEXT(".lru")
782   Если (FFileHelper::SaveArrayToFile(MemFile, *LruCacheFilename))
784     Вызывает UE_LOGF(LogVulkanRHI, Display, "FVulkanPipelineStateCacheManager: Saved pipeline lru pipeline cache file '%ls', %d hashes, %d bytes", *LruCacheFilename, LRU2SizeList.Num(), MemFile.Num())
786   Иначе
788     Вызывает UE_LOGF(LogVulkanRHI, Error, "FVulkanPipelineStateCacheManager: Failed to save pipeline lru pipeline cache file '%ls', %d hashes, %d bytes", *LruCacheFilename, LRU2SizeList.Num(), MemFile.Num())
```

<a id="sym-1599271"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 793 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FBlendAttachment & Attachment)
```

Границы Ctags · строки 793–805

```
796 Операция — Ar << Attachment.bBlend
797 Операция — Ar << Attachment.ColorBlendOp
798 Операция — Ar << Attachment.SrcColorBlendFactor
799 Операция — Ar << Attachment.DstColorBlendFactor
800 Операция — Ar << Attachment.AlphaBlendOp
801 Операция — Ar << Attachment.SrcAlphaBlendFactor
802 Операция — Ar << Attachment.DstAlphaBlendFactor
803 Операция — Ar << Attachment.ColorWriteMask
804 Возвращает Ar
```

<a id="sym-1599272"></a>

## FGfxPipelineDesc::FBlendAttachment::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 807 · function

```
void FGfxPipelineDesc::FBlendAttachment::ReadFrom(const VkPipelineColorBlendAttachmentState & InState)
```

Границы Ctags · строки 807–817

```
809 Записывает в bBlend значение InState.blendEnable != VK_FALSE
810 Записывает в ColorBlendOp значение (uint8)InState.colorBlendOp
811 Записывает в SrcColorBlendFactor значение (uint8)InState.srcColorBlendFactor
812 Записывает в DstColorBlendFactor значение (uint8)InState.dstColorBlendFactor
813 Записывает в AlphaBlendOp значение (uint8)InState.alphaBlendOp
814 Записывает в SrcAlphaBlendFactor значение (uint8)InState.srcAlphaBlendFactor
815 Записывает в DstAlphaBlendFactor значение (uint8)InState.dstAlphaBlendFactor
816 Записывает в ColorWriteMask значение (uint8)InState.colorWriteMask
```

<a id="sym-1599273"></a>

## FGfxPipelineDesc::FBlendAttachment::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 819 · function

```
void FGfxPipelineDesc::FBlendAttachment::WriteInto(VkPipelineColorBlendAttachmentState & Out) const
```

Границы Ctags · строки 819–829

```
821 Записывает в Out.blendEnable значение bBlend ? VK_TRUE : VK_FALSE
822 Записывает в Out.colorBlendOp значение (VkBlendOp)ColorBlendOp
823 Записывает в Out.srcColorBlendFactor значение (VkBlendFactor)SrcColorBlendFactor
824 Записывает в Out.dstColorBlendFactor значение (VkBlendFactor)DstColorBlendFactor
825 Записывает в Out.alphaBlendOp значение (VkBlendOp)AlphaBlendOp
826 Записывает в Out.srcAlphaBlendFactor значение (VkBlendFactor)SrcAlphaBlendFactor
827 Записывает в Out.dstAlphaBlendFactor значение (VkBlendFactor)DstAlphaBlendFactor
828 Записывает в Out.colorWriteMask значение (VkColorComponentFlags)ColorWriteMask
```

<a id="sym-1599274"></a>

## FDescriptorSetLayoutBinding::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 832 · function

```
void FDescriptorSetLayoutBinding::ReadFrom(const VkDescriptorSetLayoutBinding & InState)
```

AST · строки 832–839

```
834 Записывает в Binding значение InState.binding
835 Вызывает ensure(InState.descriptorCount == 1)
837 Записывает в DescriptorType значение InState.descriptorType
838 Записывает в StageFlags значение InState.stageFlags
```

<a id="sym-1599275"></a>

## FDescriptorSetLayoutBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 841 · function

```
void FDescriptorSetLayoutBinding::WriteInto(VkDescriptorSetLayoutBinding & Out) const
```

AST · строки 841–847

```
843 Записывает в Out.binding значение Binding
845 Записывает в Out.descriptorType значение (VkDescriptorType)DescriptorType
846 Записывает в Out.stageFlags значение StageFlags
```

<a id="sym-1599276"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 849 · function

```
FArchive & operator <<(FArchive & Ar,FDescriptorSetLayoutBinding & Binding)
```

Границы Ctags · строки 849–857

```
852 Операция — Ar << Binding.Binding
854 Операция — Ar << Binding.DescriptorType
855 Операция — Ar << Binding.StageFlags
856 Возвращает Ar
```

<a id="sym-1599277"></a>

## FGfxPipelineDesc::FVertexBinding::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 859 · function

```
void FGfxPipelineDesc::FVertexBinding::ReadFrom(const VkVertexInputBindingDescription & InState)
```

Границы Ctags · строки 859–864

```
861 Записывает в Binding значение InState.binding
862 Записывает в InputRate значение (uint16)InState.inputRate
863 Записывает в Stride значение InState.stride
```

<a id="sym-1599278"></a>

## FGfxPipelineDesc::FVertexBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 866 · function

```
void FGfxPipelineDesc::FVertexBinding::WriteInto(VkVertexInputBindingDescription & Out) const
```

Границы Ctags · строки 866–871

```
868 Записывает в Out.binding значение Binding
869 Записывает в Out.inputRate значение (VkVertexInputRate)InputRate
870 Записывает в Out.stride значение Stride
```

<a id="sym-1599279"></a>

## FGfxPipelineDesc::FVertexBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 873 · function

```
void FGfxPipelineDesc::FVertexBinding::WriteInto(VkVertexInputBindingDescription2EXT & Out) const
```

Границы Ctags · строки 873–879

```
875 Записывает в Out.binding значение Binding
876 Записывает в Out.inputRate значение (VkVertexInputRate)InputRate
877 Записывает в Out.stride значение Stride
878 Записывает в Out.divisor значение 1
```

<a id="sym-1599280"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 881 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FVertexBinding & Binding)
```

Границы Ctags · строки 881–888

```
884 Операция — Ar << Binding.Stride
885 Операция — Ar << Binding.Binding
886 Операция — Ar << Binding.InputRate
887 Возвращает Ar
```

<a id="sym-1599281"></a>

## FGfxPipelineDesc::FVertexAttribute::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 890 · function

```
void FGfxPipelineDesc::FVertexAttribute::ReadFrom(const VkVertexInputAttributeDescription & InState)
```

Границы Ctags · строки 890–896

```
892 Записывает в Binding значение InState.binding
893 Записывает в Format значение (uint32)InState.format
894 Записывает в Location значение InState.location
895 Записывает в Offset значение InState.offset
```

<a id="sym-1599282"></a>

## FGfxPipelineDesc::FVertexAttribute::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 898 · function

```
void FGfxPipelineDesc::FVertexAttribute::WriteInto(VkVertexInputAttributeDescription & Out) const
```

Границы Ctags · строки 898–904

```
900 Записывает в Out.binding значение Binding
901 Записывает в Out.format значение (VkFormat)Format
902 Записывает в Out.location значение Location
903 Записывает в Out.offset значение Offset
```

<a id="sym-1599283"></a>

## FGfxPipelineDesc::FVertexAttribute::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 906 · function

```
void FGfxPipelineDesc::FVertexAttribute::WriteInto(VkVertexInputAttributeDescription2EXT & Out) const
```

Границы Ctags · строки 906–912

```
908 Записывает в Out.binding значение Binding
909 Записывает в Out.format значение (VkFormat)Format
910 Записывает в Out.location значение Location
911 Записывает в Out.offset значение Offset
```

<a id="sym-1599284"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 914 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FVertexAttribute & Attribute)
```

Границы Ctags · строки 914–922

```
917 Операция — Ar << Attribute.Location
918 Операция — Ar << Attribute.Binding
919 Операция — Ar << Attribute.Format
920 Операция — Ar << Attribute.Offset
921 Возвращает Ar
```

<a id="sym-1599285"></a>

## FGfxPipelineDesc::FRasterizer::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 924 · function

```
void FGfxPipelineDesc::FRasterizer::ReadFrom(const VkPipelineRasterizationStateCreateInfo & InState)
```

Границы Ctags · строки 924–930

```
926 Записывает в PolygonMode значение InState.polygonMode
927 Записывает в CullMode значение InState.cullMode
928 Записывает в DepthBiasSlopeScale значение InState.depthBiasSlopeFactor
929 Записывает в DepthBiasConstantFactor значение InState.depthBiasConstantFactor
```

<a id="sym-1599286"></a>

## FGfxPipelineDesc::FRasterizer::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 932 · function

```
void FGfxPipelineDesc::FRasterizer::WriteInto(VkPipelineRasterizationStateCreateInfo & Out) const
```

Границы Ctags · строки 932–942

```
934 Записывает в Out.polygonMode значение (VkPolygonMode)PolygonMode
935 Записывает в Out.cullMode значение (VkCullModeFlags)CullMode
936 Записывает в Out.frontFace значение VK_FRONT_FACE_CLOCKWISE
937 Записывает в Out.depthClampEnable значение VK_FALSE
938 Записывает в Out.depthBiasEnable значение DepthBiasConstantFactor != 0.0f ? VK_TRUE : VK_FALSE
939 Записывает в Out.rasterizerDiscardEnable значение VK_FALSE
940 Записывает в Out.depthBiasSlopeFactor значение DepthBiasSlopeScale
941 Записывает в Out.depthBiasConstantFactor значение DepthBiasConstantFactor
```

<a id="sym-1599287"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 944 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRasterizer & Rasterizer)
```

Границы Ctags · строки 944–952

```
947 Операция — Ar << Rasterizer.PolygonMode
948 Операция — Ar << Rasterizer.CullMode
949 Операция — Ar << Rasterizer.DepthBiasSlopeScale
950 Операция — Ar << Rasterizer.DepthBiasConstantFactor
951 Возвращает Ar
```

<a id="sym-1599288"></a>

## FGfxPipelineDesc::FDepthStencil::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 954 · function

```
void FGfxPipelineDesc::FDepthStencil::ReadFrom(const VkPipelineDepthStencilStateCreateInfo & InState)
```

Границы Ctags · строки 954–975

```
956 Записывает в DepthCompareOp значение (uint8)InState.depthCompareOp
957 Записывает в bDepthTestEnable значение InState.depthTestEnable != VK_FALSE
958 Записывает в bDepthWriteEnable значение InState.depthWriteEnable != VK_FALSE
959 Записывает в bDepthBoundsTestEnable значение InState.depthBoundsTestEnable != VK_FALSE
960 Записывает в bStencilTestEnable значение InState.stencilTestEnable != VK_FALSE
961 Записывает в FrontFailOp значение (uint8)InState.front.failOp
962 Записывает в FrontPassOp значение (uint8)InState.front.passOp
963 Записывает в FrontDepthFailOp значение (uint8)InState.front.depthFailOp
964 Записывает в FrontCompareOp значение (uint8)InState.front.compareOp
965 Записывает в FrontCompareMask значение (uint8)InState.front.compareMask
966 Записывает в FrontWriteMask значение InState.front.writeMask
967 Записывает в FrontReference значение InState.front.reference
968 Записывает в BackFailOp значение (uint8)InState.back.failOp
969 Записывает в BackPassOp значение (uint8)InState.back.passOp
970 Записывает в BackDepthFailOp значение (uint8)InState.back.depthFailOp
971 Записывает в BackCompareOp значение (uint8)InState.back.compareOp
972 Записывает в BackCompareMask значение (uint8)InState.back.compareMask
973 Записывает в BackWriteMask значение InState.back.writeMask
974 Записывает в BackReference значение InState.back.reference
```

<a id="sym-1599289"></a>

## FGfxPipelineDesc::FDepthStencil::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 977 · function

```
void FGfxPipelineDesc::FDepthStencil::WriteInto(VkPipelineDepthStencilStateCreateInfo & Out) const
```

Границы Ctags · строки 977–998

```
979 Записывает в Out.depthCompareOp значение (VkCompareOp)DepthCompareOp
980 Записывает в Out.depthTestEnable значение bDepthTestEnable
981 Записывает в Out.depthWriteEnable значение bDepthWriteEnable
982 Записывает в Out.depthBoundsTestEnable значение bDepthBoundsTestEnable
983 Записывает в Out.stencilTestEnable значение bStencilTestEnable
984 Записывает в Out.front.failOp значение (VkStencilOp)FrontFailOp
985 Записывает в Out.front.passOp значение (VkStencilOp)FrontPassOp
986 Записывает в Out.front.depthFailOp значение (VkStencilOp)FrontDepthFailOp
987 Записывает в Out.front.compareOp значение (VkCompareOp)FrontCompareOp
988 Записывает в Out.front.compareMask значение FrontCompareMask
989 Записывает в Out.front.writeMask значение FrontWriteMask
990 Записывает в Out.front.reference значение FrontReference
991 Записывает в Out.back.failOp значение (VkStencilOp)BackFailOp
992 Записывает в Out.back.passOp значение (VkStencilOp)BackPassOp
993 Записывает в Out.back.depthFailOp значение (VkStencilOp)BackDepthFailOp
994 Записывает в Out.back.compareOp значение (VkCompareOp)BackCompareOp
995 Записывает в Out.back.writeMask значение BackWriteMask
996 Записывает в Out.back.compareMask значение BackCompareMask
997 Записывает в Out.back.reference значение BackReference
```

<a id="sym-1599290"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1000 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FDepthStencil & DepthStencil)
```

Границы Ctags · строки 1000–1023

```
1003 Операция — Ar << DepthStencil.DepthCompareOp
1004 Операция — Ar << DepthStencil.bDepthTestEnable
1005 Операция — Ar << DepthStencil.bDepthWriteEnable
1006 Операция — Ar << DepthStencil.bDepthBoundsTestEnable
1007 Операция — Ar << DepthStencil.bStencilTestEnable
1008 Операция — Ar << DepthStencil.FrontFailOp
1009 Операция — Ar << DepthStencil.FrontPassOp
1010 Операция — Ar << DepthStencil.FrontDepthFailOp
1011 Операция — Ar << DepthStencil.FrontCompareOp
1012 Операция — Ar << DepthStencil.FrontCompareMask
1013 Операция — Ar << DepthStencil.FrontWriteMask
1014 Операция — Ar << DepthStencil.FrontReference
1015 Операция — Ar << DepthStencil.BackFailOp
1016 Операция — Ar << DepthStencil.BackPassOp
1017 Операция — Ar << DepthStencil.BackDepthFailOp
1018 Операция — Ar << DepthStencil.BackCompareOp
1019 Операция — Ar << DepthStencil.BackCompareMask
1020 Операция — Ar << DepthStencil.BackWriteMask
1021 Операция — Ar << DepthStencil.BackReference
1022 Возвращает Ar
```

<a id="sym-1599291"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentRef::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1025 · function

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentRef::ReadFrom(const VkAttachmentReference & InState)
```

Границы Ctags · строки 1025–1029

```
1027 Записывает в Attachment значение InState.attachment
1028 Записывает в Layout значение (uint64)InState.layout
```

<a id="sym-1599292"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentRef::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1031 · function

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentRef::WriteInto(VkAttachmentReference & Out) const
```

Границы Ctags · строки 1031–1035

```
1033 Записывает в Out.attachment значение Attachment
1034 Записывает в Out.layout значение (VkImageLayout)Layout
```

<a id="sym-1599293"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1037 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRenderTargets::FAttachmentRef & AttachmentRef)
```

Границы Ctags · строки 1037–1043

```
1040 Операция — Ar << AttachmentRef.Attachment
1041 Операция — Ar << AttachmentRef.Layout
1042 Возвращает Ar
```

<a id="sym-1599294"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1045 · function

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::ReadFrom(const VkAttachmentReferenceStencilLayout & InState)
```

Границы Ctags · строки 1045–1048

```
1047 Записывает в Layout значение (uint64)InState.stencilLayout
```

<a id="sym-1599295"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1050 · function

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::WriteInto(VkAttachmentReferenceStencilLayout & Out) const
```

Границы Ctags · строки 1050–1053

```
1052 Записывает в Out.stencilLayout значение (VkImageLayout)Layout
```

<a id="sym-1599296"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1055 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef & AttachmentRef)
```

Границы Ctags · строки 1055–1060

```
1058 Операция — Ar << AttachmentRef.Layout
1059 Возвращает Ar
```

<a id="sym-1599297"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1062 · function

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::ReadFrom(const VkAttachmentDescription & InState)
```

Границы Ctags · строки 1062–1073

```
1064 Записывает в Format значение (uint32)InState.format
1065 Записывает в Flags значение (uint8)InState.flags
1066 Записывает в Samples значение (uint8)InState.samples
1067 Записывает в LoadOp значение (uint8)InState.loadOp
1068 Записывает в StoreOp значение (uint8)InState.storeOp
1069 Записывает в StencilLoadOp значение (uint8)InState.stencilLoadOp
1070 Записывает в StencilStoreOp значение (uint8)InState.stencilStoreOp
1071 Записывает в InitialLayout значение (uint64)InState.initialLayout
1072 Записывает в FinalLayout значение (uint64)InState.finalLayout
```

<a id="sym-1599298"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1075 · function

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::WriteInto(VkAttachmentDescription & Out) const
```

Границы Ctags · строки 1075–1086

```
1077 Записывает в Out.format значение (VkFormat)Format
1078 Записывает в Out.flags значение Flags
1079 Записывает в Out.samples значение (VkSampleCountFlagBits)Samples
1080 Записывает в Out.loadOp значение (VkAttachmentLoadOp)LoadOp
1081 Записывает в Out.storeOp значение (VkAttachmentStoreOp)StoreOp
1082 Записывает в Out.stencilLoadOp значение (VkAttachmentLoadOp)StencilLoadOp
1083 Записывает в Out.stencilStoreOp значение (VkAttachmentStoreOp)StencilStoreOp
1084 Записывает в Out.initialLayout значение (VkImageLayout)InitialLayout
1085 Записывает в Out.finalLayout значение (VkImageLayout)FinalLayout
```

<a id="sym-1599299"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1088 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRenderTargets::FAttachmentDesc & AttachmentDesc)
```

Границы Ctags · строки 1088–1102

```
1091 Операция — Ar << AttachmentDesc.Format
1092 Операция — Ar << AttachmentDesc.Flags
1093 Операция — Ar << AttachmentDesc.Samples
1094 Операция — Ar << AttachmentDesc.LoadOp
1095 Операция — Ar << AttachmentDesc.StoreOp
1096 Операция — Ar << AttachmentDesc.StencilLoadOp
1097 Операция — Ar << AttachmentDesc.StencilStoreOp
1098 Операция — Ar << AttachmentDesc.InitialLayout
1099 Операция — Ar << AttachmentDesc.FinalLayout
1101 Возвращает Ar
```

<a id="sym-1599300"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1104 · function

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::ReadFrom(const VkAttachmentDescriptionStencilLayout & InState)
```

Границы Ctags · строки 1104–1108

```
1106 Записывает в InitialLayout значение (uint64)InState.stencilInitialLayout
1107 Записывает в FinalLayout значение (uint64)InState.stencilFinalLayout
```

<a id="sym-1599301"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1110 · function

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::WriteInto(VkAttachmentDescriptionStencilLayout & Out) const
```

Границы Ctags · строки 1110–1114

```
1112 Записывает в Out.stencilInitialLayout значение (VkImageLayout)InitialLayout
1113 Записывает в Out.stencilFinalLayout значение (VkImageLayout)FinalLayout
```

<a id="sym-1599302"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1116 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc & StencilAttachmentDesc)
```

Границы Ctags · строки 1116–1123

```
1119 Операция — Ar << StencilAttachmentDesc.InitialLayout
1120 Операция — Ar << StencilAttachmentDesc.FinalLayout
1122 Возвращает Ar
```

<a id="sym-1599303"></a>

## FGfxPipelineDesc::FRenderTargets::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1125 · function

```
void FGfxPipelineDesc::FRenderTargets::ReadFrom(const FVulkanRenderTargetLayout & RTLayout)
```

Границы Ctags · строки 1125–1162

```
1127 Записывает в NumAttachments значение RTLayout.NumAttachmentDescriptions
1128 Записывает в NumColorAttachments значение RTLayout.NumColorAttachments
1130 Записывает в bHasDepthStencil значение RTLayout.bHasDepthStencil != 0
1131 Записывает в bHasResolveAttachments значение RTLayout.bHasResolveAttachments != 0
1132 Записывает в bHasDepthStencilResolve значение RTLayout.bHasDepthStencilResolve != 0
1133 Записывает в bHasFragmentDensityAttachment значение RTLayout.bHasFragmentDensityAttachment != 0
1134 Записывает в NumUsedClearValues значение RTLayout.NumUsedClearValues
1136 Записывает в RenderPassCompatibleHash значение RTLayout.GetRenderPassCompatibleHash()
1138 Записывает в Extent3D.X значение RTLayout.Extent.Extent3D.width
1139 Записывает в Extent3D.Y значение RTLayout.Extent.Extent3D.height
1140 Записывает в Extent3D.Z значение RTLayout.Extent.Extent3D.depth
1142 Объявляет — auto CopyAttachmentRefs = [&](TArray<FGfxPipelineDesc::FRenderTargets::FAttachmentRef>& Dest, const VkAttachmentReference* Source, uint32 Count) { for (uint32 Index = 0; Index < Count; ++Index) { FGfxPipelineDesc::FRenderTargets::FAttachmentRef& New = Dest.AddDefaulted_GetRef(); New.ReadFrom(Source[Index]); } };
1150 Вызывает CopyAttachmentRefs(ColorAttachments, RTLayout.ColorReferences, UE_ARRAY_COUNT(RTLayout.ColorReferences))
1151 Вызывает CopyAttachmentRefs(ResolveAttachments, RTLayout.ResolveReferences, UE_ARRAY_COUNT(RTLayout.ResolveReferences))
1152 Вызывает Depth.ReadFrom(RTLayout.DepthReference)
1153 Вызывает Stencil.ReadFrom(RTLayout.StencilReference)
1154 Вызывает FragmentDensity.ReadFrom(RTLayout.FragmentDensityReference)
1156 Вызывает Descriptions.AddZeroed(UE_ARRAY_COUNT(RTLayout.Desc))
1157 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(RTLayout.Desc); ++Index)
1159   Вызывает Descriptions[Index].ReadFrom(RTLayout.Desc[Index])
1161 Вызывает StencilDescription.ReadFrom(RTLayout.StencilDesc)
```

<a id="sym-1599304"></a>

## FGfxPipelineDesc::FRenderTargets::ReadFrom::__anon8bf8cfbd0102

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1143 · function

```
FGfxPipelineDesc::FRenderTargets::ReadFrom::__anon8bf8cfbd0102(TArray<FGfxPipelineDesc::FRenderTargets::FAttachmentRef>& Dest, const VkAttachmentReference* Source, uint32 Count)
```

Лямбда AST · строки 1143–1149

```
1142 Захват лямбды — [&]
1144 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
1146   Объявляет — FGfxPipelineDesc::FRenderTargets::FAttachmentRef& New = Dest.AddDefaulted_GetRef();
1147   Вызывает New.ReadFrom(Source[Index])
```

<a id="sym-1599305"></a>

## FGfxPipelineDesc::FRenderTargets::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1164 · function

```
void FGfxPipelineDesc::FRenderTargets::WriteInto(FVulkanRenderTargetLayout & Out) const
```

Границы Ctags · строки 1164–1201

```
1166 Записывает в Out.NumAttachmentDescriptions значение NumAttachments
1167 Записывает в Out.NumColorAttachments значение NumColorAttachments
1169 Записывает в Out.bHasDepthStencil значение bHasDepthStencil
1170 Записывает в Out.bHasResolveAttachments значение bHasResolveAttachments
1171 Записывает в Out.bHasDepthStencilResolve значение bHasDepthStencilResolve
1172 Записывает в Out.bHasFragmentDensityAttachment значение bHasFragmentDensityAttachment
1173 Записывает в Out.NumUsedClearValues значение NumUsedClearValues
1175 Вызывает ensure(0)
1176 Записывает в Out.RenderPassCompatibleHash значение RenderPassCompatibleHash
1178 Записывает в Out.Extent.Extent3D.width значение Extent3D.X
1179 Записывает в Out.Extent.Extent3D.height значение Extent3D.Y
1180 Записывает в Out.Extent.Extent3D.depth значение Extent3D.Z
1182 Объявляет — auto CopyAttachmentRefs = [&](const TArray<FGfxPipelineDesc::FRenderTargets::FAttachmentRef>& Source, VkAttachmentReference* Dest, uint32 Count) { for (uint32 Index = 0; Index < Count; ++Index, ++Dest) { Source[Index].WriteInto(*Dest); } };
1189 Вызывает CopyAttachmentRefs(ColorAttachments, Out.ColorReferences, UE_ARRAY_COUNT(Out.ColorReferences))
1190 Вызывает CopyAttachmentRefs(ResolveAttachments, Out.ResolveReferences, UE_ARRAY_COUNT(Out.ResolveReferences))
1191 Вызывает Depth.WriteInto(Out.DepthReference)
1192 Вызывает Stencil.WriteInto(Out.StencilReference)
1193 Вызывает FragmentDensity.WriteInto(Out.FragmentDensityReference)
1196 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Out.Desc); ++Index)
1198   Вызывает Descriptions[Index].WriteInto(Out.Desc[Index])
1200 Вызывает StencilDescription.WriteInto(Out.StencilDesc)
```

<a id="sym-1599306"></a>

## FGfxPipelineDesc::FRenderTargets::WriteInto::__anon8bf8cfbd0202

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1183 · function

```
FGfxPipelineDesc::FRenderTargets::WriteInto::__anon8bf8cfbd0202(const TArray<FGfxPipelineDesc::FRenderTargets::FAttachmentRef>& Source, VkAttachmentReference* Dest, uint32 Count)
```

Лямбда AST · строки 1183–1188

```
1182 Захват лямбды — [&]
1184 Цикл — for (uint32 Index = 0; Index < Count; ++Index, ++Dest)
1186   Вызывает Source[Index].WriteInto(*Dest)
```

<a id="sym-1599307"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1203 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc::FRenderTargets & RTs)
```

Границы Ctags · строки 1203–1225

```
1206 Операция — Ar << RTs.NumAttachments
1207 Операция — Ar << RTs.NumColorAttachments
1208 Операция — Ar << RTs.NumUsedClearValues
1209 Операция — Ar << RTs.ColorAttachments
1210 Операция — Ar << RTs.ResolveAttachments
1211 Операция — Ar << RTs.Depth
1212 Операция — Ar << RTs.Stencil
1213 Операция — Ar << RTs.FragmentDensity
1215 Операция — Ar << RTs.Descriptions
1216 Операция — Ar << RTs.StencilDescription
1218 Операция — Ar << RTs.bHasDepthStencil
1219 Операция — Ar << RTs.bHasResolveAttachments
1220 Операция — Ar << RTs.bHasDepthStencilResolve
1221 Операция — Ar << RTs.RenderPassCompatibleHash
1222 Операция — Ar << RTs.Extent3D
1224 Возвращает Ar
```

<a id="sym-1599308"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1227 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc & Entry)
```

Границы Ctags · строки 1227–1268

```
1230 Операция — Ar << Entry.VertexInputKey
1231 Операция — Ar << Entry.RasterizationSamples
1232 Операция — Ar << Entry.Topology
1234 Операция — Ar << Entry.ColorAttachmentStates
1236 Операция — Ar << Entry.DescriptorSetLayoutBindings
1238 Операция — Ar << Entry.VertexBindings
1239 Операция — Ar << Entry.VertexAttributes
1240 Операция — Ar << Entry.Rasterizer
1242 Операция — Ar << Entry.DepthStencil
1244 Ветка препроцессора — #if VULKAN_USE_SHADERKEYS
1245   Перебор — for (uint64& ShaderKey : Entry.ShaderKeys)
1247     Операция — Ar << ShaderKey
1249   Ветка препроцессора — #else
1250     Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Entry.ShaderHashes.Stages); ++Index)
1252       Операция — Ar << Entry.ShaderHashes.Stages[Index]
1255 Операция — Ar << Entry.SpecializationKey
1257 Операция — Ar << Entry.RenderTargets
1259 Объявляет — uint8 ShadingRate = static_cast<uint8>(Entry.ShadingRate);
1260 Объявляет — uint8 Combiner = static_cast<uint8>(Entry.Combiner);
1262 Операция — Ar << ShadingRate
1263 Операция — Ar << Combiner
1265 Операция — Ar << Entry.UseAlphaToCoverage
1267 Возвращает Ar
```

<a id="sym-1599309"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1270 · function

```
FArchive & operator <<(FArchive & Ar,FGfxPipelineDesc * Entry)
```

Границы Ctags · строки 1270–1273

```
1272 Возвращает Ar << (*Entry)
```

<a id="sym-1599310"></a>

## operator <<

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1275 · function

```
FArchive & operator <<(FArchive & Ar,FVulkanPipelineSize & PS)
```

Границы Ctags · строки 1275–1281

```
1277 Операция — Ar << PS.ShaderHash
1278 Операция — Ar << PS.PipelineSize
1280 Возвращает Ar
```

<a id="sym-1599311"></a>

## FGfxPipelineDesc::CreateKey2

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1284 · function

```
FVulkanPSOKey FGfxPipelineDesc::CreateKey2() const
```

AST · строки 1284–1292

```
1286 Объявляет — FVulkanPSOKey Result;
1287 Вызывает Result.GenerateFromArchive([this](FArchive& Ar) { Ar << const_cast<FGfxPipelineDesc&>(*this); })
1291 Возвращает Result
```

<a id="sym-1599312"></a>

## FGfxPipelineDesc::CreateKey2::__anon8bf8cfbd0302

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1288 · function

```
FGfxPipelineDesc::CreateKey2::__anon8bf8cfbd0302(FArchive& Ar)
```

Лямбда AST · строки 1288–1290

```
1287 Захват лямбды — [this]
1289 Операция — Ar << const_cast<FGfxPipelineDesc&>(*this)
```

<a id="sym-1599313"></a>

## GetFragmentCombinerOp

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1305 · function

```
VkFragmentShadingRateCombinerOpKHR GetFragmentCombinerOp(EVRSRateCombiner RateCombiner)
```

AST · строки 1305–1308

```
1307 Возвращает FragmentCombinerOpMap[(uint8)RateCombiner]
```

<a id="sym-1599314"></a>

## GfxShaderHashesToString

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1310 · function

```
FString GfxShaderHashesToString(FVulkanShader * Shaders[ShaderStage::NumGraphicsStages])
```

AST · строки 1310–1338

```
1312 Объявляет — FString ShaderHashes;
1313 Если (Shaders[ShaderStage::Vertex])
1315   Обновляет ShaderHashes операцией += с TEXT("VS: ") + static_cast<FVulkanVertexShader*>(Shaders[ShaderStage::Vertex])->GetHash().ToString() + TEXT("\n")
1317 Если (Shaders[ShaderStage::Pixel] )
1319   Обновляет ShaderHashes операцией += с TEXT("PS: ") + static_cast<FVulkanPixelShader*>(Shaders[ShaderStage::Pixel])->GetHash().ToString() + TEXT("\n")
1321 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1322   Если (Shaders[ShaderStage::Mesh])
1324     Обновляет ShaderHashes операцией += с TEXT("MS: ") + static_cast<FVulkanMeshShader*>(Shaders[ShaderStage::Mesh])->GetHash().ToString() + TEXT("\n")
1326   Если (Shaders[ShaderStage::Task])
1328     Обновляет ShaderHashes операцией += с TEXT("AS: ") + static_cast<FVulkanTaskShader*>(Shaders[ShaderStage::Task])->GetHash().ToString() + TEXT("\n")
1331 Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
1332   Если (Shaders[ShaderStage::Geometry])
1334     Обновляет ShaderHashes операцией += с TEXT("GS: ") + static_cast<FVulkanGeometryShader*>(Shaders[ShaderStage::Geometry])->GetHash().ToString() + TEXT("\n")
1337 Возвращает ShaderHashes
```

<a id="sym-1599315"></a>

## FillDynamicStates

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1341 · function

```
TArray<VkDynamicState> FillDynamicStates(const FVulkanDevice & Device,const FGfxPipelineDesc & PipelineDesc)
```

AST · строки 1341–1438

```
1343 Объявляет — TArray<VkDynamicState> DynamicStates;
1345 Объявляет — const bool bHasEXTExtendedDynamicState1 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState1;
1346 Объявляет — const bool bHasEXTExtendedDynamicState2 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState2;
1347 Объявляет — const bool bHasEXTExtendedDynamicState3 = Device.GetOptionalExtensions().HasEXTExtendedDynamicState3;
1348 Объявляет — const bool bHasEXTVertexInputDynamicState = Device.GetOptionalExtensions().HasEXTVertexInputDynamicState;
1350 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1351   Ветка препроцессора — #if VULKAN_USE_SHADERKEYS
1352     Объявляет — const bool bHasMeshShader = (PipelineDesc.ShaderKeys[ShaderStage::Mesh] != 0);
1353     Ветка препроцессора — #else
1354       Объявляет — const bool bHasMeshShader = (PipelineDesc.ShaderHashes.Stages[ShaderStage::Mesh] != 0);
1356   Ветка препроцессора — #else
1357     Объявляет — constexpr bool bHasMeshShader = false;
1361 Объявляет — const int32 DynamicStateCount = 4 + (bHasEXTExtendedDynamicState1 ? 8 : 0) + (bHasEXTExtendedDynamicState2 ? 1 : 0) + (bHasEXTExtendedDynamicState3 ? 6 : 0) + (bHasEXTVertexInputDynamicState ? 1 : 0);
1367 Вызывает DynamicStates.Reserve(DynamicStateCount)
1370 Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_STENCIL_REFERENCE)
1371 Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_BOUNDS)
1373 Если (bHasEXTExtendedDynamicState1)
1375   Если (!bHasMeshShader)
1377     Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_PRIMITIVE_TOPOLOGY)
1380   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_CULL_MODE)
1381   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_STENCIL_TEST_ENABLE)
1382   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_STENCIL_OP)
1383   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_COMPARE_OP)
1384   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_TEST_ENABLE)
1385   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE)
1386   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_WRITE_ENABLE)
1391   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_VIEWPORT_WITH_COUNT)
1392   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_SCISSOR_WITH_COUNT)
1394 Иначе
1396   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_VIEWPORT)
1397   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_SCISSOR)
1400 Если (bHasEXTExtendedDynamicState2)
1402   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_BIAS_ENABLE)
1403   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_DEPTH_BIAS)
1411 Если (bHasEXTExtendedDynamicState3)
1413   Если (PipelineDesc.ColorAttachmentStates.Num() > 0)
1415     Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_COLOR_BLEND_ENABLE_EXT)
1416     Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_COLOR_WRITE_MASK_EXT)
1417     Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_COLOR_BLEND_EQUATION_EXT)
1419   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_POLYGON_MODE_EXT)
1420   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT)
1421   Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT)
1429 Если (bHasEXTVertexInputDynamicState)
1431   Если (!bHasMeshShader)
1433     Вызывает DynamicStates.Add(VK_DYNAMIC_STATE_VERTEX_INPUT_EXT)
1437 Возвращает DynamicStates
```

<a id="sym-1599316"></a>

## FVulkanPipelineStateCacheManager::CreateVertexInputLibraries

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1441 · function

```
void FVulkanPipelineStateCacheManager::CreateVertexInputLibraries()
```

AST · строки 1441–1497

```
1443 Вызывает INC_DWORD_STAT(STAT_VulkanNumVertexInputLibs)
1444 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1445   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanVertexInputLibTime)
1448 Объявляет — VkGraphicsPipelineLibraryCreateInfoEXT LibraryInfo;
1449 Вызывает ZeroVulkanStruct(LibraryInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT)
1450 Записывает в LibraryInfo.flags значение VK_GRAPHICS_PIPELINE_LIBRARY_VERTEX_INPUT_INTERFACE_BIT_EXT
1453 Объявляет — VkPipelineVertexInputStateCreateInfo VertexInputStateCreateInfo;
1454 Вызывает ZeroVulkanStruct(VertexInputStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO)
1455 Объявляет — VkPipelineInputAssemblyStateCreateInfo InputAssemblyStateCreateInfo;
1456 Вызывает ZeroVulkanStruct(InputAssemblyStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO)
1459 Объявляет — const VkDynamicState VertexInputDynamicStates[] = { VK_DYNAMIC_STATE_PRIMITIVE_TOPOLOGY, VK_DYNAMIC_STATE_VERTEX_INPUT_EXT };
1464 Объявляет — VkPipelineDynamicStateCreateInfo DynamicStateCreateInfo;
1465 Вызывает ZeroVulkanStruct(DynamicStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO)
1466 Записывает в DynamicStateCreateInfo.dynamicStateCount значение UE_ARRAY_COUNT(VertexInputDynamicStates)
1467 Записывает в DynamicStateCreateInfo.pDynamicStates значение VertexInputDynamicStates
1469 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryInfo, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT : 0ull) };
1477 Объявляет — VkGraphicsPipelineCreateInfo GraphicsPipelineCreateInfo;
1478 Вызывает ZeroVulkanStruct(GraphicsPipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
1479 Записывает в GraphicsPipelineCreateInfo.sType значение VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
1480 Записывает в GraphicsPipelineCreateInfo.pNext значение &Flags2CreateInfo
1481 Записывает в GraphicsPipelineCreateInfo.flags значение 0
1482 Записывает в GraphicsPipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
1483 Записывает в GraphicsPipelineCreateInfo.pVertexInputState значение &VertexInputStateCreateInfo
1484 Записывает в GraphicsPipelineCreateInfo.pInputAssemblyState значение &InputAssemblyStateCreateInfo
1485 Записывает в GraphicsPipelineCreateInfo.pDynamicState значение &DynamicStateCreateInfo
1487 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &VertexInputPipelineLibraryVS))
1489 Если (Device->GetOptionalExtensions().HasEXTMeshShader)
1492   Записывает в DynamicStateCreateInfo.dynamicStateCount значение 0
1493   Записывает в DynamicStateCreateInfo.pDynamicStates значение nullptr
1495   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &VertexInputPipelineLibraryMS))
```

<a id="sym-1599317"></a>

## FVulkanPipelineStateCacheManager::CreateEmptyFragmentStageLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1499 · function

```
void FVulkanPipelineStateCacheManager::CreateEmptyFragmentStageLibrary()
```

AST · строки 1499–1608

```
1501 Вызывает INC_DWORD_STAT(STAT_VulkanNumPSLibs)
1502 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1503   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanPSLibTime)
1506 Объявляет — VkGraphicsPipelineLibraryCreateInfoEXT LibraryInfo;
1507 Вызывает ZeroVulkanStruct(LibraryInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT)
1508 Записывает в LibraryInfo.flags значение VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_SHADER_BIT_EXT
1510 Объявляет — VkPipelineRenderingCreateInfo RenderingCreateInfo;
1511 Вызывает ZeroVulkanStruct(RenderingCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO)
1512 Записывает в RenderingCreateInfo.viewMask значение 0
1513 Записывает в LibraryInfo.pNext значение &RenderingCreateInfo
1516 Объявляет — const VkDynamicState FragmentShaderDynamicStates[] = { VK_DYNAMIC_STATE_STENCIL_REFERENCE, VK_DYNAMIC_STATE_DEPTH_BOUNDS, VK_DYNAMIC_STATE_STENCIL_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_STENCIL_OP, // ext1 VK_DYNAMIC_STATE_DEPTH_COMPARE_OP, // ext1 VK_DYNAMIC_STATE_DEPTH_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE, // ext1 VK_DYNAMIC_STATE_DEPTH_WRITE_ENABLE, // ext1 VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT, // ext3 VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT // ext3 };
1529 Объявляет — VkPipelineDynamicStateCreateInfo DynamicStateCreateInfo;
1530 Вызывает ZeroVulkanStruct(DynamicStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO)
1531 Записывает в DynamicStateCreateInfo.dynamicStateCount значение UE_ARRAY_COUNT(FragmentShaderDynamicStates)
1532 Записывает в DynamicStateCreateInfo.pDynamicStates значение FragmentShaderDynamicStates
1535 Объявляет — VkPipelineMultisampleStateCreateInfo MultisampleStateCreateInfo;
1536 Вызывает ZeroVulkanStruct(MultisampleStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO)
1537 Объявляет — VkPipelineDepthStencilStateCreateInfo DepthStencilStateCreateInfo;
1538 Вызывает ZeroVulkanStruct(DepthStencilStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO)
1540 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryInfo, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT : 0ull) };
1548 Объявляет — VkGraphicsPipelineCreateInfo GraphicsPipelineCreateInfo;
1549 Вызывает ZeroVulkanStruct(GraphicsPipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
1550 Записывает в GraphicsPipelineCreateInfo.sType значение VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
1551 Записывает в GraphicsPipelineCreateInfo.pNext значение &Flags2CreateInfo
1552 Записывает в GraphicsPipelineCreateInfo.flags значение 0
1553 Записывает в GraphicsPipelineCreateInfo.pMultisampleState значение &MultisampleStateCreateInfo
1554 Записывает в GraphicsPipelineCreateInfo.pDepthStencilState значение &DepthStencilStateCreateInfo
1555 Записывает в GraphicsPipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
1556 Записывает в GraphicsPipelineCreateInfo.pDynamicState значение &DynamicStateCreateInfo
1559 Объявляет — VkShaderModuleCreateInfo ModuleCreateInfo;
1560 Объявляет — VkPipelineShaderStageCreateInfo ShaderStageCreateInfo;
1561 Объявляет — TArrayView<uint32> SpirvCode;
1562 Объявляет — ANSICHAR EntryPoint[24];
1563 Объявляет — VkShaderDescriptorSetAndBindingMappingInfoEXT BindingMappingInfo;
1564 Если (!FVulkanPlatform::SupportsNullPixelShader())
1566   Вызывает ZeroVulkanStruct(ModuleCreateInfo, VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO)
1567   Вызывает ZeroVulkanStruct(ShaderStageCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)
1569   Объявляет — FVulkanPixelShader* PixelShader = ResourceCast(TShaderMapRef<FNULLPS>(GetGlobalShaderMap(GMaxRHIFeatureLevel)).GetPixelShader());
1570   Записывает в SpirvCode значение PixelShader->GetSpirvCode().GetCodeView()
1571   Вызывает PixelShader->GetEntryPoint(EntryPoint, 24)
1573   Записывает в ModuleCreateInfo значение { .sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO, .pNext = nullptr, .flags = 0, .codeSize = SpirvCode.Num() * sizeof(uint32), .pCode = SpirvCode.GetData() }
1581   Записывает в ShaderStageCreateInfo значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .pNext = &ModuleCreateInfo, .flags = 0, .stage = VK_SHADER_STAGE_FRAGMENT_BIT, .module = VK_NULL_HANDLE, .pName = EntryPoint, .pSpecializationInfo = nullptr // :todo: }
1591   Записывает в GraphicsPipelineCreateInfo.pStages значение &ShaderStageCreateInfo
1593   Если (Device->GetBindlessDescriptorManager()->UseDescriptorHeaps())
1595     Объявляет — TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device->GetBindlessDescriptorManager()->GetBindingMappings(SF_Pixel, false);
1596     Записывает в BindingMappingInfo значение { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }
1603     Вызывает AddToPNext(ShaderStageCreateInfo, BindingMappingInfo)
1607 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &EmptyFragmentStageLibrary))
```

<a id="sym-1599318"></a>

## FillDynamicRenderingCreateInfo

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1610 · function

```
void FillDynamicRenderingCreateInfo(const FGfxPipelineDesc::FRenderTargets & InRenderTargets,VkPipelineRenderingCreateInfo & OutPipelineRenderingCreateInfo,TStaticArray<VkFormat,MaxSimultaneousRenderTargets> & OutColorAttachmentFormats)
```

AST · строки 1610–1640

```
1615 Если (InRenderTargets.NumColorAttachments > 0)
1617   Цикл — for (uint8 ColorIndex = 0; ColorIndex < InRenderTargets.NumColorAttachments; ++ColorIndex)
1619     Объявляет — const uint32 Attachment = InRenderTargets.ColorAttachments[ColorIndex].Attachment;
1620     Записывает в OutColorAttachmentFormats[ColorIndex] значение (VkFormat)InRenderTargets.Descriptions[Attachment].Format
1623   Записывает в OutPipelineRenderingCreateInfo.pColorAttachmentFormats значение OutColorAttachmentFormats.GetData()
1624   Записывает в OutPipelineRenderingCreateInfo.colorAttachmentCount значение InRenderTargets.NumColorAttachments
1627 Если (InRenderTargets.bHasDepthStencil)
1630   Объявляет — const uint32 Attachment = InRenderTargets.Depth.Attachment;
1631   Записывает в OutPipelineRenderingCreateInfo.depthAttachmentFormat значение (VkFormat)InRenderTargets.Descriptions[Attachment].Format
1634   Если (VulkanRHI::VulkanFormatHasStencil(OutPipelineRenderingCreateInfo.depthAttachmentFormat))
1637     Записывает в OutPipelineRenderingCreateInfo.stencilAttachmentFormat значение OutPipelineRenderingCreateInfo.depthAttachmentFormat
```

<a id="sym-1599319"></a>

## FVulkanPipelineStateCacheManager::FindOrCreateFragmentOutputStateLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1642 · function

```
VkPipeline FVulkanPipelineStateCacheManager::FindOrCreateFragmentOutputStateLibrary(const FVulkanGraphicsPipelineState & GraphicsPipelineState)
```

AST · строки 1642–1716

```
1644 Объявляет — TStaticArray<VkFormat, MaxSimultaneousRenderTargets> ColorAttachmentFormats;
1645 Объявляет — VkPipelineRenderingCreateInfo PipelineRenderingCreateInfo;
1646 Вызывает ZeroVulkanStruct(PipelineRenderingCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO)
1647 Вызывает FillDynamicRenderingCreateInfo(GraphicsPipelineState.Desc.RenderTargets, PipelineRenderingCreateInfo, ColorAttachmentFormats)
1649 Объявляет — uint32 LibraryCRC = FCrc::MemCrc32(PipelineRenderingCreateInfo.pColorAttachmentFormats, PipelineRenderingCreateInfo.colorAttachmentCount * sizeof(VkFormat));
1650 Записывает в LibraryCRC значение FCrc::MemCrc32(&PipelineRenderingCreateInfo.depthAttachmentFormat, sizeof(VkFormat), LibraryCRC)
1651 Записывает в LibraryCRC значение FCrc::MemCrc32(&PipelineRenderingCreateInfo.stencilAttachmentFormat, sizeof(VkFormat), LibraryCRC)
1653 Объявляет — FScopeLock Lock(&FragmentOutputStateCS);
1654 Если (VkPipeline* ExistingPipelineLibrary = FragmentOutputStatePipelineLibraries.Find(LibraryCRC))
1656   Возвращает *ExistingPipelineLibrary
1659 Вызывает INC_DWORD_STAT(STAT_VulkanNumFragOutputStateLibs)
1660 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1661   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanFragOutputStateLibTime)
1664 Объявляет — VkGraphicsPipelineLibraryCreateInfoEXT LibraryInfo;
1665 Вызывает ZeroVulkanStruct(LibraryInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT)
1666 Записывает в LibraryInfo.flags значение VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_OUTPUT_INTERFACE_BIT_EXT
1667 Записывает в LibraryInfo.pNext значение &PipelineRenderingCreateInfo
1670 Объявляет — VkPipelineColorBlendStateCreateInfo ColorBlendStateCreateInfo;
1671 Вызывает ZeroVulkanStruct(ColorBlendStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO)
1672 Записывает в ColorBlendStateCreateInfo.blendConstants[0] значение 1.0f
1673 Записывает в ColorBlendStateCreateInfo.blendConstants[1] значение 1.0f
1674 Записывает в ColorBlendStateCreateInfo.blendConstants[2] значение 1.0f
1675 Записывает в ColorBlendStateCreateInfo.blendConstants[3] значение 1.0f
1677 Объявляет — VkPipelineMultisampleStateCreateInfo MultisampleStateCreateInfo;
1678 Вызывает ZeroVulkanStruct(MultisampleStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO)
1681 Объявляет — const VkDynamicState FragmentOutputStateDynamicStates[] = { VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT, VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT, VK_DYNAMIC_STATE_COLOR_BLEND_ENABLE_EXT, VK_DYNAMIC_STATE_COLOR_WRITE_MASK_EXT, VK_DYNAMIC_STATE_COLOR_BLEND_EQUATION_EXT };
1689 Объявляет — VkPipelineDynamicStateCreateInfo DynamicStateCreateInfo;
1690 Вызывает ZeroVulkanStruct(DynamicStateCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO)
1691 Записывает в DynamicStateCreateInfo.dynamicStateCount значение UE_ARRAY_COUNT(FragmentOutputStateDynamicStates)
1692 Записывает в DynamicStateCreateInfo.pDynamicStates значение FragmentOutputStateDynamicStates
1694 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryInfo, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT : 0ull) };
1702 Объявляет — VkGraphicsPipelineCreateInfo GraphicsPipelineCreateInfo;
1703 Вызывает ZeroVulkanStruct(GraphicsPipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
1704 Записывает в GraphicsPipelineCreateInfo.sType значение VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
1705 Записывает в GraphicsPipelineCreateInfo.pNext значение &Flags2CreateInfo
1706 Записывает в GraphicsPipelineCreateInfo.flags значение 0
1707 Записывает в GraphicsPipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
1708 Записывает в GraphicsPipelineCreateInfo.pColorBlendState значение &ColorBlendStateCreateInfo
1709 Записывает в GraphicsPipelineCreateInfo.pMultisampleState значение &MultisampleStateCreateInfo
1710 Записывает в GraphicsPipelineCreateInfo.pDynamicState значение &DynamicStateCreateInfo
1712 Объявляет — VkPipeline FragmentOutputStatePipelineLibrary = VK_NULL_HANDLE;
1713 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), VK_NULL_HANDLE, 1, &GraphicsPipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &FragmentOutputStatePipelineLibrary))
1714 Вызывает FragmentOutputStatePipelineLibraries.Add(LibraryCRC, FragmentOutputStatePipelineLibrary)
1715 Возвращает FragmentOutputStatePipelineLibrary
```

<a id="sym-1599320"></a>

## FVulkanPipelineStateCacheManager::CreateGfxPipelineFromLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1719 · function

```
bool FVulkanPipelineStateCacheManager::CreateGfxPipelineFromLibrary(FVulkanGraphicsPipelineState & GraphicsPipelineState,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

AST · строки 1719–1764

```
1722 Если (Shaders[ShaderStage::Task] || Shaders[ShaderStage::Geometry])
1724   Возвращает false
1727 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1728   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanLibPSOCompileTime)
1731 Объявляет — FVulkanShader* VertexShader = Shaders[ShaderStage::Vertex];
1732 Объявляет — FVulkanShader* PixelShader = Shaders[ShaderStage::Pixel];
1733 Объявляет — FVulkanShader* MeshShader = Shaders[ShaderStage::Mesh];
1735 Объявляет — TStaticArray<VkPipeline, 4> Libraries;
1736 Записывает в Libraries[0] значение MeshShader ? VertexInputPipelineLibraryMS : VertexInputPipelineLibraryVS
1737 Записывает в Libraries[1] значение MeshShader ? MeshShader->PipelineLibrary : VertexShader->PipelineLibrary
1738 Записывает в Libraries[2] значение PixelShader ? PixelShader->PipelineLibrary : EmptyFragmentStageLibrary
1739 Записывает в Libraries[3] значение FindOrCreateFragmentOutputStateLibrary(GraphicsPipelineState)
1741 Объявляет — const VkPipelineLibraryCreateInfoKHR LibraryCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR, .pNext = nullptr, .libraryCount = Libraries.Num(), .pLibraries = Libraries.GetData() };
1748 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = &LibraryCreateInfo, .flags = Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GVulkanGraphicPipelineLibraryLinkingMode == 1 ? VK_PIPELINE_CREATE_2_LINK_TIME_OPTIMIZATION_BIT_EXT : 0) };
1755 Объявляет — VkGraphicsPipelineCreateInfo ExecutablePipelineCreateInfo;
1756 Вызывает ZeroVulkanStruct(ExecutablePipelineCreateInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
1757 Записывает в ExecutablePipelineCreateInfo.pNext значение &Flags2CreateInfo
1758 Записывает в ExecutablePipelineCreateInfo.flags значение 0
1759 Записывает в ExecutablePipelineCreateInfo.layout значение Device->GetBindlessDescriptorManager()->GetPipelineLayout()
1761 Объявляет — const VkResult Result = VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), nullptr, 1, &ExecutablePipelineCreateInfo, VULKAN_CPU_ALLOCATOR, &GraphicsPipelineState.VulkanPipeline);
1762 Вызывает VERIFYVULKANRESULT(Result)
1763 Возвращает (Result == VK_SUCCESS)
```

<a id="sym-1599321"></a>

## FVulkanPipelineStateCacheManager::CreateGfxPipelineFromEntry

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 1766 · function

```
bool FVulkanPipelineStateCacheManager::CreateGfxPipelineFromEntry(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

AST · строки 1766–2039

```
1769 Если (Device->SupportsShaderObjects())
1771   Возвращает Device->GetShaderObjectManager()->CreateLinkedShaderObjects(PSO, Shaders, PSOCompileType)
1775 Если (Device->SupportsGraphicPipelineLibraries() && CreateGfxPipelineFromLibrary(*PSO, Shaders, PSOCompileType))
1777   Вызывает INC_DWORD_STAT(STAT_VulkanLibPSOCompileCount)
1778   Возвращает true
1781 Вызывает INC_DWORD_STAT(STAT_VulkanRegPSOCompileCount)
1782 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
1783   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VulkanRegPSOCompileTime)
1786 Объявляет — VkPipeline* Pipeline = &PSO->VulkanPipeline;
1787 Объявляет — const FGfxPipelineDesc* GfxEntry = &PSO->Desc;
1788 Если (Shaders[ShaderStage::Pixel] == nullptr && !FVulkanPlatform::SupportsNullPixelShader())
1790   Записывает в Shaders[ShaderStage::Pixel] значение ResourceCast(TShaderMapRef<FNULLPS>(GetGlobalShaderMap(GMaxRHIFeatureLevel)).GetPixelShader())
1793 Объявляет — TRefCountPtr<FVulkanShaderModule> ShaderModules[ShaderStage::NumGraphicsStages];
1794 Вызывает PSO->GetOrCreateShaderModules(ShaderModules, Shaders)
1797 Объявляет — VkGraphicsPipelineCreateInfo PipelineInfo;
1798 Вызывает ZeroVulkanStruct(PipelineInfo, VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO)
1799 Записывает в PipelineInfo.layout значение PSO->Layout->GetPipelineLayout()
1802 Объявляет — VkPipelineColorBlendStateCreateInfo CBInfo;
1803 Вызывает ZeroVulkanStruct(CBInfo, VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO)
1804 Записывает в CBInfo.attachmentCount значение GfxEntry->ColorAttachmentStates.Num()
1805 Объявляет — VkPipelineColorBlendAttachmentState BlendStates[MaxSimultaneousRenderTargets];
1806 Вызывает FMemory::Memzero(BlendStates)
1807 Объявляет — uint32 ColorWriteMask = 0xffffffff;
1808 Если (Shaders[ShaderStage::Pixel])
1810   Записывает в ColorWriteMask значение Shaders[ShaderStage::Pixel]->CodeHeader.InOutMask
1812 Цикл — for (int32 Index = 0; Index < GfxEntry->ColorAttachmentStates.Num(); ++Index)
1814   Вызывает GfxEntry->ColorAttachmentStates[Index].WriteInto(BlendStates[Index])
1816   Если (0 == (ColorWriteMask & 1))
1818     Записывает в BlendStates[Index].colorWriteMask значение 0
1820   Обновляет ColorWriteMask операцией >>= с 1
1822 Записывает в CBInfo.pAttachments значение BlendStates
1823 Записывает в CBInfo.blendConstants[0] значение 1.0f
1824 Записывает в CBInfo.blendConstants[1] значение 1.0f
1825 Записывает в CBInfo.blendConstants[2] значение 1.0f
1826 Записывает в CBInfo.blendConstants[3] значение 1.0f
1829 Объявляет — VkPipelineViewportStateCreateInfo VPInfo;
1830 Вызывает ZeroVulkanStruct(VPInfo, VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO)
1831 Записывает в VPInfo.viewportCount значение Device->GetOptionalExtensions().HasEXTExtendedDynamicState1 ? 0: 1
1832 Записывает в VPInfo.scissorCount значение Device->GetOptionalExtensions().HasEXTExtendedDynamicState1 ? 0 : 1
1835 Объявляет — VkPipelineMultisampleStateCreateInfo MSInfo;
1836 Вызывает ZeroVulkanStruct(MSInfo, VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO)
1837 Записывает в MSInfo.rasterizationSamples значение (VkSampleCountFlagBits)FMath::Max<uint16>(1u, GfxEntry->RasterizationSamples)
1838 Записывает в MSInfo.alphaToCoverageEnable значение GfxEntry->UseAlphaToCoverage
1840 Объявляет — VkPipelineShaderStageCreateInfo ShaderStages[ShaderStage::NumGraphicsStages];
1841 Вызывает FMemory::Memzero(ShaderStages)
1842 Записывает в PipelineInfo.stageCount значение 0
1843 Записывает в PipelineInfo.pStages значение ShaderStages
1845 Объявляет — ANSICHAR EntryPoints[ShaderStage::NumGraphicsStages][24];
1846 Объявляет — VkPipelineShaderStageRequiredSubgroupSizeCreateInfo RequiredSubgroupSizeCreateInfo[ShaderStage::NumGraphicsStages];
1847 Объявляет — VkSpecializationInfo SpecializationInfo[ShaderStage::NumGraphicsStages];
1848 Объявляет — VkShaderDescriptorSetAndBindingMappingInfoEXT BindingMappingInfo[ShaderStage::NumGraphicsStages];
1849 Цикл — for (int32 ShaderStage = 0; ShaderStage < ShaderStage::NumGraphicsStages; ++ShaderStage)
1851   Если (!ShaderModules[ShaderStage].IsValid() || (Shaders[ShaderStage] == nullptr))
1853     Переходит к следующей итерации — continue;
1855   Объявляет — const ShaderStage::EStage CurrStage = (ShaderStage::EStage)ShaderStage;
1857   Записывает в ShaderStages[PipelineInfo.stageCount].sType значение VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO
1858   Объявляет — const VkShaderStageFlagBits Stage = UEFrequencyToVKStageBit(ShaderStage::GetFrequencyForGfxStage(CurrStage));
1859   Записывает в ShaderStages[PipelineInfo.stageCount].stage значение Stage
1860   Записывает в ShaderStages[PipelineInfo.stageCount].module значение ShaderModules[CurrStage]->GetVkShaderModule()
1861   Вызывает Shaders[ShaderStage]->GetEntryPoint(EntryPoints[PipelineInfo.stageCount], 24)
1862   Записывает в ShaderStages[PipelineInfo.stageCount].pName значение EntryPoints[PipelineInfo.stageCount]
1864   Объявляет — const FVulkanShaderHeader& ShaderHeader = Shaders[ShaderStage]->GetCodeHeader();
1865   Если (Device->GetOptionalExtensions().HasEXTSubgroupSizeControl)
1867     Если (ShaderHeader.WaveSize > 0)
1870       Объявляет — const VkPhysicalDeviceSubgroupSizeControlPropertiesEXT& SubgroupSizeControlProperties = Device->GetOptionalExtensionProperties().SubgroupSizeControlProperties;
1871       Объявляет — const bool bSupportedStage = (VKHasAllFlags(SubgroupSizeControlProperties.requiredSubgroupSizeStages, Stage));
1872       Объявляет — const bool bSupportedSize = ((ShaderHeader.WaveSize >= SubgroupSizeControlProperties.minSubgroupSize) && (ShaderHeader.WaveSize <= SubgroupSizeControlProperties.maxSubgroupSize));
1873       Если (bSupportedStage && bSupportedSize)
1875         Записывает в RequiredSubgroupSizeCreateInfo[PipelineInfo.stageCount] значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO, .pNext = nullptr, .requiredSubgroupSize = ShaderHeader.WaveSize }
1880         Вызывает AddToPNext(ShaderStages[PipelineInfo.stageCount], RequiredSubgroupSizeCreateInfo[PipelineInfo.stageCount])
1885   Объявляет — const uint32 NumSpecConsts = PSO->SpecializationConstants[ShaderStage].Num();
1886   Вызывает checkf(NumSpecConsts < MaxNumSpecializationConstants, TEXT("Exceeded maximum number of specialization constants!  Raise FVulkanPipelineStateCacheManager::MaxNumSpecializationConstants."))
1887   Если (NumSpecConsts)
1889     Записывает в SpecializationInfo[ShaderStage] значение { .mapEntryCount = NumSpecConsts, .pMapEntries = SpecializationMapEntries.GetData(), .dataSize = PSO->SpecializationConstants[ShaderStage].NumBytes(), .pData = PSO->SpecializationConstants[ShaderStage].GetData() }
1896     Записывает в ShaderStages[PipelineInfo.stageCount].pSpecializationInfo значение &SpecializationInfo[ShaderStage]
1899   Если (Device->GetBindlessDescriptorManager()->UseDescriptorHeaps())
1901     Объявляет — TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device->GetBindlessDescriptorManager()->GetBindingMappings(ShaderStage::GetFrequencyForGfxStage(CurrStage), (ShaderHeader.PackedGlobalsSize > 0));
1902     Записывает в BindingMappingInfo[PipelineInfo.stageCount] значение { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }
1909     Вызывает AddToPNext(ShaderStages[PipelineInfo.stageCount], BindingMappingInfo[PipelineInfo.stageCount])
1912   Операция — PipelineInfo.stageCount++
1915 Вызывает check(PipelineInfo.stageCount != 0)
1918 Объявляет — VkPipelineVertexInputStateCreateInfo VBInfo;
1919 Вызывает ZeroVulkanStruct(VBInfo, VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO)
1920 Объявляет — TArray<VkVertexInputBindingDescription, TInlineAllocator<32>> VBBindings;
1921 Перебор — for (const FGfxPipelineDesc::FVertexBinding& SourceBinding : GfxEntry->VertexBindings)
1923   Объявляет — VkVertexInputBindingDescription& Binding = VBBindings.AddDefaulted_GetRef();
1924   Вызывает SourceBinding.WriteInto(Binding)
1926 Записывает в VBInfo.vertexBindingDescriptionCount значение VBBindings.Num()
1927 Записывает в VBInfo.pVertexBindingDescriptions значение VBBindings.GetData()
1928 Объявляет — TArray<VkVertexInputAttributeDescription, TInlineAllocator<32>> VBAttributes;
1929 Перебор — for (const FGfxPipelineDesc::FVertexAttribute& SourceAttr : GfxEntry->VertexAttributes)
1931   Объявляет — VkVertexInputAttributeDescription& Attr = VBAttributes.AddDefaulted_GetRef();
1932   Вызывает SourceAttr.WriteInto(Attr)
1934 Записывает в VBInfo.vertexAttributeDescriptionCount значение VBAttributes.Num()
1935 Записывает в VBInfo.pVertexAttributeDescriptions значение VBAttributes.GetData()
1936 Записывает в PipelineInfo.pVertexInputState значение &VBInfo
1938 Записывает в PipelineInfo.pColorBlendState значение &CBInfo
1939 Записывает в PipelineInfo.pMultisampleState значение &MSInfo
1940 Записывает в PipelineInfo.pViewportState значение &VPInfo
1942 Объявляет — VkPipelineRenderingCreateInfo PipelineRenderingCreateInfo;
1943 Объявляет — TStaticArray<VkFormat, MaxSimultaneousRenderTargets> ColorAttachmentFormats;
1944 Объявляет — VkRenderingInputAttachmentIndexInfo InputAttachmentIndexInfo;
1945 Если (Device->GetOptionalExtensions().HasKHRDynamicRendering)
1947   Вызывает ZeroVulkanStruct(PipelineRenderingCreateInfo, VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO)
1948   Вызывает FillDynamicRenderingCreateInfo(PSO->Desc.RenderTargets, PipelineRenderingCreateInfo, ColorAttachmentFormats)
1949   Вызывает AddToPNext(PipelineInfo, PipelineRenderingCreateInfo)
1951   Записывает в InputAttachmentIndexInfo значение GetDefaultRenderingInputAttachmentIndexInfo(PSO->Desc.RenderTargets.NumColorAttachments)
1952   Вызывает AddToPNext(PipelineInfo, InputAttachmentIndexInfo)
1954 Иначе
1956   Записывает в PipelineInfo.renderPass значение PSO->RenderPass->GetHandle()
1959 Записывает в PipelineInfo.subpass значение GfxEntry->SubpassIndex
1961 Объявляет — VkPipelineInputAssemblyStateCreateInfo InputAssembly;
1962 Вызывает ZeroVulkanStruct(InputAssembly, VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO)
1963 Записывает в InputAssembly.topology значение (VkPrimitiveTopology)GfxEntry->Topology
1965 Записывает в PipelineInfo.pInputAssemblyState значение &InputAssembly
1967 Объявляет — VkPipelineRasterizationStateCreateInfo RasterizerState;
1968 Вызывает FVulkanRasterizerState::ResetCreateInfo(RasterizerState)
1969 Вызывает GfxEntry->Rasterizer.WriteInto(RasterizerState)
1971 Объявляет — VkPipelineDepthStencilStateCreateInfo DepthStencilState;
1972 Вызывает ZeroVulkanStruct(DepthStencilState, VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO)
1973 Вызывает GfxEntry->DepthStencil.WriteInto(DepthStencilState)
1975 Записывает в PipelineInfo.pRasterizationState значение &RasterizerState
1976 Записывает в PipelineInfo.pDepthStencilState значение &DepthStencilState
1978 Объявляет — VkPipelineDynamicStateCreateInfo DynamicState;
1979 Вызывает ZeroVulkanStruct(DynamicState, VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO)
1980 Объявляет — TArray<VkDynamicState> DynamicStatesEnabled = FillDynamicStates(*PSO->Device, *GfxEntry);
1981 Записывает в DynamicState.pDynamicStates значение DynamicStatesEnabled.GetData()
1982 Записывает в DynamicState.dynamicStateCount значение DynamicStatesEnabled.Num()
1983 Записывает в PipelineInfo.pDynamicState значение &DynamicState
1985 Объявляет — const bool bUsingVariableRateShading = (PSO->Desc.ShadingRate != EVRSShadingRate::VRSSR_1x1) || (PSO->Desc.RenderTargets.bHasFragmentDensityAttachment && PSO->Desc.Combiner != EVRSRateCombiner::VRSRB_Passthrough);
1988 Объявляет — VkPipelineFragmentShadingRateStateCreateInfoKHR PipelineFragmentShadingRate;
1989 Если (GRHISupportsPipelineVariableRateShading && GRHIVariableRateShadingImageDataType == VRSImage_Palette && bUsingVariableRateShading)
1991   Объявляет — const VkExtent2D FragmentSize = Device->GetBestMatchedFragmentSize(PSO->Desc.ShadingRate);
1992   Объявляет — VkFragmentShadingRateCombinerOpKHR PipelineToPrimitiveCombinerOperation = FragmentCombinerOpMap[(uint8)PSO->Desc.Combiner];
1994   Вызывает ZeroVulkanStruct(PipelineFragmentShadingRate, VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR)
1995   Записывает в PipelineFragmentShadingRate.fragmentSize значение FragmentSize
1996   Записывает в PipelineFragmentShadingRate.combinerOps[0] значение PipelineToPrimitiveCombinerOperation
1997   Записывает в PipelineFragmentShadingRate.combinerOps[1] значение VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MAX_KHR
1999   Вызывает AddToPNext(PipelineInfo, PipelineFragmentShadingRate)
2002 Объявляет — VkPipelineCreateFlags2CreateInfo Flags2CreateInfo;
2003 Если (PSO->UsesBindless())
2005   Записывает в Flags2CreateInfo значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = nullptr, .flags = PipelineInfo.flags | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() }
2011   Записывает в PipelineInfo.flags значение 0
2013   Вызывает AddToPNext(PipelineInfo, Flags2CreateInfo)
2016 Объявляет — VkResult Result = VK_ERROR_INITIALIZATION_FAILED;
2018 Объявляет — double BeginTime = FPlatformTime::Seconds();
2020 Записывает в Result значение CreateVKPipeline(PSO, Shaders, PipelineInfo, PSOCompileType)
2022 Если (Result != VK_SUCCESS)
2024   Объявляет — FString ShaderHashes = GfxShaderHashesToString(Shaders);
2026   Вызывает UE_LOGF(LogVulkanRHI, Error, "Failed to create graphics pipeline.\nShaders in pipeline: %ls", *ShaderHashes)
2027   Возвращает false
2030 Объявляет — double EndTime = FPlatformTime::Seconds();
2031 Объявляет — double Delta = EndTime - BeginTime;
2032 Если (Delta > HitchTime)
2034   Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Hitchy gfx pipeline key CS (%.3f ms)", (float)(Delta * 1000.0))
2037 Вызывает INC_DWORD_STAT(STAT_VulkanNumPSOs)
2038 Возвращает true
```

<a id="sym-1599322"></a>

## CreatePSOWithExternalService

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2043 · function

```
VkResult CreatePSOWithExternalService(FVulkanDevice * Device,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],const VkGraphicsPipelineCreateInfo & PipelineInfo,VkPipelineCache DestPipelineCache,FRWLock & PipelineLock)
```

AST · строки 2043–2096

```
2045 Объявляет — VkResult Result = VK_ERROR_INITIALIZATION_FAILED;
2046 Объявляет — FVulkanShader::FSpirvCode VS = PSO->GetPatchedSpirvCode(Shaders[ShaderStage::Vertex]);
2047 Объявляет — FVulkanShader::FSpirvCode PS = PSO->GetPatchedSpirvCode(Shaders[ShaderStage::Pixel]);
2048 Объявляет — TArrayView<uint32_t> VSCode = VS.GetCodeView();
2049 Объявляет — TArrayView<uint32_t> PSCode = PS.GetCodeView();
2050 Объявляет — size_t AfterSize = 0;
2052 Объявляет — VkPipelineCache LocalPipelineCache = VK_NULL_HANDLE;
2053 Объявляет — const FGfxPipelineDesc* GfxEntry = &PSO->Desc;
2055 Объявляет — TArray<uint8> InitialCacheData;
2056 Объявляет — bool bSupplyDestPSOCacheData = false;
2057 Если ( bSupplyDestPSOCacheData )
2059   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_ExternalInitialCache)
2060   Объявляет — FRWScopeLock Lock(PipelineLock, SLT_Write);
2061   Объявляет — size_t InitialCacheSize = 0;
2062   Вызывает VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), DestPipelineCache, &InitialCacheSize, nullptr)
2063   Вызывает InitialCacheData.SetNumUninitialized(InitialCacheSize)
2064   Вызывает VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), DestPipelineCache, &InitialCacheSize, InitialCacheData.GetData())
2067 Объявляет — TArray<uint8> HashBytes;
2068 Вызывает HashBytes.SetNumZeroed(sizeof(FShaderHash::Hash) * 2)
2069 Если (Shaders[ShaderStage::Vertex])
2071   Вызывает FMemory::Memcpy(HashBytes.GetData(), &static_cast<FVulkanVertexShader*>(Shaders[ShaderStage::Vertex])->GetHash().Hash, sizeof(FShaderHash::Hash))
2073 Если (Shaders[ShaderStage::Pixel])
2075   Вызывает FMemory::Memcpy(HashBytes.GetData()+sizeof(FShaderHash::Hash), &static_cast<FVulkanPixelShader*>(Shaders[ShaderStage::Pixel])->GetHash().Hash, sizeof(FShaderHash::Hash))
2078 Объявляет — FString FailLog;
2079 Записывает в LocalPipelineCache значение FVulkanPlatform::PrecompilePSO(Device, HashBytes, InitialCacheData, PSOCompileType, &PipelineInfo, GfxEntry, &PSO->RenderPass->GetLayout(), VSCode, PSCode, AfterSize,&FailLog)
2081 Если (ensure(LocalPipelineCache != VK_NULL_HANDLE))
2084   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_ExternalMergeResult)
2085   Объявляет — FRWScopeLock Lock(PipelineLock, SLT_Write);
2086   Записывает в Result значение VK_SUCCESS
2087   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMergePipelineCaches(Device->GetHandle(), DestPipelineCache, 1, &LocalPipelineCache))
2089   Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), LocalPipelineCache, VULKAN_CPU_ALLOCATOR)
2091 Иначе
2093   Вызывает UE_LOGF(LogVulkanRHI, Error, "Android RemoteCompileServices Failed to create graphics pipeline (%ls).\nShaders in pipeline %ls",*FailLog, *GfxShaderHashesToString(Shaders))
2095 Возвращает Result
```

<a id="sym-1599323"></a>

## FVulkanPipelineStateCacheManager::CreateVKPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2099 · function

```
VkResult FVulkanPipelineStateCacheManager::CreateVKPipeline(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],const VkGraphicsPipelineCreateInfo & PipelineInfo,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

AST · строки 2099–2327

```
2101 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
2103   Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
2104   Объявляет — auto AddToCrash = [Shaders, ThreadId, PSOCompileType](FCrashContextExtendedWriter& Writer) { const bool bIsPrecompileJob = PSOCompileType != FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NotSet; TArrayView<FVulkanShader*> ShaderView(Shaders, ShaderStage::NumGraphicsStages); TCHAR ExtraString[64] = { 0 }; FCString::Snprintf(ExtraString, UE_ARRAY_COUNT(ExtraString), TEXT("(tid:%u, pt %d)"), ThreadId, (int32)PSOCompileType); FVulkanPlatform::OnCreatePipelineCrash(Writer, ShaderView, ExtraString, bIsPrecompileJob); };
2115   Вызывает UE_ADD_CRASH_CONTEXT_SCOPE((GEnableGfxPipelineCrashContext ? MoveTemp(AddToCrash) : TUniqueFunction<void(FCrashContextExtendedWriter&)>([](FCrashContextExtendedWriter&) {})))
2118 Объявляет — bool bIsPrecompileJob = PSOCompileType != FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NotSet;
2119 Если (FVulkanChunkedPipelineCacheManager::IsEnabled())
2121   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_VKPIPELINE)
2125   Записывает в PSO->PipelineCacheSize значение 20 * 1024
2126   Возвращает FVulkanChunkedPipelineCacheManager::Get().CreatePSO(PSO, bIsPrecompileJob, FVulkanChunkedPipelineCacheManager::FPSOCreateCallbackFunc<FVulkanGraphicsPipelineState>( [&](FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams<FVulkanGraphicsPipelineState>& Params) { FVulkanGraphicsPipelineState* PSO = Params.PSO; VkPipelineCache& PipelineCache = Params.DestPipelineCache; FVulkanChunkedPipelineCacheManager::EPSOOperation PSOOperation = Params.PSOOperation; check(PSO->VulkanPipeline == 0); check(PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateAndStorePSO || PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateIfPresent); VkResult Result = VK_ERROR_UNKNOWN; if(PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateIfPresent) { const bool bCanTestForExistence = Device->GetOptionalExtensions().HasEXTPipelineCreationCacheControl; if (bCanTestForExistence) { QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_TestCreate); FRWScopeLock Lock(Params.DestPipelineCacheLock, SLT_ReadOnly); VkGraphicsPipelineCreateInfo TestPipelineInfo = PipelineInfo; TestPipelineInfo.flags |= VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT_EXT; Result = VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), PipelineCache, 1, &TestPipelineInfo, VULKAN_CPU_ALLOCATOR, &PSO->VulkanPipeline); } else { // if we cant test we must create. Result = VK_PIPELINE_COMPILE_REQUIRED_EXT; } return Result; } QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_vkCreateGraphicsPipeline); #if PLATFORM_ANDROID if (FVulkanAndroidPlatform::AreRemoteCompileServicesActive() && bIsPrecompileJob) { QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_ExternalCreate); Result = CreatePSOWithExternalService(Device, PSOCompileType, PSO, Shaders, PipelineInfo, PipelineCache, Params.DestPipelineCacheLock); } // if the external service did not produce a result the following will create it in-process as a best effort fallback. #endif if (Result != VK_SUCCESS) //-V547 { QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_vkCreate); FRWScopeLock Lock(Params.DestPipelineCacheLock, SLT_ReadOnly); Result = VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), PipelineCache, 1, &PipelineInfo, VULKAN_CPU_ALLOCATOR, &PSO->VulkanPipeline); } return Result; }))
2175 Объявляет — VkPipeline* Pipeline = &PSO->VulkanPipeline;
2177 Объявляет — FPipelineCache& Cache = bIsPrecompileJob ? CurrentPrecompilingPSOCache : GlobalPSOCache;
2179 Объявляет — VkPipelineCache LocalPipelineCache = VK_NULL_HANDLE;
2180 Объявляет — VkResult Result = VK_ERROR_INITIALIZATION_FAILED;
2181 Объявляет — uint32 PSOSize = 0;
2182 Объявляет — bool bWantPSOSize = false;
2183 Объявляет — const FGfxPipelineDesc* GfxEntry = &PSO->Desc;
2184 Объявляет — uint64 ShaderHash = 0;
2185 Объявляет — bool bValidateServicePSO = false;
2186 Если (bUseLRU)
2188   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanPSOLRUSizeLookup)
2190   Ветка препроцессора — #if VULKAN_USE_SHADERKEYS
2191     Записывает в ShaderHash значение GfxEntry->ShaderKeyShared
2192     Ветка препроцессора — #else
2193       Записывает в ShaderHash значение GfxEntry->ShaderHashes.Hash
2196   Объявляет — FScopeLock Lock(&LRUCS);
2197   Объявляет — FVulkanPipelineSize* Found = LRU2SizeList.Find(ShaderHash);
2198   Если (Found)
2200     Записывает в PSOSize значение Found->PipelineSize
2202   Иначе
2204     Записывает в bWantPSOSize значение true
2209 Ветка препроцессора — #if PLATFORM_ANDROID
2210   Если (bIsPrecompileJob && FVulkanAndroidPlatform::AreRemoteCompileServicesActive() /*&& CVarPipelineLRUCacheEvictBinary.GetValueOnAnyThread()*/)
2213     Объявляет — FVulkanShader::FSpirvCode VS = PSO->GetPatchedSpirvCode(Shaders[ShaderStage::Vertex]);
2214     Объявляет — FVulkanShader::FSpirvCode PS = PSO->GetPatchedSpirvCode(Shaders[ShaderStage::Pixel]);
2215     Объявляет — TArrayView<uint32_t> VSCode = VS.GetCodeView();
2216     Объявляет — TArrayView<uint32_t> PSCode = PS.GetCodeView();
2217     Объявляет — size_t AfterSize = 0;
2218     Объявляет — FString FailLog;
2219     Записывает в LocalPipelineCache значение FVulkanPlatform::PrecompilePSO(Device, MakeArrayView<uint8>(nullptr,0), MakeArrayView<uint8>(nullptr, 0), PSOCompileType, &PipelineInfo, GfxEntry, &PSO->RenderPass->GetLayout(), VSCode, PSCode, AfterSize,&FailLog)
2221     Если (ensure(LocalPipelineCache != VK_NULL_HANDLE))
2223       Записывает в Pipeline[0] значение VK_NULL_HANDLE
2224       Записывает в Result значение VK_SUCCESS
2228       Если (bValidateServicePSO)
2230         Записывает в Result значение VK_ERROR_INITIALIZATION_FAILED
2231         Записывает в bWantPSOSize значение true
2232         Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), LocalPipelineCache, VULKAN_CPU_ALLOCATOR)
2233         Записывает в LocalPipelineCache значение VK_NULL_HANDLE
2236       Если (bWantPSOSize)
2238         Записывает в PSOSize значение AfterSize
2241     Иначе
2243       Объявляет — FString ShaderHashes = GfxShaderHashesToString(Shaders);
2244       Вызывает UE_LOGF(LogVulkanRHI, Error, "Android RemoteCompileServices Failed to create graphics pipeline (%ls).\nShaders in pipeline: %ls", *FailLog, *ShaderHashes)
2250 Если (Result != VK_SUCCESS)
2252   Если (bWantPSOSize)
2254     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanPSOCreationTimeLRU)
2258     Объявляет — VkPipelineCacheCreateInfo PipelineCacheInfo;
2259     Вызывает ZeroVulkanStruct(PipelineCacheInfo, VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO)
2260     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreatePipelineCache(Device->GetHandle(), &PipelineCacheInfo, VULKAN_CPU_ALLOCATOR, &LocalPipelineCache))
2261     Записывает в Result значение VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), LocalPipelineCache, 1, &PipelineInfo, VULKAN_CPU_ALLOCATOR, Pipeline)
2262     Если (bValidateServicePSO)
2264       Объявляет — size_t Diff = 0;
2265       Если (ensure(LocalPipelineCache != VK_NULL_HANDLE))
2267         Вызывает VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), LocalPipelineCache, &Diff, nullptr)
2269       Вызывает UE_CLOGF(Diff != PSOSize, LogVulkanRHI, Warning, "PSO service size mismatches engine size! [PSOService = %d, Game Process = %zu]", PSOSize, Diff)
2272   Иначе
2274     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPSOVulkanCreationTime)
2275     Объявляет — FScopedPipelineCache PipelineCacheShared = Cache.Get(EPipelineCacheAccess::Shared);
2276     Записывает в Result значение VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), PipelineCacheShared.Get(), 1, &PipelineInfo, VULKAN_CPU_ALLOCATOR, Pipeline)
2280 Если (LocalPipelineCache != VK_NULL_HANDLE)
2282   Если (bWantPSOSize)
2284     Объявляет — FScopeLock Lock(&LRUCS);
2285     Объявляет — FVulkanPipelineSize* Found = LRU2SizeList.Find(ShaderHash);
2286     Если (Found == nullptr)
2288       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_Calc_LRU_Size)
2289       Объявляет — size_t Diff = 0;
2291       Если (LocalPipelineCache != VK_NULL_HANDLE)
2293         Вызывает VulkanRHI::vkGetPipelineCacheData(Device->GetHandle(), LocalPipelineCache, &Diff, nullptr)
2296       Если (!Diff)
2298         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Shader size was computed as zero, using 20k instead.")
2299         Записывает в Diff значение 20 * 1024
2301       Объявляет — FVulkanPipelineSize PipelineSize;
2302       Записывает в PipelineSize.ShaderHash значение ShaderHash
2303       Записывает в PipelineSize.PipelineSize значение (uint32)Diff
2304       Вызывает LRU2SizeList.Add(ShaderHash, PipelineSize)
2305       Записывает в PSOSize значение Diff
2307     Иначе
2309       Записывает в PSOSize значение Found->PipelineSize
2313   Объявляет — FScopedPipelineCache PipelineCacheExclusive = Cache.Get(EPipelineCacheAccess::Exclusive);
2314   Если (PipelineCacheExclusive.Get() != VK_NULL_HANDLE)
2316     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanPSOCacheMerge)
2317     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkMergePipelineCaches(Device->GetHandle(), PipelineCacheExclusive.Get(), 1, &LocalPipelineCache))
2319   Вызывает VulkanRHI::vkDestroyPipelineCache(Device->GetHandle(), LocalPipelineCache, VULKAN_CPU_ALLOCATOR)
2322 Вызывает VERIFYVULKANRESULT(Result)
2324 Записывает в PSO->PipelineCacheSize значение PSOSize
2326 Возвращает Result
```

<a id="sym-1599324"></a>

## FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0402

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2105 · function

```
FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0402(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 2105–2113

```
2104 Захват лямбды — [Shaders, ThreadId, PSOCompileType]
2106 Объявляет — const bool bIsPrecompileJob = PSOCompileType != FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NotSet;
2107 Объявляет — TArrayView<FVulkanShader*> ShaderView(Shaders, ShaderStage::NumGraphicsStages);
2109 Объявляет — TCHAR ExtraString[64] = { 0 };
2110 Вызывает FCString::Snprintf(ExtraString, UE_ARRAY_COUNT(ExtraString), TEXT("(tid:%u, pt %d)"), ThreadId, (int32)PSOCompileType)
2112 Вызывает FVulkanPlatform::OnCreatePipelineCrash(Writer, ShaderView, ExtraString, bIsPrecompileJob)
```

<a id="sym-1599325"></a>

## FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0502

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2115 · function

```
FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0502(FCrashContextExtendedWriter&)
```

Лямбда AST · строки 2115–2115

```
2115 Захват лямбды — []
2115 Пустое тело функции.
```

<a id="sym-1599326"></a>

## FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0602

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2128 · function

```
FVulkanPipelineStateCacheManager::CreateVKPipeline::__anon8bf8cfbd0602(FVulkanChunkedPipelineCacheManager::FPSOCreateFuncParams<FVulkanGraphicsPipelineState>& Params)
```

Лямбда AST · строки 2128–2172

```
2127 Захват лямбды — [&]
2129 Объявляет — FVulkanGraphicsPipelineState* PSO = Params.PSO;
2130 Объявляет — VkPipelineCache& PipelineCache = Params.DestPipelineCache;
2131 Объявляет — FVulkanChunkedPipelineCacheManager::EPSOOperation PSOOperation = Params.PSOOperation;
2133 Вызывает check(PSO->VulkanPipeline == 0)
2134 Вызывает check(PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateAndStorePSO || PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateIfPresent)
2135 Объявляет — VkResult Result = VK_ERROR_UNKNOWN;
2137 Если (PSOOperation == FVulkanChunkedPipelineCacheManager::EPSOOperation::CreateIfPresent)
2139   Объявляет — const bool bCanTestForExistence = Device->GetOptionalExtensions().HasEXTPipelineCreationCacheControl;
2140   Если (bCanTestForExistence)
2142     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_TestCreate)
2143     Объявляет — FRWScopeLock Lock(Params.DestPipelineCacheLock, SLT_ReadOnly);
2144     Объявляет — VkGraphicsPipelineCreateInfo TestPipelineInfo = PipelineInfo;
2145     Обновляет TestPipelineInfo.flags операцией |= с VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT_EXT
2146     Записывает в Result значение VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), PipelineCache, 1, &TestPipelineInfo, VULKAN_CPU_ALLOCATOR, &PSO->VulkanPipeline)
2148   Иначе
2151     Записывает в Result значение VK_PIPELINE_COMPILE_REQUIRED_EXT
2153   Возвращает Result
2156 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_vkCreateGraphicsPipeline)
2157 Ветка препроцессора — #if PLATFORM_ANDROID
2158   Если (FVulkanAndroidPlatform::AreRemoteCompileServicesActive() && bIsPrecompileJob)
2160     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_ExternalCreate)
2161     Записывает в Result значение CreatePSOWithExternalService(Device, PSOCompileType, PSO, Shaders, PipelineInfo, PipelineCache, Params.DestPipelineCacheLock)
2165 Если (Result != VK_SUCCESS)
2167   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_vkCreate)
2168   Объявляет — FRWScopeLock Lock(Params.DestPipelineCacheLock, SLT_ReadOnly);
2169   Записывает в Result значение VulkanRHI::vkCreateGraphicsPipelines(Device->GetHandle(), PipelineCache, 1, &PipelineInfo, VULKAN_CPU_ALLOCATOR, &PSO->VulkanPipeline)
2171 Возвращает Result
```

<a id="sym-1599327"></a>

## FVulkanPipelineStateCacheManager::CreateRayTracingPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2329 · function

```
VkResult FVulkanPipelineStateCacheManager::CreateRayTracingPipeline(const VkRayTracingPipelineCreateInfoKHR & CreateInfo,bool bIsPartial,VkPipeline & OutPipeline)
```

AST · строки 2329–2356

```
2331 Если (bIsPartial)
2333   Объявляет — FScopedPipelineCache PipelineCacheShared = CurrentPrecompilingPSOCache.Get(EPipelineCacheAccess::Shared);
2334   Если (PipelineCacheShared.Get() != VK_NULL_HANDLE)
2336     Возвращает VulkanDynamicAPI::vkCreateRayTracingPipelinesKHR( Device->GetHandle(), VK_NULL_HANDLE, // Deferred Operation PipelineCacheShared.Get(), // Pipeline Cache 1, &CreateInfo, VULKAN_CPU_ALLOCATOR, &OutPipeline)
2347 Объявляет — FScopedPipelineCache PipelineCacheShared = GlobalPSOCache.Get(EPipelineCacheAccess::Shared);
2348 Возвращает VulkanDynamicAPI::vkCreateRayTracingPipelinesKHR( Device->GetHandle(), VK_NULL_HANDLE, // Deferred Operation PipelineCacheShared.Get(), // Pipeline Cache 1, &CreateInfo, VULKAN_CPU_ALLOCATOR, &OutPipeline)
```

<a id="sym-1599328"></a>

## FVulkanPipelineStateCacheManager::DestroyCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2358 · function

```
void FVulkanPipelineStateCacheManager::DestroyCache()
```

AST · строки 2358–2378

```
2360 Объявляет — VkDevice DeviceHandle = Device->GetHandle();
2362 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_DestroyCache_PSOLock)
2363 Объявляет — FScopeLock Lock1(&GraphicsPSOLockedCS);
2364 Объявляет — int idx = 0;
2365 Перебор — for (auto& Pair : GraphicsPSOLockedMap)
2367   Объявляет — FVulkanGraphicsPipelineState* Pipeline = Pair.Value;
2368   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Leaked PSO %05d: RefCount=%d Handle=0x%p\n"), idx++, Pipeline->GetRefCount(), Pipeline)
2370 Вызывает LRU2SizeList.Reset()
2372 Ветка препроцессора — #if LRU_DEBUG
2373   Вызывает LRUDump()
2377 Вызывает ComputePipelineEntries.Reset()
```

<a id="sym-1599329"></a>

## FVulkanPipelineStateCacheManager::RebuildCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2380 · function

```
void FVulkanPipelineStateCacheManager::RebuildCache()
```

AST · строки 2380–2387

```
2382 Если (IsInGameThread())
2384   Вызывает FlushRenderingCommands()
2386 Вызывает DestroyCache()
```

<a id="sym-1599330"></a>

## FVulkanShaderHashes::FVulkanShaderHashes

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2389 · function

```
FVulkanShaderHashes::FVulkanShaderHashes(const FGraphicsPipelineStateInitializer & PSOInitializer)
```

AST · строки 2389–2401

```
2391 Записывает в Stages[ShaderStage::Vertex] значение GetShaderHash<FRHIVertexShader, FVulkanVertexShader>(PSOInitializer.BoundShaderState.VertexShaderRHI)
2392 Записывает в Stages[ShaderStage::Pixel] значение GetShaderHash<FRHIPixelShader, FVulkanPixelShader>(PSOInitializer.BoundShaderState.PixelShaderRHI)
2393 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2394   Записывает в Stages[ShaderStage::Mesh] значение GetShaderHash<FRHIMeshShader, FVulkanMeshShader>(PSOInitializer.BoundShaderState.GetMeshShader())
2395   Записывает в Stages[ShaderStage::Task] значение GetShaderHash<FRHIAmplificationShader, FVulkanTaskShader>(PSOInitializer.BoundShaderState.GetAmplificationShader())
2397 Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
2398   Записывает в Stages[ShaderStage::Geometry] значение GetShaderHash<FRHIGeometryShader, FVulkanGeometryShader>(PSOInitializer.BoundShaderState.GetGeometryShader())
2400 Вызывает Finalize()
```

<a id="sym-1599331"></a>

## FVulkanShaderHashes::FVulkanShaderHashes

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2403 · function

```
FVulkanShaderHashes::FVulkanShaderHashes()
```

AST · строки 2403–2407

```
2405 Вызывает FMemory::Memzero(Stages)
2406 Записывает в Hash значение 0
```

<a id="sym-1599332"></a>

## FVulkanPipelineStateCacheManager::FindOrAddLayout

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2409 · function

```
FVulkanLayout * FVulkanPipelineStateCacheManager::FindOrAddLayout(const FVulkanDescriptorSetsLayoutInfo & DescriptorSetLayoutInfo,bool bGfxLayout,bool bUsesBindless)
```

AST · строки 2409–2424

```
2411 Объявляет — FScopeLock Lock(&LayoutMapCS);
2412 Если (FVulkanLayout** FoundLayout = LayoutMap.Find(DescriptorSetLayoutInfo))
2414   Вызывает check(bGfxLayout == (*FoundLayout)->IsGfxLayout())
2415   Возвращает *FoundLayout
2418 Объявляет — FVulkanLayout* Layout = new FVulkanLayout(*Device, bGfxLayout, bUsesBindless);
2419 Вызывает Layout->DescriptorSetLayout.CopyFrom(DescriptorSetLayoutInfo)
2420 Вызывает Layout->Compile(DSetLayoutMap)
2422 Вызывает LayoutMap.Add(DescriptorSetLayoutInfo, Layout)
2423 Возвращает Layout
```

<a id="sym-1599333"></a>

## UEToVulkanTopologyType

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2426 · function

```
VkPrimitiveTopology UEToVulkanTopologyType(EPrimitiveType PrimitiveType)
```

AST · строки 2426–2444

```
2428 Выбор ветви — switch (PrimitiveType)
2430   Ветка PT_PointList
2431     Возвращает VK_PRIMITIVE_TOPOLOGY_POINT_LIST
2432   Ветка PT_LineList
2433     Возвращает VK_PRIMITIVE_TOPOLOGY_LINE_LIST
2434   Ветка PT_TriangleList
2435     Возвращает VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST
2436   Ветка PT_TriangleStrip
2437     Возвращает VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP
2438   Ветка default
2439     Вызывает checkf(false, TEXT("Unsupported EPrimitiveType %d"), (uint32)PrimitiveType)
2440     Выходит из ближайшего цикла или switch — break;
2443 Возвращает VK_PRIMITIVE_TOPOLOGY_MAX_ENUM
```

<a id="sym-1599334"></a>

## FVulkanPipelineStateCacheManager::CreateGfxEntry

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2446 · function

```
void FVulkanPipelineStateCacheManager::CreateGfxEntry(const FGraphicsPipelineStateInitializer & PSOInitializer,FVulkanDescriptorSetsLayoutInfo & DescriptorSetLayoutInfo,FGfxPipelineDesc * Desc)
```

AST · строки 2446–2655

```
2448 Объявляет — FGfxPipelineDesc* OutGfxEntry = Desc;
2450 Объявляет — FVulkanShader* Shaders[ShaderStage::NumGraphicsStages];
2451 Вызывает GetVulkanGfxShaders(PSOInitializer.BoundShaderState, Shaders)
2453 Объявляет — FVulkanVertexInputStateInfo VertexInputState;
2456 Объявляет — const FBoundShaderStateInput& BSI = PSOInitializer.BoundShaderState;
2458 Объявляет — FUniformBufferGatherInfo UBGatherInfo;
2459 Объявляет — uint32 NumActiveShaders = 0;
2460 Объявляет — uint32 NumBindlessShaders = 0;
2462 Объявляет — auto ProcessShaderStage = [&DescriptorSetLayoutInfo, &UBGatherInfo, &NumActiveShaders, &NumBindlessShaders](VkShaderStageFlagBits StageFlag, ShaderStage::EStage Stage, FVulkanShader* Shader) { if (Shader) { const FVulkanShaderHeader& Header = Shader->GetCodeHeader(); UBGatherInfo.CodeHeaders[Stage] = &Header; NumActiveShaders++; if (Shader->UsesBindless()) { NumBindlessShaders++; } } };
2476 Если (Shaders[ShaderStage::Vertex])
2478   Объявляет — const FVulkanShaderHeader& VSHeader = Shaders[ShaderStage::Vertex]->GetCodeHeader();
2479   Вызывает VertexInputState.Generate(ResourceCast(PSOInitializer.BoundShaderState.VertexDeclarationRHI), VSHeader.InOutMask)
2482 Если (Shaders[ShaderStage::Pixel] && Shaders[ShaderStage::Pixel]->GetCodeHeader().InputAttachmentInfos.Num())
2485   Вызывает check(PSOInitializer.SubpassHint != ESubpassHint::None)
2486   Вызывает check(PSOInitializer.SubpassIndex != 0)
2489 Вызывает ProcessShaderStage(VK_SHADER_STAGE_VERTEX_BIT, ShaderStage::Vertex, Shaders[ShaderStage::Vertex])
2490 Вызывает ProcessShaderStage(VK_SHADER_STAGE_FRAGMENT_BIT, ShaderStage::Pixel, Shaders[ShaderStage::Pixel])
2492 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2493   Вызывает ProcessShaderStage(VK_SHADER_STAGE_MESH_BIT_EXT, ShaderStage::Mesh, Shaders[ShaderStage::Mesh])
2494   Вызывает ProcessShaderStage(VK_SHADER_STAGE_TASK_BIT_EXT, ShaderStage::Task, Shaders[ShaderStage::Task])
2497 Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
2498   Вызывает ProcessShaderStage(VK_SHADER_STAGE_GEOMETRY_BIT, ShaderStage::Geometry, Shaders[ShaderStage::Geometry])
2501 Вызывает checkf((NumBindlessShaders == 0) || (NumBindlessShaders == NumActiveShaders), TEXT("All shaders must be bindless or non-bindless (NumBindlessShaders=%u, NumActiveShaders=%u)."), NumBindlessShaders, NumActiveShaders)
2506 Операция — DescriptorSetLayoutInfo.FinalizeBindings<false>(*Device, UBGatherInfo, (NumBindlessShaders != 0))
2509 Вызывает checkf(PSOInitializer.SubpassIndex == 0 || PSOInitializer.SubpassHint != ESubpassHint::None, TEXT("Subpass hint must be set if subpass index > 0."))
2511 Записывает в OutGfxEntry->SubpassIndex значение PSOInitializer.SubpassIndex
2513 Объявляет — FVulkanBlendState* BlendState = ResourceCast(PSOInitializer.BlendState);
2515 Записывает в OutGfxEntry->UseAlphaToCoverage значение PSOInitializer.NumSamples > 1 && BlendState->Initializer.bUseAlphaToCoverage ? 1 : 0
2517 Записывает в OutGfxEntry->RasterizationSamples значение PSOInitializer.NumSamples
2518 Записывает в OutGfxEntry->Topology значение (uint32)UEToVulkanTopologyType(PSOInitializer.PrimitiveType)
2519 Объявляет — uint32 NumRenderTargets = PSOInitializer.ComputeNumValidRenderTargets();
2521 Если (PSOInitializer.SubpassHint == ESubpassHint::DeferredShadingSubpass && PSOInitializer.SubpassIndex >= 2)
2525   Записывает в NumRenderTargets значение 1
2528 Если (PSOInitializer.SubpassHint == ESubpassHint::DepthReadSubpass && PSOInitializer.SubpassIndex >= 1)
2531   Записывает в NumRenderTargets значение 1
2534 Если (PSOInitializer.SubpassHint == ESubpassHint::CustomResolveSubpass)
2536   Записывает в NumRenderTargets значение 1
2537   Если (PSOInitializer.SubpassIndex >= 2)
2540     Записывает в OutGfxEntry->RasterizationSamples значение 1
2544 Вызывает OutGfxEntry->ColorAttachmentStates.AddUninitialized(NumRenderTargets)
2545 Цикл — for (int32 Index = 0; Index < OutGfxEntry->ColorAttachmentStates.Num(); ++Index)
2547   Вызывает OutGfxEntry->ColorAttachmentStates[Index].ReadFrom(BlendState->BlendStates[Index])
2551 Объявляет — const VkPipelineVertexInputStateCreateInfo& VBInfo = VertexInputState.GetInfo();
2552 Вызывает OutGfxEntry->VertexBindings.AddUninitialized(VBInfo.vertexBindingDescriptionCount)
2553 Цикл — for (uint32 Index = 0; Index < VBInfo.vertexBindingDescriptionCount; ++Index)
2555   Вызывает OutGfxEntry->VertexBindings[Index].ReadFrom(VBInfo.pVertexBindingDescriptions[Index])
2558 Вызывает OutGfxEntry->VertexAttributes.AddUninitialized(VBInfo.vertexAttributeDescriptionCount)
2559 Цикл — for (uint32 Index = 0; Index < VBInfo.vertexAttributeDescriptionCount; ++Index)
2561   Вызывает OutGfxEntry->VertexAttributes[Index].ReadFrom(VBInfo.pVertexAttributeDescriptions[Index])
2565 Объявляет — const TArray<FVulkanDescriptorSetsLayout::FSetLayout>& Layouts = DescriptorSetLayoutInfo.GetLayouts();
2566 Вызывает OutGfxEntry->DescriptorSetLayoutBindings.AddDefaulted(Layouts.Num())
2567 Цикл — for (int32 Index = 0; Index < Layouts.Num(); ++Index)
2569   Цикл — for (int32 SubIndex = 0; SubIndex < Layouts[Index].LayoutBindings.Num(); ++SubIndex)
2571     Объявляет — FDescriptorSetLayoutBinding& Binding = OutGfxEntry->DescriptorSetLayoutBindings[Index].AddDefaulted_GetRef();
2572     Вызывает Binding.ReadFrom(Layouts[Index].LayoutBindings[SubIndex])
2576 Вызывает OutGfxEntry->Rasterizer.ReadFrom(ResourceCast(PSOInitializer.RasterizerState)->RasterizerState)
2578 Объявляет — VkPipelineDepthStencilStateCreateInfo DSInfo;
2579 Вызывает ResourceCast(PSOInitializer.DepthStencilState)->SetupCreateInfo(PSOInitializer, DSInfo)
2580 Вызывает OutGfxEntry->DepthStencil.ReadFrom(DSInfo)
2583 Объявляет — int32 NumShaders = 0;
2584 Ветка препроцессора — #if VULKAN_USE_SHADERKEYS
2585   Объявляет — uint64 SharedKey = 0;
2586   Объявляет — uint64 Primes[] = { 6843488303525203279llu, 3095754086865563867llu, 8242695776924673527llu, 7556751872809527943llu, 8278265491465149053llu, 1263027877466626099llu, 2698115308251696101llu, };
2595   Операция — static_assert(sizeof(Primes) / sizeof(Primes[0]) >= ShaderStage::NumGraphicsStages);
2596   Цикл — for (int32 Index = 0; Index < ShaderStage::NumGraphicsStages; ++Index)
2598     Объявляет — FVulkanShader* Shader = Shaders[Index];
2599     Объявляет — uint64 Key = 0;
2600     Если (Shader)
2602       Записывает в Key значение Shader->GetShaderKey()
2603       Операция — ++NumShaders
2605     Записывает в OutGfxEntry->ShaderKeys[Index] значение Key
2606     Обновляет SharedKey операцией += с Key * Primes[Index]
2608   Записывает в OutGfxEntry->ShaderKeyShared значение SharedKey
2609   Ветка препроцессора — #else
2610     Цикл — for (int32 Index = 0; Index < ShaderStage::NumGraphicsStages; ++Index)
2612       Объявляет — FVulkanShader* Shader = Shaders[Index];
2613       Если (Shader)
2615         Вызывает check(Shader->Spirv.Num() != 0)
2617         Объявляет — FShaderHash Hash = GetShaderHashForStage(PSOInitializer, (ShaderStage::EStage)Index);
2618         Записывает в OutGfxEntry->ShaderHashes.Stages[Index] значение Hash
2620         Операция — ++NumShaders
2623     Вызывает OutGfxEntry->ShaderHashes.Finalize()
2625 Вызывает check(NumShaders > 0)
2629 Объявляет — const FBoundShaderStateInput& BSI = PSOInitializer.BoundShaderState;
2630 Объявляет — TMemoryHasher<FShaderHashBuilder, FShaderHash> HashAr;
2632 Операция — #define VK_HASH_SPECIALIZATION_ARRAY(Array) if (!Array.IsEmpty()) HashAr.Serialize((void*)Array.GetData(), Array.NumBytes())
2634 Вызывает VK_HASH_SPECIALIZATION_ARRAY(BSI.VertexShaderSpecializationConstants)
2635 Вызывает VK_HASH_SPECIALIZATION_ARRAY(BSI.PixelShaderSpecializationConstants)
2636 Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
2637   Вызывает VK_HASH_SPECIALIZATION_ARRAY(BSI.GeometryShaderSpecializationConstants)
2639 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2640   Вызывает VK_HASH_SPECIALIZATION_ARRAY(BSI.MeshShaderSpecializationConstants)
2641   Вызывает VK_HASH_SPECIALIZATION_ARRAY(BSI.AmplificationShaderSpecializationConstants)
2644 Операция — #undef VK_HASH_SPECIALIZATION_ARRAY
2646 Записывает в OutGfxEntry->SpecializationKey значение HashAr.Finalize().Hash
2649 Объявляет — FVulkanRenderTargetLayout RTLayout(PSOInitializer);
2650 Вызывает OutGfxEntry->RenderTargets.ReadFrom(RTLayout)
2653 Записывает в OutGfxEntry->ShadingRate значение PSOInitializer.bAllowVariableRateShading ? PSOInitializer.ShadingRate : EVRSShadingRate::VRSSR_1x1
2654 Записывает в OutGfxEntry->Combiner значение PSOInitializer.bAllowVariableRateShading ? EVRSRateCombiner::VRSRB_Max : EVRSRateCombiner::VRSRB_Passthrough
```

<a id="sym-1599335"></a>

## FVulkanPipelineStateCacheManager::CreateGfxEntry::__anon8bf8cfbd0702

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2463 · function

```
FVulkanPipelineStateCacheManager::CreateGfxEntry::__anon8bf8cfbd0702(VkShaderStageFlagBits StageFlag, ShaderStage::EStage Stage, FVulkanShader* Shader)
```

Лямбда AST · строки 2463–2474

```
2462 Захват лямбды — [&DescriptorSetLayoutInfo, &UBGatherInfo, &NumActiveShaders, &NumBindlessShaders]
2464 Если (Shader)
2466   Объявляет — const FVulkanShaderHeader& Header = Shader->GetCodeHeader();
2467   Записывает в UBGatherInfo.CodeHeaders[Stage] значение &Header
2468   Операция — NumActiveShaders++
2469   Если (Shader->UsesBindless())
2471     Операция — NumBindlessShaders++
```

<a id="sym-1599336"></a>

## FVulkanGraphicsPipelineState::FVulkanGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2661 · function

```
FVulkanGraphicsPipelineState::FVulkanGraphicsPipelineState(FVulkanDevice * InDevice,const FGraphicsPipelineStateInitializer & PSOInitializer_,const FGfxPipelineDesc & InDesc,FVulkanPSOKey * VulkanKey)
```

AST · строки 2661–2721

```
2662 Инициализирует — : bIsRegistered(false) , PrimitiveType(PSOInitializer_.PrimitiveType) , VulkanPipeline(0) , Device(InDevice) , Desc(InDesc) , VulkanKey(VulkanKey->CopyDeep())
2669 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2670   Операция — SGraphicsRHICount++
2673 Вызывает FMemory::Memset(VulkanShaders, 0, sizeof(VulkanShaders))
2674 Записывает в VulkanShaders[ShaderStage::Vertex] значение static_cast<FVulkanVertexShader*>(PSOInitializer_.BoundShaderState.VertexShaderRHI)
2675 Записывает в SpecializationConstants[ShaderStage::Vertex] значение PSOInitializer_.BoundShaderState.VertexShaderSpecializationConstants
2676 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
2677   Записывает в VulkanShaders[ShaderStage::Mesh] значение static_cast<FVulkanMeshShader*>(PSOInitializer_.BoundShaderState.GetMeshShader())
2678   Записывает в SpecializationConstants[ShaderStage::Mesh] значение PSOInitializer_.BoundShaderState.MeshShaderSpecializationConstants
2679   Записывает в VulkanShaders[ShaderStage::Task] значение static_cast<FVulkanTaskShader*>(PSOInitializer_.BoundShaderState.GetAmplificationShader())
2680   Записывает в SpecializationConstants[ShaderStage::Task] значение PSOInitializer_.BoundShaderState.AmplificationShaderSpecializationConstants
2682 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
2683   Записывает в VulkanShaders[ShaderStage::Geometry] значение static_cast<FVulkanGeometryShader*>(PSOInitializer_.BoundShaderState.GetGeometryShader())
2684   Записывает в SpecializationConstants[ShaderStage::Geometry] значение PSOInitializer_.BoundShaderState.GeometryShaderSpecializationConstants
2686 Записывает в VulkanShaders[ShaderStage::Pixel] значение static_cast<FVulkanPixelShader*>(PSOInitializer_.BoundShaderState.PixelShaderRHI)
2687 Записывает в SpecializationConstants[ShaderStage::Pixel] значение PSOInitializer_.BoundShaderState.PixelShaderSpecializationConstants
2689 Объявляет — uint32 ActiveShaderCount = 0;
2690 Объявляет — uint32 BindlessShaderCount = 0;
2691 Цикл — for (int32 ShaderStageIndex = 0; ShaderStageIndex < ShaderStage::NumGraphicsStages; ShaderStageIndex++)
2693   Если (VulkanShaders[ShaderStageIndex] != nullptr)
2695     Вызывает VulkanShaders[ShaderStageIndex]->AddRef()
2697     Операция — ActiveShaderCount++
2698     Если (VulkanShaders[ShaderStageIndex]->UsesBindless())
2700       Операция — BindlessShaderCount++
2704 Вызывает checkf((BindlessShaderCount == 0) || (ActiveShaderCount == BindlessShaderCount), TEXT("Pipelines can't be created with mix of bindless and non-bindless shaders."))
2705 Записывает в bUsesBindless значение (BindlessShaderCount != 0)
2707 Ветка препроцессора — #if VULKAN_PSO_CACHE_DEBUG
2708   Записывает в PixelShaderRHI значение PSOInitializer_.BoundShaderState.PixelShaderRHI
2709   Записывает в VertexShaderRHI значение PSOInitializer_.BoundShaderState.VertexShaderRHI
2710   Записывает в VertexDeclarationRHI значение PSOInitializer_.BoundShaderState.VertexDeclarationRHI
2712   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
2713     Записывает в GeometryShaderRHI значение PSOInitializer_.BoundShaderState.GeometryShaderRHI
2716   Записывает в PSOInitializer значение PSOInitializer_
2718 Записывает в PrecacheKey значение RHIComputePrecachePSOHash(PSOInitializer_)
2719 Вызывает INC_DWORD_STAT(STAT_VulkanNumGraphicsPSOs)
2720 Вызывает INC_DWORD_STAT_BY(STAT_VulkanPSOKeyMemory, this->VulkanKey.GetDataRef().Num())
```

<a id="sym-1599337"></a>

## FVulkanPipelineStateCacheManager::NotifyDeletedGraphicsPSO

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2723 · function

```
void FVulkanPipelineStateCacheManager::NotifyDeletedGraphicsPSO(FRHIGraphicsPipelineState * PSO)
```

AST · строки 2723–2757

```
2725 Объявляет — FVulkanGraphicsPipelineState* VkPSO = (FVulkanGraphicsPipelineState*)PSO;
2726 Вызывает Device->NotifyDeletedGfxPipeline(VkPSO)
2727 Объявляет — FVulkanPSOKey& Key = VkPSO->VulkanKey;
2728 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanPSOKeyMemory, Key.GetDataRef().Num())
2729 Если (VkPSO->bIsRegistered)
2731   Объявляет — FScopeLock Lock(&GraphicsPSOLockedCS);
2732   Объявляет — FVulkanGraphicsPipelineState** Contained = GraphicsPSOLockedMap.Find(Key);
2733   Вызывает check(Contained && *Contained == PSO)
2734   Записывает в VkPSO->bIsRegistered значение false
2735   Если (bUseLRU)
2737     Вызывает LRURemove(*Contained)
2738     Вызывает check((*Contained)->LRUNode == 0)
2740   Иначе
2742     Вызывает (*Contained)->DeleteVkPipeline(false)
2743     Вызывает check(VkPSO->GetVulkanPipeline() == 0 )
2745   Вызывает GraphicsPSOLockedMap.Remove(Key)
2747 Иначе
2749   Объявляет — FScopeLock Lock(&GraphicsPSOLockedCS);
2750   Объявляет — FVulkanGraphicsPipelineState** Contained = GraphicsPSOLockedMap.Find(Key);
2751   Если (Contained && *Contained == VkPSO)
2753     Вызывает check(0)
2755   Вызывает VkPSO->DeleteVkPipeline(false)
```

<a id="sym-1599338"></a>

## FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2762 · function

```
FGraphicsPipelineStateRHIRef FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST с фрагментами · строки 2762–2915

```
2764 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_NEW)
2770 Объявляет — const ESingleThreadedPSOCreateMode ThreadingMode = (ESingleThreadedPSOCreateMode)GVulkanPSOForceSingleThreaded;
2771 Объявляет — const bool bIsPrecache = Initializer.bFromPSOFileCache || Initializer.bPSOPrecache;
2772 Объявляет — bool bShouldLock = ThreadingMode == ESingleThreadedPSOCreateMode::All || (ThreadingMode == ESingleThreadedPSOCreateMode::Precompile && bIsPrecache) || (ThreadingMode == ESingleThreadedPSOCreateMode::NonPrecompiled && !bIsPrecache);
2776 Объявляет — UE::TConditionalScopeLock PSOSingleThreadedLock(CreateGraphicsPSOMutex, bShouldLock);
2778 Объявляет — FVulkanPSOKey Key;
2779 Объявляет — FGfxPipelineDesc Desc;
2780 Объявляет — FVulkanDescriptorSetsLayoutInfo DescriptorSetLayoutInfo;
2783 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPSOHeaderInitTime)
2784 Вызывает CreateGfxEntry(Initializer, DescriptorSetLayoutInfo, &Desc)
2785 Записывает в Key значение Desc.CreateKey2()
2789 Объявляет — FVulkanGraphicsPipelineState* NewPSO = 0;
2791 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPSOLookupTime)
2792 Объявляет — FScopeLock Lock(&GraphicsPSOLockedCS);
2794 Объявляет — FVulkanGraphicsPipelineState** PSO = GraphicsPSOLockedMap.Find(Key);
2795 Если (PSO)
2797   Вызывает check(*PSO)
2798   Если (!bIsPrecache)
2800     Вызывает LRUTouch(*PSO)
2802   Возвращает *PSO
2812 Объявляет — auto DeleteNewPSO = [](FVulkanGraphicsPipelineState* PSOPtr) { PSOPtr->AddRef(); const uint32 RefCount = PSOPtr->Release(); check(RefCount == 0); };
2819 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanPSOCreationTime)
2820 Записывает в NewPSO значение new FVulkanGraphicsPipelineState(Device, Initializer, Desc, &Key)
2822 Объявляет — FVulkanLayout* Layout = FindOrAddLayout(DescriptorSetLayoutInfo, true, NewPSO->UsesBindless());
2823 Записывает в NewPSO->Layout значение Layout
2824 Записывает в NewPSO->bHasInputAttachments значение Layout->GetDescriptorSetsLayout().HasInputAttachments()
2827 Если (!Device->GetOptionalExtensions().HasKHRDynamicRendering)
2829   Записывает в NewPSO->RenderPass значение Device->GetImmediateContext().PrepareRenderPassForPSOCreation(Initializer)
2833 Объявляет — const FBoundShaderStateInput& BSI = Initializer.BoundShaderState;
2834 Цикл — for (int32 StageIdx = 0; StageIdx < ShaderStage::NumGraphicsStages; ++StageIdx)
2836   Записывает в NewPSO->ShaderKeys[StageIdx] значение GetShaderKeyForGfxStage(BSI, (ShaderStage::EStage)StageIdx)
2839 Если (Initializer.BoundShaderState.VertexDeclarationRHI)
2841   Вызывает check(BSI.VertexShaderRHI)
2842   Объявляет — FVulkanVertexShader* VS = ResourceCast(BSI.VertexShaderRHI);
2843   Объявляет — const FVulkanShaderHeader& VSHeader = VS->GetCodeHeader();
2844   Вызывает NewPSO->VertexInputState.Generate(ResourceCast(Initializer.BoundShaderState.VertexDeclarationRHI), VSHeader.InOutMask)
2847 Если ((!bIsPrecache || !LRUEvictImmediately()) #if !UE_BUILD_SHIPPING && 0 == CVarPipelineDebugForceEvictImmediately.GetValueOnAnyThread() #endif )
2855   Объявляет — double BeginTime = FPlatformTime::Seconds();
2856   Объявляет — FVulkanShader* VulkanShaders[ShaderStage::NumGraphicsStages];
2857   Вызывает GetVulkanGfxShaders(Initializer.BoundShaderState, VulkanShaders)
2859   Цикл — for (int32 StageIdx = 0; StageIdx < ShaderStage::NumGraphicsStages; ++StageIdx)
2861     Объявляет — uint64 key = GetShaderKeyForGfxStage(BSI, (ShaderStage::EStage)StageIdx);
2862     Вызывает check(key == NewPSO->ShaderKeys[StageIdx])
2866   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_CREATE_PART0)
2868   Если (!CreateGfxPipelineFromEntry(NewPSO, VulkanShaders, Initializer.GetPSOPrecacheCompileType()))
2870     Вызывает DeleteNewPSO(NewPSO)
2871     Возвращает nullptr
2874   Объявляет — double EndTime = FPlatformTime::Seconds();
2875   Объявляет — double Delta = EndTime - BeginTime;
2876   Если (Delta > HitchTime)
2878     Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Hitchy gfx pipeline (%.3f ms)", (float)(Delta * 1000.0))
2881 Объявляет — FScopeLock Lock(&GraphicsPSOLockedCS);
2882 Объявляет — FVulkanGraphicsPipelineState** MapPSO = GraphicsPSOLockedMap.Find(Key);
2883 Если (MapPSO)
2885   Вызывает DeleteNewPSO(NewPSO)
2886   Записывает в NewPSO значение *MapPSO
2888 Иначе
2890   Вызывает GraphicsPSOLockedMap.Add(MoveTemp(Key), NewPSO)
2891   Если (bUseLRU && NewPSO->VulkanPipeline != VK_NULL_HANDLE)
2893     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState_LRU_PSOLock)
2895     Объявляет — FScopeLock LockRU(&LRUCS);
2896     Записывает в NewPSO->bIsRegistered значение true
2897     Вызывает LRUTrim(NewPSO->PipelineCacheSize)
2898     Вызывает LRUAdd(NewPSO)
2899     Если (bIsPrecache)
2904       Вызывает LRURemove(NewPSO)
2907   Иначе
2909     Записывает в NewPSO->bIsRegistered значение true
2914 Возвращает NewPSO
```

<a id="sym-1599339"></a>

## FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState::__anon8bf8cfbd0802

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2813 · function

```
FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState::__anon8bf8cfbd0802(FVulkanGraphicsPipelineState* PSOPtr)
```

Лямбда AST · строки 2813–2817

```
2812 Захват лямбды — []
2814 Вызывает PSOPtr->AddRef()
2815 Объявляет — const uint32 RefCount = PSOPtr->Release();
2816 Вызывает check(RefCount == 0)
```

<a id="sym-1599340"></a>

## FVulkanDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2918 · function

```
FGraphicsPipelineStateRHIRef FVulkanDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & PSOInitializer)
```

AST · строки 2918–2927

```
2920 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
2921   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanGetOrCreatePipeline)
2923 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateGraphicsPipelineState)
2924 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
2926 Возвращает Device->PipelineStateCache->RHICreateGraphicsPipelineState(PSOInitializer)
```

<a id="sym-1599341"></a>

## FVulkanPipelineStateCacheManager::RHICreateComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2929 · function

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 2929–2932

```
2931 Возвращает Device->GetPipelineStateCache()->GetOrCreateComputePipeline(Initializer)
```

<a id="sym-1599342"></a>

## FVulkanDynamicRHI::RHICreateComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2934 · function

```
FComputePipelineStateRHIRef FVulkanDynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 2934–2943

```
2936 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
2937   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanGetOrCreatePipeline)
2939 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_RHICreateComputePipelineState)
2940 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
2942 Возвращает Device->PipelineStateCache->RHICreateComputePipelineState(Initializer)
```

<a id="sym-1599343"></a>

## FVulkanPipelineStateCacheManager::GetOrCreateComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2945 · function

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::GetOrCreateComputePipeline(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 2945–2982

```
2947 Объявляет — FVulkanComputeShader* ComputeShader = ResourceCast(Initializer.ComputeShader);
2948 Вызывает check(ComputeShader)
2949 Объявляет — const FSpecializationContainerType& SpecializationConstants = Initializer.SpecializationConstants;
2950 Объявляет — const uint64 Key = CityHash64WithSeed((const char*)SpecializationConstants.GetData(), SpecializationConstants.NumBytes(), ComputeShader->GetShaderKey());
2953 Объявляет — FRWScopeLock ScopeLock(ComputePipelineLock, SLT_ReadOnly);
2954 Объявляет — FVulkanComputePipeline** ComputePipelinePtr = ComputePipelineEntries.Find(Key);
2955 Если (ComputePipelinePtr)
2957   Возвращает *ComputePipelinePtr
2962 Объявляет — double BeginTime = FPlatformTime::Seconds();
2964 Объявляет — FVulkanComputePipeline* ComputePipeline = CreateComputePipeline(Initializer);
2966 Объявляет — double EndTime = FPlatformTime::Seconds();
2967 Объявляет — double Delta = EndTime - BeginTime;
2968 Если (Delta > HitchTime)
2970   Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Hitchy compute pipeline key CS (%.3f ms)", (float)(Delta * 1000.0))
2974 Объявляет — FRWScopeLock ScopeLock(ComputePipelineLock, SLT_Write);
2975 Если (0 == ComputePipelineEntries.Find(Key))
2977   Записывает в ComputePipelineEntries.FindOrAdd(Key) значение ComputePipeline
2981 Возвращает ComputePipeline
```

<a id="sym-1599344"></a>

## FVulkanPipelineStateCacheManager::CreateComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 2984 · function

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::CreateComputePipeline(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 2984–3127

```
2986 Объявляет — FVulkanComputeShader* Shader = ResourceCast(Initializer.ComputeShader);
2987 Объявляет — const FSpecializationContainerType& SpecializationConstants = Initializer.SpecializationConstants;
2988 Объявляет — FVulkanComputePipeline* Pipeline = new FVulkanComputePipeline(Device, Initializer);
2990 Объявляет — FVulkanDescriptorSetsLayoutInfo DescriptorSetLayoutInfo;
2991 Объявляет — const FVulkanShaderHeader& CSHeader = Shader->GetCodeHeader();
2992 Объявляет — FUniformBufferGatherInfo UBGatherInfo;
2993 Записывает в UBGatherInfo.CodeHeaders[ShaderStage::Compute] значение &CSHeader
2994 Операция — DescriptorSetLayoutInfo.FinalizeBindings<true>(*Device, UBGatherInfo, Shader->UsesBindless())
2995 Объявляет — FVulkanLayout* Layout = FindOrAddLayout(DescriptorSetLayoutInfo, false, Shader->UsesBindless());
2996 Вызывает checkSlow(!Layout->IsGfxLayout())
2997 Записывает в Pipeline->Layout значение Layout
2999 Если (Device->SupportsShaderObjects())
3001   Возвращает Pipeline
3004 Объявляет — TRefCountPtr<FVulkanShaderModule> ShaderModule = Shader->GetOrCreateHandle(Layout, Layout->GetDescriptorSetLayoutHash());
3007 Объявляет — ANSICHAR EntryPoint[24];
3008 Вызывает Shader->GetEntryPoint(EntryPoint, 24)
3010 Объявляет — VkComputePipelineCreateInfo PipelineInfo = { .sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO, .pNext = nullptr, .flags = 0, .stage = { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, .pNext = nullptr, .flags = 0, .stage = VK_SHADER_STAGE_COMPUTE_BIT, .module = ShaderModule->GetVkShaderModule(), .pName = EntryPoint, .pSpecializationInfo = nullptr }, .layout = Layout->GetPipelineLayout(), .basePipelineHandle = VK_NULL_HANDLE, .basePipelineIndex = 0 };
3029 Объявляет — VkSpecializationInfo SpecializationInfo;
3030 Если (SpecializationConstants.Num())
3032   Вызывает checkf(SpecializationConstants.Num() < MaxNumSpecializationConstants, TEXT("Exceeded maximum number of specialization constants!  Raise FVulkanPipelineStateCacheManager::MaxNumSpecializationConstants."))
3033   Записывает в SpecializationInfo значение { .mapEntryCount = (uint32)SpecializationConstants.Num(), .pMapEntries = SpecializationMapEntries.GetData(), .dataSize = SpecializationConstants.NumBytes(), .pData = SpecializationConstants.GetData() }
3040   Записывает в PipelineInfo.stage.pSpecializationInfo значение &SpecializationInfo
3043 Объявляет — VkPipelineShaderStageRequiredSubgroupSizeCreateInfo RequiredSubgroupSizeCreateInfo;
3044 Если ((CSHeader.WaveSize > 0) && Device->GetOptionalExtensions().HasEXTSubgroupSizeControl)
3047   Объявляет — const VkPhysicalDeviceSubgroupSizeControlPropertiesEXT& SubgroupSizeControlProperties = Device->GetOptionalExtensionProperties().SubgroupSizeControlProperties;
3048   Если (VKHasAllFlags(SubgroupSizeControlProperties.requiredSubgroupSizeStages, VK_SHADER_STAGE_COMPUTE_BIT))
3051     Если ((CSHeader.WaveSize >= SubgroupSizeControlProperties.minSubgroupSize) && (CSHeader.WaveSize <= SubgroupSizeControlProperties.maxSubgroupSize))
3053       Записывает в RequiredSubgroupSizeCreateInfo значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO, .pNext = nullptr, .requiredSubgroupSize = CSHeader.WaveSize }
3059       Вызывает AddToPNext(PipelineInfo.stage, RequiredSubgroupSizeCreateInfo)
3064 Объявляет — VkPipelineCreateFlags2CreateInfo Flags2CreateInfo;
3065 Если (Shader->UsesBindless())
3067   Записывает в Flags2CreateInfo значение { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = nullptr, .flags = PipelineInfo.flags | Device->GetBindlessDescriptorManager()->GetPipelineCreateFlag() }
3073   Записывает в PipelineInfo.flags значение 0
3075   Вызывает AddToPNext(PipelineInfo, Flags2CreateInfo)
3078 Объявляет — VkShaderDescriptorSetAndBindingMappingInfoEXT BindingMappingInfo;
3079 Если (Device->GetBindlessDescriptorManager()->UseDescriptorHeaps())
3081   Объявляет — TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device->GetBindlessDescriptorManager()->GetBindingMappings(SF_Compute, (CSHeader.PackedGlobalsSize > 0));
3082   Записывает в BindingMappingInfo значение { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }
3089   Вызывает AddToPNext(PipelineInfo.stage, BindingMappingInfo)
3093 Объявляет — VkResult Result;
3095 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
3097   Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
3098   Объявляет — auto AddToCrash = [VulkanShader=(FVulkanShader*)Shader, ThreadId](FCrashContextExtendedWriter& Writer) { constexpr bool bIsPrecompileJob = false; TConstArrayView<FVulkanShader*> ShaderView(&VulkanShader, (int32)1); TCHAR ExtraString[64] = { 0 }; FCString::Snprintf(ExtraString, UE_ARRAY_COUNT(ExtraString), TEXT("(tid:%u)"), ThreadId); FVulkanPlatform::OnCreatePipelineCrash(Writer, ShaderView, ExtraString, bIsPrecompileJob); };
3109   Вызывает UE_ADD_CRASH_CONTEXT_SCOPE((GEnableComputePipelineCrashContext ? MoveTemp(AddToCrash) : TUniqueFunction<void(FCrashContextExtendedWriter&)>([](FCrashContextExtendedWriter&) {})))
3112 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_VulkanComputePSOCreate)
3113 Объявляет — FScopedPipelineCache PipelineCacheShared = GlobalPSOCache.Get(EPipelineCacheAccess::Shared);
3114 Записывает в Result значение VulkanRHI::vkCreateComputePipelines(Device->GetHandle(), PipelineCacheShared.Get(), 1, &PipelineInfo, VULKAN_CPU_ALLOCATOR, &Pipeline->Pipeline)
3117 Если (Result != VK_SUCCESS)
3119   Объявляет — FString ComputeHash = Shader->GetHash().ToString();
3120   Вызывает UE_LOGF(LogVulkanRHI, Error, "Failed to create compute pipeline.\nShaders in pipeline: CS: %ls", *ComputeHash)
3121   Вызывает Pipeline->SetValid(false)
3124 Вызывает INC_DWORD_STAT(STAT_VulkanNumPSOs)
3126 Возвращает Pipeline
```

<a id="sym-1599345"></a>

## FVulkanPipelineStateCacheManager::CreateComputePipeline::__anon8bf8cfbd0902

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3099 · function

```
FVulkanPipelineStateCacheManager::CreateComputePipeline::__anon8bf8cfbd0902(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 3099–3107

```
3098 Захват лямбды — [VulkanShader=(FVulkanShader*)Shader, ThreadId]
3100 Объявляет — constexpr bool bIsPrecompileJob = false;
3101 Объявляет — TConstArrayView<FVulkanShader*> ShaderView(&VulkanShader, (int32)1);
3103 Объявляет — TCHAR ExtraString[64] = { 0 };
3104 Вызывает FCString::Snprintf(ExtraString, UE_ARRAY_COUNT(ExtraString), TEXT("(tid:%u)"), ThreadId)
3106 Вызывает FVulkanPlatform::OnCreatePipelineCrash(Writer, ShaderView, ExtraString, bIsPrecompileJob)
```

<a id="sym-1599346"></a>

## FVulkanPipelineStateCacheManager::CreateComputePipeline::__anon8bf8cfbd0a02

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3109 · function

```
FVulkanPipelineStateCacheManager::CreateComputePipeline::__anon8bf8cfbd0a02(FCrashContextExtendedWriter&)
```

Лямбда AST · строки 3109–3109

```
3109 Захват лямбды — []
3109 Пустое тело функции.
```

<a id="sym-1599347"></a>

## FVulkanPipelineStateCacheManager::NotifyDeletedComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3129 · function

```
void FVulkanPipelineStateCacheManager::NotifyDeletedComputePipeline(FVulkanComputePipeline * Pipeline)
```

AST · строки 3129–3139

```
3131 Объявляет — FVulkanComputeShader* ComputeShader = ResourceCast(Pipeline->GetComputeShader());
3132 Если (ComputeShader)
3134   Объявляет — const FSpecializationContainerType& SpecializationConstants = Pipeline->GetSpecializationConstants();
3135   Объявляет — const uint64 Key = CityHash64WithSeed((const char*)SpecializationConstants.GetData(), SpecializationConstants.NumBytes(), ComputeShader->GetShaderKey());
3136   Объявляет — FRWScopeLock ScopeLock(ComputePipelineLock, SLT_Write);
3137   Вызывает ComputePipelineEntries.Remove(Key)
```

<a id="sym-1599348"></a>

## SerializeArray

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3142 · function

```
bool SerializeArray(FArchive & Ar,TArray<T> & Array)
```

AST · строки 3142–3169

```
3144 Объявляет — int32 Num = Array.Num();
3145 Операция — Ar << Num
3146 Если (Ar.IsLoading())
3148   Если (Num < 0)
3150     Возвращает false
3152   Иначе
3154     Вызывает Array.SetNum(Num)
3155     Цикл — for (int32 Index = 0; Index < Num; ++Index)
3157       Операция — Ar << Array[Index]
3161 Иначе
3163   Цикл — for (int32 Index = 0; Index < Num; ++Index)
3165     Операция — Ar << Array[Index]
3168 Возвращает true
```

<a id="sym-1599349"></a>

## FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Save

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3172 · function

```
void FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Save(FArchive & Ar)
```

Границы Ctags · строки 3172–3179

```
3175 Операция — Ar << Header.Version
3176 Операция — Ar << Header.SizeOfPipelineSizes
3178 Вызывает SerializeArray(Ar, PipelineSizes)
```

<a id="sym-1599350"></a>

## FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Load

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3181 · function

```
bool FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Load(FArchive & Ar)
```

Границы Ctags · строки 3181–3205

```
3184 Операция — Ar << Header.Version
3185 Если (Header.Version != LRU_CACHE_VERSION)
3187   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to load lru pipeline cache due to mismatched Version %d != %d", Header.Version, (int32)LRU_CACHE_VERSION)
3188   Возвращает false
3191 Операция — Ar << Header.SizeOfPipelineSizes
3192 Если (Header.SizeOfPipelineSizes != (int32)(sizeof(FVulkanPipelineSize)))
3194   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to load lru pipeline cache due to mismatched size of FVulkanPipelineSize %d != %d; forgot to bump up LRU_CACHE_VERSION?", Header.SizeOfPipelineSizes, (int32)sizeof(FVulkanPipelineSize))
3195   Возвращает false
3198 Если (!SerializeArray(Ar, PipelineSizes))
3200   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unable to load lru pipeline cache due to invalid archive data!")
3201   Возвращает false
3204 Возвращает true
```

<a id="sym-1599351"></a>

## GetVulkanGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3209 · function

```
void GetVulkanGfxShaders(const FBoundShaderStateInput & BSI,FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages])
```

AST · строки 3209–3238

```
3211 Вызывает FMemory::Memzero(OutShaders, ShaderStage::NumGraphicsStages * sizeof(*OutShaders))
3213 Записывает в OutShaders[ShaderStage::Vertex] значение ResourceCast(BSI.VertexShaderRHI)
3215 Если (BSI.PixelShaderRHI)
3217   Записывает в OutShaders[ShaderStage::Pixel] значение ResourceCast(BSI.PixelShaderRHI)
3220 Если (BSI.GetMeshShader())
3222   Записывает в OutShaders[ShaderStage::Mesh] значение ResourceCast(BSI.GetMeshShader())
3225 Если (BSI.GetAmplificationShader())
3227   Записывает в OutShaders[ShaderStage::Task] значение ResourceCast(BSI.GetAmplificationShader())
3230 Если (BSI.GetGeometryShader())
3232   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
3233     Записывает в OutShaders[ShaderStage::Geometry] значение ResourceCast(BSI.GetGeometryShader())
3234     Ветка препроцессора — #else
3235       Вызывает ensureMsgf(0, TEXT("Geometry not supported!"))
```

<a id="sym-1599352"></a>

## GetVulkanGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3240 · function

```
void GetVulkanGfxShaders(FVulkanDevice * Device,const FVulkanGraphicsPipelineState & GfxPipelineState,FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages])
```

AST · строки 3240–3244

```
3242 Вызывает FMemory::Memzero(OutShaders, ShaderStage::NumGraphicsStages * sizeof(*OutShaders))
3243 Вызывает Device->GetShaderFactory().LookupGfxShaders(GfxPipelineState.ShaderKeys, OutShaders)
```

<a id="sym-1599353"></a>

## FVulkanPipelineStateCacheManager::TickLRU

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3246 · function

```
void FVulkanPipelineStateCacheManager::TickLRU()
```

AST · строки 3246–3280

```
3248 Если (FVulkanChunkedPipelineCacheManager::IsEnabled())
3250   Вызывает FVulkanChunkedPipelineCacheManager::Get().Tick()
3253 Если (!bUseLRU || GVulkanPSOLRUEvictAfterUnusedFrames == 0)
3255   Завершает вызов без значения
3258 Объявляет — FScopeLock Lock(&LRUCS);
3259 Объявляет — const int MaxEvictsPerTick = 5;
3260 Цикл — for(int i = 0 ; i<MaxEvictsPerTick; i++)
3262   Объявляет — FVulkanGraphicsPipelineStateLRUNode* Node = LRU.GetTail();
3263   Если (!Node)
3265     Завершает вызов без значения
3268   Объявляет — TRefCountPtr<FVulkanGraphicsPipelineState> PSO = Node->GetValue();
3269   Объявляет — bool bTimeToDie = PSO->LRUFrame + GVulkanPSOLRUEvictAfterUnusedFrames < GFrameNumberRenderThread;
3270   Если (bTimeToDie)
3272     Вызывает LRUPRINT_DEBUG(TEXT("Evicting after %d frames of unuse (%d : %d) %d\n"), GVulkanPSOLRUEvictAfterUnusedFrames, PSO->LRUFrame, GFrameNumberRenderThread, PSO->PipelineCacheSize)
3273     Вызывает LRURemove(PSO)
3275   Иначе
3277     Завершает вызов без значения
```

<a id="sym-1599354"></a>

## FVulkanPipelineStateCacheManager::LRUDump

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3283 · function

```
void FVulkanPipelineStateCacheManager::LRUDump()
```

AST · строки 3283–3301

```
3285 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3286   Объявляет — uint32 tid = FPlatformTLS::GetCurrentThreadId();
3287   Вызывает LRUPRINT(TEXT("//***** LRU DUMP *****\\\\\n"))
3288   Объявляет — FVulkanGraphicsPipelineStateLRUNode* Node= LRU.GetHead();
3289   Объявляет — uint32_t Size = 0;
3290   Объявляет — uint32_t Index = 0;
3291   Цикл с условием — while(Node)
3293     Объявляет — FVulkanGraphicsPipelineState* PSO = Node->GetValue();
3294     Обновляет Size операцией += с PSO->PipelineCacheSize
3295     Вызывает LRUPRINT(TEXT("\t%08x PSO %p :: %d  :: %06d \\ %06d\n"), tid, PSO, PSO->LRUFrame, PSO->PipelineCacheSize, Size)
3296     Записывает в Node значение Node->GetNextNode()
3297     Операция — Index++
3299   Вызывает LRUPRINT(TEXT("\\\\***** LRU DUMP *****//\n"))
```

<a id="sym-1599355"></a>

## FVulkanPipelineStateCacheManager::LRUEvictImmediately

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3305 · function

```
bool FVulkanPipelineStateCacheManager::LRUEvictImmediately()
```

AST · строки 3305–3308

```
3307 Возвращает bEvictImmediately && CVarEnableLRU.GetValueOnAnyThread() != 0
```

<a id="sym-1599356"></a>

## FVulkanPipelineStateCacheManager::LRUTrim

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3311 · function

```
void FVulkanPipelineStateCacheManager::LRUTrim(uint32 nSpaceNeeded)
```

AST · строки 3311–3324

```
3313 Если (!bUseLRU)
3315   Завершает вызов без значения
3317 Объявляет — uint32 tid = FPlatformTLS::GetCurrentThreadId();
3318 Объявляет — uint32 MaxSize = (uint32)CVarLRUMaxPipelineSize.GetValueOnAnyThread();
3319 Цикл с условием — while (LRUUsedPipelineSize + nSpaceNeeded > MaxSize || LRUUsedPipelineCount > LRUUsedPipelineMax)
3321   Вызывает LRUPRINT_DEBUG(TEXT("%d EVICTING %d + %d > %d || %d > %d\n"), tid, LRUUsedPipelineSize , nSpaceNeeded, MaxSize ,LRUUsedPipelineCount ,LRUUsedPipelineMax)
3322   Вызывает LRUEvictOne()
```

<a id="sym-1599357"></a>

## FVulkanPipelineStateCacheManager::LRUDebugEvictAll

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3326 · function

```
void FVulkanPipelineStateCacheManager::LRUDebugEvictAll()
```

AST · строки 3326–3335

```
3328 Вызывает check(bUseLRU)
3329 Объявляет — FScopeLock Lock(&LRUCS);
3330 Объявляет — int Count = 0;
3331 Цикл с условием — while(LRUEvictOne(true))
3332   Операция — Count++
3334 Вызывает LRUPRINT_DEBUG(TEXT("Evicted %d\n"), Count)
```

<a id="sym-1599358"></a>

## FVulkanPipelineStateCacheManager::LRUAdd

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3337 · function

```
void FVulkanPipelineStateCacheManager::LRUAdd(FVulkanGraphicsPipelineState * PSO)
```

AST · строки 3337–3362

```
3339 Если (!bUseLRU)
3341   Завершает вызов без значения
3344 Объявляет — FScopeLock Lock(&LRUCS);
3345 Вызывает check(PSO->LRUNode == 0)
3346 Вызывает check(PSO->GetVulkanPipeline())
3347 Объявляет — uint32 MaxSize = (uint32)CVarLRUMaxPipelineSize.GetValueOnAnyThread();
3348 Объявляет — uint32 PSOSize = PSO->PipelineCacheSize;
3350 Обновляет LRUUsedPipelineSize операцией += с PSOSize
3351 Обновляет LRUUsedPipelineCount операцией += с 1
3353 Вызывает SET_DWORD_STAT(STAT_VulkanNumPSOLRUSize, LRUUsedPipelineSize)
3354 Вызывает SET_DWORD_STAT(STAT_VulkanNumPSOLRU, LRUUsedPipelineCount)
3356 Вызывает check(LRUUsedPipelineSize <= MaxSize)
3357 Вызывает LRU.AddHead(PSO)
3358 Записывает в PSO->LRUNode значение LRU.GetHead()
3359 Записывает в PSO->LRUFrame значение GFrameNumberRenderThread
3360 Вызывает LRUPRINT_DEBUG(TEXT("LRUADD %p .. Frame %d :: %d    VKPSO %08x, cache size %d\n"), PSO, PSO->LRUFrame, GFrameNumberRenderThread, PSO->GetVulkanPipeline(), PSOSize)
```

<a id="sym-1599359"></a>

## FVulkanPipelineStateCacheManager::LRUTouch

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3364 · function

```
void FVulkanPipelineStateCacheManager::LRUTouch(FVulkanGraphicsPipelineState * PSO)
```

AST · строки 3364–3414

```
3366 Объявляет — FScopeLock Lock(&LRUCS);
3367 Вызывает check(!bUseLRU || ((PSO->GetVulkanPipeline() == 0) == (PSO->LRUNode == 0)))
3369 Если (PSO->LRUNode)
3371   Вызывает check(PSO->GetVulkanPipeline())
3372   Если (PSO->LRUNode != LRU.GetHead())
3374     Вызывает LRU.RemoveNode(PSO->LRUNode, false)
3375     Вызывает LRU.AddHead(PSO->LRUNode)
3377   Записывает в PSO->LRUFrame значение GFrameNumberRenderThread
3379 Иначе
3381   Записывает в PSO->LRUFrame значение GFrameNumberRenderThread
3382   Если (!PSO->GetVulkanPipeline())
3385     Объявляет — double BeginTime = FPlatformTime::Seconds();
3386     Объявляет — FVulkanShader* VulkanShaders[ShaderStage::NumGraphicsStages];
3388     Вызывает GetVulkanGfxShaders(Device, *PSO, VulkanShaders)
3390     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Vulkan_LRUMiss)
3392     Если (!CreateGfxPipelineFromEntry(PSO, VulkanShaders, FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NotSet))
3394       Вызывает check(0)
3396     Объявляет — double EndTime = FPlatformTime::Seconds();
3397     Объявляет — double Delta = EndTime - BeginTime;
3398     Если (Delta > HitchTime)
3400       Вызывает UE_LOGF(LogVulkanRHI, Verbose, "Hitchy gfx pipeline (%.3f ms)", (float)(Delta * 1000.0))
3403     Если (bUseLRU)
3405       Вызывает LRUTrim(PSO->PipelineCacheSize)
3406       Вызывает LRUAdd(PSO)
3409   Иначе
3411     Вызывает check(!bUseLRU || PSO->LRUNode)
```

<a id="sym-1599360"></a>

## FVulkanGraphicsPipelineState::DeleteVkPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3416 · function

```
void FVulkanGraphicsPipelineState::DeleteVkPipeline(bool bImmediate)
```

AST · строки 3416–3432

```
3418 Если (VulkanPipeline != VK_NULL_HANDLE)
3420   Если (bImmediate)
3422     Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), VulkanPipeline, VULKAN_CPU_ALLOCATOR)
3424   Иначе
3426     Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Pipeline, VulkanPipeline)
3428   Записывает в VulkanPipeline значение VK_NULL_HANDLE
3431 Вызывает Device->PipelineStateCache->LRUCheckNotInside(this)
```

<a id="sym-1599361"></a>

## FVulkanGraphicsPipelineState::Bind

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3434 · function

```
void FVulkanGraphicsPipelineState::Bind(FVulkanCommandBuffer & CommandBuffer)
```

AST · строки 3434–3444

```
3436 Если (Device->SupportsShaderObjects())
3438   Вызывает CommandBuffer.BindGraphicsShaderObjects(VulkanShaders)
3440 Иначе
3442   Вызывает CommandBuffer.BindPipeline(VK_PIPELINE_BIND_POINT_GRAPHICS, VulkanPipeline, UsesBindless())
```

<a id="sym-1599362"></a>

## FVulkanComputePipeline::Bind

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3446 · function

```
void FVulkanComputePipeline::Bind(FVulkanCommandBuffer & CommandBuffer)
```

AST · строки 3446–3458

```
3448 Если (Device->SupportsShaderObjects())
3450   Вызывает check(ComputeShader.IsValid())
3451   Объявляет — FVulkanShader* VulkanShader = ResourceCast(GetComputeShader());
3452   Вызывает CommandBuffer.BindComputeShaderObject(VulkanShader)
3454 Иначе
3456   Вызывает CommandBuffer.BindPipeline(VK_PIPELINE_BIND_POINT_COMPUTE, Pipeline, UsesBindless())
```

<a id="sym-1599363"></a>

## FVulkanPipelineStateCacheManager::LRUCheckNotInside

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3460 · function

```
void FVulkanPipelineStateCacheManager::LRUCheckNotInside(FVulkanGraphicsPipelineState * PSO)
```

AST · строки 3460–3480

```
3462 Объявляет — FScopeLock Lock(&LRUCS);
3465 Объявляет — FVulkanGraphicsPipelineStateLRUNode* Node = LRU.GetHead();
3466 Объявляет — uint32_t Size = 0;
3467 Объявляет — uint32_t Index = 0;
3468 Цикл с условием — while (Node)
3470   Объявляет — FVulkanGraphicsPipelineState* foo = Node->GetValue();
3471   Если (foo == PSO)
3473     Вызывает check(0 == foo->LRUNode)
3476   Вызывает check(foo != PSO)
3477   Записывает в Node значение Node->GetNextNode()
3479 Вызывает check(0 == PSO->LRUNode)
```

<a id="sym-1599364"></a>

## FVulkanPipelineStateCacheManager::LRURemove

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3482 · function

```
void FVulkanPipelineStateCacheManager::LRURemove(FVulkanGraphicsPipelineState * PSO)
```

AST · строки 3482–3512

```
3484 Вызывает check(bUseLRU)
3485 Если (PSO->LRUNode != 0)
3487   Объявляет — bool bImmediate = PSO->LRUFrame + 3 < GFrameNumberRenderThread;
3488   Вызывает LRU.RemoveNode(PSO->LRUNode)
3489   Записывает в PSO->LRUNode значение 0
3491   Обновляет LRUUsedPipelineSize операцией -= с PSO->PipelineCacheSize
3492   Операция — LRUUsedPipelineCount--
3494   Вызывает PSO->DeleteVkPipeline(bImmediate)
3495   Если (GVulkanReleaseShaderModuleWhenEvictingPSO)
3497     Цикл — for (int ShaderStageIndex = 0; ShaderStageIndex < ShaderStage::NumGraphicsStages; ShaderStageIndex++)
3499       Если (PSO->VulkanShaders[ShaderStageIndex] != nullptr)
3501         Вызывает PSO->VulkanShaders[ShaderStageIndex]->PurgeShaderModules()
3505   Вызывает SET_DWORD_STAT(STAT_VulkanNumPSOLRUSize, LRUUsedPipelineSize)
3506   Вызывает SET_DWORD_STAT(STAT_VulkanNumPSOLRU, LRUUsedPipelineCount)
3508 Иначе
3510   Вызывает check(0 == PSO->GetVulkanPipeline())
```

<a id="sym-1599365"></a>

## FVulkanPipelineStateCacheManager::LRUEvictOne

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3514 · function

```
bool FVulkanPipelineStateCacheManager::LRUEvictOne(bool bOnlyOld)
```

AST · строки 3514–3531

```
3516 Вызывает check(bUseLRU)
3517 Объявляет — uint32 tid = FPlatformTLS::GetCurrentThreadId();
3518 Объявляет — FVulkanGraphicsPipelineStateLRUNode* Node = LRU.GetTail();
3519 Вызывает check(Node != 0)
3520 Объявляет — TRefCountPtr<FVulkanGraphicsPipelineState> PSO = Node->GetValue();
3522 Объявляет — bool bImmediate = PSO->LRUFrame + 3 < GFrameNumberRenderThread;
3523 Если (bOnlyOld && !bImmediate)
3525   Возвращает false
3527 Вызывает check(PSO->LRUFrame != GFrameNumberRenderThread)
3529 Вызывает LRURemove(PSO)
3530 Возвращает true
```

<a id="sym-1599366"></a>

## FVulkanPipelineStateCacheManager::LRURemoveAll

Source/Runtime/VulkanRHI/Private/VulkanPipeline.cpp, строка 3533 · function

```
void FVulkanPipelineStateCacheManager::LRURemoveAll()
```

AST · строки 3533–3540

```
3535 Если (!bUseLRU)
3537   Завершает вызов без значения
3539 Вызывает check(0)
```

<a id="sym-1599367"></a>

## GetShaderKey

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 28 · function

```
uint64 GetShaderKey(FRHIGraphicsShader * ShaderType)
```

AST · строки 28–33

```
30 Объявляет — TVulkanShader* VulkanShader = static_cast<TVulkanShader*>(ShaderType);
31 Объявляет — FVulkanShader* BaseVulkanShader = static_cast<FVulkanShader*>(VulkanShader);
32 Возвращает BaseVulkanShader ? BaseVulkanShader->GetShaderKey() : 0
```

<a id="sym-1599368"></a>

## GetShaderKeyForGfxStage

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 35 · function

```
uint64 GetShaderKeyForGfxStage(const FBoundShaderStateInput & BSI,ShaderStage::EStage Stage)
```

AST · строки 35–54

```
37 Выбор ветви — switch (Stage)
39   Ветка ShaderStage::Vertex
40     Возвращает GetShaderKey<FVulkanVertexShader>(BSI.VertexShaderRHI)
41   Ветка ShaderStage::Pixel
42     Возвращает GetShaderKey<FVulkanPixelShader>(BSI.PixelShaderRHI)
43   Ветка ShaderStage::Geometry
44     Возвращает GetShaderKey<FVulkanGeometryShader>(BSI.GetGeometryShader())
45   Ветка ShaderStage::Mesh
46     Возвращает GetShaderKey<FVulkanMeshShader>(BSI.GetMeshShader())
47   Ветка ShaderStage::Task
48     Возвращает GetShaderKey<FVulkanTaskShader>(BSI.GetAmplificationShader())
49   Ветка default
50     Вызывает check(0)
53 Возвращает 0
```

<a id="sym-1599369"></a>

## GetVulkanGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 57 · prototype

```
void GetVulkanGfxShaders(const FBoundShaderStateInput & BSI,FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages])
```

[Разбор связанной реализации](symbols-1600.md#sym-1599351)

<a id="sym-1599370"></a>

## GetVulkanGfxShaders

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 58 · prototype

```
void GetVulkanGfxShaders(FVulkanDevice * Device,const FVulkanGraphicsPipelineState & GfxPipelineState,FVulkanShader * OutShaders[ShaderStage::NumGraphicsStages])
```

[Разбор связанной реализации](symbols-1600.md#sym-1599352)

<a id="sym-1599371"></a>

## FVulkanShaderHashes::FVulkanShaderHashes

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 67 · prototype

```
FVulkanShaderHashes::FVulkanShaderHashes()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599331)

<a id="sym-1599372"></a>

## FVulkanShaderHashes::FVulkanShaderHashes

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 68 · prototype

```
FVulkanShaderHashes::FVulkanShaderHashes(const FGraphicsPipelineStateInitializer & PSOInitializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599330)

<a id="sym-1599373"></a>

## GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 70 · function

```
uint32 GetTypeHash(const FVulkanShaderHashes & Hashes)
```

AST · строки 70–73

```
72 Возвращает Hashes.Hash
```

<a id="sym-1599374"></a>

## FVulkanShaderHashes::Finalize

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 75 · function

```
void FVulkanShaderHashes::Finalize()
```

AST · строки 75–78

```
77 Записывает в Hash значение FCrc::MemCrc32(Stages, sizeof(Stages))
```

<a id="sym-1599375"></a>

## operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 80 · function

```
bool operator ==(const FVulkanShaderHashes & A,const FVulkanShaderHashes & B)
```

AST · строки 80–91

```
82 Цикл — for (int32 Index = 0; Index < ShaderStage::MaxNumStages; ++Index)
84   Если (A.Stages[Index] != B.Stages[Index])
86     Возвращает false
90 Возвращает true
```

<a id="sym-1599376"></a>

## FVulkanPipelineSize::FVulkanPipelineSize

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 100 · function

```
FVulkanPipelineSize::FVulkanPipelineSize()
```

AST · строки 100–103

```
101 Инициализирует — :ShaderHash(0), PipelineSize(0)
102 Пустое тело функции.
```

<a id="sym-1599377"></a>

## FDescriptorSetLayoutBinding::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 112 · prototype

```
void FDescriptorSetLayoutBinding::ReadFrom(const VkDescriptorSetLayoutBinding & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599274)

<a id="sym-1599378"></a>

## FDescriptorSetLayoutBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 113 · prototype

```
void FDescriptorSetLayoutBinding::WriteInto(VkDescriptorSetLayoutBinding & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599275)

<a id="sym-1599379"></a>

## FDescriptorSetLayoutBinding::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 115 · function

```
bool FDescriptorSetLayoutBinding::operator ==(const FDescriptorSetLayoutBinding & In) const
```

AST · строки 115–120

```
117 Возвращает Binding == In.Binding && DescriptorType == In.DescriptorType && StageFlags == In.StageFlags
```

<a id="sym-1599380"></a>

## FGfxPipelineDesc::CreateKey2

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 128 · prototype

```
FVulkanPSOKey FGfxPipelineDesc::CreateKey2() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599311)

<a id="sym-1599381"></a>

## FGfxPipelineDesc::FBlendAttachment::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 144 · prototype

```
void FGfxPipelineDesc::FBlendAttachment::ReadFrom(const VkPipelineColorBlendAttachmentState & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599272)

<a id="sym-1599382"></a>

## FGfxPipelineDesc::FBlendAttachment::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 145 · prototype

```
void FGfxPipelineDesc::FBlendAttachment::WriteInto(VkPipelineColorBlendAttachmentState & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599273)

<a id="sym-1599383"></a>

## FGfxPipelineDesc::FBlendAttachment::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 147 · function

```
bool FGfxPipelineDesc::FBlendAttachment::operator ==(const FBlendAttachment & In) const
```

AST · строки 147–157

```
149 Возвращает bBlend == In.bBlend && ColorBlendOp == In.ColorBlendOp && SrcColorBlendFactor == In.SrcColorBlendFactor && DstColorBlendFactor == In.DstColorBlendFactor && AlphaBlendOp == In.AlphaBlendOp && SrcAlphaBlendFactor == In.SrcAlphaBlendFactor && DstAlphaBlendFactor == In.DstAlphaBlendFactor && ColorWriteMask == In.ColorWriteMask
```

<a id="sym-1599384"></a>

## FGfxPipelineDesc::FVertexBinding::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 169 · prototype

```
void FGfxPipelineDesc::FVertexBinding::ReadFrom(const VkVertexInputBindingDescription & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599277)

<a id="sym-1599385"></a>

## FGfxPipelineDesc::FVertexBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 170 · prototype

```
void FGfxPipelineDesc::FVertexBinding::WriteInto(VkVertexInputBindingDescription & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599278)

<a id="sym-1599386"></a>

## FGfxPipelineDesc::FVertexBinding::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 171 · prototype

```
void FGfxPipelineDesc::FVertexBinding::WriteInto(VkVertexInputBindingDescription2EXT & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599279)

<a id="sym-1599387"></a>

## FGfxPipelineDesc::FVertexBinding::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 173 · function

```
bool FGfxPipelineDesc::FVertexBinding::operator ==(const FVertexBinding & In) const
```

AST · строки 173–178

```
175 Возвращает Stride == In.Stride && Binding == In.Binding && InputRate == In.InputRate
```

<a id="sym-1599388"></a>

## FGfxPipelineDesc::FVertexAttribute::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 188 · prototype

```
void FGfxPipelineDesc::FVertexAttribute::ReadFrom(const VkVertexInputAttributeDescription & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599281)

<a id="sym-1599389"></a>

## FGfxPipelineDesc::FVertexAttribute::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 189 · prototype

```
void FGfxPipelineDesc::FVertexAttribute::WriteInto(VkVertexInputAttributeDescription & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599282)

<a id="sym-1599390"></a>

## FGfxPipelineDesc::FVertexAttribute::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 190 · prototype

```
void FGfxPipelineDesc::FVertexAttribute::WriteInto(VkVertexInputAttributeDescription2EXT & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599283)

<a id="sym-1599391"></a>

## FGfxPipelineDesc::FVertexAttribute::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 192 · function

```
bool FGfxPipelineDesc::FVertexAttribute::operator ==(const FVertexAttribute & In) const
```

AST · строки 192–198

```
194 Возвращает Location == In.Location && Binding == In.Binding && Format == In.Format && Offset == In.Offset
```

<a id="sym-1599392"></a>

## FGfxPipelineDesc::FRasterizer::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 209 · prototype

```
void FGfxPipelineDesc::FRasterizer::ReadFrom(const VkPipelineRasterizationStateCreateInfo & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599285)

<a id="sym-1599393"></a>

## FGfxPipelineDesc::FRasterizer::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 210 · prototype

```
void FGfxPipelineDesc::FRasterizer::WriteInto(VkPipelineRasterizationStateCreateInfo & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599286)

<a id="sym-1599394"></a>

## FGfxPipelineDesc::FRasterizer::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 212 · function

```
bool FGfxPipelineDesc::FRasterizer::operator ==(const FRasterizer & In) const
```

AST · строки 212–218

```
214 Возвращает PolygonMode == In.PolygonMode && CullMode == In.CullMode && DepthBiasSlopeScale == In.DepthBiasSlopeScale && DepthBiasConstantFactor == In.DepthBiasConstantFactor
```

<a id="sym-1599395"></a>

## FGfxPipelineDesc::FDepthStencil::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 244 · prototype

```
void FGfxPipelineDesc::FDepthStencil::ReadFrom(const VkPipelineDepthStencilStateCreateInfo & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599288)

<a id="sym-1599396"></a>

## FGfxPipelineDesc::FDepthStencil::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 245 · prototype

```
void FGfxPipelineDesc::FDepthStencil::WriteInto(VkPipelineDepthStencilStateCreateInfo & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599289)

<a id="sym-1599397"></a>

## FGfxPipelineDesc::FDepthStencil::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 247 · function

```
bool FGfxPipelineDesc::FDepthStencil::operator ==(const FDepthStencil & In) const
```

AST · строки 247–268

```
249 Возвращает DepthCompareOp == In.DepthCompareOp && bDepthTestEnable == In.bDepthTestEnable && bDepthWriteEnable == In.bDepthWriteEnable && bDepthBoundsTestEnable == In.bDepthBoundsTestEnable && bStencilTestEnable == In.bStencilTestEnable && FrontFailOp == In.FrontFailOp && FrontPassOp == In.FrontPassOp && FrontDepthFailOp == In.FrontDepthFailOp && FrontCompareOp == In.FrontCompareOp && FrontCompareMask == In.FrontCompareMask && FrontWriteMask == In.FrontWriteMask && FrontReference == In.FrontReference && BackFailOp == In.BackFailOp && BackPassOp == In.BackPassOp && BackDepthFailOp == In.BackDepthFailOp && BackCompareOp == In.BackCompareOp && BackCompareMask == In.BackCompareMask && BackWriteMask == In.BackWriteMask && BackReference == In.BackReference
```

<a id="sym-1599398"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentRef::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 287 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentRef::ReadFrom(const VkAttachmentReference & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599291)

<a id="sym-1599399"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentRef::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 288 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentRef::WriteInto(VkAttachmentReference & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599292)

<a id="sym-1599400"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentRef::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 289 · function

```
bool FGfxPipelineDesc::FRenderTargets::FAttachmentRef::operator ==(const FAttachmentRef & In) const
```

AST · строки 289–292

```
291 Возвращает Attachment == In.Attachment && Layout == In.Layout
```

<a id="sym-1599401"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 299 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::ReadFrom(const VkAttachmentReferenceStencilLayout & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599294)

<a id="sym-1599402"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 300 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::WriteInto(VkAttachmentReferenceStencilLayout & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599295)

<a id="sym-1599403"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 301 · function

```
bool FGfxPipelineDesc::FRenderTargets::FStencilAttachmentRef::operator ==(const FStencilAttachmentRef & In) const
```

Результат определяет оператор == для левого операнда Layout и правого операнда In.Layout.

AST · строки 301–304

```
303 Возвращает Layout == In.Layout
```

<a id="sym-1599404"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 325 · function

```
bool FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::operator ==(const FAttachmentDesc & In) const
```

AST · строки 325–336

```
327 Возвращает Format == In.Format && Flags == In.Flags && Samples == In.Samples && LoadOp == In.LoadOp && StoreOp == In.StoreOp && StencilLoadOp == In.StencilLoadOp && StencilStoreOp == In.StencilStoreOp && InitialLayout == In.InitialLayout && FinalLayout == In.FinalLayout
```

<a id="sym-1599405"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 338 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::ReadFrom(const VkAttachmentDescription & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599297)

<a id="sym-1599406"></a>

## FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 339 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FAttachmentDesc::WriteInto(VkAttachmentDescription & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599298)

<a id="sym-1599407"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 347 · function

```
bool FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::operator ==(const FStencilAttachmentDesc & In) const
```

AST · строки 347–351

```
349 Возвращает InitialLayout == In.InitialLayout && FinalLayout == In.FinalLayout
```

<a id="sym-1599408"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 353 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::ReadFrom(const VkAttachmentDescriptionStencilLayout & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599300)

<a id="sym-1599409"></a>

## FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 354 · prototype

```
void FGfxPipelineDesc::FRenderTargets::FStencilAttachmentDesc::WriteInto(VkAttachmentDescriptionStencilLayout & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599301)

<a id="sym-1599410"></a>

## FGfxPipelineDesc::FRenderTargets::ReadFrom

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 370 · prototype

```
void FGfxPipelineDesc::FRenderTargets::ReadFrom(const FVulkanRenderTargetLayout & InState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599303)

<a id="sym-1599411"></a>

## FGfxPipelineDesc::FRenderTargets::WriteInto

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 371 · prototype

```
void FGfxPipelineDesc::FRenderTargets::WriteInto(FVulkanRenderTargetLayout & OutState) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599305)

<a id="sym-1599412"></a>

## FGfxPipelineDesc::FRenderTargets::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 373 · function

```
bool FGfxPipelineDesc::FRenderTargets::operator ==(const FRenderTargets & In) const
```

AST · строки 373–391

```
375 Возвращает ColorAttachments == In.ColorAttachments && ResolveAttachments == In.ResolveAttachments && Depth == In.Depth && Stencil == In.Stencil && FragmentDensity == In.FragmentDensity && Descriptions == In.Descriptions && StencilDescription == In.StencilDescription && NumAttachments == In.NumAttachments && NumColorAttachments == In.NumColorAttachments && bHasDepthStencil == In.bHasDepthStencil && bHasResolveAttachments == In.bHasResolveAttachments && bHasDepthStencilResolve == In.bHasDepthStencilResolve && bHasFragmentDensityAttachment == In.bHasFragmentDensityAttachment && NumUsedClearValues == In.NumUsedClearValues && RenderPassCompatibleHash == In.RenderPassCompatibleHash && Extent3D == In.Extent3D
```

<a id="sym-1599413"></a>

## FGfxPipelineDesc::operator ==

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 402 · function

```
bool FGfxPipelineDesc::operator ==(const FGfxPipelineDesc & In) const
```

AST · строки 402–491

```
404 Если (VertexInputKey != In.VertexInputKey)
406   Возвращает false
409 Если (RasterizationSamples != In.RasterizationSamples)
411   Возвращает false
414 Если (Topology != In.Topology)
416   Возвращает false
419 Если (ColorAttachmentStates != In.ColorAttachmentStates)
421   Возвращает false
424 Если (DescriptorSetLayoutBindings != In.DescriptorSetLayoutBindings)
426   Возвращает false
429 Если (!(Rasterizer == In.Rasterizer))
431   Возвращает false
434 Если (!(DepthStencil == In.DepthStencil))
436   Возвращает false
439 Если (!(SubpassIndex == In.SubpassIndex))
441   Возвращает false
444 Если (!(UseAlphaToCoverage == In.UseAlphaToCoverage))
446   Возвращает false
448 Ветка препроцессора — #if 0 == VULKAN_USE_SHADERKEYS
449   Если (!(ShaderHashes == In.ShaderHashes))
451     Возвращает false
453   Ветка препроцессора — #else
454     Если (0 != FMemory::Memcmp(ShaderKeys, In.ShaderKeys, sizeof(ShaderKeys)))
456       Возвращает false
460 Если (SpecializationKey != In.SpecializationKey)
462   Возвращает false
465 Если (!(RenderTargets == In.RenderTargets))
467   Возвращает false
470 Если (VertexBindings != In.VertexBindings)
472   Возвращает false
475 Если (VertexAttributes != In.VertexAttributes)
477   Возвращает false
480 Если (ShadingRate != In.ShadingRate)
482   Возвращает false
485 Если (Combiner != In.Combiner)
487   Возвращает false
490 Возвращает true
```

<a id="sym-1599414"></a>

## FVulkanPipelineStateCacheManager::InitAndLoad

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 502 · prototype

```
void FVulkanPipelineStateCacheManager::InitAndLoad(const TArray<FString> & CacheFilenames)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599266)

Комментарий исходника

```
Array of potential cache locations; first entries have highest priority. Only one cache file is loaded. If unsuccessful, tries next entry in the array.
```

<a id="sym-1599415"></a>

## FVulkanPipelineStateCacheManager::Save

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 503 · prototype

```
void FVulkanPipelineStateCacheManager::Save(const FString & CacheFilename)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599267)

<a id="sym-1599416"></a>

## FVulkanPipelineStateCacheManager::FVulkanPipelineStateCacheManager

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 505 · prototype

```
FVulkanPipelineStateCacheManager::FVulkanPipelineStateCacheManager(FVulkanDevice * InParent)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599263)

<a id="sym-1599417"></a>

## FVulkanPipelineStateCacheManager::~FVulkanPipelineStateCacheManager

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 506 · prototype

```
FVulkanPipelineStateCacheManager::~FVulkanPipelineStateCacheManager()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599264)

<a id="sym-1599418"></a>

## FVulkanPipelineStateCacheManager::RebuildCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 508 · prototype

```
void FVulkanPipelineStateCacheManager::RebuildCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599329)

<a id="sym-1599419"></a>

## FVulkanPipelineStateCacheManager::GetOrCreateComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 510 · prototype

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::GetOrCreateComputePipeline(const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599343)

<a id="sym-1599420"></a>

## FVulkanPipelineStateCacheManager::NotifyDeletedComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 511 · prototype

```
void FVulkanPipelineStateCacheManager::NotifyDeletedComputePipeline(FVulkanComputePipeline * Pipeline)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599347)

<a id="sym-1599421"></a>

## FVulkanPipelineStateCacheManager::CreateRayTracingPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 513 · prototype

```
VkResult FVulkanPipelineStateCacheManager::CreateRayTracingPipeline(const VkRayTracingPipelineCreateInfoKHR & CreateInfo,bool bIsPartial,VkPipeline & OutPipeline)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599327)

<a id="sym-1599422"></a>

## FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 519 · prototype

```
void FVulkanPipelineStateCacheManager::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599268)

Комментарий исходника

```
Delegate handlers to track the ShaderPipelineCache precompile.
```

<a id="sym-1599423"></a>

## FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 520 · prototype

```
void FVulkanPipelineStateCacheManager::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599269)

<a id="sym-1599424"></a>

## FVulkanPipelineStateCacheManager::CreateGfxEntry

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 522 · prototype

```
void FVulkanPipelineStateCacheManager::CreateGfxEntry(const FGraphicsPipelineStateInitializer & PSOInitializer,FVulkanDescriptorSetsLayoutInfo & DescriptorSetLayoutInfo,FGfxPipelineDesc * Desc)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599334)

<a id="sym-1599425"></a>

## FVulkanPipelineStateCacheManager::Load

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 523 · prototype

```
bool FVulkanPipelineStateCacheManager::Load(const TArray<FString> & CacheFilenames,FPipelineCache & Cache)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599265)

<a id="sym-1599426"></a>

## FVulkanPipelineStateCacheManager::SavePSOCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 524 · prototype

```
void FVulkanPipelineStateCacheManager::SavePSOCache(const FString & CacheFilename,FPipelineCache & Cache)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599270)

<a id="sym-1599427"></a>

## FVulkanPipelineStateCacheManager::DestroyCache

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 525 · prototype

```
void FVulkanPipelineStateCacheManager::DestroyCache()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599328)

<a id="sym-1599428"></a>

## FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 527 · prototype

```
FGraphicsPipelineStateRHIRef FVulkanPipelineStateCacheManager::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599338)

<a id="sym-1599429"></a>

## FVulkanPipelineStateCacheManager::RHICreateComputePipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 528 · prototype

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599341)

<a id="sym-1599430"></a>

## FVulkanPipelineStateCacheManager::NotifyDeletedGraphicsPSO

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 529 · prototype

```
void FVulkanPipelineStateCacheManager::NotifyDeletedGraphicsPSO(FRHIGraphicsPipelineState * PSO)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599337)

<a id="sym-1599431"></a>

## FVulkanPipelineStateCacheManager::CreateGfxPipelineFromEntry

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 530 · prototype

```
bool FVulkanPipelineStateCacheManager::CreateGfxPipelineFromEntry(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599321)

<a id="sym-1599432"></a>

## FVulkanPipelineStateCacheManager::CreateGfxPipelineFromLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 531 · prototype

```
bool FVulkanPipelineStateCacheManager::CreateGfxPipelineFromLibrary(FVulkanGraphicsPipelineState & GraphicsPipelineState,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599320)

<a id="sym-1599433"></a>

## FVulkanPipelineStateCacheManager::CreateVertexInputLibraries

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 533 · prototype

```
void FVulkanPipelineStateCacheManager::CreateVertexInputLibraries()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599316)

<a id="sym-1599434"></a>

## FVulkanPipelineStateCacheManager::CreateEmptyFragmentStageLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 537 · prototype

```
void FVulkanPipelineStateCacheManager::CreateEmptyFragmentStageLibrary()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599317)

<a id="sym-1599435"></a>

## FVulkanPipelineStateCacheManager::FindOrCreateFragmentOutputStateLibrary

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 540 · prototype

```
VkPipeline FVulkanPipelineStateCacheManager::FindOrCreateFragmentOutputStateLibrary(const FVulkanGraphicsPipelineState & GraphicsPipelineState)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599319)

<a id="sym-1599436"></a>

## FVulkanPipelineStateCacheManager::CreateVKPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 544 · prototype

```
VkResult FVulkanPipelineStateCacheManager::CreateVKPipeline(FVulkanGraphicsPipelineState * PSO,FVulkanShader * Shaders[ShaderStage::NumGraphicsStages],const VkGraphicsPipelineCreateInfo & PipelineInfo,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599323)

<a id="sym-1599437"></a>

## FVulkanPipelineStateCacheManager::FindOrAddLayout

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 546 · prototype

```
FVulkanLayout * FVulkanPipelineStateCacheManager::FindOrAddLayout(const FVulkanDescriptorSetsLayoutInfo & DescriptorSetLayoutInfo,bool bGfxLayout,bool bUsesBindless)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599332)

<a id="sym-1599438"></a>

## FVulkanPipelineStateCacheManager::CreateComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 547 · prototype

```
FVulkanComputePipeline * FVulkanPipelineStateCacheManager::CreateComputePipeline(const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599344)

<a id="sym-1599439"></a>

## FVulkanPipelineStateCacheManager::TickLRU

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 550 · prototype

```
void FVulkanPipelineStateCacheManager::TickLRU()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599353)

Комментарий исходника

```
LRU Related functions
```

<a id="sym-1599440"></a>

## FVulkanPipelineStateCacheManager::LRUEvictImmediately

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 551 · prototype

```
bool FVulkanPipelineStateCacheManager::LRUEvictImmediately()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599355)

<a id="sym-1599441"></a>

## FVulkanPipelineStateCacheManager::LRUTrim

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 552 · prototype

```
void FVulkanPipelineStateCacheManager::LRUTrim(uint32 nSpaceNeeded)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599356)

<a id="sym-1599442"></a>

## FVulkanPipelineStateCacheManager::LRUAdd

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 553 · prototype

```
void FVulkanPipelineStateCacheManager::LRUAdd(FVulkanGraphicsPipelineState * PSO)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599358)

<a id="sym-1599443"></a>

## FVulkanPipelineStateCacheManager::LRUTouch

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 554 · prototype

```
void FVulkanPipelineStateCacheManager::LRUTouch(FVulkanGraphicsPipelineState * PSO)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599359)

<a id="sym-1599444"></a>

## FVulkanPipelineStateCacheManager::LRUEvictOne

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 555 · prototype

```
bool FVulkanPipelineStateCacheManager::LRUEvictOne(bool bOnlyOld=false)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599365)

<a id="sym-1599445"></a>

## FVulkanPipelineStateCacheManager::LRURemoveAll

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 556 · prototype

```
void FVulkanPipelineStateCacheManager::LRURemoveAll()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599366)

<a id="sym-1599446"></a>

## FVulkanPipelineStateCacheManager::LRUDump

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 557 · prototype

```
void FVulkanPipelineStateCacheManager::LRUDump()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599354)

<a id="sym-1599447"></a>

## FVulkanPipelineStateCacheManager::LRUDebugEvictAll

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 558 · prototype

```
void FVulkanPipelineStateCacheManager::LRUDebugEvictAll()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599357)

<a id="sym-1599448"></a>

## FVulkanPipelineStateCacheManager::LRURemove

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 559 · prototype

```
void FVulkanPipelineStateCacheManager::LRURemove(FVulkanGraphicsPipelineState * PSO)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599364)

<a id="sym-1599449"></a>

## FVulkanPipelineStateCacheManager::LRUCheckNotInside

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 560 · prototype

```
void FVulkanPipelineStateCacheManager::LRUCheckNotInside(FVulkanGraphicsPipelineState * PSO)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599363)

<a id="sym-1599450"></a>

## FVulkanPipelineStateCacheManager::FScopedRWAccessor::FScopedRWAccessor

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 581 · function

```
FVulkanPipelineStateCacheManager::FScopedRWAccessor::FScopedRWAccessor(bool bWriteAccessIn,TType & ProtectedObjIn,FRWLock & RWLockIn)
```

AST · строки 581–581

```
581 Инициализирует — : bWriteAccess(bWriteAccessIn), ProtectedObj(ProtectedObjIn), RWLock(RWLockIn)
581 Операция — bWriteAccess ? RWLock.WriteLock() : RWLock.ReadLock()
```

<a id="sym-1599451"></a>

## FVulkanPipelineStateCacheManager::FScopedRWAccessor::~FScopedRWAccessor

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 582 · function

```
FVulkanPipelineStateCacheManager::FScopedRWAccessor::~FScopedRWAccessor()
```

AST · строки 582–582

```
582 Операция — bWriteAccess ? RWLock.WriteUnlock() : RWLock.ReadUnlock()
```

<a id="sym-1599452"></a>

## FVulkanPipelineStateCacheManager::FScopedRWAccessor::Get

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 583 · function

```
TType & FVulkanPipelineStateCacheManager::FScopedRWAccessor::Get()
```

Границы Ctags · строки 583–583

```
583 Возвращает ProtectedObj
```

<a id="sym-1599453"></a>

## FVulkanPipelineStateCacheManager::FPipelineCache::Get

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 598 · function

```
FScopedPipelineCache FVulkanPipelineStateCacheManager::FPipelineCache::Get(EPipelineCacheAccess PipelineAccessType)
```

Возвращает результат FScopedPipelineCache с аргументами PipelineAccessType == EPipelineCacheAccess::Exclusive, PipelineCache, PipelineCacheLock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает FScopedPipelineCache(PipelineAccessType == EPipelineCacheAccess::Exclusive, PipelineCache, PipelineCacheLock)
```

<a id="sym-1599454"></a>

## FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Save

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 643 · prototype

```
void FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599349)

<a id="sym-1599455"></a>

## FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Load

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 644 · prototype

```
bool FVulkanPipelineStateCacheManager::FVulkanLRUCacheFile::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599350)

<a id="sym-1599456"></a>

## VulkanResourceFrameCounter::Set

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 653 · function

```
void VulkanResourceFrameCounter::Set(uint32_t Frame) const
```

Передаёт управление LastUsedFrame.store с аргументами Frame, std::memory_order::relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает LastUsedFrame.store(Frame, std::memory_order::relaxed)
```

<a id="sym-1599457"></a>

## VulkanResourceFrameCounter::Get

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 658 · function

```
uint32 VulkanResourceFrameCounter::Get() const
```

Возвращает результат LastUsedFrame.load с аргументами std::memory_order::relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает LastUsedFrame.load(std::memory_order::relaxed)
```

<a id="sym-1599458"></a>

## FVulkanPipeline::FVulkanPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 671 · prototype

```
FVulkanPipeline::FVulkanPipeline(FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599255)

<a id="sym-1599459"></a>

## FVulkanPipeline::~FVulkanPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 672 · prototype

```
FVulkanPipeline::~FVulkanPipeline()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599256)

<a id="sym-1599460"></a>

## FVulkanPipeline::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 674 · function

```
VkPipeline FVulkanPipeline::GetHandle() const
```

AST · строки 674–677

```
676 Возвращает Pipeline
```

<a id="sym-1599461"></a>

## FVulkanPipeline::GetLayout

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 679 · function

```
const FVulkanLayout & FVulkanPipeline::GetLayout() const
```

Границы Ctags · строки 679–682

```
681 Возвращает *Layout
```

<a id="sym-1599462"></a>

## FVulkanPipeline::DeleteVkPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 684 · function

```
void FVulkanPipeline::DeleteVkPipeline(bool ImmediateDestroy)
```

AST · строки 684–698

```
686 Если (Pipeline != VK_NULL_HANDLE)
688   Если (ImmediateDestroy)
690     Вызывает VulkanRHI::vkDestroyPipeline(Device->GetHandle(), Pipeline, VULKAN_CPU_ALLOCATOR)
692   Иначе
694     Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Pipeline, Pipeline)
696   Записывает в Pipeline значение VK_NULL_HANDLE
```

<a id="sym-1599463"></a>

## FVulkanComputePipeline::FVulkanComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 716 · prototype

```
FVulkanComputePipeline::FVulkanComputePipeline(FVulkanDevice * InDevice,const FComputePipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599257)

<a id="sym-1599464"></a>

## FVulkanComputePipeline::~FVulkanComputePipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 717 · prototype

```
FVulkanComputePipeline::~FVulkanComputePipeline()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599258)

<a id="sym-1599465"></a>

## FVulkanComputePipeline::GetShaderCodeHeader

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 719 · function

```
const FVulkanShaderHeader & FVulkanComputePipeline::GetShaderCodeHeader() const
```

Границы Ctags · строки 719–722

```
721 Возвращает ResourceCast(GetComputeShader())->GetCodeHeader()
```

<a id="sym-1599466"></a>

## FVulkanComputePipeline::GetLayout

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 724 · function

```
const FVulkanLayout & FVulkanComputePipeline::GetLayout() const
```

Границы Ctags · строки 724–727

```
726 Возвращает *Layout
```

<a id="sym-1599467"></a>

## FVulkanComputePipeline::Bind

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 729 · prototype

```
void FVulkanComputePipeline::Bind(FVulkanCommandBuffer & CommandBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599362)

<a id="sym-1599468"></a>

## FVulkanComputePipeline::UsesBindless

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 731 · function

```
bool FVulkanComputePipeline::UsesBindless() const
```

AST · строки 731–734

```
733 Возвращает bUsesBindless
```

<a id="sym-1599469"></a>

## FVulkanComputePipeline::GetSpecializationConstants

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 736 · function

```
const FSpecializationContainerType & FVulkanComputePipeline::GetSpecializationConstants() const
```

Границы Ctags · строки 736–739

```
738 Возвращает SpecializationConstants
```

<a id="sym-1599470"></a>

## FVulkanGraphicsPipelineState::FVulkanGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 749 · prototype

```
FVulkanGraphicsPipelineState::FVulkanGraphicsPipelineState(FVulkanDevice * Device,const FGraphicsPipelineStateInitializer & PSOInitializer,const FGfxPipelineDesc & Desc,FVulkanPSOKey * Key)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599336)

<a id="sym-1599471"></a>

## FVulkanGraphicsPipelineState::~FVulkanGraphicsPipelineState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 750 · prototype

```
FVulkanGraphicsPipelineState::~FVulkanGraphicsPipelineState()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599259)

<a id="sym-1599472"></a>

## FVulkanGraphicsPipelineState::GetVertexInputState

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 752 · function

```
const FVulkanVertexInputStateInfo & FVulkanGraphicsPipelineState::GetVertexInputState() const
```

Границы Ctags · строки 752–755

```
754 Возвращает VertexInputState
```

<a id="sym-1599473"></a>

## FVulkanGraphicsPipelineState::GetLayout

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 757 · function

```
const FVulkanLayout & FVulkanGraphicsPipelineState::GetLayout() const
```

Границы Ctags · строки 757–760

```
759 Возвращает *Layout
```

<a id="sym-1599474"></a>

## FVulkanGraphicsPipelineState::Bind

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 762 · prototype

```
void FVulkanGraphicsPipelineState::Bind(FVulkanCommandBuffer & CommandBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599361)

<a id="sym-1599475"></a>

## FVulkanGraphicsPipelineState::GetShaderKey

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 764 · function

```
const uint64 FVulkanGraphicsPipelineState::GetShaderKey(EShaderFrequency Frequency) const
```

AST · строки 764–768

```
766 Объявляет — ShaderStage::EStage Stage = ShaderStage::GetStageForFrequency(Frequency);
767 Возвращает ShaderKeys[Stage]
```

<a id="sym-1599476"></a>

## FVulkanGraphicsPipelineState::GetVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 770 · function

```
const FVulkanShader * FVulkanGraphicsPipelineState::GetVulkanShader(EShaderFrequency Frequency) const
```

AST · строки 770–774

```
772 Объявляет — ShaderStage::EStage Stage = ShaderStage::GetStageForFrequency(Frequency);
773 Возвращает VulkanShaders[Stage]
```

<a id="sym-1599477"></a>

## FVulkanGraphicsPipelineState::GetVulkanPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 776 · function

```
VkPipeline FVulkanGraphicsPipelineState::GetVulkanPipeline() const
```

AST · строки 776–779

```
778 Возвращает VulkanPipeline
```

<a id="sym-1599478"></a>

## FVulkanGraphicsPipelineState::GetShader

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 781 · function

```
FRHIGraphicsShader * FVulkanGraphicsPipelineState::GetShader(EShaderFrequency Frequency) const
```

AST · строки 781–796

```
783 Выбор ветви — switch (Frequency)
785   Ветка SF_Vertex
785     Возвращает static_cast<FVulkanVertexShader*>(VulkanShaders[ShaderStage::Vertex])
786   Ветка SF_Pixel
786     Возвращает static_cast<FVulkanPixelShader*>(VulkanShaders[ShaderStage::Pixel])
787   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
788     Ветка SF_Mesh
788       Возвращает static_cast<FVulkanMeshShader*>(VulkanShaders[ShaderStage::Mesh])
789     Ветка SF_Amplification
789       Возвращает static_cast<FVulkanTaskShader*>(VulkanShaders[ShaderStage::Task])
791   Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
792     Ветка SF_Geometry
792       Возвращает static_cast<FVulkanGeometryShader*>(VulkanShaders[ShaderStage::Geometry])
794   Ветка default
794     Возвращает nullptr
```

<a id="sym-1599479"></a>

## FVulkanGraphicsPipelineState::DeleteVkPipeline

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 798 · prototype

```
void FVulkanGraphicsPipelineState::DeleteVkPipeline(bool bImmediate)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599360)

<a id="sym-1599480"></a>

## FVulkanGraphicsPipelineState::GetOrCreateShaderModules

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 799 · prototype

```
void FVulkanGraphicsPipelineState::GetOrCreateShaderModules(TRefCountPtr<FVulkanShaderModule> (& ShaderModulesOUT)[ShaderStage::NumGraphicsStages],FVulkanShader * const * Shaders)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599260)

<a id="sym-1599481"></a>

## FVulkanGraphicsPipelineState::GetPatchedSpirvCode

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 800 · prototype

```
FVulkanShader::FSpirvCode FVulkanGraphicsPipelineState::GetPatchedSpirvCode(FVulkanShader * Shader)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599261)

<a id="sym-1599482"></a>

## FVulkanGraphicsPipelineState::PurgeShaderModules

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 801 · prototype

```
void FVulkanGraphicsPipelineState::PurgeShaderModules(FVulkanShader * const * Shaders)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599262)

<a id="sym-1599483"></a>

## FVulkanGraphicsPipelineState::UsesBindless

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 803 · function

```
bool FVulkanGraphicsPipelineState::UsesBindless() const
```

AST · строки 803–806

```
805 Возвращает bUsesBindless
```

<a id="sym-1599484"></a>

## GetDefaultRenderingInputAttachmentIndexInfo

Source/Runtime/VulkanRHI/Private/VulkanPipeline.h, строка 850 · function

```
VkRenderingInputAttachmentIndexInfo GetDefaultRenderingInputAttachmentIndexInfo(uint32 NumColorAttachments)
```

AST · строки 850–876

```
852 Объявляет — static uint32 InputAttachmentIndices[] = { (uint32)FVulkanShaderHeader::EAttachmentType::Depth, (uint32)FVulkanShaderHeader::EAttachmentType::Color0, (uint32)FVulkanShaderHeader::EAttachmentType::Color1, (uint32)FVulkanShaderHeader::EAttachmentType::Color2, (uint32)FVulkanShaderHeader::EAttachmentType::Color3, (uint32)FVulkanShaderHeader::EAttachmentType::Color4, (uint32)FVulkanShaderHeader::EAttachmentType::Color5, (uint32)FVulkanShaderHeader::EAttachmentType::Color6, (uint32)FVulkanShaderHeader::EAttachmentType::Color7, };
864 Операция — static_assert(UE_ARRAY_COUNT(InputAttachmentIndices) == (uint32)FVulkanShaderHeader::EAttachmentType::Count, "Missing input attachment indices in static array!");
867 Объявляет — VkRenderingInputAttachmentIndexInfo RenderingInputAttachmentIndexInfo = { .sType = VK_STRUCTURE_TYPE_RENDERING_INPUT_ATTACHMENT_INDEX_INFO, .pNext = nullptr, .colorAttachmentCount = NumColorAttachments, .pColorAttachmentInputIndices = &InputAttachmentIndices[(uint32)FVulkanShaderHeader::EAttachmentType::Color0], .pDepthInputAttachmentIndex = &InputAttachmentIndices[(uint32)FVulkanShaderHeader::EAttachmentType::Depth], .pStencilInputAttachmentIndex = nullptr };
875 Возвращает RenderingInputAttachmentIndexInfo
```

<a id="sym-1599485"></a>

## ShouldAlwaysWriteDescriptors

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 29 · function

```
bool ShouldAlwaysWriteDescriptors()
```

AST · строки 29–36

```
31 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
32   Возвращает (GAlwaysWriteDS.GetValueOnAnyThread() != 0)
33   Ветка препроцессора — #else
34     Возвращает false
```

<a id="sym-1599486"></a>

## FVulkanComputePipelineDescriptorState::FVulkanComputePipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 38 · function

```
FVulkanComputePipelineDescriptorState::FVulkanComputePipelineDescriptorState(FVulkanDevice & InDevice,FVulkanComputePipeline * InComputePipeline)
```

AST · строки 38–61

```
39 Инициализирует — : FVulkanCommonPipelineDescriptorState(InDevice, ShaderStage::NumComputeStages, InComputePipeline->UsesBindless()) , ComputePipeline(InComputePipeline)
42 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
43 Вызывает check(InComputePipeline)
44 Объявляет — const FVulkanShaderHeader& CodeHeader = InComputePipeline->GetShaderCodeHeader();
45 Вызывает PackedUniformBufferState.Init(CodeHeader)
47 Записывает в DescriptorSetsLayout значение &InComputePipeline->GetLayout().GetDescriptorSetsLayout()
49 Записывает в UsedSetsMask значение (CodeHeader.Bindings.Num() > 0) ? 1 : 0
51 Вызывает CreateDescriptorWriteInfos()
52 Вызывает InComputePipeline->AddRef()
54 Перебор — for (const FVulkanShaderHeader::FGlobalSamplerInfo& GlobalSamplerInfo : CodeHeader.GlobalSamplerInfos)
56   Вызывает checkSlow(!bUseBindless)
57   Вызывает SetSamplerState(ShaderStage::Compute, GlobalSamplerInfo.BindingIndex, &Device.GetGlobalSamplers(GlobalSamplerInfo.Type))
60 Вызывает ensure(DSWriter.Num() == 0 || DSWriter.Num() == 1)
```

<a id="sym-1599487"></a>

## FVulkanCommonPipelineDescriptorState::CreateDescriptorWriteInfos

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 63 · function

```
void FVulkanCommonPipelineDescriptorState::CreateDescriptorWriteInfos()
```

AST · строки 63–167

```
65 Вызывает check(DSWriteContainer.DescriptorWrites.Num() == 0)
66 Вызывает check(UsedSetsMask <= (uint32)(((uint32)1 << MaxNumSets) - 1))
68 Цикл — for (uint32 Set = 0; Set < MaxNumSets; ++Set)
70   Объявляет — const FVulkanDescriptorSetsLayoutInfo::FStageInfo& StageInfo = DescriptorSetsLayout->StageInfos[Set];
71   Если (!StageInfo.Types.Num())
73     Переходит к следующей итерации — continue;
76   Если (UseVulkanDescriptorCache())
78     Вызывает DSWriteContainer.HashableDescriptorInfo.AddZeroed(StageInfo.Types.Num() + 1)
80   Вызывает DSWriteContainer.DescriptorWrites.AddZeroed(StageInfo.Types.Num())
81   Вызывает DSWriteContainer.DescriptorImageInfo.AddZeroed(StageInfo.NumImageInfos)
82   Вызывает DSWriteContainer.DescriptorBufferInfo.AddZeroed(StageInfo.NumBufferInfos)
83   Вызывает DSWriteContainer.AccelerationStructureWrites.AddZeroed(StageInfo.NumAccelerationStructures)
84   Вызывает DSWriteContainer.AccelerationStructures.AddZeroed(StageInfo.NumAccelerationStructures)
86   Вызывает checkf(StageInfo.Types.Num() < 255, TEXT("Need more bits for BindingToDynamicOffsetMap (currently 8)! Requires %d descriptor bindings in a set!"), StageInfo.Types.Num())
87   Вызывает DSWriteContainer.BindingToDynamicOffsetMap.AddUninitialized(StageInfo.Types.Num())
90 Вызывает FMemory::Memset(DSWriteContainer.BindingToDynamicOffsetMap.GetData(), 255, DSWriteContainer.BindingToDynamicOffsetMap.Num())
92 Вызывает check(DSWriter.Num() == 0)
93 Вызывает DSWriter.AddDefaulted(MaxNumSets)
95 Объявляет — const FVulkanSamplerState& DefaultSampler = Device.GetDefaultSampler();
96 Объявляет — const FVulkanView::FTextureView& DefaultImageView = ResourceCast(GBlackTexture->TextureRHI)->DefaultView->GetTextureView();
98 Объявляет — FVulkanHashableDescriptorInfo* CurrentHashableDescriptorInfo = nullptr;
99 Если (UseVulkanDescriptorCache())
101   Записывает в CurrentHashableDescriptorInfo значение DSWriteContainer.HashableDescriptorInfo.GetData()
103 Объявляет — VkWriteDescriptorSet* CurrentDescriptorWrite = DSWriteContainer.DescriptorWrites.GetData();
104 Объявляет — VkDescriptorImageInfo* CurrentImageInfo = DSWriteContainer.DescriptorImageInfo.GetData();
105 Объявляет — VkDescriptorBufferInfo* CurrentBufferInfo = DSWriteContainer.DescriptorBufferInfo.GetData();
106 Объявляет — VkWriteDescriptorSetAccelerationStructureKHR* CurrentAccelerationStructuresWriteDescriptors = DSWriteContainer.AccelerationStructureWrites.GetData();
107 Объявляет — VkAccelerationStructureKHR* CurrentAccelerationStructures = DSWriteContainer.AccelerationStructures.GetData();
109 Объявляет — uint8* CurrentBindingToDynamicOffsetMap = DSWriteContainer.BindingToDynamicOffsetMap.GetData();
110 Объявляет — TArray<uint32> DynamicOffsetsStart;
111 Вызывает DynamicOffsetsStart.AddZeroed(MaxNumSets)
112 Объявляет — uint32 TotalNumDynamicOffsets = 0;
114 Цикл — for (uint32 Set = 0; Set < MaxNumSets; ++Set)
116   Объявляет — const FVulkanDescriptorSetsLayoutInfo::FStageInfo& StageInfo = DescriptorSetsLayout->StageInfos[Set];
117   Если (!StageInfo.Types.Num())
119     Переходит к следующей итерации — continue;
122   Записывает в DynamicOffsetsStart[Set] значение TotalNumDynamicOffsets
124   Объявляет — const uint32 NumDynamicOffsets = DSWriter[Set].SetupDescriptorWrites( StageInfo.Types, CurrentHashableDescriptorInfo, CurrentDescriptorWrite, CurrentImageInfo, CurrentBufferInfo, CurrentBindingToDynamicOffsetMap, CurrentAccelerationStructuresWriteDescriptors, CurrentAccelerationStructures, DefaultSampler, DefaultImageView);
131   Если (bUseBindless)
133     Вызывает DSWriter[Set].BindlessUBIndices.SetNum(StageInfo.Types.Num())
135   Иначе
137     Вызывает DSWriter[Set].SetExcludedResources(GetExcludedResources(Set))
140   Обновляет TotalNumDynamicOffsets операцией += с NumDynamicOffsets
142   Если (CurrentHashableDescriptorInfo)
144     Обновляет CurrentHashableDescriptorInfo операцией += с StageInfo.Types.Num()
145     Записывает в CurrentHashableDescriptorInfo->Layout.Max0 значение UINT32_MAX
146     Записывает в CurrentHashableDescriptorInfo->Layout.Max1 значение UINT32_MAX
147     Записывает в CurrentHashableDescriptorInfo->Layout.LayoutId значение DescriptorSetsLayout->GetHandleIds()[Set]
148     Операция — ++CurrentHashableDescriptorInfo
151   Обновляет CurrentDescriptorWrite операцией += с StageInfo.Types.Num()
152   Обновляет CurrentImageInfo операцией += с StageInfo.NumImageInfos
153   Обновляет CurrentBufferInfo операцией += с StageInfo.NumBufferInfos
154   Обновляет CurrentAccelerationStructuresWriteDescriptors операцией += с StageInfo.NumAccelerationStructures
155   Обновляет CurrentAccelerationStructures операцией += с StageInfo.NumAccelerationStructures
157   Обновляет CurrentBindingToDynamicOffsetMap операцией += с StageInfo.Types.Num()
160 Вызывает DynamicOffsets.AddZeroed(TotalNumDynamicOffsets)
161 Цикл — for (uint32 Set = 0; Set < MaxNumSets; ++Set)
163   Записывает в DSWriter[Set].DynamicOffsets значение DynamicOffsetsStart[Set] + DynamicOffsets.GetData()
166 Вызывает DescriptorSetHandles.AddZeroed(MaxNumSets)
```

<a id="sym-1599488"></a>

## UpdatePackedUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 169 · function

```
VulkanRHI::FVulkanAllocation UpdatePackedUniformBuffers(const FPackedUniformBuffers & PackedUniformBuffers,FVulkanCommandListContext & InContext)
```

AST · строки 169–182

```
171 Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBuffers.GetBuffer();
173 Объявляет — const uint32 UBSize = (uint32)StagedUniformBuffer.Num();
174 Объявляет — const uint32 UBAlign = (uint32)InContext.Device.GetLimits().minUniformBufferOffsetAlignment;
176 Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
177 Объявляет — uint8* MappedPointer = InContext.Device.GetTempBlockAllocator().Alloc(UBSize, UBAlign, InContext, TempAllocation);
179 Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
181 Возвращает TempAllocation
```

<a id="sym-1599489"></a>

## SetDefaultDescriptorsForMissingBuffers

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 185 · function

```
void SetDefaultDescriptorsForMissingBuffers(FVulkanDescriptorSetWriter & DescriptorSetWriter,FRHIShader * Shader,const uint32 SpecializationHash)
```

AST · строки 185–245

```
188 Объявляет — const FVulkanView::FStructuredBufferView* DefaultStructureBufferUAV = nullptr;
189 Если (GEmptyStructuredBufferWithUAV && GEmptyStructuredBufferWithUAV->UnorderedAccessViewRHI.IsValid())
191   Записывает в DefaultStructureBufferUAV значение &ResourceCast(GEmptyStructuredBufferWithUAV->UnorderedAccessViewRHI.GetReference())->GetStructuredBufferView()
193 Объявляет — const FVulkanView::FTypedBufferView* DefaultTypedBufferSRV = nullptr;
194 Если (GEmptyVertexBufferWithUAV && GEmptyVertexBufferWithUAV->ShaderResourceViewRHI.IsValid())
196   Записывает в DefaultTypedBufferSRV значение &ResourceCast(GEmptyVertexBufferWithUAV->ShaderResourceViewRHI.GetReference())->GetTypedBufferView()
198 Объявляет — const FVulkanView::FTypedBufferView* DefaultTypedBufferUAV = nullptr;
199 Если (GEmptyVertexBufferWithUAV && GEmptyVertexBufferWithUAV->UnorderedAccessViewRHI.IsValid())
201   Записывает в DefaultTypedBufferUAV значение &ResourceCast(GEmptyVertexBufferWithUAV->UnorderedAccessViewRHI.GetReference())->GetTypedBufferView()
204 Объявляет — TArrayView<VkWriteDescriptorSet> DescriptorWrites(const_cast<VkWriteDescriptorSet*>(DescriptorSetWriter.GetWriteDescriptors()), DescriptorSetWriter.GetNumWrites());
205 Перебор — for (VkWriteDescriptorSet& Write : DescriptorWrites)
207   Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
208     Объявляет — const bool bIsExcludedFromSpecialization = Shader->IsExcludedFromSpecialization(Write.dstBinding, SpecializationHash);
209     Ветка препроцессора — #else
210       Объявляет — constexpr bool bIsExcludedFromSpecialization = true;
213   Выбор ветви — switch (Write.descriptorType)
215     Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
216       Если (DefaultStructureBufferUAV && (Write.pBufferInfo->buffer == VK_NULL_HANDLE))
218         Вызывает checkf(bIsExcludedFromSpecialization, TEXT("Missing a storage buffer binding that isn't excluded in this specialization!"))
219         Объявляет — VkDescriptorBufferInfo* BufferInfo = const_cast<VkDescriptorBufferInfo*>(Write.pBufferInfo);
220         Записывает в BufferInfo->buffer значение DefaultStructureBufferUAV->Buffer
221         Записывает в BufferInfo->offset значение DefaultStructureBufferUAV->Offset
222         Записывает в BufferInfo->range значение DefaultStructureBufferUAV->Size
224       Выходит из ближайшего цикла или switch — break;
225     Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
226       Если (DefaultTypedBufferUAV && (Write.pTexelBufferView == nullptr))
228         Вызывает checkf(bIsExcludedFromSpecialization, TEXT("Missing a storage texel buffer binding that isn't excluded in this specialization!"))
229         Объявляет — VkWriteDescriptorSet& BufferInfo = const_cast<VkWriteDescriptorSet&>(Write);
230         Записывает в Write.pTexelBufferView значение &DefaultTypedBufferUAV->View
232       Выходит из ближайшего цикла или switch — break;
233     Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
234       Если (DefaultTypedBufferSRV && (Write.pTexelBufferView == nullptr))
236         Вызывает checkf(bIsExcludedFromSpecialization, TEXT("Missing a uniform texel buffer binding that isn't excluded in this specialization!"))
237         Записывает в Write.pTexelBufferView значение &DefaultTypedBufferSRV->View
239       Выходит из ближайшего цикла или switch — break;
240     Ветка default
242       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599490"></a>

## FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 250 · function

```
bool FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

AST · строки 250–307

```
252 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
253   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanUpdateDescriptorSets)
257 Если (!UsedSetsMask)
259   Возвращает false
262 Если (PackedUniformBufferState.Dirty != 0)
264   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
265     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanApplyPackedUniformBuffers)
267   Вызывает SubmitPackedUniformBuffers<bUseDynamicGlobalUBs>(DSWriter[ShaderStage::Compute], UpdatePackedUniformBuffers(PackedUniformBufferState.UniformBuffers, Context))
268   Записывает в PackedUniformBufferState.Dirty значение 0
274 Если (!Context.AcquirePoolSetAndDescriptorsIfNeeded(*DescriptorSetsLayout, true, DescriptorSetHandles.GetData()))
276   Возвращает false
279 Объявляет — const VkDescriptorSet DescriptorSet = DescriptorSetHandles[0];
280 Вызывает DSWriter[0].SetDescriptorSet(DescriptorSet)
281 Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
282   Перебор — for(FVulkanDescriptorSetWriter& Writer : DSWriter)
284     Вызывает Writer.CheckAllWritten()
289 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
290   Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumUpdateDescriptors, DSWriteContainer.DescriptorWrites.Num())
291   Вызывает INC_DWORD_STAT(STAT_VulkanNumDescSets)
292   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanVkUpdateDS)
296 Если (ComputePipeline && ComputePipeline->GetComputeShader()->HasSpecializationConstants())
298   Вызывает check(ComputePipeline->GetSpecializationConstants().Num())
299   Объявляет — const uint32 SpecializationHash = GetTypeHash(ComputePipeline->GetSpecializationConstants());
300   Вызывает SetDefaultDescriptorsForMissingBuffers(DSWriter[ShaderStage::Compute], ComputePipeline->GetComputeShader(), SpecializationHash)
303 Вызывает VulkanRHI::vkUpdateDescriptorSets(Device.GetHandle(), DSWriteContainer.DescriptorWrites.Num(), DSWriteContainer.DescriptorWrites.GetData(), 0, nullptr)
306 Возвращает true
```

<a id="sym-1599491"></a>

## FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 309 · function

```
void FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors(FVulkanCommandListContext & Context)
```

AST · строки 309–413

```
311 Вызывает check(bUseBindless)
314 Вызывает check(DSWriteContainer.DescriptorBufferInfo.Num() == DSWriteContainer.DescriptorWrites.Num())
315 Вызывает check(DSWriteContainer.DescriptorImageInfo.Num() == 0)
317 Объявляет — const FVulkanShaderHeader& Header = ComputePipeline->GetShaderCodeHeader();
318 Вызывает checkf(Header.NumBoundUniformBuffers <= VulkanBindless::MaxUniformBuffersPerStage, TEXT("Compute shader has more uniform buffers than is permitted in bindless."))
319 Вызывает check(Header.NumBoundUniformBuffers == DSWriter[ShaderStage::EStage::Compute].NumWrites)
321 Если (Header.NumBoundUniformBuffers == 0)
323   Завершает вызов без значения
326 Объявляет — const VkDeviceSize UBOffsetAlignment = Device.GetLimits().minUniformBufferOffsetAlignment;
328 Объявляет — auto GetGlobalUBAlloc = [&]() { VulkanRHI::FVulkanAllocation TempAllocation; check(PackedUniformBufferState.Mask <= 1); if (PackedUniformBufferState.Mask != 0) { const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBufferState.UniformBuffers.GetBuffer(); const int32 UBSize = StagedUniformBuffer.Num(); uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, nullptr); FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize); } return TempAllocation; };
343 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
345   Объявляет — uint64 GlobalAddressOrFirstBinding = DSWriter[ShaderStage::EStage::Compute].BindlessUBIndices[0];
346   Если (Header.PackedGlobalsSize > 0)
348     Вызывает check(PackedUniformBufferState.Mask <= 1)
349     Если (PackedUniformBufferState.Mask != 0)
351       Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBufferState.UniformBuffers.GetBuffer();
352       Объявляет — const int32 UBSize = StagedUniformBuffer.Num();
354       Объявляет — VkDescriptorAddressInfoEXT AddressInfo;
355       Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
356       Объявляет — uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, &AddressInfo);
357       Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
359       Записывает в GlobalAddressOrFirstBinding значение AddressInfo.address
361     Иначе
363       Записывает в GlobalAddressOrFirstBinding значение MAX_uint64
367   Объявляет — TConstArrayView<uint32> Bindings;
368   Если (Header.NumBoundUniformBuffers > 1)
370     Записывает в Bindings значение TConstArrayView<uint32>(&DSWriter[ShaderStage::EStage::Compute].BindlessUBIndices[1], Header.NumBoundUniformBuffers - 1)
373   Вызывает Context.GetCommandBuffer().SetBindingPushConstants(SF_Compute, GlobalAddressOrFirstBinding, Bindings)
375 Иначе
378   Объявляет — TArray<VkWriteDescriptorSet, TInlineAllocator<VulkanBindless::MaxUniformBuffersPerStage>> UBWrites;
379   Вызывает UBWrites.SetNumZeroed(Header.NumBoundUniformBuffers)
380   Вызывает FMemory::Memcpy(UBWrites.GetData(), DSWriter[ShaderStage::EStage::Compute].WriteDescriptors, Header.NumBoundUniformBuffers * sizeof(VkWriteDescriptorSet))
382   Объявляет — VkDescriptorBufferInfo ConstantBufferInfo;
385   Вызывает check(PackedUniformBufferState.Mask <= 1)
386   Если (PackedUniformBufferState.Mask != 0)
388     Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBufferState.UniformBuffers.GetBuffer();
389     Объявляет — const int32 UBSize = StagedUniformBuffer.Num();
391     Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
392     Объявляет — uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, nullptr);
393     Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
395     Объявляет — VkWriteDescriptorSet& WriteDescriptorSet = UBWrites[0];
396     Вызывает check(WriteDescriptorSet.dstBinding == 0)
397     Вызывает check(WriteDescriptorSet.dstArrayElement == 0)
398     Вызывает check(WriteDescriptorSet.descriptorCount == 1)
399     Вызывает check(WriteDescriptorSet.descriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
401     Записывает в WriteDescriptorSet.pBufferInfo значение &ConstantBufferInfo
403     Записывает в ConstantBufferInfo.buffer значение TempAllocation.GetBufferHandle()
404     Записывает в ConstantBufferInfo.offset значение TempAllocation.Offset
405     Записывает в ConstantBufferInfo.range значение UBSize
407     Записывает в PackedUniformBufferState.Dirty значение 0
411   Вызывает Device.GetBindlessDescriptorManager()->RegisterUniformBuffers(Context, VK_SHADER_STAGE_COMPUTE_BIT, UBWrites)
```

<a id="sym-1599492"></a>

## FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors::__anon6ff6517e0102

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 329 · function

```
FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors::__anon6ff6517e0102()
```

Лямбда AST · строки 329–341

```
328 Захват лямбды — [&]
330 Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
331 Вызывает check(PackedUniformBufferState.Mask <= 1)
332 Если (PackedUniformBufferState.Mask != 0)
334   Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBufferState.UniformBuffers.GetBuffer();
335   Объявляет — const int32 UBSize = StagedUniformBuffer.Num();
337   Объявляет — uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, nullptr);
338   Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
340 Возвращает TempAllocation
```

<a id="sym-1599493"></a>

## FVulkanComputePipelineDescriptorState::GetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 415 · function

```
TArray<uint32> FVulkanComputePipelineDescriptorState::GetExcludedResources(uint32 SetIndex) const
```

AST · строки 415–434

```
417 Вызывает check(SetIndex == 0)
419 Объявляет — TArray<uint32> ExcludedResources;
420 Объявляет — FRHIShader* RHIShader = ComputePipeline->GetComputeShader();
421 Если (RHIShader && RHIShader->HasSpecializationConstants())
423   Объявляет — const uint32 SpecializationHash = GetTypeHash(ComputePipeline->GetSpecializationConstants());
425   Перебор — for (auto& Pair : RHIShader->GetSpecializationExclusions())
427     Если (Pair.Value.Contains(SpecializationHash))
429       Вызывает ExcludedResources.Add(Pair.Key)
433 Возвращает ExcludedResources
```

<a id="sym-1599494"></a>

## FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 437 · function

```
FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState(FVulkanDevice & InDevice,FVulkanGraphicsPipelineState * InGfxPipeline)
```

AST · строки 437–511

```
438 Инициализирует — : FVulkanCommonPipelineDescriptorState(InDevice, ShaderStage::NumGraphicsStages, InGfxPipeline->UsesBindless()) , GfxPipeline(InGfxPipeline)
441 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanShaders)
443 Вызывает check(InGfxPipeline && InGfxPipeline->Layout && InGfxPipeline->Layout->IsGfxLayout())
444 Записывает в DescriptorSetsLayout значение &InGfxPipeline->Layout->GetDescriptorSetsLayout()
446 Записывает в UsedSetsMask значение 0
448 Объявляет — const FVulkanShaderFactory& ShaderFactory = Device.GetShaderFactory();
450 Объявляет — TStaticArray<const FVulkanShaderHeader*, ShaderStage::NumGraphicsStages> StageHeaders(InPlace, nullptr);
452 Объявляет — auto InitStage = [this, &StageHeaders](const FVulkanShader* InShader, ShaderStage::EStage InStage) { check(InShader); PackedUniformBufferStates[InStage].Init(InShader->GetCodeHeader()); UsedSetsMask |= InShader->GetCodeHeader().Bindings.Num() ? (1u << InStage) : 0u; StageHeaders[InStage] = &InShader->GetCodeHeader(); };
461 Если (uint64 VertexShaderKey = InGfxPipeline->GetShaderKey(SF_Vertex))
463   Объявляет — const FVulkanVertexShader* VertexShader = ShaderFactory.LookupShader<FVulkanVertexShader>(VertexShaderKey);
464   Вызывает InitStage(VertexShader, ShaderStage::Vertex)
467 Если (uint64 PixelShaderKey = InGfxPipeline->GetShaderKey(SF_Pixel))
469   Объявляет — const FVulkanPixelShader* PixelShader = ShaderFactory.LookupShader<FVulkanPixelShader>(PixelShaderKey);
470   Вызывает InitStage(PixelShader, ShaderStage::Pixel)
473 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
474   Если (uint64 MeshShaderKey = InGfxPipeline->GetShaderKey(SF_Mesh))
476     Объявляет — const FVulkanMeshShader* MeshShader = ShaderFactory.LookupShader<FVulkanMeshShader>(MeshShaderKey);
477     Вызывает InitStage(MeshShader, ShaderStage::Mesh)
480   Если (uint64 TaskShaderKey = InGfxPipeline->GetShaderKey(SF_Amplification))
482     Объявляет — const FVulkanTaskShader* TaskShader = ShaderFactory.LookupShader<FVulkanTaskShader>(TaskShaderKey);
483     Вызывает InitStage(TaskShader, ShaderStage::Task)
487 Ветка препроцессора — #if VULKAN_SUPPORTS_GEOMETRY_SHADERS
488   Если (uint64 GeometryShaderKey = InGfxPipeline->GetShaderKey(SF_Geometry))
490     Объявляет — const FVulkanGeometryShader* GeometryShader = ShaderFactory.LookupShader<FVulkanGeometryShader>(GeometryShaderKey);
491     Вызывает InitStage(GeometryShader, ShaderStage::Geometry)
495 Вызывает CreateDescriptorWriteInfos()
498 Вызывает InGfxPipeline->AddRef()
500 Цикл — for (int32 StageIndex = 0; StageIndex < StageHeaders.Num(); ++StageIndex)
502   Если (const FVulkanShaderHeader* CodeHeader = StageHeaders[StageIndex])
504     Перебор — for (const FVulkanShaderHeader::FGlobalSamplerInfo& GlobalSamplerInfo : CodeHeader->GlobalSamplerInfos)
506       Вызывает checkSlow(!bUseBindless)
507       Вызывает SetSamplerState(StageIndex, GlobalSamplerInfo.BindingIndex, &Device.GetGlobalSamplers(GlobalSamplerInfo.Type))
```

<a id="sym-1599495"></a>

## FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState::__anon6ff6517e0202

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 453 · function

```
FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState::__anon6ff6517e0202(const FVulkanShader* InShader, ShaderStage::EStage InStage)
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — [this, &StageHeaders]
454 Вызывает check(InShader)
456 Вызывает PackedUniformBufferStates[InStage].Init(InShader->GetCodeHeader())
457 Обновляет UsedSetsMask операцией |= с InShader->GetCodeHeader().Bindings.Num() ? (1u << InStage) : 0u
458 Записывает в StageHeaders[InStage] значение &InShader->GetCodeHeader()
```

<a id="sym-1599496"></a>

## FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 514 · function

```
bool FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

AST · строки 514–604

```
516 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
517   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanUpdateDescriptorSets)
521 Если (!UsedSetsMask)
523   Возвращает false
528 Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
529   Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanApplyPackedUniformBuffers)
531 Цикл — for (int32 Stage = 0; Stage < ShaderStage::NumGraphicsStages; ++Stage)
533   Объявляет — FVulkanPackedUniformBufferState& State = PackedUniformBufferStates[Stage];
534   Если (State.Dirty != 0)
536     Вызывает MarkDirty(SubmitPackedUniformBuffers<bUseDynamicGlobalUBs>(DSWriter[Stage], UpdatePackedUniformBuffers(State.UniformBuffers, Context)))
537     Записывает в State.Dirty значение 0
542 Если (UseVulkanDescriptorCache() && !HasVolatileResources())
544   Если (bIsResourcesDirty)
546     Вызывает Device.GetDescriptorSetCache().GetDescriptorSets(GetDSetsKey(), *DescriptorSetsLayout, DSWriter, DescriptorSetHandles.GetData())
547     Записывает в bIsResourcesDirty значение false
550 Иначе
552   Объявляет — const bool bNeedsWrite = (bIsResourcesDirty || ShouldAlwaysWriteDescriptors());
555   Если (Context.AcquirePoolSetAndDescriptorsIfNeeded(*DescriptorSetsLayout, bNeedsWrite, DescriptorSetHandles.GetData()))
558     Объявляет — uint32 RemainingSetsMask = UsedSetsMask;
559     Объявляет — uint32 Set = 0;
560     Объявляет — uint32 NumSets = 0;
561     Цикл с условием — while (RemainingSetsMask)
563       Если (RemainingSetsMask & 1)
565         Объявляет — const VkDescriptorSet DescriptorSet = DescriptorSetHandles[Set];
566         Вызывает DSWriter[Set].SetDescriptorSet(DescriptorSet)
567         Ветка препроцессора — #if VULKAN_VALIDATE_DESCRIPTORS_WRITTEN
568           Вызывает DSWriter[Set].CheckAllWritten()
570         Операция — ++NumSets
573       Операция — ++Set
574       Обновляет RemainingSetsMask операцией >>= с 1
576     Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
577       Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumUpdateDescriptors, DSWriteContainer.DescriptorWrites.Num())
578       Вызывает INC_DWORD_STAT_BY(STAT_VulkanNumDescSets, NumSets)
584     Цикл — for (uint32 Stage = 0; Stage < MaxNumSets; ++Stage)
586       Объявляет — FRHIShader* Shader = GfxPipeline->GetShader(GetFrequencyForGfxStage((ShaderStage::EStage)Stage));
587       Если (Shader && Shader->HasSpecializationConstants())
589         Объявляет — const uint32 SpecializationHash = GetTypeHash(GfxPipeline->SpecializationConstants[Stage]);
590         Вызывает SetDefaultDescriptorsForMissingBuffers(DSWriter[Stage], Shader, SpecializationHash)
594     Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
595       Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanVkUpdateDS)
597     Вызывает VulkanRHI::vkUpdateDescriptorSets(Device.GetHandle(), DSWriteContainer.DescriptorWrites.Num(), DSWriteContainer.DescriptorWrites.GetData(), 0, nullptr)
599     Записывает в bIsResourcesDirty значение false
603 Возвращает true
```

<a id="sym-1599497"></a>

## FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 606 · function

```
void FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors(FVulkanCommandListContext & Context)
```

AST · строки 606–760

```
608 Вызывает check(bUseBindless)
611 Вызывает check(DSWriteContainer.DescriptorBufferInfo.Num() == DSWriteContainer.DescriptorWrites.Num())
612 Вызывает check(DSWriteContainer.DescriptorImageInfo.Num() == 0)
614 Вызывает checkf(!GfxPipeline->GetVulkanShader(SF_Vertex) || !GfxPipeline->GetVulkanShader(SF_Geometry) || GfxPipeline->GetVulkanShader(SF_Vertex)->GetCodeHeader().NumBoundUniformBuffers + GfxPipeline->GetVulkanShader(SF_Geometry)->GetCodeHeader().NumBoundUniformBuffers < VulkanBindless::MaxUniformBuffersPerStage, TEXT("Sum of Vertex UB count and Gemetry UB count exceeds bindless limit."))
619 Вызывает checkf(!GfxPipeline->GetVulkanShader(SF_Mesh) || !GfxPipeline->GetVulkanShader(SF_Amplification) || GfxPipeline->GetVulkanShader(SF_Mesh)->GetCodeHeader().NumBoundUniformBuffers + GfxPipeline->GetVulkanShader(SF_Amplification)->GetCodeHeader().NumBoundUniformBuffers < VulkanBindless::MaxUniformBuffersPerStage, TEXT("Sum of Mesh UB count and Task UB count exceeds bindless limit."))
624 Объявляет — const VkDeviceSize UBOffsetAlignment = Device.GetLimits().minUniformBufferOffsetAlignment;
626 Объявляет — auto GetGlobalUBAlloc = [&](int32 Stage) { VulkanRHI::FVulkanAllocation TempAllocation; FVulkanPackedUniformBufferState& State = PackedUniformBufferStates[Stage]; check(State.Mask <= 1); if (State.Mask != 0) { const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = State.UniformBuffers.GetBuffer(); const int32 UBSize = StagedUniformBuffer.Num(); uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, nullptr); FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize); State.Dirty = 0; } return TempAllocation; };
646 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
648   Цикл — for (int32 Stage = 0; Stage < ShaderStage::NumGraphicsStages; ++Stage)
650     Объявляет — const EShaderFrequency Frequency = GetFrequencyForGfxStage((ShaderStage::EStage)Stage);
651     Объявляет — const FVulkanShader* VulkanShader = GfxPipeline->GetVulkanShader(Frequency);
652     Если (!VulkanShader)
654       Переходит к следующей итерации — continue;
657     Объявляет — const FVulkanShaderHeader& Header = VulkanShader->GetCodeHeader();
658     Объявляет — const TArray<uint32>& BindlessUBIndices = DSWriter[Stage].BindlessUBIndices;
659     Вызывает check(BindlessUBIndices.Num() == Header.NumBoundUniformBuffers)
661     Если (Header.NumBoundUniformBuffers == 0)
663       Переходит к следующей итерации — continue;
666     Объявляет — uint64 GlobalAddressOrFirstBinding = DSWriter[Stage].BindlessUBIndices[0];
667     Если (Header.PackedGlobalsSize > 0)
669       Вызывает check(PackedUniformBufferStates[Stage].Mask <= 1)
670       Если (PackedUniformBufferStates[Stage].Mask != 0)
672         Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = PackedUniformBufferStates[Stage].UniformBuffers.GetBuffer();
673         Объявляет — const int32 UBSize = StagedUniformBuffer.Num();
675         Объявляет — VkDescriptorAddressInfoEXT AddressInfo;
676         Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
677         Объявляет — uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, &AddressInfo);
678         Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
680         Записывает в GlobalAddressOrFirstBinding значение AddressInfo.address
682       Иначе
684         Записывает в GlobalAddressOrFirstBinding значение MAX_uint64
688     Объявляет — TConstArrayView<uint32> Bindings;
689     Если (Header.NumBoundUniformBuffers > 1)
691       Записывает в Bindings значение TConstArrayView<uint32>(&BindlessUBIndices[1], Header.NumBoundUniformBuffers - 1)
694     Вызывает Context.GetCommandBuffer().SetBindingPushConstants(Frequency, GlobalAddressOrFirstBinding, Bindings)
697 Иначе
699   Объявляет — TArray<VkWriteDescriptorSet, TInlineAllocator<VulkanBindless::MaxUniformBuffersTotal>> UBCompactedWrites;
700   Объявляет — TStaticArray<VkDescriptorBufferInfo, ShaderStage::NumGraphicsStages> ConstantBufferInfos;
702   Объявляет — VkShaderStageFlags StageFlags = 0;
704   Ветка препроцессора — #if VULKAN_ENABLE_AGGRESSIVE_STATS
705     Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanApplyPackedUniformBuffers)
707   Цикл — for (int32 Stage = 0; Stage < ShaderStage::NumGraphicsStages; ++Stage)
709     Объявляет — const EShaderFrequency Frequency = GetFrequencyForGfxStage((ShaderStage::EStage)Stage);
710     Объявляет — const FVulkanShader* VulkanShader = GfxPipeline->GetVulkanShader(Frequency);
711     Если (!VulkanShader)
713       Переходит к следующей итерации — continue;
716     Обновляет StageFlags операцией |= с UEFrequencyToVKStageBit(Frequency)
718     Объявляет — const FVulkanShaderHeader& Header = VulkanShader->GetCodeHeader();
721     Объявляет — const int32 BindingOffset = VulkanBindless::GetOffsetForFrequency(Frequency);
722     Цикл — for (int32 UBIndex = 0; UBIndex < (int32)Header.NumBoundUniformBuffers; ++UBIndex)
724       Объявляет — const VkWriteDescriptorSet& WriteDescriptorSet = DSWriter[Stage].WriteDescriptors[UBIndex];
725       Вызывает check(WriteDescriptorSet.dstBinding == UBIndex)
726       Вызывает check(WriteDescriptorSet.dstArrayElement == 0)
727       Вызывает check(WriteDescriptorSet.descriptorCount == 1)
728       Вызывает check(WriteDescriptorSet.descriptorType == VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER)
730       Объявляет — VkWriteDescriptorSet& CompactedWrite = UBCompactedWrites.Add_GetRef(WriteDescriptorSet);
731       Если (BindingOffset < 0)
733         Записывает в CompactedWrite.dstBinding значение VulkanBindless::MaxUniformBuffersTotal - UBIndex - 1
735       Иначе
737         Записывает в CompactedWrite.dstBinding значение BindingOffset + UBIndex
740       Если (UBIndex == 0)
742         Объявляет — VulkanRHI::FVulkanAllocation TempAllocation = GetGlobalUBAlloc(Stage);
743         Если (TempAllocation.IsValid())
745           Объявляет — VkDescriptorBufferInfo& ConstantBufferInfo = ConstantBufferInfos[Stage];
747           Записывает в CompactedWrite.pBufferInfo значение &ConstantBufferInfo
749           Записывает в ConstantBufferInfo.buffer значение TempAllocation.GetBufferHandle()
750           Записывает в ConstantBufferInfo.offset значение TempAllocation.Offset
751           Записывает в ConstantBufferInfo.range значение TempAllocation.Size
758   Вызывает Device.GetBindlessDescriptorManager()->RegisterUniformBuffers(Context, StageFlags, UBCompactedWrites)
```

<a id="sym-1599498"></a>

## FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors::__anon6ff6517e0302

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 627 · function

```
FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors::__anon6ff6517e0302(int32 Stage)
```

Лямбда AST · строки 627–644

```
626 Захват лямбды — [&]
628 Объявляет — VulkanRHI::FVulkanAllocation TempAllocation;
630 Объявляет — FVulkanPackedUniformBufferState& State = PackedUniformBufferStates[Stage];
631 Вызывает check(State.Mask <= 1)
632 Если (State.Mask != 0)
634   Объявляет — const FPackedUniformBuffers::FPackedBuffer& StagedUniformBuffer = State.UniformBuffers.GetBuffer();
635   Объявляет — const int32 UBSize = StagedUniformBuffer.Num();
637   Объявляет — uint8* MappedPointer = Device.GetTempBlockAllocator().Alloc(UBSize, UBOffsetAlignment, Context, TempAllocation, nullptr);
638   Вызывает FMemory::Memcpy(MappedPointer, StagedUniformBuffer.GetData(), UBSize)
640   Записывает в State.Dirty значение 0
643 Возвращает TempAllocation
```

<a id="sym-1599499"></a>

## FVulkanGraphicsPipelineDescriptorState::GetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 762 · function

```
TArray<uint32> FVulkanGraphicsPipelineDescriptorState::GetExcludedResources(uint32 SetIndex) const
```

AST · строки 762–781

```
764 Вызывает check(SetIndex < ShaderStage::NumGraphicsStages)
766 Объявляет — TArray<uint32> ExcludedResources;
767 Объявляет — FRHIShader* RHIShader = GfxPipeline->GetShader(GetFrequencyForGfxStage((ShaderStage::EStage)SetIndex));
768 Если (RHIShader && RHIShader->HasSpecializationConstants())
770   Объявляет — const uint32 SpecializationHash = GetTypeHash(GfxPipeline->SpecializationConstants[SetIndex]);
772   Перебор — for (auto& Pair : RHIShader->GetSpecializationExclusions())
774     Если (Pair.Value.Contains(SpecializationHash))
776       Вызывает ExcludedResources.Add(Pair.Key)
780 Возвращает ExcludedResources
```

<a id="sym-1599500"></a>

## FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 785 · prototype

```
bool FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599496)

<a id="sym-1599501"></a>

## FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 786 · prototype

```
bool FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599496)

<a id="sym-1599502"></a>

## FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 787 · prototype

```
bool FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599490)

<a id="sym-1599503"></a>

## FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 788 · prototype

```
bool FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599490)

<a id="sym-1599504"></a>

## FVulkanCommonPipelineDescriptorState::SetSRV

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 791 · function

```
void FVulkanCommonPipelineDescriptorState::SetSRV(bool bCompute,uint8 DescriptorSet,uint32 BindingIndex,FVulkanShaderResourceView * SRV)
```

AST · строки 791–823

```
793 Вызывает check(!bUseBindless)
795 Выбор ветви — switch (SRV->GetViewType())
797   Ветка FVulkanView::EType::Null
798     Вызывает checkf(false, TEXT("Attempt to bind a null SRV."))
799     Выходит из ближайшего цикла или switch — break;
801   Ветка FVulkanView::EType::TypedBuffer
802     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteUniformTexelBuffer(BindingIndex, SRV->GetTypedBufferView()))
803     Выходит из ближайшего цикла или switch — break;
805   Ветка FVulkanView::EType::Texture
807     Объявляет — const ERHIAccess Access = bCompute ? ERHIAccess::SRVCompute : ERHIAccess::SRVGraphics;
808     Объявляет — const FVulkanTexture* VulkanTexture = ResourceCast(SRV->GetTexture());
809     Объявляет — const VkImageLayout Layout = FVulkanPipelineBarrier::GetDefaultLayout(*VulkanTexture, Access);
810     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteImage(BindingIndex, SRV->GetTextureView(), Layout))
812     Выходит из ближайшего цикла или switch — break;
814   Ветка FVulkanView::EType::StructuredBuffer
815     Вызывает check((ResourceCast(SRV->GetBuffer())->GetBufferUsageFlags() & VK_BUFFER_USAGE_STORAGE_BUFFER_BIT) == VK_BUFFER_USAGE_STORAGE_BUFFER_BIT)
816     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteStorageBuffer(BindingIndex, SRV->GetStructuredBufferView()))
817     Выходит из ближайшего цикла или switch — break;
819   Ветка FVulkanView::EType::AccelerationStructure
820     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteAccelerationStructure(BindingIndex, SRV->GetAccelerationStructureView().Handle))
821     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599505"></a>

## FVulkanCommonPipelineDescriptorState::SetUAV

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.cpp, строка 825 · function

```
void FVulkanCommonPipelineDescriptorState::SetUAV(bool bCompute,uint8 DescriptorSet,uint32 BindingIndex,FVulkanUnorderedAccessView * UAV)
```

AST · строки 825–857

```
827 Вызывает check(!bUseBindless)
829 Выбор ветви — switch (UAV->GetViewType())
831   Ветка FVulkanView::EType::Null
832     Вызывает checkf(false, TEXT("Attempt to bind a null UAV."))
833     Выходит из ближайшего цикла или switch — break;
835   Ветка FVulkanView::EType::TypedBuffer
836     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteStorageTexelBuffer(BindingIndex, UAV->GetTypedBufferView()))
837     Выходит из ближайшего цикла или switch — break;
839   Ветка FVulkanView::EType::Texture
841     Объявляет — const ERHIAccess Access = bCompute ? ERHIAccess::UAVCompute : ERHIAccess::UAVGraphics;
842     Объявляет — const FVulkanTexture* VulkanTexture = ResourceCast(UAV->GetTexture());
843     Объявляет — const VkImageLayout ExpectedLayout = FVulkanPipelineBarrier::GetDefaultLayout(*VulkanTexture, Access);
844     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteStorageImage(BindingIndex, UAV->GetTextureView(), ExpectedLayout))
846     Выходит из ближайшего цикла или switch — break;
848   Ветка FVulkanView::EType::StructuredBuffer
849     Вызывает check((ResourceCast(UAV->GetBuffer())->GetBufferUsageFlags() & VK_BUFFER_USAGE_STORAGE_BUFFER_BIT) == VK_BUFFER_USAGE_STORAGE_BUFFER_BIT)
850     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteStorageBuffer(BindingIndex, UAV->GetStructuredBufferView()))
851     Выходит из ближайшего цикла или switch — break;
853   Ветка FVulkanView::EType::AccelerationStructure
854     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteAccelerationStructure(BindingIndex, UAV->GetAccelerationStructureView().Handle))
855     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599506"></a>

## FVulkanCommonPipelineDescriptorState::FVulkanCommonPipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 26 · function

```
FVulkanCommonPipelineDescriptorState::FVulkanCommonPipelineDescriptorState(FVulkanDevice & InDevice,uint32 InMaxNumSets,bool InUsesBindless)
```

AST · строки 26–31

```
27 Инициализирует — : Device(InDevice) , MaxNumSets(InMaxNumSets) , bUseBindless(InUsesBindless)
30 Пустое тело функции.
```

<a id="sym-1599507"></a>

## FVulkanCommonPipelineDescriptorState::~FVulkanCommonPipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 33 · prototype

```
FVulkanCommonPipelineDescriptorState::~FVulkanCommonPipelineDescriptorState()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1599508"></a>

## FVulkanCommonPipelineDescriptorState::GetDSetsKey

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 35 · function

```
const FVulkanDSetsKey & FVulkanCommonPipelineDescriptorState::GetDSetsKey() const
```

Границы Ctags · строки 35–45

```
37 Вызывает check(UseVulkanDescriptorCache())
38 Если (bIsDSetsKeyDirty)
40   Вызывает DSetsKey.GenerateFromData(DSWriteContainer.HashableDescriptorInfo.GetData(), sizeof(FVulkanHashableDescriptorInfo) * DSWriteContainer.HashableDescriptorInfo.Num())
42   Записывает в bIsDSetsKeyDirty значение false
44 Возвращает DSetsKey
```

<a id="sym-1599509"></a>

## FVulkanCommonPipelineDescriptorState::HasVolatileResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 47 · function

```
bool FVulkanCommonPipelineDescriptorState::HasVolatileResources() const
```

AST · строки 47–57

```
49 Перебор — for (const FVulkanDescriptorSetWriter& Writer : DSWriter)
51   Если (Writer.bHasVolatileResources)
53     Возвращает true
56 Возвращает false
```

<a id="sym-1599510"></a>

## FVulkanCommonPipelineDescriptorState::MarkDirty

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 59 · function

```
void FVulkanCommonPipelineDescriptorState::MarkDirty(bool bDirty)
```

AST · строки 59–63

```
61 Обновляет bIsResourcesDirty операцией |= с bDirty
62 Обновляет bIsDSetsKeyDirty операцией |= с bDirty
```

<a id="sym-1599511"></a>

## FVulkanCommonPipelineDescriptorState::SetSRV

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 65 · prototype

```
void FVulkanCommonPipelineDescriptorState::SetSRV(bool bCompute,uint8 DescriptorSet,uint32 BindingIndex,FVulkanShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599504)

<a id="sym-1599512"></a>

## FVulkanCommonPipelineDescriptorState::SetUAV

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 66 · prototype

```
void FVulkanCommonPipelineDescriptorState::SetUAV(bool bCompute,uint8 DescriptorSet,uint32 BindingIndex,FVulkanUnorderedAccessView * UAV)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599505)

<a id="sym-1599513"></a>

## FVulkanCommonPipelineDescriptorState::SetTexture

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 68 · function

```
void FVulkanCommonPipelineDescriptorState::SetTexture(uint8 DescriptorSet,uint32 BindingIndex,const FVulkanTexture * Texture,VkImageLayout Layout)
```

AST · строки 68–82

```
70 Вызывает check(!bUseBindless)
71 Вызывает check(Texture && Texture->PartialView)
74 Если (Texture->SupportsSampling())
76   Вызывает MarkDirty(DSWriter[DescriptorSet].WriteImage(BindingIndex, Texture->PartialView->GetTextureView(), Layout))
78 Иначе
80   Вызывает MarkDirty(DSWriter[DescriptorSet].WriteStorageImage(BindingIndex, Texture->PartialView->GetTextureView(), Layout))
```

<a id="sym-1599514"></a>

## FVulkanCommonPipelineDescriptorState::SetSamplerState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 84 · function

```
void FVulkanCommonPipelineDescriptorState::SetSamplerState(uint8 DescriptorSet,uint32 BindingIndex,const FVulkanSamplerState * Sampler)
```

AST · строки 84–89

```
86 Вызывает check(!bUseBindless)
87 Вызывает check(Sampler && Sampler->Sampler != VK_NULL_HANDLE)
88 Вызывает MarkDirty(DSWriter[DescriptorSet].WriteSampler(BindingIndex, *Sampler))
```

<a id="sym-1599515"></a>

## FVulkanCommonPipelineDescriptorState::SetInputAttachment

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 91 · function

```
void FVulkanCommonPipelineDescriptorState::SetInputAttachment(uint8 DescriptorSet,uint32 BindingIndex,const FVulkanView::FTextureView & TextureView,VkImageLayout Layout)
```

AST · строки 91–95

```
93 Вызывает check(!bUseBindless)
94 Вызывает MarkDirty(DSWriter[DescriptorSet].WriteInputAttachment(BindingIndex, TextureView, Layout))
```

<a id="sym-1599516"></a>

## FVulkanCommonPipelineDescriptorState::SetUniformBuffer

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 97 · function

```
void FVulkanCommonPipelineDescriptorState::SetUniformBuffer(uint8 DescriptorSet,uint32 BindingIndex,const FVulkanUniformBuffer * UniformBuffer,bool bDynamic)
```

AST · строки 97–115

```
99 Объявляет — const VulkanRHI::FVulkanAllocation& Allocation = UniformBuffer->GetAllocation();
100 Объявляет — const VkDeviceSize Range = UniformBuffer->IsUniformView() ? PLATFORM_MAX_UNIFORM_BUFFER_RANGE : UniformBuffer->GetSize();
102 Если (bUseBindless)
104   Вызывает check(!bDynamic)
105   Вызывает MarkDirty(DSWriter[DescriptorSet].WriteBindlessUniformBuffer(Device, BindingIndex, UniformBuffer))
107 Иначе
107   Если (bDynamic)
109     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteDynamicUniformBuffer(BindingIndex, Allocation.GetBufferHandle(), Allocation.HandleId, 0, Range, UniformBuffer->GetOffset()))
111   Иначе
113     Вызывает MarkDirty(DSWriter[DescriptorSet].WriteUniformBuffer(BindingIndex, Allocation.GetBufferHandle(), Allocation.HandleId, UniformBuffer->GetOffset(), Range))
```

<a id="sym-1599517"></a>

## FVulkanCommonPipelineDescriptorState::SetUniformBufferDynamicOffset

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 117 · function

```
void FVulkanCommonPipelineDescriptorState::SetUniformBufferDynamicOffset(uint8 DescriptorSet,uint32 BindingIndex,uint32 DynamicOffset)
```

AST · строки 117–121

```
119 Объявляет — const uint8 DynamicOffsetIndex = DSWriter[DescriptorSet].BindingToDynamicOffsetMap[BindingIndex];
120 Записывает в DSWriter[DescriptorSet].DynamicOffsets[DynamicOffsetIndex] значение DynamicOffset
```

<a id="sym-1599518"></a>

## FVulkanCommonPipelineDescriptorState::GetDescriptorType

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 123 · function

```
VkDescriptorType FVulkanCommonPipelineDescriptorState::GetDescriptorType(uint8 DescriptorSet,uint32 BindingIndex) const
```

AST · строки 123–127

```
125 Объявляет — const TArray<FVulkanDescriptorSetsLayout::FSetLayout>& Layouts = DescriptorSetsLayout->GetLayouts();
126 Возвращает Layouts[DescriptorSet].LayoutBindings[BindingIndex].descriptorType
```

<a id="sym-1599519"></a>

## FVulkanCommonPipelineDescriptorState::GetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 129 · prototype

```
TArray<uint32> FVulkanCommonPipelineDescriptorState::GetExcludedResources(uint32 SetIndex) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1599520"></a>

## FVulkanCommonPipelineDescriptorState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 132 · function

```
void FVulkanCommonPipelineDescriptorState::Reset()
```

AST · строки 132–138

```
134 Перебор — for(FVulkanDescriptorSetWriter& Writer : DSWriter)
136   Вызывает Writer.Reset()
```

<a id="sym-1599521"></a>

## FVulkanCommonPipelineDescriptorState::Bind

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 139 · function

```
void FVulkanCommonPipelineDescriptorState::Bind(VkCommandBuffer CmdBuffer,VkPipelineLayout PipelineLayout,VkPipelineBindPoint BindPoint)
```

AST · строки 139–154

```
142 Если (!bUseBindless && UsedSetsMask)
144   Объявляет — const uint32 FirstSet = FMath::CountTrailingZeros(UsedSetsMask);
145   Объявляет — const uint32 NumSets = 32 - FMath::CountLeadingZeros(UsedSetsMask) - FirstSet;
146   Вызывает check(FirstSet + NumSets <= (uint32)DescriptorSetHandles.Num())
148   Вызывает VulkanRHI::vkCmdBindDescriptorSets(CmdBuffer, BindPoint, PipelineLayout, FirstSet, NumSets, &DescriptorSetHandles[FirstSet], (uint32)DynamicOffsets.Num(), DynamicOffsets.GetData())
```

<a id="sym-1599522"></a>

## FVulkanCommonPipelineDescriptorState::CreateDescriptorWriteInfos

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 156 · prototype

```
void FVulkanCommonPipelineDescriptorState::CreateDescriptorWriteInfos()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599487)

<a id="sym-1599523"></a>

## FVulkanPackedUniformBufferState::Init

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 192 · function

```
void FVulkanPackedUniformBufferState::Init(const FVulkanShaderHeader & CodeHeader)
```

Передаёт управление UniformBuffers.Init с аргументами CodeHeader, Mask. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает UniformBuffers.Init(CodeHeader, Mask)
```

<a id="sym-1599524"></a>

## FVulkanPackedUniformBufferState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 197 · function

```
void FVulkanPackedUniformBufferState::Reset()
```

Выполняет присваивание Dirty из Mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в Dirty значение Mask
```

<a id="sym-1599525"></a>

## FVulkanPackedUniformBufferState::SetParameter

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 202 · function

```
void FVulkanPackedUniformBufferState::SetParameter(uint32 ByteOffset,uint32 NumBytes,const void * NewValue)
```

Передаёт управление UniformBuffers.SetPackedGlobalParameter с аргументами ByteOffset, NumBytes, NewValue, Dirty. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает UniformBuffers.SetPackedGlobalParameter(ByteOffset, NumBytes, NewValue, Dirty)
```

<a id="sym-1599526"></a>

## FVulkanComputePipelineDescriptorState::FVulkanComputePipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 211 · prototype

```
FVulkanComputePipelineDescriptorState::FVulkanComputePipelineDescriptorState(FVulkanDevice & InDevice,FVulkanComputePipeline * InComputePipeline)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599486)

<a id="sym-1599527"></a>

## FVulkanComputePipelineDescriptorState::~FVulkanComputePipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 212 · function

```
FVulkanComputePipelineDescriptorState::~FVulkanComputePipelineDescriptorState()
```

Передаёт управление ComputePipeline->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает ComputePipeline->Release()
```

<a id="sym-1599528"></a>

## FVulkanComputePipelineDescriptorState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 217 · function

```
void FVulkanComputePipelineDescriptorState::Reset()
```

AST · строки 217–221

```
219 Вызывает FVulkanCommonPipelineDescriptorState::Reset()
220 Вызывает PackedUniformBufferState.Reset()
```

<a id="sym-1599529"></a>

## FVulkanComputePipelineDescriptorState::GetUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 223 · function

```
FVulkanPackedUniformBufferState & FVulkanComputePipelineDescriptorState::GetUniformBuffers(uint8 Stage)
```

Границы Ctags · строки 223–226

```
225 Возвращает PackedUniformBufferState
```

<a id="sym-1599530"></a>

## FVulkanComputePipelineDescriptorState::SetParameter

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 228 · function

```
void FVulkanComputePipelineDescriptorState::SetParameter(uint32 ByteOffset,uint32 NumBytes,const void * NewValue)
```

Передаёт управление PackedUniformBufferState.SetParameter с аргументами ByteOffset, NumBytes, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает PackedUniformBufferState.SetParameter(ByteOffset, NumBytes, NewValue)
```

<a id="sym-1599531"></a>

## FVulkanComputePipelineDescriptorState::UpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 233 · function

```
bool FVulkanComputePipelineDescriptorState::UpdateDescriptorSets(FVulkanCommandListContext & Context)
```

AST · строки 233–242

```
235 Вызывает check(!bUseBindless)
236 Если (GDynamicGlobalUBs->GetInt() > 0)
238   Возвращает InternalUpdateDescriptorSets<true>(Context)
241 Возвращает InternalUpdateDescriptorSets<false>(Context)
```

<a id="sym-1599532"></a>

## FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 244 · prototype

```
void FVulkanComputePipelineDescriptorState::UpdateBindlessDescriptors(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599491)

<a id="sym-1599533"></a>

## FVulkanComputePipelineDescriptorState::BindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 246 · function

```
void FVulkanComputePipelineDescriptorState::BindDescriptorSets(VkCommandBuffer CmdBuffer)
```

AST · строки 246–249

```
248 Вызывает Bind(CmdBuffer, ComputePipeline->GetLayout().GetPipelineLayout(), VK_PIPELINE_BIND_POINT_COMPUTE)
```

<a id="sym-1599534"></a>

## FVulkanComputePipelineDescriptorState::GetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 251 · prototype

```
TArray<uint32> FVulkanComputePipelineDescriptorState::GetExcludedResources(uint32 SetIndex) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599493)

<a id="sym-1599535"></a>

## FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 259 · prototype

```
bool FVulkanComputePipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599490)

<a id="sym-1599536"></a>

## FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 268 · prototype

```
FVulkanGraphicsPipelineDescriptorState::FVulkanGraphicsPipelineDescriptorState(FVulkanDevice & InDevice,FVulkanGraphicsPipelineState * InGfxPipeline)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599494)

<a id="sym-1599537"></a>

## FVulkanGraphicsPipelineDescriptorState::~FVulkanGraphicsPipelineDescriptorState

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 269 · function

```
FVulkanGraphicsPipelineDescriptorState::~FVulkanGraphicsPipelineDescriptorState()
```

Передаёт управление GfxPipeline->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает GfxPipeline->Release()
```

<a id="sym-1599538"></a>

## FVulkanGraphicsPipelineDescriptorState::GetUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 274 · function

```
FVulkanPackedUniformBufferState & FVulkanGraphicsPipelineDescriptorState::GetUniformBuffers(uint8 Stage)
```

Возвращает результат индексирования PackedUniformBufferStates значением Stage. Проверка допустимости индекса внутри оператора [] зависит от типа PackedUniformBufferStates.

Границы Ctags · строки 274–277

```
276 Возвращает PackedUniformBufferStates[Stage]
```

<a id="sym-1599539"></a>

## FVulkanGraphicsPipelineDescriptorState::SetParameter

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 279 · function

```
void FVulkanGraphicsPipelineDescriptorState::SetParameter(uint8 Stage,uint32 ByteOffset,uint32 NumBytes,const void * NewValue)
```

AST · строки 279–282

```
281 Вызывает PackedUniformBufferStates[Stage].SetParameter(ByteOffset, NumBytes, NewValue)
```

<a id="sym-1599540"></a>

## FVulkanGraphicsPipelineDescriptorState::UpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 284 · function

```
bool FVulkanGraphicsPipelineDescriptorState::UpdateDescriptorSets(FVulkanCommandListContext & Context)
```

AST · строки 284–297

```
286 Вызывает check(!bUseBindless)
288 Объявляет — const bool bUseDynamicGlobalUBs = (GDynamicGlobalUBs->GetInt() > 0);
289 Если (bUseDynamicGlobalUBs)
291   Возвращает InternalUpdateDescriptorSets<true>(Context)
293 Иначе
295   Возвращает InternalUpdateDescriptorSets<false>(Context)
```

<a id="sym-1599541"></a>

## FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 299 · prototype

```
void FVulkanGraphicsPipelineDescriptorState::UpdateBindlessDescriptors(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599497)

<a id="sym-1599542"></a>

## FVulkanGraphicsPipelineDescriptorState::BindDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 301 · function

```
void FVulkanGraphicsPipelineDescriptorState::BindDescriptorSets(VkCommandBuffer CmdBuffer)
```

AST · строки 301–304

```
303 Вызывает Bind(CmdBuffer, GfxPipeline->GetLayout().GetPipelineLayout(), VK_PIPELINE_BIND_POINT_GRAPHICS)
```

<a id="sym-1599543"></a>

## FVulkanGraphicsPipelineDescriptorState::Reset

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 306 · function

```
void FVulkanGraphicsPipelineDescriptorState::Reset()
```

AST · строки 306–315

```
308 Перебор — for (FVulkanPackedUniformBufferState& State : PackedUniformBufferStates)
310   Вызывает State.Reset()
313 Вызывает FVulkanCommonPipelineDescriptorState::Reset()
314 Записывает в bIsResourcesDirty значение true
```

<a id="sym-1599544"></a>

## FVulkanGraphicsPipelineDescriptorState::GetExcludedResources

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 317 · prototype

```
TArray<uint32> FVulkanGraphicsPipelineDescriptorState::GetExcludedResources(uint32 SetIndex) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599499)

<a id="sym-1599545"></a>

## FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 325 · prototype

```
bool FVulkanGraphicsPipelineDescriptorState::InternalUpdateDescriptorSets(FVulkanCommandListContext & Context)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599496)

<a id="sym-1599546"></a>

## SubmitPackedUniformBuffers

Source/Runtime/VulkanRHI/Private/VulkanPipelineState.h, строка 332 · function

```
bool SubmitPackedUniformBuffers(FVulkanDescriptorSetWriter & DescriptorWriteSet,const VulkanRHI::FVulkanAllocation & TempAllocation)
```

AST · строки 332–343

```
334 Объявляет — const int32 BindingIndex = 0;
335 Если (bIsDynamic)
337   Возвращает DescriptorWriteSet.WriteDynamicUniformBuffer(BindingIndex, TempAllocation.GetBufferHandle(), TempAllocation.HandleId, 0, TempAllocation.Size, TempAllocation.Offset)
339 Иначе
341   Возвращает DescriptorWriteSet.WriteUniformBuffer(BindingIndex, TempAllocation.GetBufferHandle(), TempAllocation.HandleId, TempAllocation.Offset, TempAllocation.Size)
```

<a id="sym-1599547"></a>

## FVulkanQueryPool::FVulkanQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 55 · function

```
FVulkanQueryPool::FVulkanQueryPool(FVulkanDevice & InDevice,uint32 InMaxQueries,EVulkanQueryPoolType InQueryType)
```

AST · строки 55–81

```
56 Инициализирует — : Device(InDevice) , QueryPool(VK_NULL_HANDLE) , MaxQueries(InMaxQueries) , QueryType(InQueryType)
61 Вызывает INC_DWORD_STAT(STAT_VulkanNumQueryPools)
62 Объявляет — VkQueryPoolCreateInfo PoolCreateInfo = { .sType = VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO, .pNext = nullptr, .flags = 0, .queryType = GetVkQueryType(InQueryType), .queryCount = MaxQueries, .pipelineStatistics = 0 };
72 Если (Device.GetOptionalExtensions().HasKHRMaintenance9)
74   Вызывает QueryRefs.AddDefaulted(MaxQueries / QueryStride)
75   Вызывает QueryResults.SetNumZeroed(MaxQueries / QueryStride)
76   Обновляет PoolCreateInfo.flags операцией |= с VK_QUERY_POOL_CREATE_RESET_BIT_KHR
77   Записывает в bIsDirty значение false
80 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateQueryPool(Device.GetHandle(), &PoolCreateInfo, VULKAN_CPU_ALLOCATOR, &QueryPool))
```

<a id="sym-1599548"></a>

## FVulkanQueryPool::~FVulkanQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 83 · function

```
FVulkanQueryPool::~FVulkanQueryPool()
```

AST · строки 83–88

```
85 Вызывает DEC_DWORD_STAT(STAT_VulkanNumQueryPools)
86 Вызывает VulkanRHI::vkDestroyQueryPool(Device.GetHandle(), QueryPool, VULKAN_CPU_ALLOCATOR)
87 Записывает в QueryPool значение VK_NULL_HANDLE
```

<a id="sym-1599549"></a>

## FVulkanQueryPool::ReserveQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 90 · function

```
void FVulkanQueryPool::ReserveQuery(FVulkanRenderQuery * Query)
```

AST · строки 90–98

```
92 Вызывает checkSlow(QueryType == Query->GetQueryPoolType())
93 Объявляет — const uint32 QuerySlot = CurrentQueryCount++;
94 Записывает в Query->IndexInPool значение QuerySlot * QueryStride
95 Записывает в QueryRefs[QuerySlot] значение Query
96 Записывает в QueryResults[QuerySlot] значение &Query->Result
97 Записывает в bIsDirty значение true
```

<a id="sym-1599550"></a>

## FVulkanQueryPool::ReserveQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 100 · function

```
uint32 FVulkanQueryPool::ReserveQuery(uint64 * ResultPtr)
```

AST · строки 100–109

```
102 Вызывает checkSlow(QueryType == EVulkanQueryPoolType::Timestamp)
103 Объявляет — const uint32 QuerySlot = CurrentQueryCount++;
104 Объявляет — const uint32 IndexInPool = QuerySlot * QueryStride;
105 Записывает в QueryRefs[QuerySlot] значение nullptr
106 Записывает в QueryResults[QuerySlot] значение ResultPtr
107 Записывает в bIsDirty значение true
108 Возвращает IndexInPool
```

<a id="sym-1599551"></a>

## FVulkanQueryPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 111 · function

```
void FVulkanQueryPool::Reset(FVulkanCommandBuffer * InCmdBuffer,uint32 InQueryStride)
```

AST · строки 111–133

```
113 Записывает в CurrentQueryCount значение 0
114 Записывает в QueryStride значение InQueryStride
115 Записывает в UnusedFrameCount значение 0
117 Вызывает QueryRefs.Empty(MaxQueries)
118 Вызывает QueryResults.Empty(MaxQueries)
119 Вызывает QueryRefs.AddDefaulted(MaxQueries / QueryStride)
120 Вызывает QueryResults.SetNumZeroed(MaxQueries / QueryStride)
122 Если (InCmdBuffer)
124   Вызывает VulkanRHI::vkCmdResetQueryPool(InCmdBuffer->GetHandle(), QueryPool, 0, MaxQueries)
126 Иначе
128   Вызывает checkf(Device.GetOptionalExtensions().HasEXTHostQueryReset, TEXT("VK_EXT_host_query_reset must be supported to reset queries without a command buffer."))
129   Вызывает VulkanRHI::vkResetQueryPoolEXT(Device.GetHandle(), QueryPool, 0, MaxQueries)
132 Записывает в bIsDirty значение false
```

<a id="sym-1599552"></a>

## FVulkanQueryPool::IsStale

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 135 · function

```
bool FVulkanQueryPool::IsStale() const
```

Результат определяет оператор >= для левого операнда UnusedFrameCount и правого операнда GQueryPoolDeletionDelay.

AST · строки 135–138

```
137 Возвращает UnusedFrameCount >= GQueryPoolDeletionDelay
```

<a id="sym-1599553"></a>

## FVulkanCommandListContext::BeginOcclusionQueryBatch

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 140 · function

```
void FVulkanCommandListContext::BeginOcclusionQueryBatch(uint32 NumQueriesInBatch,uint32 MultiViewCount)
```

AST · строки 140–151

```
142 Объявляет — const uint32 QueryStride = MultiViewCount == 0 ? 1 : MultiViewCount;
143 Объявляет — TArray<FVulkanQueryPool*>& OcclusionPoolArray = GetQueryPoolArray(EVulkanQueryPoolType::Occlusion);
144 Объявляет — FVulkanQueryPool* NewOcclusionQueryPool = Device.AcquireOcclusionQueryPool(NumQueriesInBatch * QueryStride);
145 Если (NewOcclusionQueryPool->IsDirty() || (NewOcclusionQueryPool->GetQueryStride() != QueryStride))
147   Объявляет — FVulkanCommandBuffer* CommandBuffer = Device.GetOptionalExtensions().HasEXTHostQueryReset ? nullptr : &GetCommandBuffer();
148   Вызывает NewOcclusionQueryPool->Reset(CommandBuffer, QueryStride)
150 Вызывает OcclusionPoolArray.Add(NewOcclusionQueryPool)
```

<a id="sym-1599554"></a>

## FVulkanDevice::AcquireOcclusionQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 153 · function

```
FVulkanQueryPool * FVulkanDevice::AcquireOcclusionQueryPool(uint32 NumQueries)
```

AST · строки 153–184

```
155 Объявляет — FScopeLock Lock(&QueryPoolLock);
158 Записывает в NumQueries значение FMath::Max(1u, AlignArbitrary(NumQueries, 256))
159 Записывает в OcclusionQueryPoolSize значение FMath::Max(OcclusionQueryPoolSize, NumQueries)
161 Объявляет — TArray<FVulkanQueryPool*>& FreeOcclusionPools = FreeQueryPools[(int32)EVulkanQueryPoolType::Occlusion];
164 Цикл — for (int32 Index = FreeOcclusionPools.Num() - 1; Index >= 0; --Index)
166   Объявляет — FVulkanQueryPool* Pool = FreeOcclusionPools[Index];
167   Вызывает checkSlow(Pool && (Pool->GetPoolType() == EVulkanQueryPoolType::Occlusion))
168   Если (Pool->GetMaxQueries() < OcclusionQueryPoolSize)
170     Операция — delete Pool
171     Вызывает FreeOcclusionPools.RemoveAtSwap(Index, EAllowShrinking::No)
175 Если (FreeOcclusionPools.Num())
177   Объявляет — FVulkanQueryPool* Pool = FreeOcclusionPools.Pop(EAllowShrinking::No);
178   Вызывает checkSlow(Pool && (Pool->GetPoolType() == EVulkanQueryPoolType::Occlusion))
179   Возвращает Pool
182 Объявляет — FVulkanQueryPool* Pool = new FVulkanQueryPool(*this, OcclusionQueryPoolSize, EVulkanQueryPoolType::Occlusion);
183 Возвращает Pool
```

<a id="sym-1599555"></a>

## FVulkanDevice::AcquireTimingQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 186 · function

```
FVulkanQueryPool * FVulkanDevice::AcquireTimingQueryPool()
```

AST · строки 186–198

```
188 Объявляет — FScopeLock Lock(&QueryPoolLock);
190 Объявляет — TArray<FVulkanQueryPool*>& FreeTimingPools = FreeQueryPools[(int32)EVulkanQueryPoolType::Timestamp];
191 Если (FreeTimingPools.Num())
193   Объявляет — FVulkanQueryPool* Pool = FreeTimingPools.Pop(EAllowShrinking::No);
194   Вызывает checkSlow(Pool && (Pool->GetPoolType() == EVulkanQueryPoolType::Timestamp))
195   Возвращает Pool
197 Возвращает new FVulkanQueryPool(*this, GTimingQueryPoolSize, EVulkanQueryPoolType::Timestamp)
```

<a id="sym-1599556"></a>

## FVulkanDevice::ReleaseQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 200 · function

```
void FVulkanDevice::ReleaseQueryPool(FVulkanQueryPool * Pool)
```

AST · строки 200–205

```
202 Объявляет — FScopeLock Lock(&QueryPoolLock);
203 Вызывает Pool->SetDirty()
204 Вызывает FreeQueryPools[(int32)Pool->GetPoolType()].Add(Pool)
```

<a id="sym-1599557"></a>

## FVulkanDevice::RemoveStaleQueryPools

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 207 · function

```
void FVulkanDevice::RemoveStaleQueryPools()
```

AST · строки 207–227

```
209 Объявляет — FScopeLock Lock(&QueryPoolLock);
210 Перебор — for (TArray<FVulkanQueryPool*>& PoolArray : FreeQueryPools)
212   Цикл — for (int32 Index = PoolArray.Num() - 1; Index >= 0; --Index)
214     Объявляет — FVulkanQueryPool* Pool = PoolArray[Index];
215     Вызывает checkSlow(Pool)
216     Если (Pool->IsStale())
218       Операция — delete Pool
219       Вызывает PoolArray.RemoveAtSwap(Index, EAllowShrinking::No)
221     Иначе
223       Вызывает Pool->IncrementUnusedFrameCount()
```

<a id="sym-1599558"></a>

## FVulkanRenderQuery::FVulkanRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 229 · function

```
FVulkanRenderQuery::FVulkanRenderQuery(ERenderQueryType InType)
```

AST · строки 229–233

```
230 Инициализирует — : QueryType(InType)
232 Вызывает INC_DWORD_STAT(STAT_VulkanNumQueries)
```

<a id="sym-1599559"></a>

## FVulkanRenderQuery::~FVulkanRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 235 · function

```
FVulkanRenderQuery::~FVulkanRenderQuery()
```

AST · строки 235–239

```
237 Вызывает check(!SyncPoint.IsValid() || SyncPoint->IsComplete())
238 Вызывает DEC_DWORD_STAT(STAT_VulkanNumQueries)
```

<a id="sym-1599560"></a>

## FVulkanDynamicRHI::RHICreateRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 241 · function

```
FRenderQueryRHIRef FVulkanDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 241–245

```
243 Вызывает ensureMsgf((QueryType == RQT_Occlusion) || (QueryType == RQT_AbsoluteTime), TEXT("Unknown QueryType %d"), QueryType)
244 Возвращает new FVulkanRenderQuery(QueryType)
```

<a id="sym-1599561"></a>

## FVulkanDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 247 · function

```
bool FVulkanDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * QueryRHI,uint64 & OutQueryResult,bool bWait,uint32 GPUIndex)
```

AST · строки 247–286

```
249 Объявляет — FVulkanRenderQuery* Query = ResourceCast(QueryRHI);
251 Если (!ensureMsgf(Query->SyncPoint, TEXT("Attempt to get result data for an FRHIRenderQuery that was never used in a command list.")))
253   Записывает в OutQueryResult значение 0
254   Возвращает false
257 Если (!Query->SyncPoint->IsComplete())
259   Если (bWait)
261     Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUQuery);
262     Вызывает ProcessInterruptQueueUntil(Query->SyncPoint)
264   Иначе
266     Возвращает false
270 Вызывает checkSlow(Query->SyncPoint->IsComplete())
272 Если (Query->QueryType == RQT_Occlusion)
274   Записывает в OutQueryResult значение Query->Result
275   Возвращает true
277 Иначе
277   Если (Query->QueryType == RQT_AbsoluteTime)
279     Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetDeviceProperties().limits;
280     Объявляет — const double TimingFrequency = (double)((uint64)((1000.0 * 1000.0 * 1000.0) / Limits.timestampPeriod));
281     Записывает в OutQueryResult значение (uint64)((double(Query->Result) / TimingFrequency) * 1000.0 * 1000.0)
282     Возвращает true
285 Возвращает false
```

<a id="sym-1599562"></a>

## FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 288 · function

```
void FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 288–315

```
290 Объявляет — const uint32 GPUIndex = 0;
292 Объявляет — FVulkanRenderQuery* Query = ResourceCast(RenderQuery);
293 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(Query->QueryType);
295 Если (QueryBatchData[GPUIndex])
298   Записывает в Query->SyncPoint значение static_cast<FVulkanSyncPoint*>(QueryBatchData[GPUIndex])
300 Иначе
304   Записывает в Query->SyncPoint значение FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("UnbatchedRenderQuerySyncPoint"))
306   Вызывает RHICmdList.EnqueueLambda([SyncPoint = Query->SyncPoint](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.AddPendingSyncPoint(SyncPoint); })
314 Вызывает FDynamicRHI::RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1599563"></a>

## FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon8193bc7d0102

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 307 · function

```
FVulkanDynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon8193bc7d0102(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [SyncPoint = Query->SyncPoint]
308 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
309 Вызывает Context.AddPendingSyncPoint(SyncPoint)
```

<a id="sym-1599564"></a>

## FVulkanDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 317 · function

```
void FVulkanDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 317–330

```
320 Объявляет — const uint32 GPUIndex = 0;
322 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
323 Вызывает checkf(QueryBatchData[GPUIndex] == nullptr, TEXT("A query batch for this type has already begun on this command list."))
325 Объявляет — FVulkanSyncPointRef SyncPoint = FVulkanSyncPoint::Create(EVulkanSyncPointType::GPUAndCPU, TEXT("BatchedRenderQuerySyncPoint"));
328 Записывает в QueryBatchData[GPUIndex] значение SyncPoint.GetReference()
329 Вызывает SyncPoint->AddRef()
```

<a id="sym-1599565"></a>

## FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 332 · function

```
void FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 332–350

```
334 Объявляет — const uint32 GPUIndex = 0;
336 Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
337 Вызывает checkf(QueryBatchData[GPUIndex], TEXT("A query batch for this type is not open on this command list."))
339 Объявляет — FVulkanSyncPointRef SyncPoint = static_cast<FVulkanSyncPoint*>(QueryBatchData[GPUIndex]);
342 Вызывает SyncPoint->Release()
343 Записывает в QueryBatchData[GPUIndex] значение nullptr
345 Вызывает RHICmdList.EnqueueLambda([SyncPoint = MoveTemp(SyncPoint)](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); Context.AddPendingSyncPoint(SyncPoint); })
```

<a id="sym-1599566"></a>

## FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon8193bc7d0202

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 346 · function

```
FVulkanDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon8193bc7d0202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 346–349

```
345 Захват лямбды — [SyncPoint = MoveTemp(SyncPoint)]
347 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
348 Вызывает Context.AddPendingSyncPoint(SyncPoint)
```

<a id="sym-1599567"></a>

## FVulkanCommandListContext::RHIBeginRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 352 · function

```
void FVulkanCommandListContext::RHIBeginRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 352–371

```
354 Объявляет — FVulkanRenderQuery* Query = ResourceCast(QueryRHI);
355 Если (Query->QueryType == RQT_Occlusion)
357   Объявляет — FVulkanQueryPool* CurrentOcclusionQueryPool = GetCurrentOcclusionQueryPool();
358   Вызывает CurrentOcclusionQueryPool->ReserveQuery(Query)
360   Объявляет — VkQueryControlFlags Flags = 0;
361   Если (GQueryUseControlPrecisionBit > 0)
363     Обновляет Flags операцией |= с VK_QUERY_CONTROL_PRECISE_BIT
365   Вызывает VulkanRHI::vkCmdBeginQuery(GetCommandBuffer().GetHandle(), CurrentOcclusionQueryPool->GetHandle(), Query->IndexInPool, Flags)
367 Иначе
367   Если (Query->QueryType == RQT_AbsoluteTime)
369     Вызывает ensureMsgf(0, TEXT("Timing queries should NOT call RHIBeginRenderQuery()!"))
```

<a id="sym-1599568"></a>

## FVulkanCommandListContext::RHIEndRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 373 · function

```
void FVulkanCommandListContext::RHIEndRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 373–390

```
375 Объявляет — FVulkanRenderQuery* Query = ResourceCast(QueryRHI);
376 Вызывает check(Query->SyncPoint.IsValid())
377 Если (Query->QueryType == RQT_Occlusion)
379   Объявляет — FVulkanQueryPool* CurrentPool = GetCurrentOcclusionQueryPool();
380   Вызывает VulkanRHI::vkCmdEndQuery(GetCommandBuffer().GetHandle(), CurrentPool->GetHandle(), Query->IndexInPool)
382 Иначе
382   Если (Query->QueryType == RQT_AbsoluteTime)
384     Объявляет — FVulkanQueryPool* CurrentPool = GetCurrentTimestampQueryPool();
385     Вызывает CurrentPool->ReserveQuery(Query)
387     Объявляет — const VkPipelineStageFlagBits QueryPipelineStage = GTimestampQueryStage ? VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT : VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT;
388     Вызывает VulkanRHI::vkCmdWriteTimestamp(GetCommandBuffer().GetHandle(), QueryPipelineStage, CurrentPool->GetHandle(), Query->IndexInPool)
```

<a id="sym-1599569"></a>

## FVulkanCommandListContext::GetCurrentOcclusionQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 392 · function

```
FVulkanQueryPool * FVulkanCommandListContext::GetCurrentOcclusionQueryPool()
```

AST · строки 392–397

```
394 Объявляет — TArray<FVulkanQueryPool*>& OcclusionPoolArray = GetQueryPoolArray(EVulkanQueryPoolType::Occlusion);
395 Вызывает checkSlow(OcclusionPoolArray.Num() && !OcclusionPoolArray.Last()->IsFull())
396 Возвращает OcclusionPoolArray.Last()
```

<a id="sym-1599570"></a>

## FVulkanContextCommon::GetCurrentTimestampQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.cpp, строка 399 · function

```
FVulkanQueryPool * FVulkanContextCommon::GetCurrentTimestampQueryPool(FVulkanPayload & Payload)
```

AST · строки 399–431

```
401 Объявляет — TArray<FVulkanQueryPool*>& TimestampPoolArray = Payload.QueryPools[(int32)EVulkanQueryPoolType::Timestamp];
402 Объявляет — uint32 DesiredQueryStride = 1u;
403 Если (Payload.CommandBuffers.Num() > 0 && Payload.CommandBuffers.Last()->IsInsideRenderPass())
405   Записывает в DesiredQueryStride значение Payload.CommandBuffers.Last()->CurrentMultiViewCount
406   Записывает в DesiredQueryStride значение DesiredQueryStride == 0 ? 1 : DesiredQueryStride
411 Если ((TimestampPoolArray.Num() == 0) || TimestampPoolArray.Last()->IsFull() || TimestampPoolArray.Last()->GetQueryStride() != DesiredQueryStride)
413   Объявляет — FVulkanQueryPool* NewPool = Device.AcquireTimingQueryPool();
414   Если (NewPool->IsDirty() || (NewPool->GetQueryStride() != DesiredQueryStride))
416     Объявляет — FVulkanCommandBuffer* CommandBuffer = nullptr;
417     Если (!Device.GetOptionalExtensions().HasEXTHostQueryReset)
419       Если (Payload.CommandBuffers.Num() == 0)
421         Вызывает PrepareNewCommandBuffer(Payload)
423       Записывает в CommandBuffer значение Payload.CommandBuffers.Last()
425     Вызывает NewPool->Reset(CommandBuffer, DesiredQueryStride)
428   Вызывает TimestampPoolArray.Add(NewPool)
430 Возвращает TimestampPoolArray.Last()
```

<a id="sym-1599571"></a>

## GetVkQueryType

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 32 · function

```
VkQueryType GetVkQueryType(EVulkanQueryPoolType Type)
```

AST · строки 32–46

```
34 Выбор ветви — switch (Type)
36   Ветка EVulkanQueryPoolType::Occlusion
36     Возвращает VK_QUERY_TYPE_OCCLUSION
37   Ветка EVulkanQueryPoolType::PipelineStats
37     Возвращает VK_QUERY_TYPE_PIPELINE_STATISTICS
38   Ветка EVulkanQueryPoolType::Timestamp
38     Возвращает VK_QUERY_TYPE_TIMESTAMP
39   Ветка EVulkanQueryPoolType::ASCompactedSize
39     Возвращает VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR
41   Ветка EVulkanQueryPoolType::Count
42   Ветка default
43     Вызывает checkNoEntry()
44     Возвращает VK_QUERY_TYPE_MAX_ENUM
```

<a id="sym-1599572"></a>

## FVulkanQueryPool::FVulkanQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 51 · prototype

```
FVulkanQueryPool::FVulkanQueryPool(FVulkanDevice & InDevice,uint32 InMaxQueries,EVulkanQueryPoolType InQueryType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599547)

<a id="sym-1599573"></a>

## FVulkanQueryPool::~FVulkanQueryPool

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 52 · prototype

```
FVulkanQueryPool::~FVulkanQueryPool()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599548)

<a id="sym-1599574"></a>

## FVulkanQueryPool::GetMaxQueries

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 54 · function

```
uint32 FVulkanQueryPool::GetMaxQueries() const
```

AST · строки 54–57

```
56 Возвращает MaxQueries
```

<a id="sym-1599575"></a>

## FVulkanQueryPool::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 59 · function

```
VkQueryPool FVulkanQueryPool::GetHandle() const
```

AST · строки 59–62

```
61 Возвращает QueryPool
```

<a id="sym-1599576"></a>

## FVulkanQueryPool::GetPoolType

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 64 · function

```
EVulkanQueryPoolType FVulkanQueryPool::GetPoolType() const
```

AST · строки 64–67

```
66 Возвращает QueryType
```

<a id="sym-1599577"></a>

## FVulkanQueryPool::GetDevice

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 69 · function

```
FVulkanDevice & FVulkanQueryPool::GetDevice()
```

Границы Ctags · строки 69–72

```
71 Возвращает Device
```

<a id="sym-1599578"></a>

## FVulkanQueryPool::GetQueryStride

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 74 · function

```
uint32 FVulkanQueryPool::GetQueryStride() const
```

AST · строки 74–77

```
76 Возвращает QueryStride
```

<a id="sym-1599579"></a>

## FVulkanQueryPool::IsFull

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 79 · function

```
bool FVulkanQueryPool::IsFull() const
```

AST · строки 79–82

```
81 Возвращает (CurrentQueryCount * QueryStride >= MaxQueries)
```

<a id="sym-1599580"></a>

## FVulkanQueryPool::ReserveQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 84 · prototype

```
void FVulkanQueryPool::ReserveQuery(FVulkanRenderQuery * Query)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599549)

<a id="sym-1599581"></a>

## FVulkanQueryPool::ReserveQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 85 · prototype

```
uint32 FVulkanQueryPool::ReserveQuery(uint64 * ResultPtr)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599550)

<a id="sym-1599582"></a>

## FVulkanQueryPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 87 · prototype

```
void FVulkanQueryPool::Reset(FVulkanCommandBuffer * InCmdBuffer,uint32 InQueryStride=1u)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599551)

<a id="sym-1599583"></a>

## FVulkanQueryPool::IsStale

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 88 · prototype

```
bool FVulkanQueryPool::IsStale() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599552)

<a id="sym-1599584"></a>

## FVulkanQueryPool::IncrementUnusedFrameCount

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 90 · function

```
void FVulkanQueryPool::IncrementUnusedFrameCount()
```

AST · строки 90–93

```
92 Операция — UnusedFrameCount++
```

<a id="sym-1599585"></a>

## FVulkanQueryPool::SetDirty

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 95 · function

```
void FVulkanQueryPool::SetDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в bIsDirty значение true
```

<a id="sym-1599586"></a>

## FVulkanQueryPool::IsDirty

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 100 · function

```
bool FVulkanQueryPool::IsDirty() const
```

AST · строки 100–103

```
102 Возвращает bIsDirty
```

<a id="sym-1599587"></a>

## FVulkanRenderQuery::FVulkanRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 127 · prototype

```
FVulkanRenderQuery::FVulkanRenderQuery(ERenderQueryType InType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599558)

<a id="sym-1599588"></a>

## FVulkanRenderQuery::~FVulkanRenderQuery

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 128 · prototype

```
FVulkanRenderQuery::~FVulkanRenderQuery()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599559)

<a id="sym-1599589"></a>

## FVulkanRenderQuery::GetQueryPoolType

Source/Runtime/VulkanRHI/Private/VulkanQuery.h, строка 130 · function

```
EVulkanQueryPoolType FVulkanRenderQuery::GetQueryPoolType()
```

AST · строки 130–141

```
132 Если (QueryType == RQT_Occlusion)
134   Возвращает EVulkanQueryPoolType::Occlusion
136 Иначе
138   Вызывает check(QueryType == RQT_AbsoluteTime)
139   Возвращает EVulkanQueryPoolType::Timestamp
```

<a id="sym-1599590"></a>

## FVulkanQueue::FVulkanQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 62 · function

```
FVulkanQueue::FVulkanQueue(FVulkanDevice & InDevice,uint32 InFamilyIndex,EVulkanQueueType InQueueType)
```

AST · строки 62–81

```
63 Инициализирует — : Queue(VK_NULL_HANDLE) , FamilyIndex(InFamilyIndex) , QueueIndex(0) , QueueType(InQueueType) , Device(InDevice) , bUseTimelineSemaphores(InDevice.GetOptionalExtensions().HasKHRTimelineSemaphore&& GAllowTimelineSemaphores)
70 Вызывает VulkanRHI::vkGetDeviceQueue(Device.GetHandle(), FamilyIndex, QueueIndex, &Queue)
72 Вызывает FillSupportedStageBits()
74 Если (bUseTimelineSemaphores)
77   Объявляет — const EVulkanSemaphoreFlags SemaphoreFlags = EVulkanSemaphoreFlags::Timeline | EVulkanSemaphoreFlags::ImmediateDeletion;
78   Записывает в TimelineSempahore значение new FVulkanSemaphore(InDevice, SemaphoreFlags, CompletedTimelineSemaphoreValue)
79   Вызывает TimelineSempahore->AddRef()
```

<a id="sym-1599591"></a>

## FVulkanQueue::~FVulkanQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 83 · function

```
FVulkanQueue::~FVulkanQueue()
```

AST · строки 83–98

```
85 Если (TimelineSempahore)
87   Вызывает TimelineSempahore->Release()
90 Перебор — for (TArray<FVulkanCommandBufferPool*>& CommandBufferPoolArray : CommandBufferPools)
92   Перебор — for (FVulkanCommandBufferPool* CommandBufferPool : CommandBufferPoolArray)
94     Операция — delete CommandBufferPool
96   Вызывает CommandBufferPoolArray.Reset()
```

<a id="sym-1599592"></a>

## FVulkanQueue::BindSparseResources

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 101 · function

```
void FVulkanQueue::BindSparseResources(FVulkanPayload & Payload)
```

AST · строки 101–169

```
103 Объявляет — TArray<TArray<VkSparseMemoryBind>, TInlineAllocator<1>> SparseMemoryBinds;
104 Объявляет — TArray<VkSparseBufferMemoryBindInfo, TInlineAllocator<1>> BufferMemoryBindInfo;
105 Объявляет — TArray<VkSparseImageOpaqueMemoryBindInfo, TInlineAllocator<1>> ImageMemoryBindInfo;
106 Перебор — for (const FVulkanCommitReservedResourceDesc& CommitDesc : Payload.ReservedResourcesToCommit)
108   Если (CommitDesc.Resource->GetType() == RRT_Buffer)
110     Объявляет — FVulkanBuffer* Buffer = ResourceCast(static_cast<FRHIBuffer*>(CommitDesc.Resource.GetReference()));
111     Объявляет — TArray<VkSparseMemoryBind> BufferSparseMemoryBinds = Buffer->CommitReservedResource(CommitDesc.CommitSizeInBytes);
112     Если (BufferSparseMemoryBinds.Num())
114       Объявляет — VkSparseBufferMemoryBindInfo BindInfo;
115       Записывает в BindInfo.buffer значение Buffer->GetHandle()
116       Записывает в BindInfo.bindCount значение BufferSparseMemoryBinds.Num()
117       Записывает в BindInfo.pBinds значение BufferSparseMemoryBinds.GetData()
118       Вызывает BufferMemoryBindInfo.Emplace(BindInfo)
120       Вызывает SparseMemoryBinds.Emplace(MoveTemp(BufferSparseMemoryBinds))
123   Иначе
123     Если (CommitDesc.Resource->GetType() == RRT_Texture)
125       Объявляет — FVulkanTexture* Texture = ResourceCast(static_cast<FRHITexture*>(CommitDesc.Resource.GetReference()));
126       Объявляет — TArray<VkSparseMemoryBind> ImageSparseMemoryBinds = Texture->CommitReservedResource(CommitDesc.CommitSizeInBytes);
127       Если (ImageSparseMemoryBinds.Num())
129         Объявляет — VkSparseImageOpaqueMemoryBindInfo BindInfo;
130         Записывает в BindInfo.image значение Texture->Image
131         Записывает в BindInfo.bindCount значение ImageSparseMemoryBinds.Num()
132         Записывает в BindInfo.pBinds значение ImageSparseMemoryBinds.GetData()
133         Вызывает ImageMemoryBindInfo.Emplace(BindInfo)
135         Вызывает SparseMemoryBinds.Emplace(MoveTemp(ImageSparseMemoryBinds))
138     Иначе
140       Вызывает checkNoEntry()
144 Если (SparseMemoryBinds.Num())
146   Объявляет — TArray<VkSemaphore> SemaphoreHandles;
147   Вызывает SemaphoreHandles.Reserve(Payload.WaitSemaphores.Num())
148   Перебор — for (FVulkanSemaphore* Semaphore : Payload.WaitSemaphores)
150     Вызывает SemaphoreHandles.Add(Semaphore->GetHandle())
152   Вызывает Payload.WaitSemaphores.Reset()
154   Объявляет — VkBindSparseInfo BindSparseInfo;
155   Вызывает ZeroVulkanStruct(BindSparseInfo, VK_STRUCTURE_TYPE_BIND_SPARSE_INFO)
156   Записывает в BindSparseInfo.waitSemaphoreCount значение SemaphoreHandles.Num()
157   Записывает в BindSparseInfo.pWaitSemaphores значение SemaphoreHandles.GetData()
158   Записывает в BindSparseInfo.bufferBindCount значение BufferMemoryBindInfo.Num()
159   Записывает в BindSparseInfo.pBufferBinds значение BufferMemoryBindInfo.GetData()
160   Записывает в BindSparseInfo.imageOpaqueBindCount значение ImageMemoryBindInfo.Num()
161   Записывает в BindSparseInfo.pImageOpaqueBinds значение ImageMemoryBindInfo.GetData()
162   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkQueueBindSparse(Queue, 1, &BindSparseInfo, VK_NULL_HANDLE))
164   Если (GWaitForIdleOnSubmit != 0)
166     Вызывает VERIFYVULKANRESULT(VulkanRHI::vkDeviceWaitIdle(Device.GetHandle()))
```

<a id="sym-1599593"></a>

## FVulkanQueue::SubmitQueuedPayloads

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 172 · function

```
int32 FVulkanQueue::SubmitQueuedPayloads(TMap<VkSemaphore,FBinarySemaphoreSignalInfo> & SignaledSemas)
```

AST · строки 172–247

```
174 Объявляет — auto CanBeProcessed = [&SignaledSemas, &Device=Device](FVulkanPayload* Payload) { const TArray<TRefCountPtr<FVulkanSemaphore>>& WaitSemas = Payload->WaitSemaphores; for (const TRefCountPtr<FVulkanSemaphore>& WaitSema : WaitSemas) { const VkSemaphore SemaphoreHandle = WaitSema->GetHandle(); if (!WaitSema->IsExternallySignaled() && !SignaledSemas.Contains(SemaphoreHandle)) { return false; } } // Find the maximum timeline value to wait on for each queue uint64 MaxTimelineWaitValue[(int32)EVulkanQueueType::Count] = {}; for (FVulkanSemaphore* WaitSema : WaitSemas) { if (!WaitSema->IsExternallySignaled()) { const VkSemaphore SemaphoreHandle = WaitSema->GetHandle(); FBinarySemaphoreSignalInfo& SignalInfo = SignaledSemas[SemaphoreHandle]; const int32 QueueTypeIndex = (int32)SignalInfo.QueueType; MaxTimelineWaitValue[QueueTypeIndex] = FMath::Max(MaxTimelineWaitValue[QueueTypeIndex], SignalInfo.TimelineValue); } } // Create the profiler events const uint64 SubmitTime = FPlatformTime::Cycles64(); for (int32 QueueTypeIndex = 0; QueueTypeIndex < (int32)EVulkanQueueType::Count; ++QueueTypeIndex) { if (MaxTimelineWaitValue[QueueTypeIndex] > 0) { FVulkanQueue* SignalQueue = Device.GetQueue((EVulkanQueueType)QueueTypeIndex); check(SignalQueue); Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FWaitFence>( SubmitTime, MaxTimelineWaitValue[QueueTypeIndex], SignalQueue->GetProfilerQueue()); } } // We can only remove them from the list if they are all present for (const TRefCountPtr<FVulkanSemaphore>& WaitSema : WaitSemas) { if (!WaitSema->IsExternallySignaled()) { const VkSemaphore SemaphoreHandle = WaitSema->GetHandle(); const int32 NumRemoved = SignaledSemas.Remove(SemaphoreHandle); checkSlow(NumRemoved > 0); } } return true; };
228 Объявляет — TArray<FVulkanPayload*> Payloads;
229 Цикл с условием — while (FVulkanPayload * Payload = PendingSubmission.Peek())
232   Если (!CanBeProcessed(Payload))
234     Выходит из ближайшего цикла или switch — break;
237   Вызывает Payloads.Add(Payload)
238   Вызывает PendingSubmission.Pop()
241 Если (Payloads.Num())
243   Вызывает SubmitPayloads(Payloads, SignaledSemas)
246 Возвращает Payloads.Num()
```

<a id="sym-1599594"></a>

## FVulkanQueue::SubmitQueuedPayloads::__anon87294c4c0102

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 175 · function

```
FVulkanQueue::SubmitQueuedPayloads::__anon87294c4c0102(FVulkanPayload* Payload)
```

Лямбда AST · строки 175–225

```
174 Захват лямбды — [&SignaledSemas, &Device=Device]
176 Объявляет — const TArray<TRefCountPtr<FVulkanSemaphore>>& WaitSemas = Payload->WaitSemaphores;
177 Перебор — for (const TRefCountPtr<FVulkanSemaphore>& WaitSema : WaitSemas)
179   Объявляет — const VkSemaphore SemaphoreHandle = WaitSema->GetHandle();
180   Если (!WaitSema->IsExternallySignaled() && !SignaledSemas.Contains(SemaphoreHandle))
182     Возвращает false
187 Объявляет — uint64 MaxTimelineWaitValue[(int32)EVulkanQueueType::Count] = {};
188 Перебор — for (FVulkanSemaphore* WaitSema : WaitSemas)
190   Если (!WaitSema->IsExternallySignaled())
192     Объявляет — const VkSemaphore SemaphoreHandle = WaitSema->GetHandle();
193     Объявляет — FBinarySemaphoreSignalInfo& SignalInfo = SignaledSemas[SemaphoreHandle];
195     Объявляет — const int32 QueueTypeIndex = (int32)SignalInfo.QueueType;
196     Записывает в MaxTimelineWaitValue[QueueTypeIndex] значение FMath::Max(MaxTimelineWaitValue[QueueTypeIndex], SignalInfo.TimelineValue)
201 Объявляет — const uint64 SubmitTime = FPlatformTime::Cycles64();
202 Цикл — for (int32 QueueTypeIndex = 0; QueueTypeIndex < (int32)EVulkanQueueType::Count; ++QueueTypeIndex)
204   Если (MaxTimelineWaitValue[QueueTypeIndex] > 0)
206     Объявляет — FVulkanQueue* SignalQueue = Device.GetQueue((EVulkanQueueType)QueueTypeIndex);
207     Вызывает check(SignalQueue)
208     Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FWaitFence>( SubmitTime, MaxTimelineWaitValue[QueueTypeIndex], SignalQueue->GetProfilerQueue())
214 Перебор — for (const TRefCountPtr<FVulkanSemaphore>& WaitSema : WaitSemas)
216   Если (!WaitSema->IsExternallySignaled())
218     Объявляет — const VkSemaphore SemaphoreHandle = WaitSema->GetHandle();
219     Объявляет — const int32 NumRemoved = SignaledSemas.Remove(SemaphoreHandle);
220     Вызывает checkSlow(NumRemoved > 0)
224 Возвращает true
```

<a id="sym-1599595"></a>

## FVulkanQueue::SubmitPayloads

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 249 · function

```
void FVulkanQueue::SubmitPayloads(TArrayView<FVulkanPayload * > Payloads,TMap<VkSemaphore,FBinarySemaphoreSignalInfo> & SignaledSemas)
```

AST · строки 249–482

```
251 Объявляет — TArray<VkSemaphore> SemaphoreStorage;
252 Объявляет — TArray<VkCommandBuffer> CommandBufferStorage;
253 Объявляет — TArray<VkSubmitInfo> SubmitInfos;
254 Объявляет — TArray<VkTimelineSemaphoreSubmitInfo> TimelineInfos;
255 Объявляет — TArray<uint64> TimelineValues;
258 Объявляет — const uint32 NumPayloads = Payloads.Num();
259 Объявляет — uint32 NumWaitSemaphores = 0;
260 Объявляет — uint32 NumSignalSemaphores = 0;
261 Объявляет — uint32 NumCommandBuffers = 0;
263 Перебор — for (FVulkanPayload* Payload : Payloads)
265   Обновляет NumWaitSemaphores операцией += с Payload->WaitSemaphores.Num()
266   Обновляет NumSignalSemaphores операцией += с Payload->SignalSemaphores.Num()
267   Обновляет NumCommandBuffers операцией += с Payload->CommandBuffers.Num()
270 Если (bUseTimelineSemaphores)
273   Обновляет NumSignalSemaphores операцией += с NumPayloads
275   Вызывает TimelineInfos.Reserve(NumPayloads)
276   Вызывает TimelineValues.Reserve(NumSignalSemaphores)
279 Вызывает SemaphoreStorage.Reserve(NumWaitSemaphores + NumSignalSemaphores)
280 Вызывает CommandBufferStorage.Reserve(NumCommandBuffers)
281 Вызывает SubmitInfos.Reserve(NumPayloads)
283 Если (Device.UseMinimalSubmits())
285   Цикл — for (int32 PayloadIndex = Payloads.Num()-1; PayloadIndex >= 1; PayloadIndex--)
287     Объявляет — FVulkanPayload* PreviousPayload = Payloads[PayloadIndex - 1];
288     Объявляет — FVulkanPayload* CurrentPayload = Payloads[PayloadIndex];
291     Если (CurrentPayload->WaitSemaphores.IsEmpty() && !CurrentPayload->PreExecuteCallback && PreviousPayload->SignalSemaphores.IsEmpty() && PreviousPayload->ReservedResourcesToCommit.IsEmpty() && !PreviousPayload->Timing.IsSet())
297       Объявляет — bool bMovableSyncs = true;
298       Перебор — for (FVulkanSyncPointRef& SyncPoint : PreviousPayload->SyncPoints)
300         Если (SyncPoint->GetType() != EVulkanSyncPointType::Context)
302           Записывает в bMovableSyncs значение false
303           Выходит из ближайшего цикла или switch — break;
307       Если (!bMovableSyncs)
309         Переходит к следующей итерации — continue;
312       Вызывает PreviousPayload->CommandBuffers.Append(MoveTemp(CurrentPayload->CommandBuffers))
317 Объявляет — const uint64 SubmitTime = FPlatformTime::Cycles64();
319 Перебор — for (FVulkanPayload* Payload : Payloads)
321   Вызывает Payload->PreExecute()
323   Объявляет — const bool bHasExternalGPUTime = Payload->ExternalGPUTime.IsSet();
324   Если (bHasExternalGPUTime)
326     Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameTime>(*Payload->ExternalGPUTime)
329   Если (Payload->EndFrameEvent.IsSet())
331     Записывает в Payload->EndFrameEvent->CPUTimestamp значение SubmitTime
332     Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*Payload->EndFrameEvent)
335   Если (Payload->Timing.IsSet())
337     Если (FVulkanTiming* LocalTiming = *Payload->Timing)
339       Вызывает SCOPED_NAMED_EVENT(CalibrateClocks, FColor::Red)
340       Вызывает Device.GetCalibrationTimestamp(*LocalTiming)
345   Если (!Payload->WaitSemaphores.Num() && !Payload->CommandBuffers.Num() && !Payload->SignalSemaphores.Num() && !Payload->ReservedResourcesToCommit.Num())
348     Записывает в Payload->TimelineSemaphoreValue значение NextTimelineSemaphoreValue - 1
349     Переходит к следующей итерации — continue;
353   Если (Payload->ReservedResourcesToCommit.Num())
355     Если (SubmitInfos.Num() > 0)
357       Вызывает Submit(SubmitInfos, nullptr)
358       Вызывает SubmitInfos.Reset()
361     Вызывает BindSparseResources(*Payload)
364   Объявляет — VkSubmitInfo& SubmitInfo = SubmitInfos.AddZeroed_GetRef();
365   Записывает в SubmitInfo.sType значение VK_STRUCTURE_TYPE_SUBMIT_INFO
367   Объявляет — VkTimelineSemaphoreSubmitInfo* TimelineInfo = nullptr;
368   Если (bUseTimelineSemaphores)
370     Записывает в TimelineInfo значение &TimelineInfos.AddZeroed_GetRef()
371     Записывает в TimelineInfo->sType значение VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO_KHR
372     Записывает в SubmitInfo.pNext значение TimelineInfo
376   Если (Payload->WaitSemaphores.Num())
378     Объявляет — const int32 FirstSempahoreIndex = SemaphoreStorage.Num();
379     Перебор — for (FVulkanSemaphore* Semaphore : Payload->WaitSemaphores)
381       Вызывает SemaphoreStorage.Add(Semaphore->GetHandle())
383     Записывает в SubmitInfo.waitSemaphoreCount значение Payload->WaitSemaphores.Num()
384     Записывает в SubmitInfo.pWaitSemaphores значение &SemaphoreStorage[FirstSempahoreIndex]
385     Записывает в SubmitInfo.pWaitDstStageMask значение Payload->WaitFlags.GetData()
389   Если (Payload->CommandBuffers.Num())
391     Объявляет — const int32 FirstIndex = CommandBufferStorage.Num();
392     Перебор — for (FVulkanCommandBuffer* CommandBuffer : Payload->CommandBuffers)
394       Вызывает CommandBufferStorage.Add(CommandBuffer->GetHandle())
396       Вызывает CommandBuffer->FlushProfilerEvents(Payload->EventStream, SubmitTime)
397       Перебор — for (FVulkanCommandBuffer* SecondaryCommandBuffer : CommandBuffer->ExecutedSecondaryCommandBuffers)
399         Вызывает SecondaryCommandBuffer->FlushProfilerEvents(Payload->EventStream, SubmitTime)
402       Вызывает CommandBuffer->SetSubmitted()
404     Записывает в SubmitInfo.commandBufferCount значение Payload->CommandBuffers.Num()
405     Записывает в SubmitInfo.pCommandBuffers значение &CommandBufferStorage[FirstIndex]
409   Если (Payload->SignalSemaphores.Num())
411     Объявляет — const int32 FirstSempahoreIndex = SemaphoreStorage.Num();
412     Перебор — for (FVulkanSemaphore* Semaphore : Payload->SignalSemaphores)
414       Вызывает SemaphoreStorage.Add(Semaphore->GetHandle())
417       Если (!Semaphore->IsExternallyWaited())
419         Вызывает SignaledSemas.Add(Semaphore->GetHandle(), { NextTimelineSemaphoreValue, QueueType })
422     Записывает в SubmitInfo.signalSemaphoreCount значение Payload->SignalSemaphores.Num()
423     Записывает в SubmitInfo.pSignalSemaphores значение &SemaphoreStorage[FirstSempahoreIndex]
426   Вызывает Payload->EventStream.Emplace<UE::RHI::GPUProfiler::FEvent::FSignalFence>( SubmitTime, NextTimelineSemaphoreValue )
430   Если (bUseTimelineSemaphores)
432     Вызывает SemaphoreStorage.Add(TimelineSempahore->GetHandle())
433     Если (SubmitInfo.pSignalSemaphores)
435       Вызывает checkSlow(SubmitInfo.signalSemaphoreCount > 0)
436       Операция — ++SubmitInfo.signalSemaphoreCount
438     Иначе
440       Записывает в SubmitInfo.pSignalSemaphores значение &SemaphoreStorage[SemaphoreStorage.Num()-1]
441       Записывает в SubmitInfo.signalSemaphoreCount значение 1
444     Объявляет — const int32 FirstValueIndex = TimelineValues.Num();
445     Записывает в TimelineInfo->signalSemaphoreValueCount значение SubmitInfo.signalSemaphoreCount
446     Вызывает TimelineValues.AddZeroed(SubmitInfo.signalSemaphoreCount)
447     Записывает в TimelineInfo->pSignalSemaphoreValues значение (uint64_t*)&TimelineValues[FirstValueIndex]
449     Записывает в Payload->TimelineSemaphoreValue значение NextTimelineSemaphoreValue
450     Записывает в TimelineValues.Last() значение NextTimelineSemaphoreValue
452   Иначе
457     Записывает в Payload->TimelineSemaphoreValue значение NextTimelineSemaphoreValue
458     Записывает в Payload->Fence значение Device.GetFenceManager().AllocateFence()
459     Вызывает Submit(SubmitInfos, Payload->Fence)
460     Вызывает SubmitInfos.Reset()
463   Операция — NextTimelineSemaphoreValue++
466 Если (bUseTimelineSemaphores && SubmitInfos.Num())
468   Вызывает Submit(SubmitInfos, nullptr)
472 Перебор — for (FVulkanPayload* Payload : Payloads)
474   Перебор — for (FGraphEventRef& SubmissionEvent : Payload->SubmissionEvents)
476     Вызывает SubmissionEvent->DispatchSubsequents()
478   Вызывает Payload->SubmissionEvents.Reset()
480   Вызывает PendingInterrupt.Enqueue(Payload)
```

<a id="sym-1599596"></a>

## FVulkanQueue::Submit

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 485 · function

```
void FVulkanQueue::Submit(TArrayView<VkSubmitInfo> InSubmitInfos,FVulkanFence * Fence)
```

AST · строки 485–504

```
487 Вызывает SCOPE_CYCLE_COUNTER(STAT_VulkanQueueSubmit)
488 Вызывает SCOPED_NAMED_EVENT(VulkanQueueSubmit, FColor::Purple)
490 Объявляет — const VkFence FenceHandle = Fence ? Fence->GetHandle() : VK_NULL_HANDLE;
491 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkQueueSubmit(Queue, InSubmitInfos.Num(), InSubmitInfos.GetData(), FenceHandle))
493 Если (GWaitForIdleOnSubmit != 0)
495   Вызывает VERIFYVULKANRESULT(VulkanRHI::vkDeviceWaitIdle(Device.GetHandle()))
497   Если (Fence)
499     Объявляет — const bool bSuccess = Device.GetFenceManager().WaitForFence(Fence, 500ULL * 1000 * 1000);
500     Вызывает ensure(bSuccess)
501     Вызывает ensure(Device.GetFenceManager().IsFenceSignaled(Fence))
```

<a id="sym-1599597"></a>

## FVulkanQueue::ProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 506 · function

```
int32 FVulkanQueue::ProcessInterruptQueue(uint64 Timeout)
```

AST · строки 506–565

```
508 Вызывает SCOPED_NAMED_EVENT_TEXT("ProcessInterruptQueue", FColor::Orange)
510 Если (bUseTimelineSemaphores)
512   Вызывает checkSlow(TimelineSempahore)
513   Вызывает TimelineSempahore->GetTimelineSemaphoreValue(CompletedTimelineSemaphoreValue)
516 Объявляет — int32 NumPayloads = 0;
517 Объявляет — bool bSuccess;
518 Тело цикла — do
520   Записывает в bSuccess значение false
521   Если (FVulkanPayload* Payload = PendingInterrupt.Peek())
523     Если (Payload->TimelineSemaphoreValue <= CompletedTimelineSemaphoreValue)
525       Записывает в bSuccess значение true
527     Иначе
527       Если (bUseTimelineSemaphores)
529         Вызывает checkSlow(Payload->TimelineSemaphoreValue > 0)
530         Если (Timeout > 0)
532           Записывает в bSuccess значение TimelineSempahore->WaitForTimelineSemaphoreValue(Payload->TimelineSemaphoreValue, Timeout)
533           Вызывает TimelineSempahore->GetTimelineSemaphoreValue(CompletedTimelineSemaphoreValue)
536       Иначе
538         Вызывает checkSlow(Payload->Fence)
539         Записывает в bSuccess значение (Timeout == 0) ? Device.GetFenceManager().IsFenceSignaled(Payload->Fence) : Device.GetFenceManager().WaitForFence(Payload->Fence, Timeout)
543         Если (bSuccess)
545           Вызывает checkSlow(Payload->TimelineSemaphoreValue > 0)
546           Вызывает check(CompletedTimelineSemaphoreValue < Payload->TimelineSemaphoreValue)
547           Записывает в CompletedTimelineSemaphoreValue значение Payload->TimelineSemaphoreValue
551     Если (bSuccess)
553       Операция — ++NumPayloads
556       Вызывает FVulkanDynamicRHI::Get().CompletePayload(Payload)
558       Вызывает PendingInterrupt.Pop()
559       Операция — delete Payload
518 Условие продолжения — (bSuccess)
564 Возвращает NumPayloads
```

<a id="sym-1599598"></a>

## FVulkanQueue::FillSupportedStageBits

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 567 · function

```
void FVulkanQueue::FillSupportedStageBits()
```

AST · строки 567–665

```
569 Вызывает check((int32)FamilyIndex < Device.GetQueueFamilyProps().Num())
571 Объявляет — const VkQueueFamilyProperties& QueueProps = Device.GetQueueFamilyProps()[FamilyIndex];
573 Записывает в SupportedStages значение VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT | VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT | VK_PIPELINE_STAGE_HOST_BIT | VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
579 Записывает в SupportedAccess значение VK_ACCESS_HOST_READ_BIT | VK_ACCESS_HOST_WRITE_BIT | VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT
585 Если (VKHasAnyFlags(QueueProps.queueFlags, VK_QUEUE_GRAPHICS_BIT))
587   Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT | VK_PIPELINE_STAGE_VERTEX_INPUT_BIT | VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT | VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT | VK_PIPELINE_STAGE_TRANSFER_BIT | VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT
598   Обновляет SupportedAccess операцией |= с VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT | VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT | VK_ACCESS_INDEX_READ_BIT | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
613   Если (Device.GetPhysicalDeviceFeatures().Core_1_0.geometryShader)
615     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT
617   Если (Device.GetOptionalExtensions().HasKHRFragmentShadingRate)
619     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
620     Обновляет SupportedAccess операцией |= с VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
622   Если (Device.GetOptionalExtensions().HasEXTFragmentDensityMap)
624     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_FRAGMENT_DENSITY_PROCESS_BIT_EXT
625     Обновляет SupportedAccess операцией |= с VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT
627   Если (Device.GetOptionalExtensions().HasEXTMeshShader)
629     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_TASK_SHADER_BIT_EXT | VK_PIPELINE_STAGE_MESH_SHADER_BIT_EXT
633 Если (VKHasAnyFlags(QueueProps.queueFlags, VK_QUEUE_COMPUTE_BIT))
635   Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT | VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT | VK_PIPELINE_STAGE_TRANSFER_BIT
640   Обновляет SupportedAccess операцией |= с VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT | VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT
648   Если (Device.GetOptionalExtensions().HasAccelerationStructure)
650     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR
651     Обновляет SupportedAccess операцией |= с VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR | VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR
654   Если (Device.GetOptionalExtensions().HasRayTracingPipeline)
656     Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR
660 Если (VKHasAnyFlags(QueueProps.queueFlags, VK_QUEUE_TRANSFER_BIT))
662   Обновляет SupportedStages операцией |= с VK_PIPELINE_STAGE_TRANSFER_BIT
663   Обновляет SupportedAccess операцией |= с VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT
```

<a id="sym-1599599"></a>

## FVulkanQueue::GetProfilerQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 667 · function

```
UE::RHI::GPUProfiler::FQueue FVulkanQueue::GetProfilerQueue() const
```

AST · строки 667–682

```
669 Объявляет — UE::RHI::GPUProfiler::FQueue ProfilerQueue;
670 Записывает в ProfilerQueue.GPU значение 0
671 Записывает в ProfilerQueue.Index значение 0
673 Выбор ветви — switch (QueueType)
675   Ветка default
675     Вызывает checkNoEntry()
675     Операция — [[fallthrough]];
676   Ветка EVulkanQueueType::Graphics
676     Записывает в ProfilerQueue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Graphics
676     Выходит из ближайшего цикла или switch — break;
677   Ветка EVulkanQueueType::AsyncCompute
677     Записывает в ProfilerQueue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Compute
677     Выходит из ближайшего цикла или switch — break;
678   Ветка EVulkanQueueType::Transfer
678     Записывает в ProfilerQueue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Copy
678     Выходит из ближайшего цикла или switch — break;
681 Возвращает ProfilerQueue
```

<a id="sym-1599600"></a>

## FVulkanQueue::AcquireCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 684 · function

```
FVulkanCommandBufferPool * FVulkanQueue::AcquireCommandBufferPool(EVulkanCommandBufferType CommandBufferType)
```

AST · строки 684–693

```
686 Объявляет — FScopeLock Lock(&CommandBufferPoolCS);
687 Объявляет — TArray<FVulkanCommandBufferPool*>& CommandBufferPoolArray = CommandBufferPools[(int32)CommandBufferType];
688 Если (CommandBufferPoolArray.Num())
690   Возвращает CommandBufferPoolArray.Pop(EAllowShrinking::No)
692 Возвращает new FVulkanCommandBufferPool(Device, *this, CommandBufferType)
```

<a id="sym-1599601"></a>

## FVulkanQueue::ReleaseCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 695 · function

```
void FVulkanQueue::ReleaseCommandBufferPool(FVulkanCommandBufferPool * CommandBufferPool)
```

AST · строки 695–701

```
697 Объявляет — FScopeLock Lock(&CommandBufferPoolCS);
698 Вызывает check(&CommandBufferPool->GetQueue() == this)
699 Объявляет — TArray<FVulkanCommandBufferPool*>& CommandBufferPoolArray = CommandBufferPools[(int32)CommandBufferPool->GetCommandBufferType()];
700 Вызывает CommandBufferPoolArray.Add(CommandBufferPool)
```

<a id="sym-1599602"></a>

## FVulkanQueue::InitDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 703 · function

```
void FVulkanQueue::InitDiagnosticBuffer()
```

AST · строки 703–710

```
705 Вызывает check(!DiagnosticBuffer.IsValid())
706 Если (GVulkanDiagnosticBuffer != 0)
708   Записывает в DiagnosticBuffer значение MakeUnique<FVulkanDiagnosticBuffer>(Device, *this)
```

<a id="sym-1599603"></a>

## FVulkanDiagnosticBuffer::FVulkanDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 712 · function

```
FVulkanDiagnosticBuffer::FVulkanDiagnosticBuffer(FVulkanDevice & InDevice,FVulkanQueue & InQueue)
```

AST · строки 712–740

```
713 Инициализирует — : Device(InDevice) , Queue(InQueue)
716 Объявляет — VkBufferCreateInfo CreateInfo;
717 Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO)
718 Записывает в CreateInfo.size значение SizeInBytes
719 Записывает в CreateInfo.usage значение VK_BUFFER_USAGE_TRANSFER_DST_BIT
720 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkCreateBuffer(Device.GetHandle(), &CreateInfo, VULKAN_CPU_ALLOCATOR, &Buffer))
722 Объявляет — const VulkanRHI::EVulkanAllocationFlags MemoryFlags = VulkanRHI::EVulkanAllocationFlags::Dedicated | VulkanRHI::EVulkanAllocationFlags::AutoBind | VulkanRHI::EVulkanAllocationFlags::HostVisible | VulkanRHI::EVulkanAllocationFlags::HostCached;
727 Вызывает Device.GetMemoryManager().AllocateBufferMemory(Allocation, Buffer, MemoryFlags, TEXT("DiagnosticBuffer"))
729 Записывает в Data значение (FQueue*)Allocation.GetMappedPointer(&InDevice)
730 Вызывает check(Data)
731 Вызывает FMemory::Memzero(Data, SizeInBytes)
733 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
734   Если (Device.GetOptionalExtensions().HasNVDiagnosticCheckpoints && UE::RHI::UseGPUCrashBreadcrumbs())
737     Вызывает ExtendedBreadcrumbAllocators.SetNumZeroed(CVarVulkanExtendedLifetimeFrames->GetInt())
```

<a id="sym-1599604"></a>

## FVulkanDiagnosticBuffer::~FVulkanDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 742 · function

```
FVulkanDiagnosticBuffer::~FVulkanDiagnosticBuffer()
```

AST · строки 742–754

```
744 Если (Buffer != VK_NULL_HANDLE)
746   Вызывает VulkanRHI::vkDestroyBuffer(Device.GetHandle(), Buffer, VULKAN_CPU_ALLOCATOR)
747   Записывает в Buffer значение VK_NULL_HANDLE
750 Если (Allocation.IsValid())
752   Вызывает Device.GetMemoryManager().FreeVulkanAllocation(Allocation, VulkanRHI::EVulkanFreeFlag_DontDefer)
```

<a id="sym-1599605"></a>

## ManuallyWriteMarker

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 757 · function

```
void ManuallyWriteMarker(const VkCommandBuffer CommandBufferHandle,const VkBuffer BufferHandle,const uint64 WriteOffset,const uint32 BreadcrumbID)
```

AST · строки 757–772

```
761 Объявляет — const bool bUsePreciseBarriers = (GVulkanDiagnosticBuffer > 1);
762 Объявляет — const VkPipelineStageFlags DestStage = bUsePreciseBarriers ? VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT : VK_PIPELINE_STAGE_TRANSFER_BIT;
763 Вызывает VulkanDynamicAPI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, DestStage, 0, 0, nullptr, 0, nullptr, 0, nullptr)
765 Вызывает VulkanDynamicAPI::vkCmdFillBuffer(CommandBufferHandle, BufferHandle, WriteOffset, sizeof(BreadcrumbID), BreadcrumbID)
767 Если (bUsePreciseBarriers)
769   Вызывает VulkanDynamicAPI::vkCmdPipelineBarrier(CommandBufferHandle, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, DestStage, 0, 0, nullptr, 0, nullptr, 0, nullptr)
```

<a id="sym-1599606"></a>

## FVulkanDiagnosticBuffer::WriteMarkerIn

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 774 · function

```
void FVulkanDiagnosticBuffer::WriteMarkerIn(FVulkanCommandBuffer & CommandBuffer,FRHIBreadcrumbNode * Breadcrumb) const
```

AST · строки 774–803

```
776 Объявляет — const VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
777 Объявляет — const uint64 WriteOffset = offsetof(FQueue, MarkerIn);
779 Если (!Breadcrumb)
781   Записывает в Breadcrumb значение FRHIBreadcrumbNode::Sentinel
784 Если (Device.GetOptionalExtensions().HasAMDBufferMarker)
786   Вызывает VulkanDynamicAPI::vkCmdWriteBufferMarkerAMD(CommandBufferHandle, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, Buffer, WriteOffset, Breadcrumb->ID)
788 Иначе
791   Если (CommandBuffer.IsOutsideRenderPass())
793     Вызывает ManuallyWriteMarker(CommandBufferHandle, Buffer, WriteOffset, Breadcrumb->ID)
797 Ветка препроцессора — #if NV_AFTERMATH
798   Если (Device.GetOptionalExtensions().HasNVDiagnosticCheckpoints)
800     Вызывает VulkanDynamicAPI::vkCmdSetCheckpointNV(CommandBufferHandle, Breadcrumb)
```

<a id="sym-1599607"></a>

## FVulkanDiagnosticBuffer::WriteMarkerOut

Source/Runtime/VulkanRHI/Private/VulkanQueue.cpp, строка 805 · function

```
void FVulkanDiagnosticBuffer::WriteMarkerOut(FVulkanCommandBuffer & CommandBuffer,FRHIBreadcrumbNode * Breadcrumb) const
```

AST · строки 805–834

```
807 Объявляет — const VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
808 Объявляет — const uint64 WriteOffset = offsetof(FQueue, MarkerOut);
810 Если (!Breadcrumb)
812   Записывает в Breadcrumb значение FRHIBreadcrumbNode::Sentinel
815 Если (Device.GetOptionalExtensions().HasAMDBufferMarker)
817   Вызывает VulkanDynamicAPI::vkCmdWriteBufferMarkerAMD(CommandBufferHandle, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, Buffer, WriteOffset, Breadcrumb->ID)
819 Иначе
822   Если (CommandBuffer.IsOutsideRenderPass())
824     Вызывает ManuallyWriteMarker(CommandBufferHandle, Buffer, WriteOffset, Breadcrumb->ID)
828 Ветка препроцессора — #if NV_AFTERMATH
829   Если (Device.GetOptionalExtensions().HasNVDiagnosticCheckpoints)
831     Вызывает VulkanDynamicAPI::vkCmdSetCheckpointNV(CommandBufferHandle, Breadcrumb->GetParent())
```

<a id="sym-1599608"></a>

## GetVulkanQueueTypeName

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 35 · function

```
const TCHAR * GetVulkanQueueTypeName(EVulkanQueueType QueueType)
```

AST · строки 35–44

```
37 Выбор ветви — switch (QueueType)
39   Ветка default
39     Вызывает checkNoEntry()
40   Ветка EVulkanQueueType::Graphics
40     Возвращает TEXT("Graphics")
41   Ветка EVulkanQueueType::AsyncCompute
41     Возвращает TEXT("AsyncCompute")
42   Ветка EVulkanQueueType::Transfer
42     Возвращает TEXT("Transfer")
```

<a id="sym-1599609"></a>

## FVulkanQueue::FVulkanQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 55 · prototype

```
FVulkanQueue::FVulkanQueue(FVulkanDevice & InDevice,uint32 InFamilyIndex,EVulkanQueueType InQueueType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599590)

<a id="sym-1599610"></a>

## FVulkanQueue::~FVulkanQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 56 · prototype

```
FVulkanQueue::~FVulkanQueue()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599591)

<a id="sym-1599611"></a>

## FVulkanQueue::GetQueueType

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 58 · function

```
EVulkanQueueType FVulkanQueue::GetQueueType() const
```

AST · строки 58–61

```
60 Возвращает QueueType
```

<a id="sym-1599612"></a>

## FVulkanQueue::GetFamilyIndex

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 63 · function

```
uint32 FVulkanQueue::GetFamilyIndex() const
```

AST · строки 63–66

```
65 Возвращает FamilyIndex
```

<a id="sym-1599613"></a>

## FVulkanQueue::GetQueueIndex

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 68 · function

```
uint32 FVulkanQueue::GetQueueIndex() const
```

AST · строки 68–71

```
70 Возвращает QueueIndex
```

<a id="sym-1599614"></a>

## FVulkanQueue::GetHandle

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 73 · function

```
VkQueue FVulkanQueue::GetHandle() const
```

AST · строки 73–76

```
75 Возвращает Queue
```

<a id="sym-1599615"></a>

## FVulkanQueue::AcquireCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 78 · prototype

```
FVulkanCommandBufferPool * FVulkanQueue::AcquireCommandBufferPool(EVulkanCommandBufferType CommandBufferType)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599600)

<a id="sym-1599616"></a>

## FVulkanQueue::ReleaseCommandBufferPool

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 79 · prototype

```
void FVulkanQueue::ReleaseCommandBufferPool(FVulkanCommandBufferPool * CommandBufferPool)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599601)

<a id="sym-1599617"></a>

## FVulkanQueue::GetSupportedStageBits

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 81 · function

```
VkPipelineStageFlags FVulkanQueue::GetSupportedStageBits() const
```

AST · строки 81–84

```
83 Возвращает SupportedStages
```

<a id="sym-1599618"></a>

## FVulkanQueue::GetSupportedAccessFlags

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 86 · function

```
VkAccessFlags FVulkanQueue::GetSupportedAccessFlags() const
```

AST · строки 86–89

```
88 Возвращает SupportedAccess
```

<a id="sym-1599619"></a>

## FVulkanQueue::GetTimelineSemaphore

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 91 · function

```
const FVulkanSemaphore * FVulkanQueue::GetTimelineSemaphore() const
```

AST · строки 91–94

```
93 Возвращает TimelineSempahore
```

<a id="sym-1599620"></a>

## FVulkanQueue::GetLastSubmittedTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 96 · function

```
uint64 FVulkanQueue::GetLastSubmittedTimelineSemaphoreValue() const
```

AST · строки 96–99

```
98 Возвращает NextTimelineSemaphoreValue - 1
```

<a id="sym-1599621"></a>

## FVulkanQueue::GetCompletedTimelineSemaphoreValue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 101 · function

```
uint64 FVulkanQueue::GetCompletedTimelineSemaphoreValue() const
```

AST · строки 101–104

```
103 Возвращает CompletedTimelineSemaphoreValue
```

<a id="sym-1599622"></a>

## FVulkanQueue::SubmitQueuedPayloads

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 106 · prototype

```
int32 FVulkanQueue::SubmitQueuedPayloads(TMap<VkSemaphore,FBinarySemaphoreSignalInfo> & SignaledSemas)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599593)

<a id="sym-1599623"></a>

## FVulkanQueue::ProcessInterruptQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 107 · prototype

```
int32 FVulkanQueue::ProcessInterruptQueue(uint64 Timeout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599597)

<a id="sym-1599624"></a>

## FVulkanQueue::GetProfilerQueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 109 · prototype

```
UE::RHI::GPUProfiler::FQueue FVulkanQueue::GetProfilerQueue() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599599)

<a id="sym-1599625"></a>

## FVulkanQueue::InitDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 111 · prototype

```
void FVulkanQueue::InitDiagnosticBuffer()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599602)

<a id="sym-1599626"></a>

## FVulkanQueue::GetDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 112 · function

```
class:FVulkanDiagnosticBuffer * FVulkanQueue::GetDiagnosticBuffer()
```

Возвращает результат DiagnosticBuffer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает DiagnosticBuffer.Get()
```

<a id="sym-1599627"></a>

## FVulkanQueue::SubmitPayloads

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 118 · prototype

```
void FVulkanQueue::SubmitPayloads(TArrayView<FVulkanPayload * > Payloads,TMap<VkSemaphore,FBinarySemaphoreSignalInfo> & InOutSignaledSemas)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599595)

<a id="sym-1599628"></a>

## FVulkanQueue::Submit

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 119 · prototype

```
void FVulkanQueue::Submit(TArrayView<VkSubmitInfo> InSubmitInfos,FVulkanFence * Fence)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599596)

<a id="sym-1599629"></a>

## FVulkanQueue::BindSparseResources

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 121 · prototype

```
void FVulkanQueue::BindSparseResources(FVulkanPayload & Payload)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599592)

<a id="sym-1599630"></a>

## FVulkanQueue::FVulkanPayloadQueue::Enqueue

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 148 · function

```
void FVulkanQueue::FVulkanPayloadQueue::Enqueue(FVulkanPayload * Payload)
```

AST · строки 148–152

```
150 Вызывает check(Payload)
151 Вызывает Queue.Enqueue(Payload)
```

<a id="sym-1599631"></a>

## FVulkanQueue::FVulkanPayloadQueue::Peek

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 154 · function

```
FVulkanPayload * FVulkanQueue::FVulkanPayloadQueue::Peek()
```

AST · строки 154–162

```
156 Если (FVulkanPayload** PayloadPtr = Queue.Peek())
158   Возвращает *PayloadPtr
161 Возвращает nullptr
```

<a id="sym-1599632"></a>

## FVulkanQueue::FVulkanPayloadQueue::Pop

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 164 · function

```
void FVulkanQueue::FVulkanPayloadQueue::Pop()
```

Передаёт управление Queue.Dequeue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Queue.Dequeue()
```

<a id="sym-1599633"></a>

## FVulkanQueue::FVulkanPayloadQueue::begin

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 169 · function

```
auto FVulkanQueue::FVulkanPayloadQueue::begin()
```

Возвращает результат Queue.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает Queue.begin()
```

<a id="sym-1599634"></a>

## FVulkanQueue::FVulkanPayloadQueue::end

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 170 · function

```
auto FVulkanQueue::FVulkanPayloadQueue::end()
```

AST · строки 170–170

```
170 Возвращает Queue.end ()
```

<a id="sym-1599635"></a>

## FVulkanQueue::FillSupportedStageBits

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 181 · prototype

```
void FVulkanQueue::FillSupportedStageBits()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599598)

<a id="sym-1599636"></a>

## FVulkanDiagnosticBuffer::FVulkanDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 192 · prototype

```
FVulkanDiagnosticBuffer::FVulkanDiagnosticBuffer(FVulkanDevice & InDevice,FVulkanQueue & InQueue)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599603)

<a id="sym-1599637"></a>

## FVulkanDiagnosticBuffer::~FVulkanDiagnosticBuffer

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 193 · prototype

```
FVulkanDiagnosticBuffer::~FVulkanDiagnosticBuffer()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599604)

<a id="sym-1599638"></a>

## FVulkanDiagnosticBuffer::WriteMarkerIn

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 198 · prototype

```
void FVulkanDiagnosticBuffer::WriteMarkerIn(FVulkanCommandBuffer & CommandBuffer,FRHIBreadcrumbNode * Breadcrumb) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599606)

<a id="sym-1599639"></a>

## FVulkanDiagnosticBuffer::WriteMarkerOut

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 199 · prototype

```
void FVulkanDiagnosticBuffer::WriteMarkerOut(FVulkanCommandBuffer & CommandBuffer,FRHIBreadcrumbNode * Breadcrumb) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599607)

<a id="sym-1599640"></a>

## FVulkanDiagnosticBuffer::ReadMarkerIn

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 201 · function

```
uint32 FVulkanDiagnosticBuffer::ReadMarkerIn()
```

AST · строки 201–205

```
203 Вызывает Allocation.InvalidateMappedMemory(&Device)
204 Возвращает Data->MarkerIn
```

<a id="sym-1599641"></a>

## FVulkanDiagnosticBuffer::ReadMarkerOut

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 206 · function

```
uint32 FVulkanDiagnosticBuffer::ReadMarkerOut()
```

AST · строки 206–210

```
208 Вызывает Allocation.InvalidateMappedMemory(&Device)
209 Возвращает Data->MarkerOut
```

<a id="sym-1599642"></a>

## FVulkanDiagnosticBuffer::IsValid

Source/Runtime/VulkanRHI/Private/VulkanQueue.h, строка 213 · function

```
bool FVulkanDiagnosticBuffer::IsValid() const
```

AST · строки 213–213

```
213 Возвращает (Buffer != VK_NULL_HANDLE)
```

<a id="sym-1599643"></a>

## VulkanProfilePrint

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 41 · function

```
void VulkanProfilePrint(const char * Msg)
```

Передаёт управление UE_LOGF с аргументами LogVulkanRHI, Log, "   - %s", Msg. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает UE_LOGF(LogVulkanRHI, Log, "   - %s", Msg)
```

<a id="sym-1599644"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 131 · function

```
DEFINE_LOG_CATEGORY(LogVulkan)
```

Границы Ctags · строки 131–270

```
136 Объявляет — VkResult Result;
138 Объявляет — uint32 PhysicalDeviceCount = 0;
139 Записывает в Result значение VulkanRHI::vkEnumeratePhysicalDevices(InInstance, &PhysicalDeviceCount, nullptr)
140 Если ((Result != VK_SUCCESS) || (PhysicalDeviceCount == 0))
142   Вызывает UE_LOGF(LogVulkanRHI, Log, "SelectPhysicalDevice could not find a compatible Vulkan device or driver (EnumeratePhysicalDevices returned '%ls' and %d devices).  " "Make sure your video card supports Vulkan and try updating your video driver to a more recent version (proceed with any pending reboots)." , VK_TYPE_TO_STRING(VkResult, Result), PhysicalDeviceCount )
148   Возвращает VK_NULL_HANDLE
151 Объявляет — TArray<VkPhysicalDevice> PhysicalDevices;
152 Вызывает PhysicalDevices.AddZeroed(PhysicalDeviceCount)
153 Вызывает VERIFYVULKANRESULT(VulkanRHI::vkEnumeratePhysicalDevices(InInstance, &PhysicalDeviceCount, PhysicalDevices.GetData()))
154 Вызывает checkf(PhysicalDeviceCount >= 1, TEXT("Couldn't enumerate physical devices on second attempt! Make sure your drivers are up to date and that you are not pending a reboot."))
156 Операция — struct FPhysicalDeviceInfo { FPhysicalDeviceInfo() = delete; FPhysicalDeviceInfo(uint32 InOriginalIndex, VkPhysicalDevice InPhysicalDevice) : OriginalIndex(InOriginalIndex) , PhysicalDevice(InPhysicalDevice) { ZeroVulkanStruct(PhysicalDeviceProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2); ZeroVulkanStruct(PhysicalDeviceIDProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES); PhysicalDeviceProperties2.pNext = &PhysicalDeviceIDProperties; VulkanRHI::vkGetPhysicalDeviceProperties2(PhysicalDevice, &PhysicalDeviceProperties2); } uint32 OriginalIndex; VkPhysicalDevice PhysicalDevice; VkPhysicalDeviceProperties2 PhysicalDeviceProperties2; VkPhysicalDeviceIDProperties PhysicalDeviceIDProperties; }
174 Объявляет — TArray<FPhysicalDeviceInfo> PhysicalDeviceInfos;
175 Вызывает PhysicalDeviceInfos.Reserve(PhysicalDeviceCount)
178 Цикл — for (uint32 Index = 0; Index < PhysicalDeviceCount; ++Index)
180   Вызывает PhysicalDeviceInfos.Emplace(Index, PhysicalDevices[Index])
184 Ветка препроцессора — #if VULKAN_ENABLE_DESKTOP_HMD_SUPPORT
185   Если (IHeadMountedDisplayModule::IsAvailable())
187     Операция — static_assert(sizeof(uint64) == VK_LUID_SIZE);
188     Объявляет — const uint64 HmdGraphicsAdapterLuid = IHeadMountedDisplayModule::Get().GetGraphicsAdapterLuid();
190     Цикл — for (int32 Index = 0; Index < PhysicalDeviceInfos.Num(); ++Index)
192       Если (FMemory::Memcmp(&HmdGraphicsAdapterLuid, &PhysicalDeviceInfos[Index].PhysicalDeviceIDProperties.deviceLUID, VK_LUID_SIZE_KHR) == 0)
194         Вызывает UE_LOGF(LogVulkanRHI, Log, "HMD device at index %d of %u being used as default...", Index, PhysicalDeviceCount)
195         Возвращает PhysicalDeviceInfos[Index].PhysicalDevice
202 Объявляет — auto* CVarGraphicsAdapter = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GraphicsAdapter"));
203 Объявляет — int32 ExplicitAdapterValue = CVarGraphicsAdapter ? CVarGraphicsAdapter->GetValueOnAnyThread() : -1;
204 Объявляет — const bool bUsingCmdLine = FParse::Value(FCommandLine::Get(), TEXT("graphicsadapter="), ExplicitAdapterValue);
205 Объявляет — const ANSICHAR* GraphicsAdapterOriginTxt = bUsingCmdLine ? "command line" : "'r.GraphicsAdapter'";
206 Если (ExplicitAdapterValue >= 0)
208   Если (ExplicitAdapterValue >= PhysicalDeviceInfos.Num())
210     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Tried to use graphics adapter at index %d as specified by %s, but only %d Adapter(s) found. Falling back to first device...", ExplicitAdapterValue, GraphicsAdapterOriginTxt, PhysicalDeviceInfos.Num())
212     Записывает в ExplicitAdapterValue значение 0
215   Вызывает UE_LOGF(LogVulkanRHI, Log, "Using device at index %d of %u as specfified by %s...", ExplicitAdapterValue, PhysicalDeviceCount, GraphicsAdapterOriginTxt)
216   Возвращает PhysicalDeviceInfos[ExplicitAdapterValue].PhysicalDevice
218 Иначе
218   Если (ExplicitAdapterValue == -2)
220     Вызывает UE_LOGF(LogVulkanRHI, Log, "Using first device (of %u) without any sorting as specfified by %s...", PhysicalDeviceCount, GraphicsAdapterOriginTxt)
221     Возвращает PhysicalDeviceInfos[0].PhysicalDevice
223   Иначе
223     Если (ExplicitAdapterValue == -1)
226       Вызывает PhysicalDeviceInfos.Sort([](const FPhysicalDeviceInfo& Lhs, const FPhysicalDeviceInfo& Rhs) { // For devices of the same type, jsut keep the original order if (Lhs.PhysicalDeviceProperties2.properties.deviceType == Rhs.PhysicalDeviceProperties2.properties.deviceType) { return Lhs.OriginalIndex < Rhs.OriginalIndex; } // Prefer discrete GPUs first, then integrated, then CPU return (Lhs.PhysicalDeviceProperties2.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU) || (Rhs.PhysicalDeviceProperties2.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU); })
242 Объявляет — const EGpuVendorId PreferredVendor = RHIGetPreferredAdapterVendor();
243 Если (PreferredVendor != EGpuVendorId::Unknown)
246   Цикл — for (int32 Index = 0; Index < PhysicalDeviceInfos.Num(); ++Index)
248     Если (RHIConvertToGpuVendorId(PhysicalDeviceInfos[Index].PhysicalDeviceProperties2.properties.vendorID) == PreferredVendor)
250       Вызывает UE_LOGF(LogVulkanRHI, Log, "Using preferred vendor device at index %d of %u...", Index, PhysicalDeviceCount)
251       Возвращает PhysicalDeviceInfos[Index].PhysicalDevice
257 Объявляет — const bool bAllowCPUDevices = FParse::Param(FCommandLine::Get(), TEXT("AllowCPUDevices")) || FParse::Param(FCommandLine::Get(), TEXT("AllowSoftwareRendering"));
258 Цикл — for (int32 Index = 0; Index < PhysicalDeviceInfos.Num(); ++Index)
260   Если (!bAllowCPUDevices && (PhysicalDeviceInfos[Index].PhysicalDeviceProperties2.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU))
262     Переходит к следующей итерации — continue;
265   Возвращает PhysicalDeviceInfos[Index].PhysicalDevice
268 Вызывает UE_LOGF(LogVulkanRHI, Warning, "None of the %u devices meet all the criteria!", PhysicalDeviceCount)
269 Возвращает VK_NULL_HANDLE
```

<a id="sym-1599645"></a>

## DEFINE_LOG_CATEGORY::FPhysicalDeviceInfo::FPhysicalDeviceInfo

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 158 · prototype

```
DEFINE_LOG_CATEGORY::FPhysicalDeviceInfo::FPhysicalDeviceInfo()
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1599646"></a>

## DEFINE_LOG_CATEGORY::FPhysicalDeviceInfo::FPhysicalDeviceInfo

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 159 · function

```
DEFINE_LOG_CATEGORY::FPhysicalDeviceInfo::FPhysicalDeviceInfo(uint32 InOriginalIndex,VkPhysicalDevice InPhysicalDevice)
```

AST · строки 159–167

```
160 Инициализирует — : OriginalIndex(InOriginalIndex) , PhysicalDevice(InPhysicalDevice)
163 Вызывает ZeroVulkanStruct(PhysicalDeviceProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2)
164 Вызывает ZeroVulkanStruct(PhysicalDeviceIDProperties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES)
165 Записывает в PhysicalDeviceProperties2.pNext значение &PhysicalDeviceIDProperties
166 Вызывает VulkanRHI::vkGetPhysicalDeviceProperties2(PhysicalDevice, &PhysicalDeviceProperties2)
```

<a id="sym-1599647"></a>

## DEFINE_LOG_CATEGORY::__anon34836dea0102

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 227 · function

```
DEFINE_LOG_CATEGORY::__anon34836dea0102(const FPhysicalDeviceInfo& Lhs, const FPhysicalDeviceInfo& Rhs)
```

Лямбда AST · строки 227–237

```
226 Захват лямбды — []
229 Если (Lhs.PhysicalDeviceProperties2.properties.deviceType == Rhs.PhysicalDeviceProperties2.properties.deviceType)
231   Возвращает Lhs.OriginalIndex < Rhs.OriginalIndex
235 Возвращает (Lhs.PhysicalDeviceProperties2.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU) || (Rhs.PhysicalDeviceProperties2.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU)
```

<a id="sym-1599648"></a>

## GetVulkanApiVersionForFeatureLevel

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 272 · function

```
uint32 GetVulkanApiVersionForFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

AST · строки 272–287

```
274 Объявляет — const FString ProfileName = FVulkanPlatform::GetVulkanProfileNameForFeatureLevel(FeatureLevel, bRaytracing);
275 Объявляет — VpProfileProperties ProfileProperties;
276 Вызывает FMemory::Memzero(ProfileProperties)
277 Вызывает FCStringAnsi::Strncpy(ProfileProperties.profileName, TCHAR_TO_ANSI(*ProfileName), VP_MAX_PROFILE_NAME_SIZE)
279 Объявляет — const uint32 minApiVersion = vpGetProfileAPIVersion(&ProfileProperties);
280 Если (minApiVersion)
282   Возвращает minApiVersion
285 Вызывает UE_LOGF(LogVulkanRHI, Log, "Using default apiVersion for platform...")
286 Возвращает UE_VK_API_VERSION
```

<a id="sym-1599649"></a>

## CheckVulkanProfile

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 290 · function

```
bool CheckVulkanProfile(ERHIFeatureLevel::Type FeatureLevel,bool bRaytracing)
```

AST с фрагментами · строки 290–366

```
292 Объявляет — const FString ProfileName = FVulkanPlatform::GetVulkanProfileNameForFeatureLevel(FeatureLevel, bRaytracing);
294 Если (!FVulkanGenericPlatform::SupportsProfileChecks())
296   Вызывает UE_LOGF(LogVulkanRHI, Log, "Skipping Vulkan Profile check for %ls:", *ProfileName)
297   Возвращает true
300 Вызывает UE_LOGF(LogVulkanRHI, Log, "Starting Vulkan Profile check for %ls:", *ProfileName)
301 Операция — ON_SCOPE_EXIT { UE_LOGF(LogVulkanRHI, Log, "Vulkan Profile check complete."); }
306 Объявляет — VpProfileProperties ProfileProperties;
307 Вызывает FMemory::Memzero(ProfileProperties)
308 Вызывает FCStringAnsi::Strncpy(ProfileProperties.profileName, TCHAR_TO_ANSI(*ProfileName), VP_MAX_PROFILE_NAME_SIZE)
310 Объявляет — VkBool32 bInstanceSupported = VK_FALSE;
311 Объявляет — VkResult InstanceResult = vpGetInstanceProfileSupport(nullptr, &ProfileProperties, &bInstanceSupported);
312 Если ((InstanceResult == VK_SUCCESS) && bInstanceSupported)
314   Объявляет — VkInstanceCreateInfo InstanceCreateInfo;
315   Вызывает ZeroVulkanStruct(InstanceCreateInfo, VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO)
317   Объявляет — VpInstanceCreateInfo ProfileInstanceCreateInfo;
318   Вызывает FMemory::Memzero(ProfileInstanceCreateInfo)
319   Записывает в ProfileInstanceCreateInfo.enabledFullProfileCount значение 1
320   Записывает в ProfileInstanceCreateInfo.pEnabledFullProfiles значение &ProfileProperties
321   Записывает в ProfileInstanceCreateInfo.pCreateInfo значение &InstanceCreateInfo
323   Объявляет — VkInstance TempInstance = VK_NULL_HANDLE;
324   Вызывает VERIFYVULKANRESULT(vpCreateInstance(&ProfileInstanceCreateInfo, VULKAN_CPU_ALLOCATOR, &TempInstance))
327   Вызывает FVulkanGenericPlatform::LoadVulkanInstanceFunctions(TempInstance)
329   Операция — ON_SCOPE_EXIT { // Keep nothing around from the temporary instance we created if (TempInstance) { VulkanRHI::vkDestroyInstance(TempInstance, VULKAN_CPU_ALLOCATOR); TempInstance = VK_NULL_HANDLE; FVulkanPlatform::ClearVulkanInstanceFunctions(); } }
341   Объявляет — const VkPhysicalDevice PhysicalDevice = SelectPhysicalDevice(TempInstance);
342   Если (PhysicalDevice)
344     Объявляет — VkBool32 bDeviceSupported = VK_FALSE;
345     Вызывает VERIFYVULKANRESULT(vpGetPhysicalDeviceProfileSupport(TempInstance, PhysicalDevice, &ProfileProperties, &bDeviceSupported))
346     Если (bDeviceSupported)
348       Возвращает true
350     Иначе
350       Если (vpGetProfileAPIVersion(&ProfileProperties) >= VK_API_VERSION_1_2)
353         Объявляет — VkPhysicalDeviceVulkan12Properties Vulkan12Properties;
354         Вызывает ZeroVulkanStruct(Vulkan12Properties, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES)
355         Объявляет — VkPhysicalDeviceProperties2 PhysicalDeviceProperties2;
356         Вызывает ZeroVulkanStruct(PhysicalDeviceProperties2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2)
357         Записывает в PhysicalDeviceProperties2.pNext значение &Vulkan12Properties
358         Вызывает VulkanRHI::vkGetPhysicalDeviceProperties2(PhysicalDevice, &PhysicalDeviceProperties2)
359         Вызывает UE_LOGF(LogVulkanRHI, Log, "   - Selected PhysicalDevice: [%s | %s | %s]", PhysicalDeviceProperties2.properties.deviceName, Vulkan12Properties.driverName, Vulkan12Properties.driverInfo)
365 Возвращает false
```

<a id="sym-1599650"></a>

## FVulkanDynamicRHIModule::StartupModule

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 368 · function

```
void FVulkanDynamicRHIModule::StartupModule()
```

AST · строки 368–373

```
370 Ветка препроцессора — #if VULKAN_USE_LLM
371   Вызывает LLM(VulkanLLM::Initialize())
```

<a id="sym-1599651"></a>

## FVulkanDynamicRHIModule::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 375 · function

```
bool FVulkanDynamicRHIModule::IsSupported()
```

AST · строки 375–382

```
377 Если (FVulkanPlatform::IsSupported())
379   Возвращает FVulkanPlatform::LoadVulkanLibrary()
381 Возвращает false
```

<a id="sym-1599652"></a>

## FVulkanDynamicRHIModule::IsSupported

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 384 · function

```
bool FVulkanDynamicRHIModule::IsSupported(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 384–403

```
386 Если (IsSupported())
388   Если (FeatureLevel == ERHIFeatureLevel::ES3_1)
390     Возвращает !GIsEditor
392   Иначе
392     Если (!FVulkanPlatform::SupportsProfileChecks())
394       Возвращает true
396     Иначе
398       Возвращает CheckVulkanProfile(FeatureLevel, false)
402 Возвращает false
```

<a id="sym-1599653"></a>

## FVulkanDynamicRHIModule::CreateRHI

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 405 · function

```
FDynamicRHI * FVulkanDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type InRequestedFeatureLevel)
```

AST · строки 405–440

```
407 Записывает в GMaxRHIFeatureLevel значение FVulkanPlatform::GetFeatureLevel(InRequestedFeatureLevel)
408 Вызывает checkf(GMaxRHIFeatureLevel != ERHIFeatureLevel::Num, TEXT("Invalid feature level requested!"))
410 Объявляет — EShaderPlatform ShaderPlatformForFeatureLevel[ERHIFeatureLevel::Num];
411 Вызывает FVulkanPlatform::SetupFeatureLevels(ShaderPlatformForFeatureLevel)
412 Записывает в GMaxRHIShaderPlatform значение ShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]
413 Вызывает checkf(GMaxRHIShaderPlatform != SP_NumPlatforms, TEXT("Requested feature level [%s] mapped to unsupported shader platform!"), *LexToString(InRequestedFeatureLevel))
415 Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan RHI ShaderPlatform for %ls: %ls.", *LexToString(InRequestedFeatureLevel), *LexToString(GMaxRHIShaderPlatform, false))
417 Записывает в GVulkanRHI значение new FVulkanDynamicRHI()
418 Объявляет — FDynamicRHI* FinalRHI = GVulkanRHI;
420 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
421   Если (FParse::Param(FCommandLine::Get(), TEXT("RHIValidation")))
423     Записывает в FinalRHI значение new FValidationRHI(FinalRHI)
427 Цикл — for (int32 Index = 0; Index < ERHIFeatureLevel::Num; ++Index)
429   Если (ShaderPlatformForFeatureLevel[Index] != SP_NumPlatforms)
431     Вызывает check(GMaxTextureSamplers >= (int32)FDataDrivenShaderPlatformInfo::GetMaxSamplers(ShaderPlatformForFeatureLevel[Index]))
432     Если (GMaxTextureSamplers < (int32)FDataDrivenShaderPlatformInfo::GetMaxSamplers(ShaderPlatformForFeatureLevel[Index]))
434       Вызывает UE_LOGF(LogVulkanRHI, Error, "Shader platform requires at least: %d samplers, device supports: %d.", FDataDrivenShaderPlatformInfo::GetMaxSamplers(ShaderPlatformForFeatureLevel[Index]), GMaxTextureSamplers)
439 Возвращает FinalRHI
```

<a id="sym-1599654"></a>

## IMPLEMENT_MODULE

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 442 · prototype

```
IMPLEMENT_MODULE(FVulkanDynamicRHIModule,VulkanRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1599655"></a>

## FVulkanDynamicRHI::FVulkanDynamicRHI

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 444 · function

```
FVulkanDynamicRHI::FVulkanDynamicRHI()
```

AST · строки 444–479

```
445 Инициализирует — : Instance(VK_NULL_HANDLE) , Device(nullptr)
449 Вызывает check(IsInGameThread())
450 Вызывает check(!GIsThreadedRendering)
452 Записывает в GPoolSizeVRAMPercentage значение 0
453 Записывает в GTexturePoolSize значение 0
454 Записывает в GRHISupportsMultithreading значение true
455 Записывает в GRHISupportsMultithreadedResources значение true
456 Записывает в GRHITransitionPrivateData_SizeInBytes значение sizeof(FVulkanTransitionData)
457 Записывает в GRHITransitionPrivateData_AlignInBytes значение alignof(FVulkanTransitionData)
458 Вызывает GConfig->GetInt(TEXT("TextureStreaming"), TEXT("PoolSizeVRAMPercentage"), GPoolSizeVRAMPercentage, GEngineIni)
460 Записывает в GRHIGlobals.SupportsBarycentricsSemantic значение true
462 Записывает в GRHISupportsPSOPrecaching значение CVarAllowVulkanPSOPrecache.GetValueOnAnyThread()
463 Записывает в GRHISupportsPipelineFileCache значение !GRHISupportsPSOPrecaching || CVarEnableVulkanPSOFileCacheWhenPrecachingActive.GetValueOnAnyThread()
464 Вызывает UE_LOGF(LogVulkanRHI, Log, "Vulkan PSO Precaching = %d, PipelineFileCache = %d", GRHISupportsPSOPrecaching, GRHISupportsPipelineFileCache)
467 Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("SPIRV")
470 Вызывает EnumRemoveFlags(GRHIMergeableAccessMask, ERHIAccess::CopySrc)
473 Вызывает SetupValidationRequests()
475 Вызывает UE_LOGF(LogVulkanRHI, Display, "Built with Vulkan header version %u.%u.%u", VK_API_VERSION_MAJOR(VK_HEADER_VERSION_COMPLETE), VK_API_VERSION_MINOR(VK_HEADER_VERSION_COMPLETE), VK_API_VERSION_PATCH(VK_HEADER_VERSION_COMPLETE))
477 Вызывает CreateInstance()
478 Вызывает SelectDevice()
```

<a id="sym-1599656"></a>

## FVulkanDynamicRHI::~FVulkanDynamicRHI

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 481 · prototype

```
FVulkanDynamicRHI::~FVulkanDynamicRHI()
```

Явное объявление · строки 481–481

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1599657"></a>

## FVulkanDynamicRHI::Init

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 483 · function

```
void FVulkanDynamicRHI::Init()
```

AST · строки 483–515

```
485 Вызывает InitInstance()
487 Записывает в bIsStandaloneStereoDevice значение IHeadMountedDisplayModule::IsAvailable() && IHeadMountedDisplayModule::Get().IsStandaloneStereoOnlyDevice()
489 Объявляет — static const auto CVarStreamingTexturePoolSize = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Streaming.PoolSize"));
490 Объявляет — int32 StreamingPoolSizeValue = CVarStreamingTexturePoolSize->GetValueOnAnyThread();
492 Если (GPoolSizeVRAMPercentage > 0)
494   Объявляет — const uint64 TotalGPUMemory = Device->GetDeviceMemoryManager().GetTotalMemory(true);
496   Объявляет — float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(TotalGPUMemory);
499   Записывает в GTexturePoolSize значение int64(FGenericPlatformMath::TruncToFloat(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
501   Вызывает UE_LOGF(LogRHI, Log, "Texture pool is %llu MB (%d%% of %llu MB)", GTexturePoolSize / 1024 / 1024, GPoolSizeVRAMPercentage, TotalGPUMemory / 1024 / 1024)
506 Иначе
506   Если (StreamingPoolSizeValue > 0)
508     Записывает в GTexturePoolSize значение (int64)StreamingPoolSizeValue * 1024 * 1024
510     Объявляет — const uint64 TotalGPUMemory = Device->GetDeviceMemoryManager().GetTotalMemory(true);
511     Вызывает UE_LOGF(LogRHI, Log, "Texture pool is %llu MB (of %llu MB total graphics mem)", GTexturePoolSize / 1024 / 1024, TotalGPUMemory / 1024 / 1024)
```

<a id="sym-1599658"></a>

## FVulkanDynamicRHI::PostInit

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 517 · function

```
void FVulkanDynamicRHI::PostInit()
```

AST · строки 517–523

```
519 Если (GRHISupportsRayTracing)
521   Вызывает Device->InitializeRayTracing()
```

<a id="sym-1599659"></a>

## FVulkanDynamicRHI::Shutdown

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 525 · function

```
void FVulkanDynamicRHI::Shutdown()
```

AST · строки 525–605

```
527 Если (FParse::Param(FCommandLine::Get(), TEXT("savevulkanpsocacheonexit")))
529   Вызывает SavePipelineCache()
532 Вызывает check(IsInGameThread() && IsInRenderingThread())
533 Вызывает check(Device)
535 Вызывает Device->PrepareForDestroy()
537 Вызывает EmptyCachedBoundShaderStates()
539 Вызывает FVulkanVertexDeclaration::EmptyCache()
541 Если (GIsRHIInitialized)
544   Записывает в GIsRHIInitialized значение false
546   Вызывает FVulkanPlatform::OverridePlatformHandlers(false)
548   Записывает в GRHINeedsExtraDeletionLatency значение false
550   Вызывает check(!GIsCriticalError)
553   Вызывает FRenderResource::ReleaseRHIForAllResources()
555   Перебор — for (const TPair<uint32, TRefCountPtr<FVulkanSamplerState>>& Pair : Device->SamplerMap)
557     Объявляет — FVulkanSamplerState* SamplerState = Pair.Value.GetReference();
558     Вызывает VulkanRHI::vkDestroySampler(Device->GetHandle(), SamplerState->Sampler, VULKAN_CPU_ALLOCATOR)
560     Если (SamplerState->BindlessHandle.IsValid())
562       Вызывает Device->GetBindlessDescriptorManager()->FreeDescriptor(SamplerState->BindlessHandle)
565   Вызывает Device->SamplerMap.Empty()
567   Вызывает Device->CleanUpRayTracing()
570   Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
572   Вызывает ShutdownSubmissionPipe()
575 Вызывает Device->Destroy()
577 Операция — delete Device
578 Записывает в Device значение nullptr
581 Записывает в HMDVulkanExtensions значение nullptr
583 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
584   Вызывает RemoveDebugCallbacks()
587 Вызывает VulkanRHI::vkDestroyInstance(Instance, VULKAN_CPU_ALLOCATOR)
589 Вызывает IConsoleManager::Get().UnregisterConsoleObject(SavePipelineCacheCmd)
590 Вызывает IConsoleManager::Get().UnregisterConsoleObject(RebuildPipelineCacheCmd)
592 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
593   Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpMemoryCmd)
594   Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpMemoryFullCmd)
595   Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpStagingMemoryCmd)
596   Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpLRUCmd)
597   Вызывает IConsoleManager::Get().UnregisterConsoleObject(TrimLRUCmd)
600 Вызывает FVulkanPlatform::FreeVulkanLibrary()
602 Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
603   Вызывает VulkanRHI::FlushDebugWrapperLog()
```

<a id="sym-1599660"></a>

## FVulkanDynamicRHI::CreateInstance

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 607 · function

```
void FVulkanDynamicRHI::CreateInstance()
```

AST с фрагментами · строки 607–780

```
610 Объявляет — auto* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
611 Объявляет — bool bDisableEngineRegistration = (CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0) || IsShaderDevelopmentModeEnabled();
615 Записывает в ApiVersion значение GetVulkanApiVersionForFeatureLevel(GMaxRHIFeatureLevel, false)
618 Если (FVulkanPlatform::SupportsProfileChecks() && GVulkanRayTracingCVar.GetValueOnAnyThread())
620   Объявляет — const bool bRayTracingAllowedOnCurrentShaderPlatform = (GMaxRHIShaderPlatform == SP_VULKAN_SM6 || IsVulkanMobileSM5Platform(GMaxRHIShaderPlatform));
622   Если (CheckVulkanProfile(GMaxRHIFeatureLevel, true) && bRayTracingAllowedOnCurrentShaderPlatform)
625     Записывает в ApiVersion значение GetVulkanApiVersionForFeatureLevel(GMaxRHIFeatureLevel, true)
627   Иначе
630     Вызывает GVulkanRayTracingCVar->Set(0, ECVF_SetByCode)
632     Если (!bRayTracingAllowedOnCurrentShaderPlatform)
634       Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan RayTracing disabled because SM6 shader platform is required.")
636     Иначе
638       Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan RayTracing disabled because of failed profile check.")
643 Вызывает UE_LOGF(LogVulkanRHI, Log, "Using API Version %u.%u.", VK_API_VERSION_MAJOR(ApiVersion), VK_API_VERSION_MINOR(ApiVersion))
647 Объявляет — FString EngineName = FApp::GetEpicProductIdentifier() + FEngineVersion::Current().ToString(EVersionComponent::Minor);
648 Объявляет — FTCHARToUTF8 EngineNameConverter(*EngineName);
649 Объявляет — FTCHARToUTF8 ProjectNameConverter(FApp::GetProjectName());
651 Объявляет — VkApplicationInfo AppInfo;
652 Вызывает ZeroVulkanStruct(AppInfo, VK_STRUCTURE_TYPE_APPLICATION_INFO)
653 Записывает в AppInfo.pApplicationName значение bDisableEngineRegistration ? nullptr : ProjectNameConverter.Get()
654 Записывает в AppInfo.applicationVersion значение static_cast<uint32>(BuildSettings::GetCurrentChangelist()) | (BuildSettings::IsLicenseeVersion() ? 0x80000000 : 0)
655 Записывает в AppInfo.pEngineName значение bDisableEngineRegistration ? nullptr : EngineNameConverter.Get()
656 Записывает в AppInfo.engineVersion значение FEngineVersion::Current().GetMinor()
657 Записывает в AppInfo.apiVersion значение ApiVersion
659 Объявляет — VkInstanceCreateInfo InstInfo;
660 Вызывает ZeroVulkanStruct(InstInfo, VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO)
661 Записывает в InstInfo.pApplicationInfo значение &AppInfo
663 Объявляет — FVulkanInstanceExtensionArray UEInstanceExtensions = FVulkanInstanceExtension::GetUESupportedInstanceExtensions(ApiVersion);
664 Записывает в InstanceLayers значение SetupInstanceLayers(UEInstanceExtensions)
665 Перебор — for (TUniquePtr<FVulkanInstanceExtension>& Extension : UEInstanceExtensions)
667   Если (Extension->InUse())
669     Вызывает InstanceExtensions.Add(Extension->GetExtensionName())
670     Вызывает Extension->PreCreateInstance(InstInfo, OptionalInstanceExtensions)
674 Записывает в InstInfo.enabledExtensionCount значение InstanceExtensions.Num()
675 Записывает в InstInfo.ppEnabledExtensionNames значение InstInfo.enabledExtensionCount > 0 ? (const ANSICHAR* const*)InstanceExtensions.GetData() : nullptr
677 Записывает в InstInfo.enabledLayerCount значение InstanceLayers.Num()
678 Записывает в InstInfo.ppEnabledLayerNames значение InstInfo.enabledLayerCount > 0 ? InstanceLayers.GetData() : nullptr
680 Объявляет — VkResult Result = VulkanRHI::vkCreateInstance(&InstInfo, VULKAN_CPU_ALLOCATOR, &Instance);
682 Если (Result == VK_ERROR_LAYER_NOT_PRESENT)
684   Вызывает UE_LOGF(LogVulkanRHI, Warning, "Vulkan instance creation returned an error with the requested layers (%d):", InstanceLayers.Num())
686   Перебор — for (const ANSICHAR* AnsiLayerName : InstanceLayers)
688     Вызывает UE_LOGF(LogVulkanRHI, Warning, "- %s", AnsiLayerName)
691   Объявляет — const EAppReturnType::Type MsgBoxResult = FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, TEXT( "ERROR: Vulkan driver couldn't load one of the requested layers (see log for details).\n\n" "Retry without layers?"), TEXT("Incompatible Vulkan layer found!"));
696   Если (MsgBoxResult == EAppReturnType::Yes)
698     Записывает в InstInfo.enabledLayerCount значение 0
699     Записывает в Result значение VulkanRHI::vkCreateInstance(&InstInfo, VULKAN_CPU_ALLOCATOR, &Instance)
701   Иначе
703     Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
705     Завершает вызов без значения
709 Вызывает FVulkanPlatform::NotifyFoundInstanceLayersAndExtensions(InstanceLayers, InstanceExtensions)
711 Если (Result == VK_ERROR_INCOMPATIBLE_DRIVER)
713   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT( "Cannot find a compatible Vulkan driver (ICD).\n\nPlease look at the Getting Started guide for " "additional information."), TEXT("Incompatible Vulkan driver found!"))
716   Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
718   Завершает вызов без значения
720 Иначе
720   Если (Result == VK_ERROR_EXTENSION_NOT_PRESENT)
723     Объявляет — FString MissingExtensions;
725     Объявляет — uint32_t PropertyCount;
726     Вызывает VulkanRHI::vkEnumerateInstanceExtensionProperties(nullptr, &PropertyCount, nullptr)
728     Объявляет — TArray<VkExtensionProperties> Properties;
729     Вызывает Properties.SetNum(PropertyCount)
730     Вызывает VulkanRHI::vkEnumerateInstanceExtensionProperties(nullptr, &PropertyCount, Properties.GetData())
732     Перебор — for (const ANSICHAR* Extension : InstanceExtensions)
734       Объявляет — bool bExtensionFound = false;
736       Цикл — for (uint32_t PropertyIndex = 0; PropertyIndex < PropertyCount; PropertyIndex++)
738         Объявляет — const char* PropertyExtensionName = Properties[PropertyIndex].extensionName;
740         Если (!FCStringAnsi::Strcmp(PropertyExtensionName, Extension))
742           Записывает в bExtensionFound значение true
743           Выходит из ближайшего цикла или switch — break;
747       Если (!bExtensionFound)
749         Вызывает UE_LOGF(LogVulkanRHI, Error, "Missing required Vulkan extension: %s", Extension)
750         Обновляет MissingExtensions операцией += с FString(Extension) + TEXT("\n")
754     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *FString::Printf(TEXT( "Vulkan driver doesn't contain specified extensions:\n%s;\n\
			make sure your layers path is set appropriately."), *MissingExtensions), TEXT("Incomplete Vulkan driver found!"))
758   Иначе
758     Если (Result != VK_SUCCESS)
760       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT( "Vulkan failed to create instance.\n\nDo you have a compatible Vulkan " "driver (ICD) installed?\nPlease look at " "the Getting Started guide for additional information."), TEXT("No Vulkan driver found!"))
764       Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
766       Завершает вызов без значения
769 Вызывает VERIFYVULKANRESULT(Result)
771 Если (!FVulkanPlatform::LoadVulkanInstanceFunctions(Instance))
773   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT( "Failed to find all required Vulkan entry points! Try updating your driver."), TEXT("No Vulkan entry points found!"))
777 Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
778   Вызывает SetupDebugCallbacks()
```

<a id="sym-1599661"></a>

## FVulkanDynamicRHI::SelectDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 782 · function

```
void FVulkanDynamicRHI::SelectDevice()
```

AST · строки 782–864

```
784 Объявляет — VkPhysicalDevice PhysicalDevice = SelectPhysicalDevice(Instance);
785 Если (PhysicalDevice == VK_NULL_HANDLE)
788   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Vulkan failed to select physical device after passing profile checks."), TEXT("No Vulkan driver found!"))
790   Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
791   Завершает вызов без значения
794 Вызывает UE_LOGF(LogVulkanRHI, Log, "Creating Vulkan Device using VkPhysicalDevice 0x%p.", reinterpret_cast<const void*>(PhysicalDevice))
795 Записывает в Device значение new FVulkanDevice(this, PhysicalDevice)
797 Объявляет — const VkPhysicalDeviceProperties& Props = Device->GetDeviceProperties();
798 Объявляет — bool bUseVendorIdAsIs = true;
799 Если (Props.vendorID > 0xffff)
801   Записывает в bUseVendorIdAsIs значение false
802   Объявляет — VkVendorId VendorId = (VkVendorId)Props.vendorID;
803   Выбор ветви — switch (VendorId)
805     Ветка VK_VENDOR_ID_VIV
805       Записывает в GRHIVendorId значение (uint32)EGpuVendorId::Vivante
805       Выходит из ближайшего цикла или switch — break;
806     Ветка VK_VENDOR_ID_VSI
806       Записывает в GRHIVendorId значение (uint32)EGpuVendorId::VeriSilicon
806       Выходит из ближайшего цикла или switch — break;
807     Ветка VK_VENDOR_ID_KAZAN
807       Записывает в GRHIVendorId значение (uint32)EGpuVendorId::Kazan
807       Выходит из ближайшего цикла или switch — break;
808     Ветка VK_VENDOR_ID_CODEPLAY
808       Записывает в GRHIVendorId значение (uint32)EGpuVendorId::Codeplay
808       Выходит из ближайшего цикла или switch — break;
809     Ветка VK_VENDOR_ID_MESA
809       Записывает в GRHIVendorId значение (uint32)EGpuVendorId::Mesa
809       Выходит из ближайшего цикла или switch — break;
810     Ветка default
812       Вызывает UE_LOGF(LogVulkanRHI, Warning, "Unhandled VkVendorId %d", (int32)VendorId)
813       Записывает в bUseVendorIdAsIs значение true
814       Выходит из ближайшего цикла или switch — break;
818 Если (bUseVendorIdAsIs)
820   Записывает в GRHIVendorId значение Props.vendorID
822 Записывает в GRHIAdapterName значение ANSI_TO_TCHAR(Props.deviceName)
824 Если (PLATFORM_ANDROID)
826   Вызывает GRHIAdapterName.Append(TEXT(" Vulkan"))
828   Ветка препроцессора — #if PLATFORM_ANDROID
829     Объявляет — FString GLVersion = FAndroidMisc::GetGLVersion();
830     Ветка препроцессора — #else
831       Объявляет — FString GLVersion;
833   Записывает в GRHIAdapterInternalDriverVersion значение FString::Printf(TEXT("%d.%d.%d|%s"), VK_VERSION_MAJOR(Props.apiVersion), VK_VERSION_MINOR(Props.apiVersion), VK_VERSION_PATCH(Props.apiVersion), *GLVersion)
834   Вызывает UE_LOGF(LogVulkanRHI, Log, "API Version: %ls", *GRHIAdapterInternalDriverVersion)
836 Иначе
836   Если (PLATFORM_WINDOWS)
838     Записывает в GRHIDeviceId значение Props.deviceID
839     Вызывает UE_LOGF(LogVulkanRHI, Log, "API Version: %d.%d.%d", VK_VERSION_MAJOR(Props.apiVersion), VK_VERSION_MINOR(Props.apiVersion), VK_VERSION_PATCH(Props.apiVersion))
841   Иначе
841     Если (PLATFORM_UNIX)
843       Если (Device->GetVendorId() == EGpuVendorId::Nvidia)
845         Объявляет — UNvidiaDriverVersion NvidiaVersion;
846         Операция — static_assert(sizeof(NvidiaVersion) == sizeof(Props.driverVersion), "Mismatched Nvidia pack driver version!");
847         Записывает в NvidiaVersion.Packed значение Props.driverVersion
848         Записывает в GRHIAdapterUserDriverVersion значение FString::Printf(TEXT("%d.%02d"), NvidiaVersion.Major, NvidiaVersion.Minor)
850       Иначе
852         Записывает в GRHIAdapterUserDriverVersion значение FString::Printf(TEXT("%d.%d.%d"), VK_VERSION_MAJOR(Props.driverVersion), VK_VERSION_MINOR(Props.driverVersion), VK_VERSION_PATCH(Props.driverVersion))
855       Записывает в GRHIDeviceId значение Props.deviceID
856       Записывает в GRHIAdapterInternalDriverVersion значение GRHIAdapterUserDriverVersion
857       Записывает в GRHIAdapterDriverDate значение TEXT("01-01-01")
858       Вызывает UE_LOGF(LogVulkanRHI, Log, "     API Version: %d.%d.%d", VK_VERSION_MAJOR(Props.apiVersion), VK_VERSION_MINOR(Props.apiVersion), VK_VERSION_PATCH(Props.apiVersion))
861 Записывает в GRHIPersistentThreadGroupCount значение 1440
863 Записывает в GRHIGlobals.SupportsTimestampRenderQueries значение FVulkanPlatform::SupportsTimestampRenderQueries() && (Device->GetLimits().timestampPeriod > 0.0f)
```

<a id="sym-1599662"></a>

## FVulkanDynamicRHI::InitInstance

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 866 · function

```
void FVulkanDynamicRHI::InitInstance()
```

AST · строки 866–1179

```
868 Вызывает check(IsInGameThread())
870 Если (!GIsRHIInitialized)
873   Вызывает FlushRenderingCommands()
875   Вызывает FVulkanPlatform::OverridePlatformHandlers(true)
877   Записывает в GRHISupportsAsyncTextureCreation значение false
879   Вызывает Device->InitGPU()
881   Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
882     Если (GRenderDocFound)
884       Вызывает EnableIdealGPUCaptureOptions(true)
888   Объявляет — const VkPhysicalDeviceProperties& Props = Device->GetDeviceProperties();
889   Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetLimits();
890   Объявляет — const FVulkanPhysicalDeviceFeatures& Features = Device->GetPhysicalDeviceFeatures();
893   Записывает в GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess значение GCVarVulkanSupportsDedicatedSRVGraphicsNonPixelAccess.GetValueOnAnyThread()
894   Записывает в GRHINeedsSRVGraphicsNonPixelWorkaround значение !GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess
895   Записывает в GRHISupportsFirstInstance значение true
896   Записывает в GRHISupportsDynamicResolution значение FVulkanPlatform::SupportsDynamicResolution()
897   Записывает в GRHISupportsFrameCyclesBubblesRemoval значение true
898   Записывает в GSupportsDepthBoundsTest значение Features.Core_1_0.depthBounds != 0
899   Записывает в GSupportsRenderTargetFormat_PF_G8 значение false
900   Записывает в GRHISupportsTextureStreaming значение true
901   Записывает в GRHISupportsGPUTimestampBubblesRemoval значение true
902   Записывает в GSupportsMobileMultiView значение Device->GetOptionalExtensions().HasKHRMultiview ? true : false
903   Записывает в GRHISupportsMSAAShaderResolve значение Device->GetOptionalExtensions().HasQcomRenderPassShaderResolve ? true : false
904   Записывает в GRHISupportsRayTracing значение RHI_RAYTRACING && RHISupportsRayTracing(GMaxRHIShaderPlatform) && Device->GetOptionalExtensions().HasRaytracingExtensions()
905   Записывает в GRHIGlobals.SupportsMapWriteNoOverwrite значение true
907   Записывает в GRHIGlobals.NeedsExtraTransitions значение true
909   Если (GRHISupportsRayTracing)
911     Записывает в GRHISupportsRayTracingShaders значение RHISupportsRayTracingShaders(GMaxRHIShaderPlatform) && Device->GetOptionalExtensions().HasRayTracingPipeline && UE::RHICore::AreRayTracingShadersEnabled()
912     Записывает в GRHISupportsInlineRayTracing значение RHISupportsInlineRayTracing(GMaxRHIShaderPlatform) && Device->GetOptionalExtensions().HasRayQuery
915     Записывает в GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT значение !VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH
917     Объявляет — static auto CVarRayTracingAllowCompaction = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Vulkan.RayTracing.AllowCompaction"));
918     Записывает в GRHIGlobals.RayTracing.SupportsAccelerationStructureCompaction значение CVarRayTracingAllowCompaction->GetInt() != 0
920     Записывает в GRHIRayTracingAccelerationStructureAlignment значение 256
922     Записывает в GRHIRayTracingScratchBufferAlignment значение FPlatformMath::Max<uint32>(GRHIRayTracingAccelerationStructureAlignment, Device->GetOptionalExtensionProperties().AccelerationStructureProps.minAccelerationStructureScratchOffsetAlignment)
925     Записывает в GRHIRayTracingInstanceDescriptorSize значение uint32(sizeof(VkAccelerationStructureInstanceKHR))
928     Записывает в GRHIGlobals.RayTracing.SupportsLooseParamsInShaderRecord значение true
933   Объявляет — const bool bUseAMDCompatibilityMode = GVulkanAMDCompatibilityMode && (Device->GetVendorId() == EGpuVendorId::Amd);
934   Если (GVulkanAMDCompatibilityMode)
937     Если (GRHISupportsRayTracing && !Device->GetBindlessDescriptorManager()->SupportsBindlessAccelerationStructures())
939       Записывает в GRHISupportsRayTracing значение false
940       Записывает в GRHISupportsRayTracingShaders значение false
941       Записывает в GRHISupportsInlineRayTracing значение false
942       Вызывает UE_LOGF(LogVulkanRHI, Warning, "The driver does not support acceleration structures in the mutable descriptor set, ray tracing disabled.")
945     Если (Device->GetOptionalExtensionProperties().PhysicalDeviceDriverProperties.driverID == VK_DRIVER_ID_MESA_RADV)
949       Если (GRHISupportsRayTracing && (Props.driverVersion < VK_MAKE_VERSION(26, 0, 0)))
951         Записывает в GRHISupportsRayTracing значение false
952         Записывает в GRHISupportsRayTracingShaders значение false
953         Записывает в GRHISupportsInlineRayTracing значение false
954         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Using MESA RADV version prior to 26.X.X, ray tracing disabled.")
957     Иначе
957       Если ((Device->GetOptionalExtensionProperties().PhysicalDeviceDriverProperties.driverID == VK_DRIVER_ID_AMD_PROPRIETARY) || (Device->GetOptionalExtensionProperties().PhysicalDeviceDriverProperties.driverID == VK_DRIVER_ID_AMD_OPEN_SOURCE))
961         Записывает в GRHISupportsRayTracing значение false
962         Записывает в GRHISupportsRayTracingShaders значение false
963         Записывает в GRHISupportsInlineRayTracing значение false
964         Объявляет — static auto CVarPathTracing = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PathTracing"));
965         Если (CVarPathTracing)
967           Вызывает CVarPathTracing->Set(0)
970         Вызывает UE_LOGF(LogVulkanRHI, Display, "Using AMD Propriertary Driver, ray tracing disabled.")
974   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
976     Записывает в GRHISupportsRHIThread значение false
977     Записывает в GRHISupportsParallelRHIExecute значение false
978     Ветка препроцессора — #else
979       Записывает в GRHISupportsRHIThread значение GRHIThreadCvar->GetInt() != 0
980       Записывает в GRHISupportsParallelRHIExecute значение Device->SupportsParallelRendering() && (GRHIThreadCvar->GetInt() > 1)
983   Записывает в GRHIGlobals.ParallelRenderPasses.Supported значение GRHISupportsParallelRHIExecute
984   Записывает в GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate значение GRHISupportsParallelRHIExecute
985   Записывает в GRHIGlobals.ParallelRenderPasses.ChildWaitForParentBegin значение GRHISupportsParallelRHIExecute
986   Записывает в GRHIGlobals.ParallelRenderPasses.UsesCustomContexts значение true
988   Записывает в GRHISupportsUAVFormatAliasing значение true
991   Записывает в GSupportsParallelRenderingTasksWithSeparateRHIThread значение GRHISupportsRHIThread ? FVulkanPlatform::SupportParallelRenderingTasks() : false
994   Записывает в GSupportsEfficientAsyncCompute значение Device->HasAsyncComputeQueue()
995   Вызывает UE_LOGF(LogVulkanRHI, Display, "Vulkan Async Compute has been %s.", GSupportsEfficientAsyncCompute ? "ENABLED" : "DISABLED")
997   Записывает в GSupportsVolumeTextureRendering значение FVulkanPlatform::SupportsVolumeTextureRendering()
1000   Записывает в GRHINeedsExtraDeletionLatency значение true
1002   Записывает в GMaxShadowDepthBufferSizeX значение FPlatformMath::Min<int32>(Props.limits.maxImageDimension2D, GMaxShadowDepthBufferSizeX)
1003   Записывает в GMaxShadowDepthBufferSizeY значение FPlatformMath::Min<int32>(Props.limits.maxImageDimension2D, GMaxShadowDepthBufferSizeY)
1004   Записывает в GMaxTextureDimensions значение Props.limits.maxImageDimension2D
1005   Записывает в GRHIGlobals.MaxViewDimensionForTypedBuffer значение Props.limits.maxTexelBufferElements
1006   Записывает в GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer значение FMath::Min<uint64>(Props.limits.maxStorageBufferRange, GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer)
1007   Записывает в GMaxComputeSharedMemory значение Props.limits.maxComputeSharedMemorySize
1008   Записывает в GMaxTextureMipCount значение FPlatformMath::CeilLogTwo( GMaxTextureDimensions ) + 1
1009   Записывает в GMaxTextureMipCount значение FPlatformMath::Min<int32>( MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount )
1010   Записывает в GMaxCubeTextureDimensions значение Props.limits.maxImageDimensionCube
1011   Записывает в GMaxVolumeTextureDimensions значение Props.limits.maxImageDimension3D
1012   Записывает в GMaxWorkGroupInvocations значение Props.limits.maxComputeWorkGroupInvocations
1013   Записывает в GMaxTextureArrayLayers значение Props.limits.maxImageArrayLayers
1014   Записывает в GRHISupportsBaseVertexIndex значение true
1015   Записывает в GSupportsSeparateRenderTargetBlendState значение true
1016   Записывает в GSupportsDualSrcBlending значение Features.Core_1_0.dualSrcBlend == VK_TRUE
1017   Записывает в GRHISupportsSeparateDepthStencilCopyAccess значение Device->SupportsParallelRendering()
1018   Записывает в GRHIGlobals.bSupportsBindless значение Device->SupportsBindless() && FDataDrivenShaderPlatformInfo::GetSupportsBindless(GMaxRHIShaderPlatform)
1019   Записывает в GMaxTextureSamplers значение (int32)FMath::Min<uint32>(MAX_int32, Props.limits.maxPerStageDescriptorSamplers)
1020   Записывает в GRHISupportsLossyFramebufferCompression значение Device->GetOptionalExtensions().HasEXTImageCompressionControl
1021   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.X значение FMath::Min<uint32>(Limits.maxComputeWorkGroupCount[0], 0x7fffffff)
1022   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Y значение FMath::Min<uint32>(Limits.maxComputeWorkGroupCount[1], 0x7fffffff)
1023   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Z значение FMath::Min<uint32>(Limits.maxComputeWorkGroupCount[2], 0x7fffffff)
1024   Записывает в GRHISupportsBindingTexArrayPerSlice значение true
1027   Объявляет — const uint32 GraphicsQueueFamilyIndex = Device->GetGraphicsQueue()->GetFamilyIndex();
1028   Объявляет — const VkQueueFlags GraphicsQueueFlags = Device->GetQueueFamilyProps()[GraphicsQueueFamilyIndex].queueFlags;
1029   Объявляет — const bool bGraphicsQueueSupportsSparseBinding = VKHasAllFlags(GraphicsQueueFlags, VK_QUEUE_SPARSE_BINDING_BIT) && Device->SupportsParallelRendering();
1031   Если (bGraphicsQueueSupportsSparseBinding)
1033     Записывает в GRHIGlobals.ReservedResources.Supported значение Features.Core_1_0.sparseBinding && Features.Core_1_0.sparseResidencyBuffer && Features.Core_1_0.sparseResidencyImage2D && Props.sparseProperties.residencyNonResidentStrict
1040     Записывает в GRHIGlobals.ReservedResources.SupportsVolumeTextures значение false
1046   Объявляет — uint32 DeviceMaxStorageDescriptorPerStage = FMath::Min(Props.limits.maxPerStageDescriptorStorageBuffers, Props.limits.maxPerStageDescriptorStorageImages);
1047   Записывает в GRHIGlobals.MaxSimultaneousUAVs значение DeviceMaxStorageDescriptorPerStage >= 16 ? 16 : 8
1049   Вызывает FVulkanPlatform::SetupFeatureLevels(GRHIGlobals.ShaderPlatformForFeatureLevel)
1051   Записывает в GRHIRequiresRenderTargetForPixelShaderUAVs значение true
1053   Записывает в GUseTexture3DBulkDataRHI значение false
1056   Записывает в GVulkanDeviceGraphicsPipelineStageBits значение VK_PIPELINE_STAGE_VERTEX_SHADER_BIT | VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
1057   Объявляет — VkShaderStageFlags VulkanDeviceShaderStageBits = VK_SHADER_STAGE_VERTEX_BIT | VK_SHADER_STAGE_FRAGMENT_BIT | VK_SHADER_STAGE_COMPUTE_BIT;
1060   Если (Features.Core_1_0.geometryShader)
1062     Обновляет GVulkanDeviceGraphicsPipelineStageBits операцией |= с VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT
1063     Обновляет VulkanDeviceShaderStageBits операцией |= с VK_SHADER_STAGE_GEOMETRY_BIT
1066   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1068     Если (!bUseAMDCompatibilityMode && Device->GetOptionalExtensions().HasEXTMeshShader)
1070       Записывает в GRHIGlobals.SupportsMeshShadersTier0 значение RHISupportsMeshShadersTier0(GMaxRHIShaderPlatform)
1071       Записывает в GRHIGlobals.SupportsMeshShadersTier1 значение RHISupportsMeshShadersTier1(GMaxRHIShaderPlatform)
1073       Обновляет GVulkanDeviceGraphicsPipelineStageBits операцией |= с VK_PIPELINE_STAGE_TASK_SHADER_BIT_EXT | VK_PIPELINE_STAGE_MESH_SHADER_BIT_EXT
1074       Обновляет VulkanDeviceShaderStageBits операцией |= с VK_SHADER_STAGE_TASK_BIT_EXT | VK_SHADER_STAGE_MESH_BIT_EXT
1078   Объявляет — const VkShaderStageFlags RequiredSubgroupShaderStageFlags = FVulkanPlatform::RequiredWaveOpsShaderStageFlags(VulkanDeviceShaderStageBits);
1081   Объявляет — const VkSubgroupFeatureFlags RequiredSubgroupFlags = VK_SUBGROUP_FEATURE_BASIC_BIT | VK_SUBGROUP_FEATURE_VOTE_BIT | VK_SUBGROUP_FEATURE_ARITHMETIC_BIT | VK_SUBGROUP_FEATURE_BALLOT_BIT | VK_SUBGROUP_FEATURE_SHUFFLE_BIT;
1084   Записывает в GRHISupportsWaveOperations значение VKHasAllFlags(Device->GetDeviceSubgroupProperties().supportedStages, RequiredSubgroupShaderStageFlags) && VKHasAllFlags(Device->GetDeviceSubgroupProperties().supportedOperations, RequiredSubgroupFlags)
1087   Если (GRHISupportsWaveOperations)
1090     Если (!GRHIMinimumWaveSize || !GRHIMaximumWaveSize)
1092       Записывает в GRHIMinimumWaveSize значение GRHIMaximumWaveSize = Device->GetDeviceSubgroupProperties().subgroupSize
1095     Вызывает UE_LOGF(LogVulkanRHI, Display, "Wave Operations have been ENABLED (wave size: min=%d max=%d).", GRHIMinimumWaveSize, GRHIMaximumWaveSize)
1097   Иначе
1099     Объявляет — const uint32 MissingStageFlags = (Device->GetDeviceSubgroupProperties().supportedStages & RequiredSubgroupShaderStageFlags) ^ RequiredSubgroupShaderStageFlags;
1100     Объявляет — const uint32 MissingOperationFlags = (Device->GetDeviceSubgroupProperties().supportedOperations & RequiredSubgroupFlags) ^ RequiredSubgroupFlags;
1101     Вызывает UE_LOGF(LogVulkanRHI, Display, "Wave Operations have been DISABLED (missing stages=0x%x operations=0x%x).", MissingStageFlags, MissingOperationFlags)
1104   Вызывает FHardwareInfo::RegisterHardwareInfo(NAME_RHI, TEXT("Vulkan"))
1106   Записывает в SavePipelineCacheCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.SavePipelineCache"), TEXT("Save pipeline cache."), FConsoleCommandDelegate::CreateStatic(SavePipelineCache), ECVF_Default )
1113   Записывает в RebuildPipelineCacheCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.RebuildPipelineCache"), TEXT("Rebuilds pipeline cache."), FConsoleCommandDelegate::CreateStatic(RebuildPipelineCache), ECVF_Default )
1120   Ветка препроцессора — #if VULKAN_SUPPORTS_VALIDATION_CACHE
1121     Ветка препроцессора — #if VULKAN_HAS_DEBUGGING_ENABLED
1122       Если (GValidationCvar.GetValueOnAnyThread() > 0)
1124         Записывает в SaveValidationCacheCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.SaveValidationCache"), TEXT("Save validation cache."), FConsoleCommandDelegate::CreateStatic(SaveValidationCache), ECVF_Default )
1134   Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
1135     Записывает в DumpMemoryCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.DumpMemory"), TEXT("Dumps memory map."), FConsoleCommandDelegate::CreateStatic(DumpMemory), ECVF_Default )
1141     Записывает в DumpMemoryFullCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.DumpMemoryFull"), TEXT("Dumps full memory map."), FConsoleCommandDelegate::CreateStatic(DumpMemoryFull), ECVF_Default )
1147     Записывает в DumpStagingMemoryCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.DumpStagingMemory"), TEXT("Dumps staging memory map."), FConsoleCommandDelegate::CreateStatic(DumpStagingMemory), ECVF_Default )
1154     Записывает в DumpLRUCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.DumpPSOLRU"), TEXT("Dumps Vulkan PSO LRU."), FConsoleCommandDelegate::CreateStatic(DumpLRU), ECVF_Default )
1160     Записывает в TrimLRUCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.Vulkan.TrimPSOLRU"), TEXT("Trim Vulkan PSO LRU."), FConsoleCommandDelegate::CreateStatic(TrimLRU), ECVF_Default )
1169   Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_UNIX
1170     Записывает в GRHIDeviceIsIntegrated значение (Device->GetDeviceProperties().deviceType == VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU)
1171     Вызывает UE_LOGF(LogVulkanRHI, Log, "Integrated GPU (iGPU): %s", GRHIDeviceIsIntegrated ? "true" : "false")
1174   Вызывает InitializeSubmissionPipe()
1176   Вызывает FRenderResource::InitPreRHIResources()
1177   Записывает в GIsRHIInitialized значение true
```

<a id="sym-1599663"></a>

## FVulkanDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1181 · function

```
void FVulkanDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1181–1229

```
1185 Вызывает RHICmdList.EnqueueLambdaMultiPipe(ERHIPipeline::Graphics, FRHICommandListBase::EThreadFence::Enabled, TEXT("Vulkan EndFrame"), [this](FVulkanContextArray const& Contexts) { FVulkanCommandListContext& Context = *Contexts[ERHIPipeline::Graphics]; check(Context.IsImmediate()); bool bTrimMemory = true; Context.FreeUnusedCmdBuffers(bTrimMemory); Context.Device.GetStagingManager().ProcessPendingFree(false, true); Context.Device.GetMemoryManager().ReleaseFreedPages(Contexts); Context.Device.GetDeferredDeletionQueue().ReleaseResources(); if (UseVulkanDescriptorCache()) { Context.Device.GetDescriptorSetCache().GC(); } Context.Device.GetDescriptorPoolsManager().GC(); Context.Device.RemoveStaleQueryPools(); Context.Device.GetPipelineStateCache()->TickLRU(); Context.Device.GetTempBlockAllocator().UpdateBlocks(); })
1212 Вызывает FDynamicRHI::RHIEndFrame_RenderThread(RHICmdList)
1214 Вызывает RHICmdList.EnqueueLambdaMultiPipe(ERHIPipeline::Graphics, FRHICommandListBase::EThreadFence::Enabled, TEXT("Vulkan BeginFrame"), [this](FVulkanContextArray const& Contexts) { FVulkanCommandListContext& Context = *Contexts[ERHIPipeline::Graphics]; check(Context.IsImmediate()); extern uint32 GVulkanRHIDeletionFrameNumber; ++GVulkanRHIDeletionFrameNumber; if (GRHISupportsRayTracing) { Context.Device.GetRayTracingCompactionRequestHandler()->Update(Context); } })
```

<a id="sym-1599664"></a>

## FVulkanDynamicRHI::RHIEndFrame_RenderThread::__anon34836dea0202

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1187 · function

```
FVulkanDynamicRHI::RHIEndFrame_RenderThread::__anon34836dea0202(FVulkanContextArray const& Contexts)
```

Лямбда AST · строки 1187–1210

```
1186 Захват лямбды — [this]
1188 Объявляет — FVulkanCommandListContext& Context = *Contexts[ERHIPipeline::Graphics];
1190 Вызывает check(Context.IsImmediate())
1192 Объявляет — bool bTrimMemory = true;
1193 Вызывает Context.FreeUnusedCmdBuffers(bTrimMemory)
1195 Вызывает Context.Device.GetStagingManager().ProcessPendingFree(false, true)
1196 Вызывает Context.Device.GetMemoryManager().ReleaseFreedPages(Contexts)
1197 Вызывает Context.Device.GetDeferredDeletionQueue().ReleaseResources()
1199 Если (UseVulkanDescriptorCache())
1201   Вызывает Context.Device.GetDescriptorSetCache().GC()
1203 Вызывает Context.Device.GetDescriptorPoolsManager().GC()
1205 Вызывает Context.Device.RemoveStaleQueryPools()
1207 Вызывает Context.Device.GetPipelineStateCache()->TickLRU()
1209 Вызывает Context.Device.GetTempBlockAllocator().UpdateBlocks()
```

<a id="sym-1599665"></a>

## FVulkanDynamicRHI::RHIEndFrame_RenderThread::__anon34836dea0302

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1216 · function

```
FVulkanDynamicRHI::RHIEndFrame_RenderThread::__anon34836dea0302(FVulkanContextArray const& Contexts)
```

Лямбда AST · строки 1216–1228

```
1215 Захват лямбды — [this]
1217 Объявляет — FVulkanCommandListContext& Context = *Contexts[ERHIPipeline::Graphics];
1219 Вызывает check(Context.IsImmediate())
1221 Объявляет — extern uint32 GVulkanRHIDeletionFrameNumber;
1222 Операция — ++GVulkanRHIDeletionFrameNumber
1224 Если (GRHISupportsRayTracing)
1226   Вызывает Context.Device.GetRayTracingCompactionRequestHandler()->Update(Context)
```

<a id="sym-1599666"></a>

## FVulkanDynamicRHI::RHIEndFrame

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1231 · function

```
void FVulkanDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 1231–1282

```
1233 Если (GetDevice())
1235   Вызывает GetDevice()->DeviceMemoryManager.UpdateMemoryProperties()
1239 Объявляет — auto Lambda = [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]() { TArray<UE::RHI::GPUProfiler::FEventStream, TInlineAllocator<(int32)EVulkanQueueType::Count>> Streams; for (auto const& Timing : OldTiming) { Streams.Add(MoveTemp(Timing->EventStream)); } UE::RHI::GPUProfiler::ProcessEvents(Streams); };
1249 Вызывает EnqueueEndOfPipeTask(MoveTemp(Lambda), [&](FVulkanPayload& Payload) { // Modify the payloads the EOP task will submit to include // a new timing struct and a frame boundary event. Payload.Timing = CurrentTimingPerQueue.CreateNew(Payload.Queue); ERHIPipeline Pipeline; switch (Payload.Queue.QueueType) { default: checkNoEntry(); [[fallthrough]]; case EVulkanQueueType::Graphics: Pipeline = ERHIPipeline::Graphics; break; case EVulkanQueueType::AsyncCompute: Pipeline = ERHIPipeline::AsyncCompute; break; case EVulkanQueueType::Transfer: // There is currently no high level RHI copy queue support Pipeline = ERHIPipeline::None; break; } if (ExternalGPUTime.IsSet()) { Payload.ExternalGPUTime = ExternalGPUTime.GetValue(); ExternalGPUTime.Reset(); } // CPU timestamp for the frame boundary event is filled in by the submission thread Payload.EndFrameEvent = UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0); })
1281 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1599667"></a>

## FVulkanDynamicRHI::RHIEndFrame::__anon34836dea0402

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1240 · function

```
FVulkanDynamicRHI::RHIEndFrame::__anon34836dea0402()
```

Лямбда AST · строки 1240–1247

```
1239 Захват лямбды — [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]
1241 Объявляет — TArray<UE::RHI::GPUProfiler::FEventStream, TInlineAllocator<(int32)EVulkanQueueType::Count>> Streams;
1242 Перебор — for (auto const& Timing : OldTiming)
1244   Вызывает Streams.Add(MoveTemp(Timing->EventStream))
1246 Вызывает UE::RHI::GPUProfiler::ProcessEvents(Streams)
```

<a id="sym-1599668"></a>

## FVulkanDynamicRHI::RHIEndFrame::__anon34836dea0502

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1250 · function

```
FVulkanDynamicRHI::RHIEndFrame::__anon34836dea0502(FVulkanPayload& Payload)
```

Лямбда AST · строки 1250–1277

```
1249 Захват лямбды — [&]
1254 Записывает в Payload.Timing значение CurrentTimingPerQueue.CreateNew(Payload.Queue)
1256 Объявляет — ERHIPipeline Pipeline;
1257 Выбор ветви — switch (Payload.Queue.QueueType)
1259   Ветка default
1259     Вызывает checkNoEntry()
1259     Операция — [[fallthrough]];
1260   Ветка EVulkanQueueType::Graphics
1260     Записывает в Pipeline значение ERHIPipeline::Graphics
1260     Выходит из ближайшего цикла или switch — break;
1261   Ветка EVulkanQueueType::AsyncCompute
1261     Записывает в Pipeline значение ERHIPipeline::AsyncCompute
1261     Выходит из ближайшего цикла или switch — break;
1263   Ветка EVulkanQueueType::Transfer
1265     Записывает в Pipeline значение ERHIPipeline::None
1266     Выходит из ближайшего цикла или switch — break;
1269 Если (ExternalGPUTime.IsSet())
1271   Записывает в Payload.ExternalGPUTime значение ExternalGPUTime.GetValue()
1272   Вызывает ExternalGPUTime.Reset()
1276 Записывает в Payload.EndFrameEvent значение UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0)
```

<a id="sym-1599669"></a>

## FVulkanTiming::FVulkanTiming

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1284 · function

```
FVulkanTiming::FVulkanTiming(FVulkanQueue & InQueue)
```

AST · строки 1284–1288

```
1285 Инициализирует — : Queue(InQueue) , EventStream(InQueue.GetProfilerQueue())
1287 Пустое тело функции.
```

<a id="sym-1599670"></a>

## FVulkanDynamicRHI::RHIEndDrawingViewport

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1290 · function

```
void FVulkanDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * ViewportRHI,const FRHIPresentArgs & PresentArgs)
```

AST · строки 1290–1330

```
1302 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1305 Объявляет — FRHICommandListScopedPipeline PipelineScope(RHICmdList, ERHIPipeline::Graphics);
1306 Вызывает RHICmdList.EnqueueLambda(TEXT("RHIEndDrawingViewport"), [ViewportRHI, PresentArgs](FRHICommandListImmediate& ExecutingCmdList) { LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanMisc); // Not all platforms have control on the Present Counter, correlate the information FrameCounter -> PresentCounter before Presenting the frame RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter); FVulkanViewport* Viewport = ResourceCast(ViewportRHI); FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); check(!CommandBuffer.HasEnded() && !CommandBuffer.IsInsideRenderPass()); const bool bNativePresent = Viewport->Present(Context, PresentArgs); if (bNativePresent) { //#todo-rco: Check for r.FinishCurrentFrame } })
1329 Вызывает ResourceCast(ViewportRHI)->AdvanceBackBufferFrame(RHICmdList, PresentArgs.bPresent)
```

<a id="sym-1599671"></a>

## FVulkanDynamicRHI::RHIEndDrawingViewport::__anon34836dea0602

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1307 · function

```
FVulkanDynamicRHI::RHIEndDrawingViewport::__anon34836dea0602(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 1307–1325

```
1306 Захват лямбды — [ViewportRHI, PresentArgs]
1308 Вызывает LLM_SCOPE_VULKAN(ELLMTagVulkan::VulkanMisc)
1311 Вызывает RHIFrameInfoSetPresentCounter(PresentArgs.FrameCounter, GRHIPresentCounter)
1313 Объявляет — FVulkanViewport* Viewport = ResourceCast(ViewportRHI);
1315 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
1317 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
1318 Вызывает check(!CommandBuffer.HasEnded() && !CommandBuffer.IsInsideRenderPass())
1320 Объявляет — const bool bNativePresent = Viewport->Present(Context, PresentArgs);
1321 Если (bNativePresent)
```

<a id="sym-1599672"></a>

## FVulkanCommandListContext::RHIBeginBreadcrumbGPU

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1333 · function

```
void FVulkanCommandListContext::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1333–1389

```
1335 Если (UE::RHI::UseGPUCrashBreadcrumbs() && Queue.GetDiagnosticBuffer())
1337   Вызывает Queue.GetDiagnosticBuffer()->WriteMarkerIn(GetCommandBuffer(), Breadcrumb)
1340 Объявляет — const TCHAR* NameStr = nullptr;
1341 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
1342 Объявляет — auto GetNameStr = [&NameStr, &Buffer, Breadcrumb]() { if (!NameStr) { NameStr = Breadcrumb->GetTCHAR(Buffer); } return NameStr; };
1351 Объявляет — const FColor Color = FColor::White;
1353 Если (ShouldEmitBreadcrumbs())
1355   Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
1356     Если (auto CmdBeginLabel = Device.GetCmdBeginDebugLabel())
1358       Объявляет — FTCHARToUTF8 Converter(GetNameStr());
1359       Объявляет — VkDebugUtilsLabelEXT Label;
1360       Вызывает ZeroVulkanStruct(Label, VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT)
1361       Записывает в Label.pLabelName значение Converter.Get()
1362       Объявляет — FLinearColor LColor(Color);
1363       Записывает в Label.color[0] значение LColor.R
1364       Записывает в Label.color[1] значение LColor.G
1365       Записывает в Label.color[2] значение LColor.B
1366       Записывает в Label.color[3] значение LColor.A
1367       Вызывает CmdBeginLabel(GetCommandBuffer().GetHandle(), &Label)
1371   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1373     Если (IsImmediate())
1375       Вызывает VulkanRHI::DumpLayerPushMarker(GetNameStr())
1380 Если (bSupportsBreadcrumbs)
1382   Вызывает FlushProfilerStats()
1384   Объявляет — auto& Event = GetCommandBuffer().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb>(Breadcrumb);
1385   Объявляет — FVulkanQueryPool* CurrentPool = GetCurrentTimestampQueryPool();
1386   Объявляет — const uint32 IndexInPool = CurrentPool->ReserveQuery(&Event.GPUTimestampTOP);
1387   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetCommandBuffer().GetHandle(), VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, CurrentPool->GetHandle(), IndexInPool)
```

<a id="sym-1599673"></a>

## FVulkanCommandListContext::RHIBeginBreadcrumbGPU::__anon34836dea0702

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1343 · function

```
FVulkanCommandListContext::RHIBeginBreadcrumbGPU::__anon34836dea0702()
```

Лямбда AST · строки 1343–1349

```
1342 Захват лямбды — [&NameStr, &Buffer, Breadcrumb]
1344 Если (!NameStr)
1346   Записывает в NameStr значение Breadcrumb->GetTCHAR(Buffer)
1348 Возвращает NameStr
```

<a id="sym-1599674"></a>

## FVulkanCommandListContext::RHIEndBreadcrumbGPU

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1391 · function

```
void FVulkanCommandListContext::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 1391–1424

```
1393 Если (bSupportsBreadcrumbs)
1395   Вызывает FlushProfilerStats()
1397   Объявляет — auto& Event = GetCommandBuffer().EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb>(Breadcrumb);
1398   Объявляет — FVulkanQueryPool* CurrentPool = GetCurrentTimestampQueryPool();
1399   Объявляет — const uint32 IndexInPool = CurrentPool->ReserveQuery(&Event.GPUTimestampBOP);
1400   Вызывает VulkanRHI::vkCmdWriteTimestamp(GetCommandBuffer().GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, CurrentPool->GetHandle(), IndexInPool)
1403 Если (ShouldEmitBreadcrumbs())
1405   Ветка препроцессора — #if VULKAN_ENABLE_DUMP_LAYER
1406     Если (IsImmediate())
1408       Вызывает VulkanRHI::DumpLayerPopMarker()
1412   Ветка препроцессора — #if VULKAN_ENABLE_DRAW_MARKERS
1413     Если (auto CmdEndLabel = Device.GetCmdEndDebugLabel())
1415       Вызывает CmdEndLabel(GetCommandBuffer().GetHandle())
1420 Если (UE::RHI::UseGPUCrashBreadcrumbs() && Queue.GetDiagnosticBuffer())
1422   Вызывает Queue.GetDiagnosticBuffer()->WriteMarkerOut(GetCommandBuffer(), Breadcrumb)
```

<a id="sym-1599675"></a>

## FVulkanDynamicRHI::RHIGetSupportedResolution

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1427 · function

```
void FVulkanDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 1427–1429

```
1428 Пустое тело функции.
```

<a id="sym-1599676"></a>

## FVulkanDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1431 · function

```
bool FVulkanDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1431–1434

```
1433 Возвращает false
```

<a id="sym-1599677"></a>

## FVulkanDynamicRHI::RHIGetVulkanVersion

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1438 · function

```
uint32 FVulkanDynamicRHI::RHIGetVulkanVersion() const
```

AST · строки 1438–1441

```
1440 Возвращает ApiVersion
```

<a id="sym-1599678"></a>

## FVulkanDynamicRHI::RHIGetVkInstance

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1443 · function

```
VkInstance FVulkanDynamicRHI::RHIGetVkInstance() const
```

Возвращает результат GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1443–1446

```
1445 Возвращает GetInstance()
```

<a id="sym-1599679"></a>

## FVulkanDynamicRHI::RHIGetVkDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1448 · function

```
VkDevice FVulkanDynamicRHI::RHIGetVkDevice() const
```

AST · строки 1448–1455

```
1450 Если (Device)
1452   Возвращает Device->GetHandle()
1454 Возвращает VK_NULL_HANDLE
```

<a id="sym-1599680"></a>

## FVulkanDynamicRHI::RHIGetVulkanDeviceUUID

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1457 · function

```
const uint8 * FVulkanDynamicRHI::RHIGetVulkanDeviceUUID() const
```

AST · строки 1457–1460

```
1459 Возвращает GetDevice()->GetDeviceIdProperties().deviceUUID
```

<a id="sym-1599681"></a>

## FVulkanDynamicRHI::RHIGetVkPhysicalDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1462 · function

```
VkPhysicalDevice FVulkanDynamicRHI::RHIGetVkPhysicalDevice() const
```

Возвращает результат Device->GetPhysicalHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1465

```
1464 Возвращает Device->GetPhysicalHandle()
```

<a id="sym-1599682"></a>

## FVulkanDynamicRHI::RHIGetVkAllocationCallbacks

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1467 · function

```
const VkAllocationCallbacks * FVulkanDynamicRHI::RHIGetVkAllocationCallbacks()
```

AST · строки 1467–1470

```
1469 Возвращает VULKAN_CPU_ALLOCATOR
```

<a id="sym-1599683"></a>

## FVulkanDynamicRHI::RHIGetGraphicsVkQueue

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1472 · function

```
VkQueue FVulkanDynamicRHI::RHIGetGraphicsVkQueue() const
```

AST · строки 1472–1475

```
1474 Возвращает GetDevice()->GetGraphicsQueue()->GetHandle()
```

<a id="sym-1599684"></a>

## FVulkanDynamicRHI::RHIGetGraphicsQueueIndex

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1477 · function

```
uint32 FVulkanDynamicRHI::RHIGetGraphicsQueueIndex() const
```

AST · строки 1477–1480

```
1479 Возвращает GetDevice()->GetGraphicsQueue()->GetQueueIndex()
```

<a id="sym-1599685"></a>

## FVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1482 · function

```
uint32 FVulkanDynamicRHI::RHIGetGraphicsQueueFamilyIndex() const
```

AST · строки 1482–1485

```
1484 Возвращает GetDevice()->GetGraphicsQueue()->GetFamilyIndex()
```

<a id="sym-1599686"></a>

## FVulkanDynamicRHI::RHIGetVkCommandBuffer

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1487 · function

```
VkCommandBuffer FVulkanDynamicRHI::RHIGetVkCommandBuffer(FRHICommandListBase & ExecutingCmdList) const
```

AST · строки 1487–1490

```
1489 Возвращает FVulkanCommandListContext::Get(ExecutingCmdList).GetActiveCmdBuffer()->GetHandle()
```

<a id="sym-1599687"></a>

## FVulkanDynamicRHI::RHIGetGraphicsAdapterLUID

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1492 · function

```
uint64 FVulkanDynamicRHI::RHIGetGraphicsAdapterLUID(VkPhysicalDevice InPhysicalDevice) const
```

AST · строки 1492–1512

```
1494 Объявляет — uint64 AdapterLUID = 0;
1495 Ветка препроцессора — #if VULKAN_SUPPORTS_DRIVER_PROPERTIES
1497   Объявляет — VkPhysicalDeviceProperties2KHR GpuProps2;
1498   Вызывает ZeroVulkanStruct(GpuProps2, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2)
1500   Объявляет — VkPhysicalDeviceIDPropertiesKHR GpuIdProps;
1501   Вызывает ZeroVulkanStruct(GpuIdProps, VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES)
1503   Записывает в GpuProps2.pNext значение &GpuIdProps
1505   Вызывает VulkanRHI::vkGetPhysicalDeviceProperties2(InPhysicalDevice, &GpuProps2)
1506   Если (GpuIdProps.deviceLUIDValid)
1508     Записывает в AdapterLUID значение reinterpret_cast<const uint64&>(GpuIdProps.deviceLUID)
1511 Возвращает AdapterLUID
```

<a id="sym-1599688"></a>

## FVulkanDynamicRHI::RHIDoesAdapterMatchDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1514 · function

```
bool FVulkanDynamicRHI::RHIDoesAdapterMatchDevice(const void * InAdapterId) const
```

AST · строки 1514–1526

```
1516 Ветка препроцессора — #if PLATFORM_WINDOWS
1517   Объявляет — const VkPhysicalDeviceIDPropertiesKHR& vkPhysicalDeviceIDProperties = GetDevice()->GetDeviceIdProperties();
1518   Если (vkPhysicalDeviceIDProperties.deviceLUIDValid)
1520     Возвращает FMemory::Memcmp(InAdapterId, &vkPhysicalDeviceIDProperties.deviceLUID, sizeof(LUID)) == 0
1525 Возвращает true
```

<a id="sym-1599689"></a>

## FVulkanDynamicRHI::RHIGetVkDeviceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1528 · function

```
void * FVulkanDynamicRHI::RHIGetVkDeviceProcAddr(const char * InName) const
```

AST · строки 1528–1531

```
1530 Возвращает (void*)VulkanRHI::vkGetDeviceProcAddr(Device->GetHandle(), InName)
```

<a id="sym-1599690"></a>

## FVulkanDynamicRHI::RHIGetVkInstanceProcAddr

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1533 · function

```
void * FVulkanDynamicRHI::RHIGetVkInstanceProcAddr(const char * InName) const
```

AST · строки 1533–1536

```
1535 Возвращает (void*)VulkanRHI::vkGetInstanceProcAddr(Instance, InName)
```

<a id="sym-1599691"></a>

## FVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1538 · function

```
void * FVulkanDynamicRHI::RHIGetVkInstanceGlobalProcAddr(const char * InName) const
```

AST · строки 1538–1541

```
1540 Возвращает (void*)VulkanRHI::vkGetInstanceProcAddr(nullptr, InName)
```

<a id="sym-1599692"></a>

## FVulkanDynamicRHI::RHIGetSwapChainVkFormat

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1543 · function

```
VkFormat FVulkanDynamicRHI::RHIGetSwapChainVkFormat(EPixelFormat InFormat) const
```

Возвращает результат UEToVkTextureFormat с аргументами GPixelFormats[InFormat].UnrealFormat, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1547

```
1546 Возвращает UEToVkTextureFormat(GPixelFormats[InFormat].UnrealFormat, true)
```

<a id="sym-1599693"></a>

## FVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1549 · function

```
bool FVulkanDynamicRHI::RHISupportsEXTFragmentDensityMap2() const
```

AST · строки 1549–1552

```
1551 Возвращает GetDevice()->GetOptionalExtensions().HasEXTFragmentDensityMap2
```

<a id="sym-1599694"></a>

## FVulkanDynamicRHI::RHIGetAllInstanceExtensions

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1554 · function

```
TArray<VkExtensionProperties> FVulkanDynamicRHI::RHIGetAllInstanceExtensions() const
```

AST · строки 1554–1565

```
1556 Объявляет — uint32_t ExtensionCount = 0;
1557 Вызывает VulkanRHI::vkEnumerateInstanceExtensionProperties(nullptr, &ExtensionCount, nullptr)
1559 Объявляет — TArray<VkExtensionProperties> Extensions;
1560 Вызывает Extensions.SetNumUninitialized(ExtensionCount)
1562 Вызывает VulkanRHI::vkEnumerateInstanceExtensionProperties(nullptr, &ExtensionCount, Extensions.GetData())
1564 Возвращает Extensions
```

<a id="sym-1599695"></a>

## FVulkanDynamicRHI::RHIGetAllDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1567 · function

```
TArray<VkExtensionProperties> FVulkanDynamicRHI::RHIGetAllDeviceExtensions(VkPhysicalDevice InPhysicalDevice) const
```

AST · строки 1567–1578

```
1569 Объявляет — uint32_t ExtensionCount = 0;
1570 Вызывает VulkanRHI::vkEnumerateDeviceExtensionProperties(InPhysicalDevice, nullptr, &ExtensionCount, nullptr)
1572 Объявляет — TArray<VkExtensionProperties> Extensions;
1573 Вызывает Extensions.SetNumUninitialized(ExtensionCount)
1575 Вызывает VulkanRHI::vkEnumerateDeviceExtensionProperties(InPhysicalDevice, nullptr, &ExtensionCount, Extensions.GetData())
1577 Возвращает Extensions
```

<a id="sym-1599696"></a>

## FVulkanDynamicRHI::RHIGetLoadedDeviceExtensions

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1580 · function

```
TArray<FAnsiString> FVulkanDynamicRHI::RHIGetLoadedDeviceExtensions() const
```

AST · строки 1580–1590

```
1583 Объявляет — TArray<FAnsiString> OutExtensions;
1584 Объявляет — const TArray<const ANSICHAR*>& DeviceExtensions = GetDevice()->DeviceExtensions;
1585 Перебор — for (const ANSICHAR* ExtensionName : DeviceExtensions)
1587   Вызывает OutExtensions.Emplace(ExtensionName)
1589 Возвращает OutExtensions
```

<a id="sym-1599697"></a>

## FVulkanDynamicRHI::RHIGetVkImage

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1592 · function

```
VkImage FVulkanDynamicRHI::RHIGetVkImage(FRHITexture * InTexture) const
```

AST · строки 1592–1596

```
1594 Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(InTexture);
1595 Возвращает VulkanTexture->Image
```

<a id="sym-1599698"></a>

## FVulkanDynamicRHI::RHIGetViewVkFormat

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1598 · function

```
VkFormat FVulkanDynamicRHI::RHIGetViewVkFormat(FRHITexture * InTexture) const
```

AST · строки 1598–1602

```
1600 Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(InTexture);
1601 Возвращает VulkanTexture->ViewFormat
```

<a id="sym-1599699"></a>

## FVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1604 · function

```
FVulkanRHIAllocationInfo FVulkanDynamicRHI::RHIGetAllocationInfo(FRHITexture * InTexture) const
```

AST · строки 1604–1615

```
1606 Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(InTexture);
1608 Объявляет — FVulkanRHIAllocationInfo NewInfo{};
1609 Записывает в NewInfo.Handle значение VulkanTexture->GetAllocationHandle()
1610 Записывает в NewInfo.Offset значение VulkanTexture->GetAllocationOffset()
1611 Записывает в NewInfo.Size значение VulkanTexture->GetMemorySize()
1612 Записывает в NewInfo.Flags значение VulkanTexture->MemProps
1614 Возвращает NewInfo
```

<a id="sym-1599700"></a>

## FVulkanDynamicRHI::RHIGetImageViewInfo

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1617 · function

```
FVulkanRHIImageViewInfo FVulkanDynamicRHI::RHIGetImageViewInfo(FRHITexture * InTexture) const
```

AST · строки 1617–1641

```
1619 Объявляет — FVulkanTexture* VulkanTexture = ResourceCast(InTexture);
1621 Объявляет — const FRHITextureDesc& Desc = InTexture->GetDesc();
1623 Объявляет — FVulkanRHIImageViewInfo Info{};
1624 Записывает в Info.ImageView значение VulkanTexture->DefaultView->GetTextureView().View
1625 Записывает в Info.Image значение VulkanTexture->DefaultView->GetTextureView().Image
1626 Записывает в Info.Format значение VulkanTexture->ViewFormat
1627 Записывает в Info.Width значение Desc.Extent.X
1628 Записывает в Info.Height значение Desc.Extent.Y
1629 Записывает в Info.Depth значение Desc.Depth
1630 Записывает в Info.UEFlags значение Desc.Flags
1632 Записывает в Info.SubresourceRange.aspectMask значение VulkanTexture->GetFullAspectMask()
1633 Записывает в Info.SubresourceRange.layerCount значение VulkanTexture->GetNumberOfArrayLevels()
1634 Записывает в Info.SubresourceRange.levelCount значение Desc.NumMips
1637 Записывает в Info.SubresourceRange.baseMipLevel значение 0
1638 Записывает в Info.SubresourceRange.baseArrayLayer значение 0
1640 Возвращает Info
```

<a id="sym-1599701"></a>

## FVulkanDynamicRHI::RHIGetAllocationInfo

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1643 · function

```
FVulkanRHIAllocationInfo FVulkanDynamicRHI::RHIGetAllocationInfo(FRHIBuffer * InBuffer) const
```

AST · строки 1643–1655

```
1645 Объявляет — FVulkanBuffer* VulkanBuffer = ResourceCast(InBuffer);
1646 Объявляет — const VulkanRHI::FVulkanAllocation& Allocation = VulkanBuffer->GetCurrentAllocation();
1648 Объявляет — FVulkanRHIAllocationInfo NewInfo{};
1649 Записывает в NewInfo.Handle значение Allocation.GetDeviceMemoryHandle(GetDevice())
1650 Записывает в NewInfo.Offset значение Allocation.Offset
1651 Записывает в NewInfo.Size значение Allocation.Size
1652 Записывает в NewInfo.Flags значение Allocation.GetMemoryPropertyFlags(GetDevice())
1654 Возвращает NewInfo
```

<a id="sym-1599702"></a>

## FVulkanDynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1657 · function

```
void FVulkanDynamicRHI::RHIFinishExternalComputeWork(VkCommandBuffer InCommandBuffer)
```

AST · строки 1657–1664

```
1659 Объявляет — FVulkanCommandListContext& ImmediateContext = GetDevice()->GetImmediateContext();
1660 Вызывает check(InCommandBuffer == ImmediateContext.GetActiveCmdBuffer()->GetHandle())
1662 Вызывает ImmediateContext.GetPendingComputeState()->Reset()
1663 Вызывает ImmediateContext.GetPendingGfxState()->Reset()
```

<a id="sym-1599703"></a>

## FVulkanDynamicRHI::RHIVerifyResult

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1666 · function

```
void FVulkanDynamicRHI::RHIVerifyResult(VkResult Result,const ANSICHAR * VkFuntion,const ANSICHAR * Filename,uint32 Line)
```

Передаёт управление VulkanRHI::VerifyVulkanResult с аргументами Result, VkFuntion, Filename, Line. Сам вызов записан как отдельная инструкция.

AST · строки 1666–1669

```
1668 Вызывает VulkanRHI::VerifyVulkanResult(Result, VkFuntion, Filename, Line)
```

<a id="sym-1599704"></a>

## FVulkanDynamicRHI::RHIGetNativeDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1671 · function

```
void * FVulkanDynamicRHI::RHIGetNativeDevice()
```

AST · строки 1671–1674

```
1673 Возвращает (void*)Device->GetHandle()
```

<a id="sym-1599705"></a>

## FVulkanDynamicRHI::RHIGetNativePhysicalDevice

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1676 · function

```
void * FVulkanDynamicRHI::RHIGetNativePhysicalDevice()
```

AST · строки 1676–1679

```
1678 Возвращает (void*)Device->GetPhysicalHandle()
```

<a id="sym-1599706"></a>

## FVulkanDynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1681 · function

```
void * FVulkanDynamicRHI::RHIGetNativeGraphicsQueue()
```

AST · строки 1681–1684

```
1683 Возвращает (void*)Device->GetGraphicsQueue()->GetHandle()
```

<a id="sym-1599707"></a>

## FVulkanDynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1686 · function

```
void * FVulkanDynamicRHI::RHIGetNativeComputeQueue()
```

AST · строки 1686–1691

```
1688 Возвращает Device->HasAsyncComputeQueue() ? (void*)Device->GetComputeQueue()->GetHandle() : (void*)Device->GetGraphicsQueue()->GetHandle()
```

<a id="sym-1599708"></a>

## FVulkanDynamicRHI::RHIGetMemoryStats

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1693 · function

```
void FVulkanDynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

AST · строки 1693–1699

```
1695 Если (GetDevice())
1697   Записывает в OutStats значение GetDevice()->GetDeviceMemoryManager().GetRHIMemoryStats()
```

<a id="sym-1599709"></a>

## FVulkanDynamicRHI::RHIGetDefaultContext

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1701 · function

```
IRHICommandContext * FVulkanDynamicRHI::RHIGetDefaultContext()
```

AST · строки 1701–1704

```
1703 Возвращает &Device->GetImmediateContext()
```

<a id="sym-1599710"></a>

## FVulkanDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1706 · function

```
uint64 FVulkanDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

AST · строки 1706–1710

```
1708 Объявляет — const VkPhysicalDeviceLimits& Limits = Device->GetLimits();
1709 Возвращает Limits.minTexelBufferOffsetAlignment
```

<a id="sym-1599711"></a>

## FVulkanDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1712 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding,const FVulkanRHIExternalImageDeleteCallbackInfo & ExternalImageDeleteCallbackInfo)
```

AST · строки 1712–1723

```
1714 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VulkanTexture2DFromResource"), SizeX, SizeY, Format) .SetClearValue(ClearValueBinding) .SetFlags(Flags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .DetermineInititialState();
1722 Возвращает new FVulkanTexture(*Device, Desc, Resource, ExternalImageDeleteCallbackInfo)
```

<a id="sym-1599712"></a>

## FVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1726 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(AHardwareBuffer * HardwareBuffer)
```

AST · строки 1726–1740

```
1728 Вызывает check(HardwareBuffer)
1730 Объявляет — AHardwareBuffer_Desc HardwareBufferDesc;
1731 Вызывает AHardwareBuffer_describe(HardwareBuffer, &HardwareBufferDesc)
1732 Вызывает check((HardwareBufferDesc.usage & AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE) != 0)
1734 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("VulkanTexture2DFromAndroidHardwareBuffer"), HardwareBufferDesc.width, HardwareBufferDesc.height, PF_Unknown) .SetFlags(ETextureCreateFlags::External) .DetermineInititialState();
1739 Возвращает new FVulkanTexture(*Device, Desc, HardwareBufferDesc, HardwareBuffer)
```

<a id="sym-1599713"></a>

## FVulkanDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1743 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding)
```

AST · строки 1743–1754

```
1745 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("VulkanTextureArrayFromResource"), SizeX, SizeY, ArraySize, Format) .SetClearValue(ClearValueBinding) .SetFlags(Flags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .DetermineInititialState();
1753 Возвращает new FVulkanTexture(*Device, Desc, Resource, {})
```

<a id="sym-1599714"></a>

## FVulkanDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1756 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,VkImage Resource,ETextureCreateFlags Flags,const FClearValueBinding & ClearValueBinding)
```

AST · строки 1756–1769

```
1758 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create(TEXT("VulkanTextureCubeFromResource"), ArraySize > 1 ? ETextureDimension::TextureCubeArray : ETextureDimension::TextureCube) .SetExtent(Size) .SetArraySize(ArraySize) .SetFormat(Format) .SetClearValue(ClearValueBinding) .SetFlags(Flags) .SetNumMips(NumMips) .DetermineInititialState();
1768 Возвращает new FVulkanTexture(*Device, Desc, Resource, {})
```

<a id="sym-1599715"></a>

## FVulkanDynamicRHI::RHIAliasTextureResources

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1771 · function

```
void FVulkanDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTextureRHI,FTextureRHIRef & SrcTextureRHI)
```

AST · строки 1771–1778

```
1773 Если (DestTextureRHI && SrcTextureRHI)
1775   Объявляет — FVulkanTexture* DestTexture = ResourceCast(DestTextureRHI);
1776   Вызывает DestTexture->AliasTextureResources(SrcTextureRHI)
```

<a id="sym-1599716"></a>

## FVulkanDynamicRHI::RHICreateAliasedTexture

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1780 · function

```
FTextureRHIRef FVulkanDynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTextureRHI)
```

AST · строки 1780–1785

```
1782 Объявляет — const FString Name = SourceTextureRHI->GetName().ToString() + TEXT("Alias");
1783 Объявляет — FRHITextureCreateDesc Desc(SourceTextureRHI->GetDesc(), ERHIAccess::SRVMask, *Name);
1784 Возвращает new FVulkanTexture(*Device, Desc, SourceTextureRHI)
```

<a id="sym-1599717"></a>

## FVulkanRenderPass::FVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1787 · function

```
FVulkanRenderPass::FVulkanRenderPass(FVulkanDevice & InDevice,const FVulkanRenderTargetLayout & InRTLayout)
```

AST · строки 1787–1795

```
1787 Инициализирует — : Layout(InRTLayout), RenderPass(VK_NULL_HANDLE), NumUsedClearValues(InRTLayout.GetNumUsedClearValues()), Device(InDevice)
1793 Вызывает INC_DWORD_STAT(STAT_VulkanNumRenderPasses)
1794 Записывает в RenderPass значение CreateVulkanRenderPass(InDevice, InRTLayout)
```

<a id="sym-1599718"></a>

## FVulkanRenderPass::~FVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1797 · function

```
FVulkanRenderPass::~FVulkanRenderPass()
```

AST · строки 1797–1803

```
1799 Вызывает DEC_DWORD_STAT(STAT_VulkanNumRenderPasses)
1801 Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::RenderPass, RenderPass)
1802 Записывает в RenderPass значение VK_NULL_HANDLE
```

<a id="sym-1599719"></a>

## FVulkanDynamicRHI::SavePipelineCache

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1805 · function

```
void FVulkanDynamicRHI::SavePipelineCache()
```

AST · строки 1805–1810

```
1807 Объявляет — FString CacheFile = VulkanRHI::GetPipelineCacheFilename();
1809 Вызывает GVulkanRHI->Device->PipelineStateCache->Save(CacheFile)
```

<a id="sym-1599720"></a>

## FVulkanDynamicRHI::RebuildPipelineCache

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1812 · function

```
void FVulkanDynamicRHI::RebuildPipelineCache()
```

Передаёт управление GVulkanRHI->Device->PipelineStateCache->RebuildCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1812–1815

```
1814 Вызывает GVulkanRHI->Device->PipelineStateCache->RebuildCache()
```

<a id="sym-1599721"></a>

## FVulkanDynamicRHI::SaveValidationCache

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1818 · function

```
void FVulkanDynamicRHI::SaveValidationCache()
```

AST · строки 1818–1854

```
1820 Объявляет — VkValidationCacheEXT ValidationCache = GVulkanRHI->Device->GetValidationCache();
1821 Если (ValidationCache != VK_NULL_HANDLE)
1823   Объявляет — VkDevice Device = GVulkanRHI->Device->GetHandle();
1824   Объявляет — PFN_vkGetValidationCacheDataEXT vkGetValidationCacheData = (PFN_vkGetValidationCacheDataEXT)(void*)VulkanRHI::vkGetDeviceProcAddr(Device, "vkGetValidationCacheDataEXT");
1825   Вызывает check(vkGetValidationCacheData)
1826   Объявляет — size_t CacheSize = 0;
1827   Объявляет — VkResult Result = vkGetValidationCacheData(Device, ValidationCache, &CacheSize, nullptr);
1828   Если (Result == VK_SUCCESS)
1830     Если (CacheSize > 0)
1832       Объявляет — TArray<uint8> Data;
1833       Вызывает Data.AddUninitialized(CacheSize)
1834       Записывает в Result значение vkGetValidationCacheData(Device, ValidationCache, &CacheSize, Data.GetData())
1835       Если (Result == VK_SUCCESS)
1837         Объявляет — FString CacheFilename = VulkanRHI::GetValidationCacheFilename();
1838         Если (FFileHelper::SaveArrayToFile(Data, *CacheFilename))
1840           Вызывает UE_LOGF(LogVulkanRHI, Display, "Saved validation cache file '%ls', %d bytes", *CacheFilename, Data.Num())
1843       Иначе
1845         Вызывает UE_LOGF(LogVulkanRHI, Warning, "Failed to query Vulkan validation cache data, VkResult=%d", Result)
1849   Иначе
1851     Вызывает UE_LOGF(LogVulkanRHI, Warning, "Failed to query Vulkan validation cache size, VkResult=%d", Result)
```

<a id="sym-1599722"></a>

## FVulkanDynamicRHI::DumpMemory

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1858 · function

```
void FVulkanDynamicRHI::DumpMemory()
```

AST · строки 1858–1861

```
1860 Вызывает GVulkanRHI->Device->GetMemoryManager().DumpMemory(false)
```

<a id="sym-1599723"></a>

## FVulkanDynamicRHI::DumpMemoryFull

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1862 · function

```
void FVulkanDynamicRHI::DumpMemoryFull()
```

AST · строки 1862–1865

```
1864 Вызывает GVulkanRHI->Device->GetMemoryManager().DumpMemory(true)
```

<a id="sym-1599724"></a>

## FVulkanDynamicRHI::DumpStagingMemory

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1866 · function

```
void FVulkanDynamicRHI::DumpStagingMemory()
```

AST · строки 1866–1869

```
1868 Вызывает GVulkanRHI->Device->GetStagingManager().DumpMemory()
```

<a id="sym-1599725"></a>

## FVulkanDynamicRHI::DumpLRU

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1870 · function

```
void FVulkanDynamicRHI::DumpLRU()
```

Передаёт управление GVulkanRHI->Device->PipelineStateCache->LRUDump без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1870–1873

```
1872 Вызывает GVulkanRHI->Device->PipelineStateCache->LRUDump()
```

<a id="sym-1599726"></a>

## FVulkanDynamicRHI::TrimLRU

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1874 · function

```
void FVulkanDynamicRHI::TrimLRU()
```

Передаёт управление GVulkanRHI->Device->PipelineStateCache->LRUDebugEvictAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1874–1877

```
1876 Вызывает GVulkanRHI->Device->PipelineStateCache->LRUDebugEvictAll()
```

<a id="sym-1599727"></a>

## FVulkanDynamicRHI::VulkanSetImageLayout

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1880 · function

```
void FVulkanDynamicRHI::VulkanSetImageLayout(VkCommandBuffer CmdBuffer,VkImage Image,VkImageLayout OldLayout,VkImageLayout NewLayout,const VkImageSubresourceRange & SubresourceRange)
```

AST · строки 1880–1885

```
1882 Объявляет — FVulkanPipelineBarrier Barrier;
1883 Вызывает Barrier.AddImageLayoutTransition(Image, OldLayout, NewLayout, SubresourceRange)
1884 Вызывает Barrier.Execute(CmdBuffer)
```

<a id="sym-1599728"></a>

## FVulkanDynamicRHI::RHICreateTransientResourceAllocator

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1887 · function

```
IRHITransientResourceAllocator * FVulkanDynamicRHI::RHICreateTransientResourceAllocator()
```

AST · строки 1887–1896

```
1889 Ветка препроцессора — #if VULKAN_SUPPORTS_TRANSIENT_RESOURCE_ALLOCATOR
1890   Если (GVulkanEnableTransientResourceAllocator)
1892     Возвращает new FVulkanTransientResourceAllocator(Device->GetOrCreateTransientHeapCache())
1895 Возвращает nullptr
```

<a id="sym-1599729"></a>

## FVulkanDynamicRHI::GetPrecachePSOHashVersion

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1898 · function

```
uint32 FVulkanDynamicRHI::GetPrecachePSOHashVersion()
```

AST · строки 1898–1902

```
1900 Объявляет — static const uint32 PrecacheHashVersion = 6;
1901 Возвращает PrecacheHashVersion
```

<a id="sym-1599730"></a>

## FVulkanDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1906 · function

```
uint64 FVulkanDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 1906–1973

```
1908 Объявляет — struct FHashKey { uint32 VertexDeclaration; uint32 VertexShader; uint32 PixelShader; #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS uint32 GeometryShader; #endif // PLATFORM_SUPPORTS_GEOMETRY_SHADERS #if PLATFORM_SUPPORTS_MESH_SHADERS uint32 MeshShader; uint32 TaskShader; #endif // PLATFORM_SUPPORTS_MESH_SHADERS uint32 BlendState; uint32 RasterizerState; uint32 DepthStencilState; uint32 DrawShadingRate : 8; uint32 PrimitiveType : 8; uint32 bDepthBounds : 1; uint32 bAllowVariableRateShading : 1; uint32 Unused : 14; } HashKey;
1931 Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
1934 Объявляет — const bool bVertexDeclAffectsPSO = (GRHIVendorId != (uint32)EGpuVendorId::Arm);
1935 Если (bVertexDeclAffectsPSO)
1937   Записывает в HashKey.VertexDeclaration значение Initializer.BoundShaderState.VertexDeclarationRHI ? Initializer.BoundShaderState.VertexDeclarationRHI->GetPrecachePSOHash() : 0
1939 Записывает в HashKey.VertexShader значение Initializer.BoundShaderState.GetVertexShader() ? GetTypeHash(Initializer.BoundShaderState.GetVertexShader()->GetHash()) : 0
1940 Записывает в HashKey.PixelShader значение Initializer.BoundShaderState.GetPixelShader() ? GetTypeHash(Initializer.BoundShaderState.GetPixelShader()->GetHash()) : 0
1941 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1942   Записывает в HashKey.GeometryShader значение Initializer.BoundShaderState.GetGeometryShader() ? GetTypeHash(Initializer.BoundShaderState.GetGeometryShader()->GetHash()) : 0
1944 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1945   Записывает в HashKey.MeshShader значение Initializer.BoundShaderState.GetMeshShader() ? GetTypeHash(Initializer.BoundShaderState.GetMeshShader()->GetHash()) : 0
1946   Записывает в HashKey.TaskShader значение Initializer.BoundShaderState.GetAmplificationShader() ? GetTypeHash(Initializer.BoundShaderState.GetAmplificationShader()->GetHash()) : 0
1949 Объявляет — FBlendStateInitializerRHI BlendStateInitializerRHI;
1950 Если (Initializer.BlendState && Initializer.BlendState->GetInitializer(BlendStateInitializerRHI))
1952   Записывает в HashKey.BlendState значение GetTypeHash(BlendStateInitializerRHI)
1954 Объявляет — FRasterizerStateInitializerRHI RasterizerStateInitializerRHI;
1955 Если (Initializer.RasterizerState && Initializer.RasterizerState->GetInitializer(RasterizerStateInitializerRHI))
1957   Записывает в HashKey.RasterizerState значение GetTypeHash(RasterizerStateInitializerRHI)
1959 Объявляет — FDepthStencilStateInitializerRHI DepthStencilStateInitializerRHI;
1960 Если (Initializer.DepthStencilState && Initializer.DepthStencilState->GetInitializer(DepthStencilStateInitializerRHI))
1962   Записывает в HashKey.DepthStencilState значение GetTypeHash(DepthStencilStateInitializerRHI)
1965 Записывает в HashKey.DrawShadingRate значение Initializer.ShadingRate
1966 Записывает в HashKey.PrimitiveType значение Initializer.PrimitiveType
1967 Записывает в HashKey.bDepthBounds значение Initializer.bDepthBounds
1968 Записывает в HashKey.bAllowVariableRateShading значение Initializer.bAllowVariableRateShading
1970 Объявляет — uint64 PrecachePSOHash = CityHash64((const char*)&HashKey, sizeof(FHashKey));
1972 Возвращает PrecachePSOHash
```

<a id="sym-1599731"></a>

## FVulkanDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 1977 · function

```
uint64 FVulkanDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 1977–2030

```
1981 Объявляет — uint64 StatePrecachePSOHash = Initializer.StatePrecachePSOHash;
1982 Если (StatePrecachePSOHash == 0)
1984   Записывает в StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(Initializer)
1988 Объявляет — struct FNonStateHashKey { uint64 StatePrecachePSOHash; uint32 RenderTargetsEnabled; FGraphicsPipelineStateInitializer::TRenderTargetFormats RenderTargetFormats; FGraphicsPipelineStateInitializer::TRenderTargetFlags RenderTargetFlags; // AJB: temporarily disabling depth stencil properties as they do not appear to be required and it causes us to miss some permutations. // EPixelFormat DepthStencilTargetFormat; // ETextureCreateFlags DepthStencilTargetFlag; uint16 NumSamples; ESubpassHint SubpassHint; uint8 SubpassIndex; uint8 MultiViewCount; bool bHasFragmentDensityAttachment; EConservativeRasterization ConservativeRasterization; } HashKey;
2006 Вызывает FMemory::Memzero(&HashKey, sizeof(FNonStateHashKey))
2008 Записывает в HashKey.StatePrecachePSOHash значение StatePrecachePSOHash
2010 Записывает в HashKey.RenderTargetsEnabled значение Initializer.RenderTargetsEnabled
2011 Записывает в HashKey.RenderTargetFormats значение Initializer.RenderTargetFormats
2012 Записывает в HashKey.RenderTargetFlags значение Initializer.RenderTargetFlags
2015 Записывает в HashKey.NumSamples значение Initializer.NumSamples
2016 Записывает в HashKey.SubpassHint значение Initializer.SubpassHint
2017 Записывает в HashKey.SubpassIndex значение Initializer.SubpassIndex
2018 Записывает в HashKey.MultiViewCount значение Initializer.MultiViewCount
2019 Записывает в HashKey.bHasFragmentDensityAttachment значение Initializer.bHasFragmentDensityAttachment
2020 Записывает в HashKey.ConservativeRasterization значение Initializer.ConservativeRasterization
2023 Перебор — for (ETextureCreateFlags& Flags : HashKey.RenderTargetFlags)
2025   Записывает в Flags значение Flags & FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagMask
2029 Возвращает CityHash64((const char*)&HashKey, sizeof(FNonStateHashKey))
```

<a id="sym-1599732"></a>

## FVulkanDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2032 · function

```
bool FVulkanDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

AST · строки 2032–2081

```
2035 Если (LHS.PrimitiveType != RHS.PrimitiveType || LHS.bDepthBounds != RHS.bDepthBounds || LHS.MultiViewCount != RHS.MultiViewCount || LHS.ShadingRate != RHS.ShadingRate || LHS.bHasFragmentDensityAttachment != RHS.bHasFragmentDensityAttachment || LHS.bAllowVariableRateShading != RHS.bAllowVariableRateShading || LHS.RenderTargetsEnabled != RHS.RenderTargetsEnabled || LHS.RenderTargetFormats != RHS.RenderTargetFormats || !FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagsEqual(LHS.RenderTargetFlags, RHS.RenderTargetFlags) || LHS.DepthStencilTargetFormat != RHS.DepthStencilTargetFormat || !FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagsEqual(LHS.DepthStencilTargetFlag, RHS.DepthStencilTargetFlag) || LHS.NumSamples != RHS.NumSamples || LHS.SubpassHint != RHS.SubpassHint || LHS.SubpassIndex != RHS.SubpassIndex || LHS.StatePrecachePSOHash != RHS.StatePrecachePSOHash || LHS.ConservativeRasterization != RHS.ConservativeRasterization)
2052   Возвращает false
2056 Если (LHS.BoundShaderState.VertexShaderRHI != RHS.BoundShaderState.VertexShaderRHI || LHS.BoundShaderState.PixelShaderRHI != RHS.BoundShaderState.PixelShaderRHI || LHS.BoundShaderState.GetMeshShader() != RHS.BoundShaderState.GetMeshShader() || LHS.BoundShaderState.GetAmplificationShader() != RHS.BoundShaderState.GetAmplificationShader() || LHS.BoundShaderState.GetGeometryShader() != RHS.BoundShaderState.GetGeometryShader())
2062   Возвращает false
2066 Если (!MatchRHIState<FRHIVertexDeclaration, FVertexDeclarationElementList>(LHS.BoundShaderState.VertexDeclarationRHI, RHS.BoundShaderState.VertexDeclarationRHI))
2068   Возвращает false
2072 Если (!MatchRHIState<FRHIBlendState, FBlendStateInitializerRHI>(LHS.BlendState, RHS.BlendState) || !MatchRHIState<FRHIRasterizerState, FRasterizerStateInitializerRHI>(LHS.RasterizerState, RHS.RasterizerState) || !MatchRHIState<FRHIDepthStencilState, FDepthStencilStateInitializerRHI>(LHS.DepthStencilState, RHS.DepthStencilState) )
2077   Возвращает false
2080 Возвращает true
```

<a id="sym-1599733"></a>

## FVulkanDynamicRHI::RHIReplaceResources

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2083 · function

```
void FVulkanDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 2083–2138

```
2085 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("FVulkanDynamicRHI::RHIReplaceResources"), [ReplaceInfos = MoveTemp(ReplaceInfos)](const FVulkanContextArray& Contexts) { for (FRHIResourceReplaceInfo const& Info : ReplaceInfos) { switch (Info.GetType()) { default: checkNoEntry(); break; case FRHIResourceReplaceInfo::EType::Buffer: { FVulkanBuffer* Dst = ResourceCast(Info.GetBuffer().Dst); FVulkanBuffer* Src = ResourceCast(Info.GetBuffer().Src); if (Src) { // The source buffer should not have any associated views. check(!Src->HasLinkedViews()); Dst->TakeOwnership(*Src); } else { Dst->ReleaseOwnership(); } Dst->UpdateLinkedViews(Contexts); } break; case FRHIResourceReplaceInfo::EType::RTGeometry: { FVulkanRayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src); FVulkanRayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst); if (!Src) { TRefCountPtr<FVulkanRayTracingGeometry> DeletionProxy = new FVulkanRayTracingGeometry(NoInit); Dst->RemoveCompactionRequest(); Dst->Swap(*DeletionProxy); } else { Dst->Swap(*Src); } } break; } } } )
```

<a id="sym-1599734"></a>

## FVulkanDynamicRHI::RHIReplaceResources::__anon34836dea0802

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2087 · function

```
FVulkanDynamicRHI::RHIReplaceResources::__anon34836dea0802(const FVulkanContextArray& Contexts)
```

Лямбда AST · строки 2087–2136

```
2086 Захват лямбды — [ReplaceInfos = MoveTemp(ReplaceInfos)]
2088 Перебор — for (FRHIResourceReplaceInfo const& Info : ReplaceInfos)
2090   Выбор ветви — switch (Info.GetType())
2092     Ветка default
2093       Вызывает checkNoEntry()
2094       Выходит из ближайшего цикла или switch — break;
2096     Ветка FRHIResourceReplaceInfo::EType::Buffer
2098       Объявляет — FVulkanBuffer* Dst = ResourceCast(Info.GetBuffer().Dst);
2099       Объявляет — FVulkanBuffer* Src = ResourceCast(Info.GetBuffer().Src);
2101       Если (Src)
2104         Вызывает check(!Src->HasLinkedViews())
2106         Вызывает Dst->TakeOwnership(*Src)
2108       Иначе
2110         Вызывает Dst->ReleaseOwnership()
2113       Вызывает Dst->UpdateLinkedViews(Contexts)
2115       Выходит из ближайшего цикла или switch — break;
2117     Ветка FRHIResourceReplaceInfo::EType::RTGeometry
2119       Объявляет — FVulkanRayTracingGeometry* Src = ResourceCast(Info.GetRTGeometry().Src);
2120       Объявляет — FVulkanRayTracingGeometry* Dst = ResourceCast(Info.GetRTGeometry().Dst);
2122       Если (!Src)
2124         Объявляет — TRefCountPtr<FVulkanRayTracingGeometry> DeletionProxy = new FVulkanRayTracingGeometry(NoInit);
2125         Вызывает Dst->RemoveCompactionRequest()
2126         Вызывает Dst->Swap(*DeletionProxy)
2128       Иначе
2130         Вызывает Dst->Swap(*Src)
2133       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599735"></a>

## FVulkanDynamicRHI::RHIWriteResourceGPUAddresses

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2140 · function

```
void FVulkanDynamicRHI::RHIWriteResourceGPUAddresses(FRHICommandListBase & RHICmdList,uint32 GPUIndex,TConstArrayView<FRHIResource * > Resources,uint64 * AddressesPtr)
```

AST · строки 2140–2170

```
2142 Вызывает RHICmdList.EnqueueLambda([AddressesPtr, Resources](FRHICommandListBase&) { TRACE_CPUPROFILER_EVENT_SCOPE(RHIWriteResourceGPUAddresses); for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex) { const FRHIResource* Resource = Resources[ResourceIndex]; if (Resource->GetType() == RRT_Buffer) { const FVulkanBuffer* Buffer = ResourceCast(static_cast<const FRHIBuffer*>(Resource)); AddressesPtr[ResourceIndex] = Buffer->GetDeviceAddress(); } else if (Resource->GetType() == RRT_Texture) { unimplemented(); } else if (Resource->GetType() == RRT_RayTracingGeometry) { const FVulkanRayTracingGeometry* RayTracingGeometry = ResourceCast(static_cast<const FRHIRayTracingGeometry*>(Resource)); AddressesPtr[ResourceIndex] = RayTracingGeometry->GetDeviceAddress(); } else { checkNoEntry(); } } })
```

<a id="sym-1599736"></a>

## FVulkanDynamicRHI::RHIWriteResourceGPUAddresses::__anon34836dea0902

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2143 · function

```
FVulkanDynamicRHI::RHIWriteResourceGPUAddresses::__anon34836dea0902(FRHICommandListBase&)
```

Лямбда AST · строки 2143–2169

```
2142 Захват лямбды — [AddressesPtr, Resources]
2144 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIWriteResourceGPUAddresses)
2146 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex)
2148   Объявляет — const FRHIResource* Resource = Resources[ResourceIndex];
2150   Если (Resource->GetType() == RRT_Buffer)
2152     Объявляет — const FVulkanBuffer* Buffer = ResourceCast(static_cast<const FRHIBuffer*>(Resource));
2153     Записывает в AddressesPtr[ResourceIndex] значение Buffer->GetDeviceAddress()
2155   Иначе
2155     Если (Resource->GetType() == RRT_Texture)
2157       Вызывает unimplemented()
2159     Иначе
2159       Если (Resource->GetType() == RRT_RayTracingGeometry)
2161         Объявляет — const FVulkanRayTracingGeometry* RayTracingGeometry = ResourceCast(static_cast<const FRHIRayTracingGeometry*>(Resource));
2162         Записывает в AddressesPtr[ResourceIndex] значение RayTracingGeometry->GetDeviceAddress()
2164       Иначе
2166         Вызывает checkNoEntry()
```

<a id="sym-1599737"></a>

## FVulkanDynamicRHI::RHICreateResourceCollection

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2173 · function

```
FRHIResourceCollectionRef FVulkanDynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

Возвращает результат UE::RHICore::CreateGenericResourceCollection с аргументами RHICmdList, InMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2173–2176

```
2175 Возвращает UE::RHICore::CreateGenericResourceCollection(RHICmdList, InMembers)
```

<a id="sym-1599738"></a>

## FVulkanDynamicRHI::RHIUpdateResourceCollection

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2178 · function

```
void FVulkanDynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 2178–2181

```
2180 Вызывает UE::RHICore::UpdateGenericResourceCollection(RHICmdList, ResourceCast(InResourceCollection), InStartIndex, InMemberUpdates)
```

<a id="sym-1599739"></a>

## FVulkanDynamicRHI::RHISetFDMOffsets

Source/Runtime/VulkanRHI/Private/VulkanRHI.cpp, строка 2184 · function

```
void FVulkanDynamicRHI::RHISetFDMOffsets(const FVector2f GazePoint[2],FIntPoint FramebufferSize)
```

AST · строки 2184–2207

```
2186 Если (GRHISupportsVariableRateShadingImageOffsets)
2189   Объявляет — const float LeftXOffset = FMath::Clamp(GazePoint[0].X, -1.0, 1.0);
2190   Объявляет — const float LeftYOffset = FMath::Clamp(GazePoint[0].Y, -1.0, 1.0);
2191   Объявляет — const float RightXOffset = FMath::Clamp(GazePoint[1].X, -1.0, 1.0);
2192   Объявляет — const float RightYOffset = FMath::Clamp(GazePoint[1].Y, -1.0, 1.0);
2195   Вызывает check(GRHIVariableRateShadingImageOffsetGranularity.X > 0 && GRHIVariableRateShadingImageOffsetGranularity.Y > 0)
2198   Объявляет — const FVector2D QuantizedGranularity((float)FramebufferSize.X / (float)GRHIVariableRateShadingImageOffsetGranularity.X, (float)FramebufferSize.Y / (float)GRHIVariableRateShadingImageOffsetGranularity.Y);
2202   Записывает в GRHIVariableRateShadingImageOffsets[0].X значение FMath::RoundToInt(LeftXOffset * 0.5 * QuantizedGranularity.X) * GRHIVariableRateShadingImageOffsetGranularity.X
2203   Записывает в GRHIVariableRateShadingImageOffsets[0].Y значение FMath::RoundToInt(LeftYOffset * 0.5 * QuantizedGranularity.Y) * GRHIVariableRateShadingImageOffsetGranularity.Y
2204   Записывает в GRHIVariableRateShadingImageOffsets[1].X значение FMath::RoundToInt(RightXOffset * 0.5 * QuantizedGranularity.X) * GRHIVariableRateShadingImageOffsetGranularity.X
2205   Записывает в GRHIVariableRateShadingImageOffsets[1].Y значение FMath::RoundToInt(RightYOffset * 0.5 * QuantizedGranularity.Y) * GRHIVariableRateShadingImageOffsetGranularity.Y
```

<a id="sym-1599740"></a>

## VKHasAllFlags

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 43 · function

```
bool VKHasAllFlags(VkFlags Flags,BitsType Contains)
```

AST · строки 43–46

```
45 Возвращает (Flags & Contains) == Contains
```

<a id="sym-1599741"></a>

## VKHasAnyFlags

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 49 · function

```
bool VKHasAnyFlags(VkFlags Flags,BitsType Contains)
```

AST · строки 49–52

```
51 Возвращает (Flags & Contains) != 0
```

<a id="sym-1599742"></a>

## UEFrequencyToVKStageBit

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 54 · function

```
VkShaderStageFlagBits UEFrequencyToVKStageBit(EShaderFrequency InStage)
```

AST · строки 54–74

```
56 Выбор ветви — switch (InStage)
58   Ветка SF_Vertex
58     Возвращает VK_SHADER_STAGE_VERTEX_BIT
59   Ветка SF_Mesh
59     Возвращает VK_SHADER_STAGE_MESH_BIT_EXT
60   Ветка SF_Amplification
60     Возвращает VK_SHADER_STAGE_TASK_BIT_EXT
61   Ветка SF_Pixel
61     Возвращает VK_SHADER_STAGE_FRAGMENT_BIT
62   Ветка SF_Geometry
62     Возвращает VK_SHADER_STAGE_GEOMETRY_BIT
63   Ветка SF_Compute
63     Возвращает VK_SHADER_STAGE_COMPUTE_BIT
64   Ветка SF_RayGen
64     Возвращает VK_SHADER_STAGE_RAYGEN_BIT_KHR
65   Ветка SF_RayMiss
65     Возвращает VK_SHADER_STAGE_MISS_BIT_KHR
66   Ветка SF_RayHitGroup
66     Возвращает VK_SHADER_STAGE_CLOSEST_HIT_BIT_KHR
67   Ветка SF_RayCallable
67     Возвращает VK_SHADER_STAGE_CALLABLE_BIT_KHR
68   Ветка default
69     Вызывает checkf(false, TEXT("Undefined shader stage %d"), (int32)InStage)
70     Выходит из ближайшего цикла или switch — break;
73 Возвращает VK_SHADER_STAGE_ALL
```

<a id="sym-1599743"></a>

## VkStageBitToUEFrequency

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 76 · function

```
EShaderFrequency VkStageBitToUEFrequency(VkShaderStageFlagBits FlagBits)
```

AST · строки 76–103

```
78 Выбор ветви — switch (FlagBits)
80   Ветка VK_SHADER_STAGE_VERTEX_BIT
80     Возвращает SF_Vertex
81   Ветка VK_SHADER_STAGE_FRAGMENT_BIT
81     Возвращает SF_Pixel
82   Ветка VK_SHADER_STAGE_MESH_BIT_EXT
82     Возвращает SF_Mesh
83   Ветка VK_SHADER_STAGE_TASK_BIT_EXT
83     Возвращает SF_Amplification
84   Ветка VK_SHADER_STAGE_GEOMETRY_BIT
84     Возвращает SF_Geometry
85   Ветка VK_SHADER_STAGE_COMPUTE_BIT
85     Возвращает SF_Compute
87   Ветка VK_SHADER_STAGE_RAYGEN_BIT_KHR
87     Возвращает SF_RayGen
88   Ветка VK_SHADER_STAGE_MISS_BIT_KHR
88     Возвращает SF_RayMiss
89   Ветка VK_SHADER_STAGE_CALLABLE_BIT_KHR
89     Возвращает SF_RayCallable
92   Ветка VK_SHADER_STAGE_ANY_HIT_BIT_KHR
93   Ветка VK_SHADER_STAGE_CLOSEST_HIT_BIT_KHR
94   Ветка VK_SHADER_STAGE_INTERSECTION_BIT_KHR
95     Возвращает SF_RayHitGroup
97   Ветка default
98     Вызывает checkf(false, TEXT("Undefined VkShaderStageFlagBits %d"), (int32)FlagBits)
99     Выходит из ближайшего цикла или switch — break;
102 Возвращает SF_NumFrequencies
```

<a id="sym-1599744"></a>

## GetNumStagesForBindPoint

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 105 · function

```
int32 GetNumStagesForBindPoint(VkPipelineBindPoint BindPoint)
```

AST · строки 105–120

```
107 Выбор ветви — switch (BindPoint)
109   Ветка VK_PIPELINE_BIND_POINT_GRAPHICS
110     Возвращает ShaderStage::NumGraphicsStages
112   Ветка VK_PIPELINE_BIND_POINT_COMPUTE
113     Возвращает ShaderStage::NumComputeStages
115   Ветка VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR
116     Возвращает ShaderStage::NumRayTracingStages
117 Операция — ;
119 Возвращает 0
```

<a id="sym-1599745"></a>

## VulkanSetImageLayout

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 142 · prototype

```
void VulkanSetImageLayout(FVulkanCommandBuffer * CmdBuffer,VkImage Image,VkImageLayout OldLayout,VkImageLayout NewLayout,const VkImageSubresourceRange & SubresourceRange)
```

[Разбор связанной реализации](symbols-1597.md#sym-1596764)

Комментарий исходника

```
Transitions an image to the specified layout. This does not update the layout cached internally by the RHI; the calling code must do that explicitly via FVulkanCommandListContext::GetLayoutManager() if necessary.
```

<a id="sym-1599746"></a>

## VulkanRHI::GetNumBitsPerPixel

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 219 · function

```
uint32 VulkanRHI::GetNumBitsPerPixel(VkFormat Format)
```

AST · строки 219–311

```
221 Выбор ветви — switch (Format)
223   Ветка VK_FORMAT_B8G8R8A8_UNORM
224   Ветка VK_FORMAT_B10G11R11_UFLOAT_PACK32
225   Ветка VK_FORMAT_X8_D24_UNORM_PACK32
226   Ветка VK_FORMAT_D24_UNORM_S8_UINT
227   Ветка VK_FORMAT_A2B10G10R10_UNORM_PACK32
228   Ветка VK_FORMAT_D32_SFLOAT
229   Ветка VK_FORMAT_R16G16_UNORM
230   Ветка VK_FORMAT_R16G16_SFLOAT
231   Ветка VK_FORMAT_R32_UINT
232   Ветка VK_FORMAT_R32_SINT
233   Ветка VK_FORMAT_R8G8B8A8_UNORM
234   Ветка VK_FORMAT_R8G8B8A8_UINT
235   Ветка VK_FORMAT_R8G8B8A8_SNORM
236   Ветка VK_FORMAT_R16G16_UINT
237   Ветка VK_FORMAT_R32_SFLOAT
238     Возвращает 32
239   Ветка VK_FORMAT_R8_UNORM
240   Ветка VK_FORMAT_R8_UINT
241     Возвращает 8
242   Ветка VK_FORMAT_R16_UNORM
243   Ветка VK_FORMAT_D16_UNORM
244   Ветка VK_FORMAT_R16_UINT
245   Ветка VK_FORMAT_R16_SINT
246   Ветка VK_FORMAT_R16_SFLOAT
247   Ветка VK_FORMAT_R5G6B5_UNORM_PACK16
248   Ветка VK_FORMAT_R8G8_UNORM
249     Возвращает 16
250   Ветка VK_FORMAT_R16G16B16A16_SFLOAT
251   Ветка VK_FORMAT_R32G32_SFLOAT
252   Ветка VK_FORMAT_R32G32_UINT
253   Ветка VK_FORMAT_R32G32_SINT
254   Ветка VK_FORMAT_R16G16B16A16_UNORM
255   Ветка VK_FORMAT_R16G16B16A16_SNORM
256   Ветка VK_FORMAT_R16G16B16A16_UINT
257   Ветка VK_FORMAT_R16G16B16A16_SINT
258   Ветка VK_FORMAT_R64_UINT
259   Ветка VK_FORMAT_R64_SINT
260     Возвращает 64
261   Ветка VK_FORMAT_R32G32B32A32_SFLOAT
262   Ветка VK_FORMAT_R32G32B32A32_UINT
263     Возвращает 128
264   Ветка VK_FORMAT_D32_SFLOAT_S8_UINT
265     Возвращает 8
266   Ветка VK_FORMAT_BC1_RGB_UNORM_BLOCK
267   Ветка VK_FORMAT_BC1_RGB_SRGB_BLOCK
268   Ветка VK_FORMAT_BC1_RGBA_UNORM_BLOCK
269   Ветка VK_FORMAT_BC1_RGBA_SRGB_BLOCK
270     Возвращает 4
271   Ветка VK_FORMAT_BC2_UNORM_BLOCK
272   Ветка VK_FORMAT_BC2_SRGB_BLOCK
273   Ветка VK_FORMAT_BC3_UNORM_BLOCK
274   Ветка VK_FORMAT_BC3_SRGB_BLOCK
275   Ветка VK_FORMAT_BC4_UNORM_BLOCK
276   Ветка VK_FORMAT_BC4_SNORM_BLOCK
277   Ветка VK_FORMAT_BC5_UNORM_BLOCK
278   Ветка VK_FORMAT_BC5_SNORM_BLOCK
279     Возвращает 8
280   Ветка VK_FORMAT_BC6H_UFLOAT_BLOCK
281   Ветка VK_FORMAT_BC6H_SFLOAT_BLOCK
282   Ветка VK_FORMAT_BC7_UNORM_BLOCK
283   Ветка VK_FORMAT_BC7_SRGB_BLOCK
284     Возвращает 8
287   Ветка препроцессора — #if PLATFORM_DESKTOP
295     Ветка препроцессора — #elif PLATFORM_ANDROID
305   Ветка default
306     Выходит из ближайшего цикла или switch — break;
309 Вызывает checkf(0, TEXT("Unhandled bits per pixel for VkFormat %d"), (uint32)Format)
310 Возвращает 8
```

<a id="sym-1599747"></a>

## VulkanRHI::GetAspectMaskFromUEFormat

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 313 · function

```
VkImageAspectFlags VulkanRHI::GetAspectMaskFromUEFormat(EPixelFormat Format,bool bIncludeStencil,bool bIncludeDepth=true)
```

AST · строки 313–327

```
315 Выбор ветви — switch (Format)
317   Ветка PF_X24_G8
318     Возвращает VK_IMAGE_ASPECT_STENCIL_BIT
319   Ветка PF_DepthStencil
320     Возвращает (bIncludeDepth ? VK_IMAGE_ASPECT_DEPTH_BIT : 0) | (bIncludeStencil ? VK_IMAGE_ASPECT_STENCIL_BIT : 0)
321   Ветка PF_ShadowDepth
322   Ветка PF_D24
323     Возвращает VK_IMAGE_ASPECT_DEPTH_BIT
324   Ветка default
325     Возвращает VK_IMAGE_ASPECT_COLOR_BIT
```

<a id="sym-1599748"></a>

## VulkanRHI::VulkanFormatHasStencil

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 329 · function

```
bool VulkanRHI::VulkanFormatHasStencil(VkFormat Format)
```

AST · строки 329–341

```
331 Выбор ветви — switch (Format)
333   Ветка VK_FORMAT_D16_UNORM_S8_UINT
334   Ветка VK_FORMAT_D24_UNORM_S8_UINT
335   Ветка VK_FORMAT_D32_SFLOAT_S8_UINT
336   Ветка VK_FORMAT_S8_UINT
337     Возвращает true
338   Ветка default
339     Возвращает false
```

<a id="sym-1599749"></a>

## RenderTargetLoadActionToVulkan

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 348 · function

```
VkAttachmentLoadOp RenderTargetLoadActionToVulkan(ERenderTargetLoadAction InLoadAction)
```

AST · строки 348–363

```
350 Объявляет — VkAttachmentLoadOp OutLoadAction = VK_ATTACHMENT_LOAD_OP_MAX_ENUM;
352 Выбор ветви — switch (InLoadAction)
354   Ветка ERenderTargetLoadAction::ELoad
354     Записывает в OutLoadAction значение VK_ATTACHMENT_LOAD_OP_LOAD
354     Выходит из ближайшего цикла или switch — break;
355   Ветка ERenderTargetLoadAction::EClear
355     Записывает в OutLoadAction значение VK_ATTACHMENT_LOAD_OP_CLEAR
355     Выходит из ближайшего цикла или switch — break;
356   Ветка ERenderTargetLoadAction::ENoAction
356     Записывает в OutLoadAction значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
356     Выходит из ближайшего цикла или switch — break;
357   Ветка default
357     Выходит из ближайшего цикла или switch — break;
361 Вызывает check(OutLoadAction != VK_ATTACHMENT_LOAD_OP_MAX_ENUM)
362 Возвращает OutLoadAction
```

<a id="sym-1599750"></a>

## RenderTargetStoreActionToVulkan

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 365 · function

```
VkAttachmentStoreOp RenderTargetStoreActionToVulkan(ERenderTargetStoreAction InStoreAction)
```

AST · строки 365–385

```
367 Объявляет — VkAttachmentStoreOp OutStoreAction = VK_ATTACHMENT_STORE_OP_MAX_ENUM;
369 Выбор ветви — switch (InStoreAction)
371   Ветка ERenderTargetStoreAction::EStore
372     Записывает в OutStoreAction значение VK_ATTACHMENT_STORE_OP_STORE
373     Выходит из ближайшего цикла или switch — break;
374   Ветка ERenderTargetStoreAction::ENoAction
375   Ветка ERenderTargetStoreAction::EMultisampleResolve
376     Записывает в OutStoreAction значение VK_ATTACHMENT_STORE_OP_DONT_CARE
377     Выходит из ближайшего цикла или switch — break;
378   Ветка default
379     Выходит из ближайшего цикла или switch — break;
383 Вызывает check(OutStoreAction != VK_ATTACHMENT_STORE_OP_MAX_ENUM)
384 Возвращает OutStoreAction
```

<a id="sym-1599751"></a>

## UEToVkTextureFormat

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 388 · function

```
VkFormat UEToVkTextureFormat(EPixelFormat UEFormat,const bool bIsSRGB)
```

AST · строки 388–398

```
390 Если (bIsSRGB)
392   Возвращает GVulkanSRGBFormat[UEFormat]
394 Иначе
396   Возвращает (VkFormat)GPixelFormats[UEFormat].PlatformFormat
```

<a id="sym-1599752"></a>

## UEToVkBufferFormat

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 400 · function

```
VkFormat UEToVkBufferFormat(EVertexElementType Type)
```

AST · строки 400–450

```
402 Выбор ветви — switch (Type)
404   Ветка VET_Float1
405     Возвращает VK_FORMAT_R32_SFLOAT
406   Ветка VET_Float2
407     Возвращает VK_FORMAT_R32G32_SFLOAT
408   Ветка VET_Float3
409     Возвращает VK_FORMAT_R32G32B32_SFLOAT
410   Ветка VET_PackedNormal
411     Возвращает VK_FORMAT_R8G8B8A8_SNORM
412   Ветка VET_UByte4
413     Возвращает VK_FORMAT_R8G8B8A8_UINT
414   Ветка VET_UByte4N
415     Возвращает VK_FORMAT_R8G8B8A8_UNORM
416   Ветка VET_Color
417     Возвращает VK_FORMAT_B8G8R8A8_UNORM
418   Ветка VET_Short2
419     Возвращает VK_FORMAT_R16G16_SINT
420   Ветка VET_Short4
421     Возвращает VK_FORMAT_R16G16B16A16_SINT
422   Ветка VET_Short2N
423     Возвращает VK_FORMAT_R16G16_SNORM
424   Ветка VET_Half2
425     Возвращает VK_FORMAT_R16G16_SFLOAT
426   Ветка VET_Half4
427     Возвращает VK_FORMAT_R16G16B16A16_SFLOAT
428   Ветка VET_Short4N
429     Возвращает VK_FORMAT_R16G16B16A16_SNORM
430   Ветка VET_UShort2
431     Возвращает VK_FORMAT_R16G16_UINT
432   Ветка VET_UShort4
433     Возвращает VK_FORMAT_R16G16B16A16_UINT
434   Ветка VET_UShort2N
435     Возвращает VK_FORMAT_R16G16_UNORM
436   Ветка VET_UShort4N
437     Возвращает VK_FORMAT_R16G16B16A16_UNORM
438   Ветка VET_Float4
439     Возвращает VK_FORMAT_R32G32B32A32_SFLOAT
440   Ветка VET_URGB10A2N
441     Возвращает VK_FORMAT_A2B10G10R10_UNORM_PACK32
442   Ветка VET_UInt
443     Возвращает VK_FORMAT_R32_UINT
444   Ветка default
445     Выходит из ближайшего цикла или switch — break;
448 Вызывает check(!"Undefined vertex-element format conversion")
449 Возвращает VK_FORMAT_UNDEFINED
```

<a id="sym-1599753"></a>

## IsAstcLdrFormat

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 452 · function

```
bool IsAstcLdrFormat(VkFormat Format)
```

AST · строки 452–455

```
454 Возвращает Format >= VK_FORMAT_ASTC_4x4_UNORM_BLOCK && Format <= VK_FORMAT_ASTC_12x12_SRGB_BLOCK
```

<a id="sym-1599754"></a>

## IsAstcSrgbFormat

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 457 · function

```
bool IsAstcSrgbFormat(VkFormat Format)
```

AST · строки 457–479

```
459 Выбор ветви — switch (Format)
461   Ветка VK_FORMAT_ASTC_4x4_SRGB_BLOCK
462   Ветка VK_FORMAT_ASTC_5x4_SRGB_BLOCK
463   Ветка VK_FORMAT_ASTC_5x5_SRGB_BLOCK
464   Ветка VK_FORMAT_ASTC_6x5_SRGB_BLOCK
465   Ветка VK_FORMAT_ASTC_6x6_SRGB_BLOCK
466   Ветка VK_FORMAT_ASTC_8x5_SRGB_BLOCK
467   Ветка VK_FORMAT_ASTC_8x6_SRGB_BLOCK
468   Ветка VK_FORMAT_ASTC_8x8_SRGB_BLOCK
469   Ветка VK_FORMAT_ASTC_10x5_SRGB_BLOCK
470   Ветка VK_FORMAT_ASTC_10x6_SRGB_BLOCK
471   Ветка VK_FORMAT_ASTC_10x8_SRGB_BLOCK
472   Ветка VK_FORMAT_ASTC_10x10_SRGB_BLOCK
473   Ветка VK_FORMAT_ASTC_12x10_SRGB_BLOCK
474   Ветка VK_FORMAT_ASTC_12x12_SRGB_BLOCK
475     Возвращает true
476   Ветка default
477     Возвращает false
```

<a id="sym-1599755"></a>

## VulkanRHI::GetPipelineCacheFilename

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 487 · function

```
FString VulkanRHI::GetPipelineCacheFilename()
```

AST · строки 487–490

```
489 Возвращает FPaths::ProjectSavedDir() / TEXT("VulkanPSO.cache")
```

<a id="sym-1599756"></a>

## VulkanRHI::GetValidationCacheFilename

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 492 · function

```
FString VulkanRHI::GetValidationCacheFilename()
```

AST · строки 492–495

```
494 Возвращает FPaths::ProjectSavedDir() / TEXT("VulkanValidation.cache")
```

<a id="sym-1599757"></a>

## VulkanRHI::SetDebugName

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 498 · function

```
void VulkanRHI::SetDebugName(PFN_vkSetDebugUtilsObjectNameEXT SetDebugName,VkDevice Device,VkImage Image,const char * Name)
```

AST · строки 498–506

```
500 Объявляет — VkDebugUtilsObjectNameInfoEXT Info;
501 Вызывает ZeroVulkanStruct(Info, VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT)
502 Записывает в Info.objectType значение VK_OBJECT_TYPE_IMAGE
503 Записывает в Info.objectHandle значение (uint64)Image
504 Записывает в Info.pObjectName значение Name
505 Вызывает SetDebugName(Device, &Info)
```

<a id="sym-1599758"></a>

## VulkanRHI::GetMergedDepthStencilLayout

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 510 · function

```
VkImageLayout VulkanRHI::GetMergedDepthStencilLayout(VkImageLayout DepthLayout,VkImageLayout StencilLayout)
```

AST с фрагментами · строки 510–585

```
512 Если ((DepthLayout == VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL) || (StencilLayout == VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL))
514   Вызывает checkf(StencilLayout == DepthLayout, TEXT("You can't merge transfer src layout without anything else than transfer src (%s != %s).  ") TEXT("You need either VK_KHR_separate_depth_stencil_layouts or GRHISupportsSeparateDepthStencilCopyAccess enabled."), VK_TYPE_TO_STRING(VkImageLayout, DepthLayout), VK_TYPE_TO_STRING(VkImageLayout, StencilLayout))
518   Возвращает VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
521 Если ((DepthLayout == VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL) || (StencilLayout == VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL))
523   Вызывает checkf(StencilLayout == DepthLayout, TEXT("You can't merge transfer dst layout without anything else than transfer dst (%s != %s).  ") TEXT("You need either VK_KHR_separate_depth_stencil_layouts or GRHISupportsSeparateDepthStencilCopyAccess enabled."), VK_TYPE_TO_STRING(VkImageLayout, DepthLayout), VK_TYPE_TO_STRING(VkImageLayout, StencilLayout))
527   Возвращает VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
530 Если ((DepthLayout == VK_IMAGE_LAYOUT_UNDEFINED) && (StencilLayout == VK_IMAGE_LAYOUT_UNDEFINED))
532   Возвращает VK_IMAGE_LAYOUT_UNDEFINED
536 Если ((DepthLayout == VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL) && (StencilLayout == VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL))
538   Возвращает VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
541 Объявляет — auto IsMergedLayout = [](VkImageLayout Layout) { return (Layout == VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL); };
549 Если (IsMergedLayout(DepthLayout) || IsMergedLayout(StencilLayout))
551   Вызывает checkf(StencilLayout == DepthLayout, TEXT("Layouts were already merged but they are mismatched (%s != %s)."), VK_TYPE_TO_STRING(VkImageLayout, DepthLayout), VK_TYPE_TO_STRING(VkImageLayout, StencilLayout))
554   Возвращает DepthLayout
557 Если (DepthLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL)
559   Если ((StencilLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL) || (StencilLayout == VK_IMAGE_LAYOUT_UNDEFINED))
561     Возвращает VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
563   Иначе
565     Вызывает check(StencilLayout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL)
566     Возвращает VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL
569 Иначе
569   Если (DepthLayout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL)
571     Если ((StencilLayout == VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL) || (StencilLayout == VK_IMAGE_LAYOUT_UNDEFINED))
573       Возвращает VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
575     Иначе
577       Вызывает check(StencilLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL)
578       Возвращает VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL
581   Иначе
583     Возвращает (StencilLayout == VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL) ? VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
```

<a id="sym-1599759"></a>

## VulkanRHI::GetMergedDepthStencilLayout::__anon2d2d0eca0202

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 542 · function

```
VulkanRHI::GetMergedDepthStencilLayout::__anon2d2d0eca0202(VkImageLayout Layout)
```

Лямбда AST · строки 542–547

```
541 Захват лямбды — []
543 Возвращает (Layout == VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL) || (Layout == VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL)
```

<a id="sym-1599760"></a>

## VulkanRHI::HeavyWeightBarrier

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 587 · function

```
void VulkanRHI::HeavyWeightBarrier(VkCommandBuffer CmdBuffer)
```

AST · строки 587–630

```
589 Объявляет — VkMemoryBarrier Barrier;
590 Вызывает ZeroVulkanStruct(Barrier, VK_STRUCTURE_TYPE_MEMORY_BARRIER)
591 Записывает в Barrier.srcAccessMask значение VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_INDEX_READ_BIT | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT | VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT | VK_ACCESS_HOST_READ_BIT | VK_ACCESS_HOST_WRITE_BIT | VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR | VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR | VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT | VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
610 Записывает в Barrier.dstAccessMask значение VK_ACCESS_INDIRECT_COMMAND_READ_BIT | VK_ACCESS_INDEX_READ_BIT | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT | VK_ACCESS_UNIFORM_READ_BIT | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT | VK_ACCESS_SHADER_READ_BIT | VK_ACCESS_SHADER_WRITE_BIT | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT | VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT | VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT | VK_ACCESS_HOST_READ_BIT | VK_ACCESS_HOST_WRITE_BIT | VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR | VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR | VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT | VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
629 Вызывает VulkanRHI::vkCmdPipelineBarrier(CmdBuffer, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 1, &Barrier, 0, nullptr, 0, nullptr)
```

<a id="sym-1599761"></a>

## VulkanRHI::DebugHeavyWeightBarrier

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 632 · function

```
void VulkanRHI::DebugHeavyWeightBarrier(VkCommandBuffer CmdBuffer,int32 CVarConditionMask)
```

AST · строки 632–640

```
634 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
635   Если (CVarVulkanDebugBarrier.GetValueOnAnyThread() & CVarConditionMask)
637     Вызывает HeavyWeightBarrier(CmdBuffer)
```

<a id="sym-1599762"></a>

## UseVulkanDescriptorCache

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 643 · function

```
bool UseVulkanDescriptorCache()
```

Результат определяет оператор <= для левого операнда GMaxRHIFeatureLevel и правого операнда ERHIFeatureLevel::ES3_1.

AST · строки 643–647

```
646 Возвращает GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1
```

<a id="sym-1599763"></a>

## ValidateShadingRateDataType

Source/Runtime/VulkanRHI/Private/VulkanRHIPrivate.h, строка 649 · function

```
bool ValidateShadingRateDataType()
```

AST · строки 649–669

```
651 Выбор ветви — switch (GRHIVariableRateShadingImageDataType)
653   Ветка VRSImage_Palette
654     Возвращает true
656   Ветка VRSImage_Fractional
657     Возвращает true
659   Ветка VRSImage_NotSupported
660     Вызывает checkf(false, TEXT("A texture was marked as a shading rate source but attachment VRS is not supported on this device. Ensure GRHISupportsAttachmentVariableRateShading and GRHIAttachmentVariableRateShadingEnabled are true before specifying a shading rate attachment."))
661     Выходит из ближайшего цикла или switch — break;
663   Ветка default
664     Вызывает checkf(false, TEXT("Unrecognized shading rate image data type. Specified type was %d"), (int)GRHIVariableRateShadingImageDataType)
665     Выходит из ближайшего цикла или switch — break;
668 Возвращает false
```

<a id="sym-1599764"></a>

## FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 72 · function

```
bool FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions(VkInstance inInstance)
```

AST · строки 72–80

```
74 Объявляет — bool bFoundAllEntryPoints = true;
75 Операция — #define CHECK_VK_ENTRYPOINTS(Type,Func) if (VulkanDynamicAPI::Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
76 Ветка препроцессора — #if UE_BUILD_DEBUG
77   Вызывает ENUM_VK_ENTRYPOINTS_RAYTRACING(CHECK_VK_ENTRYPOINTS)
79 Возвращает bFoundAllEntryPoints
```

<a id="sym-1599765"></a>

## FindMemoryType

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 92 · function

```
uint32 FindMemoryType(VkPhysicalDevice Gpu,uint32 Filter,VkMemoryPropertyFlags RequestedProperties)
```

AST · строки 92–111

```
94 Объявляет — VkPhysicalDeviceMemoryProperties Properties = {};
95 Вызывает VulkanRHI::vkGetPhysicalDeviceMemoryProperties(Gpu, &Properties)
97 Объявляет — uint32 Result = UINT32_MAX;
98 Цикл — for (uint32 i = 0; i < Properties.memoryTypeCount; ++i)
100   Объявляет — const bool bTypeFilter = Filter & (1 << i);
101   Объявляет — const bool bPropFilter = (Properties.memoryTypes[i].propertyFlags & RequestedProperties) == RequestedProperties;
102   Если (bTypeFilter && bPropFilter)
104     Записывает в Result значение i
105     Выходит из ближайшего цикла или switch — break;
109 Вызывает check(Result < UINT32_MAX)
110 Возвращает Result
```

<a id="sym-1599766"></a>

## AddAccelerationStructureBuildBarrier

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 113 · function

```
void AddAccelerationStructureBuildBarrier(VkCommandBuffer CommandBuffer)
```

AST · строки 113–125

```
115 Объявляет — VkMemoryBarrier Barrier;
116 Вызывает ZeroVulkanStruct(Barrier, VK_STRUCTURE_TYPE_MEMORY_BARRIER)
117 Записывает в Barrier.srcAccessMask значение VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR
118 Записывает в Barrier.dstAccessMask значение VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR | VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR
121 Объявляет — VkPipelineStageFlags srcStage = VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR | VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT;
122 Объявляет — VkPipelineStageFlags dstStage = VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR | VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT;
124 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer, srcStage, dstStage, 0, 1, &Barrier, 0, nullptr, 0, nullptr)
```

<a id="sym-1599767"></a>

## ShouldCompactAfterBuild

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 127 · function

```
bool ShouldCompactAfterBuild(ERayTracingAccelerationStructureFlags BuildFlags)
```

AST · строки 127–131

```
129 Возвращает EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction | ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
```

<a id="sym-1599768"></a>

## TranslateRayTracingAccelerationStructureFlags

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 133 · function

```
VkBuildAccelerationStructureFlagBitsKHR TranslateRayTracingAccelerationStructureFlags(ERayTracingAccelerationStructureFlags Flags)
```

AST · строки 133–159

```
135 Объявляет — uint32 Result = {};
137 Объявляет — auto HandleFlag = [&Flags, &Result](ERayTracingAccelerationStructureFlags Engine, VkBuildAccelerationStructureFlagBitsKHR Native) { if (EnumHasAllFlags(Flags, Engine)) { Result |= (uint32)Native; EnumRemoveFlags(Flags, Engine); } };
146 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::AllowUpdate, VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR)
147 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::AllowCompaction, VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR)
148 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::FastTrace, VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR)
149 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::FastBuild, VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR)
150 Вызывает HandleFlag(ERayTracingAccelerationStructureFlags::MinimizeMemory, VK_BUILD_ACCELERATION_STRUCTURE_LOW_MEMORY_BIT_KHR)
152 Вызывает checkf(!EnumHasAnyFlags(Flags, Flags), TEXT("Some ERayTracingAccelerationStructureFlags entries were not handled"))
154 Ветка препроцессора — #if VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH
155   Обновляет Result операцией |= с (uint32)VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_KHR
158 Возвращает VkBuildAccelerationStructureFlagBitsKHR(Result)
```

<a id="sym-1599769"></a>

## TranslateRayTracingAccelerationStructureFlags::__anon5d38f63b0102

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 138 · function

```
TranslateRayTracingAccelerationStructureFlags::__anon5d38f63b0102(ERayTracingAccelerationStructureFlags Engine, VkBuildAccelerationStructureFlagBitsKHR Native)
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [&Flags, &Result]
139 Если (EnumHasAllFlags(Flags, Engine))
141   Обновляет Result операцией |= с (uint32)Native
142   Вызывает EnumRemoveFlags(Flags, Engine)
```

<a id="sym-1599770"></a>

## GetRayTracingAccelerationStructureBuildFlags

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 161 · function

```
ERayTracingAccelerationStructureFlags GetRayTracingAccelerationStructureBuildFlags(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 161–185

```
163 Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = ERayTracingAccelerationStructureFlags::None;
165 Если (Initializer.bFastBuild)
167   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastBuild
169 Иначе
171   Записывает в BuildFlags значение ERayTracingAccelerationStructureFlags::FastTrace
174 Если (Initializer.bAllowUpdate)
176   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate)
179 Если (!Initializer.bFastBuild && !Initializer.bAllowUpdate && Initializer.bAllowCompaction && GVulkanRayTracingAllowCompaction && (uint32(GVulkanRayTracingCompactionMinPrimitiveCount) < Initializer.TotalPrimitiveCount))
181   Вызывает EnumAddFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction)
184 Возвращает BuildFlags
```

<a id="sym-1599771"></a>

## GetBLASBuildData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 187 · function

```
void GetBLASBuildData(const VkDevice Device,const TConstArrayView<FRayTracingGeometrySegment> Segments,const ERayTracingGeometryType GeometryType,const FBufferRHIRef IndexBufferRHI,const uint32 IndexBufferOffset,ERayTracingAccelerationStructureFlags BuildFlags,const EAccelerationStructureBuildMode BuildMode,const EBLASBuildDataUsage Usage,FVkRtBLASBuildData & BuildData)
```

AST · строки 187–379

```
198 Объявляет — FVulkanBuffer* const IndexBuffer = ResourceCast(IndexBufferRHI.GetReference());
199 Объявляет — VkDeviceOrHostAddressConstKHR IndexBufferDeviceAddress = {};
203 Объявляет — uint32 IndexStrideInBytes = 0;
204 Если (IndexBufferRHI)
206   Записывает в IndexBufferDeviceAddress.deviceAddress значение Usage == EBLASBuildDataUsage::Rendering ? IndexBuffer->GetDeviceAddress() + IndexBufferOffset : 0
209   Записывает в IndexStrideInBytes значение Usage == EBLASBuildDataUsage::Rendering ? IndexBuffer->GetStride() : (IndexBuffer->GetSize() > 0) ? IndexBuffer->GetStride() : 4
215 Если (GeometryType == RTGT_LinearSweptSpheres)
217   Вызывает BuildData.LSSSegments.Reserve(Segments.Num())
220 Объявляет — TArray<uint32, TInlineAllocator<1>> PrimitiveCounts;
222 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); ++SegmentIndex)
224   Объявляет — const FRayTracingGeometrySegment& Segment = Segments[SegmentIndex];
226   Объявляет — FVulkanBuffer* const VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
228   Объявляет — VkDeviceOrHostAddressConstKHR VertexBufferDeviceAddress = {};
229   Записывает в VertexBufferDeviceAddress.deviceAddress значение Usage == EBLASBuildDataUsage::Rendering ? VertexBuffer->GetDeviceAddress() + Segment.VertexBufferOffset : 0
233   Объявляет — VkAccelerationStructureGeometryKHR SegmentGeometry;
234   Вызывает ZeroVulkanStruct(SegmentGeometry, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR)
236   Если (Segment.bForceOpaque)
238     Обновляет SegmentGeometry.flags операцией |= с VK_GEOMETRY_OPAQUE_BIT_KHR
241   Если (!Segment.bAllowDuplicateAnyHitShaderInvocation)
244     Обновляет SegmentGeometry.flags операцией |= с VK_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR
247   Объявляет — VkAccelerationStructureGeometryLinearSweptSpheresDataNV LSSSegmentGeometry;
248   Вызывает ZeroVulkanStruct(LSSSegmentGeometry, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_LINEAR_SWEPT_SPHERES_DATA_NV)
250   Объявляет — uint32 PrimitiveOffset = 0;
251   Выбор ветви — switch (GeometryType)
253     Ветка RTGT_Triangles
254       Записывает в SegmentGeometry.geometryType значение VK_GEOMETRY_TYPE_TRIANGLES_KHR
256       Записывает в SegmentGeometry.geometry.triangles.sType значение VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR
257       Записывает в SegmentGeometry.geometry.triangles.vertexFormat значение VK_FORMAT_R32G32B32_SFLOAT
258       Записывает в SegmentGeometry.geometry.triangles.vertexData значение VertexBufferDeviceAddress
259       Записывает в SegmentGeometry.geometry.triangles.maxVertex значение Segment.MaxVertices
260       Записывает в SegmentGeometry.geometry.triangles.vertexStride значение Segment.VertexBufferStride
261       Записывает в SegmentGeometry.geometry.triangles.indexData значение IndexBufferDeviceAddress
263       Выбор ветви — switch (Segment.VertexBufferElementType)
265         Ветка VET_Float3
266         Ветка VET_Float4
267           Записывает в SegmentGeometry.geometry.triangles.vertexFormat значение VK_FORMAT_R32G32B32_SFLOAT
268           Выходит из ближайшего цикла или switch — break;
269         Ветка default
270           Вызывает checkNoEntry()
271           Выходит из ближайшего цикла или switch — break;
275       Записывает в SegmentGeometry.geometry.triangles.transformData.deviceAddress значение 0
276       Записывает в SegmentGeometry.geometry.triangles.transformData.hostAddress значение nullptr
278       Если (IndexBufferRHI)
280         Записывает в SegmentGeometry.geometry.triangles.indexType значение (IndexStrideInBytes == 2) ? VK_INDEX_TYPE_UINT16 : VK_INDEX_TYPE_UINT32
282         Записывает в PrimitiveOffset значение Segment.FirstPrimitive * FVulkanRayTracingGeometry::IndicesPerPrimitive * IndexStrideInBytes
284       Иначе
286         Записывает в SegmentGeometry.geometry.triangles.indexType значение VK_INDEX_TYPE_NONE_KHR
288         Записывает в PrimitiveOffset значение Segment.FirstPrimitive * FVulkanRayTracingGeometry::IndicesPerPrimitive * Segment.VertexBufferStride
291       Выходит из ближайшего цикла или switch — break;
292     Ветка RTGT_Procedural
293       Вызывает checkf(Segment.VertexBufferStride >= (2 * sizeof(FVector3f)), TEXT("Procedural geometry vertex buffer must contain at least 2xFloat3 that defines 3D bounding boxes of primitives."))
294       Вызывает checkf(Segment.VertexBufferStride % 8 == 0, TEXT("Procedural geometry vertex buffer stride must be a multiple of 8."))
296       Записывает в SegmentGeometry.geometryType значение VK_GEOMETRY_TYPE_AABBS_KHR
298       Записывает в SegmentGeometry.geometry.aabbs.sType значение VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR
299       Записывает в SegmentGeometry.geometry.aabbs.data значение VertexBufferDeviceAddress
300       Записывает в SegmentGeometry.geometry.aabbs.stride значение Segment.VertexBufferStride
302       Выходит из ближайшего цикла или switch — break;
304     Ветка RTGT_LinearSweptSpheres
306       Вызывает check(IndexStrideInBytes == 4)
307       Вызывает check(IndexBufferRHI != nullptr)
310       Записывает в PrimitiveOffset значение Segment.FirstPrimitive * 2 * IndexStrideInBytes
312       Записывает в LSSSegmentGeometry.indexType значение VK_INDEX_TYPE_UINT32
313       Записывает в LSSSegmentGeometry.indexData значение IndexBufferDeviceAddress
314       Записывает в LSSSegmentGeometry.indexStride значение sizeof(uint32)
315       Записывает в LSSSegmentGeometry.indexingMode значение VkRayTracingLssIndexingModeNV::VK_RAY_TRACING_LSS_INDEXING_MODE_LIST_NV
317       Записывает в LSSSegmentGeometry.vertexData значение VertexBufferDeviceAddress
318       Записывает в LSSSegmentGeometry.vertexFormat значение VkFormat::VK_FORMAT_R32G32B32_SFLOAT
319       Записывает в LSSSegmentGeometry.vertexStride значение 4 * sizeof(float)
321       Записывает в LSSSegmentGeometry.radiusData значение {.deviceAddress = VertexBufferDeviceAddress.deviceAddress + 3 * sizeof(float)}
322       Записывает в LSSSegmentGeometry.radiusFormat значение VkFormat::VK_FORMAT_R32_SFLOAT
323       Записывает в LSSSegmentGeometry.radiusStride значение 4 * sizeof(float)
325       Записывает в LSSSegmentGeometry.endCapsMode значение VkRayTracingLssPrimitiveEndCapsModeNV::VK_RAY_TRACING_LSS_PRIMITIVE_END_CAPS_MODE_NONE_NV
327       Вызывает BuildData.LSSSegments.Add(LSSSegmentGeometry)
329       Записывает в SegmentGeometry.pNext значение &BuildData.LSSSegments[SegmentIndex]
330       Записывает в SegmentGeometry.geometryType значение VkGeometryTypeKHR::VK_GEOMETRY_TYPE_LINEAR_SWEPT_SPHERES_NV
332       Выходит из ближайшего цикла или switch — break;
333     Ветка default
334       Вызывает checkf(false, TEXT("Unexpected ray tracing geometry type"))
335       Выходит из ближайшего цикла или switch — break;
338   Вызывает BuildData.Segments.Add(SegmentGeometry)
340   Объявляет — VkAccelerationStructureBuildRangeInfoKHR RangeInfo = {};
341   Записывает в RangeInfo.firstVertex значение 0
344   Записывает в RangeInfo.primitiveCount значение (Segment.bEnabled) ? Segment.NumPrimitives : 0
345   Записывает в RangeInfo.primitiveOffset значение PrimitiveOffset
346   Записывает в RangeInfo.transformOffset значение 0
348   Вызывает BuildData.Ranges.Add(RangeInfo)
350   Вызывает PrimitiveCounts.Add(Segment.NumPrimitives)
353 Записывает в BuildData.GeometryInfo.type значение VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR
354 Записывает в BuildData.GeometryInfo.flags значение (EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::FastBuild)) ? VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR : VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR
357 Если (EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
359   Обновляет BuildData.GeometryInfo.flags операцией |= с VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR
361 Если (EnumHasAnyFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction))
363   Обновляет BuildData.GeometryInfo.flags операцией |= с VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR
365 Ветка препроцессора — #if VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH
366   Обновляет BuildData.GeometryInfo.flags операцией |= с VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_KHR
369 Записывает в BuildData.GeometryInfo.mode значение (BuildMode == EAccelerationStructureBuildMode::Build) ? VK_BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR : VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR
370 Записывает в BuildData.GeometryInfo.geometryCount значение BuildData.Segments.Num()
371 Записывает в BuildData.GeometryInfo.pGeometries значение BuildData.Segments.GetData()
373 Вызывает VulkanDynamicAPI::vkGetAccelerationStructureBuildSizesKHR( Device, VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, &BuildData.GeometryInfo, PrimitiveCounts.GetData(), &BuildData.SizesInfo)
```

<a id="sym-1599772"></a>

## FVulkanRayTracingGeometry::FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 401 · function

```
FVulkanRayTracingGeometry::FVulkanRayTracingGeometry(ENoInit)
```

AST · строки 401–402

```
402 Пустое тело функции.
```

<a id="sym-1599773"></a>

## FVulkanRayTracingGeometry::FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 404 · function

```
FVulkanRayTracingGeometry::FVulkanRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & InInitializer,FVulkanDevice * InDevice)
```

AST · строки 404–469

```
405 Инициализирует — : FRHIRayTracingGeometry(InInitializer), Device(InDevice)
407 Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingAllocatedBLAS)
409 Записывает в DebugName значение !Initializer.DebugName.IsNone() ? Initializer.DebugName : FDebugName(FName("BLAS"))
410 Записывает в OwnerName значение Initializer.OwnerName
412 Объявляет — uint32 IndexBufferStride = 0;
413 Если (Initializer.IndexBuffer)
416   Записывает в IndexBufferStride значение Initializer.IndexBuffer->GetSize() > 0 ? Initializer.IndexBuffer->GetStride() : 4
421 Вызывает checkf(!Initializer.IndexBuffer || (IndexBufferStride == 2 || IndexBufferStride == 4), TEXT("Index buffer must be 16 or 32 bit if in use."))
423 Записывает в SizeInfo значение RHICalcRayTracingGeometrySize(Initializer)
428 Если (Initializer.Type == ERayTracingGeometryInitializerType::StreamingDestination)
430   Завершает вызов без значения
433 Объявляет — FString DebugNameString = Initializer.DebugName.ToString();
435 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(*DebugNameString, SizeInfo.ResultSize, 0, EBufferUsageFlags::AccelerationStructure) .SetInitialState(ERHIAccess::BVHWrite);
439 Записывает в AccelerationStructureBuffer значение ResourceCast(RHICmdList.CreateBuffer(CreateDesc).GetReference())
441 Объявляет — VkDevice NativeDevice = Device->GetHandle();
443 Объявляет — VkAccelerationStructureCreateInfoKHR CreateInfo;
444 Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR)
445 Записывает в CreateInfo.buffer значение AccelerationStructureBuffer->GetHandle()
446 Записывает в CreateInfo.offset значение AccelerationStructureBuffer->GetOffset()
447 Записывает в CreateInfo.size значение SizeInfo.ResultSize
448 Записывает в CreateInfo.type значение VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR
449 Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkCreateAccelerationStructureKHR(NativeDevice, &CreateInfo, VULKAN_CPU_ALLOCATOR, &Handle))
450 Вызывает VULKAN_SET_DEBUG_NAME(*Device, VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR, Handle, TEXT("%s"), *DebugName.ToString())
452 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, SizeInfo.ResultSize)
453 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingBLASMemory, SizeInfo.ResultSize)
454 Если (Initializer.bAllowUpdate)
456   Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingDynamicBLASMemory, SizeInfo.ResultSize)
458 Иначе
460   Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingStaticBLASMemory, SizeInfo.ResultSize)
463 Объявляет — VkAccelerationStructureDeviceAddressInfoKHR DeviceAddressInfo;
464 Вызывает ZeroVulkanStruct(DeviceAddressInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR)
465 Записывает в DeviceAddressInfo.accelerationStructure значение Handle
466 Записывает в Address значение VulkanDynamicAPI::vkGetAccelerationStructureDeviceAddressKHR(NativeDevice, &DeviceAddressInfo)
468 Вызывает INC_DWORD_STAT_BY(STAT_VulkanRayTracingTrianglesBLAS, Initializer.TotalPrimitiveCount)
```

<a id="sym-1599774"></a>

## FVulkanRayTracingGeometry::~FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 471 · function

```
FVulkanRayTracingGeometry::~FVulkanRayTracingGeometry()
```

AST · строки 471–496

```
473 Вызывает ReleaseBindlessHandles()
475 Вызывает DEC_DWORD_STAT(STAT_VulkanRayTracingAllocatedBLAS)
476 Вызывает DEC_DWORD_STAT_BY(STAT_VulkanRayTracingTrianglesBLAS, Initializer.TotalPrimitiveCount)
477 Если (Handle != VK_NULL_HANDLE)
479   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
480   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingBLASMemory, AccelerationStructureBuffer->GetSize())
482   Объявляет — ERayTracingAccelerationStructureFlags BuildFlags = GetRayTracingAccelerationStructureBuildFlags(Initializer);
483   Если (EnumHasAllFlags(BuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
485     Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingDynamicBLASMemory, AccelerationStructureBuffer->GetSize())
487   Иначе
489     Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingStaticBLASMemory, AccelerationStructureBuffer->GetSize())
492   Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::AccelerationStructure, Handle)
495 Вызывает RemoveCompactionRequest()
```

<a id="sym-1599775"></a>

## FVulkanRayTracingGeometry::Swap

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 498 · function

```
void FVulkanRayTracingGeometry::Swap(FVulkanRayTracingGeometry & Other)
```

AST · строки 498–509

```
500 Вызывает ::Swap(Handle, Other.Handle)
501 Вызывает ::Swap(Address, Other.Address)
502 Вызывает ::Swap(AccelerationStructureCompactedSize, Other.AccelerationStructureCompactedSize)
504 Записывает в AccelerationStructureBuffer значение Other.AccelerationStructureBuffer
506 Записывает в Initializer значение Other.Initializer
```

<a id="sym-1599776"></a>

## FVulkanRayTracingGeometry::RemoveCompactionRequest

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 511 · function

```
void FVulkanRayTracingGeometry::RemoveCompactionRequest()
```

AST · строки 511–520

```
513 Если (bHasPendingCompactionRequests)
515   Вызывает check(AccelerationStructureBuffer)
516   Объявляет — bool bRequestFound = Device->GetRayTracingCompactionRequestHandler()->ReleaseRequest(this);
517   Вызывает check(bRequestFound)
518   Записывает в bHasPendingCompactionRequests значение false
```

<a id="sym-1599777"></a>

## FVulkanRayTracingGeometry::CompactAccelerationStructure

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 522 · function

```
void FVulkanRayTracingGeometry::CompactAccelerationStructure(FVulkanCommandBuffer & CmdBuffer,uint64 InSizeAfterCompaction)
```

AST · строки 522–580

```
524 Вызывает check(bHasPendingCompactionRequests)
525 Записывает в bHasPendingCompactionRequests значение false
527 Вызывает ensureMsgf(InSizeAfterCompaction > 0, TEXT("Compacted acceleration structure size is expected to be non-zero. This error suggests that GPU readback synchronization is broken."))
528 Если (InSizeAfterCompaction == 0)
530   Завершает вызов без значения
533 Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
534 Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingBLASMemory, AccelerationStructureBuffer->GetSize())
535 Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingStaticBLASMemory, AccelerationStructureBuffer->GetSize())
538 Объявляет — TRefCountPtr<FVulkanBuffer> OldAccelerationStructure = AccelerationStructureBuffer;
539 Объявляет — VkAccelerationStructureKHR OldHandle = Handle;
541 Объявляет — const FString DebugNameString = Initializer.DebugName.ToString();
542 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(*DebugNameString, InSizeAfterCompaction, 0, BUF_AccelerationStructure) .SetInitialState(ERHIAccess::BVHWrite);
546 Записывает в AccelerationStructureBuffer значение new FVulkanBuffer(*Device, CreateDesc)
548 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
549 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingBLASMemory, AccelerationStructureBuffer->GetSize())
550 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingStaticBLASMemory, AccelerationStructureBuffer->GetSize())
552 Объявляет — VkDevice NativeDevice = Device->GetHandle();
554 Объявляет — VkAccelerationStructureCreateInfoKHR CreateInfo;
555 Вызывает ZeroVulkanStruct(CreateInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR)
556 Записывает в CreateInfo.buffer значение AccelerationStructureBuffer->GetHandle()
557 Записывает в CreateInfo.offset значение AccelerationStructureBuffer->GetOffset()
558 Записывает в CreateInfo.size значение InSizeAfterCompaction
559 Записывает в CreateInfo.type значение VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR
560 Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkCreateAccelerationStructureKHR(NativeDevice, &CreateInfo, VULKAN_CPU_ALLOCATOR, &Handle))
561 Вызывает VULKAN_SET_DEBUG_NAME(*Device, VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR, Handle, TEXT("%s (compact)"), *DebugName.ToString())
562 Объявляет — VkAccelerationStructureDeviceAddressInfoKHR DeviceAddressInfo;
563 Вызывает ZeroVulkanStruct(DeviceAddressInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR)
564 Записывает в DeviceAddressInfo.accelerationStructure значение Handle
565 Записывает в Address значение VulkanDynamicAPI::vkGetAccelerationStructureDeviceAddressKHR(NativeDevice, &DeviceAddressInfo)
568 Вызывает AddAccelerationStructureBuildBarrier(CmdBuffer.GetHandle())
570 Объявляет — VkCopyAccelerationStructureInfoKHR CopyInfo;
571 Вызывает ZeroVulkanStruct(CopyInfo, VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR)
572 Записывает в CopyInfo.src значение OldHandle
573 Записывает в CopyInfo.dst значение Handle
574 Записывает в CopyInfo.mode значение VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR
575 Вызывает VulkanDynamicAPI::vkCmdCopyAccelerationStructureKHR(CmdBuffer.GetHandle(), &CopyInfo)
577 Записывает в AccelerationStructureCompactedSize значение InSizeAfterCompaction
579 Вызывает Device->GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::AccelerationStructure, OldHandle)
```

<a id="sym-1599778"></a>

## FVulkanRayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 583 · function

```
void FVulkanRayTracingGeometry::SetupHitGroupSystemParameters()
```

AST · строки 583–626

```
585 Объявляет — const bool bIsTriangles = (Initializer.GeometryType == RTGT_Triangles);
587 Объявляет — FVulkanBindlessDescriptorManager* BindlessDescriptorManager = Device->GetBindlessDescriptorManager();
588 Объявляет — auto GetBindlessHandle = [BindlessDescriptorManager](FVulkanBuffer* Buffer, uint32 ExtraOffset) { if (Buffer) { FRHIDescriptorHandle BindlessHandle = BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::BufferUAV); check(ExtraOffset < Buffer->GetCurrentSize()); BindlessDescriptorManager->UpdateDescriptor({}, BindlessHandle, Buffer->GetHandle(), Buffer->GetOffset() + ExtraOffset, Buffer->GetCurrentSize() - ExtraOffset, true); return BindlessHandle; } return FRHIDescriptorHandle(); };
600 Вызывает ReleaseBindlessHandles()
602 Вызывает HitGroupSystemParameters.Reset(Initializer.Segments.Num())
604 Объявляет — FVulkanBuffer* IndexBuffer = ResourceCast(Initializer.IndexBuffer.GetReference());
605 Объявляет — const uint32 IndexStride = IndexBuffer ? IndexBuffer->GetStride() : 0;
606 Записывает в HitGroupSystemIndexView значение GetBindlessHandle(IndexBuffer, 0)
608 Перебор — for (const FRayTracingGeometrySegment& Segment : Initializer.Segments)
610   Объявляет — FVulkanBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
611   Объявляет — const FRHIDescriptorHandle VBHandle = GetBindlessHandle(VertexBuffer, Segment.VertexBufferOffset);
612   Вызывает HitGroupSystemVertexViews.Add(VBHandle)
615   Объявляет — FVulkanHitGroupSystemParameters& SystemParameters = HitGroupSystemParameters.AddZeroed_GetRef();
616   Вызывает SystemParameters.RootConstants.SetVertexAndIndexStride(Segment.VertexBufferStride, IndexStride)
617   Записывает в SystemParameters.BindlessHitGroupSystemVertexBuffer значение VBHandle.GetIndex()
619   Если (bIsTriangles && (IndexBuffer != nullptr))
621     Записывает в SystemParameters.BindlessHitGroupSystemIndexBuffer значение HitGroupSystemIndexView.GetIndex()
622     Записывает в SystemParameters.RootConstants.IndexBufferOffsetInBytes значение Initializer.IndexBufferOffset + IndexStride * Segment.FirstPrimitive * FVulkanRayTracingGeometry::IndicesPerPrimitive
623     Записывает в SystemParameters.RootConstants.FirstPrimitive значение Segment.FirstPrimitive
```

<a id="sym-1599779"></a>

## FVulkanRayTracingGeometry::SetupHitGroupSystemParameters::__anon5d38f63b0402

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 589 · function

```
FVulkanRayTracingGeometry::SetupHitGroupSystemParameters::__anon5d38f63b0402(FVulkanBuffer* Buffer, uint32 ExtraOffset)
```

Лямбда AST · строки 589–598

```
588 Захват лямбды — [BindlessDescriptorManager]
590 Если (Buffer)
592   Объявляет — FRHIDescriptorHandle BindlessHandle = BindlessDescriptorManager->AllocateDescriptor(ERHIDescriptorType::BufferUAV);
593   Вызывает check(ExtraOffset < Buffer->GetCurrentSize())
594   Вызывает BindlessDescriptorManager->UpdateDescriptor({}, BindlessHandle, Buffer->GetHandle(), Buffer->GetOffset() + ExtraOffset, Buffer->GetCurrentSize() - ExtraOffset, true)
595   Возвращает BindlessHandle
597 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1599780"></a>

## FVulkanRayTracingGeometry::ReleaseBindlessHandles

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 628 · function

```
void FVulkanRayTracingGeometry::ReleaseBindlessHandles()
```

AST · строки 628–641

```
630 Перебор — for (FRHIDescriptorHandle BindlesHandle : HitGroupSystemVertexViews)
632   Вызывает Device->GetDeferredDeletionQueue().EnqueueBindlessHandle(BindlesHandle)
634 Вызывает HitGroupSystemVertexViews.Reset(Initializer.Segments.Num())
636 Если (HitGroupSystemIndexView.IsValid())
638   Вызывает Device->GetDeferredDeletionQueue().EnqueueBindlessHandle(HitGroupSystemIndexView)
639   Записывает в HitGroupSystemIndexView значение FRHIDescriptorHandle()
```

<a id="sym-1599781"></a>

## FVulkanRayTracingGeometry::SetupInlineGeometryParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 643 · function

```
void FVulkanRayTracingGeometry::SetupInlineGeometryParameters(uint32 GeometrySegmentIndex,FVulkanRayTracingGeometryParameters & Parameters) const
```

AST · строки 643–670

```
645 Объявляет — const FRayTracingGeometryInitializer& GeometryInitializer = GetInitializer();
646 Объявляет — const FVulkanBuffer* IndexBuffer = ResourceCast(GeometryInitializer.IndexBuffer.GetReference());
648 Объявляет — const uint32 IndexStride = IndexBuffer ? IndexBuffer->GetStride() : 0;
649 Объявляет — const uint32 IndexOffsetInBytes = GeometryInitializer.IndexBufferOffset;
650 Объявляет — const VkDeviceAddress IndexBufferAddress = IndexBuffer ? IndexBuffer->GetDeviceAddress() : VkDeviceAddress(0);
652 Объявляет — const FRayTracingGeometrySegment& Segment = GeometryInitializer.Segments[GeometrySegmentIndex];
654 Объявляет — const FVulkanBuffer* VertexBuffer = ResourceCast(Segment.VertexBuffer.GetReference());
655 Вызывает checkf(VertexBuffer, TEXT("All ray tracing geometry segments must have a valid vertex buffer"))
656 Объявляет — const VkDeviceAddress VertexBufferAddress = VertexBuffer->GetDeviceAddress();
658 Записывает в Parameters.Config.IndexStride значение IndexStride
659 Записывает в Parameters.Config.VertexStride значение Segment.VertexBufferStride
660 Если (IndexStride)
662   Записывает в Parameters.IndexBufferOffsetInBytes значение IndexOffsetInBytes + IndexStride * Segment.FirstPrimitive * 3
663   Записывает в Parameters.IndexBuffer значение static_cast<uint64>(IndexBufferAddress)
665 Иначе
667   Записывает в Parameters.IndexBuffer значение 0
669 Записывает в Parameters.VertexBuffer значение static_cast<uint64>(VertexBufferAddress) + Segment.VertexBufferOffset
```

<a id="sym-1599782"></a>

## GetTLASBuildData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 672 · function

```
void GetTLASBuildData(const VkDevice Device,const uint32 NumInstances,const VkDeviceAddress InstanceBufferAddress,ERayTracingAccelerationStructureFlags BuildFlags,EAccelerationStructureBuildMode BuildMode,FVkRtTLASBuildData & BuildData)
```

AST · строки 672–700

```
680 Объявляет — VkDeviceOrHostAddressConstKHR InstanceBufferDeviceAddress = {};
681 Записывает в InstanceBufferDeviceAddress.deviceAddress значение InstanceBufferAddress
683 Записывает в BuildData.Geometry.geometryType значение VK_GEOMETRY_TYPE_INSTANCES_KHR
684 Записывает в BuildData.Geometry.geometry.instances.sType значение VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR
685 Записывает в BuildData.Geometry.geometry.instances.arrayOfPointers значение VK_FALSE
686 Записывает в BuildData.Geometry.geometry.instances.data значение InstanceBufferDeviceAddress
688 Записывает в BuildData.GeometryInfo.type значение VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR
689 Записывает в BuildData.GeometryInfo.mode значение BuildMode == EAccelerationStructureBuildMode::Build ? VK_BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR : VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR
690 Записывает в BuildData.GeometryInfo.flags значение TranslateRayTracingAccelerationStructureFlags(BuildFlags)
691 Записывает в BuildData.GeometryInfo.geometryCount значение 1
692 Записывает в BuildData.GeometryInfo.pGeometries значение &BuildData.Geometry
694 Вызывает VulkanDynamicAPI::vkGetAccelerationStructureBuildSizesKHR( Device, VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR, &BuildData.GeometryInfo, &NumInstances, &BuildData.SizesInfo)
```

<a id="sym-1599783"></a>

## FVulkanRayTracingScene::FVulkanRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 702 · function

```
FVulkanRayTracingScene::FVulkanRayTracingScene(FRayTracingSceneInitializer InInitializer,FVulkanDevice & InDevice)
```

AST · строки 702–709

```
703 Инициализирует — : Device(InDevice) , Initializer(MoveTemp(InInitializer))
706 Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingAllocatedTLAS)
708 Записывает в SizeInfo значение RHICalcRayTracingSceneSize(Initializer)
```

<a id="sym-1599784"></a>

## FVulkanRayTracingScene::~FVulkanRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 711 · function

```
FVulkanRayTracingScene::~FVulkanRayTracingScene()
```

AST · строки 711–719

```
713 Если (AccelerationStructureBuffer)
715   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
716   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingTLASMemory, AccelerationStructureBuffer->GetSize())
718 Вызывает DEC_DWORD_STAT(STAT_VulkanRayTracingAllocatedTLAS)
```

<a id="sym-1599785"></a>

## FVulkanRayTracingScene::BindBuffer

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 721 · function

```
void FVulkanRayTracingScene::BindBuffer(FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

AST · строки 721–760

```
723 Вызывает check(IsInRHIThread() || !IsRunningRHIInSeparateThread())
725 Вызывает check(SizeInfo.ResultSize + InBufferOffset <= InBuffer->GetSize())
727 Если (AccelerationStructureBuffer)
729   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
730   Вызывает DEC_MEMORY_STAT_BY(STAT_VulkanRayTracingTLASMemory, AccelerationStructureBuffer->GetSize())
733 Записывает в AccelerationStructureBuffer значение ResourceCast(InBuffer)
735 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingUsedVideoMemory, AccelerationStructureBuffer->GetSize())
736 Вызывает INC_MEMORY_STAT_BY(STAT_VulkanRayTracingTLASMemory, AccelerationStructureBuffer->GetSize())
739 Вызывает check(InBufferOffset % GRHIRayTracingAccelerationStructureAlignment == 0)
741 Записывает в View значение MakeUnique<FVulkanView>(Device, ERHIDescriptorType::AccelerationStructure)
742 Вызывает View->InitAsAccelerationStructureView( {}, AccelerationStructureBuffer , InBufferOffset //, SizeInfo.ResultSize // TODO: Using whole remaining size instead of SizeInfo.ResultSize reintroduces a validation error but use of SizeInfo.ResultSize broke RT on Adreno. , InBuffer->GetSize() - InBufferOffset )
751 Ветка препроцессора — #if VULKAN_USE_DEBUG_NAMES
752   Если (const VkAccelerationStructureKHR NativeAccelerationStructureHandle = View->GetAccelerationStructureView().Handle)
754     Объявляет — FString DebugNameString = Initializer.DebugName.ToString();
755     Записывает в DebugNameString значение (DebugNameString.IsEmpty()) ? TEXT("TLAS") : DebugNameString
756     Вызывает VULKAN_SET_DEBUG_NAME(Device, VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR, NativeAccelerationStructureHandle, TEXT("%s"), *DebugNameString)
```

<a id="sym-1599786"></a>

## BuildAccelerationStructure

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 762 · function

```
void BuildAccelerationStructure(FVulkanCommandListContext & CommandContext,FVulkanRayTracingScene & Scene,FVulkanBuffer * InScratchBuffer,uint32 InScratchOffset,FVulkanBuffer * InInstanceBuffer,uint32 InInstanceOffset,uint32 NumInstances,EAccelerationStructureBuildMode BuildMode)
```

AST · строки 762–857

```
770 Вызывает check(InInstanceBuffer != nullptr)
771 Вызывает checkf(NumInstances <= Scene.Initializer.MaxNumInstances, TEXT("NumInstances must be less or equal to MaxNumInstances"))
773 Вызывает checkf(Scene.AccelerationStructureBuffer.IsValid(), TEXT("A buffer must be bound to the ray tracing scene before it can be built."))
774 Вызывает checkf(Scene.View.IsValid(), TEXT("A buffer must be bound to the ray tracing scene before it can be built."))
776 Объявляет — const bool bIsUpdate = BuildMode == EAccelerationStructureBuildMode::Update;
778 Если (bIsUpdate)
780   Вызывает checkf(NumInstances == Scene.NumInstances, TEXT("Number of instances used to update TLAS must match the number used to build."))
782 Иначе
784   Записывает в Scene.NumInstances значение NumInstances
787 Объявляет — FBufferRHIRef ScratchBuffer;
789 Объявляет — TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> RHICmdList(&CommandContext);
791 Если (InScratchBuffer == nullptr)
793   Объявляет — const uint64 ScratchBufferSize = bIsUpdate ? Scene.SizeInfo.UpdateScratchSize : Scene.SizeInfo.BuildScratchSize;
795   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("BuildScratchTLAS"), ScratchBufferSize, 0) .AddUsage(EBufferUsageFlags::RayTracingScratch) .SetInitialState(ERHIAccess::UAVCompute);
800   Записывает в ScratchBuffer значение RHICmdList.CreateBuffer(CreateDesc)
801   Записывает в InScratchBuffer значение ResourceCast(ScratchBuffer.GetReference())
802   Записывает в InScratchOffset значение 0
806 Если (bIsUpdate)
808   Вызывает checkf(InScratchBuffer, TEXT("TLAS update requires scratch buffer of at least %lld bytes."), Scene.SizeInfo.UpdateScratchSize)
810 Иначе
812   Вызывает checkf(InScratchBuffer, TEXT("TLAS build requires scratch buffer of at least %lld bytes."), Scene.SizeInfo.BuildScratchSize)
815 Объявляет — FVkRtTLASBuildData BuildData;
817 Объявляет — VkAccelerationStructureBuildRangeInfoKHR BuildRangeInfo;
818 Объявляет — VkAccelerationStructureBuildRangeInfoKHR* pBuildRangeInfos;
820 Объявляет — const VkDeviceAddress InstanceBufferAddress = InInstanceBuffer->GetDeviceAddress() + InInstanceOffset;
823 Вызывает GetTLASBuildData(Scene.Device.GetHandle(), NumInstances, InstanceBufferAddress, Scene.Initializer.BuildFlags, BuildMode, BuildData)
825 Записывает в BuildData.GeometryInfo.dstAccelerationStructure значение Scene.View->GetAccelerationStructureView().Handle
826 Записывает в BuildData.GeometryInfo.srcAccelerationStructure значение bIsUpdate ? Scene.View->GetAccelerationStructureView().Handle : nullptr
827 Записывает в BuildData.GeometryInfo.scratchData.deviceAddress значение InScratchBuffer->GetDeviceAddress() + InScratchOffset
829 Записывает в BuildRangeInfo.primitiveCount значение NumInstances
830 Записывает в BuildRangeInfo.primitiveOffset значение 0
831 Записывает в BuildRangeInfo.transformOffset значение 0
832 Записывает в BuildRangeInfo.firstVertex значение 0
834 Записывает в pBuildRangeInfos значение &BuildRangeInfo
836 Если (bIsUpdate)
838   Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingUpdatedTLAS)
840 Иначе
842   Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingBuiltTLAS)
846 Объявляет — FVulkanCommandBuffer* const CmdBuffer = CommandContext.GetActiveCmdBuffer();
849 Вызывает AddAccelerationStructureBuildBarrier(CmdBuffer->GetHandle())
851 Вызывает VulkanDynamicAPI::vkCmdBuildAccelerationStructuresKHR(CmdBuffer->GetHandle(), 1, &BuildData.GeometryInfo, &pBuildRangeInfos)
854 Вызывает AddAccelerationStructureBuildBarrier(CmdBuffer->GetHandle())
856 Записывает в Scene.bBuilt значение true
```

<a id="sym-1599787"></a>

## FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 859 · function

```
FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,const FRayTracingShaderBindingTableInitializer & InInitializer)
```

AST · строки 859–901

```
860 Инициализирует — : FRHIShaderBindingTable(InInitializer) , Device(InDevice) , ShaderBindingMode(InInitializer.ShaderBindingMode) , HitGroupIndexingMode(InInitializer.HitGroupIndexingMode) , HandleSize(Device.GetOptionalExtensionProperties().RayTracingPipelineProps.shaderGroupHandleSize) , HandleSizeAligned(Align(HandleSize, Device.GetOptionalExtensionProperties().RayTracingPipelineProps.shaderGroupHandleAlignment))
867 Вызывает check(ShaderBindingMode != ERayTracingShaderBindingMode::Disabled)
869 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
871   Объявляет — auto InitAlloc = [HandleSizeAligned = HandleSizeAligned](FVulkanShaderTableAllocation& Alloc, uint32 InHandleCount, bool InUseLocalRecord) { Alloc.HandleCount = InHandleCount; Alloc.bUseLocalRecord = InUseLocalRecord; if (Alloc.HandleCount > 0) { Alloc.Region.stride = (Alloc.HandleCount > 1) ? (uint32)GVulkanRayTracingMaxShaderGroupStride : 0; Alloc.Region.size = Alloc.HandleCount * (uint32)GVulkanRayTracingMaxShaderGroupStride; // Host buffer Alloc.HostBuffer.SetNumZeroed(Alloc.Region.size); } };
886   Вызывает InitAlloc(Miss, Initializer.NumMissShaderSlots, true)
887   Вызывает InitAlloc(Callable, Initializer.NumCallableShaderSlots, true)
889   Объявляет — uint32 NumHitGroupRecords = HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow ? Initializer.NumGeometrySegments * Initializer.NumShaderSlotsPerGeometrySegment : 1;
890   Вызывает InitAlloc(HitGroup, NumHitGroupRecords, true)
893 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline) && Initializer.NumGeometrySegments > 0)
896   Вызывает check(HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow)
898   Объявляет — const uint32 ParameterBufferSize = Initializer.NumGeometrySegments * sizeof(FVulkanRayTracingGeometryParameters);
899   Вызывает InlineGeometryParameterData.SetNumUninitialized(ParameterBufferSize)
```

<a id="sym-1599788"></a>

## FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable::__anon5d38f63b0502

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 872 · function

```
FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable::__anon5d38f63b0502(FVulkanShaderTableAllocation& Alloc, uint32 InHandleCount, bool InUseLocalRecord)
```

Лямбда AST · строки 872–884

```
871 Захват лямбды — [HandleSizeAligned = HandleSizeAligned]
873 Записывает в Alloc.HandleCount значение InHandleCount
874 Записывает в Alloc.bUseLocalRecord значение InUseLocalRecord
876 Если (Alloc.HandleCount > 0)
878   Записывает в Alloc.Region.stride значение (Alloc.HandleCount > 1) ? (uint32)GVulkanRayTracingMaxShaderGroupStride : 0
879   Записывает в Alloc.Region.size значение Alloc.HandleCount * (uint32)GVulkanRayTracingMaxShaderGroupStride
882   Вызывает Alloc.HostBuffer.SetNumZeroed(Alloc.Region.size)
```

<a id="sym-1599789"></a>

## FVulkanRayTracingShaderTable::~FVulkanRayTracingShaderTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 903 · function

```
FVulkanRayTracingShaderTable::~FVulkanRayTracingShaderTable()
```

Передаёт управление ReleaseLocalBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 903–906

```
905 Вызывает ReleaseLocalBuffers()
```

<a id="sym-1599790"></a>

## FVulkanRayTracingShaderTable::ReleaseLocalBuffers

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 908 · function

```
void FVulkanRayTracingShaderTable::ReleaseLocalBuffers()
```

AST · строки 908–913

```
910 Вызывает ReleaseLocalBuffer(Device, Miss)
911 Вызывает ReleaseLocalBuffer(Device, HitGroup)
912 Вызывает ReleaseLocalBuffer(Device, Callable)
```

<a id="sym-1599791"></a>

## FVulkanRayTracingShaderTable::ReleaseLocalBuffer

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 915 · function

```
void FVulkanRayTracingShaderTable::ReleaseLocalBuffer(FVulkanDevice & Device,FVulkanShaderTableAllocation & Alloc)
```

AST · строки 915–929

```
917 Если (Alloc.LocalBuffer != VK_NULL_HANDLE)
919   Вызывает Device.GetDeferredDeletionQueue().EnqueueResource(VulkanRHI::FDeferredDeletionQueue2::EType::Buffer, Alloc.LocalBuffer)
920   Записывает в Alloc.LocalBuffer значение VK_NULL_HANDLE
923 Если (Alloc.LocalAllocation.IsValid())
925   Вызывает Device.GetMemoryManager().FreeVulkanAllocation(Alloc.LocalAllocation)
928 Записывает в Alloc.Region.deviceAddress значение 0
```

<a id="sym-1599792"></a>

## FVulkanRayTracingShaderTable::GetAlloc

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 931 · function

```
FVulkanRayTracingShaderTable::FVulkanShaderTableAllocation & FVulkanRayTracingShaderTable::GetAlloc(EShaderFrequency Frequency)
```

Границы Ctags · строки 931–950

```
933 Выбор ветви — switch (Frequency)
935   Ветка SF_RayMiss
935     Возвращает Miss
936   Ветка SF_RayHitGroup
936     Возвращает HitGroup
937   Ветка SF_RayCallable
937     Возвращает Callable
939   Ветка SF_RayGen
940     Вызывает checkf(false, TEXT("RayGen have not ShaderTable allocation."))
941     Выходит из ближайшего цикла или switch — break;
943   Ветка default
944     Вызывает checkf(false, TEXT("Only usable with RayTracing shaders."))
945     Выходит из ближайшего цикла или switch — break;
948 Объявляет — static FVulkanShaderTableAllocation EmptyAlloc;
949 Возвращает EmptyAlloc
```

<a id="sym-1599793"></a>

## FVulkanRayTracingShaderTable::GetRegion

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 952 · function

```
const VkStridedDeviceAddressRegionKHR * FVulkanRayTracingShaderTable::GetRegion(EShaderFrequency Frequency)
```

AST · строки 952–957

```
954 Объявляет — const FVulkanShaderTableAllocation& Alloc = GetAlloc(Frequency);
955 Вызывает check(!Alloc.bIsDirty)
956 Возвращает &Alloc.Region
```

<a id="sym-1599794"></a>

## FVulkanRayTracingShaderTable::SetSlot

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 959 · function

```
void FVulkanRayTracingShaderTable::SetSlot(EShaderFrequency Frequency,uint32 DstSlot,uint32 SrcHandleIndex,TConstArrayView<uint8> SrcHandleData)
```

AST · строки 959–965

```
961 Объявляет — FVulkanShaderTableAllocation& Alloc = GetAlloc(Frequency);
962 Вызывает checkf((DstSlot == 0) || (Alloc.Region.stride != 0), TEXT("Attempting to index a record in a region without stride"))
963 Вызывает FMemory::Memcpy(&Alloc.HostBuffer[DstSlot * Alloc.Region.stride], &SrcHandleData[SrcHandleIndex * HandleSize], HandleSize)
964 Записывает в Alloc.bIsDirty значение true
```

<a id="sym-1599795"></a>

## FVulkanRayTracingShaderTable::CommitRayGenShader

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 967 · function

```
VkStridedDeviceAddressRegionKHR FVulkanRayTracingShaderTable::CommitRayGenShader(FVulkanCommandListContext & Context,uint32 SrcHandleIndex,TConstArrayView<uint8> SrcHandleData)
```

AST · строки 967–979

```
969 Объявляет — VkStridedDeviceAddressRegionKHR RayGenRegion;
970 Объявляет — uint8* pMappedMemory = Device.GetTempBlockAllocator().Alloc(HandleSize, Context, &RayGenRegion);
972 Вызывает FMemory::Memcpy(pMappedMemory, &SrcHandleData[SrcHandleIndex * HandleSize], HandleSize)
974 Вызывает check(!Miss.bIsDirty)
975 Вызывает check(!HitGroup.bIsDirty)
976 Вызывает check(!Callable.bIsDirty)
978 Возвращает RayGenRegion
```

<a id="sym-1599796"></a>

## FVulkanRayTracingShaderTable::SetLocalShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 981 · function

```
void FVulkanRayTracingShaderTable::SetLocalShaderParameters(EShaderFrequency Frequency,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

AST · строки 981–994

```
983 Объявляет — FVulkanShaderTableAllocation& Alloc = GetAlloc(Frequency);
985 Вызывает checkfSlow(OffsetWithinRecord % 4 == 0, TEXT("SBT record parameters must be written on DWORD-aligned boundary"))
986 Вызывает checkfSlow(InDataSize % 4 == 0, TEXT("SBT record parameters must be DWORD-aligned"))
987 Вызывает checkf((OffsetWithinRecord + InDataSize) <= (Alloc.Region.stride ? Alloc.Region.stride : Alloc.Region.size), TEXT("SBT record write request is out of bounds"))
988 Вызывает checkf((RecordIndex == 0) || (Alloc.Region.stride != 0), TEXT("Attempting to index a record in a region without stride"))
990 Объявляет — const uint32 WriteOffset = HandleSizeAligned + (Alloc.Region.stride * RecordIndex) + OffsetWithinRecord;
991 Вызывает FMemory::Memcpy(&Alloc.HostBuffer[WriteOffset], InData, InDataSize)
993 Записывает в Alloc.bIsDirty значение true
```

<a id="sym-1599797"></a>

## FVulkanRayTracingShaderTable::SetInlineGeometryParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 996 · function

```
void FVulkanRayTracingShaderTable::SetInlineGeometryParameters(uint32 SegmentIndex,const void * InData,uint32 InDataSize)
```

AST · строки 996–1000

```
998 Объявляет — const uint32 WriteOffset = InDataSize * SegmentIndex;
999 Вызывает FMemory::Memcpy(&InlineGeometryParameterData[WriteOffset], InData, InDataSize)
```

<a id="sym-1599798"></a>

## FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1004 · function

```
FRHISizeAndStride FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH
```

AST · строки 1004–1008

```
1006 Вызывает check(InlineGeometryParameterData.Num() == 0)
1007 Возвращает FRHISizeAndStride{0,0}
```

<a id="sym-1599799"></a>

## FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1013 · function

```
FRHISizeAndStride FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride() const
```

Внешние ветви препроцессора по исходному тексту

```
#if VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH → #else
```

AST · строки 1013–1016

```
1015 Возвращает FRHISizeAndStride { (uint64)InlineGeometryParameterData.Num(), sizeof(FVulkanRayTracingGeometryParameters) }
```

<a id="sym-1599800"></a>

## FVulkanRayTracingShaderTable::Commit

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1020 · function

```
void FVulkanRayTracingShaderTable::Commit(FVulkanCommandListContext & Context,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 1020–1093

```
1022 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
1024 Объявляет — VkMemoryBarrier BarrierBefore = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_MEMORY_READ_BIT | VK_ACCESS_MEMORY_WRITE_BIT, VK_ACCESS_TRANSFER_READ_BIT | VK_ACCESS_TRANSFER_WRITE_BIT };
1025 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 1, &BarrierBefore, 0, nullptr, 0, nullptr)
1027 Объявляет — auto CommitBuffer = [&Device = Device, &Context](FVulkanShaderTableAllocation& Alloc) { if (Alloc.bIsDirty) { if (!Alloc.HostBuffer.IsEmpty()) { ReleaseLocalBuffer(Device, Alloc); const VkDevice DeviceHandle = Device.GetHandle(); const VkPhysicalDeviceRayTracingPipelinePropertiesKHR& RayTracingPipelineProps = Device.GetOptionalExtensionProperties().RayTracingPipelineProps; // Fetch staging buffer and fill it VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(Alloc.Region.size); FMemory::Memcpy(StagingBuffer->GetMappedPointer(), Alloc.HostBuffer.GetData(), Alloc.Region.size); // Alloc a new Local buffer { const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT; Alloc.LocalBuffer = Device.CreateBuffer(Alloc.Region.size, BufferUsageFlags); const VulkanRHI::EVulkanAllocationFlags AllocFlags = VulkanRHI::EVulkanAllocationFlags::AutoBind | VulkanRHI::EVulkanAllocationFlags::Dedicated; Device.GetMemoryManager().AllocateBufferMemory(Alloc.LocalAllocation, Alloc.LocalBuffer, AllocFlags, TEXT("LocalShaderTableAllocation"), RayTracingPipelineProps.shaderGroupBaseAlignment); VkBufferDeviceAddressInfoKHR DeviceAddressInfo; ZeroVulkanStruct(DeviceAddressInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO); DeviceAddressInfo.buffer = Alloc.LocalBuffer; Alloc.Region.deviceAddress = VulkanRHI::vkGetBufferDeviceAddressKHR(DeviceHandle, &DeviceAddressInfo); } VkBufferCopy RegionInfo; RegionInfo.srcOffset = 0; RegionInfo.dstOffset = 0; RegionInfo.size = Alloc.Region.size; VulkanRHI::vkCmdCopyBuffer(Context.GetCommandBuffer().GetHandle(), StagingBuffer->GetHandle(), Alloc.LocalBuffer, 1, &RegionInfo); Device.GetStagingManager().ReleaseBuffer(&Context, StagingBuffer); } else { checkSlow(Alloc.LocalBuffer == VK_NULL_HANDLE); } Alloc.bIsDirty = false; } };
1073 Вызывает CommitBuffer(Miss)
1074 Вызывает CommitBuffer(HitGroup)
1075 Вызывает CommitBuffer(Callable)
1077 Ветка препроцессора — #if !VULKAN_SUPPORTS_RAY_TRACING_POSITION_FETCH
1079   Если (InlineBindingDataBuffer)
1081     Объявляет — TRHICommandList_RecursiveHazardous<FVulkanCommandListContext> RHICmdList(&Context);
1083     Объявляет — const uint32 ParameterBufferSize = InlineGeometryParameterData.Num();
1084     Объявляет — FVulkanBuffer* VulkanBuffer = (FVulkanBuffer*)InlineBindingDataBuffer;
1085     Объявляет — void* MappedBuffer = VulkanBuffer->Lock(RHICmdList, RLM_WriteOnly, ParameterBufferSize, 0);
1086     Вызывает FMemory::Memcpy(MappedBuffer, InlineGeometryParameterData.GetData(), ParameterBufferSize)
1087     Вызывает VulkanBuffer->Unlock(RHICmdList)
1091 Объявляет — VkMemoryBarrier BarrierAfter = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_MEMORY_READ_BIT };
1092 Вызывает VulkanRHI::vkCmdPipelineBarrier(CommandBuffer.GetHandle(), VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR, 0, 1, &BarrierAfter, 0, nullptr, 0, nullptr)
```

<a id="sym-1599801"></a>

## FVulkanRayTracingShaderTable::Commit::__anon5d38f63b0602

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1028 · function

```
FVulkanRayTracingShaderTable::Commit::__anon5d38f63b0602(FVulkanShaderTableAllocation& Alloc)
```

Лямбда AST · строки 1028–1071

```
1027 Захват лямбды — [&Device = Device, &Context]
1029 Если (Alloc.bIsDirty)
1031   Если (!Alloc.HostBuffer.IsEmpty())
1033     Вызывает ReleaseLocalBuffer(Device, Alloc)
1035     Объявляет — const VkDevice DeviceHandle = Device.GetHandle();
1036     Объявляет — const VkPhysicalDeviceRayTracingPipelinePropertiesKHR& RayTracingPipelineProps = Device.GetOptionalExtensionProperties().RayTracingPipelineProps;
1039     Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device.GetStagingManager().AcquireBuffer(Alloc.Region.size);
1040     Вызывает FMemory::Memcpy(StagingBuffer->GetMappedPointer(), Alloc.HostBuffer.GetData(), Alloc.Region.size)
1044     Объявляет — const VkBufferUsageFlags BufferUsageFlags = VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR | VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT;
1045     Записывает в Alloc.LocalBuffer значение Device.CreateBuffer(Alloc.Region.size, BufferUsageFlags)
1047     Объявляет — const VulkanRHI::EVulkanAllocationFlags AllocFlags = VulkanRHI::EVulkanAllocationFlags::AutoBind | VulkanRHI::EVulkanAllocationFlags::Dedicated;
1048     Вызывает Device.GetMemoryManager().AllocateBufferMemory(Alloc.LocalAllocation, Alloc.LocalBuffer, AllocFlags, TEXT("LocalShaderTableAllocation"), RayTracingPipelineProps.shaderGroupBaseAlignment)
1050     Объявляет — VkBufferDeviceAddressInfoKHR DeviceAddressInfo;
1051     Вызывает ZeroVulkanStruct(DeviceAddressInfo, VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO)
1052     Записывает в DeviceAddressInfo.buffer значение Alloc.LocalBuffer
1053     Записывает в Alloc.Region.deviceAddress значение VulkanRHI::vkGetBufferDeviceAddressKHR(DeviceHandle, &DeviceAddressInfo)
1056     Объявляет — VkBufferCopy RegionInfo;
1057     Записывает в RegionInfo.srcOffset значение 0
1058     Записывает в RegionInfo.dstOffset значение 0
1059     Записывает в RegionInfo.size значение Alloc.Region.size
1060     Вызывает VulkanRHI::vkCmdCopyBuffer(Context.GetCommandBuffer().GetHandle(), StagingBuffer->GetHandle(), Alloc.LocalBuffer, 1, &RegionInfo)
1062     Вызывает Device.GetStagingManager().ReleaseBuffer(&Context, StagingBuffer)
1064   Иначе
1066     Вызывает checkSlow(Alloc.LocalBuffer == VK_NULL_HANDLE)
1069   Записывает в Alloc.bIsDirty значение false
```

<a id="sym-1599802"></a>

## FVulkanDynamicRHI::RHICalcRayTracingSceneSize

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1095 · function

```
FRayTracingAccelerationStructureSize FVulkanDynamicRHI::RHICalcRayTracingSceneSize(const FRayTracingSceneInitializer & Initializer)
```

AST · строки 1095–1107

```
1097 Объявляет — FVkRtTLASBuildData BuildData;
1098 Объявляет — const VkDeviceAddress InstanceBufferAddress = 0;
1099 Вызывает GetTLASBuildData(Device->GetHandle(), Initializer.MaxNumInstances, InstanceBufferAddress, Initializer.BuildFlags, EAccelerationStructureBuildMode::Build, BuildData)
1101 Объявляет — FRayTracingAccelerationStructureSize Result;
1102 Записывает в Result.ResultSize значение BuildData.SizesInfo.accelerationStructureSize
1103 Записывает в Result.BuildScratchSize значение BuildData.SizesInfo.buildScratchSize
1104 Записывает в Result.UpdateScratchSize значение BuildData.SizesInfo.updateScratchSize
1106 Возвращает Result
```

<a id="sym-1599803"></a>

## FVulkanDynamicRHI::RHICalcRayTracingGeometrySize

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1109 · function

```
FRayTracingAccelerationStructureSize FVulkanDynamicRHI::RHICalcRayTracingGeometrySize(const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 1109–1129

```
1111 Объявляет — FVkRtBLASBuildData BuildData;
1112 Вызывает GetBLASBuildData( Device->GetHandle(), MakeArrayView(Initializer.Segments), Initializer.GeometryType, Initializer.IndexBuffer, Initializer.IndexBufferOffset, GetRayTracingAccelerationStructureBuildFlags(Initializer), EAccelerationStructureBuildMode::Build, EBLASBuildDataUsage::Size, BuildData)
1123 Объявляет — FRayTracingAccelerationStructureSize Result;
1124 Записывает в Result.ResultSize значение Align(BuildData.SizesInfo.accelerationStructureSize, GRHIRayTracingAccelerationStructureAlignment)
1125 Записывает в Result.BuildScratchSize значение Align(BuildData.SizesInfo.buildScratchSize, GRHIRayTracingScratchBufferAlignment)
1126 Записывает в Result.UpdateScratchSize значение Align(BuildData.SizesInfo.updateScratchSize, GRHIRayTracingScratchBufferAlignment)
1128 Возвращает Result
```

<a id="sym-1599804"></a>

## FVulkanDynamicRHI::RHICreateRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1131 · function

```
FRayTracingSceneRHIRef FVulkanDynamicRHI::RHICreateRayTracingScene(FRayTracingSceneInitializer Initializer)
```

AST · строки 1131–1134

```
1133 Возвращает new FVulkanRayTracingScene(MoveTemp(Initializer), *Device)
```

<a id="sym-1599805"></a>

## FVulkanDynamicRHI::RHICreateRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1136 · function

```
FRayTracingGeometryRHIRef FVulkanDynamicRHI::RHICreateRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer)
```

AST · строки 1136–1139

```
1138 Возвращает new FVulkanRayTracingGeometry(RHICmdList, Initializer, GetDevice())
```

<a id="sym-1599806"></a>

## FVulkanDynamicRHI::RHICreateRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1141 · function

```
FRayTracingPipelineStateRHIRef FVulkanDynamicRHI::RHICreateRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 1141–1144

```
1143 Возвращает new FVulkanRayTracingPipelineState(*Device, Initializer)
```

<a id="sym-1599807"></a>

## FVulkanDynamicRHI::RHICreateShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1146 · function

```
FShaderBindingTableRHIRef FVulkanDynamicRHI::RHICreateShaderBindingTable(FRHICommandListBase & RHICmdList,const FRayTracingShaderBindingTableInitializer & Initializer)
```

AST · строки 1146–1149

```
1148 Возвращает new FVulkanRayTracingShaderTable(RHICmdList, *Device, Initializer)
```

<a id="sym-1599808"></a>

## FVulkanCommandListContext::RHICommitShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1151 · function

```
void FVulkanCommandListContext::RHICommitShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIBuffer * InlineBindingDataBuffer)
```

AST · строки 1151–1155

```
1153 Объявляет — FVulkanRayTracingShaderTable* SBT = ResourceCast(InSBT);
1154 Вызывает SBT->Commit(*this, InlineBindingDataBuffer)
```

<a id="sym-1599809"></a>

## FVulkanCommandListContext::RHIBindAccelerationStructureMemory

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1157 · function

```
void FVulkanCommandListContext::RHIBindAccelerationStructureMemory(FRHIRayTracingScene * Scene,FRHIBuffer * Buffer,uint32 BufferOffset)
```

AST · строки 1157–1160

```
1159 Вызывает ResourceCast(Scene)->BindBuffer(Buffer, BufferOffset)
```

<a id="sym-1599810"></a>

## FVulkanCommandListContext::RHIBuildAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1163 · function

```
void FVulkanCommandListContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params,const FRHIBufferRange & ScratchBufferRange)
```

AST · строки 1163–1284

```
1165 Вызывает checkf(ScratchBufferRange.Buffer != nullptr, TEXT("BuildAccelerationStructures requires valid scratch buffer"))
1168 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
1170   Объявляет — FVulkanRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
1172   Если (P.Segments.Num())
1174     Вызывает checkf(P.Segments.Num() == Geometry->Initializer.Segments.Num(), TEXT("If updated segments are provided, they must exactly match existing geometry segments. Only vertex buffer bindings may change."))
1177     Цикл — for (int32 i = 0; i < P.Segments.Num(); ++i)
1179       Вызывает checkf(P.Segments[i].VertexBuffer != nullptr, TEXT("Segments used to build/update ray tracing geometry must have a valid VertexBuffer."))
1181       Вызывает checkf(P.Segments[i].MaxVertices <= Geometry->Initializer.Segments[i].MaxVertices, TEXT("Maximum number of vertices in a segment (%u) must not be smaller than what was declared during FRHIRayTracingGeometry creation (%u), as this controls BLAS memory allocation."), P.Segments[i].MaxVertices, Geometry->Initializer.Segments[i].MaxVertices )
1186       Записывает в Geometry->Initializer.Segments[i].VertexBuffer значение P.Segments[i].VertexBuffer
1187       Записывает в Geometry->Initializer.Segments[i].VertexBufferElementType значение P.Segments[i].VertexBufferElementType
1188       Записывает в Geometry->Initializer.Segments[i].VertexBufferStride значение P.Segments[i].VertexBufferStride
1189       Записывает в Geometry->Initializer.Segments[i].VertexBufferOffset значение P.Segments[i].VertexBufferOffset
1194 Объявляет — uint32 ScratchBufferSize = ScratchBufferRange.Size ? ScratchBufferRange.Size : ScratchBufferRange.Buffer->GetSize();
1196 Вызывает checkf(ScratchBufferSize + ScratchBufferRange.Offset <= ScratchBufferRange.Buffer->GetSize(), TEXT("BLAS scratch buffer range size is %lld bytes with offset %lld, but the buffer only has %d bytes. "), ScratchBufferRange.Size, ScratchBufferRange.Offset, ScratchBufferRange.Buffer->GetSize())
1200 Объявляет — const uint64 ScratchAlignment = GRHIRayTracingScratchBufferAlignment;
1201 Объявляет — FVulkanBuffer* ScratchBuffer = ResourceCast(ScratchBufferRange.Buffer);
1202 Объявляет — uint32 ScratchBufferOffset = ScratchBufferRange.Offset;
1204 Объявляет — TArray<FVkRtBLASBuildData, TInlineAllocator<32>> TempBuildData;
1205 Объявляет — TArray<VkAccelerationStructureBuildGeometryInfoKHR, TInlineAllocator<32>> BuildGeometryInfos;
1206 Объявляет — TArray<VkAccelerationStructureBuildRangeInfoKHR*, TInlineAllocator<32>> BuildRangeInfos;
1207 Вызывает TempBuildData.Reserve(Params.Num())
1208 Вызывает BuildGeometryInfos.Reserve(Params.Num())
1209 Вызывает BuildRangeInfos.Reserve(Params.Num())
1211 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
1213   Объявляет — FVulkanRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
1214   Объявляет — const bool bIsUpdate = P.BuildMode == EAccelerationStructureBuildMode::Update;
1216   Если (bIsUpdate)
1218     Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingUpdatedBLAS)
1220   Иначе
1222     Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingBuiltBLAS)
1225   Объявляет — uint64 ScratchBufferRequiredSize = bIsUpdate ? Geometry->SizeInfo.UpdateScratchSize : Geometry->SizeInfo.BuildScratchSize;
1226   Вызывает checkf(ScratchBufferRequiredSize + ScratchBufferOffset <= ScratchBufferSize, TEXT("BLAS scratch buffer size is %ld bytes with offset %ld (%ld bytes available), but the build requires %lld bytes. "), ScratchBufferSize, ScratchBufferOffset, ScratchBufferSize - ScratchBufferOffset, ScratchBufferRequiredSize)
1230   Объявляет — FVkRtBLASBuildData& BuildData = TempBuildData.AddDefaulted_GetRef();
1231   Вызывает GetBLASBuildData( Device.GetHandle(), MakeArrayView(Geometry->Initializer.Segments), Geometry->Initializer.GeometryType, Geometry->Initializer.IndexBuffer, Geometry->Initializer.IndexBufferOffset, GetRayTracingAccelerationStructureBuildFlags(Geometry->Initializer), P.BuildMode, EBLASBuildDataUsage::Rendering, BuildData)
1242   Вызывает check(BuildData.SizesInfo.accelerationStructureSize <= Geometry->AccelerationStructureBuffer->GetSize())
1244   Записывает в BuildData.GeometryInfo.dstAccelerationStructure значение Geometry->Handle
1245   Записывает в BuildData.GeometryInfo.srcAccelerationStructure значение bIsUpdate ? Geometry->Handle : VK_NULL_HANDLE
1247   Объявляет — VkDeviceAddress ScratchBufferAddress = ScratchBuffer->GetDeviceAddress() + ScratchBufferOffset;
1248   Обновляет ScratchBufferOffset операцией += с ScratchBufferRequiredSize
1250   Вызывает checkf(ScratchBufferAddress % GRHIRayTracingScratchBufferAlignment == 0, TEXT("BLAS scratch buffer (plus offset) must be aligned to %ld bytes."), GRHIRayTracingScratchBufferAlignment)
1254   Записывает в BuildData.GeometryInfo.scratchData.deviceAddress значение ScratchBufferAddress
1256   Объявляет — VkAccelerationStructureBuildRangeInfoKHR* const pBuildRanges = BuildData.Ranges.GetData();
1258   Вызывает BuildGeometryInfos.Add(BuildData.GeometryInfo)
1259   Вызывает BuildRangeInfos.Add(pBuildRanges)
1261   Вызывает Geometry->SetupHitGroupSystemParameters()
1264 Объявляет — FVulkanCommandBuffer* const CmdBuffer = GetActiveCmdBuffer();
1265 Вызывает VulkanDynamicAPI::vkCmdBuildAccelerationStructuresKHR(CmdBuffer->GetHandle(), Params.Num(), BuildGeometryInfos.GetData(), BuildRangeInfos.GetData())
1271 Вызывает AddAccelerationStructureBuildBarrier(CmdBuffer->GetHandle())
1273 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
1275   Объявляет — FVulkanRayTracingGeometry* const Geometry = ResourceCast(P.Geometry.GetReference());
1277   Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(Geometry->Initializer);
1278   Если (ShouldCompactAfterBuild(GeometryBuildFlags))
1280     Вызывает Device.GetRayTracingCompactionRequestHandler()->RequestCompact(Geometry)
1281     Записывает в Geometry->bHasPendingCompactionRequests значение true
```

<a id="sym-1599811"></a>

## FVulkanCommandListContext::RHIBuildAccelerationStructures

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1286 · function

```
void FVulkanCommandListContext::RHIBuildAccelerationStructures(TConstArrayView<FRayTracingSceneBuildParams> Params)
```

AST · строки 1286–1304

```
1288 Перебор — for (const FRayTracingSceneBuildParams& SceneBuildParams : Params)
1290   Объявляет — FVulkanRayTracingScene* const Scene = ResourceCast(SceneBuildParams.Scene);
1291   Объявляет — FVulkanBuffer* const ScratchBuffer = ResourceCast(SceneBuildParams.ScratchBuffer);
1292   Объявляет — FVulkanBuffer* const InstanceBuffer = ResourceCast(SceneBuildParams.InstanceBuffer);
1294   Вызывает Scene->SetReferencedResources(SceneBuildParams.ReferencedGeometries, SceneBuildParams.ReferencedBuffers)
1296   Вызывает BuildAccelerationStructure( *this, *Scene, ScratchBuffer, SceneBuildParams.ScratchBufferOffset, InstanceBuffer, SceneBuildParams.InstanceBufferOffset, SceneBuildParams.NumInstances, SceneBuildParams.BuildMode)
```

<a id="sym-1599812"></a>

## GetBuiltInRayTracingShader

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1307 · function

```
FRHIRayTracingShader * GetBuiltInRayTracingShader()
```

AST · строки 1307–1312

```
1309 Объявляет — const FGlobalShaderMap* const ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1310 Объявляет — auto Shader = ShaderMap->GetShader<ShaderType>();
1311 Возвращает static_cast<FRHIRayTracingShader*>(Shader.GetRayTracingShader())
```

<a id="sym-1599813"></a>

## FVulkanRayTracingPipelineLibraryCache::GetShaderHash64

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1320 · function

```
uint64 FVulkanRayTracingPipelineLibraryCache::GetShaderHash64(FRHIRayTracingShader * ShaderRHI)
```

AST · строки 1320–1323

```
1322 Возвращает ShaderRHI->GetHash().Hash
1322 Операция — ;
```

<a id="sym-1599814"></a>

## FVulkanRayTracingPipelineLibraryCache::FKey::FKey

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1327 · function

```
FVulkanRayTracingPipelineLibraryCache::FKey::FKey(FVulkanRayTracingShader * InShader,uint32 InMaxAttributeSizeInBytes,uint32 InMaxPayloadSizeInBytes)
```

AST · строки 1327–1333

```
1328 Инициализирует — : ShaderHash(GetShaderHash64(InShader)) , ShaderHandle(InShader->GetOrCreateHandle(FVulkanRayTracingShader::MainModuleIdentifier)->GetVkShaderModule()) , MaxAttributeSizeInBytes(InMaxAttributeSizeInBytes) , MaxPayloadSizeInBytes(InMaxPayloadSizeInBytes)
1332 Пустое тело функции.
```

<a id="sym-1599815"></a>

## FVulkanRayTracingPipelineLibraryCache::FKey::operator ==

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1340 · function

```
bool FVulkanRayTracingPipelineLibraryCache::FKey::operator ==(const FKey & Other) const
```

AST · строки 1340–1346

```
1342 Возвращает ShaderHash == Other.ShaderHash && ShaderHandle == Other.ShaderHandle && MaxAttributeSizeInBytes == Other.MaxAttributeSizeInBytes && MaxPayloadSizeInBytes == Other.MaxPayloadSizeInBytes
```

<a id="sym-1599816"></a>

## FVulkanRayTracingPipelineLibraryCache::GetTypeHash

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1348 · function

```
uint32 FVulkanRayTracingPipelineLibraryCache::GetTypeHash(const FKey & Key)
```

AST · строки 1348–1351

```
1350 Возвращает Key.ShaderHash
```

<a id="sym-1599817"></a>

## FVulkanRayTracingPipelineLibraryCache::FVulkanRayTracingPipelineLibraryCache

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1360 · function

```
FVulkanRayTracingPipelineLibraryCache::FVulkanRayTracingPipelineLibraryCache(FVulkanDevice & InDevice)
```

AST · строки 1360–1363

```
1361 Инициализирует — : Device(InDevice)
1362 Пустое тело функции.
```

<a id="sym-1599818"></a>

## FVulkanRayTracingPipelineLibraryCache::~FVulkanRayTracingPipelineLibraryCache

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1365 · function

```
FVulkanRayTracingPipelineLibraryCache::~FVulkanRayTracingPipelineLibraryCache()
```

AST · строки 1365–1373

```
1367 Перебор — for (auto& Pair : PipelineLibraryMap)
1369   Вызывает VulkanRHI::vkDestroyPipeline(Device.GetHandle(), Pair.Value->PipelineHandle, VULKAN_CPU_ALLOCATOR)
1370   Записывает в Pair.Value->PipelineHandle значение VK_NULL_HANDLE
1372 Вызывает PipelineLibraryMap.Empty()
```

<a id="sym-1599819"></a>

## FVulkanRayTracingPipelineLibraryCache::GetOrAddLibrary

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1375 · function

```
FPipelineLibrary * FVulkanRayTracingPipelineLibraryCache::GetOrAddLibrary(FVulkanRayTracingShader * Shader,const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 1375–1508

```
1377 Объявляет — FScopeLock Lock(&PipelineLibraryMapCS);
1379 Объявляет — const FKey Key(Shader, Initializer.MaxAttributeSizeInBytes, Initializer.MaxPayloadSizeInBytes);
1380 Объявляет — FPipelineLibrary** ExistingPipeline = PipelineLibraryMap.Find(Key);
1381 Если (ExistingPipeline)
1383   Возвращает *ExistingPipeline
1386 Объявляет — FPipelineLibrary* PipelineLibrary = new FPipelineLibrary();
1388 Объявляет — auto CreatePipelineLibraryTask = [this, PipelineLibrary, Shader, Key, bPartial=Initializer.bPartial]() { const EShaderFrequency Frequency = Shader->GetFrequency(); ANSICHAR EntryPoint[MaxEntryPointNameLength]; Shader->GetEntryPoint(EntryPoint, MaxEntryPointNameLength); uint32 ShaderCount = 0; TStaticArray<VkPipelineShaderStageCreateInfo, MaxHitGroupShaderCount> ShaderStages; ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO); ShaderStages[ShaderCount].module = Key.ShaderHandle; ShaderStages[ShaderCount].stage = UEFrequencyToVKStageBit(Frequency); // will default to closestHitShader for SF_RayHitGroup ShaderStages[ShaderCount].pName = EntryPoint; VkRayTracingShaderGroupCreateInfoKHR ShaderGroup; ZeroVulkanStruct(ShaderGroup, VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR); if (Shader->GetFrequency() != SF_RayHitGroup) { ShaderGroup.type = VK_RAY_TRACING_SHADER_GROUP_TYPE_GENERAL_KHR; ShaderGroup.generalShader = ShaderCount++; ShaderGroup.closestHitShader = VK_SHADER_UNUSED_KHR; ShaderGroup.anyHitShader = VK_SHADER_UNUSED_KHR; ShaderGroup.intersectionShader = VK_SHADER_UNUSED_KHR; } else { ShaderGroup.type = VK_RAY_TRACING_SHADER_GROUP_TYPE_TRIANGLES_HIT_GROUP_KHR; ShaderGroup.generalShader = VK_SHADER_UNUSED_KHR; // Closest Hit, always present ShaderGroup.closestHitShader = ShaderCount++; // Any Hit, optional if (Shader->GetCodeHeader().RayGroupAnyHit != FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent) { ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO); ShaderStages[ShaderCount].module = Shader->GetOrCreateHandle(FVulkanRayTracingShader::AnyHitModuleIdentifier)->GetVkShaderModule(); ShaderStages[ShaderCount].stage = VK_SHADER_STAGE_ANY_HIT_BIT_KHR; ShaderStages[ShaderCount].pName = "main_00000000_00000000"; // :todo-jn: patch in the size_crc ShaderGroup.anyHitShader = ShaderCount++; } else { ShaderGroup.anyHitShader = VK_SHADER_UNUSED_KHR; } // Intersection, optional if (Shader->GetCodeHeader().RayGroupIntersection != FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent) { ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO); ShaderStages[ShaderCount].module = Shader->GetOrCreateHandle(FVulkanRayTracingShader::IntersectionModuleIdentifier)->GetVkShaderModule(); ShaderStages[ShaderCount].stage = VK_SHADER_STAGE_INTERSECTION_BIT_KHR; ShaderStages[ShaderCount].pName = "main_00000000_00000000"; // :todo-jn: patch in the size_crc ShaderGroup.intersectionShader = ShaderCount++; // Switch the shader group type given the presence of an intersection shader ShaderGroup.type = VK_RAY_TRACING_SHADER_GROUP_TYPE_PROCEDURAL_HIT_GROUP_KHR; } else { ShaderGroup.intersectionShader = VK_SHADER_UNUSED_KHR; } } const VkRayTracingPipelineInterfaceCreateInfoKHR RayTracingPipelineInterfaceCreateInfo = { .sType = VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR, .pNext = nullptr, .maxPipelineRayPayloadSize = Key.MaxPayloadSizeInBytes, .maxPipelineRayHitAttributeSize = Key.MaxAttributeSizeInBytes }; const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = nullptr, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device.GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GRHIGlobals.RayTracing.SupportsLinearSweptSpheres ? VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_SPHERES_AND_LINEAR_SWEPT_SPHERES_BIT_NV : 0ull) }; TStaticArray<VkShaderDescriptorSetAndBindingMappingInfoEXT, MaxHitGroupShaderCount> BindingMappingInfos; if (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps()) { TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device.GetBindlessDescriptorManager()->GetBindingMappings(Frequency, false); for (uint32 StageIndex=0; StageIndex < ShaderCount; ++StageIndex) { BindingMappingInfos[StageIndex] = { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }; VkPipelineShaderStageCreateInfo& StageCreateInfo = ShaderStages[StageIndex]; AddToPNext(StageCreateInfo, BindingMappingInfos[StageIndex]); } } VkRayTracingPipelineCreateInfoKHR RayTracingPipelineCreateInfo; ZeroVulkanStruct(RayTracingPipelineCreateInfo, VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR); RayTracingPipelineCreateInfo.pLibraryInterface = &RayTracingPipelineInterfaceCreateInfo; RayTracingPipelineCreateInfo.stageCount = ShaderCount; RayTracingPipelineCreateInfo.pStages = ShaderStages.GetData(); RayTracingPipelineCreateInfo.groupCount = 1; RayTracingPipelineCreateInfo.pGroups = &ShaderGroup; RayTracingPipelineCreateInfo.maxPipelineRayRecursionDepth = 1; RayTracingPipelineCreateInfo.layout = Device.GetBindlessDescriptorManager()->GetPipelineLayout(); RayTracingPipelineCreateInfo.flags = 0; // using VkPipelineCreateFlags2CreateInfoKHR RayTracingPipelineCreateInfo.pNext = &Flags2CreateInfo; const VkResult Result = Device.GetPipelineStateCache()->CreateRayTracingPipeline(RayTracingPipelineCreateInfo, bPartial, PipelineLibrary->PipelineHandle); if (!bPartial) { VERIFYVULKANRESULT_EXPANDED(Result); } };
1505 Записывает в PipelineLibrary->GraphEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(CreatePipelineLibraryTask), QUICK_USE_CYCLE_STAT(FExecuteRHIThreadTask, STATGROUP_TaskGraphTasks))
1506 Вызывает PipelineLibraryMap.Add(Key, PipelineLibrary)
1507 Возвращает PipelineLibrary
```

<a id="sym-1599820"></a>

## FVulkanRayTracingPipelineLibraryCache::GetOrAddLibrary::__anon5d38f63b0702

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1389 · function

```
FVulkanRayTracingPipelineLibraryCache::GetOrAddLibrary::__anon5d38f63b0702()
```

Лямбда AST · строки 1389–1503

```
1388 Захват лямбды — [this, PipelineLibrary, Shader, Key, bPartial=Initializer.bPartial]
1390 Объявляет — const EShaderFrequency Frequency = Shader->GetFrequency();
1392 Объявляет — ANSICHAR EntryPoint[MaxEntryPointNameLength];
1393 Вызывает Shader->GetEntryPoint(EntryPoint, MaxEntryPointNameLength)
1395 Объявляет — uint32 ShaderCount = 0;
1396 Объявляет — TStaticArray<VkPipelineShaderStageCreateInfo, MaxHitGroupShaderCount> ShaderStages;
1397 Вызывает ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)
1398 Записывает в ShaderStages[ShaderCount].module значение Key.ShaderHandle
1399 Записывает в ShaderStages[ShaderCount].stage значение UEFrequencyToVKStageBit(Frequency)
1400 Записывает в ShaderStages[ShaderCount].pName значение EntryPoint
1402 Объявляет — VkRayTracingShaderGroupCreateInfoKHR ShaderGroup;
1403 Вызывает ZeroVulkanStruct(ShaderGroup, VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR)
1405 Если (Shader->GetFrequency() != SF_RayHitGroup)
1407   Записывает в ShaderGroup.type значение VK_RAY_TRACING_SHADER_GROUP_TYPE_GENERAL_KHR
1408   Записывает в ShaderGroup.generalShader значение ShaderCount++
1409   Записывает в ShaderGroup.closestHitShader значение VK_SHADER_UNUSED_KHR
1410   Записывает в ShaderGroup.anyHitShader значение VK_SHADER_UNUSED_KHR
1411   Записывает в ShaderGroup.intersectionShader значение VK_SHADER_UNUSED_KHR
1413 Иначе
1415   Записывает в ShaderGroup.type значение VK_RAY_TRACING_SHADER_GROUP_TYPE_TRIANGLES_HIT_GROUP_KHR
1416   Записывает в ShaderGroup.generalShader значение VK_SHADER_UNUSED_KHR
1419   Записывает в ShaderGroup.closestHitShader значение ShaderCount++
1422   Если (Shader->GetCodeHeader().RayGroupAnyHit != FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent)
1424     Вызывает ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)
1425     Записывает в ShaderStages[ShaderCount].module значение Shader->GetOrCreateHandle(FVulkanRayTracingShader::AnyHitModuleIdentifier)->GetVkShaderModule()
1426     Записывает в ShaderStages[ShaderCount].stage значение VK_SHADER_STAGE_ANY_HIT_BIT_KHR
1427     Записывает в ShaderStages[ShaderCount].pName значение "main_00000000_00000000"
1428     Записывает в ShaderGroup.anyHitShader значение ShaderCount++
1430   Иначе
1432     Записывает в ShaderGroup.anyHitShader значение VK_SHADER_UNUSED_KHR
1436   Если (Shader->GetCodeHeader().RayGroupIntersection != FVulkanShaderHeader::ERayHitGroupEntrypoint::NotPresent)
1438     Вызывает ZeroVulkanStruct(ShaderStages[ShaderCount], VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO)
1439     Записывает в ShaderStages[ShaderCount].module значение Shader->GetOrCreateHandle(FVulkanRayTracingShader::IntersectionModuleIdentifier)->GetVkShaderModule()
1440     Записывает в ShaderStages[ShaderCount].stage значение VK_SHADER_STAGE_INTERSECTION_BIT_KHR
1441     Записывает в ShaderStages[ShaderCount].pName значение "main_00000000_00000000"
1442     Записывает в ShaderGroup.intersectionShader значение ShaderCount++
1445     Записывает в ShaderGroup.type значение VK_RAY_TRACING_SHADER_GROUP_TYPE_PROCEDURAL_HIT_GROUP_KHR
1447   Иначе
1449     Записывает в ShaderGroup.intersectionShader значение VK_SHADER_UNUSED_KHR
1453 Объявляет — const VkRayTracingPipelineInterfaceCreateInfoKHR RayTracingPipelineInterfaceCreateInfo = { .sType = VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR, .pNext = nullptr, .maxPipelineRayPayloadSize = Key.MaxPayloadSizeInBytes, .maxPipelineRayHitAttributeSize = Key.MaxAttributeSizeInBytes };
1460 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = nullptr, .flags = VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR | Device.GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GRHIGlobals.RayTracing.SupportsLinearSweptSpheres ? VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_SPHERES_AND_LINEAR_SWEPT_SPHERES_BIT_NV : 0ull) };
1468 Объявляет — TStaticArray<VkShaderDescriptorSetAndBindingMappingInfoEXT, MaxHitGroupShaderCount> BindingMappingInfos;
1469 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
1471   Объявляет — TConstArrayView<VkDescriptorSetAndBindingMappingEXT> BindingMappings = Device.GetBindlessDescriptorManager()->GetBindingMappings(Frequency, false);
1472   Цикл — for (uint32 StageIndex=0; StageIndex < ShaderCount; ++StageIndex)
1474     Записывает в BindingMappingInfos[StageIndex] значение { .sType = VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT, .pNext = nullptr, .mappingCount = (uint32)BindingMappings.Num(), .pMappings = BindingMappings.GetData() }
1481     Объявляет — VkPipelineShaderStageCreateInfo& StageCreateInfo = ShaderStages[StageIndex];
1482     Вызывает AddToPNext(StageCreateInfo, BindingMappingInfos[StageIndex])
1486 Объявляет — VkRayTracingPipelineCreateInfoKHR RayTracingPipelineCreateInfo;
1487 Вызывает ZeroVulkanStruct(RayTracingPipelineCreateInfo, VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR)
1488 Записывает в RayTracingPipelineCreateInfo.pLibraryInterface значение &RayTracingPipelineInterfaceCreateInfo
1489 Записывает в RayTracingPipelineCreateInfo.stageCount значение ShaderCount
1490 Записывает в RayTracingPipelineCreateInfo.pStages значение ShaderStages.GetData()
1491 Записывает в RayTracingPipelineCreateInfo.groupCount значение 1
1492 Записывает в RayTracingPipelineCreateInfo.pGroups значение &ShaderGroup
1493 Записывает в RayTracingPipelineCreateInfo.maxPipelineRayRecursionDepth значение 1
1494 Записывает в RayTracingPipelineCreateInfo.layout значение Device.GetBindlessDescriptorManager()->GetPipelineLayout()
1495 Записывает в RayTracingPipelineCreateInfo.flags значение 0
1496 Записывает в RayTracingPipelineCreateInfo.pNext значение &Flags2CreateInfo
1498 Объявляет — const VkResult Result = Device.GetPipelineStateCache()->CreateRayTracingPipeline(RayTracingPipelineCreateInfo, bPartial, PipelineLibrary->PipelineHandle);
1499 Если (!bPartial)
1501   Вызывает VERIFYVULKANRESULT_EXPANDED(Result)
```

<a id="sym-1599821"></a>

## FVulkanDevice::InitializeRayTracing

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1523 · function

```
void FVulkanDevice::InitializeRayTracing()
```

AST · строки 1523–1536

```
1525 Если (GRHISupportsRayTracingShaders)
1527   Объявляет — const VkPhysicalDeviceRayTracingPipelinePropertiesKHR& RayTracingPipelineProps = GetOptionalExtensionProperties().RayTracingPipelineProps;
1528   Если ((uint32)GVulkanRayTracingMaxShaderGroupStride > RayTracingPipelineProps.maxShaderGroupStride)
1530     Вызывает UE_LOGF(LogRHI, Warning, "Specified value for r.Vulkan.RayTracing.MaxShaderGroupStride is too large for this device! It will be capped.")
1532   Записывает в GVulkanRayTracingMaxShaderGroupStride значение FMath::Min<VkDeviceSize>(RayTracingPipelineProps.maxShaderGroupStride, GVulkanRayTracingMaxShaderGroupStride)
1534   Записывает в RayTracingPipelineLibraryCache значение new FVulkanRayTracingPipelineLibraryCache(*this)
```

<a id="sym-1599822"></a>

## GetDummyUB

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1542 · function

```
FVulkanUniformBuffer * GetDummyUB(FVulkanDevice & Device,uint32 UBLayoutHash)
```

AST · строки 1542–1567

```
1545 Объявляет — FRWScopeLock ScopedReadLock(DummyUBLock, SLT_ReadOnly);
1546 Объявляет — FUniformBufferRHIRef* UBRef = DummyUBs.Find(UBLayoutHash);
1547 Если (UBRef)
1549   Возвращает ResourceCast(UBRef->GetReference())
1553 Объявляет — FRWScopeLock ScopedReadLock(DummyUBLock, SLT_Write);
1554 Объявляет — const FShaderParametersMetadata* DummyMetadata = FindUniformBufferStructByLayoutHash(UBLayoutHash);
1555 Если (DummyMetadata && DummyMetadata->GetLayoutPtr())
1557   Объявляет — const FRHIUniformBufferLayout* DummyLayout = DummyMetadata->GetLayoutPtr();
1558   Объявляет — TArray<uint8> DummyContent;
1559   Вызывает DummyContent.SetNumZeroed(DummyLayout->ConstantBufferSize)
1560   Объявляет — FVulkanUniformBuffer* DummyUB = new FVulkanUniformBuffer(Device, DummyLayout, DummyContent.GetData(), UniformBuffer_MultiFrame, EUniformBufferValidation::None);
1561   Вызывает DummyUBs.Add(UBLayoutHash, DummyUB)
1562   Объявляет — const FString& LayoutName = DummyLayout->GetDebugName();
1563   Вызывает UE_LOGF(LogRHI, Warning, "Vulkan ray tracing using DummyUB for %ls.", LayoutName.IsEmpty() ? TEXT("<unknown>") : *LayoutName)
1564   Возвращает DummyUB
1566 Возвращает nullptr
```

<a id="sym-1599823"></a>

## FVulkanDevice::CleanUpRayTracing

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1569 · function

```
void FVulkanDevice::CleanUpRayTracing()
```

AST · строки 1569–1578

```
1571 Если (RayTracingPipelineLibraryCache)
1573   Операция — delete RayTracingPipelineLibraryCache
1574   Записывает в RayTracingPipelineLibraryCache значение nullptr
1577 Вызывает DummyUBs.Empty()
```

<a id="sym-1599824"></a>

## FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1581 · function

```
FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState(FVulkanDevice & InDevice,const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 1581–1710

```
1582 Инициализирует — : FRHIRayTracingPipelineState(Initializer) , Device(InDevice) , bIsPartialPipeline(Initializer.bPartial)
1586 Вызывает checkf(InDevice.SupportsBindless(), TEXT("Vulkan ray tracing pipelines are only supported in bindless."))
1587 Вызывает checkf(Initializer.MaxAttributeSizeInBytes <= InDevice.GetOptionalExtensionProperties().RayTracingPipelineProps.maxRayHitAttributeSize, TEXT("Required attribute size (%u) too large for current device (%u)."), Initializer.MaxAttributeSizeInBytes, InDevice.GetOptionalExtensionProperties().RayTracingPipelineProps.maxRayHitAttributeSize)
1592 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerRayGenShaders = Initializer.GetRayGenTable();
1593 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerMissShaders = Initializer.GetMissTable();
1594 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerHitGroupShaders = Initializer.GetHitGroupTable();
1595 Объявляет — TArrayView<FRHIRayTracingShader*> InitializerCallableShaders = Initializer.GetCallableTable();
1597 Объявляет — FVulkanRayTracingPipelineLibraryCache* LibraryCache = InDevice.GetRayTracingPipelineLibraryCache();
1599 Объявляет — TArray<FVulkanRayTracingPipelineLibraryCache::FPipelineLibrary*> PipelineLibraries;
1600 Объявляет — FGraphEventArray PendingLibraryTasks;
1602 Объявляет — const uint32 NumShaders = InitializerRayGenShaders.Num() + InitializerMissShaders.Num() + InitializerHitGroupShaders.Num() + InitializerCallableShaders.Num();
1603 Вызывает PipelineLibraries.Reserve(NumShaders)
1604 Вызывает PendingLibraryTasks.Reserve(NumShaders)
1606 Объявляет — auto ProcessShaderArray = [&PipelineLibraries , &PendingLibraryTasks, LibraryCache, &Initializer](TArrayView<FRHIRayTracingShader*> InitializerShaders, TArray<TRefCountPtr<FVulkanRayTracingShader>>& OutShaders) { OutShaders.Reserve(InitializerShaders.Num()); for (FRHIRayTracingShader* const ShaderRHI : InitializerShaders) { FVulkanRayTracingShader* const Shader = ResourceCast(ShaderRHI); FVulkanRayTracingPipelineLibraryCache::FPipelineLibrary* PipelineLibrary = LibraryCache->GetOrAddLibrary(Shader, Initializer); if (PipelineLibrary->GraphEvent.IsValid() && !PipelineLibrary->GraphEvent->IsComplete()) { PendingLibraryTasks.Add(PipelineLibrary->GraphEvent); } PipelineLibraries.Add(PipelineLibrary); OutShaders.Add(Shader); } };
1623 Вызывает ProcessShaderArray(InitializerRayGenShaders, RayGen.Shaders)
1624 Вызывает ProcessShaderArray(InitializerMissShaders, Miss.Shaders)
1625 Вызывает ProcessShaderArray(InitializerHitGroupShaders, HitGroup.Shaders)
1626 Вызывает ProcessShaderArray(InitializerCallableShaders, Callable.Shaders)
1627 Вызывает INC_DWORD_STAT_BY(STAT_VulkanRayTracingCompiledShaders, NumShaders)
1630 Если (bIsPartialPipeline)
1632   Завершает вызов без значения
1636 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(PendingLibraryTasks)
1639 Объявляет — TArray<VkPipeline> Pipelines;
1640 Перебор — for (FVulkanRayTracingPipelineLibraryCache::FPipelineLibrary* PipelineLibrary : PipelineLibraries)
1642   Вызывает checkSlow(!PipelineLibrary->GraphEvent.IsValid() || PipelineLibrary->GraphEvent->IsComplete())
1643   Вызывает checkf(PipelineLibrary->PipelineHandle, TEXT("Invalid pipeline library handle while building ray tracing pipeline."))
1644   Вызывает Pipelines.Add(PipelineLibrary->PipelineHandle)
1647 Объявляет — const VkRayTracingPipelineInterfaceCreateInfoKHR RayTracingPipelineInterfaceCreateInfo = { .sType = VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR, .pNext = nullptr, .maxPipelineRayPayloadSize = Initializer.MaxPayloadSizeInBytes, .maxPipelineRayHitAttributeSize = Initializer.MaxAttributeSizeInBytes };
1654 Объявляет — const VkPipelineLibraryCreateInfoKHR PipelineLibraryCreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR, .pNext = nullptr, .libraryCount = (uint32)Pipelines.Num(), .pLibraries = Pipelines.GetData() };
1661 Объявляет — const VkPipelineCreateFlags2CreateInfo Flags2CreateInfo = { .sType = VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO, .pNext = nullptr, .flags = Device.GetBindlessDescriptorManager()->GetPipelineCreateFlag() | (GRHIGlobals.RayTracing.SupportsLinearSweptSpheres ? VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_SPHERES_AND_LINEAR_SWEPT_SPHERES_BIT_NV : 0ull) };
1668 Объявляет — VkRayTracingPipelineCreateInfoKHR RayTracingPipelineCreateInfo;
1669 Вызывает ZeroVulkanStruct(RayTracingPipelineCreateInfo, VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR)
1670 Записывает в RayTracingPipelineCreateInfo.pLibraryInfo значение &PipelineLibraryCreateInfo
1671 Записывает в RayTracingPipelineCreateInfo.pLibraryInterface значение &RayTracingPipelineInterfaceCreateInfo
1672 Записывает в RayTracingPipelineCreateInfo.maxPipelineRayRecursionDepth значение 1
1673 Записывает в RayTracingPipelineCreateInfo.layout значение InDevice.GetBindlessDescriptorManager()->GetPipelineLayout()
1674 Записывает в RayTracingPipelineCreateInfo.flags значение 0
1675 Записывает в RayTracingPipelineCreateInfo.pNext значение &Flags2CreateInfo
1677 Вызывает VERIFYVULKANRESULT_EXPANDED(InDevice.GetPipelineStateCache()->CreateRayTracingPipeline(RayTracingPipelineCreateInfo, bIsPartialPipeline, Pipeline))
1681 Объявляет — const VkPhysicalDeviceRayTracingPipelinePropertiesKHR& RayTracingPipelineProps = InDevice.GetOptionalExtensionProperties().RayTracingPipelineProps;
1682 Объявляет — const uint32 HandleSize = RayTracingPipelineProps.shaderGroupHandleSize;
1684 Объявляет — uint32 HandleOffset = 0;
1685 Объявляет — auto FetchShaderHandles = [&HandleOffset, HandleSize, &InDevice](VkPipeline RTPipeline, uint32 HandleCount) { TArray<uint8> OutHandleStorage; if (HandleCount) { const uint32 ShaderHandleStorageSize = HandleCount * HandleSize; OutHandleStorage.AddUninitialized(ShaderHandleStorageSize); VERIFYVULKANRESULT(VulkanDynamicAPI::vkGetRayTracingShaderGroupHandlesKHR(InDevice.GetHandle(), RTPipeline, HandleOffset, HandleCount, ShaderHandleStorageSize, OutHandleStorage.GetData())); HandleOffset += HandleCount; } return OutHandleStorage; };
1703 Записывает в RayGen.ShaderHandles значение FetchShaderHandles(Pipeline, InitializerRayGenShaders.Num())
1704 Записывает в Miss.ShaderHandles значение FetchShaderHandles(Pipeline, InitializerMissShaders.Num())
1705 Записывает в HitGroup.ShaderHandles значение FetchShaderHandles(Pipeline, InitializerHitGroupShaders.Num())
1706 Записывает в Callable.ShaderHandles значение FetchShaderHandles(Pipeline, InitializerCallableShaders.Num())
1709 Вызывает INC_DWORD_STAT(STAT_VulkanRayTracingCreatedPipelines)
```

<a id="sym-1599825"></a>

## FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState::__anon5d38f63b0802

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1607 · function

```
FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState::__anon5d38f63b0802(TArrayView<FRHIRayTracingShader*> InitializerShaders, TArray<TRefCountPtr<FVulkanRayTracingShader>>& OutShaders)
```

Лямбда AST · строки 1607–1621

```
1606 Захват лямбды — [&PipelineLibraries , &PendingLibraryTasks, LibraryCache, &Initializer]
1608 Вызывает OutShaders.Reserve(InitializerShaders.Num())
1609 Перебор — for (FRHIRayTracingShader* const ShaderRHI : InitializerShaders)
1611   Объявляет — FVulkanRayTracingShader* const Shader = ResourceCast(ShaderRHI);
1612   Объявляет — FVulkanRayTracingPipelineLibraryCache::FPipelineLibrary* PipelineLibrary = LibraryCache->GetOrAddLibrary(Shader, Initializer);
1613   Если (PipelineLibrary->GraphEvent.IsValid() && !PipelineLibrary->GraphEvent->IsComplete())
1615     Вызывает PendingLibraryTasks.Add(PipelineLibrary->GraphEvent)
1618   Вызывает PipelineLibraries.Add(PipelineLibrary)
1619   Вызывает OutShaders.Add(Shader)
```

<a id="sym-1599826"></a>

## FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState::__anon5d38f63b0902

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1686 · function

```
FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState::__anon5d38f63b0902(VkPipeline RTPipeline, uint32 HandleCount)
```

Лямбда AST · строки 1686–1700

```
1685 Захват лямбды — [&HandleOffset, HandleSize, &InDevice]
1687 Объявляет — TArray<uint8> OutHandleStorage;
1689 Если (HandleCount)
1691   Объявляет — const uint32 ShaderHandleStorageSize = HandleCount * HandleSize;
1692   Вызывает OutHandleStorage.AddUninitialized(ShaderHandleStorageSize)
1694   Вызывает VERIFYVULKANRESULT(VulkanDynamicAPI::vkGetRayTracingShaderGroupHandlesKHR(InDevice.GetHandle(), RTPipeline, HandleOffset, HandleCount, ShaderHandleStorageSize, OutHandleStorage.GetData()))
1696   Обновляет HandleOffset операцией += с HandleCount
1699 Возвращает OutHandleStorage
```

<a id="sym-1599827"></a>

## FVulkanRayTracingPipelineState::~FVulkanRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1712 · function

```
FVulkanRayTracingPipelineState::~FVulkanRayTracingPipelineState()
```

AST · строки 1712–1719

```
1714 Если (Pipeline != VK_NULL_HANDLE)
1716   Вызывает VulkanRHI::vkDestroyPipeline(Device.GetHandle(), Pipeline, VULKAN_CPU_ALLOCATOR)
1717   Записывает в Pipeline значение VK_NULL_HANDLE
```

<a id="sym-1599828"></a>

## FVulkanRayTracingPipelineState::GetShaderData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1721 · function

```
const FVulkanRayTracingPipelineState::ShaderData & FVulkanRayTracingPipelineState::GetShaderData(EShaderFrequency Frequency) const
```

Границы Ctags · строки 1721–1740

```
1723 Выбор ветви — switch (Frequency)
1725   Ветка SF_RayGen
1726     Возвращает RayGen
1727   Ветка SF_RayMiss
1728     Возвращает Miss
1729   Ветка SF_RayHitGroup
1730     Возвращает HitGroup
1731   Ветка SF_RayCallable
1732     Возвращает Callable
1734   Ветка default
1735     Вызывает checkf(false, TEXT("Only usable with RayTracing shaders."))
1736 Операция — ;
1738 Объявляет — static ShaderData EmptyShaderData;
1739 Возвращает EmptyShaderData
```

<a id="sym-1599829"></a>

## FVulkanRayTracingPipelineState::GetShaderIndex

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1742 · function

```
int32 FVulkanRayTracingPipelineState::GetShaderIndex(const FVulkanRayTracingShader * Shader) const
```

AST · строки 1742–1757

```
1744 Объявляет — const FShaderHash Hash = Shader->GetHash();
1746 Объявляет — const TArray<TRefCountPtr<FVulkanRayTracingShader>>& ShaderArray = GetShaderData(Shader->GetFrequency()).Shaders;
1747 Цикл — for (int32 Index = 0; Index < ShaderArray.Num(); ++Index)
1749   Если (Hash == ShaderArray[Index]->GetHash())
1751     Возвращает Index
1755 Вызывает checkf(false, TEXT("RayTracing shader is not present in the given ray tracing pipeline. "))
1756 Возвращает INDEX_NONE
```

<a id="sym-1599830"></a>

## FVulkanRayTracingPipelineState::GetVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1759 · function

```
const FVulkanRayTracingShader * FVulkanRayTracingPipelineState::GetVulkanShader(EShaderFrequency Frequency,int32 ShaderIndex) const
```

AST · строки 1759–1762

```
1761 Возвращает GetShaderData(Frequency).Shaders[ShaderIndex].GetReference()
```

<a id="sym-1599831"></a>

## FVulkanRayTracingPipelineState::GetVulkanShaderNum

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1764 · function

```
int32 FVulkanRayTracingPipelineState::GetVulkanShaderNum(EShaderFrequency Frequency) const
```

AST · строки 1764–1767

```
1766 Возвращает GetShaderData(Frequency).Shaders.Num()
```

<a id="sym-1599832"></a>

## FVulkanRayTracingPipelineState::GetShaderHandles

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1769 · function

```
const TArray<uint8> & FVulkanRayTracingPipelineState::GetShaderHandles(EShaderFrequency Frequency) const
```

Границы Ctags · строки 1769–1772

```
1771 Возвращает GetShaderData(Frequency).ShaderHandles
```

<a id="sym-1599833"></a>

## FVulkanRayTracingCompactedSizeQueryPool::FVulkanRayTracingCompactedSizeQueryPool

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1774 · function

```
FVulkanRayTracingCompactedSizeQueryPool::FVulkanRayTracingCompactedSizeQueryPool(FVulkanDevice & InDevice,uint32 InMaxQueries)
```

AST · строки 1774–1782

```
1775 Инициализирует — : FVulkanQueryPool(InDevice, InMaxQueries, EVulkanQueryPoolType::ASCompactedSize)
1777 Вызывает QueryOutput.SetNumZeroed(InMaxQueries)
1778 Если (bIsDirty)
1780   Вызывает VulkanRHI::vkResetQueryPoolEXT(InDevice.GetHandle(), QueryPool, 0, MaxQueries)
```

<a id="sym-1599834"></a>

## FVulkanRayTracingCompactedSizeQueryPool::EndBatch

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1784 · function

```
void FVulkanRayTracingCompactedSizeQueryPool::EndBatch(FVulkanCommandListContext & CommandContext)
```

AST · строки 1784–1787

```
1786 Записывает в SyncPoint значение CommandContext.GetContextSyncPoint()
```

<a id="sym-1599835"></a>

## FVulkanRayTracingCompactedSizeQueryPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1789 · function

```
void FVulkanRayTracingCompactedSizeQueryPool::Reset()
```

AST · строки 1789–1795

```
1791 Вызывает VulkanRHI::vkResetQueryPoolEXT(Device.GetHandle(), QueryPool, 0, MaxQueries)
1792 Записывает в SyncPoint значение nullptr
1793 Вызывает check(QueryOutput.Num() == MaxQueries)
1794 Вызывает FMemory::Memzero(QueryOutput.GetData(), MaxQueries * sizeof(uint64))
```

<a id="sym-1599836"></a>

## FVulkanRayTracingCompactedSizeQueryPool::TryGetResults

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1797 · function

```
bool FVulkanRayTracingCompactedSizeQueryPool::TryGetResults(uint32 NumResults)
```

AST · строки 1797–1810

```
1799 Если (!SyncPoint.IsValid() || !SyncPoint->IsComplete())
1801   Возвращает false
1804 Объявляет — VkResult Result = VulkanRHI::vkGetQueryPoolResults(Device.GetHandle(), QueryPool, 0, NumResults, NumResults * sizeof(uint64), QueryOutput.GetData(), sizeof(uint64), VK_QUERY_RESULT_64_BIT | VK_QUERY_RESULT_WAIT_BIT);
1805 Если (Result == VK_SUCCESS)
1807   Возвращает true
1809 Возвращает false
```

<a id="sym-1599837"></a>

## FVulkanRayTracingCompactionRequestHandler::FVulkanRayTracingCompactionRequestHandler

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1812 · function

```
FVulkanRayTracingCompactionRequestHandler::FVulkanRayTracingCompactionRequestHandler(FVulkanDevice & InDevice)
```

AST · строки 1812–1819

```
1813 Инициализирует — : Device(InDevice)
1815 Записывает в QueryPool значение new FVulkanRayTracingCompactedSizeQueryPool(InDevice, GVulkanRayTracingMaxBatchedCompaction)
1817 Вызывает ActiveRequests.Reserve(GVulkanRayTracingMaxBatchedCompaction)
1818 Вызывает ActiveBLASes.Reserve(GVulkanRayTracingMaxBatchedCompaction)
```

<a id="sym-1599838"></a>

## FVulkanRayTracingCompactionRequestHandler::~FVulkanRayTracingCompactionRequestHandler

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1821 · function

```
FVulkanRayTracingCompactionRequestHandler::~FVulkanRayTracingCompactionRequestHandler()
```

AST · строки 1821–1825

```
1823 Вызывает check(PendingRequests.IsEmpty())
1824 Операция — delete QueryPool
```

<a id="sym-1599839"></a>

## FVulkanRayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1827 · function

```
void FVulkanRayTracingCompactionRequestHandler::RequestCompact(FVulkanRayTracingGeometry * InRTGeometry)
```

AST · строки 1827–1837

```
1829 Вызывает check(InRTGeometry->AccelerationStructureBuffer)
1830 Объявляет — ERayTracingAccelerationStructureFlags GeometryBuildFlags = GetRayTracingAccelerationStructureBuildFlags(InRTGeometry->Initializer);
1831 Вызывает check(EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowCompaction) && EnumHasAllFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::FastTrace) && !EnumHasAnyFlags(GeometryBuildFlags, ERayTracingAccelerationStructureFlags::AllowUpdate))
1835 Объявляет — FScopeLock Lock(&CS);
1836 Вызывает PendingRequests.Add(InRTGeometry)
```

<a id="sym-1599840"></a>

## FVulkanRayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1839 · function

```
bool FVulkanRayTracingCompactionRequestHandler::ReleaseRequest(FVulkanRayTracingGeometry * InRTGeometry)
```

AST · строки 1839–1862

```
1841 Объявляет — FScopeLock Lock(&CS);
1844 Если (PendingRequests.Remove(InRTGeometry) <= 0)
1847   Цикл — for (int32 BLASIndex = 0; BLASIndex < ActiveBLASes.Num(); ++BLASIndex)
1849     Если (ActiveRequests[BLASIndex] == InRTGeometry)
1851       Записывает в ActiveRequests[BLASIndex] значение nullptr
1852       Возвращает true
1856   Возвращает false
1858 Иначе
1860   Возвращает true
```

<a id="sym-1599841"></a>

## FVulkanRayTracingCompactionRequestHandler::Update

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1864 · function

```
void FVulkanRayTracingCompactionRequestHandler::Update(FVulkanCommandListContext & InCommandContext)
```

AST · строки 1864–1947

```
1866 Вызывает LLM_SCOPE_BYNAME(TEXT("FVulkanRT/Compaction"))
1867 Объявляет — FScopeLock Lock(&CS);
1870 Если (ActiveBLASes.Num() > 0)
1872   Если (QueryPool->TryGetResults(ActiveBLASes.Num()))
1874     Объявляет — FVulkanCommandBuffer& CmdBuffer = InCommandContext.GetCommandBuffer();
1877     Цикл — for (int32 BLASIndex = 0; BLASIndex < ActiveBLASes.Num(); ++BLASIndex)
1879       Если (ActiveRequests[BLASIndex] != nullptr)
1881         Вызывает ActiveRequests[BLASIndex]->CompactAccelerationStructure(CmdBuffer, QueryPool->QueryOutput[BLASIndex])
1885     Вызывает QueryPool->Reset()
1887     Вызывает ActiveBLASes.Empty(GVulkanRayTracingMaxBatchedCompaction)
1889     Записывает в ActiveRequestsSyncPoint значение InCommandContext.GetContextSyncPoint()
1893   Завершает вызов без значения
1896 Иначе
1896   Если (ActiveRequests.Num() > 0)
1898     Если (ActiveRequestsSyncPoint.IsValid())
1900       Если (!ActiveRequestsSyncPoint->IsComplete())
1902         Завершает вызов без значения
1905       Записывает в ActiveRequestsSyncPoint значение nullptr
1908     Вызывает ActiveRequests.Empty(GVulkanRayTracingMaxBatchedCompaction)
1911 Вызывает check(ActiveBLASes.Num() == 0)
1912 Вызывает check(ActiveRequests.Num() == 0)
1915 Перебор — for (FVulkanRayTracingGeometry* RTGeometry : PendingRequests)
1917   Вызывает ActiveRequests.Add(RTGeometry)
1918   Вызывает ActiveBLASes.Add(RTGeometry->Handle)
1921   Если (ActiveRequests.Num() >= GVulkanRayTracingMaxBatchedCompaction)
1923     Выходит из ближайшего цикла или switch — break;
1928 Если (ActiveRequests.Num() > 0)
1931   Вызывает PendingRequests.RemoveAt(0, ActiveRequests.Num(), EAllowShrinking::No)
1937   Вызывает VulkanDynamicAPI::vkCmdWriteAccelerationStructuresPropertiesKHR( InCommandContext.GetCommandBuffer().GetHandle(), ActiveBLASes.Num(), ActiveBLASes.GetData(), VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR, QueryPool->GetHandle(), 0 )
1945   Вызывает QueryPool->EndBatch(InCommandContext)
```

<a id="sym-1599842"></a>

## SetRayGenResources

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 1950 · function

```
void SetRayGenResources(FVulkanDevice & Device,FVulkanCommandListContext & Context,const FRayTracingShaderBindings & InGlobalResourceBindings)
```

AST · строки 1950–2010

```
1953 Вызывает Context.ApplyShaderBindingLayout()
1955 Объявляет — const uint32 MaxUniformBuffers = UE_ARRAY_COUNT(InGlobalResourceBindings.UniformBuffers);
1958 Если (Device.GetBindlessDescriptorManager()->UseDescriptorHeaps())
1960   Объявляет — TArray<uint32> PushData;
1961   Вызывает PushData.Reserve(MaxUniformBuffers)
1963   Объявляет — uint64 GlobalAddressOrFirstBinding = MAX_uint64;
1964   Цикл — for (uint32 UBIndex = 0; UBIndex < MaxUniformBuffers; ++UBIndex)
1966     Объявляет — const FVulkanUniformBuffer* UniformBuffer = ResourceCast(InGlobalResourceBindings.UniformBuffers[UBIndex]);
1967     Если (UniformBuffer)
1969       Вызывает check(UniformBuffer->GetBindlessHandle().IsValid())
1970       Если (UBIndex == 0)
1972         Записывает в GlobalAddressOrFirstBinding значение UniformBuffer->GetBindlessHandle().GetIndex()
1974       Иначе
1976         Вызывает PushData.SetNumZeroed(UBIndex)
1977         Записывает в PushData[UBIndex-1] значение UniformBuffer->GetBindlessHandle().GetIndex()
1982   Вызывает Context.GetCommandBuffer().SetBindingPushConstants(SF_RayGen, GlobalAddressOrFirstBinding, PushData)
1984 Иначе
1986   Объявляет — TArray<VkWriteDescriptorSet, TInlineAllocator<VulkanBindless::MaxUniformBuffersPerStage>> UBWrites;
1987   Объявляет — TArray<VkDescriptorBufferInfo, TInlineAllocator<VulkanBindless::MaxUniformBuffersPerStage>> UBBufferInfos;
1989   Цикл — for (uint32 UBIndex = 0; UBIndex < MaxUniformBuffers; ++UBIndex)
1991     Объявляет — const FVulkanUniformBuffer* UniformBuffer = ResourceCast(InGlobalResourceBindings.UniformBuffers[UBIndex]);
1992     Если (UniformBuffer)
1994       Объявляет — VkDescriptorBufferInfo& BufferInfo = UBBufferInfos.AddZeroed_GetRef();
1995       Записывает в BufferInfo.buffer значение UniformBuffer->GetBufferHandle()
1996       Записывает в BufferInfo.offset значение UniformBuffer->GetOffset()
1997       Записывает в BufferInfo.range значение UniformBuffer->GetSize()
1999       Объявляет — VkWriteDescriptorSet& Write = UBWrites.AddZeroed_GetRef();
2000       Записывает в Write.sType значение VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET
2001       Записывает в Write.dstBinding значение UBIndex
2002       Записывает в Write.descriptorType значение VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
2003       Записывает в Write.descriptorCount значение 1
2004       Записывает в Write.pBufferInfo значение &BufferInfo
2008   Вызывает Device.GetBindlessDescriptorManager()->RegisterUniformBuffers(Context, VK_SHADER_STAGE_RAYGEN_BIT_KHR, UBWrites)
```

<a id="sym-1599843"></a>

## FVulkanCommandListContext::RHIRayTraceDispatch

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2012 · function

```
void FVulkanCommandListContext::RHIRayTraceDispatch(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * InRayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & InGlobalResourceBindings,uint32 InWidth,uint32 InHeight)
```

AST · строки 2012–2041

```
2019 Объявляет — const FVulkanRayTracingPipelineState* Pipeline = ResourceCast(InRayTracingPipelineState);
2020 Объявляет — FVulkanRayTracingShader* RayGenShader = ResourceCast(InRayGenShader);
2021 Объявляет — FVulkanRayTracingShaderTable* ShaderTable = ResourceCast(InSBT);
2023 Вызывает Pipeline->FrameCounter.Set(GFrameNumberRenderThread)
2025 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
2026 Вызывает checkf(!Pipeline->IsPartialPipeline(), TEXT("Attempting to bind partial pipeline, these can't be used for rendering."))
2027 Вызывает VulkanRHI::vkCmdBindPipeline(CommandBuffer.GetHandle(), VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR, Pipeline->GetPipeline())
2029 Вызывает checkSlow(InRayGenShader->GetFrequency() == SF_RayGen)
2030 Объявляет — const VkStridedDeviceAddressRegionKHR RayGenRegion = ShaderTable->CommitRayGenShader(*this, Pipeline->GetShaderIndex(RayGenShader), Pipeline->GetShaderHandles(SF_RayGen));
2032 Вызывает SetRayGenResources(Device, *this, InGlobalResourceBindings)
2034 Вызывает VulkanRHI::vkCmdTraceRaysKHR( CommandBuffer.GetHandle(), &RayGenRegion, ShaderTable->GetRegion(SF_RayMiss), ShaderTable->GetRegion(SF_RayHitGroup), ShaderTable->GetRegion(SF_RayCallable), InWidth, InHeight, 1)
```

<a id="sym-1599844"></a>

## FVulkanCommandListContext::RHIRayTraceDispatchIndirect

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2043 · function

```
void FVulkanCommandListContext::RHIRayTraceDispatchIndirect(FRHIRayTracingPipelineState * InRayTracingPipelineState,FRHIRayTracingShader * InRayGenShader,FRHIShaderBindingTable * InSBT,const FRayTracingShaderBindings & InGlobalResourceBindings,FRHIBuffer * InArgumentBuffer,uint32 InArgumentOffset)
```

AST · строки 2043–2075

```
2050 Вызывает checkf(GRHISupportsRayTracingDispatchIndirect, TEXT("RHIRayTraceDispatchIndirect may not be used because it is not supported on this machine."))
2052 Объявляет — const FVulkanRayTracingPipelineState* Pipeline = ResourceCast(InRayTracingPipelineState);
2053 Объявляет — FVulkanRayTracingShader* RayGenShader = ResourceCast(InRayGenShader);
2054 Объявляет — FVulkanRayTracingShaderTable* ShaderTable = ResourceCast(InSBT);
2056 Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
2057 Вызывает checkf(!Pipeline->IsPartialPipeline(), TEXT("Attempting to bind partial pipeline, these can't be used for rendering."))
2058 Вызывает VulkanRHI::vkCmdBindPipeline(CommandBuffer.GetHandle(), VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR, Pipeline->GetPipeline())
2060 Вызывает checkSlow(InRayGenShader->GetFrequency() == SF_RayGen)
2061 Объявляет — const VkStridedDeviceAddressRegionKHR RayGenRegion = ShaderTable->CommitRayGenShader(*this, Pipeline->GetShaderIndex(RayGenShader), Pipeline->GetShaderHandles(SF_RayGen));
2063 Вызывает SetRayGenResources(Device, *this, InGlobalResourceBindings)
2065 Объявляет — FVulkanBuffer* ArgumentBuffer = ResourceCast(InArgumentBuffer);
2066 Объявляет — const VkDeviceAddress IndirectDeviceAddress = ArgumentBuffer->GetDeviceAddress() + InArgumentOffset;
2068 Вызывает VulkanRHI::vkCmdTraceRaysIndirectKHR( CommandBuffer.GetHandle(), &RayGenRegion, ShaderTable->GetRegion(SF_RayMiss), ShaderTable->GetRegion(SF_RayHitGroup), ShaderTable->GetRegion(SF_RayCallable), IndirectDeviceAddress)
```

<a id="sym-1599845"></a>

## SetSystemParametersUB

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2079 · function

```
void SetSystemParametersUB(FVulkanHitGroupSystemParameters & OutSystemParameters,FVulkanRayTracingShaderTable * ShaderTable,uint32 InNumUniformBuffers,FRHIUniformBuffer * const * InUniformBuffers,const FVulkanRayTracingShader * InShader)
```

AST · строки 2079–2106

```
2083 Вызывает check(InShader->GetCodeHeader().UniformBufferInfos.Num() <= (int32)InNumUniformBuffers)
2084 Цикл — for (int32 UBIndex = 0; UBIndex < InShader->GetCodeHeader().UniformBufferInfos.Num(); ++UBIndex)
2086   Объявляет — FVulkanUniformBuffer* UniformBuffer = ResourceCast(InUniformBuffers[UBIndex]);
2088   Объявляет — const FVulkanShaderHeader::FUniformBufferInfo& UniformBufferInfo = InShader->GetCodeHeader().UniformBufferInfos[UBIndex];
2091   Если (!UniformBuffer)
2093     Записывает в UniformBuffer значение GetDummyUB(ShaderTable->GetDevice(), UniformBufferInfo.LayoutHash)
2096   Вызывает check(UniformBuffer)
2097   Вызывает check((UniformBufferInfo.LayoutHash == 0) || (UniformBufferInfo.LayoutHash == UniformBuffer->GetLayout().GetHash()))
2099   Объявляет — const FRHIDescriptorHandle BindlessHandle = UniformBuffer->GetBindlessHandle();
2100   Вызывает check(BindlessHandle.IsValid())
2101   Вызывает check(UniformBufferInfo.BindlessCBIndex < UE_ARRAY_COUNT(OutSystemParameters.BindlessUniformBuffers))
2102   Записывает в OutSystemParameters.BindlessUniformBuffers[UniformBufferInfo.BindlessCBIndex] значение BindlessHandle.GetIndex()
2104   Вызывает ShaderTable->AddUBRef(UniformBuffer)
```

<a id="sym-1599846"></a>

## SetRayTracingHitGroup

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2109 · function

```
void SetRayTracingHitGroup(FVulkanRayTracingShaderTable * ShaderTable,uint32 RecordIndex,FVulkanRayTracingPipelineState * Pipeline,uint32 HitGroupIndex,const FVulkanRayTracingGeometry * Geometry,uint32 GeometrySegmentIndex,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData,uint32 WorkerIndex)
```

AST · строки 2109–2165

```
2118 Ветка препроцессора — #if DO_CHECK
2119   Если (Geometry)
2121     Объявляет — const uint32 NumGeometrySegments = Geometry->GetNumSegments();
2122     Вызывает checkf(GeometrySegmentIndex < NumGeometrySegments, TEXT("Segment %d is out of range for ray tracing geometry '%s' that contains %d segments"), GeometrySegmentIndex, Geometry->DebugName.IsNone() ? TEXT("UNKNOWN") : *Geometry->DebugName.ToString(), NumGeometrySegments)
2127 Объявляет — ERayTracingShaderBindingMode ShaderBindingMode = ShaderTable->GetShaderBindingMode();
2128 Объявляет — ERayTracingHitGroupIndexingMode HitGroupIndexingMode = ShaderTable->GetHitGroupIndexingMode();
2130 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow && Geometry)
2132   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2134     Объявляет — const FVulkanRayTracingShader* Shader = Pipeline->GetVulkanShader(SF_RayHitGroup, HitGroupIndex);
2136     Объявляет — FVulkanHitGroupSystemParameters SystemParameters = Geometry->HitGroupSystemParameters[GeometrySegmentIndex];
2137     Записывает в SystemParameters.RootConstants.UserData значение UserData
2138     Вызывает SetSystemParametersUB(SystemParameters, ShaderTable, NumUniformBuffers, UniformBuffers, Shader)
2140     Вызывает ShaderTable->SetLocalShaderParameters(SF_RayHitGroup, RecordIndex, 0, SystemParameters)
2141     Вызывает ShaderTable->SetLooseParameterData(SF_RayHitGroup, RecordIndex, LooseParameterData, LooseParameterDataSize)
2144   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::Inline))
2147     Объявляет — uint32 NumShaderSlotsPerGeometrySegment = ShaderTable->GetInitializer().NumShaderSlotsPerGeometrySegment;
2148     Если (RecordIndex % NumShaderSlotsPerGeometrySegment == 0)
2151       Объявляет — FVulkanRayTracingGeometryParameters SegmentParameters;
2152       Вызывает Geometry->SetupInlineGeometryParameters(GeometrySegmentIndex, SegmentParameters)
2155       Объявляет — uint32 SegmentIndex = RecordIndex / NumShaderSlotsPerGeometrySegment;
2156       Вызывает ShaderTable->SetInlineGeometryParameters(SegmentIndex, &SegmentParameters, sizeof(FVulkanRayTracingGeometryParameters))
2161 Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
2163   Вызывает ShaderTable->SetSlot(SF_RayHitGroup, RecordIndex, HitGroupIndex, Pipeline->GetShaderHandles(SF_RayHitGroup))
```

<a id="sym-1599847"></a>

## SetGenericSystemParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2168 · function

```
void SetGenericSystemParameters(FVulkanRayTracingShaderTable * ShaderTable,uint32 RecordIndex,FRHIRayTracingPipelineState * InPipeline,uint32 ShaderIndexInPipeline,uint32 NumUniformBuffers,FRHIUniformBuffer * const * UniformBuffers,uint32 LooseParameterDataSize,const void * LooseParameterData,uint32 UserData,const EShaderFrequency ShaderFrequency)
```

AST · строки 2168–2186

```
2175 Объявляет — FVulkanRayTracingPipelineState* Pipeline = ResourceCast(InPipeline);
2176 Объявляет — const FVulkanRayTracingShader* Shader = Pipeline->GetVulkanShader(ShaderFrequency, ShaderIndexInPipeline);
2178 Объявляет — FVulkanHitGroupSystemParameters SystemParameters;
2179 Вызывает FMemory::Memzero(SystemParameters)
2180 Записывает в SystemParameters.RootConstants.UserData значение UserData
2181 Вызывает SetSystemParametersUB(SystemParameters, ShaderTable, NumUniformBuffers, UniformBuffers, Shader)
2182 Вызывает ShaderTable->SetLocalShaderParameters(ShaderFrequency, RecordIndex, 0, SystemParameters)
2183 Вызывает ShaderTable->SetLooseParameterData(ShaderFrequency, RecordIndex, LooseParameterData, LooseParameterDataSize)
2185 Вызывает ShaderTable->SetSlot(ShaderFrequency, RecordIndex, ShaderIndexInPipeline, Pipeline->GetShaderHandles(ShaderFrequency))
```

<a id="sym-1599848"></a>

## FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2189 · function

```
void FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable(FRHIShaderBindingTable * InSBT,FRHIRayTracingPipelineState * InPipeline,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 2189–2272

```
2194 Объявляет — FVulkanRayTracingPipelineState* Pipeline = ResourceCast(InPipeline);
2195 Объявляет — FVulkanRayTracingShaderTable* ShaderTable = ResourceCast(InSBT);
2197 Объявляет — FGraphEventArray TaskList;
2199 Объявляет — const uint32 NumWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
2200 Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, FVulkanRayTracingShaderTable::MaxBindingWorkers) : 1;
2202 Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
2207 Объявляет — TArray<FTaskContext, TInlineAllocator<FVulkanRayTracingShaderTable::MaxBindingWorkers>> TaskContexts;
2208 Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
2210   Вызывает TaskContexts.Add(FTaskContext{ WorkerIndex })
2213 Объявляет — auto BindingTask = [this, Bindings, Pipeline, ShaderTable, BindingType](const FTaskContext& Context, int32 CurrentIndex) { const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex]; if (BindingType == ERayTracingBindingType::HitGroup) { const FVulkanRayTracingGeometry* Geometry = ResourceCast(Binding.Geometry); if (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear) { SetRayTracingHitGroup( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Geometry, Binding.SegmentIndex, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex); } else { // Only transient SBT support for Vulkan right now (otherwise hit record data might need to be cleared) check(ShaderTable->GetInitializer().Lifetime == ERayTracingShaderBindingTableLifetime::Transient); } } else if (BindingType == ERayTracingBindingType::CallableShader) { SetGenericSystemParameters( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, SF_RayCallable); } else if (BindingType == ERayTracingBindingType::MissShader) { SetGenericSystemParameters( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, SF_RayMiss); } else { checkNoEntry(); } };
2269 Объявляет — const int32 ItemsPerTask = 1024;
2271 Вызывает ParallelForWithExistingTaskContext(TEXT("SetRayTracingBindings"), MakeArrayView(TaskContexts), NumBindings, ItemsPerTask, BindingTask)
```

<a id="sym-1599849"></a>

## FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable::__anon5d38f63b0a02

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.cpp, строка 2214 · function

```
FVulkanCommandListContext::RHISetBindingsOnShaderBindingTable::__anon5d38f63b0a02(const FTaskContext& Context, int32 CurrentIndex)
```

Лямбда AST · строки 2214–2264

```
2213 Захват лямбды — [this, Bindings, Pipeline, ShaderTable, BindingType]
2215 Объявляет — const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex];
2217 Если (BindingType == ERayTracingBindingType::HitGroup)
2219   Объявляет — const FVulkanRayTracingGeometry* Geometry = ResourceCast(Binding.Geometry);
2221   Если (Binding.BindingType != ERayTracingLocalShaderBindingType::Clear)
2223     Вызывает SetRayTracingHitGroup( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Geometry, Binding.SegmentIndex, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, Context.WorkerIndex)
2234   Иначе
2237     Вызывает check(ShaderTable->GetInitializer().Lifetime == ERayTracingShaderBindingTableLifetime::Transient)
2240 Иначе
2240   Если (BindingType == ERayTracingBindingType::CallableShader)
2242     Вызывает SetGenericSystemParameters( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, SF_RayCallable)
2250   Иначе
2250     Если (BindingType == ERayTracingBindingType::MissShader)
2252       Вызывает SetGenericSystemParameters( ShaderTable, Binding.RecordIndex, Pipeline, Binding.ShaderIndexInPipeline, Binding.NumUniformBuffers, Binding.UniformBuffers, Binding.LooseParameterDataSize, Binding.LooseParameterData, Binding.UserData, SF_RayMiss)
2260     Иначе
2262       Вызывает checkNoEntry()
```

<a id="sym-1599850"></a>

## FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 21 · prototype

```
bool FVulkanRayTracingPlatform::CheckVulkanInstanceFunctions(VkInstance inInstance)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599764)

<a id="sym-1599851"></a>

## FVkRtTLASBuildData::FVkRtTLASBuildData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 42 · function

```
FVkRtTLASBuildData::FVkRtTLASBuildData()
```

AST · строки 42–47

```
44 Вызывает ZeroVulkanStruct(Geometry, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR)
45 Вызывает ZeroVulkanStruct(GeometryInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR)
46 Вызывает ZeroVulkanStruct(SizesInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR)
```

<a id="sym-1599852"></a>

## FVkRtBLASBuildData::FVkRtBLASBuildData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 56 · function

```
FVkRtBLASBuildData::FVkRtBLASBuildData()
```

AST · строки 56–60

```
58 Вызывает ZeroVulkanStruct(GeometryInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR)
59 Вызывает ZeroVulkanStruct(SizesInfo, VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR)
```

<a id="sym-1599853"></a>

## FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 72 · prototype

```
FVulkanRayTracingShaderTable::FVulkanRayTracingShaderTable(FRHICommandListBase & RHICmdList,FVulkanDevice & InDevice,const FRayTracingShaderBindingTableInitializer & InInitializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599787)

<a id="sym-1599854"></a>

## FVulkanRayTracingShaderTable::~FVulkanRayTracingShaderTable

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 73 · prototype

```
FVulkanRayTracingShaderTable::~FVulkanRayTracingShaderTable()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599789)

<a id="sym-1599855"></a>

## FVulkanRayTracingShaderTable::ReleaseLocalBuffers

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 75 · prototype

```
void FVulkanRayTracingShaderTable::ReleaseLocalBuffers()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599790)

<a id="sym-1599856"></a>

## FVulkanRayTracingShaderTable::GetRegion

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 77 · prototype

```
const VkStridedDeviceAddressRegionKHR * FVulkanRayTracingShaderTable::GetRegion(EShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599793)

<a id="sym-1599857"></a>

## FVulkanRayTracingShaderTable::SetSlot

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 79 · prototype

```
void FVulkanRayTracingShaderTable::SetSlot(EShaderFrequency Frequency,uint32 DstSlot,uint32 SrcHandleIndex,TConstArrayView<uint8> SrcHandleData)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599794)

<a id="sym-1599858"></a>

## FVulkanRayTracingShaderTable::CommitRayGenShader

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 81 · prototype

```
VkStridedDeviceAddressRegionKHR FVulkanRayTracingShaderTable::CommitRayGenShader(FVulkanCommandListContext & Context,uint32 SrcHandleIndex,TConstArrayView<uint8> SrcHandleData)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599795)

<a id="sym-1599859"></a>

## FVulkanRayTracingShaderTable::SetLocalShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 84 · function

```
void FVulkanRayTracingShaderTable::SetLocalShaderParameters(EShaderFrequency Frequency,uint32 RecordIndex,uint32 InOffsetWithinRootSignature,const T & Parameters)
```

AST · строки 84–87

```
86 Вызывает SetLocalShaderParameters(Frequency, RecordIndex, InOffsetWithinRootSignature, &Parameters, sizeof(Parameters))
```

<a id="sym-1599860"></a>

## FVulkanRayTracingShaderTable::SetLocalShaderParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 89 · prototype

```
void FVulkanRayTracingShaderTable::SetLocalShaderParameters(EShaderFrequency Frequency,uint32 RecordIndex,uint32 OffsetWithinRecord,const void * InData,uint32 InDataSize)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599796)

<a id="sym-1599861"></a>

## FVulkanRayTracingShaderTable::SetLooseParameterData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 91 · function

```
void FVulkanRayTracingShaderTable::SetLooseParameterData(EShaderFrequency Frequency,uint32 RecordIndex,const void * InData,uint32 InDataSize)
```

AST · строки 91–99

```
93 Если (InData && InDataSize)
96   Объявляет — const uint32 LooseParameterDataOffset = Align(sizeof(FVulkanHitGroupSystemParameters), 4);
97   Вызывает SetLocalShaderParameters(Frequency, RecordIndex, LooseParameterDataOffset, InData, InDataSize)
```

<a id="sym-1599862"></a>

## FVulkanRayTracingShaderTable::SetInlineGeometryParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 101 · prototype

```
void FVulkanRayTracingShaderTable::SetInlineGeometryParameters(uint32 SegmentIndex,const void * InData,uint32 InDataSize)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599797)

<a id="sym-1599863"></a>

## FVulkanRayTracingShaderTable::Commit

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 103 · prototype

```
void FVulkanRayTracingShaderTable::Commit(FVulkanCommandListContext & Context,FRHIBuffer * InlineBindingDataBuffer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599800)

<a id="sym-1599864"></a>

## FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 105 · prototype

```
FRHISizeAndStride FVulkanRayTracingShaderTable::GetInlineBindingDataSizeAndStride() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1600.md#sym-1599798) · [вариант 2](symbols-1600.md#sym-1599799)

<a id="sym-1599865"></a>

## FVulkanRayTracingShaderTable::AddUBRef

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 107 · function

```
void FVulkanRayTracingShaderTable::AddUBRef(FRHIUniformBuffer * UB)
```

Передаёт управление ReferencedUniformBuffers.AddUnique с аргументами UB. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает ReferencedUniformBuffers.AddUnique(UB)
```

<a id="sym-1599866"></a>

## FVulkanRayTracingShaderTable::GetUBRefs

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 112 · function

```
TArrayView<TRefCountPtr<FRHIUniformBuffer>> FVulkanRayTracingShaderTable::GetUBRefs()
```

AST · строки 112–115

```
114 Возвращает ReferencedUniformBuffers
```

<a id="sym-1599867"></a>

## FVulkanRayTracingShaderTable::GetHitGroupIndexingMode

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 117 · function

```
ERayTracingHitGroupIndexingMode FVulkanRayTracingShaderTable::GetHitGroupIndexingMode() const
```

AST · строки 117–120

```
119 Возвращает HitGroupIndexingMode
```

<a id="sym-1599868"></a>

## FVulkanRayTracingShaderTable::GetShaderBindingMode

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 122 · function

```
ERayTracingShaderBindingMode FVulkanRayTracingShaderTable::GetShaderBindingMode() const
```

AST · строки 122–125

```
124 Возвращает ShaderBindingMode
```

<a id="sym-1599869"></a>

## FVulkanRayTracingShaderTable::GetDevice

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 127 · function

```
FVulkanDevice & FVulkanRayTracingShaderTable::GetDevice()
```

Границы Ctags · строки 127–130

```
129 Возвращает Device
```

<a id="sym-1599870"></a>

## FVulkanRayTracingShaderTable::FVulkanShaderTableAllocation::FVulkanShaderTableAllocation

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 141 · function

```
FVulkanRayTracingShaderTable::FVulkanShaderTableAllocation::FVulkanShaderTableAllocation()
```

Передаёт управление FMemory::Memzero с аргументами Region. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает FMemory::Memzero(Region)
```

<a id="sym-1599871"></a>

## FVulkanRayTracingShaderTable::GetAlloc

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 160 · prototype

```
FVulkanShaderTableAllocation & FVulkanRayTracingShaderTable::GetAlloc(EShaderFrequency Frequency)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599792)

<a id="sym-1599872"></a>

## FVulkanRayTracingShaderTable::ReleaseLocalBuffer

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 161 · prototype

```
void FVulkanRayTracingShaderTable::ReleaseLocalBuffer(FVulkanDevice & Device,FVulkanShaderTableAllocation & Alloc)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599791)

<a id="sym-1599873"></a>

## FVulkanRayTracingGeometry::FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 187 · prototype

```
FVulkanRayTracingGeometry::FVulkanRayTracingGeometry(ENoInit)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599772)

<a id="sym-1599874"></a>

## FVulkanRayTracingGeometry::FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 188 · prototype

```
FVulkanRayTracingGeometry::FVulkanRayTracingGeometry(FRHICommandListBase & RHICmdList,const FRayTracingGeometryInitializer & Initializer,FVulkanDevice * InDevice)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599773)

<a id="sym-1599875"></a>

## FVulkanRayTracingGeometry::~FVulkanRayTracingGeometry

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 189 · prototype

```
FVulkanRayTracingGeometry::~FVulkanRayTracingGeometry()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599774)

<a id="sym-1599876"></a>

## FVulkanRayTracingGeometry::GetDeviceAddress

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 191 · function

```
VkDeviceAddress FVulkanRayTracingGeometry::GetDeviceAddress() const
```

AST · строки 191–191

```
191 Возвращает Address
```

<a id="sym-1599877"></a>

## FVulkanRayTracingGeometry::GetAccelerationStructureAddress

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 194 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingAccelerationStructureAddress FVulkanRayTracingGeometry::GetAccelerationStructureAddress(uint64 GPUIndex) const
```

Возвращает результат GetDeviceAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает GetDeviceAddress()
```

<a id="sym-1599878"></a>

## FVulkanRayTracingGeometry::Swap

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 197 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FVulkanRayTracingGeometry::Swap(FVulkanRayTracingGeometry & Other)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599775)

<a id="sym-1599879"></a>

## FVulkanRayTracingGeometry::RemoveCompactionRequest

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 202 · prototype

```
void FVulkanRayTracingGeometry::RemoveCompactionRequest()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599776)

<a id="sym-1599880"></a>

## FVulkanRayTracingGeometry::CompactAccelerationStructure

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 203 · prototype

```
void FVulkanRayTracingGeometry::CompactAccelerationStructure(FVulkanCommandBuffer & CmdBuffer,uint64 InSizeAfterCompaction)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599777)

<a id="sym-1599881"></a>

## FVulkanRayTracingGeometry::SetupHitGroupSystemParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 205 · prototype

```
void FVulkanRayTracingGeometry::SetupHitGroupSystemParameters()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599778)

<a id="sym-1599882"></a>

## FVulkanRayTracingGeometry::ReleaseBindlessHandles

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 206 · prototype

```
void FVulkanRayTracingGeometry::ReleaseBindlessHandles()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599780)

<a id="sym-1599883"></a>

## FVulkanRayTracingGeometry::SetupInlineGeometryParameters

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 208 · prototype

```
void FVulkanRayTracingGeometry::SetupInlineGeometryParameters(uint32 GeometrySegmentIndex,FVulkanRayTracingGeometryParameters & Parameters) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599781)

<a id="sym-1599884"></a>

## FVulkanRayTracingScene::FVulkanRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 231 · prototype

```
FVulkanRayTracingScene::FVulkanRayTracingScene(FRayTracingSceneInitializer Initializer,FVulkanDevice & InDevice)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599783)

<a id="sym-1599885"></a>

## FVulkanRayTracingScene::~FVulkanRayTracingScene

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 232 · prototype

```
FVulkanRayTracingScene::~FVulkanRayTracingScene()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599784)

<a id="sym-1599886"></a>

## FVulkanRayTracingScene::GetInitializer

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 234 · function

```
const FRayTracingSceneInitializer & FVulkanRayTracingScene::GetInitializer() const
```

Границы Ctags · строки 234–234

```
234 Возвращает Initializer
```

<a id="sym-1599887"></a>

## FVulkanRayTracingScene::BindBuffer

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 236 · prototype

```
void FVulkanRayTracingScene::BindBuffer(FRHIBuffer * InBuffer,uint32 InBufferOffset)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599785)

<a id="sym-1599888"></a>

## FVulkanRayTracingScene::IsBuilt

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 238 · function

```
bool FVulkanRayTracingScene::IsBuilt() const
```

AST · строки 238–241

```
240 Возвращает bBuilt
```

<a id="sym-1599889"></a>

## FVulkanRayTracingPipelineState::UE_NONCOPYABLE

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 277 · prototype

```
FVulkanRayTracingPipelineState::UE_NONCOPYABLE(FVulkanRayTracingPipelineState)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1599890"></a>

## FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 278 · prototype

```
FVulkanRayTracingPipelineState::FVulkanRayTracingPipelineState(FVulkanDevice & InDevice,const FRayTracingPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599824)

<a id="sym-1599891"></a>

## FVulkanRayTracingPipelineState::~FVulkanRayTracingPipelineState

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 279 · prototype

```
FVulkanRayTracingPipelineState::~FVulkanRayTracingPipelineState()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599827)

<a id="sym-1599892"></a>

## FVulkanRayTracingPipelineState::GetPipeline

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 281 · function

```
VkPipeline FVulkanRayTracingPipelineState::GetPipeline() const
```

AST · строки 281–284

```
283 Возвращает Pipeline
```

<a id="sym-1599893"></a>

## FVulkanRayTracingPipelineState::IsPartialPipeline

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 286 · function

```
bool FVulkanRayTracingPipelineState::IsPartialPipeline() const
```

AST · строки 286–289

```
288 Возвращает bIsPartialPipeline
```

<a id="sym-1599894"></a>

## FVulkanRayTracingPipelineState::GetShaderIndex

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 291 · prototype

```
int32 FVulkanRayTracingPipelineState::GetShaderIndex(const FVulkanRayTracingShader * Shader) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599829)

<a id="sym-1599895"></a>

## FVulkanRayTracingPipelineState::GetVulkanShader

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 292 · prototype

```
const FVulkanRayTracingShader * FVulkanRayTracingPipelineState::GetVulkanShader(EShaderFrequency Frequency,int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599830)

<a id="sym-1599896"></a>

## FVulkanRayTracingPipelineState::GetVulkanShaderNum

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 293 · prototype

```
int32 FVulkanRayTracingPipelineState::GetVulkanShaderNum(EShaderFrequency Frequency) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599831)

<a id="sym-1599897"></a>

## FVulkanRayTracingPipelineState::GetShaderHandles

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 294 · prototype

```
const TArray<uint8> & FVulkanRayTracingPipelineState::GetShaderHandles(EShaderFrequency Frequency) const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599832)

<a id="sym-1599898"></a>

## FVulkanRayTracingPipelineState::GetShaderData

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 305 · prototype

```
const ShaderData & FVulkanRayTracingPipelineState::GetShaderData(EShaderFrequency Frequency) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1761](symbols-1600.md#sym-1599830) · [строка 1766](symbols-1600.md#sym-1599831) · [строка 1771](symbols-1600.md#sym-1599832)

<a id="sym-1599899"></a>

## FVulkanRayTracingCompactedSizeQueryPool::FVulkanRayTracingCompactedSizeQueryPool

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 326 · prototype

```
FVulkanRayTracingCompactedSizeQueryPool::FVulkanRayTracingCompactedSizeQueryPool(FVulkanDevice & InDevice,uint32 InMaxQueries)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599833)

<a id="sym-1599900"></a>

## FVulkanRayTracingCompactedSizeQueryPool::EndBatch

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 328 · prototype

```
void FVulkanRayTracingCompactedSizeQueryPool::EndBatch(FVulkanCommandListContext & CommandContext)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599834)

<a id="sym-1599901"></a>

## FVulkanRayTracingCompactedSizeQueryPool::TryGetResults

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 329 · prototype

```
bool FVulkanRayTracingCompactedSizeQueryPool::TryGetResults(uint32 NumResults)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599836)

<a id="sym-1599902"></a>

## FVulkanRayTracingCompactedSizeQueryPool::Reset

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 330 · prototype

```
void FVulkanRayTracingCompactedSizeQueryPool::Reset()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599835)

<a id="sym-1599903"></a>

## FVulkanRayTracingCompactionRequestHandler::FVulkanRayTracingCompactionRequestHandler

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 342 · prototype

```
FVulkanRayTracingCompactionRequestHandler FVulkanRayTracingCompactionRequestHandler::FVulkanRayTracingCompactionRequestHandler(FVulkanDevice & InDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1599904"></a>

## FVulkanRayTracingCompactionRequestHandler::~FVulkanRayTracingCompactionRequestHandler

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 343 · prototype

```
FVulkanRayTracingCompactionRequestHandler::~FVulkanRayTracingCompactionRequestHandler()
```

[Разбор связанной реализации](symbols-1600.md#sym-1599838)

<a id="sym-1599905"></a>

## FVulkanRayTracingCompactionRequestHandler::RequestCompact

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 345 · prototype

```
void FVulkanRayTracingCompactionRequestHandler::RequestCompact(FVulkanRayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599839)

<a id="sym-1599906"></a>

## FVulkanRayTracingCompactionRequestHandler::ReleaseRequest

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 346 · prototype

```
bool FVulkanRayTracingCompactionRequestHandler::ReleaseRequest(FVulkanRayTracingGeometry * InRTGeometry)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599840)

<a id="sym-1599907"></a>

## FVulkanRayTracingCompactionRequestHandler::Update

Source/Runtime/VulkanRHI/Private/VulkanRayTracing.h, строка 348 · prototype

```
void FVulkanRayTracingCompactionRequestHandler::Update(FVulkanCommandListContext & InCommandContext)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599841)

<a id="sym-1599908"></a>

## FVulkanCommandListContext::PrepareRenderPassForPSOCreation

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 57 · function

```
FVulkanRenderPass * FVulkanCommandListContext::PrepareRenderPassForPSOCreation(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 57–61

```
59 Объявляет — FVulkanRenderTargetLayout RTLayout(Initializer);
60 Возвращает PrepareRenderPassForPSOCreation(RTLayout)
```

<a id="sym-1599909"></a>

## FVulkanCommandListContext::PrepareRenderPassForPSOCreation

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 63 · function

```
FVulkanRenderPass * FVulkanCommandListContext::PrepareRenderPassForPSOCreation(const FVulkanRenderTargetLayout & RTLayout)
```

AST · строки 63–68

```
65 Объявляет — FVulkanRenderPass* RenderPass = nullptr;
66 Записывает в RenderPass значение Device.GetRenderPassManager().GetOrCreateRenderPass(RTLayout)
67 Возвращает RenderPass
```

<a id="sym-1599910"></a>

## ConvertRawDataToFColor

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 70 · function

```
void ConvertRawDataToFColor(VkFormat VulkanFormat,uint32 DestWidth,uint32 DestHeight,uint8 * In,uint32 SrcPitch,FColor * Dest,const FReadSurfaceDataFlags & InFlags)
```

AST · строки 70–124

```
72 Объявляет — const bool bLinearToGamma = InFlags.GetLinearToGamma();
73 Выбор ветви — switch (VulkanFormat)
75   Ветка VK_FORMAT_R32G32B32A32_SFLOAT
76     Вызывает ConvertRawR32G32B32A32DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest, bLinearToGamma)
77     Выходит из ближайшего цикла или switch — break;
79   Ветка VK_FORMAT_R16G16B16A16_SFLOAT
80     Вызывает ConvertRawR16G16B16A16FDataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest, bLinearToGamma)
81     Выходит из ближайшего цикла или switch — break;
83   Ветка VK_FORMAT_B10G11R11_UFLOAT_PACK32
84     Вызывает ConvertRawR11G11B10DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest, bLinearToGamma)
85     Выходит из ближайшего цикла или switch — break;
87   Ветка VK_FORMAT_A2B10G10R10_UNORM_PACK32
88     Вызывает ConvertRawR10G10B10A2DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
89     Выходит из ближайшего цикла или switch — break;
91   Ветка VK_FORMAT_R8G8B8A8_UNORM
92     Вызывает ConvertRawR8G8B8A8DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка VK_FORMAT_R16G16B16A16_UNORM
96     Вызывает ConvertRawR16G16B16A16DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest, bLinearToGamma)
97     Выходит из ближайшего цикла или switch — break;
99   Ветка VK_FORMAT_B8G8R8A8_UNORM
100     Вызывает ConvertRawB8G8R8A8DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка VK_FORMAT_R8_UNORM
104     Вызывает ConvertRawR8DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка VK_FORMAT_R8G8_UNORM
108     Вызывает ConvertRawR8G8DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
109     Выходит из ближайшего цикла или switch — break;
111   Ветка VK_FORMAT_R16_UNORM
112     Вызывает ConvertRawR16DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
113     Выходит из ближайшего цикла или switch — break;
115   Ветка VK_FORMAT_R16G16_UNORM
116     Вызывает ConvertRawR16G16DataToFColor(DestWidth, DestHeight, In, SrcPitch, Dest)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка default
120     Вызывает checkf(false, TEXT("Unsupported format [%d] for conversion to FColor!"), (uint32)VulkanFormat)
121     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599911"></a>

## ConvertRawDataToFLinearColor

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 126 · function

```
void ConvertRawDataToFLinearColor(VkFormat VulkanFormat,uint32 DestWidth,uint32 DestHeight,uint8 * In,uint32 SrcPitch,FLinearColor * Dest,const FReadSurfaceDataFlags & InFlags)
```

AST · строки 126–174

```
128 Выбор ветви — switch (VulkanFormat)
130   Ветка VK_FORMAT_R32G32B32A32_SFLOAT
131     Вызывает ConvertRawR32G32B32A32DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest, InFlags)
132     Выходит из ближайшего цикла или switch — break;
134   Ветка VK_FORMAT_R16G16B16A16_SFLOAT
135     Вызывает ConvertRawR16G16B16A16FDataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest, InFlags)
136     Выходит из ближайшего цикла или switch — break;
138   Ветка VK_FORMAT_R16_SFLOAT
139     Вызывает ConvertRawR16FDataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
140     Выходит из ближайшего цикла или switch — break;
142   Ветка VK_FORMAT_B10G11R11_UFLOAT_PACK32
143     Вызывает ConvertRawR11G11B10FDataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
144     Выходит из ближайшего цикла или switch — break;
146   Ветка VK_FORMAT_A2B10G10R10_UNORM_PACK32
147     Вызывает ConvertRawA2B10G10R10DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
148     Выходит из ближайшего цикла или switch — break;
150   Ветка VK_FORMAT_R8G8B8A8_UNORM
151     Вызывает ConvertRawR8G8B8A8DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
152     Выходит из ближайшего цикла или switch — break;
154   Ветка VK_FORMAT_R16G16B16A16_UNORM
155     Вызывает ConvertRawR16G16B16A16DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
156     Выходит из ближайшего цикла или switch — break;
158   Ветка VK_FORMAT_B8G8R8A8_UNORM
159     Вызывает ConvertRawB8G8R8A8DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
160     Выходит из ближайшего цикла или switch — break;
162   Ветка VK_FORMAT_R16G16_UNORM
163     Вызывает ConvertRawR16G16DataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
164     Выходит из ближайшего цикла или switch — break;
166   Ветка VK_FORMAT_R16_UNORM
167     Вызывает ConvertRawR16UDataToFLinearColor(DestWidth, DestHeight, In, SrcPitch, Dest)
168     Выходит из ближайшего цикла или switch — break;
170   Ветка default
171     Вызывает checkf(false, TEXT("Unsupported format [%d] for conversion to FLinearColor!"), (uint32)VulkanFormat)
172     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599912"></a>

## ReadSurfaceData

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 177 · function

```
void ReadSurfaceData(FVulkanDevice * Device,FRHITexture * TextureRHI,FIntRect Rect,TArray<ColorType> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 177–310

```
179 Если (Rect.Width() == 0 || Rect.Height() == 0)
181   Вызывает OutData.Empty()
182   Завершает вызов без значения
185 Если (!ensure(TextureRHI))
187   Вызывает OutData.SetNumUninitialized(Rect.Width() * Rect.Height())
188   Вызывает FMemory::Memzero(OutData.GetData(), sizeof(ColorType) * OutData.Num())
189   Завершает вызов без значения
192 Вызывает checkf((!TextureRHI->GetDesc().IsTextureCube()) || (InFlags.GetCubeFace() == CubeFace_MAX), TEXT("Cube faces not supported yet."))
193 Вызывает checkf(((Rect.Max.X > 0) && (Rect.Min.X >=0) && (Rect.Max.X >= Rect.Min.X)), TEXT("Width must be positive."))
194 Вызывает checkf(((Rect.Max.Y > 0) && (Rect.Min.Y >= 0) && (Rect.Max.Y >= Rect.Min.Y)), TEXT("Height must be positive."))
196 Объявляет — const uint32 DestWidth = Rect.Max.X - Rect.Min.X;
197 Объявляет — const uint32 DestHeight = Rect.Max.Y - Rect.Min.Y;
198 Объявляет — const uint32 NumRequestedPixels = DestWidth * DestHeight;
199 Вызывает OutData.SetNumUninitialized(NumRequestedPixels)
200 Если (GIgnoreCPUReads)
203   Вызывает FMemory::Memzero(OutData.GetData(), NumRequestedPixels * sizeof(ColorType))
204   Завершает вызов без значения
207 Объявляет — const FRHITextureDesc& Desc = TextureRHI->GetDesc();
208 Выбор ветви — switch (Desc.Dimension)
210   Ветка ETextureDimension::Texture2D
211   Ветка ETextureDimension::Texture2DArray
215     Выходит из ближайшего цикла или switch — break;
217   Ветка default
219     Вызывает FMemory::Memzero(OutData.GetData(), NumRequestedPixels * sizeof(ColorType))
220     Завершает вызов без значения
223 Объявляет — FVulkanTexture& Surface = *ResourceCast(TextureRHI);
227 Объявляет — const uint32 PixelByteSize = VulkanRHI::GetNumBitsPerPixel(Surface.StorageFormat) / 8;
228 Вызывает checkf(GPixelFormats[TextureRHI->GetFormat()].Supported && (PixelByteSize > 0), TEXT("Trying to read from unsupported format."))
229 Объявляет — const uint32 BufferSize = NumRequestedPixels * PixelByteSize;
232 Объявляет — const uint32 MipLevel = InFlags.GetMip();
233 Объявляет — const uint32 MipSizeX = FMath::Max(Desc.Extent.X >> MipLevel, 1);
234 Объявляет — const uint32 MipSizeY = FMath::Max(Desc.Extent.Y >> MipLevel, 1);
235 Вызывает checkf((Rect.Max.X <= (int32)MipSizeX) && (Rect.Max.Y <= (int32)MipSizeY), TEXT("The specified Rect [%dx%d] extends beyond this Mip [%dx%d]."), Rect.Max.X, Rect.Max.Y, MipSizeX, MipSizeY)
237 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
238 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = nullptr;
239 Объявляет — const bool bCPUReadback = EnumHasAllFlags(Surface.GetDesc().Flags, TexCreate_CPUReadback);
241 Если (!bCPUReadback)
243   Записывает в StagingBuffer значение Device->GetStagingManager().AcquireBuffer(BufferSize, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT)
244   Вызывает ensure(StagingBuffer->GetSize() >= BufferSize)
246   Объявляет — VkBufferImageCopy CopyRegion;
247   Вызывает FMemory::Memzero(CopyRegion)
249   Записывает в CopyRegion.imageSubresource.aspectMask значение Surface.GetFullAspectMask()
250   Записывает в CopyRegion.imageSubresource.mipLevel значение MipLevel
251   Записывает в CopyRegion.imageSubresource.baseArrayLayer значение InFlags.GetArrayIndex()
252   Записывает в CopyRegion.imageSubresource.layerCount значение 1
253   Записывает в CopyRegion.imageOffset.x значение Rect.Min.X
254   Записывает в CopyRegion.imageOffset.y значение Rect.Min.Y
255   Записывает в CopyRegion.imageExtent.width значение DestWidth
256   Записывает в CopyRegion.imageExtent.height значение DestHeight
257   Записывает в CopyRegion.imageExtent.depth значение 1
259   Вызывает RHICmdList.EnqueueLambda([CopyRegion, StagingBuffer, &Surface](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), Surface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion); FVulkanPipelineBarrier AfterBarrier; AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT); AfterBarrier.Execute(&CommandBuffer); })
272 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
274 Объявляет — uint8* In;
275 Объявляет — uint32 SrcPitch;
276 Если (bCPUReadback)
279   Записывает в In значение (uint8*)Surface.GetMappedPointer() + ((Rect.Min.Y * MipSizeX + Rect.Min.X) * PixelByteSize)
280   Записывает в SrcPitch значение MipSizeX * PixelByteSize
282 Иначе
285   Вызывает StagingBuffer->InvalidateMappedMemory()
286   Записывает в In значение (uint8*)StagingBuffer->GetMappedPointer()
287   Записывает в SrcPitch значение DestWidth * PixelByteSize
290 Объявляет — ColorType* Dest = OutData.GetData();
291 Если (std::is_same_v<FLinearColor, ColorType>)
293   Вызывает ConvertRawDataToFLinearColor(Surface.StorageFormat, DestWidth, DestHeight, In, SrcPitch, Dest, InFlags)
295 Иначе
295   Если (std::is_same_v<FColor, ColorType>)
297     Вызывает ConvertRawDataToFColor(Surface.StorageFormat, DestWidth, DestHeight, In, SrcPitch, Dest, InFlags)
299   Иначе
302     Вызывает FMemory::Memzero(OutData.GetData(), NumRequestedPixels * sizeof(ColorType))
303     Вызывает checkNoEntry()
306 Если (!bCPUReadback)
308   Вызывает Device->GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer)
```

<a id="sym-1599913"></a>

## ReadSurfaceData::__anon3747ddce0102

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 260 · function

```
ReadSurfaceData::__anon3747ddce0102(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 260–268

```
259 Захват лямбды — [CopyRegion, StagingBuffer, &Surface]
261 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
262 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
263 Вызывает VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), Surface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion)
265 Объявляет — FVulkanPipelineBarrier AfterBarrier;
266 Вызывает AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT)
267 Вызывает AfterBarrier.Execute(&CommandBuffer)
```

<a id="sym-1599914"></a>

## FVulkanDynamicRHI::RHIReadSurfaceData

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 312 · function

```
void FVulkanDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление ReadSurfaceData с аргументами Device, TextureRHI, Rect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает ReadSurfaceData(Device, TextureRHI, Rect, OutData, InFlags)
```

<a id="sym-1599915"></a>

## FVulkanDynamicRHI::RHIReadSurfaceData

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 317 · function

```
void FVulkanDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление ReadSurfaceData с аргументами Device, TextureRHI, Rect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает ReadSurfaceData(Device, TextureRHI, Rect, OutData, InFlags)
```

<a id="sym-1599916"></a>

## FVulkanDynamicRHI::RHIMapStagingSurface

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 322 · function

```
void FVulkanDynamicRHI::RHIMapStagingSurface(FRHITexture * TextureRHI,FRHIGPUFence * FenceRHI,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

AST · строки 322–350

```
324 Объявляет — FVulkanTexture* Texture = ResourceCast(TextureRHI);
326 Если (FenceRHI && !FenceRHI->Poll())
328   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
329   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
333   Вызывает FenceRHI->Wait(RHICmdList, FRHIGPUMask::All())
335 Иначе
337   Если (GVulkanFlushOnMapStaging)
339     Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
340     Вызывает Device->WaitUntilIdle()
345 Вызывает check(EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_CPUReadback))
346 Записывает в OutData значение Texture->GetMappedPointer()
347 Вызывает Texture->InvalidateMappedMemory()
348 Записывает в OutWidth значение Texture->GetSizeX()
349 Записывает в OutHeight значение Texture->GetSizeY()
```

<a id="sym-1599917"></a>

## FVulkanDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 352 · function

```
void FVulkanDynamicRHI::RHIUnmapStagingSurface(FRHITexture * TextureRHI,uint32 GPUIndex)
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-1599918"></a>

## FVulkanDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 356 · function

```
void FVulkanDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 356–465

```
358 Объявляет — auto DoCopyFloat = [](FVulkanDevice* InDevice, const FVulkanTexture& VulkanTexture, uint32 InMipIndex, uint32 SrcBaseArrayLayer, FIntRect InRect, TArray<FFloat16Color>& OutputData) { ensure(VulkanTexture.StorageFormat == VK_FORMAT_R16G16B16A16_SFLOAT); const FRHITextureDesc& Desc = VulkanTexture.GetDesc(); const uint32 NumPixels = (Desc.Extent.X >> InMipIndex) * (Desc.Extent.Y >> InMipIndex); const uint32 Size = NumPixels * sizeof(FFloat16Color); VulkanRHI::FStagingBuffer* StagingBuffer = InDevice->GetStagingManager().AcquireBuffer(Size, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT); // the staging buffer size may be bigger then the size due to alignment, etc. but it must not be smaller! ensure(StagingBuffer->GetSize() >= Size); VkBufferImageCopy CopyRegion; FMemory::Memzero(CopyRegion); //Region.bufferOffset = 0; CopyRegion.bufferRowLength = FMath::Max(1, Desc.Extent.X >> InMipIndex); CopyRegion.bufferImageHeight = FMath::Max(1, Desc.Extent.Y >> InMipIndex); CopyRegion.imageSubresource.aspectMask = VulkanTexture.GetFullAspectMask(); CopyRegion.imageSubresource.mipLevel = InMipIndex; CopyRegion.imageSubresource.baseArrayLayer = SrcBaseArrayLayer; CopyRegion.imageSubresource.layerCount = 1; CopyRegion.imageExtent.width = FMath::Max(1, Desc.Extent.X >> InMipIndex); CopyRegion.imageExtent.height = FMath::Max(1, Desc.Extent.Y >> InMipIndex); CopyRegion.imageExtent.depth = 1; FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get(); RHICmdList.EnqueueLambda([CopyRegion, StagingBuffer, &VulkanTexture](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), VulkanTexture.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion); FVulkanPipelineBarrier AfterBarrier; AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT); AfterBarrier.Execute(&CommandBuffer); }); // We need to execute the command list so we can read the data from the map below RHICmdList.SubmitAndBlockUntilGPUIdle(); StagingBuffer->InvalidateMappedMemory(); uint32 OutWidth = InRect.Max.X - InRect.Min.X; uint32 OutHeight= InRect.Max.Y - InRect.Min.Y; OutputData.SetNumUninitialized(OutWidth * OutHeight); uint32 OutIndex = 0; FFloat16Color* Dest = OutputData.GetData(); void* MappedPointer = StagingBuffer->GetMappedPointer(); for (int32 Row = InRect.Min.Y; Row < InRect.Max.Y; ++Row) { FFloat16Color* Src = (FFloat16Color*)MappedPointer + Row * (Desc.Extent.X >> InMipIndex) + InRect.Min.X; for (int32 Col = InRect.Min.X; Col < InRect.Max.X; ++Col) { OutputData[OutIndex++] = *Src++; } } InDevice->GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer); };
419 Объявляет — FVulkanTexture& Surface = *ResourceCast(TextureRHI);
420 Объявляет — const FRHITextureDesc& Desc = Surface.GetDesc();
422 Если (GIgnoreCPUReads)
425   Объявляет — uint32 NumPixels = 0;
426   Выбор ветви — switch(Desc.Dimension)
428     Ветка ETextureDimension::TextureCubeArray
429     Ветка ETextureDimension::TextureCube
430       Записывает в NumPixels значение (Desc.Extent.X >> MipIndex) * (Desc.Extent.Y >> MipIndex)
431       Выходит из ближайшего цикла или switch — break;
433     Ветка ETextureDimension::Texture2DArray
434     Ветка ETextureDimension::Texture2D
435       Записывает в NumPixels значение (Desc.Extent.X >> MipIndex) * (Desc.Extent.Y >> MipIndex)
436       Выходит из ближайшего цикла или switch — break;
438     Ветка default
439       Вызывает checkNoEntry()
440       Выходит из ближайшего цикла или switch — break;
443   Вызывает OutData.Empty(0)
444   Вызывает OutData.AddZeroed(NumPixels)
446 Иначе
448   Выбор ветви — switch (TextureRHI->GetDesc().Dimension)
450     Ветка ETextureDimension::TextureCubeArray
451     Ветка ETextureDimension::TextureCube
452       Вызывает DoCopyFloat(Device, Surface, MipIndex, CubeFace + 6 * ArrayIndex, Rect, OutData)
453       Выходит из ближайшего цикла или switch — break;
455     Ветка ETextureDimension::Texture2DArray
456     Ветка ETextureDimension::Texture2D
457       Вызывает DoCopyFloat(Device, Surface, MipIndex, ArrayIndex, Rect, OutData)
458       Выходит из ближайшего цикла или switch — break;
460     Ветка default
461       Вызывает checkNoEntry()
462       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1599919"></a>

## FVulkanDynamicRHI::RHIReadSurfaceFloatData::__anon3747ddce0202

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 359 · function

```
FVulkanDynamicRHI::RHIReadSurfaceFloatData::__anon3747ddce0202(FVulkanDevice* InDevice, const FVulkanTexture& VulkanTexture, uint32 InMipIndex, uint32 SrcBaseArrayLayer, FIntRect InRect, TArray<FFloat16Color>& OutputData)
```

Лямбда AST · строки 359–417

```
358 Захват лямбды — []
360 Вызывает ensure(VulkanTexture.StorageFormat == VK_FORMAT_R16G16B16A16_SFLOAT)
362 Объявляет — const FRHITextureDesc& Desc = VulkanTexture.GetDesc();
364 Объявляет — const uint32 NumPixels = (Desc.Extent.X >> InMipIndex) * (Desc.Extent.Y >> InMipIndex);
365 Объявляет — const uint32 Size = NumPixels * sizeof(FFloat16Color);
366 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = InDevice->GetStagingManager().AcquireBuffer(Size, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
369 Вызывает ensure(StagingBuffer->GetSize() >= Size)
371 Объявляет — VkBufferImageCopy CopyRegion;
372 Вызывает FMemory::Memzero(CopyRegion)
374 Записывает в CopyRegion.bufferRowLength значение FMath::Max(1, Desc.Extent.X >> InMipIndex)
375 Записывает в CopyRegion.bufferImageHeight значение FMath::Max(1, Desc.Extent.Y >> InMipIndex)
376 Записывает в CopyRegion.imageSubresource.aspectMask значение VulkanTexture.GetFullAspectMask()
377 Записывает в CopyRegion.imageSubresource.mipLevel значение InMipIndex
378 Записывает в CopyRegion.imageSubresource.baseArrayLayer значение SrcBaseArrayLayer
379 Записывает в CopyRegion.imageSubresource.layerCount значение 1
380 Записывает в CopyRegion.imageExtent.width значение FMath::Max(1, Desc.Extent.X >> InMipIndex)
381 Записывает в CopyRegion.imageExtent.height значение FMath::Max(1, Desc.Extent.Y >> InMipIndex)
382 Записывает в CopyRegion.imageExtent.depth значение 1
384 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
385 Вызывает RHICmdList.EnqueueLambda([CopyRegion, StagingBuffer, &VulkanTexture](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), VulkanTexture.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion); FVulkanPipelineBarrier AfterBarrier; AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT); AfterBarrier.Execute(&CommandBuffer); })
397 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
399 Вызывает StagingBuffer->InvalidateMappedMemory()
401 Объявляет — uint32 OutWidth = InRect.Max.X - InRect.Min.X;
402 Объявляет — uint32 OutHeight= InRect.Max.Y - InRect.Min.Y;
403 Вызывает OutputData.SetNumUninitialized(OutWidth * OutHeight)
404 Объявляет — uint32 OutIndex = 0;
405 Объявляет — FFloat16Color* Dest = OutputData.GetData();
406 Объявляет — void* MappedPointer = StagingBuffer->GetMappedPointer();
407 Цикл — for (int32 Row = InRect.Min.Y; Row < InRect.Max.Y; ++Row)
409   Объявляет — FFloat16Color* Src = (FFloat16Color*)MappedPointer + Row * (Desc.Extent.X >> InMipIndex) + InRect.Min.X;
410   Цикл — for (int32 Col = InRect.Min.X; Col < InRect.Max.X; ++Col)
412     Записывает в OutputData[OutIndex++] значение *Src++
416 Вызывает InDevice->GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer)
```

<a id="sym-1599920"></a>

## FVulkanDynamicRHI::RHIReadSurfaceFloatData::__anon3747ddce0202::__anon3747ddce0302

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 386 · function

```
FVulkanDynamicRHI::RHIReadSurfaceFloatData::__anon3747ddce0202::__anon3747ddce0302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 386–394

```
385 Захват лямбды — [CopyRegion, StagingBuffer, &VulkanTexture]
387 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
388 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
389 Вызывает VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), VulkanTexture.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion)
391 Объявляет — FVulkanPipelineBarrier AfterBarrier;
392 Вызывает AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT)
393 Вызывает AfterBarrier.Execute(&CommandBuffer)
```

<a id="sym-1599921"></a>

## FVulkanDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 467 · function

```
void FVulkanDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect InRect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 467–543

```
469 Объявляет — FVulkanTexture& Surface = *ResourceCast(TextureRHI);
470 Объявляет — const FRHITextureDesc& Desc = Surface.GetDesc();
472 Объявляет — const uint32 SizeX = InRect.Width();
473 Объявляет — const uint32 SizeY = InRect.Height();
474 Объявляет — const uint32 SizeZ = ZMinMax.Y - ZMinMax.X;
475 Объявляет — const uint32 NumPixels = SizeX * SizeY * SizeZ;
476 Объявляет — const uint32 Size = NumPixels * sizeof(FFloat16Color);
479 Вызывает OutData.SetNumUninitialized(Size)
481 Если (GIgnoreCPUReads)
484   Вызывает FMemory::Memzero(OutData.GetData(), Size * sizeof(FFloat16Color))
485   Завершает вызов без значения
488 Вызывает ensure(Surface.StorageFormat == VK_FORMAT_R16G16B16A16_SFLOAT)
490 Объявляет — VulkanRHI::FStagingBuffer* StagingBuffer = Device->GetStagingManager().AcquireBuffer(Size, VK_BUFFER_USAGE_TRANSFER_DST_BIT, VK_MEMORY_PROPERTY_HOST_CACHED_BIT);
492 Вызывает ensure(StagingBuffer->GetSize() >= Size)
494 Объявляет — VkBufferImageCopy CopyRegion;
495 Вызывает FMemory::Memzero(CopyRegion)
497 Записывает в CopyRegion.bufferRowLength значение Desc.Extent.X
498 Записывает в CopyRegion.bufferImageHeight значение Desc.Extent.Y
499 Записывает в CopyRegion.imageSubresource.aspectMask значение Surface.GetFullAspectMask()
502 Записывает в CopyRegion.imageSubresource.layerCount значение 1
503 Записывает в CopyRegion.imageOffset.x значение InRect.Min.X
504 Записывает в CopyRegion.imageOffset.y значение InRect.Min.Y
505 Записывает в CopyRegion.imageOffset.z значение ZMinMax.X
506 Записывает в CopyRegion.imageExtent.width значение SizeX
507 Записывает в CopyRegion.imageExtent.height значение SizeY
508 Записывает в CopyRegion.imageExtent.depth значение SizeZ
510 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
511 Вызывает RHICmdList.EnqueueLambda([CopyRegion, StagingBuffer, &Surface](FRHICommandListBase& ExecutingCmdList) { FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList); FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer(); VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), Surface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion); FVulkanPipelineBarrier AfterBarrier; AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT); AfterBarrier.Execute(&CommandBuffer); })
523 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
525 Вызывает StagingBuffer->InvalidateMappedMemory()
527 Объявляет — FFloat16Color* Dest = OutData.GetData();
528 Цикл — for (int32 Layer = ZMinMax.X; Layer < ZMinMax.Y; ++Layer)
530   Цикл — for (int32 Row = InRect.Min.Y; Row < InRect.Max.Y; ++Row)
532     Объявляет — FFloat16Color* Src = (FFloat16Color*)StagingBuffer->GetMappedPointer() + Layer * SizeX * SizeY + Row * Desc.Extent.X + InRect.Min.X;
533     Цикл — for (int32 Col = InRect.Min.X; Col < InRect.Max.X; ++Col)
535       Записывает в *Dest++ значение *Src++
539 Объявляет — FFloat16Color* End = OutData.GetData() + OutData.Num();
540 Вызывает checkf(Dest <= End, TEXT("Memory overwrite! Calculated total size %d: SizeX %d SizeY %d SizeZ %d; InRect(%d, %d, %d, %d) InZ(%d, %d)"), Size, SizeX, SizeY, SizeZ, InRect.Min.X, InRect.Min.Y, InRect.Max.X, InRect.Max.Y, ZMinMax.X, ZMinMax.Y)
542 Вызывает Device->GetStagingManager().ReleaseBuffer(nullptr, StagingBuffer)
```

<a id="sym-1599922"></a>

## FVulkanDynamicRHI::RHIRead3DSurfaceFloatData::__anon3747ddce0402

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 512 · function

```
FVulkanDynamicRHI::RHIRead3DSurfaceFloatData::__anon3747ddce0402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 512–520

```
511 Захват лямбды — [CopyRegion, StagingBuffer, &Surface]
513 Объявляет — FVulkanCommandListContext& Context = FVulkanCommandListContext::Get(ExecutingCmdList);
514 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
515 Вызывает VulkanRHI::vkCmdCopyImageToBuffer(CommandBuffer.GetHandle(), Surface.Image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, StagingBuffer->GetHandle(), 1, &CopyRegion)
517 Объявляет — FVulkanPipelineBarrier AfterBarrier;
518 Вызывает AfterBarrier.AddMemoryBarrier(VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_HOST_READ_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_HOST_BIT)
519 Вызывает AfterBarrier.Execute(&CommandBuffer)
```

<a id="sym-1599923"></a>

## FVulkanCommandListContext::GetSwapChain

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 545 · function

```
FVulkanSwapChain * FVulkanCommandListContext::GetSwapChain() const
```

AST · строки 545–556

```
547 Объявляет — TArray<FVulkanViewport*>& viewports = FVulkanDynamicRHI::Get().GetViewports();
548 Объявляет — uint32 numViewports = viewports.Num();
550 Если (viewports.Num() == 0)
552   Возвращает nullptr
555 Возвращает viewports[0]->GetSwapChain()
```

<a id="sym-1599924"></a>

## FVulkanCommandListContext::IsSwapchainImage

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 558 · function

```
bool FVulkanCommandListContext::IsSwapchainImage(FRHITexture * InTexture) const
```

AST · строки 558–577

```
560 Объявляет — TArray<FVulkanViewport*>& Viewports = FVulkanDynamicRHI::Get().GetViewports();
561 Объявляет — uint32 NumViewports = Viewports.Num();
563 Цикл — for (uint32 i = 0; i < NumViewports; i++)
565   Объявляет — VkImage Image = ResourceCast(InTexture)->Image;
566   Объявляет — uint32 BackBufferImageCount = Viewports[i]->GetBackBufferImageCount();
568   Цикл — for (uint32 SwapchainImageIdx = 0; SwapchainImageIdx < BackBufferImageCount; SwapchainImageIdx++)
570     Если (Image == Viewports[i]->GetBackBufferImage(SwapchainImageIdx))
572       Возвращает true
576 Возвращает false
```

<a id="sym-1599925"></a>

## FVulkanCommandListContext::ExtractDepthStencilLayouts

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 579 · function

```
void FVulkanCommandListContext::ExtractDepthStencilLayouts(const FRHIRenderPassInfo & InInfo,VkImageLayout & OutDepthLayout,VkImageLayout & OutStencilLayout)
```

AST · строки 579–622

```
581 Объявляет — FRHITexture* DSTexture = InInfo.DepthStencilRenderTarget.DepthStencilTarget;
582 Если (DSTexture)
584   Объявляет — const bool bNeedsAllPlanes = Device.NeedsAllPlanes();
586   Объявляет — FVulkanTexture& VulkanTexture = *ResourceCast(DSTexture);
587   Объявляет — const VkImageAspectFlags AspectFlags = VulkanTexture.GetFullAspectMask();
589   Объявляет — const FExclusiveDepthStencil ExclusiveDepthStencil = InInfo.DepthStencilRenderTarget.ExclusiveDepthStencil;
590   Если (VKHasAnyFlags(AspectFlags, VK_IMAGE_ASPECT_DEPTH_BIT))
592     Если (ExclusiveDepthStencil.IsDepthWrite())
594       Записывает в OutDepthLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
596     Иначе
596       Если (ExclusiveDepthStencil.IsDepthRead())
598         Записывает в OutDepthLayout значение VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
600       Иначе
600         Если (bNeedsAllPlanes)
602           Записывает в OutDepthLayout значение FVulkanPipelineBarrier::GetDepthOrStencilLayout(VulkanTexture.AllPlanesTrackedAccess[0])
606   Если (VKHasAnyFlags(AspectFlags, VK_IMAGE_ASPECT_STENCIL_BIT))
608     Если (ExclusiveDepthStencil.IsStencilWrite())
610       Записывает в OutStencilLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
612     Иначе
612       Если (ExclusiveDepthStencil.IsStencilRead())
614         Записывает в OutStencilLayout значение VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
616       Иначе
616         Если (bNeedsAllPlanes)
618           Записывает в OutStencilLayout значение FVulkanPipelineBarrier::GetDepthOrStencilLayout(VulkanTexture.AllPlanesTrackedAccess[1])
```

<a id="sym-1599926"></a>

## FVulkanCommandListContext::RHIBeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 624 · function

```
void FVulkanCommandListContext::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 624–681

```
626 Записывает в RenderPassInfo значение InInfo
628 Если (InInfo.NumOcclusionQueries > 0)
630   Вызывает BeginOcclusionQueryBatch(InInfo.NumOcclusionQueries, InInfo.MultiViewCount)
634 Вызывает AcquirePoolSetContainer()
636 Объявляет — const bool bIsParallelRenderPass = (CurrentParallelRenderPassInfo != nullptr);
637 Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
639   Вызывает check(!CurrentRenderPass && !CurrentFramebuffer)
641   Объявляет — VkRect2D RenderArea;
642   Если (bIsParallelRenderPass)
644     Вызывает check(CurrentParallelRenderPassInfo->DynamicRenderingInfo)
645     Вызывает GetCommandBuffer().BeginDynamicRendering(CurrentParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo, nullptr)
646     Записывает в RenderArea значение CurrentParallelRenderPassInfo->DynamicRenderingInfo->RenderingInfo.renderArea
648   Иначе
650     Вызывает check(CurrentDynamicRenderingInfo)
651     Вызывает FillDynamicRenderingInfo(InInfo, *CurrentDynamicRenderingInfo)
652     Вызывает GetCommandBuffer().BeginDynamicRendering(CurrentDynamicRenderingInfo->RenderingInfo, nullptr)
653     Записывает в RenderArea значение CurrentDynamicRenderingInfo->RenderingInfo.renderArea
656   Вызывает GetPendingGfxState()->SetViewport(RenderArea.offset.x, RenderArea.offset.y, 0, RenderArea.extent.width, RenderArea.extent.height, 1)
658 Иначе
660   Объявляет — VkImageLayout CurrentDepthLayout = VK_IMAGE_LAYOUT_UNDEFINED;
661   Объявляет — VkImageLayout CurrentStencilLayout = VK_IMAGE_LAYOUT_UNDEFINED;
662   Вызывает ExtractDepthStencilLayouts(InInfo, CurrentDepthLayout, CurrentStencilLayout)
664   Объявляет — FVulkanRenderTargetLayout RTLayout(Device, InInfo, CurrentDepthLayout, CurrentStencilLayout);
665   Вызывает check(RTLayout.GetExtent2D().width != 0 && RTLayout.GetExtent2D().height != 0)
667   Объявляет — FVulkanRenderPass* RenderPass = Device.GetRenderPassManager().GetOrCreateRenderPass(RTLayout);
668   Объявляет — FRHISetRenderTargetsInfo RTInfo;
669   Вызывает InInfo.ConvertToRenderTargetsInfo(RTInfo)
671   Объявляет — FVulkanFramebuffer* Framebuffer = Device.GetRenderPassManager().GetOrCreateFramebuffer(RTInfo, RTLayout, *RenderPass);
672   Вызывает checkf(RenderPass != nullptr && Framebuffer != nullptr, TEXT("RenderPass not started! Bad combination of values? Depth %p #Color %d Color0 %p"), (void*)InInfo.DepthStencilRenderTarget.DepthStencilTarget, InInfo.GetNumColorRenderTargets(), (void*)InInfo.ColorRenderTargets[0].RenderTarget)
674   Объявляет — FVulkanBeginRenderPassInfo BeginRenderPassInfo{ *RenderPass, *Framebuffer, bIsParallelRenderPass };
675   Вызывает Device.GetRenderPassManager().BeginRenderPass(*this, InInfo, RTLayout, BeginRenderPassInfo)
677   Вызывает check(!CurrentRenderPass)
678   Записывает в CurrentRenderPass значение RenderPass
679   Записывает в CurrentFramebuffer значение Framebuffer
```

<a id="sym-1599927"></a>

## FVulkanCommandListContext::RHIEndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 683 · function

```
void FVulkanCommandListContext::RHIEndRenderPass()
```

AST · строки 683–696

```
685 Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
687   Вызывает GetCommandBuffer().EndDynamicRendering(nullptr)
689 Иначе
691   Вызывает Device.GetRenderPassManager().EndRenderPass(*this)
693   Вызывает check(CurrentRenderPass)
694   Записывает в CurrentRenderPass значение nullptr
```

<a id="sym-1599928"></a>

## FVulkanCommandListContext::RHINextSubpass

Source/Runtime/VulkanRHI/Private/VulkanRenderTarget.cpp, строка 698 · function

```
void FVulkanCommandListContext::RHINextSubpass()
```

AST · строки 698–715

```
700 Если (Device.GetOptionalExtensions().HasKHRDynamicRendering)
703   Объявляет — VkMemoryBarrier Barrier = { VK_STRUCTURE_TYPE_MEMORY_BARRIER, nullptr, VK_ACCESS_SHADER_WRITE_BIT, VK_ACCESS_SHADER_READ_BIT };
704   Вызывает VulkanRHI::vkCmdPipelineBarrier(GetCommandBuffer().GetHandle(), VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT, VK_DEPENDENCY_BY_REGION_BIT, 1, &Barrier, 0, nullptr, 0, nullptr)
708 Иначе
710   Вызывает check(CurrentRenderPass)
711   Объявляет — FVulkanCommandBuffer& CommandBuffer = GetCommandBuffer();
712   Объявляет — VkCommandBuffer CommandBufferHandle = CommandBuffer.GetHandle();
713   Вызывает VulkanRHI::vkCmdNextSubpass(CommandBufferHandle, VK_SUBPASS_CONTENTS_INLINE)
```

<a id="sym-1599929"></a>

## FRenderPassCompatibleHashableStruct::FRenderPassCompatibleHashableStruct

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 9 · function

```
FRenderPassCompatibleHashableStruct::FRenderPassCompatibleHashableStruct()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1599930"></a>

## FRenderPassFullHashableStruct::FRenderPassFullHashableStruct

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 26 · function

```
FRenderPassFullHashableStruct::FRenderPassFullHashableStruct()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1599931"></a>

## FVulkanRenderTargetLayout::GetVRSImageLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 40 · function

```
VkImageLayout FVulkanRenderTargetLayout::GetVRSImageLayout() const
```

AST · строки 40–55

```
42 Если (ValidateShadingRateDataType())
44   Если (GRHIVariableRateShadingImageDataType == VRSImage_Palette)
46     Возвращает VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
48   Если (GRHIVariableRateShadingImageDataType == VRSImage_Fractional)
50     Возвращает VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
54 Возвращает VK_IMAGE_LAYOUT_UNDEFINED
```

<a id="sym-1599932"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 57 · function

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(FVulkanDevice & InDevice,const FRHISetRenderTargetsInfo & RTInfo)
```

AST · строки 57–275

```
58 Инициализирует — : NumAttachmentDescriptions(0) , NumColorAttachments(0) , bHasDepthStencil(false) , bHasResolveAttachments(false) , bHasDepthStencilResolve(false) , bHasFragmentDensityAttachment(false) , NumSamples(0) , NumUsedClearValues(0) , MultiViewCount(0)
68 Вызывает ResetAttachments()
70 Объявляет — FRenderPassCompatibleHashableStruct CompatibleHashInfo;
71 Объявляет — FRenderPassFullHashableStruct FullHashInfo;
73 Объявляет — bool bSetExtent = false;
74 Объявляет — bool bFoundClearOp = false;
75 Цикл — for (int32 Index = 0; Index < RTInfo.NumColorRenderTargets; ++Index)
77   Объявляет — const FRHIRenderTargetView& RTView = RTInfo.ColorRenderTarget[Index];
78   Если (RTView.Texture)
80     Объявляет — FVulkanTexture* Texture = ResourceCast(RTView.Texture);
81     Вызывает check(Texture)
82     Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
84     Если (bSetExtent)
86       Вызывает ensure(Extent.Extent3D.width == FMath::Max(1, TextureDesc.Extent.X >> RTView.MipIndex))
87       Вызывает ensure(Extent.Extent3D.height == FMath::Max(1, TextureDesc.Extent.Y >> RTView.MipIndex))
88       Вызывает ensure(Extent.Extent3D.depth == TextureDesc.Depth)
90     Иначе
92       Записывает в bSetExtent значение true
93       Записывает в Extent.Extent3D.width значение FMath::Max(1, TextureDesc.Extent.X >> RTView.MipIndex)
94       Записывает в Extent.Extent3D.height значение FMath::Max(1, TextureDesc.Extent.Y >> RTView.MipIndex)
95       Записывает в Extent.Extent3D.depth значение TextureDesc.Depth
98     Вызывает ensure(!NumSamples || NumSamples == Texture->GetNumSamples())
99     Записывает в NumSamples значение Texture->GetNumSamples()
101     Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
102     Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(NumSamples)
103     Записывает в CurrDesc.format значение UEToVkTextureFormat(RTView.Texture->GetFormat(), EnumHasAllFlags(TextureDesc.Flags, TexCreate_SRGB))
104     Записывает в CurrDesc.loadOp значение RenderTargetLoadActionToVulkan(RTView.LoadAction)
105     Записывает в bFoundClearOp значение bFoundClearOp || (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
106     Записывает в CurrDesc.storeOp значение RenderTargetStoreActionToVulkan(RTView.StoreAction)
107     Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
108     Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
117     Записывает в CurrDesc.initialLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
118     Записывает в CurrDesc.finalLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
120     Записывает в ColorReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions
121     Записывает в ColorReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
123     Объявляет — const bool bHasValidResolveAttachment = RTInfo.bHasResolveAttachments && RTInfo.ColorResolveRenderTarget[Index].Texture;
124     Если (CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT && bHasValidResolveAttachment)
126       Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
127       Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
128       Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
129       Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
130       Записывает в ResolveReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions + 1
131       Записывает в ResolveReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
132       Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
133       Операция — ++NumAttachmentDescriptions
134       Записывает в bHasResolveAttachments значение true
137     Записывает в CompatibleHashInfo.Formats[NumColorAttachments] значение CurrDesc.format
138     Записывает в FullHashInfo.LoadOps[NumColorAttachments] значение CurrDesc.loadOp
139     Записывает в FullHashInfo.StoreOps[NumColorAttachments] значение CurrDesc.storeOp
140     Записывает в FullHashInfo.InitialLayout[NumColorAttachments] значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
141     Операция — ++CompatibleHashInfo.NumAttachments
143     Операция — ++NumAttachmentDescriptions
144     Операция — ++NumColorAttachments
148 Если (RTInfo.DepthStencilRenderTarget.Texture)
150   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
151   Вызывает FMemory::Memzero(CurrDesc)
152   Объявляет — FVulkanTexture* Texture = ResourceCast(RTInfo.DepthStencilRenderTarget.Texture);
153   Вызывает check(Texture)
154   Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
156   Вызывает ensure(!NumSamples || NumSamples == Texture->GetNumSamples())
157   Записывает в NumSamples значение TextureDesc.NumSamples
159   Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(NumSamples)
160   Записывает в CurrDesc.format значение UEToVkTextureFormat(RTInfo.DepthStencilRenderTarget.Texture->GetFormat(), false)
161   Записывает в CurrDesc.loadOp значение RenderTargetLoadActionToVulkan(RTInfo.DepthStencilRenderTarget.DepthLoadAction)
162   Записывает в CurrDesc.stencilLoadOp значение RenderTargetLoadActionToVulkan(RTInfo.DepthStencilRenderTarget.StencilLoadAction)
163   Записывает в bFoundClearOp значение bFoundClearOp || (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR || CurrDesc.stencilLoadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
164   Записывает в CurrDesc.storeOp значение RenderTargetStoreActionToVulkan(RTInfo.DepthStencilRenderTarget.DepthStoreAction)
165   Записывает в CurrDesc.stencilStoreOp значение RenderTargetStoreActionToVulkan(RTInfo.DepthStencilRenderTarget.GetStencilStoreAction())
174   Объявляет — const VkImageLayout DepthLayout = RTInfo.DepthStencilRenderTarget.GetDepthStencilAccess().IsDepthWrite() ? VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL;
175   Объявляет — const VkImageLayout StencilLayout = RTInfo.DepthStencilRenderTarget.GetDepthStencilAccess().IsStencilWrite() ? VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL;
178   Записывает в CurrDesc.initialLayout значение DepthLayout
179   Записывает в CurrDesc.finalLayout значение DepthLayout
180   Записывает в StencilDesc.stencilInitialLayout значение StencilLayout
181   Записывает в StencilDesc.stencilFinalLayout значение StencilLayout
183   Записывает в DepthReference.attachment значение NumAttachmentDescriptions
184   Записывает в DepthReference.layout значение DepthLayout
185   Записывает в StencilReference.stencilLayout значение StencilLayout
188   Объявляет — const bool bDepthStencilResolve = (RTInfo.DepthStencilRenderTarget.DepthStoreAction == ERenderTargetStoreAction::EMultisampleResolve) || (RTInfo.DepthStencilRenderTarget.GetStencilStoreAction() == ERenderTargetStoreAction::EMultisampleResolve);
189   Если (GRHISupportsDepthStencilResolve && bDepthStencilResolve && CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT && RTInfo.DepthStencilResolveRenderTarget.Texture)
191     Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
192     Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
193     Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
194     Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
195     Записывает в Desc[NumAttachmentDescriptions + 1].stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
196     Записывает в Desc[NumAttachmentDescriptions + 1].stencilStoreOp значение VK_ATTACHMENT_STORE_OP_STORE
197     Записывает в DepthStencilResolveReference.attachment значение NumAttachmentDescriptions + 1
198     Записывает в DepthStencilResolveReference.layout значение DepthLayout
200     Вызывает ensureMsgf(NumColorAttachments < 16, TEXT("Must have room for depth resolve bit"))
201     Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
202     Операция — ++NumAttachmentDescriptions
203     Записывает в bHasDepthStencilResolve значение true
206   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets] значение CurrDesc.loadOp
207   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilLoadOp
208   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets] значение CurrDesc.storeOp
209   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilStoreOp
210   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets] значение DepthLayout
211   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 1] значение StencilLayout
212   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets] значение CurrDesc.format
214   Операция — ++NumAttachmentDescriptions
216   Записывает в bHasDepthStencil значение true
218   Если (bSetExtent)
221     Записывает в Extent.Extent3D.width значение FMath::Min<uint32>(Extent.Extent3D.width, TextureDesc.Extent.X)
222     Записывает в Extent.Extent3D.height значение FMath::Min<uint32>(Extent.Extent3D.height, TextureDesc.Extent.Y)
224   Иначе
226     Записывает в bSetExtent значение true
227     Записывает в Extent.Extent3D.width значение TextureDesc.Extent.X
228     Записывает в Extent.Extent3D.height значение TextureDesc.Extent.Y
229     Записывает в Extent.Extent3D.depth значение Texture->GetNumberOfArrayLevels()
233 Если (GRHISupportsAttachmentVariableRateShading && RTInfo.ShadingRateTexture)
235   Объявляет — FVulkanTexture* Texture = ResourceCast(RTInfo.ShadingRateTexture);
236   Вызывает check(Texture->GetFormat() == GRHIVariableRateShadingImageFormat)
238   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
239   Вызывает FMemory::Memzero(CurrDesc)
241   Объявляет — const VkImageLayout VRSLayout = GetVRSImageLayout();
243   Записывает в CurrDesc.flags значение 0
244   Записывает в CurrDesc.format значение UEToVkTextureFormat(RTInfo.ShadingRateTexture->GetFormat(), false)
245   Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(RTInfo.ShadingRateTexture->GetNumSamples())
246   Записывает в CurrDesc.loadOp значение VK_ATTACHMENT_LOAD_OP_LOAD
247   Записывает в CurrDesc.storeOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
248   Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
249   Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
250   Записывает в CurrDesc.initialLayout значение VRSLayout
251   Записывает в CurrDesc.finalLayout значение VRSLayout
253   Записывает в FragmentDensityReference.attachment значение NumAttachmentDescriptions
254   Записывает в FragmentDensityReference.layout значение VRSLayout
256   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilLoadOp
257   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilStoreOp
258   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 2] значение VRSLayout
259   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets + 1] значение CurrDesc.format
261   Операция — ++NumAttachmentDescriptions
262   Записывает в bHasFragmentDensityAttachment значение true
265 Записывает в SubpassHint значение ESubpassHint::None
266 Записывает в CompatibleHashInfo.SubpassHint значение 0
268 Записывает в CompatibleHashInfo.NumSamples значение NumSamples
269 Записывает в CompatibleHashInfo.MultiViewCount значение MultiViewCount
271 Записывает в RenderPassCompatibleHash значение FCrc::MemCrc32(&CompatibleHashInfo, sizeof(CompatibleHashInfo))
272 Записывает в RenderPassFullHash значение FCrc::MemCrc32(&FullHashInfo, sizeof(FullHashInfo), RenderPassCompatibleHash)
273 Записывает в NumUsedClearValues значение bFoundClearOp ? NumAttachmentDescriptions : 0
274 Записывает в bCalculatedHash значение true
```

<a id="sym-1599933"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 278 · function

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(FVulkanDevice & InDevice,const FRHIRenderPassInfo & RPInfo,VkImageLayout CurrentDepthLayout,VkImageLayout CurrentStencilLayout)
```

AST · строки 278–551

```
279 Инициализирует — : NumAttachmentDescriptions(0) , NumColorAttachments(0) , bHasDepthStencil(false) , bHasResolveAttachments(false) , bHasDepthStencilResolve(false) , bHasFragmentDensityAttachment(false) , NumSamples(0) , NumUsedClearValues(0) , MultiViewCount(RPInfo.MultiViewCount)
289 Вызывает ResetAttachments()
291 Объявляет — FRenderPassCompatibleHashableStruct CompatibleHashInfo;
292 Объявляет — FRenderPassFullHashableStruct FullHashInfo;
294 Объявляет — bool bSetExtent = false;
295 Объявляет — bool bFoundClearOp = false;
296 Объявляет — bool bMultiviewRenderTargets = false;
298 Объявляет — const int32 NumColorRenderTargets = RPInfo.GetNumColorRenderTargets();
299 Цикл — for (int32 Index = 0; Index < NumColorRenderTargets; ++Index)
301   Объявляет — const FRHIRenderPassInfo::FColorEntry& ColorEntry = RPInfo.ColorRenderTargets[Index];
302   Объявляет — FVulkanTexture* Texture = ResourceCast(ColorEntry.RenderTarget);
303   Вызывает check(Texture)
304   Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
306   Если (bSetExtent)
308     Вызывает ensure(Extent.Extent3D.width == FMath::Max(1, TextureDesc.Extent.X >> ColorEntry.MipIndex))
309     Вызывает ensure(Extent.Extent3D.height == FMath::Max(1, TextureDesc.Extent.Y >> ColorEntry.MipIndex))
310     Вызывает ensure(Extent.Extent3D.depth == TextureDesc.Depth)
312   Иначе
314     Записывает в bSetExtent значение true
315     Записывает в Extent.Extent3D.width значение FMath::Max(1, TextureDesc.Extent.X >> ColorEntry.MipIndex)
316     Записывает в Extent.Extent3D.height значение FMath::Max(1, TextureDesc.Extent.Y >> ColorEntry.MipIndex)
317     Записывает в Extent.Extent3D.depth значение TextureDesc.Depth
321   Вызывает ensure(!NumSamples || NumSamples == ColorEntry.RenderTarget->GetNumSamples() || RPInfo.SubpassHint == ESubpassHint::CustomResolveSubpass)
322   Записывает в NumSamples значение ColorEntry.RenderTarget->GetNumSamples()
324   Вызывает ensure(!GetIsMultiView() || !bMultiviewRenderTargets || Texture->GetNumberOfArrayLevels() > 1)
325   Записывает в bMultiviewRenderTargets значение Texture->GetNumberOfArrayLevels() > 1
328   Объявляет — bool bCustomResolveAttachment = (Index == (NumColorRenderTargets - 1)) && RPInfo.SubpassHint == ESubpassHint::CustomResolveSubpass;
330   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
331   Записывает в CurrDesc.samples значение bCustomResolveAttachment ? VK_SAMPLE_COUNT_1_BIT : static_cast<VkSampleCountFlagBits>(NumSamples)
332   Записывает в CurrDesc.format значение UEToVkTextureFormat(ColorEntry.RenderTarget->GetFormat(), EnumHasAllFlags(Texture->GetDesc().Flags, TexCreate_SRGB))
333   Записывает в CurrDesc.loadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(ColorEntry.Action))
334   Записывает в bFoundClearOp значение bFoundClearOp || (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
335   Записывает в CurrDesc.storeOp значение RenderTargetStoreActionToVulkan(GetStoreAction(ColorEntry.Action))
336   Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
337   Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
339   Если (EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_Memoryless))
341     Вызывает ensure(CurrDesc.storeOp == VK_ATTACHMENT_STORE_OP_DONT_CARE)
344   Записывает в CurrDesc.initialLayout значение (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR) ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
345   Записывает в CurrDesc.finalLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
347   Записывает в ColorReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions
348   Записывает в ColorReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
350   Если (CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT && ColorEntry.ResolveTarget)
352     Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
353     Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
354     Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
355     Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
356     Записывает в ResolveReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions + 1
357     Записывает в ResolveReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
358     Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
359     Операция — ++NumAttachmentDescriptions
360     Записывает в bHasResolveAttachments значение true
363   Записывает в CompatibleHashInfo.Formats[NumColorAttachments] значение CurrDesc.format
364   Записывает в FullHashInfo.LoadOps[NumColorAttachments] значение CurrDesc.loadOp
365   Записывает в FullHashInfo.InitialLayout[NumColorAttachments] значение CurrDesc.initialLayout
366   Записывает в FullHashInfo.StoreOps[NumColorAttachments] значение CurrDesc.storeOp
367   Операция — ++CompatibleHashInfo.NumAttachments
369   Операция — ++NumAttachmentDescriptions
370   Операция — ++NumColorAttachments
372 Объявляет — bool bMultiViewDepthStencil = false;
373 Если (RPInfo.DepthStencilRenderTarget.DepthStencilTarget)
375   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
376   Вызывает FMemory::Memzero(CurrDesc)
377   Объявляет — FVulkanTexture* Texture = ResourceCast(RPInfo.DepthStencilRenderTarget.DepthStencilTarget);
378   Вызывает check(Texture)
379   Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
380   Записывает в bMultiViewDepthStencil значение (Texture->GetNumberOfArrayLevels() > 1) && !Texture->GetDesc().IsTextureCube()
381   Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(RPInfo.DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples())
383   Вызывает ensure(!NumSamples || CurrDesc.samples == NumSamples || RPInfo.SubpassHint == ESubpassHint::CustomResolveSubpass)
384   Записывает в NumSamples значение CurrDesc.samples
385   Записывает в CurrDesc.format значение UEToVkTextureFormat(RPInfo.DepthStencilRenderTarget.DepthStencilTarget->GetFormat(), false)
386   Записывает в CurrDesc.loadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(GetDepthActions(RPInfo.DepthStencilRenderTarget.Action)))
387   Записывает в CurrDesc.stencilLoadOp значение RenderTargetLoadActionToVulkan(GetLoadAction(GetStencilActions(RPInfo.DepthStencilRenderTarget.Action)))
388   Записывает в bFoundClearOp значение bFoundClearOp || (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR || CurrDesc.stencilLoadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
390   Записывает в CurrDesc.storeOp значение RenderTargetStoreActionToVulkan(GetStoreAction(GetDepthActions(RPInfo.DepthStencilRenderTarget.Action)))
391   Записывает в CurrDesc.stencilStoreOp значение RenderTargetStoreActionToVulkan(GetStoreAction(GetStencilActions(RPInfo.DepthStencilRenderTarget.Action)))
393   Если (EnumHasAnyFlags(TextureDesc.Flags, TexCreate_Memoryless))
395     Вызывает ensure(CurrDesc.storeOp == VK_ATTACHMENT_STORE_OP_DONT_CARE)
396     Вызывает ensure(CurrDesc.stencilStoreOp == VK_ATTACHMENT_STORE_OP_DONT_CARE)
399   Если (FVulkanPlatform::RequiresDepthStencilFullWrite() && Texture->GetFullAspectMask() == (VK_IMAGE_ASPECT_DEPTH_BIT | VK_IMAGE_ASPECT_STENCIL_BIT) && (CurrDesc.storeOp == VK_ATTACHMENT_STORE_OP_STORE || CurrDesc.stencilStoreOp == VK_ATTACHMENT_STORE_OP_STORE))
404     Записывает в CurrDesc.storeOp значение VK_ATTACHMENT_STORE_OP_STORE
405     Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_STORE
409   Записывает в CurrDesc.initialLayout значение CurrentDepthLayout
410   Записывает в CurrDesc.finalLayout значение CurrentDepthLayout
411   Записывает в StencilDesc.stencilInitialLayout значение CurrentStencilLayout
412   Записывает в StencilDesc.stencilFinalLayout значение CurrentStencilLayout
417   Если (CurrentDepthLayout == VK_IMAGE_LAYOUT_UNDEFINED)
420     Если (!RPInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingDepth() && InDevice.GetOptionalExtensions().HasEXTLoadStoreOpNone && (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_LOAD))
424       Записывает в CurrDesc.loadOp значение VK_ATTACHMENT_LOAD_OP_NONE_KHR
427     Вызывает check(CurrDesc.storeOp == VK_ATTACHMENT_STORE_OP_DONT_CARE)
428     Записывает в CurrDesc.finalLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
430   Если (CurrentStencilLayout == VK_IMAGE_LAYOUT_UNDEFINED)
433     Если (!RPInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsUsingStencil() && InDevice.GetOptionalExtensions().HasEXTLoadStoreOpNone && (CurrDesc.stencilLoadOp == VK_ATTACHMENT_LOAD_OP_LOAD))
437       Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_NONE_KHR
440     Вызывает check(CurrDesc.stencilStoreOp == VK_ATTACHMENT_STORE_OP_DONT_CARE)
441     Записывает в StencilDesc.stencilFinalLayout значение VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
444   Записывает в DepthReference.attachment значение NumAttachmentDescriptions
445   Записывает в DepthReference.layout значение CurrentDepthLayout
446   Записывает в StencilReference.stencilLayout значение CurrentStencilLayout
448   Если (GRHISupportsDepthStencilResolve && CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT && RPInfo.DepthStencilRenderTarget.ResolveTarget)
450     Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
451     Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
452     Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
453     Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
454     Записывает в Desc[NumAttachmentDescriptions + 1].stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
455     Записывает в Desc[NumAttachmentDescriptions + 1].stencilStoreOp значение VK_ATTACHMENT_STORE_OP_STORE
456     Записывает в DepthStencilResolveReference.attachment значение NumAttachmentDescriptions + 1
457     Записывает в DepthStencilResolveReference.layout значение CurrentDepthLayout
459     Вызывает ensureMsgf(NumColorAttachments < 16, TEXT("Must have room for depth resolve bit"))
460     Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
461     Операция — ++NumAttachmentDescriptions
462     Записывает в bHasDepthStencilResolve значение true
465   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets] значение CurrDesc.loadOp
466   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilLoadOp
467   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets] значение CurrDesc.storeOp
468   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilStoreOp
469   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets] значение CurrentDepthLayout
470   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 1] значение CurrentStencilLayout
471   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets] значение CurrDesc.format
473   Операция — ++NumAttachmentDescriptions
475   Записывает в bHasDepthStencil значение true
477   Если (bSetExtent)
480     Записывает в Extent.Extent3D.width значение FMath::Min<uint32>(Extent.Extent3D.width, TextureDesc.Extent.X)
481     Записывает в Extent.Extent3D.height значение FMath::Min<uint32>(Extent.Extent3D.height, TextureDesc.Extent.Y)
483   Иначе
485     Записывает в bSetExtent значение true
486     Записывает в Extent.Extent3D.width значение TextureDesc.Extent.X
487     Записывает в Extent.Extent3D.height значение TextureDesc.Extent.Y
488     Записывает в Extent.Extent3D.depth значение TextureDesc.Depth
491 Иначе
491   Если (NumColorRenderTargets == 0)
494     Вызывает checkf(RPInfo.ResolveRect.IsValid(), TEXT("For raster-only passes without render targets, ResolveRect has to contain the render area"))
495     Записывает в bSetExtent значение true
496     Записывает в Offset.Offset3D.x значение RPInfo.ResolveRect.X1
497     Записывает в Offset.Offset3D.y значение RPInfo.ResolveRect.Y1
498     Записывает в Offset.Offset3D.z значение 0
499     Записывает в Extent.Extent3D.width значение RPInfo.ResolveRect.X2 - RPInfo.ResolveRect.X1
500     Записывает в Extent.Extent3D.height значение RPInfo.ResolveRect.Y2 - RPInfo.ResolveRect.Y1
501     Записывает в Extent.Extent3D.depth значение 1
504 Если (GRHISupportsAttachmentVariableRateShading && RPInfo.ShadingRateTexture)
506   Объявляет — FVulkanTexture* Texture = ResourceCast(RPInfo.ShadingRateTexture);
507   Вызывает check(Texture->GetFormat() == GRHIVariableRateShadingImageFormat)
509   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
510   Вызывает FMemory::Memzero(CurrDesc)
512   Объявляет — const VkImageLayout VRSLayout = GetVRSImageLayout();
514   Записывает в CurrDesc.flags значение 0
515   Записывает в CurrDesc.format значение UEToVkTextureFormat(RPInfo.ShadingRateTexture->GetFormat(), false)
516   Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(RPInfo.ShadingRateTexture->GetNumSamples())
517   Записывает в CurrDesc.loadOp значение VK_ATTACHMENT_LOAD_OP_LOAD
518   Записывает в CurrDesc.storeOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
519   Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
520   Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
521   Записывает в CurrDesc.initialLayout значение VRSLayout
522   Записывает в CurrDesc.finalLayout значение VRSLayout
524   Записывает в FragmentDensityReference.attachment значение NumAttachmentDescriptions
525   Записывает в FragmentDensityReference.layout значение VRSLayout
527   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilLoadOp
528   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilStoreOp
529   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 2] значение VRSLayout
530   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets + 1] значение CurrDesc.format
532   Операция — ++NumAttachmentDescriptions
533   Записывает в bHasFragmentDensityAttachment значение true
536 Записывает в SubpassHint значение RPInfo.SubpassHint
537 Записывает в CompatibleHashInfo.SubpassHint значение (uint8)RPInfo.SubpassHint
539 Записывает в CompatibleHashInfo.NumSamples значение NumSamples
540 Записывает в CompatibleHashInfo.MultiViewCount значение MultiViewCount
542 Если (MultiViewCount > 1 && !bMultiviewRenderTargets && !(NumColorRenderTargets == 0 && bMultiViewDepthStencil))
544   Вызывает UE_LOGF(LogVulkan, Error, "Non multiview textures on a multiview layout!")
547 Записывает в RenderPassCompatibleHash значение FCrc::MemCrc32(&CompatibleHashInfo, sizeof(CompatibleHashInfo))
548 Записывает в RenderPassFullHash значение FCrc::MemCrc32(&FullHashInfo, sizeof(FullHashInfo), RenderPassCompatibleHash)
549 Записывает в NumUsedClearValues значение bFoundClearOp ? NumAttachmentDescriptions : 0
550 Записывает в bCalculatedHash значение true
```

<a id="sym-1599934"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.cpp, строка 553 · function

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 553–719

```
554 Инициализирует — : NumAttachmentDescriptions(0) , NumColorAttachments(0) , bHasDepthStencil(false) , bHasResolveAttachments(false) , bHasDepthStencilResolve(false) , bHasFragmentDensityAttachment(false) , NumSamples(0) , NumUsedClearValues(0) , MultiViewCount(0)
564 Вызывает ResetAttachments()
566 Объявляет — FRenderPassCompatibleHashableStruct CompatibleHashInfo;
567 Объявляет — FRenderPassFullHashableStruct FullHashInfo;
569 Объявляет — bool bFoundClearOp = false;
570 Записывает в MultiViewCount значение Initializer.MultiViewCount
571 Записывает в NumSamples значение Initializer.NumSamples
572 Цикл — for (uint32 Index = 0; Index < Initializer.RenderTargetsEnabled; ++Index)
574   Объявляет — EPixelFormat UEFormat = (EPixelFormat)Initializer.RenderTargetFormats[Index];
575   Если (UEFormat != PF_Unknown)
578     Объявляет — bool bCustomResolveAttachment = (Index == (Initializer.RenderTargetsEnabled - 1)) && Initializer.SubpassHint == ESubpassHint::CustomResolveSubpass;
580     Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
581     Записывает в CurrDesc.samples значение bCustomResolveAttachment ? VK_SAMPLE_COUNT_1_BIT : static_cast<VkSampleCountFlagBits>(NumSamples)
582     Записывает в CurrDesc.format значение UEToVkTextureFormat(UEFormat, EnumHasAllFlags(Initializer.RenderTargetFlags[Index], TexCreate_SRGB))
583     Записывает в CurrDesc.loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
584     Записывает в CurrDesc.storeOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
585     Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
586     Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
589     Записывает в CurrDesc.initialLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
590     Записывает в CurrDesc.finalLayout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
592     Записывает в ColorReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions
593     Записывает в ColorReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
595     Если (CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT)
597       Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
598       Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
599       Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
600       Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
601       Записывает в ResolveReferences[NumColorAttachments].attachment значение NumAttachmentDescriptions + 1
602       Записывает в ResolveReferences[NumColorAttachments].layout значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
603       Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
604       Операция — ++NumAttachmentDescriptions
605       Записывает в bHasResolveAttachments значение true
608     Записывает в CompatibleHashInfo.Formats[NumColorAttachments] значение CurrDesc.format
609     Записывает в FullHashInfo.LoadOps[NumColorAttachments] значение CurrDesc.loadOp
610     Записывает в FullHashInfo.StoreOps[NumColorAttachments] значение CurrDesc.storeOp
611     Записывает в FullHashInfo.InitialLayout[NumColorAttachments] значение VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
612     Операция — ++CompatibleHashInfo.NumAttachments
614     Операция — ++NumAttachmentDescriptions
615     Операция — ++NumColorAttachments
619 Если (Initializer.DepthStencilTargetFormat != PF_Unknown)
621   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
622   Вызывает FMemory::Memzero(CurrDesc)
624   Записывает в CurrDesc.samples значение static_cast<VkSampleCountFlagBits>(NumSamples)
625   Записывает в CurrDesc.format значение UEToVkTextureFormat(Initializer.DepthStencilTargetFormat, false)
626   Записывает в CurrDesc.loadOp значение RenderTargetLoadActionToVulkan(Initializer.DepthTargetLoadAction)
627   Записывает в CurrDesc.stencilLoadOp значение RenderTargetLoadActionToVulkan(Initializer.StencilTargetLoadAction)
628   Если (CurrDesc.loadOp == VK_ATTACHMENT_LOAD_OP_CLEAR || CurrDesc.stencilLoadOp == VK_ATTACHMENT_LOAD_OP_CLEAR)
630     Записывает в bFoundClearOp значение true
632   Записывает в CurrDesc.storeOp значение RenderTargetStoreActionToVulkan(Initializer.DepthTargetStoreAction)
633   Записывает в CurrDesc.stencilStoreOp значение RenderTargetStoreActionToVulkan(Initializer.StencilTargetStoreAction)
635   Объявляет — const VkImageLayout DepthLayout = Initializer.DepthStencilAccess.IsDepthWrite() ? VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL;
636   Объявляет — const VkImageLayout StencilLayout = Initializer.DepthStencilAccess.IsStencilWrite() ? VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL : VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL;
639   Записывает в CurrDesc.initialLayout значение DepthLayout
640   Записывает в CurrDesc.finalLayout значение DepthLayout
641   Записывает в StencilDesc.stencilInitialLayout значение StencilLayout
642   Записывает в StencilDesc.stencilFinalLayout значение StencilLayout
644   Записывает в DepthReference.attachment значение NumAttachmentDescriptions
645   Записывает в DepthReference.layout значение DepthLayout
646   Записывает в StencilReference.stencilLayout значение StencilLayout
648   Объявляет — const bool bDepthStencilResolve = (Initializer.DepthTargetStoreAction == ERenderTargetStoreAction::EMultisampleResolve) || (Initializer.StencilTargetStoreAction == ERenderTargetStoreAction::EMultisampleResolve);
649   Если (bDepthStencilResolve && GRHISupportsDepthStencilResolve && CurrDesc.samples > VK_SAMPLE_COUNT_1_BIT)
651     Записывает в Desc[NumAttachmentDescriptions + 1] значение Desc[NumAttachmentDescriptions]
652     Записывает в Desc[NumAttachmentDescriptions + 1].samples значение VK_SAMPLE_COUNT_1_BIT
653     Записывает в Desc[NumAttachmentDescriptions + 1].loadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
654     Записывает в Desc[NumAttachmentDescriptions + 1].storeOp значение VK_ATTACHMENT_STORE_OP_STORE
655     Записывает в Desc[NumAttachmentDescriptions + 1].stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
656     Записывает в Desc[NumAttachmentDescriptions + 1].stencilStoreOp значение VK_ATTACHMENT_STORE_OP_STORE
657     Записывает в DepthStencilResolveReference.attachment значение NumAttachmentDescriptions + 1
658     Записывает в DepthStencilResolveReference.layout значение VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
660     Вызывает ensureMsgf(NumColorAttachments < 16, TEXT("Must have room for depth resolve bit"))
661     Обновляет CompatibleHashInfo.AttachmentsToResolve операцией |= с (uint16)(1 << NumColorAttachments)
662     Операция — ++NumAttachmentDescriptions
663     Записывает в bHasDepthStencilResolve значение true
666   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets] значение CurrDesc.loadOp
667   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilLoadOp
668   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets] значение CurrDesc.storeOp
669   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 1] значение CurrDesc.stencilStoreOp
670   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets] значение DepthLayout
671   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 1] значение StencilLayout
672   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets] значение CurrDesc.format
674   Операция — ++NumAttachmentDescriptions
675   Записывает в bHasDepthStencil значение true
678 Если (Initializer.bHasFragmentDensityAttachment)
680   Объявляет — VkAttachmentDescription& CurrDesc = Desc[NumAttachmentDescriptions];
681   Вызывает FMemory::Memzero(CurrDesc)
683   Объявляет — const VkImageLayout VRSLayout = GetVRSImageLayout();
685   Вызывает check(GRHIVariableRateShadingImageFormat != PF_Unknown)
687   Записывает в CurrDesc.flags значение 0
688   Записывает в CurrDesc.format значение UEToVkTextureFormat(GRHIVariableRateShadingImageFormat, false)
689   Записывает в CurrDesc.samples значение VK_SAMPLE_COUNT_1_BIT
690   Записывает в CurrDesc.loadOp значение VK_ATTACHMENT_LOAD_OP_LOAD
691   Записывает в CurrDesc.storeOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
692   Записывает в CurrDesc.stencilLoadOp значение VK_ATTACHMENT_LOAD_OP_DONT_CARE
693   Записывает в CurrDesc.stencilStoreOp значение VK_ATTACHMENT_STORE_OP_DONT_CARE
694   Записывает в CurrDesc.initialLayout значение VRSLayout
695   Записывает в CurrDesc.finalLayout значение VRSLayout
697   Записывает в FragmentDensityReference.attachment значение NumAttachmentDescriptions
698   Записывает в FragmentDensityReference.layout значение VRSLayout
700   Записывает в FullHashInfo.LoadOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilLoadOp
701   Записывает в FullHashInfo.StoreOps[MaxSimultaneousRenderTargets + 2] значение CurrDesc.stencilStoreOp
702   Записывает в FullHashInfo.InitialLayout[MaxSimultaneousRenderTargets + 2] значение VRSLayout
703   Записывает в CompatibleHashInfo.Formats[MaxSimultaneousRenderTargets + 1] значение CurrDesc.format
705   Операция — ++NumAttachmentDescriptions
706   Записывает в bHasFragmentDensityAttachment значение true
709 Записывает в SubpassHint значение Initializer.SubpassHint
710 Записывает в CompatibleHashInfo.SubpassHint значение (uint8)Initializer.SubpassHint
712 Записывает в CompatibleHashInfo.NumSamples значение NumSamples
713 Записывает в CompatibleHashInfo.MultiViewCount значение MultiViewCount
715 Записывает в RenderPassCompatibleHash значение FCrc::MemCrc32(&CompatibleHashInfo, sizeof(CompatibleHashInfo))
716 Записывает в RenderPassFullHash значение FCrc::MemCrc32(&FullHashInfo, sizeof(FullHashInfo), RenderPassCompatibleHash)
717 Записывает в NumUsedClearValues значение bFoundClearOp ? NumAttachmentDescriptions : 0
718 Записывает в bCalculatedHash значение true
```

<a id="sym-1599935"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 10 · prototype

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599934)

<a id="sym-1599936"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 11 · prototype

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(FVulkanDevice & InDevice,const FRHISetRenderTargetsInfo & RTInfo)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599932)

<a id="sym-1599937"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 12 · prototype

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout(FVulkanDevice & InDevice,const FRHIRenderPassInfo & RPInfo,VkImageLayout CurrentDepthLayout,VkImageLayout CurrentStencilLayout)
```

[Разбор связанной реализации](symbols-1600.md#sym-1599933)

<a id="sym-1599938"></a>

## FVulkanRenderTargetLayout::GetRenderPassCompatibleHash

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 14 · function

```
uint32 FVulkanRenderTargetLayout::GetRenderPassCompatibleHash() const
```

AST · строки 14–18

```
16 Вызывает check(bCalculatedHash)
17 Возвращает RenderPassCompatibleHash
```

<a id="sym-1599939"></a>

## FVulkanRenderTargetLayout::GetRenderPassFullHash

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 19 · function

```
uint32 FVulkanRenderTargetLayout::GetRenderPassFullHash() const
```

AST · строки 19–23

```
21 Вызывает check(bCalculatedHash)
22 Возвращает RenderPassFullHash
```

<a id="sym-1599940"></a>

## FVulkanRenderTargetLayout::GetOffset2D

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 24 · function

```
const VkOffset2D & FVulkanRenderTargetLayout::GetOffset2D() const
```

Границы Ctags · строки 24–24

```
24 Возвращает Offset.Offset2D
```

<a id="sym-1599941"></a>

## FVulkanRenderTargetLayout::GetOffset3D

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 25 · function

```
const VkOffset3D & FVulkanRenderTargetLayout::GetOffset3D() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Offset.Offset3D
```

<a id="sym-1599942"></a>

## FVulkanRenderTargetLayout::GetExtent2D

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 26 · function

```
const VkExtent2D & FVulkanRenderTargetLayout::GetExtent2D() const
```

Границы Ctags · строки 26–26

```
26 Возвращает Extent.Extent2D
```

<a id="sym-1599943"></a>

## FVulkanRenderTargetLayout::GetExtent3D

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 27 · function

```
const VkExtent3D & FVulkanRenderTargetLayout::GetExtent3D() const
```

Границы Ctags · строки 27–27

```
27 Возвращает Extent.Extent3D
```

<a id="sym-1599944"></a>

## FVulkanRenderTargetLayout::GetAttachmentDescriptions

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 28 · function

```
const VkAttachmentDescription * FVulkanRenderTargetLayout::GetAttachmentDescriptions() const
```

AST · строки 28–28

```
28 Возвращает Desc
```

<a id="sym-1599945"></a>

## FVulkanRenderTargetLayout::GetNumColorAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 29 · function

```
uint32 FVulkanRenderTargetLayout::GetNumColorAttachments() const
```

AST · строки 29–29

```
29 Возвращает NumColorAttachments
```

<a id="sym-1599946"></a>

## FVulkanRenderTargetLayout::GetHasDepthStencil

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 30 · function

```
bool FVulkanRenderTargetLayout::GetHasDepthStencil() const
```

Результат определяет оператор != для левого операнда bHasDepthStencil и правого операнда 0.

AST · строки 30–30

```
30 Возвращает bHasDepthStencil != 0
```

<a id="sym-1599947"></a>

## FVulkanRenderTargetLayout::GetHasResolveAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 31 · function

```
bool FVulkanRenderTargetLayout::GetHasResolveAttachments() const
```

Результат определяет оператор != для левого операнда bHasResolveAttachments и правого операнда 0.

AST · строки 31–31

```
31 Возвращает bHasResolveAttachments != 0
```

<a id="sym-1599948"></a>

## FVulkanRenderTargetLayout::GetHasDepthStencilResolve

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 32 · function

```
bool FVulkanRenderTargetLayout::GetHasDepthStencilResolve() const
```

Результат определяет оператор != для левого операнда bHasDepthStencilResolve и правого операнда 0.

AST · строки 32–32

```
32 Возвращает bHasDepthStencilResolve != 0
```

<a id="sym-1599949"></a>

## FVulkanRenderTargetLayout::GetHasFragmentDensityAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 33 · function

```
bool FVulkanRenderTargetLayout::GetHasFragmentDensityAttachment() const
```

Результат определяет оператор != для левого операнда bHasFragmentDensityAttachment и правого операнда 0.

AST · строки 33–33

```
33 Возвращает bHasFragmentDensityAttachment != 0
```

<a id="sym-1599950"></a>

## FVulkanRenderTargetLayout::GetNumAttachmentDescriptions

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 34 · function

```
uint32 FVulkanRenderTargetLayout::GetNumAttachmentDescriptions() const
```

AST · строки 34–34

```
34 Возвращает NumAttachmentDescriptions
```

<a id="sym-1599951"></a>

## FVulkanRenderTargetLayout::GetNumSamples

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 35 · function

```
uint32 FVulkanRenderTargetLayout::GetNumSamples() const
```

AST · строки 35–35

```
35 Возвращает NumSamples
```

<a id="sym-1599952"></a>

## FVulkanRenderTargetLayout::GetNumUsedClearValues

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 36 · function

```
uint32 FVulkanRenderTargetLayout::GetNumUsedClearValues() const
```

AST · строки 36–36

```
36 Возвращает NumUsedClearValues
```

<a id="sym-1599953"></a>

## FVulkanRenderTargetLayout::GetIsMultiView

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 37 · function

```
bool FVulkanRenderTargetLayout::GetIsMultiView() const
```

Результат определяет оператор != для левого операнда MultiViewCount и правого операнда 0.

AST · строки 37–37

```
37 Возвращает MultiViewCount != 0
```

<a id="sym-1599954"></a>

## FVulkanRenderTargetLayout::GetMultiViewCount

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 38 · function

```
uint32 FVulkanRenderTargetLayout::GetMultiViewCount() const
```

AST · строки 38–38

```
38 Возвращает MultiViewCount
```

<a id="sym-1599955"></a>

## FVulkanRenderTargetLayout::GetColorAttachmentReferences

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 41 · function

```
const VkAttachmentReference * FVulkanRenderTargetLayout::GetColorAttachmentReferences() const
```

AST · строки 41–41

```
41 Возвращает NumColorAttachments > 0 ? ColorReferences : nullptr
```

<a id="sym-1599956"></a>

## FVulkanRenderTargetLayout::GetResolveAttachmentReferences

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 42 · function

```
const VkAttachmentReference * FVulkanRenderTargetLayout::GetResolveAttachmentReferences() const
```

Выбирает возвращаемое выражение по условию bHasResolveAttachments. При истинном условии вычисляется ResolveReferences, при ложном — nullptr.

AST · строки 42–42

```
42 Возвращает bHasResolveAttachments ? ResolveReferences : nullptr
```

<a id="sym-1599957"></a>

## FVulkanRenderTargetLayout::GetDepthAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 43 · function

```
const VkAttachmentReference * FVulkanRenderTargetLayout::GetDepthAttachmentReference() const
```

AST · строки 43–43

```
43 Возвращает bHasDepthStencil ? &DepthReference : nullptr
```

<a id="sym-1599958"></a>

## FVulkanRenderTargetLayout::GetStencilAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 44 · function

```
const VkAttachmentReferenceStencilLayout * FVulkanRenderTargetLayout::GetStencilAttachmentReference() const
```

AST · строки 44–44

```
44 Возвращает bHasDepthStencil ? &StencilReference : nullptr
```

<a id="sym-1599959"></a>

## FVulkanRenderTargetLayout::GetDepthStencilResolveAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 45 · function

```
const VkAttachmentReference * FVulkanRenderTargetLayout::GetDepthStencilResolveAttachmentReference() const
```

AST · строки 45–45

```
45 Возвращает bHasDepthStencilResolve ? &DepthStencilResolveReference : nullptr
```

<a id="sym-1599960"></a>

## FVulkanRenderTargetLayout::GetFragmentDensityAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 46 · function

```
const VkAttachmentReference * FVulkanRenderTargetLayout::GetFragmentDensityAttachmentReference() const
```

AST · строки 46–46

```
46 Возвращает bHasFragmentDensityAttachment ? &FragmentDensityReference : nullptr
```

<a id="sym-1599961"></a>

## FVulkanRenderTargetLayout::GetStencilDesc

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 48 · function

```
const VkAttachmentDescriptionStencilLayout * FVulkanRenderTargetLayout::GetStencilDesc() const
```

AST · строки 48–48

```
48 Возвращает bHasDepthStencil ? &StencilDesc : nullptr
```

<a id="sym-1599962"></a>

## FVulkanRenderTargetLayout::GetSubpassHint

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 50 · function

```
const ESubpassHint FVulkanRenderTargetLayout::GetSubpassHint() const
```

AST · строки 50–50

```
50 Возвращает SubpassHint
```

<a id="sym-1599963"></a>

## FVulkanRenderTargetLayout::GetVRSImageLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 53 · prototype

```
VkImageLayout FVulkanRenderTargetLayout::GetVRSImageLayout() const
```

[Разбор связанной реализации](symbols-1600.md#sym-1599931)

<a id="sym-1599964"></a>

## FVulkanRenderTargetLayout::ResetAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 96 · function

```
void FVulkanRenderTargetLayout::ResetAttachments()
```

AST · строки 96–109

```
98 Вызывает FMemory::Memzero(ColorReferences)
99 Вызывает FMemory::Memzero(DepthReference)
100 Вызывает FMemory::Memzero(FragmentDensityReference)
101 Вызывает FMemory::Memzero(ResolveReferences)
102 Вызывает FMemory::Memzero(DepthStencilResolveReference)
103 Вызывает FMemory::Memzero(Desc)
104 Вызывает FMemory::Memzero(Offset)
105 Вызывает FMemory::Memzero(Extent)
107 Вызывает ZeroVulkanStruct(StencilReference, VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT)
108 Вызывает ZeroVulkanStruct(StencilDesc, VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT)
```

<a id="sym-1599965"></a>

## FVulkanRenderTargetLayout::FVulkanRenderTargetLayout

Source/Runtime/VulkanRHI/Private/VulkanRenderTargetLayout.h, строка 111 · function

```
FVulkanRenderTargetLayout::FVulkanRenderTargetLayout()
```

AST · строки 111–124

```
113 Записывает в NumAttachmentDescriptions значение 0
114 Записывает в NumColorAttachments значение 0
115 Записывает в bHasDepthStencil значение 0
116 Записывает в bHasResolveAttachments значение 0
117 Записывает в bHasDepthStencilResolve значение 0
118 Записывает в bHasFragmentDensityAttachment значение 0
119 Записывает в NumSamples значение 0
120 Записывает в NumUsedClearValues значение 0
121 Записывает в MultiViewCount значение 0
123 Вызывает ResetAttachments()
```

<a id="sym-1599966"></a>

## CreateVulkanRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 8 · function

```
VkRenderPass CreateVulkanRenderPass(FVulkanDevice & InDevice,const FVulkanRenderTargetLayout & RTLayout)
```

AST · строки 8–24

```
10 Объявляет — VkRenderPass OutRenderpass;
12 Если (InDevice.GetOptionalExtensions().HasKHRRenderPass2)
14   Объявляет — FVulkanRenderPassBuilder<FVulkanSubpassDescription<VkSubpassDescription2>, FVulkanSubpassDependency<VkSubpassDependency2>, FVulkanAttachmentReference<VkAttachmentReference2>, FVulkanAttachmentDescription<VkAttachmentDescription2>, FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo2>> Creator(InDevice);
15   Записывает в OutRenderpass значение Creator.Create(RTLayout)
17 Иначе
19   Объявляет — FVulkanRenderPassBuilder<FVulkanSubpassDescription<VkSubpassDescription>, FVulkanSubpassDependency<VkSubpassDependency>, FVulkanAttachmentReference<VkAttachmentReference>, FVulkanAttachmentDescription<VkAttachmentDescription>, FVulkanRenderPassCreateInfo<VkRenderPassCreateInfo>> Creator(InDevice);
20   Записывает в OutRenderpass значение Creator.Create(RTLayout)
23 Возвращает OutRenderpass
```

<a id="sym-1599967"></a>

## FVulkanRenderPassManager::~FVulkanRenderPassManager

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 28 · function

```
FVulkanRenderPassManager::~FVulkanRenderPassManager()
```

AST · строки 28–50

```
30 Вызывает check(!GIsRHIInitialized)
32 Перебор — for (auto& Pair : RenderPasses)
34   Операция — delete Pair.Value
37 Перебор — for (auto& Pair : Framebuffers)
39   Объявляет — FFramebufferList* List = Pair.Value;
40   Цикл — for (int32 Index = List->Framebuffer.Num() - 1; Index >= 0; --Index)
42     Вызывает List->Framebuffer[Index]->Destroy(Device)
43     Операция — delete List->Framebuffer[Index]
45   Операция — delete List
48 Вызывает RenderPasses.Reset()
49 Вызывает Framebuffers.Reset()
```

<a id="sym-1599968"></a>

## FVulkanRenderPassManager::GetOrCreateFramebuffer

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 52 · function

```
FVulkanFramebuffer * FVulkanRenderPassManager::GetOrCreateFramebuffer(const FRHISetRenderTargetsInfo & RenderTargetsInfo,const FVulkanRenderTargetLayout & RTLayout,FVulkanRenderPass & RenderPass)
```

AST · строки 52–122

```
54 Объявляет — uint32 RTLayoutHash = RTLayout.GetRenderPassCompatibleHash();
56 Объявляет — uint64 MipsAndSlicesValues[MaxSimultaneousRenderTargets];
57 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; ++Index)
59   Записывает в MipsAndSlicesValues[Index] значение ((uint64)RenderTargetsInfo.ColorRenderTarget[Index].ArraySliceIndex << (uint64)32) | (uint64)RenderTargetsInfo.ColorRenderTarget[Index].MipIndex
61 Записывает в RTLayoutHash значение FCrc::MemCrc32(MipsAndSlicesValues, sizeof(MipsAndSlicesValues), RTLayoutHash)
63 Объявляет — auto FindFramebufferInList = [&](FFramebufferList* InFramebufferList) { FVulkanFramebuffer* OutFramebuffer = nullptr; for (int32 Index = 0; Index < InFramebufferList->Framebuffer.Num(); ++Index) { const VkRect2D RenderArea = InFramebufferList->Framebuffer[Index]->GetRenderArea(); if (InFramebufferList->Framebuffer[Index]->Matches(RenderTargetsInfo) && ((RTLayout.GetExtent2D().width == RenderArea.extent.width) && (RTLayout.GetExtent2D().height == RenderArea.extent.height) && (RTLayout.GetOffset2D().x == RenderArea.offset.x) && (RTLayout.GetOffset2D().y == RenderArea.offset.y))) { OutFramebuffer = InFramebufferList->Framebuffer[Index]; break; } } return OutFramebuffer; };
83 Объявляет — FFramebufferList** FoundFramebufferList = nullptr;
84 Объявляет — FFramebufferList* FramebufferList = nullptr;
87 Объявляет — FRWScopeLock ScopedReadLock(FramebuffersLock, SLT_ReadOnly);
89 Записывает в FoundFramebufferList значение Framebuffers.Find(RTLayoutHash)
90 Если (FoundFramebufferList)
92   Записывает в FramebufferList значение *FoundFramebufferList
94   Объявляет — FVulkanFramebuffer* ExistingFramebuffer = FindFramebufferInList(FramebufferList);
95   Если (ExistingFramebuffer)
97     Возвращает ExistingFramebuffer
102 Объявляет — FRWScopeLock ScopedWriteLock(FramebuffersLock, SLT_Write);
103 Записывает в FoundFramebufferList значение Framebuffers.Find(RTLayoutHash)
104 Если (!FoundFramebufferList)
106   Записывает в FramebufferList значение new FFramebufferList
107   Вызывает Framebuffers.Add(RTLayoutHash, FramebufferList)
109 Иначе
111   Записывает в FramebufferList значение *FoundFramebufferList
112   Объявляет — FVulkanFramebuffer* ExistingFramebuffer = FindFramebufferInList(FramebufferList);
113   Если (ExistingFramebuffer)
115     Возвращает ExistingFramebuffer
119 Объявляет — FVulkanFramebuffer* Framebuffer = new FVulkanFramebuffer(Device, RenderTargetsInfo, RTLayout, RenderPass);
120 Вызывает FramebufferList->Framebuffer.Add(Framebuffer)
121 Возвращает Framebuffer
```

<a id="sym-1599969"></a>

## FVulkanRenderPassManager::GetOrCreateFramebuffer::__anon01ce6a1e0102

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 64 · function

```
FVulkanRenderPassManager::GetOrCreateFramebuffer::__anon01ce6a1e0102(FFramebufferList* InFramebufferList)
```

Лямбда AST · строки 64–81

```
63 Захват лямбды — [&]
65 Объявляет — FVulkanFramebuffer* OutFramebuffer = nullptr;
67 Цикл — for (int32 Index = 0; Index < InFramebufferList->Framebuffer.Num(); ++Index)
69   Объявляет — const VkRect2D RenderArea = InFramebufferList->Framebuffer[Index]->GetRenderArea();
71   Если (InFramebufferList->Framebuffer[Index]->Matches(RenderTargetsInfo) && ((RTLayout.GetExtent2D().width == RenderArea.extent.width) && (RTLayout.GetExtent2D().height == RenderArea.extent.height) && (RTLayout.GetOffset2D().x == RenderArea.offset.x) && (RTLayout.GetOffset2D().y == RenderArea.offset.y)))
75     Записывает в OutFramebuffer значение InFramebufferList->Framebuffer[Index]
76     Выходит из ближайшего цикла или switch — break;
80 Возвращает OutFramebuffer
```

<a id="sym-1599970"></a>

## FVulkanRenderPassManager::BeginRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 124 · function

```
void FVulkanRenderPassManager::BeginRenderPass(FVulkanCommandListContext & Context,const FRHIRenderPassInfo & RPInfo,const FVulkanRenderTargetLayout & RTLayout,const FVulkanBeginRenderPassInfo & BeginRenderPassInfo)
```

AST · строки 124–212

```
127 Объявляет — VkClearValue ClearValues[(MaxSimultaneousRenderTargets + 1) * 2];
128 Объявляет — uint32 ClearValueIndex = 0;
129 Объявляет — bool bNeedsClearValues = BeginRenderPassInfo.RenderPass.GetNumUsedClearValues() > 0;
130 Вызывает FMemory::Memzero(ClearValues)
132 Объявляет — int32 NumColorTargets = RPInfo.GetNumColorRenderTargets();
133 Объявляет — int32 Index = 0;
135 Объявляет — FVulkanPipelineBarrier Barrier;
137 Цикл — for (Index = 0; Index < NumColorTargets; ++Index)
139   Объявляет — const FRHIRenderPassInfo::FColorEntry& ColorEntry = RPInfo.ColorRenderTargets[Index];
141   Объявляет — FRHITexture* ColorTexture = ColorEntry.RenderTarget;
142   Вызывает CA_ASSUME(ColorTexture)
143   Объявляет — FVulkanTexture& ColorSurface = *ResourceCast(ColorTexture);
144   Объявляет — const bool bPassPerformsResolve = ColorSurface.GetNumSamples() > 1 && ColorEntry.ResolveTarget;
146   Если (GetLoadAction(ColorEntry.Action) == ERenderTargetLoadAction::ELoad)
150     Объявляет — const VkAccessFlags AccessMask = VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT;
151     Объявляет — const VkPipelineStageFlags StageMask = VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT;
152     Вызывает Barrier.AddMemoryBarrier(AccessMask, AccessMask, StageMask, StageMask)
155   Если (bNeedsClearValues)
157     Объявляет — const FLinearColor& ClearColor = ColorTexture->HasClearValue() ? ColorTexture->GetClearColor() : FLinearColor::Black;
158     Записывает в ClearValues[ClearValueIndex].color.float32[0] значение ClearColor.R
159     Записывает в ClearValues[ClearValueIndex].color.float32[1] значение ClearColor.G
160     Записывает в ClearValues[ClearValueIndex].color.float32[2] значение ClearColor.B
161     Записывает в ClearValues[ClearValueIndex].color.float32[3] значение ClearColor.A
162     Операция — ++ClearValueIndex
163     Если (bPassPerformsResolve)
165       Операция — ++ClearValueIndex
170 Объявляет — FRHITexture* DSTexture = RPInfo.DepthStencilRenderTarget.DepthStencilTarget;
171 Если (DSTexture)
173   Объявляет — const FExclusiveDepthStencil RequestedDSAccess = RPInfo.DepthStencilRenderTarget.ExclusiveDepthStencil;
174   Если (RequestedDSAccess.IsDepthRead() || RequestedDSAccess.IsStencilRead())
178     Объявляет — const VkAccessFlags AccessMask = VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT;
179     Объявляет — const VkPipelineStageFlags StageMask = VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT | VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT;
180     Вызывает Barrier.AddMemoryBarrier(AccessMask, AccessMask, StageMask, StageMask)
183   Если (DSTexture->HasClearValue() && bNeedsClearValues)
185     Объявляет — float Depth = 0;
186     Объявляет — uint32 Stencil = 0;
187     Вызывает DSTexture->GetDepthStencilClearValue(Depth, Stencil)
188     Записывает в ClearValues[ClearValueIndex].depthStencil.depth значение Depth
189     Записывает в ClearValues[ClearValueIndex].depthStencil.stencil значение Stencil
190     Операция — ++ClearValueIndex
194 Объявляет — FRHITexture* ShadingRateTexture = RPInfo.ShadingRateTexture;
195 Если (ShadingRateTexture)
197   Вызывает ValidateShadingRateDataType()
200 Вызывает ensure(ClearValueIndex <= BeginRenderPassInfo.RenderPass.GetNumUsedClearValues())
202 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
204 Вызывает Barrier.Execute(&CommandBuffer)
206 Вызывает CommandBuffer.BeginRenderPass(BeginRenderPassInfo, ClearValues)
209 Объявляет — const VkExtent3D& Extents = RTLayout.GetExtent3D();
210 Вызывает Context.GetPendingGfxState()->SetViewport(0, 0, 0, Extents.width, Extents.height, 1)
```

<a id="sym-1599971"></a>

## FVulkanRenderPassManager::EndRenderPass

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 214 · function

```
void FVulkanRenderPassManager::EndRenderPass(FVulkanCommandListContext & Context)
```

AST · строки 214–220

```
216 Объявляет — FVulkanCommandBuffer& CommandBuffer = Context.GetCommandBuffer();
217 Вызывает CommandBuffer.EndRenderPass()
219 Вызывает VulkanRHI::DebugHeavyWeightBarrier(CommandBuffer.GetHandle(), 1)
```

<a id="sym-1599972"></a>

## FVulkanRenderPassManager::NotifyDeletedRenderTarget

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.cpp, строка 222 · function

```
void FVulkanRenderPassManager::NotifyDeletedRenderTarget(VkImage Image)
```

AST · строки 222–244

```
224 Цикл — for (auto It = Framebuffers.CreateIterator(); It; ++It)
226   Объявляет — FFramebufferList* List = It->Value;
227   Цикл — for (int32 Index = List->Framebuffer.Num() - 1; Index >= 0; --Index)
229     Объявляет — FVulkanFramebuffer* Framebuffer = List->Framebuffer[Index];
230     Если (Framebuffer->ContainsRenderTarget(Image))
232       Вызывает List->Framebuffer.RemoveAtSwap(Index, EAllowShrinking::No)
233       Вызывает Framebuffer->Destroy(Device)
234       Операция — delete Framebuffer
238   Если (List->Framebuffer.Num() == 0)
240     Операция — delete List
241     Вызывает It.RemoveCurrent()
```

<a id="sym-1599973"></a>

## FVulkanAttachmentReference::FVulkanAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 22 · function

```
FVulkanAttachmentReference::FVulkanAttachmentReference()
```

Передаёт управление ZeroStruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ZeroStruct()
```

<a id="sym-1599974"></a>

## FVulkanAttachmentReference::FVulkanAttachmentReference

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 27 · function

```
FVulkanAttachmentReference::FVulkanAttachmentReference(const VkAttachmentReference & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

Передаёт управление SetAttachment с аргументами AttachmentReferenceIn, AspectMask. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает SetAttachment(AttachmentReferenceIn, AspectMask)
```

<a id="sym-1599975"></a>

## FVulkanAttachmentReference::SetAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 32 · function

```
void FVulkanAttachmentReference::SetAttachment(const VkAttachmentReference & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает checkNoEntry()
```

<a id="sym-1599976"></a>

## FVulkanAttachmentReference::SetAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 33 · function

```
void FVulkanAttachmentReference::SetAttachment(const FVulkanAttachmentReference<TAttachmentReferenceType> & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

AST · строки 33–33

```
33 Записывает в *this значение AttachmentReferenceIn
```

<a id="sym-1599977"></a>

## FVulkanAttachmentReference::SetDepthStencilAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 34 · function

```
void FVulkanAttachmentReference::SetDepthStencilAttachment(const VkAttachmentReference & AttachmentReferenceIn,const VkAttachmentReferenceStencilLayout * StencilReference,VkImageAspectFlags AspectMask,bool bSupportsParallelRendering)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает checkNoEntry()
```

<a id="sym-1599978"></a>

## FVulkanAttachmentReference::ZeroStruct

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 35 · function

```
void FVulkanAttachmentReference::ZeroStruct()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1599979"></a>

## FVulkanAttachmentReference::SetAspect

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 36 · function

```
void FVulkanAttachmentReference::SetAspect(uint32 Aspect)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1599980"></a>

## FVulkanAttachmentReference::SetAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 40 · function

```
void FVulkanAttachmentReference::SetAttachment(const VkAttachmentReference & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

AST · строки 40–44

```
42 Записывает в attachment значение AttachmentReferenceIn.attachment
43 Записывает в layout значение AttachmentReferenceIn.layout
```

<a id="sym-1599981"></a>

## FVulkanAttachmentReference::SetAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 47 · function

```
void FVulkanAttachmentReference::SetAttachment(const VkAttachmentReference & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

AST · строки 47–54

```
49 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
50 Записывает в pNext значение nullptr
51 Записывает в attachment значение AttachmentReferenceIn.attachment
52 Записывает в layout значение AttachmentReferenceIn.layout
53 Записывает в aspectMask значение AspectMask
```

<a id="sym-1599982"></a>

## FVulkanAttachmentReference::SetAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 57 · function

```
void FVulkanAttachmentReference::SetAttachment(const FVulkanAttachmentReference<VkAttachmentReference2> & AttachmentReferenceIn,VkImageAspectFlags AspectMask)
```

AST · строки 57–64

```
59 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
60 Записывает в pNext значение nullptr
61 Записывает в attachment значение AttachmentReferenceIn.attachment
62 Записывает в layout значение AttachmentReferenceIn.layout
63 Записывает в aspectMask значение AspectMask
```

<a id="sym-1599983"></a>

## FVulkanAttachmentReference::SetDepthStencilAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 67 · function

```
void FVulkanAttachmentReference::SetDepthStencilAttachment(const VkAttachmentReference & AttachmentReferenceIn,const VkAttachmentReferenceStencilLayout * StencilReference,VkImageAspectFlags AspectMask,bool bSupportsParallelRendering)
```

AST · строки 67–73

```
70 Записывает в attachment значение AttachmentReferenceIn.attachment
71 Объявляет — const VkImageLayout StencilLayout = StencilReference ? StencilReference->stencilLayout : VK_IMAGE_LAYOUT_UNDEFINED;
72 Записывает в layout значение VulkanRHI::GetMergedDepthStencilLayout(AttachmentReferenceIn.layout, StencilLayout)
```

<a id="sym-1599984"></a>

## FVulkanAttachmentReference::SetDepthStencilAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 76 · function

```
void FVulkanAttachmentReference::SetDepthStencilAttachment(const VkAttachmentReference & AttachmentReferenceIn,const VkAttachmentReferenceStencilLayout * StencilReference,VkImageAspectFlags AspectMask,bool bSupportsParallelRendering)
```

AST · строки 76–100

```
79 Если (FVulkanPlatform::RequiresMergedDepthStencilLayout())
81   Записывает в bSupportsParallelRendering значение false
84 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
85 Записывает в attachment значение AttachmentReferenceIn.attachment
86 Записывает в aspectMask значение AspectMask
88 Если (bSupportsParallelRendering)
90   Объявляет — const bool bHasStencilReference = StencilReference && (StencilReference->stencilLayout != VK_IMAGE_LAYOUT_UNDEFINED);
91   Записывает в pNext значение bHasStencilReference ? StencilReference : nullptr
92   Записывает в layout значение AttachmentReferenceIn.layout
94 Иначе
96   Записывает в pNext значение nullptr
97   Объявляет — const VkImageLayout StencilLayout = StencilReference ? StencilReference->stencilLayout : VK_IMAGE_LAYOUT_UNDEFINED;
98   Записывает в layout значение VulkanRHI::GetMergedDepthStencilLayout(AttachmentReferenceIn.layout, StencilLayout)
```

<a id="sym-1599985"></a>

## FVulkanAttachmentReference::ZeroStruct

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 104 · function

```
void FVulkanAttachmentReference::ZeroStruct()
```

AST · строки 104–108

```
106 Записывает в attachment значение 0
107 Записывает в layout значение VK_IMAGE_LAYOUT_UNDEFINED
```

<a id="sym-1599986"></a>

## FVulkanAttachmentReference::ZeroStruct

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 111 · function

```
void FVulkanAttachmentReference::ZeroStruct()
```

AST · строки 111–118

```
113 Записывает в sType значение VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
114 Записывает в pNext значение nullptr
115 Записывает в attachment значение 0
116 Записывает в layout значение VK_IMAGE_LAYOUT_UNDEFINED
117 Записывает в aspectMask значение 0
```

<a id="sym-1599987"></a>

## FVulkanAttachmentReference::SetAspect

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 121 · function

```
void FVulkanAttachmentReference::SetAspect(uint32 Aspect)
```

Выполняет присваивание aspectMask из Aspect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в aspectMask значение Aspect
```

<a id="sym-1599988"></a>

## FVulkanSubpassDescription::FVulkanSubpassDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 135 · function

```
FVulkanSubpassDescription::FVulkanSubpassDescription()
```

AST · строки 135–139

```
137 Вызывает FMemory::Memzero(this, sizeof(VkSubpassDescription))
138 Записывает в pipelineBindPoint значение VK_PIPELINE_BIND_POINT_GRAPHICS
```

<a id="sym-1599989"></a>

## FVulkanSubpassDescription::SetColorAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 141 · function

```
void FVulkanSubpassDescription::SetColorAttachments(const TArray<FVulkanAttachmentReference<VkAttachmentReference>> & ColorAttachmentReferences,int OverrideCount=-1)
```

AST · строки 141–145

```
143 Записывает в colorAttachmentCount значение (OverrideCount == -1) ? ColorAttachmentReferences.Num() : OverrideCount
144 Записывает в pColorAttachments значение ColorAttachmentReferences.GetData()
```

<a id="sym-1599990"></a>

## FVulkanSubpassDescription::SetResolveAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 147 · function

```
void FVulkanSubpassDescription::SetResolveAttachments(const TArrayView<FVulkanAttachmentReference<VkAttachmentReference>> & ResolveAttachmentReferences)
```

AST · строки 147–154

```
149 Если (ResolveAttachmentReferences.Num() > 0)
151   Вызывает check(colorAttachmentCount == ResolveAttachmentReferences.Num())
152   Записывает в pResolveAttachments значение ResolveAttachmentReferences.GetData()
```

<a id="sym-1599991"></a>

## FVulkanSubpassDescription::SetDepthStencilAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 156 · function

```
void FVulkanSubpassDescription::SetDepthStencilAttachment(FVulkanAttachmentReference<VkAttachmentReference> * DepthStencilAttachmentReference)
```

AST · строки 156–159

```
158 Записывает в pDepthStencilAttachment значение static_cast<VkAttachmentReference*>(DepthStencilAttachmentReference)
```

<a id="sym-1599992"></a>

## FVulkanSubpassDescription::SetInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 161 · function

```
void FVulkanSubpassDescription::SetInputAttachments(FVulkanAttachmentReference<VkAttachmentReference> * InputAttachmentReferences,uint32 NumInputAttachmentReferences)
```

AST · строки 161–165

```
163 Записывает в pInputAttachments значение static_cast<VkAttachmentReference*>(InputAttachmentReferences)
164 Записывает в inputAttachmentCount значение NumInputAttachmentReferences
```

<a id="sym-1599993"></a>

## FVulkanSubpassDescription::SetDepthStencilResolveAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 167 · function

```
void FVulkanSubpassDescription::SetDepthStencilResolveAttachment(VkSubpassDescriptionDepthStencilResolveKHR * DepthStencilResolveAttachmentDesc)
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-1599994"></a>

## FVulkanSubpassDescription::SetShadingRateAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 172 · function

```
void FVulkanSubpassDescription::SetShadingRateAttachment(VkFragmentShadingRateAttachmentInfoKHR *)
```

AST · строки 172–175

```
173 Пустое тело функции.
```

<a id="sym-1599995"></a>

## FVulkanSubpassDescription::SetMultiViewMask

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 177 · function

```
void FVulkanSubpassDescription::SetMultiViewMask(uint32_t Mask)
```

AST · строки 177–180

```
178 Пустое тело функции.
```

<a id="sym-1599996"></a>

## FVulkanSubpassDescription::FVulkanSubpassDescription

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 187 · function

```
FVulkanSubpassDescription::FVulkanSubpassDescription()
```

AST · строки 187–192

```
189 Вызывает ZeroVulkanStruct(*this, VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_2)
190 Записывает в pipelineBindPoint значение VK_PIPELINE_BIND_POINT_GRAPHICS
191 Записывает в viewMask значение 0
```

<a id="sym-1599997"></a>

## FVulkanSubpassDescription::SetColorAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 194 · function

```
void FVulkanSubpassDescription::SetColorAttachments(const TArray<FVulkanAttachmentReference<VkAttachmentReference2>> & ColorAttachmentReferences,int OverrideCount=-1)
```

AST · строки 194–198

```
196 Записывает в colorAttachmentCount значение OverrideCount == -1 ? ColorAttachmentReferences.Num() : OverrideCount
197 Записывает в pColorAttachments значение ColorAttachmentReferences.GetData()
```

<a id="sym-1599998"></a>

## FVulkanSubpassDescription::SetResolveAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 200 · function

```
void FVulkanSubpassDescription::SetResolveAttachments(const TArrayView<FVulkanAttachmentReference<VkAttachmentReference2>> & ResolveAttachmentReferences)
```

AST · строки 200–207

```
202 Если (ResolveAttachmentReferences.Num() > 0)
204   Вызывает check(colorAttachmentCount == ResolveAttachmentReferences.Num())
205   Записывает в pResolveAttachments значение ResolveAttachmentReferences.GetData()
```

<a id="sym-1599999"></a>

## FVulkanSubpassDescription::SetDepthStencilAttachment

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 209 · function

```
void FVulkanSubpassDescription::SetDepthStencilAttachment(FVulkanAttachmentReference<VkAttachmentReference2> * DepthStencilAttachmentReference)
```

AST · строки 209–212

```
211 Записывает в pDepthStencilAttachment значение static_cast<VkAttachmentReference2*>(DepthStencilAttachmentReference)
```

<a id="sym-1600000"></a>

## FVulkanSubpassDescription::SetInputAttachments

Source/Runtime/VulkanRHI/Private/VulkanRenderpass.h, строка 214 · function

```
void FVulkanSubpassDescription::SetInputAttachments(FVulkanAttachmentReference<VkAttachmentReference2> * InputAttachmentReferences,uint32 NumInputAttachmentReferences)
```

AST · строки 214–218

```
216 Записывает в pInputAttachments значение static_cast<VkAttachmentReference2*>(InputAttachmentReferences)
217 Записывает в inputAttachmentCount значение NumInputAttachmentReferences
```

