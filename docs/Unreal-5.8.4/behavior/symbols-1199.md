# Записи 1198001–1199000

[По модулям](README.md) · [Предыдущий том](symbols-1198.md) · [Следующий том](symbols-1200.md)

<a id="sym-1198001"></a>

## FCompositeBuffer::ViewOrCopyRange

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 84 · function

```
FMemoryView FCompositeBuffer::ViewOrCopyRange(const uint64 Offset,const uint64 Size,FUniqueBuffer & CopyBuffer) const
```

Возвращает результат ViewOrCopyRange с аргументами Offset, Size, CopyBuffer, FUniqueBuffer::Alloc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–90

```
89 Возвращает ViewOrCopyRange(Offset, Size, CopyBuffer, FUniqueBuffer::Alloc)
```

<a id="sym-1198002"></a>

## FCompositeBuffer::ViewOrCopyRange

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 92 · function

```
FMemoryView FCompositeBuffer::ViewOrCopyRange(const uint64 Offset,const uint64 Size,FUniqueBuffer & CopyBuffer,TFunctionRef<FUniqueBuffer (uint64 Size)> Allocator) const
```

AST · строки 92–119

```
98 Объявляет — FMemoryView View;
99 Вызывает IterateRange(Offset, Size, [Size, &View, &CopyBuffer, &Allocator, WriteView = FMutableMemoryView()](FMemoryView Segment) mutable { if (Size == Segment.GetSize()) { View = Segment; } else { if (WriteView.IsEmpty()) { if (CopyBuffer.GetSize() < Size) { CopyBuffer = Allocator(Size); } View = WriteView = CopyBuffer.GetView().Left(Size); } WriteView = WriteView.CopyFrom(Segment); } })
118 Возвращает View
```

<a id="sym-1198003"></a>

## FCompositeBuffer::ViewOrCopyRange::__anone6dfd8600202

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 100 · function

```
FCompositeBuffer::ViewOrCopyRange::__anone6dfd8600202(FMemoryView Segment)
```

Лямбда AST · строки 100–117

```
99 Захват лямбды — [Size, &View, &CopyBuffer, &Allocator, WriteView = FMutableMemoryView()]
101 Если (Size == Segment.GetSize())
103   Записывает в View значение Segment
105 Иначе
107   Если (WriteView.IsEmpty())
109     Если (CopyBuffer.GetSize() < Size)
111       Записывает в CopyBuffer значение Allocator(Size)
113     Записывает в View значение WriteView = CopyBuffer.GetView().Left(Size)
115   Записывает в WriteView значение WriteView.CopyFrom(Segment)
```

<a id="sym-1198004"></a>

## FCompositeBuffer::CopyTo

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 121 · function

```
void FCompositeBuffer::CopyTo(FMutableMemoryView Target,uint64 Offset) const
```

AST · строки 121–127

```
123 Вызывает IterateRange(Offset, Target.GetSize(), [Target](FMemoryView View, const FSharedBuffer& ViewOuter) mutable { Target = Target.CopyFrom(View); })
```

<a id="sym-1198005"></a>

## FCompositeBuffer::CopyTo::__anone6dfd8600302

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 124 · function

```
FCompositeBuffer::CopyTo::__anone6dfd8600302(FMemoryView View, const FSharedBuffer& ViewOuter)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [Target]
125 Записывает в Target значение Target.CopyFrom(View)
```

<a id="sym-1198006"></a>

## FCompositeBuffer::IterateRange

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 129 · function

```
void FCompositeBuffer::IterateRange(uint64 Offset,uint64 Size,TFunctionRef<void (FMemoryView View)> Visitor) const
```

AST · строки 129–132

```
131 Вызывает IterateRange(Offset, Size, [Visitor](FMemoryView View, const FSharedBuffer& ViewOuter) { Visitor(View); })
```

<a id="sym-1198007"></a>

## FCompositeBuffer::IterateRange::__anone6dfd8600402

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 131 · function

```
FCompositeBuffer::IterateRange::__anone6dfd8600402(FMemoryView View, const FSharedBuffer& ViewOuter)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [Visitor]
131 Вызывает Visitor(View)
```

<a id="sym-1198008"></a>

## FCompositeBuffer::IterateRange

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 134 · function

```
void FCompositeBuffer::IterateRange(uint64 Offset,uint64 Size,TFunctionRef<void (FMemoryView View,const FSharedBuffer & ViewOuter)> Visitor) const
```

AST с фрагментами · строки 134–160

```
137 Вызывает checkf(Offset + Size <= GetSize(), TEXT("Failed to access %" UINT64_FMT " bytes at offset %" UINT64_FMT " of a composite buffer containing %" UINT64_FMT " bytes."), Size, Offset, GetSize())
139 Перебор — for (const FSharedBuffer& Segment : Segments)
141   Если (const uint64 SegmentSize = Segment.GetSize(); Offset <= SegmentSize)
143     Объявляет — const FMemoryView View = Segment.GetView().Mid(Offset, Size);
144     Записывает в Offset значение 0
145     Если (Size == 0 || !View.IsEmpty())
147       Вызывает Visitor(View, Segment)
149     Обновляет Size операцией -= с View.GetSize()
150     Если (Size == 0)
152       Выходит из ближайшего цикла или switch — break;
155   Иначе
157     Обновляет Offset операцией -= с SegmentSize
```

<a id="sym-1198009"></a>

## FCompositeBuffer::EqualBytes

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 162 · function

```
bool FCompositeBuffer::EqualBytes(const FCompositeBuffer & Other) const
```

AST · строки 162–186

```
164 Объявляет — const uint64 Size = GetSize();
165 Если (Size != Other.GetSize())
167   Возвращает false
169 Объявляет — uint64 Offset = 0;
170 Перебор — for (const FSharedBuffer& Segment : Segments)
172   Объявляет — bool bEqual = true;
173   Объявляет — FMemoryView SegmentView = Segment.GetView();
174   Вызывает Other.IterateRange(Offset, Segment.GetSize(), [&bEqual, &SegmentView](FMemoryView OtherView) { bEqual = bEqual && SegmentView.Left(OtherView.GetSize()).EqualBytes(OtherView); SegmentView += OtherView.GetSize(); })
179   Обновляет Offset операцией += с Segment.GetSize()
180   Если (!bEqual)
182     Возвращает false
185 Возвращает true
```

<a id="sym-1198010"></a>

## FCompositeBuffer::EqualBytes::__anone6dfd8600502

Source/Runtime/Core/Private/Memory/CompositeBuffer.cpp, строка 175 · function

```
FCompositeBuffer::EqualBytes::__anone6dfd8600502(FMemoryView OtherView)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [&bEqual, &SegmentView]
176 Записывает в bEqual значение bEqual && SegmentView.Left(OtherView.GetSize()).EqualBytes(OtherView)
177 Обновляет SegmentView операцией += с OtherView.GetSize()
```

<a id="sym-1198011"></a>

## FPersistentLinearAllocator::FPersistentLinearAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 29 · function

```
FPersistentLinearAllocator::FPersistentLinearAllocator(SIZE_T ReserveMemorySize)
```

AST · строки 29–34

```
30 Инициализирует — : FLinearAllocator(ReserveMemorySize)
32 Записывает в GPersistentLinearAllocatorExtends.Address значение (uint64)VirtualMemory.GetVirtualPointer()
33 Записывает в GPersistentLinearAllocatorExtends.Size значение (uint64)Reserved
```

<a id="sym-1198012"></a>

## FLinearAllocator::FLinearAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 37 · function

```
FLinearAllocator::FLinearAllocator(SIZE_T ReserveMemorySize)
```

AST с фрагментами · строки 37–58

```
38 Инициализирует — : Reserved(ReserveMemorySize)
40 Если (FPlatformMemory::CanOverallocateVirtualMemory() && ReserveMemorySize)
42   Записывает в VirtualMemory значение VirtualMemory.AllocateVirtual(ReserveMemorySize)
43   Если (!VirtualMemory.GetVirtualPointer())
45     Вызывает UE_LOG(LogMemory, Warning, TEXT("LinearAllocator failed to reserve %" SIZE_T_FMT " MB and will default to FMemory::Malloc instead"), ReserveMemorySize / 1024 / 1024)
46     Записывает в Reserved значение 0
49 Иначе
51   Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_TVOS
52     Вызывает UE_LOGF(LogMemory, Warning, "LinearAllocator requires com.apple.developer.kernel.extended-virtual-addressing entitlement to work")
53     Ветка препроцессора — #else
54       Вызывает UE_LOGF(LogMemory, Warning, "This platform does not allow to allocate more virtual memory than there is physical memory. LinearAllocator will default to FMemory::Malloc instead")
56   Записывает в Reserved значение 0
```

<a id="sym-1198013"></a>

## FLinearAllocator::Allocate

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 60 · function

```
void * FLinearAllocator::Allocate(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 60–98

```
62 Записывает в Alignment значение FMath::Max(Alignment, UE::LinearAllocator::DefaultAlignment)
64 Объявляет — void* Mem = nullptr;
66 Объявляет — FScopeLock AutoLock(&Lock);
67 Если (CanFit(Size, Alignment))
69   Записывает в CurrentOffset значение Align(CurrentOffset, Alignment)
70   Объявляет — const SIZE_T NewOffset = CurrentOffset + Size;
71   Если (NewOffset > Committed)
73     Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
74     Объявляет — const SIZE_T ToCommit = Align(NewOffset - Committed, FMath::Max((SIZE_T)VirtualMemory.GetCommitAlignment(), (SIZE_T)UE::LinearAllocator::DefaultBlockSize));
76     Вызывает VirtualMemory.Commit(Committed, ToCommit)
77     Обновляет Committed операцией += с ToCommit
78     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, (uint8*)VirtualMemory.GetVirtualPointer() + CurrentOffset, ToCommit))
80   Записывает в Mem значение (uint8*)VirtualMemory.GetVirtualPointer() + CurrentOffset
81   Обновляет CurrentOffset операцией += с Size
84 Если (Mem)
86   Вызывает LLM(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Mem, Size, ELLMTag::Untagged, ELLMAllocType::FMalloc))
87   Возвращает Mem
91 Объявляет — static bool bOnce = false;
92 Если (!bOnce)
94   Вызывает UE_LOG(LogMemory, Warning, TEXT("LinearAllocator exceeded %" SIZE_T_FMT " MB it reserved. Please tune PersistentAllocatorReserveSizeMB setting in [MemoryPools] ini group. Falling back to FMemory::Malloc"), Reserved / 1024 / 1024)
95   Записывает в bOnce значение true
97 Возвращает FMemory::Malloc(Size, Alignment)
```

<a id="sym-1198014"></a>

## FLinearAllocator::CanFit

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 100 · function

```
bool FLinearAllocator::CanFit(SIZE_T Size,uint32 Alignment) const
```

AST · строки 100–103

```
102 Возвращает Reserved >= Size + Align(CurrentOffset, Alignment)
```

<a id="sym-1198015"></a>

## FLinearAllocator::ContainsPointer

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 105 · function

```
bool FLinearAllocator::ContainsPointer(const void * Ptr) const
```

AST · строки 105–108

```
107 Возвращает (uintptr_t)Ptr - (uintptr_t)VirtualMemory.GetVirtualPointer() < Reserved
```

<a id="sym-1198016"></a>

## FLinearAllocator::FLinearAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 112 · function

```
FLinearAllocator::FLinearAllocator(SIZE_T)
```

AST · строки 112–117

```
113 Инициализирует — : UE::FLinearBlockAllocator(nullptr, 0U, ESPMode::ThreadSafe)
114 Пустое тело функции.
```

<a id="sym-1198017"></a>

## UE::FLinearBlockAllocator::FBlock::GetHeaderFromBlockStart

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 125 · function

```
FLinearBlockAllocator::FBlock * UE::FLinearBlockAllocator::FBlock::GetHeaderFromBlockStart(void * Block,uint32 BlockSize)
```

Границы Ctags · строки 125–128

```
127 Возвращает reinterpret_cast<FBlock*>(reinterpret_cast<SIZE_T>(Block) + BlockSize - sizeof(FBlock))
```

<a id="sym-1198018"></a>

## UE::FLinearBlockAllocator::FBlock::GetBlockStart

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 130 · function

```
void * UE::FLinearBlockAllocator::FBlock::GetBlockStart()
```

Границы Ctags · строки 130–134

```
132 Вызывает check(((SIZE_T)this) + sizeof(FBlock) >= (SIZE_T)BlockSize)
133 Возвращает (void*)(((SIZE_T)this) + sizeof(FBlock) - (SIZE_T)BlockSize)
```

<a id="sym-1198019"></a>

## UE::FLinearBlockAllocator::FLinearBlockAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 136 · function

```
UE::FLinearBlockAllocator::FLinearBlockAllocator(FMalloc * InInnerMalloc,uint32 InBlockSize,ESPMode InThreadMode)
```

AST · строки 136–149

```
138 Инициализирует — : InnerMalloc(InInnerMalloc) , DefaultBlockSize(InBlockSize != 0 ? InBlockSize : UE::LinearAllocator::DefaultBlockSize) , ThreadMode(InThreadMode)
142 Если (!InnerMalloc)
144   Записывает в InnerMalloc значение UE::Private::GMalloc
146 Операция — static_assert(IsAligned(MinBlockSize, UE::LinearAllocator::BlockAlignment));
147 Записывает в DefaultBlockSize значение FMath::Max(DefaultBlockSize, MinBlockSize)
148 Записывает в DefaultBlockSize значение FMath::RoundUpToPowerOfTwo(DefaultBlockSize)
```

<a id="sym-1198020"></a>

## UE::FLinearBlockAllocator::~FLinearBlockAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 151 · function

```
UE::FLinearBlockAllocator::~FLinearBlockAllocator()
```

AST с фрагментами · строки 151–170

```
153 Вызывает checkf(ReferenceCount.load(std::memory_order_relaxed) == 0, TEXT("FLinearBlockAllocator is destroyed while still in use by a FLinearBlockAllocatorThreadAccessor."))
156 Фрагмент с неоднозначным синтаксисом — LLM(const bool bDeclareAllocs = (InnerMalloc == UE::Private::GMalloc) && FLowLevelMemTracker::IsEnabled())
156 Операция — ;
158 Цикл с условием — while (FirstHeader)
160   Объявляет — FBlock* NextHeader = FirstHeader->Next;
161   Объявляет — void* FirstBlock = FirstHeader->GetBlockStart();
162   Вложенное определение — LLM(if (bDeclareAllocs)
165   Фрагмент с неоднозначным синтаксисом — )
165   Операция — ;
166   Вызывает InnerMalloc->Free(FirstBlock)
168   Записывает в FirstHeader значение NextHeader
```

<a id="sym-1198021"></a>

## UE::FLinearBlockAllocator::Malloc

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 172 · function

```
void * UE::FLinearBlockAllocator::Malloc(SIZE_T Size,uint32 Alignment)
```

AST с фрагментами · строки 172–211

```
174 Вызывает checkf(Size <= MAX_uint32 - sizeof(FBlock)*2, TEXT("FLinearBlockAllocator does not support allocations of size ~4GB or more. We store BlockSizes as uint32."))
176 Вызывает checkf(ReferenceCount.load(std::memory_order_relaxed) == 0, TEXT("FLinearBlockAllocator::Malloc is being used directly while in use by a FLinearBlockAllocatorThreadAccessor, this is not allowed, all malloc calls must go through a FLinearBlockAllocatorThreadAccessor."))
178 Записывает в Alignment значение FMath::Max(Alignment, UE::LinearAllocator::DefaultAlignment)
180 Объявляет — const bool bThreadSafe = IsThreadSafe();
181 Если (bThreadSafe)
183   Вызывает Lock.Lock()
185 Операция — ON_SCOPE_EXIT { if (bThreadSafe) { Lock.Unlock(); } }
193 Объявляет — void* Result = TryAllocateFromBlock(Size, Alignment, LastHeader);
194 Если (Result)
196   Возвращает Result
199 Объявляет — FBlock* NewHeader;
200 Если (!RequiresCustomAllocation(Size, Alignment))
202   Записывает в NewHeader значение AddDefaultBlock()
204 Иначе
206   Записывает в NewHeader значение AddCustomBlock(Size, Alignment)
208 Записывает в Result значение TryAllocateFromBlock(Size, Alignment, NewHeader)
209 Вызывает check(Result)
210 Возвращает Result
```

<a id="sym-1198022"></a>

## UE::FLinearBlockAllocator::GetAllocatedMemorySize

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 213 · function

```
SIZE_T UE::FLinearBlockAllocator::GetAllocatedMemorySize() const
```

AST · строки 213–217

```
215 Объявляет — FScopeLock ScopeLock(&Lock);
216 Возвращает TotalAllocated
```

<a id="sym-1198023"></a>

## UE::FLinearBlockAllocator::IsThreadSafe

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 219 · function

```
bool UE::FLinearBlockAllocator::IsThreadSafe() const
```

Результат определяет оператор == для левого операнда ThreadMode и правого операнда ESPMode::ThreadSafe.

AST · строки 219–222

```
221 Возвращает ThreadMode == ESPMode::ThreadSafe
```

<a id="sym-1198024"></a>

## UE::FLinearBlockAllocator::TryAllocateFromBlock

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 224 · function

```
void * UE::FLinearBlockAllocator::TryAllocateFromBlock(SIZE_T Size,uint32 Alignment,FBlock * Header)
```

AST · строки 224–242

```
226 Если (!Header)
228   Возвращает nullptr
231 Объявляет — void* Block = Header->GetBlockStart();
232 Объявляет — void* NextPtr = (void*)(((SIZE_T)Block) + ((SIZE_T)Header->NextOffset));
233 Объявляет — void* AlignedPtr = Align(NextPtr, Alignment);
234 Объявляет — SIZE_T NewOffset = ((SIZE_T)AlignedPtr - (SIZE_T)Block) + Size;
235 Если (NewOffset + sizeof(FBlock) > (SIZE_T)Header->BlockSize)
237   Возвращает nullptr
240 Записывает в Header->NextOffset значение (uint32)NewOffset
241 Возвращает AlignedPtr
```

<a id="sym-1198025"></a>

## UE::FLinearBlockAllocator::RequiresCustomAllocation

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 244 · function

```
bool UE::FLinearBlockAllocator::RequiresCustomAllocation(SIZE_T Size,uint32 Alignment) const
```

AST · строки 244–259

```
248 Объявляет — SIZE_T StartingOffset = UE::LinearAllocator::BlockAlignment;
249 Объявляет — SIZE_T Offset = StartingOffset;
251 Записывает в Offset значение Align(Offset, Alignment)
253 Обновляет Offset операцией += с Size
255 Обновляет Offset операцией += с sizeof(FBlock)
257 Объявляет — SIZE_T RequiredBlockSize = Offset - StartingOffset;
258 Возвращает DefaultBlockSize < RequiredBlockSize
```

<a id="sym-1198026"></a>

## UE::FLinearBlockAllocator::AddDefaultBlock

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 261 · function

```
FLinearBlockAllocator::FBlock * UE::FLinearBlockAllocator::AddDefaultBlock()
```

AST · строки 261–278

```
263 Объявляет — FBlock* NewHeader = AllocateBlock(DefaultBlockSize, UE::LinearAllocator::BlockAlignment);
264 Вызывает check(NewHeader)
265 Если (!FirstHeader)
267   Вызывает check(!LastHeader)
268   Записывает в FirstHeader значение NewHeader
269   Записывает в LastHeader значение NewHeader
271 Иначе
273   Вызывает check(LastHeader)
274   Записывает в LastHeader->Next значение NewHeader
275   Записывает в LastHeader значение NewHeader
277 Возвращает NewHeader
```

<a id="sym-1198027"></a>

## UE::FLinearBlockAllocator::AddCustomBlock

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 280 · function

```
FLinearBlockAllocator::FBlock * UE::FLinearBlockAllocator::AddCustomBlock(SIZE_T UserSize,uint32 UserAlignment)
```

AST · строки 280–305

```
282 Объявляет — uint32 CustomAlignment = FMath::RoundUpToPowerOfTwo(FMath::Max(UserAlignment, UE::LinearAllocator::BlockAlignment));
285 Объявляет — uint32 CustomBlockSize = (uint32)UserSize;
286 Записывает в CustomBlockSize значение FMath::Max((CustomBlockSize + (uint32)sizeof(FBlock)), MinBlockSize)
287 Записывает в CustomBlockSize значение Align(CustomBlockSize, UE::LinearAllocator::BlockAlignment)
289 Объявляет — FBlock* NewHeader = AllocateBlock(CustomBlockSize, CustomAlignment);
290 Вызывает check(NewHeader)
292 Если (!FirstHeader)
294   Вызывает check(!LastHeader)
295   Записывает в FirstHeader значение NewHeader
296   Записывает в LastHeader значение NewHeader
298 Иначе
300   Вызывает check(LastHeader)
301   Записывает в NewHeader->Next значение FirstHeader
302   Записывает в FirstHeader значение NewHeader
304 Возвращает NewHeader
```

<a id="sym-1198028"></a>

## UE::FLinearBlockAllocator::AllocateBlock

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 307 · function

```
FLinearBlockAllocator::FBlock * UE::FLinearBlockAllocator::AllocateBlock(uint32 BlockSize,uint32 BlockAlignment)
```

AST с фрагментами · строки 307–330

```
309 Вызывает check(BlockSize >= MinBlockSize)
310 Вызывает check(IsAligned(BlockSize, UE::LinearAllocator::BlockAlignment))
311 Вызывает check(IsAligned(BlockAlignment, UE::LinearAllocator::BlockAlignment))
313 Объявляет — void* NewBlock = InnerMalloc->Malloc(BlockSize, BlockAlignment);
314 Вызывает check(NewBlock != nullptr)
315 Фрагмент с неоднозначным синтаксисом — LLM(const bool bDeclareAllocs = (InnerMalloc == UE::Private::GMalloc) && FLowLevelMemTracker::IsEnabled())
315 Операция — ;
316 Вложенное определение — LLM(if (bDeclareAllocs)
320 Фрагмент с неоднозначным синтаксисом — )
320 Операция — ;
321 Обновляет TotalAllocated операцией += с BlockSize
325 Объявляет — FBlock* NewHeader = FBlock::GetHeaderFromBlockStart(NewBlock, BlockSize);
326 Записывает в NewHeader->Next значение nullptr
327 Записывает в NewHeader->BlockSize значение BlockSize
328 Записывает в NewHeader->NextOffset значение 0
329 Возвращает NewHeader
```

<a id="sym-1198029"></a>

## UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 333 · function

```
UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor(FLinearBlockAllocator & InAllocator)
```

AST · строки 333–337

```
334 Инициализирует — : Allocator(&InAllocator)
336 Вызывает Allocator->ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1198030"></a>

## UE::FLinearBlockAllocatorThreadAccessor::~FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 339 · function

```
UE::FLinearBlockAllocatorThreadAccessor::~FLinearBlockAllocatorThreadAccessor()
```

AST · строки 339–345

```
341 Если (Allocator)
343   Вызывает Allocator->ReferenceCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1198031"></a>

## UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 347 · function

```
UE::FLinearBlockAllocatorThreadAccessor::FLinearBlockAllocatorThreadAccessor(FLinearBlockAllocatorThreadAccessor && Other)
```

AST · строки 347–354

```
350 Записывает в Allocator значение Other.Allocator
351 Записывает в LastHeader значение Other.LastHeader
352 Записывает в Other.Allocator значение nullptr
353 Записывает в Other.LastHeader значение nullptr
```

<a id="sym-1198032"></a>

## UE::FLinearBlockAllocatorThreadAccessor::Malloc

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 356 · function

```
void * UE::FLinearBlockAllocatorThreadAccessor::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 356–387

```
358 Вызывает checkf(Size <= MAX_uint32 - sizeof(FLinearBlockAllocator::FBlock) * 2, TEXT("FLinearBlockAllocator does not support allocations of size ~4GB or more. We store BlockSizes as uint32."))
361 Вызывает check(Allocator)
363 Записывает в Alignment значение FMath::Max(Alignment, UE::LinearAllocator::DefaultAlignment)
364 Объявляет — void* Result = Allocator->TryAllocateFromBlock(Size, Alignment, LastHeader);
365 Если (Result)
367   Возвращает Result
370 Объявляет — FLinearBlockAllocator::FBlock* NewHeader;
372 Объявляет — FScopeLock FScopeLock(&Allocator->Lock);
373 Если (!Allocator->RequiresCustomAllocation(Size, Alignment))
375   Записывает в NewHeader значение Allocator->AddDefaultBlock()
376   Записывает в LastHeader значение NewHeader
378 Иначе
380   Записывает в NewHeader значение Allocator->AddCustomBlock(Size, Alignment)
384 Записывает в Result значение Allocator->TryAllocateFromBlock(Size, Alignment, NewHeader)
385 Вызывает check(Result)
386 Возвращает Result
```

<a id="sym-1198033"></a>

## GetPersistentLinearAllocator

Source/Runtime/Core/Private/Memory/LinearAllocator.cpp, строка 391 · function

```
FLinearAllocator & GetPersistentLinearAllocator()
```

Границы Ctags · строки 391–396

```
394 Объявляет — static FPersistentLinearAllocator GPersistentLinearAllocator(BuildSettings::GetPersistentAllocatorReserveSize() + 64 * 1024);
395 Возвращает GPersistentLinearAllocator
```

<a id="sym-1198034"></a>

## FArenaAllocState::FArenaAllocState

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 62 · function

```
FArenaAllocState::FArenaAllocState()
```

AST · строки 62–72

```
64 Цикл — for (int i = 1; i < (MaxArenaCount - 1); ++i)
66   Записывает в KnownArenas[i].NextFreeArenaIndex значение i + 1
69 Записывает в KnownArenas[MaxArenaCount - 1].NextFreeArenaIndex значение 0
71 Записывает в GKnownArenas значение KnownArenas
```

<a id="sym-1198035"></a>

## FArenaAllocState::~FArenaAllocState

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 74 · function

```
FArenaAllocState::~FArenaAllocState()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1198036"></a>

## ArenaTracker

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 81 · function

```
FArenaAllocState & ArenaTracker()
```

Границы Ctags · строки 81–98

```
86 Если (GTracker)
88   Возвращает *GTracker
91 Объявляет — static FArenaAllocState Tracker;
95 Вызывает GTracker.Store(&Tracker)
97 Возвращает Tracker
```

<a id="sym-1198037"></a>

## AllocArenaId

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 100 · function

```
uint16 AllocArenaId(FMemoryArena * Arena)
```

AST · строки 100–115

```
102 Объявляет — FArenaAllocState& Tracker = ArenaTracker();
104 Объявляет — FWriteScopeLock _(Tracker.Lock);
106 Объявляет — const uint64 NewArenaId = Tracker.NextFreeArenaIndex;
108 Вызывает check(NewArenaId < MaxArenaCount)
110 Объявляет — const uint64 NextFree = Tracker.KnownArenas[NewArenaId].NextFreeArenaIndex;
111 Записывает в Tracker.KnownArenas[NewArenaId].Arena значение Arena
112 Записывает в Tracker.NextFreeArenaIndex значение NextFree
114 Возвращает (uint16)NewArenaId
```

<a id="sym-1198038"></a>

## FreeArenaId

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 117 · function

```
void FreeArenaId(uint16 ArenaId,FMemoryArena * Arena)
```

AST · строки 117–127

```
119 Объявляет — FArenaAllocState& Tracker = ArenaTracker();
121 Объявляет — FWriteScopeLock _(Tracker.Lock);
123 Вызывает check(Tracker.KnownArenas[ArenaId].Arena == Arena)
125 Записывает в Tracker.KnownArenas[ArenaId].NextFreeArenaIndex значение Tracker.NextFreeArenaIndex
126 Записывает в Tracker.NextFreeArenaIndex значение ArenaId
```

<a id="sym-1198039"></a>

## FArenaPointer::Arena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 131 · function

```
FMemoryArena & FArenaPointer::Arena() const
```

Границы Ctags · строки 131–136

```
133 Объявляет — const uint16 Index = GetArenaIndex();
135 Возвращает *GKnownArenas[Index].Arena
```

<a id="sym-1198040"></a>

## FMemoryArena::FMemoryArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 140 · function

```
FMemoryArena::FMemoryArena()
```

AST · строки 140–143

```
142 Записывает в ArenaId значение AllocArenaId(this)
```

<a id="sym-1198041"></a>

## FMemoryArena::~FMemoryArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 145 · function

```
FMemoryArena::~FMemoryArena()
```

Передаёт управление FreeArenaId с аргументами ArenaId, this. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает FreeArenaId(ArenaId, this)
```

<a id="sym-1198042"></a>

## FMemoryArena::Alloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 151 · function

```
UE_RESTRICT UE_NOALIAS void * FMemoryArena::Alloc(SIZE_T Size,SIZE_T Alignment)
```

Возвращает результат InternalAlloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает InternalAlloc(Size, Alignment)
```

<a id="sym-1198043"></a>

## FMemoryArena::Free

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 156 · function

```
UE_NOALIAS void FMemoryArena::Free(const void * MemoryBlock)
```

AST · строки 156–164

```
158 Если (MemoryBlock == nullptr || ArenaFlags & FlagNoFree)
160   Завершает вызов без значения
163 Возвращает InternalFree(MemoryBlock, 0)
```

<a id="sym-1198044"></a>

## FMemoryArena::GetBlockSize

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 166 · function

```
SIZE_T FMemoryArena::GetBlockSize(const void * MemoryBlock) const
```

Возвращает результат InternalGetBlockSize с аргументами MemoryBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает InternalGetBlockSize(MemoryBlock)
```

<a id="sym-1198045"></a>

## FMemoryArena::GetDebugName

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 171 · function

```
const TCHAR * FMemoryArena::GetDebugName() const
```

Возвращает результат InternalGetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает InternalGetDebugName()
```

<a id="sym-1198046"></a>

## FMemoryArena::InternalFree

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 176 · function

```
void FMemoryArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1198047"></a>

## FMemoryArena::InternalGetDebugName

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 180 · function

```
const TCHAR * FMemoryArena::InternalGetDebugName() const
```

AST · строки 180–183

```
182 Возвращает TEXT("(unnamed)")
```

<a id="sym-1198048"></a>

## ArenaRealloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 187 · function

```
FArenaPointer ArenaRealloc(FMemoryArena * Arena,void * InPtr,SIZE_T OldSize,SIZE_T NewSize,SIZE_T Alignment)
```

AST · строки 187–211

```
189 Если (!Arena)
191   Возвращает FArenaPointer(FMemory::Realloc(InPtr, NewSize, Alignment), 0)
194 Если (!NewSize)
196   Вызывает Arena->Free(InPtr)
198   Возвращает FArenaPointer()
201 Объявляет — void* NewPtr = Arena->Alloc(NewSize, Alignment);
203 Если (InPtr)
205   Вызывает FMemory::Memcpy(NewPtr, InPtr, FMath::Min(OldSize, NewSize))
207   Вызывает Arena->Free(InPtr)
210 Возвращает FArenaPointer(NewPtr, Arena->ArenaId)
```

<a id="sym-1198049"></a>

## ArenaRealloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 213 · function

```
FArenaPointer ArenaRealloc(FArenaPointer InPtr,SIZE_T OldSize,SIZE_T NewSize,SIZE_T Alignment)
```

AST · строки 213–216

```
215 Возвращает ArenaRealloc(&InPtr.Arena(), InPtr.GetPointer(), OldSize, NewSize, Alignment)
```

<a id="sym-1198050"></a>

## FHeapArena::FHeapArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 222 · function

```
FHeapArena::FHeapArena()
```

AST · строки 222–225

```
224 Записывает в HeapHandle значение create_mspace(1024 * 1024, /* locked */ 1)
```

<a id="sym-1198051"></a>

## FHeapArena::~FHeapArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 227 · function

```
FHeapArena::~FHeapArena()
```

Передаёт управление destroy_mspace с аргументами HeapHandle. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает destroy_mspace(HeapHandle)
```

<a id="sym-1198052"></a>

## FHeapArena::InternalAlloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 232 · function

```
void * FHeapArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

Возвращает результат mspace_memalign с аргументами HeapHandle, Alignment, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает mspace_memalign(HeapHandle, Alignment, Size)
```

<a id="sym-1198053"></a>

## FHeapArena::InternalFree

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 237 · function

```
void FHeapArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

AST · строки 237–240

```
239 Возвращает mspace_free(HeapHandle, (void*) MemoryBlock)
```

<a id="sym-1198054"></a>

## FHeapArena::InternalGetBlockSize

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 242 · function

```
SIZE_T FHeapArena::InternalGetBlockSize(const void * MemoryBlock) const
```

Возвращает результат mspace_usable_size с аргументами MemoryBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает mspace_usable_size(MemoryBlock)
```

<a id="sym-1198055"></a>

## FHeapArena::InternalGetDebugName

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 247 · function

```
const TCHAR * FHeapArena::InternalGetDebugName() const
```

Возвращает результат TEXT с аргументами "HeapArena". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает TEXT("HeapArena")
```

<a id="sym-1198056"></a>

## FMallocArena::FMallocArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 256 · function

```
FMallocArena::FMallocArena()
```

AST · строки 256–258

```
257 Пустое тело функции.
```

<a id="sym-1198057"></a>

## FMallocArena::~FMallocArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 260 · function

```
FMallocArena::~FMallocArena()
```

AST · строки 260–262

```
261 Пустое тело функции.
```

<a id="sym-1198058"></a>

## FMallocArena::InternalAlloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 264 · function

```
void * FMallocArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

Возвращает результат FMemory::Malloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FMemory::Malloc(Size, Alignment)
```

<a id="sym-1198059"></a>

## FMallocArena::InternalFree

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 269 · function

```
void FMallocArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

AST · строки 269–272

```
271 Вызывает FMemory::Free(const_cast<void*>(MemoryBlock))
```

<a id="sym-1198060"></a>

## FMallocArena::InternalGetBlockSize

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 274 · function

```
SIZE_T FMallocArena::InternalGetBlockSize(const void * MemoryBlock) const
```

AST · строки 274–277

```
276 Возвращает FMemory::GetAllocSize(const_cast<void*>(MemoryBlock))
```

<a id="sym-1198061"></a>

## FMallocArena::InternalGetDebugName

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 279 · function

```
const TCHAR * FMallocArena::InternalGetDebugName() const
```

Возвращает результат TEXT с аргументами "MallocArena". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает TEXT("MallocArena")
```

<a id="sym-1198062"></a>

## FAnsiArena::FAnsiArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 288 · prototype

```
FAnsiArena::FAnsiArena()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1198063"></a>

## FAnsiArena::~FAnsiArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 289 · prototype

```
FAnsiArena::~FAnsiArena()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1198064"></a>

## FAnsiArena::InternalAlloc

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 291 · function

```
void * FAnsiArena::InternalAlloc(SIZE_T Size,SIZE_T Alignment)
```

Возвращает результат GAnsiMalloc.Malloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает GAnsiMalloc.Malloc(Size, Alignment)
```

<a id="sym-1198065"></a>

## FAnsiArena::InternalFree

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 296 · function

```
void FAnsiArena::InternalFree(const void * MemoryBlock,SIZE_T MemoryBlockSize)
```

AST · строки 296–299

```
298 Возвращает GAnsiMalloc.Free(const_cast<void*>(MemoryBlock))
```

<a id="sym-1198066"></a>

## FAnsiArena::InternalGetBlockSize

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 301 · function

```
SIZE_T FAnsiArena::InternalGetBlockSize(const void * MemoryBlock) const
```

AST · строки 301–306

```
303 Объявляет — SIZE_T Size = 0;
304 Вызывает GAnsiMalloc.GetAllocationSize(const_cast<void*>(MemoryBlock), /* out */ Size)
305 Возвращает Size
```

<a id="sym-1198067"></a>

## FAnsiArena::InternalGetDebugName

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 308 · function

```
const TCHAR * FAnsiArena::InternalGetDebugName() const
```

Возвращает результат TEXT с аргументами "AnsiArena". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает TEXT("AnsiArena")
```

<a id="sym-1198068"></a>

## FArenaMap::Initialize

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 340 · function

```
void FArenaMap::Initialize()
```

AST · строки 340–342

```
341 Пустое тело функции.
```

<a id="sym-1198069"></a>

## FArenaMap::Reset

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 344 · function

```
void FArenaMap::Reset()
```

AST · строки 344–357

```
346 Цикл — for (int i = 0; i < SubrangeCount; ++i)
348   Если (SubrangeArray* Subrange = GSubrangeArrays[i])
350     Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block(Subrange, sizeof(SubrangeArray));
352     Вызывает Block.FreeVirtual()
354     Записывает в GSubrangeArrays[i] значение nullptr
```

<a id="sym-1198070"></a>

## FArenaMap::SetRangeToArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 359 · function

```
void FArenaMap::SetRangeToArena(const void * VaBase,SIZE_T VaSize,FMemoryArena * ArenaPtr)
```

AST · строки 359–437

```
361 Если (VaSize < PageAlignment)
364   Вызывает PLATFORM_BREAK()
367 Если (VaSize & (PageAlignment - 1))
370   Вызывает PLATFORM_BREAK()
373 Объявляет — UPTRINT VaCursor = UPTRINT(VaBase);
374 Объявляет — const UPTRINT VaEnd = VaCursor + VaSize;
376 Если (VaCursor & (PageAlignment - 1))
379   Вызывает PLATFORM_BREAK()
382 Объявляет — const uint32 SubrangeStartIndex = (VaCursor >> SubrangeBits);
383 Объявляет — const uint32 SubrangeEndIndex = ((VaEnd - 1) >> SubrangeBits);
385 Если ((SubrangeStartIndex >= SubrangeCount) || (SubrangeEndIndex >= SubrangeCount))
388   Вызывает PLATFORM_BREAK()
392 Объявляет — auto SubrangeArrays = reinterpret_cast<std::atomic<SubrangeArray*>*>(&GSubrangeArrays[0]);
396 Цикл — for (uint32 CurrentSubrange = SubrangeStartIndex; CurrentSubrange <= SubrangeEndIndex; ++CurrentSubrange)
398   Объявляет — SubrangeArray* Subrange = SubrangeArrays[CurrentSubrange].load(std::memory_order_acquire);
400   Если (!Subrange)
404     Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock Block = FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(sizeof(SubrangeArray));
405     Вызывает Block.Commit()
409     Записывает в Subrange значение reinterpret_cast<SubrangeArray*>(Block.GetVirtualPointer())
411     Объявляет — SubrangeArray* NullRange = nullptr;
413     Если (!SubrangeArrays[CurrentSubrange].compare_exchange_strong(NullRange, Subrange, std::memory_order_acq_rel))
416       Вызывает Block.FreeVirtual()
418       Записывает в Subrange значение SubrangeArrays[CurrentSubrange].load(std::memory_order_acquire)
424   Объявляет — const UPTRINT VaSubrangeEnd = (CurrentSubrange + 1) * (1 << SubrangeBits);
425   Объявляет — const UPTRINT VaSegmentEnd = FMath::Min(VaEnd, VaSubrangeEnd);
427   Объявляет — const SIZE_T StartIndex = (VaCursor >> PageBits) & (PagesInSubrange - 1);
428   Объявляет — const SIZE_T EndIndex = ((VaSegmentEnd - 1) >> PageBits) & (PagesInSubrange - 1);
430   Цикл — for (SIZE_T i = StartIndex; i <= EndIndex; ++i)
432     Записывает в (*Subrange)[i] значение ArenaPtr
435   Записывает в VaCursor значение VaSegmentEnd
```

<a id="sym-1198071"></a>

## FArenaMap::ClearRange

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 439 · function

```
void FArenaMap::ClearRange(const void * VaBase,SIZE_T VaSize)
```

Передаёт управление SetRangeToArena с аргументами VaBase, VaSize, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает SetRangeToArena(VaBase, VaSize, nullptr)
```

<a id="sym-1198072"></a>

## FArenaMap::MapPtrToArena

Source/Runtime/Core/Private/Memory/MemoryArena.cpp, строка 444 · function

```
FMemoryArena * FArenaMap::MapPtrToArena(const void * VaBase)
```

AST · строки 444–470

```
446 Объявляет — const UPTRINT VaPtr = UPTRINT(VaBase);
448 Объявляет — const SIZE_T SubrangeIndex = (VaPtr >> SubrangeBits);
450 Если (SubrangeIndex >= SubrangeCount)
452   Вызывает PLATFORM_BREAK()
456 Объявляет — auto SubrangeArrays = reinterpret_cast<std::atomic<SubrangeArray*>*>(&GSubrangeArrays[0]);
458 Объявляет — SubrangeArray* Subrange = SubrangeArrays[SubrangeIndex].load(std::memory_order_acquire);
460 Если (Subrange)
462   Объявляет — const SIZE_T PageIndex = (VaPtr >> PageBits) & (PageAlignment - 1);
464   Объявляет — FMemoryArena* PageArena = (*Subrange)[PageIndex];
466   Возвращает PageArena
469 Возвращает nullptr
```

<a id="sym-1198073"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 14 · function

```
UE::SharedBuffer::Private::TBufferOwnerPtr::TBufferOwnerPtr(FBufferOwner * const InOwner)
```

AST с фрагментами · строки 14–23

```
15 Инициализирует — : Owner(InOwner)
17 Если (InOwner)
19   Вызывает checkf(!FOps::HasRef(*InOwner), TEXT("FBufferOwner is referenced by another TBufferOwnerPtr. ") TEXT("Construct this from an existing pointer instead of a raw pointer."))
21   Вызывает FOps::AddRef(*InOwner)
```

<a id="sym-1198074"></a>

## UE::SharedBuffer::Private::TBufferOwnerPtr::Reset

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 26 · function

```
void UE::SharedBuffer::Private::TBufferOwnerPtr::Reset()
```

AST · строки 26–30

```
28 Вызывает FOps::Release(Owner)
29 Записывает в Owner значение nullptr
```

<a id="sym-1198075"></a>

## UE::SharedBuffer::Private::FBufferOwnerHeap::FBufferOwnerHeap

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 37 · function

```
UE::SharedBuffer::Private::FBufferOwnerHeap::FBufferOwnerHeap(uint64 Size)
```

AST · строки 37–42

```
38 Инициализирует — : FBufferOwner(FMemory::Malloc(Size), Size)
40 Вызывает SetIsMaterialized()
41 Вызывает SetIsOwned()
```

<a id="sym-1198076"></a>

## UE::SharedBuffer::Private::FBufferOwnerHeap::FreeBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 45 · function

```
void UE::SharedBuffer::Private::FBufferOwnerHeap::FreeBuffer()
```

AST · строки 45–48

```
47 Вызывает FMemory::Free(GetData())
```

<a id="sym-1198077"></a>

## UE::SharedBuffer::Private::FBufferOwnerView::FBufferOwnerView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 54 · function

```
UE::SharedBuffer::Private::FBufferOwnerView::FBufferOwnerView(void * Data,uint64 Size)
```

AST · строки 54–58

```
55 Инициализирует — : FBufferOwner(Data, Size)
57 Вызывает SetIsMaterialized()
```

<a id="sym-1198078"></a>

## UE::SharedBuffer::Private::FBufferOwnerView::FBufferOwnerView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 60 · function

```
UE::SharedBuffer::Private::FBufferOwnerView::FBufferOwnerView(const void * Data,uint64 Size)
```

AST · строки 60–64

```
61 Инициализирует — : FBufferOwnerView(const_cast<void*>(Data), Size)
63 Вызывает SetIsImmutable()
```

<a id="sym-1198079"></a>

## UE::SharedBuffer::Private::FBufferOwnerView::FreeBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 67 · function

```
void UE::SharedBuffer::Private::FBufferOwnerView::FreeBuffer()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1198080"></a>

## UE::SharedBuffer::Private::FBufferOwnerOuterView::FBufferOwnerOuterView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 76 · function

```
UE::SharedBuffer::Private::FBufferOwnerOuterView::FBufferOwnerOuterView(void * Data,uint64 Size,OuterBufferType && InOuterBuffer)
```

AST · строки 76–87

```
77 Инициализирует — : FBufferOwner(Data, Size) , OuterBuffer(Forward<OuterBufferType>(InOuterBuffer))
80 Вызывает check(OuterBuffer.GetView().Contains(MakeMemoryView(GetData(), GetSize())))
81 Вызывает SetIsMaterialized()
82 Вызывает SetIsImmutable()
83 Если (OuterBuffer.IsOwned())
85   Вызывает SetIsOwned()
```

<a id="sym-1198081"></a>

## UE::SharedBuffer::Private::FBufferOwnerOuterView::FreeBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 90 · function

```
void UE::SharedBuffer::Private::FBufferOwnerOuterView::FreeBuffer()
```

Передаёт управление OuterBuffer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OuterBuffer.Reset()
```

<a id="sym-1198082"></a>

## FUniqueBuffer::Alloc

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 103 · function

```
FUniqueBuffer FUniqueBuffer::Alloc(uint64 InSize)
```

AST · строки 103–106

```
105 Возвращает FUniqueBuffer(new UE::SharedBuffer::Private::FBufferOwnerHeap(InSize))
```

<a id="sym-1198083"></a>

## FUniqueBuffer::AllocZeroed

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 108 · function

```
FUniqueBuffer FUniqueBuffer::AllocZeroed(uint64 InSize)
```

AST · строки 108–113

```
110 Объявляет — FUniqueBuffer Buffer = Alloc(InSize);
111 Вызывает FMemory::Memzero(Buffer.GetData(), Buffer.GetSize())
112 Возвращает Buffer
```

<a id="sym-1198084"></a>

## FUniqueBuffer::Clone

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 115 · function

```
FUniqueBuffer FUniqueBuffer::Clone(FMemoryView View)
```

AST · строки 115–120

```
117 Объявляет — FUniqueBuffer Buffer = Alloc(View.GetSize());
118 Вызывает Buffer.GetView().CopyFrom(View)
119 Возвращает Buffer
```

<a id="sym-1198085"></a>

## FUniqueBuffer::Clone

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 122 · function

```
FUniqueBuffer FUniqueBuffer::Clone(const void * Data,uint64 Size)
```

AST · строки 122–125

```
124 Возвращает Clone(MakeMemoryView(Data, Size))
```

<a id="sym-1198086"></a>

## FUniqueBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 127 · function

```
FUniqueBuffer FUniqueBuffer::MakeView(FMutableMemoryView View)
```

AST · строки 127–130

```
129 Возвращает MakeView(View.GetData(), View.GetSize())
```

<a id="sym-1198087"></a>

## FUniqueBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 132 · function

```
FUniqueBuffer FUniqueBuffer::MakeView(void * Data,uint64 Size)
```

AST · строки 132–135

```
134 Возвращает FUniqueBuffer(new UE::SharedBuffer::Private::FBufferOwnerView(Data, Size))
```

<a id="sym-1198088"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 137 · function

```
FUniqueBuffer::FUniqueBuffer(FBufferOwner * InOwner)
```

AST · строки 137–140

```
138 Инициализирует — : Owner(InOwner)
139 Пустое тело функции.
```

<a id="sym-1198089"></a>

## FUniqueBuffer::FUniqueBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 142 · function

```
FUniqueBuffer::FUniqueBuffer(FOwnerPtrType && SharedOwner)
```

AST · строки 142–145

```
143 Инициализирует — : Owner(MoveTemp(SharedOwner))
144 Пустое тело функции.
```

<a id="sym-1198090"></a>

## FUniqueBuffer::Reset

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 147 · function

```
void FUniqueBuffer::Reset()
```

Передаёт управление Owner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Owner.Reset()
```

<a id="sym-1198091"></a>

## FUniqueBuffer::MakeOwned

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 152 · function

```
FUniqueBuffer FUniqueBuffer::MakeOwned()
```

AST · строки 152–155

```
154 Возвращает IsOwned() ? MoveTemp(*this) : Clone(GetView())
```

<a id="sym-1198092"></a>

## FUniqueBuffer::Materialize

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 157 · function

```
void FUniqueBuffer::Materialize() const
```

AST · строки 157–163

```
159 Если (Owner)
161   Вызывает Owner->Materialize()
```

<a id="sym-1198093"></a>

## FUniqueBuffer::MoveToShared

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 165 · function

```
FSharedBuffer FUniqueBuffer::MoveToShared()
```

AST · строки 165–168

```
167 Возвращает FSharedBuffer(ToPrivateOwnerPtr(MoveTemp(*this)))
```

<a id="sym-1198094"></a>

## MakeSharedBufferViewWithOuter

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 173 · function

```
FSharedBuffer MakeSharedBufferViewWithOuter(FMemoryView View,OuterBufferType && OuterBuffer)
```

AST · строки 173–185

```
175 Если (OuterBuffer.IsNull())
177   Возвращает FSharedBuffer::MakeView(View)
179 Если (View == OuterBuffer.GetView())
181   Возвращает Forward<OuterBufferType>(OuterBuffer)
183 Возвращает FSharedBuffer(new UE::SharedBuffer::Private::FBufferOwnerOuterView( const_cast<void*>(View.GetData()), View.GetSize(), Forward<OuterBufferType>(OuterBuffer)))
```

<a id="sym-1198095"></a>

## FSharedBuffer::Clone

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 187 · function

```
FSharedBuffer FSharedBuffer::Clone(FMemoryView View)
```

AST · строки 187–190

```
189 Возвращает FUniqueBuffer::Clone(View).MoveToShared()
```

<a id="sym-1198096"></a>

## FSharedBuffer::Clone

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 192 · function

```
FSharedBuffer FSharedBuffer::Clone(const void * Data,uint64 Size)
```

AST · строки 192–195

```
194 Возвращает FUniqueBuffer::Clone(Data, Size).MoveToShared()
```

<a id="sym-1198097"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 197 · function

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View)
```

AST · строки 197–200

```
199 Возвращает MakeView(View.GetData(), View.GetSize())
```

<a id="sym-1198098"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 202 · function

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View,FSharedBuffer && OuterBuffer)
```

AST · строки 202–205

```
204 Возвращает MakeSharedBufferViewWithOuter(View, MoveTemp(OuterBuffer))
```

<a id="sym-1198099"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 207 · function

```
FSharedBuffer FSharedBuffer::MakeView(FMemoryView View,const FSharedBuffer & OuterBuffer)
```

Возвращает результат MakeSharedBufferViewWithOuter с аргументами View, OuterBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает MakeSharedBufferViewWithOuter(View, OuterBuffer)
```

<a id="sym-1198100"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 212 · function

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size)
```

AST · строки 212–215

```
214 Возвращает FSharedBuffer(new UE::SharedBuffer::Private::FBufferOwnerView(Data, Size))
```

<a id="sym-1198101"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 217 · function

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size,FSharedBuffer && OuterBuffer)
```

AST · строки 217–220

```
219 Возвращает MakeSharedBufferViewWithOuter(MakeMemoryView(Data, Size), MoveTemp(OuterBuffer))
```

<a id="sym-1198102"></a>

## FSharedBuffer::MakeView

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 222 · function

```
FSharedBuffer FSharedBuffer::MakeView(const void * Data,uint64 Size,const FSharedBuffer & OuterBuffer)
```

AST · строки 222–225

```
224 Возвращает MakeSharedBufferViewWithOuter(MakeMemoryView(Data, Size), OuterBuffer)
```

<a id="sym-1198103"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 227 · function

```
FSharedBuffer::FSharedBuffer(FBufferOwner * InOwner)
```

AST · строки 227–230

```
228 Инициализирует — : Owner(InOwner)
229 Пустое тело функции.
```

<a id="sym-1198104"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 232 · function

```
FSharedBuffer::FSharedBuffer(FOwnerPtrType && SharedOwner)
```

AST · строки 232–235

```
233 Инициализирует — : Owner(MoveTemp(SharedOwner))
234 Пустое тело функции.
```

<a id="sym-1198105"></a>

## FSharedBuffer::FSharedBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 237 · function

```
FSharedBuffer::FSharedBuffer(const FWeakOwnerPtrType & WeakOwner)
```

AST · строки 237–240

```
238 Инициализирует — : Owner(WeakOwner)
239 Пустое тело функции.
```

<a id="sym-1198106"></a>

## FSharedBuffer::Reset

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 242 · function

```
void FSharedBuffer::Reset()
```

Передаёт управление Owner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Owner.Reset()
```

<a id="sym-1198107"></a>

## FSharedBuffer::MakeOwned

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 247 · function

```
FSharedBuffer FSharedBuffer::MakeOwned() const
```

AST · строки 247–250

```
249 Возвращает IsOwned() ? *this : Clone(GetView())
```

<a id="sym-1198108"></a>

## FSharedBuffer::MakeOwned

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 252 · function

```
FSharedBuffer FSharedBuffer::MakeOwned()
```

AST · строки 252–255

```
254 Возвращает IsOwned() ? MoveTemp(*this) : Clone(GetView())
```

<a id="sym-1198109"></a>

## FSharedBuffer::Materialize

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 257 · function

```
void FSharedBuffer::Materialize() const
```

AST · строки 257–263

```
259 Если (Owner)
261   Вызывает Owner->Materialize()
```

<a id="sym-1198110"></a>

## FSharedBuffer::MoveToUnique

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 265 · function

```
FUniqueBuffer FSharedBuffer::MoveToUnique()
```

AST · строки 265–276

```
267 Объявляет — FOwnerPtrType ExistingOwner = ToPrivateOwnerPtr(MoveTemp(*this));
268 Если (!ExistingOwner || ExistingOwner->IsUniqueOwnedMutable())
270   Возвращает FUniqueBuffer(MoveTemp(ExistingOwner))
272 Иначе
274   Возвращает FUniqueBuffer::Clone(ExistingOwner->GetData(), ExistingOwner->GetSize())
```

<a id="sym-1198111"></a>

## FWeakSharedBuffer::FWeakSharedBuffer

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 280 · function

```
FWeakSharedBuffer::FWeakSharedBuffer(const FSharedBuffer & Buffer)
```

AST · строки 280–283

```
281 Инициализирует — : Owner(ToPrivateOwnerPtr(Buffer))
282 Пустое тело функции.
```

<a id="sym-1198112"></a>

## FWeakSharedBuffer::operator =

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 285 · function

```
FWeakSharedBuffer & FWeakSharedBuffer::operator =(const FSharedBuffer & Buffer)
```

Границы Ctags · строки 285–289

```
287 Записывает в Owner значение ToPrivateOwnerPtr(Buffer)
288 Возвращает *this
```

<a id="sym-1198113"></a>

## FWeakSharedBuffer::Reset

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 291 · function

```
void FWeakSharedBuffer::Reset()
```

Передаёт управление Owner.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает Owner.Reset()
```

<a id="sym-1198114"></a>

## FWeakSharedBuffer::Pin

Source/Runtime/Core/Private/Memory/SharedBuffer.cpp, строка 296 · function

```
FSharedBuffer FWeakSharedBuffer::Pin() const
```

Возвращает результат FSharedBuffer с аргументами Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает FSharedBuffer(Owner)
```

<a id="sym-1198115"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 11 · prototype

```
LLM_DEFINE_TAG(VirtualStackAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1198116"></a>

## OffsetPointer

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 13 · function

```
T * OffsetPointer(T * Start,size_t Offset)
```

AST · строки 13–16

```
15 Возвращает reinterpret_cast<T*>(reinterpret_cast<intptr_t>(Start) + Offset)
```

<a id="sym-1198117"></a>

## PointerDifference

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 18 · function

```
ptrdiff_t PointerDifference(T * End,U * Start)
```

AST · строки 18–21

```
20 Возвращает static_cast<ptrdiff_t>(reinterpret_cast<intptr_t>(End) - reinterpret_cast<intptr_t>(Start))
```

<a id="sym-1198118"></a>

## FScopedStackAllocatorBookmark::~FScopedStackAllocatorBookmark

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 23 · function

```
FScopedStackAllocatorBookmark::~FScopedStackAllocatorBookmark()
```

AST · строки 23–30

```
25 Если (RestorePointer != nullptr)
27   Вызывает check(Owner != nullptr)
28   Вызывает Owner->Free(RestorePointer)
```

<a id="sym-1198119"></a>

## FVirtualStackAllocator::FVirtualStackAllocator

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 33 · function

```
UE_AUTORTFM_NOAUTORTFM FVirtualStackAllocator::FVirtualStackAllocator(size_t RequestedStackSize,EVirtualStackAllocatorDecommitMode Mode)
```

AST · строки 33–50

```
34 Инициализирует — : PageSize(FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()), DecommitMode(Mode)
37 Записывает в TotalReservationSize значение Align(RequestedStackSize, PageSize)
39 Если (TotalReservationSize > 0)
41   Записывает в VirtualMemory значение FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(TotalReservationSize)
42   Записывает в NextUncommittedPage значение VirtualMemory.GetVirtualPointer()
43   Записывает в NextAllocationStart значение NextUncommittedPage
44   Записывает в RecentHighWaterMark значение NextUncommittedPage
46   Ветка препроцессора — #if PLATFORM_HAS_ASAN_INCLUDE && !UE_AUTORTFM // Disable poisoning when running with AutoRTFM, as poisoning cannot be safely rolled back.
47     Вызывает ASAN_POISON_MEMORY_REGION(NextUncommittedPage, TotalReservationSize)
```

<a id="sym-1198120"></a>

## FVirtualStackAllocator::~FVirtualStackAllocator

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 53 · function

```
UE_AUTORTFM_NOAUTORTFM FVirtualStackAllocator::~FVirtualStackAllocator()
```

AST · строки 53–60

```
55 Вызывает check(GetAllocatedBytes() == 0)
56 Если (NextUncommittedPage != nullptr)
58   Вызывает VirtualMemory.FreeVirtual()
```

<a id="sym-1198121"></a>

## FVirtualStackAllocator::Allocate

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 62 · function

```
void * FVirtualStackAllocator::Allocate(size_t Size,size_t Alignment)
```

AST с фрагментами · строки 62–107

```
64 Объявляет — void* const AllocationStart = Align(NextAllocationStart, Alignment);
65 Если (Size > 0)
67   Объявляет — void* const AllocationEnd = OffsetPointer(AllocationStart, Size);
68   Объявляет — void* const UsableMemoryEnd = OffsetPointer(VirtualMemory.GetVirtualPointer(), TotalReservationSize - PageSize);
70   Если (AllocationEnd > UsableMemoryEnd)
72     Вызывает FPlatformMemory::OnOutOfMemory(Size, Alignment)
76   Операция — UE_AUTORTFM_OPEN { // After the high water mark is established, needing to commit pages should be rare. if (UNLIKELY(AllocationEnd > NextUncommittedPage)) { // We need to commit some more pages. Let's see how many
				uintptr_t RequiredAdditionalCommit = PointerDifference(AllocationEnd, NextUncommittedPage);
				// CommitByPtr doesn't round up the size for you size_t SizeToCommit = Align(RequiredAdditionalCommit, PageSize); // We must commit new pages in the open, and pages will (harmlessly) remain committed even if the AutoRTFM transaction is aborted. VirtualMemory.CommitByPtr(NextUncommittedPage, SizeToCommit); LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, NextUncommittedPage, SizeToCommit, LLM_TAG_NAME(VirtualStackAllocator))); NextUncommittedPage = Align(AllocationEnd, PageSize); }
93   Если ((char*)AllocationEnd > (char*)RecentHighWaterMark)
95     Записывает в RecentHighWaterMark значение Align(AllocationEnd, PageSize)
97 Операция — ;
99 Записывает в NextAllocationStart значение AllocationEnd
101 Ветка препроцессора — #if PLATFORM_HAS_ASAN_INCLUDE && !UE_AUTORTFM // Disable poisoning when running with AutoRTFM, as poisoning cannot be safely rolled back.
102   Вызывает ASAN_UNPOISON_MEMORY_REGION(AllocationStart, Size)
```

<a id="sym-1198122"></a>

## FVirtualStackAllocator::DecommitUnusedPages

Source/Runtime/Core/Private/Memory/VirtualStackAllocator.cpp, строка 110 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FVirtualStackAllocator::DecommitUnusedPages()
```

AST · строки 110–136

```
113 Вызывает check(NextAllocationStart == VirtualMemory.GetVirtualPointer())
115 Если (DecommitMode == EVirtualStackAllocatorDecommitMode::AllOnStackEmpty)
117   Вызывает VirtualMemory.Decommit()
118   Записывает в NextUncommittedPage значение VirtualMemory.GetVirtualPointer()
120 Иначе
120   Если (DecommitMode == EVirtualStackAllocatorDecommitMode::ExcessOnStackEmpty)
123     Объявляет — ptrdiff_t AmountToFree = (intptr_t)NextUncommittedPage - (intptr_t)RecentHighWaterMark;
127     Объявляет — ptrdiff_t MinimumToDecommit = PointerDifference(NextUncommittedPage, VirtualMemory.GetVirtualPointer()) / 4;
128     Если (AmountToFree > MinimumToDecommit)
131       Вызывает VirtualMemory.DecommitByPtr(RecentHighWaterMark, AmountToFree)
132       Записывает в NextUncommittedPage значение RecentHighWaterMark
135 Записывает в RecentHighWaterMark значение VirtualMemory.GetVirtualPointer()
```

<a id="sym-1198123"></a>

## FMicrosoftReadRequestWorker::FMicrosoftReadRequestWorker

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 22 · function

```
FMicrosoftReadRequestWorker::FMicrosoftReadRequestWorker(FMicrosoftReadRequest * InReadRequest)
```

AST · строки 22–25

```
23 Инициализирует — : ReadRequest(*InReadRequest)
24 Пустое тело функции.
```

<a id="sym-1198124"></a>

## FMicrosoftReadRequestWorker::DoWork

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 26 · prototype

```
void FMicrosoftReadRequestWorker::DoWork()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198139)

<a id="sym-1198125"></a>

## FMicrosoftReadRequestWorker::GetStatId

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 27 · function

```
TStatId FMicrosoftReadRequestWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMicrosoftReadRequestWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMicrosoftReadRequestWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1198126"></a>

## GetIOPooledEvent

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 35 · function

```
HANDLE GetIOPooledEvent()
```

AST · строки 35–45

```
37 Объявляет — void *Popped = MicrosoftAsyncIOEventPool.Pop();
38 Объявляет — HANDLE Result = Popped ? (HANDLE)UPTRINT(Popped) : INVALID_HANDLE_VALUE;
39 Если (Result == INVALID_HANDLE_VALUE)
41   Записывает в Result значение CreateEvent(nullptr, true, 0, nullptr)
42   Вызывает check((void*)(UPTRINT)Result)
44 Возвращает Result
```

<a id="sym-1198127"></a>

## FreeIOPooledEvent

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 47 · function

```
void FreeIOPooledEvent(HANDLE ToFree)
```

AST · строки 47–52

```
49 Вызывает check(ToFree != INVALID_HANDLE_VALUE && (void*)(UPTRINT)ToFree)
50 Вызывает ResetEvent(ToFree)
51 Вызывает MicrosoftAsyncIOEventPool.Push((void*)(UPTRINT)ToFree)
```

<a id="sym-1198128"></a>

## FMicrosoftReadRequest::FMicrosoftReadRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 69 · function

```
FMicrosoftReadRequest::FMicrosoftReadRequest(FMicrosoftAsyncReadFileHandle * InOwner,FAsyncFileCallBack * CompleteCallback,uint8 * InUserSuppliedMemory,int64 InOffset,int64 InBytesToRead,int64 InFileSize,HANDLE InHandle,EAsyncIOPriorityAndFlags InPriorityAndFlags)
```

AST · строки 69–151

```
70 Инициализирует — : IAsyncReadRequest(CompleteCallback, false, InUserSuppliedMemory) , Task(nullptr) , Owner(InOwner) , Offset(InOffset) , BytesToRead(InBytesToRead) , FileSize(InFileSize) , FileHandle(InHandle) , PriorityAndFlags(InPriorityAndFlags) , TempMemory(nullptr)
80 Вызывает FMemory::Memzero(OverlappedIO)
81 Записывает в OverlappedIO.hEvent значение INVALID_HANDLE_VALUE
82 Вызывает check(Offset >= 0 && BytesToRead > 0)
83 Если (BytesToRead == MAX_int64)
85   Записывает в BytesToRead значение FileSize - Offset
86   Вызывает check(BytesToRead > 0)
88 Записывает в AlignedOffset значение Offset
89 Записывает в AlignedBytesToRead значение BytesToRead
90 Если (CheckForPrecache())
92   Вызывает SetComplete()
94 Иначе
96   Записывает в AlignedOffset значение AlignDown(Offset, 4096)
97   Записывает в AlignedBytesToRead значение Align(Offset + BytesToRead, 4096) - AlignedOffset
98   Вызывает check(AlignedOffset >= 0 && AlignedBytesToRead > 0)
100   Объявляет — bool bMemoryHasBeenAcquired = bUserSuppliedMemory;
101   Если (bUserSuppliedMemory && (AlignedOffset != Offset || AlignedBytesToRead != BytesToRead))
103     Объявляет — static int32 NumMessages = 0;
104     Если (NumMessages < 10)
106       Операция — NumMessages++
107       Вызывает UE_LOGF(LogTemp, Log, "FMicrosoftReadRequest request was not aligned. This is expected with loose files, but not a pak file.")
109     Иначе
109       Если (NumMessages == 10)
111         Операция — NumMessages++
112         Вызывает UE_LOGF(LogTemp, Log, "LAST NOTIFICATION THIS RUN: FMicrosoftReadRequest request was not aligned.")
114     Записывает в TempMemory значение (uint8*)FMemory::Malloc(AlignedBytesToRead)
115     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, AlignedBytesToRead)
117   Иначе
117     Если (!bMemoryHasBeenAcquired)
119       Вызывает check(!Memory)
120       Записывает в Memory значение (uint8*)FMemory::Malloc(AlignedBytesToRead)
121       Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, AlignedBytesToRead)
123   Вызывает check(Memory)
124   Объявляет — uint32 NumRead = 0;
126   Если (Offset + BytesToRead > FileSize || AlignedOffset < 0 || AlignedBytesToRead < 1)
128     Вызывает UE_LOGF(LogTemp, Fatal, "FMicrosoftReadRequest bogus request Offset = %lld BytesToRead = %lld AlignedOffset = %lld AlignedBytesToRead = %lld FileSize = %lld File = %ls", Offset, BytesToRead, AlignedOffset, AlignedBytesToRead, FileSize, GetFileNameForErrorMessagesAndPanicRetry())
132   Объявляет — ULARGE_INTEGER LI;
133   Записывает в LI.QuadPart значение AlignedOffset
134   Записывает в OverlappedIO.Offset значение LI.LowPart
135   Записывает в OverlappedIO.OffsetHigh значение LI.HighPart
137   Записывает в OverlappedIO.hEvent значение GetIOPooledEvent()
138   Вызывает TRACE_PLATFORMFILE_BEGIN_READ(&OverlappedIO, FileHandle, AlignedOffset, AlignedBytesToRead)
139   Если (!ReadFile(FileHandle, TempMemory ? TempMemory : Memory, AlignedBytesToRead, (LPDWORD)&NumRead, &OverlappedIO))
141     Объявляет — uint32 ErrorCode = GetLastError();
142     Если (ErrorCode != ERROR_IO_PENDING)
144       Вызывает UE_LOGF(LogTemp, Fatal, "FMicrosoftReadRequest ReadFile Failed! Error code = %x", ErrorCode)
148   Записывает в Task значение new FAsyncTask<FMicrosoftReadRequestWorker>(this)
149   Вызывает Start()
```

<a id="sym-1198129"></a>

## FMicrosoftReadRequest::~FMicrosoftReadRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 152 · prototype

```
FMicrosoftReadRequest::~FMicrosoftReadRequest()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198154)

<a id="sym-1198130"></a>

## FMicrosoftReadRequest::CheckForPrecache

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 154 · prototype

```
bool FMicrosoftReadRequest::CheckForPrecache()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198155)

<a id="sym-1198131"></a>

## FMicrosoftReadRequest::GetFileNameForErrorMessagesAndPanicRetry

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 155 · prototype

```
const TCHAR * FMicrosoftReadRequest::GetFileNameForErrorMessagesAndPanicRetry()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198156)

<a id="sym-1198132"></a>

## FMicrosoftReadRequest::PerformRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 157 · function

```
void FMicrosoftReadRequest::PerformRequest()
```

AST · строки 157–254

```
160 Ветка препроцессора — #if 0
161   Если (!HasOverlappedIoCompleted(&OverlappedIO))
163     Вызывает WaitForSingleObject(OverlappedIO.hEvent, 0)
166 Вызывает check(AlignedOffset <= Offset)
167 Объявляет — uint32 BytesRead = 0;
169 Объявляет — bool bFailed = false;
170 Объявляет — FString FailedMessage;
172 Объявляет — extern bool GTriggerFailedMicrosoftRead;
174 Если (GTriggerFailedMicrosoftRead || !GetOverlappedResult(FileHandle, &OverlappedIO, (LPDWORD)&BytesRead, TRUE))
176   Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, 0)
177   Записывает в GTriggerFailedMicrosoftRead значение false
178   Объявляет — uint32 ErrorCode = GetLastError();
179   Записывает в FailedMessage значение FString::Printf(TEXT("FMicrosoftReadRequest GetOverlappedResult Code = %x Offset = %lld Size = %lld FileSize = %lld File = %s"), ErrorCode, AlignedOffset, AlignedBytesToRead, FileSize, GetFileNameForErrorMessagesAndPanicRetry())
180   Записывает в bFailed значение true
182 Иначе
184   Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, BytesRead)
186 Если (!bFailed && int64(BytesRead) < BytesToRead + (Offset - AlignedOffset))
188   Объявляет — uint32 ErrorCode = GetLastError();
189   Записывает в FailedMessage значение FString::Printf(TEXT("FMicrosoftReadRequest Short Read Code = %x BytesRead = %lld Offset = %lld AlignedOffset = %lld BytesToRead = %lld Size = %lld File = %s"), ErrorCode, int64(BytesRead), Offset, AlignedOffset, BytesToRead, FileSize, GetFileNameForErrorMessagesAndPanicRetry())
190   Записывает в bFailed значение true
193 Если (bFailed)
195   Вызывает UE_LOGF(LogTemp, Error, "Bad read, retrying %ls", *FailedMessage)
197   Цикл — for (int32 Try = 0; bFailed && Try < 10; Try++)
199     Ветка препроцессора — #if USE_WINAPI_CREATEFILE2
200       Объявляет — DWORD Access = GENERIC_READ;
201       Объявляет — DWORD WinFlags = FILE_SHARE_READ;
202       Объявляет — DWORD Create = OPEN_EXISTING;
203       Объявляет — CREATEFILE2_EXTENDED_PARAMETERS Params = { 0 };
204       Записывает в Params.dwSize значение sizeof(CREATEFILE2_EXTENDED_PARAMETERS)
205       Записывает в Params.dwFileAttributes значение FILE_ATTRIBUTE_READONLY
206       Записывает в Params.dwFileFlags значение FILE_FLAG_NO_BUFFERING
207       Записывает в Params.dwSecurityQosFlags значение SECURITY_ANONYMOUS
208       Объявляет — HANDLE Handle = CreateFile2(GetFileNameForErrorMessagesAndPanicRetry(), Access, WinFlags, Create, &Params);
209       Ветка препроцессора — #else
210         Объявляет — uint32 Access = GENERIC_READ;
211         Объявляет — uint32 WinFlags = FILE_SHARE_READ;
212         Объявляет — uint32 Create = OPEN_EXISTING;
213         Объявляет — HANDLE Handle = CreateFileW(GetFileNameForErrorMessagesAndPanicRetry(), Access, WinFlags, NULL, Create, FILE_ATTRIBUTE_NORMAL, NULL);
215     Если (Handle != INVALID_HANDLE_VALUE )
217       Объявляет — ULARGE_INTEGER LI;
218       Записывает в LI.QuadPart значение AlignedOffset
219       Вызывает CA_SUPPRESS(6001)
220       Если (SetFilePointer(Handle, LI.LowPart, (PLONG)&LI.HighPart, FILE_BEGIN) == INVALID_SET_FILE_POINTER)
222         Объявляет — uint32 ErrorCode = GetLastError();
223         Вызывает UE_LOGF(LogTemp, Error, "Failed to seek for retry. %x", ErrorCode )
225       Иначе
225         Если (ReadFile(Handle, TempMemory ? TempMemory : Memory, AlignedBytesToRead, (LPDWORD)&BytesRead, nullptr) && !(int64(BytesRead) < BytesToRead + (Offset - AlignedOffset)))
228           Записывает в bFailed значение false
230         Иначе
232           Объявляет — uint32 ErrorCode = GetLastError();
233           Вызывает UE_LOGF(LogTemp, Error, "Failed to read for retry. %x", ErrorCode )
235       Вызывает CloseHandle(Handle)
237     Иначе
239       Объявляет — uint32 ErrorCode = GetLastError();
240       Вызывает UE_LOGF(LogTemp, Error, "Failed to open handle for retry. %x", ErrorCode )
242     Если (bFailed && Try < 9)
244       Вызывает FPlatformProcess::Sleep(.2f)
248 Если (bFailed)
250   Вызывает UE_LOGF(LogTemp, Fatal, "Unable to recover from a bad read: %ls", *FailedMessage)
253 Вызывает FinalizeReadAndSetComplete()
```

<a id="sym-1198133"></a>

## FMicrosoftReadRequest::FinalizeReadAndSetComplete

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 256 · function

```
void FMicrosoftReadRequest::FinalizeReadAndSetComplete()
```

AST · строки 256–271

```
258 Вызывает check(Memory)
259 Если (TempMemory)
261   Вызывает FMemory::Memcpy(Memory, TempMemory + (Offset - AlignedOffset), BytesToRead)
262   Вызывает FMemory::Free(TempMemory)
263   Записывает в TempMemory значение nullptr
264   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, AlignedBytesToRead)
266 Иначе
266   Если (AlignedOffset != Offset)
268     Вызывает FMemory::Memmove(Memory, Memory + (Offset - AlignedOffset), BytesToRead)
270 Вызывает SetComplete()
```

<a id="sym-1198134"></a>

## FMicrosoftReadRequest::GetContainedSubblock

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 273 · function

```
uint8 * FMicrosoftReadRequest::GetContainedSubblock(uint8 * UserSuppliedMemory,int64 InOffset,int64 InBytesToRead)
```

AST · строки 273–288

```
275 Если (InOffset >= Offset && InOffset + InBytesToRead <= Offset + BytesToRead && this->PollCompletion() && Memory)
278   Вызывает check(Memory)
279   Если (!UserSuppliedMemory)
281     Записывает в UserSuppliedMemory значение (uint8*)FMemory::Malloc(InBytesToRead)
282     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, InBytesToRead)
284   Вызывает FMemory::Memcpy(UserSuppliedMemory, Memory + InOffset - Offset, InBytesToRead)
285   Возвращает UserSuppliedMemory
287 Возвращает nullptr
```

<a id="sym-1198135"></a>

## FMicrosoftReadRequest::Start

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 290 · function

```
void FMicrosoftReadRequest::Start()
```

AST · строки 290–301

```
292 Если (FPlatformProcess::SupportsMultithreading())
294   Вызывает Task->StartBackgroundTask(GIOThreadPool)
296 Иначе
298   Вызывает Task->StartSynchronousTask()
299   Вызывает WaitCompletionImpl(0.0f)
```

<a id="sym-1198136"></a>

## FMicrosoftReadRequest::WaitCompletionImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 303 · function

```
void FMicrosoftReadRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 303–324

```
305 Если (Task)
307   Объявляет — bool bResult;
308   Если (TimeLimitSeconds <= 0.0f)
310     Вызывает Task->EnsureCompletion()
311     Записывает в bResult значение true
313   Иначе
315     Записывает в bResult значение Task->WaitCompletionWithTimeout(TimeLimitSeconds)
317   Если (bResult)
319     Вызывает check(bCompleteAndCallbackCalled)
320     Операция — delete Task
321     Записывает в Task значение nullptr
```

<a id="sym-1198137"></a>

## FMicrosoftReadRequest::CancelImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 326 · function

```
void FMicrosoftReadRequest::CancelImpl()
```

AST · строки 326–329

```
327 Пустое тело функции.
```

<a id="sym-1198138"></a>

## FMicrosoftReadRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 331 · function

```
void FMicrosoftReadRequest::ReleaseMemoryOwnershipImpl()
```

Передаёт управление DEC_MEMORY_STAT_BY с аргументами STAT_AsyncFileMemory, BytesToRead. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
```

<a id="sym-1198139"></a>

## FMicrosoftReadRequestWorker::DoWork

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 337 · function

```
void FMicrosoftReadRequestWorker::DoWork()
```

Передаёт управление ReadRequest.PerformRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает ReadRequest.PerformRequest()
```

<a id="sym-1198140"></a>

## FMicrosoftSizeRequest::FMicrosoftSizeRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 345 · function

```
FMicrosoftSizeRequest::FMicrosoftSizeRequest(FAsyncFileCallBack * CompleteCallback,int64 InFileSize)
```

AST · строки 345–350

```
346 Инициализирует — : IAsyncReadRequest(CompleteCallback, true, nullptr)
348 Записывает в Size значение InFileSize
349 Вызывает SetComplete()
```

<a id="sym-1198141"></a>

## FMicrosoftSizeRequest::WaitCompletionImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 352 · function

```
void FMicrosoftSizeRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 352–357

```
356 Цикл с условием — while (!*(volatile bool*)&bCompleteAndCallbackCalled)
356   Операция — ;
```

<a id="sym-1198142"></a>

## FMicrosoftSizeRequest::CancelImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 359 · function

```
void FMicrosoftSizeRequest::CancelImpl()
```

AST · строки 359–361

```
360 Пустое тело функции.
```

<a id="sym-1198143"></a>

## FMicrosoftSizeRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 363 · function

```
void FMicrosoftSizeRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 363–365

```
364 Пустое тело функции.
```

<a id="sym-1198144"></a>

## FMicrosoftFailedRequest::FMicrosoftFailedRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 371 · function

```
FMicrosoftFailedRequest::FMicrosoftFailedRequest(FAsyncFileCallBack * CompleteCallback)
```

AST · строки 371–375

```
372 Инициализирует — : IAsyncReadRequest(CompleteCallback, false, nullptr)
374 Вызывает SetComplete()
```

<a id="sym-1198145"></a>

## FMicrosoftFailedRequest::WaitCompletionImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 377 · function

```
void FMicrosoftFailedRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 377–382

```
381 Цикл с условием — while (!*(volatile bool*)&bCompleteAndCallbackCalled)
381   Операция — ;
```

<a id="sym-1198146"></a>

## FMicrosoftFailedRequest::CancelImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 384 · function

```
void FMicrosoftFailedRequest::CancelImpl()
```

AST · строки 384–386

```
385 Пустое тело функции.
```

<a id="sym-1198147"></a>

## FMicrosoftFailedRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 388 · function

```
void FMicrosoftFailedRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 388–390

```
389 Пустое тело функции.
```

<a id="sym-1198148"></a>

## FMicrosoftAsyncReadFileHandle::FMicrosoftAsyncReadFileHandle

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 407 · function

```
FMicrosoftAsyncReadFileHandle::FMicrosoftAsyncReadFileHandle(HANDLE InFileHandle,const TCHAR * InFileNameForErrorMessagesAndPanicRetry)
```

AST · строки 407–418

```
408 Инициализирует — : FileHandle(InFileHandle) , FileSize(-1) , FileNameForErrorMessagesAndPanicRetry(InFileNameForErrorMessagesAndPanicRetry)
412 Если (FileHandle != INVALID_HANDLE_VALUE)
414   Объявляет — LARGE_INTEGER LI;
415   Вызывает GetFileSizeEx(FileHandle, &LI)
416   Записывает в FileSize значение LI.QuadPart
```

<a id="sym-1198149"></a>

## FMicrosoftAsyncReadFileHandle::~FMicrosoftAsyncReadFileHandle

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 419 · function

```
FMicrosoftAsyncReadFileHandle::~FMicrosoftAsyncReadFileHandle()
```

AST · строки 419–439

```
421 Ветка препроцессора — #if DO_CHECK
422   Объявляет — FScopeLock Lock(&LiveRequestsCritical);
423   Вызывает check(!LiveRequests.Num())
425 Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(FileHandle)
426 Объявляет — BOOL CloseResult = CloseHandle(FileHandle);
427 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
428   Если (CloseResult)
430     Вызывает TRACE_PLATFORMFILE_END_CLOSE(FileHandle)
432   Иначе
434     Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(FileHandle)
436   Ветка препроцессора — #else
437     Операция — (void)CloseResult
```

<a id="sym-1198150"></a>

## FMicrosoftAsyncReadFileHandle::RemoveRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 440 · function

```
void FMicrosoftAsyncReadFileHandle::RemoveRequest(FMicrosoftReadRequest * Req)
```

AST · строки 440–444

```
442 Объявляет — FScopeLock Lock(&LiveRequestsCritical);
443 Вызывает verify(LiveRequests.Remove(Req) == 1)
```

<a id="sym-1198151"></a>

## FMicrosoftAsyncReadFileHandle::GetPrecachedBlock

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 445 · function

```
uint8 * FMicrosoftAsyncReadFileHandle::GetPrecachedBlock(uint8 * UserSuppliedMemory,int64 InOffset,int64 InBytesToRead)
```

AST · строки 445–458

```
447 Объявляет — FScopeLock Lock(&LiveRequestsCritical);
448 Объявляет — uint8* Result = nullptr;
449 Перебор — for (FMicrosoftReadRequest* Req : LiveRequests)
451   Записывает в Result значение Req->GetContainedSubblock(UserSuppliedMemory, InOffset, InBytesToRead)
452   Если (Result)
454     Выходит из ближайшего цикла или switch — break;
457 Возвращает Result
```

<a id="sym-1198152"></a>

## FMicrosoftAsyncReadFileHandle::SizeRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 459 · function

```
IAsyncReadRequest * FMicrosoftAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

AST · строки 459–462

```
461 Возвращает new FMicrosoftSizeRequest(CompleteCallback, FileSize)
```

<a id="sym-1198153"></a>

## FMicrosoftAsyncReadFileHandle::ReadRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 463 · function

```
IAsyncReadRequest * FMicrosoftAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 463–476

```
465 Если (FileHandle != INVALID_HANDLE_VALUE)
467   Объявляет — FMicrosoftReadRequest* Result = new FMicrosoftReadRequest(this, CompleteCallback, UserSuppliedMemory, Offset, BytesToRead, FileSize, FileHandle, PriorityAndFlags);
468   Если (PriorityAndFlags & AIOP_FLAG_PRECACHE)
470     Объявляет — FScopeLock Lock(&LiveRequestsCritical);
471     Вызывает LiveRequests.Add(Result)
473   Возвращает Result
475 Возвращает new FMicrosoftFailedRequest(CompleteCallback)
```

<a id="sym-1198154"></a>

## FMicrosoftReadRequest::~FMicrosoftReadRequest

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 479 · function

```
FMicrosoftReadRequest::~FMicrosoftReadRequest()
```

AST · строки 479–512

```
481 Если (Task)
483   Вызывает Task->EnsureCompletion()
484   Операция — delete Task
486 Если (OverlappedIO.hEvent != INVALID_HANDLE_VALUE)
488   Вызывает FreeIOPooledEvent(OverlappedIO.hEvent)
489   Записывает в OverlappedIO.hEvent значение INVALID_HANDLE_VALUE
491 Если (Memory)
494   Если (!bUserSuppliedMemory)
496     Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
497     Вызывает FMemory::Free(Memory)
499   Записывает в Memory значение nullptr
501 Если (TempMemory)
503   Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, AlignedBytesToRead)
504   Вызывает FMemory::Free(TempMemory)
505   Записывает в TempMemory значение nullptr
507 Если (PriorityAndFlags & AIOP_FLAG_PRECACHE)
509   Вызывает Owner->RemoveRequest(this)
511 Записывает в Owner значение nullptr
```

<a id="sym-1198155"></a>

## FMicrosoftReadRequest::CheckForPrecache

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 514 · function

```
bool FMicrosoftReadRequest::CheckForPrecache()
```

AST · строки 514–528

```
516 Если ((PriorityAndFlags & AIOP_FLAG_PRECACHE) == 0)
518   Вызывает check(!Memory || bUserSuppliedMemory)
519   Объявляет — uint8* Result = Owner->GetPrecachedBlock(Memory, Offset, BytesToRead);
520   Если (Result)
522     Вызывает check(!bUserSuppliedMemory || Memory == Result)
523     Записывает в Memory значение Result
524     Возвращает true
527 Возвращает false
```

<a id="sym-1198156"></a>

## FMicrosoftReadRequest::GetFileNameForErrorMessagesAndPanicRetry

Source/Runtime/Core/Private/Microsoft/MicrosoftAsyncIO.h, строка 530 · function

```
const TCHAR * FMicrosoftReadRequest::GetFileNameForErrorMessagesAndPanicRetry()
```

AST · строки 530–533

```
532 Возвращает *Owner->FileNameForErrorMessagesAndPanicRetry
```

<a id="sym-1198157"></a>

## FMicrosoftPlatformCrashContext::CaptureAllThreadContexts

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 10 · function

```
void FMicrosoftPlatformCrashContext::CaptureAllThreadContexts()
```

AST · строки 10–20

```
12 Ветка препроцессора — #if PLATFORM_SUPPORTS_ALL_THREAD_BACKTRACES
13   Вызывает FThreadManager::Get().ForEachThreadStackBackTrace( [this](uint32 ThreadId, const TCHAR* ThreadName, const TConstArrayView<uint64>& StackTrace) { AddPortableThreadCallStack(ThreadId, ThreadName, StackTrace.GetData(), StackTrace.Num()); return true; })
```

<a id="sym-1198158"></a>

## FMicrosoftPlatformCrashContext::CaptureAllThreadContexts::__anon107b7a410102

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 15 · function

```
FMicrosoftPlatformCrashContext::CaptureAllThreadContexts::__anon107b7a410102(uint32 ThreadId, const TCHAR* ThreadName, const TConstArrayView<uint64>& StackTrace)
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [this]
16 Вызывает AddPortableThreadCallStack(ThreadId, ThreadName, StackTrace.GetData(), StackTrace.Num())
17 Возвращает true
```

<a id="sym-1198159"></a>

## FMicrosoftPlatformCrashContext::AddPortableThreadCallStacks

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 22 · function

```
void FMicrosoftPlatformCrashContext::AddPortableThreadCallStacks(TConstArrayView<FThreadCallStack> Threads)
```

AST · строки 22–36

```
24 Объявляет — FModuleHandleArray ProcModuleHandles;
25 Вызывает GetProcModuleHandles(ProcessHandle, ProcModuleHandles)
27 Вызывает ThreadCallStacks.Reserve(ThreadCallStacks.Num() + Threads.Num())
28 Перебор — for (const FThreadCallStack& InThread : Threads)
30   Объявляет — FThreadStackFrames Thread;
31   Записывает в Thread.ThreadId значение InThread.ThreadId
32   Записывает в Thread.ThreadName значение FString(InThread.ThreadName)
33   Вызывает ConvertProgramCountersToStackFrames(ProcessHandle, ProcModuleHandles, InThread.StackFrames.GetData(), InThread.StackFrames.Num(), Thread.StackFrames)
34   Вызывает ThreadCallStacks.Push(Thread)
```

<a id="sym-1198160"></a>

## FMicrosoftPlatformCrashContext::AddPortableThreadCallStack

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 38 · function

```
void FMicrosoftPlatformCrashContext::AddPortableThreadCallStack(uint32 ThreadId,const TCHAR * ThreadName,const uint64 * StackFrames,int32 NumStackFrames)
```

AST · строки 38–41

```
40 Вызывает AddPortableThreadCallStacks({{ MakeArrayView(StackFrames, NumStackFrames), ThreadName, ThreadId }})
```

<a id="sym-1198161"></a>

## FMicrosoftPlatformCrashContext::SetPortableCallStack

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 43 · function

```
void FMicrosoftPlatformCrashContext::SetPortableCallStack(const uint64 * StackTrace,int32 StackTraceDepth)
```

AST · строки 43–48

```
45 Объявляет — FModuleHandleArray ProcessModuleHandles;
46 Вызывает GetProcModuleHandles(ProcessHandle, ProcessModuleHandles)
47 Вызывает ConvertProgramCountersToStackFrames(ProcessHandle, ProcessModuleHandles, StackTrace, StackTraceDepth, CallStack)
```

<a id="sym-1198162"></a>

## FMicrosoftPlatformCrashContext::GetProcModuleHandles

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 50 · function

```
void FMicrosoftPlatformCrashContext::GetProcModuleHandles(const FProcHandle & ProcessHandle,FModuleHandleArray & OutHandles)
```

AST · строки 50–74

```
53 Ветка препроцессора — #if WINAPI_FAMILY_PARTITION(WINAPI_PARTITION_DESKTOP | WINAPI_PARTITION_SYSTEM | WINAPI_PARTITION_GAMES)
55   Цикл — for (;;)
57     Объявляет — DWORD BufferSize = OutHandles.Num() * sizeof(HMODULE);
58     Объявляет — DWORD RequiredBufferSize = 0;
59     Если (!EnumProcessModulesEx(ProcessHandle.IsValid() ? ProcessHandle.Get() : GetCurrentProcess(), (HMODULE*)OutHandles.GetData(), BufferSize, &RequiredBufferSize, LIST_MODULES_ALL))
62       Вызывает OutHandles.Empty()
63       Завершает вызов без значения
65     Если (RequiredBufferSize <= BufferSize)
67       Выходит из ближайшего цикла или switch — break;
69     Вызывает OutHandles.SetNum(RequiredBufferSize / sizeof(HMODULE))
72   Вызывает Algo::Sort(OutHandles)
```

<a id="sym-1198163"></a>

## FMicrosoftPlatformCrashContext::ConvertProgramCountersToStackFrames

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 76 · function

```
void FMicrosoftPlatformCrashContext::ConvertProgramCountersToStackFrames(const FProcHandle & ProcessHandle,const FModuleHandleArray & SortedModuleHandles,const uint64 * ProgramCounters,int32 NumPCs,TArray<FCrashStackFrame> & OutStackFrames)
```

AST · строки 76–119

```
84 Вызывает OutStackFrames.Reset(NumPCs)
86 Объявляет — TCHAR Buffer[PLATFORM_MAX_FILEPATH_LENGTH_DEPRECATED];
87 Объявляет — FString Unknown = "Unknown";
89 Объявляет — HANDLE Process = ProcessHandle.IsValid() ? ProcessHandle.Get() : GetCurrentProcess();
91 Цикл — for (int32 Idx = 0; Idx < NumPCs; ++Idx)
93   Объявляет — int32 ModuleIdx = Algo::UpperBound(SortedModuleHandles, (void*)ProgramCounters[Idx]) - 1;
94   Если (ModuleIdx < 0 || ModuleIdx >= SortedModuleHandles.Num())
96     Вызывает OutStackFrames.Add(FCrashStackFrame(Unknown, 0, ProgramCounters[Idx]))
98   Иначе
100     Объявляет — FStringView ModuleName = Unknown;
101     Если (GetModuleFileNameExW(Process, (HMODULE)SortedModuleHandles[ModuleIdx], Buffer, UE_ARRAY_COUNT(Buffer)) != 0)
103       Записывает в ModuleName значение Buffer
104       Если (int32 CharIdx = 0; ModuleName.FindLastChar('\\', CharIdx))
106         Вызывает ModuleName.RightChopInline(CharIdx +1)
108       Если (int32 CharIdx = 0; ModuleName.FindLastChar('.', CharIdx))
110         Вызывает ModuleName.LeftInline(CharIdx)
114     Объявляет — uint64 BaseAddress = (uint64)SortedModuleHandles[ModuleIdx];
115     Объявляет — uint64 Offset = ProgramCounters[Idx] - BaseAddress;
116     Вызывает OutStackFrames.Add(FCrashStackFrame(FString(ModuleName), BaseAddress, Offset))
```

<a id="sym-1198164"></a>

## FMicrosoftPlatformCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 121 · function

```
bool FMicrosoftPlatformCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

AST · строки 121–134

```
123 Перебор — for (const FThreadStackFrames& Thread : ThreadCallStacks)
125   Вызывает AddThreadContextString( CrashedThreadId, Thread.ThreadId, Thread.ThreadName, Thread.StackFrames, OutStr )
133 Возвращает !OutStr.IsEmpty()
```

<a id="sym-1198165"></a>

## FMicrosoftPlatformCrashContext::AddThreadContextString

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformCrashContext.cpp, строка 136 · function

```
void FMicrosoftPlatformCrashContext::AddThreadContextString(uint32 CrashedThreadId,uint32 ThreadId,const FString & ThreadName,const TArray<FCrashStackFrame> & StackFrames,FString & OutStr)
```

AST · строки 136–174

```
143 Обновляет OutStr операцией += с TEXT("<Thread>")
145 Обновляет OutStr операцией += с TEXT("<CallStack>")
147 Объявляет — int32 MaxModuleNameLen = 0;
148 Перебор — for (const FCrashStackFrame& StFrame : StackFrames)
150   Записывает в MaxModuleNameLen значение FMath::Max(MaxModuleNameLen, StFrame.ModuleName.Len())
153 Объявляет — FString CallstackStr;
154 Перебор — for (const FCrashStackFrame& StFrame : StackFrames)
156   Обновляет CallstackStr операцией += с FString::Printf(TEXT("%-*s 0x%016llx + %-16llx"), MaxModuleNameLen + 1, *StFrame.ModuleName, StFrame.BaseAddress, StFrame.Offset)
157   Обновляет CallstackStr операцией += с LINE_TERMINATOR
159 Вызывает AppendEscapedXMLString(OutStr, *CallstackStr)
160 Обновляет OutStr операцией += с TEXT("</CallStack>")
161 Обновляет OutStr операцией += с LINE_TERMINATOR
163 Обновляет OutStr операцией += с FString::Printf(TEXT("<IsCrashed>%s</IsCrashed>"), ThreadId == CrashedThreadId ? TEXT("true") : TEXT("false"))
164 Обновляет OutStr операцией += с LINE_TERMINATOR
166 Обновляет OutStr операцией += с TEXT("<Registers></Registers>")
167 Обновляет OutStr операцией += с LINE_TERMINATOR
168 Обновляет OutStr операцией += с FString::Printf(TEXT("<ThreadID>%d</ThreadID>"), ThreadId)
169 Обновляет OutStr операцией += с LINE_TERMINATOR
170 Обновляет OutStr операцией += с FString::Printf(TEXT("<ThreadName>%s</ThreadName>"), *ThreadName)
171 Обновляет OutStr операцией += с LINE_TERMINATOR
172 Обновляет OutStr операцией += с TEXT("</Thread>")
173 Обновляет OutStr операцией += с LINE_TERMINATOR
```

<a id="sym-1198166"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.cpp, строка 12 · function

```
FORCENOINLINE void UE::HAL::Private::FMicrosoftManualResetEvent::WaitSlow()
```

AST · строки 12–25

```
14 Объявляет — LowLevelTasks::FOversubscriptionScope _;
16 Цикл — for (;;)
18   Объявляет — bool bLocalWait = bWait.load(std::memory_order_acquire);
19   Если (!bLocalWait)
21     Завершает вызов без значения
23   Вызывает WaitOnAddress(&bWait, &bLocalWait, sizeof(bool), INFINITE)
```

<a id="sym-1198167"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.cpp, строка 27 · function

```
FORCENOINLINE bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

AST · строки 27–52

```
29 Объявляет — bool bLocalWait = bWait.load(std::memory_order_acquire);
30 Если (!bLocalWait || WaitTime <= FMonotonicTimeSpan::Zero())
32   Возвращает !bLocalWait
35 Объявляет — LowLevelTasks::FOversubscriptionScope _;
38 Объявляет — const double RawWaitMs = WaitTime.ToMilliseconds();
39 Объявляет — const DWORD WaitMs = RawWaitMs > double(INFINITE - 1) ? INFINITE : DWORD(FPlatformMath::CeilToInt64(RawWaitMs));
41 Объявляет — const bool bTimedOut = !WaitOnAddress(&bWait, &bLocalWait, sizeof(bool), WaitMs) && GetLastError() == ERROR_TIMEOUT;
42 Записывает в bLocalWait значение bWait.load(std::memory_order_acquire)
43 Если (LIKELY(!bLocalWait || bTimedOut))
45   Возвращает !bLocalWait
51 Возвращает WaitUntilSlow(FMonotonicTimePoint::Now() + WaitTime)
```

<a id="sym-1198168"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.cpp, строка 54 · function

```
FORCENOINLINE bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

AST · строки 54–70

```
56 Объявляет — FMonotonicTimeSpan WaitSpan = WaitTime - FMonotonicTimePoint::Now();
57 Объявляет — LowLevelTasks::FOversubscriptionScope _(WaitSpan > FMonotonicTimeSpan::Zero());
59 Цикл — for (;;)
61   Объявляет — bool bLocalWait = bWait.load(std::memory_order_acquire);
62   Если (!bLocalWait || WaitSpan <= FMonotonicTimeSpan::Zero())
64     Возвращает !bLocalWait
66   Объявляет — const DWORD WaitMs = WaitTime.IsInfinity() ? INFINITE : DWORD(FPlatformMath::CeilToInt64(WaitSpan.ToMilliseconds()));
67   Вызывает WaitOnAddress(&bWait, &bLocalWait, sizeof(bool), WaitMs)
68   Записывает в WaitSpan значение WaitTime - FMonotonicTimePoint::Now()
```

<a id="sym-1198169"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::Notify

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.cpp, строка 72 · function

```
void UE::HAL::Private::FMicrosoftManualResetEvent::Notify()
```

AST · строки 72–76

```
74 Вызывает bWait.store(false, std::memory_order_release)
75 Вызывает WakeByAddressSingle((void*)&bWait)
```

<a id="sym-1198170"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::FMicrosoftManualResetEvent

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 17 · prototype

```
UE::HAL::Private::FMicrosoftManualResetEvent::FMicrosoftManualResetEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1198171"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::FMicrosoftManualResetEvent

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 18 · prototype

```
UE::HAL::Private::FMicrosoftManualResetEvent::FMicrosoftManualResetEvent(const FMicrosoftManualResetEvent &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1198172"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::operator =

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 19 · prototype

```
FMicrosoftManualResetEvent & UE::HAL::Private::FMicrosoftManualResetEvent::operator =(const FMicrosoftManualResetEvent &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1198173"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::Reset

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 21 · function

```
void UE::HAL::Private::FMicrosoftManualResetEvent::Reset()
```

Передаёт управление bWait.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает bWait.store(true, std::memory_order_relaxed)
```

<a id="sym-1198174"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::Poll

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 26 · function

```
bool UE::HAL::Private::FMicrosoftManualResetEvent::Poll()
```

AST · строки 26–29

```
28 Возвращает !bWait.load(std::memory_order_acquire)
```

<a id="sym-1198175"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::Wait

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 31 · function

```
void UE::HAL::Private::FMicrosoftManualResetEvent::Wait()
```

AST · строки 31–37

```
33 Если (bWait.load(std::memory_order_acquire))
35   Вызывает WaitSlow()
```

<a id="sym-1198176"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitFor

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 50 · function

```
bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitFor(FMonotonicTimeSpan WaitTime)
```

AST · строки 50–53

```
52 Возвращает !bWait.load(std::memory_order_acquire) || WaitForSlow(WaitTime)
```

<a id="sym-1198177"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntil

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 66 · function

```
bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntil(FMonotonicTimePoint WaitTime)
```

AST · строки 66–69

```
68 Возвращает !bWait.load(std::memory_order_acquire) || WaitUntilSlow(WaitTime)
```

<a id="sym-1198178"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::Notify

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 71 · prototype

```
void UE::HAL::Private::FMicrosoftManualResetEvent::Notify()
```

[Разбор связанной реализации](symbols-1199.md#sym-1198169)

<a id="sym-1198179"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 74 · prototype

```
void UE::HAL::Private::FMicrosoftManualResetEvent::WaitSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1199.md#sym-1198175)

<a id="sym-1198180"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 75 · prototype

```
bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1198181"></a>

## UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformManualResetEvent.h, строка 76 · prototype

```
bool UE::HAL::Private::FMicrosoftManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 51](symbols-1199.md#sym-1198167)

<a id="sym-1198182"></a>

## FMicrosoftPlatformStackWalk::ExtractInfoFromModule

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformStackWalk.cpp, строка 12 · function

```
bool FMicrosoftPlatformStackWalk::ExtractInfoFromModule(void * ProcessHandle,void * Module,FStackWalkModuleInfo & OutInfo)
```

AST · строки 12–74

```
14 Объявляет — MODULEINFO ModuleInfo = { 0 };
15 Объявляет — WCHAR ModuleName[MAX_PATH] = { 0 };
16 Объявляет — WCHAR ImageName[MAX_PATH] = { 0 };
17 Операция — static_assert(sizeof(MODULEINFO) == 24, "Broken alignment for 64bit Windows include.");
18 Вызывает GetModuleInformation(ProcessHandle, (HMODULE)Module, &ModuleInfo, sizeof(ModuleInfo))
19 Вызывает GetModuleFileNameEx(ProcessHandle, (HMODULE)Module, ImageName, MAX_PATH)
20 Вызывает GetModuleBaseName(ProcessHandle, (HMODULE)Module, ModuleName, MAX_PATH)
22 Объявляет — const uint8* ModuleBase = reinterpret_cast<const uint8*>(ModuleInfo.lpBaseOfDll);
23 Объявляет — const auto* DosHeader = reinterpret_cast<const IMAGE_DOS_HEADER*>(ModuleBase);
24 Объявляет — const auto* NtHeaders = reinterpret_cast<const IMAGE_NT_HEADERS*>(ModuleBase + DosHeader->e_lfanew);
25 Объявляет — bool bValid = DosHeader->e_magic == IMAGE_DOS_SIGNATURE && NtHeaders->Signature == IMAGE_NT_SIGNATURE;
26 Если (!bValid)
28   Возвращает false
31 Объявляет — const IMAGE_OPTIONAL_HEADER& OptionalHeader = NtHeaders->OptionalHeader;
32 Записывает в OutInfo.BaseOfImage значение (uint64)ModuleInfo.lpBaseOfDll
33 Записывает в OutInfo.ImageSize значение OptionalHeader.SizeOfImage
34 Записывает в OutInfo.TimeDateStamp значение NtHeaders->FileHeader.TimeDateStamp
35 Объявляет — FString BaseModuleName = FPaths::GetBaseFilename(ModuleName);
36 Вызывает FCString::Strncpy(OutInfo.ModuleName, *BaseModuleName, 32)
37 Вызывает FCString::Strcpy(OutInfo.LoadedImageName, ImageName)
38 Вызывает FCString::Strcpy(OutInfo.ImageName, ImageName)
41 Объявляет — const IMAGE_DATA_DIRECTORY& DebugInfoEntry = OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
42 Объявляет — const auto* DebugEntries = (IMAGE_DEBUG_DIRECTORY*)(ModuleBase + DebugInfoEntry.VirtualAddress);
43 Цикл — for (uint32 i = 0, n = DebugInfoEntry.Size / sizeof(DebugEntries[0]); i < n; ++i)
45   Объявляет — const IMAGE_DEBUG_DIRECTORY& Entry = DebugEntries[i];
46   Если (Entry.Type == IMAGE_DEBUG_TYPE_CODEVIEW)
48     Операция — struct FCodeView7 { uint32 Signature; uint32 Guid[4]; uint32 Age; }
55     Если (Entry.SizeOfData < sizeof(FCodeView7))
57       Переходит к следующей итерации — continue;
60     Объявляет — const auto* CodeView7 = (FCodeView7*)(ModuleBase + Entry.AddressOfRawData);
61     Если (CodeView7->Signature != 'SDSR')
63       Переходит к следующей итерации — continue;
66     Операция — static_assert(sizeof(OutInfo.PdbSig70) == sizeof(uint32) * 4);
67     Вызывает FMemory::Memcpy(&OutInfo.PdbSig70, CodeView7->Guid, sizeof(OutInfo.PdbSig70))
68     Записывает в OutInfo.PdbAge значение CodeView7->Age
69     Выходит из ближайшего цикла или switch — break;
73 Возвращает true
```

<a id="sym-1198183"></a>

## FMicrosoftPlatformStackWalk::CaptureStackTraceInternal

Source/Runtime/Core/Private/Microsoft/MicrosoftPlatformStackWalk.cpp, строка 76 · function

```
int32 FMicrosoftPlatformStackWalk::CaptureStackTraceInternal(uint64 * OutBacktrace,uint32 MaxDepth,void * InContext,void * InThreadHandle,uint32 * OutDepth)
```

AST с фрагментами · строки 76–170

```
78 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY || PLATFORM_CPU_ARM_FAMILY
79   Объявляет — uint32 CurrentDepth = 0;
80   Объявляет — HANDLE ThreadHandle = reinterpret_cast<HANDLE>(InThreadHandle);
81   Объявляет — CONTEXT ContextCopy = *reinterpret_cast<PCONTEXT>(InContext);
83   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
84     Объявляет — auto& ProgramCounter = ContextCopy.Pc;
85     Объявляет — auto& StackPointer = ContextCopy.Sp;
86     Ветка препроцессора — #else
87       Объявляет — auto& ProgramCounter = ContextCopy.Rip;
88       Объявляет — auto& StackPointer = ContextCopy.Rsp;
91   Записывает в *OutDepth значение 0
93   Если (!ProgramCounter || !StackPointer)
95     Возвращает EXCEPTION_EXECUTE_HANDLER
98   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
99     Фрагмент с неоднозначным синтаксисом — __try
102   Объявляет — UNWIND_HISTORY_TABLE UnwindHistoryTable;
103   Вызывает RtlZeroMemory(&UnwindHistoryTable, sizeof(UNWIND_HISTORY_TABLE))
105   Цикл — for (; CurrentDepth < MaxDepth; ++CurrentDepth)
109     Если (!ProgramCounter)
110       Выходит из ближайшего цикла или switch — break;
112     Записывает в OutBacktrace[CurrentDepth] значение ProgramCounter
113     Записывает в *OutDepth значение CurrentDepth
115     Объявляет — ULONG_PTR ImageBase = 0;
116     Если (PRUNTIME_FUNCTION RuntimeFunction = RtlLookupFunctionEntry(ProgramCounter, &ImageBase, &UnwindHistoryTable); RuntimeFunction)
119       Объявляет — KNONVOLATILE_CONTEXT_POINTERS NVContext;
120       Вызывает RtlZeroMemory(&NVContext, sizeof(KNONVOLATILE_CONTEXT_POINTERS))
122       Объявляет — PVOID HandlerData = nullptr;
123       Объявляет — ULONG_PTR EstablisherFrame = 0;
125       Вызывает RtlVirtualUnwind( 0 /*UNW_FLAG_NHANDLER*/, ImageBase, ProgramCounter, RuntimeFunction, &ContextCopy, &HandlerData, &EstablisherFrame, &NVContext)
135     Иначе
137       Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
140         Записывает в ProgramCounter значение ContextCopy.Lr
141         Ветка препроцессора — #else
145           Записывает в ProgramCounter значение (uint64)(*(uint64*)StackPointer)
146           Обновляет StackPointer операцией += с 8
151   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
152     Вложенное определение — __except (EXCEPTION_EXECUTE_HANDLER)
161   Цикл — for (; CurrentDepth < MaxDepth; CurrentDepth++)
163     Записывает в OutBacktrace[CurrentDepth] значение 0
166   Ветка препроцессора — #else
167     Вызывает UE_LOGF(LogCore, Fatal, "Stack trace via RtlLookupFunctionEntry only implemented for x86-64 and ARM64 Microsoft platforms.")
169 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1198184"></a>

## FRunnableThreadWin::_ThreadProc

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 33 · function

```
::DWORD STDCALL FRunnableThreadWin::_ThreadProc(LPVOID pThis)
```

AST · строки 33–39

```
35 Вызывает check(pThis)
36 Объявляет — auto* ThisThread = (FRunnableThreadWin*)pThis;
37 Вызывает FThreadManager::Get().AddThread(ThisThread->GetThreadID(), ThisThread)
38 Возвращает ThisThread->GuardedRun()
```

<a id="sym-1198185"></a>

## FRunnableThreadWin::GuardedRun

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 42 · prototype

```
uint32 FRunnableThreadWin::GuardedRun()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205427)

Комментарий исходника

```
Guarding works only if debugger is not attached or GAlwaysReportCrash is true.
```

<a id="sym-1198186"></a>

## FRunnableThreadWin::Run

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 48 · prototype

```
uint32 FRunnableThreadWin::Run()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205429)

Комментарий исходника

```
The real thread entry point. It calls the Init/Run/Exit methods on
the runnable object
```

<a id="sym-1198187"></a>

## FRunnableThreadWin::~FRunnableThreadWin

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 51 · function

```
FRunnableThreadWin::~FRunnableThreadWin()
```

AST · строки 51–57

```
53 Если (Thread)
55   Вызывает Kill(true)
```

<a id="sym-1198188"></a>

## FRunnableThreadWin::SetThreadPriority

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 59 · function

```
void FRunnableThreadWin::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 59–64

```
61 Записывает в ThreadPriority значение NewPriority
63 Вызывает ::SetThreadPriority(Thread, TranslateThreadPriority(ThreadPriority))
```

<a id="sym-1198189"></a>

## FRunnableThreadWin::Suspend

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 66 · function

```
void FRunnableThreadWin::Suspend(bool bShouldPause=true)
```

AST · строки 66–77

```
68 Вызывает check(Thread)
69 Если (bShouldPause == true)
71   Вызывает SuspendThread(Thread)
73 Иначе
75   Вызывает ResumeThread(Thread)
```

<a id="sym-1198190"></a>

## FRunnableThreadWin::Kill

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 79 · function

```
bool FRunnableThreadWin::Kill(bool bShouldWait)
```

AST · строки 79–114

```
81 Вызывает check(Thread && "Did you forget to call Create()?")
82 Объявляет — bool bDidExitOK = true;
85 Если (Runnable)
87   Вызывает Runnable->Stop()
90 Если (bShouldWait == true)
100   Вызывает WaitForSingleObject(Thread, INFINITE)
103 Вызывает CloseHandle(Thread)
104 Записывает в Thread значение NULL
106 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED || ENABLE_LOW_LEVEL_MEM_TRACKER
107   Объявляет — const uint64 FakeAddress = uint64(this) | (1ull << 47);
108   Вызывает MemoryTrace_Free(FakeAddress)
109   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, (const void*)FakeAddress))
110   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (const void*)FakeAddress))
113 Возвращает bDidExitOK
```

<a id="sym-1198191"></a>

## FRunnableThreadWin::WaitForCompletion

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 116 · function

```
void FRunnableThreadWin::WaitForCompletion()
```

Передаёт управление WaitForSingleObject с аргументами Thread, INFINITE. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает WaitForSingleObject(Thread, INFINITE)
```

<a id="sym-1198192"></a>

## FRunnableThreadWin::SetThreadAffinity

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 121 · prototype

```
bool FRunnableThreadWin::SetThreadAffinity(const FThreadAffinity & Affinity)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205428)

<a id="sym-1198193"></a>

## FRunnableThreadWin::TranslateThreadPriority

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 123 · prototype

```
int FRunnableThreadWin::TranslateThreadPriority(EThreadPriority Priority)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205426)

<a id="sym-1198194"></a>

## FRunnableThreadWin::CreateInternal

Source/Runtime/Core/Private/Microsoft/MicrosoftRunnableThread.h, строка 126 · function

```
bool FRunnableThreadWin::CreateInternal(FRunnable * InRunnable,const TCHAR * InThreadName,uint32 InStackSize=0,EThreadPriority InThreadPri=TPri_Normal,uint64 InThreadAffinityMask=0,EThreadCreateFlags InCreateFlags=EThreadCreateFlags::None)
```

AST · строки 126–191

```
131 Вызывает check(InRunnable)
132 Записывает в Runnable значение InRunnable
133 Записывает в ThreadAffinityMask значение InThreadAffinityMask
136 Записывает в ThreadInitSyncEvent значение FPlatformProcess::GetSynchEventFromPool(true)
138 Записывает в ThreadName значение InThreadName ? InThreadName : TEXT("Unnamed UE")
139 Записывает в ThreadPriority значение InThreadPri
143 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED || ENABLE_LOW_LEVEL_MEM_TRACKER
144   Вызывает LLM_SCOPE(ELLMTag::ThreadStack)
145   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::ThreadStackPlatform)
146   Объявляет — const uint64 FakeAddress = uint64(this) | (1ull << 47);
147   Объявляет — constexpr uint64 DefaultStackSize = 1024 * 1024;
148   Объявляет — constexpr uint32 DefaultAlignment = 64 * 1024;
150   Объявляет — const uint64 ActualStackSize = (InStackSize == 0) ? DefaultStackSize : uint64(InStackSize);
151   Вызывает MemoryTrace_Alloc(FakeAddress, ActualStackSize, DefaultAlignment)
152   Вызывает MemoryTrace_MarkAllocAsHeap(FakeAddress, EMemoryTraceRootHeap::SystemMemory)
153   Вызывает MemoryTrace_Alloc(FakeAddress, ActualStackSize, DefaultAlignment)
154   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, (const void*)FakeAddress, ActualStackSize))
155   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, (const void*)FakeAddress, ActualStackSize))
159 Записывает в Thread значение CreateThread(NULL, InStackSize, _ThreadProc, this, STACK_SIZE_PARAM_IS_A_RESERVATION | CREATE_SUSPENDED, (::DWORD*)&ThreadID)
163 Если (Thread == NULL)
165   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED || ENABLE_LOW_LEVEL_MEM_TRACKER
166     Объявляет — const uint64 FakeAddress = uint64(this) | (1ull << 47);
167     Вызывает MemoryTrace_Free(FakeAddress)
168     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, (const void*)FakeAddress))
169     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (const void*)FakeAddress))
172   Записывает в Runnable значение nullptr
174 Иначе
178   Записывает в ThreadPriority значение TPri_Normal
179   Вызывает SetThreadPriority(InThreadPri)
181   Вызывает ResumeThread(Thread)
184   Вызывает ThreadInitSyncEvent->Wait(INFINITE)
188 Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadInitSyncEvent)
189 Записывает в ThreadInitSyncEvent значение nullptr
190 Возвращает Thread != NULL
```

<a id="sym-1198195"></a>

## __alignof

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 15 · prototype

```
static_assert (==__alignof (OVERLAPPED),"Alignment of Windows::OVERLAPPED must match definition in Windows.h") __alignof(Windows::OVERLAPPED)
```

Реализация для этой записи пока не установлена.

<a id="sym-1198196"></a>

## __alignof

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 19 · prototype

```
static_assert (==__alignof (CRITICAL_SECTION),"Alignment of Windows::CRITICAL_SECTION must match definition in Windows.h") __alignof(Windows::CRITICAL_SECTION)
```

Реализация для этой записи пока не установлена.

<a id="sym-1198197"></a>

## __alignof

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 23 · prototype

```
static_assert (==__alignof (LARGE_INTEGER),"Alignment of Windows::LARGE_INTEGER must match definition in Windows.h") __alignof(Windows::LARGE_INTEGER)
```

Реализация для этой записи пока не установлена.

<a id="sym-1198198"></a>

## Windows::LoadLibraryW

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 28 · function

```
MINIMAL_WINDOWS_API HMODULE WINAPI Windows::LoadLibraryW(LPCTSTR lpFileName)
```

AST · строки 28–31

```
30 Возвращает ::LoadLibraryW(lpFileName)
```

<a id="sym-1198199"></a>

## Windows::FreeLibrary

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 33 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FreeLibrary(HMODULE hModule)
```

AST · строки 33–36

```
35 Возвращает ::FreeLibrary(hModule)
```

<a id="sym-1198200"></a>

## Windows::InitializeCriticalSection

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 38 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::InitializeCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

AST · строки 38–41

```
40 Вызывает ::InitializeCriticalSection(lpCriticalSection)
```

<a id="sym-1198201"></a>

## Windows::InitializeCriticalSectionAndSpinCount

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 43 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::InitializeCriticalSectionAndSpinCount(LPCRITICAL_SECTION lpCriticalSection,DWORD dwSpinCount)
```

AST · строки 43–46

```
45 Возвращает ::InitializeCriticalSectionAndSpinCount(lpCriticalSection, dwSpinCount)
```

<a id="sym-1198202"></a>

## Windows::SetCriticalSectionSpinCount

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 48 · function

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::SetCriticalSectionSpinCount(LPCRITICAL_SECTION lpCriticalSection,DWORD dwSpinCount)
```

AST · строки 48–51

```
50 Возвращает ::SetCriticalSectionSpinCount(lpCriticalSection, dwSpinCount)
```

<a id="sym-1198203"></a>

## Windows::TryEnterCriticalSection

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 53 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TryEnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

AST · строки 53–56

```
55 Возвращает ::TryEnterCriticalSection(lpCriticalSection)
```

<a id="sym-1198204"></a>

## Windows::EnterCriticalSection

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 58 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::EnterCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

AST · строки 58–61

```
60 Вызывает ::EnterCriticalSection(lpCriticalSection)
```

<a id="sym-1198205"></a>

## Windows::LeaveCriticalSection

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 63 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::LeaveCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

AST · строки 63–66

```
65 Вызывает ::LeaveCriticalSection(lpCriticalSection)
```

<a id="sym-1198206"></a>

## Windows::DeleteCriticalSection

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 68 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::DeleteCriticalSection(LPCRITICAL_SECTION lpCriticalSection)
```

AST · строки 68–71

```
70 Вызывает ::DeleteCriticalSection(lpCriticalSection)
```

<a id="sym-1198207"></a>

## Windows::InitializeSRWLock

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 73 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::InitializeSRWLock(PSRWLOCK SRWLock)
```

AST · строки 73–76

```
75 Вызывает ::InitializeSRWLock((::PSRWLOCK)SRWLock)
```

<a id="sym-1198208"></a>

## Windows::AcquireSRWLockShared

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 78 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::AcquireSRWLockShared(PSRWLOCK SRWLock)
```

AST · строки 78–81

```
80 Вызывает ::AcquireSRWLockShared((::PSRWLOCK)SRWLock)
```

<a id="sym-1198209"></a>

## Windows::TryAcquireSRWLockShared

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 83 · function

```
MINIMAL_WINDOWS_API BOOLEAN WINAPI Windows::TryAcquireSRWLockShared(PSRWLOCK SRWLock)
```

AST · строки 83–86

```
85 Возвращает ::TryAcquireSRWLockShared((::PSRWLOCK)SRWLock)
```

<a id="sym-1198210"></a>

## Windows::TryAcquireSRWLockExclusive

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 88 · function

```
MINIMAL_WINDOWS_API BOOLEAN WINAPI Windows::TryAcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

AST · строки 88–91

```
90 Возвращает ::TryAcquireSRWLockExclusive((::PSRWLOCK)SRWLock)
```

<a id="sym-1198211"></a>

## Windows::ReleaseSRWLockShared

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 93 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::ReleaseSRWLockShared(PSRWLOCK SRWLock)
```

AST · строки 93–96

```
95 Вызывает ::ReleaseSRWLockShared((::PSRWLOCK)SRWLock)
```

<a id="sym-1198212"></a>

## Windows::AcquireSRWLockExclusive

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 98 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::AcquireSRWLockExclusive(PSRWLOCK SRWLock)
```

AST · строки 98–101

```
100 Вызывает ::AcquireSRWLockExclusive((::PSRWLOCK)SRWLock)
```

<a id="sym-1198213"></a>

## Windows::ReleaseSRWLockExclusive

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 103 · function

```
MINIMAL_WINDOWS_API void WINAPI Windows::ReleaseSRWLockExclusive(PSRWLOCK SRWLock)
```

AST · строки 103–106

```
105 Вызывает ::ReleaseSRWLockExclusive((::PSRWLOCK)SRWLock)
```

<a id="sym-1198214"></a>

## Windows::ConnectNamedPipe

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 108 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::ConnectNamedPipe(HANDLE hNamedPipe,LPOVERLAPPED lpOverlapped)
```

AST · строки 108–111

```
110 Возвращает ::ConnectNamedPipe(hNamedPipe, lpOverlapped)
```

<a id="sym-1198215"></a>

## Windows::GetOverlappedResult

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 113 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::GetOverlappedResult(HANDLE hFile,LPOVERLAPPED lpOverlapped,LPDWORD lpNumberOfBytesTransferred,BOOL bWait)
```

AST · строки 113–116

```
115 Возвращает ::GetOverlappedResult(hFile, lpOverlapped, lpNumberOfBytesTransferred, bWait)
```

<a id="sym-1198216"></a>

## Windows::WriteFile

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 118 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::WriteFile(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPDWORD lpNumberOfBytesWritten,LPOVERLAPPED lpOverlapped)
```

AST · строки 118–121

```
120 Возвращает ::WriteFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, lpOverlapped)
```

<a id="sym-1198217"></a>

## Windows::ReadFile

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 123 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead,LPOVERLAPPED lpOverlapped)
```

AST · строки 123–126

```
125 Возвращает ::ReadFile(hFile, lpBuffer, nNumberOfBytesToRead, lpNumberOfBytesRead, lpOverlapped)
```

<a id="sym-1198218"></a>

## Windows::CancelIoEx

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 128 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::CancelIoEx(HANDLE hFile,LPOVERLAPPED lpOverlapped)
```

AST · строки 128–131

```
130 Возвращает ::CancelIoEx(hFile, lpOverlapped)
```

<a id="sym-1198219"></a>

## Windows::QueryPerformanceCounter

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 133 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::QueryPerformanceCounter(LPLARGE_INTEGER Cycles)
```

AST · строки 133–136

```
135 Возвращает ::QueryPerformanceCounter(Cycles)
```

<a id="sym-1198220"></a>

## Windows::GetCurrentThreadId

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 138 · function

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::GetCurrentThreadId()
```

AST · строки 138–141

```
140 Возвращает ::GetCurrentThreadId()
```

<a id="sym-1198221"></a>

## Windows::TlsAlloc

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 143 · function

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::TlsAlloc()
```

AST · строки 143–146

```
145 Возвращает ::TlsAlloc()
```

<a id="sym-1198222"></a>

## Windows::TlsGetValue

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 148 · function

```
MINIMAL_WINDOWS_API LPVOID WINAPI Windows::TlsGetValue(DWORD dwTlsIndex)
```

AST · строки 148–151

```
150 Возвращает ::TlsGetValue(dwTlsIndex)
```

<a id="sym-1198223"></a>

## Windows::TlsSetValue

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 153 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TlsSetValue(DWORD dwTlsIndex,LPVOID lpTlsValue)
```

AST · строки 153–156

```
155 Возвращает ::TlsSetValue(dwTlsIndex, lpTlsValue)
```

<a id="sym-1198224"></a>

## Windows::TlsFree

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 158 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::TlsFree(DWORD dwTlsIndex)
```

AST · строки 158–161

```
160 Возвращает ::TlsFree(dwTlsIndex)
```

<a id="sym-1198225"></a>

## Windows::FlsAlloc

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 163 · function

```
MINIMAL_WINDOWS_API DWORD WINAPI Windows::FlsAlloc(PFLS_CALLBACK_FUNCTION lpCallback)
```

AST · строки 163–166

```
165 Возвращает ::FlsAlloc(lpCallback)
```

<a id="sym-1198226"></a>

## Windows::FlsGetValue

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 168 · function

```
MINIMAL_WINDOWS_API LPVOID WINAPI Windows::FlsGetValue(DWORD dwFlsIndex)
```

AST · строки 168–171

```
170 Возвращает ::FlsGetValue(dwFlsIndex)
```

<a id="sym-1198227"></a>

## Windows::FlsSetValue

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 173 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FlsSetValue(DWORD dwFlsIndex,LPVOID lpFlsValue)
```

AST · строки 173–176

```
175 Возвращает ::FlsSetValue(dwFlsIndex, lpFlsValue)
```

<a id="sym-1198228"></a>

## Windows::FlsFree

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 178 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::FlsFree(DWORD dwTlsIndex)
```

AST · строки 178–181

```
180 Возвращает ::FlsFree(dwTlsIndex)
```

<a id="sym-1198229"></a>

## Windows::IsProcessorFeaturePresent

Source/Runtime/Core/Private/Microsoft/MinimalWindowsApi.cpp, строка 183 · function

```
MINIMAL_WINDOWS_API BOOL WINAPI Windows::IsProcessorFeaturePresent(DWORD ProcessorFeature)
```

AST · строки 183–186

```
185 Возвращает ::IsProcessorFeaturePresent(ProcessorFeature)
```

<a id="sym-1198230"></a>

## RotateRight

Source/Runtime/Core/Private/Misc/AES.cpp, строка 74 · function

```
uint32 RotateRight(uint32 X,int N)
```

AST · строки 74–77

```
76 Возвращает (X >> N) | (X << (32 - N))
```

<a id="sym-1198231"></a>

## AesHwSignalHandler

Source/Runtime/Core/Private/Misc/AES.cpp, строка 116 · function

```
void AesHwSignalHandler(int Sig)
```

Передаёт управление siglongjmp с аргументами AesHwJump, Sig. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает siglongjmp(AesHwJump, Sig)
```

<a id="sym-1198232"></a>

## HasHardwareSupport

Source/Runtime/Core/Private/Misc/AES.cpp, строка 122 · function

```
bool HasHardwareSupport()
```

AST · строки 122–168

```
124 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
125   Объявляет — int info[4];
126   Ветка препроцессора — # if PLATFORM_COMPILER_CLANG
127     Вызывает __cpuid(1, info[0], info[1], info[2], info[3])
128     Ветка препроцессора — # else
129       Вызывает __cpuid(info, 1)
131   Возвращает (info[2] & 0x02000000) != 0
132   Ветка препроцессора — #elif PLATFORM_ANDROID_ARM64
133     Возвращает android_getCpuFeatures() & ANDROID_CPU_ARM64_FEATURE_AES
134     Ветка препроцессора — #elif PLATFORM_LINUXARM64
135       Возвращает getauxval(AT_HWCAP) & HWCAP_AES
136       Ветка препроцессора — #elif PLATFORM_IOS
137         Возвращает FPlatformMisc::CPUHasHwAesSupport()
138         Ветка препроцессора — #elif PLATFORM_WINDOWS
139           Возвращает ::IsProcessorFeaturePresent(PF_ARM_V8_CRYPTO_INSTRUCTIONS_AVAILABLE) != 0
140           Ветка препроцессора — #else
141             Объявляет — sigset_t SignalSet;
142             Вызывает sigemptyset(&SignalSet)
143             Вызывает sigaddset(&SignalSet, SIGILL)
145             Объявляет — struct sigaction SigAction;
146             Объявляет — struct sigaction OldSigAction;
147             Объявляет — sigset_t OldSignalSet;
148             Вызывает memset(&SigAction, 0, sizeof(SigAction))
149             Записывает в SigAction.sa_handler значение AesHwSignalHandler
150             Записывает в SigAction.sa_mask значение SignalSet
152             Вызывает sigprocmask(SIG_SETMASK, &SigAction.sa_mask, &OldSignalSet)
153             Вызывает sigaction(SIGILL, &SigAction, &OldSigAction)
155             Объявляет — bool bPassed = false;
157             Если (sigsetjmp(AesHwJump, 1) == 0)
159               Объявляет — uint8x16_t Dummy = vaeseq_u8(vdupq_n_u8(0), vdupq_n_u8(0));
160               Записывает в bPassed значение true
163             Вызывает sigaction(SIGILL, &OldSigAction, nullptr)
164             Вызывает sigprocmask(SIG_SETMASK, &OldSignalSet, nullptr)
166             Возвращает bPassed
```

<a id="sym-1198233"></a>

## PickImplementation

Source/Runtime/Core/Private/Misc/AES.cpp, строка 170 · function

```
void PickImplementation()
```

AST · строки 170–184

```
172 Записывает в AesEncrypt значение AesEncryptSW
173 Записывает в AesDecrypt значение AesDecryptSW
174 Если (HasHardwareSupport())
176   Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
177     Записывает в AesEncrypt значение AesEncryptX86HW
178     Записывает в AesDecrypt значение AesDecryptX86HW
179     Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
180       Записывает в AesEncrypt значение AesEncryptArmHW
181       Записывает в AesDecrypt значение AesDecryptArmHW
```

<a id="sym-1198234"></a>

## AesEncryptRuntimeDispatch

Source/Runtime/Core/Private/Misc/AES.cpp, строка 186 · function

```
void AesEncryptRuntimeDispatch(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 186–191

```
188 Вызывает PickImplementation()
189 Вызывает check(AesEncrypt != &AesEncryptRuntimeDispatch)
190 Возвращает AesEncrypt(Key, Contents, NumBytes)
```

<a id="sym-1198235"></a>

## AesDecryptRuntimeDispatch

Source/Runtime/Core/Private/Misc/AES.cpp, строка 193 · function

```
void AesDecryptRuntimeDispatch(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 193–198

```
195 Вызывает PickImplementation()
196 Вызывает check(AesDecrypt != &AesDecryptRuntimeDispatch)
197 Возвращает AesDecrypt(Key, Contents, NumBytes)
```

<a id="sym-1198236"></a>

## FAesRuntimeHWSupportDetection::FAesRuntimeHWSupportDetection

Source/Runtime/Core/Private/Misc/AES.cpp, строка 202 · function

```
FAesRuntimeHWSupportDetection::FAesRuntimeHWSupportDetection()
```

Передаёт управление PickImplementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает PickImplementation()
```

<a id="sym-1198237"></a>

## AesEncryptMix

Source/Runtime/Core/Private/Misc/AES.cpp, строка 535 · function

```
uint32 AesEncryptMix(uint32 x)
```

AST · строки 535–541

```
537 Возвращает ((uint32)AesSbox[(uint8)(x >> 0)] << 0) ^ ((uint32)AesSbox[(uint8)(x >> 8)] << 8) ^ ((uint32)AesSbox[(uint8)(x >> 16)] << 16) ^ ((uint32)AesSbox[(uint8)(x >> 24)] << 24)
```

<a id="sym-1198238"></a>

## AesDecryptMix

Source/Runtime/Core/Private/Misc/AES.cpp, строка 543 · function

```
uint32 AesDecryptMix(uint32 x)
```

AST · строки 543–549

```
545 Возвращает (AesITbox[0][AesSbox[(uint8)(x >> 0)]]) ^ (AesITbox[1][AesSbox[(uint8)(x >> 8)]]) ^ (AesITbox[2][AesSbox[(uint8)(x >> 16)]]) ^ (AesITbox[3][AesSbox[(uint8)(x >> 24)]])
```

<a id="sym-1198239"></a>

## AesEncryptExpand

Source/Runtime/Core/Private/Misc/AES.cpp, строка 551 · function

```
void AesEncryptExpand(FAesExpandedKey * EncryptKey,const uint8 * Key)
```

AST · строки 551–582

```
553 Объявляет — uint32* EKey = EncryptKey->Key;
555 Записывает в EKey[0] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 0)
556 Записывает в EKey[1] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 4)
557 Записывает в EKey[2] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 8)
558 Записывает в EKey[3] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 12)
559 Записывает в EKey[4] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 16)
560 Записывает в EKey[5] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 20)
561 Записывает в EKey[6] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 24)
562 Записывает в EKey[7] значение FPlatformMemory::ReadUnaligned<uint32>(Key + 28)
564 Цикл — for (int Index = 0; Index < AES256_ROUND_COUNT / 2; Index++, EKey += 8)
567   Объявляет — uint32 Rcon = 1U << Index;
569   Записывает в EKey[ 8] значение EKey[0] ^ RotateRight(AesEncryptMix(EKey[7]), 8) ^ Rcon
570   Записывает в EKey[ 9] значение EKey[1] ^ EKey[ 8]
571   Записывает в EKey[10] значение EKey[2] ^ EKey[ 9]
572   Записывает в EKey[11] значение EKey[3] ^ EKey[10]
574   Если (Index < AES256_ROUND_COUNT / 2 - 1)
576     Записывает в EKey[12] значение EKey[4] ^ AesEncryptMix(EKey[11])
577     Записывает в EKey[13] значение EKey[5] ^ EKey[12]
578     Записывает в EKey[14] значение EKey[6] ^ EKey[13]
579     Записывает в EKey[15] значение EKey[7] ^ EKey[14]
```

<a id="sym-1198240"></a>

## AesDecryptExpand

Source/Runtime/Core/Private/Misc/AES.cpp, строка 584 · function

```
void AesDecryptExpand(FAesExpandedKey * DecryptKey,const uint8 * Key)
```

AST · строки 584–613

```
586 Объявляет — FAesExpandedKey EncryptKey;
587 Вызывает AesEncryptExpand(&EncryptKey, Key)
589 Объявляет — const uint32* EKey = EncryptKey.Key + (4 * AES256_ROUND_COUNT);
590 Объявляет — uint32* DKey = DecryptKey->Key;
592 Записывает в DKey[0] значение EKey[0]
593 Записывает в DKey[1] значение EKey[1]
594 Записывает в DKey[2] значение EKey[2]
595 Записывает в DKey[3] значение EKey[3]
596 Обновляет DKey операцией += с 4
597 Обновляет EKey операцией -= с 4
599 Цикл — for (int Round = 1; Round < AES256_ROUND_COUNT; Round++)
601   Записывает в DKey[0] значение AesDecryptMix(EKey[0])
602   Записывает в DKey[1] значение AesDecryptMix(EKey[1])
603   Записывает в DKey[2] значение AesDecryptMix(EKey[2])
604   Записывает в DKey[3] значение AesDecryptMix(EKey[3])
605   Обновляет DKey операцией += с 4
606   Обновляет EKey операцией -= с 4
609 Записывает в DKey[0] значение EKey[0]
610 Записывает в DKey[1] значение EKey[1]
611 Записывает в DKey[2] значение EKey[2]
612 Записывает в DKey[3] значение EKey[3]
```

<a id="sym-1198241"></a>

## AesEncryptSW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 615 · function

```
void AesEncryptSW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 615–676

```
617 Операция — #define AES_ENC(a, b, c, d) ( \ AesTbox[0][(uint8)(a >> 0)] ^ \ AesTbox[1][(uint8)(b >> 8)] ^ \ AesTbox[2][(uint8)(c >> 16)] ^ \ AesTbox[3][(uint8)(d >> 24)] \ )
624 Операция — #define AES_ENC_LAST(a, b, c, d) ( \ (AesSbox[(uint8)(a >> 0)] << 0) ^ \ (AesSbox[(uint8)(b >> 8)] << 8) ^ \ (AesSbox[(uint8)(c >> 16)] << 16) ^ \ (AesSbox[(uint8)(d >> 24)] << 24) \ )
631 Объявляет — FAesExpandedKey EncryptKey;
632 Вызывает AesEncryptExpand(&EncryptKey, Key)
634 Объявляет — const uint32* EKey = EncryptKey.Key;
636 Цикл — for (uint64 Offset = 0; Offset < NumBytes; Offset += 16)
638   Объявляет — uint8* Block = Contents + Offset;
640   Объявляет — uint32 s0 = FPlatformMemory::ReadUnaligned<uint32>(Block + 0) ^ EKey[0];
641   Объявляет — uint32 s1 = FPlatformMemory::ReadUnaligned<uint32>(Block + 4) ^ EKey[1];
642   Объявляет — uint32 s2 = FPlatformMemory::ReadUnaligned<uint32>(Block + 8) ^ EKey[2];
643   Объявляет — uint32 s3 = FPlatformMemory::ReadUnaligned<uint32>(Block + 12) ^ EKey[3];
645   Цикл — for (int Round = 1; Round < AES256_ROUND_COUNT; Round++)
647     Объявляет — uint32 t0 = AES_ENC(s0, s1, s2, s3);
648     Объявляет — uint32 t1 = AES_ENC(s1, s2, s3, s0);
649     Объявляет — uint32 t2 = AES_ENC(s2, s3, s0, s1);
650     Объявляет — uint32 t3 = AES_ENC(s3, s0, s1, s2);
652     Записывает в s0 значение t0 ^ EKey[4 * Round + 0]
653     Записывает в s1 значение t1 ^ EKey[4 * Round + 1]
654     Записывает в s2 значение t2 ^ EKey[4 * Round + 2]
655     Записывает в s3 значение t3 ^ EKey[4 * Round + 3]
658   Объявляет — uint32 t0 = AES_ENC_LAST(s0, s1, s2, s3);
659   Объявляет — uint32 t1 = AES_ENC_LAST(s1, s2, s3, s0);
660   Объявляет — uint32 t2 = AES_ENC_LAST(s2, s3, s0, s1);
661   Объявляет — uint32 t3 = AES_ENC_LAST(s3, s0, s1, s2);
663   Записывает в s0 значение t0 ^ EKey[4 * AES256_ROUND_COUNT + 0]
664   Записывает в s1 значение t1 ^ EKey[4 * AES256_ROUND_COUNT + 1]
665   Записывает в s2 значение t2 ^ EKey[4 * AES256_ROUND_COUNT + 2]
666   Записывает в s3 значение t3 ^ EKey[4 * AES256_ROUND_COUNT + 3]
668   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 0, s0)
669   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 4, s1)
670   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 8, s2)
671   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 12, s3)
674 Операция — #undef AES_ENC
675 Операция — #undef AES_ENC_LAST
```

<a id="sym-1198242"></a>

## AesDecryptSW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 678 · function

```
void AesDecryptSW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 678–739

```
680 Операция — #define AES_DEC(a, b, c, d) ( \ AesITbox[0][(uint8)(a >> 0)] ^ \ AesITbox[1][(uint8)(b >> 8)] ^ \ AesITbox[2][(uint8)(c >> 16)] ^ \ AesITbox[3][(uint8)(d >> 24)] \ )
687 Операция — #define AES_DEC_LAST(a, b, c, d) ( \ (AesISbox[(uint8)(a >> 0)] << 0) ^ \ (AesISbox[(uint8)(b >> 8)] << 8) ^ \ (AesISbox[(uint8)(c >> 16)] << 16) ^ \ (AesISbox[(uint8)(d >> 24)] << 24) \ )
694 Объявляет — FAesExpandedKey DecryptKey;
695 Вызывает AesDecryptExpand(&DecryptKey, Key)
697 Объявляет — const uint32* DKey = DecryptKey.Key;
699 Цикл — for (uint64 Offset = 0; Offset < NumBytes; Offset += 16)
701   Объявляет — uint8* Block = Contents + Offset;
703   Объявляет — uint32 s0 = FPlatformMemory::ReadUnaligned<uint32>(Block + 0) ^ DKey[0];
704   Объявляет — uint32 s1 = FPlatformMemory::ReadUnaligned<uint32>(Block + 4) ^ DKey[1];
705   Объявляет — uint32 s2 = FPlatformMemory::ReadUnaligned<uint32>(Block + 8) ^ DKey[2];
706   Объявляет — uint32 s3 = FPlatformMemory::ReadUnaligned<uint32>(Block + 12) ^ DKey[3];
708   Цикл — for (int Round = 1; Round < AES256_ROUND_COUNT; Round++)
710     Объявляет — uint32 t0 = AES_DEC(s0, s3, s2, s1);
711     Объявляет — uint32 t1 = AES_DEC(s1, s0, s3, s2);
712     Объявляет — uint32 t2 = AES_DEC(s2, s1, s0, s3);
713     Объявляет — uint32 t3 = AES_DEC(s3, s2, s1, s0);
715     Записывает в s0 значение t0 ^ DKey[4 * Round + 0]
716     Записывает в s1 значение t1 ^ DKey[4 * Round + 1]
717     Записывает в s2 значение t2 ^ DKey[4 * Round + 2]
718     Записывает в s3 значение t3 ^ DKey[4 * Round + 3]
721   Объявляет — uint32 t0 = AES_DEC_LAST(s0, s3, s2, s1);
722   Объявляет — uint32 t1 = AES_DEC_LAST(s1, s0, s3, s2);
723   Объявляет — uint32 t2 = AES_DEC_LAST(s2, s1, s0, s3);
724   Объявляет — uint32 t3 = AES_DEC_LAST(s3, s2, s1, s0);
726   Записывает в s0 значение t0 ^ DKey[4 * AES256_ROUND_COUNT + 0]
727   Записывает в s1 значение t1 ^ DKey[4 * AES256_ROUND_COUNT + 1]
728   Записывает в s2 значение t2 ^ DKey[4 * AES256_ROUND_COUNT + 2]
729   Записывает в s3 значение t3 ^ DKey[4 * AES256_ROUND_COUNT + 3]
731   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 0, s0)
732   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 4, s1)
733   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 8, s2)
734   Вызывает FPlatformMemory::WriteUnaligned<uint32>(Block + 12, s3)
737 Операция — #undef AES_DEC
738 Операция — #undef AES_DEC_LAST
```

<a id="sym-1198243"></a>

## AesEncryptX86HW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 782 · function

```
void AesEncryptX86HW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 782–872

```
784 Объявляет — const __m128i* Key128 = reinterpret_cast<const __m128i*>(Key);
785 Объявляет — __m128i x = _mm_loadu_si128(Key128 + 0);
786 Объявляет — __m128i y = _mm_loadu_si128(Key128 + 1);
788 Объявляет — __m128i EKey[AES256_ROUND_COUNT + 1];
789 Записывает в EKey[0] значение x
790 Вызывает AES_INIT_ENC_X86(EKey[ 1], x, y, 0x01)
791 Вызывает AES_INIT_ENC_X86(EKey[ 2], y, x, 0x00)
792 Вызывает AES_INIT_ENC_X86(EKey[ 3], x, y, 0x02)
793 Вызывает AES_INIT_ENC_X86(EKey[ 4], y, x, 0x00)
794 Вызывает AES_INIT_ENC_X86(EKey[ 5], x, y, 0x04)
795 Вызывает AES_INIT_ENC_X86(EKey[ 6], y, x, 0x00)
796 Вызывает AES_INIT_ENC_X86(EKey[ 7], x, y, 0x08)
797 Вызывает AES_INIT_ENC_X86(EKey[ 8], y, x, 0x00)
798 Вызывает AES_INIT_ENC_X86(EKey[ 9], x, y, 0x10)
799 Вызывает AES_INIT_ENC_X86(EKey[10], y, x, 0x00)
800 Вызывает AES_INIT_ENC_X86(EKey[11], x, y, 0x20)
801 Вызывает AES_INIT_ENC_X86(EKey[12], y, x, 0x00)
802 Вызывает AES_INIT_ENC_X86(EKey[13], x, y, 0x40)
803 Записывает в EKey[14] значение x
807 Объявляет — __m128i* Data = reinterpret_cast<__m128i*>(Contents);
808 Цикл с условием — while (NumBytes >= 32)
810   Объявляет — __m128i Block0 = _mm_loadu_si128(Data + 0);
811   Объявляет — __m128i Block1 = _mm_loadu_si128(Data + 1);
813   Записывает в Block0 значение _mm_xor_si128(Block0, EKey[0])
814   Записывает в Block1 значение _mm_xor_si128(Block1, EKey[0])
815   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[1])
816   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[1])
817   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[2])
818   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[2])
819   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[3])
820   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[3])
821   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[4])
822   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[4])
823   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[5])
824   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[5])
825   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[6])
826   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[6])
827   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[7])
828   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[7])
829   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[8])
830   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[8])
831   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[9])
832   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[9])
833   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[10])
834   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[10])
835   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[11])
836   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[11])
837   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[12])
838   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[12])
839   Записывает в Block0 значение _mm_aesenc_si128(Block0, EKey[13])
840   Записывает в Block1 значение _mm_aesenc_si128(Block1, EKey[13])
841   Записывает в Block0 значение _mm_aesenclast_si128(Block0, EKey[14])
842   Записывает в Block1 значение _mm_aesenclast_si128(Block1, EKey[14])
844   Вызывает _mm_storeu_si128(Data + 0, Block0)
845   Вызывает _mm_storeu_si128(Data + 1, Block1)
846   Обновляет Data операцией += с 2
847   Обновляет NumBytes операцией -= с 32
850 Если (NumBytes != 0)
852   Объявляет — __m128i Block = _mm_loadu_si128(Data);
854   Записывает в Block значение _mm_xor_si128(Block, EKey[0])
855   Записывает в Block значение _mm_aesenc_si128(Block, EKey[1])
856   Записывает в Block значение _mm_aesenc_si128(Block, EKey[2])
857   Записывает в Block значение _mm_aesenc_si128(Block, EKey[3])
858   Записывает в Block значение _mm_aesenc_si128(Block, EKey[4])
859   Записывает в Block значение _mm_aesenc_si128(Block, EKey[5])
860   Записывает в Block значение _mm_aesenc_si128(Block, EKey[6])
861   Записывает в Block значение _mm_aesenc_si128(Block, EKey[7])
862   Записывает в Block значение _mm_aesenc_si128(Block, EKey[8])
863   Записывает в Block значение _mm_aesenc_si128(Block, EKey[9])
864   Записывает в Block значение _mm_aesenc_si128(Block, EKey[10])
865   Записывает в Block значение _mm_aesenc_si128(Block, EKey[11])
866   Записывает в Block значение _mm_aesenc_si128(Block, EKey[12])
867   Записывает в Block значение _mm_aesenc_si128(Block, EKey[13])
868   Записывает в Block значение _mm_aesenclast_si128(Block, EKey[14])
870   Вызывает _mm_storeu_si128(Data, Block)
```

<a id="sym-1198244"></a>

## AesDecryptX86HW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 874 · function

```
void AesDecryptX86HW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 874–962

```
876 Объявляет — const __m128i* Key128 = reinterpret_cast<const __m128i*>(Key);
877 Объявляет — __m128i x = _mm_loadu_si128(Key128 + 0);
878 Объявляет — __m128i y = _mm_loadu_si128(Key128 + 1);
880 Объявляет — __m128i DKey[AES256_ROUND_COUNT + 1];
881 Записывает в DKey[14] значение x
882 Вызывает AES_INIT_DEC_X86(DKey[13], x, y, 0x01)
883 Вызывает AES_INIT_DEC_X86(DKey[12], y, x, 0x00)
884 Вызывает AES_INIT_DEC_X86(DKey[11], x, y, 0x02)
885 Вызывает AES_INIT_DEC_X86(DKey[10], y, x, 0x00)
886 Вызывает AES_INIT_DEC_X86(DKey[ 9], x, y, 0x04)
887 Вызывает AES_INIT_DEC_X86(DKey[ 8], y, x, 0x00)
888 Вызывает AES_INIT_DEC_X86(DKey[ 7], x, y, 0x08)
889 Вызывает AES_INIT_DEC_X86(DKey[ 6], y, x, 0x00)
890 Вызывает AES_INIT_DEC_X86(DKey[ 5], x, y, 0x10)
891 Вызывает AES_INIT_DEC_X86(DKey[ 4], y, x, 0x00)
892 Вызывает AES_INIT_DEC_X86(DKey[ 3], x, y, 0x20)
893 Вызывает AES_INIT_DEC_X86(DKey[ 2], y, x, 0x00)
894 Вызывает AES_INIT_DEC_X86(DKey[ 1], x, y, 0x40)
895 Записывает в DKey[0] значение x
897 Объявляет — __m128i* Data = reinterpret_cast<__m128i*>(Contents);
898 Цикл с условием — while (NumBytes >= 32)
900   Объявляет — __m128i Block0 = _mm_loadu_si128(Data + 0);
901   Объявляет — __m128i Block1 = _mm_loadu_si128(Data + 1);
903   Записывает в Block0 значение _mm_xor_si128(Block0, DKey[0])
904   Записывает в Block1 значение _mm_xor_si128(Block1, DKey[0])
905   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[1])
906   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[1])
907   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[2])
908   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[2])
909   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[3])
910   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[3])
911   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[4])
912   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[4])
913   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[5])
914   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[5])
915   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[6])
916   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[6])
917   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[7])
918   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[7])
919   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[8])
920   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[8])
921   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[9])
922   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[9])
923   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[10])
924   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[10])
925   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[11])
926   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[11])
927   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[12])
928   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[12])
929   Записывает в Block0 значение _mm_aesdec_si128(Block0, DKey[13])
930   Записывает в Block1 значение _mm_aesdec_si128(Block1, DKey[13])
931   Записывает в Block0 значение _mm_aesdeclast_si128(Block0, DKey[14])
932   Записывает в Block1 значение _mm_aesdeclast_si128(Block1, DKey[14])
934   Вызывает _mm_storeu_si128(Data + 0, Block0)
935   Вызывает _mm_storeu_si128(Data + 1, Block1)
936   Обновляет Data операцией += с 2
937   Обновляет NumBytes операцией -= с 32
940 Если (NumBytes != 0)
942   Объявляет — __m128i Block = _mm_loadu_si128(Data);
944   Записывает в Block значение _mm_xor_si128(Block, DKey[0])
945   Записывает в Block значение _mm_aesdec_si128(Block, DKey[1])
946   Записывает в Block значение _mm_aesdec_si128(Block, DKey[2])
947   Записывает в Block значение _mm_aesdec_si128(Block, DKey[3])
948   Записывает в Block значение _mm_aesdec_si128(Block, DKey[4])
949   Записывает в Block значение _mm_aesdec_si128(Block, DKey[5])
950   Записывает в Block значение _mm_aesdec_si128(Block, DKey[6])
951   Записывает в Block значение _mm_aesdec_si128(Block, DKey[7])
952   Записывает в Block значение _mm_aesdec_si128(Block, DKey[8])
953   Записывает в Block значение _mm_aesdec_si128(Block, DKey[9])
954   Записывает в Block значение _mm_aesdec_si128(Block, DKey[10])
955   Записывает в Block значение _mm_aesdec_si128(Block, DKey[11])
956   Записывает в Block значение _mm_aesdec_si128(Block, DKey[12])
957   Записывает в Block значение _mm_aesdec_si128(Block, DKey[13])
958   Записывает в Block значение _mm_aesdeclast_si128(Block, DKey[14])
960   Вызывает _mm_storeu_si128(Data, Block)
```

<a id="sym-1198245"></a>

## AesEncryptMixArm

Source/Runtime/Core/Private/Misc/AES.cpp, строка 990 · function

```
uint32 AesEncryptMixArm(uint32 x)
```

AST · строки 990–995

```
992 Объявляет — uint8x16_t Block = vreinterpretq_u8_u32(vmovq_n_u32(x));
993 Записывает в Block значение vaeseq_u8(Block, vdupq_n_u8(0))
994 Возвращает vgetq_lane_u32(vreinterpretq_u32_u8(Block), 0)
```

<a id="sym-1198246"></a>

## AesEncryptExpandArm

Source/Runtime/Core/Private/Misc/AES.cpp, строка 997 · function

```
void AesEncryptExpandArm(FAesExpandedKeyArm * EncryptKey,const uint8 * Key)
```

AST · строки 997–1027

```
999 Объявляет — uint32 K[4 * (AES256_ROUND_COUNT + 1)];
1001 Объявляет — uint32* EKey = K;
1002 Вызывает FMemory::Memcpy(EKey, Key, FAES::FAESKey::KeySize)
1004 Цикл — for (int Index = 0; Index < AES256_ROUND_COUNT / 2; Index++, EKey += 8)
1007   Объявляет — uint32 Rcon = 1U << Index;
1009   Записывает в EKey[ 8] значение EKey[0] ^ RotateRight(AesEncryptMixArm(EKey[7]), 8) ^ Rcon
1010   Записывает в EKey[ 9] значение EKey[1] ^ EKey[ 8]
1011   Записывает в EKey[10] значение EKey[2] ^ EKey[ 9]
1012   Записывает в EKey[11] значение EKey[3] ^ EKey[10]
1014   Если (Index < AES256_ROUND_COUNT / 2 - 1)
1016     Записывает в EKey[12] значение EKey[4] ^ AesEncryptMixArm(EKey[11])
1017     Записывает в EKey[13] значение EKey[5] ^ EKey[12]
1018     Записывает в EKey[14] значение EKey[6] ^ EKey[13]
1019     Записывает в EKey[15] значение EKey[7] ^ EKey[14]
1023 Цикл — for (int Round = 0; Round <= AES256_ROUND_COUNT; Round++)
1025   Записывает в EncryptKey->Key[Round] значение vreinterpretq_u8_u32(vld1q_u32(K + Round * 4))
```

<a id="sym-1198247"></a>

## AesDecryptExpandArm

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1029 · function

```
void AesDecryptExpandArm(FAesExpandedKeyArm * DecryptKey,const uint8 * Key)
```

AST · строки 1029–1040

```
1031 Объявляет — FAesExpandedKeyArm EncryptKey;
1032 Вызывает AesEncryptExpandArm(&EncryptKey, Key)
1034 Записывает в DecryptKey->Key[0] значение EncryptKey.Key[AES256_ROUND_COUNT]
1035 Цикл — for (int Round = 1; Round < AES256_ROUND_COUNT; Round++)
1037   Записывает в DecryptKey->Key[Round] значение vaesimcq_u8(EncryptKey.Key[AES256_ROUND_COUNT - Round])
1039 Записывает в DecryptKey->Key[AES256_ROUND_COUNT] значение EncryptKey.Key[0]
```

<a id="sym-1198248"></a>

## AesEncryptArmHW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1042 · function

```
void AesEncryptArmHW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 1042–1071

```
1044 Объявляет — FAesExpandedKeyArm EncryptKey;
1045 Вызывает AesEncryptExpandArm(&EncryptKey, Key)
1047 Объявляет — const uint8x16_t* EKey = EncryptKey.Key;
1049 Цикл — for (uint64 Offset = 0; Offset < NumBytes; Offset += 16)
1051   Объявляет — uint8* Data = Contents + Offset;
1053   Объявляет — uint8x16_t Block = vld1q_u8(Data);
1054   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[0]))
1055   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[1]))
1056   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[2]))
1057   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[3]))
1058   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[4]))
1059   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[5]))
1060   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[6]))
1061   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[7]))
1062   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[8]))
1063   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[9]))
1064   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[10]))
1065   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[11]))
1066   Записывает в Block значение vaesmcq_u8(vaeseq_u8(Block, EKey[12]))
1067   Записывает в Block значение vaeseq_u8(Block, EKey[13])
1068   Записывает в Block значение veorq_u8(Block, EKey[14])
1069   Вызывает vst1q_u8(Data, Block)
```

<a id="sym-1198249"></a>

## AesDecryptArmHW

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1073 · function

```
void AesDecryptArmHW(const uint8 * Key,uint8 * Contents,uint64 NumBytes)
```

AST · строки 1073–1102

```
1075 Объявляет — FAesExpandedKeyArm DecryptKey;
1076 Вызывает AesDecryptExpandArm(&DecryptKey, Key)
1078 Объявляет — const uint8x16_t* DKey = DecryptKey.Key;
1080 Цикл — for (uint64 Offset = 0; Offset < NumBytes; Offset += 16)
1082   Объявляет — uint8* Data = Contents + Offset;
1084   Объявляет — uint8x16_t Block = vld1q_u8(Data);
1085   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[0]))
1086   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[1]))
1087   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[2]))
1088   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[3]))
1089   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[4]))
1090   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[5]))
1091   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[6]))
1092   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[7]))
1093   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[8]))
1094   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[9]))
1095   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[10]))
1096   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[11]))
1097   Записывает в Block значение vaesimcq_u8(vaesdq_u8(Block, DKey[12]))
1098   Записывает в Block значение vaesdq_u8(Block, DKey[13])
1099   Записывает в Block значение veorq_u8(Block, DKey[14])
1100   Вызывает vst1q_u8(Data, Block)
```

<a id="sym-1198250"></a>

## FAES::EncryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1110 · function

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const FAESKey & Key)
```

AST · строки 1110–1114

```
1112 Вызывает checkf(Key.IsValid(), TEXT("No valid encryption key specified"))
1113 Вызывает EncryptData(Contents, NumBytes, Key.Key, sizeof(Key.Key))
```

<a id="sym-1198251"></a>

## FAES::EncryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1116 · function

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const ANSICHAR * Key)
```

AST · строки 1116–1120

```
1118 Вызывает checkf(Key != nullptr, TEXT("No encryption key specified"))
1119 Вызывает EncryptData(Contents, NumBytes, (const uint8*)Key, TCString<ANSICHAR>::Strlen(Key))
```

<a id="sym-1198252"></a>

## FAES::EncryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1122 · function

```
void FAES::EncryptData(uint8 * Contents,uint64 NumBytes,const uint8 * KeyBytes,uint32 NumKeyBytes)
```

AST · строки 1122–1127

```
1124 Вызывает checkf(NumBytes % AESBlockSize == 0, TEXT("NumBytes needs to be a multiple of 16 bytes"))
1125 Вызывает checkf(NumKeyBytes == FAESKey::KeySize, TEXT("AES-256 key needs to be 32 bytes long"))
1126 Вызывает AesEncrypt(KeyBytes, Contents, NumBytes)
```

<a id="sym-1198253"></a>

## FAES::DecryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1129 · function

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const FAESKey & Key)
```

AST · строки 1129–1133

```
1131 Вызывает checkf(Key.IsValid(), TEXT("No valid decryption key specified"))
1132 Вызывает DecryptData(Contents, NumBytes, Key.Key, sizeof(Key.Key))
```

<a id="sym-1198254"></a>

## FAES::DecryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1135 · function

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const ANSICHAR * Key)
```

AST · строки 1135–1139

```
1137 Вызывает checkf(Key != nullptr, TEXT("No valid decryption key specified"))
1138 Вызывает DecryptData(Contents, NumBytes, (const uint8*)Key, TCString<ANSICHAR>::Strlen(Key))
```

<a id="sym-1198255"></a>

## FAES::DecryptData

Source/Runtime/Core/Private/Misc/AES.cpp, строка 1141 · function

```
void FAES::DecryptData(uint8 * Contents,uint64 NumBytes,const uint8 * KeyBytes,uint32 NumKeyBytes)
```

AST · строки 1141–1146

```
1143 Вызывает checkf(NumBytes % AESBlockSize == 0, TEXT("NumBytes needs to be a multiple of 16 bytes"))
1144 Вызывает checkf(NumKeyBytes == FAESKey::KeySize, TEXT("AES-256 key needs to be 32 bytes long"))
1145 Вызывает AesDecrypt(KeyBytes, Contents, NumBytes)
```

<a id="sym-1198256"></a>

## UE::AccessDetection::Private::SetCurrentThreadScope

Source/Runtime/Core/Private/Misc/AccessDetection.cpp, строка 13 · function

```
void UE::AccessDetection::Private::SetCurrentThreadScope(FScope * Scope)
```

AST · строки 13–18

```
15 Вызывает checkf(!!Scope != !TScope, TEXT("Nested access detection scopes are not allowed"))
16 Вызывает FPlatformAtomics::InterlockedAdd(&GNumLiveScopes, Scope ? 1 : -1)
17 Записывает в TScope значение Scope
```

<a id="sym-1198257"></a>

## UE::AccessDetection::Private::ReportCurrentThreadAccess

Source/Runtime/Core/Private/Misc/AccessDetection.cpp, строка 20 · function

```
void UE::AccessDetection::Private::ReportCurrentThreadAccess(EType Type)
```

AST · строки 20–26

```
22 Если (FScope* Scope = TScope)
24   Вызывает Scope->AddAccess(Type)
```

<a id="sym-1198258"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/App.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1198259"></a>

## FApp::GetBranchName

Source/Runtime/Core/Private/Misc/App.cpp, строка 50 · function

```
FString FApp::GetBranchName()
```

AST · строки 50–53

```
52 Возвращает FString(BuildSettings::GetBranchName())
```

<a id="sym-1198260"></a>

## FApp::GetBuildVersion

Source/Runtime/Core/Private/Misc/App.cpp, строка 55 · function

```
const TCHAR * FApp::GetBuildVersion()
```

Возвращает результат BuildSettings::GetBuildVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает BuildSettings::GetBuildVersion()
```

<a id="sym-1198261"></a>

## FApp::GetBuildURL

Source/Runtime/Core/Private/Misc/App.cpp, строка 60 · function

```
const TCHAR * FApp::GetBuildURL()
```

AST · строки 60–67

```
62 Если (FCoreDelegates::OnGetBuildURL.IsBound())
64   Возвращает FCoreDelegates::OnGetBuildURL.Execute()
66 Возвращает BuildSettings::GetBuildURL()
```

<a id="sym-1198262"></a>

## FApp::GetEngineIsPromotedBuild

Source/Runtime/Core/Private/Misc/App.cpp, строка 69 · function

```
int32 FApp::GetEngineIsPromotedBuild()
```

AST · строки 69–72

```
71 Возвращает BuildSettings::IsPromotedBuild()? 1 : 0
```

<a id="sym-1198263"></a>

## FApp::GetIsWithDebugInfo

Source/Runtime/Core/Private/Misc/App.cpp, строка 74 · function

```
bool FApp::GetIsWithDebugInfo()
```

Возвращает результат BuildSettings::IsWithDebugInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает BuildSettings::IsWithDebugInfo()
```

<a id="sym-1198264"></a>

## FApp::GetExecutingJobURL

Source/Runtime/Core/Private/Misc/App.cpp, строка 79 · function

```
const TCHAR * FApp::GetExecutingJobURL()
```

AST · строки 79–112

```
81 Если (FCoreDelegates::OnGetExecutingJobURL.IsBound())
83   Возвращает FCoreDelegates::OnGetExecutingJobURL.Execute()
86 Объявляет — static const FString URL = []() -> FString { FString HordeUrl = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL")); if (HordeUrl.IsEmpty()) { return FString(); } else { HordeUrl.RemoveFromEnd(TEXT("/")); } FString HordeJobId = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_JOBID")); if (HordeJobId.IsEmpty()) { return FString(); } FString HordeStepId = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_STEPID")); if (HordeStepId.IsEmpty()) { return FString::Printf(TEXT("%s/job/%s"), *HordeUrl, *HordeJobId); } else { return FString::Printf(TEXT("%s/job/%s?step=%s"), *HordeUrl, *HordeJobId, *HordeStepId); } }();
111 Возвращает *URL
```

<a id="sym-1198265"></a>

## FApp::GetExecutingJobURL::__anone7fa2ea70102

Source/Runtime/Core/Private/Misc/App.cpp, строка 86 · function

```
FString FApp::GetExecutingJobURL::__anone7fa2ea70102()
```

Лямбда AST · строки 86–110

```
86 Захват лямбды — []
87 Объявляет — FString HordeUrl = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_URL"));
88 Если (HordeUrl.IsEmpty())
90   Возвращает FString()
92 Иначе
94   Вызывает HordeUrl.RemoveFromEnd(TEXT("/"))
96 Объявляет — FString HordeJobId = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_JOBID"));
97 Если (HordeJobId.IsEmpty())
99   Возвращает FString()
101 Объявляет — FString HordeStepId = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_HORDE_STEPID"));
102 Если (HordeStepId.IsEmpty())
104   Возвращает FString::Printf(TEXT("%s/job/%s"), *HordeUrl, *HordeJobId)
106 Иначе
108   Возвращает FString::Printf(TEXT("%s/job/%s?step=%s"), *HordeUrl, *HordeJobId, *HordeStepId)
```

<a id="sym-1198266"></a>

## FApp::GetEpicProductIdentifier

Source/Runtime/Core/Private/Misc/App.cpp, строка 114 · function

```
FString FApp::GetEpicProductIdentifier()
```

AST · строки 114–117

```
116 Возвращает FString(TEXT(EPIC_PRODUCT_IDENTIFIER))
```

<a id="sym-1198267"></a>

## FApp::GetBuildConfiguration

Source/Runtime/Core/Private/Misc/App.cpp, строка 119 · function

```
EBuildConfiguration FApp::GetBuildConfiguration()
```

AST · строки 119–136

```
121 Ветка препроцессора — #if UE_BUILD_DEBUG
122   Возвращает EBuildConfiguration::Debug
124   Ветка препроцессора — #elif UE_BUILD_DEVELOPMENT
125     Возвращает bIsDebugGame ? EBuildConfiguration::DebugGame : EBuildConfiguration::Development
127     Ветка препроцессора — #elif UE_BUILD_SHIPPING
128       Возвращает EBuildConfiguration::Shipping
130       Ветка препроцессора — #elif UE_BUILD_TEST
131         Возвращает EBuildConfiguration::Test
133         Ветка препроцессора — #else
134           Возвращает EBuildConfiguration::Unknown
```

<a id="sym-1198268"></a>

## FApp::GetBuildTargetType

Source/Runtime/Core/Private/Misc/App.cpp, строка 138 · function

```
EBuildTargetType FApp::GetBuildTargetType()
```

AST · строки 138–153

```
140 Ветка препроцессора — #if IS_CLIENT_TARGET
141   Возвращает EBuildTargetType::Client
142   Ветка препроцессора — #elif UE_GAME
143     Возвращает EBuildTargetType::Game
144     Ветка препроцессора — #elif UE_EDITOR
145       Возвращает EBuildTargetType::Editor
146       Ветка препроцессора — #elif UE_SERVER
147         Возвращает EBuildTargetType::Server
148         Ветка препроцессора — #elif IS_PROGRAM
149           Возвращает EBuildTargetType::Program
150           Ветка препроцессора — #else
151             Операция — static_assert(false, "No host type is set.");
```

<a id="sym-1198269"></a>

## FApp::SetDebugGame

Source/Runtime/Core/Private/Misc/App.cpp, строка 156 · function

```
void FApp::SetDebugGame(bool bInIsDebugGame)
```

Выполняет присваивание bIsDebugGame из bInIsDebugGame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–159

```
158 Записывает в bIsDebugGame значение bInIsDebugGame
```

<a id="sym-1198270"></a>

## FApp::GetBuildDate

Source/Runtime/Core/Private/Misc/App.cpp, строка 162 · function

```
FString FApp::GetBuildDate()
```

AST · строки 162–165

```
164 Возвращает FString(BuildSettings::GetBuildDate())
```

<a id="sym-1198271"></a>

## FApp::GetGraphicsRHI

Source/Runtime/Core/Private/Misc/App.cpp, строка 167 · function

```
FString FApp::GetGraphicsRHI()
```

AST · строки 167–170

```
169 Возвращает GraphicsRHI
```

<a id="sym-1198272"></a>

## FApp::SetGraphicsRHI

Source/Runtime/Core/Private/Misc/App.cpp, строка 172 · function

```
void FApp::SetGraphicsRHI(FString RHIString)
```

Выполняет присваивание GraphicsRHI из RHIString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в GraphicsRHI значение RHIString
```

<a id="sym-1198273"></a>

## FApp::InitializeSession

Source/Runtime/Core/Private/Misc/App.cpp, строка 177 · function

```
void FApp::InitializeSession()
```

AST · строки 177–209

```
180 Объявляет — FString InstanceIdString;
182 Если (FParse::Value(FCommandLine::Get(), TEXT("-InstanceId="), InstanceIdString))
184   Если (!FGuid::Parse(InstanceIdString, InstanceId))
186     Вызывает UE_LOGF(LogInit, Warning, "Invalid InstanceId on command line: %ls", *InstanceIdString)
190 Объявляет — FString SessionIdString;
191 Если (FParse::Value(FCommandLine::Get(), TEXT("-SessionId="), SessionIdString))
193   Если (FGuid::Parse(SessionIdString, SessionId))
195     Записывает в Standalone значение false
197   Иначе
199     Вызывает UE_LOGF(LogInit, Warning, "Invalid SessionId on command line: %ls", *SessionIdString)
203 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-SessionName="), SessionName)
205 Если (!FParse::Value(FCommandLine::Get(), TEXT("-SessionOwner="), SessionOwner))
207   Записывает в SessionOwner значение FPlatformProcess::UserName(false)
```

<a id="sym-1198274"></a>

## FApp::IsInstalled

Source/Runtime/Core/Private/Misc/App.cpp, строка 212 · function

```
bool FApp::IsInstalled()
```

AST · строки 212–242

```
214 Объявляет — static int32 InstalledState = -1;
216 Если (InstalledState == -1)
218   Ветка препроцессора — #if UE_BUILD_SHIPPING && PLATFORM_DESKTOP && !UE_SERVER
219     Объявляет — bool bIsInstalled = true;
220     Ветка препроцессора — #else
221       Объявляет — bool bIsInstalled = false;
224   Ветка препроцессора — #if PLATFORM_DESKTOP
225     Объявляет — FString InstalledProjectBuildFile = FPaths::RootDir() / TEXT("Engine/Build/InstalledProjectBuild.txt");
226     Вызывает FPaths::NormalizeFilename(InstalledProjectBuildFile)
227     Обновляет bIsInstalled операцией |= с IFileManager::Get().FileExists(*InstalledProjectBuildFile)
231   Если (bIsInstalled)
233     Записывает в bIsInstalled значение !FParse::Param(FCommandLine::Get(), TEXT("NotInstalled"))
235   Иначе
237     Записывает в bIsInstalled значение FParse::Param(FCommandLine::Get(), TEXT("Installed"))
239   Записывает в InstalledState значение bIsInstalled ? 1 : 0
241 Возвращает InstalledState == 1
```

<a id="sym-1198275"></a>

## FApp::IsEngineInstalled

Source/Runtime/Core/Private/Misc/App.cpp, строка 245 · function

```
bool FApp::IsEngineInstalled()
```

AST · строки 245–272

```
247 Объявляет — static int32 EngineInstalledState = -1;
249 Если (EngineInstalledState == -1)
251   Объявляет — bool bIsInstalledEngine = IsInstalled();
253   Ветка препроцессора — #if PLATFORM_DESKTOP
254     Объявляет — FString InstalledBuildFile = FPaths::RootDir() / TEXT("Engine/Build/InstalledBuild.txt");
255     Вызывает FPaths::NormalizeFilename(InstalledBuildFile)
256     Обновляет bIsInstalledEngine операцией |= с IFileManager::Get().FileExists(*InstalledBuildFile)
260   Если (bIsInstalledEngine)
262     Записывает в bIsInstalledEngine значение !FParse::Param(FCommandLine::Get(), TEXT("NotInstalledEngine"))
264   Иначе
266     Записывает в bIsInstalledEngine значение FParse::Param(FCommandLine::Get(), TEXT("InstalledEngine"))
268   Записывает в EngineInstalledState значение bIsInstalledEngine ? 1 : 0
271 Возвращает EngineInstalledState == 1
```

<a id="sym-1198276"></a>

## FApp::IsUnattended

Source/Runtime/Core/Private/Misc/App.cpp, строка 274 · function

```
bool FApp::IsUnattended()
```

AST · строки 274–280

```
278 Объявляет — static bool bIsUnattended = FParse::Param(FCommandLine::Get(), TEXT("UNATTENDED"));
279 Возвращает bIsUnattended || GIsAutomationTesting
```

<a id="sym-1198277"></a>

## FApp::AllowUnattendedInput

Source/Runtime/Core/Private/Misc/App.cpp, строка 282 · function

```
bool FApp::AllowUnattendedInput()
```

AST · строки 282–288

```
286 Объявляет — static bool bUnattendedInput = FParse::Param(FCommandLine::Get(), TEXT("UnattendedInput"));
287 Возвращает bUnattendedInput
```

<a id="sym-1198278"></a>

## FApp::ShouldUseThreadingForPerformance

Source/Runtime/Core/Private/Misc/App.cpp, строка 290 · function

```
bool FApp::ShouldUseThreadingForPerformance()
```

AST · строки 290–302

```
292 Объявляет — static bool OnlyOneThread = FParse::Param(FCommandLine::Get(), TEXT("onethread")) || FParse::Param(FCommandLine::Get(), TEXT("noperfthreads")) || IsRunningDedicatedServer() || !FPlatformProcess::SupportsMultithreading() || FPlatformMisc::NumberOfCoresIncludingHyperthreads() == 1;
300 Объявляет — static bool bForceUsePerfThreads = FParse::Param(FCommandLine::Get(), TEXT("useperfthreads"));
301 Возвращает !OnlyOneThread || bForceUsePerfThreads
```

<a id="sym-1198279"></a>

## FApp::IsMultithreadServer

Source/Runtime/Core/Private/Misc/App.cpp, строка 304 · function

```
bool FApp::IsMultithreadServer()
```

AST · строки 304–308

```
306 Объявляет — static bool bIsMultithreadServer = IsRunningDedicatedServer() && UE_DEFAULT_MULTITHREAD_SERVER;
307 Возвращает bIsMultithreadServer
```

<a id="sym-1198280"></a>

## FApp::GetUnfocusedVolumeMultiplier

Source/Runtime/Core/Private/Misc/App.cpp, строка 311 · function

```
float FApp::GetUnfocusedVolumeMultiplier()
```

AST · строки 311–319

```
313 Если (!GUnfocusedVolumeMultiplierInitialised)
315   Записывает в GUnfocusedVolumeMultiplierInitialised значение true
316   Вызывает GConfig->GetFloat(TEXT("Audio"), TEXT("UnfocusedVolumeMultiplier"), UnfocusedVolumeMultiplier, GEngineIni)
318 Возвращает UnfocusedVolumeMultiplier
```

<a id="sym-1198281"></a>

## FApp::SetUnfocusedVolumeMultiplier

Source/Runtime/Core/Private/Misc/App.cpp, строка 321 · function

```
void FApp::SetUnfocusedVolumeMultiplier(float InVolumeMultiplier)
```

AST · строки 321–326

```
323 Записывает в UnfocusedVolumeMultiplier значение InVolumeMultiplier
324 Вызывает GConfig->SetFloat(TEXT("Audio"), TEXT("UnfocusedVolumeMultiplier"), UnfocusedVolumeMultiplier, GEngineIni)
325 Записывает в GUnfocusedVolumeMultiplierInitialised значение true
```

<a id="sym-1198282"></a>

## FApp::SetUseVRFocus

Source/Runtime/Core/Private/Misc/App.cpp, строка 328 · function

```
void FApp::SetUseVRFocus(bool bInUseVRFocus)
```

AST · строки 328–332

```
330 Вызывает UE_CLOGF(bUseVRFocus != bInUseVRFocus, LogApp, Verbose, "UseVRFocus has changed to %d", int(bInUseVRFocus))
331 Записывает в bUseVRFocus значение bInUseVRFocus
```

<a id="sym-1198283"></a>

## FApp::SetHasVRFocus

Source/Runtime/Core/Private/Misc/App.cpp, строка 334 · function

```
void FApp::SetHasVRFocus(bool bInHasVRFocus)
```

AST · строки 334–338

```
336 Вызывает UE_CLOGF(bHasVRFocus != bInHasVRFocus, LogApp, Verbose, "HasVRFocus has changed to %d", int(bInHasVRFocus))
337 Записывает в bHasVRFocus значение bInHasVRFocus
```

<a id="sym-1198284"></a>

## FApp::SetHasFocusFunction

Source/Runtime/Core/Private/Misc/App.cpp, строка 340 · function

```
void FApp::SetHasFocusFunction(bool (* InHasFocusFunction)())
```

Выполняет присваивание HasFocusFunction из InHasFocusFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в HasFocusFunction значение InHasFocusFunction
```

<a id="sym-1198285"></a>

## FApp::HasFocus

Source/Runtime/Core/Private/Misc/App.cpp, строка 345 · function

```
bool FApp::HasFocus()
```

AST · строки 345–367

```
347 Если (FApp::IsBenchmarking())
349   Возвращает true
352 Если (FApp::UseVRFocus())
354   Возвращает FApp::HasVRFocus()
358 Объявляет — bool bHasFocus = true;
361 Ветка препроцессора — #if PLATFORM_DESKTOP
362   Вызывает check(HasFocusFunction)
366 Возвращает HasFocusFunction ? HasFocusFunction() : bHasFocus
```

<a id="sym-1198286"></a>

## FApp::PrintStartupLogMessages

Source/Runtime/Core/Private/Misc/App.cpp, строка 369 · function

```
void FApp::PrintStartupLogMessages()
```

AST · строки 369–435

```
371 Вызывает UE_LOGF(LogInit, Log, "ExecutableName: %ls", FPlatformProcess::ExecutableName(false))
372 Вызывает UE_LOGF(LogInit, Log, "Build: %ls", FApp::GetBuildVersion())
374 Вызывает UE_LOGF(LogInit, Log, "Platform=%ls", ANSI_TO_TCHAR(FPlatformProperties::PlatformName()))
375 Вызывает UE_LOGF(LogInit, Log, "MachineId=%ls", *FPlatformMisc::GetLoginId())
376 Вызывает UE_LOGF(LogInit, Log, "DeviceId=%ls", *FPlatformMisc::GetDeviceId())
378 Вызывает UE_LOGF(LogInit, Log, "Engine Version: %ls", *FEngineVersion::Current().ToString())
379 Вызывает UE_LOGF(LogInit, Log, "Compatible Engine Version: %ls", *FEngineVersion::CompatibleWith().ToString())
380 Вызывает UE_LOGF(LogInit, Log, "Net CL: %u", FNetworkVersion::GetNetworkCompatibleChangelist())
381 Объявляет — FString OSLabel, OSVersion;
382 Вызывает FPlatformMisc::GetOSVersions(OSLabel, OSVersion)
383 Вызывает UE_LOGF(LogInit, Log, "OS: %ls (%ls), CPU: %ls, GPU: %ls", *OSLabel, *OSVersion, *FPlatformMisc::GetCPUBrand(), *FPlatformMisc::GetPrimaryGPUBrand())
384 Вызывает UE_LOGF(LogInit, Log, "CPU Model ID: %x, microcode revision: %x", FPlatformMisc::GetCPUModelID(), FPlatformMisc::GetCPUMicrocodeRevision())
386 Вызывает UE_LOGF(LogInit, Log, "Compiled (64-bit): %ls %ls", BuildSettings::GetBuildDate(), BuildSettings::GetBuildTime())
388 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
389   Вызывает UE_LOGF(LogInit, Log, "Architecture: arm64")
390   Ветка препроцессора — #elif PLATFORM_CPU_X86_FAMILY
391     Вызывает UE_LOGF(LogInit, Log, "Architecture: x64")
392     Ветка препроцессора — #elif defined(UE_ARCH_NAME)
393       Вызывает UE_LOGF(LogInit, Log, "Architecture: %s", UE_STRINGIZE(UE_ARCH_NAME))
394       Ветка препроцессора — #else
395         Операция — #error No architecture name defined!
399 Ветка препроцессора — #if defined(__clang__)
400   Вызывает UE_LOGF(LogInit, Log, "Compiled with Clang: %ls", ANSI_TO_TCHAR(__clang_version__))
401   Ветка препроцессора — #elif defined(__INTEL_COMPILER)
402     Вызывает UE_LOGF(LogInit, Log, "Compiled with ICL: %d", __INTEL_COMPILER)
403     Ветка препроцессора — #elif defined( _MSC_VER )
404       Ветка препроцессора — #ifndef __INTELLISENSE__ // Intellisense compiler doesn't support _MSC_FULL_VER
406         Объявляет — const FString VisualCPPVersion(FString::Printf(TEXT("%d"), _MSC_FULL_VER));
407         Объявляет — const FString VisualCPPRevisionNumber(FString::Printf(TEXT("%02d"), _MSC_BUILD));
408         Вызывает UE_LOGF(LogInit, Log, "Compiled with Visual C++: %ls.%ls.%ls.%ls", *VisualCPPVersion.Mid(0, 2), // Major version *VisualCPPVersion.Mid(2, 2), // Minor version *VisualCPPVersion.Mid(4), // Build version *VisualCPPRevisionNumber // Revision number )
416       Ветка препроцессора — #else
417         Вызывает UE_LOGF(LogInit, Log, "Compiled with unrecognized C++ compiler")
420 Вызывает UE_LOGF(LogInit, Log, "Build Configuration: %ls", LexToString(FApp::GetBuildConfiguration()))
421 Вызывает UE_LOGF(LogInit, Log, "Branch Name: %ls", *FApp::GetBranchName())
422 Объявляет — FString FilteredString = FCommandLine::IsCommandLineLoggingFiltered() ? TEXT("Filtered ") : TEXT("");
423 Вызывает UE_LOGF(LogInit, Log, "%lsCommand Line: %ls", *FilteredString, FCommandLine::GetForLogging())
424 Вызывает UE_LOGF(LogInit, Log, "Base Directory: %ls", FPlatformProcess::BaseDir())
426 Вызывает UE_LOGF(LogInit, Log, "Allocator: %ls", UE::Private::GMalloc->GetDescriptiveName())
427 Вызывает UE_LOGF(LogInit, Log, "Installed Engine Build: %d", FApp::IsEngineInstalled() ? 1 : 0)
428 Вызывает UE_LOGF(LogInit, Log, "This binary is optimized with LTO: %ls, PGO: %ls, instrumented for PGO data collection: %ls", PLATFORM_COMPILER_OPTIMIZATION_LTCG ? TEXT("yes") : TEXT("no"), FPlatformMisc::IsPGOEnabled() ? TEXT("yes") : TEXT("no"), FPlatformMisc::IsPGICapableBinary() ? TEXT("yes") : TEXT("no") )
434 Вызывает FDevVersionRegistration::DumpVersionsToLog()
```

<a id="sym-1198287"></a>

## FApp::GetZenStoreProjectId

Source/Runtime/Core/Private/Misc/App.cpp, строка 437 · function

```
FString FApp::GetZenStoreProjectId(FStringView SubProject)
```

AST · строки 437–455

```
439 Объявляет — FString ProjectId;
440 Если (FParse::Value(FCommandLine::Get(), TEXT("-ZenStoreProject="), ProjectId))
442   Возвращает ProjectId
445 Ветка препроцессора — #if PLATFORM_DESKTOP
446   Если (FPaths::IsProjectFilePathSet())
448     Возвращает GetZenStoreProjectIdForProject(FPaths::GetProjectFilePath(), SubProject)
450   Вызывает UE_LOGF(LogInit, Fatal, "GetZenStoreProjectId() called before having a valid project file path")
451   Ветка препроцессора — #else
452     Вызывает UE_LOGF(LogInit, Fatal, "-ZenStoreProject command line argument is required to run from Zen")
454 Возвращает FString()
```

<a id="sym-1198288"></a>

## FApp::GetZenStoreProjectIdForProject

Source/Runtime/Core/Private/Misc/App.cpp, строка 458 · function

```
FString FApp::GetZenStoreProjectIdForProject(FStringView ProjectFilePath,FStringView SubProject)
```

AST · строки 458–481

```
460 Если (ProjectFilePath.IsEmpty())
462   Возвращает FString()
465 Объявляет — FString ProjectFilePathStr(ProjectFilePath);
466 Объявляет — FString AbsProjectFilePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectFilePathStr);
467 Записывает в AbsProjectFilePath значение FPaths::FindCorrectCase(AbsProjectFilePath)
468 Объявляет — FTCHARToUTF8 AbsProjectFilePathUTF8(*AbsProjectFilePath);
470 Объявляет — FString HashString = FMD5::HashBytes((unsigned char*)AbsProjectFilePathUTF8.Get(), AbsProjectFilePathUTF8.Length()).Left(8);
471 Объявляет — FString ProjectName = FPaths::GetBaseFilename(ProjectFilePathStr);
473 Если (SubProject.IsEmpty())
475   Возвращает FString::Printf(TEXT("%s.%.8s"), *ProjectName, *HashString)
477 Иначе
479   Возвращает FString::Printf(TEXT("%s.%.*s.%.8s"), *ProjectName, SubProject.Len(), SubProject.GetData(), *HashString)
```

<a id="sym-1198289"></a>

## FApp::GetInstanceId

Source/Runtime/Core/Private/Misc/App.cpp, строка 485 · function

```
FGuid FApp::GetInstanceId()
```

AST · строки 485–488

```
487 Возвращает InstanceId
```

<a id="sym-1198290"></a>

## FApp::GetSessionObjectId

Source/Runtime/Core/Private/Misc/App.cpp, строка 490 · function

```
const FCbObjectId & FApp::GetSessionObjectId()
```

Границы Ctags · строки 490–494

```
492 Объявляет — static const FCbObjectId SessionObjectId = FCbObjectId::NewObjectId();
493 Возвращает SessionObjectId
```

<a id="sym-1198291"></a>

## FAppTime::Fork

Source/Runtime/Core/Private/Misc/AppTime.cpp, строка 9 · function

```
TSharedPtr<const FAppTime> FAppTime::Fork()
```

AST · строки 9–18

```
11 Если (IsInSlateThread())
14   Возвращает MakeShared<FAppTime>(GameThreadInstance)
17 Возвращает TLSInstance
```

<a id="sym-1198292"></a>

## FAppTime::Restore

Source/Runtime/Core/Private/Misc/AppTime.cpp, строка 20 · function

```
void FAppTime::Restore(TSharedPtr<const FAppTime> && Ptr)
```

AST · строки 20–23

```
22 Записывает в TLSInstance значение MoveTemp(Ptr)
```

<a id="sym-1198293"></a>

## FAppTime::Get

Source/Runtime/Core/Private/Misc/AppTime.cpp, строка 25 · function

```
const FAppTime & FAppTime::Get()
```

Границы Ctags с фрагментами · строки 25–47

```
27 Если (TLSInstance.IsValid())
29   Возвращает *TLSInstance
31 Иначе
31   Если (IsInSlateThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread())
34     Возвращает GameThreadInstance
36   Иначе
38     Вызывает ensureMsgf(IsInGameThread(), TEXT("Attempted to retrieve FAppTime on a thread where there is no inherited time context. " ) TEXT("Copies of the game thread's FAppTime are passed automatically through the TaskGraph via " ) TEXT("FInheritedContextBase / FInheritedContextScope, to ensure the values are pipelined correctly ") TEXT("to tasks that may be running concurrently. The current thread or task has not been directly " ) TEXT("or indirectly spawned from the game thread, so it did not receive a time context." ))
45     Возвращает GameThreadInstance
```

<a id="sym-1198294"></a>

## FAppTime::Get_UnsafeNoCheck

Source/Runtime/Core/Private/Misc/AppTime.cpp, строка 49 · function

```
const FAppTime & FAppTime::Get_UnsafeNoCheck()
```

Границы Ctags · строки 49–60

```
52 Если (TLSInstance.IsValid())
54   Возвращает *TLSInstance
59 Возвращает GameThreadInstance
```

<a id="sym-1198295"></a>

## FAppTime::Set

Source/Runtime/Core/Private/Misc/AppTime.cpp, строка 62 · function

```
void FAppTime::Set(const FAppTime & NewValue)
```

AST · строки 62–67

```
64 Вызывает checkf(IsInGameThread(), TEXT("Only the game thread may set the current FAppTime value, to ensure parallel tasks receive the correct value via task context inheritance."))
65 Записывает в GameThreadInstance значение NewValue
66 Записывает в TLSInstance значение MakeShared<FAppTime>(GameThreadInstance)
```

<a id="sym-1198296"></a>

## FArchiveMD5::GetArchiveName

Source/Runtime/Core/Private/Misc/ArchiveMD5.cpp, строка 8 · function

```
FString FArchiveMD5::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveMD5". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает TEXT("FArchiveMD5")
```

<a id="sym-1198297"></a>

## __anon903d68a30111::FTempCommandLineScope::FTempCommandLineScope

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 69 · function

```
__anon903d68a30111::FTempCommandLineScope::FTempCommandLineScope()
```

AST · строки 69–76

```
71 Если (!FCommandLine::IsInitialized())
73   Вызывает FCommandLine::Set(TEXT(""))
74   Записывает в bShouldReset значение true
```

<a id="sym-1198298"></a>

## __anon903d68a30111::FTempCommandLineScope::~FTempCommandLineScope

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 78 · function

```
__anon903d68a30111::FTempCommandLineScope::~FTempCommandLineScope()
```

AST · строки 78–84

```
80 Если (bShouldReset)
82   Вызывает FCommandLine::Reset()
```

<a id="sym-1198299"></a>

## __anon903d68a30202

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 155 · function

```
__anon903d68a30202()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — []
157 Записывает в GEnsureResetState значение (uint8)(GEnsureResetState + 1)
```

<a id="sym-1198300"></a>

## PrintScriptCallstack

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 167 · function

```
void PrintScriptCallstack()
```

AST · строки 167–173

```
169 Если (GPrintScriptCallStackFn)
171   Вызывает GPrintScriptCallStackFn()
```

<a id="sym-1198301"></a>

## AssertFailedImplV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 175 · function

```
void AssertFailedImplV(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Format,va_list Args)
```

AST с фрагментами · строки 175–192

```
177 Объявляет — FTempCommandLineScope TempCommandLine;
183 Записывает в bHasAsserted значение true
185 Если (GError)
187   Объявляет — TCHAR DescriptionString[4096];
188   Вызывает FCString::GetVarArgs(DescriptionString, UE_ARRAY_COUNT(DescriptionString), Format, Args)
189   Вызывает GError->SetErrorProgramCounter(ProgramCounter)
190   Вызывает GError->Logf(TEXT("Assertion failed: %hs" FILE_LINE_DESC_ANSI "\n%s\n"), Expr, File, Line, DescriptionString)
```

<a id="sym-1198302"></a>

## FErrorHistWriter::UE_NONCOPYABLE

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 197 · prototype

```
FErrorHistWriter::UE_NONCOPYABLE(FErrorHistWriter)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1198303"></a>

## FErrorHistWriter::FErrorHistWriter

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 199 · function

```
FErrorHistWriter::FErrorHistWriter()
```

Передаёт управление FailDebugMutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает FailDebugMutex.Lock()
```

<a id="sym-1198304"></a>

## FErrorHistWriter::~FErrorHistWriter

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 204 · function

```
FErrorHistWriter::~FErrorHistWriter()
```

AST · строки 204–208

```
206 Вызывает TerminateWith(TEXT(""))
207 Вызывает FailDebugMutex.Unlock()
```

<a id="sym-1198305"></a>

## FErrorHistWriter::TerminateWith

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 210 · function

```
void FErrorHistWriter::TerminateWith(const TCHAR * Text)
```

AST · строки 210–219

```
212 Объявляет — const int32 TextLen = FCString::Strlen(Text);
213 Если (Index + TextLen >= Capacity)
215   Записывает в Index значение Capacity - TextLen - 1
217 Вызывает Append(Text)
218 Записывает в GErrorHist[Index] значение TCHAR(0)
```

<a id="sym-1198306"></a>

## FErrorHistWriter::Append

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 221 · function

```
void FErrorHistWriter::Append(const TCHAR * Text)
```

AST · строки 221–230

```
223 Объявляет — const int32 TextLen = FCString::Strlen(Text);
224 Объявляет — const int32 CopyLen = FPlatformMath::Min(TextLen + 1, Capacity - Index);
225 Если (CopyLen > 1)
227   Вызывает FCString::Strncpy(GErrorHist + Index, Text, CopyLen)
228   Обновляет Index операцией += с CopyLen - 1
```

<a id="sym-1198307"></a>

## FErrorHistWriter::Append

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 233 · function

```
void FErrorHistWriter::Append(const CharType * Text)
```

AST · строки 233–244

```
235 Если (const int32 TextLen = TCString<CharType>::Strlen(Text))
237   Объявляет — const int32 RequiredLen = FPlatformString::ConvertedLength<TCHAR>(Text, TextLen);
238   Если (Index + RequiredLen < Capacity)
240     Вызывает FPlatformString::Convert(GErrorHist + Index, RequiredLen, Text, TextLen)
241     Обновляет Index операцией += с RequiredLen
```

<a id="sym-1198308"></a>

## FErrorHistWriter::AppendV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 246 · function

```
void FErrorHistWriter::AppendV(const TCHAR * Format,va_list Args)
```

AST · строки 246–250

```
248 Объявляет — const int32 Len = FPlatformString::GetVarArgs(GErrorHist + Index, Capacity - Index, Format, Args);
249 Записывает в Index значение FMath::Clamp(Index, Index + Len, Capacity - 1)
```

<a id="sym-1198309"></a>

## FErrorHistWriter::AppendV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 252 · function

```
void FErrorHistWriter::AppendV(const UTF8CHAR * Format,va_list Args)
```

AST · строки 252–258

```
254 Если (const int32 Len = TCString<UTF8CHAR>::GetVarArgs(Utf8Scratch, UE_ARRAY_COUNT(Utf8Scratch), Format, Args); Len > 0)
256   Вызывает Append(Utf8Scratch)
```

<a id="sym-1198310"></a>

## FErrorHistWriter::AppendV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 260 · function

```
UE_REWRITE void FErrorHistWriter::AppendV(const ANSICHAR * Format,va_list Args)
```

AST · строки 260–263

```
262 Вызывает AppendV((const UTF8CHAR*)Format, Args)
```

<a id="sym-1198311"></a>

## FErrorHistWriter::Appendf

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 265 · function

```
void FErrorHistWriter::Appendf(const TCHAR * Format,...)
```

AST · строки 265–271

```
267 Объявляет — va_list Args;
268 Вызывает va_start(Args, Format)
269 Вызывает AppendV(Format, Args)
270 Вызывает va_end(Args)
```

<a id="sym-1198312"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 288 · function

```
FORCENOINLINE void StaticFailDebugV(const TCHAR * Error,const ANSICHAR * Expression,const ANSICHAR * File,int32 Line,bool bIsEnsure,void * ProgramCounter,const TCHAR * Message,const FormatCharType * DescriptionFormat,va_list DescriptionArgs)
```

AST · строки 288–342

```
299 Вызывает PrintScriptCallstack()
303 Объявляет — ANSICHAR StackTrace[4096] = "";
304 Если (FPlatformProperties::AllowsCallStackDumpDuringAssert() && !bIsEnsure)
306   Ветка препроцессора — #if ASSERT_DISABLE_BACKTRACE_DUE_TO_ASAN
307     Вызывает FCStringAnsi::Snprintf(StackTrace, UE_ARRAY_COUNT(StackTrace), "(callstack disabled due to ASAN)")
308     Ветка препроцессора — #else
309       Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, UE_ARRAY_COUNT(StackTrace), ProgramCounter)
313 Объявляет — FErrorHistWriter Writer;
314 Вызывает Writer.Append(Error)
315 Вызывает Writer.Append(Expression)
316 Вызывает Writer.Appendf(TEXT(FILE_LINE_DESC_ANSI "\n"), File ? File : "Unknown", Line)
317 Если (Message)
319   Вызывает Writer.Append(Message)
320   Вызывает Writer.TerminateWith(TEXT("\n"))
322 Если (DescriptionFormat)
324   Вызывает Writer.AppendV(DescriptionFormat, DescriptionArgs)
325   Вызывает Writer.TerminateWith(TEXT("\n"))
328 Вызывает FPlatformMisc::LowLevelOutputDebugString(GErrorHist)
330 Если (*StackTrace)
332   Вызывает Writer.Append(StackTrace)
333   Вызывает Writer.TerminateWith(TEXT("\n"))
336 Вызывает Writer.TerminateWith(TEXT("\r\n\r\n"))
338 Если (GError)
340   Вызывает GError->SetErrorProgramCounter(ProgramCounter)
```

<a id="sym-1198313"></a>

## StaticFailDebug

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 344 · function

```
FORCENOINLINE void VARARGS StaticFailDebug(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Message)
```

AST · строки 344–348

```
346 Объявляет — va_list DescriptionArgs{};
347 Вызывает StaticFailDebugV(Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, Message, /*DescriptionFormat*/ (const TCHAR*)nullptr, DescriptionArgs)
```

<a id="sym-1198314"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 350 · function

```
FORCENOINLINE void VARARGS StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * DescriptionFormat,va_list DescriptionArgs)
```

Передаёт управление StaticFailDebugV с аргументами Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает StaticFailDebugV(Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs)
```

<a id="sym-1198315"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 355 · function

```
FORCENOINLINE void VARARGS StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const ANSICHAR * DescriptionFormat,va_list DescriptionArgs)
```

Передаёт управление StaticFailDebugV с аргументами Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает StaticFailDebugV(Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs)
```

<a id="sym-1198316"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 360 · function

```
FORCENOINLINE void VARARGS StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const UTF8CHAR * DescriptionFormat,va_list DescriptionArgs)
```

Передаёт управление StaticFailDebugV с аргументами Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает StaticFailDebugV(Error, /*Expression*/ "", File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, DescriptionFormat, DescriptionArgs)
```

<a id="sym-1198317"></a>

## FDebug::HasAsserted

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 366 · function

```
bool FDebug::HasAsserted()
```

AST · строки 366–369

```
368 Возвращает bHasAsserted
```

<a id="sym-1198318"></a>

## FDebug::IsEnsuring

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 372 · function

```
bool FDebug::IsEnsuring()
```

Результат определяет оператор > для левого операнда ActiveEnsureCount и правого операнда 0.

AST · строки 372–375

```
374 Возвращает ActiveEnsureCount > 0
```

<a id="sym-1198319"></a>

## FDebug::GetNumEnsureFailures

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 376 · function

```
SIZE_T FDebug::GetNumEnsureFailures()
```

Возвращает результат NumEnsureFailures.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает NumEnsureFailures.Load()
```

<a id="sym-1198320"></a>

## FDebug::LogFormattedMessageWithCallstack

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 381 · function

```
void FDebug::LogFormattedMessageWithCallstack(const FName & InLogName,const ANSICHAR * File,int32 Line,const TCHAR * Heading,const TCHAR * Message,ELogVerbosity::Type Verbosity)
```

AST · строки 381–448

```
383 Объявляет — FLogCategoryName LogName(InLogName);
385 Объявляет — const bool bLowLevel = LogName == NAME_None;
386 Объявляет — const bool bWriteUATMarkers = FParse::Param(FCommandLine::Get(), TEXT("CrashForUAT")) && FParse::Param(FCommandLine::Get(), TEXT("stdout")) && !bLowLevel;
388 Если (bWriteUATMarkers)
390   Вызывает UE::Logging::Private::LogDebugMessageLine(File, Line, LogName, Verbosity, TEXT("begin: stack for UAT"))
393 Если (bLowLevel)
395   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), Heading)
397 Иначе
399   Вызывает UE::Logging::Private::LogDebugMessageLine(File, Line, LogName, Verbosity, Heading)
400   Вызывает UE::Logging::Private::LogDebugMessageLine(File, Line, LogName, Verbosity, TEXT(""))
403 Цикл — for (const TCHAR* LineStart = Message;; )
405   Объявляет — TCHAR SingleLine[1024];
408   Объявляет — const TCHAR* LineEnd = LineStart;
409   Объявляет — TCHAR* SingleLineWritePos = SingleLine;
410   Объявляет — int32 SpaceRemaining = UE_ARRAY_COUNT(SingleLine) - 1;
412   Цикл с условием — while (SpaceRemaining > 0 && *LineEnd != 0 && *LineEnd != '\r' && *LineEnd != '\n')
414     Записывает в *SingleLineWritePos++ значение *LineEnd++
415     Операция — --SpaceRemaining
419   Записывает в *SingleLineWritePos значение TEXT('\0')
422   Объявляет — const TCHAR* Prefix = (FCString::Strnicmp(LineStart, TEXT("0x"), 2) == 0) ? TEXT("[Callstack] ") : TEXT("");
425   Если (bLowLevel)
427     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s%s\n"), Prefix, SingleLine)
429   Иначе
431     Вызывает UE::Logging::Private::LogDebugMessageLine(File, Line, LogName, Verbosity, SingleLine, Prefix)
435   Если (*LineEnd == 0)
437     Выходит из ближайшего цикла или switch — break;
441   Записывает в LineStart значение (LineEnd[0] == '\r' && LineEnd[1] == '\n') ? (LineEnd + 2) : (LineEnd + 1)
444 Если (bWriteUATMarkers)
446   Вызывает UE::Logging::Private::LogDebugMessageLine(File, Line, LogName, Verbosity, TEXT("end: stack for UAT"))
```

<a id="sym-1198321"></a>

## FDebug::LogAssertFailedMessageImpl

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 456 · function

```
FORCENOINLINE void FDebug::LogAssertFailedMessageImpl(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Fmt,...)
```

AST · строки 456–462

```
458 Объявляет — va_list Args;
459 Вызывает va_start(Args, Fmt)
460 Вызывает LogAssertFailedMessageImplV(Expr, File, Line, ProgramCounter, Fmt, Args)
461 Вызывает va_end(Args)
```

<a id="sym-1198322"></a>

## FDebug::LogAssertFailedMessageImplV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 464 · function

```
void FDebug::LogAssertFailedMessageImplV(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Fmt,va_list Args)
```

AST · строки 464–471

```
467 Если ( !GIsCriticalError )
469   Вызывает StaticFailDebugV(TEXT("Assertion failed: "), Expr, File, Line, /*bIsEnsure*/ false, ProgramCounter, /*Message*/ nullptr, Fmt, Args)
```

<a id="sym-1198323"></a>

## SetEnsureHandler

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 475 · function

```
TFunction<bool (const FEnsureHandlerArgs & Args)> SetEnsureHandler(TFunction<bool (const FEnsureHandlerArgs & Args)> Handler)
```

AST · строки 475–480

```
477 Объявляет — TFunction<bool(const FEnsureHandlerArgs& Args)> OldHandler = EnsureHandler;
478 Записывает в EnsureHandler значение MoveTemp(Handler)
479 Возвращает OldHandler
```

<a id="sym-1198324"></a>

## GetEnsureHandler

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 482 · function

```
TFunction<bool (const FEnsureHandlerArgs & Args)> GetEnsureHandler()
```

AST · строки 482–485

```
484 Возвращает EnsureHandler
```

<a id="sym-1198325"></a>

## FDebug::EnsureFailed

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 497 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE void FDebug::EnsureFailed(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Msg)
```

AST с фрагментами · строки 497–707

```
499 Если (UNLIKELY(EnsureHandler && EnsureHandler({ Expr, Msg })))
501   Завершает вызов без значения
503 Объявляет — FTempCommandLineScope TempCommandLine;
506 Если (FPlatformTime::GetSecondsPerCycle() == 0.0)
508   Завершает вызов без значения
511 Операция — ++NumEnsureFailures
513 Ветка препроцессора — #if STATS
514   Объявляет — FString EnsureFailedPerfMessage = FString::Printf(TEXT("FDebug::EnsureFailed"));
515   Вызывает SCOPE_LOG_TIME_IN_SECONDS(*EnsureFailedPerfMessage, nullptr)
519 Объявляет — const bool bShouldCrash = false;
520 Если ( bShouldCrash )
523   Вызывает FDebug::LogAssertFailedMessageImpl( Expr, File, Line, ProgramCounter, TEXT("%s"), Msg )
524   Завершает вызов без значения
528 Вызывает FPlatformAtomics::InterlockedIncrement(&ActiveEnsureCount)
530 Объявляет — va_list DescriptionArgs{};
531 Вызывает StaticFailDebugV(TEXT("Ensure condition failed: "), Expr, File, Line, /*bIsEnsure*/ true, ProgramCounter, Msg, (const TCHAR*)nullptr, DescriptionArgs)
534 Если (FPlatformMisc::IsDebuggerPresent() && !GAlwaysReportCrash)
536   Объявляет — const FString CombinedErrorMsg = FString::Printf(TEXT("Ensure condition failed: %hs" FILE_LINE_DESC_ANSI "\n%s\n"), Expr, File, Line, Msg);
537   Вызывает FCoreDelegates::OnEnsureFailed.Broadcast(Expr, File, Line, Msg, *CombinedErrorMsg)
539   Ветка препроцессора — #if !NO_LOGGING
540     Если (GEnsuresAreErrors)
542       Вызывает UE_LOGFMT(LogOutputDevice, Error, "{CombinedErrorMsg}", CombinedErrorMsg)
544     Иначе
546       Вызывает UE_LOGFMT(LogOutputDevice, Warning, "{CombinedErrorMsg}", CombinedErrorMsg)
550 Иначе
553   Объявляет — bool bShouldSendNewReport = false;
556   Объявляет — TStringBuilder<1024> ErrorMsg;
557   Вызывает ErrorMsg.Appendf(TEXT("Ensure condition failed: %hs " FILE_LINE_DESC_ANSI LINE_TERMINATOR_ANSI "%s" LINE_TERMINATOR_ANSI "Stack: " LINE_TERMINATOR_ANSI), Expr, File, Line, Msg)
561   Объявляет — const SIZE_T StackTraceSize = 65535;
562   Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)FMemory::SystemMalloc(StackTraceSize);
563   Если (StackTrace != NULL)
568     Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
569     Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
572     Ветка препроцессора — #if STATS
573       Объявляет — FString StackWalkPerfMessage = FString::Printf(TEXT("FPlatformStackWalk::StackWalkAndDump"));
574       Вызывает SCOPE_LOG_TIME_IN_SECONDS(*StackWalkPerfMessage, nullptr)
576     Записывает в StackTrace[0] значение 0
577     Ветка препроцессора — #if ASSERT_DISABLE_BACKTRACE_DUE_TO_ASAN
578       Вызывает FCStringAnsi::Snprintf(StackTrace, StackTraceSize, "(callstack disabled due to ASAN)")
579       Ветка препроцессора — #else
580         Вызывает FPlatformStackWalk::StackWalkAndDumpEx(StackTrace, StackTraceSize, ProgramCounter, FGenericPlatformStackWalk::EStackWalkFlags::FlagsUsedWhenHandlingEnsure)
585     Вызывает ErrorMsg.Append(StackTrace)
586     Вызывает FMemory::SystemFree(StackTrace)
589     Ветка препроцессора — #if !NO_LOGGING
590       Вызывает FDebug::LogFormattedMessageWithCallstack(LogOutputDevice.GetCategoryName(), __FILE__, __LINE__, TEXT("=== Handled ensure: ==="), *ErrorMsg, (GEnsuresAreErrors ? ELogVerbosity::Error : ELogVerbosity::Warning))
592     Вызывает GLog->Flush()
594     Вызывает FCoreDelegates::OnEnsureFailed.Broadcast(Expr, File, Line, Msg, *ErrorMsg)
597     Ветка препроцессора — #if !NO_LOGGING
598       Если (GEnsuresAreErrors)
600         Вызывает TRACE_LOG_MESSAGE(LogOutputDevice, Error, TEXT("%s"), *ErrorMsg)
602       Иначе
604         Вызывает TRACE_LOG_MESSAGE(LogOutputDevice, Warning, TEXT("%s"), *ErrorMsg)
607     Если (FParse::Param(FCommandLine::Get(), TEXT("nocrashreports")))
609       Завершает вызов без значения
613     Если (GEnsuresAreErrors)
616       Объявляет — const uint32 MaxPreviousErrorsToTrack = 4;
617       Объявляет — static uint32 StaticPreviousErrorCount = 0;
618       Если (StaticPreviousErrorCount < MaxPreviousErrorsToTrack)
622         Объявляет — bool bHasErrorAlreadyBeenReported = false;
625         Объявляет — static uint32 StaticPreviousErrorCRCs[MaxPreviousErrorsToTrack];
630         Объявляет — const uint32 ErrorStrCRC = FCrc::StrCrc_DEPRECATED(*ErrorMsg);
632         Цикл — for (uint32 CurErrorIndex = 0; CurErrorIndex < StaticPreviousErrorCount; ++CurErrorIndex)
634           Если (StaticPreviousErrorCRCs[CurErrorIndex] == ErrorStrCRC)
637             Записывает в bHasErrorAlreadyBeenReported значение true
638             Выходит из ближайшего цикла или switch — break;
643         Записывает в StaticPreviousErrorCRCs[StaticPreviousErrorCount++] значение ErrorStrCRC
645         Если (!bHasErrorAlreadyBeenReported)
647           Ветка препроцессора — #if STATS
648             Объявляет — FString SubmitErrorReporterfMessage = FString::Printf(TEXT("SubmitErrorReport"));
649             Вызывает SCOPE_LOG_TIME_IN_SECONDS(*SubmitErrorReporterfMessage, nullptr)
652           Вызывает FCoreDelegates::OnHandleSystemEnsure.Broadcast()
654           Вызывает FPlatformMisc::SubmitErrorReport(*ErrorMsg, EErrorReportMode::Balloon)
656           Записывает в bShouldSendNewReport значение true
661   Иначе
663     Объявляет — const FString CombinedErrorMsg = FString::Printf(TEXT("Ensure condition failed: %hs" FILE_LINE_DESC_ANSI "\n%s\n"), Expr, File, Line, Msg);
664     Вызывает FCoreDelegates::OnEnsureFailed.Broadcast(Expr, File, Line, Msg, *CombinedErrorMsg)
666     Если (FParse::Param(FCommandLine::Get(), TEXT("nocrashreports")))
668       Завершает вызов без значения
673     Записывает в bShouldSendNewReport значение !!GEnsuresAreErrors
676     Ветка препроцессора — #if !NO_LOGGING
677       Если (GEnsuresAreErrors)
679         Вызывает UE_LOGFMT(LogOutputDevice, Error, "Ensure condition failed: {Expr} [File:{File}] [Line: {Line}]", Expr, File, Line)
681       Иначе
683         Вызывает UE_LOGFMT(LogOutputDevice, Warning, "Ensure condition failed: {Expr} [File:{File}] [Line: {Line}]", Expr, File, Line)
688   Если (bShouldSendNewReport)
690     Ветка препроцессора — #if STATS
691       Объявляет — FString SendNewReportMessage = FString::Printf(TEXT("SendNewReport"));
692       Вызывает SCOPE_LOG_TIME_IN_SECONDS(*SendNewReportMessage, nullptr)
695     Ветка препроцессора — #if PLATFORM_USE_REPORT_ENSURE
696       Объявляет — UE::TUniqueLock Lock(FailDebugMutex);
697       Вызывает ReportEnsure(*ErrorMsg, ProgramCounter)
699       Записывает в GErrorHist[0] значение TEXT('\0')
700       Записывает в GErrorExceptionDescription[0] значение TEXT('\0')
706 Вызывает FPlatformAtomics::InterlockedDecrement(&ActiveEnsureCount)
```

<a id="sym-1198326"></a>

## FDebug::CheckVerifyFailedImpl

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 709 · function

```
bool FORCENOINLINE FDebug::CheckVerifyFailedImpl(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Format,...)
```

AST · строки 709–746

```
717 Объявляет — va_list Args;
719 Вызывает va_start(Args, Format)
720 Вызывает FDebug::LogAssertFailedMessageImplV(Expr, File, Line, ProgramCounter, Format, Args)
721 Вызывает va_end(Args)
723 Если (GLog)
727   Вызывает GLog->Flush()
730 Если (!FPlatformMisc::IsDebuggerPresent())
732   Вызывает FPlatformMisc::PromptForRemoteDebugging(false)
734   Вызывает va_start(Args, Format)
735   Вызывает AssertFailedImplV(Expr, File, Line, ProgramCounter, Format, Args)
736   Вызывает va_end(Args)
738   Возвращает false
741 Ветка препроцессора — #if UE_BUILD_SHIPPING
742   Возвращает true
743   Ветка препроцессора — #else
744     Возвращает !GIgnoreDebugger
```

<a id="sym-1198327"></a>

## FDebug::CheckVerifyFailedImpl2V

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 749 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FORCENOINLINE FDebug::CheckVerifyFailedImpl2V(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,va_list Args)
```

AST · строки 749–782

```
756 Объявляет — va_list Args2;
757 Вызывает va_copy(Args2, Args)
758 Вызывает FDebug::LogAssertFailedMessageImplV(Expr, File, Line, PLATFORM_RETURN_ADDRESS(), Format, Args2)
759 Вызывает va_end(Args2)
761 Если (GLog)
765   Вызывает GLog->Flush()
768 Если (!FPlatformMisc::IsDebuggerPresent())
770   Вызывает FPlatformMisc::PromptForRemoteDebugging(false)
772   Вызывает AssertFailedImplV(Expr, File, Line, PLATFORM_RETURN_ADDRESS(), Format, Args)
774   Возвращает false
777 Ветка препроцессора — #if UE_BUILD_SHIPPING
778   Возвращает true
779   Ветка препроцессора — #else
780     Возвращает !GIgnoreDebugger
```

<a id="sym-1198328"></a>

## FDebug::CheckVerifyFailedImpl2

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 784 · function

```
bool FORCENOINLINE FDebug::CheckVerifyFailedImpl2(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,...)
```

AST · строки 784–797

```
791 Объявляет — va_list Args;
792 Вызывает va_start(Args, Format)
793 Объявляет — bool bResult = CheckVerifyFailedImpl2V(Expr, File, Line, Format, Args);
794 Вызывает va_end(Args)
796 Возвращает bResult
```

<a id="sym-1198329"></a>

## FDebug::AssertFailed

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 801 · function

```
void VARARGS FDebug::AssertFailed(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,...)
```

AST · строки 801–807

```
803 Объявляет — va_list Args;
804 Вызывает va_start(Args, Format)
805 Вызывает AssertFailedImplV(Expr, File, Line, nullptr, Format, Args)
806 Вызывает va_end(Args)
```

<a id="sym-1198330"></a>

## FDebug::AssertFailedV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 809 · function

```
void FDebug::AssertFailedV(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,const TCHAR * Format,va_list Args)
```

Передаёт управление AssertFailedImplV с аргументами Expr, File, Line, nullptr, Format, Args. Сам вызов записан как отдельная инструкция.

AST · строки 809–812

```
811 Вызывает AssertFailedImplV(Expr, File, Line, nullptr, Format, Args)
```

<a id="sym-1198331"></a>

## FDebug::ProcessFatalError

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 814 · function

```
void FDebug::ProcessFatalError(void * ProgramCounter)
```

AST · строки 814–824

```
820 Записывает в bHasAsserted значение true
822 Вызывает GError->SetErrorProgramCounter(ProgramCounter)
823 Вызывает GError->Logf(TEXT("%s"), GErrorHist)
```

<a id="sym-1198332"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 827 · function

```
FORCENOINLINE bool VARARGS FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * FormattedMsg,...)
```

AST · строки 827–835

```
829 Объявляет — va_list Args;
830 Вызывает va_start(Args, FormattedMsg)
831 Вызывает OptionallyLogFormattedEnsureMessageReturningFalseImpl(bLog, Expr, File, Line, ProgramCounter, FormattedMsg, Args)
832 Вызывает va_end(Args)
834 Возвращает false
```

<a id="sym-1198333"></a>

## FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 844 · function

```
FORCENOINLINE bool FDebug::OptionallyLogFormattedEnsureMessageReturningFalseImpl(bool bLog,const ANSICHAR * Expr,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * FormattedMsg,va_list Args)
```

AST · строки 844–854

```
846 Если (bLog)
848   Объявляет — UE::TUniqueLock Lock(AssertionMacros_Private::FormatMutex);
849   Вызывает FCString::GetVarArgs(AssertionMacros_Private::FormatBuffer, AssertionMacros_Private::FormatBufferSize, FormattedMsg, Args)
850   Вызывает EnsureFailed(Expr, File, Line, ProgramCounter, AssertionMacros_Private::FormatBuffer)
853 Возвращает false
```

<a id="sym-1198334"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 857 · function

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const TCHAR * Format,...)
```

Границы Ctags · строки 857–866

```
859 Объявляет — va_list Args;
860 Вызывает va_start(Args, Format)
861 Вызывает StaticFailDebugV(TEXT("LowLevelFatalError"), /*Expression*/ "", File, Line, /*bIsEnsure*/ false, PLATFORM_RETURN_ADDRESS(), /*Message*/ nullptr, Format, Args)
862 Вызывает va_end(Args)
864 Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
865 Вызывает FDebug::ProcessFatalError(PLATFORM_RETURN_ADDRESS())
```

<a id="sym-1198335"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 868 · function

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const ANSICHAR * Format,...)
```

Границы Ctags · строки 868–877

```
870 Объявляет — va_list Args;
871 Вызывает va_start(Args, Format)
872 Вызывает StaticFailDebugV(TEXT("LowLevelFatalError"), /*Expression*/ "", File, Line, /*bIsEnsure*/ false, PLATFORM_RETURN_ADDRESS(), /*Message*/ nullptr, (const UTF8CHAR*)Format, Args)
873 Вызывает va_end(Args)
875 Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
876 Вызывает FDebug::ProcessFatalError(PLATFORM_RETURN_ADDRESS())
```

<a id="sym-1198336"></a>

## UE::Assert::Private::ProcessLowLevelFatalError

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 879 · function

```
void UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::ProcessLowLevelFatalError(const ANSICHAR * File,int32 Line,const UTF8CHAR * Format,...)
```

Границы Ctags · строки 879–888

```
881 Объявляет — va_list Args;
882 Вызывает va_start(Args, Format)
883 Вызывает StaticFailDebugV(TEXT("LowLevelFatalError"), /*Expression*/ "", File, Line, /*bIsEnsure*/ false, PLATFORM_RETURN_ADDRESS(), /*Message*/ nullptr, Format, Args)
884 Вызывает va_end(Args)
886 Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
887 Вызывает FDebug::ProcessFatalError(PLATFORM_RETURN_ADDRESS())
```

<a id="sym-1198337"></a>

## FDebug::DumpStackTraceToLog

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 891 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FDebug::DumpStackTraceToLog(const ELogVerbosity::Type LogVerbosity)
```

AST · строки 891–894

```
893 Вызывает DumpStackTraceToLog(TEXT("=== FDebug::DumpStackTrace(): ==="), LogVerbosity)
```

<a id="sym-1198338"></a>

## FDebug::DumpStackTraceToLog

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 897 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE void FDebug::DumpStackTraceToLog(const TCHAR * Heading,const ELogVerbosity::Type LogVerbosity)
```

AST с фрагментами · строки 897–925

```
899 Ветка препроцессора — #if !NO_LOGGING
901   Объявляет — const SIZE_T StackTraceSize = 65535;
902   Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)FMemory::SystemMalloc(StackTraceSize);
905   Ветка препроцессора — #if STATS
906     Объявляет — FString StackWalkPerfMessage = FString::Printf(TEXT("FPlatformStackWalk::StackWalkAndDump"));
907     Вызывает SCOPE_LOG_TIME_IN_SECONDS(*StackWalkPerfMessage, nullptr)
909   Записывает в StackTrace[0] значение 0
911   Ветка препроцессора — #if ASSERT_DISABLE_BACKTRACE_DUE_TO_ASAN
912     Вызывает FCStringAnsi::Snprintf(StackTrace, StackTraceSize, "(callstack disabled due to ASAN)")
913     Ветка препроцессора — #else
914       Объявляет — const int32 NumStackFramesToIgnore = 1;
915       Вызывает FPlatformStackWalk::StackWalkAndDumpEx(StackTrace, StackTraceSize, NumStackFramesToIgnore, FGenericPlatformStackWalk::EStackWalkFlags::FlagsUsedWhenHandlingEnsure)
921   Вызывает FDebug::LogFormattedMessageWithCallstack(LogOutputDevice.GetCategoryName(), __FILE__, __LINE__, Heading, ANSI_TO_TCHAR(StackTrace), LogVerbosity)
922   Вызывает GLog->Flush()
923   Вызывает FMemory::SystemFree(StackTrace)
```

<a id="sym-1198339"></a>

## CheckVerifyImpl

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 928 · function

```
bool UE_COLD UE_DEBUG_SECTION VARARGS CheckVerifyImpl(const ANSICHAR * File,int32 Line,void * ProgramCounter,const ANSICHAR * Expr,const TCHAR * Format,va_list Args)
```

AST · строки 928–943

```
930 Вызывает FDebug::OptionallyLogFormattedEnsureMessageReturningFalse(true, Expr, File, Line, ProgramCounter, Format, Args)
932 Если (!FPlatformMisc::IsDebuggerPresent())
934   Вызывает FPlatformMisc::PromptForRemoteDebugging(true)
935   Возвращает false
938 Ветка препроцессора — #if UE_BUILD_SHIPPING
939   Возвращает true
940   Ветка препроцессора — #else
941     Возвращает !GIgnoreDebugger
```

<a id="sym-1198340"></a>

## UE::Assert::Private::CheckEnsureFailed

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 946 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool UE_COLD UE_DEBUG_SECTION UE::Assert::Private::CheckEnsureFailed(bool bAlways,std::atomic<uint8> & bExecuted,const ANSICHAR * File,int32 Line,const ANSICHAR * Expr)
```

Границы Ctags · строки 946–961

```
948 Если (((bAlways && GEnsureAlwaysEnabled) || bExecuted.load(std::memory_order_relaxed) != GEnsureResetState) && FPlatformMisc::IsEnsureAllowed())
950   Если (bExecuted.exchange(static_cast<uint8>(GEnsureResetState), std::memory_order_release) == GEnsureResetState && !bAlways)
952     Возвращает false
955   Объявляет — va_list Args = {};
956   Объявляет — const bool bResult = CheckVerifyImpl(File, Line, PLATFORM_RETURN_ADDRESS(), Expr, TEXT(""), Args);
957   Возвращает bResult && GEnsureBreakEnabled
960 Возвращает false
```

<a id="sym-1198341"></a>

## UE::Assert::Private::CheckEnsureFailed

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 964 · function

```
bool UE_COLD UE_DEBUG_SECTION UE::Assert::Private::CheckEnsureFailed(bool bAlways,const std::atomic<uint8> & bExecuted)
```

Границы Ctags · строки 964–967

```
966 Возвращает ((bAlways && GEnsureAlwaysEnabled) || bExecuted.load(std::memory_order_relaxed) != GEnsureResetState) && FPlatformMisc::IsEnsureAllowed()
```

<a id="sym-1198342"></a>

## EnsureFailedV

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 970 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool UE_COLD UE_DEBUG_SECTION EnsureFailedV(std::atomic<uint8> & bExecuted,const UE::Assert::Private::FStaticEnsureRecord * Ensure,void * ProgramCounter,va_list Args)
```

AST · строки 970–979

```
972 Если (bExecuted.exchange(static_cast<uint8>(GEnsureResetState), std::memory_order_release) == GEnsureResetState && !(Ensure->bAlways && GEnsureAlwaysEnabled))
974   Возвращает false
977 Объявляет — const bool bResult = CheckVerifyImpl(Ensure->File, Ensure->Line, ProgramCounter, Ensure->Expression, Ensure->Format, Args);
978 Возвращает bResult && GEnsureBreakEnabled
```

<a id="sym-1198343"></a>

## UE::Assert::Private::EnsureFailed

Source/Runtime/Core/Private/Misc/AssertionMacros.cpp, строка 981 · function

```
bool UE_COLD UE_DEBUG_SECTION VARARGS UE::Assert::Private::EnsureFailed(std::atomic<uint8> & bExecuted,const FStaticEnsureRecord * Ensure,...)
```

Границы Ctags · строки 981–989

```
983 Объявляет — va_list Args;
984 Вызывает va_start(Args, Ensure)
985 Объявляет — const bool bResult = EnsureFailedV(bExecuted, Ensure, PLATFORM_RETURN_ADDRESS(), Args);
986 Вызывает va_end(Args)
988 Возвращает bResult
```

<a id="sym-1198344"></a>

## FAsyncTaskNotification::FAsyncTaskNotification

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 8 · function

```
FAsyncTaskNotification::FAsyncTaskNotification(const FAsyncTaskNotificationConfig & InConfig)
```

AST · строки 8–13

```
9 Инициализирует — : NotificationImpl(FAsyncTaskNotificationFactory::Get().InvokeFactory())
11 Вызывает check(NotificationImpl)
12 Вызывает NotificationImpl->Initialize(InConfig)
```

<a id="sym-1198345"></a>

## FAsyncTaskNotification::~FAsyncTaskNotification

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 15 · function

```
FAsyncTaskNotification::~FAsyncTaskNotification()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1198346"></a>

## FAsyncTaskNotification::FAsyncTaskNotification

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 19 · function

```
FAsyncTaskNotification::FAsyncTaskNotification(FAsyncTaskNotification && InOther)
```

AST · строки 19–23

```
20 Инициализирует — : NotificationImpl(InOther.NotificationImpl)
22 Вызывает InOther.NotificationImpl.Reset()
```

<a id="sym-1198347"></a>

## FAsyncTaskNotification::operator =

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 25 · function

```
FAsyncTaskNotification & FAsyncTaskNotification::operator =(FAsyncTaskNotification && InOther)
```

Границы Ctags · строки 25–34

```
27 Если (this != &InOther)
29   Вызывает NotificationImpl.Reset()
30   Записывает в NotificationImpl значение InOther.NotificationImpl
31   Вызывает InOther.NotificationImpl.Reset()
33 Возвращает *this
```

<a id="sym-1198348"></a>

## FAsyncTaskNotification::SetTitleText

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 36 · function

```
void FAsyncTaskNotification::SetTitleText(const FText & InTitleText,const bool bClearProgressText)
```

Передаёт управление NotificationImpl->SetTitleText с аргументами InTitleText, bClearProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает NotificationImpl->SetTitleText(InTitleText, bClearProgressText)
```

<a id="sym-1198349"></a>

## FAsyncTaskNotification::SetProgressText

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 41 · function

```
void FAsyncTaskNotification::SetProgressText(const FText & InProgressText)
```

Передаёт управление NotificationImpl->SetProgressText с аргументами InProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает NotificationImpl->SetProgressText(InProgressText)
```

<a id="sym-1198350"></a>

## FAsyncTaskNotification::SetPromptText

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 46 · function

```
void FAsyncTaskNotification::SetPromptText(const FText & InPromptText)
```

Передаёт управление NotificationImpl->SetPromptText с аргументами InPromptText. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает NotificationImpl->SetPromptText(InPromptText)
```

<a id="sym-1198351"></a>

## FAsyncTaskNotification::SetHyperlink

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 51 · function

```
void FAsyncTaskNotification::SetHyperlink(const FSimpleDelegate & InHyperlink,const FText & InHyperlinkText)
```

Передаёт управление NotificationImpl->SetHyperlink с аргументами InHyperlink, InHyperlinkText. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает NotificationImpl->SetHyperlink(InHyperlink, InHyperlinkText)
```

<a id="sym-1198352"></a>

## FAsyncTaskNotification::SetComplete

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 56 · function

```
void FAsyncTaskNotification::SetComplete(const bool bSuccess)
```

Передаёт управление NotificationImpl->SetComplete с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает NotificationImpl->SetComplete(bSuccess)
```

<a id="sym-1198353"></a>

## FAsyncTaskNotification::SetComplete

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 61 · function

```
void FAsyncTaskNotification::SetComplete(const FText & InTitleText,const FText & InProgressText,const bool bSuccess)
```

Передаёт управление NotificationImpl->SetComplete с аргументами InTitleText, InProgressText, bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает NotificationImpl->SetComplete(InTitleText, InProgressText, bSuccess)
```

<a id="sym-1198354"></a>

## FAsyncTaskNotification::SetNotificationState

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 66 · function

```
void FAsyncTaskNotification::SetNotificationState(const FAsyncNotificationStateData & InState)
```

Передаёт управление NotificationImpl->SetNotificationState с аргументами InState. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает NotificationImpl->SetNotificationState(InState)
```

<a id="sym-1198355"></a>

## FAsyncTaskNotification::SetCanCancel

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 71 · function

```
void FAsyncTaskNotification::SetCanCancel(const TAttribute<bool> & InCanCancel)
```

Передаёт управление NotificationImpl->SetCanCancel с аргументами InCanCancel. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает NotificationImpl->SetCanCancel(InCanCancel)
```

<a id="sym-1198356"></a>

## FAsyncTaskNotification::SetKeepOpenOnSuccess

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 76 · function

```
void FAsyncTaskNotification::SetKeepOpenOnSuccess(const TAttribute<bool> & InKeepOpenOnSuccess)
```

Передаёт управление NotificationImpl->SetKeepOpenOnSuccess с аргументами InKeepOpenOnSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает NotificationImpl->SetKeepOpenOnSuccess(InKeepOpenOnSuccess)
```

<a id="sym-1198357"></a>

## FAsyncTaskNotification::SetKeepOpenOnFailure

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 81 · function

```
void FAsyncTaskNotification::SetKeepOpenOnFailure(const TAttribute<bool> & InKeepOpenOnFailure)
```

Передаёт управление NotificationImpl->SetKeepOpenOnFailure с аргументами InKeepOpenOnFailure. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает NotificationImpl->SetKeepOpenOnFailure(InKeepOpenOnFailure)
```

<a id="sym-1198358"></a>

## FAsyncTaskNotification::GetPromptAction

Source/Runtime/Core/Private/Misc/AsyncTaskNotification.cpp, строка 86 · function

```
EAsyncTaskNotificationPromptAction FAsyncTaskNotification::GetPromptAction() const
```

Возвращает результат NotificationImpl->GetPromptAction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает NotificationImpl->GetPromptAction()
```

<a id="sym-1198359"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogLatentCommands)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1198360"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogAutomationTestFramework)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1198361"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationTestStateTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1198362"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationTest,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1198363"></a>

## AutomationTest::CreateFileLineDescription

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 79 · function

```
FString AutomationTest::CreateFileLineDescription(const FString & Filename,const int32 LineNumber)
```

AST · строки 79–92

```
81 Объявляет — FString Result;
83 Если (!Filename.IsEmpty() && LineNumber > 0)
85   Обновляет Result операцией += с Filename
86   Обновляет Result операцией += с TEXT("(")
87   Обновляет Result операцией += с FString::FromInt(LineNumber)
88   Обновляет Result операцией += с TEXT(")")
91 Возвращает Result
```

<a id="sym-1198364"></a>

## AutomationTest::GetAutomationLogLevel

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 98 · function

```
ELogVerbosity::Type AutomationTest::GetAutomationLogLevel(ELogVerbosity::Type LogVerbosity,FName LogCategory,FAutomationTestBase * CurrentTest)
```

AST · строки 98–151

```
100 Объявляет — ELogVerbosity::Type EffectiveVerbosity = LogVerbosity;
102 Объявляет — static FTransactionallySafeCriticalSection ActionCS;
103 Объявляет — static FAutomationTestBase* LastTest = nullptr;
105 Если (AutomationTest::bCaptureLogEvents == false)
107   Возвращает ELogVerbosity::NoLogging
111 Объявляет — UE::TScopeLock Lock(ActionCS);
112 Если (CurrentTest != LastTest)
114   Вызывает FAutomationTestBase::SuppressedLogCategories.Empty()
115   Вызывает FAutomationTestBase::LoadDefaultLogSettings()
116   Записывает в LastTest значение CurrentTest
120 Если (CurrentTest)
122   Если (CurrentTest->SuppressLogs() || CurrentTest->GetSuppressedLogCategories().Contains(LogCategory.ToString()))
124     Записывает в EffectiveVerbosity значение ELogVerbosity::NoLogging
126   Иначе
128     Если (EffectiveVerbosity == ELogVerbosity::Warning)
130       Если (CurrentTest->SuppressLogWarnings())
132         Записывает в EffectiveVerbosity значение ELogVerbosity::NoLogging
134       Иначе
134         Если (CurrentTest->ElevateLogWarningsToErrors())
136           Записывает в EffectiveVerbosity значение ELogVerbosity::Error
140     Если (EffectiveVerbosity == ELogVerbosity::Error)
142       Если (CurrentTest->SuppressLogErrors())
144         Записывает в EffectiveVerbosity значение ELogVerbosity::NoLogging
150 Возвращает EffectiveVerbosity
```

<a id="sym-1198365"></a>

## AutomationTest::GetTestClassAndParameters

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 153 · function

```
bool AutomationTest::GetTestClassAndParameters(const FString & InTest,FString * OutTestClass,FString * OutTestParameters)
```

AST · строки 153–156

```
155 Возвращает InTest.Split(TEXT(" "), OutTestClass, OutTestParameters, ESearchCase::CaseSensitive)
```

<a id="sym-1198366"></a>

## FAutomationTestBase::FAutomationTestBase

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 159 · function

```
FAutomationTestBase::FAutomationTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 159–170

```
160 Инициализирует — : bComplexTask( bInComplexTask )
162 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
163 Записывает в TestName значение InName.Replace(TEXT(" "), TEXT("_"))
165 Объявляет — const bool bRegistered = FAutomationTestFramework::Get().RegisterAutomationTest( TestName, this );
166 Если (!bRegistered)
168   Вызывает UE_LOGF(LogAutomationTest, Warning, "Failed to register test with the name '%ls'. Test with the same name is already registered and will not be overridden.", *TestName)
```

<a id="sym-1198367"></a>

## FAutomationTestBase::~FAutomationTestBase

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 173 · function

```
FAutomationTestBase::~FAutomationTestBase()
```

AST · строки 173–177

```
176 Вызывает FAutomationTestFramework::Get().UnregisterAutomationTest( TestName )
```

<a id="sym-1198368"></a>

## EAutomationTestFlags_GetTestFlagsMap

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 184 · function

```
const TMap<FString,EAutomationTestFlags> & EAutomationTestFlags_GetTestFlagsMap()
```

Границы Ctags · строки 184–216

```
186 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
188 Объявляет — static const TMap<FString, EAutomationTestFlags> FlagsMap = { { TEXT("EditorContext"), EAutomationTestFlags::EditorContext}, { TEXT("ClientContext"), EAutomationTestFlags::ClientContext}, { TEXT("ServerContext"), EAutomationTestFlags::ServerContext}, { TEXT("CommandletContext"), EAutomationTestFlags::CommandletContext}, { TEXT("ProgramContext"), EAutomationTestFlags::ProgramContext}, { TEXT("SupportsAutoRTFM"), EAutomationTestFlags::SupportsAutoRTFM}, { TEXT("ApplicationContextMask"), EAutomationTestFlags_ApplicationContextMask}, { TEXT("NonNullRHI"), EAutomationTestFlags::NonNullRHI}, { TEXT("RequiresUser"), EAutomationTestFlags::RequiresUser}, { TEXT("FeatureMask"), EAutomationTestFlags_FeatureMask}, { TEXT("Disabled"), EAutomationTestFlags::Disabled}, { TEXT("CriticalPriority"), EAutomationTestFlags::CriticalPriority}, { TEXT("HighPriority"), EAutomationTestFlags::HighPriority}, { TEXT("HighPriorityAndAbove"), EAutomationTestFlags_HighPriorityAndAbove}, { TEXT("MediumPriority"), EAutomationTestFlags::MediumPriority}, { TEXT("MediumPriorityAndAbove"), EAutomationTestFlags_MediumPriorityAndAbove}, { TEXT("LowPriority"), EAutomationTestFlags::LowPriority}, { TEXT("PriorityMask"), EAutomationTestFlags_PriorityMask}, { TEXT("SmokeFilter"), EAutomationTestFlags::SmokeFilter}, { TEXT("EngineFilter"), EAutomationTestFlags::EngineFilter}, { TEXT("ProductFilter"), EAutomationTestFlags::ProductFilter}, { TEXT("PerfFilter"), EAutomationTestFlags::PerfFilter}, { TEXT("StressFilter"), EAutomationTestFlags::StressFilter}, { TEXT("NegativeFilter"), EAutomationTestFlags::NegativeFilter}, { TEXT("FilterMask"), EAutomationTestFlags_FilterMask} };
215 Возвращает FlagsMap
```

<a id="sym-1198369"></a>

## FAutomationTestFramework::FAutomationTestOutputDevice::Serialize

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 218 · function

```
void FAutomationTestFramework::FAutomationTestOutputDevice::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Границы Ctags · строки 218–280

```
220 Объявляет — const int32 STACK_OFFSET = 8;
223 Если (!IsRunningCommandlet() && (Verbosity == ELogVerbosity::SetColor))
225   Завершает вызов без значения
229 Объявляет — FAutomationTestBase* const LocalCurTest = CurTest.load(std::memory_order_relaxed);
230 Если (LocalCurTest)
232   Объявляет — bool CaptureLog = !LocalCurTest->SuppressLogs() && (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning || Verbosity == ELogVerbosity::Display) && LocalCurTest->ShouldCaptureLogCategory(Category);
236   Если (CaptureLog)
238     Объявляет — ELogVerbosity::Type EffectiveVerbosity = AutomationTest::GetAutomationLogLevel(Verbosity, Category, LocalCurTest);
239     Если (EffectiveVerbosity != ELogVerbosity::NoLogging)
241       Объявляет — FString FormattedMsg = FString::Printf(TEXT("%s: %s"), *Category.ToString(), V);
243       Объявляет — FAutomationEvent Event(EAutomationEventType::Info, FormattedMsg, TEXT("log"));
245       Если (EffectiveVerbosity == ELogVerbosity::Error)
247         Записывает в Event.Type значение EAutomationEventType::Error
250       Иначе
250         Если (EffectiveVerbosity == ELogVerbosity::Warning)
252           Записывает в Event.Type значение EAutomationEventType::Warning
254       Вызывает LocalCurTest->AddEvent(Event, STACK_OFFSET)
258   Иначе
265     Объявляет — FString LogString = FString(V);
266     Объявляет — FString AnalyticsString = "AUTOMATIONANALYTICS";
267     Если (LogString.StartsWith(*AnalyticsString))
270       Вызывает LogString.RightInline(LogString.Len() - (AnalyticsString.Len() + 1), EAllowShrinking::No)
272       Вызывает LocalCurTest->AddAnalyticsItem(LogString)
```

<a id="sym-1198370"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::Serialize

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 282 · function

```
void FAutomationTestFramework::FAutomationTestMessageFilter::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

Передаёт управление Serialize с аргументами V, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 282–285

```
284 Вызывает Serialize(V, Verbosity, Category, -1.0)
```

<a id="sym-1198371"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::Serialize

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 287 · function

```
void FAutomationTestFramework::FAutomationTestMessageFilter::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

Границы Ctags · строки 287–303

```
290 Объявляет — FFeedbackContext* const LocalDestinationContext = DestinationContext.load(std::memory_order_relaxed);
291 Объявляет — FAutomationTestBase* const LocalCurTest = CurTest.load(std::memory_order_relaxed);
292 Если (LocalDestinationContext)
294   Если (LocalCurTest && LocalCurTest->IsExpectedMessage(FString(V), Verbosity))
296     Записывает в Verbosity значение ELogVerbosity::Verbose
299   Объявляет — UE::TScopeLock CriticalSection(ActionCS);
300   Вызывает LocalDestinationContext->Serialize(V, Verbosity, Category, Time)
```

<a id="sym-1198372"></a>

## FAutomationTestFramework::FAutomationTestMessageFilter::SerializeRecord

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 305 · function

```
void FAutomationTestFramework::FAutomationTestMessageFilter::SerializeRecord(const UE::FLogRecord & Record)
```

Границы Ctags · строки 305–328

```
308 Объявляет — FFeedbackContext* const LocalDestinationContext = DestinationContext.load(std::memory_order_relaxed);
309 Объявляет — FAutomationTestBase* const LocalCurTest = CurTest.load(std::memory_order_relaxed);
310 Если (LocalDestinationContext)
312   Объявляет — UE::FLogRecord LocalRecord = Record;
313   Объявляет — const ELogVerbosity::Type Verbosity = LocalRecord.GetVerbosity();
314   Если ((Verbosity == ELogVerbosity::Warning) || (Verbosity == ELogVerbosity::Error))
316     Объявляет — TStringBuilder<512> Line;
317     Вызывает Record.FormatMessageTo(Line)
318     Если (LocalCurTest && LocalCurTest->IsExpectedMessage(FString(Line), ELogVerbosity::Warning))
320       Вызывает LocalRecord.SetVerbosity(ELogVerbosity::Verbose)
324   Объявляет — UE::TScopeLock CriticalSection(ActionCS);
325   Вызывает LocalDestinationContext->SerializeRecord(LocalRecord)
```

<a id="sym-1198373"></a>

## FAutomationTestFramework::Get

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 330 · function

```
FAutomationTestFramework & FAutomationTestFramework::Get()
```

Границы Ctags · строки 330–334

```
332 Объявляет — static FAutomationTestFramework Framework;
333 Возвращает Framework
```

<a id="sym-1198374"></a>

## FAutomationTestFramework::GetUserAutomationDirectory

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 336 · function

```
FString FAutomationTestFramework::GetUserAutomationDirectory() const
```

AST · строки 336–340

```
338 Объявляет — const FString DefaultAutomationSubFolder = "Unreal Automation";
339 Возвращает FString(FPlatformProcess::UserDir()) + DefaultAutomationSubFolder
```

<a id="sym-1198375"></a>

## FAutomationTestFramework::NeedSkipStackWalk

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 342 · function

```
bool FAutomationTestFramework::NeedSkipStackWalk()
```

AST · строки 342–345

```
344 Возвращает AutomationTest::bSkipStackWalk
```

<a id="sym-1198376"></a>

## FAutomationTestFramework::NeedLogBPTestMetadata

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 348 · function

```
bool FAutomationTestFramework::NeedLogBPTestMetadata()
```

AST · строки 348–351

```
350 Возвращает AutomationTest::bLogBPTestMetadata
```

<a id="sym-1198377"></a>

## FAutomationTestFramework::NeedPerformStereoTestVariants

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 353 · function

```
bool FAutomationTestFramework::NeedPerformStereoTestVariants()
```

AST · строки 353–356

```
355 Возвращает AutomationTest::bEnableStereoTestVariants
```

<a id="sym-1198378"></a>

## FAutomationTestFramework::NeedUseLightweightStereoTestVariants

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 358 · function

```
bool FAutomationTestFramework::NeedUseLightweightStereoTestVariants()
```

AST · строки 358–361

```
360 Возвращает AutomationTest::bLightweightStereoTestVariants
```

<a id="sym-1198379"></a>

## FAutomationTestFramework::RegisterAutomationTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 363 · function

```
bool FAutomationTestFramework::RegisterAutomationTest(const FString & InTestNameToRegister,FAutomationTestBase * InTestToRegister)
```

AST · строки 363–372

```
365 Объявляет — const bool bAlreadyRegistered = AutomationTestClassNameToInstanceMap.Contains( InTestNameToRegister );
366 Если ( !bAlreadyRegistered )
368   Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
369   Вызывает AutomationTestClassNameToInstanceMap.Add( InTestNameToRegister, InTestToRegister )
371 Возвращает !bAlreadyRegistered
```

<a id="sym-1198380"></a>

## FAutomationTestFramework::UnregisterAutomationTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 374 · function

```
bool FAutomationTestFramework::UnregisterAutomationTest(const FString & InTestNameToUnregister)
```

AST · строки 374–382

```
376 Объявляет — const bool bRegistered = AutomationTestClassNameToInstanceMap.Contains( InTestNameToUnregister );
377 Если ( bRegistered )
379   Вызывает AutomationTestClassNameToInstanceMap.Remove( InTestNameToUnregister )
381 Возвращает bRegistered
```

<a id="sym-1198381"></a>

## FAutomationTestFramework::RegisterAutomationTestTags

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 384 · function

```
bool FAutomationTestFramework::RegisterAutomationTestTags(const FString & InTestNameToRegister,const FString & InTestTagsToRegister,bool InImmutable)
```

AST · строки 384–427

```
386 Объявляет — TArray<FString> TagsToRegister;
387 Если (InImmutable)
389   Объявляет — const bool bAlreadyRegistered = TestFullNameToTagDataMap.Contains(InTestNameToRegister);
390   Если (!bAlreadyRegistered)
392     Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
393     Вызывает TestFullNameToTagDataMap.Add(InTestNameToRegister, InTestTagsToRegister)
395     Вызывает InTestTagsToRegister.Replace(TEXT("]"), TEXT("")).ParseIntoArray(TagsToRegister, TEXT("["), true)
396     Вызывает AllExistingTags.Append(TagsToRegister)
398     Если (!ImmutableTags.Contains(InTestNameToRegister))
400       Вызывает ImmutableTags.Add(InTestNameToRegister, TSet<FString>())
402     Вызывает ImmutableTags[InTestNameToRegister].Append(TagsToRegister)
404   Возвращает !bAlreadyRegistered
406 Иначе
408   Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
409   Вызывает InTestTagsToRegister.Replace(TEXT("]"), TEXT("")).ParseIntoArray(TagsToRegister, TEXT("["), true)
410   Вызывает AllExistingTags.Append(TagsToRegister)
412   Объявляет — TSet<FString> MergedTags = TSet<FString>(TagsToRegister) .Union(TSet<FString>( GetTagsForAutomationTestAsArray(InTestTagsToRegister)) .Intersect(ImmutableTags.Contains(InTestNameToRegister) ? ImmutableTags[InTestNameToRegister] : TSet<FString>()));
418   Вызывает TestFullNameToTagDataMap.Remove(InTestNameToRegister)
419   Вызывает TestFullNameToTagDataMap.Add(InTestNameToRegister, FString::JoinBy(MergedTags, TEXT(""), [](const FString& InTag) { return FString::Printf(TEXT("[%s]"), *InTag); }))
425   Возвращает true
```

<a id="sym-1198382"></a>

## FAutomationTestFramework::RegisterAutomationTestTags::__anoncd314ca70102

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 422 · function

```
FAutomationTestFramework::RegisterAutomationTestTags::__anoncd314ca70102(const FString& InTag)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — []
423 Возвращает FString::Printf(TEXT("[%s]"), *InTag)
```

<a id="sym-1198383"></a>

## FAutomationTestFramework::UnregisterAutomationTestTags

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 429 · function

```
bool FAutomationTestFramework::UnregisterAutomationTestTags(const FString & InTestNameToUnregister)
```

AST · строки 429–437

```
431 Объявляет — const bool bRegistered = TestFullNameToTagDataMap.Contains(InTestNameToUnregister);
432 Если (bRegistered)
434   Вызывает TestFullNameToTagDataMap.Remove(InTestNameToUnregister)
436 Возвращает bRegistered
```

<a id="sym-1198384"></a>

## FAutomationTestFramework::RegisterComplexAutomationTestTags

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 439 · function

```
bool FAutomationTestFramework::RegisterComplexAutomationTestTags(const FAutomationTestBase * InTest,const FString & InBeautifiedTestName,const FString & InTestTagsToRegister)
```

AST · строки 439–443

```
441 Объявляет — FString FullTestName = InTest->GetBeautifiedTestName().AppendChar('.').Append(InBeautifiedTestName);
442 Возвращает RegisterAutomationTestTags(FullTestName, InTestTagsToRegister)
```

<a id="sym-1198385"></a>

## FAutomationTestFramework::GetAllExistingTags

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 445 · function

```
TSet<FString> FAutomationTestFramework::GetAllExistingTags()
```

AST · строки 445–448

```
447 Возвращает AllExistingTags
```

<a id="sym-1198386"></a>

## FAutomationTestFramework::IsTagImmutable

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 450 · function

```
bool FAutomationTestFramework::IsTagImmutable(const FString & InTestName,const FString & InTag) const
```

AST · строки 450–453

```
452 Возвращает ImmutableTags.Contains(InTestName) && ImmutableTags[InTestName].Contains(InTag)
```

<a id="sym-1198387"></a>

## FAutomationTestFramework::GetTagsForAutomationTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 455 · function

```
FString FAutomationTestFramework::GetTagsForAutomationTest(const FString & InTestName)
```

AST · строки 455–463

```
457 Объявляет — FString * FindResult = TestFullNameToTagDataMap.Find(InTestName);
458 Если (FindResult)
460   Возвращает *FindResult
462 Возвращает FString()
```

<a id="sym-1198388"></a>

## FAutomationTestFramework::GetTagsForAutomationTestAsArray

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 465 · function

```
TArray<FString> FAutomationTestFramework::GetTagsForAutomationTestAsArray(const FString & InTestName)
```

AST · строки 465–474

```
467 Объявляет — TArray<FString> Tags;
468 Объявляет — FString* FindResult = TestFullNameToTagDataMap.Find(InTestName);
469 Если (FindResult)
471   Вызывает FindResult->Replace(TEXT("]"), TEXT("[")).ParseIntoArray(Tags, TEXT("["))
473 Возвращает Tags
```

<a id="sym-1198389"></a>

## FAutomationTestFramework::EnqueueLatentCommand

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 476 · function

```
void FAutomationTestFramework::EnqueueLatentCommand(TSharedPtr<IAutomationLatentCommand> NewCommand)
```

AST · строки 476–485

```
479 Вызывает check((RequestedTestFilter & EAutomationTestFlags_FilterMask) != EAutomationTestFlags::SmokeFilter)
482 Вызывает check(GIsAutomationTesting)
484 Вызывает LatentCommands.Enqueue(NewCommand)
```

<a id="sym-1198390"></a>

## FAutomationTestFramework::EnqueueNetworkCommand

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 487 · function

```
void FAutomationTestFramework::EnqueueNetworkCommand(TSharedPtr<IAutomationNetworkCommand> NewCommand)
```

AST · строки 487–496

```
490 Вызывает check((RequestedTestFilter & EAutomationTestFlags_FilterMask) != EAutomationTestFlags::SmokeFilter)
493 Вызывает check(GIsAutomationTesting)
495 Вызывает NetworkCommands.Enqueue(NewCommand)
```

<a id="sym-1198391"></a>

## FAutomationTestFramework::ContainsTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 498 · function

```
bool FAutomationTestFramework::ContainsTest(const FString & InTestName) const
```

Возвращает результат AutomationTestClassNameToInstanceMap.Contains с аргументами  InTestName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает AutomationTestClassNameToInstanceMap.Contains( InTestName )
```

<a id="sym-1198392"></a>

## SumDurations

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 503 · function

```
double SumDurations(const TMap<FString,FAutomationTestExecutionInfo> & Executions)
```

AST · строки 503–511

```
505 Объявляет — double Sum = 0;
506 Перебор — for (const TPair<FString, FAutomationTestExecutionInfo>& Execution : Executions)
508   Обновляет Sum операцией += с Execution.Value.Duration
510 Возвращает Sum
```

<a id="sym-1198393"></a>

## FindSlowestTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 513 · function

```
const TCHAR * FindSlowestTest(const TMap<FString,FAutomationTestExecutionInfo> & Executions,double & OutMaxDuration)
```

AST · строки 513–529

```
515 Вызывает check(Executions.Num() > 0)
517 Объявляет — const TCHAR* OutName = nullptr;
518 Записывает в OutMaxDuration значение 0
519 Перебор — for (const TPair<FString, FAutomationTestExecutionInfo>& Execution : Executions)
521   Если (OutMaxDuration <= Execution.Value.Duration)
523     Записывает в OutMaxDuration значение Execution.Value.Duration
524     Записывает в OutName значение *Execution.Key
528 Возвращает OutName
```

<a id="sym-1198394"></a>

## FAutomationTestFramework::RunSmokeTests

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 531 · function

```
bool FAutomationTestFramework::RunSmokeTests()
```

AST · строки 531–606

```
533 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAutomationTestFramework::RunSmokeTests)
535 Объявляет — bool bAllSuccessful = true;
538 Объявляет — TGuardValue<EAutomationTestFlags> GuardRequestedTestFilter(RequestedTestFilter, EAutomationTestFlags::SmokeFilter);
543 Объявляет — constexpr bool bRequiresCookedData = FPlatformProperties::RequiresCookedData();
544 Если ((!bRequiresCookedData & !GIsSlowTask & !GIsPlayInEditorWorld & !FPlatformProperties::IsProgram() & !IsRunningCommandlet()) || bForceSmokeTests)
546   Объявляет — TArray<FAutomationTestInfo> TestInfo;
548   Вызывает GetValidTestNames( TestInfo )
550   Если ( TestInfo.Num() > 0 )
553     Объявляет — TMap<FString, FAutomationTestExecutionInfo> OutExecutionInfoMap;
556     Объявляет — FScopedSlowTask SlowTask((float)TestInfo.Num());
559     Вызывает FAutomationTestFramework::Get().SetCaptureStack(false)
561     Цикл — for ( int TestIndex = 0; TestIndex < TestInfo.Num(); ++TestIndex )
563       Вызывает SlowTask.EnterProgressFrame(1)
564       Если (!!(TestInfo[TestIndex].GetTestFlags() & EAutomationTestFlags::SmokeFilter))
566         Объявляет — FString TestCommand = TestInfo[TestIndex].GetTestName();
567         Объявляет — FAutomationTestExecutionInfo& CurExecutionInfo = OutExecutionInfoMap.Add( TestCommand, FAutomationTestExecutionInfo() );
569         Объявляет — int32 RoleIndex = 0;
570         Вызывает StartTestByName( TestCommand, RoleIndex )
571         Объявляет — const bool CurTestSuccessful = GIsAutomationTesting && StopTest(CurExecutionInfo);
573         Записывает в bAllSuccessful значение bAllSuccessful && CurTestSuccessful
577     Вызывает FAutomationTestFramework::Get().SetCaptureStack(true)
579     Ветка препроцессора — #if !UE_BUILD_DEBUG
580       Объявляет — const double TotalDuration = SumDurations(OutExecutionInfoMap);
581       Если (bAllSuccessful && !FPlatformMisc::IsDebuggerPresent() && TotalDuration > 2.0)
584         Объявляет — double SlowestTestDuration = 0;
585         Объявляет — const TCHAR* SlowestTestName = FindSlowestTest(OutExecutionInfoMap, /* out */ SlowestTestDuration);
586         Вызывает UE_LOGF(LogAutomationTest, Warning, "Smoke tests took >2s to run (%.2fs). '%ls' took %dms. " "SmokeFilter tier tests should take less than 1ms. Please optimize or move '%ls' to a slower tier than SmokeFilter.", TotalDuration, SlowestTestName, static_cast<int32>(1000*SlowestTestDuration), SlowestTestName)
592     Вызывает FAutomationTestFramework::DumpAutomationTestExecutionInfo( OutExecutionInfoMap )
595 Иначе
595   Если (IsRunningCommandlet() || bRequiresCookedData)
597     Вызывает UE_LOGF( LogAutomationTest, Log, "Skipping unit tests for the cooked build and commandlet." )
599   Иначе
599     Если (!FPlatformProperties::IsProgram())
601       Вызывает UE_LOGF(LogAutomationTest, Error, "Skipping unit tests." )
602       Записывает в bAllSuccessful значение false
605 Возвращает bAllSuccessful
```

<a id="sym-1198395"></a>

## FAutomationTestFramework::ResetTests

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 608 · function

```
void FAutomationTestFramework::ResetTests()
```

AST · строки 608–614

```
610 Объявляет — bool bEnsureExists = false;
611 Объявляет — bool bDeleteEntireTree = true;
613 Вызывает IFileManager::Get().DeleteDirectory(*FPaths::AutomationTransientDir(), bEnsureExists, bDeleteEntireTree)
```

<a id="sym-1198396"></a>

## FAutomationTestFramework::StartTestByName

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 616 · function

```
void FAutomationTestFramework::StartTestByName(const FString & InTestToRun,const int32 InRoleIndex,const FString & InFullTestPath)
```

AST · строки 616–664

```
618 Если (GIsAutomationTesting)
620   Цикл с условием — while(!LatentCommands.IsEmpty())
622     Объявляет — TSharedPtr<IAutomationLatentCommand> TempCommand;
623     Вызывает LatentCommands.Dequeue(TempCommand)
625   Цикл с условием — while(!NetworkCommands.IsEmpty())
627     Объявляет — TSharedPtr<IAutomationNetworkCommand> TempCommand;
628     Вызывает NetworkCommands.Dequeue(TempCommand)
630   Объявляет — FAutomationTestExecutionInfo TempExecutionInfo;
631   Вызывает StopTest(TempExecutionInfo)
634 Объявляет — FString TestName;
635 Объявляет — FString Params;
636 Если (!AutomationTest::GetTestClassAndParameters(InTestToRun, &TestName, &Params))
638   Записывает в TestName значение InTestToRun
640 Объявляет — FString TestPath = InFullTestPath.IsEmpty() ? InTestToRun : InFullTestPath;
642 Записывает в NetworkRoleIndex значение InRoleIndex
645 Если ( !GIsSlowTask && !GIsPlayInEditorWorld )
648   Если ( ContainsTest( TestName ) )
651     Вызывает PrepForAutomationTests()
653     Вызывает InternalStartTest( InTestToRun, TestPath)
655   Иначе
657     Вызывает UE_LOGF(LogAutomationTest, Error, "Test %ls does not exist and could not be run.", *TestPath)
660 Иначе
662   Вызывает UE_LOGF(LogAutomationTest, Error, "Test %ls is too slow and could not be run.", *TestPath)
```

<a id="sym-1198397"></a>

## FAutomationTestFramework::StopTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 666 · function

```
bool FAutomationTestFramework::StopTest(FAutomationTestExecutionInfo & OutExecutionInfo)
```

AST · строки 666–676

```
668 Вызывает check(GIsAutomationTesting)
670 Объявляет — bool bSuccessful = InternalStopTest(OutExecutionInfo);
673 Вызывает ConcludeAutomationTests()
675 Возвращает bSuccessful
```

<a id="sym-1198398"></a>

## FAutomationTestFramework::ExecuteLatentCommands

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 679 · function

```
bool FAutomationTestFramework::ExecuteLatentCommands()
```

AST · строки 679–716

```
681 Вызывает check(GIsAutomationTesting)
683 Объявляет — bool bHadAnyLatentCommands = !LatentCommands.IsEmpty();
684 Цикл с условием — while (!LatentCommands.IsEmpty())
687   Объявляет — TSharedPtr<IAutomationLatentCommand> NextCommand;
688   Вызывает LatentCommands.Peek(NextCommand)
690   Объявляет — bool bComplete = NextCommand->InternalUpdate();
691   Если (bComplete)
693     Объявляет — TSharedPtr<IAutomationLatentCommand>* TailCommand = LatentCommands.Peek();
694     Если (TailCommand != nullptr && NextCommand == *TailCommand)
697       Вызывает LatentCommands.Pop()
699     Иначе
701       Вызывает UE_LOGF(LogAutomationTest, Verbose, "Tail of latent command queue is not removed, because last completed automation latent command is not corresponding.")
704   Иначе
706     Выходит из ближайшего цикла или switch — break;
710 Если (bHadAnyLatentCommands)
712   Возвращает false
715 Возвращает true
```

<a id="sym-1198399"></a>

## FAutomationTestFramework::ExecuteNetworkCommands

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 718 · function

```
bool FAutomationTestFramework::ExecuteNetworkCommands()
```

AST · строки 718–735

```
720 Вызывает check(GIsAutomationTesting)
721 Объявляет — bool bHadAnyNetworkCommands = !NetworkCommands.IsEmpty();
723 Если ( bHadAnyNetworkCommands )
726   Объявляет — TSharedPtr<IAutomationNetworkCommand> NextCommand;
727   Вызывает NetworkCommands.Dequeue(NextCommand)
728   Если (NextCommand->GetRoleIndex() == NetworkRoleIndex)
730     Вызывает NextCommand->Run()
734 Возвращает !bHadAnyNetworkCommands
```

<a id="sym-1198400"></a>

## FAutomationTestFramework::DequeueAllCommands

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 737 · function

```
void FAutomationTestFramework::DequeueAllCommands()
```

AST · строки 737–749

```
739 Цикл с условием — while (!LatentCommands.IsEmpty())
741   Объявляет — TSharedPtr<IAutomationLatentCommand> TempCommand;
742   Вызывает LatentCommands.Dequeue(TempCommand)
744 Цикл с условием — while (!NetworkCommands.IsEmpty())
746   Объявляет — TSharedPtr<IAutomationNetworkCommand> TempCommand;
747   Вызывает NetworkCommands.Dequeue(TempCommand)
```

<a id="sym-1198401"></a>

## FAutomationTestFramework::LoadTestModules

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 751 · function

```
void FAutomationTestFramework::LoadTestModules()
```

AST · строки 751–798

```
753 Объявляет — const bool bRunningEditor = GIsEditor && !IsRunningCommandlet();
755 Объявляет — bool bRunningSmokeTests = ((RequestedTestFilter & EAutomationTestFlags_FilterMask) == EAutomationTestFlags::SmokeFilter);
756 Если ( !bRunningSmokeTests )
758   Объявляет — TArray<FString> EngineTestModules;
759   Вызывает GConfig->GetArray( TEXT("/Script/Engine.AutomationTestSettings"), TEXT("EngineTestModules"), EngineTestModules, GEngineIni)
761   Цикл — for( int32 EngineModuleId = 0; EngineModuleId < EngineTestModules.Num(); ++EngineModuleId)
763     Объявляет — const FName ModuleName = FName(*EngineTestModules[EngineModuleId]);
765     Если (ModuleName == NAME_None || ModuleName == TEXT("None"))
767       Вызывает UE_LOGF(LogAutomationTest, Warning, "The automation test module ('%ls') doesn't have a valid name.", *ModuleName.ToString())
768       Переходит к следующей итерации — continue;
770     Если (!FModuleManager::Get().IsModuleLoaded(ModuleName))
772       Вызывает UE_LOGF(LogAutomationTest, Log, "Loading automation test module: '%ls'.", *ModuleName.ToString())
773       Вызывает FModuleManager::Get().LoadModule(ModuleName)
777   Если ( bRunningEditor )
779     Объявляет — TArray<FString> EditorTestModules;
780     Вызывает GConfig->GetArray( TEXT("/Script/Engine.AutomationTestSettings"), TEXT("EditorTestModules"), EditorTestModules, GEngineIni)
781     Цикл — for( int32 EditorModuleId = 0; EditorModuleId < EditorTestModules.Num(); ++EditorModuleId )
783       Объявляет — const FName ModuleName = FName(*EditorTestModules[EditorModuleId]);
785       Если (ModuleName == NAME_None || ModuleName == TEXT("None"))
787         Вызывает UE_LOGF(LogAutomationTest, Warning, "The automation test module ('%ls') doesn't have a valid name.", *ModuleName.ToString())
788         Переходит к следующей итерации — continue;
790       Если (!FModuleManager::Get().IsModuleLoaded(ModuleName))
792         Вызывает UE_LOGF(LogAutomationTest, Log, "Loading automation test module: '%ls'.", *ModuleName.ToString())
793         Вызывает FModuleManager::Get().LoadModule(ModuleName)
```

<a id="sym-1198402"></a>

## FAutomationTestFramework::GetValidTestNames

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 800 · function

```
void FAutomationTestFramework::GetValidTestNames(TArray<FAutomationTestInfo> & TestInfo) const
```

AST · строки 800–891

```
802 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
803 Вызывает TestInfo.Empty()
806 Объявляет — const bool bRunningCommandlet = IsRunningCommandlet();
807 Объявляет — const bool bRunningEditor = GIsEditor && !bRunningCommandlet;
808 Объявляет — const bool bRunningClient = !GIsEditor && !IsRunningDedicatedServer() && !FPlatformProperties::IsProgram();
809 Объявляет — const bool bRunningServer = !GIsEditor && !IsRunningClientOnly() && !FPlatformProperties::IsProgram();
810 Объявляет — const bool bRunningProgram = !GIsEditor && FPlatformProperties::IsProgram();
813 Объявляет — EAutomationTestFlags ApplicationSupportFlags = EAutomationTestFlags::None;
814 Если ( bRunningEditor )
816   Обновляет ApplicationSupportFlags операцией |= с EAutomationTestFlags::EditorContext
818 Если ( bRunningClient )
820   Обновляет ApplicationSupportFlags операцией |= с EAutomationTestFlags::ClientContext
822 Если ( bRunningServer )
824   Обновляет ApplicationSupportFlags операцией |= с EAutomationTestFlags::ServerContext
826 Если ( bRunningCommandlet )
828   Обновляет ApplicationSupportFlags операцией |= с EAutomationTestFlags::CommandletContext
830 Если ( bRunningProgram )
832   Обновляет ApplicationSupportFlags операцией |= с EAutomationTestFlags::ProgramContext
836 Объявляет — EAutomationTestFlags FeatureSupportFlags = EAutomationTestFlags_FeatureMask;
839 Если (FPlatformProperties::SupportsWindowedMode())
841   Объявляет — bool bUsingNullRHI = FParse::Param( FCommandLine::Get(), TEXT("nullrhi") ) || IsRunningCommandlet() || IsRunningDedicatedServer();
842   Если (bUsingNullRHI)
844     Обновляет FeatureSupportFlags операцией &= с (~EAutomationTestFlags::NonNullRHI)
847 Если (FApp::IsUnattended())
849   Обновляет FeatureSupportFlags операцией &= с (~EAutomationTestFlags::RequiresUser)
852 Цикл — for ( TMap<FString, FAutomationTestBase*>::TConstIterator TestIter( AutomationTestClassNameToInstanceMap ); TestIter; ++TestIter )
854   Объявляет — const FAutomationTestBase* CurTest = TestIter.Value();
855   Вызывает check( CurTest )
857   Объявляет — EAutomationTestFlags CurTestFlags = CurTest->GetTestFlags();
860   Объявляет — const bool bPassesFilterRequirement = !!(CurTestFlags & RequestedTestFilter);
863   Объявляет — EAutomationTestFlags CurTestApplicationFlags = (CurTestFlags & EAutomationTestFlags_ApplicationContextMask);
864   Объявляет — const bool bPassesApplicationRequirements = !CurTestApplicationFlags || !!(CurTestApplicationFlags & ApplicationSupportFlags);
867   Объявляет — EAutomationTestFlags CurTestFeatureFlags = (CurTestFlags & EAutomationTestFlags_FeatureMask);
868   Объявляет — const bool bPassesFeatureRequirements = !CurTestFeatureFlags || !!(CurTestFeatureFlags & FeatureSupportFlags);
870   Объявляет — const bool bEnabled = !(CurTestFlags & EAutomationTestFlags::Disabled);
871   Если (bEnabled && bPassesApplicationRequirements && bPassesFeatureRequirements && bPassesFilterRequirement)
875     Объявляет — const double GenerateTestNamesStartTime = FPlatformTime::Seconds();
877     Объявляет — TArray<FAutomationTestInfo> TestsToAdd;
878     Вызывает CurTest->GenerateTestNames(TestsToAdd)
880     Объявляет — const double GenerateTestNamesEndTime = FPlatformTime::Seconds();
881     Объявляет — const double TimeForGetTests = GenerateTestNamesEndTime - GenerateTestNamesStartTime;
882     Если (TimeForGetTests > 10.0)
885       Вызывает UE_LOGF(LogAutomationTest, Warning, "Automation Test '%ls' took > 10 seconds to return from GetTests(...): %.2fs", *CurTest->GetTestName(), (float)TimeForGetTests)
888     Вызывает TestInfo.Append(TestsToAdd)
```

<a id="sym-1198403"></a>

## FAutomationTestFramework::TagsMatchPattern

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 893 · function

```
bool FAutomationTestFramework::TagsMatchPattern(const FString & Tags,const FString & TagPattern) const
```

AST · строки 893–898

```
895 Вызывает check(TagFilter)
896 Вызывает TagFilter->SetFilterText(FText::FromString(TagPattern))
897 Возвращает TagFilter->TestTextFilter(FBasicStringFilterExpressionContext(Tags))
```

<a id="sym-1198404"></a>

## FAutomationTestFramework::GetTestFullNamesMatchingTagPattern

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 900 · function

```
void FAutomationTestFramework::GetTestFullNamesMatchingTagPattern(TArray<FString> & OutTestNames,const FString & TagPattern) const
```

AST · строки 900–913

```
902 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
903 Вызывает OutTestNames.Empty()
905 Цикл — for (TMap<FString, FString>::TConstIterator TestIter(TestFullNameToTagDataMap); TestIter; ++TestIter)
907   Объявляет — const FString CurTags = TestIter.Value();
908   Если (TagsMatchPattern(CurTags, TagPattern))
910     Вызывает OutTestNames.Add(TestIter.Key())
```

<a id="sym-1198405"></a>

## FAutomationTestFramework::GetPossibleRestrictedPaths

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 915 · function

```
void FAutomationTestFramework::GetPossibleRestrictedPaths(const FString & BasePath,const TArray<FString> & RestrictedFolderNames,TArray<FString> & OutRestrictedFolders) const
```

AST · строки 915–927

```
917 Объявляет — FString PotentialPath;
918 Перебор — for (const FString& RestrictedFolderName : RestrictedFolderNames)
920   Записывает в PotentialPath значение BasePath / RestrictedFolderName
921   Если (IFileManager::Get().DirectoryExists(*PotentialPath))
923     Вызывает OutRestrictedFolders.Add(PotentialPath)
924     Вызывает GetPossibleRestrictedPaths(PotentialPath, RestrictedFolderNames, OutRestrictedFolders)
```

<a id="sym-1198406"></a>

## FAutomationTestFramework::LoadTestTagMappings

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 929 · function

```
void FAutomationTestFramework::LoadTestTagMappings()
```

AST · строки 929–940

```
931 Объявляет — static bool bTagMappingFilesLoaded = false;
933 Если (!bTagMappingFilesLoaded)
935   Вызывает LoadTestTagMappings(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()), false)
936   Вызывает LoadTestTagMappings(FPaths::ConvertRelativePathToFull(FPaths::EngineDir()), true)
938   Записывает в bTagMappingFilesLoaded значение true
```

<a id="sym-1198407"></a>

## FAutomationTestFramework::LoadTestTagMappings

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 942 · function

```
void FAutomationTestFramework::LoadTestTagMappings(const FString & BasePath,bool RestrictedPathsOnly)
```

AST · строки 942–993

```
944 Объявляет — TArray<FString> RestrictedFolderNames = FPaths::GetRestrictedFolderNames();
945 Вызывает RestrictedFolderNames.Append({ TEXT("Platforms"), TEXT("Restricted") })
947 Объявляет — TArray<FString> AllPaths;
948 Если (!RestrictedPathsOnly)
950   Вызывает AllPaths.Add(BasePath)
953 Вызывает GetPossibleRestrictedPaths(BasePath, RestrictedFolderNames, AllPaths)
955 Объявляет — FString TagsSettingsFilePath;
956 Объявляет — TArray<FString> TestTagMappings;
958 Перебор — for (const FString& Path : AllPaths)
960   Записывает в TagsSettingsFilePath значение Path / TEXT("Config") / TEXT("Tests") / TEXT("Tags.ini")
962   Если (IFileManager::Get().FileExists(*TagsSettingsFilePath))
964     Вызывает UE_LOGF(LogAutomationTest, Log, "Loading tags from %ls.", *TagsSettingsFilePath)
965     Объявляет — TArray<FString> Lines;
966     Если (FFileHelper::LoadFileToStringArray(Lines, *TagsSettingsFilePath))
968       Объявляет — const FRegexPattern FileNameToTagPattern(TEXT("(.*)=(\\[.+\\])+"), ERegexPatternFlags::CaseInsensitive);
969       Перебор — for (FString Line : Lines)
971         Если (Line.StartsWith(TEXT(";")))
973           Переходит к следующей итерации — continue;
975         Объявляет — FRegexMatcher Matcher(FileNameToTagPattern, Line);
976         Если (Matcher.FindNext())
978           Объявляет — FString TestName = Matcher.GetCaptureGroup(1);
979           Объявляет — FString TestTags = Matcher.GetCaptureGroup(2);
980           Если (!TestName.IsEmpty() && !TestTags.IsEmpty())
982             Вызывает RegisterAutomationTestTags(TestName, TestTags, false)
987     Иначе
989       Вызывает UE_LOGF(LogAutomationTest, Error, "Could not load mapping file %ls", *TagsSettingsFilePath)
```

<a id="sym-1198408"></a>

## FAutomationTestFramework::SaveTestTagMappings

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 995 · function

```
void FAutomationTestFramework::SaveTestTagMappings(const TArray<FString> & TestFullNames,const TArray<FString> & TestFilePaths,const FBeforeTagMappingConfigSaved & BeforeConfigSaved,const FAfterTagMappingConfigSaved & AfterConfigSaved) const
```

AST · строки 995–1086

```
997 Вызывает check(TestFullNames.Num() == TestFilePaths.Num())
999 Объявляет — const FString ProjectDirPath = FPaths::ConvertRelativePathToFull(*FPaths::ProjectDir());
1000 Объявляет — const FString EngineDirPath = FPaths::ConvertRelativePathToFull(FPaths::EngineDir());
1002 Объявляет — TArray<FString> RestrictedFolderNames = FPaths::GetRestrictedFolderNames();
1003 Вызывает RestrictedFolderNames.Append({ TEXT("Platforms"), TEXT("Restricted") })
1005 Объявляет — TArray<FString> AllPathsProject;
1007 Вызывает GetPossibleRestrictedPaths(ProjectDirPath, RestrictedFolderNames, AllPathsProject)
1008 Объявляет — TArray<FString> AllRestrictedPathsEngine;
1010 Вызывает GetPossibleRestrictedPaths(EngineDirPath, RestrictedFolderNames, AllRestrictedPathsEngine)
1012 Вызывает AllPathsProject.Add(ProjectDirPath)
1013 Вызывает AllPathsProject.Sort([](const FString& A, const FString& B) { return A.Len() > B.Len(); })
1015 Вызывает AllRestrictedPathsEngine.Sort([](const FString& A, const FString& B) { return A.Len() > B.Len(); })
1017 Объявляет — FString TestSourcePath;
1018 Объявляет — FString TagsSettingsFilePath;
1019 Объявляет — TMap<FString, FConfigFile> AffectedTagConfigPaths;
1020 Цикл — for (int i = 0; i < TestFilePaths.Num(); i++)
1022   Вызывает TagsSettingsFilePath.Empty()
1023   Записывает в TestSourcePath значение TestFilePaths[i]
1025   Цикл — for (int j = 0 ; j < AllPathsProject.Num(); j++)
1027     Если (FPaths::IsUnderDirectory(TestSourcePath, AllPathsProject[j]))
1029       Записывает в TagsSettingsFilePath значение AllPathsProject[j] / TEXT("Config") / TEXT("Tests") / TEXT("Tags.ini")
1030       Выходит из ближайшего цикла или switch — break;
1034   Если (TagsSettingsFilePath.IsEmpty())
1036     Цикл — for (int j = 0; j < AllRestrictedPathsEngine.Num(); j++)
1038       Если (FPaths::IsUnderDirectory(TestSourcePath, AllRestrictedPathsEngine[j]))
1040         Записывает в TagsSettingsFilePath значение AllRestrictedPathsEngine[j] / TEXT("Config") / TEXT("Tests") / TEXT("Tags.ini")
1041         Выходит из ближайшего цикла или switch — break;
1047   Если (TagsSettingsFilePath.IsEmpty() && FPaths::IsUnderDirectory(TestSourcePath, EngineDirPath))
1049     Записывает в TagsSettingsFilePath значение EngineDirPath / TEXT("Restricted") / TEXT("NotForLicensees") / TEXT("Config") / TEXT("Tests") / TEXT("Tags.ini")
1052   Если (TagsSettingsFilePath.IsEmpty())
1054     Вызывает UE_LOGF(LogAutomationTest, Error, "Test neither in project path or a restricted engine path, cannot be mapped. Path: %ls", *TestSourcePath)
1055     Переходит к следующей итерации — continue;
1058   Если (!AffectedTagConfigPaths.Contains(TagsSettingsFilePath))
1060     Вызывает AffectedTagConfigPaths.Add(TagsSettingsFilePath, FConfigFile())
1063     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*TagsSettingsFilePath, false)
1065     Вызывает BeforeConfigSaved.ExecuteIfBound(TagsSettingsFilePath)
1068     Если (IFileManager::Get().FileExists(*TagsSettingsFilePath))
1070       Вызывает AffectedTagConfigPaths[TagsSettingsFilePath].Combine(TagsSettingsFilePath)
1074   Вызывает AffectedTagConfigPaths[TagsSettingsFilePath].SetInSection(TEXT("TestTagMapping"), FName(TestFullNames[i]), *TestFullNameToTagDataMap.Find(TestFullNames[i]))
1077 Объявляет — TSet<FString> AllConfigsPaths;
1078 Вызывает AffectedTagConfigPaths.GetKeys(AllConfigsPaths)
1079 Перебор — for (const FString& ConfigPath : AllConfigsPaths)
1081   Вызывает UE_LOGF(LogAutomationTestFramework, Log, "Saving tags to %ls.", *ConfigPath)
1082   Вызывает AffectedTagConfigPaths[ConfigPath].Write(ConfigPath)
1083   Вызывает AfterConfigSaved.ExecuteIfBound(ConfigPath)
```

<a id="sym-1198409"></a>

## FAutomationTestFramework::SaveTestTagMappings::__anoncd314ca70202

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1013 · function

```
FAutomationTestFramework::SaveTestTagMappings::__anoncd314ca70202(const FString& A, const FString& B)
```

Лямбда AST · строки 1013–1013

```
1013 Захват лямбды — []
1013 Возвращает A.Len() > B.Len()
```

<a id="sym-1198410"></a>

## FAutomationTestFramework::SaveTestTagMappings::__anoncd314ca70302

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1015 · function

```
FAutomationTestFramework::SaveTestTagMappings::__anoncd314ca70302(const FString& A, const FString& B)
```

Лямбда AST · строки 1015–1015

```
1015 Захват лямбды — []
1015 Возвращает A.Len() > B.Len()
```

<a id="sym-1198411"></a>

## FAutomationTestFramework::ShouldTestContent

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1088 · function

```
bool FAutomationTestFramework::ShouldTestContent(const FString & Path) const
```

AST · строки 1088–1113

```
1090 Объявляет — static TArray<FString> TestLevelFolders;
1091 Если ( TestLevelFolders.Num() == 0 )
1093   Вызывает GConfig->GetArray( TEXT("/Script/Engine.AutomationTestSettings"), TEXT("TestLevelFolders"), TestLevelFolders, GEngineIni)
1096 Объявляет — bool bMatchingDirectory = false;
1097 Перебор — for ( const FString& Folder : TestLevelFolders )
1099   Объявляет — const FString PatternToCheck = FString::Printf(TEXT("/%s/"), *Folder);
1100   Если ( Path.Contains(*PatternToCheck) )
1102     Записывает в bMatchingDirectory значение true
1105 Если (bMatchingDirectory)
1107   Возвращает true
1110 Объявляет — const FString RelativePath = FPaths::ConvertRelativePathToFull(Path);
1111 Объявляет — const FString DevelopersPath = FPaths::ConvertRelativePathToFull(FPaths::GameDevelopersDir());
1112 Возвращает bDeveloperDirectoryIncluded || !RelativePath.StartsWith(DevelopersPath)
```

<a id="sym-1198412"></a>

## FAutomationTestFramework::SetDeveloperDirectoryIncluded

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1115 · function

```
void FAutomationTestFramework::SetDeveloperDirectoryIncluded(const bool bInDeveloperDirectoryIncluded)
```

Выполняет присваивание bDeveloperDirectoryIncluded из bInDeveloperDirectoryIncluded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1115–1118

```
1117 Записывает в bDeveloperDirectoryIncluded значение bInDeveloperDirectoryIncluded
```

<a id="sym-1198413"></a>

## FAutomationTestFramework::SetRequestedTestFilter

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1120 · function

```
void FAutomationTestFramework::SetRequestedTestFilter(const EAutomationTestFlags InRequestedTestFlags)
```

Выполняет присваивание RequestedTestFilter из InRequestedTestFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1120–1123

```
1122 Записывает в RequestedTestFilter значение InRequestedTestFlags
```

<a id="sym-1198414"></a>

## FAutomationTestFramework::OnScreenshotCaptured

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1125 · function

```
FOnTestScreenshotCaptured & FAutomationTestFramework::OnScreenshotCaptured()
```

Границы Ctags · строки 1125–1128

```
1127 Возвращает TestScreenshotCapturedDelegate
```

<a id="sym-1198415"></a>

## FAutomationTestFramework::OnScreenshotAndTraceCaptured

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1130 · function

```
FOnTestScreenshotAndTraceCaptured & FAutomationTestFramework::OnScreenshotAndTraceCaptured()
```

Границы Ctags · строки 1130–1133

```
1132 Возвращает TestScreenshotAndTraceCapturedDelegate
```

<a id="sym-1198416"></a>

## FAutomationTestFramework::GetOnEnteringTestSection

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1135 · function

```
FOnTestSectionEvent & FAutomationTestFramework::GetOnEnteringTestSection(const FString & Section)
```

Границы Ctags · строки 1135–1143

```
1137 Если (!OnEnteringTestSectionEvent.Contains(Section))
1139   Вызывает OnEnteringTestSectionEvent.Emplace(Section)
1142 Возвращает *OnEnteringTestSectionEvent.Find(Section)
```

<a id="sym-1198417"></a>

## FAutomationTestFramework::TriggerOnEnteringTestSection

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1145 · function

```
void FAutomationTestFramework::TriggerOnEnteringTestSection(const FString & Section) const
```

AST · строки 1145–1151

```
1147 Если (const FOnTestSectionEvent* Delegate = OnEnteringTestSectionEvent.Find(Section))
1149   Вызывает Delegate->Broadcast(Section)
```

<a id="sym-1198418"></a>

## FAutomationTestFramework::IsAnyOnEnteringTestSectionBound

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1153 · function

```
bool FAutomationTestFramework::IsAnyOnEnteringTestSectionBound() const
```

AST · строки 1153–1167

```
1155 Если (!OnEnteringTestSectionEvent.IsEmpty())
1157   Перебор — for (auto& SectionPair : OnEnteringTestSectionEvent)
1159     Если (SectionPair.Value.IsBound())
1161       Возвращает true
1166 Возвращает false
```

<a id="sym-1198419"></a>

## FAutomationTestFramework::GetOnLeavingTestSection

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1169 · function

```
FOnTestSectionEvent & FAutomationTestFramework::GetOnLeavingTestSection(const FString & Section)
```

Границы Ctags · строки 1169–1177

```
1171 Если (!OnLeavingTestSectionEvent.Contains(Section))
1173   Вызывает OnLeavingTestSectionEvent.Emplace(Section)
1176 Возвращает *OnLeavingTestSectionEvent.Find(Section)
```

<a id="sym-1198420"></a>

## FAutomationTestFramework::TriggerOnLeavingTestSection

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1179 · function

```
void FAutomationTestFramework::TriggerOnLeavingTestSection(const FString & Section) const
```

AST · строки 1179–1185

```
1181 Если (const FOnTestSectionEvent* Delegate = OnLeavingTestSectionEvent.Find(Section))
1183   Вызывает Delegate->Broadcast(Section)
```

<a id="sym-1198421"></a>

## FAutomationTestFramework::IsAnyOnLeavingTestSectionBound

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1187 · function

```
bool FAutomationTestFramework::IsAnyOnLeavingTestSectionBound() const
```

AST · строки 1187–1201

```
1189 Если (!OnLeavingTestSectionEvent.IsEmpty())
1191   Перебор — for (auto& SectionPair : OnLeavingTestSectionEvent)
1193     Если (SectionPair.Value.IsBound())
1195       Возвращает true
1200 Возвращает false
```

<a id="sym-1198422"></a>

## FAutomationTestFramework::PrepForAutomationTests

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1203 · function

```
void FAutomationTestFramework::PrepForAutomationTests()
```

AST · строки 1203–1219

```
1205 Вызывает check(!GIsAutomationTesting)
1210 Вызывает PreTestingEvent.Broadcast()
1212 Записывает в OriginalGWarn значение GWarn
1213 Вызывает AutomationTestMessageFilter.SetDestinationContext(GWarn)
1214 Записывает в GWarn значение &AutomationTestMessageFilter
1215 Вызывает GLog->AddOutputDevice(&AutomationTestOutputDevice)
1218 Записывает в GIsAutomationTesting значение true
```

<a id="sym-1198423"></a>

## FAutomationTestFramework::ConcludeAutomationTests

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1221 · function

```
void FAutomationTestFramework::ConcludeAutomationTests()
```

AST · строки 1221–1235

```
1223 Вызывает check(GIsAutomationTesting)
1226 Записывает в GIsAutomationTesting значение false
1228 Вызывает GLog->RemoveOutputDevice(&AutomationTestOutputDevice)
1229 Записывает в GWarn значение OriginalGWarn
1230 Вызывает AutomationTestMessageFilter.SetDestinationContext(nullptr)
1231 Записывает в OriginalGWarn значение nullptr
1234 Вызывает PostTestingEvent.Broadcast()
```

<a id="sym-1198424"></a>

## FAutomationTestFramework::DumpAutomationTestExecutionInfo

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1243 · function

```
void FAutomationTestFramework::DumpAutomationTestExecutionInfo(const TMap<FString,FAutomationTestExecutionInfo> & InInfoToDump)
```

AST · строки 1243–1270

```
1245 Объявляет — const FString SuccessMessage = NSLOCTEXT("UnrealEd", "AutomationTest_Success", "Success").ToString();
1246 Объявляет — const FString FailMessage = NSLOCTEXT("UnrealEd", "AutomationTest_Fail", "Fail").ToString();
1247 Цикл — for ( TMap<FString, FAutomationTestExecutionInfo>::TConstIterator MapIter(InInfoToDump); MapIter; ++MapIter )
1249   Объявляет — const FString& CurTestName = MapIter.Key();
1250   Объявляет — const FAutomationTestExecutionInfo& CurExecutionInfo = MapIter.Value();
1252   Вызывает UE_LOGF(LogAutomationTest, Log, "%ls: %ls (%.2fms)", *CurTestName, CurExecutionInfo.bSuccessful ? *SuccessMessage : *FailMessage, 1000.0 * CurExecutionInfo.Duration)
1254   Перебор — for ( const FAutomationExecutionEntry& Entry : CurExecutionInfo.GetEntries() )
1256     Выбор ветви — switch (Entry.Event.Type )
1258       Ветка EAutomationEventType::Info
1259         Вызывает UE_LOGF(LogAutomationTest, Display, "%ls", *Entry.Event.Message)
1260         Выходит из ближайшего цикла или switch — break;
1261       Ветка EAutomationEventType::Warning
1262         Вызывает UE_LOGF(LogAutomationTest, Warning, "%ls", *Entry.Event.Message)
1263         Выходит из ближайшего цикла или switch — break;
1264       Ветка EAutomationEventType::Error
1265         Вызывает UE_LOGF(LogAutomationTest, Error, "%ls", *Entry.Event.Message)
1266         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1198425"></a>

## FAutomationTestFramework::InternalStartTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1272 · function

```
void FAutomationTestFramework::InternalStartTest(const FString & InTestToRun,const FString & InFullTestPath)
```

AST · строки 1272–1365

```
1274 Вызывает Parameters.Empty()
1275 Вызывает CurrentTestFullPath.Empty()
1277 Объявляет — FString TestName;
1278 Если (!AutomationTest::GetTestClassAndParameters(InTestToRun, &TestName, &Parameters))
1280   Записывает в TestName значение InTestToRun
1283 Если ( ContainsTest( TestName ) )
1285   Записывает в CurrentTest значение *( AutomationTestClassNameToInstanceMap.Find( TestName ) )
1286   Вызывает check( CurrentTest )
1289   Вызывает CurrentTest->ClearExecutionInfo()
1292   Вызывает AutomationTestOutputDevice.SetCurrentAutomationTest(CurrentTest)
1293   Вызывает AutomationTestMessageFilter.SetCurrentAutomationTest(CurrentTest)
1295   Записывает в StartTime значение FPlatformTime::Seconds()
1297   Вызывает CurrentTest->SetTestContext(Parameters)
1298   Записывает в CurrentTestFullPath значение InFullTestPath
1301   Объявляет — EAutomationTestFlags NonSmokeTestFlags = (EAutomationTestFlags_FilterMask & (~EAutomationTestFlags::SmokeFilter));
1302   Если (!!(RequestedTestFilter & NonSmokeTestFlags))
1304     Если (AutomationTest::bLogTestStateTrace)
1306       Вызывает UE_LOGF(LogAutomationTestStateTrace, Log, "Test is about to start. Name={%ls}", *CurrentTestFullPath)
1308     Вызывает UE_LOGF(LogAutomationTest, Log, "%ls %ls is starting at %f", *CurrentTest->GetBeautifiedTestName(), *Parameters, StartTime)
1311   Вызывает OnTestStartEvent.Broadcast(CurrentTest)
1314   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("AutomationTest %s"), *CurrentTest->GetBeautifiedTestName()))
1316   Записывает в bTestSuccessful значение CurrentTest->RunTest(Parameters)
1319   Ветка препроцессора — #if UE_AUTORTFM
1320     Объявляет — const bool bTestWithAutoRTFM = !!(CurrentTest->GetTestFlags() & EAutomationTestFlags::SupportsAutoRTFM);
1321     Если (bTestSuccessful && bTestWithAutoRTFM && AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled())
1324       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("AutomationTest %s - AutoRTFM Commit"), *CurrentTest->GetBeautifiedTestName()))
1325       Объявляет — AutoRTFM::ETransactionResult Outcome = AutoRTFM::Transact([&] { if (!CurrentTest->RunTest(Parameters)) { bTestSuccessful = false; } });
1332       Если (Outcome != AutoRTFM::ETransactionResult::Committed)
1334         Вызывает UE_LOGF(LogAutomationTest, Warning, "%ls %ls: Test failed while committing an AutoRTFM transaction!", *CurrentTest->GetBeautifiedTestName(), *Parameters)
1335         Записывает в bTestSuccessful значение false
1339       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("AutomationTest %s - AutoRTFM Abort"), *CurrentTest->GetBeautifiedTestName()))
1340       Объявляет — AutoRTFM::ETransactionResult Outcome = AutoRTFM::Transact([&] { if (!CurrentTest->RunTest(Parameters)) { UE_AUTORTFM_ONABORT(this) { bTestSuccessful = false; }; } AutoRTFM::AbortTransaction(); });
1351       Если (Outcome != AutoRTFM::ETransactionResult::AbortedByRequest)
1353         Вызывает UE_LOGF(LogAutomationTest, Warning, "%ls %ls: Test failed while aborting an AutoRTFM transaction!", *CurrentTest->GetBeautifiedTestName(), *Parameters)
1354         Записывает в bTestSuccessful значение false
1357       Если (!bTestSuccessful)
1359         Вызывает UE_LOGF(LogAutomationTest, Warning, "%ls %ls: Test passes normally, but fails under AutoRTFM!", *CurrentTest->GetBeautifiedTestName(), *Parameters)
```

<a id="sym-1198426"></a>

## FAutomationTestFramework::InternalStartTest::__anoncd314ca70402

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1326 · function

```
FAutomationTestFramework::InternalStartTest::__anoncd314ca70402
```

Лямбда AST · строки 1326–1331

```
1325 Захват лямбды — [&]
1327 Если (!CurrentTest->RunTest(Parameters))
1329   Записывает в bTestSuccessful значение false
```

<a id="sym-1198427"></a>

## FAutomationTestFramework::InternalStartTest::__anoncd314ca70502

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1341 · function

```
FAutomationTestFramework::InternalStartTest::__anoncd314ca70502
```

Лямбда AST · строки 1341–1350

```
1340 Захват лямбды — [&]
1342 Если (!CurrentTest->RunTest(Parameters))
1344   Вложенное определение — UE_AUTORTFM_ONABORT(this)
1347   Операция — ;
1349 Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1198428"></a>

## FAutomationTestFramework::InternalStopTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1367 · function

```
bool FAutomationTestFramework::InternalStopTest(FAutomationTestExecutionInfo & OutExecutionInfo)
```

AST · строки 1367–1414

```
1369 Вызывает check(GIsAutomationTesting)
1370 Вызывает check(LatentCommands.IsEmpty())
1376 Записывает в bTestSuccessful значение bTestSuccessful && !CurrentTest->HasAnyErrors() && CurrentTest->HasMetExpectedMessages()
1379 Объявляет — UE::TWriteScopeLock Lock(CurrentTest->ActionCS);
1380 Вызывает CurrentTest->ExpectedMessages.Empty()
1384 Вызывает CurrentTest->InternalSetSuccessState(bTestSuccessful)
1386 Вызывает OnTestEndEvent.Broadcast(CurrentTest)
1388 Объявляет — double EndTime = FPlatformTime::Seconds();
1389 Объявляет — double TimeForTest = static_cast<float>(EndTime - StartTime);
1390 Объявляет — EAutomationTestFlags NonSmokeTestFlags = (EAutomationTestFlags_FilterMask & (~EAutomationTestFlags::SmokeFilter));
1391 Если (!!(RequestedTestFilter & NonSmokeTestFlags))
1393   Вызывает UE_LOGF(LogAutomationTest, Log, "%ls %ls ran in %f", *CurrentTest->GetBeautifiedTestName(), *Parameters, TimeForTest)
1394   Если (AutomationTest::bLogTestStateTrace)
1396     Вызывает UE_LOGF(LogAutomationTestStateTrace, Log, "Test has stopped execution. Name={%ls}", *CurrentTestFullPath)
1401 Вызывает CurrentTest->GetExecutionInfo( OutExecutionInfo )
1404 Записывает в OutExecutionInfo.Duration значение TimeForTest
1407 Вызывает AutomationTestOutputDevice.SetCurrentAutomationTest(nullptr)
1408 Вызывает AutomationTestMessageFilter.SetCurrentAutomationTest(nullptr)
1411 Записывает в CurrentTest значение NULL
1413 Возвращает bTestSuccessful
```

<a id="sym-1198429"></a>

## FAutomationTestFramework::CanRunTestInEnvironment

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1416 · function

```
bool FAutomationTestFramework::CanRunTestInEnvironment(const FString & InTestToRun,FString * OutReason,bool * OutWarn) const
```

AST · строки 1416–1472

```
1418 Объявляет — FString TestClassName;
1419 Объявляет — FString TestParameters;
1420 Если (!AutomationTest::GetTestClassAndParameters(InTestToRun, &TestClassName, &TestParameters))
1422   Записывает в TestClassName значение InTestToRun
1425 Если (!ContainsTest(TestClassName))
1427   Если (OutReason != nullptr)
1429     Записывает в *OutReason значение FString::Printf(TEXT("Could not find test %s in test registry."), *TestClassName)
1432   Если (OutWarn != nullptr)
1434     Записывает в *OutWarn значение true
1437   Возвращает false
1440 Объявляет — const FAutomationTestBase* const Test = *(AutomationTestClassNameToInstanceMap.Find(TestClassName));
1442 Если (nullptr == Test)
1444   Возвращает false
1447 Если (!Test->CanRunInEnvironment(TestParameters, OutReason, OutWarn))
1449   Если (nullptr != OutReason)
1451     Если (OutReason->IsEmpty())
1453       Записывает в *OutReason значение TEXT("unknown reason")
1456     Обновляет *OutReason операцией += с TEXT(" [code]")
1457     Объявляет — FString Filename = Test->GetTestSourceFileName();
1458     Вызывает FPaths::MakePlatformFilename(Filename)
1459     Объявляет — const FString FileLineDescription = AutomationTest::CreateFileLineDescription(Filename, Test->GetTestSourceFileLine());
1460     Если (!FileLineDescription.IsEmpty())
1462       Обновляет *OutReason операцией += с TEXT(" [")
1463       Обновляет *OutReason операцией += с FileLineDescription
1464       Обновляет *OutReason операцией += с TEXT("]")
1468   Возвращает false
1471 Возвращает true
```

<a id="sym-1198430"></a>

## FAutomationTestFramework::AddAnalyticsItemToCurrentTest

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1474 · function

```
void FAutomationTestFramework::AddAnalyticsItemToCurrentTest(const FString & AnalyticsItem)
```

AST · строки 1474–1484

```
1476 Если ( CurrentTest != nullptr )
1478   Вызывает CurrentTest->AddAnalyticsItem( AnalyticsItem )
1480 Иначе
1482   Вызывает UE_LOGF( LogAutomationTest, Warning, "AddAnalyticsItemToCurrentTest() called when no automation test was actively running!" )
```

<a id="sym-1198431"></a>

## FAutomationTestFramework::NotifyScreenshotComparisonComplete

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1486 · function

```
void FAutomationTestFramework::NotifyScreenshotComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

Передаёт управление OnScreenshotCompared.Broadcast с аргументами CompareResults. Сам вызов записан как отдельная инструкция.

AST · строки 1486–1489

```
1488 Вызывает OnScreenshotCompared.Broadcast(CompareResults)
```

<a id="sym-1198432"></a>

## FAutomationTestFramework::NotifyScreenshotComparisonReport

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1491 · function

```
void FAutomationTestFramework::NotifyScreenshotComparisonReport(const FAutomationScreenshotCompareResults & CompareResults)
```

Передаёт управление OnScreenshotComparisonReport.Broadcast с аргументами CompareResults. Сам вызов записан как отдельная инструкция.

AST · строки 1491–1494

```
1493 Вызывает OnScreenshotComparisonReport.Broadcast(CompareResults)
```

<a id="sym-1198433"></a>

## FAutomationTestFramework::NotifyTestDataRetrieved

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1496 · function

```
void FAutomationTestFramework::NotifyTestDataRetrieved(bool bWasNew,const FString & JsonData)
```

Передаёт управление OnTestDataRetrieved.Broadcast с аргументами bWasNew, JsonData. Сам вызов записан как отдельная инструкция.

AST · строки 1496–1499

```
1498 Вызывает OnTestDataRetrieved.Broadcast(bWasNew, JsonData)
```

<a id="sym-1198434"></a>

## FAutomationTestFramework::NotifyPerformanceDataRetrieved

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1501 · function

```
void FAutomationTestFramework::NotifyPerformanceDataRetrieved(bool bSuccess,const FString & ErrorMessage)
```

Передаёт управление OnPerformanceDataRetrieved.Broadcast с аргументами bSuccess, ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 1501–1504

```
1503 Вызывает OnPerformanceDataRetrieved.Broadcast(bSuccess, ErrorMessage)
```

<a id="sym-1198435"></a>

## FAutomationTestFramework::NotifyScreenshotTakenAndCompared

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1506 · function

```
void FAutomationTestFramework::NotifyScreenshotTakenAndCompared()
```

Передаёт управление OnScreenshotTakenAndCompared.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1506–1509

```
1508 Вызывает OnScreenshotTakenAndCompared.Broadcast()
```

<a id="sym-1198436"></a>

## FAutomationTestFramework::FAutomationTestFramework

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1511 · function

```
FAutomationTestFramework::FAutomationTestFramework()
```

AST · строки 1511–1522

```
1512 Инициализирует — : RequestedTestFilter(EAutomationTestFlags::SmokeFilter) , StartTime(0.0f) , bTestSuccessful(false) , CurrentTest(nullptr) , bDeveloperDirectoryIncluded(false) , NetworkRoleIndex(0) , bForceSmokeTests(false) , bCaptureStack(true)
1521 Записывает в TagFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
```

<a id="sym-1198437"></a>

## FAutomationTestFramework::~FAutomationTestFramework

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1524 · function

```
FAutomationTestFramework::~FAutomationTestFramework()
```

Передаёт управление AutomationTestClassNameToInstanceMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1524–1527

```
1526 Вызывает AutomationTestClassNameToInstanceMap.Empty()
```

<a id="sym-1198438"></a>

## FAutomationExecutionEntry::ToString

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1529 · function

```
FString FAutomationExecutionEntry::ToString() const
```

AST · строки 1529–1553

```
1531 Объявляет — FString ComplexString;
1533 Записывает в ComplexString значение Event.Message
1535 Если (!Event.Context.IsEmpty())
1537   Обновляет ComplexString операцией += с TEXT(" [")
1538   Обновляет ComplexString операцией += с Event.Context
1539   Обновляет ComplexString операцией += с TEXT("] ")
1544 Объявляет — const FString FileLineDescription = AutomationTest::CreateFileLineDescription(Filename, LineNumber);
1545 Если ( !FileLineDescription.IsEmpty() )
1547   Обновляет ComplexString операцией += с TEXT(" [")
1548   Обновляет ComplexString операцией += с FileLineDescription
1549   Обновляет ComplexString операцией += с TEXT("]")
1552 Возвращает ComplexString
```

<a id="sym-1198439"></a>

## FAutomationExecutionEntry::ToStringFormattedEditorLog

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1555 · function

```
FString FAutomationExecutionEntry::ToStringFormattedEditorLog() const
```

AST · строки 1555–1576

```
1557 Объявляет — FString ComplexString;
1559 Записывает в ComplexString значение Event.Message
1561 Если (!Event.Context.IsEmpty())
1563   Обновляет ComplexString операцией += с TEXT(" [")
1564   Обновляет ComplexString операцией += с Event.Context
1565   Обновляет ComplexString операцией += с TEXT("] ")
1568 Объявляет — const FString FileLineDescription = AutomationTest::CreateFileLineDescription(Filename, LineNumber);
1569 Если (!FileLineDescription.IsEmpty())
1571   Обновляет ComplexString операцией += с TEXT(" ")
1572   Обновляет ComplexString операцией += с FileLineDescription
1575 Возвращает ComplexString
```

<a id="sym-1198440"></a>

## FAutomationTestExecutionInfo::Clear

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1579 · function

```
void FAutomationTestExecutionInfo::Clear()
```

AST · строки 1579–1590

```
1581 Вызывает ContextStack.Reset()
1583 Вызывает Entries.Empty()
1584 Вызывает AnalyticsItems.Empty()
1585 Вызывает TelemetryItems.Empty()
1586 Вызывает TelemetryStorage.Empty()
1588 Записывает в Errors значение 0
1589 Записывает в Warnings значение 0
```

<a id="sym-1198441"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1592 · function

```
int32 FAutomationTestExecutionInfo::RemoveAllEvents(EAutomationEventType EventType)
```

AST · строки 1592–1597

```
1594 Возвращает RemoveAllEvents([EventType] (const FAutomationEvent& Event) { return Event.Type == EventType; })
```

<a id="sym-1198442"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents::__anoncd314ca70602

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1594 · function

```
FAutomationTestExecutionInfo::RemoveAllEvents::__anoncd314ca70602(const FAutomationEvent& Event)
```

Лямбда AST · строки 1594–1596

```
1594 Захват лямбды — [EventType]
1595 Возвращает Event.Type == EventType
```

<a id="sym-1198443"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1599 · function

```
int32 FAutomationTestExecutionInfo::RemoveAllEvents(TFunctionRef<bool (FAutomationEvent &)> FilterPredicate)
```

AST · строки 1599–1620

```
1601 Объявляет — int32 TotalRemoved = Entries.RemoveAll([this, &FilterPredicate](FAutomationExecutionEntry& Entry) { if (FilterPredicate(Entry.Event)) { switch (Entry.Event.Type) { case EAutomationEventType::Warning: Warnings--; break; case EAutomationEventType::Error: Errors--; break; } return true; } return false; });
1619 Возвращает TotalRemoved
```

<a id="sym-1198444"></a>

## FAutomationTestExecutionInfo::RemoveAllEvents::__anoncd314ca70702

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1601 · function

```
FAutomationTestExecutionInfo::RemoveAllEvents::__anoncd314ca70702(FAutomationExecutionEntry& Entry)
```

Лямбда AST · строки 1601–1617

```
1601 Захват лямбды — [this, &FilterPredicate]
1602 Если (FilterPredicate(Entry.Event))
1604   Выбор ветви — switch (Entry.Event.Type)
1606     Ветка EAutomationEventType::Warning
1607       Операция — Warnings--
1608       Выходит из ближайшего цикла или switch — break;
1609     Ветка EAutomationEventType::Error
1610       Операция — Errors--
1611       Выходит из ближайшего цикла или switch — break;
1614   Возвращает true
1616 Возвращает false
```

<a id="sym-1198445"></a>

## FAutomationTestExecutionInfo::AddEvent

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1622 · function

```
void FAutomationTestExecutionInfo::AddEvent(const FAutomationEvent & Event,int StackOffset,bool bCaptureStack)
```

AST · строки 1622–1656

```
1624 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Framework"))
1626 Выбор ветви — switch (Event.Type)
1628   Ветка EAutomationEventType::Warning
1629     Операция — Warnings++
1630     Выходит из ближайшего цикла или switch — break;
1631   Ветка EAutomationEventType::Error
1632     Операция — Errors++
1633     Выходит из ближайшего цикла или switch — break;
1636 Объявляет — int32 EntryIndex = -1;
1637 Если (FAutomationTestFramework::Get().GetCaptureStack() && bCaptureStack)
1639   Вызывает SAFE_GETSTACK(Stack, StackOffset + 1, 1)
1640   Если (Stack.Num())
1642     Записывает в EntryIndex значение Entries.Add(FAutomationExecutionEntry(Event, Stack[0].Filename, Stack[0].LineNumber))
1645 Если (EntryIndex == -1)
1647   Записывает в EntryIndex значение Entries.Add(FAutomationExecutionEntry(Event))
1650 Объявляет — FAutomationExecutionEntry& NewEntry = Entries[EntryIndex];
1652 Если (NewEntry.Event.Context.IsEmpty())
1654   Записывает в NewEntry.Event.Context значение GetContext()
```

<a id="sym-1198446"></a>

## FAutomationTestExecutionInfo::AddWarning

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1658 · function

```
void FAutomationTestExecutionInfo::AddWarning(const FString & WarningMessage)
```

AST · строки 1658–1661

```
1660 Вызывает AddEvent(FAutomationEvent(EAutomationEventType::Warning, WarningMessage))
```

<a id="sym-1198447"></a>

## FAutomationTestExecutionInfo::AddError

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1663 · function

```
void FAutomationTestExecutionInfo::AddError(const FString & ErrorMessage)
```

AST · строки 1663–1666

```
1665 Вызывает AddEvent(FAutomationEvent(EAutomationEventType::Error, ErrorMessage))
```

<a id="sym-1198448"></a>

## FAutomationScreenshotCompareResults::ToAutomationEvent

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1670 · function

```
FAutomationEvent FAutomationScreenshotCompareResults::ToAutomationEvent() const
```

AST · строки 1670–1705

```
1672 Объявляет — FAutomationEvent Event(EAutomationEventType::Info, TEXT(""));
1674 Если (bWasNew)
1676   Записывает в Event.Type значение EAutomationEventType::Warning
1677   Записывает в Event.Message значение FString::Printf(TEXT("New Screenshot '%s' was discovered!  Please add a ground truth version of it."), *ScreenshotPath)
1679 Иначе
1681   Если (bWasSimilar)
1683     Записывает в Event.Type значение EAutomationEventType::Info
1684     Записывает в Event.Message значение FString::Printf(TEXT("Screenshot '%s' was similar!  Global Difference = %f, Max Local Difference = %f"), *ScreenshotPath, GlobalDifference, MaxLocalDifference)
1687   Иначе
1689     Записывает в Event.Type значение EAutomationEventType::Error
1691     Если (ErrorMessage.IsEmpty())
1693       Записывает в Event.Message значение FString::Printf(TEXT("Screenshot '%s' test failed, Screenshots were different!  Global Difference = %f, Max Local Difference = %f"), *ScreenshotPath, GlobalDifference, MaxLocalDifference)
1696     Иначе
1698       Записывает в Event.Message значение FString::Printf(TEXT("Screenshot '%s' test failed; Error = %s"), *ScreenshotPath, *ErrorMessage)
1703 Записывает в Event.Artifact значение UniqueId
1704 Возвращает Event
```

<a id="sym-1198449"></a>

## FAutomationTestBase::ClearExecutionInfo

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1709 · function

```
void FAutomationTestBase::ClearExecutionInfo()
```

Передаёт управление ExecutionInfo.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1709–1712

```
1711 Вызывает ExecutionInfo.Clear()
```

<a id="sym-1198450"></a>

## FAutomationTestBase::AddError

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1715 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddError(const FString & InError,int32 StackOffset)
```

AST · строки 1715–1722

```
1717 Если ( !IsExpectedMessage(InError, ELogVerbosity::Warning))
1719   Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1720   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Error, InError), StackOffset + 1)
```

<a id="sym-1198451"></a>

## FAutomationTestBase::AddErrorIfFalse

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1725 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool FAutomationTestBase::AddErrorIfFalse(bool bCondition,const FString & InError,int32 StackOffset)
```

AST · строки 1725–1732

```
1727 Если (!bCondition)
1729   Вызывает AddError(InError, StackOffset + 1)
1731 Возвращает bCondition
```

<a id="sym-1198452"></a>

## FAutomationTestBase::AddWarning

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1735 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddWarning(const FString & InWarning,int32 StackOffset)
```

AST · строки 1735–1742

```
1737 Если ( !IsExpectedMessage(InWarning, ELogVerbosity::Warning))
1739   Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1740   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Warning, InWarning), StackOffset + 1)
```

<a id="sym-1198453"></a>

## FAutomationTestBase::AddInfo

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1745 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddInfo(const FString & InLogItem,int32 StackOffset,bool bCaptureStack)
```

AST · строки 1745–1752

```
1747 Если ( !IsExpectedMessage(InLogItem, ELogVerbosity::Display))
1749   Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1750   Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, InLogItem), StackOffset + 1, bCaptureStack)
```

<a id="sym-1198454"></a>

## FAutomationTestBase::AddAnalyticsItem

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1755 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddAnalyticsItem(const FString & InAnalyticsItem)
```

AST · строки 1755–1759

```
1757 Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1758 Вызывает ExecutionInfo.AnalyticsItems.Add(InAnalyticsItem)
```

<a id="sym-1198455"></a>

## FAutomationTestBase::AddTelemetryData

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1762 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddTelemetryData(const FString & DataPoint,double Measurement,const FString & Context)
```

AST · строки 1762–1766

```
1764 Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1765 Вызывает ExecutionInfo.TelemetryItems.Add(FAutomationTelemetryData(DataPoint, Measurement, Context))
```

<a id="sym-1198456"></a>

## FAutomationTestBase::AddTelemetryData

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1769 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddTelemetryData(const TMap<FString,double> & ValuePairs,const FString & Context)
```

AST · строки 1769–1776

```
1771 Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1772 Перебор — for (const TPair<FString, double>& Item : ValuePairs)
1774   Вызывает ExecutionInfo.TelemetryItems.Add(FAutomationTelemetryData(Item.Key, Item.Value, Context))
```

<a id="sym-1198457"></a>

## FAutomationTestBase::SetTelemetryStorage

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1778 · function

```
void FAutomationTestBase::SetTelemetryStorage(const FString & StorageName)
```

Выполняет присваивание ExecutionInfo.TelemetryStorage из StorageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1778–1781

```
1780 Записывает в ExecutionInfo.TelemetryStorage значение StorageName
```

<a id="sym-1198458"></a>

## FAutomationTestBase::AddEvent

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1784 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FAutomationTestBase::AddEvent(const FAutomationEvent & InEvent,int32 StackOffset,bool bCaptureStack)
```

AST · строки 1784–1801

```
1786 Объявляет — ELogVerbosity::Type LogType = ELogVerbosity::Display;
1787 Если (InEvent.Type == EAutomationEventType::Error)
1789   Записывает в LogType значение ELogVerbosity::Error
1791 Иначе
1791   Если (InEvent.Type == EAutomationEventType::Warning)
1793     Записывает в LogType значение ELogVerbosity::Warning
1796 Если (!IsExpectedMessage(InEvent.Message, LogType))
1798   Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1799   Вызывает ExecutionInfo.AddEvent(InEvent, StackOffset + 1, bCaptureStack)
```

<a id="sym-1198459"></a>

## FAutomationTestBase::HasAnyErrors

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1803 · function

```
bool FAutomationTestBase::HasAnyErrors() const
```

AST · строки 1803–1806

```
1805 Возвращает ExecutionInfo.GetErrorTotal() > 0
```

<a id="sym-1198460"></a>

## FAutomationTestBase::HasMetExpectedMessages

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1808 · function

```
bool FAutomationTestBase::HasMetExpectedMessages(ELogVerbosity::Type VerbosityType)
```

AST · строки 1808–1866

```
1810 Объявляет — bool bHasMetAllExpectedMessages = true;
1811 Объявляет — TArray<FAutomationExpectedMessage> ExpectedMessagesArray;
1813 Объявляет — UE::TReadScopeLock RLock(ActionCS);
1814 Записывает в ExpectedMessagesArray значение ExpectedMessages.Array()
1816 Перебор — for (FAutomationExpectedMessage& ExpectedMessage : ExpectedMessagesArray)
1818   Если (!LogCategoryMatchesSeverityInclusive(ExpectedMessage.Verbosity, VerbosityType))
1820     Переходит к следующей итерации — continue;
1824   Объявляет — const TCHAR* LogVerbosityString = ExpectedMessage.Verbosity == ELogVerbosity::All ? TEXT("Any") : ToString(ExpectedMessage.Verbosity);
1826   Если (ExpectedMessage.ExpectedNumberOfOccurrences > 0 && (ExpectedMessage.ExpectedNumberOfOccurrences != ExpectedMessage.ActualNumberOfOccurrences))
1828     Объявляет — UE::TWriteScopeLock WLock(ActionCS);
1829     Записывает в bHasMetAllExpectedMessages значение false
1831     Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Error, FString::Printf(TEXT("Expected ('%s') level log message or higher matching '%s' to occur %d times with %s match type, but it was found %d time(s).") , LogVerbosityString , *ExpectedMessage.MessagePatternString , ExpectedMessage.ExpectedNumberOfOccurrences , EAutomationExpectedMessageFlags::ToString(ExpectedMessage.CompareType) , ExpectedMessage.ActualNumberOfOccurrences) , ExecutionInfo.GetContext()))
1840   Иначе
1840     Если (ExpectedMessage.ExpectedNumberOfOccurrences == 0)
1842       Объявляет — UE::TWriteScopeLock WLock(ActionCS);
1843       Если (ExpectedMessage.ActualNumberOfOccurrences == 0)
1845         Записывает в bHasMetAllExpectedMessages значение false
1847         Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Error, FString::Printf(TEXT("Expected suppressed ('%s') level log message or higher matching '%s' did not occur.") , LogVerbosityString , *ExpectedMessage.MessagePatternString) , ExecutionInfo.GetContext()))
1853       Иначе
1855         Вызывает ExecutionInfo.AddEvent(FAutomationEvent(EAutomationEventType::Info, FString::Printf(TEXT("Suppressed expected ('%s') level log message or higher matching '%s' %d times.") , LogVerbosityString , *ExpectedMessage.MessagePatternString , ExpectedMessage.ActualNumberOfOccurrences) , ExecutionInfo.GetContext()))
1865 Возвращает bHasMetAllExpectedMessages
```

<a id="sym-1198461"></a>

## FAutomationTestBase::HasMetExpectedErrors

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1868 · function

```
bool FAutomationTestBase::HasMetExpectedErrors()
```

Возвращает результат HasMetExpectedMessages с аргументами ELogVerbosity::Warning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1868–1871

```
1870 Возвращает HasMetExpectedMessages(ELogVerbosity::Warning)
```

<a id="sym-1198462"></a>

## FAutomationTestBase::InternalSetSuccessState

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1873 · function

```
void FAutomationTestBase::InternalSetSuccessState(bool bSuccessful)
```

Выполняет присваивание ExecutionInfo.bSuccessful из bSuccessful. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1873–1876

```
1875 Записывает в ExecutionInfo.bSuccessful значение bSuccessful
```

<a id="sym-1198463"></a>

## FAutomationTestBase::GetStringValueToDisplay

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1878 · function

```
FString FAutomationTestBase::GetStringValueToDisplay(FStringView Value) const
```

AST · строки 1878–1888

```
1880 Если (Value.GetData())
1882   Возвращает FString::Printf(TEXT("\"%.*s\""), Value.Len(), Value.GetData())
1884 Иначе
1886   Возвращает TEXT("nullptr")
```

<a id="sym-1198464"></a>

## FAutomationTestBase::GetStringValueToDisplay

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1890 · function

```
FString FAutomationTestBase::GetStringValueToDisplay(FUtf8StringView Value) const
```

AST · строки 1890–1900

```
1892 Если (Value.GetData())
1894   Возвращает FString::Printf(TEXT("\"%s\""), *WriteToString<128>(Value))
1896 Иначе
1898   Возвращает TEXT("nullptr")
```

<a id="sym-1198465"></a>

## FAutomationTestBase::GetLastExecutionSuccessState

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1902 · function

```
bool FAutomationTestBase::GetLastExecutionSuccessState()
```

AST · строки 1902–1905

```
1904 Возвращает ExecutionInfo.bSuccessful
```

<a id="sym-1198466"></a>

## FAutomationTestBase::GetExecutionInfo

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1907 · function

```
void FAutomationTestBase::GetExecutionInfo(FAutomationTestExecutionInfo & OutInfo) const
```

Выполняет присваивание OutInfo из ExecutionInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1907–1910

```
1909 Записывает в OutInfo значение ExecutionInfo
```

<a id="sym-1198467"></a>

## FAutomationTestBase::AddExpectedMessage

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1912 · function

```
void FAutomationTestBase::AddExpectedMessage(FString ExpectedPatternString,ELogVerbosity::Type ExpectedVerbosity,EAutomationExpectedMessageFlags::MatchType CompareType,int32 Occurrences,bool IsRegex)
```

AST · строки 1912–1921

```
1919 Объявляет — UE::TWriteScopeLock Lock(ActionCS);
1920 Вызывает ExpectedMessages.Add(FAutomationExpectedMessage(ExpectedPatternString, ExpectedVerbosity, CompareType, Occurrences, IsRegex))
```

<a id="sym-1198468"></a>

## FAutomationTestBase::AddExpectedMessage

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1923 · function

```
void FAutomationTestBase::AddExpectedMessage(FString ExpectedPatternString,EAutomationExpectedMessageFlags::MatchType CompareType,int32 Occurrences,bool IsRegex)
```

AST · строки 1923–1930

```
1929 Вызывает AddExpectedMessage(MoveTemp(ExpectedPatternString), ELogVerbosity::All, CompareType, Occurrences, IsRegex)
```

<a id="sym-1198469"></a>

## FAutomationTestBase::AddExpectedMessagePlain

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1932 · function

```
void FAutomationTestBase::AddExpectedMessagePlain(FString ExpectedString,ELogVerbosity::Type ExpectedVerbosity,EAutomationExpectedMessageFlags::MatchType CompareType,int32 Occurrences)
```

AST · строки 1932–1939

```
1938 Вызывает AddExpectedMessage(MoveTemp(ExpectedString), ExpectedVerbosity, CompareType, Occurrences, false)
```

<a id="sym-1198470"></a>

## FAutomationTestBase::AddExpectedMessagePlain

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1941 · function

```
void FAutomationTestBase::AddExpectedMessagePlain(FString ExpectedString,EAutomationExpectedMessageFlags::MatchType CompareType,int32 Occurrences)
```

AST · строки 1941–1947

```
1946 Вызывает AddExpectedMessagePlain(MoveTemp(ExpectedString), ELogVerbosity::All, CompareType, Occurrences)
```

<a id="sym-1198471"></a>

## FAutomationTestBase::GetExpectedMessages

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1949 · function

```
void FAutomationTestBase::GetExpectedMessages(TArray<FAutomationExpectedMessage> & OutInfo,ELogVerbosity::Type Verbosity) const
```

Передаёт управление GetExpectedMessages с аргументами OutInfo, false, Verbosity. Сам вызов записан как отдельная инструкция.

AST · строки 1949–1955

```
1954 Вызывает GetExpectedMessages(OutInfo, false, Verbosity)
```

<a id="sym-1198472"></a>

## FAutomationTestBase::GetExpectedMessages

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1957 · function

```
void FAutomationTestBase::GetExpectedMessages(TArray<FAutomationExpectedMessage> & OutInfo,bool IncludeSuppressed,ELogVerbosity::Type Verbosity) const
```

AST · строки 1957–1969

```
1962 Вызывает OutInfo.Reserve(ExpectedMessages.Num())
1963 Вызывает Algo::CopyIf(ExpectedMessages, OutInfo, [IncludeSuppressed, Verbosity](const FAutomationExpectedMessage& Message) { const bool bIsIncluded = (Message.ExpectedNumberOfOccurrences < 0) ? IncludeSuppressed : true; return bIsIncluded && FAutomationTestBase::LogCategoryMatchesSeverityInclusive(Message.Verbosity, Verbosity); })
1968 Вызывает OutInfo.Sort()
```

<a id="sym-1198473"></a>

## FAutomationTestBase::GetExpectedMessages::__anoncd314ca70802

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1964 · function

```
FAutomationTestBase::GetExpectedMessages::__anoncd314ca70802(const FAutomationExpectedMessage& Message)
```

Лямбда AST · строки 1964–1967

```
1963 Захват лямбды — [IncludeSuppressed, Verbosity]
1965 Объявляет — const bool bIsIncluded = (Message.ExpectedNumberOfOccurrences < 0) ? IncludeSuppressed : true;
1966 Возвращает bIsIncluded && FAutomationTestBase::LogCategoryMatchesSeverityInclusive(Message.Verbosity, Verbosity)
```

<a id="sym-1198474"></a>

## FAutomationTestBase::AddExpectedError

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1971 · function

```
void FAutomationTestBase::AddExpectedError(FString ExpectedErrorPattern,EAutomationExpectedErrorFlags::MatchType InCompareType,int32 Occurrences,bool IsRegex)
```

AST · строки 1971–1975

```
1974 Вызывает AddExpectedMessage(MoveTemp(ExpectedErrorPattern), ELogVerbosity::Warning, static_cast<EAutomationExpectedMessageFlags::MatchType>(InCompareType), Occurrences, IsRegex)
```

<a id="sym-1198475"></a>

## FAutomationTestBase::AddExpectedErrorPlain

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1977 · function

```
void FAutomationTestBase::AddExpectedErrorPlain(FString ExpectedString,EAutomationExpectedErrorFlags::MatchType CompareType,int32 Occurrences)
```

AST · строки 1977–1983

```
1982 Вызывает AddExpectedMessagePlain(MoveTemp(ExpectedString), ELogVerbosity::Warning, static_cast<EAutomationExpectedMessageFlags::MatchType>(CompareType), Occurrences)
```

<a id="sym-1198476"></a>

## FAutomationTestBase::ExtractAutomationTestFlags

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 1985 · function

```
EAutomationTestFlags FAutomationTestBase::ExtractAutomationTestFlags(FString InTagNotation)
```

AST · строки 1985–1998

```
1987 Объявляет — EAutomationTestFlags Result = EAutomationTestFlags::None;
1988 Объявляет — TArray<FString> OutputParts;
1989 Вызывает InTagNotation .Replace(TEXT("["), TEXT("")) .Replace(TEXT("]"), TEXT(";")) .ParseIntoArray(OutputParts, TEXT(";"), true)
1993 Перебор — for (const FString& Part : OutputParts)
1995   Обновляет Result операцией |= с EAutomationTestFlags_GetTestFlagsMap().FindRef(Part, EAutomationTestFlags::None)
1997 Возвращает Result
```

<a id="sym-1198477"></a>

## FAutomationTestBase::GenerateTestNames

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2000 · function

```
void FAutomationTestBase::GenerateTestNames(TArray<FAutomationTestInfo> & TestInfo) const
```

AST · строки 2000–2041

```
2003 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
2004 Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
2006 Объявляет — TArray<FString> BeautifiedNames;
2007 Объявляет — TArray<FString> ParameterNames;
2008 Вызывает GetTests(BeautifiedNames, ParameterNames)
2009 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
2011 Объявляет — FString BeautifiedTestName = GetBeautifiedTestName();
2013 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ParameterNames.Num(); ++ParameterIndex)
2015   Объявляет — FString CompleteBeautifiedNames = BeautifiedTestName;
2016   Объявляет — FString CompleteTestName = TestName;
2018   Если (ParameterNames[ParameterIndex].Len())
2020     Записывает в CompleteBeautifiedNames значение FString::Printf(TEXT("%s.%s"), *BeautifiedTestName, *BeautifiedNames[ParameterIndex])
2021     Записывает в CompleteTestName значение FString::Printf(TEXT("%s %s"), *TestName, *ParameterNames[ParameterIndex])
2025   Объявляет — FAutomationTestInfo NewTestInfo( CompleteBeautifiedNames, CompleteBeautifiedNames, CompleteTestName, GetTestFlags(), GetRequiredDeviceNum(), ParameterNames[ParameterIndex], GetTestSourceFileName(CompleteTestName), GetTestSourceFileLine(CompleteTestName), GetTestAssetPath(ParameterNames[ParameterIndex]), GetTestOpenCommand(ParameterNames[ParameterIndex]), Framework.GetTagsForAutomationTest(CompleteBeautifiedNames) );
2039   Вызывает TestInfo.Add( NewTestInfo )
```

<a id="sym-1198478"></a>

## FAutomationTestBase::LogCategoryMatchesSeverityInclusive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2043 · function

```
bool FAutomationTestBase::LogCategoryMatchesSeverityInclusive(ELogVerbosity::Type Actual,ELogVerbosity::Type MaximumVerbosity)
```

AST · строки 2043–2049

```
2048 Возвращает Actual == ELogVerbosity::All || MaximumVerbosity == ELogVerbosity::All || Actual <= MaximumVerbosity
```

<a id="sym-1198479"></a>

## FAutomationTestBase::LoadDefaultLogSettings

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2051 · function

```
void FAutomationTestBase::LoadDefaultLogSettings()
```

AST · строки 2051–2057

```
2053 Вызывает GConfig->GetBool(TEXT("/Script/AutomationController.AutomationControllerSettings"), TEXT("bSuppressLogErrors"), bSuppressLogErrors, GEngineIni)
2054 Вызывает GConfig->GetBool(TEXT("/Script/AutomationController.AutomationControllerSettings"), TEXT("bSuppressLogWarnings"), bSuppressLogWarnings, GEngineIni)
2055 Вызывает GConfig->GetBool(TEXT("/Script/AutomationController.AutomationControllerSettings"), TEXT("bElevateLogWarningsToErrors"), bElevateLogWarningsToErrors, GEngineIni)
2056 Вызывает GConfig->GetArray(TEXT("/Script/AutomationController.AutomationControllerSettings"), TEXT("SuppressedLogCategories"), SuppressedLogCategories, GEngineIni)
```

<a id="sym-1198480"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2061 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 2061–2069

```
2063 Если (Actual != Expected)
2065   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %d, but it was %d."), What, Expected, Actual), 1)
2066   Возвращает false
2068 Возвращает true
```

<a id="sym-1198481"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2071 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST с фрагментами · строки 2071–2079

```
2073 Если (Actual != Expected)
2075   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %" PRId64 ", but it was %" PRId64 "."), What, Expected, Actual), 1)
2076   Возвращает false
2078 Возвращает true
```

<a id="sym-1198482"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2081 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST с фрагментами · строки 2081–2089

```
2083 Если (Actual != Expected)
2085   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %" PRIuPTR ", but it was %" PRIuPTR "."), What, Expected, Actual), 1)
2086   Возвращает false
2088 Возвращает true
```

<a id="sym-1198483"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2091 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2091–2099

```
2093 Если (!FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2095   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %f, but it was %f and outside tolerance %f."), What, Expected, Actual, Tolerance), 1)
2096   Возвращает false
2098 Возвращает true
```

<a id="sym-1198484"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2101 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2101–2109

```
2103 Если (!FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2105   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %f, but it was %f and outside tolerance %f."), What, Expected, Actual, Tolerance), 1)
2106   Возвращает false
2108 Возвращает true
```

<a id="sym-1198485"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2111 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FVector Actual,const FVector Expected,float Tolerance)
```

AST · строки 2111–2119

```
2113 Если (!Expected.Equals(Actual, Tolerance))
2115   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s and outside tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance), 1)
2116   Возвращает false
2118 Возвращает true
```

<a id="sym-1198486"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2121 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FTransform Actual,const FTransform Expected,float Tolerance)
```

AST · строки 2121–2129

```
2123 Если (!Expected.Equals(Actual, Tolerance))
2125   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s and outside tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance), 1)
2126   Возвращает false
2128 Возвращает true
```

<a id="sym-1198487"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2131 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FRotator Actual,const FRotator Expected,float Tolerance)
```

AST · строки 2131–2139

```
2133 Если (!Expected.Equals(Actual, Tolerance))
2135   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s and outside tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance), 1)
2136   Возвращает false
2138 Возвращает true
```

<a id="sym-1198488"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2141 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FColor Actual,const FColor Expected)
```

AST · строки 2141–2149

```
2143 Если (Expected != Actual)
2145   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2146   Возвращает false
2148 Возвращает true
```

<a id="sym-1198489"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2151 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FLinearColor Actual,const FLinearColor Expected)
```

AST · строки 2151–2159

```
2153 Если (Expected != Actual)
2155   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2156   Возвращает false
2158 Возвращает true
```

<a id="sym-1198490"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2161 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 2161–2171

```
2163 Объявляет — bool bAreEqual = (Actual && Expected) ? (FCString::Stricmp(Actual, Expected) == 0) : (Actual == Expected);
2165 Если (!bAreEqual)
2167   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2170 Возвращает bAreEqual
```

<a id="sym-1198491"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2173 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 2173–2182

```
2175 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) != 0)
2177   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2178   Возвращает false
2181 Возвращает true
```

<a id="sym-1198492"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2184 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 2184–2193

```
2186 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) != 0)
2188   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2189   Возвращает false
2192 Возвращает true
```

<a id="sym-1198493"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2195 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FText Actual,const FText Expected)
```

AST · строки 2195–2204

```
2197 Если (!Actual.EqualToCaseIgnored(Expected))
2199   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2200   Возвращает false
2203 Возвращает true
```

<a id="sym-1198494"></a>

## FAutomationTestBase::TestEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2206 · function

```
bool FAutomationTestBase::TestEqual(const TCHAR * What,const FName Actual,const FName Expected)
```

AST · строки 2206–2215

```
2208 Если (!Actual.IsEqual(Expected))
2210   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2211   Возвращает false
2214 Возвращает true
```

<a id="sym-1198495"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2217 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 2217–2227

```
2219 Объявляет — bool bAreDifferent = (Actual && Expected) ? (FCString::Stricmp(Actual, Expected) != 0) : (Actual != Expected);
2221 Если (!bAreDifferent)
2223   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2226 Возвращает bAreDifferent
```

<a id="sym-1198496"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2229 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 2229–2238

```
2231 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) == 0)
2233   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2234   Возвращает false
2237 Возвращает true
```

<a id="sym-1198497"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2240 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 2240–2249

```
2242 Если (Actual.Compare(Expected, ESearchCase::IgnoreCase) == 0)
2244   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2245   Возвращает false
2248 Возвращает true
```

<a id="sym-1198498"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2251 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2251–2259

```
2253 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2255   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be unequal to %f, but it was %f and within tolerance %f."), What, Expected, Actual, Tolerance), 1)
2256   Возвращает false
2258 Возвращает true
```

<a id="sym-1198499"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2261 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2261–2269

```
2263 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2265   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be unequal to %f, but it was %f and within tolerance %f."), What, Expected, Actual, Tolerance), 1)
2266   Возвращает false
2268 Возвращает true
```

<a id="sym-1198500"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2271 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const FText Actual,const FText Expected)
```

AST · строки 2271–2280

```
2273 Если (Actual.EqualToCaseIgnored(Expected))
2275   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2276   Возвращает false
2279 Возвращает true
```

<a id="sym-1198501"></a>

## FAutomationTestBase::TestNotEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2282 · function

```
bool FAutomationTestBase::TestNotEqual(const TCHAR * What,const FName Actual,const FName Expected)
```

AST · строки 2282–2291

```
2284 Если (Actual.IsEqual(Expected))
2286   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *Expected.ToString(), *Actual.ToString()), 1)
2287   Возвращает false
2290 Возвращает true
```

<a id="sym-1198502"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2293 · function

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 2293–2303

```
2295 Объявляет — bool bAreEqual = (Actual && Expected) ? (FCString::Strcmp(Actual, Expected) == 0) : (Actual == Expected);
2297 Если (!bAreEqual)
2299   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2302 Возвращает bAreEqual
```

<a id="sym-1198503"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2305 · function

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 2305–2314

```
2307 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) != 0)
2309   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2310   Возвращает false
2313 Возвращает true
```

<a id="sym-1198504"></a>

## FAutomationTestBase::TestEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2316 · function

```
bool FAutomationTestBase::TestEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 2316–2325

```
2318 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) != 0)
2320   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2321   Возвращает false
2324 Возвращает true
```

<a id="sym-1198505"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2327 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,const TCHAR * Actual,const TCHAR * Expected)
```

AST · строки 2327–2337

```
2329 Объявляет — bool bAreDifferent = (Actual && Expected) ? (FCString::Strcmp(Actual, Expected) != 0) : (Actual != Expected);
2331 Если (!bAreDifferent)
2333   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2336 Возвращает bAreDifferent
```

<a id="sym-1198506"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2339 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,FStringView Actual,FStringView Expected)
```

AST · строки 2339–2348

```
2341 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) == 0)
2343   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2344   Возвращает false
2347 Возвращает true
```

<a id="sym-1198507"></a>

## FAutomationTestBase::TestNotEqualSensitive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2350 · function

```
bool FAutomationTestBase::TestNotEqualSensitive(const TCHAR * What,FUtf8StringView Actual,FUtf8StringView Expected)
```

AST · строки 2350–2359

```
2352 Если (Actual.Compare(Expected, ESearchCase::CaseSensitive) == 0)
2354   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to differ from %s, but it was %s."), What, *GetStringValueToDisplay(Expected), *GetStringValueToDisplay(Actual)), 1)
2355   Возвращает false
2358 Возвращает true
```

<a id="sym-1198508"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2361 · function

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2361–2364

```
2363 Возвращает TestEqual(What, Actual, Expected, Tolerance)
```

<a id="sym-1198509"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2366 · function

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2366–2369

```
2368 Возвращает TestEqual(What, Actual, Expected, Tolerance)
```

<a id="sym-1198510"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2371 · function

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FVector Actual,const FVector Expected,float Tolerance)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2371–2374

```
2373 Возвращает TestEqual(What, Actual, Expected, Tolerance)
```

<a id="sym-1198511"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2376 · function

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FTransform Actual,const FTransform Expected,float Tolerance)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2376–2379

```
2378 Возвращает TestEqual(What, Actual, Expected, Tolerance)
```

<a id="sym-1198512"></a>

## FAutomationTestBase::TestNearlyEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2381 · function

```
bool FAutomationTestBase::TestNearlyEqual(const TCHAR * What,const FRotator Actual,const FRotator Expected,float Tolerance)
```

Возвращает результат TestEqual с аргументами What, Actual, Expected, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2381–2384

```
2383 Возвращает TestEqual(What, Actual, Expected, Tolerance)
```

<a id="sym-1198513"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2386 · function

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 2386–2394

```
2388 Если (Actual < Expected)
2390   Возвращает true
2392 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %d, but it was %d."), What, Expected, Actual), 1)
2393 Возвращает false
```

<a id="sym-1198514"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2396 · function

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST с фрагментами · строки 2396–2404

```
2398 Если (Actual < Expected)
2400   Возвращает true
2402 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %" PRId64 ", but it was %" PRId64 "."), What, Expected, Actual), 1)
2403 Возвращает false
```

<a id="sym-1198515"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2406 · function

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 2406–2414

```
2408 Если (Actual > Expected)
2410   Возвращает true
2412 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %d, but it was %d."), What, Expected, Actual), 1)
2413 Возвращает false
```

<a id="sym-1198516"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2416 · function

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST с фрагментами · строки 2416–2424

```
2418 Если (Actual > Expected)
2420   Возвращает true
2422 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %" PRId64 ", but it was %" PRId64 "."), What, Expected, Actual), 1)
2423 Возвращает false
```

<a id="sym-1198517"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2426 · function

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 2426–2434

```
2428 Если (Actual <= Expected)
2430   Возвращает true
2432 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than or equal to %d, but it was %d."), What, Expected, Actual), 1)
2433 Возвращает false
```

<a id="sym-1198518"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2436 · function

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST с фрагментами · строки 2436–2444

```
2438 Если (Actual <= Expected)
2440   Возвращает true
2442 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than or equal to %" PRId64 ", but it was %" PRId64 "."), What, Expected, Actual), 1)
2443 Возвращает false
```

<a id="sym-1198519"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2446 · function

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const int32 Actual,const int32 Expected)
```

AST · строки 2446–2454

```
2448 Если (Actual >= Expected)
2450   Возвращает true
2452 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than or equal to %d, but it was %d."), What, Expected, Actual), 1)
2453 Возвращает false
```

<a id="sym-1198520"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2456 · function

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const int64 Actual,const int64 Expected)
```

AST с фрагментами · строки 2456–2464

```
2458 Если (Actual >= Expected)
2460   Возвращает true
2462 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than or equal to %" PRId64 ", but it was %" PRId64 "."), What, Expected, Actual), 1)
2463 Возвращает false
```

<a id="sym-1198521"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2466 · function

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST с фрагментами · строки 2466–2474

```
2468 Если (Actual < Expected)
2470   Возвращает true
2472 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %" PRIuPTR ", but it was %" PRIuPTR "."), What, Expected, Actual), 1)
2473 Возвращает false
```

<a id="sym-1198522"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2476 · function

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST с фрагментами · строки 2476–2484

```
2478 Если (Actual > Expected)
2480   Возвращает true
2482 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %" PRIuPTR ", but it was %" PRIuPTR "."), What, Expected, Actual), 1)
2483 Возвращает false
```

<a id="sym-1198523"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2486 · function

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST с фрагментами · строки 2486–2494

```
2488 Если (Actual <= Expected)
2490   Возвращает true
2492 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than or equal to %" PRIuPTR ", but it was %" PRIuPTR "."), What, Expected, Actual), 1)
2493 Возвращает false
```

<a id="sym-1198524"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2496 · function

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const SIZE_T Actual,const SIZE_T Expected)
```

AST с фрагментами · строки 2496–2504

```
2498 Если (Actual >= Expected)
2500   Возвращает true
2502 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than or equal to %" PRIuPTR ", but it was %" PRIuPTR "."), What, Expected, Actual), 1)
2503 Возвращает false
```

<a id="sym-1198525"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2506 · function

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2506–2519

```
2508 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2510   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %f, but it was %f and within equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2511   Возвращает false
2513 Если (Actual < Expected)
2515   Возвращает true
2517 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2518 Возвращает false
```

<a id="sym-1198526"></a>

## FAutomationTestBase::TestLessThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2521 · function

```
bool FAutomationTestBase::TestLessThan(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2521–2534

```
2523 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2525   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %f, but it was %f and within equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2526   Возвращает false
2528 Если (Actual < Expected)
2530   Возвращает true
2532 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2533 Возвращает false
```

<a id="sym-1198527"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2536 · function

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2536–2549

```
2538 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2540   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %f, but it was %f and within equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2541   Возвращает false
2543 Если (Actual > Expected)
2545   Возвращает true
2547 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2548 Возвращает false
```

<a id="sym-1198528"></a>

## FAutomationTestBase::TestGreaterThan

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2551 · function

```
bool FAutomationTestBase::TestGreaterThan(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2551–2564

```
2553 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2555   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %f, but it was %f and within equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2556   Возвращает false
2558 Если (Actual > Expected)
2560   Возвращает true
2562 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2563 Возвращает false
```

<a id="sym-1198529"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2566 · function

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2566–2578

```
2568 Если (Actual < Expected)
2570   Возвращает true
2572 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2574   Возвращает true
2576 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than or equal to %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2577 Возвращает false
```

<a id="sym-1198530"></a>

## FAutomationTestBase::TestLessEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2580 · function

```
bool FAutomationTestBase::TestLessEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2580–2592

```
2582 Если (Actual < Expected)
2584   Возвращает true
2586 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2588   Возвращает true
2590 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be less than or equal to %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2591 Возвращает false
```

<a id="sym-1198531"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2594 · function

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const float Actual,const float Expected,float Tolerance)
```

AST · строки 2594–2606

```
2596 Если (Actual > Expected)
2598   Возвращает true
2600 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2602   Возвращает true
2604 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than or equal to %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2605 Возвращает false
```

<a id="sym-1198532"></a>

## FAutomationTestBase::TestGreaterEqual

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2608 · function

```
bool FAutomationTestBase::TestGreaterEqual(const TCHAR * What,const double Actual,const double Expected,double Tolerance)
```

AST · строки 2608–2620

```
2610 Если (Actual > Expected)
2612   Возвращает true
2614 Если (FMath::IsNearlyEqual(Actual, Expected, Tolerance))
2616   Возвращает true
2618 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be greater than or equal to %f, but it was %f and outside equality tolerance %f."), What, Expected, Actual, Tolerance), 1)
2619 Возвращает false
```

<a id="sym-1198533"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2622 · function

```
bool FAutomationTestBase::TestBetweenExclusive(const TCHAR * What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

AST · строки 2622–2630

```
2624 Если (Actual > ExpectedLow && Actual < ExpectedHigh)
2626   Возвращает true
2628 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be between %d and %d exclusive, but it was %d."), What, ExpectedLow, ExpectedHigh, Actual), 1)
2629 Возвращает false
```

<a id="sym-1198534"></a>

## FAutomationTestBase::TestBetweenExclusive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2632 · function

```
bool FAutomationTestBase::TestBetweenExclusive(const TCHAR * What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

AST с фрагментами · строки 2632–2640

```
2634 Если (Actual > ExpectedLow && Actual < ExpectedHigh)
2636   Возвращает true
2638 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be between %" PRId64 " and %" PRId64 " exclusive, but it was %" PRId64 "."), What, ExpectedLow, ExpectedHigh, Actual), 1)
2639 Возвращает false
```

<a id="sym-1198535"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2642 · function

```
bool FAutomationTestBase::TestBetweenInclusive(const TCHAR * What,const int32 Actual,const int32 ExpectedLow,const int32 ExpectedHigh)
```

AST · строки 2642–2650

```
2644 Если (Actual >= ExpectedLow && Actual <= ExpectedHigh)
2646   Возвращает true
2648 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be between %d and %d inclusive, but it was %d."), What, ExpectedLow, ExpectedHigh, Actual), 1)
2649 Возвращает false
```

<a id="sym-1198536"></a>

## FAutomationTestBase::TestBetweenInclusive

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2652 · function

```
bool FAutomationTestBase::TestBetweenInclusive(const TCHAR * What,const int64 Actual,const int64 ExpectedLow,const int64 ExpectedHigh)
```

AST с фрагментами · строки 2652–2660

```
2654 Если (Actual >= ExpectedLow && Actual <= ExpectedHigh)
2656   Возвращает true
2658 Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be between %" PRId64 " and %" PRId64 " inclusive, but it was %" PRId64 "."), What, ExpectedLow, ExpectedHigh, Actual), 1)
2659 Возвращает false
```

<a id="sym-1198537"></a>

## FAutomationTestBase::TestFalse

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2662 · function

```
bool FAutomationTestBase::TestFalse(const TCHAR * What,bool Value)
```

AST · строки 2662–2670

```
2664 Если (Value)
2666   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be false."), What), 1)
2667   Возвращает false
2669 Возвращает true
```

<a id="sym-1198538"></a>

## FAutomationTestBase::TestTrue

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2672 · function

```
bool FAutomationTestBase::TestTrue(const TCHAR * What,bool Value)
```

AST · строки 2672–2680

```
2674 Если (!Value)
2676   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be true."), What), 1)
2677   Возвращает false
2679 Возвращает true
```

<a id="sym-1198539"></a>

## FAutomationTestBase::TestNull

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2682 · function

```
bool FAutomationTestBase::TestNull(const TCHAR * What,const void * Pointer)
```

AST · строки 2682–2690

```
2684 Если ( Pointer != nullptr )
2686   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be null."), What), 1)
2687   Возвращает false
2689 Возвращает true
```

<a id="sym-1198540"></a>

## FAutomationTestBase::IsExpectedMessage

Source/Runtime/Core/Private/Misc/AutomationTest.cpp, строка 2692 · function

```
bool FAutomationTestBase::IsExpectedMessage(const FString & Message,const ELogVerbosity::Type & Verbosity)
```

AST · строки 2692–2714

```
2696 Объявляет — UE::TReadScopeLock Lock(ActionCS);
2697 Перебор — for (FAutomationExpectedMessage& ExpectedMessage : ExpectedMessages)
2701   Объявляет — const ELogVerbosity::Type AdjustedMessageVerbosity = ExpectedMessage.Verbosity <= ELogVerbosity::Warning ? ELogVerbosity::Warning : ELogVerbosity::VeryVerbose;
2707   Если (LogCategoryMatchesSeverityInclusive(Verbosity, AdjustedMessageVerbosity) && ExpectedMessage.Matches(Message))
2709     Возвращает true
2713 Возвращает false
```

<a id="sym-1198541"></a>

## AxisDisplayInfo::GetAxisDisplayCoordinateSystem

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 11 · function

```
EAxisList::Type AxisDisplayInfo::GetAxisDisplayCoordinateSystem()
```

AST · строки 11–20

```
13 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
15   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
16   Возвращает DisplayInfo.GetAxisDisplayCoordinateSystem()
19 Возвращает EAxisList::XYZ
```

<a id="sym-1198542"></a>

## AxisDisplayInfo::GetAxisDisplayName

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 22 · function

```
FText AxisDisplayInfo::GetAxisDisplayName(EAxisList::Type Axis)
```

AST · строки 22–46

```
24 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
26   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
27   Возвращает DisplayInfo.GetAxisDisplayName(Axis)
30 Если (Axis == EAxisList::X || Axis == EAxisList::Forward)
32   Возвращает LOCTEXT("XDisplayName", "X")
34 Иначе
34   Если (Axis == EAxisList::Y || Axis == EAxisList::Left)
36     Возвращает LOCTEXT("YDisplayName", "Y")
38   Иначе
38     Если (Axis == EAxisList::Z || Axis == EAxisList::Up)
40       Возвращает LOCTEXT("ZDisplayName", "Z")
43 Вызывает ensureMsgf(false, TEXT("Unsupported Axis: %d"), Axis)
45 Возвращает LOCTEXT("UnsupportedDisplayName", "Unsupported")
```

<a id="sym-1198543"></a>

## AxisDisplayInfo::GetAxisDisplayNameShort

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 48 · function

```
FText AxisDisplayInfo::GetAxisDisplayNameShort(EAxisList::Type Axis)
```

AST · строки 48–84

```
50 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
52   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
53   Возвращает DisplayInfo.GetAxisDisplayNameShort(Axis)
56 Если (Axis == EAxisList::X)
58   Возвращает LOCTEXT("XDisplayNameShort", "X")
60 Иначе
60   Если (Axis == EAxisList::Y)
62     Возвращает LOCTEXT("YDisplayNameShort", "Y")
64   Иначе
64     Если (Axis == EAxisList::Z)
66       Возвращает LOCTEXT("ZDisplayNameShort", "Z")
68     Иначе
68       Если (Axis == EAxisList::Forward)
70         Возвращает LOCTEXT("ForwardDisplayNameShort", "Forward")
72       Иначе
72         Если (Axis == EAxisList::Left)
74           Возвращает LOCTEXT("LeftDisplayNameShort", "Left")
76         Иначе
76           Если (Axis == EAxisList::Up)
78             Возвращает LOCTEXT("UpDisplayNameShort", "Up")
81 Вызывает ensureMsgf(false, TEXT("Unsupported Axis: %d"), Axis)
83 Возвращает LOCTEXT("UnsupportedGetAxisDisplayNameShort", "?")
```

<a id="sym-1198544"></a>

## AxisDisplayInfo::GetAxisToolTip

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 86 · function

```
FText AxisDisplayInfo::GetAxisToolTip(EAxisList::Type Axis)
```

AST · строки 86–94

```
88 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
90   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
91   Возвращает DisplayInfo.GetAxisToolTip(Axis)
93 Возвращает LOCTEXT("UnsupportedDisplayName", "Unsupported")
```

<a id="sym-1198545"></a>

## AxisDisplayInfo::GetAxisColor

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 96 · function

```
FLinearColor AxisDisplayInfo::GetAxisColor(EAxisList::Type Axis)
```

AST · строки 96–120

```
98 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
100   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
101   Возвращает DisplayInfo.GetAxisColor(Axis)
104 Если (Axis == EAxisList::X || Axis == EAxisList::Forward)
106   Возвращает FLinearColor(0.594f, 0.0197f, 0.0f)
108 Иначе
108   Если (Axis == EAxisList::Y || Axis == EAxisList::Left)
110     Возвращает FLinearColor(0.1349f, 0.3959f, 0.0f)
112   Иначе
112     Если (Axis == EAxisList::Z || Axis == EAxisList::Up)
114       Возвращает FLinearColor(0.0251f, 0.207f, 0.85f)
117 Вызывает ensureMsgf(false, TEXT("Unsupported Axis: %d"), Axis)
119 Возвращает FLinearColor::Black
```

<a id="sym-1198546"></a>

## AxisDisplayInfo::UseForwardRightUpDisplayNames

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 122 · function

```
bool AxisDisplayInfo::UseForwardRightUpDisplayNames()
```

AST · строки 122–131

```
124 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
126   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
127   Возвращает DisplayInfo.UseForwardRightUpDisplayNames()
130 Возвращает false
```

<a id="sym-1198547"></a>

## AxisDisplayInfo::GetRotationAxisNameShort

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 133 · function

```
FText AxisDisplayInfo::GetRotationAxisNameShort(EAxisList::Type Axis)
```

AST · строки 133–169

```
135 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
137   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
138   Возвращает DisplayInfo.GetRotationAxisNameShort(Axis)
141 Если (Axis == EAxisList::X)
143   Возвращает LOCTEXT("Roll_ToolTipTextFormat", "Roll")
145 Иначе
145   Если (Axis == EAxisList::Y)
147     Возвращает LOCTEXT("Pitch_ToolTipTextFormat", "Pitch")
149   Иначе
149     Если (Axis == EAxisList::Z)
151       Возвращает LOCTEXT("Yaw_ToolTipTextFormat", "Yaw")
153     Иначе
153       Если (Axis == EAxisList::Forward)
155         Возвращает LOCTEXT("Forward_ToolTipTextFormat", "Forward")
157       Иначе
157         Если (Axis == EAxisList::Left)
159           Возвращает LOCTEXT("Left_ToolTipTextFormat", "Left")
161         Иначе
161           Если (Axis == EAxisList::Up)
163             Возвращает LOCTEXT("Up_ToolTipTextFormat", "Up")
166 Вызывает ensureMsgf(false, TEXT("Unsupported Axis: %d"), Axis)
168 Возвращает LOCTEXT("UnsupportedRotationAxisNameShort", "?")
```

<a id="sym-1198548"></a>

## AxisDisplayInfo::GetRotationAxisToolTip

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 171 · function

```
FText AxisDisplayInfo::GetRotationAxisToolTip(EAxisList::Type Axis)
```

AST · строки 171–179

```
173 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
175   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
176   Возвращает DisplayInfo.GetRotationAxisToolTip(Axis)
178 Возвращает LOCTEXT("UnsupportedRotationAxisToolTip", "?")
```

<a id="sym-1198549"></a>

## AxisDisplayInfo::GetTransformAxisSwizzle

Source/Runtime/Core/Private/Misc/AxisDisplayInfo.cpp, строка 181 · function

```
FIntVector4 AxisDisplayInfo::GetTransformAxisSwizzle()
```

AST · строки 181–190

```
183 Если (IModularFeatures::Get().IsModularFeatureAvailable(IAxisDisplayInfo::GetModularFeatureName()))
185   Объявляет — IAxisDisplayInfo& DisplayInfo = IModularFeatures::Get().GetModularFeature<IAxisDisplayInfo>(IAxisDisplayInfo::GetModularFeatureName());
186   Возвращает DisplayInfo.DefaultAxisComponentDisplaySwizzle()
189 Возвращает FIntVector4(0, 1, 2, 3)
```

<a id="sym-1198550"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 53 · function

```
FString FBase64::Encode(const FString & Source,EBase64Mode Mode)
```

AST · строки 53–57

```
55 Объявляет — auto Conv = StrCast<UTF8CHAR>(*Source, Source.Len());
56 Возвращает Encode((uint8*)Conv.Get(), Conv.Length(), Mode)
```

<a id="sym-1198551"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 59 · function

```
FString FBase64::Encode(const TArray<uint8> & Source,EBase64Mode Mode)
```

AST · строки 59–62

```
61 Возвращает Encode((uint8*)Source.GetData(), Source.Num(), Mode)
```

<a id="sym-1198552"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 64 · function

```
FString FBase64::Encode(const uint8 * Source,uint32 Length,EBase64Mode Mode)
```

AST · строки 64–75

```
66 Объявляет — uint32 ExpectedLength = GetEncodedDataSize(Length);
68 Объявляет — FString OutBuffer;
70 Объявляет — TArray<TCHAR, FString::AllocatorType>& OutCharArray = OutBuffer.GetCharArray();
71 Вызывает OutCharArray.SetNum(ExpectedLength + 1)
72 Вызывает Encode(Source, Length, OutCharArray.GetData(), Mode)
74 Возвращает OutBuffer
```

<a id="sym-1198553"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 77 · function

```
uint32 FBase64::Encode(const uint8 * Source,uint32 Length,CharType * Dest,EBase64Mode Mode)
```

AST · строки 77–160

```
79 Вызывает check(Mode == EBase64Mode::Standard || Mode == EBase64Mode::UrlSafe)
81 Объявляет — const uint8* const EncodingAlphabet = (Mode == EBase64Mode::UrlSafe ? GBase64UrlSafeEncodingAlphabet : GBase64EncodingAlphabet);
83 Объявляет — const uint32 PaddingLength = Length % 3;
84 Объявляет — const uint32 ExpectedLength = GetEncodedDataSize(Length);
85 Объявляет — CharType* EncodedBytes = Dest + ExpectedLength;
88 Записывает в *EncodedBytes значение CHARTEXT(CharType, '\0')
90 Если (Length == 0)
92   Возвращает 0
95 Объявляет — const uint8* ReversedSource = Source + Length;
98 Если (PaddingLength > 0)
100   Обновляет EncodedBytes операцией -= с 4
102   Объявляет — uint8 A = 0;
103   Объявляет — uint8 B = 0;
104   Объявляет — uint8 C = 0;
106   Если (PaddingLength == 2)
108     Записывает в B значение *--ReversedSource
110   Записывает в A значение *--ReversedSource
112   Объявляет — uint32 ByteTriplet = A << 16 | B << 8 | C;
114   Записывает в EncodedBytes[3] значение CHARTEXT(CharType, '=')
115   Обновляет ByteTriplet операцией >>= с 6
117   Если (PaddingLength == 1)
119     Записывает в EncodedBytes[2] значение CHARTEXT(CharType, '=')
121   Иначе
123     Записывает в EncodedBytes[2] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
126   Обновляет ByteTriplet операцией >>= с 6
127   Записывает в EncodedBytes[1] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
128   Обновляет ByteTriplet операцией >>= с 6
129   Записывает в EncodedBytes[0] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
132 Обновляет Length операцией -= с PaddingLength
135 Цикл с условием — while (Length > 0)
137   Обновляет EncodedBytes операцией -= с 4
139   Объявляет — uint8 C = *--ReversedSource;
140   Объявляет — uint8 B = *--ReversedSource;
141   Объявляет — uint8 A = *--ReversedSource;
142   Обновляет Length операцией -= с 3
145   Объявляет — uint32 ByteTriplet = A << 16 | B << 8 | C;
148   Записывает в EncodedBytes[3] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
149   Обновляет ByteTriplet операцией >>= с 6
150   Записывает в EncodedBytes[2] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
151   Обновляет ByteTriplet операцией >>= с 6
152   Записывает в EncodedBytes[1] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
153   Обновляет ByteTriplet операцией >>= с 6
154   Записывает в EncodedBytes[0] значение (CharType)EncodingAlphabet[ByteTriplet & 0x3F]
157 Вызывает verify(EncodedBytes == Dest)
159 Возвращает ExpectedLength
```

<a id="sym-1198554"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 162 · prototype

```
uint32 FBase64::Encode(const uint8 * Source,uint32 Length,ANSICHAR * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 712](symbols-1203.md#sym-1202615)

<a id="sym-1198555"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 163 · prototype

```
uint32 FBase64::Encode(const uint8 * Source,uint32 Length,WIDECHAR * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 712](symbols-1203.md#sym-1202615)

<a id="sym-1198556"></a>

## FBase64::Encode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 164 · prototype

```
uint32 FBase64::Encode(const uint8 * Source,uint32 Length,UTF8CHAR * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 712](symbols-1203.md#sym-1202615)

<a id="sym-1198557"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 166 · function

```
bool FBase64::Decode(const FString & Source,FString & OutDest,EBase64Mode Mode)
```

AST · строки 166–178

```
168 Объявляет — uint32 ExpectedLength = GetDecodedDataSize(Source);
170 Объявляет — TArray<UTF8CHAR> TempDest;
171 Вызывает TempDest.AddUninitialized(ExpectedLength)
172 Если (!Decode(*Source, Source.Len(), (uint8*)TempDest.GetData(), Mode))
174   Возвращает false
176 Записывает в OutDest значение FString::ConstructFromPtrSize(TempDest.GetData(), ExpectedLength)
177 Возвращает true
```

<a id="sym-1198558"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 180 · function

```
bool FBase64::Decode(const FString & Source,TArray<uint8> & OutDest,EBase64Mode Mode)
```

AST · строки 180–184

```
182 Вызывает OutDest.SetNum(GetDecodedDataSize(Source))
183 Возвращает Decode(*Source, Source.Len(), OutDest.GetData(), Mode)
```

<a id="sym-1198559"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 187 · function

```
bool FBase64::Decode(const CharType * Source,uint32 Length,uint8 * Dest,EBase64Mode Mode)
```

AST · строки 187–270

```
189 Вызывает check(Mode == EBase64Mode::Standard || Mode == EBase64Mode::UrlSafe)
192 Цикл с условием — while (Length > 0 && Source[Length - 1] == '=')
194   Операция — Length--
198 Если ((Length & 3) == 1)
200   Возвращает false
203 Объявляет — const uint8* const DecodingAlphabet = (Mode == EBase64Mode::UrlSafe ? GBase64UrlSafeDecodingAlphabet : GBase64DecodingAlphabet);
206 Цикл — for (; Length >= 4; Length -= 4)
209   Объявляет — uint32 OriginalTriplet = 0;
210   Цикл — for (int32 Index = 0; Index < 4; Index++)
212     Объявляет — uint32 SourceChar = (uint32)*Source++;
213     Если (SourceChar >= 128)
215       Возвращает false
217     Объявляет — uint8 DecodedValue = DecodingAlphabet[SourceChar];
218     Если (DecodedValue == 0xFF)
220       Возвращает false
222     Записывает в OriginalTriplet значение (OriginalTriplet << 6) | DecodedValue
226   Записывает в Dest[2] значение OriginalTriplet & 0xFF
227   Обновляет OriginalTriplet операцией >>= с 8
228   Записывает в Dest[1] значение OriginalTriplet & 0xFF
229   Обновляет OriginalTriplet операцией >>= с 8
230   Записывает в Dest[0] значение OriginalTriplet & 0xFF
233   Обновляет Dest операцией += с 3
237 Если (Length > 0)
240   Объявляет — uint32 OriginalTriplet = 0;
241   Цикл — for (uint32 Index = 0; Index < Length; Index++)
243     Объявляет — uint32 SourceChar = (uint32)*Source++;
244     Если (SourceChar >= 128)
246       Возвращает false
248     Объявляет — uint8 DecodedValue = DecodingAlphabet[SourceChar];
249     Если (DecodedValue == 0xFF)
251       Возвращает false
253     Записывает в OriginalTriplet значение (OriginalTriplet << 6) | DecodedValue
255   Цикл — for (int32 Index = Length; Index < 4; Index++)
257     Записывает в OriginalTriplet значение (OriginalTriplet << 6)
261   Обновляет OriginalTriplet операцией >>= с 8
262   Если (Length >= 3)
264     Записывает в Dest[1] значение OriginalTriplet & 0xFF
266   Обновляет OriginalTriplet операцией >>= с 8
267   Записывает в Dest[0] значение OriginalTriplet & 0xFF
269 Возвращает true
```

<a id="sym-1198560"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 272 · prototype

```
bool FBase64::Decode(const ANSICHAR * Source,uint32 Length,uint8 * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1226.md#sym-1225944) · [строка 205](symbols-1226.md#sym-1225945)

<a id="sym-1198561"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 273 · prototype

```
bool FBase64::Decode(const WIDECHAR * Source,uint32 Length,uint8 * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1226.md#sym-1225944) · [строка 205](symbols-1226.md#sym-1225945)

<a id="sym-1198562"></a>

## FBase64::Decode

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 274 · prototype

```
bool FBase64::Decode(const UTF8CHAR * Source,uint32 Length,uint8 * Dest,EBase64Mode Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1226.md#sym-1225944) · [строка 205](symbols-1226.md#sym-1225945)

<a id="sym-1198563"></a>

## FBase64::GetDecodedDataSize

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 276 · function

```
uint32 FBase64::GetDecodedDataSize(const FString & Source)
```

AST · строки 276–279

```
278 Возвращает GetDecodedDataSize(*Source, Source.Len())
```

<a id="sym-1198564"></a>

## FBase64::GetDecodedDataSize

Source/Runtime/Core/Private/Misc/Base64.cpp, строка 281 · function

```
uint32 FBase64::GetDecodedDataSize(const CharType * Source,uint32 Length)
```

AST · строки 281–304

```
283 Объявляет — uint32 NumBytes = 0;
284 Если (Length > 0)
287   Цикл с условием — while (Length > 0 && Source[Length - 1] == '=')
289     Операция — Length--
293   Обновляет NumBytes операцией += с (Length / 4) * 3
294   Если ((Length & 3) == 3)
296     Обновляет NumBytes операцией += с 2
298   Если ((Length & 3) == 2)
300     Операция — NumBytes++
303 Возвращает NumBytes
```

<a id="sym-1198565"></a>

## FBufferedOutputDevice::FBufferedOutputDevice

Source/Runtime/Core/Private/Misc/BufferedOutputDevice.cpp, строка 8 · prototype

```
FBufferedOutputDevice::FBufferedOutputDevice()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1198566"></a>

## FBufferedOutputDevice::~FBufferedOutputDevice

Source/Runtime/Core/Private/Misc/BufferedOutputDevice.cpp, строка 9 · prototype

```
FBufferedOutputDevice::~FBufferedOutputDevice()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1198567"></a>

## FBufferedOutputDevice::Serialize

Source/Runtime/Core/Private/Misc/BufferedOutputDevice.cpp, строка 11 · function

```
void FBufferedOutputDevice::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 11–20

```
13 Если (Verbosity > FilterLevel)
15   Завершает вызов без значения
18 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
19 Вызывает BufferedLines.Emplace(InData, Category, Verbosity)
```

<a id="sym-1198568"></a>

## FBufferedOutputDevice::GetContents

Source/Runtime/Core/Private/Misc/BufferedOutputDevice.cpp, строка 22 · function

```
void FBufferedOutputDevice::GetContents(TArray<FBufferedLine> & DestBuffer)
```

AST · строки 22–26

```
24 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
25 Записывает в DestBuffer значение MoveTemp(BufferedLines)
```

<a id="sym-1198569"></a>

## FBufferedOutputDevice::RedirectTo

Source/Runtime/Core/Private/Misc/BufferedOutputDevice.cpp, строка 28 · function

```
void FBufferedOutputDevice::RedirectTo(FOutputDevice & Ar)
```

AST · строки 28–35

```
30 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
31 Перебор — for (const FBufferedLine& BufferedLine : BufferedLines)
33   Вызывает Ar.Serialize(BufferedLine.Data.Get(), BufferedLine.Verbosity, BufferedLine.Category)
```

<a id="sym-1198570"></a>

## FToBoolHelper::FromCStringAnsi

Source/Runtime/Core/Private/Misc/CString.cpp, строка 114 · function

```
bool FToBoolHelper::FromCStringAnsi(const ANSICHAR * String)
```

AST · строки 114–121

```
116 Ветка препроцессора — #if PLATFORM_TCHAR_IS_UTF8CHAR
117   Возвращает FToBoolHelper::FromCStringUtf8( StringCast<UTF8CHAR>(String).Get() )
118   Ветка препроцессора — #else
119     Возвращает FToBoolHelper::FromCStringWide( StringCast<WIDECHAR>(String).Get() )
```

<a id="sym-1198571"></a>

## FToBoolHelper::FromCStringWide

Source/Runtime/Core/Private/Misc/CString.cpp, строка 123 · function

```
bool FToBoolHelper::FromCStringWide(const WIDECHAR * String)
```

AST · строки 123–153

```
125 Ветка препроцессора — #if PLATFORM_TCHAR_IS_UTF8CHAR
126   Возвращает FToBoolHelper::FromCStringUtf8( StringCast<UTF8CHAR>(String).Get() )
127   Ветка препроцессора — #else
128     Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
130     Если ( FCStringWide::Stricmp(String, TEXT("True"))==0 || FCStringWide::Stricmp(String, TEXT("Yes"))==0 || FCStringWide::Stricmp(String, TEXT("On"))==0 || FCStringWide::Stricmp(String, *(CoreTexts.True.ToString()))==0 || FCStringWide::Stricmp(String, *(CoreTexts.Yes.ToString()))==0)
137       Возвращает true
139     Иначе
139       Если ( FCStringWide::Stricmp(String, TEXT("False"))==0 || FCStringWide::Stricmp(String, TEXT("No"))==0 || FCStringWide::Stricmp(String, TEXT("Off"))==0 || FCStringWide::Stricmp(String, *(CoreTexts.False.ToString()))==0 || FCStringWide::Stricmp(String, *(CoreTexts.No.ToString()))==0)
146         Возвращает false
148       Иначе
150         Возвращает FCStringWide::Atoi(String) ? true : false
```

<a id="sym-1198572"></a>

## FToBoolHelper::FromCStringUtf8

Source/Runtime/Core/Private/Misc/CString.cpp, строка 155 · function

```
bool FToBoolHelper::FromCStringUtf8(const UTF8CHAR * String)
```

AST · строки 155–185

```
157 Ветка препроцессора — #if PLATFORM_TCHAR_IS_UTF8CHAR
158   Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
160   Если ( FCStringUtf8::Stricmp(String, TEXT("True"))==0 || FCStringUtf8::Stricmp(String, TEXT("Yes"))==0 || FCStringUtf8::Stricmp(String, TEXT("On"))==0 || FCStringUtf8::Stricmp(String, *(CoreTexts.True.ToString()))==0 || FCStringUtf8::Stricmp(String, *(CoreTexts.Yes.ToString()))==0)
167     Возвращает true
169   Иначе
169     Если ( FCStringUtf8::Stricmp(String, TEXT("False"))==0 || FCStringUtf8::Stricmp(String, TEXT("No"))==0 || FCStringUtf8::Stricmp(String, TEXT("Off"))==0 || FCStringUtf8::Stricmp(String, *(CoreTexts.False.ToString()))==0 || FCStringUtf8::Stricmp(String, *(CoreTexts.No.ToString()))==0)
176       Возвращает false
178     Иначе
180       Возвращает FCStringUtf8::Atoi(String) ? true : false
182   Ветка препроцессора — #else
183     Возвращает FToBoolHelper::FromCStringWide( StringCast<WIDECHAR>(String).Get() )
```

<a id="sym-1198573"></a>

## UE::Core::Private::Strlen32

Source/Runtime/Core/Private/Misc/CString.cpp, строка 187 · function

```
int32 UE::Core::Private::Strlen32(const UTF32CHAR * String)
```

Границы Ctags · строки 187–196

```
189 Объявляет — int32 Result = 0;
190 Цикл с условием — while (*String)
192   Операция — ++Result
193   Операция — ++String
195 Возвращает Result
```

<a id="sym-1198574"></a>

## FCStringGetVarArgsTestBase::FCStringGetVarArgsTestBase

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 18 · function

```
FCStringGetVarArgsTestBase::FCStringGetVarArgsTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 18–21

```
19 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
20 Пустое тело функции.
```

<a id="sym-1198575"></a>

## FCStringGetVarArgsTestBase::DoTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 24 · function

```
void FCStringGetVarArgsTestBase::DoTest(const TCHAR * ExpectedOutput,const TCHAR * Format,...)
```

AST · строки 24–44

```
26 Объявляет — constexpr SIZE_T OutputBufferCharacterCount = 512;
27 Объявляет — TCHAR OutputBuffer[OutputBufferCharacterCount];
28 Объявляет — va_list ArgPtr;
29 Вызывает va_start(ArgPtr, Format)
30 Объявляет — const int32 Result = FCString::GetVarArgs(OutputBuffer, OutputBufferCharacterCount, Format, ArgPtr);
31 Вызывает va_end(ArgPtr)
33 Если (Result < 0)
35   Вызывает this->AddError(FString::Printf(TEXT("'%s' could not be parsed."), Format))
36   Завершает вызов без значения
39 Если (FCString::Strcmp(OutputBuffer, ExpectedOutput) != 0)
41   Вызывает this->AddError(FString::Printf(TEXT("'%s' resulted in '%s', expected '%s'."), Format, OutputBuffer, ExpectedOutput))
42   Завершает вызов без значения
```

<a id="sym-1198576"></a>

## FCStringGetVarArgsTest::RunTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 48 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FCStringGetVarArgsTest,FCStringGetVarArgsTestBase,"System.Core.Misc.CString.GetVarArgs",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCStringGetVarArgsTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 48–80

```
50 Вызывает DoTest(TEXT("SIZE_T_FMT |18446744073709551615|"), TEXT("SIZE_T_FMT |%" SIZE_T_FMT "|"), SIZE_T(MAX_uint64))
51 Вызывает DoTest(TEXT("SIZE_T_x_FMT |ffffffffffffffff|"), TEXT("SIZE_T_x_FMT |%" SIZE_T_x_FMT "|"), UPTRINT(MAX_uint64))
52 Вызывает DoTest(TEXT("SIZE_T_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("SIZE_T_X_FMT |%" SIZE_T_X_FMT "|"), UPTRINT(MAX_uint64))
54 Вызывает DoTest(TEXT("SSIZE_T_FMT |-9223372036854775808|"), TEXT("SSIZE_T_FMT |%" SSIZE_T_FMT "|"), SSIZE_T(MIN_int64))
55 Вызывает DoTest(TEXT("SSIZE_T_x_FMT |ffffffffffffffff|"), TEXT("SSIZE_T_x_FMT |%" SSIZE_T_x_FMT "|"), SSIZE_T(-1))
56 Вызывает DoTest(TEXT("SSIZE_T_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("SSIZE_T_X_FMT |%" SSIZE_T_X_FMT "|"), SSIZE_T(-1))
58 Вызывает DoTest(TEXT("PTRINT_FMT |-9223372036854775808|"), TEXT("PTRINT_FMT |%" PTRINT_FMT "|"), PTRINT(MIN_int64))
59 Вызывает DoTest(TEXT("PTRINT_x_FMT |ffffffffffffffff|"), TEXT("PTRINT_x_FMT |%" PTRINT_x_FMT "|"), PTRINT(-1))
60 Вызывает DoTest(TEXT("PTRINT_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("PTRINT_X_FMT |%" PTRINT_X_FMT "|"), PTRINT(-1))
62 Вызывает DoTest(TEXT("UPTRINT_FMT |18446744073709551615|"), TEXT("UPTRINT_FMT |%" UPTRINT_FMT "|"), UPTRINT(MAX_uint64))
63 Вызывает DoTest(TEXT("UPTRINT_x_FMT |ffffffffffffffff|"), TEXT("UPTRINT_x_FMT |%" UPTRINT_x_FMT "|"), UPTRINT(MAX_uint64))
64 Вызывает DoTest(TEXT("UPTRINT_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("UPTRINT_X_FMT |%" UPTRINT_X_FMT "|"), UPTRINT(MAX_uint64))
66 Вызывает DoTest(TEXT("INT64_FMT |-9223372036854775808|"), TEXT("INT64_FMT |%" INT64_FMT "|"), MIN_int64)
67 Вызывает DoTest(TEXT("INT64_x_FMT |ffffffffffffffff|"), TEXT("INT64_x_FMT |%" INT64_x_FMT "|"), int64(-1))
68 Вызывает DoTest(TEXT("INT64_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("INT64_X_FMT |%" INT64_X_FMT "|"), int64(-1))
70 Вызывает DoTest(TEXT("UINT64_FMT |18446744073709551615|"), TEXT("UINT64_FMT |%" UINT64_FMT "|"), MAX_uint64)
71 Вызывает DoTest(TEXT("UINT64_x_FMT |ffffffffffffffff|"), TEXT("UINT64_x_FMT |%" UINT64_x_FMT "|"), MAX_uint64)
72 Вызывает DoTest(TEXT("UINT64_X_FMT |FFFFFFFFFFFFFFFF|"), TEXT("UINT64_X_FMT |%" UINT64_X_FMT "|"), MAX_uint64)
74 Вызывает DoTest(TEXT("|LEFT                |               RIGHT|     33.33|66.67     |"), TEXT("|%-20s|%20s|%10.2f|%-10.2f|"), TEXT("LEFT"), TEXT("RIGHT"), 33.333333, 66.666666)
76 Вызывает DoTest(TEXT("Percents|%%%3|"), TEXT("Percents|%%%%%%%d|"), 3)
78 Вызывает DoTest(TEXT("Integer arguments|12345|54321|123ABC|f|99|"), TEXT("Integer arguments|%d|%i|%X|%x|%u|"), 12345, 54321, 0x123AbC, 15, 99)
79 Возвращает true
```

<a id="sym-1198577"></a>

## FCStringStrstrTest::RunTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCStringStrstrTest,"System.Core.Misc.CString.Strstr",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCStringStrstrTest::RunTest(const FString & Parameters)
```

AST · строки 83–125

```
85 Объявляет — auto RunTest = [this](const TCHAR* Search, const TCHAR* Find, int32 ExpectedSensitiveIndex, int32 ExpectedInsensitiveIndex) { const TCHAR* ExpectedSensitive = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (Search + ExpectedSensitiveIndex); const TCHAR* ExpectedInsensitive = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (Search + ExpectedInsensitiveIndex); if (FCString::Strstr(Search, Find) != ExpectedSensitive) { AddError(FString::Printf(TEXT("Strstr(\"%s\", \"%s\") did not equal index \"%d\"."), Search, Find, ExpectedSensitiveIndex)); } if (FCString::Stristr(Search, Find) != ExpectedInsensitive) { AddError(FString::Printf(TEXT("Stristr(\"%s\", \"%s\") did not equal index \"%d\"."), Search, Find, ExpectedInsensitiveIndex)); } };
102 Объявляет — const TCHAR* ABACADAB = TEXT("ABACADAB");
104 Вызывает RunTest(ABACADAB, TEXT("A"), 0, 0)
105 Вызывает RunTest(ABACADAB, TEXT("a"), INDEX_NONE, 0)
106 Вызывает RunTest(ABACADAB, TEXT("BAC"), 1, 1)
107 Вызывает RunTest(ABACADAB, TEXT("BaC"), INDEX_NONE, 1)
108 Вызывает RunTest(ABACADAB, TEXT("BAC"), 1, 1)
109 Вызывает RunTest(ABACADAB, TEXT("BaC"), INDEX_NONE, 1)
110 Вызывает RunTest(ABACADAB, TEXT("DAB"), 5, 5)
111 Вызывает RunTest(ABACADAB, TEXT("dab"), INDEX_NONE, 5)
112 Вызывает RunTest(ABACADAB, ABACADAB, 0, 0)
113 Вызывает RunTest(ABACADAB, TEXT("abacadab"), INDEX_NONE, 0)
114 Вызывает RunTest(ABACADAB, TEXT("F"), INDEX_NONE, INDEX_NONE)
115 Вызывает RunTest(ABACADAB, TEXT("DABZ"), INDEX_NONE, INDEX_NONE)
116 Вызывает RunTest(ABACADAB, TEXT("ABACADABA"), INDEX_NONE, INDEX_NONE)
117 Вызывает RunTest(ABACADAB, TEXT("NoMatchLongerString"), INDEX_NONE, INDEX_NONE)
118 Вызывает RunTest(TEXT(""), TEXT("FindText"), INDEX_NONE, INDEX_NONE)
119 Вызывает RunTest(TEXT(""), TEXT(""), 0, 0)
120 Вызывает RunTest(ABACADAB, TEXT(""), 0, 0)
124 Возвращает true
```

<a id="sym-1198578"></a>

## FCStringStrstrTest::RunTest::__anon62796c200102

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 86 · function

```
FCStringStrstrTest::RunTest::__anon62796c200102(const TCHAR* Search, const TCHAR* Find, int32 ExpectedSensitiveIndex, int32 ExpectedInsensitiveIndex)
```

Лямбда AST · строки 86–101

```
85 Захват лямбды — [this]
87 Объявляет — const TCHAR* ExpectedSensitive = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (Search + ExpectedSensitiveIndex);
89 Объявляет — const TCHAR* ExpectedInsensitive = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (Search + ExpectedInsensitiveIndex);
91 Если (FCString::Strstr(Search, Find) != ExpectedSensitive)
93   Вызывает AddError(FString::Printf(TEXT("Strstr(\"%s\", \"%s\") did not equal index \"%d\"."), Search, Find, ExpectedSensitiveIndex))
96 Если (FCString::Stristr(Search, Find) != ExpectedInsensitive)
98   Вызывает AddError(FString::Printf(TEXT("Stristr(\"%s\", \"%s\") did not equal index \"%d\"."), Search, Find, ExpectedInsensitiveIndex))
```

<a id="sym-1198579"></a>

## FCStringStrnstrTest::RunTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 128 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCStringStrnstrTest,"System.Core.Misc.CString.Strnstr",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCStringStrnstrTest::RunTest(const FString & Parameters)
```

AST · строки 128–208

```
130 Объявляет — auto RunTest = [this](FStringView Search, FStringView Find, int32 ExpectedSensitiveIndex, int32 ExpectedInsensitiveIndex) { TStringBuilder<128> SearchWithoutNull; TStringBuilder<128> FindWithoutNull; // TODO: If we could add a way to assert the trailing characters are not read, that would be a better test SearchWithoutNull << Search << TEXT("SearchTrailing"); FindWithoutNull << Find << TEXT("FindTrailing"); const TCHAR* ExpectedSensitive = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (Search.GetData() + ExpectedSensitiveIndex); const TCHAR* ExpectedInsensitive = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (Search.GetData() + ExpectedInsensitiveIndex); const TCHAR* ExpectedSensitiveWithoutNull = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (SearchWithoutNull.GetData() + ExpectedSensitiveIndex); const TCHAR* ExpectedInsensitiveWithoutNull = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (SearchWithoutNull.GetData() + ExpectedInsensitiveIndex); if (FCString::Strnstr(Search.GetData(), Search.Len(), Find.GetData(), Find.Len()) != ExpectedSensitive) { AddError(FString::Printf(TEXT("Strnstr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\"."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedSensitiveIndex)); } if (FCString::Strnstr(SearchWithoutNull.GetData(), Search.Len(), FindWithoutNull.GetData(), Find.Len()) != ExpectedSensitiveWithoutNull) { AddError(FString::Printf(TEXT("Strnstr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\", when embedded in a string without a nullterminator."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedSensitiveIndex)); } if (FCString::Strnistr(Search.GetData(), Search.Len(), Find.GetData(), Find.Len()) != ExpectedInsensitive) { AddError(FString::Printf(TEXT("Strnistr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\"."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedInsensitiveIndex)); } if (FCString::Strnistr(SearchWithoutNull.GetData(), Search.Len(), FindWithoutNull.GetData(), Find.Len()) != ExpectedInsensitiveWithoutNull) { AddError(FString::Printf(TEXT("Strnistr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\", when embedded in a string without a nullterminator."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedInsensitiveIndex)); } };
166 Объявляет — FStringView ABACADAB(TEXTVIEW("ABACADAB"));
168 Вызывает RunTest(ABACADAB, TEXTVIEW("A"), 0, 0)
169 Вызывает RunTest(ABACADAB, TEXTVIEW("a"), INDEX_NONE, 0)
170 Вызывает RunTest(ABACADAB, TEXTVIEW("BAC"), 1, 1)
171 Вызывает RunTest(ABACADAB, TEXTVIEW("BaC"), INDEX_NONE, 1)
172 Вызывает RunTest(ABACADAB, TEXTVIEW("BAC"), 1, 1)
173 Вызывает RunTest(ABACADAB, TEXTVIEW("BaC"), INDEX_NONE, 1)
174 Вызывает RunTest(ABACADAB, TEXTVIEW("DAB"), 5, 5)
175 Вызывает RunTest(ABACADAB, TEXTVIEW("dab"), INDEX_NONE, 5)
176 Вызывает RunTest(ABACADAB, ABACADAB, 0, 0)
177 Вызывает RunTest(ABACADAB, TEXTVIEW("abacadab"), INDEX_NONE, 0)
178 Вызывает RunTest(ABACADAB, TEXTVIEW("F"), INDEX_NONE, INDEX_NONE)
179 Вызывает RunTest(ABACADAB, TEXTVIEW("DABZ"), INDEX_NONE, INDEX_NONE)
180 Вызывает RunTest(ABACADAB, TEXTVIEW("ABACADABA"), INDEX_NONE, INDEX_NONE)
181 Вызывает RunTest(ABACADAB, TEXTVIEW("NoMatchLongerString"), INDEX_NONE, INDEX_NONE)
182 Вызывает RunTest(TEXTVIEW(""), TEXTVIEW("FindText"), INDEX_NONE, INDEX_NONE)
183 Вызывает RunTest(TEXTVIEW(""), TEXTVIEW(""), 0, 0)
184 Вызывает RunTest(ABACADAB, TEXTVIEW(""), 0, 0)
187 Объявляет — const TCHAR* NullString = nullptr;
188 Объявляет — const TCHAR* EmptyString = TEXT("");
189 Если (FCString::Strnstr(NullString, 0, NullString, 0) != nullptr || FCString::Strnistr(NullString, 0, NullString, 0) != nullptr)
192   Вызывает AddError(TEXT("Strnstr(nullptr, 0, nullptr, 0) did not equal nullptr."))
194 Если (FCString::Strnstr(EmptyString, 0, NullString, 0) != EmptyString || FCString::Strnistr(EmptyString, 0, NullString, 0) != EmptyString)
197   Вызывает AddError(TEXT("Strnstr(EmptyString, 0, nullptr, 0) did not equal EmptyString."))
199 Если (FCString::Strnstr(NullString, 0, EmptyString, 0) != nullptr || FCString::Strnistr(NullString, 0, EmptyString, 0) != nullptr)
202   Вызывает AddError(TEXT("Strnstr(nullptr, 0, EmptyString, 0) did not equal nullptr."))
207 Возвращает true
```

<a id="sym-1198580"></a>

## FCStringStrnstrTest::RunTest::__anon62796c200202

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 131 · function

```
FCStringStrnstrTest::RunTest::__anon62796c200202(FStringView Search, FStringView Find, int32 ExpectedSensitiveIndex, int32 ExpectedInsensitiveIndex)
```

Лямбда AST · строки 131–165

```
130 Захват лямбды — [this]
132 Объявляет — TStringBuilder<128> SearchWithoutNull;
133 Объявляет — TStringBuilder<128> FindWithoutNull;
135 Операция — SearchWithoutNull << Search << TEXT("SearchTrailing")
136 Операция — FindWithoutNull << Find << TEXT("FindTrailing")
137 Объявляет — const TCHAR* ExpectedSensitive = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (Search.GetData() + ExpectedSensitiveIndex);
139 Объявляет — const TCHAR* ExpectedInsensitive = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (Search.GetData() + ExpectedInsensitiveIndex);
141 Объявляет — const TCHAR* ExpectedSensitiveWithoutNull = ExpectedSensitiveIndex == INDEX_NONE ? nullptr : (SearchWithoutNull.GetData() + ExpectedSensitiveIndex);
143 Объявляет — const TCHAR* ExpectedInsensitiveWithoutNull = ExpectedInsensitiveIndex == INDEX_NONE ? nullptr : (SearchWithoutNull.GetData() + ExpectedInsensitiveIndex);
145 Если (FCString::Strnstr(Search.GetData(), Search.Len(), Find.GetData(), Find.Len()) != ExpectedSensitive)
147   Вызывает AddError(FString::Printf(TEXT("Strnstr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\"."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedSensitiveIndex))
150 Если (FCString::Strnstr(SearchWithoutNull.GetData(), Search.Len(), FindWithoutNull.GetData(), Find.Len()) != ExpectedSensitiveWithoutNull)
152   Вызывает AddError(FString::Printf(TEXT("Strnstr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\", when embedded in a string without a nullterminator."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedSensitiveIndex))
155 Если (FCString::Strnistr(Search.GetData(), Search.Len(), Find.GetData(), Find.Len()) != ExpectedInsensitive)
157   Вызывает AddError(FString::Printf(TEXT("Strnistr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\"."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedInsensitiveIndex))
160 Если (FCString::Strnistr(SearchWithoutNull.GetData(), Search.Len(), FindWithoutNull.GetData(), Find.Len()) != ExpectedInsensitiveWithoutNull)
162   Вызывает AddError(FString::Printf(TEXT("Strnistr(\"%.*s\", %d, \"%.*s\", %d)\" did not equal index \"%d\", when embedded in a string without a nullterminator."), Search.Len(), Search.GetData(), Search.Len(), Find.Len(), Find.GetData(), Find.Len(), ExpectedInsensitiveIndex))
```

<a id="sym-1198581"></a>

## FCStringStrcpyTest::RunTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 211 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCStringStrcpyTest,"System.Core.Misc.CString.Strcpy",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCStringStrcpyTest::RunTest(const FString & Parameters)
```

AST · строки 211–312

```
213 Объявляет — constexpr int32 BufferLen = 32;
214 Объявляет — WIDECHAR WideBuffer[BufferLen];
215 Объявляет — UTF8CHAR Utf8Buffer[BufferLen];
216 Объявляет — ANSICHAR AnsiBuffer[BufferLen];
218 Объявляет — const WIDECHAR* WideTest = WIDETEXT("12345");
219 Объявляет — const UTF8CHAR* Utf8Test = UTF8TEXT("12345");
220 Объявляет — const ANSICHAR* AnsiTest = "12345";
221 Объявляет — constexpr int32 TestLen = 5;
223 Объявляет — auto Reset = [&WideBuffer, &Utf8Buffer, &AnsiBuffer, BufferLen]() { for (int32 n = 0; n < BufferLen; ++n) { WideBuffer[n] = '%'; Utf8Buffer[n] = UTF8CHAR('%'); AnsiBuffer[n] = '%'; } };
233 Вызывает Reset()
234 Вызывает FCStringWide::Strcpy(WideBuffer, WideTest)
235 Вызывает FCStringUtf8::Strcpy(Utf8Buffer, Utf8Test)
236 Вызывает FCStringAnsi::Strcpy(AnsiBuffer, AnsiTest)
237 Вызывает this->TestTrue(TEXT("WideStrcpy"), WideBuffer[TestLen] == 0 && FCStringWide::Strcmp(WideTest, WideBuffer) == 0 && WideBuffer[TestLen + 1] == '%')
239 Вызывает this->TestTrue(TEXT("Utf8Strcpy"), Utf8Buffer[TestLen] == 0 && FCStringUtf8::Strcmp(Utf8Test, Utf8Buffer) == 0 && Utf8Buffer[TestLen + 1] == '%')
241 Вызывает this->TestTrue(TEXT("AnsiStrcpy"), AnsiBuffer[TestLen] == 0 && FCStringAnsi::Strcmp(AnsiTest, AnsiBuffer) == 0 && AnsiBuffer[TestLen + 1] == '%')
244 Вызывает Reset()
245 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, TestLen + 10)
246 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, TestLen + 10)
247 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, TestLen + 10)
248 Вызывает this->TestTrue(TEXT("WideStrncpyTestLenPlus10"), WideBuffer[TestLen] == 0 && FCStringWide::Strcmp(WideTest, WideBuffer) == 0 && WideBuffer[TestLen + 10] == '%')
250 Вызывает this->TestTrue(TEXT("Utf8StrncpyTestLenPlus10"), Utf8Buffer[TestLen] == 0 && FCStringUtf8::Strcmp(Utf8Test, Utf8Buffer) == 0 && Utf8Buffer[TestLen + 10] == '%')
252 Вызывает this->TestTrue(TEXT("AnsiStrncpyTestLenPlus10"), AnsiBuffer[TestLen] == 0 && FCStringAnsi::Strcmp(AnsiTest, AnsiBuffer) == 0 && AnsiBuffer[TestLen + 10] == '%')
255 Вызывает Reset()
256 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, TestLen + 1)
257 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, TestLen + 1)
258 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, TestLen + 1)
259 Вызывает this->TestTrue(TEXT("WideStrncpyTestLenPlus1"), WideBuffer[TestLen] == 0 && FCStringWide::Strcmp(WideTest, WideBuffer) == 0 && WideBuffer[TestLen + 1] == '%')
261 Вызывает this->TestTrue(TEXT("Utf8StrncpyTestLenPlus1"), Utf8Buffer[TestLen] == 0 && FCStringUtf8::Strcmp(Utf8Test, Utf8Buffer) == 0 && Utf8Buffer[TestLen + 1] == '%')
263 Вызывает this->TestTrue(TEXT("AnsiStrncpyTestLenPlus1"), AnsiBuffer[TestLen] == 0 && FCStringAnsi::Strcmp(AnsiTest, AnsiBuffer) == 0 && AnsiBuffer[TestLen + 1] == '%')
266 Вызывает Reset()
267 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, TestLen)
268 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, TestLen)
269 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, TestLen)
270 Вызывает this->TestTrue(TEXT("WideStrncpyTestLen"), WideBuffer[TestLen - 1] == 0 && WideBuffer[TestLen] == '%' && FCStringWide::Strncmp(WideTest, WideBuffer, TestLen - 1) == 0 && WideBuffer[TestLen + 1] == '%')
272 Вызывает this->TestTrue(TEXT("Utf8StrncpyTestLen"), Utf8Buffer[TestLen - 1] == 0 && Utf8Buffer[TestLen] == '%' && FCStringUtf8::Strncmp(Utf8Test, Utf8Buffer, TestLen - 1) == 0 && Utf8Buffer[TestLen + 1] == '%')
274 Вызывает this->TestTrue(TEXT("AnsiStrncpyTestLen"), AnsiBuffer[TestLen - 1] == 0 && AnsiBuffer[TestLen] == '%' && FCStringAnsi::Strncmp(AnsiTest, AnsiBuffer, TestLen - 1) == 0 && AnsiBuffer[TestLen + 1] == '%')
277 Вызывает Reset()
278 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, TestLen - 1)
279 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, TestLen - 1)
280 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, TestLen - 1)
281 Вызывает this->TestTrue(TEXT("WideStrncpyTestLenMinus1"), WideBuffer[TestLen - 2] == 0 && WideBuffer[TestLen - 1] == '%' && FCStringWide::Strncmp(WideTest, WideBuffer, TestLen - 2) == 0 && WideBuffer[TestLen + 1] == '%')
283 Вызывает this->TestTrue(TEXT("Utf8StrncpyTestLenMinus1"), Utf8Buffer[TestLen - 2] == 0 && Utf8Buffer[TestLen - 1] == '%' && FCStringUtf8::Strncmp(Utf8Test, Utf8Buffer, TestLen - 2) == 0 && Utf8Buffer[TestLen + 1] == '%')
285 Вызывает this->TestTrue(TEXT("AnsiStrncpyTestLenMinus1"), AnsiBuffer[TestLen - 2] == 0 && AnsiBuffer[TestLen - 1] == '%' && FCStringAnsi::Strncmp(AnsiTest, AnsiBuffer, TestLen - 2) == 0 && AnsiBuffer[TestLen + 1] == '%')
288 Вызывает Reset()
289 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, 2)
290 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, 2)
291 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, 2)
292 Вызывает this->TestTrue(TEXT("WideStrncpyTwoLen"), WideBuffer[0] == WideTest[0] && WideBuffer[1] == 0 && WideBuffer[2] == '%' && WideBuffer[TestLen] == '%')
294 Вызывает this->TestTrue(TEXT("Utf8StrncpyTwoLen"), Utf8Buffer[0] == Utf8Test[0] && Utf8Buffer[1] == 0 && Utf8Buffer[2] == '%' && Utf8Buffer[TestLen] == '%')
296 Вызывает this->TestTrue(TEXT("AnsiStrncpyTwoLen"), AnsiBuffer[0] == AnsiTest[0] && AnsiBuffer[1] == 0 && AnsiBuffer[2] == '%' && AnsiBuffer[TestLen] == '%')
299 Вызывает Reset()
300 Вызывает FCStringWide::Strncpy(WideBuffer, WideTest, 1)
301 Вызывает FCStringUtf8::Strncpy(Utf8Buffer, Utf8Test, 1)
302 Вызывает FCStringAnsi::Strncpy(AnsiBuffer, AnsiTest, 1)
303 Вызывает this->TestTrue(TEXT("WideStrncpyOneLen"), WideBuffer[0] == 0 && WideBuffer[1] == '%' && WideBuffer[TestLen] == '%')
305 Вызывает this->TestTrue(TEXT("Utf8StrncpyOneLen"), Utf8Buffer[0] == 0 && Utf8Buffer[1] == '%' && Utf8Buffer[TestLen] == '%')
307 Вызывает this->TestTrue(TEXT("AnsiStrncpyOneLen"), AnsiBuffer[0] == 0 && AnsiBuffer[1] == '%' && AnsiBuffer[TestLen] == '%')
311 Возвращает true
```

<a id="sym-1198582"></a>

## FCStringStrcpyTest::RunTest::__anon62796c200302

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 224 · function

```
FCStringStrcpyTest::RunTest::__anon62796c200302()
```

Лямбда AST · строки 224–231

```
223 Захват лямбды — [&WideBuffer, &Utf8Buffer, &AnsiBuffer, BufferLen]
225 Цикл — for (int32 n = 0; n < BufferLen; ++n)
227   Записывает в WideBuffer[n] значение '%'
228   Записывает в Utf8Buffer[n] значение UTF8CHAR('%')
229   Записывает в AnsiBuffer[n] значение '%'
```

<a id="sym-1198583"></a>

## FCStringStrcatTest::RunTest

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 315 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCStringStrcatTest,"System.Core.Misc.CString.Strcat",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCStringStrcatTest::RunTest(const FString & Parameters)
```

AST · строки 315–507

```
317 Объявляет — constexpr int32 BufferLen = 32;
318 Объявляет — WIDECHAR WideBuffer[BufferLen];
319 Объявляет — UTF8CHAR Utf8Buffer[BufferLen];
320 Объявляет — ANSICHAR AnsiBuffer[BufferLen];
322 Объявляет — const WIDECHAR* WidePrefix = WIDETEXT("ABCD");
323 Объявляет — const UTF8CHAR* Utf8Prefix = UTF8TEXT("ABCD");
324 Объявляет — const ANSICHAR* AnsiPrefix = "ABCD";
325 Объявляет — const WIDECHAR* WideTest = WIDETEXT("12345");
326 Объявляет — const UTF8CHAR* Utf8Test = UTF8TEXT("12345");
327 Объявляет — const ANSICHAR* AnsiTest = "12345";
328 Объявляет — const WIDECHAR* WidePrefixPlusTest = WIDETEXT("ABCD12345");
329 Объявляет — const UTF8CHAR* Utf8PrefixPlusTest = UTF8TEXT("ABCD12345");
330 Объявляет — const ANSICHAR* AnsiPrefixPlusTest = "ABCD12345";
331 Объявляет — constexpr int32 PrefixLen = 4;
332 Объявляет — constexpr int32 TestLen = 5;
333 Объявляет — constexpr int32 PrefixPlusTestLen = 9;
335 Объявляет — auto Reset = [&WideBuffer, &Utf8Buffer, &AnsiBuffer, WidePrefix, Utf8Prefix, AnsiPrefix, BufferLen]() { int32 n = 0; for (; n < PrefixLen+1; ++n) { WideBuffer[n] = WidePrefix[n]; Utf8Buffer[n] = Utf8Prefix[n]; AnsiBuffer[n] = AnsiPrefix[n]; } for (; n < BufferLen; ++n) { WideBuffer[n] = '%'; Utf8Buffer[n] = UTF8CHAR('%'); AnsiBuffer[n] = '%'; } };
352 Вызывает Reset()
353 Вызывает FCStringWide::Strcat(WideBuffer, WideTest)
354 Вызывает FCStringUtf8::Strcat(Utf8Buffer, Utf8Test)
355 Вызывает FCStringAnsi::Strcat(AnsiBuffer, AnsiTest)
356 Вызывает this->TestTrue(TEXT("WideStrcat"), WideBuffer[PrefixPlusTestLen] == 0 && FCStringWide::Strcmp(WidePrefixPlusTest, WideBuffer) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
358 Вызывает this->TestTrue(TEXT("Utf8Strcat"), Utf8Buffer[PrefixPlusTestLen] == 0 && FCStringUtf8::Strcmp(Utf8PrefixPlusTest, Utf8Buffer) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
360 Вызывает this->TestTrue(TEXT("AnsiStrcat"), AnsiBuffer[PrefixPlusTestLen] == 0 && FCStringAnsi::Strcmp(AnsiPrefixPlusTest, AnsiBuffer) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
363 Вызывает Reset()
364 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixPlusTestLen + 10, WideTest)
365 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixPlusTestLen + 10, Utf8Test)
366 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixPlusTestLen + 10, AnsiTest)
367 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestTestLenPlus10"), WideBuffer[PrefixPlusTestLen] == 0 && FCStringWide::Strcmp(WidePrefixPlusTest, WideBuffer) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
369 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestTestLenPlus10"), Utf8Buffer[PrefixPlusTestLen] == 0 && FCStringUtf8::Strcmp(Utf8PrefixPlusTest, Utf8Buffer) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
371 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestTestLenPlus10"), AnsiBuffer[PrefixPlusTestLen] == 0 && FCStringAnsi::Strcmp(AnsiPrefixPlusTest, AnsiBuffer) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
374 Вызывает Reset()
375 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixPlusTestLen + 1, WideTest)
376 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixPlusTestLen + 1, Utf8Test)
377 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixPlusTestLen + 1, AnsiTest)
378 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestTestLenPlus1"), WideBuffer[PrefixPlusTestLen] == 0 && FCStringWide::Strcmp(WidePrefixPlusTest, WideBuffer) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
380 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestTestLenPlus1"), Utf8Buffer[PrefixPlusTestLen] == 0 && FCStringUtf8::Strcmp(Utf8PrefixPlusTest, Utf8Buffer) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
382 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestTestLenPlus1"), AnsiBuffer[PrefixPlusTestLen] == 0 && FCStringAnsi::Strcmp(AnsiPrefixPlusTest, AnsiBuffer) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
385 Вызывает Reset()
386 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixPlusTestLen, WideTest)
387 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixPlusTestLen, Utf8Test)
388 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixPlusTestLen, AnsiTest)
389 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestTestLen"), WideBuffer[PrefixPlusTestLen - 1] == 0 && WideBuffer[PrefixPlusTestLen] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixPlusTestLen - 1) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
391 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestTestLen"), Utf8Buffer[PrefixPlusTestLen - 1] == 0 && Utf8Buffer[PrefixPlusTestLen] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixPlusTestLen - 1) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
393 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestTestLen"), AnsiBuffer[PrefixPlusTestLen - 1] == 0 && AnsiBuffer[PrefixPlusTestLen] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixPlusTestLen - 1) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
396 Вызывает Reset()
397 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixPlusTestLen - 1, WideTest)
398 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixPlusTestLen - 1, Utf8Test)
399 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixPlusTestLen - 1, AnsiTest)
400 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestTestLenMinus1"), WideBuffer[PrefixPlusTestLen - 2] == 0 && WideBuffer[PrefixPlusTestLen - 1] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixPlusTestLen - 2) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
402 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestTestLenMinus1"), Utf8Buffer[PrefixPlusTestLen - 2] == 0 && Utf8Buffer[PrefixPlusTestLen - 1] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixPlusTestLen - 2) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
404 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestTestLenMinus1"), AnsiBuffer[PrefixPlusTestLen - 2] == 0 && AnsiBuffer[PrefixPlusTestLen - 1] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixPlusTestLen - 2) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
407 Вызывает Reset()
408 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixLen + 2, WideTest)
409 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixLen + 2, Utf8Test)
410 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixLen + 2, AnsiTest)
411 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestTwoLen"), WideBuffer[PrefixLen + 1] == 0 && WideBuffer[PrefixLen + 2] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixLen + 1) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
413 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestTwoLen"), Utf8Buffer[PrefixLen + 1] == 0 && Utf8Buffer[PrefixLen + 2] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixLen + 1) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
415 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestTwoLen"), AnsiBuffer[PrefixLen + 1] == 0 && AnsiBuffer[PrefixLen + 2] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixLen + 1) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
418 Вызывает Reset()
419 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixLen + 1, WideTest)
420 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixLen + 1, Utf8Test)
421 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixLen + 1, AnsiTest)
422 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestOneLen"), WideBuffer[PrefixLen] == 0 && WideBuffer[PrefixLen + 1] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixLen) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
424 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestOneLen"), Utf8Buffer[PrefixLen] == 0 && Utf8Buffer[PrefixLen + 1] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixLen) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
426 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestOneLen"), AnsiBuffer[PrefixLen] == 0 && AnsiBuffer[PrefixLen + 1] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixLen) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
429 Вызывает Reset()
430 Вызывает FCStringWide::StrncatTruncateDest(WideBuffer, PrefixLen, WideTest)
431 Вызывает FCStringUtf8::StrncatTruncateDest(Utf8Buffer, PrefixLen, Utf8Test)
432 Вызывает FCStringAnsi::StrncatTruncateDest(AnsiBuffer, PrefixLen, AnsiTest)
433 Вызывает this->TestTrue(TEXT("WideStrncatTruncateDestZeroLen"), WideBuffer[PrefixLen] == 0 && WideBuffer[PrefixLen + 1] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixLen) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
435 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateDestZeroLen"), Utf8Buffer[PrefixLen] == 0 && Utf8Buffer[PrefixLen + 1] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixLen) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
437 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateDestZeroLen"), AnsiBuffer[PrefixLen] == 0 && AnsiBuffer[PrefixLen + 1] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixLen) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
440 Вызывает Reset()
441 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, TestLen + 10)
442 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, TestLen + 10)
443 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, TestLen + 10)
444 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcTestLenPlus10"), WideBuffer[PrefixPlusTestLen] == 0 && FCStringWide::Strcmp(WidePrefixPlusTest, WideBuffer) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
446 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcTestLenPlus10"), Utf8Buffer[PrefixPlusTestLen] == 0 && FCStringUtf8::Strcmp(Utf8PrefixPlusTest, Utf8Buffer) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
448 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcTestLenPlus10"), AnsiBuffer[PrefixPlusTestLen] == 0 && FCStringAnsi::Strcmp(AnsiPrefixPlusTest, AnsiBuffer) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
451 Вызывает Reset()
452 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, TestLen)
453 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, TestLen)
454 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, TestLen)
455 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcTestLenPlus1"), WideBuffer[PrefixPlusTestLen] == 0 && FCStringWide::Strcmp(WidePrefixPlusTest, WideBuffer) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
457 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcTestLenPlus1"), Utf8Buffer[PrefixPlusTestLen] == 0 && FCStringUtf8::Strcmp(Utf8PrefixPlusTest, Utf8Buffer) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
459 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcTestLenPlus1"), AnsiBuffer[PrefixPlusTestLen] == 0 && FCStringAnsi::Strcmp(AnsiPrefixPlusTest, AnsiBuffer) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
462 Вызывает Reset()
463 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, TestLen - 1)
464 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, TestLen - 1)
465 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, TestLen - 1)
466 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcTestLenMinus1"), WideBuffer[PrefixPlusTestLen - 1] == 0 && WideBuffer[PrefixPlusTestLen] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixPlusTestLen - 1) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
468 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcTestLenMinus1"), Utf8Buffer[PrefixPlusTestLen - 1] == 0 && Utf8Buffer[PrefixPlusTestLen] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixPlusTestLen - 1) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
470 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcTestLenMinus1"), AnsiBuffer[PrefixPlusTestLen - 1] == 0 && AnsiBuffer[PrefixPlusTestLen] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixPlusTestLen - 1) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
473 Вызывает Reset()
474 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, TestLen - 2)
475 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, TestLen - 2)
476 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, TestLen - 2)
477 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcTestLenMinus2"), WideBuffer[PrefixPlusTestLen - 2] == 0 && WideBuffer[PrefixPlusTestLen - 1] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixPlusTestLen - 2) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
479 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcTestLenMinus2"), Utf8Buffer[PrefixPlusTestLen - 2] == 0 && Utf8Buffer[PrefixPlusTestLen - 1] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixPlusTestLen - 2) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
481 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcTestLenMinus2"), AnsiBuffer[PrefixPlusTestLen - 2] == 0 && AnsiBuffer[PrefixPlusTestLen - 1] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixPlusTestLen - 2) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
484 Вызывает Reset()
485 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, 1)
486 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, 1)
487 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, 1)
488 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcOneLen"), WideBuffer[PrefixLen + 1] == 0 && WideBuffer[PrefixLen + 2] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixLen + 1) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
490 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcOneLen"), Utf8Buffer[PrefixLen + 1] == 0 && Utf8Buffer[PrefixLen + 2] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixLen + 1) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
492 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcOneLen"), AnsiBuffer[PrefixLen + 1] == 0 && AnsiBuffer[PrefixLen + 2] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixLen + 1) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
495 Вызывает Reset()
496 Вызывает FCStringWide::StrncatTruncateSrc(WideBuffer, WideTest, 0)
497 Вызывает FCStringUtf8::StrncatTruncateSrc(Utf8Buffer, Utf8Test, 0)
498 Вызывает FCStringAnsi::StrncatTruncateSrc(AnsiBuffer, AnsiTest, 0)
499 Вызывает this->TestTrue(TEXT("WideStrncatTruncateSrcZeroLen"), WideBuffer[PrefixLen] == 0 && WideBuffer[PrefixLen + 1] == '%' && FCStringWide::Strncmp(WidePrefixPlusTest, WideBuffer, PrefixLen) == 0 && WideBuffer[PrefixPlusTestLen + 1] == '%')
501 Вызывает this->TestTrue(TEXT("Utf8StrncatTruncateSrcZeroLen"), Utf8Buffer[PrefixLen] == 0 && Utf8Buffer[PrefixLen + 1] == '%' && FCStringUtf8::Strncmp(Utf8PrefixPlusTest, Utf8Buffer, PrefixLen) == 0 && Utf8Buffer[PrefixPlusTestLen + 1] == '%')
503 Вызывает this->TestTrue(TEXT("AnsiStrncatTruncateSrcZeroLen"), AnsiBuffer[PrefixLen] == 0 && AnsiBuffer[PrefixLen + 1] == '%' && FCStringAnsi::Strncmp(AnsiPrefixPlusTest, AnsiBuffer, PrefixLen) == 0 && AnsiBuffer[PrefixPlusTestLen + 1] == '%')
506 Возвращает true
```

<a id="sym-1198584"></a>

## FCStringStrcatTest::RunTest::__anon62796c200402

Source/Runtime/Core/Private/Misc/CStringTest.cpp, строка 336 · function

```
FCStringStrcatTest::RunTest::__anon62796c200402()
```

Лямбда AST · строки 336–350

```
335 Захват лямбды — [&WideBuffer, &Utf8Buffer, &AnsiBuffer, WidePrefix, Utf8Prefix, AnsiPrefix, BufferLen]
337 Объявляет — int32 n = 0;
338 Цикл — for (; n < PrefixLen+1; ++n)
340   Записывает в WideBuffer[n] значение WidePrefix[n]
341   Записывает в Utf8Buffer[n] значение Utf8Prefix[n]
342   Записывает в AnsiBuffer[n] значение AnsiPrefix[n]
344 Цикл — for (; n < BufferLen; ++n)
346   Записывает в WideBuffer[n] значение '%'
347   Записывает в Utf8Buffer[n] значение UTF8CHAR('%')
348   Записывает в AnsiBuffer[n] значение '%'
```

<a id="sym-1198585"></a>

## FChange::PrintToLog

Source/Runtime/Core/Private/Misc/Change.cpp, строка 11 · function

```
void FChange::PrintToLog(FFeedbackContext & FeedbackContext,const int32 IndentLevel)
```

AST · строки 11–20

```
13 Объявляет — FString IndentString;
14 Цикл — for( int32 IndentIter = 0; IndentIter < IndentLevel; ++IndentIter )
16   Обновляет IndentString операцией += с '\t'
19 Вызывает FeedbackContext.Log( IndentString + ToString() )
```

<a id="sym-1198586"></a>

## FCompoundChange::Execute

Source/Runtime/Core/Private/Misc/Change.cpp, строка 23 · function

```
TUniquePtr<FChange> FCompoundChange::Execute(UObject * Object)
```

AST · строки 23–43

```
25 Объявляет — FCompoundChangeInput RevertInput;
27 Вызывает RevertInput.Subchanges.Reserve( Input.Subchanges.Num() )
30 Цикл — for( int32 ChangeIndex = Input.Subchanges.Num() - 1; ChangeIndex >= 0; --ChangeIndex )
32   Объявляет — TUniquePtr<FChange>& Subchange = Input.Subchanges[ ChangeIndex ];
36   Если ( Subchange != nullptr )
38     Вызывает RevertInput.Subchanges.Add( Subchange->Execute( Object ) )
42 Возвращает ( RevertInput.Subchanges.Num() > 0 ) ? MakeUnique<FCompoundChange>( MoveTemp( RevertInput ) ) : nullptr
```

<a id="sym-1198587"></a>

## FCompoundChange::ToString

Source/Runtime/Core/Private/Misc/Change.cpp, строка 46 · function

```
FString FCompoundChange::ToString() const
```

AST · строки 46–79

```
48 Объявляет — FString Text( TEXT( "Compound Change" ) );
50 Если ( Input.Subchanges.Num() > 0 )
52   Объявляет — int32 TotalValidSubchanges = 0;
53   Перебор — for( const TUniquePtr<FChange>& Subchange : Input.Subchanges )
55     Если ( Subchange != nullptr )
57       Операция — ++TotalValidSubchanges
61   Обновляет Text операцией += с FString::Printf( TEXT( " (%i sub-change%s):" ), TotalValidSubchanges, TotalValidSubchanges == 1 ? TEXT( "s" ) : TEXT( "" ) )
63   Цикл — for (int32 ChangeIndex = Input.Subchanges.Num() - 1; ChangeIndex >= 0; --ChangeIndex)
65     Объявляет — const TUniquePtr<FChange>& Subchange = Input.Subchanges[ChangeIndex];
66     Если (Subchange != nullptr)
68       Обновляет Text операцией += с TEXT("\n\t")
69       Обновляет Text операцией += с Subchange->ToString()
73 Иначе
75   Обновляет Text операцией += с TEXT( " (empty)" )
78 Возвращает Text
```

<a id="sym-1198588"></a>

## FCompoundChange::PrintToLog

Source/Runtime/Core/Private/Misc/Change.cpp, строка 82 · function

```
void FCompoundChange::PrintToLog(FFeedbackContext & FeedbackContext,const int32 IndentLevel)
```

AST · строки 82–103

```
84 Объявляет — const bool bWantCompoundHeadersAndIndentation = false;
86 Если ( bWantCompoundHeadersAndIndentation )
89   Вызывает FChange::PrintToLog( FeedbackContext, IndentLevel )
94 Цикл — for( int32 ChangeIndex = Input.Subchanges.Num() - 1; ChangeIndex >= 0; --ChangeIndex )
96   Объявляет — TUniquePtr<FChange>& Subchange = Input.Subchanges[ ChangeIndex ];
98   Если ( Subchange != nullptr )
100     Вызывает Subchange->PrintToLog( FeedbackContext, bWantCompoundHeadersAndIndentation ? ( IndentLevel + 1 ) : IndentLevel )
```

<a id="sym-1198589"></a>

## FInitializedCommandlinesArray::FInitializedCommandlinesArray

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 26 · function

```
FInitializedCommandlinesArray::FInitializedCommandlinesArray()
```

AST с фрагментами · строки 26–30

```
28 Вызывает SetNum((int)ECommandLineArgumentFlags::AllContexts)
29 Записывает в this->operator[]((int)ECommandLineArgumentFlags::AllContexts - 1) значение TEXT(" -Multiprocess")
```

<a id="sym-1198590"></a>

## FCommandLine::GetSubprocessCommandLine_Internal

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 33 · function

```
FString & FCommandLine::GetSubprocessCommandLine_Internal(ECommandLineArgumentFlags ContextFlags)
```

Границы Ctags · строки 33–39

```
35 Объявляет — static FInitializedCommandlinesArray SubprocessCommandLines;
36 Объявляет — int Index = (int)(ContextFlags & ECommandLineArgumentFlags::AllContexts) - 1;
37 Вызывает check(Index >= 0)
38 Возвращает SubprocessCommandLines[Index]
```

<a id="sym-1198591"></a>

## FCommandLine::IsInitialized

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 41 · function

```
bool FCommandLine::IsInitialized()
```

AST · строки 41–44

```
43 Возвращает bIsInitialized
```

<a id="sym-1198592"></a>

## FCommandLine::GetCommandLineVersion

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 46 · function

```
uint32 FCommandLine::GetCommandLineVersion()
```

AST · строки 46–49

```
48 Возвращает CmdLineVersion
```

<a id="sym-1198593"></a>

## FCommandLine::Reset

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 51 · function

```
void FCommandLine::Reset()
```

AST · строки 51–59

```
53 Записывает в CmdLine[0] значение TEXT('\0')
54 Записывает в OriginalCmdLine[0] значение TEXT('\0')
55 Записывает в LoggingCmdLine[0] значение TEXT('\0')
56 Записывает в LoggingOriginalCmdLine[0] значение TEXT('\0')
57 Записывает в bIsInitialized значение false
58 Операция — CmdLineVersion++
```

<a id="sym-1198594"></a>

## FCommandLine::Get

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 61 · function

```
const TCHAR * FCommandLine::Get()
```

AST · строки 61–65

```
63 Вызывает UE_CLOGF(!bIsInitialized, LogInit, Fatal, "Attempting to get the command line but it hasn't been initialized yet.")
64 Возвращает CmdLine
```

<a id="sym-1198595"></a>

## FCommandLine::GetForLogging

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 67 · function

```
const TCHAR * FCommandLine::GetForLogging()
```

AST · строки 67–71

```
69 Вызывает UE_CLOGF(!bIsInitialized, LogInit, Fatal, "Attempting to get the command line but it hasn't been initialized yet.")
70 Возвращает LoggingCmdLine
```

<a id="sym-1198596"></a>

## FCommandLine::GetOriginal

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 73 · function

```
const TCHAR * FCommandLine::GetOriginal()
```

AST · строки 73–77

```
75 Вызывает UE_CLOGF(!bIsInitialized, LogInit, Fatal, "Attempting to get the command line but it hasn't been initialized yet.")
76 Возвращает OriginalCmdLine
```

<a id="sym-1198597"></a>

## FCommandLine::GetOriginalForLogging

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 79 · function

```
const TCHAR * FCommandLine::GetOriginalForLogging()
```

AST · строки 79–83

```
81 Вызывает UE_CLOGF(!bIsInitialized, LogInit, Fatal, "Attempting to get the command line but it hasn't been initialized yet.")
82 Возвращает LoggingOriginalCmdLine
```

<a id="sym-1198598"></a>

## FCommandLine::Set

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 85 · function

```
bool FCommandLine::Set(const TCHAR * NewCommandLine)
```

AST · строки 85–136

```
87 Если (!bIsInitialized)
89   Вызывает FCString::Strncpy(OriginalCmdLine, NewCommandLine, UE_ARRAY_COUNT(OriginalCmdLine))
90   Вызывает FCString::Strncpy(LoggingOriginalCmdLine, NewCommandLine, UE_ARRAY_COUNT(LoggingOriginalCmdLine))
93 Вызывает FCString::Strncpy( CmdLine, NewCommandLine, UE_ARRAY_COUNT(CmdLine) )
94 Вызывает FCString::Strncpy(LoggingCmdLine, NewCommandLine, UE_ARRAY_COUNT(LoggingCmdLine))
97 Вызывает ApplyCommandLineAllowList()
99 Записывает в bIsInitialized значение true
100 Операция — CmdLineVersion++
103 Объявляет — int NewCommandLineLength = FCString::Strlen(NewCommandLine);
104 Если (NewCommandLineLength >= UE_ARRAY_COUNT(CmdLine))
106   Объявляет — FText ErrorMessage = FText::Format(NSLOCTEXT("Engine", "CmdLineTooLong", "Error: Command-line exceeds internal storage limit.\nLength = {0}\nLimit={1}"), NewCommandLineLength, int32(UE_ARRAY_COUNT(CmdLine)-1));
108   Ветка препроцессора — #if !UE_BUILD_SHIPPING
110     Если (!FParse::Param(FCommandLine::Get(), TEXT("UNATTENDED")))
112       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
113       Возвращает false
116   Вызывает UE_LOGF(LogInit, Fatal, "%ls", *ErrorMessage.ToString())
120 Если (StringHasBadDashes(NewCommandLine))
122   Объявляет — FText ErrorMessage = FText::Format(NSLOCTEXT("Engine", "CmdLineHasInvalidChar", "Error: Command-line contains an invalid '-' character, likely pasted from an email.\nCmdline = {0}"), FText::FromString(NewCommandLine));
124   Ветка препроцессора — #if !UE_BUILD_SHIPPING
126     Если (!FParse::Param(FCommandLine::Get(), TEXT("UNATTENDED")))
128       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
129       Возвращает false
132   Вызывает UE_LOGF(LogInit, Fatal, "%ls", *ErrorMessage.ToString())
135 Возвращает true
```

<a id="sym-1198599"></a>

## FCommandLine::Append

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 138 · function

```
void FCommandLine::Append(const TCHAR * AppendString)
```

AST · строки 138–144

```
140 Вызывает FCString::StrncatTruncateDest( CmdLine, UE_ARRAY_COUNT(CmdLine), AppendString )
141 Операция — CmdLineVersion++
143 Вызывает ApplyCommandLineAllowList()
```

<a id="sym-1198600"></a>

## FCommandLine::IsCommandLineLoggingFiltered

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 146 · function

```
bool FCommandLine::IsCommandLineLoggingFiltered()
```

AST · строки 146–153

```
148 Ветка препроцессора — #ifdef FILTER_COMMANDLINE_LOGGING
149   Возвращает true
150   Ветка препроцессора — #else
151     Возвращает false
```

<a id="sym-1198601"></a>

## FCommandLine::FilterCLIUsingGrammarBasedParser

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 155 · function

```
bool FCommandLine::FilterCLIUsingGrammarBasedParser(TCHAR * OutLine,int32 MaxLen,const TCHAR * InLine,const TArrayView<FString> & AllowedList)
```

AST · строки 155–219

```
157 Если (MaxLen == 0)
159   Возвращает false
161 Вызывает check(OutLine && MaxLen > 0)
164 Если (AllowedList.Num() == 0)
166   Записывает в *OutLine значение TCHAR(0)
167   Возвращает true
170 Объявляет — TCHAR* Write = OutLine;
171 Объявляет — bool bOutOfSpace = false;
173 Объявляет — auto OnCmd = [OutLine, MaxLen, &bOutOfSpace , &Write, &AllowedList] (FStringView Key, FStringView Value) mutable { // Filter // Trim the first leading '-' // This brings the behaviour inline with FCommandLine::Parse FStringView ToTest = Key.StartsWith(TEXT("-")) ? Key.RightChop(1) : Key; if (!AllowedList.Contains(ToTest)) { return; } // Destination Accounting int32 WriteLength = Key.Len() + Value.Len() + (Write != OutLine); bOutOfSpace |= (WriteLength >= MaxLen); if (bOutOfSpace) { return; } MaxLen -= WriteLength; // Append if (Write != OutLine) { *Write++ = TCHAR(' '); } FMemory::Memmove(Write, Key.GetData(), sizeof(TCHAR) * Key.Len()); Write += Key.Len(); if (!Value.IsEmpty()) { *Write++ = TCHAR('='); FMemory::Memmove(Write, Value.GetData(), sizeof(TCHAR) * Value.Len()); Write += Value.Len(); } };
210 Вызывает FParse::GrammarBasedCLIParse(InLine, OnCmd, FParse::EGrammarBasedParseFlags::AllowQuotedCommands)
212 Если (bOutOfSpace)
214   Возвращает false
217 Записывает в *Write значение TCHAR(0)
218 Возвращает true
```

<a id="sym-1198602"></a>

## FCommandLine::FilterCLIUsingGrammarBasedParser::__anonf9ebb88d0102

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 174 · function

```
FCommandLine::FilterCLIUsingGrammarBasedParser::__anonf9ebb88d0102(FStringView Key, FStringView Value)
```

Лямбда AST · строки 174–208

```
173 Захват лямбды — [OutLine, MaxLen, &bOutOfSpace , &Write, &AllowedList]
178 Объявляет — FStringView ToTest = Key.StartsWith(TEXT("-")) ? Key.RightChop(1) : Key;
180 Если (!AllowedList.Contains(ToTest))
182   Завершает вызов без значения
186 Объявляет — int32 WriteLength = Key.Len() + Value.Len() + (Write != OutLine);
187 Обновляет bOutOfSpace операцией |= с (WriteLength >= MaxLen)
188 Если (bOutOfSpace)
190   Завершает вызов без значения
192 Обновляет MaxLen операцией -= с WriteLength
195 Если (Write != OutLine)
197   Записывает в *Write++ значение TCHAR(' ')
200 Вызывает FMemory::Memmove(Write, Key.GetData(), sizeof(TCHAR) * Key.Len())
201 Обновляет Write операцией += с Key.Len()
202 Если (!Value.IsEmpty())
204   Записывает в *Write++ значение TCHAR('=')
205   Вызывает FMemory::Memmove(Write, Value.GetData(), sizeof(TCHAR) * Value.Len())
206   Обновляет Write операцией += с Value.Len()
```

<a id="sym-1198603"></a>

## FCommandLine::ApplyCommandLineAllowList

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 259 · function

```
void FCommandLine::ApplyCommandLineAllowList()
```

AST · строки 259–279

```
261 Если (ApprovedArgs.Num() == 0)
263   Объявляет — TArray<FString> Ignored;
264   Вызывает FCommandLine::Parse(OverrideList, ApprovedArgs, Ignored)
266 Если (FilterArgsForLogging.Num() == 0)
268   Объявляет — TArray<FString> Ignored;
269   Вызывает FCommandLine::Parse(FilterForLoggingList, FilterArgsForLogging, Ignored)
272 Вызывает FilterCLIUsingGrammarBasedParser(OriginalCmdLine, UE_ARRAY_COUNT(OriginalCmdLine), OriginalCmdLine, ApprovedArgs)
274 Вызывает FilterCLIUsingGrammarBasedParser(CmdLine, UE_ARRAY_COUNT(CmdLine), CmdLine, ApprovedArgs)
276 Вызывает FilterCLIUsingGrammarBasedParser(LoggingCmdLine, UE_ARRAY_COUNT(LoggingCmdLine), LoggingCmdLine, FilterArgsForLogging)
278 Вызывает FilterCLIUsingGrammarBasedParser(LoggingOriginalCmdLine, UE_ARRAY_COUNT(LoggingOriginalCmdLine), LoggingOriginalCmdLine, FilterArgsForLogging)
```

<a id="sym-1198604"></a>

## FCommandLine::FilterCommandLine

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 281 · function

```
TArray<FString> FCommandLine::FilterCommandLine(TCHAR * CommandLine)
```

AST · строки 281–306

```
283 Объявляет — TArray<FString> Ignored;
284 Объявляет — TArray<FString> ParsedList;
286 Вызывает FCommandLine::Parse(CommandLine, ParsedList, Ignored)
288 Цикл — for (int32 Index = 0; Index < ParsedList.Num(); Index++)
290   Объявляет — bool bFound = false;
291   Перебор — for (auto ApprovedArg : ApprovedArgs)
293     Если (ParsedList[Index].StartsWith(ApprovedArg))
295       Записывает в bFound значение true
296       Выходит из ближайшего цикла или switch — break;
299   Если (!bFound)
301     Вызывает ParsedList.RemoveAt(Index)
302     Операция — Index--
305 Возвращает ParsedList
```

<a id="sym-1198605"></a>

## FCommandLine::FilterCommandLineForLogging

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 308 · function

```
TArray<FString> FCommandLine::FilterCommandLineForLogging(TCHAR * CommandLine)
```

AST · строки 308–328

```
310 Объявляет — TArray<FString> Ignored;
311 Объявляет — TArray<FString> ParsedList;
313 Вызывает FCommandLine::Parse(CommandLine, ParsedList, Ignored)
315 Цикл — for (int32 Index = 0; Index < ParsedList.Num(); Index++)
317   Перебор — for (auto Filter : FilterArgsForLogging)
319     Если (ParsedList[Index].StartsWith(Filter))
321       Вызывает ParsedList.RemoveAt(Index)
322       Операция — Index--
323       Выходит из ближайшего цикла или switch — break;
327 Возвращает ParsedList
```

<a id="sym-1198606"></a>

## FCommandLine::BuildCommandLineAllowList

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 330 · function

```
void FCommandLine::BuildCommandLineAllowList(TCHAR * CommandLine,uint32 ArrayCount,const TArray<FString> & FilteredArgs)
```

AST · строки 330–350

```
332 Вызывает check(ArrayCount > 0)
334 Вызывает FMemory::Memzero(CommandLine, sizeof(TCHAR) * ArrayCount)
336 Объявляет — uint32 StartIndex = 0;
337 Перебор — for (auto Arg : FilteredArgs)
339   Если ((StartIndex + Arg.Len() + 2) < ArrayCount)
341     Если (StartIndex != 0)
343       Записывает в CommandLine[StartIndex++] значение TEXT(' ')
345     Записывает в CommandLine[StartIndex++] значение TEXT('-')
346     Вызывает FCString::Strncpy(&CommandLine[StartIndex], *Arg, ArrayCount - StartIndex)
347     Обновляет StartIndex операцией += с Arg.Len()
```

<a id="sym-1198607"></a>

## FCommandLine::RegisterArgument

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 353 · function

```
void FCommandLine::RegisterArgument(FStringView Name,ECommandLineArgumentFlags Flags,FStringView Description)
```

AST · строки 353–363

```
355 Если ((Flags & ECommandLineArgumentFlags::AllContexts) == ECommandLineArgumentFlags::None)
357   Завершает вызов без значения
360 Объявляет — FRegisteredArgData& RegisteredArg = RegisteredArgs.FindOrAdd(FString(Name));
361 Обновляет RegisteredArg.Flags операцией |= с Flags
362 Записывает в RegisteredArg.Description значение Description
```

<a id="sym-1198608"></a>

## FCommandLine::AddToSubprocessCommandLine_Internal

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 365 · function

```
void FCommandLine::AddToSubprocessCommandLine_Internal(const TCHAR * Param,ECommandLineArgumentFlags ApplicationContextFlags)
```

AST · строки 365–375

```
367 Объявляет — FString& SubprocessCommandLine = GetSubprocessCommandLine_Internal(ApplicationContextFlags);
369 Вызывает check( Param != NULL )
370 Если (Param[0] != ' ')
372   Обновляет SubprocessCommandLine операцией += с TEXT(" ")
374 Обновляет SubprocessCommandLine операцией += с Param
```

<a id="sym-1198609"></a>

## FCommandLine::AddToSubprocessCommandLine

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 377 · function

```
void FCommandLine::AddToSubprocessCommandLine(const TCHAR * Param,ECommandLineArgumentFlags ApplicationContextFlags)
```

AST · строки 377–385

```
379 Если ((ApplicationContextFlags & ECommandLineArgumentFlags::AllContexts) == ECommandLineArgumentFlags::None)
381   Завершает вызов без значения
384 Вызывает AddToSubprocessCommandLine_Internal(Param, ApplicationContextFlags)
```

<a id="sym-1198610"></a>

## FCommandLine::BuildSubprocessCommandLine

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 387 · function

```
void FCommandLine::BuildSubprocessCommandLine(ECommandLineArgumentFlags ApplicationContextFlags,bool bOnlyInherited,FStringBuilderBase & OutCommandline)
```

AST · строки 387–438

```
389 Если ((ApplicationContextFlags & ECommandLineArgumentFlags::AllContexts) == ECommandLineArgumentFlags::None)
391   Завершает вызов без значения
394 Если (!bOnlyInherited)
397   Цикл — for (int ContextPermutation = 1; ContextPermutation < (int)ECommandLineArgumentFlags::AllContexts; ++ContextPermutation)
399     Если (ContextPermutation & (int)ApplicationContextFlags)
401       Вызывает OutCommandline.Append(GetSubprocessCommandLine_Internal((ECommandLineArgumentFlags)ContextPermutation))
404   Вызывает OutCommandline.Append(GetSubprocessCommandLine_Internal(ECommandLineArgumentFlags::AllContexts))
408 Объявляет — const TCHAR* Stream = Get();
409 Объявляет — FString NextToken;
410 Цикл с условием — while (FParse::Token(Stream, NextToken, false))
412   Если (NextToken.StartsWith(TEXT("-")))
414     Объявляет — FStringView NextTokenView(NextToken);
415     Вызывает NextTokenView.RightChopInline(1)
416     Перебор — for (const TPair<FString, FRegisteredArgData>& RegisteredArg : RegisteredArgs)
418       Если ((RegisteredArg.Value.Flags & ECommandLineArgumentFlags::Inherit) != ECommandLineArgumentFlags::Inherit)
420         Переходит к следующей итерации — continue;
423       Если (((RegisteredArg.Value.Flags & ApplicationContextFlags) != ECommandLineArgumentFlags::None) && NextTokenView.StartsWith(RegisteredArg.Key))
425         Если ((NextTokenView.Len() == RegisteredArg.Key.Len()) || (NextTokenView[RegisteredArg.Key.Len()] == TCHAR('=')))
427           Если (OutCommandline.Len() != 0)
429             Вызывает OutCommandline.AppendChar(TCHAR(' '))
431           Вызывает OutCommandline.Append(NextToken)
432           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1198611"></a>

## FCommandLine::RemoveExeName

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 443 · function

```
const TCHAR * FCommandLine::RemoveExeName(const TCHAR * InCmdLine)
```

AST · строки 443–468

```
446 Если ( *InCmdLine=='\"' )
448   Операция — InCmdLine++
449   Цикл с условием — while( *InCmdLine && *InCmdLine!='\"' )
451     Операция — InCmdLine++
453   Если ( *InCmdLine )
455     Операция — InCmdLine++
458 Цикл с условием — while( *InCmdLine && *InCmdLine!=' ' )
460   Операция — InCmdLine++
463 Цикл с условием — while (*InCmdLine == ' ')
465   Операция — InCmdLine++
467 Возвращает InCmdLine
```

<a id="sym-1198612"></a>

## FCommandLine::Parse

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 479 · function

```
void FCommandLine::Parse(const TCHAR * InCmdLine,TArray<FString> & Tokens,TArray<FString> & Switches)
```

AST · строки 479–494

```
481 Объявляет — FString NextToken;
482 Цикл с условием — while (FParse::Token(InCmdLine, NextToken, false))
484   Если ((**NextToken == TCHAR('-')))
486     Вызывает Switches.Add(NextToken.Mid(1))
487     Вызывает Tokens.Add(NextToken.Right(NextToken.Len() - 1))
489   Иначе
491     Вызывает Tokens.Add(MoveTemp(NextToken))
```

<a id="sym-1198613"></a>

## BuildFromArgVImpl

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 497 · function

```
FString BuildFromArgVImpl(const CharType * Prefix,int32 ArgC,CharType * ArgV[],const CharType * Suffix)
```

AST · строки 497–539

```
499 Объявляет — FString Result;
502 Цикл — for (int32 Arg = 1; Arg < ArgC; Arg++)
504   Объявляет — FString ThisArg = ArgV[Arg];
505   Если (ThisArg.Contains(TEXT(" ")) && !ThisArg.Contains(TEXT("\"")))
507     Объявляет — int32 EqualsAt = ThisArg.Find(TEXT("="));
508     Если (EqualsAt > 0 && ThisArg.Find(TEXT(" ")) > EqualsAt)
510       Записывает в ThisArg значение ThisArg.Left(EqualsAt + 1) + FString("\"") + ThisArg.RightChop(EqualsAt + 1) + FString("\"")
513     Иначе
515       Записывает в ThisArg значение FString("\"") + ThisArg + FString("\"")
519   Обновляет Result операцией += с ThisArg
521   Если (Arg + 1 < ArgC)
523     Обновляет Result операцией += с TEXT(" ")
528 Если (Prefix)
530   Записывает в Result значение FString::Printf(TEXT("%s %s"), StringCast<TCHAR>(Prefix).Get(), *Result)
533 Если (Suffix)
535   Записывает в Result значение FString::Printf(TEXT("%s %s"), *Result, StringCast<TCHAR>(Suffix).Get())
538 Возвращает Result
```

<a id="sym-1198614"></a>

## FCommandLine::BuildFromArgV

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 541 · function

```
FString FCommandLine::BuildFromArgV(const WIDECHAR * Prefix,int32 ArgC,WIDECHAR * ArgV[],const WIDECHAR * Suffix)
```

Возвращает результат BuildFromArgVImpl с аргументами Prefix, ArgC, ArgV, Suffix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает BuildFromArgVImpl(Prefix, ArgC, ArgV, Suffix)
```

<a id="sym-1198615"></a>

## FCommandLine::BuildFromArgV

Source/Runtime/Core/Private/Misc/CommandLine.cpp, строка 546 · function

```
FString FCommandLine::BuildFromArgV(const ANSICHAR * Prefix,int32 ArgC,ANSICHAR * ArgV[],const ANSICHAR * Suffix)
```

Возвращает результат BuildFromArgVImpl с аргументами Prefix, ArgC, ArgV, Suffix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает BuildFromArgVImpl(Prefix, ArgC, ArgV, Suffix)
```

<a id="sym-1198616"></a>

## UE::ComparisonUtility::CompareWithNumericSuffix

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 11 · function

```
int32 UE::ComparisonUtility::CompareWithNumericSuffix(FName A,FName B)
```

AST · строки 11–14

```
13 Возвращает CompareWithNumericSuffix(FNameBuilder(A).ToView(), FNameBuilder(B).ToView())
```

<a id="sym-1198617"></a>

## UE::ComparisonUtility::CompareWithNumericSuffix

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 16 · function

```
int32 UE::ComparisonUtility::CompareWithNumericSuffix(FStringView A,FStringView B)
```

AST · строки 16–78

```
18 Объявляет — auto SplitNumericSuffix = [](FStringView Full, FStringView& OutPrefix, int64& OutSuffix) { int32 NumDigits = 0; OutSuffix = 0; if (!Full.IsEmpty()) { int32 Magnitude = 1; const TCHAR* FullStart = Full.GetData(); for (const TCHAR* C = FullStart + Full.Len() - 1; C >= FullStart && FChar::IsDigit(*C); --C) { OutSuffix += FChar::ConvertCharDigitToInt(*C) * Magnitude; Magnitude *= 10; ++NumDigits; } } static constexpr int32 MaxDigitsInt64 = 19; if (NumDigits > MaxDigitsInt64) { // Too large to process as a number NumDigits = 0; } if (NumDigits > 0) { OutPrefix = Full.LeftChop(NumDigits); // OutSuffix has already been set by the parsing loop above } else { OutPrefix = Full; OutSuffix = INDEX_NONE; } };
53 Объявляет — FStringView APrefix;
54 Объявляет — int64 ASuffix = 0;
55 Вызывает SplitNumericSuffix(A, APrefix, ASuffix)
57 Объявляет — FStringView BPrefix;
58 Объявляет — int64 BSuffix = 0;
59 Вызывает SplitNumericSuffix(B, BPrefix, BSuffix)
62 Объявляет — const int32 PrefixResult = APrefix.Compare(BPrefix, ESearchCase::IgnoreCase);
63 Если (PrefixResult != 0)
65   Возвращает PrefixResult
69 Если (ASuffix < BSuffix)
71   Возвращает -1
73 Если (ASuffix > BSuffix)
75   Возвращает 1
77 Возвращает 0
```

<a id="sym-1198618"></a>

## UE::ComparisonUtility::CompareWithNumericSuffix::__anon998b41150102

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 19 · function

```
UE::ComparisonUtility::CompareWithNumericSuffix::__anon998b41150102(FStringView Full, FStringView& OutPrefix, int64& OutSuffix)
```

Лямбда AST · строки 19–51

```
18 Захват лямбды — []
20 Объявляет — int32 NumDigits = 0;
21 Записывает в OutSuffix значение 0
22 Если (!Full.IsEmpty())
24   Объявляет — int32 Magnitude = 1;
25   Объявляет — const TCHAR* FullStart = Full.GetData();
26   Цикл — for (const TCHAR* C = FullStart + Full.Len() - 1; C >= FullStart && FChar::IsDigit(*C); --C)
28     Обновляет OutSuffix операцией += с FChar::ConvertCharDigitToInt(*C) * Magnitude
29     Обновляет Magnitude операцией *= с 10
30     Операция — ++NumDigits
34 Объявляет — static constexpr int32 MaxDigitsInt64 = 19;
35 Если (NumDigits > MaxDigitsInt64)
38   Записывает в NumDigits значение 0
41 Если (NumDigits > 0)
43   Записывает в OutPrefix значение Full.LeftChop(NumDigits)
46 Иначе
48   Записывает в OutPrefix значение Full
49   Записывает в OutSuffix значение INDEX_NONE
```

<a id="sym-1198619"></a>

## UE::ComparisonUtility::CompareNaturalOrder

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 80 · function

```
int32 UE::ComparisonUtility::CompareNaturalOrder(FStringView A,FStringView B)
```

AST · строки 80–170

```
82 Объявляет — auto BothAscii = [](TCHAR C1, TCHAR C2) -> bool { return ((static_cast<uint32>(C1) | static_cast<uint32>(C2)) & 0xffffff80) == 0; };
87 Объявляет — auto ConsumeNumber = [](const TCHAR*& Str) -> int64 { bool bOverflow = false; uint64 Number = 0; TCHAR C = *Str; do { Number *= 10; Number += FChar::ConvertCharDigitToInt(C); bOverflow = bOverflow || Number > static_cast<uint64>(MAX_int64); Str++; C = *Str; } while (FChar::IsDigit(C)); if (bOverflow) { // Too large to process as a number Number = INDEX_NONE; } return Number; };
111 Объявляет — const TCHAR* StringA = A.GetData();
112 Объявляет — const TCHAR* StringB = B.GetData();
114 Цикл с условием — while (true)
116   Объявляет — TCHAR CharA = *StringA;
117   Объявляет — TCHAR CharB = *StringB;
120   Если (FChar::IsUnderscore(CharA))
122     Операция — StringA++
123     Переходит к следующей итерации — continue;
127   Если (FChar::IsUnderscore(CharB))
129     Операция — StringB++
130     Переходит к следующей итерации — continue;
134   Если (FChar::IsDigit(CharA) && FChar::IsDigit(CharB))
136     Объявляет — const int64 IntA = ConsumeNumber(StringA);
137     Объявляет — const int64 IntB = ConsumeNumber(StringB);
139     Если (IntA != IntB)
141       Возвращает IntA < IntB ? -1 : 1
144     Переходит к следующей итерации — continue;
146   Иначе
146     Если (CharA == CharB)
149       Если (CharA == TCHAR('\0'))
152         Возвращает A.Len() == B.Len() ? 0 : A.Len() < B.Len() ? -1 : 1
155     Иначе
155       Если (BothAscii(CharA, CharB))
157         Если (int32 Diff = FChar::ToUnsigned(FChar::ToLower(CharA)) - FChar::ToUnsigned(FChar::ToLower(CharB)))
159           Возвращает Diff
162       Иначе
164         Возвращает FChar::ToUnsigned(CharA) - FChar::ToUnsigned(CharB)
167   Операция — StringA++
168   Операция — StringB++
```

<a id="sym-1198620"></a>

## UE::ComparisonUtility::CompareNaturalOrder::__anon998b41150202

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 83 · function

```
bool UE::ComparisonUtility::CompareNaturalOrder::__anon998b41150202(TCHAR C1, TCHAR C2)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает ((static_cast<uint32>(C1) | static_cast<uint32>(C2)) & 0xffffff80) == 0
```

<a id="sym-1198621"></a>

## UE::ComparisonUtility::CompareNaturalOrder::__anon998b41150302

Source/Runtime/Core/Private/Misc/ComparisonUtility.cpp, строка 88 · function

```
int64 UE::ComparisonUtility::CompareNaturalOrder::__anon998b41150302(const TCHAR*& Str)
```

Лямбда AST · строки 88–109

```
87 Захват лямбды — []
89 Объявляет — bool bOverflow = false;
90 Объявляет — uint64 Number = 0;
91 Объявляет — TCHAR C = *Str;
92 Тело цикла — do
94   Обновляет Number операцией *= с 10
95   Обновляет Number операцией += с FChar::ConvertCharDigitToInt(C)
97   Записывает в bOverflow значение bOverflow || Number > static_cast<uint64>(MAX_int64)
98   Операция — Str++
99   Записывает в C значение *Str
92 Условие продолжения — (FChar::IsDigit(C))
102 Если (bOverflow)
105   Записывает в Number значение INDEX_NONE
108 Возвращает Number
```

<a id="sym-1198622"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 31 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogCompression,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1198623"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogCompression)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1198624"></a>

## zalloc

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 43 · function

```
void * zalloc(void * opaque,unsigned int size,unsigned int num)
```

Возвращает результат FMemory::Malloc с аргументами size * num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FMemory::Malloc(size * num)
```

<a id="sym-1198625"></a>

## zfree

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 48 · function

```
void zfree(void * opaque,void * p)
```

Передаёт управление FMemory::Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FMemory::Free(p)
```

<a id="sym-1198626"></a>

## appZLIBVersion

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 53 · function

```
const uint32 appZLIBVersion()
```

Возвращает результат uint32 с аргументами ZLIB_VERNUM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает uint32(ZLIB_VERNUM)
```

<a id="sym-1198627"></a>

## appGZIPVersion

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 58 · function

```
uint32 appGZIPVersion()
```

Возвращает результат uint32 с аргументами ZLIB_VERNUM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает uint32(ZLIB_VERNUM)
```

<a id="sym-1198628"></a>

## GetZlibCompressionLevel

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 64 · function

```
int GetZlibCompressionLevel(const ECompressionFlags CompressionFlags)
```

AST · строки 64–69

```
66 Возвращает (CompressionFlags & COMPRESS_BiasSize) ? Z_BEST_COMPRESSION : (CompressionFlags & COMPRESS_BiasSpeed) ? Z_BEST_SPEED : Z_DEFAULT_COMPRESSION
```

<a id="sym-1198629"></a>

## GetLZ4HCCompressionLevel

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 71 · function

```
int GetLZ4HCCompressionLevel(const ECompressionFlags CompressionFlags)
```

AST · строки 71–76

```
73 Возвращает (CompressionFlags & COMPRESS_BiasSize) ? LZ4HC_CLEVEL_MAX : (CompressionFlags & COMPRESS_BiasSpeed) ? LZ4HC_CLEVEL_MIN : LZ4HC_CLEVEL_DEFAULT
```

<a id="sym-1198630"></a>

## appCompressMemoryZLIB

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 89 · function

```
bool appCompressMemoryZLIB(void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,int32 BitWindow,int32 CompLevel)
```

AST · строки 89–155

```
91 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appCompressMemoryZLIB)
92 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Compress Memory ZLIB"), STAT_appCompressMemoryZLIB, STATGROUP_Compression)
94 Вызывает ensureMsgf(CompLevel >= Z_DEFAULT_COMPRESSION, TEXT("CompLevel must be >= Z_DEFAULT_COMPRESSION"))
95 Вызывает ensureMsgf(CompLevel <= Z_BEST_COMPRESSION, TEXT("CompLevel must be <= Z_BEST_COMPRESSION"))
97 Записывает в CompLevel значение FMath::Clamp(CompLevel, Z_DEFAULT_COMPRESSION, Z_BEST_COMPRESSION)
101 Если (BitWindow == 0 || BitWindow == DEFAULT_ZLIB_BIT_WINDOW)
103   Если (!IntFitsIn<uLongf>(CompressedSize) || !IntFitsIn<uLong>(UncompressedSize))
106     Вызывает UE_LOGF(LogCompression, Error, "Requested a ZLIB compression that doesn't fit in uLong bits")
107     Возвращает false
109   Объявляет — uLongf ZCompressedSize = (uLongf)CompressedSize;
110   Объявляет — uLong ZUncompressedSize = (uLong)UncompressedSize;
111   Объявляет — bool bOperationSucceeded = compress2((uint8*)CompressedBuffer, &ZCompressedSize, (const uint8*)UncompressedBuffer, ZUncompressedSize, CompLevel) == Z_OK ? true : false;
112   Записывает в CompressedSize значение ZCompressedSize
113   Возвращает bOperationSucceeded
115 Иначе
118   Объявляет — z_stream stream;
120   Если (!IntFitsIn<decltype(stream.avail_out)>(CompressedSize) || !IntFitsIn<decltype(stream.avail_in)>(UncompressedSize))
123     Вызывает UE_LOGF(LogCompression, Error, "Requested a ZLIB compression that doesn't fit in uInt bits")
124     Возвращает false
127   Записывает в stream.next_in значение (Bytef*)UncompressedBuffer
128   Записывает в stream.avail_in значение (uInt)UncompressedSize
129   Записывает в stream.next_out значение (Bytef*)CompressedBuffer
130   Записывает в stream.avail_out значение (uInt)CompressedSize
131   Записывает в stream.zalloc значение &zalloc
132   Записывает в stream.zfree значение &zfree
133   Записывает в stream.opaque значение Z_NULL
135   Объявляет — bool bOperationSucceeded = false;
137   Если (ensure(Z_OK == deflateInit2(&stream, CompLevel, Z_DEFLATED, BitWindow, MAX_MEM_LEVEL, Z_DEFAULT_STRATEGY)))
139     Если (ensure(Z_STREAM_END == deflate(&stream, Z_FINISH)))
141       Записывает в CompressedSize значение stream.total_out
142       Если (ensure(Z_OK == deflateEnd(&stream)))
144         Записывает в bOperationSucceeded значение true
147     Иначе
149       Вызывает deflateEnd(&stream)
153   Возвращает bOperationSucceeded
```

<a id="sym-1198631"></a>

## appCompressMemoryGZIP

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 157 · function

```
bool appCompressMemoryGZIP(void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,int CompressionLevel)
```

AST с фрагментами · строки 157–218

```
159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appCompressMemoryGZIP)
160 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "Compress Memory GZIP" ), STAT_appCompressMemoryGZIP, STATGROUP_Compression )
162 Объявляет — z_stream gzipstream;
163 Записывает в gzipstream.zalloc значение &zalloc
164 Записывает в gzipstream.zfree значение &zfree
165 Записывает в gzipstream.opaque значение Z_NULL
167 Если (!IntFitsIn<decltype(gzipstream.avail_in)>(UncompressedSize) || !IntFitsIn<decltype(gzipstream.avail_out)>(CompressedSize))
170   Вызывает UE_LOGF(LogCompression, Error, "Requested a ZLIB compression that doesn't fit in uInt bits")
171   Возвращает false
175 Записывает в gzipstream.next_in значение (uint8*)UncompressedBuffer
176 Записывает в gzipstream.avail_in значение UncompressedSize
179 Объявляет — int windowsBits = 15;
180 Объявляет — int GZIP_ENCODING = 16;
181 Объявляет — int InitError = deflateInit2( &gzipstream, CompressionLevel, Z_DEFLATED, windowsBits | GZIP_ENCODING, MAX_MEM_LEVEL, Z_DEFAULT_STRATEGY );
189 Если (InitError != Z_OK)
191   Вызывает UE_LOGF(LogCompression, Error, "Failed to init ZLIB - error code %d", InitError)
192   Возвращает false
194 Операция — ON_SCOPE_EXIT { int EndError = deflateEnd(&gzipstream)
197 Если (EndError != Z_OK)
199   Вызывает UE_LOGF(LogCompression, Warning, "Failed to shut down ZLIB - error code %d", EndError)
```

<a id="sym-1198632"></a>

## appCompressMemoryBoundGZIP

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 220 · function

```
int appCompressMemoryBoundGZIP(int32 UncompressedSize)
```

AST · строки 220–243

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appCompressMemoryBoundGZIP)
223 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Compress Memory Bound GZIP"), STAT_appCompressMemoryBoundGZIP, STATGROUP_Compression)
224 Объявляет — z_stream gzipstream;
225 Записывает в gzipstream.zalloc значение &zalloc
226 Записывает в gzipstream.zfree значение &zfree
227 Записывает в gzipstream.opaque значение Z_NULL
229 Объявляет — int windowsBits = 15;
230 Объявляет — int GZIP_ENCODING = 16;
231 Вызывает deflateInit2( &gzipstream, Z_DEFAULT_COMPRESSION, Z_DEFLATED, windowsBits | GZIP_ENCODING, MAX_MEM_LEVEL, Z_DEFAULT_STRATEGY)
239 Объявляет — const unsigned long GzipHeaderLength = 12;
240 Объявляет — int RequiredSize = deflateBound(&gzipstream, UncompressedSize) + GzipHeaderLength;
241 Вызывает deflateEnd(&gzipstream)
242 Возвращает RequiredSize
```

<a id="sym-1198633"></a>

## appUncompressMemoryGZIP

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 255 · function

```
bool appUncompressMemoryGZIP(void * UncompressedBuffer,int64 UncompressedSize,const void * CompressedBuffer,int64 CompressedSize)
```

AST с фрагментами · строки 255–312

```
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appUncompressMemoryGZIP)
258 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Uncompress Memory GZIP"), STAT_appUncompressMemoryGZIP, STATGROUP_Compression)
260 Если (!IntFitsIn<decltype(z_stream::avail_in)>(UncompressedSize) || !IntFitsIn<decltype(z_stream::avail_out)>(CompressedSize))
263   Вызывает UE_LOGF(LogCompression, Error, "GZIP compression: can't fit in unsigned long: 0x%llx or 0x%llx", UncompressedSize, CompressedSize)
264   Возвращает false
268 Объявляет — unsigned long ZCompressedSize = CompressedSize;
269 Объявляет — unsigned long ZUncompressedSize = UncompressedSize;
271 Объявляет — z_stream stream;
272 Записывает в stream.zalloc значение &zalloc
273 Записывает в stream.zfree значение &zfree
274 Записывает в stream.opaque значение Z_NULL
275 Записывает в stream.next_in значение (uint8*)CompressedBuffer
276 Записывает в stream.avail_in значение ZCompressedSize
277 Записывает в stream.next_out значение (uint8*)UncompressedBuffer
278 Записывает в stream.avail_out значение ZUncompressedSize
280 Объявляет — int32 Result = inflateInit2(&stream, 16 + MAX_WBITS);
282 Если (Result != Z_OK)
283   Возвращает false
286 Записывает в Result значение inflate(&stream, Z_FINISH)
287 Если (Result == Z_STREAM_END)
289   Записывает в ZUncompressedSize значение stream.total_out
292 Объявляет — int32 EndResult = inflateEnd(&stream);
293 Если (Result >= Z_OK)
295   Записывает в Result значение EndResult
299 Вызывает UE_CLOGF(Result == Z_MEM_ERROR, LogCompression, Warning, "appUncompressMemoryGZIP failed: Error: Z_MEM_ERROR, not enough memory!")
300 Вызывает UE_CLOGF(Result == Z_BUF_ERROR, LogCompression, Warning, "appUncompressMemoryGZIP failed: Error: Z_BUF_ERROR, not enough room in the output buffer!")
301 Вызывает UE_CLOGF(Result == Z_DATA_ERROR, LogCompression, Warning, "appUncompressMemoryGZIP failed: Error: Z_DATA_ERROR, input data was corrupted or incomplete!")
303 Объявляет — bool bOperationSucceeded = (Result == Z_OK);
306 Если (UncompressedSize != ZUncompressedSize)
308   Вызывает UE_LOG(LogCompression, Warning, TEXT("appUncompressMemoryGZIP failed: Mismatched uncompressed size. Expected: %" INT64_FMT ", Got:%ld. Result: %d"), UncompressedSize, ZUncompressedSize, Result)
309   Записывает в bOperationSucceeded значение false
311 Возвращает bOperationSucceeded
```

<a id="sym-1198634"></a>

## appUncompressMemoryZLIB

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 324 · function

```
bool appUncompressMemoryZLIB(void * UncompressedBuffer,int64 UncompressedSize,const void * CompressedBuffer,int64 CompressedSize,int32 BitWindow)
```

AST с фрагментами · строки 324–386

```
326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appUncompressMemoryZLIB)
327 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT( "Uncompress Memory ZLIB" ), STAT_appUncompressMemoryZLIB, STATGROUP_Compression )
329 Если (!IntFitsIn<decltype(z_stream::avail_in)>(UncompressedSize) || !IntFitsIn<decltype(z_stream::avail_out)>(CompressedSize))
332   Вызывает UE_LOGF(LogCompression, Error, "ZLIB compression: can't fit in unsigned long: 0x%llx or 0x%llx", UncompressedSize, CompressedSize)
333   Возвращает false
337 Объявляет — unsigned long ZCompressedSize = CompressedSize;
338 Объявляет — unsigned long ZUncompressedSize = UncompressedSize;
340 Объявляет — z_stream stream;
341 Записывает в stream.zalloc значение &zalloc
342 Записывает в stream.zfree значение &zfree
343 Записывает в stream.opaque значение Z_NULL
344 Записывает в stream.next_in значение (uint8*)CompressedBuffer
345 Записывает в stream.avail_in значение ZCompressedSize
346 Записывает в stream.next_out значение (uint8*)UncompressedBuffer
347 Записывает в stream.avail_out значение ZUncompressedSize
349 Если (BitWindow == 0)
351   Записывает в BitWindow значение DEFAULT_ZLIB_BIT_WINDOW
354 Объявляет — int32 Result = inflateInit2(&stream, BitWindow);
356 Если (Result != Z_OK)
357   Возвращает false
360 Записывает в Result значение inflate(&stream, Z_FINISH)
361 Если (Result == Z_STREAM_END)
363   Записывает в ZUncompressedSize значение stream.total_out
366 Объявляет — int32 EndResult = inflateEnd(&stream);
367 Если (Result >= Z_OK)
369   Записывает в Result значение EndResult
373 Вызывает UE_CLOGF(Result == Z_MEM_ERROR, LogCompression, Warning, "appUncompressMemoryZLIB failed: Error: Z_MEM_ERROR, not enough memory! (%ls)", UTF8_TO_TCHAR(stream.msg))
374 Вызывает UE_CLOGF(Result == Z_BUF_ERROR, LogCompression, Warning, "appUncompressMemoryZLIB failed: Error: Z_BUF_ERROR, not enough room in the output buffer! (%ls)", UTF8_TO_TCHAR(stream.msg))
375 Вызывает UE_CLOGF(Result == Z_DATA_ERROR, LogCompression, Warning, "appUncompressMemoryZLIB failed: Error: Z_DATA_ERROR, input data was corrupted or incomplete! (%ls)", UTF8_TO_TCHAR(stream.msg))
377 Объявляет — bool bOperationSucceeded = (Result == Z_OK);
380 Если ( UncompressedSize != ZUncompressedSize )
382   Вызывает UE_LOG( LogCompression, Warning, TEXT("appUncompressMemoryZLIB failed: Mismatched uncompressed size. Expected: %" INT64_FMT ", Got:%ld. Result: %d"), UncompressedSize, ZUncompressedSize, Result )
383   Записывает в bOperationSucceeded значение false
385 Возвращает bOperationSucceeded
```

<a id="sym-1198635"></a>

## appUncompressMemoryStreamZLIB

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 388 · function

```
bool appUncompressMemoryStreamZLIB(void * UncompressedBuffer,int64 UncompressedSize,IMemoryReadStream * Stream,int64 StreamOffset,int64 CompressedSize,int32 BitWindow)
```

AST · строки 388–458

```
390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(appUncompressMemoryStreamZLIB)
391 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Uncompress Memory ZLIB"), STAT_appUncompressMemoryZLIB, STATGROUP_Compression)
393 Объявляет — int64 ChunkOffset = 0;
394 Объявляет — int64 ChunkSize = 0;
395 Объявляет — const void* ChunkMemory = Stream->Read(ChunkSize, StreamOffset + ChunkOffset, CompressedSize);
396 Обновляет ChunkOffset операцией += с ChunkSize
398 Если (!IntFitsIn<decltype(z_stream::avail_in)>(ChunkSize) || !IntFitsIn<decltype(z_stream::avail_out)>(UncompressedSize))
401   Вызывает UE_LOGF(LogCompression, Error, "ZLIB compression: can't fit in unsigned long: 0x%llx or 0x%llx", UncompressedSize, ChunkSize)
402   Возвращает false
405 Объявляет — z_stream stream;
406 Записывает в stream.zalloc значение &zalloc
407 Записывает в stream.zfree значение &zfree
408 Записывает в stream.opaque значение Z_NULL
409 Записывает в stream.next_in значение (uint8*)ChunkMemory
410 Записывает в stream.avail_in значение ChunkSize
411 Записывает в stream.next_out значение (uint8*)UncompressedBuffer
412 Записывает в stream.avail_out значение UncompressedSize
414 Если (BitWindow == 0)
416   Записывает в BitWindow значение DEFAULT_ZLIB_BIT_WINDOW
419 Объявляет — int32 Result = inflateInit2(&stream, BitWindow);
420 Если (Result != Z_OK)
421   Возвращает false
423 Цикл с условием — while (Result == Z_OK)
425   Если (stream.avail_in == 0u)
427     Записывает в ChunkMemory значение Stream->Read(ChunkSize, StreamOffset + ChunkOffset, CompressedSize - ChunkOffset)
428     Обновляет ChunkOffset операцией += с ChunkSize
429     Вызывает check(ChunkOffset <= CompressedSize)
431     Если (!IntFitsIn<decltype(z_stream::avail_in)>(ChunkSize))
433       Вызывает UE_LOGF(LogCompression, Error, "ZLIB compression: can't fit in unsigned long: 0x%llx", ChunkSize)
434       Возвращает false
437     Записывает в stream.next_in значение (uint8*)ChunkMemory
438     Записывает в stream.avail_in значение ChunkSize
441   Записывает в Result значение inflate(&stream, Z_SYNC_FLUSH)
444 Объявляет — int32 EndResult = inflateEnd(&stream);
445 Если (Result >= Z_OK)
447   Записывает в Result значение EndResult
451 Вызывает UE_CLOGF(Result == Z_MEM_ERROR, LogCompression, Warning, "appUncompressMemoryStreamZLIB failed: Error: Z_MEM_ERROR, not enough memory!")
452 Вызывает UE_CLOGF(Result == Z_BUF_ERROR, LogCompression, Warning, "appUncompressMemoryStreamZLIB failed: Error: Z_BUF_ERROR, not enough room in the output buffer!")
453 Вызывает UE_CLOGF(Result == Z_DATA_ERROR, LogCompression, Warning, "appUncompressMemoryStreamZLIB failed: Error: Z_DATA_ERROR, input data was corrupted or incomplete!")
455 Объявляет — bool bOperationSucceeded = (Result == Z_OK);
457 Возвращает bOperationSucceeded
```

<a id="sym-1198636"></a>

## FCompression::GetCompressorVersion

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 467 · function

```
uint32 FCompression::GetCompressorVersion(FName FormatName)
```

AST · строки 467–488

```
469 Если (FormatName == NAME_None || FormatName == NAME_LZ4)
471   Возвращает 0
473 Иначе
473   Если (FormatName == NAME_Zlib || FormatName == NAME_Gzip)
475     Возвращает appZLIBVersion()
477   Иначе
480     Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
481     Если (Format)
483       Возвращает Format->GetVersion()
487 Возвращает 0
```

<a id="sym-1198637"></a>

## FCompression::Init

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 490 · function

```
void FCompression::Init(void)
```

AST · строки 490–498

```
492 Объявляет — FScopeLock Lock(&CompressionFormatsCriticalSection);
495 Вызывает FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock()
```

<a id="sym-1198638"></a>

## FCompression::GetCompressionFormat

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 500 · function

```
ICompressionFormat * FCompression::GetCompressionFormat(FName FormatName,bool bErrorOnFailure)
```

AST · строки 500–545

```
502 Объявляет — FScopeLock Lock(&CompressionFormatsCriticalSection);
504 Объявляет — ICompressionFormat** ExistingFormat = CompressionFormats.Find(FormatName);
505 Если (ExistingFormat == nullptr)
507   Если ( FormatName == NAME_Oodle )
513     Вызывает FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock()
516   Объявляет — TArray<ICompressionFormat*> Features = IModularFeatures::Get().GetModularFeatureImplementations<ICompressionFormat>(COMPRESSION_FORMAT_FEATURE_NAME);
518   Перебор — for (ICompressionFormat* CompressionFormat : Features)
521     Если (CompressionFormat->GetCompressionFormatName() == FormatName)
524       Записывает в ExistingFormat значение &CompressionFormats.Add(FormatName, CompressionFormat)
525       Выходит из ближайшего цикла или switch — break;
529   Если (ExistingFormat == nullptr)
531     Если (bErrorOnFailure)
533       Вызывает UE_LOGF(LogCompression, Error, "FCompression::GetCompressionFormat - Unable to find a module or plugin for compression format %ls", *FormatName.ToString())
535     Иначе
537       Вызывает UE_LOGF(LogCompression, Display, "FCompression::GetCompressionFormat - Unable to find a module or plugin for compression format %ls", *FormatName.ToString())
539     Возвращает nullptr
543 Возвращает *ExistingFormat
```

<a id="sym-1198639"></a>

## FCompression::GetCompressionFormatFromDeprecatedFlags

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 547 · function

```
FName FCompression::GetCompressionFormatFromDeprecatedFlags(ECompressionFlags Flags)
```

AST · строки 547–563

```
549 Выбор ветви — switch (Flags & COMPRESS_DeprecatedFormatFlagsMask)
551   Ветка COMPRESS_ZLIB_DEPRECATED
552     Возвращает NAME_Zlib
553   Ветка COMPRESS_GZIP_DEPRECATED
554     Возвращает NAME_Gzip
556   Ветка COMPRESS_Custom_DEPRECATED
557     Возвращает NAME_Oodle
558   Ветка default
559     Выходит из ближайшего цикла или switch — break;
562 Возвращает NAME_None
```

<a id="sym-1198640"></a>

## FCompression::GetMaximumCompressedSize

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 565 · function

```
bool FCompression::GetMaximumCompressedSize(FName FormatName,int64 & OutMaxCompressedSize,int64 UncompressedSize,uintptr_t CompressionData)
```

AST · строки 565–594

```
567 Вызывает check(UncompressedSize >= 0)
568 Если (UncompressedSize < 0)
570   Записывает в OutMaxCompressedSize значение -1
571   Вызывает UE_LOGF(LogCompression, Error, "Negative value passed to GetMaximumCompressedSize (0x%llx)", UncompressedSize)
572   Возвращает false
575 Если (FormatName == NAME_None)
577   Записывает в OutMaxCompressedSize значение UncompressedSize
578   Возвращает true
580 Иначе
580   Если (FormatName == NAME_Oodle)
587     Записывает в OutMaxCompressedSize значение FOodleDataCompression::GetMaximumCompressedSize(UncompressedSize)
588     Возвращает true
593 Возвращает CompressMemoryBound(FormatName, OutMaxCompressedSize, UncompressedSize, CompressionData)
```

<a id="sym-1198641"></a>

## FCompression::CompressMemoryBound

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 596 · function

```
bool FCompression::CompressMemoryBound(FName FormatName,int64 & OutBufferSizeRequired,int64 UncompressedSize,uintptr_t CompressionData)
```

AST · строки 596–690

```
600 Записывает в OutBufferSizeRequired значение -1
602 Вызывает check(UncompressedSize >= 0)
603 Если (UncompressedSize < 0)
605   Вызывает UE_LOGF(LogCompression, Error, "Negative value passed to CompressMemoryBound (0x%llx)", UncompressedSize)
606   Возвращает false
609 Если (FormatName == NAME_None)
611   Записывает в OutBufferSizeRequired значение UncompressedSize
612   Возвращает true
614 Иначе
614   Если (FormatName == NAME_Zlib)
616     Если (!IntFitsIn<uLong>(UncompressedSize))
618       Вызывает UE_LOGF(LogCompression, Error, "Zlib doesn't support >32 bit sizes (0x%llx)", UncompressedSize)
619       Возвращает false
623     Если (CompressionData == 0 || CompressionData == DEFAULT_ZLIB_BIT_WINDOW)
625       Записывает в OutBufferSizeRequired значение compressBound(UncompressedSize)
627     Иначе
630       Записывает в OutBufferSizeRequired значение UncompressedSize + ((UncompressedSize + 7) >> 3) + ((UncompressedSize + 63) >> 6) + 5 + 6
631       Если (OutBufferSizeRequired < 0)
633         Вызывает UE_LOGF(LogCompression, Error, "Zlib CompressMemoryBound calculated negative value 0x%llx -> 0x%llx", UncompressedSize, OutBufferSizeRequired)
634         Возвращает false
637     Возвращает true
639   Иначе
639     Если (FormatName == NAME_Gzip)
641       Если (!IntFitsIn<int32>(UncompressedSize))
643         Вызывает UE_LOGF(LogCompression, Error, "Gzip doesn't support >32 bit sizes (0x%llx)", UncompressedSize)
644         Возвращает false
647       Записывает в OutBufferSizeRequired значение appCompressMemoryBoundGZIP((int32)UncompressedSize)
648       Если (OutBufferSizeRequired < 0)
650         Вызывает UE_LOGF(LogCompression, Error, "Gzip CompressMemoryBound calculated negative value 0x%llx -> 0x%llx", UncompressedSize, OutBufferSizeRequired)
651         Возвращает false
653       Возвращает true
655     Иначе
655       Если (FormatName == NAME_LZ4)
657         Если (UncompressedSize > LZ4_MAX_INPUT_SIZE)
659           Вызывает UE_LOGF(LogCompression, Error, "LZ4 doesn't support >32 bit sizes (0x%llx) max is 0x%x", UncompressedSize, LZ4_MAX_INPUT_SIZE)
660           Возвращает false
662         Записывает в OutBufferSizeRequired значение LZ4_compressBound((int)UncompressedSize)
663         Если (OutBufferSizeRequired < 0)
665           Вызывает UE_LOGF(LogCompression, Error, "LZ4 CompressMemoryBound calculated negative value 0x%llx -> 0x%llx", UncompressedSize, OutBufferSizeRequired)
666           Возвращает false
668         Возвращает true
671 Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
672 Если (!Format)
674   Возвращает false
677 Если (!Format->GetCompressedBufferSize(OutBufferSizeRequired, UncompressedSize, CompressionData))
679   Вызывает UE_LOGF(LogCompression, Error, "GetCompressedBufferSize for format %ls failed to return compression bound: check bits needed? (0x%llx)", *FormatName.ToString(), UncompressedSize)
680   Возвращает false
683 Если (OutBufferSizeRequired < 0)
685   Вызывает UE_LOGF(LogCompression, Error, "%ls CompressMemoryBound calculated negative value 0x%llx -> 0x%llx", *FormatName.ToString(), UncompressedSize, OutBufferSizeRequired)
686   Возвращает false
689 Возвращает true
```

<a id="sym-1198642"></a>

## FCompression::CompressMemoryBound

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 693 · function

```
int32 FCompression::CompressMemoryBound(FName FormatName,int32 UncompressedSize,ECompressionFlags Flags,int32 CompressionData)
```

AST · строки 693–705

```
695 Объявляет — int64 BufferSizeNeeded = 0;
696 Объявляет — bool bSucceeded = CompressMemoryBound(FormatName, BufferSizeNeeded, UncompressedSize, CompressionData);
697 Если (!bSucceeded || !IntFitsIn<int32>(BufferSizeNeeded))
700   Вызывает UE_LOGF(LogCompression, Fatal, "CompressMemoryBound failed, check sizes/format (%d, %ls)", UncompressedSize, *FormatName.ToString())
701   Возвращает -1
704 Возвращает (int32)BufferSizeNeeded
```

<a id="sym-1198643"></a>

## FCompression::CompressMemoryIfWorthDecompressing

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 708 · function

```
bool FCompression::CompressMemoryIfWorthDecompressing(FName FormatName,int32 MinBytesSaved,int32 MinPercentSaved,void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize,ECompressionFlags Flags,int32 CompressionData)
```

AST · строки 708–724

```
710 Объявляет — int64 CompressedSize64 = CompressedSize;
711 Объявляет — bool bWasCompressed = false;
712 Объявляет — bool bSucceeded = CompressMemoryIfWorthDecompressing(FormatName, bWasCompressed, MinBytesSaved, MinPercentSaved, CompressedBuffer, CompressedSize64, UncompressedBuffer, UncompressedSize, Flags, CompressionData);
715 Если (!bSucceeded || !IntFitsIn<int32>(CompressedSize64))
718   Вызывает UE_LOGF(LogCompression, Fatal, "CompressMemoryIfWorthDecompressing failed, check sizes/format (%d, %ls)", UncompressedSize, *FormatName.ToString())
719   Возвращает false
722 Записывает в CompressedSize значение (int32)CompressedSize64
723 Возвращает bWasCompressed
```

<a id="sym-1198644"></a>

## FCompression::CompressMemoryIfWorthDecompressing

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 726 · function

```
bool FCompression::CompressMemoryIfWorthDecompressing(FName FormatName,bool & bOutWasCompressed,int64 MinBytesSaved,int32 MinPercentSaved,void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,ECompressionFlags Flags,uintptr_t CompressionData)
```

AST · строки 726–810

```
729 Записывает в bOutWasCompressed значение false
730 Если (UncompressedSize < -1 || CompressedSize < -1)
733   Вызывает UE_LOGF(LogCompression, Error, "Negative value passed to CompressMemoryIfWorthDecompressing (0x%llx / 0x%llx)", UncompressedSize, CompressedSize)
734   Возвращает false
741 Если ( UncompressedSize <= MinBytesSaved )
747   Записывает в bOutWasCompressed значение false
748   Возвращает true
751 Объявляет — bool bNeedsWorthItCheck = false;
753 Если (FormatName == NAME_Oodle)
756   Записывает в bNeedsWorthItCheck значение false
758 Иначе
758   Если (FormatName == NAME_Zlib || FormatName == NAME_Gzip || FormatName == NAME_LZ4)
760     Записывает в bNeedsWorthItCheck значение true
762   Иначе
764     Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
766     Если ( ! Format )
768       Возвращает false
771     Записывает в bNeedsWorthItCheck значение ! Format->DoesOwnWorthDecompressingCheck()
774 Объявляет — bool bCompressSucceeded = CompressMemory(FormatName,CompressedBuffer,CompressedSize,UncompressedBuffer,UncompressedSize,Flags,CompressionData);
776 Если ( ! bCompressSucceeded )
779   Возвращает false
782 Если ( ! bNeedsWorthItCheck )
787   Записывает в bOutWasCompressed значение ( CompressedSize < UncompressedSize )
788   Возвращает true
799 Объявляет — int64 BytesSaved = UncompressedSize - CompressedSize;
800 Если ( BytesSaved < MinBytesSaved )
802   Записывает в bOutWasCompressed значение false
803   Возвращает true
808 Записывает в bOutWasCompressed значение BytesSaved * 100 >= UncompressedSize * MinPercentSaved
809 Возвращает true
```

<a id="sym-1198645"></a>

## FCompression::CompressMemory

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 812 · function

```
bool FCompression::CompressMemory(FName FormatName,void * CompressedBuffer,int32 & CompressedSize,const void * UncompressedBuffer,int32 UncompressedSize,ECompressionFlags Flags,int32 CompressionData)
```

AST с фрагментами · строки 812–827

```
814 Объявляет — int64 CompressedSize64 = CompressedSize;
815 Объявляет — bool bSucceeded = false;
816 Операция — UE_AUTORTFM_OPEN { bSucceeded = CompressMemory(FormatName, CompressedBuffer, CompressedSize64, UncompressedBuffer, UncompressedSize, Flags, CompressionData); }
820 Если (!IntFitsIn<int32>(CompressedSize64))
822   Вызывает UE_LOGF(LogCompression, Error, "Compressing 32 bit memory size ended up a 64 bit size! %d -> %lld", UncompressedSize, CompressedSize64)
823   Возвращает false
825 Записывает в CompressedSize значение (int32)CompressedSize64
826 Возвращает bSucceeded
```

<a id="sym-1198646"></a>

## FCompression::CompressMemory

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 829 · function

```
bool FCompression::CompressMemory(FName FormatName,void * CompressedBuffer,int64 & CompressedSize,const void * UncompressedBuffer,int64 UncompressedSize,ECompressionFlags Flags,uintptr_t CompressionData)
```

AST · строки 829–878

```
831 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompression::CompressMemory)
832 Объявляет — uint64 CompressorStartTime = FPlatformTime::Cycles64();
834 Объявляет — bool bCompressSucceeded = false;
836 Если (FormatName == NAME_Zlib)
839   Записывает в bCompressSucceeded значение appCompressMemoryZLIB(CompressedBuffer, CompressedSize, UncompressedBuffer, UncompressedSize, CompressionData, GetZlibCompressionLevel(Flags))
841 Иначе
841   Если (FormatName == NAME_Gzip)
844     Записывает в bCompressSucceeded значение appCompressMemoryGZIP(CompressedBuffer, CompressedSize, UncompressedBuffer, UncompressedSize, GetZlibCompressionLevel(Flags))
846   Иначе
846     Если (FormatName == NAME_LZ4)
849       Если (UncompressedSize > LZ4_MAX_INPUT_SIZE)
851         Вызывает UE_LOGF(LogCompression, Error, "LZ4 can't compress larger than 0x%x (passed 0x%llx)", LZ4_MAX_INPUT_SIZE, UncompressedSize)
852         Возвращает false
855       Записывает в CompressedSize значение LZ4_compress_HC((const char*)UncompressedBuffer, (char*)CompressedBuffer, UncompressedSize, CompressedSize, GetLZ4HCCompressionLevel(Flags))
856       Записывает в bCompressSucceeded значение CompressedSize > 0
858     Иначе
862       Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
863       Если (Format)
865         Записывает в bCompressSucceeded значение Format->Compress(CompressedBuffer, CompressedSize, UncompressedBuffer, UncompressedSize, CompressionData, Flags)
870 Обновляет CompressorTimeCycles операцией += с FPlatformTime::Cycles64() - CompressorStartTime
871 Если ( bCompressSucceeded )
873   Обновляет CompressorSrcBytes операцией += с UncompressedSize
874   Обновляет CompressorDstBytes операцией += с CompressedSize
877 Возвращает bCompressSucceeded
```

<a id="sym-1198647"></a>

## FCompression::GetCompressorDDCSuffix

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 884 · function

```
FString FCompression::GetCompressorDDCSuffix(FName FormatName)
```

AST · строки 884–912

```
886 Объявляет — FString DDCSuffix = FString::Printf(TEXT("%s_VER%d_"), *FormatName.ToString(), FCompression::GetCompressorVersion(FormatName));
888 Если (FormatName == NAME_None || FormatName == NAME_LZ4 )
892 Иначе
892   Если (FormatName == NAME_Zlib)
895     Обновляет DDCSuffix операцией += с ZLIB_DERIVEDDATA_VER
897   Иначе
897     Если (FormatName == NAME_Gzip)
899       Обновляет DDCSuffix операцией += с GZIP_DERIVEDDATA_VER
901     Иначе
904       Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
905       Если (Format)
907         Обновляет DDCSuffix операцией += с Format->GetDDCKeySuffix()
911 Возвращает DDCSuffix
```

<a id="sym-1198648"></a>

## FCompression::UncompressMemory

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 916 · function

```
bool FCompression::UncompressMemory(FName FormatName,void * UncompressedBuffer,int64 UncompressedSize,const void * CompressedBuffer,int64 CompressedSize,ECompressionFlags Flags,uintptr_t CompressionData)
```

AST с фрагментами · строки 916–1007

```
918 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompression::UncompressMemory)
919 Вызывает SCOPED_NAMED_EVENT(FCompression_UncompressMemory, FColor::Cyan)
921 Фрагмент с неоднозначным синтаксисом — STAT(double UncompressorStartTime = FPlatformTime::Seconds();)
923 Объявляет — bool bUncompressSucceeded = false;
925 Если (FormatName == NAME_Zlib)
928   Записывает в bUncompressSucceeded значение appUncompressMemoryZLIB(UncompressedBuffer, UncompressedSize, CompressedBuffer, CompressedSize, CompressionData)
930 Иначе
930   Если (FormatName == NAME_Gzip)
933     Записывает в bUncompressSucceeded значение appUncompressMemoryGZIP(UncompressedBuffer, UncompressedSize, CompressedBuffer, CompressedSize)
935   Иначе
935     Если (FormatName == NAME_LZ4)
937       Если (!IntFitsIn<int>(UncompressedSize) || !IntFitsIn<int>(CompressedSize))
940         Вызывает UE_LOGF(LogCompression, Error, "LZ4 can't fit in int: 0x%llx or 0x%llx", CompressedSize, UncompressedSize)
941         Возвращает false
945       Записывает в bUncompressSucceeded значение LZ4_decompress_safe((const char*)CompressedBuffer, (char*)UncompressedBuffer, CompressedSize, UncompressedSize) > 0
947     Иначе
947       Если (FormatName == NAME_Oodle)
951         Записывает в bUncompressSucceeded значение FOodleDataCompression::Decompress(UncompressedBuffer,UncompressedSize,CompressedBuffer,CompressedSize)
953       Иначе
956         Объявляет — ICompressionFormat* Format = GetCompressionFormat(FormatName);
957         Если (Format)
959           Записывает в bUncompressSucceeded значение Format->Uncompress(UncompressedBuffer, UncompressedSize, CompressedBuffer, CompressedSize, CompressionData)
963 Если (!bUncompressSucceeded)
967   Объявляет — static struct FFailOnUncompressErrors { bool Value; FFailOnUncompressErrors() : Value(true) // fail by default { // very early decodes of first paks could be before this config is loaded if ( GConfig ) { GConfig->GetBool(TEXT("Core.System"), TEXT("FailOnUncompressErrors"), Value, GEngineIni); } } } FailOnUncompressErrors;
980   Если (!FailOnUncompressErrors.Value)
982     Записывает в bUncompressSucceeded значение true
985   Вызывает UE_LOG(LogCompression, Error, TEXT("FCompression::UncompressMemory - Failed to uncompress memory (%" INT64_FMT "/%" INT64_FMT ") from address %p using format %s, this may indicate the asset is corrupt!"), CompressedSize, UncompressedSize, CompressedBuffer, *FormatName.ToString())
989   Объявляет — static std::atomic_int32_t has_logged = 0;
990   Объявляет — bool bAllowLog = has_logged.exchange(1, std::memory_order_relaxed) == 0;
991   Объявляет — const int32 MaxSizeToLogOut = 16384;
992   Если (bAllowLog && FormatName == NAME_Oodle && CompressedSize <= MaxSizeToLogOut)
994     Вызывает UE_LOG(LogCompression, Error, TEXT("FCompression::UncompressMemory - Logging compressed data (%" INT64_FMT " bytes) as a hex dump for investigation"), CompressedSize)
995     Вызывает FCompressionUtil::LogHexDump(reinterpret_cast<const uint8*>(CompressedBuffer), CompressedSize, 0, CompressedSize)
999 Ветка препроцессора — #if STATS
1000   Если (FThreadStats::IsThreadingReady())
1002     Вызывает INC_FLOAT_STAT_BY( STAT_UncompressorTime, (float)(FPlatformTime::Seconds() - UncompressorStartTime) )
1006 Возвращает bUncompressSucceeded
```

<a id="sym-1198649"></a>

## FCompression::UncompressMemory::FFailOnUncompressErrors::FFailOnUncompressErrors

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 970 · function

```
FCompression::UncompressMemory::FFailOnUncompressErrors::FFailOnUncompressErrors()
```

AST · строки 970–978

```
971 Инициализирует — : Value(true)
974 Если ( GConfig )
976   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("FailOnUncompressErrors"), Value, GEngineIni)
```

<a id="sym-1198650"></a>

## FCompression::UncompressMemoryStream

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1009 · function

```
bool FCompression::UncompressMemoryStream(FName FormatName,void * UncompressedBuffer,int64 UncompressedSize,IMemoryReadStream * Stream,int64 StreamOffset,int64 CompressedSize,ECompressionFlags Flags,uintptr_t CompressionData)
```

AST с фрагментами · строки 1009–1045

```
1011 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCompression::UncompressMemoryStream)
1013 Объявляет — int64 ContiguousChunkSize = 0;
1014 Объявляет — const void* ContiguousMemory = Stream->Read(ContiguousChunkSize, StreamOffset, CompressedSize);
1015 Объявляет — bool bUncompressResult = false;
1016 Если (ContiguousChunkSize >= CompressedSize)
1019   Записывает в bUncompressResult значение UncompressMemory(FormatName, UncompressedBuffer, UncompressedSize, ContiguousMemory, CompressedSize, Flags, CompressionData)
1021 Иначе
1021   Если (FormatName == NAME_Zlib)
1023     Вызывает SCOPED_NAMED_EVENT(FCompression_UncompressMemoryStream, FColor::Cyan)
1025     Фрагмент с неоднозначным синтаксисом — STAT(double UncompressorStartTime = FPlatformTime::Seconds();)
1027     Записывает в bUncompressResult значение appUncompressMemoryStreamZLIB(UncompressedBuffer, UncompressedSize, Stream, StreamOffset, CompressedSize, CompressionData)
1028     Ветка препроцессора — #if STATS
1029       Если (FThreadStats::IsThreadingReady())
1031         Вызывает INC_FLOAT_STAT_BY(STAT_UncompressorTime, (float)(FPlatformTime::Seconds() - UncompressorStartTime))
1035   Иначе
1038     Объявляет — void* TempMemory = FMemory::Malloc(CompressedSize);
1039     Вызывает Stream->CopyTo(TempMemory, StreamOffset, CompressedSize)
1040     Записывает в bUncompressResult значение UncompressMemory(FormatName, UncompressedBuffer, UncompressedSize, TempMemory, CompressedSize, Flags, CompressionData)
1041     Вызывает FMemory::Free(TempMemory)
1044 Возвращает bUncompressResult
```

<a id="sym-1198651"></a>

## FCompressedGrowableBuffer::FCompressedGrowableBuffer

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1051 · function

```
FCompressedGrowableBuffer::FCompressedGrowableBuffer(int32 InMaxPendingBufferSize,FName InCompressionFormat,ECompressionFlags InCompressionFlags)
```

AST · строки 1051–1060

```
1052 Инициализирует — : MaxPendingBufferSize( InMaxPendingBufferSize ) , CompressionFormat( InCompressionFormat ) , CompressionFlags(InCompressionFlags) , CurrentOffset( 0 ) , NumEntries( 0 ) , DecompressedBufferBookKeepingInfoIndex( INDEX_NONE )
1059 Вызывает PendingCompressionBuffer.Empty( MaxPendingBufferSize )
```

<a id="sym-1198652"></a>

## FCompressedGrowableBuffer::Lock

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1066 · function

```
void FCompressedGrowableBuffer::Lock()
```

AST · строки 1066–1069

```
1068 Вызывает check( DecompressedBuffer.Num() == 0 )
```

<a id="sym-1198653"></a>

## FCompressedGrowableBuffer::Unlock

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1074 · function

```
void FCompressedGrowableBuffer::Unlock()
```

AST · строки 1074–1078

```
1076 Вызывает DecompressedBuffer.Empty()
1077 Записывает в DecompressedBufferBookKeepingInfoIndex значение INDEX_NONE
```

<a id="sym-1198654"></a>

## FCompressedGrowableBuffer::Append

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1088 · function

```
int32 FCompressedGrowableBuffer::Append(void * Data,int32 Size)
```

AST · строки 1088–1134

```
1090 Вызывает check( DecompressedBuffer.Num() == 0 )
1091 Вызывает check( Size <= MaxPendingBufferSize )
1092 Операция — NumEntries++
1096 Если ( MaxPendingBufferSize - PendingCompressionBuffer.Num() < Size )
1102   Объявляет — int32 CompressedSize = MaxPendingBufferSize * 4 / 3;
1103   Объявляет — void* TempBuffer = FMemory::Malloc( CompressedSize );
1106   Вызывает verify( FCompression::CompressMemory( CompressionFormat, TempBuffer, CompressedSize, PendingCompressionBuffer.GetData(), PendingCompressionBuffer.Num(), CompressionFlags ) )
1109   Объявляет — int32 StartIndex = CompressedBuffer.AddUninitialized( CompressedSize );
1110   Вызывает FMemory::Memcpy( &CompressedBuffer[StartIndex], TempBuffer, CompressedSize )
1111   Вызывает FMemory::Free( TempBuffer )
1114   Объявляет — FBufferBookKeeping Info;
1115   Записывает в Info.CompressedOffset значение StartIndex
1116   Записывает в Info.CompressedSize значение CompressedSize
1117   Записывает в Info.UncompressedOffset значение CurrentOffset - PendingCompressionBuffer.Num()
1118   Записывает в Info.UncompressedSize значение PendingCompressionBuffer.Num()
1119   Вызывает BookKeepingInfo.Add( Info )
1122   Вызывает PendingCompressionBuffer.Empty( MaxPendingBufferSize )
1127 Объявляет — int32 StartIndex = PendingCompressionBuffer.AddUninitialized( Size );
1128 Вызывает FMemory::Memcpy( &PendingCompressionBuffer[StartIndex], Data, Size )
1131 Объявляет — int32 StartOffset = CurrentOffset;
1132 Обновляет CurrentOffset операцией += с Size
1133 Возвращает StartOffset
```

<a id="sym-1198655"></a>

## FCompressedGrowableBuffer::Access

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1143 · function

```
void * FCompressedGrowableBuffer::Access(int32 Offset)
```

AST · строки 1143–1207

```
1145 Объявляет — void* UncompressedData = NULL;
1148 Если ( DecompressedBufferBookKeepingInfoIndex != INDEX_NONE )
1150   Объявляет — const FBufferBookKeeping& Info = BookKeepingInfo[DecompressedBufferBookKeepingInfoIndex];
1152   Если ( (Info.UncompressedOffset <= Offset) && (Info.UncompressedOffset + Info.UncompressedSize > Offset) )
1156     Объявляет — int32 InternalOffset = Offset - Info.UncompressedOffset;
1157     Записывает в UncompressedData значение &DecompressedBuffer[InternalOffset]
1160   Иначе
1162     Записывает в DecompressedBufferBookKeepingInfoIndex значение INDEX_NONE
1167 Если ( UncompressedData == NULL )
1169   Цикл — for( int32 InfoIndex=0; InfoIndex<BookKeepingInfo.Num(); InfoIndex++ )
1171     Объявляет — const FBufferBookKeeping& Info = BookKeepingInfo[InfoIndex];
1172     Если ( (Info.UncompressedOffset <= Offset) && (Info.UncompressedOffset + Info.UncompressedSize > Offset) )
1175       Вызывает DecompressedBuffer.Empty( Info.UncompressedSize )
1176       Вызывает DecompressedBuffer.AddUninitialized( Info.UncompressedSize )
1177       Вызывает verify( FCompression::UncompressMemory( CompressionFormat, DecompressedBuffer.GetData(), Info.UncompressedSize, &CompressedBuffer[Info.CompressedOffset], Info.CompressedSize, CompressionFlags ) )
1181       Объявляет — int32 InternalOffset = Offset - Info.UncompressedOffset;
1182       Записывает в UncompressedData значение &DecompressedBuffer[InternalOffset]
1185       Записывает в DecompressedBufferBookKeepingInfoIndex значение InfoIndex
1186       Выходит из ближайшего цикла или switch — break;
1192 Если ( UncompressedData == NULL )
1194   Объявляет — int32 UncompressedStartOffset = CurrentOffset - PendingCompressionBuffer.Num();
1195   Если ( (UncompressedStartOffset <= Offset) && (CurrentOffset > Offset) )
1199     Объявляет — int32 InternalOffset = Offset - UncompressedStartOffset;
1200     Записывает в UncompressedData значение &PendingCompressionBuffer[InternalOffset]
1205 Вызывает check( UncompressedData )
1206 Возвращает UncompressedData
```

<a id="sym-1198656"></a>

## FCompression::IsFormatValid

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1209 · function

```
bool FCompression::IsFormatValid(FName FormatName)
```

AST · строки 1209–1222

```
1215 Если ( FormatName == NAME_Zlib || FormatName == NAME_Gzip || FormatName == NAME_LZ4 || FormatName == NAME_Oodle)
1217   Возвращает true
1221 Возвращает GetCompressionFormat(FormatName, false) != nullptr
```

<a id="sym-1198657"></a>

## FCompression::VerifyCompressionFlagsValid

Source/Runtime/Core/Private/Misc/Compression.cpp, строка 1224 · function

```
bool FCompression::VerifyCompressionFlagsValid(int32 InCompressionFlags)
```

AST · строки 1224–1233

```
1226 Объявляет — const int32 CompressionFlagsMask = COMPRESS_DeprecatedFormatFlagsMask | COMPRESS_OptionsFlagsMask | COMPRESS_ForPurposeMask;
1227 Если (InCompressionFlags & (~CompressionFlagsMask))
1229   Возвращает false
1232 Возвращает true
```

<a id="sym-1198658"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 12 · function

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FNameEntryId InConfigPlatform,FNameEntryId InFileName)
```

AST · строки 12–17

```
13 Инициализирует — : ConfigPlatform(InConfigPlatform) , FileName(InFileName) , LoadType(InLoadType)
16 Пустое тело функции.
```

<a id="sym-1198659"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 19 · function

```
UE::ConfigAccessTracking::FConfigAccessData::FConfigAccessData(ELoadType InLoadType,FNameEntryId InConfigPlatform,FNameEntryId InFileName,FNameEntryId InSectionName,FMinimalName InValueName,const ITargetPlatform * InRequestingPlatform)
```

AST · строки 19–28

```
21 Инициализирует — : ConfigPlatform(InConfigPlatform) , FileName(InFileName) , SectionName(InSectionName) , ValueName(InValueName) , RequestingPlatform(InRequestingPlatform) , LoadType(InLoadType)
27 Пустое тело функции.
```

<a id="sym-1198660"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetFileOnlyData

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 30 · function

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::GetFileOnlyData() const
```

Возвращает результат FConfigAccessData с аргументами LoadType, ConfigPlatform, FileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FConfigAccessData(LoadType, ConfigPlatform, FileName)
```

<a id="sym-1198661"></a>

## UE::ConfigAccessTracking::FConfigAccessData::GetPathOnlyData

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 35 · function

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::GetPathOnlyData() const
```

Возвращает результат FConfigAccessData с аргументами LoadType, ConfigPlatform, FileName, SectionName, ValueName, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FConfigAccessData(LoadType, ConfigPlatform, FileName, SectionName, ValueName, nullptr)
```

<a id="sym-1198662"></a>

## UE::ConfigAccessTracking::FConfigAccessData::FullPathToString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 40 · function

```
FString UE::ConfigAccessTracking::FConfigAccessData::FullPathToString() const
```

AST · строки 40–45

```
42 Объявляет — TStringBuilder<256> Out;
43 Вызывает AppendFullPath(Out)
44 Возвращает FString(*Out)
```

<a id="sym-1198663"></a>

## UE::ConfigAccessTracking::FConfigAccessData::AppendFullPath

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 47 · function

```
void UE::ConfigAccessTracking::FConfigAccessData::AppendFullPath(FStringBuilderBase & Out) const
```

AST · строки 47–77

```
49 Если (LoadType == ELoadType::Uninitialized || FileName.IsNone())
51   Операция — Out << TEXTVIEW("<Invalid>")
52   Завершает вызов без значения
55 Операция — Out << LexToString(LoadType) << TEXTVIEW(".")
56 Если (ConfigPlatform.IsNone())
58   Операция — Out << PlatformAgnosticName
60 Иначе
62   Вызывает EscapeConfigTrackingTokenAppendString(GetConfigPlatform(), Out)
64 Операция — Out << TEXTVIEW(".")
65 Вызывает EscapeConfigTrackingTokenAppendString(GetFileName(), Out)
66 Если (!SectionName.IsNone())
68   Операция — Out << TEXTVIEW(":[")
69   Вызывает EscapeConfigTrackingTokenAppendString(GetSectionName(), Out)
70   Операция — Out << TEXTVIEW("]")
71   Если (!ValueName.IsNone())
73     Операция — Out << TEXTVIEW(":")
74     Вызывает EscapeConfigTrackingTokenAppendString(GetValueName(), Out)
```

<a id="sym-1198664"></a>

## UE::ConfigAccessTracking::FConfigAccessData::Parse

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 79 · function

```
FConfigAccessData UE::ConfigAccessTracking::FConfigAccessData::Parse(FStringView Text)
```

AST · строки 79–148

```
86 Объявляет — TStringBuilder<128> FullFilePath;
87 Объявляет — TStringBuilder<64> SectionNameStr;
88 Объявляет — TStringBuilder<64> ValueNameStr;
89 Объявляет — FStringBuilderBase* TokenBuffer[] = { &FullFilePath, &SectionNameStr, &ValueNameStr };
90 Объявляет — TArrayView<FStringBuilderBase*> ColonDelimitedTokens = TokenBuffer;
91 Вызывает TryTokenizeConfigTrackingString(Text, ColonDelimitedTokens)
92 Если (FullFilePath.Len() == 0)
94   Возвращает FConfigAccessData()
97 Объявляет — FStringView FullFilePathTokens[3];
98 Записывает в FullFilePathTokens[0] значение FullFilePath
99 Объявляет — int32 NumFilePathTokens = 1;
100 Цикл — for (NumFilePathTokens = 1; NumFilePathTokens < UE_ARRAY_COUNT(FullFilePathTokens); ++NumFilePathTokens)
102   Объявляет — FStringView& Current = FullFilePathTokens[NumFilePathTokens - 1];
103   Объявляет — FStringView& Next = FullFilePathTokens[NumFilePathTokens];
104   Объявляет — int32 DotIndex = Current.Find(TEXTVIEW("."));
105   Если (DotIndex == INDEX_NONE)
107     Выходит из ближайшего цикла или switch — break;
109   Записывает в Next значение Current.RightChop(DotIndex + 1)
110   Вызывает Current.LeftInline(DotIndex)
111   Если (Next.IsEmpty())
114     Выходит из ближайшего цикла или switch — break;
120 Если (NumFilePathTokens < 3)
123   Возвращает FConfigAccessData()
126 Объявляет — FConfigAccessData Result;
127 Вызывает LexFromString(Result.LoadType, FullFilePathTokens[0])
128 Если (Result.LoadType == ELoadType::Uninitialized)
130   Возвращает FConfigAccessData()
133 Объявляет — FName LocalConfigPlatform = FullFilePathTokens[1] == PlatformAgnosticName ? NAME_None : FName(FullFilePathTokens[1]);
135 Объявляет — FStringView SectionNameView(SectionNameStr);
137 Если (SectionNameView.StartsWith('['))
137   Вызывает SectionNameView.RightChopInline(1)
138 Если (SectionNameView.EndsWith(']'))
138   Вызывает SectionNameView.LeftChopInline(1)
139 Объявляет — FName LocalSectionName = SectionNameView.Len() == 0 ? NAME_None : FName(SectionNameView, NAME_NO_NUMBER_INTERNAL);
140 Объявляет — FName LocalValueName = ValueNameStr.Len() == 0 ? NAME_None : FName(ValueNameStr);
142 Записывает в Result.ConfigPlatform значение LocalConfigPlatform.GetComparisonIndex()
143 Записывает в Result.FileName значение FName(FullFilePathTokens[2]).GetComparisonIndex()
144 Записывает в Result.SectionName значение LocalSectionName.GetComparisonIndex()
145 Записывает в Result.ValueName значение FMinimalName(LocalValueName)
147 Возвращает Result
```

<a id="sym-1198665"></a>

## UE::ConfigAccessTracking::EscapeConfigTrackingTokenToString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 150 · function

```
void UE::ConfigAccessTracking::EscapeConfigTrackingTokenToString(FName Token,FStringBuilderBase & Result)
```

AST · строки 150–154

```
152 Вызывает Result.Reset()
153 Вызывает EscapeConfigTrackingTokenAppendString(Token, Result)
```

<a id="sym-1198666"></a>

## UE::ConfigAccessTracking::EscapeConfigTrackingTokenAppendString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 156 · function

```
void UE::ConfigAccessTracking::EscapeConfigTrackingTokenAppendString(FName Token,FStringBuilderBase & Result)
```

AST · строки 156–168

```
158 Объявляет — int32 InitialLength = Result.Len();
159 Операция — Result << Token
160 Объявляет — FStringView AddedView = Result.ToView().RightChop(InitialLength);
161 Если (AddedView.Contains(TEXTVIEW(":")))
163   Объявляет — FString ReplaceText(AddedView);
164   Вызывает ReplaceText.ReplaceInline(TEXT(":"), TEXT("::"))
165   Вызывает Result.RemoveSuffix(AddedView.Len())
166   Операция — Result << ReplaceText
```

<a id="sym-1198667"></a>

## UE::ConfigAccessTracking::TryTokenizeConfigTrackingString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 170 · function

```
bool UE::ConfigAccessTracking::TryTokenizeConfigTrackingString(FStringView Text,TArrayView<FStringBuilderBase * > OutTokens)
```

AST · строки 170–227

```
172 Объявляет — int32 TextLen = Text.Len();
173 Если (TextLen == 0)
175   Перебор — for (FStringBuilderBase* Token : OutTokens)
175     Вызывает Token->Reset()
176   Возвращает false
178 Объявляет — const TCHAR* TextData = Text.GetData();
180 Объявляет — int32 NumTokens = OutTokens.Num();
181 Вызывает check(NumTokens > 0)
182 Объявляет — int32 NextTokenIndex = 0;
183 Объявляет — FStringBuilderBase* OutToken = OutTokens[NextTokenIndex++];
184 Вызывает OutToken->Reset()
185 Цикл — for (int32 Index = 0; Index < TextLen; ++Index)
187   Объявляет — TCHAR C = TextData[Index];
188   Если (C != ':')
190     Вызывает OutToken->AppendChar(C)
192   Иначе
192     Если (Index < TextLen - 1 && TextData[Index + 1] == ':')
194       Операция — ++Index
195       Вызывает OutToken->AppendChar(':')
197     Иначе
199       Если (OutToken->Len() == 0)
202         Цикл с условием — while (NextTokenIndex < NumTokens)
202           Вызывает OutTokens[NextTokenIndex++]->Reset()
203         Возвращает false
205       Если (NextTokenIndex >= NumTokens)
208         Возвращает false
210       Записывает в OutToken значение OutTokens[NextTokenIndex++]
211       Вызывает OutToken->Reset()
214 Если (OutToken->Len() == 0)
217   Цикл с условием — while (NextTokenIndex < NumTokens)
217     Вызывает OutTokens[NextTokenIndex++]->Reset()
218   Возвращает false
220 Если (NextTokenIndex < NumTokens)
223   Цикл с условием — while (NextTokenIndex < NumTokens)
223     Вызывает OutTokens[NextTokenIndex++]->Reset()
224   Возвращает false
226 Возвращает true
```

<a id="sym-1198668"></a>

## LexToString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 231 · function

```
const TCHAR * LexToString(UE::ConfigAccessTracking::ELoadType LoadType)
```

AST · строки 231–248

```
233 Объявляет — using namespace UE::ConfigAccessTracking;
235 Выбор ветви — switch (LoadType)
237   Ветка ELoadType::ConfigSystem
237     Возвращает TEXT("ConfigSystem")
238   Ветка ELoadType::LocalIniFile
238     Возвращает TEXT("LocalIniFile")
239   Ветка ELoadType::LocalSingleIniFile
239     Возвращает TEXT("LocalSingleIniFile")
240   Ветка ELoadType::ExternalIniFile
240     Возвращает TEXT("ExternalIniFile")
241   Ветка ELoadType::ExternalSingleIniFile
241     Возвращает TEXT("ExternalSingleIniFile")
242   Ветка ELoadType::Manual
242     Возвращает TEXT("Manual")
243   Ветка ELoadType::SuppressReporting
243     Возвращает TEXT("SuppressReporting")
244   Ветка ELoadType::Uninitialized
245   Ветка default
246     Возвращает TEXT("Uninitialized")
```

<a id="sym-1198669"></a>

## LexFromString

Source/Runtime/Core/Private/Misc/ConfigAccessData.cpp, строка 250 · function

```
void LexFromString(UE::ConfigAccessTracking::ELoadType & OutLoadType,FStringView Text)
```

AST · строки 250–315

```
252 Объявляет — using namespace UE::ConfigAccessTracking;
254 Если (Text.IsEmpty())
256   Записывает в OutLoadType значение ELoadType::Uninitialized
257   Завершает вызов без значения
259 Выбор ветви — switch (Text[0])
261   Ветка 'C'
262   Ветка 'c'
263     Если (Text.Equals(TEXT("ConfigSystem"), ESearchCase::IgnoreCase))
265       Записывает в OutLoadType значение ELoadType::ConfigSystem
266       Завершает вызов без значения
268     Выходит из ближайшего цикла или switch — break;
269   Ветка 'L'
270   Ветка 'l'
271     Если (Text.Equals(TEXT("LocalIniFile"), ESearchCase::IgnoreCase))
273       Записывает в OutLoadType значение ELoadType::LocalIniFile
274       Завершает вызов без значения
276     Если (Text.Equals(TEXT("LocalSingleIniFile"), ESearchCase::IgnoreCase))
278       Записывает в OutLoadType значение ELoadType::LocalSingleIniFile
279       Завершает вызов без значения
281     Выходит из ближайшего цикла или switch — break;
282   Ветка 'E'
283   Ветка 'e'
284     Если (Text.Equals(TEXT("ExternalIniFile"), ESearchCase::IgnoreCase))
286       Записывает в OutLoadType значение ELoadType::ExternalIniFile
287       Завершает вызов без значения
289     Если (Text.Equals(TEXT("ExternalSingleIniFile"), ESearchCase::IgnoreCase))
291       Записывает в OutLoadType значение ELoadType::ExternalSingleIniFile
292       Завершает вызов без значения
294     Выходит из ближайшего цикла или switch — break;
295   Ветка 'S'
296   Ветка 's'
297     Если (Text.Equals(TEXT("SuppressReporting"), ESearchCase::IgnoreCase))
299       Записывает в OutLoadType значение ELoadType::SuppressReporting
300       Завершает вызов без значения
302     Выходит из ближайшего цикла или switch — break;
303   Ветка 'M'
304   Ветка 'm'
305     Если (Text.Equals(TEXT("Manual"), ESearchCase::IgnoreCase))
307       Записывает в OutLoadType значение ELoadType::Manual
308       Завершает вызов без значения
310     Выходит из ближайшего цикла или switch — break;
311   Ветка default
312     Выходит из ближайшего цикла или switch — break;
314 Записывает в OutLoadType значение ELoadType::Uninitialized
```

<a id="sym-1198670"></a>

## UE::ConfigAccessTracking::FFile::FFile

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 25 · function

```
UE::ConfigAccessTracking::FFile::FFile(const FConfigFile * InConfigFile)
```

AST · строки 25–33

```
26 Инициализирует — : ConfigFile(InConfigFile) , bSavedHasConfigFile(false) , bSavedConfigFileHasPlatformName(false) , bPlatformNameInitialized(false) , bOverridePlatformName(false) , bSavedOverridePlatformName(false)
32 Пустое тело функции.
```

<a id="sym-1198671"></a>

## UE::ConfigAccessTracking::FFile::GetFilenameToLoad

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 35 · function

```
FName UE::ConfigAccessTracking::FFile::GetFilenameToLoad() const
```

AST · строки 35–46

```
37 Если (!ConfigFile)
39   Возвращает NAME_None
41 Если (!OverrideFilenameToLoad.IsNone())
43   Возвращает OverrideFilenameToLoad
45 Возвращает ConfigFile->Name
```

<a id="sym-1198672"></a>

## UE::ConfigAccessTracking::FFile::GetPlatformName

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 48 · function

```
FName UE::ConfigAccessTracking::FFile::GetPlatformName()
```

AST · строки 48–132

```
50 Объявляет — bool bDirty = false;
51 Объявляет — bool bHasConfigFile = ConfigFile != nullptr;
52 Если (!bPlatformNameInitialized)
54   Записывает в bDirty значение true
56 Иначе
56   Если (bSavedHasConfigFile != bHasConfigFile || bSavedOverridePlatformName != bOverridePlatformName)
58     Записывает в bDirty значение true
61   Иначе
61     Если (bHasConfigFile)
63       Если (ConfigFile->bHasPlatformName != bSavedConfigFileHasPlatformName)
65         Записывает в bDirty значение true
67       Иначе
69         Если (!ConfigFile->bHasPlatformName || ConfigFile->PlatformName.IsEmpty())
71           Записывает в bDirty значение !SavedConfigFilePlatformName.IsEmpty()
73         Иначе
76           Записывает в bDirty значение (SavedConfigFilePlatformName.GetData() != *ConfigFile->PlatformName || SavedConfigFilePlatformName.Len() != ConfigFile->PlatformName.Len())
81 Если (!bDirty)
83   Возвращает PlatformName
85 Записывает в bSavedHasConfigFile значение bHasConfigFile
86 Записывает в bSavedOverridePlatformName значение bOverridePlatformName
87 Если (!bHasConfigFile)
89   Записывает в bSavedConfigFileHasPlatformName значение false
90   Вызывает SavedConfigFilePlatformName.Reset()
92 Иначе
94   Записывает в bSavedConfigFileHasPlatformName значение ConfigFile->bHasPlatformName
95   Записывает в SavedConfigFilePlatformName значение ConfigFile->PlatformName
97 Записывает в bPlatformNameInitialized значение true
99 Если (bOverridePlatformName)
103   Записывает в PlatformName значение NAME_None
105 Иначе
105   Если (!ConfigFile)
107     Записывает в PlatformName значение NAME_None
109   Иначе
109     Если (ConfigFile->bHasPlatformName)
112       Записывает в PlatformName значение FName(FStringView(ConfigFile->PlatformName))
114     Иначе
114       Если (!GConfig || !GConfig->IsReadyForUse())
120         Записывает в PlatformName значение NAME_None
122       Иначе
122         Если (ConfigFile->Branch != nullptr)
124           Записывает в PlatformName значение ConfigFile->Branch->Platform
126         Иначе
129           Записывает в PlatformName значение NAME_None
131 Возвращает PlatformName
```

<a id="sym-1198673"></a>

## UE::ConfigAccessTracking::FFile::SetAsLoadTypeConfigSystem

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 134 · function

```
void UE::ConfigAccessTracking::FFile::SetAsLoadTypeConfigSystem(FConfigCacheIni & ConfigSystem,FConfigFile & InConfigFile)
```

AST · строки 134–150

```
136 Вызывает check(&InConfigFile == this->ConfigFile)
137 Если (!ConfigSystem.IsGloballyRegistered())
141   Завершает вызов без значения
143 Записывает в InConfigFile.LoadType значение UE::ConfigAccessTracking::ELoadType::ConfigSystem
144 Если (&ConfigSystem == GConfig)
148   Записывает в bOverridePlatformName значение true
```

<a id="sym-1198674"></a>

## UE::ConfigAccessTracking::FSection::FSection

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 152 · function

```
UE::ConfigAccessTracking::FSection::FSection(FFile & InFileAccess,FStringView InSectionName)
```

AST · строки 152–156

```
153 Инициализирует — : FileAccess(&InFileAccess) , SectionName(FName(InSectionName, NAME_NO_NUMBER_INTERNAL).GetComparisonIndex())
155 Пустое тело функции.
```

<a id="sym-1198675"></a>

## UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 158 · function

```
UE::ConfigAccessTracking::FIgnoreScope::FIgnoreScope()
```

AST · строки 158–162

```
159 Инициализирует — : bPreviousIgnoreReads(bIgnoreReads)
161 Записывает в bIgnoreReads значение true
```

<a id="sym-1198676"></a>

## UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 164 · function

```
UE::ConfigAccessTracking::FIgnoreScope::~FIgnoreScope()
```

Выполняет присваивание bIgnoreReads из bPreviousIgnoreReads. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в bIgnoreReads значение bPreviousIgnoreReads
```

<a id="sym-1198677"></a>

## UE::ConfigAccessTracking::Private::FLightweightReadScopeLock::FLightweightReadScopeLock

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 185 · function

```
UE::ConfigAccessTracking::Private::FLightweightReadScopeLock::FLightweightReadScopeLock(FLightweightRWLock & InLock)
```

AST · строки 185–194

```
186 Инициализирует — : Lock(InLock)
188 Объявляет — int32 LockValue = Lock.Mutex.fetch_add(1, std::memory_order_acquire);
189 Цикл с условием — while (LockValue < 0)
191   Вызывает FPlatformProcess::Yield()
192   Записывает в LockValue значение Lock.Mutex.load(std::memory_order_acquire)
```

<a id="sym-1198678"></a>

## UE::ConfigAccessTracking::Private::FLightweightReadScopeLock::~FLightweightReadScopeLock

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 195 · function

```
UE::ConfigAccessTracking::Private::FLightweightReadScopeLock::~FLightweightReadScopeLock()
```

Передаёт управление Lock.Mutex.fetch_sub с аргументами 1, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает Lock.Mutex.fetch_sub(1, std::memory_order_release)
```

<a id="sym-1198679"></a>

## UE::ConfigAccessTracking::Private::FLightweightWriteScopeLock::FLightweightWriteScopeLock

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 207 · function

```
UE::ConfigAccessTracking::Private::FLightweightWriteScopeLock::FLightweightWriteScopeLock(FLightweightRWLock & InLock)
```

AST · строки 207–216

```
208 Инициализирует — : Lock(InLock)
210 Объявляет — int32 ExpectedUnlocked = FLightweightRWLock::Unlocked;
211 Цикл с условием — while (!InLock.Mutex.compare_exchange_weak(ExpectedUnlocked, -FLightweightRWLock::LockedOffset, std::memory_order_acquire))
213   Вызывает FPlatformProcess::Yield()
214   Записывает в ExpectedUnlocked значение FLightweightRWLock::Unlocked
```

<a id="sym-1198680"></a>

## UE::ConfigAccessTracking::Private::FLightweightWriteScopeLock::~FLightweightWriteScopeLock

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 217 · function

```
UE::ConfigAccessTracking::Private::FLightweightWriteScopeLock::~FLightweightWriteScopeLock()
```

Передаёт управление Lock.Mutex.fetch_add с аргументами FLightweightRWLock::LockedOffset, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Lock.Mutex.fetch_add(FLightweightRWLock::LockedOffset, std::memory_order_release)
```

<a id="sym-1198681"></a>

## UE::ConfigAccessTracking::Private::FConfigReadCallbacks::Get

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 229 · function

```
FConfigReadCallbacks & UE::ConfigAccessTracking::Private::FConfigReadCallbacks::Get()
```

Границы Ctags · строки 229–233

```
231 Объявляет — static FConfigReadCallbacks Callbacks;
232 Возвращает Callbacks
```

<a id="sym-1198682"></a>

## UE::ConfigAccessTracking::Private::FConfigReadCallbacks::OnConfigValueRead

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 235 · function

```
void UE::ConfigAccessTracking::Private::FConfigReadCallbacks::OnConfigValueRead(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

AST · строки 235–243

```
238 Объявляет — FLightweightReadScopeLock _(HandleLock);
239 Перебор — for (auto& Pair : ConfigValueReadCallbacks)
241   Вызывает Pair.Value(Section, ValueName, ConfigValue)
```

<a id="sym-1198683"></a>

## UE::ConfigAccessTracking::Private::FConfigReadCallbacks::AddConfigValueReadCallback

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 245 · function

```
FConfigValueReadCallbackId UE::ConfigAccessTracking::Private::FConfigReadCallbacks::AddConfigValueReadCallback(FConfigValueReadCallbackFunc Func)
```

AST · строки 245–254

```
247 Объявляет — FConfigValueReadCallbackId Result;
248 Объявляет — FLightweightWriteScopeLock _(HandleLock);
249 Операция — NextHandleId++
250 Вызывает ConfigValueReadCallbacks.Add({ NextHandleId, Func })
251 Операция — ++ConfigValueReadCallbackQuantity
252 Записывает в Result значение FConfigValueReadCallbackId{ NextHandleId }
253 Возвращает Result
```

<a id="sym-1198684"></a>

## UE::ConfigAccessTracking::Private::FConfigReadCallbacks::RemoveConfigValueReadCallback

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 256 · function

```
void UE::ConfigAccessTracking::Private::FConfigReadCallbacks::RemoveConfigValueReadCallback(FConfigValueReadCallbackId Handle)
```

AST · строки 256–268

```
258 Объявляет — FLightweightWriteScopeLock _(HandleLock);
259 Цикл — for (int32 i = ConfigValueReadCallbacks.Num() - 1; i >= 0; --i)
261   Объявляет — auto& Pair = ConfigValueReadCallbacks[i];
262   Если (Pair.Key == Handle.Id)
264     Вызывает ConfigValueReadCallbacks.RemoveAt(i)
265     Операция — --ConfigValueReadCallbackQuantity
```

<a id="sym-1198685"></a>

## UE::ConfigAccessTracking::Private::OnConfigValueReadInternal

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 276 · function

```
void UE::ConfigAccessTracking::Private::OnConfigValueReadInternal(UE::ConfigAccessTracking::FSection * Section,FMinimalName ValueName,const FConfigValue & ConfigValue)
```

AST · строки 276–295

```
283 Если (!Section || !Section->FileAccess || !Section->FileAccess->ConfigFile)
285   Завершает вызов без значения
289 Если (bIgnoreReads)
291   Завершает вызов без значения
294 Вызывает FConfigReadCallbacks::Get().OnConfigValueRead(Section, ValueName, ConfigValue)
```

<a id="sym-1198686"></a>

## UE::ConfigAccessTracking::AddConfigValueReadCallback

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 299 · function

```
FConfigValueReadCallbackId UE::ConfigAccessTracking::AddConfigValueReadCallback(FConfigValueReadCallbackFunc Callback)
```

AST · строки 299–302

```
301 Возвращает UE::ConfigAccessTracking::Private::FConfigReadCallbacks::Get().AddConfigValueReadCallback(Callback)
```

<a id="sym-1198687"></a>

## UE::ConfigAccessTracking::RemoveConfigValueReadCallback

Source/Runtime/Core/Private/Misc/ConfigAccessTracking.cpp, строка 304 · function

```
void UE::ConfigAccessTracking::RemoveConfigValueReadCallback(FConfigValueReadCallbackId Handle)
```

AST · строки 304–307

```
306 Вызывает UE::ConfigAccessTracking::Private::FConfigReadCallbacks::Get().RemoveConfigValueReadCallback(Handle)
```

<a id="sym-1198688"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 74 · prototype

```
DEFINE_LOG_CATEGORY(LogConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1198689"></a>

## OverrideFileFromCommandline

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 116 · prototype

```
bool OverrideFileFromCommandline(FString & InOutFilename)
```

[Разбор связанной реализации](symbols-1199.md#sym-1198761)

<a id="sym-1198690"></a>

## FConfigLogContextScope::FConfigLogContextScope

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 140 · function

```
FConfigLogContextScope::FConfigLogContextScope(const TCHAR * InAction,const TCHAR * InSection,const TCHAR * InKey)
```

AST · строки 140–154

```
142 Записывает в PrevLogContext значение ConfigLogContext
145 Если (ConfigLogContext.ContextDepth > 0)
147   Записывает в ConfigLogContext.OuterContext значение &PrevLogContext
150 Операция — ConfigLogContext.ContextDepth++
151 Записывает в ConfigLogContext.Action значение InAction
152 Записывает в ConfigLogContext.Section значение InSection
153 Записывает в ConfigLogContext.Key значение InKey
```

<a id="sym-1198691"></a>

## FConfigLogContextScope::~FConfigLogContextScope

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 156 · function

```
FConfigLogContextScope::~FConfigLogContextScope()
```

AST · строки 156–162

```
159 Вызывает check((ConfigLogContext.OuterContext == nullptr) || (ConfigLogContext.OuterContext == &PrevLogContext))
161 Записывает в ConfigLogContext значение PrevLogContext
```

<a id="sym-1198692"></a>

## GetOutermostConfigLogContext

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 169 · function

```
FConfigLogContext * GetOutermostConfigLogContext()
```

AST · строки 169–178

```
171 Объявляет — FConfigLogContext* Result = &ConfigLogContext;
172 Цикл с условием — while (Result->OuterContext)
174   Записывает в Result значение Result->OuterContext
177 Возвращает Result
```

<a id="sym-1198693"></a>

## FConfigExpansion::FConfigExpansion

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 187 · function

```
FConfigExpansion::FConfigExpansion(const TCHAR (& Var)[N],FString && Val)
```

AST · строки 187–191

```
188 Инициализирует — : Variable(Var) , Value(MoveTemp(Val)) , VariableLen(N - 1)
191 Пустое тело функции.
```

<a id="sym-1198694"></a>

## FConfigExpansion::FConfigExpansion

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 194 · function

```
FConfigExpansion::FConfigExpansion(const TCHAR (& Var)[N],const FString & Val)
```

AST · строки 194–198

```
195 Инициализирует — : Variable(Var) , Value(Val) , VariableLen(N - 1)
198 Пустое тело функции.
```

<a id="sym-1198695"></a>

## GetApplicationSettingsDirNormalized

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 205 · function

```
FString GetApplicationSettingsDirNormalized()
```

AST · строки 205–210

```
207 Объявляет — FString Dir = FPlatformProcess::ApplicationSettingsDir();
208 Вызывает FPaths::NormalizeFilename(Dir)
209 Возвращает Dir
```

<a id="sym-1198696"></a>

## MatchExpansions

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 212 · function

```
const FConfigExpansion * MatchExpansions(const TCHAR * PotentialVariable)
```

AST · строки 212–235

```
215 Объявляет — static const FConfigExpansion Expansions[] = { FConfigExpansion(TEXT("%GAME%"), FString(FApp::GetProjectName())), FConfigExpansion(TEXT("%GAMEDIR%"), FPaths::ProjectDir()), FConfigExpansion(TEXT("%ENGINEDIR%"), FPaths::EngineDir()), FConfigExpansion(TEXT("%ENGINEUSERDIR%"), FPaths::EngineUserDir()), FConfigExpansion(TEXT("%ENGINEVERSIONAGNOSTICUSERDIR%"), FPaths::EngineVersionAgnosticUserDir()), FConfigExpansion(TEXT("%APPSETTINGSDIR%"), GetApplicationSettingsDirNormalized()), FConfigExpansion(TEXT("%GAMESAVEDDIR%"), FPaths::ProjectSavedDir()), };
226 Перебор — for (const FConfigExpansion& Expansion : Expansions)
228   Если (FCString::Strncmp(Expansion.Variable, PotentialVariable, Expansion.VariableLen) == 0)
230     Возвращает &Expansion
234 Возвращает nullptr
```

<a id="sym-1198697"></a>

## FindNextExpansion

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 237 · function

```
const FConfigExpansion * FindNextExpansion(const TCHAR * Str,const TCHAR * & OutMatch)
```

AST · строки 237–249

```
239 Цикл — for (const TCHAR* It = FCString::Strchr(Str, '%'); It; It = FCString::Strchr(It + 1, '%'))
241   Если (const FConfigExpansion* Expansion = MatchExpansions(It))
243     Записывает в OutMatch значение It
244     Возвращает Expansion
248 Возвращает nullptr
```

<a id="sym-1198698"></a>

## FConfigValue::ExpandValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 251 · function

```
bool FConfigValue::ExpandValue(const FString & InCollapsedValue,FString & OutExpandedValue)
```

AST · строки 251–301

```
253 Операция — struct FSubstring { const TCHAR* Begin; const TCHAR* End; int32 Len() const { return UE_PTRDIFF_TO_INT32(End - Begin); } }
262 Объявляет — TArray<FSubstring, TFixedAllocator<7>> Substrings;
263 Объявляет — const TCHAR* It = *InCollapsedValue;
264 Цикл с условием — while (true)
266   Объявляет — const TCHAR* Match;
267   Если (const FConfigExpansion* Expansion = FindNextExpansion(It, Match))
269     Вызывает Substrings.Add({ It, Match })
270     Вызывает Substrings.Add({ *Expansion->Value, (*Expansion->Value) + Expansion->Value.Len() })
272     Записывает в It значение Match + Expansion->VariableLen
274   Иначе
274     Если (Substrings.Num() == 0)
277       Записывает в OutExpandedValue значение InCollapsedValue
278       Возвращает false
280     Иначе
282       Вызывает Substrings.Add({ It, *InCollapsedValue + InCollapsedValue.Len() })
283       Выходит из ближайшего цикла или switch — break;
288 Объявляет — int32 OutLen = 0;
289 Перебор — for (const FSubstring& Substring : Substrings)
291   Обновляет OutLen операцией += с Substring.Len()
294 Вызывает OutExpandedValue.Reserve(OutLen)
295 Перебор — for (const FSubstring& Substring : Substrings)
297   Вызывает OutExpandedValue.AppendChars(Substring.Begin, Substring.Len())
300 Возвращает true
```

<a id="sym-1198699"></a>

## FConfigValue::ExpandValue::FSubstring::Len

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 258 · function

```
int32 FConfigValue::ExpandValue::FSubstring::Len() const
```

Возвращает результат UE_PTRDIFF_TO_INT32 с аргументами End - Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает UE_PTRDIFF_TO_INT32(End - Begin)
```

<a id="sym-1198700"></a>

## FConfigValue::ExpandValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 303 · function

```
FString FConfigValue::ExpandValue(const FString & InCollapsedValue)
```

AST · строки 303–308

```
305 Объявляет — FString OutExpandedValue;
306 Вызывает ExpandValue(InCollapsedValue, OutExpandedValue)
307 Возвращает OutExpandedValue
```

<a id="sym-1198701"></a>

## FConfigValue::NeedsToExpandValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 310 · function

```
bool FConfigValue::NeedsToExpandValue()
```

AST · строки 310–314

```
312 Объявляет — const TCHAR* Dummy;
313 Возвращает FindNextExpansion(*SavedValue, Dummy) != nullptr
```

<a id="sym-1198702"></a>

## FConfigValue::CollapseValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 316 · function

```
bool FConfigValue::CollapseValue(const FString & InExpandedValue,FString & OutCollapsedValue)
```

AST · строки 316–354

```
318 Объявляет — int32 NumReplacements = 0;
319 Записывает в OutCollapsedValue значение InExpandedValue
321 Объявляет — auto ExpandPathValueInline = [&](const FString& InPath, const TCHAR* InReplacement) { if (OutCollapsedValue.StartsWith(InPath, ESearchCase::CaseSensitive)) { NumReplacements += OutCollapsedValue.ReplaceInline(*InPath, InReplacement, ESearchCase::CaseSensitive); } else if (FPaths::IsRelative(InPath)) { const FString AbsolutePath = FPaths::ConvertRelativePathToFull(InPath); if (OutCollapsedValue.StartsWith(AbsolutePath, ESearchCase::CaseSensitive)) { NumReplacements += OutCollapsedValue.ReplaceInline(*AbsolutePath, InReplacement, ESearchCase::CaseSensitive); } } };
338 Вызывает ExpandPathValueInline(FPaths::ProjectDir(), TEXT("%GAMEDIR%"))
341 Вызывает ExpandPathValueInline(FPaths::EngineUserDir(), TEXT("%ENGINEUSERDIR%"))
344 Вызывает ExpandPathValueInline(FPaths::EngineVersionAgnosticUserDir(), TEXT("%ENGINEVERSIONAGNOSTICUSERDIR%"))
347 Объявляет — FString AppSettingsDir = FPlatformProcess::ApplicationSettingsDir();
348 Вызывает FPaths::NormalizeFilename(AppSettingsDir)
349 Вызывает ExpandPathValueInline(AppSettingsDir, TEXT("%APPSETTINGSDIR%"))
353 Возвращает NumReplacements > 0
```

<a id="sym-1198703"></a>

## FConfigValue::CollapseValue::__anone46580500202

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 322 · function

```
FConfigValue::CollapseValue::__anone46580500202(const FString& InPath, const TCHAR* InReplacement)
```

Лямбда AST · строки 322–335

```
321 Захват лямбды — [&]
323 Если (OutCollapsedValue.StartsWith(InPath, ESearchCase::CaseSensitive))
325   Обновляет NumReplacements операцией += с OutCollapsedValue.ReplaceInline(*InPath, InReplacement, ESearchCase::CaseSensitive)
327 Иначе
327   Если (FPaths::IsRelative(InPath))
329     Объявляет — const FString AbsolutePath = FPaths::ConvertRelativePathToFull(InPath);
330     Если (OutCollapsedValue.StartsWith(AbsolutePath, ESearchCase::CaseSensitive))
332       Обновляет NumReplacements операцией += с OutCollapsedValue.ReplaceInline(*AbsolutePath, InReplacement, ESearchCase::CaseSensitive)
```

<a id="sym-1198704"></a>

## FConfigValue::CollapseValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 356 · function

```
FString FConfigValue::CollapseValue(const FString & InExpandedValue)
```

AST · строки 356–361

```
358 Объявляет — FString CollapsedValue;
359 Вызывает CollapseValue(InExpandedValue, CollapsedValue)
360 Возвращает CollapsedValue
```

<a id="sym-1198705"></a>

## CheckLongSectionNames

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 367 · function

```
void CheckLongSectionNames(const TCHAR * Section,const FConfigFile * File)
```

AST · строки 367–390

```
369 Если (!FPlatformProperties::RequiresCookedData())
372   Если (FCString::Strnicmp(Section, TEXT("/Script/"), 8) == 0)
375     Если (File->FindSection(Section + 8))
377       Вызывает UE_LOGF(LogConfig, Fatal, "Short config section found while looking for %ls", Section)
380   Иначе
383     Объявляет — FString LongName = FString("/Script/") + Section;
384     Если (File->FindSection(*LongName))
386       Вызывает UE_LOGF(LogConfig, Fatal, "Short config section used instead of long %ls", Section)
```

<a id="sym-1198706"></a>

## DoesConfigFileExistWrapper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 399 · function

```
bool DoesConfigFileExistWrapper(const TCHAR * IniFile,const TSet<FString> * IniCacheSet,const TSet<FString> * PrimaryConfigFileCache,const TSet<FString> * SecondaryConfigFileCache)
```

AST · строки 399–454

```
402 Объявляет — int32 ResponderCount = 0;
403 Вызывает FCoreDelegates::TSCountPreLoadConfigFileRespondersDelegate().Broadcast(IniFile, ResponderCount)
405 Если (ResponderCount > 0)
407   Возвращает true
410 Объявляет — FString IniFileString = IniFile;
411 Если (OverrideFileFromCommandline(IniFileString))
413   Возвращает true
417 Если (PrimaryConfigFileCache != nullptr || SecondaryConfigFileCache != nullptr)
419   Возвращает (PrimaryConfigFileCache && PrimaryConfigFileCache->Contains(IniFileString)) || (SecondaryConfigFileCache && SecondaryConfigFileCache->Contains(IniFileString))
429 Если (IniCacheSet && FPlatformProperties::RequiresCookedData())
431   Объявляет — const bool bFileExistsCached = IniCacheSet->Contains(IniFileString);
447   Возвращает bFileExistsCached
451 Вызывает UE_LOGF(LogConfig, VeryVerbose, "Looking for a config file without a staged cache for %ls", IniFile)
452 Объявляет — const bool bFileExistsCached = IFileManager::Get().FileExists(IniFile);
453 Возвращает bFileExistsCached
```

<a id="sym-1198707"></a>

## LoadConfigFileWrapper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 459 · function

```
bool LoadConfigFileWrapper(const TCHAR * IniFile,FString & Contents,bool bIsOverride=false)
```

AST · строки 459–520

```
462 Объявляет — static FString BaseIniContents;
463 Объявляет — static FString PluginBaseIniContents;
465 Объявляет — const TCHAR* LastSlash = FCString::Strrchr(IniFile, '/');
466 Если (LastSlash == nullptr)
468   Записывает в LastSlash значение FCString::Strrchr(IniFile, '\\')
471 Объявляет — bool bIsBaseIni = LastSlash != nullptr && FCString::Stricmp(LastSlash + 1, TEXT("Base.ini")) == 0;
472 Если (bIsBaseIni && BaseIniContents.Len() > 0)
474   Записывает в Contents значение BaseIniContents
475   Возвращает true
478 Объявляет — bool bIsPluginBaseIni = LastSlash != nullptr && FCString::Stricmp(LastSlash + 1, TEXT("PluginBase.ini")) == 0;
479 Если (bIsPluginBaseIni && PluginBaseIniContents.Len() > 0)
481   Записывает в Contents значение PluginBaseIniContents
482   Возвращает true
486 Вызывает FCoreDelegates::TSPreLoadConfigFileDelegate().Broadcast(IniFile, Contents)
489 Если (Contents.Len())
491   Возвращает true
494 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
495   Если (bIsOverride)
500     Возвращает FFileHelper::LoadFileToString(Contents, &IPlatformFile::GetPlatformPhysical(), IniFile)
507 Объявляет — bool bResult = FFileHelper::LoadFileToString(Contents, IniFile);
508 Если (bResult)
510   Если (bIsBaseIni)
512     Записывает в BaseIniContents значение Contents
514   Иначе
514     Если (bIsPluginBaseIni)
516       Записывает в PluginBaseIniContents значение Contents
519 Возвращает bResult
```

<a id="sym-1198708"></a>

## SaveConfigFileWrapper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 525 · function

```
bool SaveConfigFileWrapper(const TCHAR * IniFile,const FString & Contents)
```

AST · строки 525–559

```
527 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SaveConfigFileWrapper)
530 Объявляет — int32 SavedCount = 0;
531 Вызывает FCoreDelegates::TSPreSaveConfigFileDelegate().Broadcast(IniFile, Contents, SavedCount)
534 Объявляет — bool bLocalWriteSucceeded = false;
535 Если (SavedCount == 0 || GSkipSaveIfPreSaveSucceeded == false)
537   Если (FConfigFile::WriteTempFileThenMove())
539     Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(IniFile);
540     Объявляет — const FString TempFilename = FPaths::CreateTempFilename(*FPaths::ProjectSavedDir(), *BaseFilename.Left(32));
541     Записывает в bLocalWriteSucceeded значение FFileHelper::SaveStringToFile(Contents, *TempFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
542     Если (bLocalWriteSucceeded)
544       Если (!IFileManager::Get().Move(IniFile, *TempFilename))
546         Вызывает IFileManager::Get().Delete(*TempFilename)
547         Записывает в bLocalWriteSucceeded значение false
551   Иначе
553     Записывает в bLocalWriteSucceeded значение FFileHelper::SaveStringToFile(Contents, IniFile, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
558 Возвращает SavedCount > 0 || bLocalWriteSucceeded
```

<a id="sym-1198709"></a>

## DeleteConfigFileWrapper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 561 · function

```
bool DeleteConfigFileWrapper(const TCHAR * IniFile)
```

AST · строки 561–570

```
563 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeleteConfigFileWrapper)
565 Объявляет — bool bDeleted = false;
566 Вызывает FCoreDelegates::TSPreDeleteConfigFileDelegate().Broadcast(IniFile, bDeleted)
568 Обновляет bDeleted операцией |= с IFileManager::Get().Delete(IniFile)
569 Возвращает bDeleted
```

<a id="sym-1198710"></a>

## FSinglePropertyConfigHelper::FSinglePropertyConfigHelper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 588 · function

```
FSinglePropertyConfigHelper::FSinglePropertyConfigHelper(const FString & InIniFilename,const FString & InSectionName,const FString & InPropertyName,const TOptional<FString> & InPropertyValue)
```

AST · строки 588–596

```
589 Инициализирует — : IniFilename(InIniFilename) , SectionName(InSectionName) , PropertyName(InPropertyName) , PropertyValue(InPropertyValue)
595 Вызывает PopulateFileContentHelper()
```

<a id="sym-1198711"></a>

## FSinglePropertyConfigHelper::FSinglePropertyConfigHelper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 606 · function

```
FSinglePropertyConfigHelper::FSinglePropertyConfigHelper(const FString & InIniFilename,const FString & InSectionName,const FString & InPropertyName,FConfigCommandStreamSection * InLayerSection)
```

AST · строки 606–615

```
607 Инициализирует — : IniFilename(InIniFilename) , SectionName(InSectionName) , PropertyName(InPropertyName) , bUpdateLayer(true) , LayerSection(InLayerSection)
614 Вызывает PopulateFileContentHelper()
```

<a id="sym-1198712"></a>

## FSinglePropertyConfigHelper::UpdateConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 620 · function

```
bool FSinglePropertyConfigHelper::UpdateConfigFile()
```

AST с фрагментами · строки 620–631

```
622 Вызывает UpdatePropertyInSection()
625 Объявляет — FString NewFile = IniFileMakeup.BeforeSection + IniFileMakeup.Section + IniFileMakeup.AfterSection;
626 Если (!NewFile.EndsWith(TEXT(LINE_TERMINATOR_ANSI LINE_TERMINATOR_ANSI)))
628   Вызывает NewFile.AppendChars(LINE_TERMINATOR, TCString<TCHAR>::Strlen(LINE_TERMINATOR))
630 Возвращает SaveConfigFileWrapper(*IniFilename, NewFile)
```

<a id="sym-1198713"></a>

## FSinglePropertyConfigHelper::ClearTrailingWhitespace

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 639 · function

```
void FSinglePropertyConfigHelper::ClearTrailingWhitespace(FString & InStr)
```

AST · строки 639–646

```
641 Объявляет — const FString Endl(LINE_TERMINATOR);
642 Цикл с условием — while (InStr.EndsWith(LINE_TERMINATOR, ESearchCase::CaseSensitive))
644   Вызывает InStr.LeftChopInline(Endl.Len(), EAllowShrinking::No)
```

<a id="sym-1198714"></a>

## FSinglePropertyConfigHelper::UpdatePropertyInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 651 · function

```
void FSinglePropertyConfigHelper::UpdatePropertyInSection()
```

AST · строки 651–712

```
653 Объявляет — FString UpdatedSection;
654 Если (IniFileMakeup.Section.IsEmpty())
656   Если (PropertyValue.IsSet() || bUpdateLayer)
658     Объявляет — const FString DecoratedSectionName = FString::Printf(TEXT("[%s]"), *SectionName);
660     Вызывает ClearTrailingWhitespace(IniFileMakeup.BeforeSection)
661     Обновляет UpdatedSection операцией += с LINE_TERMINATOR
662     Обновляет UpdatedSection операцией += с LINE_TERMINATOR
663     Обновляет UpdatedSection операцией += с DecoratedSectionName
664     Вызывает AppendPropertyLine(UpdatedSection)
667 Иначе
669   Объявляет — FString SectionLine;
670   Объявляет — const TCHAR* Ptr = *IniFileMakeup.Section;
671   Объявляет — bool bUpdatedPropertyOnPass = false;
672   Цикл с условием — while (Ptr != nullptr && FParse::Line(&Ptr, SectionLine, true))
674     Объявляет — FString KeyAndEqual = PropertyName + TEXT("=");
675     Если (SectionLine.Len() > 0)
677       Если (SectionLine.StartsWith(KeyAndEqual) || (bUpdateLayer && CommandLookup.Contains(SectionLine[0]) && SectionLine.Mid(1).StartsWith(KeyAndEqual)))
680         Если (!bUpdatedPropertyOnPass)
682           Если (PropertyValue.IsSet() || bUpdateLayer)
684             Вызывает AppendPropertyLine(UpdatedSection)
687         Записывает в bUpdatedPropertyOnPass значение true
689       Иначе
691         Обновляет UpdatedSection операцией += с SectionLine
692         Обновляет UpdatedSection операцией += с LINE_TERMINATOR
695     Иначе
697       Обновляет UpdatedSection операцией += с LINE_TERMINATOR
703   Если (!bUpdatedPropertyOnPass && (bUpdateLayer || PropertyValue.IsSet()))
705     Вызывает AppendPropertyLine(UpdatedSection)
709 Обновляет UpdatedSection операцией += с LINE_TERMINATOR
710 Записывает в IniFileMakeup.Section значение UpdatedSection
```

<a id="sym-1198715"></a>

## FSinglePropertyConfigHelper::PopulateFileContentHelper

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 720 · function

```
void FSinglePropertyConfigHelper::PopulateFileContentHelper()
```

AST · строки 720–759

```
722 Объявляет — FString UnprocessedFileContents;
723 Если (LoadConfigFileWrapper(*IniFilename, UnprocessedFileContents))
726   Объявляет — const FString DecoratedSectionName = FString::Printf(TEXT("[%s]"), *SectionName);
728   Объявляет — const int32 DecoratedSectionNameStartIndex = UnprocessedFileContents.Find(DecoratedSectionName);
729   Если (DecoratedSectionNameStartIndex != INDEX_NONE)
732     Записывает в IniFileMakeup.BeforeSection значение UnprocessedFileContents.Left(DecoratedSectionNameStartIndex)
733     Вызывает UnprocessedFileContents.RemoveAt(0, IniFileMakeup.BeforeSection.Len())
736     Объявляет — const TCHAR* Ptr = UnprocessedFileContents.Len() > 0 ? *UnprocessedFileContents : nullptr;
737     Объявляет — FString NextUnprocessedLine;
738     Объявляет — bool bReachedNextSection = false;
739     Цикл с условием — while (Ptr != nullptr && FParse::Line(&Ptr, NextUnprocessedLine, true))
741       Обновляет bReachedNextSection операцией |= с (NextUnprocessedLine.StartsWith(TEXT("[")) && NextUnprocessedLine != DecoratedSectionName)
742       Если (bReachedNextSection)
744         Обновляет IniFileMakeup.AfterSection операцией += с NextUnprocessedLine
745         Обновляет IniFileMakeup.AfterSection операцией += с LINE_TERMINATOR
747       Иначе
749         Обновляет IniFileMakeup.Section операцией += с NextUnprocessedLine
750         Обновляет IniFileMakeup.Section операцией += с LINE_TERMINATOR
754   Иначе
756     Записывает в IniFileMakeup.BeforeSection значение UnprocessedFileContents
```

<a id="sym-1198716"></a>

## FSinglePropertyConfigHelper::AppendPropertyLine

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 764 · function

```
void FSinglePropertyConfigHelper::AppendPropertyLine(FString & PreText)
```

AST · строки 764–792

```
766 Вызывает check(PropertyValue.IsSet() || bUpdateLayer)
769 Вызывает ClearTrailingWhitespace(PreText)
770 Обновляет PreText операцией += с LINE_TERMINATOR
772 Если (bUpdateLayer)
775   Объявляет — TArray<FConfigValue*> Values;
776   Вызывает LayerSection->MultiFindPointer(*PropertyName, Values, true)
777   Перебор — for (const FConfigValue* Value : Values)
780     Если (Value->ValueType != FConfigValue::EValueType::Set)
782       Объявляет — const TCHAR* Cmd = CommandLookup.FindKey(Value->ValueType);
783       Вызывает PreText.AppendChar(*Cmd)
785     Вызывает FConfigFile::AppendExportedPropertyLine(PreText, PropertyName, Value->GetSavedValueForWriting())
788 Иначе
790   Обновляет PreText операцией += с FConfigFile::GenerateExportedPropertyLine(PropertyName, PropertyValue.GetValue())
```

<a id="sym-1198717"></a>

## FConfigSection::HasQuotes

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 834 · function

```
bool FConfigSection::HasQuotes(const FString & Test)
```

AST · строки 834–842

```
836 Если (Test.Len() < 2)
838   Возвращает false
841 Возвращает Test.Left(1) == TEXT("\"") && Test.Right(1) == TEXT("\"")
```

<a id="sym-1198718"></a>

## FConfigSection::operator ==

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 844 · function

```
bool FConfigSection::operator ==(const FConfigSection & B) const
```

AST · строки 844–872

```
846 Объявляет — const FConfigSection&A = *this;
847 Если ( A.Pairs.Num() != B.Pairs.Num() )
849   Возвращает false
852 Объявляет — FConfigSectionMap::TConstIterator AIter(A), BIter(B);
853 Цикл с условием — while (AIter && BIter)
855   Если (AIter.Key() != BIter.Key())
857     Возвращает false
860   Объявляет — const FString& AIterValue = AIter.Value().GetValue();
861   Объявляет — const FString& BIterValue = BIter.Value().GetValue();
862   Если ( FCString::Strcmp(*AIterValue,*BIterValue) && (!HasQuotes(AIterValue) || FCString::Strcmp(*BIterValue,*AIterValue.Mid(1, AIterValue.Len() - 2))) && (!HasQuotes(BIterValue) || FCString::Strcmp(*AIterValue,*BIterValue.Mid(1, BIterValue.Len() - 2))) )
866     Возвращает false
869   Операция — ++AIter, ++BIter
871 Возвращает true
```

<a id="sym-1198719"></a>

## FConfigSection::operator !=

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 874 · function

```
bool FConfigSection::operator !=(const FConfigSection & Other) const
```

AST · строки 874–877

```
876 Возвращает ! (FConfigSection::operator==(Other))
```

<a id="sym-1198720"></a>

## FConfigSection::AreSectionsEqualForWriting

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 879 · function

```
bool FConfigSection::AreSectionsEqualForWriting(const FConfigSection & A,const FConfigSection & B)
```

AST · строки 879–906

```
881 Если (A.Pairs.Num() != B.Pairs.Num())
883   Возвращает false
886 Объявляет — FConfigSectionMap::TConstIterator AIter(A), BIter(B);
887 Цикл с условием — while (AIter && BIter)
889   Если (AIter.Key() != BIter.Key())
891     Возвращает false
894   Объявляет — const FString& AIterValue = AIter.Value().GetValueForWriting();
895   Объявляет — const FString& BIterValue = BIter.Value().GetValueForWriting();
896   Если (FCString::Strcmp(*AIterValue, *BIterValue) && (!FConfigSection::HasQuotes(AIterValue) || FCString::Strcmp(*BIterValue, *AIterValue.Mid(1, AIterValue.Len() - 2))) && (!FConfigSection::HasQuotes(BIterValue) || FCString::Strcmp(*AIterValue, *BIterValue.Mid(1, BIterValue.Len() - 2))))
900     Возвращает false
903   Операция — ++AIter, ++BIter
905 Возвращает true
```

<a id="sym-1198721"></a>

## operator <<

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 908 · function

```
FArchive & operator <<(FArchive & Ar,FConfigSection & ConfigSection)
```

Границы Ctags · строки 908–913

```
910 Операция — Ar << static_cast<FConfigSection::Super&>(ConfigSection)
911 Операция — Ar << ConfigSection.ArrayOfStructKeys
912 Возвращает Ar
```

<a id="sym-1198722"></a>

## ExtractPropertyValue

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 917 · function

```
void ExtractPropertyValue(const FString & FullStructValue,const FString & StructKeyMatch,FString & Out)
```

AST · строки 917–947

```
919 Вызывает Out.Reset()
921 Объявляет — int32 MatchLoc = FullStructValue.Find(StructKeyMatch);
923 Если (MatchLoc >= 0)
926   Обновляет MatchLoc операцией += с StructKeyMatch.Len()
928   Объявляет — const TCHAR* Start = &FullStructValue.GetCharArray()[MatchLoc];
929   Объявляет — bool bInQuotes = false;
931   Если (*Start == '\"')
933     Операция — Start++
934     Записывает в bInQuotes значение true
936   Объявляет — const TCHAR* Travel = Start;
939   Цикл с условием — while (*Travel && ((bInQuotes && *Travel != '\"') || (!bInQuotes && (FChar::IsAlnum(*Travel) || *Travel == '_'))))
941     Операция — Travel++
945   Вызывает Out.AppendChars(Start, UE_PTRDIFF_TO_INT32(Travel - Start))
```

<a id="sym-1198723"></a>

## FConfigSection::HandleAddCommand

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 949 · function

```
void FConfigSection::HandleAddCommand(FName ValueName,FString && Value,bool bAppendValueIfNotArrayOfStructsKeyUsed)
```

AST · строки 949–962

```
951 Если (!HandleArrayOfKeyedStructsCommand(ValueName, Forward<FString&&>(Value)))
953   Если (bAppendValueIfNotArrayOfStructsKeyUsed)
955     Вызывает Add(ValueName, FConfigValue(this, ValueName, MoveTemp(Value), FConfigValue::EValueType::ArrayCombined))
957   Иначе
959     Вызывает AddUnique(ValueName, FConfigValue(this, ValueName, MoveTemp(Value), FConfigValue::EValueType::ArrayCombined))
```

<a id="sym-1198724"></a>

## FConfigSection::HandleArrayOfKeyedStructsCommand

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 964 · function

```
bool FConfigSection::HandleArrayOfKeyedStructsCommand(FName Key,FString && Value)
```

AST · строки 964–1006

```
966 Объявляет — FString* StructKey = ArrayOfStructKeys.Find(Key);
967 Объявляет — bool bHandledWithKey = false;
968 Если (StructKey)
971   Объявляет — FString StructKeyMatch = *StructKey + "=";
974   Объявляет — FString StructKeyValueToMatch;
975   Вызывает ExtractPropertyValue(Value, StructKeyMatch, StructKeyValueToMatch)
977   Если (StructKeyValueToMatch.Len() > 0)
979     Объявляет — FString ExistingStructValueKey;
981     Цикл — for (FConfigSection::TIterator It(*this); It; ++It)
984       Если (It.Key() == Key)
988         Объявляет — const FString& ItValue = It.Value().GetValueForWriting();
989         Вызывает ExtractPropertyValue(ItValue, StructKeyMatch, ExistingStructValueKey)
991         Если (ExistingStructValueKey == StructKeyValueToMatch)
994           Записывает в It.Value() значение Value
997           Записывает в bHandledWithKey значение true
998           Выходит из ближайшего цикла или switch — break;
1005 Возвращает bHandledWithKey
```

<a id="sym-1198725"></a>

## FConfigSection::GetString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1008 · function

```
bool FConfigSection::GetString(const TCHAR * Key,FString & Value) const
```

AST · строки 1008–1017

```
1010 Если (const FConfigValue* ConfigValue = Find(FName(Key)))
1012   Записывает в Value значение ConfigValue->GetValue()
1013   Возвращает true
1016 Возвращает false
```

<a id="sym-1198726"></a>

## FConfigSection::GetText

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1019 · function

```
bool FConfigSection::GetText(const TCHAR * Section,const TCHAR * Key,FText & Value) const
```

AST · строки 1019–1027

```
1021 Если (const FConfigValue* ConfigValue = Find(FName(Key)))
1023   Возвращает FTextStringHelper::ReadFromBuffer(*ConfigValue->GetValue(), Value, Section) != nullptr
1026 Возвращает false
```

<a id="sym-1198727"></a>

## FConfigSection::GetInt

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1029 · function

```
bool FConfigSection::GetInt(const TCHAR * Key,int32 & Value) const
```

AST · строки 1029–1038

```
1031 Объявляет — FString Text;
1032 Если (GetString(Key, Text))
1034   Записывает в Value значение FCString::Atoi(*Text)
1035   Возвращает true
1037 Возвращает false
```

<a id="sym-1198728"></a>

## FConfigSection::GetUInt

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1040 · function

```
bool FConfigSection::GetUInt(const TCHAR * Key,uint32 & Value) const
```

AST · строки 1040–1049

```
1042 Объявляет — FString Text;
1043 Если (GetString(Key, Text))
1045   Записывает в Value значение static_cast<uint32>(FCString::Atoi(*Text))
1046   Возвращает true
1048 Возвращает false
```

<a id="sym-1198729"></a>

## FConfigSection::GetFloat

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1051 · function

```
bool FConfigSection::GetFloat(const TCHAR * Key,float & Value) const
```

AST · строки 1051–1060

```
1053 Объявляет — FString Text;
1054 Если (GetString(Key, Text))
1056   Записывает в Value значение FCString::Atof(*Text)
1057   Возвращает true
1059 Возвращает false
```

<a id="sym-1198730"></a>

## FConfigSection::GetDouble

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1062 · function

```
bool FConfigSection::GetDouble(const TCHAR * Key,double & Value) const
```

AST · строки 1062–1071

```
1064 Объявляет — FString Text;
1065 Если (GetString(Key, Text))
1067   Записывает в Value значение FCString::Atof(*Text)
1068   Возвращает true
1070 Возвращает false
```

<a id="sym-1198731"></a>

## FConfigSection::GetInt64

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1073 · function

```
bool FConfigSection::GetInt64(const TCHAR * Key,int64 & Value) const
```

AST · строки 1073–1082

```
1075 Объявляет — FString Text;
1076 Если (GetString(Key, Text))
1078   Записывает в Value значение FCString::Atoi64(*Text)
1079   Возвращает true
1081 Возвращает false
```

<a id="sym-1198732"></a>

## FConfigSection::GetBool

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1084 · function

```
bool FConfigSection::GetBool(const TCHAR * Key,bool & Value) const
```

AST · строки 1084–1093

```
1086 Объявляет — FString Text;
1087 Если (GetString(Key, Text))
1089   Записывает в Value значение FCString::ToBool(*Text)
1090   Возвращает true
1092 Возвращает false
```

<a id="sym-1198733"></a>

## FConfigSection::GetArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1095 · function

```
int32 FConfigSection::GetArray(const TCHAR * Key,TArray<FString> & Value) const
```

AST · строки 1095–1104

```
1097 Объявляет — const FName KeyName(Key);
1098 Вызывает Value.Empty()
1100 Вызывает MultiFind(KeyName, Value, true)
1103 Возвращает Value.Num() || EmptyInitializedKeys.Contains(KeyName)
```

<a id="sym-1198734"></a>

## FixupArrayOfStructKeysForSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1108 · function

```
void FixupArrayOfStructKeysForSection(SectionType * Section,const FString & SectionName,const TMap<FString,TMap<FName,FString>> & PerObjectConfigKeys)
```

AST · строки 1108–1120

```
1110 Цикл — for (TMap<FString, TMap<FName, FString> >::TConstIterator It(PerObjectConfigKeys); It; ++It)
1112   Если (SectionName.EndsWith(It.Key()))
1114     Цикл — for (TMap<FName, FString>::TConstIterator It2(It.Value()); It2; ++It2)
1116       Вызывает Section->ArrayOfStructKeys.Add(It2.Key(), It2.Value())
```

<a id="sym-1198735"></a>

## CalculateDiff

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1123 · function

```
FConfigCommandStream CalculateDiff(const FConfigFile & First,const FConfigFile & Second,const FString & SingleSection=FString (),const FString & SingleProperty=FString ())
```

AST · строки 1123–1282

```
1125 Объявляет — FConfigCommandStream Diff;
1127 Объявляет — TArray<FString> SecondSectionKeys;
1128 Вызывает Second.GetKeys(SecondSectionKeys)
1131 Перебор — for (const TPair<FString, FConfigSection>& FirstSectionIt : First)
1134   Вызывает SecondSectionKeys.Remove(FirstSectionIt.Key)
1137   Объявляет — const FConfigSection* FirstSection = &FirstSectionIt.Value;
1138   Объявляет — const FConfigSection* SecondSection = Second.FindSection(FirstSectionIt.Key);
1139   Объявляет — FConfigCommandStreamSection* NewSection = nullptr;
1141   Объявляет — TSet<FName> FirstKeys;
1142   Объявляет — TSet<FName> SecondKeys;
1143   Вызывает FirstSection->GetKeys(FirstKeys)
1144   Если (SecondSection)
1146     Вызывает SecondSection->GetKeys(SecondKeys)
1149   Перебор — for (FName FirstKey : FirstKeys)
1151     Объявляет — TArray<FConfigValue> FirstValues;
1152     Объявляет — TArray<FConfigValue> SecondValues;
1155     Вызывает SecondKeys.Remove(FirstKey)
1157     Вызывает FirstSection->MultiFind(FirstKey, FirstValues, true)
1158     Если (SecondSection != nullptr)
1160       Вызывает SecondSection->MultiFind(FirstKey, SecondValues, true)
1162     Если (SecondValues.Num() == 0)
1164       Если (NewSection == nullptr)
1166         Записывает в NewSection значение Diff.FindOrAddSectionInternal(FirstSectionIt.Key)
1170       Вызывает NewSection->Emplace(FirstKey, FConfigValue(TEXT("__ClearArray__"), FConfigValue::EValueType::Clear))
1173     Перебор — for (const FConfigValue& FirstValue : FirstValues)
1175       Объявляет — FString FirstExpandedValue = FirstValue.GetSavedValueForWriting();
1177       Объявляет — bool bIsArray = FirstValue.ValueType == FConfigValue::EValueType::ArrayCombined || FirstValues.Num() > 1 || SecondValues.Num() > 1;
1179       Объявляет — bool bFound = false;
1180       Цикл — for (auto It = SecondValues.CreateIterator(); It; ++It)
1184         Если (FirstExpandedValue == It->GetSavedValueForWriting())
1186           Вызывает It.RemoveCurrent()
1187           Записывает в bFound значение true
1188           Выходит из ближайшего цикла или switch — break;
1192       Если (!bFound)
1194         Если (NewSection == nullptr)
1196           Записывает в NewSection значение Diff.FindOrAddSectionInternal(FirstSectionIt.Key)
1199         Если (bIsArray)
1202           Вызывает NewSection->Emplace(FirstKey, FConfigValue(FirstValue.GetSavedValueForWriting(), FConfigValue::EValueType::Remove))
1204         Иначе
1207           Если (SecondValues.Num() > 0)
1209             Вызывает NewSection->Emplace(FirstKey, FConfigValue(SecondValues[0].GetSavedValueForWriting(), FConfigValue::EValueType::Set))
1210             Вызывает SecondValues.Empty()
1213           Иначе
1215             Вызывает NewSection->Emplace(FirstKey, FConfigValue(FirstExpandedValue, FConfigValue::EValueType::Clear))
1222     Перебор — for (const FConfigValue& SecondValue : SecondValues)
1224       Если (NewSection == nullptr)
1226         Записывает в NewSection значение Diff.FindOrAddSectionInternal(FirstSectionIt.Key)
1230       Объявляет — FConfigValue::EValueType Type = (FirstValues.Num() == 0 && SecondValues.Num() == 1 && SecondValues[0].ValueType != FConfigValue::EValueType::ArrayCombined) ? FConfigValue::EValueType::Set : FConfigValue::EValueType::ArrayAddUnique;
1232       Вызывает NewSection->Emplace(FirstKey, FConfigValue(SecondValue.GetSavedValueForWriting(), Type))
1237   Если (SecondSection != nullptr)
1239     Перебор — for (FName SecondKey : SecondKeys)
1241       Если (NewSection == nullptr)
1243         Записывает в NewSection значение Diff.FindOrAddSectionInternal(FirstSectionIt.Key)
1246       Объявляет — TArray<FConfigValue> SecondValues;
1247       Вызывает SecondSection->MultiFind(SecondKey, SecondValues, true)
1249       Объявляет — FConfigValue::EValueType Type = (SecondValues.Num() == 1) ? FConfigValue::EValueType::Set : FConfigValue::EValueType::ArrayAddUnique;
1250       Перебор — for (const FConfigValue& SecondValue : SecondValues)
1252         Вызывает NewSection->Emplace(SecondKey, FConfigValue(SecondValue.GetSavedValueForWriting(), Type))
1259 Перебор — for (const FString& SecondSectionKey : SecondSectionKeys)
1261   Объявляет — const FConfigSection& SecondSection = *Second.FindSection(SecondSectionKey);
1262   Объявляет — FConfigCommandStreamSection* NewSection = Diff.FindOrAddSectionInternal(SecondSectionKey);
1264   Объявляет — TSet<FName> SecondKeys;
1265   Вызывает SecondSection.GetKeys(SecondKeys)
1267   Перебор — for (FName SecondKey : SecondKeys)
1269     Объявляет — TArray<FConfigValue> SecondValues;
1270     Вызывает SecondSection.MultiFind(SecondKey, SecondValues, true)
1272     Объявляет — FConfigValue::EValueType Type = (SecondValues.Num() == 1) ? FConfigValue::EValueType::Set : FConfigValue::EValueType::ArrayAddUnique;
1273     Перебор — for (const FConfigValue& SecondValue : SecondValues)
1275       Вызывает NewSection->Emplace(SecondKey, FConfigValue(SecondValue.GetSavedValueForWriting(), Type))
1281 Возвращает Diff
```

<a id="sym-1198736"></a>

## BuildOutputString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1285 · function

```
bool BuildOutputString(FString & String,const FileType & FileToWrite)
```

AST с фрагментами · строки 1285–1313

```
1287 Перебор — for (auto& Section : FileToWrite)
1289   Вызывает String.Append(TEXT("["))
1290   Вызывает String.Append(Section.Key)
1291   Вызывает String.Append(TEXT("]" LINE_TERMINATOR_ANSI))
1293   Перебор — for (const TPair<FName, FConfigValue>& Value : Section.Value)
1295     Ветка препроцессора — #if CONFIG_CAN_SAVE_COMMENTS
1296       Если (Value.Value.Comment.Len() > 0)
1298         Вызывает String.Append(Value.Value.Comment)
1299         Вызывает String.Append(LINE_TERMINATOR)
1302     Если (Value.Value.ValueType != FConfigValue::EValueType::Set)
1304       Объявляет — const TCHAR* Cmd = CommandLookup.FindKey(Value.Value.ValueType);
1305       Вызывает String.AppendChar(*Cmd)
1307     Вызывает FConfigFile::AppendExportedPropertyLine(String, Value.Key.ToString(), Value.Value.GetSavedValueForWriting())
1309   Вызывает String.Append(LINE_TERMINATOR)
1312 Возвращает true
```

<a id="sym-1198737"></a>

## BuildDiffOutputString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1315 · function

```
bool BuildDiffOutputString(FString & String,const FConfigFile & FileToWrite,const FConfigFile & FileToDiffAgainst)
```

AST · строки 1315–1319

```
1317 Объявляет — FConfigCommandStream Diff = CalculateDiff(FileToDiffAgainst, FileToWrite);
1318 Возвращает BuildOutputString(String, Diff)
```

<a id="sym-1198738"></a>

## AreWritesAllowedGlobally

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1321 · function

```
bool AreWritesAllowedGlobally()
```

AST · строки 1321–1328

```
1323 Объявляет — bool bNoWrite = FParse::Param(FCommandLine::Get(), TEXT("nowrite")) || // It can be useful to save configs with multiprocess if they are given INI overrides (FParse::Param(FCommandLine::Get(), TEXT("Multiprocess")) && !FParse::Param(FCommandLine::Get(), TEXT("MultiprocessSaveConfig")));
1327 Возвращает !bNoWrite
```

<a id="sym-1198739"></a>

## SaveBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1330 · function

```
bool SaveBranch(FConfigBranch & Branch)
```

AST с фрагментами · строки 1330–1364

```
1332 Если (!Branch.InMemoryFile.Dirty || Branch.InMemoryFile.NoSave || !AreWritesAllowedGlobally())
1334   Возвращает true
1337 Объявляет — FString Output;
1338 Объявляет — bool bBuiltString;
1339 Если (GUseNewSaveTracking == 1)
1341   Записывает в bBuiltString значение BuildOutputString(Output, Branch.SavedLayer)
1343 Иначе
1343   Если (GUseNewSaveTracking == 2)
1345     Записывает в bBuiltString значение BuildDiffOutputString(Output, Branch.InMemoryFile, Branch.FinalCombinedLayers)
1347   Иначе
1349     Вызывает Branch.InMemoryFile.WriteToString(Output, Branch.IniPath)
1350     Записывает в bBuiltString значение true
1353 Если (bBuiltString && Output.Len() > 0)
1355   Записывает в Output значение FString(TEXT(";METADATA=(Diff=true, UseCommands=true)" LINE_TERMINATOR_ANSI)) + Output
1356   Возвращает SaveConfigFileWrapper(*Branch.IniPath, Output)
1360 Вызывает IFileManager::Get().Delete(*Branch.IniPath)
1363 Возвращает true
```

<a id="sym-1198740"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1370 · function

```
FConfigFile::FConfigFile()
```

AST · строки 1370–1379

```
1371 Инициализирует — : Dirty( false ) , NoSave( false ) , bHasPlatformName( false ) , bPythonConfigParserMode( false ) , bCanSaveAllSections( true ) , Name( NAME_None )
1378 Вызывает FCoreDelegates::TSOnFConfigCreated().Broadcast(this)
```

<a id="sym-1198741"></a>

## FConfigFile::~FConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1381 · function

```
FConfigFile::~FConfigFile()
```

AST · строки 1381–1398

```
1385 Если ( !GExitPurge )
1387   Вызывает FCoreDelegates::TSOnFConfigDeleted().Broadcast(this)
1390 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
1391   Если (FileAccess)
1393     Записывает в FileAccess->ConfigFile значение nullptr
1397 Вызывает Cleanup()
```

<a id="sym-1198742"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1400 · function

```
FConfigFile::FConfigFile(const FConfigFile & Other)
```

AST · строки 1400–1403

```
1402 Записывает в *this значение Other
```

<a id="sym-1198743"></a>

## FConfigFile::FConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1405 · function

```
FConfigFile::FConfigFile(FConfigFile && Other)
```

AST · строки 1405–1408

```
1407 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1198744"></a>

## FConfigFile::operator =

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1410 · function

```
FConfigFile & FConfigFile::operator =(const FConfigFile & Other)
```

Границы Ctags с фрагментами · строки 1410–1455

```
1412 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
1413 Вызывает this->FConfigFileMap::operator=(Other)
1414 Записывает в Dirty значение Other.Dirty
1415 Записывает в NoSave значение Other.NoSave
1416 Записывает в bHasPlatformName значение Other.bHasPlatformName
1417 Записывает в bPythonConfigParserMode значение Other.bPythonConfigParserMode
1418 Записывает в bCanSaveAllSections значение Other.bCanSaveAllSections
1422 Записывает в Name значение Other.Name
1423 Записывает в PlatformName значение Other.PlatformName
1424 Записывает в Tag значение Other.Tag
1425 Записывает в Branch значение Other.Branch
1428 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
1429   Записывает в CommandlineOptions значение Other.CommandlineOptions
1432 Записывает в PerObjectConfigArrayOfStructKeys значение Other.PerObjectConfigArrayOfStructKeys
1437 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
1438   Объявляет — UE::ConfigAccessTracking::FFile* LocalFileAccess = GetFileAccess();
1439   Цикл — for (TMap<FString, FConfigSection>::TIterator SectionIterator(*this); SectionIterator; ++SectionIterator)
1441     Объявляет — UE::ConfigAccessTracking::FSection* SectionAccess = nullptr;
1442     Если (LocalFileAccess)
1444       Записывает в SectionAccess значение new UE::ConfigAccessTracking::FSection(*LocalFileAccess, FStringView(SectionIterator->Key))
1446     Записывает в SectionIterator->Value.SectionAccess значение SectionAccess
1447     Перебор — for (TPair<FName, FConfigValue>& ValuePair : SectionIterator->Value)
1449       Вызывает ValuePair.Value.SetSectionAccess(SectionAccess)
1454 Возвращает *this
```

<a id="sym-1198745"></a>

## FConfigFile::operator =

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1457 · function

```
FConfigFile & FConfigFile::operator =(FConfigFile && Other)
```

Границы Ctags с фрагментами · строки 1457–1501

```
1459 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
1460 Вызывает this->FConfigFileMap::operator=(MoveTemp(Other)
1461 Записывает в Dirty значение Other.Dirty
1462 Записывает в NoSave значение Other.NoSave
1463 Записывает в bHasPlatformName значение Other.bHasPlatformName
1464 Записывает в bCanSaveAllSections значение Other.bCanSaveAllSections
1468 Записывает в Name значение MoveTemp(Other.Name)
1469 Записывает в PlatformName значение MoveTemp(Other.PlatformName)
1470 Записывает в Tag значение MoveTemp(Other.Tag)
1471 Записывает в Branch значение MoveTemp(Other.Branch)
1474 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
1475   Записывает в CommandlineOptions значение MoveTemp(Other.CommandlineOptions)
1478 Записывает в PerObjectConfigArrayOfStructKeys значение MoveTemp(Other.PerObjectConfigArrayOfStructKeys)
1483 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
1484   Объявляет — UE::ConfigAccessTracking::FFile* LocalFileAccess = GetFileAccess();
1485   Цикл — for (TMap<FString, FConfigSection>::TIterator SectionIterator(*this); SectionIterator; ++SectionIterator)
1487     Объявляет — UE::ConfigAccessTracking::FSection* SectionAccess = nullptr;
1488     Если (LocalFileAccess)
1490       Записывает в SectionAccess значение new UE::ConfigAccessTracking::FSection(*LocalFileAccess, FStringView(SectionIterator->Key))
1492     Записывает в SectionIterator->Value.SectionAccess значение SectionAccess
1493     Перебор — for (TPair<FName, FConfigValue>& ValuePair : SectionIterator->Value)
1495       Записывает в ValuePair.Value.SectionAccess значение SectionAccess
1500 Возвращает *this
```

<a id="sym-1198746"></a>

## FConfigFile::Cleanup

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1503 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FConfigFile::Cleanup()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1503–1506

```
1505 Вызывает Empty()
```

<a id="sym-1198747"></a>

## FConfigFile::SuppressReporting

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1509 · function

```
void FConfigFile::SuppressReporting()
```

AST · строки 1509–1517

```
1511 Записывает в LoadType значение UE::ConfigAccessTracking::ELoadType::SuppressReporting
1512 Если (FileAccess)
1514   Записывает в FileAccess->ConfigFile значение nullptr
1515   Вызывает FileAccess.SafeRelease()
```

<a id="sym-1198748"></a>

## FConfigFile::GetFileAccess

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1519 · function

```
UE::ConfigAccessTracking::FFile * FConfigFile::GetFileAccess() const
```

AST · строки 1519–1530

```
1521 Если (!FileAccess)
1523   Если (LoadType == UE::ConfigAccessTracking::ELoadType::SuppressReporting)
1525     Возвращает nullptr
1527   Записывает в FileAccess значение new UE::ConfigAccessTracking::FFile(this)
1529 Возвращает FileAccess.GetReference()
```

<a id="sym-1198749"></a>

## FConfigFile::operator ==

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1533 · function

```
bool FConfigFile::operator ==(const FConfigFile & Other) const
```

AST · строки 1533–1550

```
1535 Объявляет — UE::TReadScopeLock ScopeLock(ConfigFileMapLock);
1537 Если ( Pairs.Num() != Other.Pairs.Num() )
1538   Возвращает 0
1540 Цикл — for ( TMap<FString,FConfigSection>::TConstIterator It(*this), OtherIt(Other); It && OtherIt; ++It, ++OtherIt)
1542   Если ( It.Key() != OtherIt.Key() )
1543     Возвращает 0
1545   Если ( It.Value() != OtherIt.Value() )
1546     Возвращает 0
1549 Возвращает 1
```

<a id="sym-1198750"></a>

## FConfigFile::operator !=

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1552 · function

```
bool FConfigFile::operator !=(const FConfigFile & Other) const
```

AST · строки 1552–1555

```
1554 Возвращает ! (FConfigFile::operator==(Other))
```

<a id="sym-1198751"></a>

## FConfigFile::FindOrAddSectionInternal

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1557 · function

```
FConfigSection * FConfigFile::FindOrAddSectionInternal(const FString & SectionName)
```

AST · строки 1557–1573

```
1559 Объявляет — FConfigSection* Section = FindInternal(SectionName);
1560 Если (Section == nullptr)
1562   Объявляет — UE::ConfigAccessTracking::FSection* SectionAccess = nullptr;
1563   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
1564     Объявляет — UE::ConfigAccessTracking::FFile* LocalFileAccess = GetFileAccess();
1565     Если (LocalFileAccess)
1567       Записывает в SectionAccess значение new UE::ConfigAccessTracking::FSection(*LocalFileAccess, FStringView(SectionName))
1570   Записывает в Section значение &Add(SectionName, FConfigSection(SectionAccess))
1572 Возвращает Section
```

<a id="sym-1198752"></a>

## FConfigFile::FindOrAddConfigSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1575 · function

```
const FConfigSection * FConfigFile::FindOrAddConfigSection(const FString & SectionName)
```

Возвращает результат FindOrAddSectionInternal с аргументами SectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1575–1578

```
1577 Возвращает FindOrAddSectionInternal(SectionName)
```

<a id="sym-1198753"></a>

## FConfigFile::Combine

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1580 · function

```
bool FConfigFile::Combine(const FString & Filename,bool bHandleSymbolCommands)
```

Возвращает результат FillFileFromDisk с аргументами Filename, bHandleSymbolCommands. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1580–1583

```
1582 Возвращает FillFileFromDisk(Filename, bHandleSymbolCommands)
```

<a id="sym-1198754"></a>

## FConfigFile::Shrink

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1585 · function

```
void FConfigFile::Shrink()
```

AST · строки 1585–1609

```
1587 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1588   Объявляет — extern double GConfigShrinkTime;
1589   Если (IsInGameThread())
1589     Обновляет GConfigShrinkTime операцией -= с FPlatformTime::Seconds()
1592 Объявляет — UE::TWriteScopeLock ScopeLock(ConfigFileMapLock);
1593 Вызывает FConfigFileMap::Shrink()
1595 Цикл — for (FConfigFileMap::TIterator It(*this); It; ++It)
1597   Вызывает It.Value().Shrink()
1600 Вызывает PerObjectConfigArrayOfStructKeys.Shrink()
1601 Перебор — for (auto& Pair : PerObjectConfigArrayOfStructKeys)
1603   Вызывает Pair.Value.Shrink()
1606 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1607   Если (IsInGameThread())
1607     Обновляет GConfigShrinkTime операцией += с FPlatformTime::Seconds()
```

<a id="sym-1198755"></a>

## FindOrAddHeterogeneous

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1613 · function

```
ValueType & FindOrAddHeterogeneous(TMap<KeyType,ValueType> & Map,const AltKeyType & Key)
```

Границы Ctags · строки 1613–1618

```
1615 Вызывает checkSlow(GetTypeHash(KeyType(Key)) == GetTypeHash(Key))
1616 Объявляет — ValueType* Existing = Map.FindByHash(GetTypeHash(Key), Key);
1617 Возвращает Existing ? *Existing : Map.Emplace(KeyType(Key))
```

<a id="sym-1198756"></a>

## __anone46580500311::LogOrEditorWarning

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1627 · function

```
void __anone46580500311::LogOrEditorWarning(const FText & Msg,const FString & PartialKey,const FString & File)
```

AST · строки 1627–1660

```
1629 Если (!GAllowConfigRemapWarning)
1631   Завершает вызов без значения
1634 Если (GIsEditor)
1636   Объявляет — static TSet<FString> AlreadyWarnedKeys;
1638   Объявляет — FString AbsPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*File);
1641   Объявляет — FString Key = PartialKey + AbsPath;
1642   Если (AlreadyWarnedKeys.Contains(Key))
1644     Завершает вызов без значения
1646   Вызывает AlreadyWarnedKeys.Add(Key)
1648   Объявляет — FMessageLog EditorErrors("EditorErrors");
1649   Объявляет — TSharedRef<FTokenizedMessage> Message = EditorErrors.Message(EMessageSeverity::Warning);
1650   Если (File.EndsWith(TEXT(".ini")))
1652     Вызывает Message->AddToken(FURLToken::Create(FString::Printf(TEXT("file://%s"), *AbsPath), LOCTEXT("DeprecatedConfig_URLCLick", "Click to open file")))
1654   Вызывает Message->AddToken(FTextToken::Create(Msg))
1655   Вызывает EditorErrors.Notify()
1659 Вызывает UE_LOGF(LogConfig, Warning, "%ls", *Msg.ToString())
```

<a id="sym-1198757"></a>

## __anone46580500311::WarnAboutSectionRemap

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1663 · function

```
void __anone46580500311::WarnAboutSectionRemap(const FString & OldValue,const FString & NewValue,const FString & File)
```

AST · строки 1663–1685

```
1665 Если (!GAllowConfigRemapWarning)
1667   Завершает вызов без значения
1670 Объявляет — FFormatNamedArguments Arguments;
1671 Вызывает Arguments.Add(TEXT("OldValue"), FText::FromString(OldValue))
1672 Вызывает Arguments.Add(TEXT("NewValue"), FText::FromString(NewValue))
1673 Вызывает Arguments.Add(TEXT("File"), FText::FromString(File))
1674 Объявляет — FText Msg = FText::Format(LOCTEXT("DeprecatedConfig", "Found a deprecated ini section name in {File}. Search for [{OldValue}] and replace with [{NewValue}]"), Arguments);
1676 Объявляет — FString Key = OldValue;
1677 Если (!IsInGameThread())
1679   Вызывает AsyncTask( ENamedThreads::GameThread, [Msg, Key, File]() { LogOrEditorWarning(Msg, Key, File); })
1681 Иначе
1683   Вызывает LogOrEditorWarning(Msg, Key, File)
```

<a id="sym-1198758"></a>

## __anone46580500311::WarnAboutSectionRemap::__anone46580500402

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1679 · function

```
__anone46580500311::WarnAboutSectionRemap::__anone46580500402()
```

Лямбда AST · строки 1679–1679

```
1679 Захват лямбды — [Msg, Key, File]
1679 Вызывает LogOrEditorWarning(Msg, Key, File)
```

<a id="sym-1198759"></a>

## __anone46580500311::WarnAboutKeyRemap

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1688 · function

```
void __anone46580500311::WarnAboutKeyRemap(const FString & OldValue,const FString & NewValue,const FString & Section,const FString & File)
```

AST · строки 1688–1706

```
1690 Объявляет — FFormatNamedArguments Arguments;
1691 Вызывает Arguments.Add(TEXT("OldValue"), FText::FromString(OldValue))
1692 Вызывает Arguments.Add(TEXT("NewValue"), FText::FromString(NewValue))
1693 Вызывает Arguments.Add(TEXT("Section"), FText::FromString(Section))
1694 Вызывает Arguments.Add(TEXT("File"), FText::FromString(File))
1695 Объявляет — FText Msg = FText::Format(LOCTEXT("DeprecatedConfigKey", "Found a deprecated ini key name in {File}. Search for [{OldValue}] and replace with [{NewValue}]"), Arguments);
1697 Объявляет — FString Key = OldValue+Section;
1698 Если (!IsInGameThread())
1700   Вызывает AsyncTask( ENamedThreads::GameThread, [Msg, Key, File]() { LogOrEditorWarning(Msg, Key, File); })
1702 Иначе
1704   Вызывает LogOrEditorWarning(Msg, Key, File)
```

<a id="sym-1198760"></a>

## __anone46580500311::WarnAboutKeyRemap::__anone46580500502

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1700 · function

```
__anone46580500311::WarnAboutKeyRemap::__anone46580500502()
```

Лямбда AST · строки 1700–1700

```
1700 Захват лямбды — [Msg, Key, File]
1700 Вызывает LogOrEditorWarning(Msg, Key, File)
```

<a id="sym-1198761"></a>

## OverrideFileFromCommandline

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1728 · function

```
bool OverrideFileFromCommandline(FString & InOutFilename)
```

AST · строки 1728–1782

```
1730 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
1745   Объявляет — static bool bHasCachedData = false;
1747   Объявляет — static TArray<FString> Files;
1748   Если (UNLIKELY(!bHasCachedData))
1750     Объявляет — FString StagedFilePaths;
1751     Если (FParse::Value(FCommandLine::Get(), CommandlineOverrideSpecifiers::IniFileOverrideIdentifier, StagedFilePaths, false))
1753       Вызывает StagedFilePaths.ParseIntoArray(Files, TEXT(","), true)
1756     Записывает в bHasCachedData значение true
1759   Если (Files.Num() > 0)
1761     Объявляет — FString RelativePath = InOutFilename;
1762     Если (FPaths::IsUnderDirectory(RelativePath, FPaths::RootDir()))
1764       Вызывает FPaths::MakePathRelativeTo(RelativePath, *FPaths::RootDir())
1766       Цикл — for (int32 Index = 0; Index < Files.Num(); Index++)
1768         Объявляет — FString NormalizedOverride = Files[Index];
1769         Вызывает FPaths::NormalizeFilename(NormalizedOverride)
1770         Если (NormalizedOverride.EndsWith(RelativePath))
1772           Записывает в InOutFilename значение Files[Index]
1773           Вызывает UE_LOGF(LogConfig, Warning, "Loading override ini file: %ls ", *Files[Index])
1774           Возвращает true
1781 Возвращает false
```

<a id="sym-1198762"></a>

## FConfigFile::ApplyFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1784 · function

```
bool FConfigFile::ApplyFile(const FConfigCommandStream * File)
```

AST · строки 1784–1820

```
1787 Перебор — for (const TPair<FString, FConfigCommandStreamSection>& SourceSectionIt : *File)
1789   Объявляет — TSet<FName> RemovedKeys;
1791   Объявляет — const FConfigCommandStreamSection* SourceSection = &SourceSectionIt.Value;
1792   Объявляет — FConfigSection* TargetSection = FindOrAddSectionInternal(SourceSectionIt.Key);
1795   Вызывает FixupArrayOfStructKeysForSection(TargetSection, SourceSectionIt.Key, PerObjectConfigArrayOfStructKeys)
1797   Перебор — for (const TPair<FName, FConfigValue>& SourceValue : *SourceSection)
1799     Объявляет — FName Key = SourceValue.Key;
1800     Объявляет — FString Value = SourceValue.Value.GetSavedValue();
1801     Объявляет — FConfigValue::EValueType ValueType = SourceValue.Value.ValueType;
1806     Если (File->bIsSavedConfigFile && !RemovedKeys.Contains(Key))
1808       Вызывает TargetSection->Remove(Key)
1809       Вызывает RemovedKeys.Add(Key)
1815     Вызывает ProcessCommand(TargetSection, SourceSectionIt.Key, ValueType, Key, MoveTemp(Value))
1819 Возвращает true
```

<a id="sym-1198763"></a>

## FConfigFile::ProcessCommand

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1822 · function

```
void FConfigFile::ProcessCommand(FConfigSection * Section,FStringView SectionName,FConfigValue::EValueType Command,FName Key,FString && Value)
```

AST · строки 1822–1881

```
1824 Выбор ветви — switch (Command)
1826   Ветка FConfigValue::EValueType::Set
1828     Если (!Section->HandleArrayOfKeyedStructsCommand(Key, MoveTemp(Value)))
1831       Объявляет — FConfigValue* ConfigValue = Section->Find(Key);
1832       Если (!ConfigValue)
1834         Вызывает Section->Add(Key, FConfigValue(Section, Key, MoveTemp(Value)))
1836       Иначе
1838         Записывает в *ConfigValue значение MoveTemp(Value)
1841     Выходит из ближайшего цикла или switch — break;
1842   Ветка FConfigValue::EValueType::ArrayAddUnique
1844     Вызывает Section->HandleAddCommand(Key, MoveTemp(Value), false)
1845     Выходит из ближайшего цикла или switch — break;
1846   Ветка FConfigValue::EValueType::ArrayAdd
1848     Вызывает Section->HandleAddCommand(Key, MoveTemp(Value), true)
1849     Выходит из ближайшего цикла или switch — break;
1850   Ветка FConfigValue::EValueType::Remove
1852     Вызывает Section->RemoveSingleStable(Key, Value)
1853     Выходит из ближайшего цикла или switch — break;
1854   Ветка FConfigValue::EValueType::Clear
1856     Вызывает Section->RemoveStable(Key)
1859     Вызывает Section->EmptyInitializedKeys.Remove(Key)
1860     Выходит из ближайшего цикла или switch — break;
1861   Ветка FConfigValue::EValueType::InitializeToEmpty
1863     Вызывает Section->EmptyInitializedKeys.Add(Key)
1866     Вызывает Section->RemoveStable(Key)
1867     Выходит из ближайшего цикла или switch — break;
1868   Ветка FConfigValue::EValueType::ArrayOfStructKey
1870     Вызывает Section->ArrayOfStructKeys.Add(Key, MoveTemp(Value))
1871     Выходит из ближайшего цикла или switch — break;
1872   Ветка FConfigValue::EValueType::POCArrayOfStructKey
1875     Объявляет — TMap<FName, FString>& POCKeys = FindOrAddHeterogeneous(PerObjectConfigArrayOfStructKeys, SectionName);
1876     Вызывает POCKeys.Add(Key, MoveTemp(Value))
1878     Выходит из ближайшего цикла или switch — break;
1879   Ветка default
1879     Вызывает unimplemented()
```

<a id="sym-1198764"></a>

## ConditionalInitializeLoadType

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1884 · function

```
void ConditionalInitializeLoadType(FConfigFile * File,UE::ConfigAccessTracking::ELoadType LoadType,FName FileName)
```

AST · строки 1884–1895

```
1887 Если (File->LoadType == UE::ConfigAccessTracking::ELoadType::Uninitialized)
1889   Записывает в File->LoadType значение LoadType
1891 Если (File->Name.IsNone())
1893   Записывает в File->Name значение FileName
```

<a id="sym-1198765"></a>

## ConditionalInitializeLoadType

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1896 · function

```
void ConditionalInitializeLoadType(FConfigCommandStream * File,UE::ConfigAccessTracking::ELoadType LoadType,FName FileName)
```

AST · строки 1896–1899

```
1898 Пустое тело функции.
```

<a id="sym-1198766"></a>

## FillFileFromBuffer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 1903 · function

```
void FillFileFromBuffer(FileType * File,FStringView Buffer,bool bHandleSymbolCommands,const FString & FileHint)
```

AST · строки 1903–2170

```
1905 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
1907 Объявляет — static const FName ConfigFileClassName = "ConfigFile";
1908 Объявляет — const FName FileName = FName(*FileHint);
1909 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(FileName, ELLMTagSet::Assets)
1910 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(ConfigFileClassName, ELLMTagSet::AssetClasses)
1911 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(FileName, ConfigFileClassName, FileName)
1913 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
1914   Вызывает ConditionalInitializeLoadType(File, UE::ConfigAccessTracking::ELoadType::LocalSingleIniFile, FileName)
1917 Объявляет — const TCHAR* Ptr = Buffer.GetData();
1919 Операция — using SectionType = typename FileType::SectionType;
1920 Объявляет — SectionType* CurrentSection = nullptr;
1922 Объявляет — FString CurrentSectionName;
1923 Объявляет — FName CurrentKeyName;
1924 Объявляет — TMap<FString, FString>* CurrentKeyRemap = nullptr;
1925 Объявляет — TStringBuilder<128> TheLine;
1926 Объявляет — FString ProcessedValue;
1927 Объявляет — bool Done = false;
1928 Объявляет — bool bHasHandledMetadata = false;
1930 Объявляет — FParse::ELineExtendedFlags Flags = FParse::ELineExtendedFlags::SwallowDoubleSlashComments | FParse::ELineExtendedFlags::AllowBracketedMultiline | FParse::ELineExtendedFlags::AllowEscapedEOLMultiline | FParse::ELineExtendedFlags::SwallowExtraEOLs;
1935 Если (File->bPythonConfigParserMode)
1937   Записывает в Flags значение FParse::ELineExtendedFlags::OldExactMode
1940 Цикл с условием — while (!Done && Ptr - Buffer.GetData() < Buffer.Len())
1943   Цикл с условием — while (*Ptr == '\r' || *Ptr == '\n')
1945     Операция — Ptr++
1949   Объявляет — int32 LinesConsumed = 0;
1950   Вызывает FParse::LineExtended(&Ptr, /* reset */ TheLine, LinesConsumed, Flags)
1951   Если (Ptr == nullptr || *Ptr == 0)
1953     Записывает в Done значение true
1955   Объявляет — int32 LineLen = TheLine.Len();
1956   Объявляет — TCHAR* Start = const_cast<TCHAR*>(*TheLine);
1959   Цикл с условием — while( *Start && FChar::IsWhitespace(Start[LineLen-1]) )
1961     Записывает в Start[LineLen-1] значение TEXT('\0')
1962     Операция — LineLen--
1986   Если ( *Start=='[' && Start[LineLen-1]==']' )
1989     Операция — Start++
1990     Операция — LineLen--
1991     Записывает в Start[LineLen-1] значение TEXT('\0')
1992     Операция — LineLen--
1995     Записывает в CurrentSectionName значение Start
1996     Записывает в CurrentKeyName значение NAME_None
1999     Объявляет — const FString* FoundRemap;
2000     Если ((FoundRemap = SectionRemap.Find(CurrentSectionName)) != nullptr)
2003       Вызывает WarnAboutSectionRemap(CurrentSectionName, *FoundRemap, FileHint)
2005       Записывает в CurrentSectionName значение *FoundRemap
2007     Если (CurrentSection)
2009       Вызывает CurrentSection->Shrink()
2011     Записывает в CurrentSection значение File->FindOrAddSectionInternal(CurrentSectionName)
2014     Записывает в CurrentKeyRemap значение KeyRemap.Find(CurrentSectionName)
2017     Если (File->PerObjectConfigArrayOfStructKeys.Num() > 0)
2019       Вызывает FixupArrayOfStructKeysForSection(CurrentSection, CurrentSectionName, File->PerObjectConfigArrayOfStructKeys)
2024   Иначе
2024     Если ( CurrentSection && *Start )
2026       Объявляет — TCHAR* Value = 0;
2029       Если (*Start != (TCHAR)';')
2033         Если (File->bPythonConfigParserMode && !CurrentKeyName.IsNone() && FChar::IsWhitespace(*Start))
2035           Записывает в Value значение Start
2037         Иначе
2039           Записывает в Value значение FCString::Strstr(Start,TEXT("="))
2044       Если ( Value )
2046         Объявляет — SectionType* OriginalCurrentSection = CurrentSection;
2051         Объявляет — FConfigValue::EValueType Command = FConfigValue::EValueType::ArrayAdd;
2055         Если (Value != Start)
2058           Записывает в *Value++ значение TEXT('\0')
2060           Записывает в LineLen значение (int32)(Value - Start - 1)
2063           Цикл с условием — while (*Start && FChar::IsWhitespace(*Start))
2065             Операция — Start++
2066             Операция — LineLen--
2070           Если (Start[0] == '~')
2072             Операция — Start++
2073             Операция — LineLen--
2076           Если (bHandleSymbolCommands)
2078             Объявляет — TCHAR Cmd = Start[0];
2079             Если (Cmd == '+' || Cmd == '-' || Cmd == '.' || Cmd == '!' || Cmd == '@' || Cmd == '*' || Cmd == '^')
2081               Операция — Start++
2082               Операция — LineLen--
2084             Иначе
2086               Записывает в Cmd значение TEXT('\0')
2090             Объявляет — FConfigValue::EValueType* Lookup = CommandLookup.Find(Cmd);
2091             Если (Lookup == nullptr)
2093               Вызывает UE_LOGF(LogConfig, Log, "Found unknown ini command %c in an ini", Cmd)
2094               Переходит к следующей итерации — continue;
2096             Записывает в Command значение *Lookup
2100           Цикл с условием — while (*Start && FChar::IsWhitespace(Start[LineLen-1]))
2102             Записывает в Start[LineLen-1] значение TEXT('\0')
2103             Операция — LineLen--
2106           Объявляет — const TCHAR* KeyName = Start;
2108           Если (CurrentKeyRemap != nullptr)
2110             Объявляет — const FString* FoundRemap;
2111             Если ((FoundRemap = CurrentKeyRemap->Find(KeyName)) != nullptr)
2113               Вызывает WarnAboutKeyRemap(KeyName, *FoundRemap, CurrentSectionName, FileHint)
2116               Записывает в KeyName значение **FoundRemap
2119               Объявляет — int32 ColonLoc;
2120               Если (FoundRemap->FindChar(':', ColonLoc))
2123                 Записывает в CurrentSection значение File->FindOrAddSectionInternal(*FoundRemap->Mid(0, ColonLoc))
2125                 Записывает в KeyName значение **FoundRemap + ColonLoc + 1
2130           Записывает в CurrentKeyName значение FName(KeyName)
2134         Цикл с условием — while ( *Value && FChar::IsWhitespace(*Value) )
2136           Операция — Value++
2140         Цикл с условием — while( *Value && FChar::IsWhitespace(Value[FCString::Strlen(Value)-1]) )
2142           Записывает в Value[FCString::Strlen(Value)-1] значение TEXT('\0')
2145         Вызывает ProcessedValue.Reset()
2148         Если ( *Value=='\"' )
2150           Вызывает FParse::QuotedString(Value, ProcessedValue)
2152         Иначе
2154           Записывает в ProcessedValue значение Value
2157         Вызывает File->ProcessCommand(CurrentSection, FStringView(CurrentSectionName), Command, CurrentKeyName, MoveTemp(ProcessedValue))
2160         Записывает в CurrentSection значение OriginalCurrentSection
2163         Записывает в File->Dirty значение true
2169 Вызывает File->Shrink()
```

<a id="sym-1198767"></a>

## FillFileFromDisk

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2173 · function

```
bool FillFileFromDisk(FileType * File,const FString & Filename,bool bHandleSymbolCommands)
```

AST · строки 2173–2188

```
2175 Объявляет — FString Text;
2177 Объявляет — FString FinalFileName = Filename;
2178 Объявляет — bool bFoundOverride = OverrideFileFromCommandline(FinalFileName);
2180 Если (LoadConfigFileWrapper(*FinalFileName, Text, bFoundOverride))
2182   Вызывает FillFileFromBuffer(File, Text, bHandleSymbolCommands, Filename)
2183   Возвращает true
2186 Вызывает checkf(!bFoundOverride, TEXT("Failed to Load config override %s"), *FinalFileName)
2187 Возвращает false
```

<a id="sym-1198768"></a>

## FConfigFile::FillFileFromBuffer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2191 · function

```
void FConfigFile::FillFileFromBuffer(FStringView Buffer,bool bHandleSymbolCommands,const FString & FileHint)
```

AST · строки 2191–2194

```
2193 Вызывает ::FillFileFromBuffer(this, Buffer, bHandleSymbolCommands, FileHint)
```

<a id="sym-1198769"></a>

## FConfigFile::FillFileFromDisk

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2196 · function

```
bool FConfigFile::FillFileFromDisk(const FString & Filename,bool bHandleSymbolCommands)
```

AST · строки 2196–2199

```
2198 Возвращает ::FillFileFromDisk(this, Filename, bHandleSymbolCommands)
```

<a id="sym-1198770"></a>

## FConfigFile::CombineFromBuffer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2201 · function

```
void FConfigFile::CombineFromBuffer(const FString & Buffer,const FString & FileHint,bool bHandleSymbolCommands)
```

AST · строки 2201–2204

```
2203 Вызывает ::FillFileFromBuffer(this, Buffer, bHandleSymbolCommands, FileHint)
```

<a id="sym-1198771"></a>

## FConfigFile::ProcessInputFileContents

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2211 · function

```
void FConfigFile::ProcessInputFileContents(FStringView Contents,const FString & FileHint)
```

AST · строки 2211–2214

```
2213 Вызывает ::FillFileFromBuffer(this, Contents, false, FileHint)
```

<a id="sym-1198772"></a>

## FConfigFile::Read

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2216 · function

```
void FConfigFile::Read(const FString & Filename)
```

AST · строки 2216–2219

```
2218 Вызывает ::FillFileFromDisk(this, Filename, false)
```

<a id="sym-1198773"></a>

## FConfigFile::ShouldExportQuotedString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2221 · function

```
bool FConfigFile::ShouldExportQuotedString(const FString & PropertyValue)
```

AST · строки 2221–2280

```
2223 Объявляет — bool bEscapeNextChar = false;
2224 Объявляет — bool bIsWithinQuotes = false;
2227 Объявляет — const TCHAR* const DataPtr = *PropertyValue;
2228 Цикл — for (const TCHAR* CharPtr = DataPtr; *CharPtr; ++CharPtr)
2230   Объявляет — const TCHAR ThisChar = *CharPtr;
2231   Объявляет — const TCHAR NextChar = *(CharPtr + 1);
2233   Объявляет — const bool bIsFirstChar = CharPtr == DataPtr;
2234   Объявляет — const bool bIsLastChar = NextChar == 0;
2236   Если (ThisChar == TEXT('"') && !bEscapeNextChar)
2238     Записывает в bIsWithinQuotes значение !bIsWithinQuotes
2240   Записывает в bEscapeNextChar значение ThisChar == TEXT('\\') && bIsWithinQuotes && !bEscapeNextChar
2243   Если (ThisChar == TEXT(' ') && (bIsFirstChar || bIsLastChar))
2245     Возвращает true
2249   Если (ThisChar == TEXT('"') && bIsFirstChar)
2251     Возвращает true
2255   Если (ThisChar == TEXT('\\') && bIsLastChar)
2257     Возвращает true
2261   Если ((ThisChar == TEXT('{') || ThisChar == TEXT('}')) && !bIsWithinQuotes)
2263     Возвращает true
2267   Если ((ThisChar == TEXT('/') && NextChar == TEXT('/')) && !bIsWithinQuotes)
2269     Возвращает true
2273   Если (!bEscapeNextChar && (NextChar == TEXT('\r') || NextChar == TEXT('\n')))
2275     Возвращает true
2279 Возвращает false
```

<a id="sym-1198774"></a>

## FConfigFile::GenerateExportedPropertyLine

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2282 · function

```
FString FConfigFile::GenerateExportedPropertyLine(const FString & PropertyName,const FString & PropertyValue)
```

AST · строки 2282–2287

```
2284 Объявляет — FString Out;
2285 Вызывает AppendExportedPropertyLine(Out, PropertyName, PropertyValue)
2286 Возвращает Out
```

<a id="sym-1198775"></a>

## FConfigFile::AppendExportedPropertyLine

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2289 · function

```
void FConfigFile::AppendExportedPropertyLine(FString & Out,const FString & PropertyName,const FString & PropertyValue)
```

AST · строки 2289–2309

```
2292 Вызывает Out.Append(PropertyName)
2294 Вызывает Out.AppendChar(TEXT('='))
2296 Если (FConfigFile::ShouldExportQuotedString(PropertyValue))
2298   Вызывает Out.AppendChar(TEXT('"'))
2299   Вызывает Out.Append(PropertyValue.ReplaceCharWithEscapedChar())
2300   Вызывает Out.AppendChar(TEXT('"'))
2302 Иначе
2304   Вызывает Out.Append(PropertyValue)
2307 Объявляет — static const int32 LineTerminatorLen = FCString::Strlen(LINE_TERMINATOR);
2308 Вызывает Out.Append(LINE_TERMINATOR, LineTerminatorLen)
```

<a id="sym-1198776"></a>

## FConfigFile::OverrideFromCommandline

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2317 · function

```
void FConfigFile::OverrideFromCommandline(FConfigCommandStream * File,const FString & Filename)
```

AST · строки 2317–2411

```
2319 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
2327   Объявляет — TStringBuilder<260> IniSwitchStringBuilder;
2328   Вызывает IniSwitchStringBuilder.Append(CommandlineOverrideSpecifiers::IniSwitchIdentifier)
2329   Вызывает IniSwitchStringBuilder.Append(FPathViews::GetBaseFilename(Filename))
2330   Вызывает IniSwitchStringBuilder.Append(TEXT(":"))
2334   Если (FCString::Strifind(FCommandLine::Get(), *IniSwitchStringBuilder, true) == nullptr)
2336     Завершает вызов без значения
2340   Объявляет — const FStringView IniSwitch = *IniSwitchStringBuilder;
2341   Объявляет — const TCHAR* RemainingCommandLineStream = FCommandLine::Get();
2343   Объявляет — FString NextCommandLineArgumentToken;
2344   Цикл с условием — while (FParse::Token(RemainingCommandLineStream, NextCommandLineArgumentToken, /*bUseEscape=*/false))
2346     Если (NextCommandLineArgumentToken.StartsWith(IniSwitch))
2348       Объявляет — FString SettingsString = NextCommandLineArgumentToken.RightChop(IniSwitch.Len());
2353       Объявляет — TArray<FString> SettingPairs;
2355       Объявляет — FString NextSettingToken;
2356       Объявляет — const TCHAR* SettingsStream = *SettingsString;
2357       Цикл с условием — while (FParse::Expression(SettingsStream, NextSettingToken, false, CommandlineOverrideSpecifiers::PropertySeperator))
2359         Вызывает SettingPairs.Add(MoveTemp(NextSettingToken))
2363       Цикл — for (int32 Index = 0; Index < SettingPairs.Num(); Index++)
2366         Объявляет — FString SectionAndKey, Value;
2367         Если (SettingPairs[Index].Split(TEXT("="), &SectionAndKey, &Value))
2370           Объявляет — int32 SectionNameEndIndex = SectionAndKey.Find(CommandlineOverrideSpecifiers::PropertyStartIdentifier, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
2372           Если (SectionNameEndIndex == INDEX_NONE || SectionNameEndIndex == 0)
2374             Переходит к следующей итерации — continue;
2377           Объявляет — FString Section = SectionAndKey.Left(SectionNameEndIndex);
2380           Записывает в Section значение Section.Replace(CommandlineOverrideSpecifiers::IniNameEndIdentifier, TEXT(""))
2381           Записывает в Section значение Section.Replace(CommandlineOverrideSpecifiers::PropertyStartIdentifier, TEXT(""))
2382           Записывает в Section значение Section.Replace(CommandlineOverrideSpecifiers::SectionStartIdentifier, TEXT(""))
2384           Объявляет — FString PropertyKey = SectionAndKey.Mid(SectionNameEndIndex + UE_ARRAY_COUNT(CommandlineOverrideSpecifiers::PropertyStartIdentifier) - 1);
2387           Если (Value.Len() > 1 && Value.StartsWith(TEXT("\"")) && Value.EndsWith(TEXT("\"")))
2389             Записывает в Value значение Value.Mid(1, Value.Len() - 2)
2392           Объявляет — FConfigValue::EValueType ValueType = FConfigValue::EValueType::Set;
2393           Если (PropertyKey.StartsWith(TEXT("-")))
2395             Вызывает PropertyKey.RemoveFromStart(TEXT("-"))
2396             Записывает в ValueType значение FConfigValue::EValueType::Remove
2398           Иначе
2398             Если (PropertyKey.StartsWith(TEXT("+")))
2400               Вызывает PropertyKey.RemoveFromStart(TEXT("+"))
2401               Записывает в ValueType значение FConfigValue::EValueType::ArrayAdd
2404           Объявляет — FConfigCommandStreamSection* SectionToModify = File->FindOrAddSectionInternal(Section);
2405           Вызывает SectionToModify->Emplace(*PropertyKey, FConfigValue(MoveTemp(Value), ValueType))
```

<a id="sym-1198777"></a>

## FConfigFile::OverrideFromCommandline

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2413 · function

```
void FConfigFile::OverrideFromCommandline(FConfigFile * File,const FString & Filename)
```

AST · строки 2413–2530

```
2415 Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
2418   Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
2419   Если (bUseNewDynamicLayers)
2421     Завершает вызов без значения
2430   Объявляет — TStringBuilder<260> IniSwitchStringBuilder;
2431   Вызывает IniSwitchStringBuilder.Append(CommandlineOverrideSpecifiers::IniSwitchIdentifier)
2432   Вызывает IniSwitchStringBuilder.Append(FPathViews::GetBaseFilename(Filename))
2433   Вызывает IniSwitchStringBuilder.Append(TEXT(":"))
2437   Если (FCString::Strifind(FCommandLine::Get(), *IniSwitchStringBuilder, true) == nullptr)
2439     Завершает вызов без значения
2443   Объявляет — const FStringView IniSwitch = *IniSwitchStringBuilder;
2444   Объявляет — const TCHAR* RemainingCommandLineStream = FCommandLine::Get();
2446   Объявляет — FString NextCommandLineArgumentToken;
2447   Цикл с условием — while(FParse::Token(RemainingCommandLineStream, NextCommandLineArgumentToken, /*bUseEscape=*/false))
2449     Если (NextCommandLineArgumentToken.StartsWith(IniSwitch))
2451       Объявляет — FString SettingsString = NextCommandLineArgumentToken.RightChop(IniSwitch.Len());
2456       Объявляет — TArray<FString> SettingPairs;
2458       Объявляет — FString NextSettingToken;
2459       Объявляет — const TCHAR* SettingsStream = *SettingsString;
2460       Цикл с условием — while (FParse::Token(SettingsStream, NextSettingToken, false, CommandlineOverrideSpecifiers::PropertySeperator))
2462         Вызывает SettingPairs.Add(MoveTemp(NextSettingToken))
2466       Цикл — for (int32 Index = 0; Index < SettingPairs.Num(); Index++)
2469         Объявляет — FString SectionAndKey, Value;
2470         Если (SettingPairs[Index].Split(TEXT("="), &SectionAndKey, &Value))
2473           Объявляет — int32 SectionNameEndIndex = SectionAndKey.Find(CommandlineOverrideSpecifiers::PropertyStartIdentifier, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
2475           Если (SectionNameEndIndex == INDEX_NONE || SectionNameEndIndex == 0)
2477             Переходит к следующей итерации — continue;
2481           Объявляет — FConfigCommandlineOverride& CommandlineOption = File->CommandlineOptions[File->CommandlineOptions.Emplace()];
2482           Записывает в CommandlineOption.BaseFileName значение *FPaths::GetBaseFilename(Filename)
2483           Записывает в CommandlineOption.Section значение SectionAndKey.Left(SectionNameEndIndex)
2486           Записывает в CommandlineOption.Section значение CommandlineOption.Section.Replace(CommandlineOverrideSpecifiers::IniNameEndIdentifier, TEXT(""))
2487           Записывает в CommandlineOption.Section значение CommandlineOption.Section.Replace(CommandlineOverrideSpecifiers::PropertyStartIdentifier, TEXT(""))
2488           Записывает в CommandlineOption.Section значение CommandlineOption.Section.Replace(CommandlineOverrideSpecifiers::SectionStartIdentifier, TEXT(""))
2490           Записывает в CommandlineOption.PropertyKey значение SectionAndKey.Mid(SectionNameEndIndex + UE_ARRAY_COUNT(CommandlineOverrideSpecifiers::PropertyStartIdentifier) - 1)
2493           Если (Value.Len() > 1 && Value.StartsWith(TEXT("\"")) && Value.EndsWith(TEXT("\"")))
2495             Записывает в CommandlineOption.PropertyValue значение Value.Mid(1, Value.Len() - 2)
2497           Иначе
2499             Записывает в CommandlineOption.PropertyValue значение Value
2503           Если (CommandlineOption.PropertyKey.StartsWith(TEXT("-")))
2505             Вызывает CommandlineOption.PropertyKey.RemoveFromStart(TEXT("-"))
2507             Объявляет — TArray<FString> ValueArray;
2508             Вызывает File->GetArray(*CommandlineOption.Section, *CommandlineOption.PropertyKey, ValueArray)
2509             Вызывает ValueArray.Remove(CommandlineOption.PropertyValue)
2510             Вызывает File->SetArray(*CommandlineOption.Section, *CommandlineOption.PropertyKey, ValueArray)
2512           Иначе
2512             Если (CommandlineOption.PropertyKey.StartsWith(TEXT("+")))
2514               Вызывает CommandlineOption.PropertyKey.RemoveFromStart(TEXT("+"))
2516               Объявляет — TArray<FString> ValueArray;
2517               Вызывает File->GetArray(*CommandlineOption.Section, *CommandlineOption.PropertyKey, ValueArray)
2518               Вызывает ValueArray.Add(CommandlineOption.PropertyValue)
2519               Вызывает File->SetArray(*CommandlineOption.Section, *CommandlineOption.PropertyKey, ValueArray)
2521             Иначе
2523               Вызывает File->SetString(*CommandlineOption.Section, *CommandlineOption.PropertyKey, *CommandlineOption.PropertyValue)
```

<a id="sym-1198778"></a>

## UE::ConfigCacheIni::Private::FImpl::DoesConfigPropertyValueMatch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2547 · function

```
bool UE::ConfigCacheIni::Private::FImpl::DoesConfigPropertyValueMatch(const FConfigSection * InSection,const FName & InPropertyName,const FString & InPropertyValue)
```

AST · строки 2547–2577

```
2549 Объявляет — bool bFoundAMatch = false;
2551 Если (InSection)
2553   Объявляет — const bool bIsInputStringValidFloat = FDefaultValueHelper::IsStringValidFloat(InPropertyValue);
2556   Цикл — for (FConfigSection::TConstKeyIterator It(*InSection, InPropertyName); It && !bFoundAMatch; ++It)
2558     Объявляет — const FString& PropertyValue = It.Value().GetSavedValueForWriting();
2559     Записывает в bFoundAMatch значение PropertyValue.Len() == InPropertyValue.Len() && PropertyValue == InPropertyValue
2564     Если (!bFoundAMatch)
2567       Если (bIsInputStringValidFloat && FDefaultValueHelper::IsStringValidFloat(PropertyValue))
2569         Записывает в bFoundAMatch значение FCString::Atof(*PropertyValue) == FCString::Atof(*InPropertyValue)
2576 Возвращает bFoundAMatch
```

<a id="sym-1198779"></a>

## PropertySetFromCommandlineOption

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2593 · function

```
bool PropertySetFromCommandlineOption(const FConfigFile * InConfigFile,const FString & InSectionName,const FName & InPropertyName,const FString & InPropertyValue)
```

AST · строки 2593–2606

```
2595 Объявляет — FString Value;
2596 Если (InConfigFile->Branch != nullptr)
2598   Объявляет — FConfigCommandStreamSection* Section = InConfigFile->Branch->CommandLineOverrides.Find(InSectionName);
2599   Если (Section != nullptr)
2601     Возвращает Section->FindPair(InPropertyName, InPropertyValue) != nullptr
2605 Возвращает false
```

<a id="sym-1198780"></a>

## FConfigFile::WriteTempFileThenMove

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2608 · function

```
bool FConfigFile::WriteTempFileThenMove()
```

AST · строки 2608–2617

```
2610 Ветка препроцессора — #if PLATFORM_DESKTOP && WITH_EDITOR
2611   Объявляет — bool bWriteTempFileThenMove = !FApp::IsGame() && !FApp::IsUnattended();
2612   Ветка препроцессора — #else // PLATFORM_DESKTOP
2613     Объявляет — bool bWriteTempFileThenMove = false;
2616 Возвращает bWriteTempFileThenMove
```

<a id="sym-1198781"></a>

## FConfigFile::Write

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2619 · function

```
bool FConfigFile::Write(const FString & Filename,bool bDoRemoteWrite,const FString & PrefixText)
```

AST · строки 2619–2628

```
2621 Объявляет — TMap<FString, FString> SectionTexts;
2622 Объявляет — TArray<FString> SectionOrder;
2623 Если (!PrefixText.IsEmpty())
2625   Вызывает SectionTexts.Add(FString(), PrefixText)
2627 Возвращает WriteInternal(Filename, bDoRemoteWrite, SectionTexts, SectionOrder, nullptr)
```

<a id="sym-1198782"></a>

## FConfigFile::WriteToString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2630 · function

```
void FConfigFile::WriteToString(FString & InOutText,const FString & SimulatedFilename,const FString & PrefixText)
```

AST · строки 2630–2643

```
2632 Объявляет — TMap<FString, FString> SectionTexts;
2633 Объявляет — TArray<FString> SectionOrder;
2634 Если (!PrefixText.IsEmpty())
2636   Вызывает SectionTexts.Add(FString(), PrefixText)
2639 Объявляет — int32 IniCombineThreshold = MAX_int32;
2640 Объявляет — bool bIsADefaultIniWrite = IsADefaultIniWrite(SimulatedFilename, IniCombineThreshold);
2642 Вызывает WriteToStringInternal(InOutText, bIsADefaultIniWrite, IniCombineThreshold, SectionTexts, SectionOrder)
```

<a id="sym-1198783"></a>

## FConfigFile::IsADefaultIniWrite

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2645 · function

```
bool FConfigFile::IsADefaultIniWrite(const FString & Filename,int32 & OutIniCombineThreshold) const
```

AST · строки 2645–2665

```
2647 Объявляет — bool bIsADefaultIniWrite = Branch != nullptr && Filename != Branch->IniPath;
2649 Записывает в OutIniCombineThreshold значение MAX_int32
2650 Если (bIsADefaultIniWrite)
2653   Объявляет — FString IniName = FPaths::GetCleanFilename(Filename);
2654   Перебор — for (const auto& HierarchyFileIt : Branch->Hierarchy)
2656     Если (FPaths::GetCleanFilenameUtf8(HierarchyFileIt.Value) == IniName)
2658       Записывает в OutIniCombineThreshold значение HierarchyFileIt.Key
2659       Выходит из ближайшего цикла или switch — break;
2664 Возвращает bIsADefaultIniWrite
```

<a id="sym-1198784"></a>

## FConfigFile::WriteInternal

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2667 · function

```
bool FConfigFile::WriteInternal(const FString & Filename,bool bDoRemoteWrite,TMap<FString,FString> & InOutSectionTexts,const TArray<FString> & InSectionOrder,FString * OriginalContents)
```

AST · строки 2667–2707

```
2669 Объявляет — int32 IniCombineThreshold = MAX_int32;
2670 Объявляет — bool bIsADefaultIniWrite = IsADefaultIniWrite(Filename, IniCombineThreshold);
2672 Объявляет — FString Text;
2673 Вызывает WriteToStringInternal(Text, bIsADefaultIniWrite, IniCombineThreshold, InOutSectionTexts, InSectionOrder)
2676 Если (!bIsADefaultIniWrite && Text.TrimStart().Len() == 0)
2678   Вызывает DeleteConfigFileWrapper(*Filename)
2679   Возвращает true
2682 Если (!Dirty || NoSave || !AreWritesAllowedGlobally())
2684   Возвращает true
2687 Если (bDoRemoteWrite)
2690   Вызывает FRemoteConfig::Get()->Write(*Filename, Text)
2694 Если (OriginalContents != nullptr && Text == *OriginalContents)
2696   Записывает в Dirty значение false
2697   Возвращает true
2700 Объявляет — bool bResult = SaveConfigFileWrapper(*Filename, Text);
2703 Записывает в Dirty значение !bResult
2706 Возвращает bResult
```

<a id="sym-1198785"></a>

## FConfigFile::WriteToStringInternal

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2709 · function

```
void FConfigFile::WriteToStringInternal(FString & InOutText,bool bIsADefaultIniWrite,int32 IniCombineThreshold,TMap<FString,FString> & InOutSectionTexts,const TArray<FString> & InSectionOrder)
```

AST с фрагментами · строки 2709–2915

```
2711 Объявляет — const int32 InitialInOutTextSize = InOutText.Len();
2714 Объявляет — int32 InitialEstimatedFinalTextSize = 0;
2715 Объявляет — int32 HighestPropertiesInSection = 0;
2716 Цикл — for (TIterator SectionIterator(*this); SectionIterator; ++SectionIterator)
2718   Записывает в HighestPropertiesInSection значение FMath::Max(HighestPropertiesInSection, SectionIterator.Value().Num())
2719   Обновляет InitialEstimatedFinalTextSize операцией += с ((SectionIterator.Value().Num() + 1) * 90)
2722 Записывает в InitialEstimatedFinalTextSize значение FMath::Min(InitialEstimatedFinalTextSize, 128 * 1024 * 1024)
2723 Вызывает InOutText.Reserve(InitialInOutTextSize + InitialEstimatedFinalTextSize)
2725 Объявляет — TArray<FString> SectionOrder;
2726 Вызывает SectionOrder.Reserve(InSectionOrder.Num() + this->Num())
2727 Вызывает SectionOrder.Append(InSectionOrder)
2728 Вызывает InOutSectionTexts.Reserve(InSectionOrder.Num() + this->Num())
2730 Объявляет — TArray<const FConfigValue*> CompletePropertyToWrite;
2731 Объявляет — FString PropertyNameString;
2732 Объявляет — TSet<FName> PropertiesAddedLookup;
2733 Вызывает PropertiesAddedLookup.Reserve(HighestPropertiesInSection)
2734 Объявляет — int32 EstimatedFinalTextSize = 0;
2737 Объявляет — const FConfigSection* SectionsToSaveSection = (bIsADefaultIniWrite || bCanSaveAllSections) ? nullptr : FindSection(SectionsToSaveStr);
2738 Объявляет — TArray<FString> SectionsToSave;
2739 Если (SectionsToSaveSection != nullptr)
2744   Объявляет — TArray<const FConfigValue*, TInlineAllocator<10>> SectionsToSaveValues;
2745   Вызывает SectionsToSaveSection->MultiFindPointer("Section", SectionsToSaveValues)
2746   Вызывает SectionsToSave.Reserve(SectionsToSaveValues.Num())
2747   Перебор — for (const FConfigValue* ConfigValue : SectionsToSaveValues)
2749     Вызывает SectionsToSave.Add(ConfigValue->GetValueForWriting())
2753 Цикл — for( TIterator SectionIterator(*this); SectionIterator; ++SectionIterator )
2755   Объявляет — const FString& SectionName = SectionIterator.Key();
2756   Объявляет — const FConfigSection& Section = SectionIterator.Value();
2759   Объявляет — bool bCanSaveThisSection = SectionsToSaveSection == nullptr || SectionsToSave.Contains(SectionName);
2760   Если (!bCanSaveThisSection)
2762     Переходит к следующей итерации — continue;
2766   Объявляет — const FConfigSection* SourceConfigSection = nullptr;
2767   Если (Branch != nullptr && Branch->FinalCombinedLayers.Num() > 0)
2770     Записывает в SourceConfigSection значение Branch->FinalCombinedLayers.FindSection(SectionName)
2772     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2773       Если (!SourceConfigSection && FPlatformProperties::RequiresCookedData() == false && SectionName.StartsWith(TEXT("/Script/")))
2776         Объявляет — const FString ShortSectionName = SectionName.Replace(TEXT("/Script/"), TEXT(""));
2777         Если (Branch->FinalCombinedLayers.FindSection(ShortSectionName) != nullptr)
2779           Вызывает UE_LOGF(LogConfig, Fatal, "Short config section found while looking for %ls", *SectionName)
2785   Вызывает InOutText.LeftInline(InitialInOutTextSize, EAllowShrinking::No)
2786   Вызывает PropertiesAddedLookup.Reset()
2788   Цикл — for( FConfigSection::TConstIterator It2(Section); It2; ++It2 )
2790     Объявляет — const FName PropertyName = It2.Key();
2792     Объявляет — const FString& PropertyValue = It2.Value().GetSavedValueForWriting();
2795     Если ( !PropertiesAddedLookup.Contains( PropertyName ) )
2798       Объявляет — const bool bOptionIsFromCommandline = PropertySetFromCommandlineOption(this, SectionName, PropertyName, PropertyValue);
2801       Объявляет — const bool bIsCurrentIniVersion = SectionName == CurrentIniVersionStr && PropertyName == VersionSectionName;
2804       Если ((bIsADefaultIniWrite || bIsCurrentIniVersion || !UE::ConfigCacheIni::Private::FImpl::DoesConfigPropertyValueMatch(SourceConfigSection, PropertyName, PropertyValue)) && !bOptionIsFromCommandline)
2809         Если ( InOutText.Len() == InitialInOutTextSize )
2811           Вызывает InOutText.Appendf(TEXT("[%s]" LINE_TERMINATOR_ANSI), *SectionName)
2814           Цикл — for (auto It = Section.ArrayOfStructKeys.CreateConstIterator(); It; ++It)
2816             Вызывает InOutText.Appendf(TEXT("@%s=%s" LINE_TERMINATOR_ANSI), *It.Key().ToString(), *It.Value())
2821         Вызывает CompletePropertyToWrite.Reset()
2822         Вызывает Section.MultiFindPointer( PropertyName, CompletePropertyToWrite, true )
2824         Если ( bIsADefaultIniWrite )
2826           Вызывает ProcessPropertyAndWriteForDefaults(IniCombineThreshold, CompletePropertyToWrite, InOutText, SectionName, PropertyName.ToString())
2828         Иначе
2830           Вызывает PropertyNameString.Reset(FName::StringBufferSize)
2831           Вызывает PropertyName.AppendString(PropertyNameString)
2832           Перебор — for (const FConfigValue* ConfigValue : CompletePropertyToWrite)
2835             Вызывает AppendExportedPropertyLine(InOutText, PropertyNameString, ConfigValue->GetSavedValueForWriting())
2839         Вызывает PropertiesAddedLookup.Add( PropertyName )
2846   Если (InOutText.Len() > InitialInOutTextSize)
2848     Записывает в InOutSectionTexts.FindOrAdd(SectionName) значение InOutText.RightChop(InitialInOutTextSize)
2851     Вызывает SectionOrder.Add(SectionName)
2853     Обновляет EstimatedFinalTextSize операцией += с InOutText.Len() - InitialInOutTextSize + 4
2855   Иначе
2857     Вызывает InOutSectionTexts.Remove(SectionName)
2862 Вызывает InOutText.LeftInline(InitialInOutTextSize, EAllowShrinking::No)
2863 Вызывает InOutText.Reserve(InitialInOutTextSize + EstimatedFinalTextSize)
2864 Объявляет — TSet<FString> SectionNamesLeftToWrite;
2865 Вызывает SectionNamesLeftToWrite.Reserve(InOutSectionTexts.Num())
2866 Перебор — for (TPair<FString,FString>& kvpair : InOutSectionTexts)
2868   Вызывает SectionNamesLeftToWrite.Add(kvpair.Key)
2871 Объявляет — static const FString BlankLine(TEXT(LINE_TERMINATOR_ANSI LINE_TERMINATOR_ANSI));
2872 Объявляет — auto AddSectionToText = [&InOutText, &InOutSectionTexts, &SectionNamesLeftToWrite](const FString& SectionName) { FString* SectionText = InOutSectionTexts.Find(SectionName); if (!SectionText) { return; } if (SectionNamesLeftToWrite.Remove(SectionName) == 0) { // We already wrote this section return; } InOutText.Append(*SectionText); if (!InOutText.EndsWith(BlankLine, ESearchCase::CaseSensitive)) { InOutText.Append(LINE_TERMINATOR); } };
2892 Вызывает AddSectionToText(FString())
2895 Перебор — for (FString& SectionName : SectionOrder)
2897   Вызывает AddSectionToText(SectionName)
2901 Если (SectionNamesLeftToWrite.Num() > 0)
2903   Объявляет — TArray<FString> RemainingNames;
2904   Вызывает RemainingNames.Reserve(SectionNamesLeftToWrite.Num())
2905   Перебор — for (FString& SectionName : SectionNamesLeftToWrite)
2907     Вызывает RemainingNames.Add(SectionName)
2909   Вызывает RemainingNames.Sort()
2910   Перебор — for (FString& SectionName : RemainingNames)
2912     Вызывает AddSectionToText(SectionName)
```

<a id="sym-1198786"></a>

## FConfigFile::WriteToStringInternal::__anone46580500602

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2873 · function

```
FConfigFile::WriteToStringInternal::__anone46580500602(const FString& SectionName)
```

Лямбда AST · строки 2873–2889

```
2872 Захват лямбды — [&InOutText, &InOutSectionTexts, &SectionNamesLeftToWrite]
2874 Объявляет — FString* SectionText = InOutSectionTexts.Find(SectionName);
2875 Если (!SectionText)
2877   Завершает вызов без значения
2879 Если (SectionNamesLeftToWrite.Remove(SectionName) == 0)
2882   Завершает вызов без значения
2884 Вызывает InOutText.Append(*SectionText)
2885 Если (!InOutText.EndsWith(BlankLine, ESearchCase::CaseSensitive))
2887   Вызывает InOutText.Append(LINE_TERMINATOR)
```

<a id="sym-1198787"></a>

## FConfigFile::AddMissingProperties

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2918 · function

```
void FConfigFile::AddMissingProperties(const FConfigFile & InSourceFile)
```

AST · строки 2918–2951

```
2920 Цикл — for( TConstIterator SourceSectionIt( InSourceFile ); SourceSectionIt; ++SourceSectionIt )
2922   Объявляет — const FString& SourceSectionName = SourceSectionIt.Key();
2923   Объявляет — const FConfigSection& SourceSection = SourceSectionIt.Value();
2927   Объявляет — FConfigSection* DestSection = FindOrAddSectionInternal( SourceSectionName );
2928   Вызывает DestSection->Reserve(SourceSection.Num())
2930   Цикл — for( FConfigSection::TConstIterator SourcePropertyIt( SourceSection ); SourcePropertyIt; ++SourcePropertyIt )
2932     Объявляет — const FName SourcePropertyName = SourcePropertyIt.Key();
2935     Если ( DestSection->Find( SourcePropertyName ) == nullptr )
2937       Объявляет — TArray<const FConfigValue*, TInlineAllocator<32>> Results;
2938       Вызывает SourceSection.MultiFindPointer(SourcePropertyName, Results, true)
2939       Перебор — for (const FConfigValue* Result : Results)
2941         Объявляет — FConfigValue& AddedValue = DestSection->Add(SourcePropertyName, *Result);
2942         Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
2943           Вызывает AddedValue.SetSectionAccess(DestSection->SectionAccess.GetReference())
2945         Записывает в Dirty значение true
```

<a id="sym-1198788"></a>

## FConfigFile::Dump

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2955 · function

```
void FConfigFile::Dump(FOutputDevice & Ar)
```

AST · строки 2955–2988

```
2957 Вызывает Ar.Logf( TEXT("FConfigFile::Dump") )
2959 Цикл — for( TMap<FString,FConfigSection>::TIterator It(*this); It; ++It )
2961   Вызывает Ar.Logf( TEXT("[%s]"), *It.Key() )
2962   Объявляет — TArray<FName> KeyNames;
2964   Объявляет — FConfigSection& Section = It.Value();
2965   Вызывает Section.GetKeys(KeyNames)
2966   Цикл — for(TArray<FName>::TConstIterator KeyNameIt(KeyNames);KeyNameIt;++KeyNameIt)
2968     Объявляет — const FName KeyName = *KeyNameIt;
2970     Объявляет — TArray<FConfigValue> Values;
2971     Вызывает Section.MultiFind(KeyName,Values,true)
2973     Если ( Values.Num() > 1 )
2975       Цикл — for ( int32 ValueIndex = 0; ValueIndex < Values.Num(); ValueIndex++ )
2977         Вызывает Ar.Logf(TEXT("	%s[%i]=%s"), *KeyName.ToString(), ValueIndex, *Values[ValueIndex].GetValue().ReplaceCharWithEscapedChar())
2980     Иначе
2982       Вызывает Ar.Logf(TEXT("	%s=%s"), *KeyName.ToString(), *Values[0].GetValue().ReplaceCharWithEscapedChar())
2986   Вызывает Ar.Log( LINE_TERMINATOR )
```

<a id="sym-1198789"></a>

## FConfigFile::GetArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 2990 · function

```
int32 FConfigFile::GetArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value) const
```

AST · строки 2990–3000

```
2992 Если (const FConfigSection* ConfigSection = FindSection(Section))
2994   Возвращает ConfigSection->GetArray(Key, Value)
2996 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2997   Вызывает CheckLongSectionNames(Section, this)
2999 Возвращает false
```

<a id="sym-1198790"></a>

## FConfigFile::DoesSectionExist

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3002 · function

```
bool FConfigFile::DoesSectionExist(const TCHAR * Section) const
```

AST · строки 3002–3005

```
3004 Возвращает FindSection(Section) != nullptr
```

<a id="sym-1198791"></a>

## FConfigFile::SetString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3007 · function

```
void FConfigFile::SetString(const TCHAR * Section,const TCHAR * Key,const TCHAR * Value)
```

AST · строки 3007–3023

```
3009 Объявляет — FConfigSection* Sec = FindOrAddSectionInternal( Section );
3011 Объявляет — FConfigValue* ConfigValue = Sec->Find( Key );
3012 Если ( ConfigValue == nullptr )
3014   Вызывает Sec->Add(Key, FConfigValue(Sec, FName(Key), Value))
3015   Записывает в Dirty значение true
3018 Иначе
3018   Если ( FCString::Strcmp(*ConfigValue->GetSavedValueForWriting(),Value)!=0 )
3020     Записывает в Dirty значение true
3021     Записывает в *ConfigValue значение Value
```

<a id="sym-1198792"></a>

## FConfigFile::SetText

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3025 · function

```
void FConfigFile::SetText(const TCHAR * Section,const TCHAR * Key,const FText & Value)
```

AST · строки 3025–3044

```
3027 Объявляет — FConfigSection* Sec = FindOrAddSectionInternal( Section );
3029 Объявляет — FString StrValue;
3030 Вызывает FTextStringHelper::WriteToBuffer(StrValue, Value)
3032 Объявляет — FConfigValue* ConfigValue = Sec->Find( Key );
3033 Если ( ConfigValue == nullptr )
3035   Вызывает Sec->Add(Key, FConfigValue(Sec, FName(Key), MoveTemp(StrValue)))
3036   Записывает в Dirty значение true
3039 Иначе
3039   Если ( FCString::Strcmp(*ConfigValue->GetSavedValueForWriting(), *StrValue)!=0 )
3041     Записывает в Dirty значение true
3042     Записывает в *ConfigValue значение MoveTemp(StrValue)
```

<a id="sym-1198793"></a>

## FConfigFile::SetFloat

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3046 · function

```
void FConfigFile::SetFloat(const TCHAR * Section,const TCHAR * Key,float Value)
```

AST · строки 3046–3051

```
3048 Объявляет — TCHAR Text[MAX_SPRINTF];
3049 Вызывает FCString::Sprintf(Text, TEXT("%.*g"), std::numeric_limits<float>::max_digits10, Value)
3050 Вызывает SetString(Section, Key, Text)
```

<a id="sym-1198794"></a>

## FConfigFile::SetDouble

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3053 · function

```
void FConfigFile::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value)
```

AST · строки 3053–3058

```
3055 Объявляет — TCHAR Text[MAX_SPRINTF];
3056 Вызывает FCString::Sprintf(Text, TEXT("%.*g"), std::numeric_limits<double>::max_digits10, Value)
3057 Вызывает SetString(Section, Key, Text)
```

<a id="sym-1198795"></a>

## FConfigFile::SetBool

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3060 · function

```
void FConfigFile::SetBool(const TCHAR * Section,const TCHAR * Key,bool Value)
```

AST · строки 3060–3063

```
3062 Вызывает SetString(Section, Key, Value ? TEXT("True") : TEXT("False"))
```

<a id="sym-1198796"></a>

## FConfigFile::SetInt64

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3065 · function

```
void FConfigFile::SetInt64(const TCHAR * Section,const TCHAR * Key,int64 Value)
```

AST · строки 3065–3070

```
3067 Объявляет — TCHAR Text[MAX_SPRINTF];
3068 Вызывает FCString::Sprintf( Text, TEXT("%lld"), Value )
3069 Вызывает SetString( Section, Key, Text )
```

<a id="sym-1198797"></a>

## FConfigFile::SetArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3073 · function

```
void FConfigFile::SetArray(const TCHAR * SectionName,const TCHAR * Key,const TArray<FString> & Value)
```

AST · строки 3073–3104

```
3075 Объявляет — FConfigSection* Section = FindOrAddSectionInternal(SectionName);
3077 Если (Section->Remove(Key) > 0)
3079   Записывает в Dirty значение true
3082 Цикл — for (int32 i = 0; i < Value.Num(); i++)
3084   Вызывает Section->Add(Key, FConfigValue(Section, FName(Key), Value[i]))
3085   Записывает в Dirty значение true
3088 Если (ChangeTracker)
3091   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3094   Если (Sec->Remove(Key) > 0)
3096     Вызывает Sec->Add(Key, FConfigValue(TEXT("__Clear__"), FConfigValue::EValueType::Clear))
3099   Цикл — for (int32 i = 0; i < Value.Num(); i++)
3101     Вызывает Sec->Add(Key, FConfigValue(Value[i], FConfigValue::EValueType::ArrayAdd))
```

<a id="sym-1198798"></a>

## FConfigFile::SetInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3106 · function

```
bool FConfigFile::SetInSection(const TCHAR * SectionName,FName Key,const FString & Value)
```

AST · строки 3106–3121

```
3108 Объявляет — FConfigSection* Section = FindOrAddSectionInternal(SectionName);
3109 Вызывает Section->Remove(Key)
3110 Вызывает Section->Add(Key, FConfigValue(Section, Key, Value))
3111 Записывает в Dirty значение true
3113 Если (ChangeTracker != nullptr)
3115   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3116   Вызывает Sec->Remove(Key)
3117   Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::Set))
3120 Возвращает true
```

<a id="sym-1198799"></a>

## FConfigFile::AddToSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3123 · function

```
bool FConfigFile::AddToSection(const TCHAR * SectionName,FName Key,const FString & Value)
```

AST · строки 3123–3136

```
3125 Объявляет — FConfigSection* Section = FindOrAddSectionInternal(SectionName);
3126 Вызывает Section->Add(Key, FConfigValue(Section, Key, Value))
3127 Записывает в Dirty значение true
3129 Если (ChangeTracker != nullptr)
3131   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3132   Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAdd))
3135 Возвращает true
```

<a id="sym-1198800"></a>

## FConfigFile::AddUniqueToSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3138 · function

```
bool FConfigFile::AddUniqueToSection(const TCHAR * SectionName,FName Key,const FString & Value)
```

AST · строки 3138–3157

```
3140 Объявляет — FConfigSection* Section = FindOrAddSectionInternal(SectionName);
3141 Если (Section->FindPair(Key, FConfigValue(Section, Key, Value)))
3143   Возвращает false
3147 Вызывает Section->Add(Key, FConfigValue(Section, Key, Value))
3148 Записывает в Dirty значение true
3150 Если (ChangeTracker != nullptr)
3152   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3153   Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique))
3156 Возвращает true
```

<a id="sym-1198801"></a>

## FConfigFile::RemoveKeyFromSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3159 · function

```
bool FConfigFile::RemoveKeyFromSection(const TCHAR * SectionName,FName Key)
```

AST · строки 3159–3180

```
3161 Объявляет — FConfigSection* Section = FindInternal(SectionName);
3163 Если (Section == nullptr || !Section->Contains(Key))
3165   Возвращает false
3168 Вызывает Section->Remove(Key)
3169 Записывает в Dirty значение true
3171 Если (ChangeTracker != nullptr)
3173   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3175   Вызывает Sec->Remove(Key)
3176   Вызывает Sec->Add(Key, FConfigValue(TEXT("__Clear__"), FConfigValue::EValueType::Clear))
3179 Возвращает true
```

<a id="sym-1198802"></a>

## FConfigFile::RemoveFromSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3182 · function

```
bool FConfigFile::RemoveFromSection(const TCHAR * SectionName,FName Key,const FString & Value)
```

AST · строки 3182–3195

```
3184 Объявляет — FConfigSection* Section = FindInternal(SectionName);
3186 Если (Section == nullptr || !Section->FindPair(Key, FConfigValue(Section, Key, Value)))
3188   Возвращает false
3192 Вызывает Section->Remove(Key, FConfigValue(Section, Key, Value))
3193 Записывает в Dirty значение true
3194 Возвращает true
```

<a id="sym-1198803"></a>

## FConfigFile::ResetKeyInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3197 · function

```
bool FConfigFile::ResetKeyInSection(const TCHAR * SectionName,FName Key)
```

AST · строки 3197–3217

```
3199 Объявляет — FConfigSection* Section = FindInternal(SectionName);
3201 Если (Section == nullptr || !Section->Contains(Key))
3203   Возвращает false
3206 Вызывает Section->Remove(Key)
3208 Если (ChangeTracker != nullptr)
3211   Объявляет — FConfigCommandStreamSection* Sec = ChangeTracker->FindOrAddSectionInternal(SectionName);
3212   Вызывает Sec->Remove(Key)
3215 Записывает в Dirty значение true
3216 Возвращает true
```

<a id="sym-1198804"></a>

## FConfigFile::SaveSourceToBackupFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3219 · function

```
void FConfigFile::SaveSourceToBackupFile()
```

AST с фрагментами · строки 3219–3247

```
3221 Объявляет — FString Text;
3223 Объявляет — FString BetweenRunsDir = (FPaths::ProjectIntermediateDir() / TEXT("Config/CoalescedSourceConfigs/"));
3224 Объявляет — FString Filename = FString::Printf( TEXT( "%s%s.ini" ), *BetweenRunsDir, *Name.ToString() );
3226 Цикл — for( TMap<FString,FConfigSection>::TIterator SectionIterator(Branch->FinalCombinedLayers); SectionIterator; ++SectionIterator )
3228   Объявляет — const FString& SectionName = SectionIterator.Key();
3229   Объявляет — const FConfigSection& Section = SectionIterator.Value();
3231   Обновляет Text операцией += с FString::Printf( TEXT("[%s]" LINE_TERMINATOR_ANSI), *SectionName)
3233   Цикл — for( FConfigSection::TConstIterator PropertyIterator(Section); PropertyIterator; ++PropertyIterator )
3235     Объявляет — const FName PropertyName = PropertyIterator.Key();
3237     Объявляет — const FString& PropertyValue = PropertyIterator.Value().GetSavedValueForWriting();
3238     Обновляет Text операцией += с FConfigFile::GenerateExportedPropertyLine(PropertyName.ToString(), PropertyValue)
3240   Обновляет Text операцией += с LINE_TERMINATOR
3243 Если (!SaveConfigFileWrapper(*Filename, Text))
3245   Вызывает UE_LOGF(LogConfig, Warning, "Failed to saved backup for config[%ls]", *Filename)
```

<a id="sym-1198805"></a>

## FConfigFile::ProcessSourceAndCheckAgainstBackup

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3250 · function

```
void FConfigFile::ProcessSourceAndCheckAgainstBackup()
```

AST · строки 3250–3289

```
3252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessSourceAndCheckAgainstBackup)
3254 Если (!FPlatformProperties::RequiresCookedData())
3256   Объявляет — FString BetweenRunsDir = (FPaths::ProjectIntermediateDir() / TEXT("Config/CoalescedSourceConfigs/"));
3257   Объявляет — FString BackupFilename = FString::Printf( TEXT( "%s%s.ini" ), *BetweenRunsDir, *Name.ToString() );
3259   Объявляет — FConfigFile BackupFile;
3260   Вызывает ProcessIniContents(*BackupFilename, *BackupFilename, &BackupFile, false, false)
3262   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
3263     Объявляет — UE::ConfigAccessTracking::FFile* LocalFileAccess = GetFileAccess();
3265   Цикл — for (TMap<FString,FConfigSection>::TIterator SectionIterator(Branch->FinalCombinedLayers); SectionIterator; ++SectionIterator )
3267     Объявляет — const FString& SectionName = SectionIterator.Key();
3268     Объявляет — const FConfigSection& SourceSection = SectionIterator.Value();
3269     Объявляет — const FConfigSection* BackupSection = BackupFile.FindSection( SectionName );
3271     Если (BackupSection && !FConfigSection::AreSectionsEqualForWriting(SourceSection, *BackupSection))
3273       Вызывает this->Remove( SectionName )
3274       Объявляет — FConfigSection& AddedSection = this->Add( SectionName, SourceSection );
3275       Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
3276         Объявляет — UE::ConfigAccessTracking::FSection* SectionAccess = LocalFileAccess ? new UE::ConfigAccessTracking::FSection(*LocalFileAccess, FStringView(SectionName)) : nullptr;
3278         Записывает в AddedSection.SectionAccess значение SectionAccess
3279         Перебор — for (TPair<FName, FConfigValue>& Pair : AddedSection)
3281           Вызывает Pair.Value.SetSectionAccess(SectionAccess)
3287   Вызывает SaveSourceToBackupFile()
```

<a id="sym-1198806"></a>

## GetSourceProperties

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3291 · function

```
TArray<FString> GetSourceProperties(const FConfigFileHierarchy & SourceIniHierarchy,int IniCombineThreshold,const FString & SectionName,const FString & PropertyName)
```

AST · строки 3291–3325

```
3294 Объявляет — FConfigCacheIni Hierarchy(EConfigCacheType::Temporary);
3296 Объявляет — int32 HighestFileIndex = 0;
3297 Объявляет — TArray<int32> ExistingEntries;
3298 Вызывает SourceIniHierarchy.GetKeys(ExistingEntries)
3299 Перебор — for (const int32& NextEntry : ExistingEntries)
3301   Записывает в HighestFileIndex значение NextEntry > HighestFileIndex ? NextEntry : HighestFileIndex
3304 Объявляет — const FString LastFileInHierarchy = FString(SourceIniHierarchy.FindChecked(HighestFileIndex));
3305 Объявляет — FConfigFile& DefaultConfigFile = Hierarchy.Add(LastFileInHierarchy, FConfigFile());
3307 Перебор — for (const auto& HierarchyFileIt : SourceIniHierarchy)
3312   Если (HierarchyFileIt.Key < IniCombineThreshold)
3314     Вызывает DefaultConfigFile.Combine(FString(HierarchyFileIt.Value))
3321 Объявляет — TArray<FString> SourceArrayProperties;
3322 Вызывает Hierarchy.GetArray(*SectionName, *PropertyName, SourceArrayProperties, LastFileInHierarchy)
3324 Возвращает SourceArrayProperties
```

<a id="sym-1198807"></a>

## FConfigFile::ProcessPropertyAndWriteForDefaults

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3327 · function

```
void FConfigFile::ProcessPropertyAndWriteForDefaults(int IniCombineThreshold,const TArray<const FConfigValue * > & InCompletePropertyToProcess,FString & OutText,const FString & SectionName,const FString & PropertyName)
```

AST · строки 3327–3367

```
3330 Если (Branch->Hierarchy.Num() > 0)
3332   Объявляет — FString CleanedPropertyName = PropertyName;
3333   Объявляет — const bool bHadPlus = CleanedPropertyName.RemoveFromStart(TEXT("+"));
3334   Объявляет — const bool bHadBang = CleanedPropertyName.RemoveFromStart(TEXT("!"));
3336   Объявляет — const FString PropertyNameWithRemoveOp = TEXT("-") + CleanedPropertyName;
3339   Если (bHadBang && InCompletePropertyToProcess.Num() == 1 && InCompletePropertyToProcess[0]->GetSavedValue() == TEXT("__ClearArray__"))
3341     Объявляет — const TArray<FString> SourceArrayProperties = GetSourceProperties(Branch->Hierarchy, IniCombineThreshold, SectionName, CleanedPropertyName);
3342     Перебор — for (const FString& NextElement : SourceArrayProperties)
3344       Вызывает OutText.Append(GenerateExportedPropertyLine(PropertyNameWithRemoveOp, NextElement))
3348     Завершает вызов без значения
3352   Если (bHadPlus || InCompletePropertyToProcess.Num() > 1)
3354     Объявляет — const TArray<FString> SourceArrayProperties = GetSourceProperties(Branch->Hierarchy, IniCombineThreshold, SectionName, CleanedPropertyName);
3355     Перебор — for (const FString& NextElement : SourceArrayProperties)
3357       Вызывает OutText.Append(GenerateExportedPropertyLine(PropertyNameWithRemoveOp, NextElement))
3363 Перебор — for (const FConfigValue* PropertyIt : InCompletePropertyToProcess)
3365   Вызывает OutText.Append(GenerateExportedPropertyLine(PropertyName, PropertyIt->GetSavedValue()))
```

<a id="sym-1198808"></a>

## FConfigCommandStream::FillFileFromDisk

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3375 · function

```
bool FConfigCommandStream::FillFileFromDisk(const FString & InFilename,bool bHandleSymbolCommands)
```

AST · строки 3375–3378

```
3377 Возвращает ::FillFileFromDisk(this, InFilename, bHandleSymbolCommands)
```

<a id="sym-1198809"></a>

## FConfigCommandStream::ProcessCommand

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3380 · function

```
void FConfigCommandStream::ProcessCommand(SectionType * Section,FStringView SectionName,FConfigValue::EValueType Command,FName Key,FString && Value)
```

AST · строки 3380–3383

```
3382 Вызывает Section->Emplace(Key, FConfigValue(MoveTemp(Value), Command))
```

<a id="sym-1198810"></a>

## FConfigCommandStream::FindOrAddSectionInternal

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3385 · function

```
FConfigCommandStreamSection * FConfigCommandStream::FindOrAddSectionInternal(const FString & SectionName)
```

AST · строки 3385–3388

```
3387 Возвращает &FindOrAdd(SectionName)
```

<a id="sym-1198811"></a>

## FConfigCommandStream::Shrink

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3390 · function

```
void FConfigCommandStream::Shrink()
```

AST · строки 3390–3412

```
3392 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3393   Объявляет — extern double GConfigShrinkTime;
3394   Если (IsInGameThread())
3394     Обновляет GConfigShrinkTime операцией -= с FPlatformTime::Seconds()
3397 Вызывает TMap<FString, FConfigCommandStreamSection>::Shrink()
3398 Перебор — for (auto& Pair : *this)
3400   Вызывает Pair.Value.Shrink()
3403 Вызывает PerObjectConfigArrayOfStructKeys.Shrink()
3404 Перебор — for (auto& Pair : PerObjectConfigArrayOfStructKeys)
3406   Вызывает Pair.Value.Shrink()
3409 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3410   Если (IsInGameThread())
3410     Обновляет GConfigShrinkTime операцией += с FPlatformTime::Seconds()
```

<a id="sym-1198812"></a>

## FConfigBranch::FConfigBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3420 · function

```
FConfigBranch::FConfigBranch()
```

AST · строки 3420–3444

```
3421 Инициализирует — : bIsSafeUnloaded(false)
3423 Объявляет — static int DefaultReplayMethod = -1;
3424 Если (DefaultReplayMethod == -1)
3426   Если (!FParse::Value(FCommandLine::Get(), TEXT("ConfigReplayMethod="), DefaultReplayMethod))
3428     Записывает в DefaultReplayMethod значение GDefaultReplayMethod
3432 Выбор ветви — switch (DefaultReplayMethod)
3434   Ветка 0
3435     Записывает в ReplayMethod значение EBranchReplayMethod::NoReplay
3435     Выходит из ближайшего цикла или switch — break;
3436   Ветка 1
3437     Записывает в ReplayMethod значение EBranchReplayMethod::DynamicLayerReplay
3437     Выходит из ближайшего цикла или switch — break;
3438   Ветка 2
3439   Ветка default
3440     Записывает в ReplayMethod значение EBranchReplayMethod::FullReplay
3440     Выходит из ближайшего цикла или switch — break;
3443 Вызывает InitFiles()
```

<a id="sym-1198813"></a>

## FConfigBranch::FConfigBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3446 · function

```
FConfigBranch::FConfigBranch(const FConfigFile & ExistingFile)
```

AST · строки 3446–3454

```
3447 Инициализирует — : bIsSafeUnloaded(false) , bIsHierarchical(false) , InMemoryFile(ExistingFile)
3451 Записывает в ReplayMethod значение EBranchReplayMethod::NoReplay
3453 Вызывает InitFiles()
```

<a id="sym-1198814"></a>

## FConfigBranch::InitFiles

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3456 · function

```
void FConfigBranch::InitFiles()
```

AST · строки 3456–3468

```
3458 Записывает в SavedLayer.Branch значение this
3459 Записывает в CombinedStaticLayers.Branch значение this
3460 Записывает в FinalCombinedLayers.Branch значение this
3461 Записывает в CommandLineOverrides.Branch значение this
3462 Записывает в InMemoryFile.Branch значение this
3464 Если (GUseNewSaveTracking)
3466   Записывает в InMemoryFile.ChangeTracker значение &SavedLayer
```

<a id="sym-1198815"></a>

## FConfigBranch::RunOnEachFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3470 · function

```
void FConfigBranch::RunOnEachFile(TFunction<void (FConfigFile & File,const FString & Name)> Func)
```

AST · строки 3470–3476

```
3473 Вызывает Func(CombinedStaticLayers, TEXT("CombinedStaticLayers"))
3474 Вызывает Func(FinalCombinedLayers, TEXT("FinalCombinedLayers"))
3475 Вызывает Func(InMemoryFile, TEXT("InMemoryFile"))
```

<a id="sym-1198816"></a>

## FConfigBranch::RunOnEachCommandStream

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3478 · function

```
void FConfigBranch::RunOnEachCommandStream(TFunction<void (FConfigCommandStream & File,const FString & Name)> Func)
```

AST · строки 3478–3493

```
3480 Перебор — for (TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
3482   Вызывает Func(Pair.Value, Pair.Key)
3485 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3487   Вызывает Func(*Node.GetNode()->GetValue(), Node->Filename)
3490 Вызывает Func(SavedLayer, TEXT("SavedLayer"))
3491 Вызывает Func(CommandLineOverrides, TEXT("CommandLineOverrides"))
```

<a id="sym-1198817"></a>

## FConfigBranch::AddDynamicLayerToHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3496 · function

```
bool FConfigBranch::AddDynamicLayerToHierarchy(const FString & Filename,FConfigModificationTracker * ModificationTracker,const TSet<FString> * GlobalConfigFileCache,const TSet<FString> * PluginConfigFileCache)
```

AST · строки 3496–3504

```
3498 Если (!DoesConfigFileExistWrapper(*Filename, nullptr, GlobalConfigFileCache, PluginConfigFileCache))
3500   Возвращает false
3503 Возвращает AddDynamicLayersToHierarchy({ { Filename, NAME_None, (uint16)DynamicLayerPriority::Unknown } }, ModificationTracker, GlobalConfigFileCache, PluginConfigFileCache)
```

<a id="sym-1198818"></a>

## FConfigBranch::AddDynamicLayersToHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3506 · function

```
bool FConfigBranch::AddDynamicLayersToHierarchy(const TArray<FDynamicLayerInfo> & Layers,FConfigModificationTracker * ModificationTracker,const TSet<FString> * GlobalConfigFileCache,const TSet<FString> * PluginConfigFileCache,bool bForceFullDynamicLayerUpdate)
```

AST · строки 3506–3666

```
3508 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3510   Объявляет — UE::TUniqueLock FileWriteLock(InMemoryFile.SharedMutex);
3513 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
3514 Если (bIsSafeUnloaded)
3516   Вызывает SafeReload()
3519 Объявляет — static bool bDumpIniLoadInfo = FParse::Param(FCommandLine::Get(), TEXT("dumpiniloads"));
3521 Объявляет — bool bFoundAFile = false;
3522 Объявляет — bool bInsertedBeforeEnd = false;
3525 Объявляет — FConfigCommandStream Patch;
3526 Если (bForceFullDynamicLayerUpdate)
3528   Записывает в Patch значение CalculateDiff(FinalCombinedLayers, InMemoryFile)
3531 Объявляет — TArray<FConfigCommandStream*> AddedLayers;
3532 Перебор — for (const FDynamicLayerInfo& Layer : Layers)
3534   Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "Looking for file: %ls", *Layer.Filename)
3536   Вызывает UE_LOGF(LogConfig, Verbose, "Adding Dynamic layer %ls to Branch %ls", *Layer.Filename, *IniName.ToString())
3538   Если (!DoesConfigFileExistWrapper(*Layer.Filename, nullptr, GlobalConfigFileCache, PluginConfigFileCache))
3540     Вызывает UE_LOGF(LogConfig, Verbose, "  .. doesn't exist!")
3541     Переходит к следующей итерации — continue;
3544   Записывает в bFoundAFile значение true
3545   Вызывает UE_CLOGF(bDumpIniLoadInfo, LogConfig, Display, "   Found %ls!", *Layer.Filename)
3547   Если (AddedLayers.Num() == 0 && !bForceFullDynamicLayerUpdate)
3549     Записывает в Patch значение CalculateDiff(FinalCombinedLayers, InMemoryFile)
3550     Вызывает UE_LOGF(LogConfig, Verbose, "  .. calculating diff on first file")
3554   Объявляет — FConfigCommandStream* DynamicLayer = new FConfigCommandStream;
3555   Вызывает FillFileFromDisk(DynamicLayer, Layer.Filename, true)
3556   Записывает в DynamicLayer->Priority значение Layer.Priority
3557   Записывает в DynamicLayer->Filename значение Layer.Filename
3558   Записывает в DynamicLayer->Tag значение Layer.Tag
3561   Вызывает AddedLayers.Add(DynamicLayer)
3565   Если (ReplayMethod == EBranchReplayMethod::NoReplay)
3567     Вызывает UE_LOGF(LogConfig, Verbose, "  .. no replay, so just adding at end")
3569   Иначе
3573     Объявляет — bool bInserted = false;
3574     Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3576       Если (Node->Priority > DynamicLayer->Priority)
3578         Вызывает UE_LOGF(LogConfig, Verbose, "  .. inserted in middle of dynamic layers")
3579         Вызывает DynamicLayers.InsertNode(DynamicLayer, Node.GetNode())
3580         Записывает в bInsertedBeforeEnd значение true
3581         Записывает в bInserted значение true
3582         Выходит из ближайшего цикла или switch — break;
3585     Если (!bInserted)
3587       Вызывает UE_LOGF(LogConfig, Verbose, "  .. inserting at end of layers")
3588       Вызывает DynamicLayers.AddTail(DynamicLayer)
3593   Если (ModificationTracker != nullptr)
3595     Если (ModificationTracker->bTrackModifiedSections)
3597       Вызывает UE_LOGF(LogConfig, Verbose, "  .. tracking sections:")
3598       Перебор — for (const TPair<FString, FConfigCommandStreamSection>& Pair : *DynamicLayer)
3600         Объявляет — TSet<FString>& ModifiedSections = ModificationTracker->ModifiedSectionsPerBranch.FindOrAdd(IniName);
3601         Вызывает ModifiedSections.Add(Pair.Key)
3602         Вызывает UE_LOGF(LogConfig, Verbose, "  .. .. %ls", *Pair.Key)
3603         Если (FConfigModificationTracker::FCVarTracker* CVarTracker = ModificationTracker->CVars.Find(Pair.Key))
3605           Вызывает UE_LOGF(LogConfig, Verbose, "  .. .. .. tracking cvars")
3607           Объявляет — TMap<FName, FConfigSection>& PerIniCVarSections = CVarTracker->CVarEntriesPerBranchPerTag.FindOrAdd(Layer.Tag);
3608           Объявляет — FConfigSection& TrackedCVarSection = PerIniCVarSections.FindOrAdd(IniName);
3610           Объявляет — const FConfigSectionMap& ModifiedCVars = (const FConfigSectionMap&)Pair.Value;
3611           Перебор — for (const TPair<FName, FConfigValue>& CVarPair : ModifiedCVars)
3613             Вызывает UE_LOGF(LogConfig, Verbose, "  .. .. .. .. %ls = %ls", *CVarPair.Key.ToString(), *CVarPair.Value.GetSavedValue())
3614             Вызывает TrackedCVarSection.Remove(CVarPair.Key)
3615             Вызывает TrackedCVarSection.Add(CVarPair.Key, CVarPair.Value)
3620     Если (ModificationTracker->bTrackLoadedFiles)
3622       Вызывает ModificationTracker->LoadedFiles.Add(Layer.Filename)
3627 Если (AddedLayers.Num() > 0 || bForceFullDynamicLayerUpdate)
3629   Вызывает checkf(CommandLineOverrides.Num() == 0 || ReplayMethod != EBranchReplayMethod::NoReplay, TEXT("The branch (%s) with commandline overrides must not have ReplayMethod of NoReplay!"), *IniName.ToString())
3634   Если (!bInsertedBeforeEnd && !bForceFullDynamicLayerUpdate && CommandLineOverrides.Num() == 0)
3636     Перебор — for (FConfigCommandStream* NewLayer : AddedLayers)
3638       Вызывает UE_LOGF(LogConfig, Verbose, "  .. reapplying layer with %d sections", NewLayer->Num())
3639       Вызывает FinalCombinedLayers.ApplyFile(NewLayer)
3640       Вызывает InMemoryFile.ApplyFile(NewLayer)
3643   Иначе
3646     Записывает в FinalCombinedLayers значение CombinedStaticLayers
3647     Вызывает UE_LOGF(LogConfig, Verbose, "  .. reapplying all dynamic layers")
3648     Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3650       Вызывает FinalCombinedLayers.ApplyFile(*Node)
3652     Вызывает FinalCombinedLayers.ApplyFile(&CommandLineOverrides)
3653     Объявляет — bool bOldSaveAllSections = InMemoryFile.bCanSaveAllSections;
3654     Записывает в InMemoryFile значение FinalCombinedLayers
3655     Записывает в InMemoryFile.bCanSaveAllSections значение bOldSaveAllSections
3659   Вызывает InMemoryFile.ApplyFile(&Patch)
3661   Вызывает FinalCombinedLayers.Shrink()
3662   Вызывает InMemoryFile.Shrink()
3665 Возвращает bFoundAFile
```

<a id="sym-1198819"></a>

## FConfigBranch::AddDynamicLayerStringToHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3668 · function

```
bool FConfigBranch::AddDynamicLayerStringToHierarchy(const FString & Filename,const FString & Contents,FName Tag,DynamicLayerPriority Priority,FConfigModificationTracker * ModificationTracker)
```

AST · строки 3668–3775

```
3670 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3672   Объявляет — UE::TUniqueLock FileWriteLock(InMemoryFile.SharedMutex);
3675 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
3676 Если (bIsSafeUnloaded)
3678   Вызывает SafeReload()
3681 Объявляет — bool bInsertedAtEnd = false;
3684 Объявляет — FConfigCommandStream Patch = CalculateDiff(FinalCombinedLayers, InMemoryFile);
3686 Объявляет — FConfigCommandStream* DynamicLayer = nullptr;
3687 Объявляет — FConfigCommandStream LocalLayer;
3689 Если (ReplayMethod == EBranchReplayMethod::NoReplay)
3691   Записывает в DynamicLayer значение &LocalLayer
3692   Записывает в bInsertedAtEnd значение true
3694 Иначе
3697   Объявляет — bool bInserted = false;
3698   Записывает в DynamicLayer значение new FConfigCommandStream
3699   Записывает в DynamicLayer->Priority значение (uint16)Priority
3700   Записывает в DynamicLayer->Filename значение Filename
3701   Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3703     Если (Node->Priority > DynamicLayer->Priority)
3705       Вызывает DynamicLayers.InsertNode(DynamicLayer, Node.GetNode())
3706       Записывает в bInserted значение true
3707       Выходит из ближайшего цикла или switch — break;
3710   Если (!bInserted)
3712     Вызывает DynamicLayers.AddTail(DynamicLayer)
3713     Записывает в bInsertedAtEnd значение true
3718 Записывает в DynamicLayer->bNeverSafeUnload значение true
3719 Записывает в DynamicLayer->Tag значение Tag
3720 Вызывает FillFileFromBuffer(DynamicLayer, Contents, true, Filename)
3723 Если (ModificationTracker != nullptr)
3725   Если (ModificationTracker->bTrackModifiedSections)
3727     Перебор — for (const TPair<FString, FConfigCommandStreamSection>& Pair : *DynamicLayer)
3729       Объявляет — TSet<FString>& ModifiedSections = ModificationTracker->ModifiedSectionsPerBranch.FindOrAdd(IniName);
3730       Вызывает ModifiedSections.Add(Pair.Key)
3731       Если (FConfigModificationTracker::FCVarTracker* CVarTracker = ModificationTracker->CVars.Find(Pair.Key))
3733         Объявляет — FConfigSection NewSection;
3735         Операция — (FConfigSectionMap&)NewSection = (const FConfigSectionMap&)Pair.Value
3736         Объявляет — FConfigSection& SectionEntry = CVarTracker->CVarEntriesPerBranchPerTag.FindOrAdd(Tag).FindOrAdd(IniName);
3737         Вызывает SectionEntry.Append(NewSection)
3741   Если (ModificationTracker->bTrackLoadedFiles)
3743     Вызывает ModificationTracker->LoadedFiles.Add(Filename)
3749 Если (!bInsertedAtEnd || CommandLineOverrides.Num() > 0)
3752   Записывает в FinalCombinedLayers значение CombinedStaticLayers
3753   Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3755     Вызывает FinalCombinedLayers.ApplyFile(*Node)
3757   Вызывает FinalCombinedLayers.ApplyFile(&CommandLineOverrides)
3758   Объявляет — bool bOldSaveAllSections = InMemoryFile.bCanSaveAllSections;
3759   Записывает в InMemoryFile значение FinalCombinedLayers
3760   Записывает в InMemoryFile.bCanSaveAllSections значение bOldSaveAllSections
3762 Иначе
3764   Вызывает FinalCombinedLayers.ApplyFile(DynamicLayer)
3765   Вызывает InMemoryFile.ApplyFile(DynamicLayer)
3769 Вызывает InMemoryFile.ApplyFile(&Patch)
3771 Вызывает FinalCombinedLayers.Shrink()
3772 Вызывает InMemoryFile.Shrink()
3774 Возвращает true
```

<a id="sym-1198820"></a>

## FConfigBranch::RemoveDynamicLayerFromHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3778 · function

```
bool FConfigBranch::RemoveDynamicLayerFromHierarchy(const FString & Filename,FConfigModificationTracker * ModificationTracker)
```

Возвращает результат RemoveDynamicLayersFromHierarchy с аргументами {Filename}, ModificationTracker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3778–3781

```
3780 Возвращает RemoveDynamicLayersFromHierarchy({Filename}, ModificationTracker)
```

<a id="sym-1198821"></a>

## FConfigBranch::RemoveDynamicLayersFromHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3783 · function

```
bool FConfigBranch::RemoveDynamicLayersFromHierarchy(const TArray<FString> & Filenames,FConfigModificationTracker * ModificationTracker)
```

AST · строки 3783–3847

```
3785 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
3787 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3789   Объявляет — UE::TUniqueLock WriteFileLock(InMemoryFile.SharedMutex);
3792 Если (bIsSafeUnloaded)
3794   Вызывает SafeReload()
3797 Если (ReplayMethod == EBranchReplayMethod::NoReplay)
3799   Вызывает UE_LOGF(LogConfig, Warning, "Attempted to remove dynamic layer(s) from branch %ls, but it is using NoReplay mode, so this cannot work. Skipping.", *IniName.ToString())
3800   Возвращает false
3804 Объявляет — FConfigCommandStream Patch = CalculateDiff(FinalCombinedLayers, InMemoryFile);
3806 Перебор — for (const FString& Filename : Filenames)
3808   Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3810     Если (Node->Filename == Filename)
3812       Если (ModificationTracker != nullptr && ModificationTracker->bTrackModifiedSections)
3814         Перебор — for (const TPair<FString,FConfigCommandStreamSection>& Pair : **Node)
3816           Объявляет — TSet<FString>& ModifiedSections = ModificationTracker->ModifiedSectionsPerBranch.FindOrAdd(IniName);
3817           Вызывает ModifiedSections.Add(Pair.Key)
3822       Вызывает DynamicLayers.RemoveNode(Node.GetNode())
3823       Выходит из ближайшего цикла или switch — break;
3829 Записывает в FinalCombinedLayers значение CombinedStaticLayers
3830 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3832   Вызывает FinalCombinedLayers.ApplyFile(*Node)
3834 Вызывает FinalCombinedLayers.ApplyFile(&CommandLineOverrides)
3835 Объявляет — bool bOldSaveAllSections = InMemoryFile.bCanSaveAllSections;
3836 Записывает в InMemoryFile значение FinalCombinedLayers
3837 Записывает в InMemoryFile.bCanSaveAllSections значение bOldSaveAllSections
3839 Вызывает FinalCombinedLayers.Shrink()
3840 Вызывает InMemoryFile.Shrink()
3843 Вызывает InMemoryFile.ApplyFile(&Patch)
3845 Возвращает true
```

<a id="sym-1198822"></a>

## FConfigBranch::RemoveTagsFromHierarchy

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3849 · function

```
void FConfigBranch::RemoveTagsFromHierarchy(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker)
```

AST · строки 3849–3875

```
3851 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3853   Объявляет — UE::TUniqueLock WriteFileLock(InMemoryFile.SharedMutex);
3856 Объявляет — TArray<FString> LayersToRemove;
3860 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3862   Если (Tags.Contains(Node->Tag))
3864     Вызывает UE_LOGF(LogConfig, Verbose, "Removing dynamic layer %ls from branch %ls with tag %ls", *Node->Filename, *IniName.ToString(), *Node->Tag.ToString())
3866     Вызывает LayersToRemove.Add(Node->Filename)
3871 Если (LayersToRemove.Num() > 0)
3873   Вызывает RemoveDynamicLayersFromHierarchy(LayersToRemove, ModificationTracker)
```

<a id="sym-1198823"></a>

## FConfigBranch::SafeUnload

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3877 · function

```
void FConfigBranch::SafeUnload()
```

AST · строки 3877–3913

```
3879 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3881   Объявляет — UE::TUniqueLock WriteLock(InMemoryFile.SharedMutex);
3884 Записывает в bIsSafeUnloaded значение true
3885 Записывает в InactiveTimer значение 0
3887 Ветка препроцессора — #if UE_THREAD_SAFETY_USE_WRITE_LOCKS
3894   Вызывает InMemoryFile.Cleanup()
3897 Вызывает CombinedStaticLayers.Cleanup()
3898 Вызывает FinalCombinedLayers.Cleanup()
3903 Вызывает StaticLayers.Empty()
3904 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
3906   Если (!Node->bNeverSafeUnload)
3908     Вызывает Node->Empty()
3912 Вызывает FCoreDelegates::TSOnConfigBranchUnloaded().Broadcast(*IniName.ToString())
```

<a id="sym-1198824"></a>

## FConfigBranch::SafeReload

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3915 · function

```
void FConfigBranch::SafeReload()
```

AST · строки 3915–3977

```
3917 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
3919 Объявляет — double StartTime = FPlatformTime::Seconds();
3922 Объявляет — TArray<FDynamicLayerInfo> ReloadInfos;
3924 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3925   Объявляет — UE::TUniqueLock FileWriteLock(InMemoryFile.SharedMutex);
3929 Если (!bIsSafeUnloaded)
3931   Завершает вызов без значения
3936 Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(GConfig, Platform.ToString());
3937 Записывает в Context.Branch значение this
3938 Записывает в Context.DestIniFilename значение IniPath
3939 Записывает в Context.bIsSafeReloading значение true
3940 Вызывает Context.Load(*IniName.ToString())
3942 Объявляет — FConfigBranch::DynamicLayerList::TDoubleLinkedListNode* CurrentNode = DynamicLayers.GetHead(), * NextNode;
3943 Цикл с условием — while (CurrentNode != nullptr)
3945   Записывает в NextNode значение CurrentNode->GetNextNode()
3948   Объявляет — FConfigCommandStream& S = *CurrentNode->GetValue();
3949   Если (!S.bNeverSafeUnload)
3951     Вызывает ReloadInfos.Add({ S.Filename, S.Tag, S.Priority })
3952     Вызывает DynamicLayers.RemoveNode(CurrentNode, false)
3954   Записывает в CurrentNode значение NextNode
3960 Если (ReloadInfos.Num() > 0 || !DynamicLayers.IsEmpty())
3962   Объявляет — const bool bForceFullDynamicLayerUpdate = true;
3963   Вызывает AddDynamicLayersToHierarchy(ReloadInfos, nullptr, nullptr, nullptr, bForceFullDynamicLayerUpdate)
3966 Объявляет — const FString IniNameStr = IniName.ToString();
3967 Объявляет — const float ReloadTimeMs = (float)(FPlatformTime::Seconds() - StartTime) * 1000.0f;
3968 Вызывает UE_LOGF(LogConfig, Log, "Branch '%ls' had been unloaded. Reloading on-demand took %.2fms", *IniNameStr, ReloadTimeMs)
3970 Объявляет — const FConfigLogContext* LogContext = GetOutermostConfigLogContext();
3971 Объявляет — const TCHAR* ContextAction = LogContext->Action ? LogContext->Action : TEXT("");
3972 Объявляет — const TCHAR* ContextSection = LogContext->Section ? LogContext->Section : TEXT("");
3973 Объявляет — const TCHAR* ContextKey = LogContext->Key ? LogContext->Key : TEXT("");
3974 Вызывает UE_LOGF(LogConfig, Log, "Reload Context for thread %ls: Action=%ls Section=%ls Key=%ls", *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), ContextAction, ContextSection, ContextKey)
3976 Вызывает FCoreDelegates::TSOnConfigBranchReloaded().Broadcast(*IniNameStr, ReloadTimeMs)
```

<a id="sym-1198825"></a>

## FConfigBranch::UpdateInactiveTimer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3979 · function

```
void FConfigBranch::UpdateInactiveTimer()
```

AST · строки 3979–3986

```
3981 Если (InactiveTimer >= 0 && GTimeToUnloadConfig > 0)
3983   Записывает в InactiveTimer значение FPlatformTime::Seconds()
3984   Вызывает UE_LOGF(LogConfig, Verbose, "Resetting InactiveTimer for %ls", *IniName.ToString())
```

<a id="sym-1198826"></a>

## FConfigBranch::ReapplyLayers

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 3988 · function

```
void FConfigBranch::ReapplyLayers()
```

AST · строки 3988–4015

```
3990 Ветка препроцессора — #if UE_THREAD_SAFETY_PROTECT_GETSTRING
3991   Объявляет — UE::TUniqueLock FileWriteLock(InMemoryFile.SharedMutex);
3995 Объявляет — FConfigCommandStream Patch = CalculateDiff(FinalCombinedLayers, InMemoryFile);
3997 Вызывает CombinedStaticLayers.Cleanup()
3998 Вызывает FinalCombinedLayers.Cleanup()
3999 Вызывает InMemoryFile.Cleanup()
4001 Перебор — for (TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4003   Вызывает CombinedStaticLayers.ApplyFile(&Pair.Value)
4006 Записывает в FinalCombinedLayers значение CombinedStaticLayers
4007 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
4009   Вызывает FinalCombinedLayers.ApplyFile(*Node)
4012 Вызывает FinalCombinedLayers.ApplyFile(&CommandLineOverrides)
4013 Записывает в InMemoryFile значение FinalCombinedLayers
4014 Вызывает InMemoryFile.ApplyFile(&Patch)
```

<a id="sym-1198827"></a>

## FConfigBranch::MergeStaticLayersUpTo

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4017 · function

```
bool FConfigBranch::MergeStaticLayersUpTo(const FString & LayerSubstring,FConfigFile & OutFile) const
```

AST · строки 4017–4029

```
4019 Перебор — for (const TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4021   Если (Pair.Key.Contains(LayerSubstring))
4023     Возвращает true
4025   Вызывает OutFile.ApplyFile(&Pair.Value)
4028 Возвращает false
```

<a id="sym-1198828"></a>

## FConfigBranch::MergeStaticLayersUpToAndIncluding

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4031 · function

```
bool FConfigBranch::MergeStaticLayersUpToAndIncluding(const FString & LayerSubstring,FConfigFile & OutFile) const
```

AST · строки 4031–4043

```
4033 Перебор — for (const TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4035   Вызывает OutFile.ApplyFile(&Pair.Value)
4036   Если (Pair.Key.Contains(LayerSubstring))
4038     Возвращает true
4042 Возвращает false
```

<a id="sym-1198829"></a>

## FConfigBranch::GetStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4045 · function

```
const FConfigCommandStream * FConfigBranch::GetStaticLayer(const FString & LayerSubstring) const
```

AST · строки 4045–4056

```
4047 Перебор — for (const TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4049   Если (Pair.Key.Contains(LayerSubstring))
4051     Возвращает &Pair.Value
4055 Возвращает nullptr
```

<a id="sym-1198830"></a>

## FConfigBranch::RemoveSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4060 · function

```
bool FConfigBranch::RemoveSection(const TCHAR * Section)
```

AST · строки 4060–4081

```
4062 Объявляет — int NumRemoved = 0;
4064 Объявляет — FString SectionName(Section);
4065 Перебор — for (TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4067   Обновляет NumRemoved операцией += с Pair.Value.Remove(SectionName)
4069 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
4071   Обновляет NumRemoved операцией += с Node->Remove(SectionName)
4074 Обновляет NumRemoved операцией += с InMemoryFile.Remove(SectionName)
4075 Обновляет NumRemoved операцией += с CombinedStaticLayers.Remove(SectionName)
4076 Обновляет NumRemoved операцией += с SavedLayer.Remove(SectionName)
4077 Обновляет NumRemoved операцией += с CommandLineOverrides.Remove(SectionName)
4078 Обновляет NumRemoved операцией += с FinalCombinedLayers.Remove(SectionName)
4080 Возвращает NumRemoved > 0
```

<a id="sym-1198831"></a>

## FConfigBranch::Delete

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4083 · function

```
bool FConfigBranch::Delete()
```

AST · строки 4083–4087

```
4085 Объявляет — bool bDeleted = DeleteConfigFileWrapper(*IniPath);
4086 Возвращает bDeleted
```

<a id="sym-1198832"></a>

## FConfigBranch::Shrink

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4089 · function

```
void FConfigBranch::Shrink()
```

AST · строки 4089–4100

```
4091 Вызывает RunOnEachFile([](FConfigFile& File, const FString& Name) { File.Shrink(); })
4096 Вызывает RunOnEachCommandStream([](FConfigCommandStream& Stream, const FString& Name) { Stream.Shrink(); })
```

<a id="sym-1198833"></a>

## FConfigBranch::Shrink::__anone46580500702

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4092 · function

```
FConfigBranch::Shrink::__anone46580500702(FConfigFile& File, const FString& Name)
```

Лямбда AST · строки 4092–4094

```
4091 Захват лямбды — []
4093 Вызывает File.Shrink()
```

<a id="sym-1198834"></a>

## FConfigBranch::Shrink::__anone46580500802

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4097 · function

```
FConfigBranch::Shrink::__anone46580500802(FConfigCommandStream& Stream, const FString& Name)
```

Лямбда AST · строки 4097–4099

```
4096 Захват лямбды — []
4098 Вызывает Stream.Shrink()
```

<a id="sym-1198835"></a>

## FConfigBranch::Flush

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4102 · function

```
void FConfigBranch::Flush()
```

Передаёт управление SaveBranch с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 4102–4105

```
4104 Вызывает SaveBranch(*this)
```

<a id="sym-1198836"></a>

## FConfigBranch::Dump

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4107 · function

```
void FConfigBranch::Dump(FOutputDevice & Ar)
```

AST · строки 4107–4120

```
4109 Вызывает Ar.Logf(TEXT("FConfigBranch %s"), *IniName.ToString())
4110 Вызывает Ar.Logf(TEXT("Static Layers:"))
4111 Перебор — for (const TPair<FString, FConfigCommandStream>& Pair : StaticLayers)
4113   Вызывает Ar.Logf(TEXT("  %s: %d sections"), *Pair.Key, Pair.Value.Num())
4115 Вызывает Ar.Logf(TEXT("Dynamic Layers:"))
4116 Цикл — for (DynamicLayerList::TIterator Node(DynamicLayers.GetHead()); Node; ++Node)
4118   Вызывает Ar.Logf(TEXT("  %s: %d sections"), *Node->Filename, Node->Num())
```

<a id="sym-1198837"></a>

## __anone46580500911::OnConfigSectionsChanged

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4128 · function

```
void __anone46580500911::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 4128–4141

```
4131 Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
4132 Если (bUseNewDynamicLayers)
4134   Завершает вызов без значения
4137 Если (IniFilename == GEngineIni && SectionNames.Contains(TEXT("ConsoleVariables")))
4139   Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("ConsoleVariables"), *GEngineIni, ECVF_SetByHotfix)
```

<a id="sym-1198838"></a>

## GetPlatformConfigFutures

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4145 · function

```
TMap<FName,TFuture<void>> & GetPlatformConfigFutures()
```

Границы Ctags · строки 4145–4149

```
4147 Объявляет — static TMap<FName, TFuture<void>> Futures;
4148 Возвращает Futures
```

<a id="sym-1198839"></a>

## FConfigCacheIni::FConfigCacheIni

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4152 · function

```
FConfigCacheIni::FConfigCacheIni(EConfigCacheType InType,FName InPlatformName,bool bInGloballyRegistered)
```

AST · строки 4152–4159

```
4153 Инициализирует — : bAreFileOperationsDisabled(false) , bIsReadyForUse(false) , bGloballyRegistered(bInGloballyRegistered) , Type(InType) , PlatformName(InPlatformName)
4158 Пустое тело функции.
```

<a id="sym-1198840"></a>

## FConfigCacheIni::FConfigCacheIni

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4161 · function

```
FConfigCacheIni::FConfigCacheIni()
```

AST · строки 4161–4164

```
4163 Вызывает EnsureRetrievingVTablePtrDuringCtor(TEXT("FConfigCacheIni()"))
```

<a id="sym-1198841"></a>

## FConfigCacheIni::~FConfigCacheIni

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4166 · function

```
FConfigCacheIni::~FConfigCacheIni()
```

Передаёт управление Flush с аргументами  1 . Сам вызов записан как отдельная инструкция.

AST · строки 4166–4170

```
4169 Вызывает Flush( 1 )
```

<a id="sym-1198842"></a>

## FConfigCacheIni::IsConfigBranchNameInNeverUnloadList

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4172 · function

```
bool FConfigCacheIni::IsConfigBranchNameInNeverUnloadList(const FName & ConfigBranchName)
```

AST · строки 4172–4193

```
4175 Если (GConfigBranchesToNeverUnload.Len() == 0)
4177   Возвращает false
4181 Если (ConfigBranchNamesToNeverUnload.Num() == 0)
4183   Вызывает GConfigBranchesToNeverUnload.ParseIntoArray(ConfigBranchNamesToNeverUnload, TEXT(","))
4186 Если (ConfigBranchNamesToNeverUnload.Num() == 0)
4188   Возвращает false
4191 Объявляет — const FString IniName = ConfigBranchName.ToString();
4192 Возвращает ConfigBranchNamesToNeverUnload.Contains(IniName)
```

<a id="sym-1198843"></a>

## FConfigCacheIni::Tick

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4195 · function

```
void FConfigCacheIni::Tick(float DeltaSeconds)
```

AST · строки 4195–4254

```
4197 Если (GTimeToUnloadConfig == 0)
4199   Завершает вызов без значения
4202 Объявляет — FConfigBranch* BranchesToCheck[2];
4205 Объявляет — static int KnownFileToCheckForUnload = 0;
4206 Если (KnownFileToCheckForUnload >= (uint8)EKnownIniFile::NumKnownFiles)
4208   Записывает в KnownFileToCheckForUnload значение 0
4210 Записывает в BranchesToCheck[0] значение &KnownFiles.Branches[KnownFileToCheckForUnload++]
4213 Объявляет — static int OtherFileToCheckForUnload = 0;
4214 Если (OtherFileToCheckForUnload >= OtherFileNames.Num())
4216   Записывает в OtherFileToCheckForUnload значение 0
4219 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4220 Записывает в BranchesToCheck[1] значение OtherFiles.FindRef(OtherFileNames[OtherFileToCheckForUnload++])
4221 Вызывает checkf(OtherFileNames.Num() == OtherFiles.Num(), TEXT("OtherFiles and OtherFileNames are out of sync! %d other files, %d other file names!"), OtherFileNames.Num(), OtherFiles.Num())
4225 Объявляет — double Now = FPlatformTime::Seconds();
4226 Перебор — for (FConfigBranch* Branch : BranchesToCheck)
4228   Если (Branch == nullptr || Branch->bIsSafeUnloaded || !Branch->bAllowedToRemove)
4230     Переходит к следующей итерации — continue;
4233   Если (IsConfigBranchNameInNeverUnloadList(Branch->IniName))
4235     Записывает в Branch->bAllowedToRemove значение false
4236     Переходит к следующей итерации — continue;
4240   Если (Branch->InactiveTimer < 0)
4242     Записывает в Branch->InactiveTimer значение Now
4244   Иначе
4244     Если (Branch->InactiveTimer > 0)
4246       Если (Now - Branch->InactiveTimer > GTimeToUnloadConfig)
4248         Вызывает UE_LOGF(LogConfig, Log, "Unloading %ls due to inactivity", *Branch->IniPath)
4250         Вызывает Branch->SafeUnload()
```

<a id="sym-1198844"></a>

## FConfigCacheIni::FindBranchWithNoReload

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4258 · function

```
FConfigBranch * FConfigCacheIni::FindBranchWithNoReload(FName BaseIniName,const FString & Filename)
```

AST · строки 4258–4297

```
4261 Объявляет — FConfigBranch* Branch = BaseIniName == NAME_None ? nullptr : KnownFiles.GetBranch(BaseIniName);
4263 Если (Branch == nullptr)
4265   Записывает в Branch значение KnownFiles.GetBranch(*Filename)
4267 Если (Branch == nullptr)
4269   Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4270   Записывает в Branch значение OtherFiles.FindRef(Filename)
4271   Если (Branch == nullptr)
4273     Перебор — for (TPair<FString, FConfigBranch*>& CurrentFilePair : OtherFiles)
4275       Если (CurrentFilePair.Value->IniName == BaseIniName)
4277         Записывает в Branch значение CurrentFilePair.Value
4278         Выходит из ближайшего цикла или switch — break;
4285 Если (Branch && Branch->IniPath.Len() > 0 && Filename.Len() > 0 && Filename.EndsWith(".ini") && Branch->IniPath != Filename)
4287   Записывает в Branch значение nullptr
4290 Если (Branch)
4293   Вызывает Branch->UpdateInactiveTimer()
4296 Возвращает Branch
```

<a id="sym-1198845"></a>

## FConfigCacheIni::FindBranchWithDynamicLayerTag

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4299 · function

```
FConfigBranch * FConfigCacheIni::FindBranchWithDynamicLayerTag(FName BaseIniName,FName Tag)
```

AST · строки 4299–4315

```
4301 Объявляет — FConfigBranch* Branch = FindBranch(BaseIniName, "");
4303 Если (Branch)
4305   Цикл — for (FConfigBranch::DynamicLayerList::TIterator Node(Branch->DynamicLayers.GetHead()); Node; ++Node)
4307     Если (Node->Tag == Tag)
4309       Возвращает Branch
4314 Возвращает nullptr
```

<a id="sym-1198846"></a>

## FConfigCacheIni::FindBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4317 · function

```
FConfigBranch * FConfigCacheIni::FindBranch(FName BaseIniName,const FString & Filename)
```

AST · строки 4317–4335

```
4319 Объявляет — FConfigLogContextScope LogScope(TEXT("FindBranch"), nullptr, nullptr);
4321 Объявляет — FConfigBranch* Branch = FindBranchWithNoReload(BaseIniName, Filename);
4323 Если (Branch)
4325   Если (Branch->bIsSafeUnloaded)
4327     Вызывает Branch->SafeReload()
4331   Вызывает Branch->UpdateInactiveTimer()
4334 Возвращает Branch
```

<a id="sym-1198847"></a>

## FConfigCacheIni::AddNewBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4337 · function

```
FConfigBranch & FConfigCacheIni::AddNewBranch(const FString & Filename)
```

Границы Ctags · строки 4337–4360

```
4339 Объявляет — FConfigBranch* Branch = new FConfigBranch();
4340 Записывает в Branch->IniName значение *FPaths::GetBaseFilename(Filename)
4341 Записывает в Branch->IniPath значение Filename
4342 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
4343   Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = Branch->InMemoryFile.GetFileAccess();
4344   Если (FileAccess)
4346     Вызывает FileAccess->SetAsLoadTypeConfigSystem(*this, Branch->InMemoryFile)
4347     Записывает в FileAccess->OverrideFilenameToLoad значение FName(FStringView(Filename))
4351 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4352 Если (OtherFiles.Find(Filename) == nullptr)
4354   Вызывает OtherFileNames.Add(Filename)
4356 Объявляет — FConfigBranch*& Existing = OtherFiles.FindOrAdd(Filename);
4357 Операция — delete Existing
4358 Записывает в Existing значение Branch
4359 Возвращает *Branch
```

<a id="sym-1198848"></a>

## FConfigCacheIni::Remove

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4362 · function

```
int32 FConfigCacheIni::Remove(const FString & Filename)
```

AST · строки 4362–4369

```
4364 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4366 Вызывает OtherFileNames.Remove(Filename)
4367 Операция — delete OtherFiles.FindRef(Filename)
4368 Возвращает OtherFiles.Remove(Filename)
```

<a id="sym-1198849"></a>

## FConfigCacheIni::FindConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4372 · function

```
FConfigFile * FConfigCacheIni::FindConfigFile(const FString & Filename)
```

AST · строки 4372–4401

```
4374 Объявляет — FConfigLogContextScope LogScope(TEXT("FindConfigFile"), nullptr, nullptr);
4376 Объявляет — FConfigBranch* Result;
4377 Если (!Filename.EndsWith(TEXT(".ini")))
4379   Записывает в Result значение KnownFiles.GetBranch(*Filename)
4381 Иначе
4383   Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4384   Записывает в Result значение OtherFiles.FindRef(Filename)
4387 Если (Result)
4389   Если (Result->bIsSafeUnloaded)
4391     Вызывает Result->SafeReload()
4395   Вызывает Result->UpdateInactiveTimer()
4397   Возвращает &Result->InMemoryFile
4400 Возвращает nullptr
```

<a id="sym-1198850"></a>

## FConfigCacheIni::Find

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4403 · function

```
FConfigFile * FConfigCacheIni::Find(const FString & Filename)
```

AST · строки 4403–4455

```
4405 Объявляет — FConfigLogContextScope LogScope(TEXT("Find"), nullptr, nullptr);
4408 Если (Filename.Len() == 0)
4410   Возвращает nullptr
4414 Объявляет — FConfigFile* Result = FindConfigFile(Filename);
4417 Если (!Result && !bAreFileOperationsDisabled)
4420   Объявляет — const FString UnrealFileName = NormalizeConfigIniPath(Filename);
4421   Записывает в Result значение FindConfigFile(UnrealFileName)
4423   Если (!Result)
4425     Если (DoesConfigFileExistWrapper(*UnrealFileName))
4427       Записывает в Result значение &Add(UnrealFileName, FConfigFile())
4428       Вызывает UE_LOGF(LogConfig, Verbose, "GConfig::Find is looking for file:  %ls", *UnrealFileName)
4432       Записывает в Result->NoSave значение true
4433       Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
4434         Записывает в Result->LoadType значение UE::ConfigAccessTracking::ELoadType::LocalSingleIniFile
4435         Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = Result->GetFileAccess();
4436         Если (FileAccess)
4438           Записывает в FileAccess->OverrideFilenameToLoad значение FName(FStringView(UnrealFileName))
4441       Вызывает Result->Read(UnrealFileName)
4442       Вызывает UE_LOGF(LogConfig, Verbose, "GConfig::Find has loaded file:  %ls", *UnrealFileName)
4446   Иначе
4450     Вызывает UE_LOGF(LogConfig, Warning, "GConfig::Find attempting to access config with non-normalized path %ls. Please use FConfigCacheIni::NormalizeConfigIniPath (which would make generate %ls) before accessing INI files through ConfigCache.", *Filename, *UnrealFileName)
4454 Возвращает Result
```

<a id="sym-1198851"></a>

## FConfigCacheIni::FindConfigFileWithBaseName

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4457 · function

```
FConfigFile * FConfigCacheIni::FindConfigFileWithBaseName(FName BaseName)
```

AST · строки 4457–4488

```
4459 Объявляет — FConfigLogContextScope LogScope(TEXT("FindConfigFileWithBaseName"), nullptr, nullptr);
4461 Объявляет — FConfigBranch* Result = KnownFiles.GetBranch(BaseName);
4462 Если (Result == nullptr)
4464   Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4465   Перебор — for (TPair<FString,FConfigBranch*>& CurrentFilePair : OtherFiles)
4467     Если (CurrentFilePair.Value->IniName == BaseName)
4469       Записывает в Result значение CurrentFilePair.Value
4470       Выходит из ближайшего цикла или switch — break;
4475 Если (Result)
4477   Если (Result->bIsSafeUnloaded)
4479     Вызывает Result->SafeReload()
4483   Вызывает Result->UpdateInactiveTimer()
4485   Возвращает &Result->InMemoryFile
4487 Возвращает nullptr
```

<a id="sym-1198852"></a>

## FConfigCacheIni::Add

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4490 · function

```
FConfigFile & FConfigCacheIni::Add(const FString & Filename,const FConfigFile & File)
```

Границы Ctags · строки 4490–4514

```
4492 Объявляет — FConfigBranch* Branch = new FConfigBranch(File);
4493 Записывает в Branch->IniName значение File.Name
4494 Записывает в Branch->IniPath значение Filename
4495 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
4496   Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = Branch->InMemoryFile.GetFileAccess();
4497   Если (FileAccess)
4499     Вызывает FileAccess->SetAsLoadTypeConfigSystem(*this, Branch->InMemoryFile)
4500     Записывает в FileAccess->OverrideFilenameToLoad значение FName(FStringView(Filename))
4504 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4506 Если (OtherFiles.Find(Filename) == nullptr)
4508   Вызывает OtherFileNames.Add(Filename)
4510 Объявляет — FConfigBranch*& Existing = OtherFiles.FindOrAdd(Filename);
4511 Операция — delete Existing
4512 Записывает в Existing значение Branch
4513 Возвращает Branch->InMemoryFile
```

<a id="sym-1198853"></a>

## FConfigCacheIni::ContainsConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4516 · function

```
bool FConfigCacheIni::ContainsConfigFile(const FConfigFile * ConfigFile) const
```

AST · строки 4516–4543

```
4524 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4525 Перебор — for (const TPair<FString, FConfigBranch*>& CurrentFilePair : OtherFiles)
4527   Если (ConfigFile == &CurrentFilePair.Value->InMemoryFile)
4529     Возвращает true
4534 Перебор — for (const FConfigBranch& Branch : KnownFiles.Branches)
4536   Если (ConfigFile == &Branch.InMemoryFile)
4538     Возвращает true
4542 Возвращает false
```

<a id="sym-1198854"></a>

## FConfigCacheIni::GetFilenames

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4546 · function

```
TArray<FString> FConfigCacheIni::GetFilenames()
```

AST · строки 4546–4560

```
4548 Объявляет — TArray<FString> Result;
4550 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4551 Записывает в Result значение OtherFileNames
4554 Перебор — for (const FConfigBranch& Branch : KnownFiles.Branches)
4556   Вызывает Result.Add(Branch.IniName.ToString())
4559 Возвращает Result
```

<a id="sym-1198855"></a>

## FConfigCacheIni::Flush

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4562 · function

```
bool FConfigCacheIni::Flush(bool bRemoveFromCache,const FString & Filename)
```

AST · строки 4562–4622

```
4564 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FConfigCacheIni::Flush)
4566 Объявляет — bool bSuccess = true;
4569 Если (Type != EConfigCacheType::Temporary)
4572   Если (!bAreFileOperationsDisabled)
4574     Если (Filename.Len() > 0)
4577       Если (FConfigBranch* Branch = FindBranch(*Filename, Filename))
4579         Записывает в bSuccess значение SaveBranch(*Branch) && bSuccess
4582     Иначе
4584       Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4586       Перебор — for (TPair<FString, FConfigBranch*>& Pair : OtherFiles)
4588         Записывает в bSuccess значение SaveBranch(*Pair.Value) && bSuccess
4590       Перебор — for (FConfigBranch& Branch : KnownFiles.Branches)
4592         Записывает в bSuccess значение SaveBranch(Branch) && bSuccess
4598 Если (bRemoveFromCache)
4601   Если (bAreFileOperationsDisabled)
4603     Вызывает UE_LOGF(LogConfig, Warning, "Tried to flush the config cache and read it back in, but File Operations are disabled!!")
4605   Иначе
4605     Если (Filename.Len() != 0)
4607       Вызывает Remove(Filename)
4609     Иначе
4611       Объявляет — UE::TScopeLock Lock(OtherFilesLock);
4612       Перебор — for (TPair<FString, FConfigBranch*>& It : OtherFiles)
4614         Операция — delete It.Value
4616       Вызывает OtherFiles.Empty()
4617       Вызывает OtherFileNames.Empty()
4621 Возвращает bSuccess
```

<a id="sym-1198856"></a>

## FConfigCacheIni::DisableFileOperations

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4627 · function

```
void FConfigCacheIni::DisableFileOperations()
```

Выполняет присваивание bAreFileOperationsDisabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4627–4630

```
4629 Записывает в bAreFileOperationsDisabled значение true
```

<a id="sym-1198857"></a>

## FConfigCacheIni::EnableFileOperations

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4635 · function

```
void FConfigCacheIni::EnableFileOperations()
```

Выполняет присваивание bAreFileOperationsDisabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4635–4638

```
4637 Записывает в bAreFileOperationsDisabled значение false
```

<a id="sym-1198858"></a>

## FConfigCacheIni::AreFileOperationsDisabled

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4643 · function

```
bool FConfigCacheIni::AreFileOperationsDisabled()
```

AST · строки 4643–4646

```
4645 Возвращает bAreFileOperationsDisabled
```

<a id="sym-1198859"></a>

## FConfigCacheIni::Parse1ToNSectionOfNames

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4666 · function

```
void FConfigCacheIni::Parse1ToNSectionOfNames(const TCHAR * Section,const TCHAR * KeyOne,const TCHAR * KeyN,TMap<FName,TArray<FName>> & OutMap,const FString & Filename)
```

AST · строки 4666–4713

```
4668 Объявляет — FConfigLogContextScope LogScope(TEXT("Parse1ToNSectionOfNames"), Section, KeyOne);
4671 Объявляет — FConfigFile* ConfigFile = Find(Filename);
4672 Если (!ConfigFile)
4674   Завершает вызов без значения
4678 Объявляет — const FConfigSectionMap* ConfigSection = ConfigFile->FindSection(Section);
4679 Если (!ConfigSection)
4681   Завершает вызов без значения
4684 Объявляет — TArray<FName>* WorkingList = nullptr;
4685 Цикл — for( FConfigSectionMap::TConstIterator It(*ConfigSection); It; ++It )
4688   Если (It.Key().ToString().StartsWith(KeyOne))
4690     Объявляет — const FName KeyName(*It.Value().GetValue());
4693     Записывает в WorkingList значение OutMap.Find(KeyName)
4696     Если (WorkingList == nullptr)
4698       Записывает в WorkingList значение &OutMap.Add(KeyName, TArray<FName>())
4702   Иначе
4702     Если (It.Key().ToString().StartsWith(KeyN) && WorkingList != nullptr)
4705       Вызывает WorkingList->Add(FName(*It.Value().GetValue()))
4708     Иначе
4710       Записывает в WorkingList значение nullptr
```

<a id="sym-1198860"></a>

## FConfigCacheIni::Parse1ToNSectionOfStrings

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4733 · function

```
void FConfigCacheIni::Parse1ToNSectionOfStrings(const TCHAR * Section,const TCHAR * KeyOne,const TCHAR * KeyN,TMap<FString,TArray<FString>> & OutMap,const FString & Filename)
```

AST · строки 4733–4778

```
4735 Объявляет — FConfigLogContextScope LogScope(TEXT("Parse1ToNSectionOfStrings"), Section, KeyOne);
4738 Объявляет — FConfigFile* ConfigFile = Find(Filename);
4739 Если (!ConfigFile)
4741   Завершает вызов без значения
4745 Объявляет — const FConfigSectionMap* ConfigSection = ConfigFile->FindSection(Section);
4746 Если (!ConfigSection)
4748   Завершает вызов без значения
4751 Объявляет — TArray<FString>* WorkingList = nullptr;
4752 Цикл — for( FConfigSectionMap::TConstIterator It(*ConfigSection); It; ++It )
4755   Если (It.Key().ToString().StartsWith(KeyOne))
4758     Записывает в WorkingList значение OutMap.Find(It.Value().GetValue())
4761     Если (WorkingList == nullptr)
4763       Записывает в WorkingList значение &OutMap.Add(It.Value().GetValue(), TArray<FString>())
4767   Иначе
4767     Если (It.Key().ToString().StartsWith(KeyN) && WorkingList != nullptr)
4770       Вызывает WorkingList->Add(It.Value().GetValue())
4773     Иначе
4775       Записывает в WorkingList значение nullptr
```

<a id="sym-1198861"></a>

## FConfigCacheIni::LoadFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4780 · function

```
void FConfigCacheIni::LoadFile(const FString & Filename,const FConfigFile * Fallback,const TCHAR * PlatformString)
```

AST · строки 4780–4800

```
4783 Если ( !IsUsingLocalIniFile(*Filename, nullptr) || DoesConfigFileExistWrapper(*Filename) )
4785   Объявляет — FConfigFile* Result = &Add(Filename, FConfigFile());
4786   Объявляет — bool bDoEmptyConfig = false;
4787   Объявляет — bool bDoCombine = false;
4788   Вызывает ProcessIniContents(*Filename, *Filename, Result, bDoEmptyConfig, bDoCombine)
4789   Вызывает UE_LOGF(LogConfig, Verbose, "GConfig::LoadFile has loaded file:  %ls", *Filename)
4791 Иначе
4791   Если ( Fallback )
4793     Вызывает Add( *Filename, *Fallback )
4794     Вызывает UE_LOGF(LogConfig, Verbose, "GConfig::LoadFile associated file:  %ls", *Filename)
4796   Иначе
4798     Вызывает UE_LOGF(LogConfig, Warning, "FConfigCacheIni::LoadFile failed loading file as it was 0 size.  Filename was:  %ls", *Filename)
```

<a id="sym-1198862"></a>

## FConfigCacheIni::SetFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4803 · function

```
void FConfigCacheIni::SetFile(const FString & Filename,const FConfigFile * NewConfigFile)
```

AST · строки 4803–4813

```
4805 Если (FConfigFile* FoundFile = KnownFiles.GetMutableFile(FName(*Filename, FNAME_Find)))
4807   Записывает в *FoundFile значение *NewConfigFile
4809 Иначе
4811   Вызывает Add(Filename, *NewConfigFile)
```

<a id="sym-1198863"></a>

## FConfigCacheIni::UnloadFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4816 · function

```
void FConfigCacheIni::UnloadFile(const FString & Filename)
```

AST · строки 4816–4821

```
4818 Объявляет — FConfigFile* File = Find(Filename);
4819 Если ( File )
4820   Вызывает Remove( Filename )
```

<a id="sym-1198864"></a>

## FConfigCacheIni::Detach

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4823 · function

```
void FConfigCacheIni::Detach(const FString & Filename)
```

AST · строки 4823–4828

```
4825 Объявляет — FConfigFile* File = Find(Filename);
4826 Если ( File )
4827   Записывает в File->NoSave значение 1
```

<a id="sym-1198865"></a>

## FindOrLoadNoSafeReload

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4830 · function

```
FConfigBranch * FindOrLoadNoSafeReload(FConfigCacheIni * ConfigSystem,const FString & Filename)
```

AST · строки 4830–4851

```
4833 Если (Filename.Len() == 0)
4835   Возвращает nullptr
4840 Объявляет — FConfigBranch* Branch = ConfigSystem->FindBranchWithNoReload(NAME_None, Filename);
4841 Если (Branch == nullptr)
4844   Вызывает ConfigSystem->Find(*Filename)
4847   Записывает в Branch значение ConfigSystem->FindBranchWithNoReload(NAME_None, ConfigSystem->NormalizeConfigIniPath(Filename))
4850 Возвращает Branch
```

<a id="sym-1198866"></a>

## FConfigCacheIni::GetString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4853 · function

```
bool FConfigCacheIni::GetString(const TCHAR * Section,const TCHAR * Key,FString & Value,const FString & Filename)
```

AST · строки 4853–4904

```
4855 Объявляет — FConfigLogContextScope LogScope(TEXT("GetString"), Section, Key);
4858 Объявляет — FConfigBranch* Branch = FindOrLoadNoSafeReload(this, Filename);
4859 Если (Branch == nullptr)
4861   Возвращает false
4868 Ветка препроцессора — #if UE_THREAD_SAFETY_USE_WRITE_LOCKS
4871   Объявляет — UE::TUniqueLock WriteLock(Branch->InMemoryFile.SharedMutex);
4873   Если (Branch->bIsSafeUnloaded)
4875     Вызывает Branch->SafeReload()
4877   Ветка препроцессора — #else
4880     Объявляет — UE::TSharedLock ReadLock(Branch->InMemoryFile.SharedMutex);
4883 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
4886 Объявляет — const FConfigSection* Sec = Branch->InMemoryFile.FindSection( Section );
4887 Если ( !Sec )
4889   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4890     Вызывает CheckLongSectionNames( Section, &Branch->InMemoryFile )
4892   Возвращает false
4894 Объявляет — const FConfigValue* ConfigValue = Sec->Find( Key );
4895 Если ( !ConfigValue )
4897   Возвращает false
4899 Записывает в Value значение ConfigValue->GetValue()
4901 Вызывает FCoreDelegates::TSOnConfigValueRead().Broadcast(*Filename, Section, Key)
4903 Возвращает true
```

<a id="sym-1198867"></a>

## FConfigCacheIni::GetText

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4906 · function

```
bool FConfigCacheIni::GetText(const TCHAR * Section,const TCHAR * Key,FText & Value,const FString & Filename)
```

AST · строки 4906–4959

```
4908 Объявляет — FConfigLogContextScope LogScope(TEXT("GetText"), Section, Key);
4911 Объявляет — FConfigBranch* Branch = FindOrLoadNoSafeReload(this, Filename);
4912 Если (Branch == nullptr)
4914   Возвращает false
4921 Ветка препроцессора — #if UE_THREAD_SAFETY_USE_WRITE_LOCKS
4924   Объявляет — UE::TUniqueLock WriteLock(Branch->InMemoryFile.SharedMutex);
4926   Если (Branch->bIsSafeUnloaded)
4928     Вызывает Branch->SafeReload()
4930   Ветка препроцессора — #else
4933     Объявляет — UE::TSharedLock ReadLock(Branch->InMemoryFile.SharedMutex);
4936 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
4938 Объявляет — const FConfigSection* Sec = Branch->InMemoryFile.FindSection( Section );
4939 Если ( !Sec )
4941   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4942     Вызывает CheckLongSectionNames( Section, &Branch->InMemoryFile )
4944   Возвращает false
4946 Объявляет — const FConfigValue* ConfigValue = Sec->Find( Key );
4947 Если ( !ConfigValue )
4949   Возвращает false
4951 Если (FTextStringHelper::ReadFromBuffer(*ConfigValue->GetValue(), Value, Section) == nullptr)
4953   Возвращает false
4956 Вызывает FCoreDelegates::TSOnConfigValueRead().Broadcast(*Filename, Section, Key)
4958 Возвращает true
```

<a id="sym-1198868"></a>

## FConfigCacheIni::GetSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4961 · function

```
bool FConfigCacheIni::GetSection(const TCHAR * Section,TArray<FString> & Result,const FString & Filename)
```

AST · строки 4961–4986

```
4963 Объявляет — FConfigLogContextScope LogScope(TEXT("GetSection"), Section, nullptr);
4965 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
4966 Вызывает Result.Reset()
4967 Объявляет — FConfigFile* File = Find(Filename);
4968 Если (!File)
4970   Возвращает false
4972 Объявляет — const FConfigSection* Sec = File->FindSection( Section );
4973 Если (!Sec)
4975   Возвращает false
4977 Вызывает Result.Reserve(Sec->Num())
4978 Цикл — for (FConfigSection::TConstIterator It(*Sec); It; ++It)
4980   Вызывает Result.Add(FString::Printf(TEXT("%s=%s"), *It.Key().ToString(), *It.Value().GetValue()))
4983 Вызывает FCoreDelegates::TSOnConfigSectionRead().Broadcast(*Filename, Section)
4985 Возвращает true
```

<a id="sym-1198869"></a>

## FConfigCacheIni::GetSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 4988 · function

```
const FConfigSection * FConfigCacheIni::GetSection(const TCHAR * Section,const bool Force,const FString & Filename)
```

AST · строки 4988–5016

```
4990 Объявляет — FConfigLogContextScope LogScope(TEXT("GetSection"), Section, nullptr);
4992 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
4993 Объявляет — FConfigFile* File = Find(Filename);
4994 Если (!File)
4996   Возвращает nullptr
4998 Объявляет — const FConfigSection* Sec = File->FindSection( Section );
4999 Если (!Sec && Force)
5001   Объявляет — UE::ConfigAccessTracking::FSection* SectionAccess = nullptr;
5002   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
5003     Объявляет — UE::ConfigAccessTracking::FFile* LocalFileAccess = File->GetFileAccess();
5004     Записывает в SectionAccess значение LocalFileAccess ? new UE::ConfigAccessTracking::FSection(*LocalFileAccess, FStringView(Section)) : nullptr
5006   Записывает в Sec значение &File->Add(Section, FConfigSection(SectionAccess))
5007   Записывает в File->Dirty значение true
5010 Если (Sec)
5012   Вызывает FCoreDelegates::TSOnConfigSectionRead().Broadcast(*Filename, Section)
5015 Возвращает Sec
```

<a id="sym-1198870"></a>

## FConfigCacheIni::DoesSectionExist

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5018 · function

```
bool FConfigCacheIni::DoesSectionExist(const TCHAR * Section,const FString & Filename)
```

AST · строки 5018–5035

```
5020 Объявляет — FConfigLogContextScope LogScope(TEXT("DoesSectionExist"), Section, nullptr);
5022 Объявляет — bool bReturnVal = false;
5024 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
5025 Объявляет — FConfigFile* File = Find(Filename);
5027 Записывает в bReturnVal значение (File != nullptr && File->FindSection(Section) != nullptr)
5029 Если (bReturnVal)
5031   Вызывает FCoreDelegates::TSOnConfigSectionNameRead().Broadcast(*Filename, Section)
5034 Возвращает bReturnVal
```

<a id="sym-1198871"></a>

## FConfigCacheIni::SetString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5037 · function

```
void FConfigCacheIni::SetString(const TCHAR * Section,const TCHAR * Key,const TCHAR * Value,const FString & Filename)
```

AST · строки 5037–5047

```
5039 Объявляет — FConfigFile* File = Find(Filename);
5041 Если (!File)
5043   Завершает вызов без значения
5046 Вызывает File->SetString(Section, Key, Value)
```

<a id="sym-1198872"></a>

## FConfigCacheIni::SetText

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5049 · function

```
void FConfigCacheIni::SetText(const TCHAR * Section,const TCHAR * Key,const FText & Value,const FString & Filename)
```

AST · строки 5049–5075

```
5051 Объявляет — FConfigFile* File = Find(Filename);
5053 Если ( !File )
5055   Завершает вызов без значения
5058 Объявляет — FConfigSection* Sec = File->FindOrAddSectionInternal( Section );
5060 Объявляет — FString StrValue;
5061 Вызывает FTextStringHelper::WriteToBuffer(StrValue, Value)
5063 Объявляет — FConfigValue* ConfigValue = Sec->Find( Key );
5064 Если ( !ConfigValue )
5066   Вызывает Sec->Add(Key, FConfigValue(Sec, FName(Key), MoveTemp(StrValue)))
5067   Записывает в File->Dirty значение true
5070 Иначе
5070   Если ( FCString::Strcmp(*ConfigValue->GetSavedValueForWriting(), *StrValue)!=0 )
5072     Записывает в File->Dirty значение true
5073     Записывает в *ConfigValue значение MoveTemp(StrValue)
```

<a id="sym-1198873"></a>

## FConfigCacheIni::RemoveKey

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5077 · function

```
bool FConfigCacheIni::RemoveKey(const TCHAR * Section,const TCHAR * Key,const FString & Filename)
```

AST · строки 5077–5089

```
5079 Объявляет — FConfigFile* File = Find(Filename);
5080 Если ( File )
5082   Если (File->RemoveKeyFromSection(Section, Key))
5084     Записывает в File->Dirty значение 1
5085     Возвращает true
5088 Возвращает false
```

<a id="sym-1198874"></a>

## FConfigCacheIni::SafeUnloadBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5091 · function

```
bool FConfigCacheIni::SafeUnloadBranch(const TCHAR * BranchName)
```

AST · строки 5091–5101

```
5093 Объявляет — FConfigBranch* Branch = FindBranchWithNoReload(BranchName, BranchName);
5094 Если (Branch)
5096   Вызывает Branch->SafeUnload()
5097   Возвращает true
5100 Возвращает false
```

<a id="sym-1198875"></a>

## FConfigCacheIni::RemoveSectionFromBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5103 · function

```
bool FConfigCacheIni::RemoveSectionFromBranch(const TCHAR * Section,const TCHAR * Filename)
```

AST · строки 5103–5112

```
5105 Объявляет — FConfigBranch* Branch = FindBranchWithNoReload(Filename, Filename);
5106 Если (Branch)
5108   Возвращает Branch->RemoveSection(Section)
5111 Возвращает false
```

<a id="sym-1198876"></a>

## FConfigCacheIni::EmptySection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5114 · function

```
bool FConfigCacheIni::EmptySection(const TCHAR * Section,const FString & Filename)
```

AST · строки 5114–5139

```
5116 Объявляет — FConfigFile* File = Find(Filename);
5117 Если ( File )
5120   Если (File->FindSection(Section) != nullptr)
5122     Вызывает File->Remove(Section)
5123     Если (bAreFileOperationsDisabled == false)
5125       Если (File->Num())
5127         Записывает в File->Dirty значение 1
5128         Вызывает Flush(0, Filename)
5130       Иначе
5132         Вызывает DeleteConfigFileWrapper(*Filename)
5135     Возвращает true
5138 Возвращает false
```

<a id="sym-1198877"></a>

## FConfigCacheIni::EmptySectionsMatchingString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5141 · function

```
bool FConfigCacheIni::EmptySectionsMatchingString(const TCHAR * SectionString,const FString & Filename)
```

AST · строки 5141–5167

```
5143 Объявляет — bool bEmptied = false;
5144 Объявляет — FConfigFile* File = Find(Filename);
5145 Если (File)
5147   Объявляет — bool bSaveOpsDisabled = bAreFileOperationsDisabled;
5148   Записывает в bAreFileOperationsDisabled значение true
5150   Объявляет — TArray<FString> SectionsToEmpty;
5151   Цикл — for (FConfigFile::TConstIterator It = File->CreateConstIterator(); It; ++It)
5153     Если (It.Key().Contains(SectionString))
5155       Вызывает SectionsToEmpty.Add(It.Key())
5159   Перебор — for (const FString& SectionNameString : SectionsToEmpty)
5161     Обновляет bEmptied операцией |= с EmptySection(*SectionNameString, Filename)
5164   Записывает в bAreFileOperationsDisabled значение bSaveOpsDisabled
5166 Возвращает bEmptied
```

<a id="sym-1198878"></a>

## FConfigCacheIni::GetConfigFilename

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5169 · function

```
FString FConfigCacheIni::GetConfigFilename(const TCHAR * BaseIniName)
```

AST · строки 5169–5182

```
5172 Если (IsKnownConfigName(FName(BaseIniName, FNAME_Find)))
5174   Возвращает FString(BaseIniName)
5176 Иначе
5180   Возвращает GetDestIniFilename(BaseIniName, nullptr, *FPaths::GeneratedConfigDir())
```

<a id="sym-1198879"></a>

## FConfigCacheIni::GetConfigFilenames

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5189 · function

```
void FConfigCacheIni::GetConfigFilenames(TArray<FString> & ConfigFilenames)
```

AST · строки 5189–5192

```
5191 Записывает в ConfigFilenames значение GetFilenames()
```

<a id="sym-1198880"></a>

## FConfigCacheIni::GetSectionNames

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5202 · function

```
bool FConfigCacheIni::GetSectionNames(const FString & Filename,TArray<FString> & out_SectionNames)
```

AST · строки 5202–5222

```
5204 Объявляет — FConfigLogContextScope LogScope(TEXT("GetSectionNames"), nullptr, nullptr);
5206 Объявляет — bool bResult = false;
5208 Объявляет — FConfigFile* File = Find(Filename);
5209 Если ( File != nullptr )
5211   Вызывает out_SectionNames.Empty(File->Num())
5212   Цикл — for ( FConfigFile::TIterator It(*File); It; ++It )
5214     Вызывает out_SectionNames.Add(It.Key())
5216     Вызывает FCoreDelegates::TSOnConfigSectionNameRead().Broadcast(*Filename, *It.Key())
5218   Записывает в bResult значение true
5221 Возвращает bResult
```

<a id="sym-1198881"></a>

## FConfigCacheIni::GetPerObjectConfigSections

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5234 · function

```
bool FConfigCacheIni::GetPerObjectConfigSections(const FString & Filename,const FString & SearchClass,TArray<FString> & out_SectionNames,int32 MaxResults)
```

AST · строки 5234–5268

```
5236 Объявляет — FConfigLogContextScope LogScope(TEXT("GetPerObjectConfigSections"), *SearchClass, nullptr);
5238 Объявляет — bool bResult = false;
5240 Записывает в MaxResults значение FMath::Max(0, MaxResults)
5241 Объявляет — FConfigFile* File = Find(Filename);
5242 Если ( File != nullptr )
5244   Вызывает out_SectionNames.Empty()
5245   Цикл — for ( FConfigFile::TIterator It(*File); It && out_SectionNames.Num() < MaxResults; ++It )
5247     Объявляет — const FString& SectionName = It.Key();
5250     Объявляет — int32 POCClassDelimiter = SectionName.Find(TEXT(" "));
5251     Если ( POCClassDelimiter != INDEX_NONE )
5255       Если ( SectionName.Mid(POCClassDelimiter + 1) == SearchClass )
5258         Вызывает out_SectionNames.Insert(SectionName,0)
5259         Записывает в bResult значение true
5261         Вызывает FCoreDelegates::TSOnConfigSectionNameRead().Broadcast(*Filename, *SectionName)
5267 Возвращает bResult
```

<a id="sym-1198882"></a>

## FConfigCacheIni::Exit

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5270 · function

```
void FConfigCacheIni::Exit()
```

AST · строки 5270–5281

```
5272 Вызывает Flush( 1 )
5274 Ветка препроцессора — #if WITH_EDITOR
5275   Перебор — for (auto& PlatformConfigFuture : GetPlatformConfigFutures())
5277     Вызывает PlatformConfigFuture.Value.Get()
5279   Вызывает GetPlatformConfigFutures().Empty()
```

<a id="sym-1198883"></a>

## DumpBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5283 · function

```
void DumpBranch(FOutputDevice & Ar,const FConfigBranch & Branch)
```

AST · строки 5283–5326

```
5285 Вызывает Ar.Logf(TEXT("Branch Name: %s"), *Branch.IniName.ToString())
5286 Вызывает Ar.Logf(TEXT("Branch Filename: %s"), *Branch.IniPath)
5287 Вызывает Ar.Logf(TEXT("Branch Static Hierarchy:"))
5288 Перебор — for (const TPair<int32, FUtf8String>& Pair: Branch.Hierarchy)
5290   Вызывает Ar.Logf(TEXT("  %s"), *FString(Pair.Value))
5292 Если (Branch.DynamicLayers.GetHead())
5294   Вызывает Ar.Logf(TEXT("Branch Dynamic Layers:"))
5295   Цикл — for (FConfigBranch::DynamicLayerList::TIterator Node(Branch.DynamicLayers.GetHead()); Node; ++Node)
5297     Вызывает Ar.Logf(TEXT("  %s"), *Node.GetNode()->GetValue()->Filename)
5301 Вызывает Ar.Logf(TEXT("Branch Values:"))
5303 Объявляет — TArray<FString> SectionKeys;
5304 Вызывает Branch.InMemoryFile.GetKeys(SectionKeys)
5305 Вызывает SectionKeys.Sort()
5306 Перебор — for (const FString& SectionKey : SectionKeys)
5308   Объявляет — const FConfigSection* Sec = Branch.InMemoryFile.FindSection(SectionKey);
5309   Вызывает Ar.Logf(TEXT("   [%s]"), *SectionKey)
5311   Объявляет — TArray<FName> Keys;
5312   Вызывает Sec->GetKeys(Keys)
5313   Вызывает Keys.Sort(FNameLexicalLess())
5314   Перебор — for (FName Key : Keys)
5316     Объявляет — TArray<FConfigValue> Values;
5317     Вызывает Sec->MultiFind(Key, Values, true)
5318     Перебор — for (const FConfigValue& Value : Values)
5320       Вызывает Ar.Logf(TEXT("   %s=%s"), *Key.ToString(), *Value.GetSavedValueForWriting())
5324   Вызывает Ar.Log(LINE_TERMINATOR)
```

<a id="sym-1198884"></a>

## FConfigCacheIni::Dump

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5328 · function

```
void FConfigCacheIni::Dump(FOutputDevice & Ar,const TCHAR * BaseIniName)
```

AST · строки 5328–5351

```
5330 Перебор — for (const FConfigBranch& Branch : KnownFiles.Branches)
5332   Если (BaseIniName == nullptr || Branch.IniName == BaseIniName)
5334     Вызывает DumpBranch(Ar, Branch)
5338 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
5341 Объявляет — TArray<FString> Keys;
5342 Вызывает OtherFiles.GetKeys(Keys)
5343 Вызывает Algo::Sort(Keys)
5344 Перебор — for (const FString& Key : Keys)
5346   Если (BaseIniName == nullptr || FPaths::GetBaseFilename(Key) == BaseIniName)
5348     Вызывает DumpBranch(Ar, OtherFiles[Key]->InMemoryFile)
```

<a id="sym-1198885"></a>

## FConfigCacheIni::GetStr

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5354 · function

```
FString FConfigCacheIni::GetStr(const TCHAR * Section,const TCHAR * Key,const FString & Filename)
```

AST · строки 5354–5359

```
5356 Объявляет — FString Result;
5357 Вызывает GetString( Section, Key, Result, Filename )
5358 Возвращает Result
```

<a id="sym-1198886"></a>

## FConfigCacheIni::GetInt

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5360 · function

```
bool FConfigCacheIni::GetInt(const TCHAR * Section,const TCHAR * Key,int32 & Value,const FString & Filename)
```

AST · строки 5360–5375

```
5368 Объявляет — FString Text;
5369 Если ( GetString( Section, Key, Text, Filename ) )
5371   Записывает в Value значение FCString::Atoi(*Text)
5372   Возвращает true
5374 Возвращает false
```

<a id="sym-1198887"></a>

## FConfigCacheIni::GetInt64

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5376 · function

```
bool FConfigCacheIni::GetInt64(const TCHAR * Section,const TCHAR * Key,int64 & Value,const FString & Filename)
```

AST · строки 5376–5391

```
5384 Объявляет — FString Text;
5385 Если (GetString(Section, Key, Text, Filename))
5387   Записывает в Value значение FCString::Atoi64(*Text)
5388   Возвращает true
5390 Возвращает false
```

<a id="sym-1198888"></a>

## FConfigCacheIni::GetFloat

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5392 · function

```
bool FConfigCacheIni::GetFloat(const TCHAR * Section,const TCHAR * Key,float & Value,const FString & Filename)
```

AST · строки 5392–5407

```
5400 Объявляет — FString Text;
5401 Если ( GetString( Section, Key, Text, Filename ) )
5403   Записывает в Value значение FCString::Atof(*Text)
5404   Возвращает true
5406 Возвращает false
```

<a id="sym-1198889"></a>

## FConfigCacheIni::GetDouble

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5408 · function

```
bool FConfigCacheIni::GetDouble(const TCHAR * Section,const TCHAR * Key,double & Value,const FString & Filename)
```

AST · строки 5408–5423

```
5416 Объявляет — FString Text;
5417 Если ( GetString( Section, Key, Text, Filename ) )
5419   Записывает в Value значение FCString::Atod(*Text)
5420   Возвращает true
5422 Возвращает false
```

<a id="sym-1198890"></a>

## FConfigCacheIni::GetBool

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5424 · function

```
bool FConfigCacheIni::GetBool(const TCHAR * Section,const TCHAR * Key,bool & Value,const FString & Filename)
```

AST · строки 5424–5439

```
5432 Объявляет — FString Text;
5433 Если ( GetString( Section, Key, Text, Filename ) )
5435   Записывает в Value значение FCString::ToBool(*Text)
5436   Возвращает true
5438 Возвращает false
```

<a id="sym-1198891"></a>

## FConfigCacheIni::GetArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5440 · function

```
int32 FConfigCacheIni::GetArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & out_Arr,const FString & Filename)
```

AST · строки 5440–5462

```
5448 Вызывает FRemoteConfig::Get()->FinishRead(*Filename)
5449 Вызывает out_Arr.Empty()
5450 Объявляет — FConfigFile* File = Find(Filename);
5451 Если ( File != nullptr )
5453   Вызывает File->GetArray(Section, Key, out_Arr)
5456 Если (out_Arr.Num())
5458   Вызывает FCoreDelegates::TSOnConfigValueRead().Broadcast(*Filename, Section, Key)
5461 Возвращает out_Arr.Num()
```

<a id="sym-1198892"></a>

## FConfigCacheIni::GetSingleLineArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5470 · function

```
int32 FConfigCacheIni::GetSingleLineArray(const TCHAR * Section,const TCHAR * Key,TArray<FString> & out_Arr,const FString & Filename)
```

AST · строки 5470–5489

```
5478 Объявляет — FString FullString;
5479 Объявляет — bool bValueExisted = GetString(Section, Key, FullString, Filename);
5480 Объявляет — const TCHAR* RawString = *FullString;
5483 Объявляет — FString NextToken;
5484 Цикл с условием — while ( FParse::Token(RawString, NextToken, false) )
5486   Вызывает out_Arr.Add(MoveTemp(NextToken))
5488 Возвращает bValueExisted
```

<a id="sym-1198893"></a>

## FConfigCacheIni::GetColor

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5491 · function

```
bool FConfigCacheIni::GetColor(const TCHAR * Section,const TCHAR * Key,FColor & Value,const FString & Filename)
```

AST · строки 5491–5505

```
5499 Объявляет — FString Text;
5500 Если ( GetString( Section, Key, Text, Filename ) )
5502   Возвращает Value.InitFromString(Text)
5504 Возвращает false
```

<a id="sym-1198894"></a>

## FConfigCacheIni::GetVector2D

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5507 · function

```
bool FConfigCacheIni::GetVector2D(const TCHAR * Section,const TCHAR * Key,FVector2D & Value,const FString & Filename)
```

AST · строки 5507–5519

```
5513 Объявляет — FString Text;
5514 Если (GetString(Section, Key, Text, Filename))
5516   Возвращает Value.InitFromString(Text)
5518 Возвращает false
```

<a id="sym-1198895"></a>

## FConfigCacheIni::GetVector

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5522 · function

```
bool FConfigCacheIni::GetVector(const TCHAR * Section,const TCHAR * Key,FVector & Value,const FString & Filename)
```

AST · строки 5522–5536

```
5530 Объявляет — FString Text;
5531 Если ( GetString( Section, Key, Text, Filename ) )
5533   Возвращает Value.InitFromString(Text)
5535 Возвращает false
```

<a id="sym-1198896"></a>

## FConfigCacheIni::GetVector4

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5538 · function

```
bool FConfigCacheIni::GetVector4(const TCHAR * Section,const TCHAR * Key,FVector4 & Value,const FString & Filename)
```

AST · строки 5538–5552

```
5546 Объявляет — FString Text;
5547 Если (GetString(Section, Key, Text, Filename))
5549   Возвращает Value.InitFromString(Text)
5551 Возвращает false
```

<a id="sym-1198897"></a>

## FConfigCacheIni::GetRotator

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5554 · function

```
bool FConfigCacheIni::GetRotator(const TCHAR * Section,const TCHAR * Key,FRotator & Value,const FString & Filename)
```

AST · строки 5554–5568

```
5562 Объявляет — FString Text;
5563 Если ( GetString( Section, Key, Text, Filename ) )
5565   Возвращает Value.InitFromString(Text)
5567 Возвращает false
```

<a id="sym-1198898"></a>

## FConfigCacheIni::SetInt

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5570 · function

```
void FConfigCacheIni::SetInt(const TCHAR * Section,const TCHAR * Key,int32 Value,const FString & Filename)
```

AST · строки 5570–5581

```
5578 Объявляет — TCHAR Text[MAX_SPRINTF];
5579 Вызывает FCString::Sprintf( Text, TEXT("%i"), Value )
5580 Вызывает SetString( Section, Key, Text, Filename )
```

<a id="sym-1198899"></a>

## FConfigCacheIni::SetFloat

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5582 · function

```
void FConfigCacheIni::SetFloat(const TCHAR * Section,const TCHAR * Key,float Value,const FString & Filename)
```

AST · строки 5582–5597

```
5590 Объявляет — FConfigFile* File = Find(Filename);
5591 Если (!File)
5593   Завершает вызов без значения
5596 Вызывает File->SetFloat(Section, Key, Value)
```

<a id="sym-1198900"></a>

## FConfigCacheIni::SetDouble

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5598 · function

```
void FConfigCacheIni::SetDouble(const TCHAR * Section,const TCHAR * Key,double Value,const FString & Filename)
```

AST · строки 5598–5613

```
5606 Объявляет — FConfigFile* File = Find(Filename);
5607 Если (!File)
5609   Завершает вызов без значения
5612 Вызывает File->SetDouble(Section, Key, Value)
```

<a id="sym-1198901"></a>

## FConfigCacheIni::SetBool

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5614 · function

```
void FConfigCacheIni::SetBool(const TCHAR * Section,const TCHAR * Key,bool Value,const FString & Filename)
```

AST · строки 5614–5629

```
5622 Объявляет — FConfigFile* File = Find(Filename);
5623 Если (!File)
5625   Завершает вызов без значения
5628 Вызывает File->SetBool(Section, Key, Value)
```

<a id="sym-1198902"></a>

## FConfigCacheIni::SetArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5631 · function

```
void FConfigCacheIni::SetArray(const TCHAR * Section,const TCHAR * Key,const TArray<FString> & Value,const FString & Filename)
```

AST · строки 5631–5646

```
5639 Объявляет — FConfigFile* File = Find(Filename);
5640 Если (!File)
5642   Завершает вызов без значения
5645 Вызывает File->SetArray(Section, Key, Value)
```

<a id="sym-1198903"></a>

## FConfigCacheIni::SetSingleLineArray

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5653 · function

```
void FConfigCacheIni::SetSingleLineArray(const TCHAR * Section,const TCHAR * Key,const TArray<FString> & In_Arr,const FString & Filename)
```

AST · строки 5653–5672

```
5661 Объявляет — FString FullString;
5664 Цикл — for (int32 i = 0; i < In_Arr.Num(); ++i)
5666   Обновляет FullString операцией += с In_Arr[i]
5667   Обновляет FullString операцией += с TEXT(" ")
5671 Вызывает SetString(Section, Key, *FullString, Filename)
```

<a id="sym-1198904"></a>

## FConfigCacheIni::SetColor

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5674 · function

```
void FConfigCacheIni::SetColor(const TCHAR * Section,const TCHAR * Key,const FColor Value,const FString & Filename)
```

AST · строки 5674–5683

```
5682 Вызывает SetString( Section, Key, *Value.ToString(), Filename )
```

<a id="sym-1198905"></a>

## FConfigCacheIni::SetVector2D

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5685 · function

```
void FConfigCacheIni::SetVector2D(const TCHAR * Section,const TCHAR * Key,FVector2D Value,const FString & Filename)
```

AST · строки 5685–5692

```
5691 Вызывает SetString(Section, Key, *Value.ToString(), Filename)
```

<a id="sym-1198906"></a>

## FConfigCacheIni::SetVector

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5694 · function

```
void FConfigCacheIni::SetVector(const TCHAR * Section,const TCHAR * Key,const FVector Value,const FString & Filename)
```

AST · строки 5694–5703

```
5702 Вызывает SetString( Section, Key, *Value.ToString(), Filename )
```

<a id="sym-1198907"></a>

## FConfigCacheIni::SetVector4

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5705 · function

```
void FConfigCacheIni::SetVector4(const TCHAR * Section,const TCHAR * Key,const FVector4 & Value,const FString & Filename)
```

AST · строки 5705–5714

```
5713 Вызывает SetString(Section, Key, *Value.ToString(), Filename)
```

<a id="sym-1198908"></a>

## FConfigCacheIni::SetRotator

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5716 · function

```
void FConfigCacheIni::SetRotator(const TCHAR * Section,const TCHAR * Key,const FRotator Value,const FString & Filename)
```

AST · строки 5716–5725

```
5724 Вызывает SetString( Section, Key, *Value.ToString(), Filename )
```

<a id="sym-1198909"></a>

## FindStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5729 · function

```
FConfigCommandStream * FindStaticLayer(FConfigCacheIni * ConfigSystem,const FString & BranchFilename,const FString & LayerKeySubstring,FString & OutFilename,FConfigBranch * & OutBranch)
```

AST · строки 5729–5782

```
5731 Записывает в OutBranch значение ConfigSystem->FindBranch(*BranchFilename, BranchFilename)
5732 Если (OutBranch)
5734   Перебор — for (TPair<FString, FConfigCommandStream>& Pair : OutBranch->StaticLayers)
5736     Если (Pair.Key.Contains(LayerKeySubstring))
5738       Записывает в OutFilename значение Pair.Key
5739       Возвращает &Pair.Value
5743   Объявляет — TUtf8StringBuilder<256> LayerKeySubstringUtf8(InPlace, LayerKeySubstring);
5746   Перебор — for (TPair<int32, FUtf8String>& IniFile : OutBranch->Hierarchy)
5748     Если (IniFile.Value.Contains(LayerKeySubstringUtf8))
5750       Объявляет — int KeyToInsert = IniFile.Key;
5751       Объявляет — FString FilenameToInsert = FString(IniFile.Value);
5752       Объявляет — bool bInserted = false;
5756       Объявляет — TMap<FString, FConfigCommandStream> NewLayers;
5757       Объявляет — FConfigCommandStream* NewLayer = nullptr;
5758       Перебор — for (TPair<FString, FConfigCommandStream>& Pair : OutBranch->StaticLayers)
5761         Если (const int32* LayerKey = OutBranch->Hierarchy.FindKey(FUtf8String(Pair.Key)))
5763           Если (!bInserted && *LayerKey > KeyToInsert)
5765             Записывает в NewLayer значение &NewLayers.Add(FilenameToInsert, FConfigCommandStream())
5766             Записывает в bInserted значение true
5768           Вызывает NewLayers.Add(Pair.Key, Pair.Value)
5772       Если (bInserted)
5774         Записывает в OutBranch->StaticLayers значение NewLayers
5775         Записывает в OutFilename значение MoveTemp(FilenameToInsert)
5776         Возвращает NewLayer
5781 Возвращает nullptr
```

<a id="sym-1198910"></a>

## ModifyAndWriteLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5788 · function

```
bool ModifyAndWriteLayer(FConfigCacheIni * ConfigSystem,const FString & SectionName,FName Key,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile,TFunction<void (const FConfigBranch *,FConfigCommandStreamSection *)> Modify)
```

AST · строки 5788–5816

```
5792 Объявляет — const bool bReapplyLayers = true;
5794 Объявляет — FString FilenameToWrite;
5795 Объявляет — FConfigBranch* Branch;
5796 Если (FConfigCommandStream* Layer = FindStaticLayer(ConfigSystem, BranchName, LayerSubstring, FilenameToWrite, Branch))
5798   Объявляет — FConfigCommandStreamSection* Sec = Layer->FindOrAddSectionInternal(SectionName);
5799   Вызывает Modify(Branch, Sec)
5801   Если (bWriteFile)
5803     Объявляет — FSinglePropertyConfigHelper Writer(FilenameToWrite, SectionName, Key.ToString(), Sec);
5804     Вызывает Writer.UpdateConfigFile()
5807   Если (bReapplyLayers)
5809     Вызывает Branch->ReapplyLayers()
5812   Возвращает true
5815 Возвращает false
```

<a id="sym-1198911"></a>

## FConfigCacheIni::SetInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5819 · function

```
bool FConfigCacheIni::SetInSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

AST · строки 5819–5826

```
5821 Если (FConfigFile* File = Find(*Filename))
5823   Возвращает File->SetInSection(Section, Key, Value)
5825 Возвращает false
```

<a id="sym-1198912"></a>

## FConfigCacheIni::SetInSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5828 · function

```
bool FConfigCacheIni::SetInSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5828–5848

```
5830 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Value, Key](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { // look for an existing value to replace (to maintain order) TArray<FConfigValue*> ExistingValues; Sec->MultiFindPointer(Key, ExistingValues); if (ExistingValues.Num() == 1) { *ExistingValues[0] = FConfigValue(Value, FConfigValue::EValueType::Set); } // otherwise remove any that are there, and add to the end (we don't try to maintain // order in the rare case there is an array and we are replacing with a single) else { Sec->Remove(Key); Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::Set)); } })
```

<a id="sym-1198913"></a>

## FConfigCacheIni::SetInSectionOfStaticLayer::__anone46580500a02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5832 · function

```
FConfigCacheIni::SetInSectionOfStaticLayer::__anone46580500a02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5832–5847

```
5831 Захват лямбды — [Value, Key]
5834 Объявляет — TArray<FConfigValue*> ExistingValues;
5835 Вызывает Sec->MultiFindPointer(Key, ExistingValues)
5836 Если (ExistingValues.Num() == 1)
5838   Записывает в *ExistingValues[0] значение FConfigValue(Value, FConfigValue::EValueType::Set)
5842 Иначе
5844   Вызывает Sec->Remove(Key)
5845   Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::Set))
```

<a id="sym-1198914"></a>

## FConfigCacheIni::AddToSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5851 · function

```
bool FConfigCacheIni::AddToSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

AST · строки 5851–5858

```
5853 Если (FConfigFile* File = Find(*Filename))
5855   Возвращает File->AddToSection(Section, Key, Value)
5857 Возвращает false
```

<a id="sym-1198915"></a>

## FConfigCacheIni::AddToSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5860 · function

```
bool FConfigCacheIni::AddToSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5860–5867

```
5862 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Value, Key](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAdd)); })
```

<a id="sym-1198916"></a>

## FConfigCacheIni::AddToSectionOfStaticLayer::__anone46580500b02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5864 · function

```
FConfigCacheIni::AddToSectionOfStaticLayer::__anone46580500b02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5864–5866

```
5863 Захват лямбды — [Value, Key]
5865 Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAdd))
```

<a id="sym-1198917"></a>

## FConfigCacheIni::AddUniqueToSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5869 · function

```
bool FConfigCacheIni::AddUniqueToSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

AST · строки 5869–5876

```
5871 Если (FConfigFile* File = Find(*Filename))
5873   Возвращает File->AddUniqueToSection(Section, Key, Value)
5875 Возвращает false
```

<a id="sym-1198918"></a>

## FConfigCacheIni::AddUniqueToSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5878 · function

```
bool FConfigCacheIni::AddUniqueToSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5878–5885

```
5880 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Value, Key](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique)); })
```

<a id="sym-1198919"></a>

## FConfigCacheIni::AddUniqueToSectionOfStaticLayer::__anone46580500c02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5882 · function

```
FConfigCacheIni::AddUniqueToSectionOfStaticLayer::__anone46580500c02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5882–5884

```
5881 Захват лямбды — [Value, Key]
5883 Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique))
```

<a id="sym-1198920"></a>

## FConfigCacheIni::RemoveKeyFromSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5887 · function

```
bool FConfigCacheIni::RemoveKeyFromSection(const TCHAR * Section,FName Key,const FString & Filename)
```

AST · строки 5887–5894

```
5889 Если (FConfigFile* File = Find(*Filename))
5891   Возвращает File->RemoveKeyFromSection(Section, Key)
5893 Возвращает false
```

<a id="sym-1198921"></a>

## FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5896 · function

```
bool FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5896–5904

```
5898 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Key](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { Sec->Remove(Key); Sec->Add(Key, FConfigValue(TEXT("__Clear__"), FConfigValue::EValueType::Clear)); })
```

<a id="sym-1198922"></a>

## FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer::__anone46580500d02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5900 · function

```
FConfigCacheIni::RemoveKeyFromSectionOfStaticLayer::__anone46580500d02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5900–5903

```
5899 Захват лямбды — [Key]
5901 Вызывает Sec->Remove(Key)
5902 Вызывает Sec->Add(Key, FConfigValue(TEXT("__Clear__"), FConfigValue::EValueType::Clear))
```

<a id="sym-1198923"></a>

## FConfigCacheIni::RemoveFromSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5906 · function

```
bool FConfigCacheIni::RemoveFromSection(const TCHAR * Section,FName Key,const FString & Value,const FString & Filename)
```

AST · строки 5906–5913

```
5908 Если (FConfigFile* File = Find(*Filename))
5910   Возвращает File->RemoveFromSection(Section, Key, Value)
5912 Возвращает false
```

<a id="sym-1198924"></a>

## FConfigCacheIni::RemoveFromSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5915 · function

```
bool FConfigCacheIni::RemoveFromSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & Value,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5915–5923

```
5917 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Key, Value](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { Sec->Remove(Key); Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::Remove)); })
```

<a id="sym-1198925"></a>

## FConfigCacheIni::RemoveFromSectionOfStaticLayer::__anone46580500e02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5919 · function

```
FConfigCacheIni::RemoveFromSectionOfStaticLayer::__anone46580500e02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5919–5922

```
5918 Захват лямбды — [Key, Value]
5920 Вызывает Sec->Remove(Key)
5921 Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::Remove))
```

<a id="sym-1198926"></a>

## FConfigCacheIni::ResetKeyInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5925 · function

```
bool FConfigCacheIni::ResetKeyInSection(const TCHAR * Section,FName Key,const FString & Filename)
```

AST · строки 5925–5932

```
5927 Если (FConfigFile* File = Find(*Filename))
5929   Возвращает File->ResetKeyInSection(Section, Key)
5931 Возвращает false
```

<a id="sym-1198927"></a>

## FConfigCacheIni::ResetKeyInSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5934 · function

```
bool FConfigCacheIni::ResetKeyInSectionOfStaticLayer(const TCHAR * Section,FName Key,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5934–5941

```
5936 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Key](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { Sec->Remove(Key); })
```

<a id="sym-1198928"></a>

## FConfigCacheIni::ResetKeyInSectionOfStaticLayer::__anone46580500f02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5938 · function

```
FConfigCacheIni::ResetKeyInSectionOfStaticLayer::__anone46580500f02(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5938–5940

```
5937 Захват лямбды — [Key]
5939 Вызывает Sec->Remove(Key)
```

<a id="sym-1198929"></a>

## FConfigCacheIni::SetArrayInSectionOfStaticLayer

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5943 · function

```
bool FConfigCacheIni::SetArrayInSectionOfStaticLayer(const TCHAR * Section,FName Key,const TArray<FString> & Values,bool bClearArray,const FString & BranchName,const FString & LayerSubstring,bool bWriteFile)
```

AST · строки 5943–6000

```
5945 Возвращает ModifyAndWriteLayer(this, Section, Key, BranchName, LayerSubstring, bWriteFile, [Section, Key, Values, bClearArray, LayerSubstring](const FConfigBranch* Branch, FConfigCommandStreamSection* Sec) { // we always start this section over Sec->Remove(Key); if (bClearArray) { Sec->Add(Key, FConfigValue(TEXT("___Clear___"), FConfigValue::EValueType::Clear)); for (const FString& Value : Values) { Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique)); } } else { // look one layer down, so we can minimize the operations needed to get tot he passed in array FConfigFile ValuesBeforeLayer; Branch->MergeStaticLayersUpTo(LayerSubstring, ValuesBeforeLayer); TArray<const FConfigValue*> ParentValues; if (const FConfigSection* ParentSection = ValuesBeforeLayer.FindSection(Section)) { ParentSection->MultiFindPointer(Key, ParentValues, true); } TArray<FString> ValuesToAdd; for (const FString& Value : Values) { bool bFound = false; for (const FConfigValue* ParentValue : ParentValues) { if (ParentValue->GetValueForWriting() == Value) { ParentValues.Remove(ParentValue); bFound = true; break; } } if (!bFound) { ValuesToAdd.Add(Value); } } // any remaining existing value needs to be removed // @todo: this needs testing with expanion variables - we probably had unexpanded values coming in, in which case we never want to expand - hard to say for (const FConfigValue* ParentValue : ParentValues) { Sec->Add(Key, FConfigValue(ParentValue->GetSavedValueForWriting(), FConfigValue::EValueType::Remove)); } for (const FString& Value : ValuesToAdd) { Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique)); } } })
```

<a id="sym-1198930"></a>

## FConfigCacheIni::SetArrayInSectionOfStaticLayer::__anone46580501002

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 5947 · function

```
FConfigCacheIni::SetArrayInSectionOfStaticLayer::__anone46580501002(const FConfigBranch* Branch, FConfigCommandStreamSection* Sec)
```

Лямбда AST · строки 5947–5999

```
5946 Захват лямбды — [Section, Key, Values, bClearArray, LayerSubstring]
5949 Вызывает Sec->Remove(Key)
5950 Если (bClearArray)
5952   Вызывает Sec->Add(Key, FConfigValue(TEXT("___Clear___"), FConfigValue::EValueType::Clear))
5953   Перебор — for (const FString& Value : Values)
5955     Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique))
5958 Иначе
5961   Объявляет — FConfigFile ValuesBeforeLayer;
5962   Вызывает Branch->MergeStaticLayersUpTo(LayerSubstring, ValuesBeforeLayer)
5963   Объявляет — TArray<const FConfigValue*> ParentValues;
5964   Если (const FConfigSection* ParentSection = ValuesBeforeLayer.FindSection(Section))
5966     Вызывает ParentSection->MultiFindPointer(Key, ParentValues, true)
5969   Объявляет — TArray<FString> ValuesToAdd;
5970   Перебор — for (const FString& Value : Values)
5972     Объявляет — bool bFound = false;
5973     Перебор — for (const FConfigValue* ParentValue : ParentValues)
5975       Если (ParentValue->GetValueForWriting() == Value)
5977         Вызывает ParentValues.Remove(ParentValue)
5978         Записывает в bFound значение true
5979         Выходит из ближайшего цикла или switch — break;
5982     Если (!bFound)
5984       Вызывает ValuesToAdd.Add(Value)
5990   Перебор — for (const FConfigValue* ParentValue : ParentValues)
5992     Вызывает Sec->Add(Key, FConfigValue(ParentValue->GetSavedValueForWriting(), FConfigValue::EValueType::Remove))
5994   Перебор — for (const FString& Value : ValuesToAdd)
5996     Вызывает Sec->Add(Key, FConfigValue(Value, FConfigValue::EValueType::ArrayAddUnique))
```

<a id="sym-1198931"></a>

## FArchiveCountConfigMem::FArchiveCountConfigMem

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6010 · function

```
FArchiveCountConfigMem::FArchiveCountConfigMem()
```

AST · строки 6010–6015

```
6011 Инициализирует — : Num(0) , Max(0)
6014 Записывает в ArIsCountingMemory значение true
```

<a id="sym-1198932"></a>

## FArchiveCountConfigMem::GetNum

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6016 · function

```
SIZE_T FArchiveCountConfigMem::GetNum()
```

AST · строки 6016–6019

```
6018 Возвращает Num
```

<a id="sym-1198933"></a>

## FArchiveCountConfigMem::GetMax

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6020 · function

```
SIZE_T FArchiveCountConfigMem::GetMax()
```

AST · строки 6020–6023

```
6022 Возвращает Max
```

<a id="sym-1198934"></a>

## FArchiveCountConfigMem::CountBytes

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6024 · function

```
void FArchiveCountConfigMem::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

AST · строки 6024–6028

```
6026 Обновляет Num операцией += с InNum
6027 Обновляет Max операцией += с InMax
```

<a id="sym-1198935"></a>

## FDetailedConfigMemUsage::FDetailedConfigMemUsage

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6039 · function

```
FDetailedConfigMemUsage::FDetailedConfigMemUsage(FConfigBranch * Branch,bool bTrackDetails)
```

AST · строки 6039–6055

```
6041 Операция — (*this) << *Branch
6043 Если (bTrackDetails)
6045   Вызывает Branch->RunOnEachFile([this](FConfigFile& File, const FString& Name) { TrackFile(Name, File); })
6050   Вызывает Branch->RunOnEachCommandStream([this](FConfigCommandStream& Stream, const FString& Name) { TrackCommandStream(Name, Stream); })
```

<a id="sym-1198936"></a>

## FDetailedConfigMemUsage::FDetailedConfigMemUsage::__anone46580501102

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6046 · function

```
FDetailedConfigMemUsage::FDetailedConfigMemUsage::__anone46580501102(FConfigFile& File, const FString& Name)
```

Лямбда AST · строки 6046–6048

```
6045 Захват лямбды — [this]
6047 Вызывает TrackFile(Name, File)
```

<a id="sym-1198937"></a>

## FDetailedConfigMemUsage::FDetailedConfigMemUsage::__anone46580501202

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6051 · function

```
FDetailedConfigMemUsage::FDetailedConfigMemUsage::__anone46580501202(FConfigCommandStream& Stream, const FString& Name)
```

Лямбда AST · строки 6051–6053

```
6050 Захват лямбды — [this]
6052 Вызывает TrackCommandStream(Name, Stream)
```

<a id="sym-1198938"></a>

## FDetailedConfigMemUsage::TrackFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6058 · function

```
void FDetailedConfigMemUsage::TrackFile(const FString & Name,FConfigFile & File)
```

AST · строки 6058–6074

```
6060 Объявляет — FArchiveCountConfigMem& Ar = PerLayerInfo.FindOrAdd(Name);
6061 Операция — Ar << File
6063 Перебор — for (const TPair<FString, FConfigSection>& Pair: AsConst(File))
6065   Объявляет — FArchiveCountConfigMem& SectionAr = PerSectionInfo.FindOrAdd(Pair.Key);
6066   Операция — SectionAr << const_cast<FConfigSection&>(Pair.Value)
6068   Объявляет — FArchiveCountConfigMem& ValueAr = PerSectionValueInfo.FindOrAdd(Pair.Key);
6069   Перебор — for (const TPair<FName, FConfigValue>& Pair2 : Pair.Value)
6071     Операция — ValueAr << const_cast<FConfigValue&>(Pair2.Value)
```

<a id="sym-1198939"></a>

## FDetailedConfigMemUsage::TrackCommandStream

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6076 · function

```
void FDetailedConfigMemUsage::TrackCommandStream(const FString & Name,FConfigCommandStream & Stream)
```

AST · строки 6076–6092

```
6078 Объявляет — FArchiveCountConfigMem& Ar = PerLayerInfo.FindOrAdd(Name);
6079 Операция — Ar << Stream
6081 Перебор — for (auto& Pair : Stream)
6083   Объявляет — FArchiveCountConfigMem& SectionAr = const_cast<FArchiveCountConfigMem&>(PerSectionInfo.FindOrAdd(Pair.Key));
6084   Операция — SectionAr << Pair.Value
6086   Объявляет — FArchiveCountConfigMem& ValueAr = PerSectionValueInfo.FindOrAdd(Pair.Key);
6087   Перебор — for (const TPair<FName, FConfigValue>& Pair2 : Pair.Value)
6089     Операция — ValueAr << const_cast<FConfigValue&>(Pair2.Value)
```

<a id="sym-1198940"></a>

## FConfigFileMemoryData::FConfigFileMemoryData

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6106 · function

```
FConfigFileMemoryData::FConfigFileMemoryData(const FString & InFilename,SIZE_T InSize,SIZE_T InMax)
```

AST · строки 6106–6108

```
6107 Инициализирует — : ConfigFilename(InFilename), CurrentSize(InSize), MaxSize(InMax)
6108 Пустое тело функции.
```

<a id="sym-1198941"></a>

## FConfigMemoryData::FConfigMemoryData

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6122 · function

```
FConfigMemoryData::FConfigMemoryData()
```

AST · строки 6122–6124

```
6123 Инициализирует — : NameIndent(0), SizeIndent(0), MaxSizeIndent(0)
6124 Пустое тело функции.
```

<a id="sym-1198942"></a>

## FConfigMemoryData::AddConfigFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6126 · function

```
void FConfigMemoryData::AddConfigFile(const FString & ConfigFilename,FArchiveCountConfigMem & MemAr)
```

AST · строки 6126–6136

```
6128 Объявляет — SIZE_T TotalMem = MemAr.GetNum();
6129 Объявляет — SIZE_T MaxMem = MemAr.GetMax();
6131 Записывает в NameIndent значение FMath::Max(NameIndent, ConfigFilename.Len())
6132 Записывает в SizeIndent значение FMath::Max(SizeIndent, FString::FromInt((int32)TotalMem).Len())
6133 Записывает в MaxSizeIndent значение FMath::Max(MaxSizeIndent, FString::FromInt((int32)MaxMem).Len())
6135 Вызывает MemoryData.Emplace( ConfigFilename, TotalMem, MaxMem )
```

<a id="sym-1198943"></a>

## FConfigMemoryData::SortBySize

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6138 · function

```
void FConfigMemoryData::SortBySize()
```

AST с фрагментами · строки 6138–6148

```
6140 Операция — struct FCompareFConfigFileMemoryData { FORCEINLINE bool operator()( const FConfigFileMemoryData& A, const FConfigFileMemoryData& B ) const { return ( B.CurrentSize == A.CurrentSize ) ? ( B.MaxSize < A.MaxSize ) : ( B.CurrentSize < A.CurrentSize ); } }
6147 Вызывает MemoryData.Sort( FCompareFConfigFileMemoryData() )
```

<a id="sym-1198944"></a>

## FConfigMemoryData::SortBySize::FCompareFConfigFileMemoryData::operator ()

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6142 · function

```
bool FConfigMemoryData::SortBySize::FCompareFConfigFileMemoryData::operator ()(const FConfigFileMemoryData & A,const FConfigFileMemoryData & B) const
```

AST · строки 6142–6145

```
6144 Возвращает ( B.CurrentSize == A.CurrentSize ) ? ( B.MaxSize < A.MaxSize ) : ( B.CurrentSize < A.CurrentSize )
```

<a id="sym-1198945"></a>

## FConfigCacheIni::ShowMemoryUsage

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6156 · function

```
void FConfigCacheIni::ShowMemoryUsage(FOutputDevice & Ar)
```

AST · строки 6156–6215

```
6158 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
6159 Объявляет — FConfigMemoryData ConfigCacheMemoryData;
6161 Перебор — for (TPair<FString, FConfigBranch*>& Pair : OtherFiles)
6163   Объявляет — FString Filename = Pair.Key;
6164   Объявляет — FConfigBranch& ConfigBranch = *Pair.Value;
6166   Объявляет — FArchiveCountConfigMem MemAr;
6169   Операция — MemAr << Filename
6172   Операция — MemAr << ConfigBranch
6174   Вызывает ConfigCacheMemoryData.AddConfigFile(Filename, MemAr)
6177 Объявляет — FArchiveCountConfigMem MemAr;
6178 Операция — MemAr << KnownFiles
6179 Вызывает ConfigCacheMemoryData.AddConfigFile(TEXT("KnownFiles"), MemAr)
6183 Обновляет ConfigCacheMemoryData.SizeIndent операцией += с 10
6184 Обновляет ConfigCacheMemoryData.MaxSizeIndent операцией += с 10
6187 Объявляет — FArchiveCountConfigMem MemAr;
6188 Вызывает OtherFiles.CountBytes(MemAr)
6189 Вызывает OtherFileNames.CountBytes(MemAr)
6191 Объявляет — SIZE_T TotalMemoryUsage=MemAr.GetNum();
6192 Объявляет — SIZE_T MaxMemoryUsage=MemAr.GetMax();
6194 Вызывает Ar.Log(TEXT("Config cache memory usage:"))
6196 Вызывает Ar.Logf(TEXT("%*s %*s %*s"), ConfigCacheMemoryData.NameIndent, TEXT("FileName"), ConfigCacheMemoryData.SizeIndent, TEXT("NumBytes"), ConfigCacheMemoryData.MaxSizeIndent, TEXT("MaxBytes"))
6198 Вызывает ConfigCacheMemoryData.SortBySize()
6199 Цикл — for ( int32 Index = 0; Index < ConfigCacheMemoryData.MemoryData.Num(); Index++ )
6201   Объявляет — FConfigFileMemoryData& ConfigFileMemoryData = ConfigCacheMemoryData.MemoryData[Index];
6202   Вызывает Ar.Logf(TEXT("%*s %*u %*u"), ConfigCacheMemoryData.NameIndent, *ConfigFileMemoryData.ConfigFilename, ConfigCacheMemoryData.SizeIndent, (uint32)ConfigFileMemoryData.CurrentSize, ConfigCacheMemoryData.MaxSizeIndent, (uint32)ConfigFileMemoryData.MaxSize)
6207   Обновляет TotalMemoryUsage операцией += с ConfigFileMemoryData.CurrentSize
6208   Обновляет MaxMemoryUsage операцией += с ConfigFileMemoryData.MaxSize
6211 Вызывает Ar.Logf(TEXT("%*s %*u %*u"), ConfigCacheMemoryData.NameIndent, TEXT("Total"), ConfigCacheMemoryData.SizeIndent, (uint32)TotalMemoryUsage, ConfigCacheMemoryData.MaxSizeIndent, (uint32)MaxMemoryUsage)
```

<a id="sym-1198946"></a>

## FConfigCacheIni::GetMaxMemoryUsage

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6219 · function

```
SIZE_T FConfigCacheIni::GetMaxMemoryUsage()
```

AST · строки 6219–6264

```
6221 Объявляет — UE::TScopeLock Lock(OtherFilesLock);
6224 Объявляет — FArchiveCountConfigMem MemAr;
6225 Вызывает OtherFiles.CountBytes(MemAr)
6226 Вызывает OtherFileNames.CountBytes(MemAr)
6228 Объявляет — SIZE_T TotalMemoryUsage=MemAr.GetNum();
6229 Объявляет — SIZE_T MaxMemoryUsage=MemAr.GetMax();
6232 Объявляет — FConfigMemoryData ConfigCacheMemoryData;
6234 Перебор — for (TPair<FString, FConfigBranch*>& Pair : OtherFiles)
6236   Объявляет — FString Filename = Pair.Key;
6237   Объявляет — FConfigFile& ConfigFile = Pair.Value->InMemoryFile;
6239   Объявляет — FArchiveCountConfigMem FileMemAr;
6242   Операция — FileMemAr << Filename
6245   Операция — FileMemAr << ConfigFile
6247   Вызывает ConfigCacheMemoryData.AddConfigFile(Filename, FileMemAr)
6250 Объявляет — FArchiveCountConfigMem FileMemAr;
6251 Операция — FileMemAr << KnownFiles
6252 Вызывает ConfigCacheMemoryData.AddConfigFile(TEXT("KnownFiles"), FileMemAr)
6255 Цикл — for ( int32 Index = 0; Index < ConfigCacheMemoryData.MemoryData.Num(); Index++ )
6257   Объявляет — FConfigFileMemoryData& ConfigFileMemoryData = ConfigCacheMemoryData.MemoryData[Index];
6259   Обновляет TotalMemoryUsage операцией += с ConfigFileMemoryData.CurrentSize
6260   Обновляет MaxMemoryUsage операцией += с ConfigFileMemoryData.MaxSize
6263 Возвращает MaxMemoryUsage
```

<a id="sym-1198947"></a>

## FConfigCacheIni::ForEachEntry

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6266 · function

```
bool FConfigCacheIni::ForEachEntry(const FKeyValueSink & Visitor,const TCHAR * Section,const FString & Filename)
```

AST · строки 6266–6286

```
6268 Объявляет — FConfigFile* File = Find(Filename);
6269 Если (!File)
6271   Возвращает false
6274 Объявляет — const FConfigSection* Sec = File->FindSection(Section);
6275 Если (!Sec)
6277   Возвращает false
6280 Цикл — for(FConfigSectionMap::TConstIterator It(*Sec); It; ++It)
6282   Вызывает Visitor.Execute(*It.Key().GetPlainNameString(), *It.Value().GetValue())
6285 Возвращает true
```

<a id="sym-1198948"></a>

## FConfigCacheIni::GetDestIniFilename

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6288 · function

```
FString FConfigCacheIni::GetDestIniFilename(const TCHAR * BaseIniName,const TCHAR * PlatformName,const TCHAR * GeneratedConfigDir)
```

AST · строки 6288–6313

```
6291 Объявляет — FString CommandLineSwitch = FString::Printf(TEXT("%sINI="), BaseIniName);
6294 Объявляет — FString IniFilename;
6295 Если (FParse::Value(FCommandLine::Get(), *CommandLineSwitch, IniFilename) == false)
6297   Объявляет — FString Name(PlatformName ? PlatformName : ANSI_TO_TCHAR(FPlatformProperties::PlatformName()));
6300   Если (FString(BaseIniName).StartsWith(GeneratedConfigDir) && FPaths::GetExtension(BaseIniName) == TEXT("ini"))
6302     Записывает в IniFilename значение BaseIniName
6304   Иначе
6306     Записывает в IniFilename значение FString::Printf(TEXT("%s%s/%s.ini"), GeneratedConfigDir, *Name, BaseIniName)
6311 Вызывает FPaths::MakeStandardFilename(IniFilename)
6312 Возвращает IniFilename
```

<a id="sym-1198949"></a>

## FConfigCacheIni::SaveCurrentStateForBootstrap

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6315 · function

```
void FConfigCacheIni::SaveCurrentStateForBootstrap(const TCHAR * Filename)
```

AST · строки 6315–6325

```
6317 Объявляет — TArray<uint8> FileContent;
6320 Объявляет — FMemoryWriter MemoryWriter(FileContent, true);
6321 Вызывает SerializeStateForBootstrap_Impl(MemoryWriter)
6324 Вызывает FFileHelper::SaveArrayToFile(FileContent, Filename)
```

<a id="sym-1198950"></a>

## FConfigCacheIni::Serialize

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6327 · function

```
void FConfigCacheIni::Serialize(FArchive & Ar)
```

AST · строки 6327–6371

```
6329 Если (Ar.IsLoading())
6331   Объявляет — int Num;
6332   Операция — Ar << Num
6333   Цикл — for (int Index = 0; Index < Num; Index++)
6335     Объявляет — FString Filename;
6336     Объявляет — FConfigBranch* Branch = new FConfigBranch;
6337     Операция — Ar << Filename
6338     Операция — Ar << *Branch
6339     Вызывает OtherFiles.Add(Filename, Branch)
6340     Вызывает OtherFileNames.Add(Filename)
6343 Иначе
6345   Объявляет — int Num = OtherFiles.Num();
6346   Операция — Ar << Num
6347   Перебор — for (TPair<FString, FConfigBranch*>& It : OtherFiles)
6349     Операция — Ar << It.Key
6350     Операция — Ar << *It.Value
6353 Операция — Ar << KnownFiles
6354 Операция — Ar << bAreFileOperationsDisabled
6355 Операция — Ar << bIsReadyForUse
6356 Операция — Ar << Type
6357 Операция — Ar << PlatformName
6358 Операция — Ar << StagedPluginConfigCache
6360 Объявляет — bool bHasGlobalCache = StagedGlobalConfigCache != nullptr;
6361 Операция — Ar << bHasGlobalCache
6362 Если (bHasGlobalCache)
6364   Если (Ar.IsLoading())
6364     Записывает в StagedGlobalConfigCache значение new TSet<FString>()
6366   Если (StagedGlobalConfigCache != nullptr)
6368     Операция — Ar << *StagedGlobalConfigCache
```

<a id="sym-1198951"></a>

## FConfigCacheIni::SerializeStateForBootstrap_Impl

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6373 · function

```
void FConfigCacheIni::SerializeStateForBootstrap_Impl(FArchive & Ar)
```

AST · строки 6373–6396

```
6381 Вызывает Serialize(Ar)
6382 Операция — Ar << GEditorIni
6383 Операция — Ar << GEditorKeyBindingsIni
6384 Операция — Ar << GEditorLayoutIni
6385 Операция — Ar << GEditorSettingsIni
6386 Операция — Ar << GEditorPerProjectIni
6387 Операция — Ar << GCompatIni
6388 Операция — Ar << GLightmassIni
6389 Операция — Ar << GScalabilityIni
6390 Операция — Ar << GHardwareIni
6391 Операция — Ar << GInputIni
6392 Операция — Ar << GGameIni
6393 Операция — Ar << GGameUserSettingsIni
6394 Операция — Ar << GRuntimeOptionsIni
6395 Операция — Ar << GEngineIni
```

<a id="sym-1198952"></a>

## FConfigCacheIni::InitializeKnownConfigFiles

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6399 · function

```
bool FConfigCacheIni::InitializeKnownConfigFiles(FConfigContext & Context)
```

AST · строки 6399–6451

```
6402 Объявляет — FConfigContext* ScalabilityPlatformOverrideContext = nullptr;
6403 Ветка препроцессора — #if WITH_EDITOR || IS_PROGRAM
6405   Объявляет — FString ScalabilityPlatformOverrideCommandLine;
6406   Вызывает FParse::Value(FCommandLine::Get(), TEXT("ScalabilityIniPlatformOverride="), ScalabilityPlatformOverrideCommandLine)
6407   Если (!ScalabilityPlatformOverrideCommandLine.IsEmpty())
6409     Записывает в ScalabilityPlatformOverrideContext значение new FConfigContext(FConfigContext::ReadIntoConfigSystem(Context.ConfigSystem, ScalabilityPlatformOverrideCommandLine))
6414 Объявляет — bool bEngineConfigCreated = false;
6415 Цикл — for (uint8 KnownIndex = 0; KnownIndex < (uint8)EKnownIniFile::NumKnownFiles; KnownIndex++)
6417   Объявляет — FConfigBranch& KnownBranch = Context.ConfigSystem->KnownFiles.Branches[KnownIndex];
6419   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
6423     Объявляет — UE::ConfigAccessTracking::FFile* FileAccess = KnownBranch.InMemoryFile.GetFileAccess();
6424     Если (FileAccess)
6426       Вызывает FileAccess->SetAsLoadTypeConfigSystem(*Context.ConfigSystem, KnownBranch.InMemoryFile)
6427       Записывает в FileAccess->OverrideFilenameToLoad значение KnownBranch.IniName
6432   Объявляет — FConfigContext& ContextToUse = (KnownIndex == (uint8)EKnownIniFile::Scalability && ScalabilityPlatformOverrideContext) ? *ScalabilityPlatformOverrideContext : Context;
6435   Объявляет — bool bConfigCreated = ContextToUse.Load(*KnownBranch.IniName.ToString(), KnownBranch.IniPath);
6438   Если (KnownIndex == (uint8)EKnownIniFile::Engine)
6440     Записывает в bEngineConfigCreated значение bConfigCreated
6445 Если (Context.ConfigSystem != GConfig)
6447   Записывает в Context.ConfigSystem->bIsReadyForUse значение true
6450 Возвращает bEngineConfigCreated
```

<a id="sym-1198953"></a>

## FConfigCacheIni::IsKnownConfigName

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6453 · function

```
bool FConfigCacheIni::IsKnownConfigName(FName ConfigName)
```

AST · строки 6453–6456

```
6455 Возвращает KnownFiles.GetFile(ConfigName) != nullptr
```

<a id="sym-1198954"></a>

## FConfigCacheIni::FKnownConfigFiles::GetFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6458 · function

```
const FConfigFile * FConfigCacheIni::FKnownConfigFiles::GetFile(FName Name)
```

Возвращает результат GetMutableFile с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6458–6462

```
6461 Возвращает GetMutableFile(Name)
```

<a id="sym-1198955"></a>

## FConfigCacheIni::FKnownConfigFiles::GetMutableFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6464 · function

```
FConfigFile * FConfigCacheIni::FKnownConfigFiles::GetMutableFile(FName Name)
```

Границы Ctags · строки 6464–6468

```
6466 Объявляет — FConfigBranch* Branch = GetBranch(Name);
6467 Возвращает Branch ? &Branch->InMemoryFile : nullptr
```

<a id="sym-1198956"></a>

## FConfigCacheIni::FKnownConfigFiles::GetBranch

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6470 · function

```
FConfigBranch * FConfigCacheIni::FKnownConfigFiles::GetBranch(FName Name)
```

Границы Ctags · строки 6470–6481

```
6473 Перебор — for (FConfigBranch& Branch : Branches)
6475   Если (Branch.IniName == Name)
6477     Возвращает &Branch
6480 Возвращает nullptr
```

<a id="sym-1198957"></a>

## FConfigCacheIni::FKnownConfigFiles::GetFilename

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6483 · function

```
const FString & FConfigCacheIni::FKnownConfigFiles::GetFilename(FName Name)
```

Границы Ctags · строки 6483–6488

```
6485 Объявляет — static FString Empty;
6486 Объявляет — const FConfigBranch* Branch = GetBranch(Name);
6487 Возвращает Branch ? Branch->IniPath : Empty
```

<a id="sym-1198958"></a>

## FConfigCacheIni::FKnownConfigFiles::FKnownConfigFiles

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6490 · function

```
FConfigCacheIni::FKnownConfigFiles::FKnownConfigFiles()
```

Границы Ctags · строки 6490–6498

```
6495 Операция — #define SET_KNOWN_NAME(Ini) Branches[(uint8)EKnownIniFile::Ini].IniName = FName(#Ini);
6496 Вызывает ENUMERATE_KNOWN_INI_FILES(SET_KNOWN_NAME)
6497 Операция — #undef SET_KNOWN_NAME
```

<a id="sym-1198959"></a>

## operator <<

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6500 · function

```
FArchive & operator <<(FArchive & Ar,FConfigCacheIni::FKnownConfigFiles & KnownFiles)
```

Границы Ctags · строки 6500–6508

```
6502 Перебор — for (FConfigBranch& Branch : KnownFiles.Branches)
6504   Операция — Ar << Branch
6507 Возвращает Ar
```

<a id="sym-1198960"></a>

## operator <<

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6510 · function

```
FArchive & operator <<(FArchive & Ar,FConfigBranch & ConfigBranch)
```

Границы Ctags · строки 6510–6537

```
6512 Операция — Ar << ConfigBranch.bIsHierarchical
6513 Операция — Ar << ConfigBranch.InMemoryFile
6514 Операция — Ar << ConfigBranch.Hierarchy
6515 Операция — Ar << ConfigBranch.CombinedStaticLayers
6516 Операция — Ar << ConfigBranch.FinalCombinedLayers
6517 Операция — Ar << ConfigBranch.IniName
6518 Операция — Ar << ConfigBranch.IniPath
6521 Если (!Ar.IsPersistent())
6523   Операция — Ar << ConfigBranch.Platform
6524   Операция — Ar << ConfigBranch.SourceEngineConfigDir
6525   Операция — Ar << ConfigBranch.SourceProjectConfigDir
6526   Операция — Ar << ConfigBranch.StaticLayers
6527   Операция — Ar << ConfigBranch.SavedLayer
6528   Операция — Ar << ConfigBranch.CommandLineOverrides
6529   Операция — Ar << ConfigBranch.RuntimeChanges
6530   Цикл — for (FConfigBranch::DynamicLayerList::TIterator Node(ConfigBranch.DynamicLayers.GetHead()); Node; ++Node)
6532     Объявляет — FConfigCommandStream& S = *Node.GetNode()->GetValue();
6533     Операция — Ar << S
6536 Возвращает Ar
```

<a id="sym-1198961"></a>

## FConfigCacheIni::CreateGConfigFromSaved

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6545 · function

```
bool FConfigCacheIni::CreateGConfigFromSaved(const TCHAR * Filename)
```

AST · строки 6545–6624

```
6547 Вызывает SCOPED_BOOT_TIMING("FConfigCacheIni::CreateGConfigFromSaved")
6549 Объявляет — int64 Size;
6550 Объявляет — void* PreloadedData = GPreLoadConfigBin.TakeOwnershipOfLoadedData(&Size);
6552 Объявляет — FString BinaryConfigScalabilityOverride;
6553 Вызывает FParse::Value(FCommandLine::Get(), TEXT("BinaryConfigScalabilityOverride="), BinaryConfigScalabilityOverride)
6554 Объявляет — bool bIsConfigScalabilityOverride = !BinaryConfigScalabilityOverride.IsEmpty();
6555 Объявляет — TArray<uint8> FileContent;
6556 Если (bIsConfigScalabilityOverride)
6558   Объявляет — FString BinaryConfig = FString::Printf(TEXT("%sBinaryConfig%s.ini"), *FPaths::ProjectConfigDir(), *BinaryConfigScalabilityOverride);
6559   Если (FFileHelper::LoadFileToArray(FileContent, *BinaryConfig, FILEREAD_Silent))
6562     Если (PreloadedData != nullptr)
6564       Вызывает FMemory::Free(PreloadedData)
6568     Записывает в PreloadedData значение FileContent.GetData()
6569     Записывает в Size значение FileContent.Num()
6571   Иначе
6573     Вызывает UE_LOGF(LogConfig, Log, "BinaryConfigScalabilityOverride was set to %ls but BinaryConfig %ls could not be loaded. Reverting to default BinaryConfig.ini file.", *BinaryConfigScalabilityOverride, *BinaryConfig)
6575     Записывает в bIsConfigScalabilityOverride значение false
6579 Если (PreloadedData == nullptr)
6581   Возвращает false
6585 Объявляет — FLargeMemoryReader MemoryReader((uint8*)PreloadedData, Size);
6586 Вызывает MemoryReader.SetIsPersistent(true)
6587 Записывает в GConfig значение new FConfigCacheIni(EConfigCacheType::Temporary, NAME_None /* Platform*/, true /* bInGloballyRegistered */)
6590 Объявляет — FCoreDelegates::FExtraBinaryConfigData ExtraData(*GConfig, false);
6592 Вызывает GConfig->Serialize(MemoryReader)
6595 Записывает в GConfig->Type значение EConfigCacheType::DiskBacked
6599 Объявляет — FConfigContext Context = FConfigContext::FixupBranchAfterBinaryConfig();
6600 Перебор — for (FConfigBranch& Branch : GConfig->KnownFiles.Branches)
6602   Вызывает Context.Load(*Branch.IniName.ToString(), /*out*/ Branch.IniPath)
6605 Операция — MemoryReader << ExtraData.Data
6608 Вызывает FCoreDelegates::TSAccessExtraBinaryConfigData().Broadcast(ExtraData)
6611 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConfigReadyForUseBroadcast)
6612 Вызывает FCoreDelegates::TSConfigReadyForUse().Broadcast()
6618 Вызывает UE_LOGF(LogInit, Display, "Loaded binary GConfig from %lld bytes of data...", Size)
6619 Если (!bIsConfigScalabilityOverride)
6621   Вызывает FMemory::Free(PreloadedData)
6623 Возвращает true
```

<a id="sym-1198962"></a>

## LoadRemainingConfigFiles

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6628 · function

```
void LoadRemainingConfigFiles(FConfigContext & Context)
```

AST · строки 6628–6662

```
6630 Вызывает SCOPED_BOOT_TIMING("LoadRemainingConfigFiles")
6632 Ветка препроцессора — #if PLATFORM_DESKTOP
6634   Вызывает Context.Load(TEXT("Compat"), GCompatIni)
6635   Вызывает Context.Load(TEXT("Lightmass"), GLightmassIni)
6638 Ветка препроцессора — #if WITH_EDITOR
6641   Вызывает Context.Load(TEXT("Editor"), GEditorIni)
6644   Вызывает Context.Load(TEXT("MaterialExpressions"))
6647   Вызывает FConfigManifest::MigrateEditorUserSettings()
6648   Вызывает Context.Load(TEXT("EditorPerProjectUserSettings"), GEditorPerProjectIni)
6651   Записывает в Context.GeneratedConfigDir значение FPaths::EngineEditorSettingsDir()
6652   Вызывает Context.Load(TEXT("EditorSettings"), GEditorSettingsIni)
6653   Вызывает Context.Load(TEXT("EditorKeyBindings"), GEditorKeyBindingsIni)
6654   Вызывает Context.Load(TEXT("EditorLayout"), GEditorLayoutIni)
6658 Если (FParse::Param(FCommandLine::Get(), TEXT("dumpconfig")))
6660   Вызывает GConfig->Dump(*GLog)
```

<a id="sym-1198963"></a>

## InitializeConfigRemap

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6664 · function

```
void InitializeConfigRemap()
```

AST · строки 6664–6709

```
6667 Объявляет — FConfigFile RemapFile;
6668 Объявляет — FConfigContext Context = FConfigContext::ReadSingleIntoLocalFile(RemapFile);
6670 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
6674   Вызывает RemapFile.SuppressReporting()
6678 Цикл — for (int Pass = 0; Pass < 2; Pass++)
6681   Если (Pass == 1 && FPaths::ProjectDir() == FPaths::EngineDir())
6683     Переходит к следующей итерации — continue;
6686   Вызывает Context.Load(*FPaths::Combine(Pass == 0 ? FPaths::EngineDir() : FPaths::ProjectDir(), TEXT("Config/ConfigRedirects.ini")))
6688   Перебор — for (const TPair<FString, FConfigSection>& Section : AsConst(RemapFile))
6690     Если (Section.Key == TEXT("SectionNameRemap"))
6692       Перебор — for (const TPair<FName, FConfigValue>& Line : Section.Value)
6694         Вызывает SectionRemap.Add(Line.Key.ToString(), Line.Value.GetSavedValue())
6697     Иначе
6699       Объявляет — TMap<FString, FString>& KeyRemaps = KeyRemap.FindOrAdd(Section.Key);
6700       Перебор — for (const TPair<FName, FConfigValue>& Line : Section.Value)
6702         Вызывает KeyRemaps.Add(Line.Key.ToString(), Line.Value.GetSavedValue())
6708 Записывает в GAllowConfigRemapWarning значение true
```

<a id="sym-1198964"></a>

## FConfigCacheIni::InitializeConfigSystem

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6711 · function

```
void FConfigCacheIni::InitializeConfigSystem()
```

AST с фрагментами · строки 6711–6821

```
6715 Записывает в GConfigLayers[0].bHasCheckedExist значение true
6716 Записывает в GConfigLayers[0].bExists значение DoesConfigFileExistWrapper(*FString(GConfigLayers[0].Path).Replace(TEXT("{ENGINE}/"), *FPaths::EngineDir()))
6717 Записывает в GPluginLayers[0].bHasCheckedExist значение true
6718 Записывает в GPluginLayers[0].bExists значение DoesConfigFileExistWrapper(*FString(GPluginLayers[0].Path).Replace(TEXT("{ENGINE}/"), *FPaths::EngineDir()))
6721 Операция — #define ASSIGN_GLOBAL_INI_STRING(IniName) G##IniName##Ini = FString(#IniName);
6723 Вызывает ENUMERATE_KNOWN_INI_FILES(ASSIGN_GLOBAL_INI_STRING)
6724 Операция — #undef ASSIGN_GLOBAL_INI_STRING
6727 Вызывает InitializeConfigRemap()
6729 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINARYCONFIG && PRELOAD_BINARY_CONFIG && !WITH_EDITOR && WITH_CLIENT_CODE
6731   Объявляет — const bool bCommandLineRequestsTextConfig = FParse::Param(FCommandLine::Get(), TEXT("textconfig")) // Explicitly requesting textconfig
6732   Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
6733     Операция — || (FCString::Stristr(FCommandLine::Get(), CommandlineOverrideSpecifiers::IniFileOverrideIdentifier) != nullptr)
6736     Если (!bCommandLineRequestsTextConfig && FConfigCacheIni::CreateGConfigFromSaved(nullptr))
6739       Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
6740       Вызывает LoadRemainingConfigFiles(Context)
6742     Фрагмент с неоднозначным синтаксисом — else
6746   Объявляет — FString IniBootstrapFilename;
6747   Если (FParse::Value(FCommandLine::Get(), TEXT("IniBootstrap="), IniBootstrapFilename))
6749     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IniBootstrap)
6750     Объявляет — TArray<uint8> FileContent;
6751     Если (FFileHelper::LoadFileToArray(FileContent, *IniBootstrapFilename, FILEREAD_Silent))
6753       Объявляет — FMemoryReader MemoryReader(FileContent, true);
6754       Записывает в GConfig значение new FConfigCacheIni(EConfigCacheType::Temporary, NAME_None /*Platform*/, true /* bInGloballyRegistered */)
6755       Вызывает GConfig->SerializeStateForBootstrap_Impl(MemoryReader)
6756       Записывает в GConfig->bIsReadyForUse значение true
6757       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConfigReadyForUseBroadcast)
6758       Вызывает FCoreDelegates::TSConfigReadyForUse().Broadcast()
6759       Завершает вызов без значения
6761     Иначе
6763       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Unable to bootstrap from archive %s, will fallback on normal initialization\n"), *IniBootstrapFilename)
6768   Вызывает FConfigManifest::UpgradeFromPreviousVersions()
6771   Записывает в GConfig значение new FConfigCacheIni(EConfigCacheType::DiskBacked, FPlatformProperties::IniPlatformName(), true /* bInGloballyRegistered */)
6773   Ветка препроцессора — #if UE_ENABLE_CONFIG_SYSTEM
6775     Объявляет — FConfigContext Context = FConfigContext::ReadIntoGConfig();
6778     Объявляет — bool bEngineConfigCreated = InitializeKnownConfigFiles(Context);
6781     Объявляет — const bool bIsGamelessExe = !FApp::HasProjectName();
6782     Если (!bIsGamelessExe)
6785       Если (GIsGameAgnosticExe && !bEngineConfigCreated)
6787         Объявляет — const FText AbsolutePath = FText::FromString(IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::GetPath(GEngineIni)));
6789         Объявляет — const FText Message = FText::Format(NSLOCTEXT("Core", "FirstCmdArgMustBeGameName", "'{0}' must exist and contain a DefaultEngine.ini."), AbsolutePath);
6790         Если (!GIsBuildMachine)
6792           Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
6794         Вызывает FApp::SetProjectName(TEXT(""))
6795         Если (!GIsBuildMachine)
6797           Вызывает exit(1)
6799         Вызывает UE_LOGF(LogInit, Fatal, "%ls", *Message.ToString())
6804     Вызывает LoadRemainingConfigFiles(Context)
6808   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddStatic(OnConfigSectionsChanged)
6811   Записывает в GConfig->bIsReadyForUse значение true
6813   Ветка препроцессора — #if WITH_EDITOR
6816     Вызывает AsyncInitializeConfigForPlatforms()
6819   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConfigReadyForUseBroadcast)
6820   Вызывает FCoreDelegates::TSConfigReadyForUse().Broadcast()
```

<a id="sym-1198965"></a>

## FConfigCacheIni::GetCustomConfigString

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6823 · function

```
const FString & FConfigCacheIni::GetCustomConfigString()
```

Границы Ctags · строки 6823–6859

```
6825 Объявляет — static FString CustomConfigString;
6826 Объявляет — static bool bInitialized = false;
6827 Если (!bInitialized)
6829   Записывает в bInitialized значение true
6832   Объявляет — bool bCustomConfigOverrideApplied = false;
6833   Записывает в CustomConfigString значение TEXT(CUSTOM_CONFIG)
6835   Ветка препроцессора — #if ALLOW_INI_OVERRIDE_FROM_COMMANDLINE
6836     Если (FParse::Value(FCommandLine::Get(), CommandlineOverrideSpecifiers::CustomConfigIdentifier, CustomConfigString))
6838       Записывает в bCustomConfigOverrideApplied значение true
6839       Вызывает UE_LOGF(LogConfig, Log, "Overriding CustomConfig from %ls to %ls using -customconfig cmd line param", TEXT(CUSTOM_CONFIG), *CustomConfigString)
6843   Ветка препроцессора — #ifdef UE_USE_COMMAND_LINE_PARAM_FOR_CUSTOM_CONFIG
6844     Объявляет — FString CustomName = UE_STRINGIZE(UE_USE_COMMAND_LINE_PARAM_FOR_CUSTOM_CONFIG);
6845     Если (!bCustomConfigOverrideApplied && FParse::Param(FCommandLine::Get(), *CustomName))
6847       Записывает в bCustomConfigOverrideApplied значение true
6848       Записывает в CustomConfigString значение CustomName
6849       Вызывает UE_LOGF(LogConfig, Log, "Overriding CustomConfig from %ls to %ls using a custom cmd line param", TEXT(CUSTOM_CONFIG), *CustomConfigString)
6853   Если (!bCustomConfigOverrideApplied && !CustomConfigString.IsEmpty())
6855     Вызывает UE_LOGF(LogConfig, Log, "Using compiled CustomConfig %ls", *CustomConfigString)
6858 Возвращает CustomConfigString
```

<a id="sym-1198966"></a>

## FConfigCacheIni::LoadGlobalIniFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6861 · function

```
bool FConfigCacheIni::LoadGlobalIniFile(FString & OutFinalIniFilename,const TCHAR * BaseIniName,const TCHAR * Platform,bool bForceReload,bool bRequireDefaultIni,bool bAllowGeneratedIniWhenCooked,bool bAllowRemoteConfig,const TCHAR * GeneratedConfigDir,FConfigCacheIni * ConfigSystem)
```

AST · строки 6861–6872

```
6863 Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(ConfigSystem, Platform);
6864 Если (GeneratedConfigDir != nullptr)
6866   Записывает в Context.GeneratedConfigDir значение GeneratedConfigDir
6868 Записывает в Context.bForceReload значение bForceReload
6869 Записывает в Context.bAllowGeneratedIniWhenCooked значение bAllowGeneratedIniWhenCooked
6870 Записывает в Context.bAllowRemoteConfig значение bAllowRemoteConfig
6871 Возвращает Context.Load(BaseIniName, OutFinalIniFilename)
```

<a id="sym-1198967"></a>

## FConfigCacheIni::LoadLocalIniFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6874 · function

```
bool FConfigCacheIni::LoadLocalIniFile(FConfigFile & ConfigFile,const TCHAR * IniName,bool bIsBaseIniName,const TCHAR * Platform,bool bForceReload)
```

AST · строки 6874–6879

```
6876 Объявляет — FConfigContext Context = bIsBaseIniName ? FConfigContext::ReadIntoLocalFile(ConfigFile, Platform) : FConfigContext::ReadSingleIntoLocalFile(ConfigFile, Platform);
6877 Записывает в Context.bForceReload значение bForceReload
6878 Возвращает Context.Load(IniName)
```

<a id="sym-1198968"></a>

## FConfigCacheIni::LoadExternalIniFile

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6881 · function

```
bool FConfigCacheIni::LoadExternalIniFile(FConfigFile & ConfigFile,const TCHAR * IniName,const TCHAR * EngineConfigDir,const TCHAR * SourceConfigDir,bool bIsBaseIniName,const TCHAR * Platform,bool bForceReload,bool bWriteDestIni,bool bAllowGeneratedIniWhenCooked,const TCHAR * GeneratedConfigDir)
```

AST · строки 6881–6901

```
6883 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
6886 Объявляет — FConfigContext Context = bIsBaseIniName ? FConfigContext::ReadIntoLocalFile(ConfigFile, Platform) : FConfigContext::ReadSingleIntoLocalFile(ConfigFile, Platform);
6887 Записывает в Context.EngineConfigDir значение EngineConfigDir
6888 Записывает в Context.ProjectConfigDir значение SourceConfigDir
6889 Записывает в Context.bForceReload значение bForceReload
6890 Записывает в Context.bAllowGeneratedIniWhenCooked значение bAllowGeneratedIniWhenCooked
6891 Записывает в Context.GeneratedConfigDir значение GeneratedConfigDir
6892 Записывает в Context.bWriteDestIni значение bWriteDestIni
6893 Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
6894   Если (ConfigFile.LoadType == UE::ConfigAccessTracking::ELoadType::Uninitialized)
6896     Записывает в ConfigFile.LoadType значение bIsBaseIniName ? UE::ConfigAccessTracking::ELoadType::ExternalIniFile : UE::ConfigAccessTracking::ELoadType::ExternalSingleIniFile
6900 Возвращает Context.Load(IniName)
```

<a id="sym-1198969"></a>

## FConfigCacheIni::FindPlatformConfig

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6903 · function

```
FConfigFile * FConfigCacheIni::FindPlatformConfig(const TCHAR * IniName,const TCHAR * Platform)
```

AST · строки 6903–6922

```
6905 Объявляет — FConfigLogContextScope LogScope(TEXT("FindPlatformConfig"), nullptr, nullptr);
6907 Если (Platform != nullptr && FCString::Stricmp(Platform, ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName())) != 0)
6909   Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
6910     Возвращает FConfigCacheIni::ForPlatform(Platform)->FindConfigFile(IniName)
6911     Ветка препроцессора — #else
6912       Возвращает nullptr
6916 Если (GConfig != nullptr)
6918   Возвращает GConfig->FindConfigFile(IniName)
6921 Возвращает nullptr
```

<a id="sym-1198970"></a>

## FConfigCacheIni::FindOrLoadPlatformConfig

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6924 · function

```
FConfigFile * FConfigCacheIni::FindOrLoadPlatformConfig(FConfigFile & LocalFile,const TCHAR * IniName,const TCHAR * Platform)
```

AST · строки 6924–6937

```
6926 Объявляет — FConfigLogContextScope LogScope(TEXT("FindOrLoadPlatformConfig"), nullptr, nullptr);
6928 Объявляет — FConfigFile* File = FindPlatformConfig(IniName, Platform);
6929 Если (File == nullptr)
6931   Объявляет — FConfigContext Context = FConfigContext::ReadIntoLocalFile(LocalFile, Platform);
6932   Вызывает Context.Load(IniName)
6933   Записывает в File значение &LocalFile
6936 Возвращает File
```

<a id="sym-1198971"></a>

## FConfigCacheIni::LoadConsoleVariablesFromINI

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6939 · function

```
void FConfigCacheIni::LoadConsoleVariablesFromINI()
```

AST · строки 6939–6979

```
6941 Ветка препроцессора — #if !DISABLE_CHEAT_CVARS
6943   Объявляет — const TCHAR* StartupSectionName = TEXT("Startup");
6944   Объявляет — FString PlatformName = FPlatformProperties::IniPlatformName();
6945   Объявляет — FString StartupPlatformSectionName = FString::Printf(TEXT("Startup_%s"), *PlatformName);
6946   Объявляет — FString ConsoleVariablesPath = FPaths::EngineDir() + TEXT("Config/ConsoleVariables.ini");
6950   Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(StartupSectionName, *ConsoleVariablesPath, ECVF_SetByConsoleVariablesIni, true)
6951   Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(*StartupPlatformSectionName, *ConsoleVariablesPath, ECVF_SetByConsoleVariablesIni, true)
6953   Ветка препроцессора — #if !UE_BUILD_SHIPPING
6955     Объявляет — FString OverrideConsoleVariablesPath;
6956     Вызывает FParse::Value(FCommandLine::Get(), TEXT("-cvarsini="), OverrideConsoleVariablesPath)
6958     Если (!OverrideConsoleVariablesPath.IsEmpty())
6960       Вызывает ensureMsgf(FPaths::FileExists(OverrideConsoleVariablesPath), TEXT("-cvarsini's file %s doesn't exist"), *OverrideConsoleVariablesPath)
6961       Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(StartupSectionName, *OverrideConsoleVariablesPath, ECVF_SetByConsoleVariablesIni, true)
6962       Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(*StartupPlatformSectionName, *OverrideConsoleVariablesPath, ECVF_SetByConsoleVariablesIni, true)
6971 Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("ConsoleVariables"), *GEngineIni, ECVF_SetBySystemSettingsIni)
6973 Ветка препроцессора — #if WITH_EDITOR
6975   Вызывает UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("ConsoleVariables"), *GEditorIni, ECVF_SetBySystemSettingsIni)
6978 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1198972"></a>

## FConfigCacheIni::NormalizeConfigIniPath

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6981 · function

```
FString FConfigCacheIni::NormalizeConfigIniPath(const FString & NonNormalizedPath)
```

AST · строки 6981–6986

```
6985 Возвращает FPaths::CreateStandardFilename(FPaths::RemoveDuplicateSlashes(NonNormalizedPath))
```

<a id="sym-1198973"></a>

## operator <<

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 6988 · function

```
FArchive & operator <<(FArchive & Ar,FConfigFile & ConfigFile)
```

Границы Ctags · строки 6988–7014

```
6990 Объявляет — bool bDirty = ConfigFile.Dirty;
6991 Объявляет — bool bNoSave = ConfigFile.NoSave;
6992 Объявляет — bool bHasPlatformName = ConfigFile.bHasPlatformName;
6994 Операция — Ar << static_cast<FConfigFile::Super&>(ConfigFile)
6995 Операция — Ar << bDirty
6996 Операция — Ar << bNoSave
6997 Операция — Ar << bHasPlatformName
6999 Операция — Ar << ConfigFile.Name
7000 Операция — Ar << ConfigFile.PlatformName
7001 Операция — Ar << ConfigFile.PerObjectConfigArrayOfStructKeys
7003 Если (Ar.IsLoading())
7005   Записывает в ConfigFile.Dirty значение bDirty
7006   Записывает в ConfigFile.NoSave значение bNoSave
7007   Записывает в ConfigFile.bHasPlatformName значение bHasPlatformName
7008   Ветка препроцессора — #if UE_WITH_CONFIG_TRACKING
7009     Записывает в ConfigFile.LoadType значение UE::ConfigAccessTracking::ELoadType::Manual
7013 Возвращает Ar
```

<a id="sym-1198974"></a>

## FConfigFile::UpdateSections

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7016 · function

```
void FConfigFile::UpdateSections(const TCHAR * DiskFilename,const TCHAR * IniRootName,const TCHAR * OverridePlatform)
```

AST · строки 7016–7130

```
7020 Объявляет — FString DiskFile;
7021 Объявляет — FString NewFile;
7022 Объявляет — TStringBuilder<128> SectionText;
7023 Объявляет — TMap<FString, FString> SectionTexts;
7024 Объявляет — TArray<FString> SectionOrder;
7025 Объявляет — FString SectionName;
7027 Объявляет — auto AddSectionText = [this, &SectionTexts, &SectionOrder, &SectionName, &SectionText]() { if (SectionText.Len() == 0) { // No text in the section, not even a section header, e.g. because this is the prefix section and there was no prefix. // Skip the section - add it to SectionTexts or SectionOrder } else { if (Contains(SectionName)) { // Do not add the section to SectionTexts, so that Write will skip writing it at all if it is empty // But do add it to SectionOrder, so that Write will write it to the right location if it is non-empty } else { // Check for duplicate sections in the file-on-disk; handle these by combining them. This will modify the file, but will guarantee that we don't lose data FString* ExistingSectionText = SectionTexts.Find(SectionName); if (ExistingSectionText) { ExistingSectionText->Append(SectionText); } else { SectionTexts.Emplace(SectionName, SectionText); } } SectionOrder.Add(SectionName); } // Clear the name and text for the next section SectionName.Reset(); SectionText.Reset(); };
7063 Записывает в SectionName значение FString()
7064 Если (LoadConfigFileWrapper(DiskFilename, DiskFile))
7067   Объявляет — const TCHAR* Ptr = DiskFile.Len() > 0 ? *DiskFile : nullptr;
7068   Объявляет — bool bDone = Ptr ? false : true;
7069   Объявляет — bool bIsSkippingSection = true;
7070   Цикл с условием — while (!bDone)
7073     Объявляет — FString TheLine;
7074     Если (FParse::Line(&Ptr, TheLine, true) == false)
7076       Записывает в bDone значение true
7078     Иначе
7081       Вызывает TheLine.TrimEndInline()
7084       Если (TheLine.Len() > 3 && TheLine[0] == '[' && TheLine[TheLine.Len() - 1] == ']')
7087         Вызывает AddSectionText()
7090         Записывает в SectionName значение TheLine.Mid(1, TheLine.Len() - 2)
7093       Вызывает SectionText.Append(TheLine)
7094       Вызывает SectionText.Append(LINE_TERMINATOR)
7100 Вызывает AddSectionText()
7103 Если (IniRootName != nullptr)
7113   Объявляет — FConfigFile Combined;
7116   Объявляет — FConfigContext BaseContext = FConfigContext::ReadUpToBeforeFile(Combined, OverridePlatform, DiskFilename);
7117   Вызывает BaseContext.Load(IniRootName)
7120   Записывает в Branch->FinalCombinedLayers значение Combined
7121   Записывает в Branch->Hierarchy значение BaseContext.Branch->Hierarchy
7125   Записывает в Branch->IniPath значение TEXT("")
7129 Вызывает WriteInternal(DiskFilename, true, SectionTexts, SectionOrder, &DiskFile)
```

<a id="sym-1198975"></a>

## FConfigFile::UpdateSections::__anone46580501302

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7028 · function

```
FConfigFile::UpdateSections::__anone46580501302()
```

Лямбда AST · строки 7028–7061

```
7027 Захват лямбды — [this, &SectionTexts, &SectionOrder, &SectionName, &SectionText]
7029 Если (SectionText.Len() == 0)
7034 Иначе
7036   Если (Contains(SectionName))
7041   Иначе
7044     Объявляет — FString* ExistingSectionText = SectionTexts.Find(SectionName);
7045     Если (ExistingSectionText)
7047       Вызывает ExistingSectionText->Append(SectionText)
7049     Иначе
7051       Вызывает SectionTexts.Emplace(SectionName, SectionText)
7055   Вызывает SectionOrder.Add(SectionName)
7059 Вызывает SectionName.Reset()
7060 Вызывает SectionText.Reset()
```

<a id="sym-1198976"></a>

## FConfigFile::UpdateSinglePropertyInSection

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7135 · function

```
bool FConfigFile::UpdateSinglePropertyInSection(const TCHAR * DiskFilename,const TCHAR * PropertyName,const TCHAR * SectionName)
```

AST · строки 7135–7149

```
7137 Объявляет — TOptional<FString> PropertyValue;
7138 Если (const FConfigSection* LocalSection = this->FindSection(SectionName))
7140   Если (const FConfigValue* ConfigValue = LocalSection->Find(PropertyName))
7143     Записывает в PropertyValue значение ConfigValue->GetSavedValueForWriting()
7147 Объявляет — FSinglePropertyConfigHelper SinglePropertyConfigHelper(DiskFilename, SectionName, PropertyName, PropertyValue);
7148 Возвращает SinglePropertyConfigHelper.UpdateConfigFile()
```

<a id="sym-1198977"></a>

## FConfigCacheIni::AddPluginToAllBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7163 · function

```
void FConfigCacheIni::AddPluginToAllBranches(FName PluginName,FConfigModificationTracker * ModificationTracker)
```

Передаёт управление AddMultiplePluginsToAllBranches с аргументами {PluginName}, ModificationTracker. Сам вызов записан как отдельная инструкция.

AST · строки 7163–7166

```
7165 Вызывает AddMultiplePluginsToAllBranches({PluginName}, ModificationTracker)
```

<a id="sym-1198978"></a>

## FConfigCacheIni::RemoveTagFromAllBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7168 · function

```
void FConfigCacheIni::RemoveTagFromAllBranches(FName Tag,FConfigModificationTracker * ModificationTracker)
```

Передаёт управление RemoveMultipleTagsFromAllBranches с аргументами {Tag}, ModificationTracker. Сам вызов записан как отдельная инструкция.

AST · строки 7168–7171

```
7170 Вызывает RemoveMultipleTagsFromAllBranches({Tag}, ModificationTracker)
```

<a id="sym-1198979"></a>

## FConfigCacheIni::AddMultiplePluginsToAllBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7173 · function

```
void FConfigCacheIni::AddMultiplePluginsToAllBranches(const TArray<FName> & PluginNames,FConfigModificationTracker * ModificationTracker)
```

AST · строки 7173–7185

```
7175 Вызывает GConfig->AddPluginsToBranches(PluginNames, ModificationTracker)
7177 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
7178   Объявляет — FScopeLock Lock(&ConfigForPlatformLock);
7180   Перебор — for (auto Pair : ConfigForPlatform)
7182     Вызывает Pair.Value->PendingModificationPlugins.Append(PluginNames)
```

<a id="sym-1198980"></a>

## FConfigCacheIni::RemoveMultipleTagsFromAllBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7187 · function

```
void FConfigCacheIni::RemoveMultipleTagsFromAllBranches(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker)
```

AST · строки 7187–7198

```
7189 Вызывает GConfig->RemoveTagsFromBranches(Tags, ModificationTracker)
7191 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
7193   Перебор — for (auto Pair : ConfigForPlatform)
7195     Вызывает Pair.Value->RemoveTagsFromBranches(Tags, ModificationTracker)
```

<a id="sym-1198981"></a>

## FConfigCacheIni::AddPluginsToBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7200 · function

```
void FConfigCacheIni::AddPluginsToBranches(const TArray<FName> & PluginNames,FConfigModificationTracker * ModificationTracker)
```

AST · строки 7200–7320

```
7202 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
7205 Объявляет — TMap<FConfigBranch*, TArray<FDynamicLayerInfo>> AllDynamicLayers;
7207 Перебор — for (FName PluginName : PluginNames)
7210   Объявляет — FPluginInfo* PluginInfo = nullptr;
7212   Объявляет — UE::TScopeLock Lock(RegisteredPluginsLock);
7214   Записывает в PluginInfo значение RegisteredPlugins.FindRef(PluginName)
7215   Если (PluginInfo == nullptr)
7217     Вызывает UE_LOGF(LogConfig, Warning, "Attempting to load a dynamic plugin (%ls) that was not registered ahead of time!", *PluginName.ToString())
7218     Завершает вызов без значения
7222   Объявляет — FString PluginConfigDir = FPaths::Combine(PluginInfo->PluginDir, TEXT("Config"));
7223   Объявляет — FString PlatformNameStr(PlatformName.ToString());
7224   Объявляет — TSet<FString> SlowPluginConfigs;
7226   Объявляет — TSet<FString>* PluginConfigs = StagedPluginConfigCache.Find(PluginName);
7227   Объявляет — bool bNamesAreFullPaths = true;
7228   Если (PluginConfigs == nullptr)
7230     Записывает в bNamesAreFullPaths значение false
7231     Записывает в PluginConfigs значение &SlowPluginConfigs
7233     Объявляет — FString PlatformConfigDir = FPaths::Combine(PluginConfigDir, PlatformNameStr);
7234     Объявляет — TArray<FString> LocalConfigs;
7235     Вызывает IFileManager::Get().FindFiles(LocalConfigs, *PluginConfigDir, TEXT("ini"))
7236     Вызывает IFileManager::Get().FindFiles(LocalConfigs, *PlatformConfigDir, TEXT("ini"))
7240     Перебор — for (FString& ChildPluginDir : PluginInfo->ChildPluginDirs)
7242       Если (ChildPluginDir.Contains(*FString::Printf(TEXT("/%s/"), *PlatformNameStr)))
7244         Объявляет — FString PlatformExtConfigDir = FPaths::Combine(ChildPluginDir, TEXT("Config"));
7245         Вызывает IFileManager::Get().FindFiles(LocalConfigs, *PlatformExtConfigDir, TEXT("ini"))
7249     Записывает в SlowPluginConfigs значение TSet<FString>(LocalConfigs)
7253   Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(this, PlatformNameStr);
7254   Записывает в Context.bIsForPluginModification значение true
7255   Записывает в Context.PluginModificationPriority значение PluginInfo->Priority
7256   Записывает в Context.bIncludeTagNameInBranchName значение PluginInfo->bIncludePluginNameInBranchName
7257   Записывает в Context.ChangeTracker значение ModificationTracker
7260   Объявляет — FString StrippedPart = PluginInfo->bIncludePluginNameInBranchName ? PluginName.ToString() : FString();
7261   Объявляет — FName CurrentPlatform(FPlatformProperties::IniPlatformName());
7263   Объявляет — TSet<FName> LoadedBranches;
7264   Перебор — for (const FString& ConfigFilename : *PluginConfigs)
7267     Объявляет — FString DirName = FPaths::GetCleanFilename(FPaths::GetPath(ConfigFilename));
7268     Если (!DirName.IsEmpty() && DirName != TEXT("Config") && DirName != PlatformNameStr)
7270       Вызывает UE_LOGF(LogConfig, Verbose, "Skipping config file %ls in plugin dir %ls, since it's in a subdirectory.", *ConfigFilename, *PluginInfo->PluginDir)
7271       Переходит к следующей итерации — continue;
7273     Вызывает UE_LOGF(LogConfig, Verbose, "Found config file %ls in plugin dir %ls", *ConfigFilename, *PluginInfo->PluginDir)
7275     Объявляет — FName BranchName = *FPaths::GetBaseFilename(ConfigFilename).Replace(*StrippedPart, TEXT("")).Replace(*PlatformNameStr, TEXT(""));
7276     Если (LoadedBranches.Contains(BranchName))
7278       Переходит к следующей итерации — continue;
7280     Вызывает LoadedBranches.Add(BranchName)
7283     Если (ModificationTracker && ModificationTracker->bSkipLoadingAlreadyLoadedFiles)
7285       Объявляет — FString FullPath = bNamesAreFullPaths ? ConfigFilename : FPaths::Combine(PluginConfigDir, ConfigFilename);
7286       Если (ModificationTracker->LoadedFiles.Contains(FullPath))
7288         Вызывает UE_LOGF(LogConfig, Verbose, "Skipping already loaded file %ls", *FullPath)
7289         Переходит к следующей итерации — continue;
7294     Объявляет — FConfigBranch* Branch = FindBranch(BranchName, FString());
7295     Если (Branch == nullptr)
7299       Вызывает UE_CLOGF(PlatformName == CurrentPlatform, LogConfig, Verbose, "Found unknown .ini file %ls in plugindir %ls", *ConfigFilename, *PluginInfo->PluginDir)
7300       Переходит к следующей итерации — continue;
7303     Вызывает UE_LOGF(LogConfig, Verbose, "Modifying branch %ls with plugin ini %ls", *BranchName.ToString(), *ConfigFilename)
7305     Записывает в Context.ConfigFileTag значение PluginName
7308     Записывает в Context.HandleLayersFunction значение [&AllDynamicLayers, Branch](const TArray<FDynamicLayerInfo>& Layers) { AllDynamicLayers.FindOrAdd(Branch).Append(Layers); }
7312     Вызывает Context.Load(*BranchName.ToString())
7316 Перебор — for (TPair<FConfigBranch*, TArray<FDynamicLayerInfo>> Pair : AllDynamicLayers)
7318   Вызывает Pair.Key->AddDynamicLayersToHierarchy(Pair.Value, ModificationTracker)
```

<a id="sym-1198982"></a>

## FConfigCacheIni::AddPluginsToBranches::__anone46580501402

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7309 · function

```
FConfigCacheIni::AddPluginsToBranches::__anone46580501402(const TArray<FDynamicLayerInfo>& Layers)
```

Лямбда AST · строки 7309–7311

```
7308 Захват лямбды — [&AllDynamicLayers, Branch]
7310 Вызывает AllDynamicLayers.FindOrAdd(Branch).Append(Layers)
```

<a id="sym-1198983"></a>

## FConfigCacheIni::RemoveTagsFromBranches

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7322 · function

```
void FConfigCacheIni::RemoveTagsFromBranches(const TArray<FName> & Tags,FConfigModificationTracker * ModificationTracker)
```

AST · строки 7322–7332

```
7324 Цикл — for (uint8 KnownIndex = 0; KnownIndex < (uint8)EKnownIniFile::NumKnownFiles; KnownIndex++)
7326   Вызывает KnownFiles.Branches[KnownIndex].RemoveTagsFromHierarchy(Tags, ModificationTracker)
7328 Перебор — for (auto& Pair : OtherFiles)
7330   Вызывает Pair.Value->RemoveTagsFromHierarchy(Tags, ModificationTracker)
```

<a id="sym-1198984"></a>

## FConfigCacheIni::GetStagedPluginConfigCache

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7334 · function

```
const TSet<FString> * FConfigCacheIni::GetStagedPluginConfigCache(FName PluginName) const
```

Возвращает результат StagedPluginConfigCache.Find с аргументами PluginName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7334–7337

```
7336 Возвращает StagedPluginConfigCache.Find(PluginName)
```

<a id="sym-1198985"></a>

## FConfigCacheIni::GetStagedGlobalConfigCache

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7339 · function

```
const TSet<FString> * FConfigCacheIni::GetStagedGlobalConfigCache() const
```

AST · строки 7339–7342

```
7341 Возвращает StagedGlobalConfigCache
```

<a id="sym-1198986"></a>

## FConfigCacheIni::AsyncInitializeConfigForPlatforms

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7347 · function

```
void FConfigCacheIni::AsyncInitializeConfigForPlatforms()
```

AST · строки 7347–7377

```
7350 Вызывает FPaths::ProjectDir()
7351 Вызывает FPlatformMisc::GeneratedConfigDir()
7352 Вызывает FConfigContext::EnsureRequiredGlobalPathsHaveBeenInitialized()
7353 Вызывает FPlatformProcess::ApplicationSettingsDir()
7356 Объявляет — const TMap<FName, FDataDrivenPlatformInfo>& AllPlatformInfos = FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos();
7357 Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& Pair : AllPlatformInfos)
7359   Вызывает GetPlatformConfigFutures().Emplace(Pair.Key)
7360   Вызывает ConfigForPlatform.Add(Pair.Key, new FConfigCacheIni(EConfigCacheType::Temporary, Pair.Key, true /* bInGloballyRegistered */))
7363 Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& Pair : AllPlatformInfos)
7365   Объявляет — FName PlatformName = Pair.Key;
7366   Записывает в GetPlatformConfigFutures()[PlatformName] значение Async(EAsyncExecution::ThreadPool, [PlatformName] { double Start = FPlatformTime::Seconds(); FConfigCacheIni* NewConfig = ConfigForPlatform.FindChecked(PlatformName); FConfigContext Context = FConfigContext::ReadIntoConfigSystem(NewConfig, PlatformName.ToString()); InitializeKnownConfigFiles(Context); UE_LOGF(LogConfig, Display, "Loading %ls ini files took %.2f seconds", *PlatformName.ToString(), FPlatformTime::Seconds() - Start); })
```

<a id="sym-1198987"></a>

## FConfigCacheIni::AsyncInitializeConfigForPlatforms::__anone46580501502

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7367 · function

```
FConfigCacheIni::AsyncInitializeConfigForPlatforms::__anone46580501502
```

Лямбда AST · строки 7367–7375

```
7366 Захват лямбды — [PlatformName]
7368 Объявляет — double Start = FPlatformTime::Seconds();
7370 Объявляет — FConfigCacheIni* NewConfig = ConfigForPlatform.FindChecked(PlatformName);
7371 Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(NewConfig, PlatformName.ToString());
7372 Вызывает InitializeKnownConfigFiles(Context)
7374 Вызывает UE_LOGF(LogConfig, Display, "Loading %ls ini files took %.2f seconds", *PlatformName.ToString(), FPlatformTime::Seconds() - Start)
```

<a id="sym-1198988"></a>

## FConfigCacheIni::PreInitializePlatformPlugins

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7382 · function

```
void FConfigCacheIni::PreInitializePlatformPlugins()
```

AST · строки 7382–7433

```
7384 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
7385   Ветка препроцессора — #if WITH_EDITOR
7387     Объявляет — const TMap<FName, FDataDrivenPlatformInfo>& AllPlatformInfos = FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos();
7389     Объявляет — TArray<FName> PlatformNames;
7390     Объявляет — TArray<FDataDrivenPlatformInfo> PlatformInfos;
7391     Вызывает AllPlatformInfos.GetKeys(PlatformNames)
7393     Перебор — for (FName PlatformName : PlatformNames)
7395       Если (PlatformName != NAME_None)
7399         Если (auto* PlatformCache = GetPlatformConfigFutures().Find(PlatformName))
7401           Вызывает PlatformCache->Get()
7406     Вызывает ParallelFor(PlatformNames.Num(), [PlatformNames, AllPlatformInfos](int32 Index) { FName PlatfName = PlatformNames[Index]; // if we have the editor and we are using -game // only need to instantiate the current platform if (IsRunningGame()) { if (PlatfName != FPlatformProperties::IniPlatformName()) { return; } } const FDataDrivenPlatformInfo* Info = AllPlatformInfos.Find(PlatfName); if (Info->bEnabledForUse) { // Calling ForPlatform will invoke AddPluginToBranches on any pending // plugins found for this platform's config. We do this beforehand on // worker threads to speed up platform initialization. FConfigCacheIni::ForPlatform(PlatfName); } }, /*bForceSingleThread*/ false)
```

<a id="sym-1198989"></a>

## FConfigCacheIni::PreInitializePlatformPlugins::__anone46580501602

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7407 · function

```
FConfigCacheIni::PreInitializePlatformPlugins::__anone46580501602(int32 Index)
```

Лямбда AST · строки 7407–7429

```
7406 Захват лямбды — [PlatformNames, AllPlatformInfos]
7408 Объявляет — FName PlatfName = PlatformNames[Index];
7412 Если (IsRunningGame())
7414   Если (PlatfName != FPlatformProperties::IniPlatformName())
7416     Завершает вызов без значения
7420 Объявляет — const FDataDrivenPlatformInfo* Info = AllPlatformInfos.Find(PlatfName);
7422 Если (Info->bEnabledForUse)
7427   Вызывает FConfigCacheIni::ForPlatform(PlatfName)
```

<a id="sym-1198990"></a>

## FConfigCacheIni::ForPlatform

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7435 · function

```
FConfigCacheIni * FConfigCacheIni::ForPlatform(FName PlatformName)
```

AST · строки 7435–7494

```
7437 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FConfigCacheIni::ForPlatform)
7439 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
7440   Вызывает check(GConfig != nullptr && GConfig->bIsReadyForUse)
7443   Если (PlatformName == NAME_None)
7445     Возвращает GConfig
7448   Ветка препроцессора — #if WITH_EDITOR
7451     Если (auto* PlatformCache = GetPlatformConfigFutures().Find(PlatformName))
7453       Вызывает PlatformCache->Get()
7455     Иначе
7457       Возвращает GConfig
7462   Объявляет — FConfigCacheIni* PlatformConfig = nullptr;
7463   Объявляет — TArray<FName> PendingModificationPlugins;
7466   Объявляет — FScopeLock Lock(&ConfigForPlatformLock);
7468   Записывает в PlatformConfig значение ConfigForPlatform.FindRef(PlatformName)
7471   Если (PlatformConfig == nullptr)
7473     Объявляет — double Start = FPlatformTime::Seconds();
7475     Записывает в PlatformConfig значение ConfigForPlatform.Add(PlatformName, new FConfigCacheIni(EConfigCacheType::Temporary, PlatformName, true /* bInGloballyRegistered */))
7476     Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(PlatformConfig, PlatformName.ToString());
7477     Вызывает InitializeKnownConfigFiles(Context)
7479     Вызывает UE_LOGF(LogConfig, Display, "Read in platform %ls ini files took %.2f seconds", *PlatformName.ToString(), FPlatformTime::Seconds() - Start)
7482   Записывает в PendingModificationPlugins значение MoveTemp(PlatformConfig->PendingModificationPlugins)
7483   Вызывает PlatformConfig->PendingModificationPlugins.Empty()
7486   Вызывает PlatformConfig->AddPluginsToBranches(PendingModificationPlugins, nullptr)
7488   Возвращает PlatformConfig
7490   Ветка препроцессора — #else
7491     Вызывает UE_LOGF(LogConfig, Error, "FConfigCacheIni::ForPlatform cannot be called when not in a developer tool")
7492     Возвращает nullptr
```

<a id="sym-1198991"></a>

## FConfigCacheIni::ClearOtherPlatformConfigs

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7496 · function

```
void FConfigCacheIni::ClearOtherPlatformConfigs()
```

AST · строки 7496–7503

```
7498 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
7500   Объявляет — FScopeLock Lock(&ConfigForPlatformLock);
7501   Вызывает ConfigForPlatform.Empty()
```

<a id="sym-1198992"></a>

## FConfigCacheIni::RegisterPlugin

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7505 · function

```
void FConfigCacheIni::RegisterPlugin(FName PluginName,const FString & PluginDir,const TArray<FString> & ChildPluginDirs,DynamicLayerPriority Priority,bool bIncludePluginNameInBranchName)
```

AST · строки 7505–7516

```
7507 Объявляет — FPluginInfo* Info = new FPluginInfo();
7509 Записывает в Info->PluginDir значение PluginDir
7510 Записывает в Info->ChildPluginDirs значение ChildPluginDirs
7511 Записывает в Info->Priority значение Priority
7512 Записывает в Info->bIncludePluginNameInBranchName значение bIncludePluginNameInBranchName
7514 Объявляет — UE::TScopeLock Lock(RegisteredPluginsLock);
7515 Вызывает RegisteredPlugins.Add(PluginName, Info)
```

<a id="sym-1198993"></a>

## FIniExec::Exec_Dev

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7527 · function

```
bool FIniExec::Exec_Dev(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 7527–8110

```
7529 Если (!FParse::Command(&Cmd, TEXT("CONFIG")))
7531   Возвращает false
7534 Если (FParse::Command(&Cmd, TEXT("AddDyn")))
7536   Объявляет — TCHAR BranchName[256];
7537   Объявляет — TCHAR Filename[1024];
7538   Объявляет — FConfigModificationTracker ChangeTracker;
7540   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true) && FParse::Token(Cmd, Filename, UE_ARRAY_COUNT(Filename), true))
7543     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(NAME_None, BranchName);
7545     Если (Branch != nullptr)
7547       Вызывает Branch->AddDynamicLayerToHierarchy(Filename, &ChangeTracker)
7548       Вызывает Ar.Logf(TEXT("Modified sections:"))
7549       Перебор — for (auto Pair : ChangeTracker.ModifiedSectionsPerBranch)
7551         Вызывает Ar.Logf(TEXT("  %s"), *Pair.Key.ToString())
7552         Перебор — for (const FString& Section : Pair.Value)
7554           Вызывает Ar.Logf(TEXT("    %s"), *Section)
7559   Возвращает true
7562 Если (FParse::Command(&Cmd, TEXT("RemoveDyn")))
7564   Объявляет — TCHAR BranchName[256];
7565   Объявляет — TCHAR Filename[1024];
7566   Объявляет — FConfigModificationTracker ChangeTracker;
7568   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true) && FParse::Token(Cmd, Filename, UE_ARRAY_COUNT(Filename), true))
7571     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(NAME_None, BranchName);
7573     Если (Branch != nullptr)
7575       Вызывает Branch->RemoveDynamicLayerFromHierarchy(Filename, &ChangeTracker)
7576       Вызывает Ar.Logf(TEXT("Modified sections:"))
7577       Перебор — for (auto Pair : ChangeTracker.ModifiedSectionsPerBranch)
7579         Вызывает Ar.Logf(TEXT("  %s"), *Pair.Key.ToString())
7580         Перебор — for (const FString& Section : Pair.Value)
7582           Вызывает Ar.Logf(TEXT("    %s"), *Section)
7588   Возвращает true
7591 Если (FParse::Command(&Cmd, TEXT("AddTrackedDyn")))
7593   Объявляет — TCHAR BranchName[256];
7594   Объявляет — TCHAR Filename[1024];
7596   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true) && FParse::Token(Cmd, Filename, UE_ARRAY_COUNT(Filename), true))
7599     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(NAME_None, BranchName);
7600     Вызывает UE::DynamicConfig::PerformDynamicConfig("TrackedDyn", [Branch, Filename](FConfigModificationTracker* ChangeTracker) { // set which sections to track for cvars, with their priority ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority = (int)ECVF_SetByPluginLowPriority; ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority = (int)ECVF_SetByPluginHighPriority; FDynamicLayerInfo Info { Filename, "TrackedDyn", (uint16)DynamicLayerPriority::Unknown }; Branch->AddDynamicLayersToHierarchy({ Info }, ChangeTracker); })
7612 Если (FParse::Command(&Cmd, TEXT("RemoveTrackedDyn")))
7614   Вызывает UE::DynamicConfig::PerformDynamicConfig("TrackedDyn", [](FConfigModificationTracker* ChangeTracker) { FConfigCacheIni::RemoveTagFromAllBranches("TrackedDyn", ChangeTracker); IConsoleManager::Get().UnsetAllConsoleVariablesWithTag("TrackedDyn"); })
7621 Если (FParse::Command(&Cmd, TEXT("Diff")))
7623   Объявляет — TCHAR BranchName[256];
7624   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true))
7626     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(BranchName, BranchName);
7628     Если (Branch != nullptr)
7630       Объявляет — FConfigCommandStream Diff = CalculateDiff(Branch->FinalCombinedLayers, Branch->InMemoryFile);
7631       Объявляет — FString Output;
7632       Вызывает BuildOutputString(Output, Diff)
7633       Вызывает Ar.Logf(TEXT("Disk -> InMemory Diff of %s:\n%s"), BranchName, *Output)
7636   Возвращает true
7639 Если (FParse::Command(&Cmd, TEXT("Flush")))
7641   Объявляет — TCHAR BranchName[256];
7642   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true))
7644     Вызывает GConfig->Flush(false, BranchName)
7646   Иначе
7648     Вызывает GConfig->Flush(false)
7652 Если (FParse::Command(&Cmd, TEXT("Unload")))
7654   Объявляет — TCHAR BranchName[256];
7655   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true))
7657     Вызывает GConfig->SafeUnloadBranch(BranchName)
7661 Если (FParse::Command(&Cmd, TEXT("UnloadAll")))
7663   Перебор — for (const FString& Filename : GConfig->GetFilenames())
7665     Вызывает GConfig->SafeUnloadBranch(*Filename)
7669 Если (FParse::Command(&Cmd, TEXT("AddHotFix")))
7671   Объявляет — TCHAR FileName[256];
7672   Если (FParse::Token(Cmd, FileName, UE_ARRAY_COUNT(FileName), true))
7674     Объявляет — FString FilenameBase = FPaths::GetBaseFilename(FileName);
7675     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(*FilenameBase, FilenameBase);
7677     Если (Branch != nullptr)
7679       Объявляет — FString Contents;
7680       Если (FFileHelper::LoadFileToString(Contents, FileName))
7682         Вызывает UE::DynamicConfig::PerformDynamicConfig("HotfixTest", [Branch, &FileName, &Contents](FConfigModificationTracker* ChangeTracker) { Branch->AddDynamicLayerStringToHierarchy(FileName, Contents, "HotfixTest", DynamicLayerPriority::Hotfix, ChangeTracker); })
7691 Если (FParse::Command(&Cmd, TEXT("RemoveHotFixes")))
7693   Вызывает UE::DynamicConfig::PerformDynamicConfig("HotfixTest", [](FConfigModificationTracker* ChangeTracker) { FConfigCacheIni::RemoveTagFromAllBranches("HotfixTest", ChangeTracker); })
7699 Если (FParse::Command(&Cmd, TEXT("RemoveSection")))
7701   Объявляет — TCHAR BranchName[256];
7702   Объявляет — TCHAR Section[256];
7704   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true) && FParse::Token(Cmd, Section, UE_ARRAY_COUNT(Section), true))
7707     Объявляет — bool bRemovedSomething = GConfig->RemoveSectionFromBranch(Section, BranchName);
7708     Если (bRemovedSomething)
7710       Вызывает Ar.Logf(TEXT("Successfully removed '%s' from layer(s) in %s"), Section, BranchName)
7712     Иначе
7714       Вызывает Ar.Logf(TEXT("Nothing was removed from %s (either branch wasn't found or the section '%s' wasn't)"), BranchName, Section)
7717   Иначе
7719     Вызывает Ar.Logf(TEXT("Usage: config RemoveSection <BranchName> <Section>"))
7723 Если (FParse::Command(&Cmd, TEXT("Timing")))
7725   Вызывает Ar.Logf(TEXT("INITIME : PrepareForLoad: %fms, PreformLoad: %fms, Shrink: %fms"), GPrepareForLoadTime * 1000.0, GPerformLoadTime * 1000.0, GConfigShrinkTime * 1000.0)
7728 Если (FParse::Command(&Cmd, TEXT("Shrink")))
7730   Объявляет — TCHAR BranchName[256];
7731   Если (FParse::Token(Cmd, BranchName, UE_ARRAY_COUNT(BranchName), true))
7733     Объявляет — FConfigBranch* Branch = GConfig->FindBranch(BranchName, BranchName);
7734     Если (Branch)
7736       Вызывает Branch->Shrink()
7741 Если (FParse::Command(&Cmd, TEXT("MemUsage")))
7744   Объявляет — bool bUseDetailed = FParse::Param(Cmd, TEXT("detailed"));
7745   Объявляет — FString CSVFilename;
7746   Объявляет — bool bWriteToCSV = FParse::Value(Cmd, TEXT("-csv="), CSVFilename);
7747   Записывает в bWriteToCSV значение bWriteToCSV || FParse::Param(Cmd, TEXT("csv"))
7748   Объявляет — int CutoffKB = 10;
7749   Вызывает FParse::Value(Cmd, TEXT("Cutoff="), CutoffKB)
7752   Объявляет — FArchive* CSV = nullptr;
7753   Если (bWriteToCSV)
7755     Если (CSVFilename.IsEmpty())
7757       Записывает в CSVFilename значение FPaths::Combine(FPaths::ProjectLogDir(), TEXT("ConfigMemUsage.csv"))
7759     Записывает в CSV значение IFileManager::Get().CreateFileWriter(*CSVFilename, FILEWRITE_AllowRead)
7760     Если (CSV == nullptr)
7762       Вызывает Ar.Logf(TEXT("Unable to create CSV file for writing: '%s'"), *CSVFilename)
7763       Возвращает true
7766     Вызывает Ar.Logf(TEXT("Dumping to CSV file: '%s'"), *CSVFilename)
7770   Объявляет — uint64 Total = 0;
7771   Объявляет — int NumSkipped = 0;
7772   Объявляет — uint64 SkippedTotal = 0;
7773   Объявляет — int Unloaded = 0;
7774   Объявляет — uint64 UnloadedTotal = 0;
7775   Объявляет — int SingleSection = 0;
7776   Объявляет — uint64 SingleSectionTotal = 0;
7777   Объявляет — int NoSection = 0;
7778   Объявляет — uint64 NoSectionTotal = 0;
7780   Объявляет — uint64 SlackTotal = 0;
7781   Перебор — for (const FString& Filename : GConfig->GetFilenames())
7783     Объявляет — FConfigBranch* Branch = GConfig->FindBranchWithNoReload(*Filename, Filename);
7785     Объявляет — FDetailedConfigMemUsage MemAr(Branch, bUseDetailed);
7787     Объявляет — uint64 Mem = MemAr.GetMax();
7788     Обновляет Total операцией += с Mem
7789     Обновляет SlackTotal операцией += с MemAr.GetMax() - MemAr.GetNum()
7791     Если (Branch->bIsSafeUnloaded)
7793       Операция — Unloaded++
7794       Обновляет UnloadedTotal операцией += с Mem
7796     Иначе
7796       Если (Branch->InMemoryFile.Num() == 1)
7798         Операция — SingleSection++
7799         Обновляет SingleSectionTotal операцией += с Mem
7801       Иначе
7801         Если (Branch->InMemoryFile.Num() == 0)
7803           Операция — NoSection++
7804           Обновляет NoSectionTotal операцией += с Mem
7808     Если (Mem < CutoffKB * 1024)
7810       Операция — NumSkipped++
7811       Обновляет SkippedTotal операцией += с Mem
7813     Иначе
7815       Объявляет — FArchiveCountConfigMem SectionMem;
7816       Объявляет — FArchiveCountConfigMem ValueMem;
7821       Если (bWriteToCSV)
7823         Вызывает CSV->Logf(TEXT("%0.2fmb,%0.2fmb,%s"), (double)MemAr.GetNum() / 1024.0 / 1024.0, (double)MemAr.GetMax() / 1024.0 / 1024.0, *Filename)
7825       Иначе
7827         Вызывает Ar.Logf(TEXT("[%0.2fmb / %0.2fmb] - %s"), (double)MemAr.GetNum() / 1024.0 / 1024.0, (double)MemAr.GetMax() / 1024.0 / 1024.0, *Filename)
7829       Объявляет — bool bPrintedHeader = false;
7830       Перебор — for (auto& Pair : MemAr.PerLayerInfo)
7832         Если (Pair.Value.GetMax() >= CutoffKB * 1024)
7834           Если (bWriteToCSV)
7836             Если (!bPrintedHeader)
7838               Вызывает CSV->Logf(TEXT(",Large layers:"))
7840             Вызывает CSV->Logf(TEXT(",,%0.2fmb,%0.2fmb,%s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7842           Иначе
7844             Если (!bPrintedHeader)
7846               Вызывает Ar.Logf(TEXT("  Large layers:"))
7848             Вызывает Ar.Logf(TEXT("    [%0.2fmb / %0.2fmb] - %s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7850           Записывает в bPrintedHeader значение true
7853       Записывает в bPrintedHeader значение false
7854       Перебор — for (auto& Pair : MemAr.PerSectionInfo)
7856         Если (Pair.Value.GetMax() >= CutoffKB * 1024)
7858           Если (bWriteToCSV)
7860             Если (!bPrintedHeader)
7862               Вызывает CSV->Logf(TEXT(",Large sections (across all layers):"))
7864             Вызывает CSV->Logf(TEXT(",,%0.2fmb,%0.2fmb,%s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7866           Иначе
7868             Если (!bPrintedHeader)
7870               Вызывает Ar.Logf(TEXT("  Large sections (across all layers):"))
7872             Вызывает Ar.Logf(TEXT("    [%0.2fmb / %0.2fmb] - %s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7874           Записывает в bPrintedHeader значение true
7877       Записывает в bPrintedHeader значение false
7878       Перебор — for (auto& Pair : MemAr.PerSectionValueInfo )
7880         Если (Pair.Value.GetMax() >= CutoffKB * 1024)
7882           Если (bWriteToCSV)
7884             Если (!bPrintedHeader)
7886               Вызывает CSV->Logf(TEXT(",Large sections (by values):"))
7888             Вызывает CSV->Logf(TEXT(",,%0.2fmb,%0.2fmb,%s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7890           Иначе
7892             Если (!bPrintedHeader)
7894               Вызывает Ar.Logf(TEXT("  Large sections (by values):"))
7896             Вызывает Ar.Logf(TEXT("    [%0.2fmb / %0.2fmb] - %s"), (double)Pair.Value.GetNum() / 1024.0 / 1024.0, (double)Pair.Value.GetMax() / 1024.0 / 1024.0, *Pair.Key)
7898           Записывает в bPrintedHeader значение true
7904   Если (bWriteToCSV)
7906     Вызывает CSV->Logf(TEXT(""))
7907     Вызывает CSV->Logf(TEXT("%0.2fmb,%d All Configs"), (double)Total / 1024.0 / 1024.0, GConfig->GetFilenames().Num())
7908     Вызывает CSV->Logf(TEXT("%0.2fmb,%d Tiny Configs (not displayed above)"), (double)SkippedTotal / 1024.0 / 1024.0, NumSkipped)
7909     Вызывает CSV->Logf(TEXT("%0.2fmb,%d Single Section Configs"), (double)SingleSectionTotal / 1024.0 / 1024.0, SingleSection)
7910     Вызывает CSV->Logf(TEXT("%0.2fmb,%d ZeroSection Configs"), (double)NoSectionTotal / 1024.0 / 1024.0, NoSection)
7911     Вызывает CSV->Logf(TEXT("%0.2fmb,Total Slack (wasted memory)"), (double)SlackTotal / 1024.0 / 1024.0)
7912     Вызывает CSV->Logf(TEXT(""))
7913     Если (!bUseDetailed)
7915       Вызывает CSV->Logf(TEXT("To get more detailed information, use \"config memusage -detailed\""))
7917     Если (CutoffKB == 10)
7919       Вызывает CSV->Logf(TEXT("To change the cutoff, in KB, for small files/layers/sections, use \"config memusage -cutoff=<value>\""))
7921     Ветка препроцессора — #if WITH_EDITOR
7922       Вызывает CSV->Logf(TEXT("(Note: Editor builds store more layer state, so the memory usage will be higher than in a client build)"))
7925   Иначе
7927     Вызывает Ar.Logf(TEXT(""))
7928     Вызывает Ar.Logf(TEXT("[%0.2fmb] - %d All Configs"), (double)Total / 1024.0 / 1024.0, GConfig->GetFilenames().Num())
7929     Вызывает Ar.Logf(TEXT("[%0.2fmb] - %d SafeUnloaded Configs"), (double)UnloadedTotal / 1024.0 / 1024.0, Unloaded)
7930     Вызывает Ar.Logf(TEXT("[%0.2fmb] - %d Tiny Configs (not displayed above)"), (double)SkippedTotal / 1024.0 / 1024.0, NumSkipped)
7931     Вызывает Ar.Logf(TEXT("[%0.2fmb] - %d Single Section Configs"), (double)SingleSectionTotal / 1024.0 / 1024.0, SingleSection)
7932     Вызывает Ar.Logf(TEXT("[%0.2fmb] - %d ZeroSection Configs"), (double)NoSectionTotal / 1024.0 / 1024.0, NoSection)
7933     Вызывает Ar.Logf(TEXT("[%0.2fmb] - Total Slack (wasted memory)"), (double)SlackTotal / 1024.0 / 1024.0)
7934     Вызывает Ar.Logf(TEXT(""))
7935     Если (!bUseDetailed)
7937       Вызывает Ar.Logf(TEXT("To get more detailed information, use \"config memusage -detailed\""))
7939     Если (CutoffKB == 10)
7941       Вызывает Ar.Logf(TEXT("To change the cutoff, in KB, for small files/layers/sections, use \"config memusage -cutoff=<value>\""))
7943     Вызывает Ar.Logf(TEXT("To save to .csv, use \"config memusage -csv or -csv=<filepath>\""))
7944     Ветка препроцессора — #if WITH_EDITOR
7945       Вызывает Ar.Logf(TEXT("(Note: Editor builds store more layer state, so the memory usage will be higher than in a client build)"))
7948   Операция — delete CSV
7951 Если (FParse::Command(&Cmd, TEXT("Lint")))
7953   Объявляет — FString BranchName;
7955   Если (!FParse::Token(Cmd, BranchName, true))
7957     Вызывает Ar.Logf(TEXT("Usage: config lint <branch> [platform] [-SameAsPrevious] [-MissingBase] [-ArrayDuplicate]\nIf no - options are specified, all issues will be shown"))
7959   Иначе
7961     Объявляет — FString PlatformNameString;
7962     Объявляет — FName PlatformName = FPlatformProperties::IniPlatformName();
7963     Если (FParse::Token(Cmd, PlatformNameString, true))
7965       Если (!PlatformNameString.StartsWith("-"))
7967         Записывает в PlatformName значение *PlatformNameString
7970     Объявляет — bool bShowSameAsPrevious = FParse::Param(Cmd, TEXT("-SameAsPrevious"));
7971     Объявляет — bool bShowMissingDefault = FParse::Param(Cmd, TEXT("-MissingBase"));
7972     Объявляет — bool bShowArrayDuplicates = FParse::Param(Cmd, TEXT("-ArrayDuplicate"));
7974     Если (!bShowSameAsPrevious && !bShowMissingDefault && !bShowArrayDuplicates)
7976       Записывает в bShowSameAsPrevious значение bShowMissingDefault = bShowArrayDuplicates = true
7980     Объявляет — FConfigCacheIni ConfigSystem(EConfigCacheType::Temporary, PlatformName);
7981     Объявляет — FConfigContext Context = FConfigContext::ReadIntoConfigSystem(&ConfigSystem, PlatformNameString);
7982     Вызывает Context.Load(*BranchName)
7984     Объявляет — FConfigBranch* Branch = ConfigSystem.FindBranch(*BranchName, BranchName);
7985     Если (!Branch)
7987       Вызывает Ar.Logf(TEXT("Unknown branch %s"), *BranchName)
7988       Возвращает true
7991     Объявляет — auto LogHeaders = [&Ar]( bool& bShownFileHeader, bool& bShownSectionHeader, const FString& Filename, const FString& SectionName) { bool bIsFirstSection = false; if (!bShownFileHeader) { Ar.Logf(TEXT("-------------------------------------------------------------")); Ar.Logf(TEXT("%s:"), *Filename); bShownFileHeader = true; bIsFirstSection = true; } if (!bShownSectionHeader) { if (!bIsFirstSection) { Ar.Logf(TEXT("  ")); } Ar.Logf(TEXT("  [%s]"), *SectionName); bShownSectionHeader = true; } };
8012     Объявляет — FConfigFile BaseLayer;
8013     Объявляет — FConfigFile PreviousLayer;
8015     Объявляет — bool bTrueBaseFound = false;
8016     Объявляет — bool bBranchBaseFound = false;
8017     Перебор — for (const TPair<int32, FUtf8String>& Pair : Branch->Hierarchy)
8019       Объявляет — const FString Value = FString(Pair.Value);
8021       Если (!bTrueBaseFound)
8024         Вызывает Branch->MergeStaticLayersUpToAndIncluding(Value, PreviousLayer)
8025         Записывает в bTrueBaseFound значение true
8026         Переходит к следующей итерации — continue;
8029       Объявляет — FConfigFile CurrentCombinedLayer;
8030       Вызывает Branch->MergeStaticLayersUpToAndIncluding(Value, CurrentCombinedLayer)
8031       Если (!bBranchBaseFound)
8033         Записывает в BaseLayer значение CurrentCombinedLayer
8034         Записывает в PreviousLayer значение CurrentCombinedLayer
8037         Записывает в bBranchBaseFound значение true
8038         Переходит к следующей итерации — continue;
8042       Объявляет — const FConfigCommandStream* CurrentLayer = Branch->GetStaticLayer(Value);
8043       Если (CurrentLayer == nullptr)
8046         Переходит к следующей итерации — continue;
8049       Объявляет — bool bShownFileHeader = false;
8051       Перебор — for (const TPair<FString, FConfigCommandStreamSection>& SectionPair : *CurrentLayer)
8053         Объявляет — bool bShownSectionHeader = false;
8054         Объявляет — TMap<FString, uint8> AddRemoveValues;
8055         Объявляет — const FConfigSection* PreviousSection = PreviousLayer.FindSection(SectionPair.Key);
8057         Перебор — for (const TPair<FName, FConfigValue>& ValuePair : SectionPair.Value)
8059           Если (ValuePair.Value.ValueType == FConfigValue::EValueType::Set)
8061             Объявляет — const FConfigValue* PreviousValue = PreviousSection ? PreviousSection->Find(ValuePair.Key) : nullptr;
8062             Если (PreviousValue == nullptr)
8064               Если (bShowMissingDefault)
8066                 Вызывает LogHeaders(bShownFileHeader, bShownSectionHeader, Value, SectionPair.Key)
8067                 Вызывает Ar.Logf(TEXT("  %s -- No Default in Base"), *ValuePair.Key.ToString())
8070             Иначе
8070               Если (PreviousValue->GetSavedValueForWriting() == ValuePair.Value.GetSavedValueForWriting())
8072                 Если (bShowSameAsPrevious)
8074                   Вызывает LogHeaders(bShownFileHeader, bShownSectionHeader, Value, SectionPair.Key)
8075                   Вызывает Ar.Logf(TEXT("  %s -- Identical To Previous"), *ValuePair.Key.ToString())
8079           Иначе
8079             Если (ValuePair.Value.ValueType == FConfigValue::EValueType::ArrayAddUnique)
8081               Объявляет — uint8& Flags = AddRemoveValues.FindOrAdd(ValuePair.Value.GetSavedValueForWriting());
8082               Обновляет Flags операцией |= с 1
8084             Иначе
8084               Если (ValuePair.Value.ValueType == FConfigValue::EValueType::Remove)
8086                 Объявляет — uint8& Flags = AddRemoveValues.FindOrAdd(ValuePair.Value.GetSavedValueForWriting());
8087                 Обновляет Flags операцией |= с 2
8091         Если (bShowArrayDuplicates)
8093           Перебор — for (const TPair<FString, uint8>& AddRemovePair : AddRemoveValues)
8095             Если (AddRemovePair.Value == 3)
8097               Вызывает LogHeaders(bShownFileHeader, bShownSectionHeader, Value, SectionPair.Key)
8098               Вызывает Ar.Logf(TEXT("  %s -- Has Add and Remove"), *AddRemovePair.Key)
8102       Операция — ;
8104       Записывает в PreviousLayer значение CurrentCombinedLayer
8109 Возвращает true
```

<a id="sym-1198994"></a>

## FIniExec::Exec_Dev::__anone46580501702

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7601 · function

```
FIniExec::Exec_Dev::__anone46580501702(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 7601–7608

```
7600 Захват лямбды — [Branch, Filename]
7603 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_LowPriority")).CVarPriority значение (int)ECVF_SetByPluginLowPriority
7604 Записывает в ChangeTracker->CVars.Add(TEXT("PluginCVars_HighPriority")).CVarPriority значение (int)ECVF_SetByPluginHighPriority
7606 Объявляет — FDynamicLayerInfo Info { Filename, "TrackedDyn", (uint16)DynamicLayerPriority::Unknown };
7607 Вызывает Branch->AddDynamicLayersToHierarchy({ Info }, ChangeTracker)
```

<a id="sym-1198995"></a>

## FIniExec::Exec_Dev::__anone46580501802

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7615 · function

```
FIniExec::Exec_Dev::__anone46580501802(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 7615–7618

```
7614 Захват лямбды — []
7616 Вызывает FConfigCacheIni::RemoveTagFromAllBranches("TrackedDyn", ChangeTracker)
7617 Вызывает IConsoleManager::Get().UnsetAllConsoleVariablesWithTag("TrackedDyn")
```

<a id="sym-1198996"></a>

## FIniExec::Exec_Dev::__anone46580501902

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7683 · function

```
FIniExec::Exec_Dev::__anone46580501902(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 7683–7685

```
7682 Захват лямбды — [Branch, &FileName, &Contents]
7684 Вызывает Branch->AddDynamicLayerStringToHierarchy(FileName, Contents, "HotfixTest", DynamicLayerPriority::Hotfix, ChangeTracker)
```

<a id="sym-1198997"></a>

## FIniExec::Exec_Dev::__anone46580501a02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7694 · function

```
FIniExec::Exec_Dev::__anone46580501a02(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 7694–7696

```
7693 Захват лямбды — []
7695 Вызывает FConfigCacheIni::RemoveTagFromAllBranches("HotfixTest", ChangeTracker)
```

<a id="sym-1198998"></a>

## FIniExec::Exec_Dev::__anone46580501b02

Source/Runtime/Core/Private/Misc/ConfigCacheIni.cpp, строка 7992 · function

```
FIniExec::Exec_Dev::__anone46580501b02( bool& bShownFileHeader, bool& bShownSectionHeader, const FString& Filename, const FString& SectionName)
```

Лямбда AST · строки 7992–8010

```
7991 Захват лямбды — [&Ar]
7993 Объявляет — bool bIsFirstSection = false;
7994 Если (!bShownFileHeader)
7996   Вызывает Ar.Logf(TEXT("-------------------------------------------------------------"))
7997   Вызывает Ar.Logf(TEXT("%s:"), *Filename)
7998   Записывает в bShownFileHeader значение true
7999   Записывает в bIsFirstSection значение true
8001 Если (!bShownSectionHeader)
8003   Если (!bIsFirstSection)
8005     Вызывает Ar.Logf(TEXT("  "))
8007   Вызывает Ar.Logf(TEXT("  [%s]"), *SectionName)
8008   Записывает в bShownSectionHeader значение true
```

<a id="sym-1198999"></a>

## __anon26b75aa10111::UE_ARRAY_COUNT

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 57 · prototype

```
static_assert (<(1<<NumStaticLayerBits),"Need more NumStaticLayerBits") __anon26b75aa10111::UE_ARRAY_COUNT(GConfigLayers)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1199000"></a>

## __anon26b75aa10111::UE_ARRAY_COUNT

Source/Runtime/Core/Private/Misc/ConfigContext.cpp, строка 58 · prototype

```
static_assert (<(1<<NumExpansionBits),"Need more NumExpansionBits") __anon26b75aa10111::UE_ARRAY_COUNT(GConfigExpansions)
```

[Одноимённые определения макроса](macros.md#macro-1896)

