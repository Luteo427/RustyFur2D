# Записи 1223001–1224000

[По модулям](README.md) · [Предыдущий том](symbols-1223.md) · [Следующий том](symbols-1225.md)

<a id="sym-1223001"></a>

## FCompositeBuffer::AppendBuffers

Source/Runtime/Core/Public/Memory/CompositeBuffer.h, строка 142 · function

```
void FCompositeBuffer::AppendBuffers(BufferType && Buffer)
```

AST · строки 142–142

```
142 Вызывает Segments.Append(Forward<BufferType>(Buffer))
```

<a id="sym-1223002"></a>

## UE::FLinearBlockAllocator::FLinearBlockAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 50 · prototype

```
UE::FLinearBlockAllocator::FLinearBlockAllocator(FMalloc * InInnerMalloc=nullptr,uint32 InBlockSize=0,ESPMode InThreadMode=ESPMode::ThreadSafe)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198019)

Комментарий исходника

```
Constructor.

@param InInnerMalloc The allocator used to allocate blocks and internal memory. If null, uses GMalloc.
@param InBlockSize The size of each block. Rounded up to MinBlockSize and next power of 2. If 0, uses
       UE::LinearAllocator::DefaultBlockSize.
@param InThreadMode If ESPMode::ThreadSafe, the allocator locks a critical section around each allocation
       and can be used from any thread. If ESPMode::NotThreadSafe, the allocator must either be used only
       from a single thread, or cannot be accessed directly and must instead be accessed through
       FLinearBlockAllocatorThreadAccessor. Each FLinearBlockAllocatorThreadAccessor owns its own block.
       The unallocated memory in each threaded block is wasted and not available to other threads.
```

<a id="sym-1223003"></a>

## UE::FLinearBlockAllocator::~FLinearBlockAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 52 · prototype

```
UE::FLinearBlockAllocator::~FLinearBlockAllocator()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198020)

<a id="sym-1223004"></a>

## UE::FLinearBlockAllocator::FLinearBlockAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 53 · prototype

```
UE::FLinearBlockAllocator::FLinearBlockAllocator(FLinearBlockAllocator &&)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223005"></a>

## UE::FLinearBlockAllocator::operator =

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 54 · prototype

```
FLinearBlockAllocator & UE::FLinearBlockAllocator::operator =(FLinearBlockAllocator &&)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223006"></a>

## UE::FLinearBlockAllocator::Malloc

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 56 · prototype

```
void * UE::FLinearBlockAllocator::Malloc(SIZE_T Size,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198021)

<a id="sym-1223007"></a>

## UE::FLinearBlockAllocator::GetAllocatedMemorySize

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 59 · prototype

```
SIZE_T UE::FLinearBlockAllocator::GetAllocatedMemorySize() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198022)

Комментарий исходника

```
Returns the size of allocated blocks, which is >= size of pointers returned from Malloc calls.
```

<a id="sym-1223008"></a>

## UE::FLinearBlockAllocator::FBlock::GetHeaderFromBlockStart

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 68 · prototype

```
FBlock * UE::FLinearBlockAllocator::FBlock::GetHeaderFromBlockStart(void * Block,uint32 BlockSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198017)

<a id="sym-1223009"></a>

## UE::FLinearBlockAllocator::FBlock::GetBlockStart

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 69 · prototype

```
void * UE::FLinearBlockAllocator::FBlock::GetBlockStart()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198018)

<a id="sym-1223010"></a>

## UE::FLinearBlockAllocator::IsThreadSafe

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 73 · prototype

```
bool UE::FLinearBlockAllocator::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198023)

<a id="sym-1223011"></a>

## UE::FLinearBlockAllocator::TryAllocateFromBlock

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 74 · prototype

```
void * UE::FLinearBlockAllocator::TryAllocateFromBlock(SIZE_T Size,uint32 Alignment,FBlock * BlockHeader)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198024)

<a id="sym-1223012"></a>

## UE::FLinearBlockAllocator::RequiresCustomAllocation

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 75 · prototype

```
bool UE::FLinearBlockAllocator::RequiresCustomAllocation(SIZE_T Size,uint32 Alignment) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198025)

<a id="sym-1223013"></a>

## UE::FLinearBlockAllocator::AddDefaultBlock

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 76 · prototype

```
FBlock * UE::FLinearBlockAllocator::AddDefaultBlock()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198026)

<a id="sym-1223014"></a>

## UE::FLinearBlockAllocator::AddCustomBlock

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 77 · prototype

```
FBlock * UE::FLinearBlockAllocator::AddCustomBlock(SIZE_T UserSize,uint32 UserAlignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198027)

<a id="sym-1223015"></a>

## UE::FLinearBlockAllocator::AllocateBlock

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 78 · prototype

```
FBlock * UE::FLinearBlockAllocator::AllocateBlock(uint32 BlockSize,uint32 BlockAlignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198028)

<a id="sym-1223016"></a>

## UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 106 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor(FLinearBlockAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198029)

<a id="sym-1223017"></a>

## UE::FLinearBlockAllocatorThreadAccessor::~FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 107 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor::~FLinearBlockAllocatorThreadAccessor()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198030)

<a id="sym-1223018"></a>

## UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 108 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor(FLinearBlockAllocatorThreadAccessor && Other)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198031)

<a id="sym-1223019"></a>

## UE::FLinearBlockAllocatorThreadAccessor::operator =

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 112 · prototype

```
FLinearBlockAllocatorThreadAccessor & UE::FLinearBlockAllocatorThreadAccessor::operator =(FLinearBlockAllocatorThreadAccessor && Other)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223020"></a>

## UE::FLinearBlockAllocatorThreadAccessor::Malloc

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 114 · prototype

```
void * UE::FLinearBlockAllocatorThreadAccessor::Malloc(SIZE_T Size,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198032)

<a id="sym-1223021"></a>

## FLinearAllocator::FLinearAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 131 · prototype

```
FLinearAllocator::FLinearAllocator(SIZE_T ReserveMemorySize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198012)

<a id="sym-1223022"></a>

## FLinearAllocator::~FLinearAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 132 · function

```
UE_FORCEINLINE_HINT FLinearAllocator::~FLinearAllocator()
```

Передаёт управление VirtualMemory.FreeVirtual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает VirtualMemory.FreeVirtual()
```

<a id="sym-1223023"></a>

## FLinearAllocator::Allocate

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 137 · prototype

```
void * FLinearAllocator::Allocate(SIZE_T Size,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223028)

<a id="sym-1223024"></a>

## FLinearAllocator::GetAllocatedMemorySize

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 139 · function

```
UE_FORCEINLINE_HINT SIZE_T FLinearAllocator::GetAllocatedMemorySize() const
```

AST · строки 139–142

```
141 Возвращает Committed
```

<a id="sym-1223025"></a>

## FLinearAllocator::CanFit

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 151 · prototype

```
bool FLinearAllocator::CanFit(SIZE_T Size,uint32 Alignment) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198014)

<a id="sym-1223026"></a>

## FLinearAllocator::ContainsPointer

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 152 · prototype

```
bool FLinearAllocator::ContainsPointer(const void * Ptr) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198015)

<a id="sym-1223027"></a>

## FLinearAllocator::FLinearAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 159 · prototype

```
FLinearAllocator::FLinearAllocator(SIZE_T ReserveMemorySize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198012)

<a id="sym-1223028"></a>

## FLinearAllocator::Allocate

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 160 · function

```
void * FLinearAllocator::Allocate(SIZE_T Size,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Возвращает результат Malloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает Malloc(Size, Alignment)
```

<a id="sym-1223029"></a>

## GetPersistentLinearAllocator

Source/Runtime/Core/Public/Memory/LinearAllocator.h, строка 168 · prototype

```
FLinearAllocator & GetPersistentLinearAllocator()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198033)

<a id="sym-1223030"></a>

## FArenaPointer::FArenaPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 44 · prototype

```
FArenaPointer::FArenaPointer()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223031"></a>

## FArenaPointer::GetArenaIndex

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 56 · function

```
UE_FORCEINLINE_HINT const uint16 FArenaPointer::GetArenaIndex() const
```

AST · строки 56–56

```
56 Возвращает uint16(UPTRINT(TaggedPointer) >> ArenaShift)
```

<a id="sym-1223032"></a>

## FArenaPointer::GetPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 57 · function

```
UE_FORCEINLINE_HINT void * FArenaPointer::GetPointer()
```

AST · строки 57–57

```
57 Возвращает reinterpret_cast<void*>(UPTRINT(TaggedPointer) & PointerMask)
```

<a id="sym-1223033"></a>

## FArenaPointer::GetPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 58 · function

```
UE_FORCEINLINE_HINT const void * FArenaPointer::GetPointer() const
```

AST · строки 58–58

```
58 Возвращает reinterpret_cast<const void*>(UPTRINT(TaggedPointer) & PointerMask)
```

<a id="sym-1223034"></a>

## FArenaPointer::SetPointerAndArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 59 · function

```
UE_FORCEINLINE_HINT void FArenaPointer::SetPointerAndArena(void * InPtr,uint16 InArenaTag)
```

AST · строки 59–59

```
59 Записывает в TaggedPointer значение reinterpret_cast<void*>(UPTRINT(InPtr) | (UPTRINT(InArenaTag) << ArenaShift))
```

<a id="sym-1223035"></a>

## FArenaPointer::FArenaPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 61 · function

```
FArenaPointer::FArenaPointer(void * Ptr,uint16 ArenaIndex)
```

AST · строки 61–61

```
61 Инициализирует — : TaggedPointer(reinterpret_cast<void*>(UPTRINT(Ptr) | (UPTRINT(ArenaIndex) << ArenaShift)))
61 Пустое тело функции.
```

<a id="sym-1223036"></a>

## FArenaPointer::operator bool

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 63 · function

```
FArenaPointer::operator bool() const
```

Границы Ctags · строки 63–63

```
63 Возвращает !!GetPointer()
```

<a id="sym-1223037"></a>

## FArenaPointer::Free

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 65 · prototype

```
void FArenaPointer::Free() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223058)

<a id="sym-1223038"></a>

## FArenaPointer::Arena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 67 · prototype

```
FMemoryArena & FArenaPointer::Arena() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198039)

<a id="sym-1223039"></a>

## TArenaPointer::TArenaPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 74 · prototype

```
TArenaPointer::TArenaPointer()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223040"></a>

## TArenaPointer::TArenaPointer

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 75 · function

```
TArenaPointer::TArenaPointer(T * Ptr,uint16 ArenaIndex)
```

AST · строки 75–75

```
75 Инициализирует — : FArenaPointer(reinterpret_cast<T*>(Ptr), ArenaIndex)
75 Пустое тело функции.
```

<a id="sym-1223041"></a>

## TArenaPointer::operator =

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 77 · function

```
TArenaPointer & TArenaPointer::operator =(T * Rhs)
```

Границы Ctags · строки 77–77

```
77 Вызывает SetPointerAndArena(Rhs, NoTag)
77 Возвращает *this
```

<a id="sym-1223042"></a>

## TArenaPointer::operator T*

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 79 · function

```
TArenaPointer::operator T*()
```

Границы Ctags · строки 79–79

```
79 Возвращает reinterpret_cast<T*>(GetPointer())
```

<a id="sym-1223043"></a>

## TArenaPointer::operator const T*

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 80 · function

```
TArenaPointer::operator const T*() const
```

Границы Ctags · строки 80–80

```
80 Возвращает reinterpret_cast<const T*>(GetPointer())
```

<a id="sym-1223044"></a>

## TArenaPointer::operator ->

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 81 · function

```
T * TArenaPointer::operator ->()
```

AST · строки 81–81

```
81 Возвращает reinterpret_cast<T*>(GetPointer())
```

<a id="sym-1223045"></a>

## TArenaPointer::operator ->

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 82 · function

```
const T * TArenaPointer::operator ->() const
```

AST · строки 82–82

```
82 Возвращает reinterpret_cast<const T*>(GetPointer())
```

<a id="sym-1223046"></a>

## FMemoryArena::FMemoryArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 90 · prototype

```
FMemoryArena::FMemoryArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198040)

<a id="sym-1223047"></a>

## FMemoryArena::~FMemoryArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 91 · prototype

```
FMemoryArena::~FMemoryArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198041)

<a id="sym-1223048"></a>

## FMemoryArena::FMemoryArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 93 · prototype

```
FMemoryArena::FMemoryArena(const FMemoryArena &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223049"></a>

## FMemoryArena::operator =

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 94 · prototype

```
FMemoryArena & FMemoryArena::operator =(const FMemoryArena &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223050"></a>

## FMemoryArena::Alloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 96 · prototype

```
UE_RESTRICT UE_NOALIAS void * FMemoryArena::Alloc(SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198042)

<a id="sym-1223051"></a>

## FMemoryArena::Free

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 97 · prototype

```
UE_NOALIAS void FMemoryArena::Free(const void * MemoryBlock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198043)

<a id="sym-1223052"></a>

## FMemoryArena::GetBlockSize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 99 · prototype

```
SIZE_T FMemoryArena::GetBlockSize(const void * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198044)

<a id="sym-1223053"></a>

## FMemoryArena::GetDebugName

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 100 · prototype

```
const TCHAR * FMemoryArena::GetDebugName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198045)

<a id="sym-1223054"></a>

## FMemoryArena::InternalAlloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 103 · prototype

```
void * FMemoryArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223055"></a>

## FMemoryArena::InternalFree

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 104 · prototype

```
void FMemoryArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198046)

<a id="sym-1223056"></a>

## FMemoryArena::InternalGetBlockSize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 105 · prototype

```
SIZE_T FMemoryArena::InternalGetBlockSize(const void * MemoryBlock) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223057"></a>

## FMemoryArena::InternalGetDebugName

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 107 · prototype

```
const TCHAR * FMemoryArena::InternalGetDebugName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198047)

<a id="sym-1223058"></a>

## FArenaPointer::Free

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 117 · function

```
void FArenaPointer::Free() const
```

AST · строки 117–120

```
119 Возвращает Arena().Free(GetPointer())
```

<a id="sym-1223059"></a>

## ArenaRealloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 124 · prototype

```
FArenaPointer ArenaRealloc(FArenaPointer InPtr,SIZE_T OldSize,SIZE_T NewSize,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198049)

<a id="sym-1223060"></a>

## ArenaRealloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 125 · prototype

```
FArenaPointer ArenaRealloc(FMemoryArena * Arena,void * InPtr,SIZE_T OldSize,SIZE_T NewSize,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198048)

<a id="sym-1223061"></a>

## FHeapArena::FHeapArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 137 · prototype

```
FHeapArena::FHeapArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198050)

<a id="sym-1223062"></a>

## FHeapArena::~FHeapArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 138 · prototype

```
FHeapArena::~FHeapArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198051)

<a id="sym-1223063"></a>

## FHeapArena::InternalAlloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 141 · prototype

```
void * FHeapArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198052)

<a id="sym-1223064"></a>

## FHeapArena::InternalFree

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 142 · prototype

```
void FHeapArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198053)

<a id="sym-1223065"></a>

## FHeapArena::InternalGetBlockSize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 143 · prototype

```
SIZE_T FHeapArena::InternalGetBlockSize(const void * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198054)

<a id="sym-1223066"></a>

## FHeapArena::InternalGetDebugName

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 144 · prototype

```
const TCHAR * FHeapArena::InternalGetDebugName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198055)

<a id="sym-1223067"></a>

## FMallocArena::FMallocArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 158 · prototype

```
FMallocArena::FMallocArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198056)

<a id="sym-1223068"></a>

## FMallocArena::~FMallocArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 159 · prototype

```
FMallocArena::~FMallocArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198057)

<a id="sym-1223069"></a>

## FMallocArena::InternalAlloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 162 · prototype

```
void * FMallocArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198058)

<a id="sym-1223070"></a>

## FMallocArena::InternalFree

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 163 · prototype

```
void FMallocArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198059)

<a id="sym-1223071"></a>

## FMallocArena::InternalGetBlockSize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 164 · prototype

```
SIZE_T FMallocArena::InternalGetBlockSize(const void * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198060)

<a id="sym-1223072"></a>

## FMallocArena::InternalGetDebugName

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 165 · prototype

```
const TCHAR * FMallocArena::InternalGetDebugName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198061)

<a id="sym-1223073"></a>

## FAnsiArena::FAnsiArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 176 · prototype

```
FAnsiArena::FAnsiArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198062)

<a id="sym-1223074"></a>

## FAnsiArena::~FAnsiArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 177 · prototype

```
FAnsiArena::~FAnsiArena()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198063)

<a id="sym-1223075"></a>

## FAnsiArena::InternalAlloc

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 180 · prototype

```
void * FAnsiArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198064)

<a id="sym-1223076"></a>

## FAnsiArena::InternalFree

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 181 · prototype

```
void FAnsiArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198065)

<a id="sym-1223077"></a>

## FAnsiArena::InternalGetBlockSize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 182 · prototype

```
SIZE_T FAnsiArena::InternalGetBlockSize(const void * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198066)

<a id="sym-1223078"></a>

## FAnsiArena::InternalGetDebugName

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 183 · prototype

```
const TCHAR * FAnsiArena::InternalGetDebugName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198067)

<a id="sym-1223079"></a>

## FArenaMap::Initialize

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 195 · prototype

```
void FArenaMap::Initialize()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198068)

<a id="sym-1223080"></a>

## FArenaMap::Reset

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 199 · prototype

```
void FArenaMap::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198069)

Комментарий исходника

```
Reset the state of the arena map - this is here only for testing and benchmarking purposes
and would never normally be called during normal execution
```

<a id="sym-1223081"></a>

## FArenaMap::SetRangeToArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 202 · prototype

```
void FArenaMap::SetRangeToArena(const void * VaBase,SIZE_T VaSize,FMemoryArena * ArenaPtr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198070)

Комментарий исходника

```
Associate an arena with a virtual address range
```

<a id="sym-1223082"></a>

## FArenaMap::ClearRange

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 205 · prototype

```
void FArenaMap::ClearRange(const void * VaBase,SIZE_T VaSize)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198071)

Комментарий исходника

```
Mark range as unallocated
```

<a id="sym-1223083"></a>

## FArenaMap::MapPtrToArena

Source/Runtime/Core/Public/Memory/MemoryArena.h, строка 208 · prototype

```
FMemoryArena * FArenaMap::MapPtrToArena(const void * VaBase)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198072)

Комментарий исходника

```
Map a virtual address to a memory arena
```

<a id="sym-1223084"></a>

## TMemoryView::TMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 35 · prototype

```
TMemoryView::TMemoryView()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223085"></a>

## TMemoryView::TMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 42 · function

```
TMemoryView::TMemoryView(const TMemoryView<OtherDataType> & InView)
```

AST · строки 42–46

```
43 Инициализирует — : Data(InView.Data) , Size(InView.Size)
45 Пустое тело функции.
```

<a id="sym-1223086"></a>

## TMemoryView::TMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 49 · function

```
TMemoryView::TMemoryView(DataType * InData,uint64 InSize)
```

AST · строки 49–53

```
50 Инициализирует — : Data(InData) , Size(InSize)
52 Пустое тело функции.
```

<a id="sym-1223087"></a>

## TMemoryView::TMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 60 · function

```
TMemoryView::TMemoryView(DataType * InData,DataEndType * InDataEnd)
```

AST · строки 60–64

```
61 Инициализирует — : Data(InData) , Size(static_cast<uint64>(static_cast<ByteType*>(ImplicitConv<DataType*>(InDataEnd)) - static_cast<ByteType*>(InData)))
63 Пустое тело функции.
```

<a id="sym-1223088"></a>

## TMemoryView::TMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 69 · function

```
requires std::is_convertible_v<decltype(GetDataHelper (DeclVal<RangeType> ())) ,DataType * >  TMemoryView::TMemoryView(RangeType & Range)
```

AST · строки 69–72

```
70 Инициализирует — : TMemoryView(GetDataHelper(Range), (uint64)GetNum(Range) * sizeof(*GetDataHelper(Range)))
71 Пустое тело функции.
```

<a id="sym-1223089"></a>

## TMemoryView::GetData

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 75 · function

```
DataType * TMemoryView::GetData() const
```

AST · строки 75–75

```
75 Возвращает Data
```

<a id="sym-1223090"></a>

## TMemoryView::GetDataEnd

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 78 · function

```
DataType * TMemoryView::GetDataEnd() const
```

Возвращает результат GetDataAtOffsetNoCheck с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает GetDataAtOffsetNoCheck(Size)
```

<a id="sym-1223091"></a>

## TMemoryView::GetSize

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 81 · function

```
uint64 TMemoryView::GetSize() const
```

AST · строки 81–81

```
81 Возвращает Size
```

<a id="sym-1223092"></a>

## TMemoryView::IsEmpty

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 84 · function

```
bool TMemoryView::IsEmpty() const
```

Результат определяет оператор == для левого операнда Size и правого операнда 0.

AST · строки 84–84

```
84 Возвращает Size == 0
```

<a id="sym-1223093"></a>

## TMemoryView::Reset

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 87 · function

```
void TMemoryView::Reset()
```

AST · строки 87–87

```
87 Записывает в *this значение TMemoryView()
```

<a id="sym-1223094"></a>

## TMemoryView::Left

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 90 · function

```
TMemoryView TMemoryView::Left(uint64 InSize) const
```

AST · строки 90–95

```
92 Объявляет — TMemoryView View(*this);
93 Вызывает View.LeftInline(InSize)
94 Возвращает View
```

<a id="sym-1223095"></a>

## TMemoryView::LeftChop

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 98 · function

```
TMemoryView TMemoryView::LeftChop(uint64 InSize) const
```

AST · строки 98–103

```
100 Объявляет — TMemoryView View(*this);
101 Вызывает View.LeftChopInline(InSize)
102 Возвращает View
```

<a id="sym-1223096"></a>

## TMemoryView::Right

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 106 · function

```
TMemoryView TMemoryView::Right(uint64 InSize) const
```

AST · строки 106–111

```
108 Объявляет — TMemoryView View(*this);
109 Вызывает View.RightInline(InSize)
110 Возвращает View
```

<a id="sym-1223097"></a>

## TMemoryView::RightChop

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 114 · function

```
TMemoryView TMemoryView::RightChop(uint64 InSize) const
```

AST · строки 114–119

```
116 Объявляет — TMemoryView View(*this);
117 Вызывает View.RightChopInline(InSize)
118 Возвращает View
```

<a id="sym-1223098"></a>

## TMemoryView::Mid

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 122 · function

```
TMemoryView TMemoryView::Mid(uint64 InOffset,uint64 InSize=TNumericLimits<uint64>::Max ()) const
```

AST · строки 122–127

```
124 Объявляет — TMemoryView View(*this);
125 Вызывает View.MidInline(InOffset, InSize)
126 Возвращает View
```

<a id="sym-1223099"></a>

## TMemoryView::LeftInline

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 130 · function

```
void TMemoryView::LeftInline(uint64 InSize)
```

AST · строки 130–133

```
132 Записывает в Size значение FMath::Min(Size, InSize)
```

<a id="sym-1223100"></a>

## TMemoryView::LeftChopInline

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 136 · function

```
void TMemoryView::LeftChopInline(uint64 InSize)
```

AST · строки 136–139

```
138 Обновляет Size операцией -= с FMath::Min(Size, InSize)
```

<a id="sym-1223101"></a>

## TMemoryView::RightInline

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 142 · function

```
void TMemoryView::RightInline(uint64 InSize)
```

AST · строки 142–148

```
144 Объявляет — const uint64 OldSize = Size;
145 Объявляет — const uint64 NewSize = FMath::Min(OldSize, InSize);
146 Записывает в Data значение GetDataAtOffsetNoCheck(OldSize - NewSize)
147 Записывает в Size значение NewSize
```

<a id="sym-1223102"></a>

## TMemoryView::RightChopInline

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 151 · function

```
void TMemoryView::RightChopInline(uint64 InSize)
```

AST · строки 151–156

```
153 Объявляет — const uint64 Offset = FMath::Min(Size, InSize);
154 Записывает в Data значение GetDataAtOffsetNoCheck(Offset)
155 Обновляет Size операцией -= с Offset
```

<a id="sym-1223103"></a>

## TMemoryView::MidInline

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 159 · function

```
void TMemoryView::MidInline(uint64 InOffset,uint64 InSize=TNumericLimits<uint64>::Max ())
```

AST · строки 159–163

```
161 Вызывает RightChopInline(InOffset)
162 Вызывает LeftInline(InSize)
```

<a id="sym-1223104"></a>

## TMemoryView::Contains

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 167 · function

```
bool TMemoryView::Contains(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 167–170

```
169 Возвращает Data <= InView.Data && GetDataAtOffsetNoCheck(Size) >= InView.GetDataAtOffsetNoCheck(InView.Size)
```

<a id="sym-1223105"></a>

## TMemoryView::Intersects

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 174 · function

```
bool TMemoryView::Intersects(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 174–177

```
176 Возвращает Data < InView.GetDataAtOffsetNoCheck(InView.Size) && InView.Data < GetDataAtOffsetNoCheck(Size)
```

<a id="sym-1223106"></a>

## TMemoryView::CompareBytes

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 181 · function

```
int32 TMemoryView::CompareBytes(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 181–185

```
183 Объявляет — const int32 Compare = Data == InView.Data ? 0 : FMemory::Memcmp(Data, InView.Data, FMath::Min(Size, InView.Size));
184 Возвращает Compare || Size == InView.Size ? Compare : Size < InView.Size ? -1 : 1
```

<a id="sym-1223107"></a>

## TMemoryView::EqualBytes

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 189 · function

```
bool TMemoryView::EqualBytes(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 189–192

```
191 Возвращает Size == InView.Size && (Data == InView.Data || FMemory::Memcmp(Data, InView.Data, Size) == 0)
```

<a id="sym-1223108"></a>

## TMemoryView::Equals

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 196 · function

```
bool TMemoryView::Equals(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 196–199

```
198 Возвращает Size == InView.Size && (Size == 0 || Data == InView.Data)
```

<a id="sym-1223109"></a>

## TMemoryView::operator ==

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 203 · function

```
bool TMemoryView::operator ==(const TMemoryView<OtherDataType> & InView) const
```

Возвращает результат Equals с аргументами InView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает Equals(InView)
```

<a id="sym-1223110"></a>

## TMemoryView::operator !=

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 210 · function

```
bool TMemoryView::operator !=(const TMemoryView<OtherDataType> & InView) const
```

AST · строки 210–213

```
212 Возвращает !Equals(InView)
```

<a id="sym-1223111"></a>

## TMemoryView::operator +=

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 216 · function

```
TMemoryView & TMemoryView::operator +=(uint64 InOffset)
```

Границы Ctags · строки 216–220

```
218 Вызывает RightChopInline(InOffset)
219 Возвращает *this
```

<a id="sym-1223112"></a>

## TMemoryView::CopyFrom

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 223 · function

```
TMemoryView TMemoryView::CopyFrom(FMemoryView InView) const
```

AST с фрагментами · строки 223–232

```
225 Вызывает checkf(InView.Size <= Size, TEXT("Failed to copy from a view of %" UINT64_FMT " bytes " "to a view of %" UINT64_FMT " bytes."), InView.Size, Size)
227 Если (InView.Size)
229   Вызывает FMemory::Memcpy(Data, InView.Data, InView.Size)
231 Возвращает RightChop(InView.Size)
```

<a id="sym-1223113"></a>

## TMemoryView::GetDataAtOffsetNoCheck

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 236 · function

```
DataType * TMemoryView::GetDataAtOffsetNoCheck(uint64 InOffset) const
```

AST · строки 236–239

```
238 Возвращает reinterpret_cast<ByteType*>(Data) + InOffset
```

<a id="sym-1223114"></a>

## operator +

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 251 · function

```
TMemoryView<DataType> operator +(const TMemoryView<DataType> & View,uint64 Offset)
```

AST · строки 251–254

```
253 Возвращает TMemoryView<DataType>(View) += Offset
```

<a id="sym-1223115"></a>

## operator +

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 258 · function

```
TMemoryView<DataType> operator +(uint64 Offset,const TMemoryView<DataType> & View)
```

AST · строки 258–261

```
260 Возвращает TMemoryView<DataType>(View) += Offset
```

<a id="sym-1223116"></a>

## MakeMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 264 · function

```
TMemoryView<void> MakeMemoryView(void * Data,uint64 Size)
```

AST · строки 264–267

```
266 Возвращает TMemoryView<void>(Data, Size)
```

<a id="sym-1223117"></a>

## MakeMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 270 · function

```
TMemoryView<const void> MakeMemoryView(const void * Data,uint64 Size)
```

AST · строки 270–273

```
272 Возвращает TMemoryView<const void>(Data, Size)
```

<a id="sym-1223118"></a>

## MakeMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 277 · function

```
auto MakeMemoryView(DataType * Data,DataEndType * DataEnd)
```

AST · строки 277–284

```
281 Операция — using VoidType = std::conditional_t<std::is_const_v<DataType> || std::is_const_v<DataEndType>, const void, void>;
283 Возвращает TMemoryView<VoidType>(Data, DataEnd)
```

<a id="sym-1223119"></a>

## MakeMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 292 · function

```
TMemoryView<const void> MakeMemoryView(std::initializer_list<typename TIdentity<T>::Type> List)
```

AST · строки 292–295

```
294 Возвращает TMemoryView<const void>(GetData(List), GetNum(List) * sizeof(T))
```

<a id="sym-1223120"></a>

## MakeMemoryView

Source/Runtime/Core/Public/Memory/MemoryView.h, строка 302 · function

```
auto MakeMemoryView(ContainerType && Container)
```

AST · строки 302–308

```
304 Операция — using ElementType = typename TRemovePointer<decltype(GetData(DeclVal<ContainerType>()))>::Type;
305 Объявляет — constexpr bool bIsConst = std::is_const_v<ElementType>;
306 Операция — using DataType = std::conditional_t<bIsConst, const void, void>;
307 Возвращает TMemoryView<DataType>(GetData(Container), GetNum(Container) * sizeof(ElementType))
```

<a id="sym-1223121"></a>

## FBufferOwner::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 55 · prototype

```
FBufferOwner::FRIEND_ENUM_CLASS_FLAGS(EBufferOwnerFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1223122"></a>

## FBufferOwner::FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 58 · prototype

```
FBufferOwner::FBufferOwner()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223123"></a>

## FBufferOwner::FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 60 · prototype

```
FBufferOwner::FBufferOwner(const FBufferOwner &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223124"></a>

## FBufferOwner::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 61 · prototype

```
FBufferOwner & FBufferOwner::operator =(const FBufferOwner &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223125"></a>

## FBufferOwner::FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 63 · prototype

```
FBufferOwner::FBufferOwner(void * InData,uint64 InSize)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223279)

<a id="sym-1223126"></a>

## FBufferOwner::~FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 64 · prototype

```
FBufferOwner::~FBufferOwner()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223280)

<a id="sym-1223127"></a>

## FBufferOwner::MaterializeBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 73 · prototype

```
void FBufferOwner::MaterializeBuffer()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223281)

Комментарий исходника

```
Materialize the buffer by making it ready to be accessed.

This will be called before any access to the data or size, unless SetIsMaterialized is called
by the constructor. Accesses from multiple threads will cause multiple calls to this function
until at least one has finished.
```

<a id="sym-1223128"></a>

## FBufferOwner::FreeBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 82 · prototype

```
void FBufferOwner::FreeBuffer()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223129"></a>

## FBufferOwner::GetData

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 84 · prototype

```
void * FBufferOwner::GetData()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223282)

<a id="sym-1223130"></a>

## FBufferOwner::GetSize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 85 · prototype

```
uint64 FBufferOwner::GetSize()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223283)

<a id="sym-1223131"></a>

## FBufferOwner::SetBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 86 · prototype

```
void FBufferOwner::SetBuffer(void * InData,uint64 InSize)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223284)

<a id="sym-1223132"></a>

## FBufferOwner::IsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 88 · prototype

```
bool FBufferOwner::IsOwned() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223285)

<a id="sym-1223133"></a>

## FBufferOwner::SetIsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 89 · prototype

```
void FBufferOwner::SetIsOwned()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223286)

<a id="sym-1223134"></a>

## FBufferOwner::IsImmutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 91 · prototype

```
bool FBufferOwner::IsImmutable() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223287)

<a id="sym-1223135"></a>

## FBufferOwner::SetIsImmutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 92 · prototype

```
void FBufferOwner::SetIsImmutable()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223288)

<a id="sym-1223136"></a>

## FBufferOwner::Materialize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 94 · prototype

```
void FBufferOwner::Materialize()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223289)

<a id="sym-1223137"></a>

## FBufferOwner::IsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 95 · prototype

```
bool FBufferOwner::IsMaterialized() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223290)

<a id="sym-1223138"></a>

## FBufferOwner::SetIsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 96 · prototype

```
void FBufferOwner::SetIsMaterialized()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223291)

<a id="sym-1223139"></a>

## FBufferOwner::GetTotalRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 98 · prototype

```
uint32 FBufferOwner::GetTotalRefCount() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223292)

<a id="sym-1223140"></a>

## FBufferOwner::GetTotalRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 103 · prototype

```
uint32 FBufferOwner::GetTotalRefCount(uint64 RefCountsAndFlags)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223293)

<a id="sym-1223141"></a>

## FBufferOwner::GetSharedRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 104 · function

```
uint32 FBufferOwner::GetSharedRefCount(uint64 RefCountsAndFlags)
```

AST · строки 104–104

```
104 Возвращает uint32(RefCountsAndFlags >> 0) & RefCountMask
```

<a id="sym-1223142"></a>

## FBufferOwner::SetSharedRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 105 · function

```
uint64 FBufferOwner::SetSharedRefCount(uint32 RefCount)
```

AST · строки 105–105

```
105 Возвращает uint64(RefCount) << 0
```

<a id="sym-1223143"></a>

## FBufferOwner::GetWeakRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 106 · function

```
uint32 FBufferOwner::GetWeakRefCount(uint64 RefCountsAndFlags)
```

AST · строки 106–106

```
106 Возвращает uint32(RefCountsAndFlags >> 30) & RefCountMask
```

<a id="sym-1223144"></a>

## FBufferOwner::SetWeakRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 107 · function

```
uint64 FBufferOwner::SetWeakRefCount(uint32 RefCount)
```

AST · строки 107–107

```
107 Возвращает uint64(RefCount) << 30
```

<a id="sym-1223145"></a>

## FBufferOwner::GetFlags

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 108 · function

```
EBufferOwnerFlags FBufferOwner::GetFlags(uint64 RefCountsAndFlags)
```

Возвращает результат EBufferOwnerFlags с аргументами RefCountsAndFlags >> 60. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает EBufferOwnerFlags(RefCountsAndFlags >> 60)
```

<a id="sym-1223146"></a>

## FBufferOwner::SetFlags

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 109 · function

```
uint64 FBufferOwner::SetFlags(EBufferOwnerFlags Flags)
```

AST · строки 109–109

```
109 Возвращает uint64(Flags) << 60
```

<a id="sym-1223147"></a>

## FBufferOwner::IsUniqueOwnedMutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 112 · prototype

```
bool FBufferOwner::IsUniqueOwnedMutable() const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223294)

Комментарий исходника

```
Returns whether this has one total reference, is owned, and is not immutable.
```

<a id="sym-1223148"></a>

## FBufferOwner::AddSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 114 · prototype

```
void FBufferOwner::AddSharedReference()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223295)

<a id="sym-1223149"></a>

## FBufferOwner::ReleaseSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 115 · prototype

```
void FBufferOwner::ReleaseSharedReference()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223296)

<a id="sym-1223150"></a>

## FBufferOwner::TryAddSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 116 · prototype

```
bool FBufferOwner::TryAddSharedReference()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223297)

<a id="sym-1223151"></a>

## FBufferOwner::AddWeakReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 117 · prototype

```
void FBufferOwner::AddWeakReference()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223298)

<a id="sym-1223152"></a>

## FBufferOwner::ReleaseWeakReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 118 · prototype

```
void FBufferOwner::ReleaseWeakReference()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223299)

<a id="sym-1223153"></a>

## UE::SharedBuffer::Private::FSharedOps::HasRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 139 · function

```
bool UE::SharedBuffer::Private::FSharedOps::HasRef(FBufferOwner & Owner)
```

AST · строки 139–139

```
139 Возвращает Owner.GetTotalRefCount() > 0
```

<a id="sym-1223154"></a>

## UE::SharedBuffer::Private::FSharedOps::TryAddRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 140 · function

```
bool UE::SharedBuffer::Private::FSharedOps::TryAddRef(FBufferOwner & Owner)
```

Возвращает результат Owner.TryAddSharedReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает Owner.TryAddSharedReference()
```

<a id="sym-1223155"></a>

## UE::SharedBuffer::Private::FSharedOps::AddRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 141 · function

```
void UE::SharedBuffer::Private::FSharedOps::AddRef(FBufferOwner & Owner)
```

Передаёт управление Owner.AddSharedReference без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает Owner.AddSharedReference()
```

<a id="sym-1223156"></a>

## UE::SharedBuffer::Private::FSharedOps::Release

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 142 · function

```
void UE::SharedBuffer::Private::FSharedOps::Release(FBufferOwner * Owner)
```

AST · строки 142–142

```
142 Если (Owner)
142   Вызывает Owner->ReleaseSharedReference()
```

<a id="sym-1223157"></a>

## UE::SharedBuffer::Private::FWeakOps::HasRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 147 · function

```
bool UE::SharedBuffer::Private::FWeakOps::HasRef(FBufferOwner & Owner)
```

AST · строки 147–147

```
147 Возвращает Owner.GetTotalRefCount() > 0
```

<a id="sym-1223158"></a>

## UE::SharedBuffer::Private::FWeakOps::TryAddRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 148 · function

```
bool UE::SharedBuffer::Private::FWeakOps::TryAddRef(FBufferOwner & Owner)
```

AST · строки 148–148

```
148 Вызывает AddRef(Owner)
148 Возвращает true
```

<a id="sym-1223159"></a>

## UE::SharedBuffer::Private::FWeakOps::AddRef

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 149 · function

```
void UE::SharedBuffer::Private::FWeakOps::AddRef(FBufferOwner & Owner)
```

Передаёт управление Owner.AddWeakReference без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает Owner.AddWeakReference()
```

<a id="sym-1223160"></a>

## UE::SharedBuffer::Private::FWeakOps::Release

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 150 · function

```
void UE::SharedBuffer::Private::FWeakOps::Release(FBufferOwner * Owner)
```

AST · строки 150–150

```
150 Если (Owner)
150   Вызывает Owner->ReleaseWeakReference()
```

<a id="sym-1223161"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::CopyFrom

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 162 · prototype

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::CopyFrom(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223300)

<a id="sym-1223162"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::MoveFrom

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 165 · prototype

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::MoveFrom(TBufferOwnerPtr<FOtherOps> && Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223301)

<a id="sym-1223163"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 168 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223164"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 169 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(FBufferOwner * const InOwner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198073)

<a id="sym-1223165"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 171 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(const TBufferOwnerPtr & Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223302)

<a id="sym-1223166"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 172 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(TBufferOwnerPtr && Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223303)

<a id="sym-1223167"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 175 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223304)

<a id="sym-1223168"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 177 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(TBufferOwnerPtr<FOtherOps> && Ptr)
```

[Разбор связанной реализации](symbols-1224.md#sym-1223305)

<a id="sym-1223169"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::~TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 179 · prototype

```
UE::SharedBuffer::Private::TBufferOwnerPtr::~TBufferOwnerPtr()
```

[Разбор связанной реализации](symbols-1224.md#sym-1223306)

<a id="sym-1223170"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 181 · prototype

```
TBufferOwnerPtr & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(const TBufferOwnerPtr & Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223171"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 182 · prototype

```
TBufferOwnerPtr & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(TBufferOwnerPtr && Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223172"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 185 · prototype

```
TBufferOwnerPtr & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223173"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 187 · prototype

```
TBufferOwnerPtr & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(TBufferOwnerPtr<FOtherOps> && Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223174"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 190 · prototype

```
bool UE::SharedBuffer::Private::TBufferOwnerPtr::operator ==(const TBufferOwnerPtr<FOtherOps> & Ptr) const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223311)

<a id="sym-1223175"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 192 · prototype

```
bool UE::SharedBuffer::Private::TBufferOwnerPtr::operator !=(const TBufferOwnerPtr<FOtherOps> & Ptr) const
```

[Разбор связанной реализации](symbols-1224.md#sym-1223312)

<a id="sym-1223176"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::Get

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 194 · function

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::Get() const
```

AST · строки 194–194

```
194 Возвращает Owner
```

<a id="sym-1223177"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator ->

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 195 · function

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает Get()
```

<a id="sym-1223178"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator bool

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 196 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::operator bool() const
```

Границы Ctags · строки 196–196

```
196 Возвращает !IsNull()
```

<a id="sym-1223179"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::IsNull

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 197 · function

```
bool UE::SharedBuffer::Private::TBufferOwnerPtr::IsNull() const
```

Результат определяет оператор == для левого операнда Owner и правого операнда nullptr.

AST · строки 197–197

```
197 Возвращает Owner == nullptr
```

<a id="sym-1223180"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::Reset

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 199 · prototype

```
void UE::SharedBuffer::Private::TBufferOwnerPtr::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198074)

<a id="sym-1223181"></a>

## FUniqueBuffer::Alloc

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 221 · prototype

```
FUniqueBuffer FUniqueBuffer::Alloc(uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198082)

Комментарий исходника

```
Make an uninitialized owned buffer of the specified size.
```

<a id="sym-1223182"></a>

## FUniqueBuffer::AllocZeroed

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 223 · prototype

```
FUniqueBuffer FUniqueBuffer::AllocZeroed(uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198083)

Комментарий исходника

```
Make a zeroed owned buffer of the specified size.
```

<a id="sym-1223183"></a>

## FUniqueBuffer::Clone

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 226 · prototype

```
FUniqueBuffer FUniqueBuffer::Clone(FMemoryView View)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198084)

Комментарий исходника

```
Make an owned clone of the input.
```

<a id="sym-1223184"></a>

## FUniqueBuffer::Clone

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 227 · prototype

```
FUniqueBuffer FUniqueBuffer::Clone(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198085)

Комментарий исходника

```
Make an owned clone of the input.
```

<a id="sym-1223185"></a>

## FUniqueBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 230 · prototype

```
FUniqueBuffer FUniqueBuffer::MakeView(FMutableMemoryView View)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198086)

Комментарий исходника

```
Make a non-owned view of the input.
```

<a id="sym-1223186"></a>

## FUniqueBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 231 · prototype

```
FUniqueBuffer FUniqueBuffer::MakeView(void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198087)

Комментарий исходника

```
Make a non-owned view of the input.
```

<a id="sym-1223187"></a>

## FUniqueBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 240 · prototype

```
FUniqueBuffer FUniqueBuffer::TakeOwnership(void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1224.md#sym-1223272) · [вариант 2](symbols-1224.md#sym-1223274)

<a id="sym-1223188"></a>

## FUniqueBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 249 · prototype

```
FUniqueBuffer FUniqueBuffer::TakeOwnership(void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1224.md#sym-1223272) · [вариант 2](symbols-1224.md#sym-1223274)

<a id="sym-1223189"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 252 · prototype

```
FUniqueBuffer::FUniqueBuffer()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223190"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 255 · prototype

```
FUniqueBuffer::FUniqueBuffer(FBufferOwner * Owner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198088)

Комментарий исходника

```
Construct a unique buffer from a new unreferenced buffer owner.
```

<a id="sym-1223191"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 257 · prototype

```
FUniqueBuffer::FUniqueBuffer(FUniqueBuffer &&)
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223192"></a>

## FUniqueBuffer::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 258 · prototype

```
FUniqueBuffer & FUniqueBuffer::operator =(FUniqueBuffer &&)
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1223193"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 260 · prototype

```
FUniqueBuffer::FUniqueBuffer(const FUniqueBuffer &)
```

Явное объявление · строки 260–260

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223194"></a>

## FUniqueBuffer::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 261 · prototype

```
FUniqueBuffer & FUniqueBuffer::operator =(const FUniqueBuffer &)
```

Явное объявление · строки 261–261

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223195"></a>

## FUniqueBuffer::Reset

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 264 · prototype

```
void FUniqueBuffer::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198090)

Комментарий исходника

```
Reset this to null.
```

<a id="sym-1223196"></a>

## FUniqueBuffer::GetData

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 267 · function

```
void * FUniqueBuffer::GetData()
```

AST · строки 267–267

```
267 Возвращает Owner ? Owner->GetData() : nullptr
```

<a id="sym-1223197"></a>

## FUniqueBuffer::GetData

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 268 · function

```
const void * FUniqueBuffer::GetData() const
```

AST · строки 268–268

```
268 Возвращает Owner ? Owner->GetData() : nullptr
```

<a id="sym-1223198"></a>

## FUniqueBuffer::GetSize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 271 · function

```
uint64 FUniqueBuffer::GetSize() const
```

AST · строки 271–271

```
271 Возвращает Owner ? Owner->GetSize() : 0
```

<a id="sym-1223199"></a>

## FUniqueBuffer::GetView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 274 · function

```
FMutableMemoryView FUniqueBuffer::GetView()
```

AST · строки 274–274

```
274 Возвращает FMutableMemoryView(GetData(), GetSize())
```

<a id="sym-1223200"></a>

## FUniqueBuffer::GetView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 275 · function

```
FMemoryView FUniqueBuffer::GetView() const
```

AST · строки 275–275

```
275 Возвращает FMemoryView(GetData(), GetSize())
```

<a id="sym-1223201"></a>

## FUniqueBuffer::operator FMutableMemoryView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 276 · function

```
FUniqueBuffer::operator FMutableMemoryView()
```

Возвращает результат GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–276

```
276 Возвращает GetView()
```

<a id="sym-1223202"></a>

## FUniqueBuffer::operator FMemoryView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 277 · function

```
FUniqueBuffer::operator FMemoryView() const
```

Возвращает результат GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–277

```
277 Возвращает GetView()
```

<a id="sym-1223203"></a>

## FUniqueBuffer::operator bool

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 280 · function

```
FUniqueBuffer::operator bool() const
```

Границы Ctags · строки 280–280

```
280 Возвращает !IsNull()
```

<a id="sym-1223204"></a>

## FUniqueBuffer::IsNull

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 287 · function

```
bool FUniqueBuffer::IsNull() const
```

Возвращает результат Owner.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает Owner.IsNull()
```

<a id="sym-1223205"></a>

## FUniqueBuffer::IsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 290 · function

```
bool FUniqueBuffer::IsOwned() const
```

AST · строки 290–290

```
290 Возвращает !Owner || Owner->IsOwned()
```

<a id="sym-1223206"></a>

## FUniqueBuffer::MakeOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 293 · prototype

```
FUniqueBuffer FUniqueBuffer::MakeOwned()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198091)

Комментарий исходника

```
Returns a buffer that is owned, by cloning if not owned.
```

<a id="sym-1223207"></a>

## FUniqueBuffer::IsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 296 · function

```
bool FUniqueBuffer::IsMaterialized() const
```

AST · строки 296–296

```
296 Возвращает !Owner || Owner->IsMaterialized()
```

<a id="sym-1223208"></a>

## FUniqueBuffer::Materialize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 303 · prototype

```
void FUniqueBuffer::Materialize() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198092)

Комментарий исходника

```
Materialize the buffer by making its data and size available.

The buffer is automatically materialized by GetData, GetSize, GetView.
```

<a id="sym-1223209"></a>

## FUniqueBuffer::MoveToShared

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 310 · prototype

```
FSharedBuffer FUniqueBuffer::MoveToShared()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198093)

Комментарий исходника

```
Convert this to an immutable shared buffer, leaving this null.

Steals the buffer owner from the unique buffer.
```

<a id="sym-1223210"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 317 · prototype

```
FUniqueBuffer::FUniqueBuffer(FOwnerPtrType && SharedOwner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198089)

<a id="sym-1223211"></a>

## ToPrivateOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 319 · function

```
const FOwnerPtrType & ToPrivateOwnerPtr(const FUniqueBuffer & Buffer)
```

Границы Ctags · строки 319–319

```
319 Возвращает Buffer.Owner
```

<a id="sym-1223212"></a>

## ToPrivateOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 320 · function

```
FOwnerPtrType ToPrivateOwnerPtr(FUniqueBuffer && Buffer)
```

Возвращает результат MoveTemp с аргументами Buffer.Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает MoveTemp(Buffer.Owner)
```

<a id="sym-1223213"></a>

## GetTypeHash

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 325 · function

```
uint32 GetTypeHash(const FUniqueBuffer & Buffer)
```

AST · строки 325–325

```
325 Возвращает PointerHash(ToPrivateOwnerPtr(Buffer).Get())
```

<a id="sym-1223214"></a>

## FUniqueBuffer::operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 327 · function

```
bool FUniqueBuffer::operator ==(const FUniqueBuffer & BufferB) const
```

AST · строки 327–327

```
327 Возвращает ToPrivateOwnerPtr(*this) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223215"></a>

## FUniqueBuffer::operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 329 · function

```
bool FUniqueBuffer::operator !=(const FUniqueBuffer & BufferB) const
```

AST · строки 329–329

```
329 Возвращает ToPrivateOwnerPtr(*this) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223216"></a>

## FSharedBuffer::Clone

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 344 · prototype

```
FSharedBuffer FSharedBuffer::Clone(FMemoryView View)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198095)

Комментарий исходника

```
Make an owned clone of the input.
```

<a id="sym-1223217"></a>

## FSharedBuffer::Clone

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 345 · prototype

```
FSharedBuffer FSharedBuffer::Clone(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198096)

Комментарий исходника

```
Make an owned clone of the input.
```

<a id="sym-1223218"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 348 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198097)

Комментарий исходника

```
Make a non-owned view of the input.
```

<a id="sym-1223219"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 349 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198100)

Комментарий исходника

```
Make a non-owned view of the input.
```

<a id="sym-1223220"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 352 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View,FSharedBuffer && OuterBuffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198098)

Комментарий исходника

```
Make a view of the input within its outer buffer. Ownership matches OuterBuffer.
```

<a id="sym-1223221"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 353 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View,const FSharedBuffer & OuterBuffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198099)

Комментарий исходника

```
Make a view of the input within its outer buffer. Ownership matches OuterBuffer.
```

<a id="sym-1223222"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 354 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size,FSharedBuffer && OuterBuffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198101)

Комментарий исходника

```
Make a view of the input within its outer buffer. Ownership matches OuterBuffer.
```

<a id="sym-1223223"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 355 · prototype

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size,const FSharedBuffer & OuterBuffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198102)

Комментарий исходника

```
Make a view of the input within its outer buffer. Ownership matches OuterBuffer.
```

<a id="sym-1223224"></a>

## FSharedBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 364 · prototype

```
FSharedBuffer FSharedBuffer::TakeOwnership(const void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1224.md#sym-1223275) · [вариант 2](symbols-1224.md#sym-1223277)

<a id="sym-1223225"></a>

## FSharedBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 373 · prototype

```
FSharedBuffer FSharedBuffer::TakeOwnership(const void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1224.md#sym-1223275) · [вариант 2](symbols-1224.md#sym-1223277)

<a id="sym-1223226"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 376 · prototype

```
FSharedBuffer::FSharedBuffer()
```

Явное объявление · строки 376–376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223227"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 379 · prototype

```
FSharedBuffer::FSharedBuffer(FBufferOwner * Owner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198103)

Комментарий исходника

```
Construct a shared buffer from a new unreferenced buffer owner.
```

<a id="sym-1223228"></a>

## FSharedBuffer::Reset

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 382 · prototype

```
void FSharedBuffer::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198106)

Комментарий исходника

```
Reset this to null.
```

<a id="sym-1223229"></a>

## FSharedBuffer::GetData

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 385 · function

```
const void * FSharedBuffer::GetData() const
```

AST · строки 385–385

```
385 Возвращает Owner ? Owner->GetData() : nullptr
```

<a id="sym-1223230"></a>

## FSharedBuffer::GetSize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 388 · function

```
uint64 FSharedBuffer::GetSize() const
```

AST · строки 388–388

```
388 Возвращает Owner ? Owner->GetSize() : 0
```

<a id="sym-1223231"></a>

## FSharedBuffer::GetView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 391 · function

```
FMemoryView FSharedBuffer::GetView() const
```

AST · строки 391–391

```
391 Возвращает FMemoryView(GetData(), GetSize())
```

<a id="sym-1223232"></a>

## FSharedBuffer::operator FMemoryView

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 392 · function

```
FSharedBuffer::operator FMemoryView() const
```

Возвращает результат GetView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 392–392

```
392 Возвращает GetView()
```

<a id="sym-1223233"></a>

## FSharedBuffer::operator bool

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 395 · function

```
FSharedBuffer::operator bool() const
```

Границы Ctags · строки 395–395

```
395 Возвращает !IsNull()
```

<a id="sym-1223234"></a>

## FSharedBuffer::IsNull

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 402 · function

```
bool FSharedBuffer::IsNull() const
```

Возвращает результат Owner.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает Owner.IsNull()
```

<a id="sym-1223235"></a>

## FSharedBuffer::IsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 405 · function

```
bool FSharedBuffer::IsOwned() const
```

AST · строки 405–405

```
405 Возвращает !Owner || Owner->IsOwned()
```

<a id="sym-1223236"></a>

## FSharedBuffer::MakeOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 408 · prototype

```
FSharedBuffer FSharedBuffer::MakeOwned() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198107)

Комментарий исходника

```
Returns a buffer that is owned, by cloning if not owned.
```

<a id="sym-1223237"></a>

## FSharedBuffer::MakeOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 409 · prototype

```
FSharedBuffer FSharedBuffer::MakeOwned()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198108)

Комментарий исходника

```
Returns a buffer that is owned, by cloning if not owned.
```

<a id="sym-1223238"></a>

## FSharedBuffer::IsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 412 · function

```
bool FSharedBuffer::IsMaterialized() const
```

AST · строки 412–412

```
412 Возвращает !Owner || Owner->IsMaterialized()
```

<a id="sym-1223239"></a>

## FSharedBuffer::Materialize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 419 · prototype

```
void FSharedBuffer::Materialize() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198109)

Комментарий исходника

```
Materialize the buffer by making its data and size available.

The buffer is automatically materialized by GetData, GetSize, GetView.
```

<a id="sym-1223240"></a>

## FSharedBuffer::MoveToUnique

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 427 · prototype

```
FUniqueBuffer FSharedBuffer::MoveToUnique()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198110)

Комментарий исходника

```
Convert this to a unique buffer, leaving this null.

Steals the buffer owner from the shared buffer if this is the last reference to it, otherwise
clones the shared buffer to guarantee unique ownership. A non-owned buffer is always cloned.
```

<a id="sym-1223241"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 436 · prototype

```
FSharedBuffer::FSharedBuffer(FOwnerPtrType && SharedOwner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198104)

<a id="sym-1223242"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 437 · prototype

```
FSharedBuffer::FSharedBuffer(const FWeakOwnerPtrType & WeakOwner)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198105)

<a id="sym-1223243"></a>

## ToPrivateOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 439 · function

```
const FOwnerPtrType & ToPrivateOwnerPtr(const FSharedBuffer & Buffer)
```

Границы Ctags · строки 439–439

```
439 Возвращает Buffer.Owner
```

<a id="sym-1223244"></a>

## ToPrivateOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 440 · function

```
FOwnerPtrType ToPrivateOwnerPtr(FSharedBuffer && Buffer)
```

Возвращает результат MoveTemp с аргументами Buffer.Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает MoveTemp(Buffer.Owner)
```

<a id="sym-1223245"></a>

## GetTypeHash

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 445 · function

```
uint32 GetTypeHash(const FSharedBuffer & Buffer)
```

AST · строки 445–445

```
445 Возвращает PointerHash(ToPrivateOwnerPtr(Buffer).Get())
```

<a id="sym-1223246"></a>

## FSharedBuffer::operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 446 · function

```
bool FSharedBuffer::operator ==(const FSharedBuffer & BufferB) const
```

AST · строки 446–446

```
446 Возвращает ToPrivateOwnerPtr(*this) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223247"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 447 · function

```
bool operator ==(const FSharedBuffer & BufferA,const FUniqueBuffer & BufferB)
```

AST · строки 447–447

```
447 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223248"></a>

## FSharedBuffer::operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 450 · function

```
bool FSharedBuffer::operator !=(const FSharedBuffer & BufferB) const
```

AST · строки 450–450

```
450 Возвращает ToPrivateOwnerPtr(*this) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223249"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 451 · function

```
bool operator !=(const FSharedBuffer & BufferA,const FUniqueBuffer & BufferB)
```

AST · строки 451–451

```
451 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223250"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 452 · function

```
bool operator ==(const FUniqueBuffer & BufferA,const FSharedBuffer & BufferB)
```

AST · строки 452–452

```
452 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223251"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 453 · function

```
bool operator !=(const FUniqueBuffer & BufferA,const FSharedBuffer & BufferB)
```

AST · строки 453–453

```
453 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223252"></a>

## FWeakSharedBuffer::FWeakSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 468 · prototype

```
FWeakSharedBuffer::FWeakSharedBuffer()
```

Явное объявление · строки 468–468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223253"></a>

## FWeakSharedBuffer::FWeakSharedBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 471 · prototype

```
FWeakSharedBuffer::FWeakSharedBuffer(const FSharedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198111)

Комментарий исходника

```
Construct a weak shared buffer from a shared buffer.
```

<a id="sym-1223254"></a>

## FWeakSharedBuffer::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 474 · prototype

```
FWeakSharedBuffer & FWeakSharedBuffer::operator =(const FSharedBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198112)

Комментарий исходника

```
Assign a weak shared buffer from a shared buffer.
```

<a id="sym-1223255"></a>

## FWeakSharedBuffer::Reset

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 477 · prototype

```
void FWeakSharedBuffer::Reset()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198113)

Комментарий исходника

```
Reset this to null.
```

<a id="sym-1223256"></a>

## FWeakSharedBuffer::Pin

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 480 · prototype

```
FSharedBuffer FWeakSharedBuffer::Pin() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198114)

Комментарий исходника

```
Convert this to a shared buffer if it has any remaining shared references.
```

<a id="sym-1223257"></a>

## ToPrivateOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 485 · function

```
const FWeakOwnerPtrType & ToPrivateOwnerPtr(const FWeakSharedBuffer & Buffer)
```

Границы Ctags · строки 485–485

```
485 Возвращает Buffer.Owner
```

<a id="sym-1223258"></a>

## GetTypeHash

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 490 · function

```
uint32 GetTypeHash(const FWeakSharedBuffer & Buffer)
```

AST · строки 490–490

```
490 Возвращает PointerHash(ToPrivateOwnerPtr(Buffer).Get())
```

<a id="sym-1223259"></a>

## FWeakSharedBuffer::operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 491 · function

```
bool FWeakSharedBuffer::operator ==(const FWeakSharedBuffer & BufferB) const
```

AST · строки 491–491

```
491 Возвращает ToPrivateOwnerPtr(*this) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223260"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 492 · function

```
bool operator ==(const FWeakSharedBuffer & BufferA,const FUniqueBuffer & BufferB)
```

AST · строки 492–492

```
492 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223261"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 493 · function

```
bool operator ==(const FWeakSharedBuffer & BufferA,const FSharedBuffer & BufferB)
```

AST · строки 493–493

```
493 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223262"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 496 · function

```
bool operator ==(const FUniqueBuffer & BufferA,const FWeakSharedBuffer & BufferB)
```

AST · строки 496–496

```
496 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223263"></a>

## operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 497 · function

```
bool operator ==(const FSharedBuffer & BufferA,const FWeakSharedBuffer & BufferB)
```

AST · строки 497–497

```
497 Возвращает ToPrivateOwnerPtr(BufferA) == ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223264"></a>

## FWeakSharedBuffer::operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 499 · function

```
bool FWeakSharedBuffer::operator !=(const FWeakSharedBuffer & BufferB) const
```

AST · строки 499–499

```
499 Возвращает ToPrivateOwnerPtr(*this) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223265"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 500 · function

```
bool operator !=(const FWeakSharedBuffer & BufferA,const FUniqueBuffer & BufferB)
```

AST · строки 500–500

```
500 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223266"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 501 · function

```
bool operator !=(const FUniqueBuffer & BufferA,const FWeakSharedBuffer & BufferB)
```

AST · строки 501–501

```
501 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223267"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 502 · function

```
bool operator !=(const FWeakSharedBuffer & BufferA,const FSharedBuffer & BufferB)
```

AST · строки 502–502

```
502 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223268"></a>

## operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 503 · function

```
bool operator !=(const FSharedBuffer & BufferA,const FWeakSharedBuffer & BufferB)
```

AST · строки 503–503

```
503 Возвращает ToPrivateOwnerPtr(BufferA) != ToPrivateOwnerPtr(BufferB)
```

<a id="sym-1223269"></a>

## UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::TBufferOwnerDeleteFunction

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 524 · function

```
UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::TBufferOwnerDeleteFunction(void * Data,uint64 Size,DeleteFunctionType && InDeleteFunction)
```

AST · строки 524–530

```
525 Инициализирует — : FBufferOwner(Data, Size) , DeleteFunction(Forward<DeleteFunctionType>(InDeleteFunction))
528 Вызывает SetIsMaterialized()
529 Вызывает SetIsOwned()
```

<a id="sym-1223270"></a>

## UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::TBufferOwnerDeleteFunction

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 532 · function

```
UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::TBufferOwnerDeleteFunction(const void * Data,uint64 Size,DeleteFunctionType && InDeleteFunction)
```

AST · строки 532–536

```
533 Инициализирует — : TBufferOwnerDeleteFunction(const_cast<void*>(Data), Size, Forward<DeleteFunctionType>(InDeleteFunction))
535 Вызывает SetIsImmutable()
```

<a id="sym-1223271"></a>

## UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::FreeBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 539 · function

```
void UE::SharedBuffer::Private::TBufferOwnerDeleteFunction::FreeBuffer()
```

AST · строки 539–542

```
541 Вызывает Invoke(DeleteFunction, GetData(), GetSize())
```

<a id="sym-1223272"></a>

## FUniqueBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 551 · function

```
FUniqueBuffer FUniqueBuffer::TakeOwnership(void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

AST · строки 551–557

```
553 Возвращает TakeOwnership(Data, Size, [Delete = Forward<DeleteFunctionType>(DeleteFunction)](void* InData, uint64 InSize) { Invoke(Delete, InData); })
```

<a id="sym-1223273"></a>

## FUniqueBuffer::TakeOwnership::__anonedd378ad0502

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 554 · function

```
FUniqueBuffer::TakeOwnership::__anonedd378ad0502(void* InData, uint64 InSize)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — [Delete = Forward<DeleteFunctionType>(DeleteFunction)]
555 Вызывает Invoke(Delete, InData)
```

<a id="sym-1223274"></a>

## FUniqueBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 561 · function

```
FUniqueBuffer FUniqueBuffer::TakeOwnership(void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

AST · строки 561–565

```
563 Операция — using OwnerType = UE::SharedBuffer::Private::TBufferOwnerDeleteFunction<DeleteFunctionType>;
564 Возвращает FUniqueBuffer(new OwnerType(Data, Size, Forward<DeleteFunctionType>(DeleteFunction)))
```

<a id="sym-1223275"></a>

## FSharedBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 569 · function

```
FSharedBuffer FSharedBuffer::TakeOwnership(const void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

AST · строки 569–575

```
571 Возвращает TakeOwnership(Data, Size, [Delete = Forward<DeleteFunctionType>(DeleteFunction)](void* InData, uint64 InSize) { Invoke(Delete, InData); })
```

<a id="sym-1223276"></a>

## FSharedBuffer::TakeOwnership::__anonedd378ad0602

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 572 · function

```
FSharedBuffer::TakeOwnership::__anonedd378ad0602(void* InData, uint64 InSize)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [Delete = Forward<DeleteFunctionType>(DeleteFunction)]
573 Вызывает Invoke(Delete, InData)
```

<a id="sym-1223277"></a>

## FSharedBuffer::TakeOwnership

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 579 · function

```
FSharedBuffer FSharedBuffer::TakeOwnership(const void * Data,uint64 Size,DeleteFunctionType && DeleteFunction)
```

AST · строки 579–583

```
581 Операция — using OwnerType = UE::SharedBuffer::Private::TBufferOwnerDeleteFunction<DeleteFunctionType>;
582 Возвращает FSharedBuffer(new OwnerType(Data, Size, Forward<DeleteFunctionType>(DeleteFunction)))
```

<a id="sym-1223278"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 595 · prototype

```
ENUM_CLASS_FLAGS(FBufferOwner::EBufferOwnerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1223279"></a>

## FBufferOwner::FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 597 · function

```
FBufferOwner::FBufferOwner(void * InData,uint64 InSize)
```

AST · строки 597–601

```
598 Инициализирует — : Data(InData) , Size(InSize)
600 Пустое тело функции.
```

<a id="sym-1223280"></a>

## FBufferOwner::~FBufferOwner

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 603 · function

```
FBufferOwner::~FBufferOwner()
```

AST · строки 603–606

```
605 Вызывает checkSlow(GetTotalRefCount() == 0)
```

<a id="sym-1223281"></a>

## FBufferOwner::MaterializeBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 608 · function

```
void FBufferOwner::MaterializeBuffer()
```

Передаёт управление SetIsMaterialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 608–611

```
610 Вызывает SetIsMaterialized()
```

<a id="sym-1223282"></a>

## FBufferOwner::GetData

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 613 · function

```
void * FBufferOwner::GetData()
```

AST · строки 613–617

```
615 Вызывает Materialize()
616 Возвращает Data
```

<a id="sym-1223283"></a>

## FBufferOwner::GetSize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 619 · function

```
uint64 FBufferOwner::GetSize()
```

AST · строки 619–623

```
621 Вызывает Materialize()
622 Возвращает Size
```

<a id="sym-1223284"></a>

## FBufferOwner::SetBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 625 · function

```
void FBufferOwner::SetBuffer(void * InData,uint64 InSize)
```

AST · строки 625–629

```
627 Записывает в Data значение InData
628 Записывает в Size значение InSize
```

<a id="sym-1223285"></a>

## FBufferOwner::IsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 631 · function

```
bool FBufferOwner::IsOwned() const
```

AST · строки 631–634

```
633 Возвращает EnumHasAnyFlags(GetFlags(ReferenceCountsAndFlags.load(std::memory_order_relaxed)), EBufferOwnerFlags::Owned)
```

<a id="sym-1223286"></a>

## FBufferOwner::SetIsOwned

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 636 · function

```
void FBufferOwner::SetIsOwned()
```

AST · строки 636–639

```
638 Вызывает ReferenceCountsAndFlags.fetch_or(SetFlags(EBufferOwnerFlags::Owned), std::memory_order_relaxed)
```

<a id="sym-1223287"></a>

## FBufferOwner::IsImmutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 641 · function

```
bool FBufferOwner::IsImmutable() const
```

AST · строки 641–644

```
643 Возвращает EnumHasAnyFlags(GetFlags(ReferenceCountsAndFlags.load(std::memory_order_relaxed)), EBufferOwnerFlags::Immutable)
```

<a id="sym-1223288"></a>

## FBufferOwner::SetIsImmutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 646 · function

```
void FBufferOwner::SetIsImmutable()
```

AST · строки 646–649

```
648 Вызывает ReferenceCountsAndFlags.fetch_or(SetFlags(EBufferOwnerFlags::Immutable), std::memory_order_relaxed)
```

<a id="sym-1223289"></a>

## FBufferOwner::Materialize

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 651 · function

```
void FBufferOwner::Materialize()
```

AST · строки 651–658

```
653 Если (!IsMaterialized())
655   Вызывает MaterializeBuffer()
656   Вызывает checkSlow(IsMaterialized())
```

<a id="sym-1223290"></a>

## FBufferOwner::IsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 660 · function

```
bool FBufferOwner::IsMaterialized() const
```

AST · строки 660–663

```
662 Возвращает EnumHasAnyFlags(GetFlags(ReferenceCountsAndFlags.load(std::memory_order_acquire)), EBufferOwnerFlags::Materialized)
```

<a id="sym-1223291"></a>

## FBufferOwner::SetIsMaterialized

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 665 · function

```
void FBufferOwner::SetIsMaterialized()
```

AST · строки 665–668

```
667 Вызывает ReferenceCountsAndFlags.fetch_or(SetFlags(EBufferOwnerFlags::Materialized), std::memory_order_release)
```

<a id="sym-1223292"></a>

## FBufferOwner::GetTotalRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 670 · function

```
uint32 FBufferOwner::GetTotalRefCount() const
```

AST · строки 670–673

```
672 Возвращает GetTotalRefCount(ReferenceCountsAndFlags.load(std::memory_order_relaxed))
```

<a id="sym-1223293"></a>

## FBufferOwner::GetTotalRefCount

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 675 · function

```
uint32 FBufferOwner::GetTotalRefCount(const uint64 RefCountsAndFlags)
```

AST · строки 675–681

```
677 Объявляет — const uint32 SharedRefCount = GetSharedRefCount(RefCountsAndFlags);
680 Возвращает GetWeakRefCount(RefCountsAndFlags) + SharedRefCount - !!SharedRefCount
```

<a id="sym-1223294"></a>

## FBufferOwner::IsUniqueOwnedMutable

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 683 · function

```
bool FBufferOwner::IsUniqueOwnedMutable() const
```

AST · строки 683–688

```
685 Объявляет — const uint64 RefCountsAndFlags = ReferenceCountsAndFlags.load(std::memory_order_relaxed);
686 Возвращает GetTotalRefCount(RefCountsAndFlags) == 1 && (GetFlags(RefCountsAndFlags) & (EBufferOwnerFlags::Owned | EBufferOwnerFlags::Immutable)) == EBufferOwnerFlags::Owned
```

<a id="sym-1223295"></a>

## FBufferOwner::AddSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 690 · function

```
void FBufferOwner::AddSharedReference()
```

AST · строки 690–698

```
692 Объявляет — const uint64 PreviousValue = ReferenceCountsAndFlags.fetch_add(SetSharedRefCount(1), std::memory_order_relaxed);
693 Вызывает checkSlow(GetSharedRefCount(PreviousValue) < RefCountMask)
694 Если (GetSharedRefCount(PreviousValue) == 0)
696   Вызывает AddWeakReference()
```

<a id="sym-1223296"></a>

## FBufferOwner::ReleaseSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 700 · function

```
void FBufferOwner::ReleaseSharedReference()
```

AST · строки 700–711

```
702 Объявляет — const uint64 PreviousValue = ReferenceCountsAndFlags.fetch_sub(SetSharedRefCount(1), std::memory_order_acq_rel);
703 Вызывает checkSlow(GetSharedRefCount(PreviousValue) > 0)
704 Если (GetSharedRefCount(PreviousValue) == 1)
706   Вызывает FreeBuffer()
707   Записывает в Data значение nullptr
708   Записывает в Size значение 0
709   Вызывает ReleaseWeakReference()
```

<a id="sym-1223297"></a>

## FBufferOwner::TryAddSharedReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 713 · function

```
bool FBufferOwner::TryAddSharedReference()
```

AST · строки 713–727

```
715 Цикл — for (uint64 Value = ReferenceCountsAndFlags.load(std::memory_order_relaxed);;)
717   Если (GetSharedRefCount(Value) == 0)
719     Возвращает false
721   Если (ReferenceCountsAndFlags.compare_exchange_weak(Value, Value + SetSharedRefCount(1), std::memory_order_relaxed, std::memory_order_relaxed))
724     Возвращает true
```

<a id="sym-1223298"></a>

## FBufferOwner::AddWeakReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 729 · function

```
void FBufferOwner::AddWeakReference()
```

AST · строки 729–733

```
731 Объявляет — const uint64 PreviousValue = ReferenceCountsAndFlags.fetch_add(SetWeakRefCount(1), std::memory_order_relaxed);
732 Вызывает checkSlow(GetWeakRefCount(PreviousValue) < RefCountMask)
```

<a id="sym-1223299"></a>

## FBufferOwner::ReleaseWeakReference

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 735 · function

```
void FBufferOwner::ReleaseWeakReference()
```

AST · строки 735–743

```
737 Объявляет — const uint64 PreviousValue = ReferenceCountsAndFlags.fetch_sub(SetWeakRefCount(1), std::memory_order_acq_rel);
738 Вызывает checkSlow(GetWeakRefCount(PreviousValue) > 0)
739 Если (GetWeakRefCount(PreviousValue) == 1)
741   Операция — delete this
```

<a id="sym-1223300"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::CopyFrom

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 752 · function

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::CopyFrom(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

AST · строки 752–767

```
754 Объявляет — FBufferOwner* NewOwner = Ptr.Owner;
755 Если (NewOwner)
757   Если (bIsWeak || !TBufferOwnerPtr<FOtherOps>::bIsWeak)
759     Вызывает FOps::AddRef(*NewOwner)
761   Иначе
761     Если (!FOps::TryAddRef(*NewOwner))
763       Записывает в NewOwner значение nullptr
766 Возвращает NewOwner
```

<a id="sym-1223301"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::MoveFrom

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 771 · function

```
FBufferOwner * UE::SharedBuffer::Private::TBufferOwnerPtr::MoveFrom(TBufferOwnerPtr<FOtherOps> && Ptr)
```

AST · строки 771–790

```
773 Объявляет — FBufferOwner* NewOwner = Ptr.Owner;
774 Если (bIsWeak == TBufferOwnerPtr<FOtherOps>::bIsWeak)
776   Записывает в Ptr.Owner значение nullptr
778 Иначе
778   Если (NewOwner)
780     Если (bIsWeak)
782       Вызывает FOps::AddRef(*NewOwner)
784     Иначе
784       Если (!FOps::TryAddRef(*NewOwner))
786         Записывает в NewOwner значение nullptr
789 Возвращает NewOwner
```

<a id="sym-1223302"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 793 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(const TBufferOwnerPtr & Ptr)
```

AST · строки 793–796

```
794 Инициализирует — : Owner(CopyFrom(Ptr))
795 Пустое тело функции.
```

<a id="sym-1223303"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 799 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(TBufferOwnerPtr && Ptr)
```

AST · строки 799–802

```
800 Инициализирует — : Owner(MoveFrom(MoveTemp(Ptr)))
801 Пустое тело функции.
```

<a id="sym-1223304"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 806 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

AST · строки 806–809

```
807 Инициализирует — : Owner(CopyFrom(Ptr))
808 Пустое тело функции.
```

<a id="sym-1223305"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 813 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(TBufferOwnerPtr<FOtherOps> && Ptr)
```

AST · строки 813–816

```
814 Инициализирует — : Owner(MoveFrom(MoveTemp(Ptr)))
815 Пустое тело функции.
```

<a id="sym-1223306"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::~TBufferOwnerPtr

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 819 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::~TBufferOwnerPtr()
```

Передаёт управление FOps::Release с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 819–822

```
821 Вызывает FOps::Release(Owner)
```

<a id="sym-1223307"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 825 · function

```
TBufferOwnerPtr<FOps> & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(const TBufferOwnerPtr & Ptr)
```

Границы Ctags · строки 825–831

```
827 Объявляет — FBufferOwner* const OldOwner = Owner;
828 Записывает в Owner значение CopyFrom(Ptr)
829 Вызывает FOps::Release(OldOwner)
830 Возвращает *this
```

<a id="sym-1223308"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 834 · function

```
TBufferOwnerPtr<FOps> & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(TBufferOwnerPtr && Ptr)
```

Границы Ctags · строки 834–840

```
836 Объявляет — FBufferOwner* const OldOwner = Owner;
837 Записывает в Owner значение MoveFrom(MoveTemp(Ptr))
838 Вызывает FOps::Release(OldOwner)
839 Возвращает *this
```

<a id="sym-1223309"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 844 · function

```
TBufferOwnerPtr<FOps> & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(const TBufferOwnerPtr<FOtherOps> & Ptr)
```

Границы Ctags · строки 844–850

```
846 Объявляет — FBufferOwner* const OldOwner = Owner;
847 Записывает в Owner значение CopyFrom(Ptr)
848 Вызывает FOps::Release(OldOwner)
849 Возвращает *this
```

<a id="sym-1223310"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator =

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 854 · function

```
TBufferOwnerPtr<FOps> & UE::SharedBuffer::Private::TBufferOwnerPtr::operator =(TBufferOwnerPtr<FOtherOps> && Ptr)
```

Границы Ctags · строки 854–860

```
856 Объявляет — FBufferOwner* const OldOwner = Owner;
857 Записывает в Owner значение MoveFrom(MoveTemp(Ptr))
858 Вызывает FOps::Release(OldOwner)
859 Возвращает *this
```

<a id="sym-1223311"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator ==

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 864 · function

```
bool UE::SharedBuffer::Private::TBufferOwnerPtr::operator ==(const TBufferOwnerPtr<FOtherOps> & Ptr) const
```

Результат определяет оператор == для левого операнда Owner и правого операнда Ptr.Owner.

AST · строки 864–867

```
866 Возвращает Owner == Ptr.Owner
```

<a id="sym-1223312"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::operator !=

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 871 · function

```
bool UE::SharedBuffer::Private::TBufferOwnerPtr::operator !=(const TBufferOwnerPtr<FOtherOps> & Ptr) const
```

Результат определяет оператор != для левого операнда Owner и правого операнда Ptr.Owner.

AST · строки 871–874

```
873 Возвращает Owner != Ptr.Owner
```

<a id="sym-1223313"></a>

## UE::SharedBuffer::Private::TBufferOwnerTArray::TBufferOwnerTArray

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 887 · function

```
UE::SharedBuffer::Private::TBufferOwnerTArray::TBufferOwnerTArray(TArray<T,Allocator> && InArray)
```

AST · строки 887–893

```
888 Инициализирует — : Array(MoveTemp(InArray))
890 Вызывает SetBuffer(Array.GetData(), uint64(Array.Num()) * sizeof(T))
891 Вызывает SetIsMaterialized()
892 Вызывает SetIsOwned()
```

<a id="sym-1223314"></a>

## UE::SharedBuffer::Private::TBufferOwnerTArray::FreeBuffer

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 896 · function

```
void UE::SharedBuffer::Private::TBufferOwnerTArray::FreeBuffer()
```

Передаёт управление Array.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 896–899

```
898 Вызывает Array.Empty()
```

<a id="sym-1223315"></a>

## MakeUniqueBufferFromArray

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 908 · function

```
FUniqueBuffer MakeUniqueBufferFromArray(TArray<T,Allocator> && Array)
```

AST · строки 908–911

```
910 Возвращает FUniqueBuffer(new UE::SharedBuffer::Private::TBufferOwnerTArray<T, Allocator>(MoveTemp(Array)))
```

<a id="sym-1223316"></a>

## MakeSharedBufferFromArray

Source/Runtime/Core/Public/Memory/SharedBuffer.h, строка 915 · function

```
FSharedBuffer MakeSharedBufferFromArray(TArray<T,Allocator> && Array)
```

AST · строки 915–918

```
917 Возвращает FSharedBuffer(new UE::SharedBuffer::Private::TBufferOwnerTArray<T, Allocator>(MoveTemp(Array)))
```

<a id="sym-1223317"></a>

## UE::TVirtualLinearAllocator::TVirtualLinearAllocator

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 37 · function

```
UE::TVirtualLinearAllocator::TVirtualLinearAllocator(SIZE_T InReserveSize)
```

AST с фрагментами · строки 37–43

```
38 Инициализирует — : ReserveSize(InReserveSize)
40 Вызывает checkf(IsAligned(ReserveSize, FVirtualMemoryBlock::GetCommitAlignment()), TEXT("ReserveSize %" SIZE_T_FMT " must be a multiple of commit alignment %" SIZE_T_FMT "."), ReserveSize, FVirtualMemoryBlock::GetCommitAlignment())
```

<a id="sym-1223318"></a>

## UE::TVirtualLinearAllocator::~TVirtualLinearAllocator

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 45 · function

```
UE::TVirtualLinearAllocator::~TVirtualLinearAllocator()
```

Передаёт управление Block.FreeVirtual без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Block.FreeVirtual()
```

<a id="sym-1223319"></a>

## UE::TVirtualLinearAllocator::Allocate

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 50 · function

```
void * UE::TVirtualLinearAllocator::Allocate(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 50–77

```
52 Объявляет — TUniqueLock<MutexType> Lock(Mutex);
54 Объявляет — uint8* Base = (uint8*)Block.GetVirtualPointer();
55 Если (UNLIKELY(!Base))
57   Записывает в Block значение FVirtualMemoryBlock::AllocateVirtual(ReserveSize)
58   Записывает в Base значение (uint8*)Block.GetVirtualPointer()
59   Вызывает checkf(Base, TEXT("Failed to reserve %" SIZE_T_FMT " bytes of virtual memory in FVirtualLinearAllocator."), ReserveSize)
62 Объявляет — const SIZE_T AlignedOffset = Align(Offset, Alignment);
63 Объявляет — const SIZE_T NewOffset = AlignedOffset + Size;
64 Вызывает checkf(NewOffset <= ReserveSize, TEXT("Overflowed FVirtualLinearAllocator by %" SIZE_T_FMT " bytes, with reserved size of %" SIZE_T_FMT " bytes."), NewOffset - ReserveSize, ReserveSize)
68 Если (UNLIKELY(CommitSize < NewOffset))
70   Объявляет — const SIZE_T NewCommit = Align(NewOffset, FVirtualMemoryBlock::GetCommitAlignment());
71   Вызывает Block.Commit(CommitSize, NewCommit - CommitSize)
72   Записывает в CommitSize значение NewCommit
75 Записывает в Offset значение NewOffset
76 Возвращает Base + AlignedOffset
```

<a id="sym-1223320"></a>

## UE::TVirtualLinearAllocator::Reset

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 79 · function

```
void UE::TVirtualLinearAllocator::Reset()
```

AST · строки 79–91

```
81 Объявляет — TUniqueLock<MutexType> Lock(Mutex);
85 Если (ActiveCount.load(std::memory_order_relaxed) == 0 && CommitSize > 0)
87   Вызывает Block.Decommit(0, CommitSize)
88   Записывает в CommitSize значение 0
89   Записывает в Offset значение 0
```

<a id="sym-1223321"></a>

## UE::TVirtualLinearAllocator::AddRef

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 93 · function

```
void UE::TVirtualLinearAllocator::AddRef()
```

Передаёт управление ActiveCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает ActiveCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1223322"></a>

## UE::TVirtualLinearAllocator::Release

Source/Runtime/Core/Public/Memory/VirtualLinearAllocator.h, строка 98 · function

```
void UE::TVirtualLinearAllocator::Release()
```

AST · строки 98–104

```
100 Если (ActiveCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
102   Вызывает Reset()
```

<a id="sym-1223323"></a>

## FScopedStackAllocatorBookmark::~FScopedStackAllocatorBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 50 · prototype

```
FScopedStackAllocatorBookmark::~FScopedStackAllocatorBookmark()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198118)

<a id="sym-1223324"></a>

## FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 55 · function

```
FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark(void * InRestorePointer,FVirtualStackAllocator * Owner)
```

AST · строки 55–59

```
56 Инициализирует — : RestorePointer(InRestorePointer) , Owner(Owner)
58 Пустое тело функции.
```

<a id="sym-1223325"></a>

## FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 61 · prototype

```
FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223326"></a>

## FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 62 · prototype

```
FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark(const FScopedStackAllocatorBookmark & Other)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223327"></a>

## FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 63 · prototype

```
FScopedStackAllocatorBookmark::FScopedStackAllocatorBookmark(FScopedStackAllocatorBookmark && Other)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223328"></a>

## FScopedStackAllocatorBookmark::operator =

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 64 · prototype

```
void FScopedStackAllocatorBookmark::operator =(const FScopedStackAllocatorBookmark & Other)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223329"></a>

## FScopedStackAllocatorBookmark::operator =

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 65 · prototype

```
void FScopedStackAllocatorBookmark::operator =(FScopedStackAllocatorBookmark && Other)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223330"></a>

## FVirtualStackAllocator::FVirtualStackAllocator

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 78 · prototype

```
FVirtualStackAllocator::FVirtualStackAllocator(size_t RequestedStackSize,EVirtualStackAllocatorDecommitMode Mode)
```

Комментарий исходника

```
RequestedStackSize will be rounded up to a whole number of pages and reserved
One page will be earmarked as a guard, so the available memory will be
NextMultipleOf(ReqestedStackSize, SystemPageSize) - SystemPageSize
```

<a id="sym-1223331"></a>

## FVirtualStackAllocator::~FVirtualStackAllocator

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 79 · prototype

```
FVirtualStackAllocator::~FVirtualStackAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1223332"></a>

## FVirtualStackAllocator::CreateScopedBookmark

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 81 · function

```
UE_FORCEINLINE_HINT FScopedStackAllocatorBookmark FVirtualStackAllocator::CreateScopedBookmark()
```

Возвращает результат FScopedStackAllocatorBookmark с аргументами NextAllocationStart, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает FScopedStackAllocatorBookmark(NextAllocationStart, this)
```

<a id="sym-1223333"></a>

## FVirtualStackAllocator::Allocate

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 87 · prototype

```
void * FVirtualStackAllocator::Allocate(size_t Size,size_t Alignment)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198121)

<a id="sym-1223334"></a>

## FVirtualStackAllocator::GetAllocatedBytes

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 89 · function

```
size_t FVirtualStackAllocator::GetAllocatedBytes() const
```

AST · строки 89–92

```
91 Возвращает (char*)NextAllocationStart - (char*)VirtualMemory.GetVirtualPointer()
```

<a id="sym-1223335"></a>

## FVirtualStackAllocator::GetCommittedBytes

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 94 · function

```
size_t FVirtualStackAllocator::GetCommittedBytes() const
```

AST · строки 94–97

```
96 Возвращает (char*)NextUncommittedPage - (char*)VirtualMemory.GetVirtualPointer()
```

<a id="sym-1223336"></a>

## FVirtualStackAllocator::FVirtualStackAllocator

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 100 · prototype

```
FVirtualStackAllocator::FVirtualStackAllocator(const FVirtualStackAllocator & Other)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223337"></a>

## FVirtualStackAllocator::FVirtualStackAllocator

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 101 · prototype

```
FVirtualStackAllocator::FVirtualStackAllocator(FVirtualStackAllocator && Other)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223338"></a>

## FVirtualStackAllocator::operator =

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 102 · prototype

```
void FVirtualStackAllocator::operator =(const FVirtualStackAllocator & Other)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223339"></a>

## FVirtualStackAllocator::operator =

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 103 · prototype

```
void FVirtualStackAllocator::operator =(FVirtualStackAllocator && Other)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223340"></a>

## FVirtualStackAllocator::FVirtualStackAllocator

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 107 · prototype

```
FVirtualStackAllocator::FVirtualStackAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1223341"></a>

## FVirtualStackAllocator::Free

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 109 · function

```
void FVirtualStackAllocator::Free(void * RestorePointer)
```

AST · строки 109–122

```
111 Вызывает check(RestorePointer <= NextAllocationStart)
113 Ветка препроцессора — #if PLATFORM_HAS_ASAN_INCLUDE && !UE_AUTORTFM // Disable poisoning when running with AutoRTFM, as poisoning cannot be safely rolled back.
114   Вызывает ASAN_POISON_MEMORY_REGION(RestorePointer, static_cast<uint8*>(NextAllocationStart) - static_cast<uint8*>(RestorePointer))
117 Записывает в NextAllocationStart значение RestorePointer
118 Если (UNLIKELY(NextAllocationStart == VirtualMemory.GetVirtualPointer() && DecommitMode != EVirtualStackAllocatorDecommitMode::AllOnDestruction))
120   Вызывает DecommitUnusedPages()
```

<a id="sym-1223342"></a>

## FVirtualStackAllocator::DecommitUnusedPages

Source/Runtime/Core/Public/Memory/VirtualStackAllocator.h, строка 125 · prototype

```
void FVirtualStackAllocator::DecommitUnusedPages()
```

Комментарий исходника

```
Frees unused pages according to the current decommit mode
```

<a id="sym-1223343"></a>

## TComPtr::TComPtr

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 27 · function

```
TComPtr::TComPtr()
```

AST · строки 27–29

```
28 Инициализирует — : RawPointer(NULL)
29 Пустое тело функции.
```

<a id="sym-1223344"></a>

## TComPtr::TComPtr

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 36 · function

```
TComPtr::TComPtr(PointerType * const Object)
```

AST · строки 36–43

```
37 Инициализирует — : RawPointer(Object)
39 Если (RawPointer)
41   Вызывает RawPointer->AddRef()
```

<a id="sym-1223345"></a>

## TComPtr::TComPtr

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 50 · function

```
TComPtr::TComPtr(const TComPtr<PointerType> & Other)
```

AST · строки 50–57

```
51 Инициализирует — : RawPointer(Other.RawPointer)
53 Если (RawPointer)
55   Вызывает RawPointer->AddRef()
```

<a id="sym-1223346"></a>

## TComPtr::TComPtr

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 64 · function

```
TComPtr::TComPtr(TComPtr<PointerType> && Other)
```

AST · строки 64–68

```
65 Инициализирует — : RawPointer(Other.RawPointer)
67 Записывает в Other.RawPointer значение NULL
```

<a id="sym-1223347"></a>

## TComPtr::operator =

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 75 · function

```
TComPtr<PointerType> & TComPtr::operator =(PointerType * const Object)
```

Границы Ctags · строки 75–93

```
77 Если (RawPointer != Object)
79   Если (Object)
81     Вызывает Object->AddRef()
84   Если (RawPointer)
86     Вызывает RawPointer->Release()
89   Записывает в RawPointer значение Object
92 Возвращает *this
```

<a id="sym-1223348"></a>

## TComPtr::operator =

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 100 · function

```
TComPtr<PointerType> & TComPtr::operator =(const TComPtr<PointerType> & Other)
```

Границы Ctags · строки 100–118

```
102 Если (RawPointer != Other.RawPointer)
104   Если (Other.RawPointer)
106     Вызывает Other->AddRef()
109   Если (RawPointer)
111     Вызывает RawPointer->Release()
114   Записывает в RawPointer значение Other.RawPointer
117 Возвращает *this
```

<a id="sym-1223349"></a>

## TComPtr::operator =

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 125 · function

```
TComPtr<PointerType> & TComPtr::operator =(TComPtr<PointerType> && Other)
```

Границы Ctags · строки 125–139

```
127 Если (RawPointer != Other.RawPointer)
129   Если (RawPointer)
131     Вызывает RawPointer->Release()
134   Записывает в RawPointer значение Other.RawPointer
135   Записывает в Other.RawPointer значение NULL
138 Возвращает *this
```

<a id="sym-1223350"></a>

## TComPtr::~TComPtr

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 142 · function

```
TComPtr::~TComPtr()
```

AST · строки 142–148

```
144 Если (RawPointer)
146   Вызывает RawPointer->Release()
```

<a id="sym-1223351"></a>

## TComPtr::operator &

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 152 · function

```
UE_FORCEINLINE_HINT PointerType ** TComPtr::operator &()
```

AST · строки 152–155

```
154 Возвращает &(RawPointer)
```

<a id="sym-1223352"></a>

## TComPtr::operator ->

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 157 · function

```
PointerType * TComPtr::operator ->() const
```

AST · строки 157–161

```
159 Вызывает check(RawPointer != NULL)
160 Возвращает RawPointer
```

<a id="sym-1223353"></a>

## TComPtr::operator ==

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 163 · function

```
UE_FORCEINLINE_HINT bool TComPtr::operator ==(PointerType * const Object) const
```

Результат определяет оператор == для левого операнда RawPointer и правого операнда Object.

AST · строки 163–166

```
165 Возвращает RawPointer == Object
```

<a id="sym-1223354"></a>

## TComPtr::operator !=

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 168 · function

```
UE_FORCEINLINE_HINT bool TComPtr::operator !=(PointerType * const Object) const
```

Результат определяет оператор != для левого операнда RawPointer и правого операнда Object.

AST · строки 168–171

```
170 Возвращает RawPointer != Object
```

<a id="sym-1223355"></a>

## TComPtr::operator PointerType*

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 173 · function

```
UE_FORCEINLINE_HINT TComPtr::operator PointerType*() const
```

AST · строки 173–176

```
175 Возвращает RawPointer
```

<a id="sym-1223356"></a>

## TComPtr::Attach

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 186 · function

```
void TComPtr::Attach(PointerType * Object)
```

AST · строки 186–194

```
188 Если (RawPointer)
190   Вызывает RawPointer->Release()
193 Записывает в RawPointer значение Object
```

<a id="sym-1223357"></a>

## TComPtr::Detach

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 201 · function

```
void TComPtr::Detach()
```

Выполняет присваивание RawPointer из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в RawPointer значение NULL
```

<a id="sym-1223358"></a>

## TComPtr::FromQueryInterface

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 213 · function

```
HRESULT TComPtr::FromQueryInterface(REFIID Riid,IUnknown * Unknown)
```

AST · строки 213–222

```
215 Если (RawPointer)
217   Вызывает RawPointer->Release()
218   Записывает в RawPointer значение NULL
221 Возвращает Unknown->QueryInterface(Riid, reinterpret_cast<void**>(&(RawPointer)))
```

<a id="sym-1223359"></a>

## TComPtr::Get

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 230 · function

```
UE_FORCEINLINE_HINT PointerType * TComPtr::Get() const
```

AST · строки 230–233

```
232 Возвращает RawPointer
```

<a id="sym-1223360"></a>

## TComPtr::IsValid

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 241 · function

```
UE_FORCEINLINE_HINT const bool TComPtr::IsValid() const
```

AST · строки 241–244

```
243 Возвращает (RawPointer != NULL)
```

<a id="sym-1223361"></a>

## TComPtr::Reset

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 247 · function

```
void TComPtr::Reset()
```

AST · строки 247–254

```
249 Если (RawPointer)
251   Вызывает RawPointer->Release()
252   Записывает в RawPointer значение NULL
```

<a id="sym-1223362"></a>

## GetTypeHash

Source/Runtime/Core/Public/Microsoft/COMPointer.h, строка 261 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TComPtr<T> & InObjectPtr)
```

Возвращает результат GetTypeHash с аргументами InObjectPtr.RawPointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает GetTypeHash(InObjectPtr.RawPointer)
```

<a id="sym-1223363"></a>

## CA_AssumeNoReturn

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCodeAnalysis.h, строка 77 · prototype

```
void CA_AssumeNoReturn()
```

Реализация для этой записи пока не установлена.

<a id="sym-1223364"></a>

## CA_AssumeNoReturn

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCodeAnalysis.h, строка 121 · prototype

```
void CA_AssumeNoReturn()
```

Комментарий исходника

```
A fake function marked with noreturn that acts as a marker for CA_ASSUME to ensure the
static analyzer doesn't take an analysis path that is assumed not to be navigable.
```

<a id="sym-1223365"></a>

## FMicrosoftPlatformCrashContext::FMicrosoftPlatformCrashContext

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 10 · function

```
FMicrosoftPlatformCrashContext::FMicrosoftPlatformCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 10–13

```
11 Инициализирует — : FGenericCrashContext(InType, InErrorMessage)
12 Пустое тело функции.
```

<a id="sym-1223366"></a>

## FMicrosoftPlatformCrashContext::CaptureAllThreadContexts

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 15 · prototype

```
void FMicrosoftPlatformCrashContext::CaptureAllThreadContexts()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198157)

<a id="sym-1223367"></a>

## FMicrosoftPlatformCrashContext::SetPortableCallStack

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 17 · prototype

```
void FMicrosoftPlatformCrashContext::SetPortableCallStack(const uint64 * StackTrace,int32 StackTraceDepth)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198161)

<a id="sym-1223368"></a>

## FMicrosoftPlatformCrashContext::AddPortableThreadCallStacks

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 18 · prototype

```
void FMicrosoftPlatformCrashContext::AddPortableThreadCallStacks(TConstArrayView<FThreadCallStack> Threads)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198159)

<a id="sym-1223369"></a>

## FMicrosoftPlatformCrashContext::AddPortableThreadCallStack

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 19 · prototype

```
void FMicrosoftPlatformCrashContext::AddPortableThreadCallStack(uint32 ThreadId,const TCHAR * ThreadName,const uint64 * StackFrames,int32 NumStackFrames)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198160)

<a id="sym-1223370"></a>

## FMicrosoftPlatformCrashContext::GetProcModuleHandles

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 25 · prototype

```
void FMicrosoftPlatformCrashContext::GetProcModuleHandles(const FProcHandle & Process,FModuleHandleArray & OutHandles)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198162)

<a id="sym-1223371"></a>

## FMicrosoftPlatformCrashContext::ConvertProgramCountersToStackFrames

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 27 · prototype

```
void FMicrosoftPlatformCrashContext::ConvertProgramCountersToStackFrames(const FProcHandle & Process,const FModuleHandleArray & SortedModuleHandles,const uint64 * ProgramCounters,int32 NumPCs,TArray<FCrashStackFrame> & OutStackFrames)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198163)

<a id="sym-1223372"></a>

## FMicrosoftPlatformCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 34 · prototype

```
bool FMicrosoftPlatformCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198164)

<a id="sym-1223373"></a>

## FMicrosoftPlatformCrashContext::AddThreadContextString

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformCrashContext.h, строка 36 · prototype

```
void FMicrosoftPlatformCrashContext::AddThreadContextString(uint32 CrashedThreadId,uint32 ThreadId,const FString & ThreadName,const TArray<FCrashStackFrame> & StackFrames,FString & OutStr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198165)

<a id="sym-1223374"></a>

## FMicrosoftPlatformMathBase::IsNaN

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 15 · function

```
UE_FORCEINLINE_HINT bool FMicrosoftPlatformMathBase::IsNaN(float A)
```

AST · строки 15–15

```
15 Возвращает _isnan(A) != 0
```

<a id="sym-1223375"></a>

## FMicrosoftPlatformMathBase::IsNaN

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 16 · function

```
UE_FORCEINLINE_HINT bool FMicrosoftPlatformMathBase::IsNaN(double A)
```

AST · строки 16–16

```
16 Возвращает _isnan(A) != 0
```

<a id="sym-1223376"></a>

## FMicrosoftPlatformMathBase::IsFinite

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 17 · function

```
UE_FORCEINLINE_HINT bool FMicrosoftPlatformMathBase::IsFinite(float A)
```

AST · строки 17–17

```
17 Возвращает _finite(A) != 0
```

<a id="sym-1223377"></a>

## FMicrosoftPlatformMathBase::IsFinite

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 18 · function

```
UE_FORCEINLINE_HINT bool FMicrosoftPlatformMathBase::IsFinite(double A)
```

AST · строки 18–18

```
18 Возвращает _finite(A) != 0
```

<a id="sym-1223378"></a>

## FMicrosoftPlatformMathBase::FloorLog2

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 22 · function

```
uint32 FMicrosoftPlatformMathBase::FloorLog2(uint32 Value)
```

AST · строки 22–28

```
26 Объявляет — unsigned long BitIndex;
27 Возвращает _BitScanReverse(&BitIndex, Value) ? BitIndex : 0
```

<a id="sym-1223379"></a>

## FMicrosoftPlatformMathBase::FloorLog2NonZero

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 30 · function

```
uint32 FMicrosoftPlatformMathBase::FloorLog2NonZero(uint32 Value)
```

AST · строки 30–35

```
32 Объявляет — unsigned long BitIndex = 0;
33 Вызывает _BitScanReverse(&BitIndex, Value)
34 Возвращает BitIndex
```

<a id="sym-1223380"></a>

## FMicrosoftPlatformMathBase::CountLeadingZeros8

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 37 · function

```
uint8 FMicrosoftPlatformMathBase::CountLeadingZeros8(uint8 Value)
```

AST с фрагментами · строки 37–51

```
41 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountLeadingZeros8(Value)
```

<a id="sym-1223381"></a>

## FMicrosoftPlatformMathBase::CountTrailingZeros

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 53 · function

```
uint32 FMicrosoftPlatformMathBase::CountTrailingZeros(uint32 Value)
```

AST с фрагментами · строки 53–66

```
56 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountTrailingZeros(Value)
```

<a id="sym-1223382"></a>

## FMicrosoftPlatformMathBase::CeilLogTwo

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 68 · function

```
uint32 FMicrosoftPlatformMathBase::CeilLogTwo(uint32 Arg)
```

AST · строки 68–73

```
71 Записывает в Arg значение Arg ? Arg : 1
72 Возвращает 32 - CountLeadingZeros(Arg - 1)
```

<a id="sym-1223383"></a>

## FMicrosoftPlatformMathBase::RoundUpToPowerOfTwo

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 75 · function

```
UE_FORCEINLINE_HINT uint32 FMicrosoftPlatformMathBase::RoundUpToPowerOfTwo(uint32 Arg)
```

AST · строки 75–78

```
77 Возвращает 1u << CeilLogTwo(Arg)
```

<a id="sym-1223384"></a>

## FMicrosoftPlatformMathBase::RoundUpToPowerOfTwo64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 80 · function

```
UE_FORCEINLINE_HINT uint64 FMicrosoftPlatformMathBase::RoundUpToPowerOfTwo64(uint64 Arg)
```

AST · строки 80–83

```
82 Возвращает uint64(1) << CeilLogTwo64(Arg)
```

<a id="sym-1223385"></a>

## FMicrosoftPlatformMathBase::FloorLog2_64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 87 · function

```
uint64 FMicrosoftPlatformMathBase::FloorLog2_64(uint64 Value)
```

AST · строки 87–91

```
89 Объявляет — unsigned long BitIndex;
90 Возвращает _BitScanReverse64(&BitIndex, Value) ? BitIndex : 0
```

<a id="sym-1223386"></a>

## FMicrosoftPlatformMathBase::FloorLog2NonZero_64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 93 · function

```
uint64 FMicrosoftPlatformMathBase::FloorLog2NonZero_64(uint64 Value)
```

AST · строки 93–98

```
95 Объявляет — unsigned long BitIndex = 0;
96 Вызывает _BitScanReverse64(&BitIndex, Value)
97 Возвращает BitIndex
```

<a id="sym-1223387"></a>

## FMicrosoftPlatformMathBase::CeilLogTwo64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 100 · function

```
uint64 FMicrosoftPlatformMathBase::CeilLogTwo64(uint64 Arg)
```

AST · строки 100–105

```
103 Записывает в Arg значение Arg ? Arg : 1
104 Возвращает 64 - CountLeadingZeros64(Arg - 1)
```

<a id="sym-1223388"></a>

## FMicrosoftPlatformMathBase::CountLeadingZeros64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 107 · function

```
uint64 FMicrosoftPlatformMathBase::CountLeadingZeros64(uint64 Value)
```

AST с фрагментами · строки 107–122

```
110 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountLeadingZeros64(Value)
```

<a id="sym-1223389"></a>

## FMicrosoftPlatformMathBase::CountTrailingZeros64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 124 · function

```
uint64 FMicrosoftPlatformMathBase::CountTrailingZeros64(uint64 Value)
```

AST с фрагментами · строки 124–137

```
127 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountTrailingZeros64(Value)
```

<a id="sym-1223390"></a>

## FMicrosoftPlatformMathBase::CountLeadingZeros

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 139 · function

```
uint32 FMicrosoftPlatformMathBase::CountLeadingZeros(uint32 Value)
```

AST с фрагментами · строки 139–153

```
142 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountLeadingZeros(Value)
```

<a id="sym-1223391"></a>

## FMicrosoftPlatformMathBase::CountBits

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 155 · function

```
int32 FMicrosoftPlatformMathBase::CountBits(uint32 Bits)
```

AST с фрагментами · строки 155–165

```
157 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountBits(Bits)
```

<a id="sym-1223392"></a>

## FMicrosoftPlatformMathBase::CountBits64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 167 · function

```
int32 FMicrosoftPlatformMathBase::CountBits64(uint64 Bits)
```

AST с фрагментами · строки 167–177

```
169 Операция — UE_IF_CONSTEVAL { return FGenericPlatformMath::CountBits64(Bits)
```

<a id="sym-1223393"></a>

## FMicrosoftPlatformMathBase::CountBits

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformMath.h, строка 181 · function

```
requires (sizeof (T)>4)UE_REWRITE int32 FMicrosoftPlatformMathBase::CountBits(T Bits)
```

AST · строки 181–185

```
183 Вызывает UE_STATIC_DEPRECATE(5.8, sizeof(T) > 4, "CountBits for 64-bit values has been deprecated, please use CountBits64 instead.")
184 Возвращает CountBits64(Bits)
```

<a id="sym-1223394"></a>

## FMicrosoftPlatformStackWalk::ExtractInfoFromModule

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformStackWalk.h, строка 18 · prototype

```
bool FMicrosoftPlatformStackWalk::ExtractInfoFromModule(void * ProcessHandle,void * ModuleHandle,FStackWalkModuleInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198182)

Комментарий исходника

```
Extract debug info for a module from the module header in memory.
Can directly read the information even when the current target can't load the symbols itself or use certain DbgHelp APIs.
```

<a id="sym-1223395"></a>

## FMicrosoftPlatformStackWalk::CaptureStackTraceInternal

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformStackWalk.h, строка 34 · prototype

```
int32 FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(uint64 * OutBacktrace,uint32 MaxDepth,void * Context,void * ThreadHandle,uint32 * OutDepth)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198183)

Комментарий исходника

```
Helper for Microsoft platforms to capture a stacktrace for a specific thread.
If the thread is not the calling thread, it should already have been suspended by the calling code.

@param	OutBackTrace		Array to write backtrace to
@param	MaxDepth			Maximum depth to walk - needs to be less than or equal to array size
@param	Context				Pointer to a CONTEXT structure containing thread context info (registers, instruction ptr, etc)
@param	ThreadHandle		HANDLE for the thread whose stack should be walked.
@param	OutDepth			Number of stack frames returned.
@return	EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1223396"></a>

## FMicrosoftPlatformString::Strupr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 47 · function

```
CharType * FMicrosoftPlatformString::Strupr(CharType * Dest,SIZE_T DestCount)
```

AST · строки 47–54

```
49 Цикл — for (CharType* Char = Dest; *Char && DestCount > 0; Char++, DestCount--)
51   Записывает в *Char значение TChar<CharType>::ToUpper(*Char)
53 Возвращает Dest
```

<a id="sym-1223397"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 60 · function

```
UE_FORCEINLINE_HINT WIDECHAR * FMicrosoftPlatformString::Strcpy(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST · строки 60–63

```
62 Возвращает (WIDECHAR*)_tcscpy(Dest, Src)
```

<a id="sym-1223398"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 68 · function

```
UE_FORCEINLINE_HINT WIDECHAR * FMicrosoftPlatformString::Strcpy(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

AST · строки 68–71

```
70 Возвращает (WIDECHAR*)_tcscpy(Dest, Src)
```

<a id="sym-1223399"></a>

## FMicrosoftPlatformString::Strncpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 73 · function

```
WIDECHAR * FMicrosoftPlatformString::Strncpy(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T MaxLen)
```

AST · строки 73–85

```
75 Ветка препроцессора — #if DO_CHECK
76   Если (UNLIKELY(MaxLen == 0))
78     Вызывает ReportZeroStrncpySize()
82 Вызывает _tcsncpy(Dest, Src, MaxLen-1)
83 Записывает в Dest[MaxLen-1] значение 0
84 Возвращает Dest
```

<a id="sym-1223400"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 87 · function

```
UE_FORCEINLINE_HINT WIDECHAR * FMicrosoftPlatformString::Strcat(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST · строки 87–90

```
89 Возвращает (WIDECHAR*)_tcscat(Dest, Src)
```

<a id="sym-1223401"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 94 · function

```
UE_FORCEINLINE_HINT WIDECHAR * FMicrosoftPlatformString::Strcat(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

AST · строки 94–97

```
96 Возвращает (WIDECHAR*)_tcscat(Dest, Src)
```

<a id="sym-1223402"></a>

## FMicrosoftPlatformString::Strncat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 99 · function

```
WIDECHAR * FMicrosoftPlatformString::Strncat(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T SrcLen)
```

AST · строки 99–117

```
104 Если (!SrcLen || !*Src)
106   Возвращает Dest
108 Объявляет — WIDECHAR* NewDest = Dest + Strlen(Dest);
109 Объявляет — SIZE_T AppendedCount = 0;
110 Тело цикла — do
112   Записывает в *NewDest++ значение *Src++
113   Операция — ++AppendedCount
110 Условие продолжения — (AppendedCount < SrcLen && *Src)
115 Записывает в *NewDest значение 0
116 Возвращает Dest
```

<a id="sym-1223403"></a>

## FMicrosoftPlatformString::Strcmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 119 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strcmp(const WIDECHAR * String1,const WIDECHAR * String2)
```

Возвращает результат _tcscmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает _tcscmp(String1, String2)
```

<a id="sym-1223404"></a>

## FMicrosoftPlatformString::Strncmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 124 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strncmp(const WIDECHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

Возвращает результат _tcsncmp с аргументами  String1, String2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает _tcsncmp( String1, String2, Count )
```

<a id="sym-1223405"></a>

## FMicrosoftPlatformString::Strlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 129 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strlen(const WIDECHAR * String)
```

Возвращает результат _tcslen с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает _tcslen( String )
```

<a id="sym-1223406"></a>

## FMicrosoftPlatformString::Strnlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 134 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strnlen(const WIDECHAR * String,SIZE_T StringSize)
```

Возвращает результат _tcsnlen с аргументами  String, StringSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает _tcsnlen( String, StringSize )
```

<a id="sym-1223407"></a>

## FMicrosoftPlatformString::Strstr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 139 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FMicrosoftPlatformString::Strstr(const WIDECHAR * String,const WIDECHAR * Find)
```

Возвращает результат _tcsstr с аргументами  String, Find . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает _tcsstr( String, Find )
```

<a id="sym-1223408"></a>

## FMicrosoftPlatformString::Strchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 144 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FMicrosoftPlatformString::Strchr(const WIDECHAR * String,WIDECHAR C)
```

Возвращает результат _tcschr с аргументами  String, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает _tcschr( String, C )
```

<a id="sym-1223409"></a>

## FMicrosoftPlatformString::Strrchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 149 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FMicrosoftPlatformString::Strrchr(const WIDECHAR * String,WIDECHAR C)
```

Возвращает результат _tcsrchr с аргументами  String, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает _tcsrchr( String, C )
```

<a id="sym-1223410"></a>

## FMicrosoftPlatformString::Atoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 154 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Atoi(const WIDECHAR * String)
```

Возвращает результат _tstoi с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает _tstoi( String )
```

<a id="sym-1223411"></a>

## FMicrosoftPlatformString::Atoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 159 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Atoi64(const WIDECHAR * String)
```

Возвращает результат _tstoi64 с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает _tstoi64( String )
```

<a id="sym-1223412"></a>

## FMicrosoftPlatformString::Atof

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 164 · function

```
UE_FORCEINLINE_HINT float FMicrosoftPlatformString::Atof(const WIDECHAR * String)
```

AST · строки 164–167

```
166 Возвращает (float)_tstof( String )
```

<a id="sym-1223413"></a>

## FMicrosoftPlatformString::Atod

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 169 · function

```
UE_FORCEINLINE_HINT double FMicrosoftPlatformString::Atod(const WIDECHAR * String)
```

Возвращает результат _tcstod с аргументами  String, NULL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает _tcstod( String, NULL )
```

<a id="sym-1223414"></a>

## FMicrosoftPlatformString::Strtoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 174 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strtoi(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

Возвращает результат _tcstoul с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает _tcstoul( Start, End, Base )
```

<a id="sym-1223415"></a>

## FMicrosoftPlatformString::Strtoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 179 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Strtoi64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

Возвращает результат _tcstoi64 с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает _tcstoi64( Start, End, Base )
```

<a id="sym-1223416"></a>

## FMicrosoftPlatformString::Strtoui64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 184 · function

```
UE_FORCEINLINE_HINT uint64 FMicrosoftPlatformString::Strtoui64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

Возвращает результат _tcstoui64 с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает _tcstoui64( Start, End, Base )
```

<a id="sym-1223417"></a>

## FMicrosoftPlatformString::Strtok

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 189 · function

```
UE_FORCEINLINE_HINT WIDECHAR * FMicrosoftPlatformString::Strtok(WIDECHAR * StrToken,const WIDECHAR * Delim,WIDECHAR ** Context)
```

Возвращает результат _tcstok_s с аргументами StrToken, Delim, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает _tcstok_s(StrToken, Delim, Context)
```

<a id="sym-1223418"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 197 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strcpy(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST · строки 197–200

```
199 Возвращает (ANSICHAR*)strcpy(Dest, Src)
```

<a id="sym-1223419"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 205 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strcpy(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

AST · строки 205–208

```
207 Возвращает (ANSICHAR*)strcpy(Dest, Src)
```

<a id="sym-1223420"></a>

## FMicrosoftPlatformString::Strncpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 210 · function

```
ANSICHAR * FMicrosoftPlatformString::Strncpy(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T MaxLen)
```

AST · строки 210–222

```
212 Ветка препроцессора — #if DO_CHECK
213   Если (UNLIKELY(MaxLen == 0))
215     Вызывает ReportZeroStrncpySize()
219 Вызывает strncpy(Dest, Src, MaxLen)
220 Записывает в Dest[MaxLen-1] значение 0
221 Возвращает Dest
```

<a id="sym-1223421"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 224 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strcat(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST · строки 224–227

```
226 Возвращает (ANSICHAR*)strcat( Dest, Src )
```

<a id="sym-1223422"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 231 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strcat(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

AST · строки 231–234

```
233 Возвращает (ANSICHAR*)strcat(Dest, Src)
```

<a id="sym-1223423"></a>

## FMicrosoftPlatformString::Strncat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 236 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strncat(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T SrcLen)
```

AST · строки 236–239

```
238 Возвращает (ANSICHAR*)strncat(Dest, Src, SrcLen)
```

<a id="sym-1223424"></a>

## FMicrosoftPlatformString::Strcmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 241 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strcmp(const ANSICHAR * String1,const ANSICHAR * String2)
```

Возвращает результат strcmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает strcmp(String1, String2)
```

<a id="sym-1223425"></a>

## FMicrosoftPlatformString::Strncmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 246 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strncmp(const ANSICHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

Возвращает результат strncmp с аргументами  String1, String2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает strncmp( String1, String2, Count )
```

<a id="sym-1223426"></a>

## FMicrosoftPlatformString::Strlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 251 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strlen(const ANSICHAR * String)
```

Возвращает результат strlen с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает strlen( String )
```

<a id="sym-1223427"></a>

## FMicrosoftPlatformString::Strnlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 256 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strnlen(const ANSICHAR * String,SIZE_T StringSize)
```

Возвращает результат strnlen с аргументами  String, StringSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает strnlen( String, StringSize )
```

<a id="sym-1223428"></a>

## FMicrosoftPlatformString::Strstr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 261 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FMicrosoftPlatformString::Strstr(const ANSICHAR * String,const ANSICHAR * Find)
```

Возвращает результат strstr с аргументами String, Find. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает strstr(String, Find)
```

<a id="sym-1223429"></a>

## FMicrosoftPlatformString::Strchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 266 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FMicrosoftPlatformString::Strchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает strchr(String, C)
```

<a id="sym-1223430"></a>

## FMicrosoftPlatformString::Strrchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 271 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FMicrosoftPlatformString::Strrchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strrchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает strrchr(String, C)
```

<a id="sym-1223431"></a>

## FMicrosoftPlatformString::Atoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 276 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Atoi(const ANSICHAR * String)
```

Возвращает результат atoi с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает atoi( String )
```

<a id="sym-1223432"></a>

## FMicrosoftPlatformString::Atoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 281 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Atoi64(const ANSICHAR * String)
```

Возвращает результат _strtoi64 с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает _strtoi64( String, NULL, 10 )
```

<a id="sym-1223433"></a>

## FMicrosoftPlatformString::Atof

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 286 · function

```
UE_FORCEINLINE_HINT float FMicrosoftPlatformString::Atof(const ANSICHAR * String)
```

AST · строки 286–289

```
288 Возвращает (float)atof( String )
```

<a id="sym-1223434"></a>

## FMicrosoftPlatformString::Atod

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 291 · function

```
UE_FORCEINLINE_HINT double FMicrosoftPlatformString::Atod(const ANSICHAR * String)
```

Возвращает результат atof с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает atof( String )
```

<a id="sym-1223435"></a>

## FMicrosoftPlatformString::Strtoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 296 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strtoi(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат strtol с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает strtol( Start, End, Base )
```

<a id="sym-1223436"></a>

## FMicrosoftPlatformString::Strtoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 301 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Strtoi64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат _strtoi64 с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает _strtoi64( Start, End, Base )
```

<a id="sym-1223437"></a>

## FMicrosoftPlatformString::Strtoui64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 306 · function

```
UE_FORCEINLINE_HINT uint64 FMicrosoftPlatformString::Strtoui64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат _strtoui64 с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает _strtoui64( Start, End, Base )
```

<a id="sym-1223438"></a>

## FMicrosoftPlatformString::Strtok

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 311 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FMicrosoftPlatformString::Strtok(ANSICHAR * StrToken,const ANSICHAR * Delim,ANSICHAR ** Context)
```

Возвращает результат strtok_s с аргументами StrToken, Delim, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает strtok_s(StrToken, Delim, Context)
```

<a id="sym-1223439"></a>

## FMicrosoftPlatformString::Strlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 320 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strlen(const UCS2CHAR * String)
```

AST · строки 320–323

```
322 Возвращает _tcslen( (const WIDECHAR*)String )
```

<a id="sym-1223440"></a>

## FMicrosoftPlatformString::Strnlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 325 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strnlen(const UCS2CHAR * String,SIZE_T StringSize)
```

AST · строки 325–328

```
327 Возвращает _tcsnlen( (const WIDECHAR*)String, StringSize )
```

<a id="sym-1223441"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 333 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FMicrosoftPlatformString::Strcpy(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 333–336

```
335 Возвращает (UTF8CHAR*)Strcpy((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1223442"></a>

## FMicrosoftPlatformString::Strcpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 341 · function

```
UTF8CHAR * FMicrosoftPlatformString::Strcpy(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

AST с фрагментами · строки 341–346

```
343 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UTF8CHAR*)
344 Вызывает Strcpy((ANSICHAR*)Dest, DestCount, (const ANSICHAR*)Src)
345 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1223443"></a>

## FMicrosoftPlatformString::Strncpy

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 348 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FMicrosoftPlatformString::Strncpy(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T MaxLen)
```

AST · строки 348–351

```
350 Возвращает (UTF8CHAR*)Strncpy((ANSICHAR*)Dest, (const ANSICHAR*)Src, MaxLen)
```

<a id="sym-1223444"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 353 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FMicrosoftPlatformString::Strcat(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 353–356

```
355 Возвращает (UTF8CHAR*)Strcat((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1223445"></a>

## FMicrosoftPlatformString::Strcat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 360 · function

```
UTF8CHAR * FMicrosoftPlatformString::Strcat(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

AST с фрагментами · строки 360–365

```
362 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UTF8CHAR*)
363 Вызывает Strcat((ANSICHAR*)Dest, DestCount, (const ANSICHAR*)Src)
364 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1223446"></a>

## FMicrosoftPlatformString::Strncat

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 367 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FMicrosoftPlatformString::Strncat(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T SrcLen)
```

AST · строки 367–370

```
369 Возвращает (UTF8CHAR*)Strncat((ANSICHAR*)Dest, (const ANSICHAR*)Src, SrcLen)
```

<a id="sym-1223447"></a>

## FMicrosoftPlatformString::Strcmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 372 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strcmp(const UTF8CHAR * String1,const UTF8CHAR * String2)
```

AST · строки 372–375

```
374 Возвращает Strcmp((const ANSICHAR*)String1, (const ANSICHAR*)String2)
```

<a id="sym-1223448"></a>

## FMicrosoftPlatformString::Strncmp

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 377 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strncmp(const UTF8CHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

AST · строки 377–380

```
379 Возвращает Strncmp((const ANSICHAR*)String1, (const ANSICHAR*)String2, Count)
```

<a id="sym-1223449"></a>

## FMicrosoftPlatformString::Strlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 382 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strlen(const UTF8CHAR * String)
```

AST · строки 382–385

```
384 Возвращает Strlen((const ANSICHAR*)String)
```

<a id="sym-1223450"></a>

## FMicrosoftPlatformString::Strnlen

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 387 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strnlen(const UTF8CHAR * String,SIZE_T StringSize)
```

AST · строки 387–390

```
389 Возвращает Strnlen((const ANSICHAR*)String, StringSize)
```

<a id="sym-1223451"></a>

## FMicrosoftPlatformString::Strstr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 392 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FMicrosoftPlatformString::Strstr(const UTF8CHAR * String,const UTF8CHAR * Find)
```

AST · строки 392–395

```
394 Возвращает (const UTF8CHAR*)Strstr((const ANSICHAR*)String, (const ANSICHAR*)Find)
```

<a id="sym-1223452"></a>

## FMicrosoftPlatformString::Strchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 397 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FMicrosoftPlatformString::Strchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 397–400

```
399 Возвращает (const UTF8CHAR*)Strchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1223453"></a>

## FMicrosoftPlatformString::Strrchr

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 402 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FMicrosoftPlatformString::Strrchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 402–405

```
404 Возвращает (const UTF8CHAR*)Strrchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1223454"></a>

## FMicrosoftPlatformString::Atoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 407 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Atoi(const UTF8CHAR * String)
```

AST · строки 407–410

```
409 Возвращает Atoi((const ANSICHAR*)String)
```

<a id="sym-1223455"></a>

## FMicrosoftPlatformString::Atoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 412 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Atoi64(const UTF8CHAR * String)
```

AST · строки 412–415

```
414 Возвращает Atoi64((const ANSICHAR*)String)
```

<a id="sym-1223456"></a>

## FMicrosoftPlatformString::Atof

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 417 · function

```
UE_FORCEINLINE_HINT float FMicrosoftPlatformString::Atof(const UTF8CHAR * String)
```

AST · строки 417–420

```
419 Возвращает Atof((const ANSICHAR*)String)
```

<a id="sym-1223457"></a>

## FMicrosoftPlatformString::Atod

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 422 · function

```
UE_FORCEINLINE_HINT double FMicrosoftPlatformString::Atod(const UTF8CHAR * String)
```

AST · строки 422–425

```
424 Возвращает Atod((const ANSICHAR*)String)
```

<a id="sym-1223458"></a>

## FMicrosoftPlatformString::Strtoi

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 427 · function

```
UE_FORCEINLINE_HINT int32 FMicrosoftPlatformString::Strtoi(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 427–430

```
429 Возвращает Strtoi((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1223459"></a>

## FMicrosoftPlatformString::Strtoi64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 432 · function

```
UE_FORCEINLINE_HINT int64 FMicrosoftPlatformString::Strtoi64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 432–435

```
434 Возвращает Strtoi64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1223460"></a>

## FMicrosoftPlatformString::Strtoui64

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 437 · function

```
UE_FORCEINLINE_HINT uint64 FMicrosoftPlatformString::Strtoui64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 437–440

```
439 Возвращает Strtoui64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1223461"></a>

## FMicrosoftPlatformString::Strtok

Source/Runtime/Core/Public/Microsoft/MicrosoftPlatformString.h, строка 442 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FMicrosoftPlatformString::Strtok(UTF8CHAR * StrToken,const UTF8CHAR * Delim,UTF8CHAR ** Context)
```

AST · строки 442–445

```
444 Возвращает (UTF8CHAR*)Strtok((ANSICHAR*)StrToken, (const ANSICHAR*)Delim, (ANSICHAR**)Context)
```

<a id="sym-1223462"></a>

## Windows::LoadLibraryW

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 111 · prototype

```
MINIMAL_WINDOWS_API HMODULE WINAPI Windows::LoadLibraryW(LPCTSTR lpFileName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198198)

Комментарий исходника

```
Modules
```

<a id="sym-1223463"></a>

## Windows::FreeLibrary

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 112 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FreeLibrary(HMODULE hModule)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198199)

<a id="sym-1223464"></a>

## Windows::InitializeCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 115 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::InitializeCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198200)

Комментарий исходника

```
Critical sections
```

<a id="sym-1223465"></a>

## Windows::InitializeCriticalSectionAndSpinCount

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 116 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::InitializeCriticalSectionAndSpinCount(LPCRITICAL_SECTION lpCriticalSection,DWORD dwSpinCount)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198201)

<a id="sym-1223466"></a>

## Windows::SetCriticalSectionSpinCount

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 117 · prototype

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::SetCriticalSectionSpinCount(LPCRITICAL_SECTION lpCriticalSection,DWORD dwSpinCount)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198202)

<a id="sym-1223467"></a>

## Windows::TryEnterCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 118 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TryEnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198203)

<a id="sym-1223468"></a>

## Windows::EnterCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 119 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::EnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198204)

<a id="sym-1223469"></a>

## Windows::LeaveCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 120 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::LeaveCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198205)

<a id="sym-1223470"></a>

## Windows::DeleteCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 121 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::DeleteCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198206)

<a id="sym-1223471"></a>

## Windows::InitializeSRWLock

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 123 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::InitializeSRWLock(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198207)

<a id="sym-1223472"></a>

## Windows::AcquireSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 124 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::AcquireSRWLockShared(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198208)

<a id="sym-1223473"></a>

## Windows::ReleaseSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 125 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::ReleaseSRWLockShared(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198211)

<a id="sym-1223474"></a>

## Windows::AcquireSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 126 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::AcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198212)

<a id="sym-1223475"></a>

## Windows::ReleaseSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 127 · prototype

```
MINIMAL_WINDOWS_API void WINAPI Windows::ReleaseSRWLockExclusive(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198213)

<a id="sym-1223476"></a>

## Windows::TryAcquireSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 128 · prototype

```
MINIMAL_WINDOWS_API BOOLEAN WINAPI Windows::TryAcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198210)

<a id="sym-1223477"></a>

## Windows::TryAcquireSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 129 · prototype

```
MINIMAL_WINDOWS_API BOOLEAN WINAPI Windows::TryAcquireSRWLockShared(PSRWLOCK SRWLock)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198209)

<a id="sym-1223478"></a>

## Windows::InitializeSRWLock

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 131 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::InitializeSRWLock(SRWLOCK * SRWLock)
```

AST · строки 131–134

```
133 Вызывает InitializeSRWLock((PSRWLOCK)SRWLock)
```

<a id="sym-1223479"></a>

## Windows::TryAcquireSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 136 · function

```
UE_FORCEINLINE_HINT BOOLEAN WINAPI Windows::TryAcquireSRWLockExclusive(SRWLOCK * SRWLock)
```

AST · строки 136–139

```
138 Возвращает TryAcquireSRWLockExclusive((PSRWLOCK)SRWLock)
```

<a id="sym-1223480"></a>

## Windows::TryAcquireSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 141 · function

```
UE_FORCEINLINE_HINT BOOLEAN WINAPI Windows::TryAcquireSRWLockShared(SRWLOCK * SRWLock)
```

AST · строки 141–144

```
143 Возвращает TryAcquireSRWLockShared((PSRWLOCK)SRWLock)
```

<a id="sym-1223481"></a>

## Windows::AcquireSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 146 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::AcquireSRWLockShared(SRWLOCK * SRWLock)
```

AST · строки 146–149

```
148 Вызывает AcquireSRWLockShared((PSRWLOCK)SRWLock)
```

<a id="sym-1223482"></a>

## Windows::ReleaseSRWLockShared

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 151 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::ReleaseSRWLockShared(SRWLOCK * SRWLock)
```

AST · строки 151–154

```
153 Вызывает ReleaseSRWLockShared((PSRWLOCK)SRWLock)
```

<a id="sym-1223483"></a>

## Windows::AcquireSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 156 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::AcquireSRWLockExclusive(SRWLOCK * SRWLock)
```

AST · строки 156–159

```
158 Вызывает AcquireSRWLockExclusive((PSRWLOCK)SRWLock)
```

<a id="sym-1223484"></a>

## Windows::ReleaseSRWLockExclusive

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 161 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::ReleaseSRWLockExclusive(SRWLOCK * SRWLock)
```

AST · строки 161–164

```
163 Вызывает ReleaseSRWLockExclusive((PSRWLOCK)SRWLock)
```

<a id="sym-1223485"></a>

## Windows::ConnectNamedPipe

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 167 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::ConnectNamedPipe(HANDLE hNamedPipe,LPOVERLAPPED lpOverlapped)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198214)

Комментарий исходника

```
I/O
```

<a id="sym-1223486"></a>

## Windows::GetOverlappedResult

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 168 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::GetOverlappedResult(HANDLE hFile,LPOVERLAPPED lpOverlapped,LPDWORD lpNumberOfBytesTransferred,BOOL bWait)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198215)

<a id="sym-1223487"></a>

## Windows::WriteFile

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 169 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::WriteFile(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPDWORD lpNumberOfBytesWritten,LPOVERLAPPED lpOverlapped)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198216)

<a id="sym-1223488"></a>

## Windows::ReadFile

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 170 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead,LPOVERLAPPED lpOverlapped)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198217)

<a id="sym-1223489"></a>

## Windows::CancelIoEx

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 171 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::CancelIoEx(HANDLE hFile,LPOVERLAPPED lpOverlapped)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198218)

<a id="sym-1223490"></a>

## Windows::QueryPerformanceCounter

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 173 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::QueryPerformanceCounter(LPLARGE_INTEGER Cycles)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198219)

Комментарий исходника

```
Timing
```

<a id="sym-1223491"></a>

## Windows::GetCurrentThreadId

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 176 · prototype

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::GetCurrentThreadId()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198220)

Комментарий исходника

```
Thread-local storage functions
```

<a id="sym-1223492"></a>

## Windows::TlsAlloc

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 177 · prototype

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::TlsAlloc()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198221)

<a id="sym-1223493"></a>

## Windows::TlsGetValue

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 178 · prototype

```
MINIMAL_WINDOWS_API LPVOID WINAPI Windows::TlsGetValue(DWORD dwTlsIndex)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198222)

<a id="sym-1223494"></a>

## Windows::TlsSetValue

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 179 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TlsSetValue(DWORD dwTlsIndex,LPVOID lpTlsValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198223)

<a id="sym-1223495"></a>

## Windows::TlsFree

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 180 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TlsFree(DWORD dwTlsIndex)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198224)

<a id="sym-1223496"></a>

## Windows::FlsAlloc

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 183 · prototype

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::FlsAlloc(PFLS_CALLBACK_FUNCTION lpCallback)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198225)

Комментарий исходника

```
Fiber-local storage functions
```

<a id="sym-1223497"></a>

## Windows::FlsGetValue

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 184 · prototype

```
MINIMAL_WINDOWS_API LPVOID WINAPI Windows::FlsGetValue(DWORD dwFlsIndex)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198226)

<a id="sym-1223498"></a>

## Windows::FlsSetValue

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 185 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FlsSetValue(DWORD dwFlsIndex,LPVOID lpFlsValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198227)

<a id="sym-1223499"></a>

## Windows::FlsFree

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 186 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FlsFree(DWORD dwTlsIndex)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198228)

<a id="sym-1223500"></a>

## Windows::IsProcessorFeaturePresent

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 189 · prototype

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::IsProcessorFeaturePresent(DWORD ProcessorFeature)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198229)

Комментарий исходника

```
System
```

<a id="sym-1223501"></a>

## Windows::ConnectNamedPipe

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 203 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::ConnectNamedPipe(HANDLE hNamedPipe,OVERLAPPED * lpOverlapped)
```

AST · строки 203–206

```
205 Возвращает ConnectNamedPipe(hNamedPipe, (LPOVERLAPPED)lpOverlapped)
```

<a id="sym-1223502"></a>

## Windows::GetOverlappedResult

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 208 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::GetOverlappedResult(HANDLE hFile,OVERLAPPED * lpOverlapped,LPDWORD lpNumberOfBytesTransferred,BOOL bWait)
```

AST · строки 208–211

```
210 Возвращает GetOverlappedResult(hFile, (LPOVERLAPPED)lpOverlapped, lpNumberOfBytesTransferred, bWait)
```

<a id="sym-1223503"></a>

## Windows::WriteFile

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 213 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::WriteFile(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPDWORD lpNumberOfBytesWritten,OVERLAPPED * lpOverlapped)
```

AST · строки 213–216

```
215 Возвращает WriteFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, (LPOVERLAPPED)lpOverlapped)
```

<a id="sym-1223504"></a>

## Windows::ReadFile

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 218 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead,OVERLAPPED * lpOverlapped)
```

AST · строки 218–221

```
220 Возвращает ReadFile(hFile, lpBuffer, nNumberOfBytesToRead, lpNumberOfBytesRead, (LPOVERLAPPED)lpOverlapped)
```

<a id="sym-1223505"></a>

## Windows::CancelIoEx

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 223 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::CancelIoEx(HANDLE hFile,OVERLAPPED * lpOverlapped)
```

AST · строки 223–226

```
225 Возвращает CancelIoEx(hFile, (LPOVERLAPPED)lpOverlapped)
```

<a id="sym-1223506"></a>

## Windows::InitializeCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 228 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::InitializeCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 228–231

```
230 Вызывает InitializeCriticalSection((LPCRITICAL_SECTION)lpCriticalSection)
```

<a id="sym-1223507"></a>

## Windows::InitializeCriticalSectionAndSpinCount

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 233 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::InitializeCriticalSectionAndSpinCount(CRITICAL_SECTION * lpCriticalSection,DWORD dwSpinCount)
```

AST · строки 233–236

```
235 Возвращает InitializeCriticalSectionAndSpinCount((LPCRITICAL_SECTION)lpCriticalSection, dwSpinCount)
```

<a id="sym-1223508"></a>

## Windows::SetCriticalSectionSpinCount

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 238 · function

```
UE_FORCEINLINE_HINT DWORD WINAPI Windows::SetCriticalSectionSpinCount(CRITICAL_SECTION * lpCriticalSection,DWORD dwSpinCount)
```

AST · строки 238–241

```
240 Возвращает SetCriticalSectionSpinCount((LPCRITICAL_SECTION)lpCriticalSection, dwSpinCount)
```

<a id="sym-1223509"></a>

## Windows::TryEnterCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 243 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::TryEnterCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 243–246

```
245 Возвращает TryEnterCriticalSection((LPCRITICAL_SECTION)lpCriticalSection)
```

<a id="sym-1223510"></a>

## Windows::EnterCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 248 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::EnterCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 248–251

```
250 Вызывает EnterCriticalSection((LPCRITICAL_SECTION)lpCriticalSection)
```

<a id="sym-1223511"></a>

## Windows::LeaveCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 253 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::LeaveCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 253–256

```
255 Вызывает LeaveCriticalSection((LPCRITICAL_SECTION)lpCriticalSection)
```

<a id="sym-1223512"></a>

## Windows::DeleteCriticalSection

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 258 · function

```
UE_FORCEINLINE_HINT void WINAPI Windows::DeleteCriticalSection(CRITICAL_SECTION * lpCriticalSection)
```

AST · строки 258–261

```
260 Вызывает DeleteCriticalSection((LPCRITICAL_SECTION)lpCriticalSection)
```

<a id="sym-1223513"></a>

## Windows::QueryPerformanceCounter

Source/Runtime/Core/Public/Microsoft/MinimalWindowsApi.h, строка 263 · function

```
UE_FORCEINLINE_HINT BOOL WINAPI Windows::QueryPerformanceCounter(LARGE_INTEGER * Cycles)
```

AST · строки 263–266

```
265 Возвращает QueryPerformanceCounter((LPLARGE_INTEGER)Cycles)
```

<a id="sym-1223514"></a>

## FAES::FAESKey::FAESKey

Source/Runtime/Core/Public/Misc/AES.h, строка 32 · function

```
FAES::FAESKey::FAESKey()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Reset()
```

<a id="sym-1223515"></a>

## FAES::FAESKey::IsValid

Source/Runtime/Core/Public/Misc/AES.h, строка 37 · function

```
bool FAES::FAESKey::IsValid() const
```

AST · строки 37–48

```
39 Объявляет — uint32* Words = (uint32*)Key;
40 Цикл — for (int32 Index = 0; Index < KeySize / 4; ++Index)
42   Если (Words[Index] != 0)
44     Возвращает true
47 Возвращает false
```

<a id="sym-1223516"></a>

## FAES::FAESKey::Reset

Source/Runtime/Core/Public/Misc/AES.h, строка 50 · function

```
void FAES::FAESKey::Reset()
```

Передаёт управление FMemory::Memset с аргументами Key, 0, KeySize. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает FMemory::Memset(Key, 0, KeySize)
```

<a id="sym-1223517"></a>

## FAES::FAESKey::operator ==

Source/Runtime/Core/Public/Misc/AES.h, строка 55 · function

```
bool FAES::FAESKey::operator ==(const FAESKey & Other) const
```

AST · строки 55–58

```
57 Возвращает FMemory::Memcmp(Key, Other.Key, KeySize) == 0
```

<a id="sym-1223518"></a>

## FAES::EncryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 68 · prototype

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const FAESKey & Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198250)

Комментарий исходника

```
Encrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key An FAESKey object containing the encryption key
```

<a id="sym-1223519"></a>

## FAES::EncryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 77 · prototype

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const ANSICHAR * Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198251)

Комментарий исходника

```
Encrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key a null terminated string that is a 32 bytes long
```

<a id="sym-1223520"></a>

## FAES::EncryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 87 · prototype

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const uint8 * KeyBytes,uint32 NumKeyBytes)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198252)

Комментарий исходника

```
Encrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key a byte array that is a 32 byte length
@param NumKeyBytes length of Key byte array, must be 32
```

<a id="sym-1223521"></a>

## FAES::DecryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 96 · prototype

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const FAESKey & Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198253)

Комментарий исходника

```
Decrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key An FAESKey object containing the decryption key
```

<a id="sym-1223522"></a>

## FAES::DecryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 105 · prototype

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const ANSICHAR * Key)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198254)

Комментарий исходника

```
Decrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key a null terminated string that is a 32 bytes long
```

<a id="sym-1223523"></a>

## FAES::DecryptData

Source/Runtime/Core/Public/Misc/AES.h, строка 115 · prototype

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const uint8 * KeyBytes,uint32 NumKeyBytes)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198255)

Комментарий исходника

```
Decrypts a chunk of data using a specific key

@param Contents the buffer to encrypt
@param NumBytes the size of the buffer
@param Key a byte array that is a 32 byte length
@param NumKeyBytes length of Key byte array, must be 32
```

<a id="sym-1223524"></a>

## UE::AccessDetection::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 17 · prototype

```
UE::AccessDetection::ENUM_CLASS_FLAGS(EType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1223525"></a>

## UE::AccessDetection::Private::ReportCurrentThreadAccess

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 27 · prototype

```
void UE::AccessDetection::Private::ReportCurrentThreadAccess(EType Type)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198257)

<a id="sym-1223526"></a>

## UE::AccessDetection::Private::SetCurrentThreadScope

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 28 · prototype

```
void UE::AccessDetection::Private::SetCurrentThreadScope(FScope * Scope)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198256)

<a id="sym-1223527"></a>

## UE::AccessDetection::ReportAccess

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 31 · function

```
void UE::AccessDetection::ReportAccess(EType Type)
```

AST · строки 31–38

```
34 Если (Private::GNumLiveScopes > 0)
36   Вызывает Private::ReportCurrentThreadAccess(Type)
```

<a id="sym-1223528"></a>

## UE::AccessDetection::FScope::FScope

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 44 · function

```
UE::AccessDetection::FScope::FScope()
```

Передаёт управление Private::SetCurrentThreadScope с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает Private::SetCurrentThreadScope(this)
```

<a id="sym-1223529"></a>

## UE::AccessDetection::FScope::~FScope

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 45 · function

```
UE::AccessDetection::FScope::~FScope()
```

Передаёт управление Private::SetCurrentThreadScope с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает Private::SetCurrentThreadScope(nullptr)
```

<a id="sym-1223530"></a>

## UE::AccessDetection::FScope::AddAccess

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 47 · function

```
void UE::AccessDetection::FScope::AddAccess(EType Type)
```

AST · строки 47–47

```
47 Обновляет AccessedTypes операцией |= с Type
```

<a id="sym-1223531"></a>

## UE::AccessDetection::FScope::GetAccesses

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 48 · function

```
EType UE::AccessDetection::FScope::GetAccesses() const
```

AST · строки 48–48

```
48 Возвращает AccessedTypes
```

<a id="sym-1223532"></a>

## UE::AccessDetection::ReportAccess

Source/Runtime/Core/Public/Misc/AccessDetection.h, строка 56 · function

```
void UE::AccessDetection::ReportAccess(EType Type)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1223533"></a>

## UE::Core::TAlignedElement::operator =

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 18 · function

```
UE_REWRITE TAlignedElement & UE::Core::TAlignedElement::operator =(T && Other)
```

Границы Ctags · строки 18–22

```
20 Записывает в Value значение MoveTemp(Other)
21 Возвращает *this
```

<a id="sym-1223534"></a>

## UE::Core::TAlignedElement::operator =

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 24 · function

```
UE_REWRITE TAlignedElement & UE::Core::TAlignedElement::operator =(const T & Other)
```

Границы Ctags · строки 24–28

```
26 Записывает в Value значение Other
27 Возвращает *this
```

<a id="sym-1223535"></a>

## UE::Core::TAlignedElement::operator T&&

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 30 · function

```
UE_REWRITE  UE::Core::TAlignedElement::operator T&&()
```

Возвращает результат MoveTemp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MoveTemp(Value)
```

<a id="sym-1223536"></a>

## UE::Core::TAlignedElement::operator const T&

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 35 · function

```
UE_REWRITE  UE::Core::TAlignedElement::operator const T&() const
```

AST · строки 35–38

```
37 Возвращает Value
```

<a id="sym-1223537"></a>

## UE::Core::TAlignedElement::operator T&

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 40 · function

```
UE_REWRITE  UE::Core::TAlignedElement::operator T&()
```

AST · строки 40–43

```
42 Возвращает Value
```

<a id="sym-1223538"></a>

## UE::Core::TAlignedElement::operator =

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 49 · function

```
UE_REWRITE TAlignedElement & UE::Core::TAlignedElement::operator =(T && Other)
```

Границы Ctags · строки 49–53

```
51 Вызывает T::operator=(MoveTemp(Other))
52 Возвращает *this
```

<a id="sym-1223539"></a>

## UE::Core::TAlignedElement::operator =

Source/Runtime/Core/Public/Misc/AlignedElement.h, строка 55 · function

```
UE_REWRITE TAlignedElement & UE::Core::TAlignedElement::operator =(const T & Other)
```

Границы Ctags · строки 55–59

```
57 Вызывает T::operator=(Other)
58 Возвращает *this
```

<a id="sym-1223540"></a>

## FApp::GetBranchName

Source/Runtime/Core/Public/Misc/App.h, строка 44 · prototype

```
FString FApp::GetBranchName()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198259)

Комментарий исходника

```
Gets the name of the version control branch that this application was built from.

@return The branch name.
```

<a id="sym-1223541"></a>

## FApp::GetBuildConfiguration

Source/Runtime/Core/Public/Misc/App.h, строка 51 · prototype

```
EBuildConfiguration FApp::GetBuildConfiguration()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198267)

Комментарий исходника

```
Gets the application's build configuration, i.e. Debug or Shipping.

@return The build configuration.
```

<a id="sym-1223542"></a>

## FApp::GetBuildTargetType

Source/Runtime/Core/Public/Misc/App.h, строка 58 · prototype

```
EBuildTargetType FApp::GetBuildTargetType()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198268)

Комментарий исходника

```
Gets the target type of the current application (eg. client, server, etc...)

@return The build target type
```

<a id="sym-1223543"></a>

## FApp::SetDebugGame

Source/Runtime/Core/Public/Misc/App.h, строка 66 · prototype

```
void FApp::SetDebugGame(bool bIsDebugGame)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198269)

Комментарий исходника

```
For development configurations, sets whether the application should load DebugGame game modules.

@param Whether we're running in debug game or not.
```

<a id="sym-1223544"></a>

## FApp::GetBuildVersion

Source/Runtime/Core/Public/Misc/App.h, строка 74 · prototype

```
const TCHAR * FApp::GetBuildVersion()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198260)

Комментарий исходника

```
Gets the unique version string for this build. This string is not assumed to have any particular format other being a unique identifier for the build.

@return The build version
```

<a id="sym-1223545"></a>

## FApp::GetBuildURL

Source/Runtime/Core/Public/Misc/App.h, строка 81 · prototype

```
const TCHAR * FApp::GetBuildURL()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198261)

Комментарий исходника

```
Gets the URL for a job which created these binaries. 
This may not be accessible if you are not part of the organization that created this build. 
May be overridden with FCoreDelegates::OnGetBuildURL
```

<a id="sym-1223546"></a>

## FApp::GetExecutingJobURL

Source/Runtime/Core/Public/Misc/App.h, строка 87 · prototype

```
const TCHAR * FApp::GetExecutingJobURL()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198264)

Комментарий исходника

```
Gets the URL for the currently running Horde job/step if any. 
May be overridden with FCoreDelegates::OnGetExecutingJobURL
```

<a id="sym-1223547"></a>

## FApp::GetIsWithDebugInfo

Source/Runtime/Core/Public/Misc/App.h, строка 90 · prototype

```
bool FApp::GetIsWithDebugInfo()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198263)

Комментарий исходника

```
Returns whether the binaries were built with debug info
```

<a id="sym-1223548"></a>

## FApp::GetBuildDate

Source/Runtime/Core/Public/Misc/App.h, строка 97 · prototype

```
FString FApp::GetBuildDate()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198270)

Комментарий исходника

```
Gets the date at which this application was built.

@return Build date string.
```

<a id="sym-1223549"></a>

## FApp::GetGraphicsRHI

Source/Runtime/Core/Public/Misc/App.h, строка 104 · prototype

```
FString FApp::GetGraphicsRHI()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198271)

Комментарий исходника

```
Gets the name of the graphics RHI currently in use.

@return name of Graphics RHI
```

<a id="sym-1223550"></a>

## FApp::SetGraphicsRHI

Source/Runtime/Core/Public/Misc/App.h, строка 109 · prototype

```
void FApp::SetGraphicsRHI(FString RHIString)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198272)

Комментарий исходника

```
Sets the Graphics RHI currently in use
```

<a id="sym-1223551"></a>

## FApp::GetEngineIsPromotedBuild

Source/Runtime/Core/Public/Misc/App.h, строка 115 · prototype

```
int32 FApp::GetEngineIsPromotedBuild()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198262)

Комментарий исходника

```
Gets the value of ENGINE_IS_PROMOTED_BUILD.
```

<a id="sym-1223552"></a>

## FApp::GetEpicProductIdentifier

Source/Runtime/Core/Public/Misc/App.h, строка 120 · prototype

```
FString FApp::GetEpicProductIdentifier()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198266)

Комментарий исходника

```
Gets the identifier for the unreal engine
```

<a id="sym-1223553"></a>

## FApp::GetProjectName

Source/Runtime/Core/Public/Misc/App.h, строка 127 · function

```
const TCHAR * FApp::GetProjectName()
```

AST · строки 127–130

```
129 Возвращает GInternalProjectName
```

<a id="sym-1223554"></a>

## FApp::GetName

Source/Runtime/Core/Public/Misc/App.h, строка 138 · function

```
FString FApp::GetName()
```

AST · строки 138–155

```
140 Объявляет — FString ExecutableName = FPlatformProcess::ExecutableName();
142 Объявляет — int32 ChopIndex = ExecutableName.Find(TEXT("-"));
144 Если (ExecutableName.FindChar(TCHAR('-'), ChopIndex))
146   Возвращает ExecutableName.Left(ChopIndex)
149 Если (ExecutableName.FindChar(TCHAR('.'), ChopIndex))
151   Возвращает ExecutableName.Left(ChopIndex)
154 Возвращает ExecutableName
```

<a id="sym-1223555"></a>

## FApp::HasProjectName

Source/Runtime/Core/Public/Misc/App.h, строка 162 · function

```
bool FApp::HasProjectName()
```

AST · строки 162–165

```
164 Возвращает (IsProjectNameEmpty() == false) && (FCString::Stricmp(GInternalProjectName, TEXT("None")) != 0)
```

<a id="sym-1223556"></a>

## FApp::IsGame

Source/Runtime/Core/Public/Misc/App.h, строка 176 · function

```
bool FApp::IsGame()
```

AST · строки 176–183

```
178 Ветка препроцессора — #if WITH_EDITOR
179   Возвращает !GIsEditor || GIsPlayInEditorWorld
180   Ветка препроцессора — #else
181     Возвращает true
```

<a id="sym-1223557"></a>

## FApp::IsProjectNameEmpty

Source/Runtime/Core/Public/Misc/App.h, строка 190 · function

```
bool FApp::IsProjectNameEmpty()
```

AST · строки 190–193

```
192 Возвращает (GInternalProjectName[0] == 0)
```

<a id="sym-1223558"></a>

## FApp::SetProjectName

Source/Runtime/Core/Public/Misc/App.h, строка 200 · function

```
void FApp::SetProjectName(const TCHAR * InProjectName)
```

AST · строки 200–206

```
203 Вызывает FCString::Strncpy(GInternalProjectName, InProjectName, UE_ARRAY_COUNT(GInternalProjectName))
205 Записывает в GInternalProjectName[UE_ARRAY_COUNT(GInternalProjectName) - 1] значение TEXT('\0')
```

<a id="sym-1223559"></a>

## FApp::AuthorizeUser

Source/Runtime/Core/Public/Misc/App.h, строка 214 · function

```
void FApp::AuthorizeUser(const FString & UserName)
```

Передаёт управление SessionUsers.AddUnique с аргументами UserName. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает SessionUsers.AddUnique(UserName)
```

<a id="sym-1223560"></a>

## FApp::DenyAllUsers

Source/Runtime/Core/Public/Misc/App.h, строка 224 · function

```
void FApp::DenyAllUsers()
```

Передаёт управление SessionUsers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает SessionUsers.Empty()
```

<a id="sym-1223561"></a>

## FApp::DenyUser

Source/Runtime/Core/Public/Misc/App.h, строка 235 · function

```
void FApp::DenyUser(const FString & UserName)
```

Передаёт управление SessionUsers.Remove с аргументами UserName. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает SessionUsers.Remove(UserName)
```

<a id="sym-1223562"></a>

## FApp::GetZenStoreProjectId

Source/Runtime/Core/Public/Misc/App.h, строка 246 · prototype

```
FString FApp::GetZenStoreProjectId(FStringView SubProject=FStringView ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198287)

Комментарий исходника

```
Gets the Zen store project id for the current project file path.

@param SubProject An optional subproject identifier (used for DLC).
@return Zen store project id.
```

<a id="sym-1223563"></a>

## FApp::GetZenStoreProjectIdForProject

Source/Runtime/Core/Public/Misc/App.h, строка 255 · prototype

```
FString FApp::GetZenStoreProjectIdForProject(FStringView ProjectFilePath,FStringView SubProject=FStringView ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198288)

Комментарий исходника

```
Gets the Zen store project id for an explicitly specified project file path.

@param SubProject An optional subproject identifier (used for DLC).
@return Zen store project id.
```

<a id="sym-1223564"></a>

## FApp::GetInstanceId

Source/Runtime/Core/Public/Misc/App.h, строка 267 · prototype

```
FGuid FApp::GetInstanceId()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198289)

Комментарий исходника

```
Gets the globally unique identifier of this application instance.

Every running instance of the engine has a globally unique instance identifier
that can be used to identify it from anywhere on the network.

@return Instance identifier, or an invalid GUID if there is no local instance.
@see GetSessionId
```

<a id="sym-1223565"></a>

## FApp::GetInstanceName

Source/Runtime/Core/Public/Misc/App.h, строка 276 · function

```
FString FApp::GetInstanceName()
```

AST · строки 276–279

```
278 Возвращает FString::Printf(TEXT("%s-%i"), FPlatformProcess::ComputerName(), FPlatformProcess::GetCurrentProcessId())
```

<a id="sym-1223566"></a>

## FApp::GetSessionId

Source/Runtime/Core/Public/Misc/App.h, строка 292 · function

```
FGuid FApp::GetSessionId()
```

AST · строки 292–295

```
294 Возвращает SessionId
```

<a id="sym-1223567"></a>

## FApp::GetSessionObjectId

Source/Runtime/Core/Public/Misc/App.h, строка 303 · prototype

```
const FCbObjectId & FApp::GetSessionObjectId()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198290)

Комментарий исходника

```
Gets the identifier of the session that this application is part of as a FCbObject.

@return Session identifier
@see GetSessionId
```

<a id="sym-1223568"></a>

## FApp::GetSessionName

Source/Runtime/Core/Public/Misc/App.h, строка 310 · function

```
FString FApp::GetSessionName()
```

AST · строки 310–313

```
312 Возвращает SessionName
```

<a id="sym-1223569"></a>

## FApp::GetSessionOwner

Source/Runtime/Core/Public/Misc/App.h, строка 325 · function

```
FString FApp::GetSessionOwner()
```

AST · строки 325–328

```
327 Возвращает SessionOwner
```

<a id="sym-1223570"></a>

## FApp::InitializeSession

Source/Runtime/Core/Public/Misc/App.h, строка 333 · prototype

```
void FApp::InitializeSession()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198273)

Комментарий исходника

```
Initializes the application session.
```

<a id="sym-1223571"></a>

## FApp::IsAuthorizedUser

Source/Runtime/Core/Public/Misc/App.h, строка 342 · function

```
bool FApp::IsAuthorizedUser(const FString & UserName)
```

AST · строки 342–345

```
344 Возвращает ((FPlatformProcess::UserName(false) == UserName) || (SessionOwner == UserName) || SessionUsers.Contains(UserName))
```

<a id="sym-1223572"></a>

## FApp::IsStandalone

Source/Runtime/Core/Public/Misc/App.h, строка 355 · function

```
bool FApp::IsStandalone()
```

AST · строки 355–358

```
357 Возвращает Standalone
```

<a id="sym-1223573"></a>

## FApp::IsThisInstance

Source/Runtime/Core/Public/Misc/App.h, строка 366 · function

```
bool FApp::IsThisInstance(const FGuid & InInstanceId)
```

AST · строки 366–369

```
368 Возвращает (InInstanceId == GetInstanceId())
```

<a id="sym-1223574"></a>

## FApp::SetSessionName

Source/Runtime/Core/Public/Misc/App.h, строка 377 · function

```
void FApp::SetSessionName(const FString & NewName)
```

Выполняет присваивание SessionName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–380

```
379 Записывает в SessionName значение NewName
```

<a id="sym-1223575"></a>

## FApp::SetSessionOwner

Source/Runtime/Core/Public/Misc/App.h, строка 388 · function

```
void FApp::SetSessionOwner(const FString & NewOwner)
```

Выполняет присваивание SessionOwner из NewOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–391

```
390 Записывает в SessionOwner значение NewOwner
```

<a id="sym-1223576"></a>

## FApp::CanEverRender

Source/Runtime/Core/Public/Misc/App.h, строка 400 · function

```
bool FApp::CanEverRender()
```

AST · строки 400–408

```
402 Ветка препроцессора — #if UE_SERVER
403   Возвращает false
404   Ветка препроцессора — #else
405     Объявляет — static bool bHasNullRHIOnCommandline = FParse::Param(FCommandLine::Get(), TEXT("nullrhi"));
406     Возвращает (!IsRunningCommandlet() || IsAllowCommandletRendering()) && !IsRunningDedicatedServer() && !(USE_NULL_RHI || bHasNullRHIOnCommandline)
```

<a id="sym-1223577"></a>

## FApp::CanEverRenderOrProduceRenderData

Source/Runtime/Core/Public/Misc/App.h, строка 419 · function

```
bool FApp::CanEverRenderOrProduceRenderData()
```

AST · строки 419–422

```
421 Возвращает !FPlatformProperties::RequiresCookedData() || FApp::CanEverRender()
```

<a id="sym-1223578"></a>

## FApp::CanEverRenderAudio

Source/Runtime/Core/Public/Misc/App.h, строка 431 · function

```
bool FApp::CanEverRenderAudio()
```

AST · строки 431–440

```
433 Ветка препроцессора — #if UE_SERVER
434   Возвращает false
435   Ветка препроцессора — #else
436     Объявляет — static bool bHasNoAudioOnCommandline = FParse::Param(FCommandLine::Get(), TEXT("nosound")) && !FParse::Param(FCommandLine::Get(), TEXT("enablesound"));
437     Объявляет — static bool bApplicationTypeDoesNotRenderAudio = FApp::IsBenchmarking() || IsRunningDedicatedServer() || (IsRunningCommandlet() && !IsAllowCommandletAudio());
438     Возвращает !bApplicationTypeDoesNotRenderAudio && !bHasNoAudioOnCommandline
```

<a id="sym-1223579"></a>

## FApp::IsAudioMuted

Source/Runtime/Core/Public/Misc/App.h, строка 453 · function

```
bool FApp::IsAudioMuted()
```

AST · строки 453–457

```
455 Объявляет — static bool bMuteAudio = FParse::Param(FCommandLine::Get(), TEXT("muteaudio"));
456 Возвращает bMuteAudio
```

<a id="sym-1223580"></a>

## FApp::IsInstalled

Source/Runtime/Core/Public/Misc/App.h, строка 473 · prototype

```
bool FApp::IsInstalled()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198274)

Комментарий исходника

```
Checks whether this application has been installed.

Non-server desktop shipping builds are assumed to be installed.

Installed applications may not write to the folder in which they exist since they are likely in a system folder (like "Program Files" in windows).
Instead, they should write to the OS-specific user folder FPlatformProcess::UserDir() or application data folder FPlatformProcess::ApplicationSettingsDir()
User Access Control info for windows Vista and newer: http://en.wikipedia.org/wiki/User_Account_Control

To run an "installed" build without installing, use the -Installed command line parameter.
To run a "non-installed" desktop shipping build, use the -NotInstalled command line parameter.

@return true if the application is installed, false otherwise.
```

<a id="sym-1223581"></a>

## FApp::IsEngineInstalled

Source/Runtime/Core/Public/Misc/App.h, строка 485 · prototype

```
bool FApp::IsEngineInstalled()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198275)

Комментарий исходника

```
Checks whether the engine components of this application have been installed.

In binary Unreal Engine releases, the engine can be installed while the game is not. The game IsInstalled()
setting will take precedence over this flag.

To override, pass -engineinstalled or -enginenotinstalled on the command line.

@return true if the engine is installed, false otherwise.
```

<a id="sym-1223582"></a>

## FApp::IsUnattended

Source/Runtime/Core/Public/Misc/App.h, строка 495 · prototype

```
bool FApp::IsUnattended()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198276)

Комментарий исходника

```
Checks whether this application runs unattended.

Unattended applications are not monitored by anyone or are unable to receive user input.
This method can be used to determine whether UI pop-ups or other dialogs should be shown.

@return true if the application runs unattended, false otherwise.
```

<a id="sym-1223583"></a>

## FApp::AllowUnattendedInput

Source/Runtime/Core/Public/Misc/App.h, строка 505 · prototype

```
bool FApp::AllowUnattendedInput()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198277)

Комментарий исходника

```
Checks whether this application allows unattended input.

Unattended applications usually are unable to receive user input.
This method can be used to determine whether to allow input modules to initialize when unattended.

@return true if the application allows unattended input, false otherwise.
```

<a id="sym-1223584"></a>

## FApp::ShouldUseThreadingForPerformance

Source/Runtime/Core/Public/Misc/App.h, строка 515 · prototype

```
bool FApp::ShouldUseThreadingForPerformance()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198278)

Комментарий исходника

```
Checks whether the application should run multi-threaded for performance critical features.

This method is used for performance based threads (like rendering, task graph).
This will not disable async IO or similar threads needed to disable hitching

@return true if this isn't a server, has more than one core, does not have a -onethread command line options, etc.
```

<a id="sym-1223585"></a>

## FApp::IsMultithreadServer

Source/Runtime/Core/Public/Misc/App.h, строка 520 · prototype

```
bool FApp::IsMultithreadServer()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198279)

Комментарий исходника

```
Returns if the application is a dedicated server and wants to be multi-threaded.
```

<a id="sym-1223586"></a>

## FApp::IsBenchmarking

Source/Runtime/Core/Public/Misc/App.h, строка 527 · function

```
bool FApp::IsBenchmarking()
```

AST · строки 527–530

```
529 Возвращает bIsBenchmarking
```

<a id="sym-1223587"></a>

## FApp::SetBenchmarking

Source/Runtime/Core/Public/Misc/App.h, строка 537 · function

```
void FApp::SetBenchmarking(bool bVal)
```

Выполняет присваивание bIsBenchmarking из bVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 537–540

```
539 Записывает в bIsBenchmarking значение bVal
```

<a id="sym-1223588"></a>

## FApp::GetFixedDeltaTime

Source/Runtime/Core/Public/Misc/App.h, строка 547 · function

```
double FApp::GetFixedDeltaTime()
```

Возвращает результат FAppTime::GetFixedDeltaTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает FAppTime::GetFixedDeltaTime()
```

<a id="sym-1223589"></a>

## FApp::UseFixedTimeStep

Source/Runtime/Core/Public/Misc/App.h, строка 557 · function

```
bool FApp::UseFixedTimeStep()
```

Возвращает результат FAppTime::UseFixedTimeStep без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает FAppTime::UseFixedTimeStep()
```

<a id="sym-1223590"></a>

## FApp::GetCurrentTime

Source/Runtime/Core/Public/Misc/App.h, строка 567 · function

```
double FApp::GetCurrentTime()
```

Возвращает результат FAppTime::GetCurrentTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает FAppTime::GetCurrentTime()
```

<a id="sym-1223591"></a>

## FApp::GetLastTime

Source/Runtime/Core/Public/Misc/App.h, строка 577 · function

```
double FApp::GetLastTime()
```

Возвращает результат FAppTime::GetLastTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает FAppTime::GetLastTime()
```

<a id="sym-1223592"></a>

## FApp::GetDeltaTime

Source/Runtime/Core/Public/Misc/App.h, строка 587 · function

```
double FApp::GetDeltaTime()
```

Возвращает результат FAppTime::GetDeltaTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает FAppTime::GetDeltaTime()
```

<a id="sym-1223593"></a>

## FApp::GetIdleTime

Source/Runtime/Core/Public/Misc/App.h, строка 597 · function

```
double FApp::GetIdleTime()
```

Возвращает результат FAppTime::GetIdleTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает FAppTime::GetIdleTime()
```

<a id="sym-1223594"></a>

## FApp::GetGameTime

Source/Runtime/Core/Public/Misc/App.h, строка 607 · function

```
double FApp::GetGameTime()
```

Возвращает результат FAppTime::GetGameTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает FAppTime::GetGameTime()
```

<a id="sym-1223595"></a>

## FApp::GetIdleTimeOvershoot

Source/Runtime/Core/Public/Misc/App.h, строка 617 · function

```
double FApp::GetIdleTimeOvershoot()
```

Возвращает результат FAppTime::GetIdleTimeOvershoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает FAppTime::GetIdleTimeOvershoot()
```

<a id="sym-1223596"></a>

## FApp::GetTimecode

Source/Runtime/Core/Public/Misc/App.h, строка 628 · function

```
FTimecode FApp::GetTimecode()
```

Возвращает результат FAppTime::GetTimecode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает FAppTime::GetTimecode()
```

<a id="sym-1223597"></a>

## FApp::GetTimecodeFrameRate

Source/Runtime/Core/Public/Misc/App.h, строка 639 · function

```
FFrameRate FApp::GetTimecodeFrameRate()
```

Возвращает результат FAppTime::GetTimecodeFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает FAppTime::GetTimecodeFrameRate()
```

<a id="sym-1223598"></a>

## FApp::GetCurrentFrameTime

Source/Runtime/Core/Public/Misc/App.h, строка 651 · function

```
TOptional<FQualifiedFrameTime> FApp::GetCurrentFrameTime()
```

Возвращает результат FAppTime::GetCurrentFrameTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает FAppTime::GetCurrentFrameTime()
```

<a id="sym-1223599"></a>

## FApp::SetFixedDeltaTime

Source/Runtime/Core/Public/Misc/App.h, строка 662 · function

```
void FApp::SetFixedDeltaTime(double Seconds)
```

Передаёт управление FAppTime::SetFixedDeltaTime с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 662–665

```
664 Вызывает FAppTime::SetFixedDeltaTime(Seconds)
```

<a id="sym-1223600"></a>

## FApp::SetUseFixedTimeStep

Source/Runtime/Core/Public/Misc/App.h, строка 673 · function

```
void FApp::SetUseFixedTimeStep(bool bVal)
```

Передаёт управление FAppTime::SetUseFixedTimeStep с аргументами bVal. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает FAppTime::SetUseFixedTimeStep(bVal)
```

<a id="sym-1223601"></a>

## FApp::SetCurrentTime

Source/Runtime/Core/Public/Misc/App.h, строка 684 · function

```
void FApp::SetCurrentTime(double Seconds)
```

Передаёт управление FAppTime::SetCurrentTime с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает FAppTime::SetCurrentTime(Seconds)
```

<a id="sym-1223602"></a>

## FApp::UpdateLastTime

Source/Runtime/Core/Public/Misc/App.h, строка 691 · function

```
void FApp::UpdateLastTime()
```

Передаёт управление FAppTime::UpdateLastTime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 691–694

```
693 Вызывает FAppTime::UpdateLastTime()
```

<a id="sym-1223603"></a>

## FApp::SetDeltaTime

Source/Runtime/Core/Public/Misc/App.h, строка 702 · function

```
void FApp::SetDeltaTime(double Seconds)
```

Передаёт управление FAppTime::SetDeltaTime с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает FAppTime::SetDeltaTime(Seconds)
```

<a id="sym-1223604"></a>

## FApp::SetIdleTime

Source/Runtime/Core/Public/Misc/App.h, строка 713 · function

```
void FApp::SetIdleTime(double Seconds)
```

Передаёт управление FAppTime::SetIdleTime с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 713–716

```
715 Вызывает FAppTime::SetIdleTime(Seconds)
```

<a id="sym-1223605"></a>

## FApp::SetGameTime

Source/Runtime/Core/Public/Misc/App.h, строка 724 · function

```
void FApp::SetGameTime(double Seconds)
```

Передаёт управление FAppTime::SetGameTime с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает FAppTime::SetGameTime(Seconds)
```

<a id="sym-1223606"></a>

## FApp::SetIdleTimeOvershoot

Source/Runtime/Core/Public/Misc/App.h, строка 735 · function

```
void FApp::SetIdleTimeOvershoot(double Seconds)
```

Передаёт управление FAppTime::SetIdleTimeOvershoot с аргументами Seconds. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает FAppTime::SetIdleTimeOvershoot(Seconds)
```

<a id="sym-1223607"></a>

## FApp::SetCurrentFrameTime

Source/Runtime/Core/Public/Misc/App.h, строка 746 · function

```
void FApp::SetCurrentFrameTime(FQualifiedFrameTime InFrameTime)
```

Передаёт управление FAppTime::SetCurrentFrameTime с аргументами InFrameTime. Сам вызов записан как отдельная инструкция.

AST · строки 746–749

```
748 Вызывает FAppTime::SetCurrentFrameTime(InFrameTime)
```

<a id="sym-1223608"></a>

## FApp::InvalidateCurrentFrameTime

Source/Runtime/Core/Public/Misc/App.h, строка 753 · function

```
void FApp::InvalidateCurrentFrameTime()
```

Передаёт управление FAppTime::InvalidateCurrentFrameTime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает FAppTime::InvalidateCurrentFrameTime()
```

<a id="sym-1223609"></a>

## FApp::GetVolumeMultiplier

Source/Runtime/Core/Public/Misc/App.h, строка 763 · function

```
float FApp::GetVolumeMultiplier()
```

AST · строки 763–766

```
765 Возвращает VolumeMultiplier
```

<a id="sym-1223610"></a>

## FApp::SetVolumeMultiplier

Source/Runtime/Core/Public/Misc/App.h, строка 773 · function

```
void FApp::SetVolumeMultiplier(float InVolumeMultiplier)
```

Выполняет присваивание VolumeMultiplier из InVolumeMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 773–776

```
775 Записывает в VolumeMultiplier значение InVolumeMultiplier
```

<a id="sym-1223611"></a>

## FApp::GetUnfocusedVolumeMultiplier

Source/Runtime/Core/Public/Misc/App.h, строка 783 · prototype

```
float FApp::GetUnfocusedVolumeMultiplier()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198280)

Комментарий исходника

```
Helper function to get UnfocusedVolumeMultiplier from config and store so it's not retrieved every frame

@return Volume multiplier to use when app loses focus
```

<a id="sym-1223612"></a>

## FApp::SetUnfocusedVolumeMultiplier

Source/Runtime/Core/Public/Misc/App.h, строка 788 · prototype

```
void FApp::SetUnfocusedVolumeMultiplier(float InVolumeMultiplier)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198281)

Комментарий исходника

```
Sets the Unfocused Volume Multiplier
```

<a id="sym-1223613"></a>

## FApp::SetUseVRFocus

Source/Runtime/Core/Public/Misc/App.h, строка 795 · prototype

```
void FApp::SetUseVRFocus(bool bInUseVRFocus)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198282)

Комментарий исходника

```
Sets if VRFocus should be used.

@param  bInUseVRFocus	new bUseVRFocus value
```

<a id="sym-1223614"></a>

## FApp::UseVRFocus

Source/Runtime/Core/Public/Misc/App.h, строка 800 · function

```
bool FApp::UseVRFocus()
```

AST · строки 800–803

```
802 Возвращает bUseVRFocus
```

<a id="sym-1223615"></a>

## FApp::SetHasVRFocus

Source/Runtime/Core/Public/Misc/App.h, строка 810 · prototype

```
void FApp::SetHasVRFocus(bool bInHasVRFocus)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198283)

Комментарий исходника

```
Sets VRFocus, which indicates that the application should continue to render 
Audio and Video as if it had window focus, even though it may not.

@param  bInVRFocus	new VRFocus value
```

<a id="sym-1223616"></a>

## FApp::HasVRFocus

Source/Runtime/Core/Public/Misc/App.h, строка 816 · function

```
bool FApp::HasVRFocus()
```

AST · строки 816–819

```
818 Возвращает bHasVRFocus
```

<a id="sym-1223617"></a>

## FApp::SetHasFocusFunction

Source/Runtime/Core/Public/Misc/App.h, строка 826 · prototype

```
void FApp::SetHasFocusFunction(bool (* InHasFocusFunction)())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198284)

Комментарий исходника

```
Sets HasFocus, which is a function that indicates that the application window has focus.

@param  InHasFocusFunction	address of a function that can query the focus state, typically &FPlatformApplicationMisc::IsThisApplicationForeground
```

<a id="sym-1223618"></a>

## FApp::HasFocus

Source/Runtime/Core/Public/Misc/App.h, строка 832 · prototype

```
bool FApp::HasFocus()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198285)

Комментарий исходника

```
Gets Focus, Indicates that the application should continue to render
Audio and Video as if it had window focus, even though it may not.
```

<a id="sym-1223619"></a>

## FApp::PrintStartupLogMessages

Source/Runtime/Core/Public/Misc/App.h, строка 838 · prototype

```
void FApp::PrintStartupLogMessages()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198286)

Комментарий исходника

```
Print all initial startup logging
```

<a id="sym-1223620"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Misc/App.h, строка 889 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FQueryIsRunningServer,FName)
```

Явное объявление · строки 889–889

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FQueryIsRunningServer,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1223621"></a>

## IsServerForOnlineSubsystems

Source/Runtime/Core/Public/Misc/App.h, строка 895 · prototype

```
bool IsServerForOnlineSubsystems(FName WorldContextHandle)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199271)

Комментарий исходника

```
@return true if there is a running game world that is a server (including listen servers), false otherwise
```

<a id="sym-1223622"></a>

## SetIsServerForOnlineSubsystemsDelegate

Source/Runtime/Core/Public/Misc/App.h, строка 900 · prototype

```
void SetIsServerForOnlineSubsystemsDelegate(FQueryIsRunningServer NewDelegate)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199272)

Комментарий исходника

```
Sets the delegate used for IsServerForOnlineSubsystems
```

<a id="sym-1223623"></a>

## FAppTime::TRelaxedAtomic::TRelaxedAtomic

Source/Runtime/Core/Public/Misc/AppTime.h, строка 31 · prototype

```
FAppTime::TRelaxedAtomic::TRelaxedAtomic()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223624"></a>

## FAppTime::TRelaxedAtomic::TRelaxedAtomic

Source/Runtime/Core/Public/Misc/AppTime.h, строка 33 · function

```
FAppTime::TRelaxedAtomic::TRelaxedAtomic(TRelaxedAtomic const & Other)
```

AST · строки 33–36

```
35 Записывает в (*this) значение Other.Value
```

<a id="sym-1223625"></a>

## FAppTime::TRelaxedAtomic::TRelaxedAtomic

Source/Runtime/Core/Public/Misc/AppTime.h, строка 38 · function

```
FAppTime::TRelaxedAtomic::TRelaxedAtomic(TValue InValue)
```

AST · строки 38–41

```
40 Записывает в (*this) значение InValue
```

<a id="sym-1223626"></a>

## FAppTime::TRelaxedAtomic::operator =

Source/Runtime/Core/Public/Misc/AppTime.h, строка 43 · function

```
TRelaxedAtomic & FAppTime::TRelaxedAtomic::operator =(TValue InValue)
```

Границы Ctags · строки 43–47

```
45 Вызывает Value.store(InValue, std::memory_order_relaxed)
46 Возвращает *this
```

<a id="sym-1223627"></a>

## FAppTime::TRelaxedAtomic::operator =

Source/Runtime/Core/Public/Misc/AppTime.h, строка 49 · function

```
TRelaxedAtomic & FAppTime::TRelaxedAtomic::operator =(TRelaxedAtomic const & RHS)
```

Границы Ctags · строки 49–54

```
51 Объявляет — TValue LoadedValue = RHS;
52 Записывает в (*this) значение LoadedValue
53 Возвращает *this
```

<a id="sym-1223628"></a>

## FAppTime::TRelaxedAtomic::operator TValue

Source/Runtime/Core/Public/Misc/AppTime.h, строка 56 · function

```
FAppTime::TRelaxedAtomic::operator TValue() const
```

Возвращает результат Value.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает Value.load(std::memory_order_relaxed)
```

<a id="sym-1223629"></a>

## FAppTime::Get

Source/Runtime/Core/Public/Misc/AppTime.h, строка 104 · prototype

```
const FAppTime & FAppTime::Get()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198293)

Комментарий исходника

```

Returns the FAppTime value for the current thread's time context. May be called by the game thread, or decendent TaskGraph tasks of the game thread.
Calling this function from any other context will result in an ensure failure. This is because the game thread is the authority on the FAppTime value,
and this value is pipelined through the TaskGraph so that decendent tasks receive the correct time value for the frame they belong to.
Reading the FAppTime value outside of these contexts is a data race with the game thread.
```

<a id="sym-1223630"></a>

## FAppTime::Get_UnsafeNoCheck

Source/Runtime/Core/Public/Misc/AppTime.h, строка 112 · prototype

```
const FAppTime & FAppTime::Get_UnsafeNoCheck()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198294)

<a id="sym-1223631"></a>

## FAppTime::Set

Source/Runtime/Core/Public/Misc/AppTime.h, строка 115 · prototype

```
void FAppTime::Set(const FAppTime & NewValue)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198295)

Комментарий исходника

```
Sets the new FAppTime value. May only be called from the game thread.
```

<a id="sym-1223632"></a>

## FAppTime::SetFixedDeltaTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 121 · function

```
void FAppTime::SetFixedDeltaTime(double Seconds)
```

AST · строки 121–126

```
123 Объявляет — FAppTime Time = Get();
124 Записывает в Time.FixedDeltaTime значение Seconds
125 Вызывает Set(Time)
```

<a id="sym-1223633"></a>

## FAppTime::SetUseFixedTimeStep

Source/Runtime/Core/Public/Misc/AppTime.h, строка 128 · function

```
void FAppTime::SetUseFixedTimeStep(bool bVal)
```

AST · строки 128–135

```
130 Ветка препроцессора — #if WITH_FIXED_TIME_STEP_SUPPORT
131   Объявляет — FAppTime Time = Get();
132   Записывает в Time.bUseFixedTimeStep значение bVal
133   Вызывает Set(Time)
```

<a id="sym-1223634"></a>

## FAppTime::SetCurrentTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 137 · function

```
void FAppTime::SetCurrentTime(double Seconds)
```

AST · строки 137–142

```
139 Объявляет — FAppTime Time = Get();
140 Записывает в Time.CurrentTime значение Seconds
141 Вызывает Set(Time)
```

<a id="sym-1223635"></a>

## FAppTime::UpdateLastTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 144 · function

```
void FAppTime::UpdateLastTime()
```

AST · строки 144–149

```
146 Объявляет — FAppTime Time = Get();
147 Записывает в Time.LastTime значение Time.CurrentTime
148 Вызывает Set(Time)
```

<a id="sym-1223636"></a>

## FAppTime::SetDeltaTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 151 · function

```
void FAppTime::SetDeltaTime(double Seconds)
```

AST · строки 151–156

```
153 Объявляет — FAppTime Time = Get();
154 Записывает в Time.DeltaTime значение Seconds
155 Вызывает Set(Time)
```

<a id="sym-1223637"></a>

## FAppTime::SetIdleTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 158 · function

```
void FAppTime::SetIdleTime(double Seconds)
```

AST · строки 158–163

```
160 Объявляет — FAppTime Time = Get();
161 Записывает в Time.IdleTime значение Seconds
162 Вызывает Set(Time)
```

<a id="sym-1223638"></a>

## FAppTime::SetGameTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 165 · function

```
void FAppTime::SetGameTime(double Seconds)
```

AST · строки 165–170

```
167 Объявляет — FAppTime Time = Get();
168 Записывает в Time.GameTime значение Seconds
169 Вызывает Set(Time)
```

<a id="sym-1223639"></a>

## FAppTime::SetIdleTimeOvershoot

Source/Runtime/Core/Public/Misc/AppTime.h, строка 172 · function

```
void FAppTime::SetIdleTimeOvershoot(double Seconds)
```

AST · строки 172–177

```
174 Объявляет — FAppTime Time = Get();
175 Записывает в Time.IdleTimeOvershoot значение Seconds
176 Вызывает Set(Time)
```

<a id="sym-1223640"></a>

## FAppTime::SetCurrentFrameTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 179 · function

```
void FAppTime::SetCurrentFrameTime(FQualifiedFrameTime InFrameTime)
```

AST · строки 179–184

```
181 Объявляет — FAppTime Time = Get();
182 Записывает в Time.CurrentFrameTime значение InFrameTime
183 Вызывает Set(Time)
```

<a id="sym-1223641"></a>

## FAppTime::InvalidateCurrentFrameTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 186 · function

```
void FAppTime::InvalidateCurrentFrameTime()
```

AST · строки 186–191

```
188 Объявляет — FAppTime Time = Get();
189 Вызывает Time.CurrentFrameTime.Reset()
190 Вызывает Set(Time)
```

<a id="sym-1223642"></a>

## FAppTime::GetApproximateCurrentTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 201 · function

```
double FAppTime::GetApproximateCurrentTime()
```

AST · строки 201–201

```
201 Возвращает GameThreadInstance.CurrentTime
```

<a id="sym-1223643"></a>

## FAppTime::GetFixedDeltaTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 209 · function

```
double FAppTime::GetFixedDeltaTime()
```

AST · строки 209–209

```
209 Возвращает Get().FixedDeltaTime
```

<a id="sym-1223644"></a>

## FAppTime::UseFixedTimeStep

Source/Runtime/Core/Public/Misc/AppTime.h, строка 212 · function

```
bool FAppTime::UseFixedTimeStep()
```

AST · строки 212–212

```
212 Возвращает Get().bUseFixedTimeStep
```

<a id="sym-1223645"></a>

## FAppTime::GetCurrentTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 215 · function

```
double FAppTime::GetCurrentTime()
```

AST · строки 215–215

```
215 Возвращает Get().CurrentTime
```

<a id="sym-1223646"></a>

## FAppTime::GetLastTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 218 · function

```
double FAppTime::GetLastTime()
```

AST · строки 218–218

```
218 Возвращает Get().LastTime
```

<a id="sym-1223647"></a>

## FAppTime::GetDeltaTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 221 · function

```
double FAppTime::GetDeltaTime()
```

AST · строки 221–221

```
221 Возвращает Get().DeltaTime
```

<a id="sym-1223648"></a>

## FAppTime::GetIdleTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 224 · function

```
double FAppTime::GetIdleTime()
```

AST · строки 224–224

```
224 Возвращает Get().IdleTime
```

<a id="sym-1223649"></a>

## FAppTime::GetGameTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 227 · function

```
double FAppTime::GetGameTime()
```

AST · строки 227–227

```
227 Возвращает Get().GameTime
```

<a id="sym-1223650"></a>

## FAppTime::GetIdleTimeOvershoot

Source/Runtime/Core/Public/Misc/AppTime.h, строка 230 · function

```
double FAppTime::GetIdleTimeOvershoot()
```

AST · строки 230–230

```
230 Возвращает Get().IdleTimeOvershoot
```

<a id="sym-1223651"></a>

## FAppTime::GetCurrentFrameTime

Source/Runtime/Core/Public/Misc/AppTime.h, строка 237 · function

```
TOptional<FQualifiedFrameTime> FAppTime::GetCurrentFrameTime()
```

AST · строки 237–240

```
239 Возвращает Get().CurrentFrameTime
```

<a id="sym-1223652"></a>

## FAppTime::GetTimecode

Source/Runtime/Core/Public/Misc/AppTime.h, строка 246 · function

```
FTimecode FAppTime::GetTimecode()
```

AST · строки 246–256

```
248 Объявляет — TOptional<FQualifiedFrameTime> CurrentFrameTime = GetCurrentFrameTime();
250 Если (CurrentFrameTime.IsSet())
252   Возвращает CurrentFrameTime->ToTimecode()
255 Возвращает FTimecode()
```

<a id="sym-1223653"></a>

## FAppTime::GetTimecodeFrameRate

Source/Runtime/Core/Public/Misc/AppTime.h, строка 259 · function

```
FFrameRate FAppTime::GetTimecodeFrameRate()
```

AST · строки 259–269

```
261 Объявляет — TOptional<FQualifiedFrameTime> CurrentFrameTime = GetCurrentFrameTime();
263 Если (CurrentFrameTime.IsSet())
265   Возвращает CurrentFrameTime->Rate
268 Возвращает FFrameRate()
```

<a id="sym-1223654"></a>

## FAppTime::Fork

Source/Runtime/Core/Public/Misc/AppTime.h, строка 275 · prototype

```
TSharedPtr<const FAppTime> FAppTime::Fork()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198291)

<a id="sym-1223655"></a>

## FAppTime::Restore

Source/Runtime/Core/Public/Misc/AppTime.h, строка 276 · prototype

```
void FAppTime::Restore(TSharedPtr<const FAppTime> && Ptr)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198292)

<a id="sym-1223656"></a>

## FArchiveMD5::FArchiveMD5

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 19 · function

```
FArchiveMD5::FArchiveMD5()
```

AST · строки 19–24

```
21 Вызывает SetIsLoading(false)
22 Вызывает SetIsSaving(true)
23 Вызывает SetIsPersistent(false)
```

<a id="sym-1223657"></a>

## FArchiveMD5::GetArchiveName

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 26 · prototype

```
FString FArchiveMD5::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198296)

<a id="sym-1223658"></a>

## FArchiveMD5::Serialize

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 28 · function

```
void FArchiveMD5::Serialize(void * Data,int64 Num)
```

AST · строки 28–31

```
30 Вызывает MD5.Update((uint8*)Data, Num)
```

<a id="sym-1223659"></a>

## FArchiveMD5::operator <<

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 35 · function

```
FArchive & FArchiveMD5::operator <<(class FName & Value)
```

Границы Ctags · строки 35–40

```
37 Объявляет — FString NameAsString = Value.ToString();
38 Операция — *this << NameAsString
39 Возвращает *this
```

<a id="sym-1223660"></a>

## FArchiveMD5::operator <<

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 42 · function

```
FArchive & FArchiveMD5::operator <<(class UObject * & Value)
```

Границы Ctags · строки 42–46

```
44 Вызывает check(0)
45 Возвращает *this
```

<a id="sym-1223661"></a>

## FArchiveMD5::Reset

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 48 · function

```
void FArchiveMD5::Reset()
```

AST · строки 48–52

```
50 Вызывает FArchive::Reset()
51 Записывает в MD5 значение FMD5()
```

<a id="sym-1223662"></a>

## FArchiveMD5::GetHash

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 54 · function

```
void FArchiveMD5::GetHash(FMD5Hash & Hash)
```

Передаёт управление Hash.Set с аргументами MD5. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Hash.Set(MD5)
```

<a id="sym-1223663"></a>

## FArchiveMD5::GetGuidFromHash

Source/Runtime/Core/Public/Misc/ArchiveMD5.h, строка 59 · function

```
FGuid FArchiveMD5::GetGuidFromHash()
```

AST · строки 59–64

```
61 Объявляет — FMD5Hash MD5Hash;
62 Вызывает GetHash(MD5Hash)
63 Возвращает MD5HashToGuid(MD5Hash)
```

<a id="sym-1223664"></a>

## FAsciiSet::FAsciiSet

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 33 · function

```
FAsciiSet::FAsciiSet(const CharType (& Chars)[N])
```

AST · строки 33–35

```
34 Инициализирует — : FAsciiSet(StringToBitset(Chars))
35 Пустое тело функции.
```

<a id="sym-1223665"></a>

## FAsciiSet::Contains

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 39 · function

```
bool FAsciiSet::Contains(CharType Char) const
```

AST · строки 39–42

```
41 Возвращает !!TestImpl(TChar<CharType>::ToUnsigned(Char))
```

<a id="sym-1223666"></a>

## FAsciiSet::Test

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 46 · function

```
uint64 FAsciiSet::Test(CharType Char) const
```

AST · строки 46–49

```
48 Возвращает TestImpl(TChar<CharType>::ToUnsigned(Char))
```

<a id="sym-1223667"></a>

## FAsciiSet::operator +

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 52 · function

```
FAsciiSet FAsciiSet::operator +(char Char) const
```

AST · строки 52–57

```
54 Объявляет — InitData Bitset = { LoMask, HiMask };
55 Вызывает SetImpl(Bitset, TChar<char>::ToUnsigned(Char))
56 Возвращает FAsciiSet(Bitset)
```

<a id="sym-1223668"></a>

## FAsciiSet::operator |

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 60 · function

```
FAsciiSet FAsciiSet::operator |(FAsciiSet OtherSet) const
```

Возвращает результат FAsciiSet с аргументами LoMask | OtherSet.LoMask, HiMask | OtherSet.HiMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FAsciiSet(LoMask | OtherSet.LoMask, HiMask | OtherSet.HiMask)
```

<a id="sym-1223669"></a>

## FAsciiSet::operator &

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 66 · function

```
FAsciiSet FAsciiSet::operator &(FAsciiSet OtherSet) const
```

Возвращает результат FAsciiSet с аргументами LoMask & OtherSet.LoMask, HiMask & OtherSet.HiMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FAsciiSet(LoMask & OtherSet.LoMask, HiMask & OtherSet.HiMask)
```

<a id="sym-1223670"></a>

## FAsciiSet::operator ~

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 72 · function

```
FAsciiSet FAsciiSet::operator ~() const
```

Возвращает результат FAsciiSet с аргументами ~LoMask, ~HiMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FAsciiSet(~LoMask, ~HiMask)
```

<a id="sym-1223671"></a>

## FAsciiSet::FindFirstOrEnd

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 81 · function

```
const CharType * FAsciiSet::FindFirstOrEnd(const CharType * Str,FAsciiSet Set)
```

AST · строки 81–86

```
83 Цикл — for (FAsciiSet SetOrNil(Set.LoMask | NilMask, Set.HiMask); !SetOrNil.Test(*Str); ++Str)
83   Операция — ;
85 Возвращает Str
```

<a id="sym-1223672"></a>

## FAsciiSet::FindLastOrEnd

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 90 · function

```
const CharType * FAsciiSet::FindLastOrEnd(const CharType * Str,FAsciiSet Set)
```

AST · строки 90–100

```
92 Объявляет — const CharType* Last = FindFirstOrEnd(Str, Set);
94 Цикл — for (const CharType* It = Last; *It; It = FindFirstOrEnd(It + 1, Set))
96   Записывает в Last значение It
99 Возвращает Last
```

<a id="sym-1223673"></a>

## FAsciiSet::Skip

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 104 · function

```
const CharType * FAsciiSet::Skip(const CharType * Str,FAsciiSet Set)
```

AST · строки 104–112

```
106 Цикл с условием — while (Set.Contains(*Str))
108   Операция — ++Str
111 Возвращает Str
```

<a id="sym-1223674"></a>

## FAsciiSet::HasAny

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 116 · function

```
bool FAsciiSet::HasAny(const CharType * Str,FAsciiSet Set)
```

AST · строки 116–119

```
118 Возвращает *FindFirstOrEnd(Str, Set) != '\0'
```

<a id="sym-1223675"></a>

## FAsciiSet::HasNone

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 123 · function

```
bool FAsciiSet::HasNone(const CharType * Str,FAsciiSet Set)
```

AST · строки 123–126

```
125 Возвращает *FindFirstOrEnd(Str, Set) == '\0'
```

<a id="sym-1223676"></a>

## FAsciiSet::HasOnly

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 130 · function

```
bool FAsciiSet::HasOnly(const CharType * Str,FAsciiSet Set)
```

AST · строки 130–133

```
132 Возвращает *Skip(Str, Set) == '\0'
```

<a id="sym-1223677"></a>

## FAsciiSet::FindPrefixWith

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 139 · function

```
StringType FAsciiSet::FindPrefixWith(const StringType & Str,FAsciiSet Set)
```

AST · строки 139–142

```
141 Возвращает Scan<EDir::Forward, EInclude::Members, EKeep::Head>(Str, Set)
```

<a id="sym-1223678"></a>

## FAsciiSet::FindPrefixWithout

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 146 · function

```
StringType FAsciiSet::FindPrefixWithout(const StringType & Str,FAsciiSet Set)
```

AST · строки 146–149

```
148 Возвращает Scan<EDir::Forward, EInclude::NonMembers, EKeep::Head>(Str, Set)
```

<a id="sym-1223679"></a>

## FAsciiSet::TrimPrefixWith

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 153 · function

```
StringType FAsciiSet::TrimPrefixWith(const StringType & Str,FAsciiSet Set)
```

AST · строки 153–156

```
155 Возвращает Scan<EDir::Forward, EInclude::Members, EKeep::Tail>(Str, Set)
```

<a id="sym-1223680"></a>

## FAsciiSet::TrimPrefixWithout

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 160 · function

```
StringType FAsciiSet::TrimPrefixWithout(const StringType & Str,FAsciiSet Set)
```

AST · строки 160–163

```
162 Возвращает Scan<EDir::Forward, EInclude::NonMembers, EKeep::Tail>(Str, Set)
```

<a id="sym-1223681"></a>

## FAsciiSet::FindSuffixWith

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 167 · function

```
StringType FAsciiSet::FindSuffixWith(const StringType & Str,FAsciiSet Set)
```

AST · строки 167–170

```
169 Возвращает Scan<EDir::Reverse, EInclude::Members, EKeep::Tail>(Str, Set)
```

<a id="sym-1223682"></a>

## FAsciiSet::FindSuffixWithout

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 174 · function

```
StringType FAsciiSet::FindSuffixWithout(const StringType & Str,FAsciiSet Set)
```

AST · строки 174–177

```
176 Возвращает Scan<EDir::Reverse, EInclude::NonMembers, EKeep::Tail>(Str, Set)
```

<a id="sym-1223683"></a>

## FAsciiSet::TrimSuffixWith

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 181 · function

```
StringType FAsciiSet::TrimSuffixWith(const StringType & Str,FAsciiSet Set)
```

AST · строки 181–184

```
183 Возвращает Scan<EDir::Reverse, EInclude::Members, EKeep::Head>(Str, Set)
```

<a id="sym-1223684"></a>

## FAsciiSet::TrimSuffixWithout

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 188 · function

```
StringType FAsciiSet::TrimSuffixWithout(const StringType & Str,FAsciiSet Set)
```

AST · строки 188–191

```
190 Возвращает Scan<EDir::Reverse, EInclude::NonMembers, EKeep::Head>(Str, Set)
```

<a id="sym-1223685"></a>

## FAsciiSet::HasAny

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 195 · function

```
bool FAsciiSet::HasAny(const StringType & Str,FAsciiSet Set)
```

AST · строки 195–198

```
197 Возвращает !HasNone(Str, Set)
```

<a id="sym-1223686"></a>

## FAsciiSet::HasNone

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 202 · function

```
bool FAsciiSet::HasNone(const StringType & Str,FAsciiSet Set)
```

AST · строки 202–210

```
204 Объявляет — uint64 Match = 0;
205 Перебор — for (auto Char : Str)
207   Обновляет Match операцией |= с Set.Test(Char)
209 Возвращает Match == 0
```

<a id="sym-1223687"></a>

## FAsciiSet::HasOnly

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 214 · function

```
bool FAsciiSet::HasOnly(const StringType & Str,FAsciiSet Set)
```

AST · строки 214–218

```
216 Объявляет — auto End = GetData(Str) + GetNum(Str);
217 Возвращает FindFirst<EInclude::Members>(Set, GetData(Str), End) == End
```

<a id="sym-1223688"></a>

## FAsciiSet::FindFirst

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 226 · function

```
const CharType * FAsciiSet::FindFirst(FAsciiSet Set,const CharType * It,const CharType * End)
```

AST · строки 226–230

```
228 Цикл — for (; It != End && (Include == EInclude::Members) == !!Set.Test(*It); ++It)
228   Операция — ;
229 Возвращает It
```

<a id="sym-1223689"></a>

## FAsciiSet::FindLast

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 233 · function

```
const CharType * FAsciiSet::FindLast(FAsciiSet Set,const CharType * It,const CharType * End)
```

AST · строки 233–237

```
235 Цикл — for (; It != End && (Include == EInclude::Members) == !!Set.Test(*It); --It)
235   Операция — ;
236 Возвращает It
```

<a id="sym-1223690"></a>

## FAsciiSet::Scan

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 240 · function

```
StringType FAsciiSet::Scan(const StringType & Str,FAsciiSet Set)
```

AST · строки 240–249

```
242 Объявляет — auto Begin = GetData(Str);
243 Объявляет — auto End = Begin + GetNum(Str);
244 Объявляет — auto It = Dir == EDir::Forward ? FindFirst<Include>(Set, Begin, End) : FindLast<Include>(Set, End - 1, Begin - 1) + 1;
247 Возвращает Keep == EKeep::Head ? StringType(Begin, static_cast<int32>(It - Begin)) : StringType(It, static_cast<int32>(End - It))
```

<a id="sym-1223691"></a>

## FAsciiSet::SetImpl

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 255 · function

```
void FAsciiSet::SetImpl(InitData & Bitset,uint32 Char)
```

AST · строки 255–263

```
257 Объявляет — uint64 IsLo = uint64(0) - (Char >> 6 == 0);
258 Объявляет — uint64 IsHi = uint64(0) - (Char >> 6 == 1);
259 Объявляет — uint64 Bit = uint64(1) << uint8(Char & 0x3f);
261 Обновляет Bitset.Lo операцией |= с Bit & IsLo
262 Обновляет Bitset.Hi операцией |= с Bit & IsHi
```

<a id="sym-1223692"></a>

## FAsciiSet::TestImpl

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 265 · function

```
uint64 FAsciiSet::TestImpl(uint32 Char) const
```

AST · строки 265–272

```
267 Объявляет — uint64 IsLo = uint64(0) - (Char >> 6 == 0);
268 Объявляет — uint64 IsHi = uint64(0) - (Char >> 6 == 1);
269 Объявляет — uint64 Bit = uint64(1) << (Char & 0x3f);
271 Возвращает (Bit & IsLo & LoMask) | (Bit & IsHi & HiMask)
```

<a id="sym-1223693"></a>

## FAsciiSet::StringToBitset

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 275 · function

```
InitData FAsciiSet::StringToBitset(const CharType (& Chars)[N])
```

AST · строки 275–284

```
277 Объявляет — InitData Bitset = { 0, 0 };
278 Цикл — for (int I = 0; I < N - 1; ++I)
280   Вызывает SetImpl(Bitset, TChar<CharType>::ToUnsigned(Chars[I]))
283 Возвращает Bitset
```

<a id="sym-1223694"></a>

## FAsciiSet::FAsciiSet

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 286 · function

```
FAsciiSet::FAsciiSet(InitData Bitset)
```

AST · строки 286–288

```
287 Инициализирует — : LoMask(Bitset.Lo), HiMask(Bitset.Hi)
288 Пустое тело функции.
```

<a id="sym-1223695"></a>

## FAsciiSet::FAsciiSet

Source/Runtime/Core/Public/Misc/AsciiSet.h, строка 290 · function

```
FAsciiSet::FAsciiSet(uint64 Lo,uint64 Hi)
```

AST · строки 290–292

```
291 Инициализирует — : LoMask(Lo), HiMask(Hi)
292 Пустое тело функции.
```

<a id="sym-1223696"></a>

## PrintScriptCallstack

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 44 · prototype

```
void PrintScriptCallstack()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198300)

Комментарий исходника

```
C Exposed function to print the callstack to ease debugging needs.  In an 
editor build you can call this in the Immediate Window by doing, {,,UnrealEditor-Core}::PrintScriptCallstack()
```

<a id="sym-1223697"></a>

## SetEnsureHandler

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 60 · prototype

```
TFunction<bool (const FEnsureHandlerArgs & Args)> SetEnsureHandler(TFunction<bool (const FEnsureHandlerArgs & Args)> EnsureHandler)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198323)

Комментарий исходника

```
Sets the thead_local ensure handler callback
returning true skips the regular ensure handling logic
returns the previous handler which maybe nullptr
```

<a id="sym-1223698"></a>

## GetEnsureHandler

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 61 · prototype

```
TFunction<bool (const FEnsureHandlerArgs & Args)> GetEnsureHandler()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198324)

<a id="sym-1223699"></a>

## FDebug::AssertFailed

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 71 · prototype

```
void VARARGS FDebug::AssertFailed(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format=TEXT (""),...)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198329)

Комментарий исходника

```
Logs final assert message and exits the program.
```

<a id="sym-1223700"></a>

## FDebug::AssertFailedV

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 72 · prototype

```
void FDebug::AssertFailedV(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,va_list Args)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198330)

<a id="sym-1223701"></a>

## FDebug::ProcessFatalError

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 75 · prototype

```
void FDebug::ProcessFatalError(void * ProgramCounter)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198331)

Комментарий исходника

```
Triggers a fatal error, using the error formatted to GErrorHist via a previous call to FMsg
```

<a id="sym-1223702"></a>

## FDebug::HasAsserted

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 78 · prototype

```
bool FDebug::HasAsserted()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198317)

Комментарий исходника

```
returns true if an assert has occurred
```

<a id="sym-1223703"></a>

## FDebug::IsEnsuring

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 81 · prototype

```
bool FDebug::IsEnsuring()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198318)

Комментарий исходника

```
returns true if an ensure is currently in progress (e.g. the RenderThread is ensuring)
```

<a id="sym-1223704"></a>

## FDebug::GetNumEnsureFailures

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 84 · prototype

```
SIZE_T FDebug::GetNumEnsureFailures()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198319)

Комментарий исходника

```
returns the number of times an ensure has failed in this instance.
```

<a id="sym-1223705"></a>

## FDebug::DumpStackTraceToLog

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 87 · prototype

```
void FDebug::DumpStackTraceToLog(const ELogVerbosity::Type LogVerbosity)
```

Комментарий исходника

```
Dumps the stack trace into the log, meant to be used for debugging purposes.
```

<a id="sym-1223706"></a>

## FDebug::DumpStackTraceToLog

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 90 · prototype

```
void FDebug::DumpStackTraceToLog(const TCHAR * Heading,const ELogVerbosity::Type LogVerbosity)
```

Комментарий исходника

```
Dumps the stack trace into the log with a custom heading, meant to be used for debugging purposes.
```

<a id="sym-1223707"></a>

## FDebug::CheckVerifyFailedImpl

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 94 · prototype

```
bool VARARGS FDebug::CheckVerifyFailedImpl(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223708"></a>

## FDebug::CheckVerifyFailedImpl2

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 95 · prototype

```
bool VARARGS FDebug::CheckVerifyFailedImpl2(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223709"></a>

## FDebug::LogAssertFailedMessageImpl

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 97 · prototype

```
void VARARGS FDebug::LogAssertFailedMessageImpl(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1199.md#sym-1198325)

<a id="sym-1223710"></a>

## FDebug::LogAssertFailedMessageImplV

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 98 · prototype

```
void FDebug::LogAssertFailedMessageImplV(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Fmt,va_list Args)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198322)

<a id="sym-1223711"></a>

## FDebug::CheckVerifyFailedImpl2V

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 99 · prototype

```
bool FDebug::CheckVerifyFailedImpl2V(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,va_list Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223712"></a>

## FDebug::EnsureFailed

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 119 · prototype

```
void FDebug::EnsureFailed(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Msg)
```

Комментарий исходника

```
Called when an 'ensure' assertion fails; gathers stack data and generates and error report.

@param	Expr	Code expression ANSI string (#code)
@param	File	File name ANSI string (__FILE__)
@param	Line	Line number (__LINE__)
@param	Msg		Informative error message text
@param	NumStackFramesToIgnore	Number of stack frames to ignore in the ensure message

Don't change the name of this function, it's used to detect ensures by the crash reporter.
```

<a id="sym-1223713"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 122 · prototype

```
bool VARARGS FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * FormattedMsg,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1224.md#sym-1223715) · [строка 152](symbols-1224.md#sym-1223716)

<a id="sym-1223714"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 123 · prototype

```
bool FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * FormattedMsg,va_list Args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1224.md#sym-1223715) · [строка 152](symbols-1224.md#sym-1223716)

<a id="sym-1223715"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalse

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 142 · function

```
bool FDebug::OptionallyLogFormattedEnsureMessageReturningFalse(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const FmtType & FormattedMsg,Types...Args)
```

AST · строки 142–148

```
144 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
145 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to ensureMsgf");
147 Возвращает OptionallyLogFormattedEnsureMessageReturningFalseImpl(bLog, Expr, File, Line, ProgramCounter, (const TCHAR*)FormattedMsg, Args...)
```

<a id="sym-1223716"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalse

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 150 · function

```
bool FDebug::OptionallyLogFormattedEnsureMessageReturningFalse(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * FormattedMsg,va_list Args)
```

Возвращает результат OptionallyLogFormattedEnsureMessageReturningFalseImpl с аргументами bLog, Expr, File, Line, ProgramCounter, FormattedMsg, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает OptionallyLogFormattedEnsureMessageReturningFalseImpl(bLog, Expr, File, Line, ProgramCounter, FormattedMsg, Args)
```

<a id="sym-1223717"></a>

## FDebug::LogFormattedMessageWithCallstack

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 168 · prototype

```
void FDebug::LogFormattedMessageWithCallstack(const FName & LogName,const ANSICHAR * File,int32 Line,const TCHAR * Heading,const TCHAR * Message,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198320)

Комментарий исходника

```
Logs an a message to the provided log channel. If a callstack is included (detected by lines starting with 0x) if will be logged in the standard Unreal 
format of [Callstack] Address FunctionInfo [File]

@param	LogName		Log channel. If NAME_None then LowLevelOutputDebugStringf is used
@param	File		File name ANSI string (__FILE__)
@param	Line		Line number (__LINE__)
@param	Heading		Informative heading displayed above the message callstack
@param	Message		Multi-line message with a callstack
```

<a id="sym-1223718"></a>

## DispatchCheckVerify

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 200 · function

```
RetType UE_COLD UE_DEBUG_SECTION DispatchCheckVerify(InnerType && Inner,ArgTypes const &...Args)
```

Возвращает результат Inner с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Inner(Args...)
```

<a id="sym-1223719"></a>

## FRecursionScopeMarker::FRecursionScopeMarker

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 298 · function

```
FRecursionScopeMarker::FRecursionScopeMarker(uint16 & InCounter)
```

AST · строки 298–298

```
298 Инициализирует — : Counter( InCounter )
298 Операция — ++Counter
```

<a id="sym-1223720"></a>

## FRecursionScopeMarker::~FRecursionScopeMarker

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 299 · function

```
FRecursionScopeMarker::~FRecursionScopeMarker()
```

AST · строки 299–299

```
299 Операция — --Counter
```

<a id="sym-1223721"></a>

## UE::Assert::Private::FStaticEnsureRecord::FStaticEnsureRecord

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 382 · function

```
UE::Assert::Private::FStaticEnsureRecord::FStaticEnsureRecord(const TCHAR * InFormat,const ANSICHAR * InExpression,const ANSICHAR * InFile,int32 InLine,bool bInAlways)
```

AST · строки 382–394

```
388 Инициализирует — : Format(InFormat) , Expression(InExpression) , File(InFile) , Line(InLine) , bAlways(bInAlways)
393 Пустое тело функции.
```

<a id="sym-1223722"></a>

## UE::Assert::Private::CheckEnsureFailed

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 397 · prototype

```
bool UE_COLD UE_DEBUG_SECTION UE::Assert::Private::CheckEnsureFailed(bool bAlways,std::atomic<uint8> & bExecuted,const ANSICHAR * File,int32 Line,const ANSICHAR * Expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223723"></a>

## UE::Assert::Private::CheckEnsureFailed

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 398 · prototype

```
bool UE_COLD UE_DEBUG_SECTION UE::Assert::Private::CheckEnsureFailed(bool bAlways,const std::atomic<uint8> & bExecuted)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198341)

<a id="sym-1223724"></a>

## UE::Assert::Private::EnsureFailed

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 399 · prototype

```
bool UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::EnsureFailed(std::atomic<uint8> & bExecuted,const FStaticEnsureRecord * Ensure,...)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198343)

<a id="sym-1223725"></a>

## FileLineHashForEnsure

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 406 · function

```
UE_NODEBUG uint64 FileLineHashForEnsure(const char * Filename,uint32 Line)
```

AST · строки 406–415

```
409 Объявляет — uint32 Result = 5381;
410 Цикл с условием — while (char Ch = *Filename++)
412   Записывает в Result значение ((Result << 5) + Result) + Ch
414 Возвращает ((uint64)Result << 32) | (uint64)Line
```

<a id="sym-1223726"></a>

## UEAsserts_Private::GetMemberNameCheckedJunk

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 480 · prototype

```
bool UEAsserts_Private::GetMemberNameCheckedJunk(const T &)
```

Комментарий исходника

```
A junk function to allow us to use sizeof on a member variable which is potentially a bitfield
```

<a id="sym-1223727"></a>

## UEAsserts_Private::GetMemberNameCheckedJunk

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 482 · prototype

```
bool UEAsserts_Private::GetMemberNameCheckedJunk(const volatile T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223728"></a>

## UEAsserts_Private::GetMemberNameCheckedJunk

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 484 · prototype

```
bool UEAsserts_Private::GetMemberNameCheckedJunk(R (*)(Args...))
```

Реализация для этой записи пока не установлена.

<a id="sym-1223729"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 579 · prototype

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198334)

<a id="sym-1223730"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 580 · prototype

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const ANSICHAR * Format,...)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198335)

<a id="sym-1223731"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 581 · prototype

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const UTF8CHAR * Format,...)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198336)

<a id="sym-1223732"></a>

## LowLevelFatalErrorHandler

Source/Runtime/Core/Public/Misc/AssertionMacros.h, строка 586 · function

```
UE_REWRITE void LowLevelFatalErrorHandler(const ANSICHAR * File,int32 Line,const TCHAR * Format=TEXT (""),ArgTypes...Args)
```

Передаёт управление UE::Assert::Private::ProcessLowLevelFatalError с аргументами File, Line, Format, Args.... Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает UE::Assert::Private::ProcessLowLevelFatalError(File, Line, Format, Args...)
```

<a id="sym-1223733"></a>

## FAsyncNotificationStateData::FAsyncNotificationStateData

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 81 · function

```
FAsyncNotificationStateData::FAsyncNotificationStateData()
```

AST · строки 81–83

```
82 Инициализирует — : State(EAsyncTaskNotificationState::Pending)
83 Пустое тело функции.
```

<a id="sym-1223734"></a>

## FAsyncNotificationStateData::FAsyncNotificationStateData

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 85 · function

```
FAsyncNotificationStateData::FAsyncNotificationStateData(const FText & InTitleText,const FText & InProgressText,EAsyncTaskNotificationState InState)
```

AST · строки 85–89

```
86 Инициализирует — : State(InState) , TitleText(InTitleText) , ProgressText(InProgressText)
89 Пустое тело функции.
```

<a id="sym-1223735"></a>

## FAsyncTaskNotification::FAsyncTaskNotification

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 119 · prototype

```
FAsyncTaskNotification::FAsyncTaskNotification(const FAsyncTaskNotificationConfig & InConfig)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198344)

Комментарий исходника

```
Create an asynchronous task notification.
```

<a id="sym-1223736"></a>

## FAsyncTaskNotification::~FAsyncTaskNotification

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 124 · prototype

```
FAsyncTaskNotification::~FAsyncTaskNotification()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198345)

Комментарий исходника

```
Destroy the asynchronous task notification.
```

<a id="sym-1223737"></a>

## FAsyncTaskNotification::FAsyncTaskNotification

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 129 · prototype

```
FAsyncTaskNotification::FAsyncTaskNotification(const FAsyncTaskNotification &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1223738"></a>

## FAsyncTaskNotification::operator =

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 130 · prototype

```
FAsyncTaskNotification & FAsyncTaskNotification::operator =(const FAsyncTaskNotification &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1223739"></a>

## FAsyncTaskNotification::FAsyncTaskNotification

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 135 · prototype

```
FAsyncTaskNotification::FAsyncTaskNotification(FAsyncTaskNotification && InOther)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198346)

Комментарий исходника

```
Movable.
```

<a id="sym-1223740"></a>

## FAsyncTaskNotification::operator =

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 136 · prototype

```
FAsyncTaskNotification & FAsyncTaskNotification::operator =(FAsyncTaskNotification && InOther)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198347)

<a id="sym-1223741"></a>

## FAsyncTaskNotification::SetTitleText

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 141 · prototype

```
void FAsyncTaskNotification::SetTitleText(const FText & InTitleText,const bool bClearProgressText=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198348)

Комментарий исходника

```
Set the title text of this notification.
```

<a id="sym-1223742"></a>

## FAsyncTaskNotification::SetProgressText

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 146 · prototype

```
void FAsyncTaskNotification::SetProgressText(const FText & InProgressText)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198349)

Комментарий исходника

```
Set the progress text of this notification.
```

<a id="sym-1223743"></a>

## FAsyncTaskNotification::SetPromptText

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 151 · prototype

```
void FAsyncTaskNotification::SetPromptText(const FText & InPromptText)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198350)

Комментарий исходника

```
Set the prompt text of this notification, if needed.
```

<a id="sym-1223744"></a>

## FAsyncTaskNotification::SetHyperlink

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 156 · prototype

```
void FAsyncTaskNotification::SetHyperlink(const FSimpleDelegate & InHyperlink,const FText & InHyperlinkText=FText ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198351)

Комментарий исходника

```
Set the Hyperlink for this notification.
```

<a id="sym-1223745"></a>

## FAsyncTaskNotification::SetComplete

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 161 · prototype

```
void FAsyncTaskNotification::SetComplete(const bool bSuccess=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198352)

Комментарий исходника

```
Set the task as complete.
```

<a id="sym-1223746"></a>

## FAsyncTaskNotification::SetComplete

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 166 · prototype

```
void FAsyncTaskNotification::SetComplete(const FText & InTitleText,const FText & InProgressText,const bool bSuccess=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198353)

Комментарий исходника

```
Update the text and set the task as complete.
```

<a id="sym-1223747"></a>

## FAsyncTaskNotification::SetNotificationState

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 171 · prototype

```
void FAsyncTaskNotification::SetNotificationState(const FAsyncNotificationStateData & InState)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198354)

Комментарий исходника

```
Set the notification state. Provide finer control than SetComplete by setting every field of the state.
```

<a id="sym-1223748"></a>

## FAsyncTaskNotification::SetCanCancel

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 176 · prototype

```
void FAsyncTaskNotification::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198355)

Комментарий исходника

```
Set whether this task be canceled.
```

<a id="sym-1223749"></a>

## FAsyncTaskNotification::SetKeepOpenOnSuccess

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 181 · prototype

```
void FAsyncTaskNotification::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198356)

Комментарий исходника

```
Set whether to keep this notification open on success.
```

<a id="sym-1223750"></a>

## FAsyncTaskNotification::SetKeepOpenOnFailure

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 186 · prototype

```
void FAsyncTaskNotification::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198357)

Комментарий исходника

```
Set whether to keep this notification open on failure.
```

<a id="sym-1223751"></a>

## FAsyncTaskNotification::GetPromptAction

Source/Runtime/Core/Public/Misc/AsyncTaskNotification.h, строка 192 · prototype

```
EAsyncTaskNotificationPromptAction FAsyncTaskNotification::GetPromptAction() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198358)

Комментарий исходника

```
Return the notification prompt action.
The action resets to `None` when the notification state changes.
```

<a id="sym-1223752"></a>

## TAttribute::DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Misc/Attribute.h, строка 28 · prototype

```
TAttribute::DECLARE_DELEGATE_RetVal(ObjectType,FGetter)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (ObjectType,FGetter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1223753"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 32 · function

```
TAttribute::TAttribute()
```

AST · строки 32–37

```
33 Инициализирует — : Value() // NOTE: Potentially uninitialized for atomics!! , bIsSet(false) , Getter()
36 Пустое тело функции.
```

<a id="sym-1223754"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 45 · function

```
TAttribute::TAttribute(const OtherType & InInitialValue)
```

AST · строки 45–50

```
46 Инициализирует — : Value( static_cast<ObjectType>(InInitialValue) ) , bIsSet(true) , Getter()
49 Пустое тело функции.
```

<a id="sym-1223755"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 57 · function

```
TAttribute::TAttribute(ObjectType && InInitialValue)
```

AST · строки 57–62

```
58 Инициализирует — : Value(MoveTemp(InInitialValue)) , bIsSet(true) , Getter()
61 Пустое тело функции.
```

<a id="sym-1223756"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 73 · function

```
TAttribute::TAttribute(TSharedRef<SourceType> InUserObject,typename FGetter::template TConstMethodPtr<SourceType> InMethodPtr)
```

AST · строки 73–78

```
74 Инициализирует — : Value() , bIsSet(true) , Getter(FGetter::CreateSP(InUserObject, InMethodPtr))
77 Пустое тело функции.
```

<a id="sym-1223757"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 89 · function

```
TAttribute::TAttribute(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType> InMethodPtr)
```

AST · строки 89–94

```
90 Инициализирует — : Value() , bIsSet(true) , Getter(FGetter::CreateSP(InUserObject, InMethodPtr))
93 Пустое тело функции.
```

<a id="sym-1223758"></a>

## TAttribute::Create

Source/Runtime/Core/Public/Misc/Attribute.h, строка 101 · function

```
TAttribute TAttribute::Create(const FGetter & InGetter)
```

AST · строки 101–105

```
103 Объявляет — const bool bExplicitConstructor = true;
104 Возвращает TAttribute( InGetter, bExplicitConstructor )
```

<a id="sym-1223759"></a>

## TAttribute::Create

Source/Runtime/Core/Public/Misc/Attribute.h, строка 112 · function

```
TAttribute TAttribute::Create(FGetter && InGetter)
```

AST · строки 112–116

```
114 Объявляет — const bool bExplicitConstructor = true;
115 Возвращает TAttribute(MoveTemp(InGetter), bExplicitConstructor)
```

<a id="sym-1223760"></a>

## TAttribute::CreateStatic

Source/Runtime/Core/Public/Misc/Attribute.h, строка 126 · function

```
TAttribute TAttribute::CreateStatic(FuncPtrType && InFuncPtr,VarTypes...Vars)
```

AST · строки 126–130

```
128 Объявляет — const bool bExplicitConstructor = true;
129 Возвращает TAttribute(FGetter::CreateStatic(InFuncPtr, MoveTemp(Vars)...), bExplicitConstructor)
```

<a id="sym-1223761"></a>

## TAttribute::CreateRaw

Source/Runtime/Core/Public/Misc/Attribute.h, строка 136 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateRaw(const SourceType * InObject,ObjectType (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 136–139

```
138 Возвращает Create(FGetter::CreateRaw(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223762"></a>

## TAttribute::CreateSP

Source/Runtime/Core/Public/Misc/Attribute.h, строка 145 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateSP(const SourceType * InObject,ObjectType (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 145–148

```
147 Возвращает Create(FGetter::CreateSP(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223763"></a>

## TAttribute::CreateLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 155 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateLambda(LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 155–158

```
157 Возвращает Create(FGetter::CreateLambda(Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223764"></a>

## TAttribute::CreateSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 164 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateSPLambda(const TSharedRef<UserClass,Mode> & InUserObjectRef,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 164–167

```
166 Возвращает Create(FGetter::CreateSPLambda(InUserObjectRef, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223765"></a>

## TAttribute::CreateSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 169 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateSPLambda(UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 169–172

```
171 Возвращает Create(FGetter::CreateSPLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223766"></a>

## TAttribute::CreateWeakLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 178 · function

```
UE_FORCEINLINE_HINT TAttribute TAttribute::CreateWeakLambda(UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 178–181

```
180 Возвращает Create(FGetter::CreateWeakLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223767"></a>

## TAttribute::Create

Source/Runtime/Core/Public/Misc/Attribute.h, строка 192 · function

```
TAttribute<ObjectType> TAttribute::Create(SourceType * InUserObject,const FName & InFunctionName)
```

AST · строки 192–197

```
194 Объявляет — TAttribute< ObjectType > Attrib;
195 Вызывает Attrib.BindUFunction<SourceType>(InUserObject, InFunctionName)
196 Возвращает Attrib
```

<a id="sym-1223768"></a>

## TAttribute::Create

Source/Runtime/Core/Public/Misc/Attribute.h, строка 199 · function

```
UE_FORCEINLINE_HINT TAttribute<ObjectType> TAttribute::Create(TFunction<ObjectType (void)> && InLambda)
```

AST · строки 199–202

```
201 Возвращает Create(TAttribute< ObjectType >::FGetter::CreateLambda(MoveTemp(InLambda)))
```

<a id="sym-1223769"></a>

## TAttribute::Set

Source/Runtime/Core/Public/Misc/Attribute.h, строка 210 · function

```
void TAttribute::Set(const OtherType & InNewValue)
```

AST · строки 210–215

```
212 Вызывает Getter.Unbind()
213 Записывает в Value значение InNewValue
214 Записывает в bIsSet значение true
```

<a id="sym-1223770"></a>

## TAttribute::Set

Source/Runtime/Core/Public/Misc/Attribute.h, строка 222 · function

```
void TAttribute::Set(ObjectType && InNewValue)
```

AST · строки 222–227

```
224 Вызывает Getter.Unbind()
225 Записывает в Value значение MoveTemp(InNewValue)
226 Записывает в bIsSet значение true
```

<a id="sym-1223771"></a>

## TAttribute::IsSet

Source/Runtime/Core/Public/Misc/Attribute.h, строка 230 · function

```
bool TAttribute::IsSet() const
```

AST · строки 230–233

```
232 Возвращает bIsSet
```

<a id="sym-1223772"></a>

## TAttribute::Get

Source/Runtime/Core/Public/Misc/Attribute.h, строка 241 · function

```
const ObjectType & TAttribute::Get() const
```

Границы Ctags · строки 241–256

```
244 Если ( Getter.IsBound() )
251   Записывает в Value значение Getter.Execute()
255 Возвращает Value
```

<a id="sym-1223773"></a>

## TAttribute::Get

Source/Runtime/Core/Public/Misc/Attribute.h, строка 262 · function

```
const ObjectType & TAttribute::Get(const ObjectType & DefaultValue) const
```

Границы Ctags · строки 262–265

```
264 Возвращает bIsSet ? Get() : DefaultValue
```

<a id="sym-1223774"></a>

## TAttribute::Bind

Source/Runtime/Core/Public/Misc/Attribute.h, строка 274 · function

```
void TAttribute::Bind(const FGetter & InGetter)
```

AST · строки 274–278

```
276 Записывает в bIsSet значение true
277 Записывает в Getter значение InGetter
```

<a id="sym-1223775"></a>

## TAttribute::Bind

Source/Runtime/Core/Public/Misc/Attribute.h, строка 288 · function

```
void TAttribute::Bind(FGetter && InGetter)
```

AST · строки 288–292

```
290 Записывает в bIsSet значение true
291 Записывает в Getter значение MoveTemp(InGetter)
```

<a id="sym-1223776"></a>

## TAttribute::BindStatic

Source/Runtime/Core/Public/Misc/Attribute.h, строка 302 · function

```
void TAttribute::BindStatic(TIdentity_T<typename FGetter::template TFuncPtr<std::decay_t<VarTypes>...>> InFuncPtr,VarTypes &&...Vars)
```

AST · строки 302–306

```
304 Записывает в bIsSet значение true
305 Вызывает Getter.BindStatic( InFuncPtr, Forward<VarTypes>(Vars)... )
```

<a id="sym-1223777"></a>

## TAttribute::BindRaw

Source/Runtime/Core/Public/Misc/Attribute.h, строка 317 · function

```
void TAttribute::BindRaw(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType,std::decay_t<VarTypes>...> InMethodPtr,VarTypes &&...Vars)
```

AST · строки 317–321

```
319 Записывает в bIsSet значение true
320 Вызывает Getter.BindRaw( InUserObject, InMethodPtr, Forward<VarTypes>(Vars)... )
```

<a id="sym-1223778"></a>

## TAttribute::Bind

Source/Runtime/Core/Public/Misc/Attribute.h, строка 332 · function

```
void TAttribute::Bind(TSharedRef<SourceType> InUserObject,typename FGetter::template TConstMethodPtr<SourceType,std::decay_t<VarTypes>...> InMethodPtr,VarTypes &&...Vars)
```

AST · строки 332–336

```
334 Записывает в bIsSet значение true
335 Вызывает Getter.BindSP( InUserObject, InMethodPtr, Forward<VarTypes>(Vars)... )
```

<a id="sym-1223779"></a>

## TAttribute::Bind

Source/Runtime/Core/Public/Misc/Attribute.h, строка 347 · function

```
void TAttribute::Bind(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType,std::decay_t<VarTypes>...> InMethodPtr,VarTypes &&...Vars)
```

AST · строки 347–351

```
349 Записывает в bIsSet значение true
350 Вызывает Getter.BindSP( InUserObject, InMethodPtr, Forward<VarTypes>(Vars)... )
```

<a id="sym-1223780"></a>

## TAttribute::BindUObject

Source/Runtime/Core/Public/Misc/Attribute.h, строка 362 · function

```
void TAttribute::BindUObject(SourceType * InUserObject,typename FGetter::template TConstMethodPtr<SourceType,std::decay_t<VarTypes>...> InMethodPtr,VarTypes &&...Vars)
```

AST · строки 362–366

```
364 Записывает в bIsSet значение true
365 Вызывает Getter.BindUObject( InUserObject, InMethodPtr, Forward<VarTypes>(Vars)... )
```

<a id="sym-1223781"></a>

## TAttribute::BindUFunction

Source/Runtime/Core/Public/Misc/Attribute.h, строка 377 · function

```
void TAttribute::BindUFunction(SourceType * InUserObject,const FName & InFunctionName)
```

AST · строки 377–381

```
379 Записывает в bIsSet значение true
380 Вызывает Getter.BindUFunction(InUserObject, InFunctionName)
```

<a id="sym-1223782"></a>

## TAttribute::BindLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 388 · function

```
void TAttribute::BindLambda(LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 388–392

```
390 Записывает в bIsSet значение true
391 Вызывает Getter.BindLambda(Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...)
```

<a id="sym-1223783"></a>

## TAttribute::BindSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 399 · function

```
void TAttribute::BindSPLambda(const TSharedRef<UserClass,Mode> & InUserObjectRef,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 399–403

```
401 Записывает в bIsSet значение true
402 Вызывает Getter.BindSPLambda(InUserObjectRef, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...)
```

<a id="sym-1223784"></a>

## TAttribute::BindSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 405 · function

```
void TAttribute::BindSPLambda(const UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 405–409

```
407 Записывает в bIsSet значение true
408 Вызывает Getter.BindSPLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...)
```

<a id="sym-1223785"></a>

## TAttribute::BindWeakLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 416 · function

```
void TAttribute::BindWeakLambda(UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 416–420

```
418 Записывает в bIsSet значение true
419 Вызывает Getter.BindWeakLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...)
```

<a id="sym-1223786"></a>

## TAttribute::IsBound

Source/Runtime/Core/Public/Misc/Attribute.h, строка 427 · function

```
bool TAttribute::IsBound() const
```

Возвращает результат Getter.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает Getter.IsBound()
```

<a id="sym-1223787"></a>

## TAttribute::GetBinding

Source/Runtime/Core/Public/Misc/Attribute.h, строка 437 · function

```
const FGetter & TAttribute::GetBinding() const
```

Границы Ctags · строки 437–440

```
439 Возвращает Getter
```

<a id="sym-1223788"></a>

## TAttribute::Steal

Source/Runtime/Core/Public/Misc/Attribute.h, строка 447 · function

```
TVariant<ObjectType,FGetter> TAttribute::Steal()
```

AST · строки 447–459

```
449 Вызывает checkf(IsSet(), TEXT("It is an error to call Steal() on an unset TAttribute. Check IsSet() before calling Steal()."))
450 Записывает в bIsSet значение false
451 Если (IsBound())
453   Возвращает TVariant<ObjectType, FGetter>(TInPlaceType<FGetter>(), MoveTemp(Getter))
455 Иначе
457   Возвращает TVariant<ObjectType, FGetter>(TInPlaceType<ObjectType>(), MoveTemp(Value))
```

<a id="sym-1223789"></a>

## TAttribute::IdenticalTo

Source/Runtime/Core/Public/Misc/Attribute.h, строка 467 · function

```
bool TAttribute::IdenticalTo(const TAttribute & InOther) const
```

AST · строки 467–484

```
469 Объявляет — const bool bIsBound = IsBound();
471 Если ( bIsBound == InOther.IsBound() )
473   Если ( bIsBound )
475     Возвращает Getter.GetHandle() == InOther.Getter.GetHandle()
477   Иначе
479     Возвращает IsSet() == InOther.IsSet() && Value == InOther.Value
483 Возвращает false
```

<a id="sym-1223790"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 489 · function

```
TAttribute::TAttribute(const FGetter & InGetter,bool bExplicitConstructor)
```

AST · строки 489–493

```
490 Инициализирует — : Value() , bIsSet( true ) , Getter(InGetter)
493 Пустое тело функции.
```

<a id="sym-1223791"></a>

## TAttribute::TAttribute

Source/Runtime/Core/Public/Misc/Attribute.h, строка 496 · function

```
TAttribute::TAttribute(FGetter && InGetter,bool bExplicitConstructor)
```

AST · строки 496–500

```
497 Инициализирует — : Value() , bIsSet(true) , Getter(MoveTemp(InGetter))
500 Пустое тело функции.
```

<a id="sym-1223792"></a>

## MakeAttributeRaw

Source/Runtime/Core/Public/Misc/Attribute.h, строка 522 · function

```
UE_FORCEINLINE_HINT TAttribute<T> MakeAttributeRaw(const SourceType * InObject,T (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 522–525

```
524 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateRaw(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223793"></a>

## MakeAttributeSP

Source/Runtime/Core/Public/Misc/Attribute.h, строка 531 · function

```
UE_FORCEINLINE_HINT TAttribute<T> MakeAttributeSP(const SourceType * InObject,T (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 531–534

```
533 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateSP(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223794"></a>

## MakeAttributeSP

Source/Runtime/Core/Public/Misc/Attribute.h, строка 536 · function

```
UE_FORCEINLINE_HINT TAttribute<T> MakeAttributeSP(TSharedRef<SourceType> InObject,T (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 536–539

```
538 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateSP(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223795"></a>

## MakeAttributeUObject

Source/Runtime/Core/Public/Misc/Attribute.h, строка 542 · function

```
UE_FORCEINLINE_HINT TAttribute<T> MakeAttributeUObject(const SourceType * InObject,T (SourceTypeOrBase::* InMethod)(PayloadTypes...)const,typename TDecay<PayloadTypes>::Type...InputPayload)
```

AST · строки 542–545

```
544 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateUObject(InObject, InMethod, MoveTemp(InputPayload)...))
```

<a id="sym-1223796"></a>

## MakeAttributeLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 552 · function

```
decltype(auto) MakeAttributeLambda(LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 552–557

```
554 Операция — typedef decltype(InCallable(DeclVal<PayloadTypes>()...)) T;
556 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateLambda(Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223797"></a>

## MakeAttributeSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 563 · function

```
decltype(auto) MakeAttributeSPLambda(const TSharedRef<UserClass,Mode> & InUserObjectRef,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 563–568

```
565 Операция — typedef decltype(InCallable(DeclVal<PayloadTypes>()...)) T;
567 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateSPLambda(InUserObjectRef, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223798"></a>

## MakeAttributeSPLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 570 · function

```
decltype(auto) MakeAttributeSPLambda(UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 570–575

```
572 Операция — typedef decltype(InCallable(DeclVal<PayloadTypes>()...)) T;
574 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateSPLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223799"></a>

## MakeAttributeWeakLambda

Source/Runtime/Core/Public/Misc/Attribute.h, строка 581 · function

```
decltype(auto) MakeAttributeWeakLambda(UserClass * InUserObject,LambdaType && InCallable,PayloadTypes &&...InputPayload)
```

AST · строки 581–586

```
583 Операция — typedef decltype(InCallable(DeclVal<PayloadTypes>()...)) T;
585 Возвращает TAttribute<T>::Create(TAttribute<T>::FGetter::CreateWeakLambda(InUserObject, Forward<LambdaType>(InCallable), Forward<PayloadTypes>(InputPayload)...))
```

<a id="sym-1223800"></a>

## StaticEnum

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 18 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1223801"></a>

## FAutomationEvent::FAutomationEvent

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 24 · function

```
FAutomationEvent::FAutomationEvent(EAutomationEventType InType,const FString & InMessage)
```

AST · строки 24–29

```
25 Инициализирует — : Type(InType) , Message(InMessage) , Context()
28 Пустое тело функции.
```

<a id="sym-1223802"></a>

## FAutomationEvent::FAutomationEvent

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 31 · function

```
FAutomationEvent::FAutomationEvent(EAutomationEventType InType,const FString & InMessage,const FString & InContext)
```

AST · строки 31–36

```
32 Инициализирует — : Type(InType) , Message(InMessage) , Context(InContext)
35 Пустое тело функции.
```

<a id="sym-1223803"></a>

## FAutomationExecutionEntry::FAutomationExecutionEntry

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 53 · function

```
FAutomationExecutionEntry::FAutomationExecutionEntry(FAutomationEvent InEvent)
```

AST · строки 53–59

```
54 Инициализирует — : Event(InEvent) , Filename() , LineNumber(-1) , Timestamp(FDateTime::UtcNow())
58 Пустое тело функции.
```

<a id="sym-1223804"></a>

## FAutomationExecutionEntry::FAutomationExecutionEntry

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 61 · function

```
FAutomationExecutionEntry::FAutomationExecutionEntry(FAutomationEvent InEvent,FString InFilename,int32 InLineNumber)
```

AST · строки 61–67

```
62 Инициализирует — : Event(InEvent) , Filename(InFilename) , LineNumber(InLineNumber) , Timestamp(FDateTime::UtcNow())
66 Пустое тело функции.
```

<a id="sym-1223805"></a>

## FAutomationExecutionEntry::ToString

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 69 · prototype

```
FString FAutomationExecutionEntry::ToString() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198438)

<a id="sym-1223806"></a>

## FAutomationExecutionEntry::ToStringFormattedEditorLog

Source/Runtime/Core/Public/Misc/AutomationEvent.h, строка 70 · prototype

```
FString FAutomationExecutionEntry::ToStringFormattedEditorLog() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198439)

<a id="sym-1223807"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 56 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLatentCommands,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1223808"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 57 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutomationTestFramework,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1223809"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 142 · prototype

```
ENUM_CLASS_FLAGS(EAutomationTestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1223810"></a>

## EAutomationTestFlags_GetTestFlagsMap

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 151 · prototype

```
const TMap<FString,EAutomationTestFlags> & EAutomationTestFlags_GetTestFlagsMap()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198368)

<a id="sym-1223811"></a>

## EAutomationExpectedMessageFlags::ToString

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 164 · function

```
const TCHAR * EAutomationExpectedMessageFlags::ToString(EAutomationExpectedMessageFlags::MatchType ThisType)
```

AST · строки 164–174

```
166 Выбор ветви — switch (ThisType)
168   Ветка Contains
169     Возвращает TEXT("Contains")
170   Ветка Exact
171     Возвращает TEXT("Exact")
173 Возвращает TEXT("Unknown")
```

<a id="sym-1223812"></a>

## FAutomationTelemetryData::FAutomationTelemetryData

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 186 · function

```
FAutomationTelemetryData::FAutomationTelemetryData(const FString & InDataPoint,double InMeasurement,const FString & InContext)
```

AST · строки 186–191

```
187 Инициализирует — :DataPoint(InDataPoint) , Measurement(InMeasurement) , Context(InContext)
190 Пустое тело функции.
```

<a id="sym-1223813"></a>

## FAutomationTestExecutionInfo::FAutomationTestExecutionInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 199 · function

```
FAutomationTestExecutionInfo::FAutomationTestExecutionInfo()
```

AST · строки 199–204

```
200 Инициализирует — : bSuccessful( false ) , Duration(0.0) , Errors(0) , Warnings(0)
204 Пустое тело функции.
```

<a id="sym-1223814"></a>

## FAutomationTestExecutionInfo::~FAutomationTestExecutionInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 207 · function

```
FAutomationTestExecutionInfo::~FAutomationTestExecutionInfo()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Clear()
```

<a id="sym-1223815"></a>

## FAutomationTestExecutionInfo::Clear

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 213 · prototype

```
void FAutomationTestExecutionInfo::Clear()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198440)

Комментарий исходника

```
Helper method to clear out the results from a previous execution
```

<a id="sym-1223816"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 215 · prototype

```
int32 FAutomationTestExecutionInfo::RemoveAllEvents(EAutomationEventType EventType)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198441)

<a id="sym-1223817"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 217 · prototype

```
int32 FAutomationTestExecutionInfo::RemoveAllEvents(TFunctionRef<bool (FAutomationEvent &)> FilterPredicate)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198443)

<a id="sym-1223818"></a>

## FAutomationTestExecutionInfo::GetEntries

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 220 · function

```
const TArray<FAutomationExecutionEntry> & FAutomationTestExecutionInfo::GetEntries() const
```

Границы Ctags · строки 220–220

```
220 Возвращает Entries
```

<a id="sym-1223819"></a>

## FAutomationTestExecutionInfo::AddEvent

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 222 · prototype

```
void FAutomationTestExecutionInfo::AddEvent(const FAutomationEvent & Event,int StackOffset=0,bool bCaptureStack=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198445)

<a id="sym-1223820"></a>

## FAutomationTestExecutionInfo::AddWarning

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 224 · prototype

```
void FAutomationTestExecutionInfo::AddWarning(const FString & WarningMessage)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198446)

<a id="sym-1223821"></a>

## FAutomationTestExecutionInfo::AddError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 225 · prototype

```
void FAutomationTestExecutionInfo::AddError(const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198447)

<a id="sym-1223822"></a>

## FAutomationTestExecutionInfo::GetWarningTotal

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 227 · function

```
int32 FAutomationTestExecutionInfo::GetWarningTotal() const
```

AST · строки 227–227

```
227 Возвращает Warnings
```

<a id="sym-1223823"></a>

## FAutomationTestExecutionInfo::GetErrorTotal

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 228 · function

```
int32 FAutomationTestExecutionInfo::GetErrorTotal() const
```

AST · строки 228–228

```
228 Возвращает Errors
```

<a id="sym-1223824"></a>

## FAutomationTestExecutionInfo::GetContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 230 · function

```
const FString & FAutomationTestExecutionInfo::GetContext() const
```

Границы Ctags · строки 230–234

```
232 Объявляет — static FString EmptyContext;
233 Возвращает ContextStack.Num() ? ContextStack.Top() : EmptyContext
```

<a id="sym-1223825"></a>

## FAutomationTestExecutionInfo::PushContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 236 · function

```
void FAutomationTestExecutionInfo::PushContext(const FString & Context)
```

Передаёт управление ContextStack.Push с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает ContextStack.Push(Context)
```

<a id="sym-1223826"></a>

## FAutomationTestExecutionInfo::PopContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 241 · function

```
void FAutomationTestExecutionInfo::PopContext()
```

AST · строки 241–247

```
243 Если ( ContextStack.Num() > 0 )
245   Вызывает ContextStack.Pop()
```

<a id="sym-1223827"></a>

## FAutomationTestInfo::FAutomationTestInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 282 · prototype

```
FAutomationTestInfo::FAutomationTestInfo()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223828"></a>

## FAutomationTestInfo::FAutomationTestInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 299 · function

```
FAutomationTestInfo::FAutomationTestInfo(const FString & InDisplayName,const FString & InFullTestPath,const FString & InTestName,const EAutomationTestFlags InTestFlags,const int32 InNumParticipantsRequired,const FString & InParameterName=FString (),const FString & InSourceFile=FString (),int32 InSourceFileLine=0,const FString & InAssetPath=FString (),const FString & InOpenCommand=FString (),const FString & InTestTags=FString ())
```

AST · строки 299–313

```
300 Инициализирует — : DisplayName( InDisplayName ) , FullTestPath( InFullTestPath ) , TestName( InTestName ) , TestTags( InTestTags ) , TestParameter( InParameterName ) , SourceFile( InSourceFile ) , SourceFileLine( InSourceFileLine ) , AssetPath( InAssetPath ) , OpenCommand( InOpenCommand ) , TestFlags( InTestFlags ) , NumParticipantsRequired( InNumParticipantsRequired ) , NumDevicesCurrentlyRunningTest( 0 )
312 Пустое тело функции.
```

<a id="sym-1223829"></a>

## FAutomationTestInfo::AddTestFlags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 322 · function

```
void FAutomationTestInfo::AddTestFlags(const EAutomationTestFlags InTestFlags)
```

AST · строки 322–325

```
324 Обновляет TestFlags операцией |= с InTestFlags
```

<a id="sym-1223830"></a>

## FAutomationTestInfo::GetDisplayName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 332 · function

```
const FString & FAutomationTestInfo::GetDisplayName() const
```

Границы Ctags · строки 332–335

```
334 Возвращает DisplayName
```

<a id="sym-1223831"></a>

## FAutomationTestInfo::GetFullTestPath

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 342 · function

```
const FString & FAutomationTestInfo::GetFullTestPath() const
```

Границы Ctags · строки 342–345

```
344 Возвращает FullTestPath
```

<a id="sym-1223832"></a>

## FAutomationTestInfo::GetTestName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 352 · function

```
FString FAutomationTestInfo::GetTestName() const
```

AST · строки 352–355

```
354 Возвращает TestName
```

<a id="sym-1223833"></a>

## FAutomationTestInfo::GetTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 362 · function

```
FString FAutomationTestInfo::GetTestTags() const
```

AST · строки 362–365

```
364 Возвращает TestTags
```

<a id="sym-1223834"></a>

## FAutomationTestInfo::GetTestParameter

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 372 · function

```
const FString FAutomationTestInfo::GetTestParameter() const
```

AST · строки 372–375

```
374 Возвращает TestParameter
```

<a id="sym-1223835"></a>

## FAutomationTestInfo::GetSourceFile

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 382 · function

```
const FString FAutomationTestInfo::GetSourceFile() const
```

AST · строки 382–385

```
384 Возвращает SourceFile
```

<a id="sym-1223836"></a>

## FAutomationTestInfo::GetSourceFileLine

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 392 · function

```
const int32 FAutomationTestInfo::GetSourceFileLine() const
```

AST · строки 392–395

```
394 Возвращает SourceFileLine
```

<a id="sym-1223837"></a>

## FAutomationTestInfo::GetAssetPath

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 402 · function

```
const FString FAutomationTestInfo::GetAssetPath() const
```

AST · строки 402–405

```
404 Возвращает AssetPath
```

<a id="sym-1223838"></a>

## FAutomationTestInfo::GetOpenCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 412 · function

```
const FString FAutomationTestInfo::GetOpenCommand() const
```

AST · строки 412–415

```
414 Возвращает OpenCommand
```

<a id="sym-1223839"></a>

## FAutomationTestInfo::GetTestFlags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 422 · function

```
const EAutomationTestFlags FAutomationTestInfo::GetTestFlags() const
```

AST · строки 422–425

```
424 Возвращает TestFlags
```

<a id="sym-1223840"></a>

## FAutomationTestInfo::ResetNumDevicesRunningTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 430 · function

```
void FAutomationTestInfo::ResetNumDevicesRunningTest()
```

Выполняет присваивание NumDevicesCurrentlyRunningTest из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–433

```
432 Записывает в NumDevicesCurrentlyRunningTest значение 0
```

<a id="sym-1223841"></a>

## FAutomationTestInfo::InformOfNewDeviceRunningTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 438 · function

```
void FAutomationTestInfo::InformOfNewDeviceRunningTest()
```

AST · строки 438–441

```
440 Операция — NumDevicesCurrentlyRunningTest++
```

<a id="sym-1223842"></a>

## FAutomationTestInfo::GetNumDevicesRunningTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 448 · function

```
const int FAutomationTestInfo::GetNumDevicesRunningTest() const
```

AST · строки 448–451

```
450 Возвращает NumDevicesCurrentlyRunningTest
```

<a id="sym-1223843"></a>

## FAutomationTestInfo::GetNumParticipantsRequired

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 458 · function

```
const int32 FAutomationTestInfo::GetNumParticipantsRequired() const
```

AST · строки 458–461

```
460 Возвращает NumParticipantsRequired
```

<a id="sym-1223844"></a>

## FAutomationTestInfo::SetDisplayName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 469 · function

```
void FAutomationTestInfo::SetDisplayName(const FString & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–472

```
471 Записывает в DisplayName значение InDisplayName
```

<a id="sym-1223845"></a>

## FAutomationTestInfo::SetNumParticipantsRequired

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 479 · function

```
void FAutomationTestInfo::SetNumParticipantsRequired(int32 NumRequired)
```

Выполняет присваивание NumParticipantsRequired из NumRequired. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 479–482

```
481 Записывает в NumParticipantsRequired значение NumRequired
```

<a id="sym-1223846"></a>

## IAutomationLatentCommand::~IAutomationLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 529 · prototype

```
IAutomationLatentCommand::~IAutomationLatentCommand()
```

Явное объявление · строки 529–529

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223847"></a>

## IAutomationLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 534 · prototype

```
bool IAutomationLatentCommand::Update()
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223848"></a>

## IAutomationLatentCommand::InternalUpdate

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 540 · function

```
bool IAutomationLatentCommand::InternalUpdate()
```

AST · строки 540–548

```
542 Если (StartTime == 0.0)
544   Записывает в StartTime значение FPlatformTime::Seconds()
547 Возвращает Update()
```

<a id="sym-1223849"></a>

## IAutomationLatentCommand::IAutomationLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 552 · function

```
IAutomationLatentCommand::IAutomationLatentCommand()
```

AST · строки 552–555

```
553 Инициализирует — : StartTime(0.0f)
554 Пустое тело функции.
```

<a id="sym-1223850"></a>

## IAutomationLatentCommand::GetCurrentRunTime

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 558 · function

```
double IAutomationLatentCommand::GetCurrentRunTime() const
```

AST · строки 558–566

```
560 Если (StartTime == 0.0)
562   Возвращает 0.0
565 Возвращает FPlatformTime::Seconds() - StartTime
```

<a id="sym-1223851"></a>

## FThreadedAutomationLatentCommand::~FThreadedAutomationLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 581 · prototype

```
FThreadedAutomationLatentCommand::~FThreadedAutomationLatentCommand()
```

Явное объявление · строки 581–581

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223852"></a>

## FThreadedAutomationLatentCommand::Update

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 583 · function

```
bool FThreadedAutomationLatentCommand::Update()
```

AST · строки 583–591

```
585 Если (!Future.IsValid())
587   Записывает в Future значение Async(EAsyncExecution::Thread, MoveTemp(Function))
590 Возвращает Future.IsReady()
```

<a id="sym-1223853"></a>

## FThreadedAutomationLatentCommand::FThreadedAutomationLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 593 · function

```
FThreadedAutomationLatentCommand::FThreadedAutomationLatentCommand(TUniqueFunction<void ()> InFunction)
```

AST · строки 593–595

```
594 Инициализирует — : Function(MoveTemp(InFunction))
595 Пустое тело функции.
```

<a id="sym-1223854"></a>

## IAutomationNetworkCommand::~IAutomationNetworkCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 614 · prototype

```
IAutomationNetworkCommand::~IAutomationNetworkCommand()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1223855"></a>

## IAutomationNetworkCommand::GetRoleIndex

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 621 · prototype

```
uint32 IAutomationNetworkCommand::GetRoleIndex() const
```

Явное объявление · строки 621–621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223856"></a>

## IAutomationNetworkCommand::Run

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 624 · prototype

```
void IAutomationNetworkCommand::Run()
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223857"></a>

## FAutomationExpectedMessage::FAutomationExpectedMessage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 651 · function

```
FAutomationExpectedMessage::FAutomationExpectedMessage(FString & InMessagePattern,ELogVerbosity::Type InVerbosity,EAutomationExpectedMessageFlags::MatchType InCompareType,int32 InExpectedNumberOfOccurrences=1,bool IsRegex=true)
```

AST · строки 651–662

```
652 Инициализирует — : MessagePatternString(InMessagePattern) , CompareType(InCompareType) , ExpectedNumberOfOccurrences(InExpectedNumberOfOccurrences) , ActualNumberOfOccurrences(0) , Verbosity(InVerbosity)
658 Если (IsRegex)
660   Записывает в MessagePatternRegex значение FRegexPattern((InCompareType == EAutomationExpectedMessageFlags::Exact) ? FString::Printf(TEXT("^%s$"), *InMessagePattern) : InMessagePattern, ERegexPatternFlags::CaseInsensitive)
```

<a id="sym-1223858"></a>

## FAutomationExpectedMessage::FAutomationExpectedMessage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 664 · function

```
FAutomationExpectedMessage::FAutomationExpectedMessage(FString & InMessagePattern,ELogVerbosity::Type InVerbosity,int32 InExpectedNumberOfOccurrences)
```

AST · строки 664–671

```
665 Инициализирует — : MessagePatternString(InMessagePattern) , MessagePatternRegex(FRegexPattern(InMessagePattern, ERegexPatternFlags::CaseInsensitive)) , CompareType(EAutomationExpectedMessageFlags::Contains) , ExpectedNumberOfOccurrences(InExpectedNumberOfOccurrences) , ActualNumberOfOccurrences(0) , Verbosity(InVerbosity)
671 Пустое тело функции.
```

<a id="sym-1223859"></a>

## FAutomationExpectedMessage::IsRegex

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 673 · function

```
bool FAutomationExpectedMessage::IsRegex() const
```

Возвращает результат MessagePatternRegex.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–676

```
675 Возвращает MessagePatternRegex.IsSet()
```

<a id="sym-1223860"></a>

## FAutomationExpectedMessage::IsExactCompareType

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 678 · function

```
bool FAutomationExpectedMessage::IsExactCompareType() const
```

Результат определяет оператор == для левого операнда CompareType и правого операнда EAutomationExpectedMessageFlags::Exact.

AST · строки 678–681

```
680 Возвращает CompareType == EAutomationExpectedMessageFlags::Exact
```

<a id="sym-1223861"></a>

## FAutomationExpectedMessage::Matches

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 688 · function

```
bool FAutomationExpectedMessage::Matches(const FString & Message)
```

AST · строки 688–702

```
690 Объявляет — bool HasMatch = false;
691 Если (IsRegex())
693   Объявляет — FRegexMatcher MessageMatcher(MessagePatternRegex.GetValue(), Message);
694   Записывает в HasMatch значение MessageMatcher.FindNext()
696 Иначе
698   Записывает в HasMatch значение Message.Contains(MessagePatternString) && (!IsExactCompareType() || Message.Len() == MessagePatternString.Len())
700 Обновляет ActualNumberOfOccurrences операцией += с HasMatch
701 Возвращает HasMatch
```

<a id="sym-1223862"></a>

## FAutomationExpectedMessage::operator ==

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 704 · function

```
bool FAutomationExpectedMessage::operator ==(const FAutomationExpectedMessage & Other) const
```

Результат определяет оператор == для левого операнда MessagePatternString и правого операнда Other.MessagePatternString.

AST · строки 704–707

```
706 Возвращает MessagePatternString == Other.MessagePatternString
```

<a id="sym-1223863"></a>

## FAutomationExpectedMessage::operator <

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 709 · function

```
bool FAutomationExpectedMessage::operator <(const FAutomationExpectedMessage & Other) const
```

Результат определяет оператор < для левого операнда MessagePatternString и правого операнда Other.MessagePatternString.

AST · строки 709–712

```
711 Возвращает MessagePatternString < Other.MessagePatternString
```

<a id="sym-1223864"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 716 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FAutomationExpectedMessage & Object)
```

Возвращает результат GetTypeHash с аргументами Object.MessagePatternString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–719

```
718 Возвращает GetTypeHash(Object.MessagePatternString)
```

<a id="sym-1223865"></a>

## FAutomationScreenshotData::FAutomationScreenshotData

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 780 · function

```
FAutomationScreenshotData::FAutomationScreenshotData()
```

AST · строки 780–810

```
781 Инициализирует — : Id() , Commit() , Width(0) , Height(0) , bIsStereo(false) , bIsSubstrate(false) , ResolutionQuality(1.0f) , ViewDistanceQuality(0) , AntiAliasingQuality(0) , ShadowQuality(0) , GlobalIlluminationQuality(0) , ReflectionQuality(0) , PostProcessQuality(0) , TextureQuality(0) , EffectsQuality(0) , FoliageQuality(0) , ShadingQuality(0) , bHasComparisonRules(false) , ToleranceRed(0) , ToleranceGreen(0) , ToleranceBlue(0) , ToleranceAlpha(0) , ToleranceMinBrightness(0) , ToleranceMaxBrightness(255) , MaximumLocalError(0.0f) , MaximumGlobalError(0.0f) , bIgnoreAntiAliasing(false) , bIgnoreColors(false)
809 Пустое тело функции.
```

<a id="sym-1223866"></a>

## FAutomationScreenshotCompareResults::FAutomationScreenshotCompareResults

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 827 · function

```
FAutomationScreenshotCompareResults::FAutomationScreenshotCompareResults()
```

AST · строки 827–833

```
828 Инициализирует — : UniqueId() , MaxLocalDifference(0.0) , GlobalDifference(0.0) , bWasNew(false) , bWasSimilar(false)
833 Пустое тело функции.
```

<a id="sym-1223867"></a>

## FAutomationScreenshotCompareResults::FAutomationScreenshotCompareResults

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 835 · function

```
FAutomationScreenshotCompareResults::FAutomationScreenshotCompareResults(FGuid InUniqueId,FString InErrorMessage,double InMaxLocalDifference,double InGlobalDifference,bool InWasNew,bool InWasSimilar,FString InIncomingFilePath,FString InReportComparisonFilePath,FString InReportApprovedFilePath,FString InReportIncomingFilePath,FString InScreenshotPath)
```

AST · строки 835–859

```
848 Инициализирует — : UniqueId(InUniqueId) , ErrorMessage(InErrorMessage) , MaxLocalDifference(InMaxLocalDifference) , GlobalDifference(InGlobalDifference) , bWasNew(InWasNew) , bWasSimilar(InWasSimilar) , IncomingFilePath(InIncomingFilePath) , ReportComparisonFilePath(InReportComparisonFilePath) , ReportApprovedFilePath(InReportApprovedFilePath) , ReportIncomingFilePath(InReportIncomingFilePath) , ScreenshotPath(InScreenshotPath)
859 Пустое тело функции.
```

<a id="sym-1223868"></a>

## FAutomationScreenshotCompareResults::ToAutomationEvent

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 861 · prototype

```
FAutomationEvent FAutomationScreenshotCompareResults::ToAutomationEvent() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198448)

<a id="sym-1223869"></a>

## FAutomationComparisonToleranceAmount::FAutomationComparisonToleranceAmount

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 876 · function

```
FAutomationComparisonToleranceAmount::FAutomationComparisonToleranceAmount()
```

AST · строки 876–884

```
877 Инициализирует — : Red(0) , Green(0) , Blue(0) , Alpha(0) , MinBrightness(0) , MaxBrightness(255)
883 Пустое тело функции.
```

<a id="sym-1223870"></a>

## FAutomationComparisonToleranceAmount::FAutomationComparisonToleranceAmount

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 886 · function

```
FAutomationComparisonToleranceAmount::FAutomationComparisonToleranceAmount(uint8 R,uint8 G,uint8 B,uint8 A,uint8 InMinBrightness,uint8 InMaxBrightness)
```

AST · строки 886–894

```
887 Инициализирует — : Red(R) , Green(G) , Blue(B) , Alpha(A) , MinBrightness(InMinBrightness) , MaxBrightness(InMaxBrightness)
893 Пустое тело функции.
```

<a id="sym-1223871"></a>

## FAutomationComparisonToleranceAmount::FromToleranceLevel

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 896 · function

```
FAutomationComparisonToleranceAmount FAutomationComparisonToleranceAmount::FromToleranceLevel(EAutomationComparisonToleranceLevel InTolerance)
```

AST · строки 896–909

```
898 Выбор ветви — switch (InTolerance)
900   Ветка EAutomationComparisonToleranceLevel::Low
901     Возвращает FAutomationComparisonToleranceAmount(16, 16, 16, 16, 16, 240)
902   Ветка EAutomationComparisonToleranceLevel::Medium
903     Возвращает FAutomationComparisonToleranceAmount(24, 24, 24, 24, 24, 220)
904   Ветка EAutomationComparisonToleranceLevel::High
905     Возвращает FAutomationComparisonToleranceAmount(32, 32, 32, 32, 64, 96)
908 Возвращает FAutomationComparisonToleranceAmount(0, 0, 0, 0, 0, 255)
```

<a id="sym-1223872"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 925 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnTestScreenshotCaptured,const TArray<FColor> &,const FAutomationScreenshotData &)
```

Явное объявление · строки 925–925

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTestScreenshotCaptured,const TArray<FColor> &,const FAutomationScreenshotData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1223873"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 927 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnTestScreenshotAndTraceCaptured,const TArray<FColor> &,const TArray<uint8> &,const FAutomationScreenshotData &)
```

Явное объявление · строки 927–927

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTestScreenshotAndTraceCaptured,const TArray<FColor> &,const TArray<uint8> &,const FAutomationScreenshotData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1223874"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 929 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTestScreenshotComparisonComplete,const FAutomationScreenshotCompareResults &)
```

Явное объявление · строки 929–929

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestScreenshotComparisonComplete,const FAutomationScreenshotCompareResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223875"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 931 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTestScreenshotComparisonReport,const FAutomationScreenshotCompareResults &)
```

Явное объявление · строки 931–931

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestScreenshotComparisonReport,const FAutomationScreenshotCompareResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223876"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 933 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTestDataRetrieved,bool,const FString &)
```

Явное объявление · строки 933–933

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestDataRetrieved,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1223877"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 935 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPerformanceDataRetrieved,bool,const FString &)
```

Явное объявление · строки 935–935

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPerformanceDataRetrieved,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1223878"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 937 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTestEvent,FAutomationTestBase *)
```

Явное объявление · строки 937–937

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestEvent,FAutomationTestBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223879"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 939 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTestSectionEvent,const FString &)
```

Явное объявление · строки 939–939

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestSectionEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223880"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 941 · prototype

```
DECLARE_DELEGATE_OneParam(FBeforeTagMappingConfigSaved,const FString &)
```

Явное объявление · строки 941–941

```
Объявляет одноадресный делегат. Аргументы объявления — (FBeforeTagMappingConfigSaved,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223881"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 943 · prototype

```
DECLARE_DELEGATE_OneParam(FAfterTagMappingConfigSaved,const FString &)
```

Явное объявление · строки 943–943

```
Объявляет одноадресный делегат. Аргументы объявления — (FAfterTagMappingConfigSaved,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1223882"></a>

## FAutomationTestFramework::GetOnEnteringTestSection

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 984 · prototype

```
FOnTestSectionEvent & FAutomationTestFramework::GetOnEnteringTestSection(const FString & Section)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198416)

Комментарий исходника

```
Called entering test section.
```

<a id="sym-1223883"></a>

## FAutomationTestFramework::TriggerOnEnteringTestSection

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 985 · prototype

```
void FAutomationTestFramework::TriggerOnEnteringTestSection(const FString & Section) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198417)

<a id="sym-1223884"></a>

## FAutomationTestFramework::IsAnyOnEnteringTestSectionBound

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 986 · prototype

```
bool FAutomationTestFramework::IsAnyOnEnteringTestSectionBound() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198418)

<a id="sym-1223885"></a>

## FAutomationTestFramework::GetOnLeavingTestSection

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 989 · prototype

```
FOnTestSectionEvent & FAutomationTestFramework::GetOnLeavingTestSection(const FString & Section)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198419)

Комментарий исходника

```
Called leaving test section.
```

<a id="sym-1223886"></a>

## FAutomationTestFramework::TriggerOnLeavingTestSection

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 990 · prototype

```
void FAutomationTestFramework::TriggerOnLeavingTestSection(const FString & Section) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198420)

<a id="sym-1223887"></a>

## FAutomationTestFramework::IsAnyOnLeavingTestSectionBound

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 991 · prototype

```
bool FAutomationTestFramework::IsAnyOnLeavingTestSectionBound() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198421)

<a id="sym-1223888"></a>

## FAutomationTestFramework::Get

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 998 · prototype

```
FAutomationTestFramework & FAutomationTestFramework::Get()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198373)

Комментарий исходника

```
Return the singleton instance of the framework.

@return The singleton instance of the framework.
```

<a id="sym-1223889"></a>

## FAutomationTestFramework::GetInstance

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 999 · function

```
FAutomationTestFramework & FAutomationTestFramework::GetInstance()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 999–999

```
999 Возвращает Get()
```

<a id="sym-1223890"></a>

## FAutomationTestFramework::GetUserAutomationDirectory

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1006 · prototype

```
FString FAutomationTestFramework::GetUserAutomationDirectory() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198374)

Комментарий исходника

```
Gets a scratch space location outside of the project and saved directories.  When an automation test needs
to do something like generate project files, or create new projects it should use this directory, rather
than pollute other areas of the machine.
```

<a id="sym-1223891"></a>

## FAutomationTestFramework::RegisterAutomationTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1019 · prototype

```
bool FAutomationTestFramework::RegisterAutomationTest(const FString & InTestNameToRegister,FAutomationTestBase * InTestToRegister)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198379)

Комментарий исходника

```
Register a automation test into the framework. The automation test may or may not be necessarily valid
for the particular application configuration, but that will be determined when tests are attempted
to be run.

@param	InTestNameToRegister	Name of the test being registered
@param	InTestToRegister		Actual test to register

@return	true if the test was successfully registered; false if a test was already registered under the same
		name as before
```

<a id="sym-1223892"></a>

## FAutomationTestFramework::UnregisterAutomationTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1026 · prototype

```
bool FAutomationTestFramework::UnregisterAutomationTest(const FString & InTestNameToUnregister)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198380)

Комментарий исходника

```
Unregister a automation test with the provided name from the framework.

@return true if the test was successfully unregistered; false if a test with that name was not found in the framework.
```

<a id="sym-1223893"></a>

## FAutomationTestFramework::RegisterAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1037 · prototype

```
bool FAutomationTestFramework::RegisterAutomationTestTags(const FString & InTestNameToRegister,const FString & InTestTagsToRegister,bool InImmutable=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198381)

Комментарий исходника

```
Register tag metadata for a test into the framework.

@param	InTestNameToRegister	FullName of the test to associate with tags
@param	InTestTagsToRegister	Concatenated string of tags to register
@param   InImmutable				Whether tags are immutable. If false, merge with existing tags, keeping the immutable

@return	true if tags for the test successfully registered or overwritten; false if tags were already registered for the test
```

<a id="sym-1223894"></a>

## FAutomationTestFramework::UnregisterAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1046 · prototype

```
bool FAutomationTestFramework::UnregisterAutomationTestTags(const FString & InTestNameToUnregister)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198383)

Комментарий исходника

```
Unregister tags for a automation test from the framework.

@param	InTestNameToUnregister	FullName of the test to remove tags from

@return true if test tags were successfully unregistered; false if tags for a test with that name was not found in the framework.
```

<a id="sym-1223895"></a>

## FAutomationTestFramework::RegisterComplexAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1057 · prototype

```
bool FAutomationTestFramework::RegisterComplexAutomationTestTags(const FAutomationTestBase * InTest,const FString & InBeautifiedTestName,const FString & InTestTagsToRegister)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198384)

Комментарий исходника

```
Helper to register tags for a individual test enumerated by a Complex test

@param	InTest					The Complex test to associate with
@param	InBeautifiedTestName	The name of the individual test
@param	InTestTagsToRegister	Concatenated string of tags to register

@return true if test tags were successfully unregistered; false if tags for a test with that name was not found in the framework.
```

<a id="sym-1223896"></a>

## FAutomationTestFramework::GetAllExistingTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1059 · prototype

```
TSet<FString> FAutomationTestFramework::GetAllExistingTags()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198385)

<a id="sym-1223897"></a>

## FAutomationTestFramework::IsTagImmutable

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1061 · prototype

```
bool FAutomationTestFramework::IsTagImmutable(const FString & InTestName,const FString & InTag) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198386)

<a id="sym-1223898"></a>

## FAutomationTestFramework::GetTagsForAutomationTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1070 · prototype

```
FString FAutomationTestFramework::GetTagsForAutomationTest(const FString & InTestName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198387)

Комментарий исходника

```
Fetch the tags associated with a test

@param	InTestName	Name of the test to find tags for

@return	a string of all concatenated tags; empty string if test is not registered
```

<a id="sym-1223899"></a>

## FAutomationTestFramework::GetTagsForAutomationTestAsArray

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1079 · prototype

```
TArray<FString> FAutomationTestFramework::GetTagsForAutomationTestAsArray(const FString & InTestName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198388)

Комментарий исходника

```
Fetch the tags associated with a test as an array of strings

@param	InTestName	Name of the test to find tags for

@return	an array of tags; empty if test is not registered
```

<a id="sym-1223900"></a>

## FAutomationTestFramework::EnqueueLatentCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1086 · prototype

```
void FAutomationTestFramework::EnqueueLatentCommand(TSharedPtr<IAutomationLatentCommand> NewCommand)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198389)

Комментарий исходника

```
Enqueues a latent command for execution on a subsequent frame

@param NewCommand - The new command to enqueue for deferred execution
```

<a id="sym-1223901"></a>

## FAutomationTestFramework::EnqueueNetworkCommand

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1093 · prototype

```
void FAutomationTestFramework::EnqueueNetworkCommand(TSharedPtr<IAutomationNetworkCommand> NewCommand)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198390)

Комментарий исходника

```
Enqueues a network command for execution in accordance with this workers role

@param NewCommand - The new command to enqueue for network execution
```

<a id="sym-1223902"></a>

## FAutomationTestFramework::ContainsTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1102 · prototype

```
bool FAutomationTestFramework::ContainsTest(const FString & InTestName) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198391)

Комментарий исходника

```
Checks if a provided test is contained within the framework.

@param InTestName	Name of the test to check

@return	true if the provided test is within the framework; false otherwise
```

<a id="sym-1223903"></a>

## FAutomationTestFramework::RunSmokeTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1109 · prototype

```
bool FAutomationTestFramework::RunSmokeTests()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198394)

Комментарий исходника

```
Attempt to run all fast smoke tests that are valid for the current application configuration.

@return	true if all smoke tests run were successful, false if any failed
```

<a id="sym-1223904"></a>

## FAutomationTestFramework::ResetTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1114 · prototype

```
void FAutomationTestFramework::ResetTests()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198395)

Комментарий исходника

```
Reset status of worker (delete local files, etc)
```

<a id="sym-1223905"></a>

## FAutomationTestFramework::StartTestByName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1123 · prototype

```
void FAutomationTestFramework::StartTestByName(const FString & InTestToRun,const int32 InRoleIndex,const FString & InFullTestPath=FString ())
```

[Разбор связанной реализации](symbols-1199.md#sym-1198396)

Комментарий исходника

```
Attempt to start the specified test.

@param	InTestToRun			Name of the test that should be run
@param	InRoleIndex			Identifier for which worker in this group that should execute a command
@param	InFullTestPath		Full test path
```

<a id="sym-1223906"></a>

## FAutomationTestFramework::StopTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1130 · prototype

```
bool FAutomationTestFramework::StopTest(FAutomationTestExecutionInfo & OutExecutionInfo)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198397)

Комментарий исходника

```
Stop the current test and return the results of execution

@return	true if the test ran successfully, false if it did not (or the test could not be found/was invalid)
```

<a id="sym-1223907"></a>

## FAutomationTestFramework::ExecuteLatentCommands

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1137 · prototype

```
bool FAutomationTestFramework::ExecuteLatentCommands()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198398)

Комментарий исходника

```
Execute all latent functions that complete during update

@return - true if the latent command queue is now empty and the test is complete
```

<a id="sym-1223908"></a>

## FAutomationTestFramework::ExecuteNetworkCommands

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1144 · prototype

```
bool FAutomationTestFramework::ExecuteNetworkCommands()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198399)

Комментарий исходника

```
Execute the next network command if you match the role, otherwise just dequeue

@return - true if any network commands were in the queue to give subsequent latent commands a chance to execute next frame
```

<a id="sym-1223909"></a>

## FAutomationTestFramework::DequeueAllCommands

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1149 · prototype

```
void FAutomationTestFramework::DequeueAllCommands()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198400)

Комментарий исходника

```
Dequeue all latent and network commands
```

<a id="sym-1223910"></a>

## FAutomationTestFramework::IsLatentCommandQueueEmpty

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1154 · function

```
bool FAutomationTestFramework::IsLatentCommandQueueEmpty() const
```

Возвращает результат LatentCommands.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает LatentCommands.IsEmpty()
```

<a id="sym-1223911"></a>

## FAutomationTestFramework::LoadTestModules

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1162 · prototype

```
void FAutomationTestFramework::LoadTestModules()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198401)

Комментарий исходника

```
Load any modules that are not loaded by default and have test classes in them
```

<a id="sym-1223912"></a>

## FAutomationTestFramework::GetValidTestNames

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1170 · prototype

```
void FAutomationTestFramework::GetValidTestNames(TArray<FAutomationTestInfo> & TestInfo) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198402)

Комментарий исходника

```
Populates the provided array with the names of all tests in the framework that are valid to run for the current
application settings.

@param	TestInfo	Array to populate with the test information
```

<a id="sym-1223913"></a>

## FAutomationTestFramework::GetTestFullNamesMatchingTagPattern

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1181 · prototype

```
void FAutomationTestFramework::GetTestFullNamesMatchingTagPattern(TArray<FString> & OutTestNames,const FString & TagPattern) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198404)

Комментарий исходника

```
Collects all registered tests with associated tags matching the pattern

@param	OutTestNames	Array that will be modified to contain only the set of matching tests
@param	TagPattern		An "Advanced Search Syntax" query to select matching tags from the registered tests

@see FTextFilterExpressionEvaluator
@see FAutomationTestBase::GetTestFullName
```

<a id="sym-1223914"></a>

## FAutomationTestFramework::GetPossibleRestrictedPaths

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1183 · prototype

```
void FAutomationTestFramework::GetPossibleRestrictedPaths(const FString & BasePath,const TArray<FString> & RestrictedFolderNames,TArray<FString> & OutRestrictedFolders) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198405)

<a id="sym-1223915"></a>

## FAutomationTestFramework::LoadTestTagMappings

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1188 · prototype

```
void FAutomationTestFramework::LoadTestTagMappings()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198406)

Комментарий исходника

```
Reads test tag mappings from all Tags.ini config files
```

<a id="sym-1223916"></a>

## FAutomationTestFramework::LoadTestTagMappings

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1193 · prototype

```
void FAutomationTestFramework::LoadTestTagMappings(const FString & BasePath,const bool RestrictedPathsOnly)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198407)

Комментарий исходника

```
Reads test tag mappings under a certain base path
```

<a id="sym-1223917"></a>

## FAutomationTestFramework::SaveTestTagMappings

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1199 · prototype

```
void FAutomationTestFramework::SaveTestTagMappings(const TArray<FString> & TestFullNames,const TArray<FString> & TestFilePaths,const FBeforeTagMappingConfigSaved & BeforeConfigSaved,const FAfterTagMappingConfigSaved & AfterConfigSaved) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198408)

Комментарий исходника

```
Saves test tag mappings optionally invoking before / after events.
```

<a id="sym-1223918"></a>

## FAutomationTestFramework::ShouldTestContent

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1206 · prototype

```
bool FAutomationTestFramework::ShouldTestContent(const FString & Path) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198411)

Комментарий исходника

```
Whether the testing framework should allow content to be tested or not.  Intended to block developer directories.
@param Path - Full path to the content in question
@return - Whether this content should have tests performed on it
```

<a id="sym-1223919"></a>

## FAutomationTestFramework::SetDeveloperDirectoryIncluded

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1211 · prototype

```
void FAutomationTestFramework::SetDeveloperDirectoryIncluded(const bool bInDeveloperDirectoryIncluded)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198412)

Комментарий исходника

```
Sets whether we want to include content in developer directories in automation testing
```

<a id="sym-1223920"></a>

## FAutomationTestFramework::SetRequestedTestFilter

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1216 · prototype

```
void FAutomationTestFramework::SetRequestedTestFilter(const EAutomationTestFlags InRequestedTestFlags)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198413)

Комментарий исходника

```
Sets which set of tests to pull from.
```

<a id="sym-1223921"></a>

## FAutomationTestFramework::OnScreenshotCaptured

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1222 · prototype

```
FOnTestScreenshotCaptured & FAutomationTestFramework::OnScreenshotCaptured()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198414)

Комментарий исходника

```
Accessor for delegate called when a png screenshot is captured
```

<a id="sym-1223922"></a>

## FAutomationTestFramework::OnScreenshotAndTraceCaptured

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1227 · prototype

```
FOnTestScreenshotAndTraceCaptured & FAutomationTestFramework::OnScreenshotAndTraceCaptured()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198415)

Комментарий исходника

```
Accessor for delegate called when a png screenshot is captured and a frame trace
```

<a id="sym-1223923"></a>

## FAutomationTestFramework::SetForceSmokeTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1232 · function

```
void FAutomationTestFramework::SetForceSmokeTests(const bool bInForceSmokeTests)
```

Выполняет присваивание bForceSmokeTests из bInForceSmokeTests. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1232–1235

```
1234 Записывает в bForceSmokeTests значение bInForceSmokeTests
```

<a id="sym-1223924"></a>

## FAutomationTestFramework::GetCaptureStack

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1237 · function

```
bool FAutomationTestFramework::GetCaptureStack() const
```

AST · строки 1237–1240

```
1239 Возвращает bCaptureStack && !NeedSkipStackWalk()
```

<a id="sym-1223925"></a>

## FAutomationTestFramework::SetCaptureStack

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1246 · function

```
void FAutomationTestFramework::SetCaptureStack(bool bCapture)
```

Выполняет присваивание bCaptureStack из bCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1246–1249

```
1248 Записывает в bCaptureStack значение bCapture
```

<a id="sym-1223926"></a>

## FAutomationTestFramework::AddAnalyticsItemToCurrentTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1256 · prototype

```
void FAutomationTestFramework::AddAnalyticsItemToCurrentTest(const FString & AnalyticsItem)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198430)

Комментарий исходника

```
Adds a analytics string to the current test to be parsed later.  Must be called only when an automation test is in progress

@param	AnalyticsItem	Log item to add to the current test
```

<a id="sym-1223927"></a>

## FAutomationTestFramework::GetCurrentTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1261 · function

```
FAutomationTestBase * FAutomationTestFramework::GetCurrentTest() const
```

AST · строки 1261–1264

```
1263 Возвращает CurrentTest
```

<a id="sym-1223928"></a>

## FAutomationTestFramework::GetCurrentTestFullPath

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1269 · function

```
FString FAutomationTestFramework::GetCurrentTestFullPath() const
```

AST · строки 1269–1272

```
1271 Возвращает CurrentTestFullPath
```

<a id="sym-1223929"></a>

## FAutomationTestFramework::NeedSkipStackWalk

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1277 · prototype

```
bool FAutomationTestFramework::NeedSkipStackWalk()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198375)

Комментарий исходника

```
Whether to skip stack walk while iterating for listing the tests
```

<a id="sym-1223930"></a>

## FAutomationTestFramework::NeedLogBPTestMetadata

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1282 · prototype

```
bool FAutomationTestFramework::NeedLogBPTestMetadata()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198376)

Комментарий исходника

```
Whether to output blueprint functional test metadata to the log when test is running
```

<a id="sym-1223931"></a>

## FAutomationTestFramework::NeedPerformStereoTestVariants

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1287 · prototype

```
bool FAutomationTestFramework::NeedPerformStereoTestVariants()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198377)

Комментарий исходника

```
Whether to also run stereo test variants for screenshot functional tests
```

<a id="sym-1223932"></a>

## FAutomationTestFramework::NeedUseLightweightStereoTestVariants

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1292 · prototype

```
bool FAutomationTestFramework::NeedUseLightweightStereoTestVariants()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198378)

Комментарий исходника

```
Whether to skip variants when the baseline test fails, and skip saving screenshots for successful variants
```

<a id="sym-1223933"></a>

## FAutomationTestFramework::NotifyScreenshotComparisonComplete

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1297 · prototype

```
void FAutomationTestFramework::NotifyScreenshotComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198431)

Комментарий исходника

```
Notify that the screenshot comparison has completed
```

<a id="sym-1223934"></a>

## FAutomationTestFramework::NotifyScreenshotComparisonReport

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1302 · prototype

```
void FAutomationTestFramework::NotifyScreenshotComparisonReport(const FAutomationScreenshotCompareResults & CompareResults)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198432)

Комментарий исходника

```
Notify the screenshot comparison report to the framework
```

<a id="sym-1223935"></a>

## FAutomationTestFramework::NotifyTestDataRetrieved

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1304 · prototype

```
void FAutomationTestFramework::NotifyTestDataRetrieved(bool bWasNew,const FString & JsonData)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198433)

<a id="sym-1223936"></a>

## FAutomationTestFramework::NotifyPerformanceDataRetrieved

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1305 · prototype

```
void FAutomationTestFramework::NotifyPerformanceDataRetrieved(bool bSuccess,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198434)

<a id="sym-1223937"></a>

## FAutomationTestFramework::NotifyScreenshotTakenAndCompared

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1307 · prototype

```
void FAutomationTestFramework::NotifyScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198435)

<a id="sym-1223938"></a>

## FAutomationTestFramework::CanRunTestInEnvironment

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1318 · prototype

```
bool FAutomationTestFramework::CanRunTestInEnvironment(const FString & InTestToRun,FString * OutReason,bool * OutWarn) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198429)

Комментарий исходника

```
Internal helper method designed to check if the given test is able to run in the current environment.

@param	InTestToRun test name
@param	OutReason the related reason of the skipping
@param	OutWarn the related warning of the skipping

@return	true if the test is able to run; false if it is unable to run.
```

<a id="sym-1223939"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::FAutomationTestOutputDevice

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1326 · function

```
FAutomationTestFramework::FAutomationTestOutputDevice::FAutomationTestOutputDevice()
```

AST · строки 1326–1327

```
1327 Инициализирует — : CurTest( nullptr )
1327 Пустое тело функции.
```

<a id="sym-1223940"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::~FAutomationTestOutputDevice

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1329 · function

```
FAutomationTestFramework::FAutomationTestOutputDevice::~FAutomationTestOutputDevice()
```

Выполняет присваивание CurTest из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1329–1332

```
1331 Записывает в CurTest значение nullptr
```

<a id="sym-1223941"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1340 · prototype

```
void FAutomationTestFramework::FAutomationTestOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198369)

Комментарий исходника

```
FOutputDevice interface

@param	V		String to serialize within the output device
@param	Event	Event associated with the string
```

<a id="sym-1223942"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::CanBeUsedOnMultipleThreads

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1347 · function

```
bool FAutomationTestFramework::FAutomationTestOutputDevice::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1347–1350

```
1349 Возвращает true
```

<a id="sym-1223943"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::SetCurrentAutomationTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1358 · function

```
void FAutomationTestFramework::FAutomationTestOutputDevice::SetCurrentAutomationTest(FAutomationTestBase * InAutomationTest)
```

Выполняет присваивание CurTest из InAutomationTest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1358–1361

```
1360 Записывает в CurTest значение InAutomationTest
```

<a id="sym-1223944"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::FAutomationTestMessageFilter

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1372 · function

```
FAutomationTestFramework::FAutomationTestMessageFilter::FAutomationTestMessageFilter()
```

AST · строки 1372–1374

```
1373 Инициализирует — : CurTest(nullptr) , DestinationContext(nullptr)
1374 Пустое тело функции.
```

<a id="sym-1223945"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::~FAutomationTestMessageFilter

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1376 · function

```
FAutomationTestFramework::FAutomationTestMessageFilter::~FAutomationTestMessageFilter()
```

AST · строки 1376–1380

```
1378 Записывает в DestinationContext значение nullptr
1379 Записывает в CurTest значение nullptr
```

<a id="sym-1223946"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::Serialize

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1388 · prototype

```
void FAutomationTestFramework::FAutomationTestMessageFilter::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198370)

Комментарий исходника

```
FOutputDevice interface

@param	V		String to serialize within the context
@param	Event	Event associated with the string
```

<a id="sym-1223947"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::Serialize

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1389 · prototype

```
void FAutomationTestFramework::FAutomationTestMessageFilter::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198371)

<a id="sym-1223948"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::SerializeRecord

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1391 · prototype

```
void FAutomationTestFramework::FAutomationTestMessageFilter::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198372)

<a id="sym-1223949"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::CanBeUsedOnMultipleThreads

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1398 · function

```
bool FAutomationTestFramework::FAutomationTestMessageFilter::CanBeUsedOnMultipleThreads() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1398–1401

```
1400 Возвращает true
```

<a id="sym-1223950"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::SetCurrentAutomationTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1410 · function

```
void FAutomationTestFramework::FAutomationTestMessageFilter::SetCurrentAutomationTest(FAutomationTestBase * InAutomationTest)
```

Выполняет присваивание CurTest из InAutomationTest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1410–1413

```
1412 Записывает в CurTest значение InAutomationTest
```

<a id="sym-1223951"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::SetDestinationContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1421 · function

```
void FAutomationTestFramework::FAutomationTestMessageFilter::SetDestinationContext(FFeedbackContext * InDestinationContext)
```

Выполняет присваивание DestinationContext из InDestinationContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1421–1424

```
1423 Записывает в DestinationContext значение InDestinationContext
```

<a id="sym-1223952"></a>

## FAutomationTestFramework::PrepForAutomationTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1434 · prototype

```
void FAutomationTestFramework::PrepForAutomationTests()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198422)

Комментарий исходника

```
Helper method called to prepare settings for automation testing to follow
```

<a id="sym-1223953"></a>

## FAutomationTestFramework::ConcludeAutomationTests

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1437 · prototype

```
void FAutomationTestFramework::ConcludeAutomationTests()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198423)

Комментарий исходника

```
Helper method called after automation testing is complete to restore settings to how they should be
```

<a id="sym-1223954"></a>

## FAutomationTestFramework::DumpAutomationTestExecutionInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1445 · prototype

```
void FAutomationTestFramework::DumpAutomationTestExecutionInfo(const TMap<FString,FAutomationTestExecutionInfo> & InInfoToDump)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198424)

Комментарий исходника

```
Helper method to dump the contents of the provided test name to execution info map to the provided feedback context

@param	InContext		Context to dump the execution info to
@param	InInfoToDump	Execution info that should be dumped to the provided feedback context
```

<a id="sym-1223955"></a>

## FAutomationTestFramework::InternalStartTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1453 · prototype

```
void FAutomationTestFramework::InternalStartTest(const FString & InTestToRun,const FString & InFullTestPath)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198425)

Комментарий исходника

```
Internal helper method designed to simply start the provided test name.

@param	InTestToRun			Name of the test that should be run
@param	InFullTestPath		Full test path
```

<a id="sym-1223956"></a>

## FAutomationTestFramework::InternalStopTest

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1461 · prototype

```
bool FAutomationTestFramework::InternalStopTest(FAutomationTestExecutionInfo & OutExecutionInfo)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198428)

Комментарий исходника

```
Internal helper method designed to stop current executing test and return the results of execution.

@return	true if the test was successfully run; false if it was not, could not be found, or is invalid for
		the current application settings
```

<a id="sym-1223957"></a>

## FAutomationTestFramework::FAutomationTestFramework

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1464 · prototype

```
FAutomationTestFramework::FAutomationTestFramework()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198436)

Комментарий исходника

```
Constructor
```

<a id="sym-1223958"></a>

## FAutomationTestFramework::~FAutomationTestFramework

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1467 · prototype

```
FAutomationTestFramework::~FAutomationTestFramework()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198437)

Комментарий исходника

```
Destructor
```

<a id="sym-1223959"></a>

## FAutomationTestFramework::FAutomationTestFramework

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1470 · prototype

```
FAutomationTestFramework::FAutomationTestFramework(const FAutomationTestFramework &)
```

Комментарий исходника

```
Copy constructor and assignment operator intentionally left unimplemented
```

<a id="sym-1223960"></a>

## FAutomationTestFramework::operator =

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1471 · prototype

```
FAutomationTestFramework & FAutomationTestFramework::operator =(const FAutomationTestFramework &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1223961"></a>

## FAutomationTestFramework::TagsMatchPattern

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1548 · prototype

```
bool FAutomationTestFramework::TagsMatchPattern(const FString & Tags,const FString & TagPattern) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198403)

Комментарий исходника

```
Evaluate whether a tag string matches the pattern string

@param	Tags		Concatenated string of all tags defined for a test
@param	TagPattern	A query pattern
@see FTextFilterExpressionEvaluator
```

<a id="sym-1223962"></a>

## FAutomationTestTags::FAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1565 · function

```
FAutomationTestTags::FAutomationTestTags(const FString & InTestFullName,const FString & InTags)
```

AST · строки 1565–1574

```
1567 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
1568 Записывает в TestFullName значение InTestFullName
1569 Объявляет — bool Registered = FAutomationTestFramework::Get().RegisterAutomationTestTags( InTestFullName, InTags );
1570 Если (!Registered)
1572   Вызывает UE_LOGF(LogAutomationTestFramework, Warning, "Tag registration already exists for test '%ls', existing value was not overridden", *TestFullName)
```

<a id="sym-1223963"></a>

## FAutomationTestTags::FAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1579 · function

```
FAutomationTestTags::FAutomationTestTags()
```

AST · строки 1579–1579

```
1579 Пустое тело функции.
```

<a id="sym-1223964"></a>

## FAutomationTestTags::~FAutomationTestTags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1581 · function

```
FAutomationTestTags::~FAutomationTestTags()
```

AST · строки 1581–1588

```
1583 Если (!TestFullName.IsEmpty())
1586   Вызывает FAutomationTestFramework::Get().UnregisterAutomationTestTags(TestFullName)
```

<a id="sym-1223965"></a>

## FAutomationTestBase::FAutomationTestBase

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1602 · prototype

```
FAutomationTestBase::FAutomationTestBase(const FString & InName,const bool bInComplexTask)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198366)

Комментарий исходника

```
Constructor

@param	InName	Name of the test
```

<a id="sym-1223966"></a>

## FAutomationTestBase::~FAutomationTestBase

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1605 · prototype

```
FAutomationTestBase::~FAutomationTestBase()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198367)

Комментарий исходника

```
Destructor
```

<a id="sym-1223967"></a>

## FAutomationTestBase::GetTestFlags

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1618 · prototype

```
EAutomationTestFlags FAutomationTestBase::GetTestFlags() const
```

Явное объявление · строки 1618–1618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223968"></a>

## FAutomationTestBase::GetTestName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1621 · function

```
FString FAutomationTestBase::GetTestName() const
```

AST · строки 1621–1621

```
1621 Возвращает TestName
```

<a id="sym-1223969"></a>

## FAutomationTestBase::GetTestContext

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1624 · function

```
FString FAutomationTestBase::GetTestContext() const
```

AST · строки 1624–1624

```
1624 Возвращает TestParameterContext
```

<a id="sym-1223970"></a>

## FAutomationTestBase::GetBeautifiedTestName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1629 · prototype

```
FString FAutomationTestBase::GetBeautifiedTestName() const
```

Явное объявление · строки 1629–1629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223971"></a>

## FAutomationTestBase::GetTestFullName

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1634 · function

```
FString FAutomationTestBase::GetTestFullName() const
```

AST · строки 1634–1641

```
1635 Если (FAutomationTestFramework::Get().GetCurrentTest() == this)
1637   Возвращает FAutomationTestFramework::Get().GetCurrentTestFullPath()
1639 Если (GetTestContext().IsEmpty())
1639   Возвращает GetBeautifiedTestName()
1640 Возвращает FString::Printf(TEXT("%s.%s"), *GetBeautifiedTestName(), *GetTestContext())
```

<a id="sym-1223972"></a>

## FAutomationTestBase::GetRequiredDeviceNum

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1648 · prototype

```
uint32 FAutomationTestBase::GetRequiredDeviceNum() const
```

Явное объявление · строки 1648–1648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1223973"></a>

## FAutomationTestBase::ClearExecutionInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1651 · prototype

```
void FAutomationTestBase::ClearExecutionInfo()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198449)

Комментарий исходника

```
Clear any execution info/results from a prior running of this test
```

<a id="sym-1223974"></a>

## FAutomationTestBase::AddError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1658 · prototype

```
void FAutomationTestBase::AddError(const FString & InError,int32 StackOffset=0)
```

Комментарий исходника

```
Adds an error message to this test

@param	InError	Error message to add to this test
```

<a id="sym-1223975"></a>

## FAutomationTestBase::AddErrorIfFalse

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1667 · prototype

```
bool FAutomationTestBase::AddErrorIfFalse(bool bCondition,const FString & InError,int32 StackOffset=0)
```

Комментарий исходника

```
Adds an error message to this test if the condition is false

@param   bCondition The condition to validate.
@param   InError	   Error message to add to this test
@return	False if there was an error
```

<a id="sym-1223976"></a>

## FAutomationTestBase::AddWarning

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1674 · prototype

```
void FAutomationTestBase::AddWarning(const FString & InWarning,int32 StackOffset=0)
```

Комментарий исходника

```
Adds a warning to this test

@param	InWarning	Warning message to add to this test
```

<a id="sym-1223977"></a>

## FAutomationTestBase::AddInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1681 · prototype

```
void FAutomationTestBase::AddInfo(const FString & InLogItem,int32 StackOffset=0,bool bCaptureStack=false)
```

Комментарий исходника

```
Adds a log item to this test

@param	InLogItem	Log item to add to this test
```

<a id="sym-1223978"></a>

## FAutomationTestBase::AddEvent

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1688 · prototype

```
void FAutomationTestBase::AddEvent(const FAutomationEvent & InEvent,int32 StackOffset=0,bool bCaptureStack=false)
```

Комментарий исходника

```
Adds an automation event directly into the execution log.

@param	InLogItem	Log item to add to this test
```

<a id="sym-1223979"></a>

## FAutomationTestBase::AddAnalyticsItem

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1695 · prototype

```
void FAutomationTestBase::AddAnalyticsItem(const FString & InAnalyticsItem)
```

Комментарий исходника

```
Adds a analytics string to parse later

@param	InLogItem	Log item to add to this test
```

<a id="sym-1223980"></a>

## FAutomationTestBase::AddTelemetryData

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1704 · prototype

```
void FAutomationTestBase::AddTelemetryData(const FString & DataPoint,double Measurement,const FString & Context=TEXT (""))
```

Комментарий исходника

```
Adds a telemetry data point measurement

@param	DataPoint	Name of the Data point
@param	Measurement	Value to associate to the data point
@param	Context		optional context associated with the data point
```

<a id="sym-1223981"></a>

## FAutomationTestBase::AddTelemetryData

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1712 · prototype

```
void FAutomationTestBase::AddTelemetryData(const TMap<FString,double> & ValuePairs,const FString & Context=TEXT (""))
```

Комментарий исходника

```
Adds several telemetry data point measurements

@param	ValuePairs	value pair of Name and Measurement of several Data points
@param	Context		optional context associated with the data point
```

<a id="sym-1223982"></a>

## FAutomationTestBase::SetTelemetryStorage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1719 · prototype

```
void FAutomationTestBase::SetTelemetryStorage(const FString & StorageName)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198457)

Комментарий исходника

```
Set telemetry storage name

@param	StorageName	Name of the data storage
```

<a id="sym-1223983"></a>

## FAutomationTestBase::HasAnyErrors

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1726 · prototype

```
bool FAutomationTestBase::HasAnyErrors() const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198459)

Комментарий исходника

```
Returns whether this test has any errors associated with it or not

@return true if this test has at least one error associated with it; false if not
```

<a id="sym-1223984"></a>

## FAutomationTestBase::HasMetExpectedMessages

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1733 · prototype

```
bool FAutomationTestBase::HasMetExpectedMessages(ELogVerbosity::Type VerbosityType=ELogVerbosity::All)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198460)

Комментарий исходника

```
Returns whether this test has encountered all expected log messages defined for it
@param VerbosityType Optionally specify to check by log level. Defaults to all.
@return true if this test has encountered all expected messages; false if not
```

<a id="sym-1223985"></a>

## FAutomationTestBase::HasMetExpectedErrors

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1740 · prototype

```
bool FAutomationTestBase::HasMetExpectedErrors()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198461)

Комментарий исходника

```
Returns whether this test has encountered all expected errors defined for it

@return true if this test has encountered all expected errors; false if not
```

<a id="sym-1223986"></a>

## FAutomationTestBase::GetLastExecutionSuccessState

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1745 · prototype

```
bool FAutomationTestBase::GetLastExecutionSuccessState()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198465)

Комментарий исходника

```
Return the last success state for this test
```

<a id="sym-1223987"></a>

## FAutomationTestBase::GetExecutionInfo

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1753 · prototype

```
void FAutomationTestBase::GetExecutionInfo(FAutomationTestExecutionInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198466)

Комментарий исходника

```
Populate the provided execution info object with the execution info contained within the test. Not particularly efficient,
but providing direct access to the test's private execution info could result in errors.

@param	OutInfo	Execution info to be populated with the same data contained within this test's execution info
```

<a id="sym-1223988"></a>

## FAutomationTestBase::GenerateTestNames

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1758 · prototype

```
void FAutomationTestBase::GenerateTestNames(TArray<FAutomationTestInfo> & TestInfo) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198477)

Комментарий исходника

```
Helper function that will generate a list of sub-tests via GetTests
```

<a id="sym-1223989"></a>

## FAutomationTestBase::LogCategoryMatchesSeverityInclusive

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1763 · prototype

```
bool FAutomationTestBase::LogCategoryMatchesSeverityInclusive(ELogVerbosity::Type Actual,ELogVerbosity::Type MaximumVerbosity)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198478)

Комментарий исходника

```
Helper function that determines if the given log category matches the expected category, inclusively (so an Error counts as a Warning)
```

<a id="sym-1223990"></a>

## FAutomationTestBase::LoadDefaultLogSettings

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1768 · prototype

```
void FAutomationTestBase::LoadDefaultLogSettings()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198479)

Комментарий исходника

```
Enables log settings from config
```

<a id="sym-1223991"></a>

## FAutomationTestBase::AddExpectedMessage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1782 · prototype

```
void FAutomationTestBase::AddExpectedMessage(FString ExpectedPatternString,ELogVerbosity::Type ExpectedVerbosity,EAutomationExpectedMessageFlags::MatchType CompareType=EAutomationExpectedMessageFlags::Contains,int32 Occurrences=1,bool IsRegex=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198467)

Комментарий исходника

```
Adds a regex pattern to an internal list that this test will expect to encounter in logs (of the specified verbosity) during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedPatternString - The expected message string. Supports basic regex patterns if IsRegex is set to true (the default).
@param ExpectedVerbosity - The expected message verbosity. This is treated as a minimum requirement, so for example the Warning level will intercept Warnings, Errors and Fatal.
@param CompareType - How to match this string with an encountered message, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this message string to be seen. If > 0, the message must be seen the exact number of times
specified or the test will fail. If == 0, the message must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
@param IsRegex - If the pattern is to be used as regex or plain string. Default is true.
```

<a id="sym-1223992"></a>

## FAutomationTestBase::AddExpectedMessagePlain

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1796 · prototype

```
void FAutomationTestBase::AddExpectedMessagePlain(FString ExpectedString,ELogVerbosity::Type ExpectedVerbosity,EAutomationExpectedMessageFlags::MatchType CompareType=EAutomationExpectedMessageFlags::Contains,int32 Occurrences=1)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198469)

Комментарий исходника

```
Adds a plain string to an internal list that this test will expect to encounter in logs (of the specified verbosity) during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedString - The expected message string.
@param ExpectedVerbosity - The expected message verbosity. This is treated as a minimum requirement, so for example the Warning level will intercept Warnings, Errors and Fatal.
@param CompareType - How to match this string with an encountered message, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this message string to be seen. If > 0, the message must be seen the exact number of times
specified or the test will fail. If == 0, the message must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
```

<a id="sym-1223993"></a>

## FAutomationTestBase::AddExpectedMessage

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1809 · prototype

```
void FAutomationTestBase::AddExpectedMessage(FString ExpectedPatternString,EAutomationExpectedMessageFlags::MatchType CompareType=EAutomationExpectedMessageFlags::Contains,int32 Occurrences=1,bool IsRegex=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198468)

Комментарий исходника

```
Adds a regex pattern to an internal list that this test will expect to encounter in logs (of all severities) during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedPatternString - The expected message string. Supports basic regex patterns.
@param CompareType - How to match this string with an encountered message, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this message string to be seen. If > 0, the message must be seen the exact number of times
specified or the test will fail. If == 0, the message must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
@param IsRegex - If the pattern is to be used as regex or plain string. Default is true.
```

<a id="sym-1223994"></a>

## FAutomationTestBase::AddExpectedMessagePlain

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1821 · prototype

```
void FAutomationTestBase::AddExpectedMessagePlain(FString ExpectedString,EAutomationExpectedMessageFlags::MatchType CompareType=EAutomationExpectedMessageFlags::Contains,int32 Occurrences=1)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198470)

Комментарий исходника

```
Adds a plain string to an internal list that this test will expect to encounter in logs (of all severities) during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedString - The expected message string.
@param CompareType - How to match this string with an encountered message, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this message string to be seen. If > 0, the message must be seen the exact number of times
specified or the test will fail. If == 0, the message must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
```

<a id="sym-1223995"></a>

## FAutomationTestBase::GetExpectedMessages

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1832 · prototype

```
void FAutomationTestBase::GetExpectedMessages(TArray<FAutomationExpectedMessage> & OutInfo,ELogVerbosity::Type Verbosity=ELogVerbosity::All) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198471)

Комментарий исходника

```
Populate the provided expected log messages object with the expected messages contained within the test. Not particularly efficient,
but providing direct access to the test's private execution messages list could result in errors.
@param OutInfo - Array of Expected Messages to be populated with the same data contained within this test's expected messages list
@param Verbosity - Optionally filter the returned messages by verbosity. This is inclusive, so Warning will return Warnings, Errors, etc.

@note This will not include any messages that are supposed to be suppressed
```

<a id="sym-1223996"></a>

## FAutomationTestBase::GetExpectedMessages

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1841 · prototype

```
void FAutomationTestBase::GetExpectedMessages(TArray<FAutomationExpectedMessage> & OutInfo,bool IncludeSuppressed,ELogVerbosity::Type Verbosity=ELogVerbosity::All) const
```

[Разбор связанной реализации](symbols-1199.md#sym-1198472)

Комментарий исходника

```
Populate the provided expected log messages object with the expected messages contained within the test. Not particularly efficient,
but providing direct access to the test's private execution messages list could result in errors.
@param OutInfo - Array of Expected Messages to be populated with the same data contained within this test's expected messages list
@param IncludeSuppressed - Include the expected errors that have been marked as being suppressed.
@param Verbosity - Optionally filter the returned messages by verbosity. This is inclusive, so Warning will return Warnings, Errors, etc.
```

<a id="sym-1223997"></a>

## FAutomationTestBase::AddExpectedError

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1854 · prototype

```
void FAutomationTestBase::AddExpectedError(FString ExpectedPatternString,EAutomationExpectedErrorFlags::MatchType CompareType=EAutomationExpectedErrorFlags::Contains,int32 Occurrences=1,bool IsRegex=true)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198474)

Комментарий исходника

```
Adds a regex pattern to an internal list that this test will expect to encounter in error or warning logs during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedPatternString - The expected message string. Supports basic regex patterns.
@param CompareType - How to match this string with an encountered error, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this error string to be seen. If > 0, the error must be seen the exact number of times
specified or the test will fail. If == 0, the error must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
@param IsRegex - If the pattern is to be used as regex or plain string. Default is true.
```

<a id="sym-1223998"></a>

## FAutomationTestBase::AddExpectedErrorPlain

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1866 · prototype

```
void FAutomationTestBase::AddExpectedErrorPlain(FString ExpectedString,EAutomationExpectedErrorFlags::MatchType CompareType=EAutomationExpectedErrorFlags::Contains,int32 Occurrences=1)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198475)

Комментарий исходника

```
Adds a plain string to an internal list that this test will expect to encounter in error or warning logs during its execution. If an expected pattern
is not encountered, it will cause this test to fail.

@param ExpectedString - The expected message string.
@param CompareType - How to match this string with an encountered error, should it match exactly or simply just contain the string.
@param Occurrences - How many times to expect this error string to be seen. If > 0, the error must be seen the exact number of times
specified or the test will fail. If == 0, the error must be seen one or more times (with no upper limit) or the test will fail.
If < 0, occurrences of this message will be silently ignored.
```

<a id="sym-1223999"></a>

## FAutomationTestBase::IsComplexTask

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1873 · function

```
const bool FAutomationTestBase::IsComplexTask() const
```

AST · строки 1873–1876

```
1875 Возвращает bComplexTask
```

<a id="sym-1224000"></a>

## FAutomationTestBase::IsRanOnSeparateThread

Source/Runtime/Core/Public/Misc/AutomationTest.h, строка 1878 · function

```
const bool FAutomationTestBase::IsRanOnSeparateThread() const
```

AST · строки 1878–1881

```
1880 Возвращает bRunOnSeparateThread
```

