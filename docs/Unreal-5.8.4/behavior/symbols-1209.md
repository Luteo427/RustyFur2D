# Записи 1208001–1209000

[По модулям](README.md) · [Предыдущий том](symbols-1208.md) · [Следующий том](symbols-1210.md)

<a id="sym-1208001"></a>

## FConstBitReference::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 273 · function

```
UE_FORCEINLINE_HINT FConstBitReference::operator bool() const
```

Границы Ctags · строки 273–276

```
275 Возвращает (Data & Mask) != 0
```

<a id="sym-1208002"></a>

## FConstBitReference::AtomicGet

Source/Runtime/Core/Public/Containers/BitArray.h, строка 278 · function

```
UE_FORCEINLINE_HINT bool FConstBitReference::AtomicGet() const
```

AST · строки 278–282

```
280 Объявляет — const uint32 Current = static_cast<uint32>(FPlatformAtomics::AtomicRead_Relaxed((const volatile int32*)&Data));
281 Возвращает (Current & Mask) != 0
```

<a id="sym-1208003"></a>

## FRelativeBitReference::FRelativeBitReference

Source/Runtime/Core/Public/Containers/BitArray.h, строка 294 · function

```
UE_FORCEINLINE_HINT FRelativeBitReference::FRelativeBitReference(int32 BitIndex)
```

Границы Ctags · строки 294–298

```
297 Пустое тело функции.
```

<a id="sym-1208004"></a>

## FRelativeBitReference::operator ==

Source/Runtime/Core/Public/Containers/BitArray.h, строка 303 · function

```
UE_FORCEINLINE_HINT bool FRelativeBitReference::operator ==(FRelativeBitReference Other) const
```

AST · строки 303–306

```
305 Возвращает (WordIndex == Other.WordIndex) & (Mask == Other.Mask)
```

<a id="sym-1208005"></a>

## FRelativeBitReference::operator !=

Source/Runtime/Core/Public/Containers/BitArray.h, строка 308 · function

```
UE_FORCEINLINE_HINT bool FRelativeBitReference::operator !=(FRelativeBitReference Other) const
```

AST · строки 308–311

```
310 Возвращает !(Other == *this)
```

<a id="sym-1208006"></a>

## FBitArrayMemory::MemmoveBitsWordOrder

Source/Runtime/Core/Public/Containers/BitArray.h, строка 329 · prototype

```
void FBitArrayMemory::MemmoveBitsWordOrder(uint32 * DestBits,int32 DestOffset,const uint32 * SourceBits,int32 SourceOffset,uint32 NumBits)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189183)

Комментарий исходника

```
Copy NumBits bits from the source pointer and offset into the dest pointer and offset.
This function is not suitable for general use because it uses a bit order that is specific to the uint32 internal storage of BitArray

Bits within each word are read or written in the current platform's mathematical bitorder (Data[0] & 0x1, Data[0] & 0x2, ... Data[0] & 0x100, ... Data[0] & 0x80000000, Data[1] & 0x1 ...
Correctly handles overlap between destination range and source range; the array of destination bits will be a copy of the source bits as they were before the copy started.
@param DestBits The base location to which the bits are written.
@param DestOffset The (word-order) bit within DestBits at which to start writing. Can be any value; offsets outside of [0,NumBitsPerDWORD) will be equivalent to modifying the DestBits pointer.
@param SourceBits The base location from which the bits are read.
@param SourceOffset The (word-order) bit within SourceBits at which to start reading. Can be any value; offsets outside of [0,NumBitsPerDWORD) will be equivalent to modifying the SourceBits pointer.
@param NumBits Number of bits to copy. Must be >= 0.
```

<a id="sym-1208007"></a>

## FBitArrayMemory::MemmoveBitsWordOrder

Source/Runtime/Core/Public/Containers/BitArray.h, строка 330 · function

```
void FBitArrayMemory::MemmoveBitsWordOrder(int32 * DestBits,int32 DestOffset,const int32 * SourceBits,int32 SourceOffset,uint32 NumBits)
```

AST · строки 330–333

```
332 Вызывает MemmoveBitsWordOrder(reinterpret_cast<uint32*>(DestBits), DestOffset, reinterpret_cast<const uint32*>(SourceBits), SourceOffset, NumBits)
```

<a id="sym-1208008"></a>

## FBitArrayMemory::ModularizeWordOffset

Source/Runtime/Core/Public/Containers/BitArray.h, строка 336 · function

```
void FBitArrayMemory::ModularizeWordOffset(uint32 * & Data,int32 & Offset)
```

AST · строки 336–339

```
338 Вызывает ModularizeWordOffset(const_cast<uint32 const*&>(Data), Offset)
```

<a id="sym-1208009"></a>

## FBitArrayMemory::ModularizeWordOffset

Source/Runtime/Core/Public/Containers/BitArray.h, строка 342 · prototype

```
void FBitArrayMemory::ModularizeWordOffset(uint32 const * & Data,int32 & Offset)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189185)

Комментарий исходника

```
Given Data and Offset that specify a specific bit in a specific word, modify Data and Offset so that they specify the same bit but that 0 <= Offset < NumBitsPerDWORD.
```

<a id="sym-1208010"></a>

## FBitArrayMemory::MemmoveBitsWordOrderAlignedInternal

Source/Runtime/Core/Public/Containers/BitArray.h, строка 350 · prototype

```
void FBitArrayMemory::MemmoveBitsWordOrderAlignedInternal(uint32 * const StartDest,const uint32 * const StartSource,int32 StartOffset,uint32 NumBits)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189184)

Комментарий исходника

```
Copy NumBits bits from the source pointer at the given offset into the dest pointer at the given offset.
It has the same behavior as MemmoveBitsWordOrder under the constaint that DestOffset == SourceOffset.
```

<a id="sym-1208011"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 384 · function

```
TBitArray::TBitArray()
```

AST · строки 384–389

```
385 Инициализирует — : NumBits(0) , MaxBits(AllocatorInstance.GetInitialCapacity() * NumBitsPerDWORD)
387 Пустое тело функции.
```

<a id="sym-1208012"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 391 · function

```
TBitArray::TBitArray(EConstEval)
```

AST · строки 391–396

```
392 Инициализирует — : AllocatorInstance(ConstEval) , NumBits(0) , MaxBits(AllocatorInstance.GetInitialCapacity() * NumBitsPerDWORD)
395 Пустое тело функции.
```

<a id="sym-1208013"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 403 · function

```
UE_FORCEINLINE_HINT TBitArray::TBitArray(bool bValue,int32 InNumBits)
```

Передаёт управление Init с аргументами bValue, InNumBits. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 403–407

```
406 Вызывает Init(bValue, InNumBits)
```

<a id="sym-1208014"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 412 · function

```
UE_FORCEINLINE_HINT TBitArray::TBitArray(TBitArray && Other)
```

Передаёт управление this->Move с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает this->Move(*this, Other)
```

<a id="sym-1208015"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 420 · function

```
UE_FORCEINLINE_HINT TBitArray::TBitArray(const TBitArray & Copy)
```

Границы Ctags · строки 420–425

```
424 Вызывает Assign<Allocator>(Copy)
```

<a id="sym-1208016"></a>

## TBitArray::TBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 428 · function

```
UE_FORCEINLINE_HINT TBitArray::TBitArray(const TBitArray<OtherAllocator> & Copy)
```

Границы Ctags · строки 428–433

```
432 Вызывает Assign<OtherAllocator>(Copy)
```

<a id="sym-1208017"></a>

## TBitArray::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 438 · function

```
UE_FORCEINLINE_HINT TBitArray & TBitArray::operator =(TBitArray && Other)
```

Границы Ctags · строки 438–446

```
440 Если (this != &Other)
442   Вызывает this->Move(*this, Other)
445 Возвращает *this
```

<a id="sym-1208018"></a>

## TBitArray::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 451 · function

```
UE_FORCEINLINE_HINT TBitArray & TBitArray::operator =(const TBitArray & Copy)
```

Границы Ctags · строки 451–459

```
454 Если (this != &Copy)
456   Вызывает Assign<Allocator>(Copy)
458 Возвращает *this
```

<a id="sym-1208019"></a>

## TBitArray::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 463 · function

```
UE_FORCEINLINE_HINT TBitArray & TBitArray::operator =(const TBitArray<OtherAllocator> & Copy)
```

Границы Ctags · строки 463–469

```
467 Вызывает Assign<OtherAllocator>(Copy)
468 Возвращает *this
```

<a id="sym-1208020"></a>

## TBitArray::operator ==

Source/Runtime/Core/Public/Containers/BitArray.h, строка 471 · function

```
UE_FORCEINLINE_HINT bool TBitArray::operator ==(const TBitArray<Allocator> & Other) const
```

AST · строки 471–479

```
473 Если (Num() != Other.Num())
475   Возвращает false
478 Возвращает FMemory::Memcmp(GetData(), Other.GetData(), GetNumWords() * sizeof(uint32)) == 0
```

<a id="sym-1208021"></a>

## TBitArray::operator <

Source/Runtime/Core/Public/Containers/BitArray.h, строка 481 · function

```
UE_FORCEINLINE_HINT bool TBitArray::operator <(const TBitArray<Allocator> & Other) const
```

AST · строки 481–502

```
484 Если (Num() != Other.Num())
486   Возвращает Num() < Other.Num()
489 Объявляет — uint32 NumWords = GetNumWords();
490 Объявляет — const uint32* Data0 = GetData();
491 Объявляет — const uint32* Data1 = Other.GetData();
494 Цикл — for (uint32 i = 0; i < NumWords; i++)
496   Если (Data0[i] != Data1[i])
498     Возвращает Data0[i] < Data1[i]
501 Возвращает false
```

<a id="sym-1208022"></a>

## TBitArray::operator !=

Source/Runtime/Core/Public/Containers/BitArray.h, строка 505 · function

```
UE_FORCEINLINE_HINT bool TBitArray::operator !=(const TBitArray<Allocator> & Other) const
```

AST · строки 505–508

```
507 Возвращает !(*this == Other)
```

<a id="sym-1208023"></a>

## TBitArray::GetNumWords

Source/Runtime/Core/Public/Containers/BitArray.h, строка 512 · function

```
UE_FORCEINLINE_HINT uint32 TBitArray::GetNumWords() const
```

Возвращает результат FBitSet::CalculateNumWords с аргументами NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает FBitSet::CalculateNumWords(NumBits)
```

<a id="sym-1208024"></a>

## TBitArray::GetMaxWords

Source/Runtime/Core/Public/Containers/BitArray.h, строка 517 · function

```
UE_FORCEINLINE_HINT uint32 TBitArray::GetMaxWords() const
```

Возвращает результат FBitSet::CalculateNumWords с аргументами MaxBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает FBitSet::CalculateNumWords(MaxBits)
```

<a id="sym-1208025"></a>

## TBitArray::GetLastWordMask

Source/Runtime/Core/Public/Containers/BitArray.h, строка 522 · function

```
UE_FORCEINLINE_HINT uint32 TBitArray::GetLastWordMask(int32 EndIndexExclusive) const
```

AST · строки 522–526

```
524 Объявляет — const uint32 UnusedBits = (FBitSet::BitsPerWord - static_cast<uint32>(EndIndexExclusive) % FBitSet::BitsPerWord) % FBitSet::BitsPerWord;
525 Возвращает ~0u >> UnusedBits
```

<a id="sym-1208026"></a>

## TBitArray::SetWords

Source/Runtime/Core/Public/Containers/BitArray.h, строка 528 · function

```
UE_FORCEINLINE_HINT void TBitArray::SetWords(uint32 * Words,int32 NumWords,bool bValue)
```

AST · строки 528–542

```
530 Если (NumWords > 8)
532   Вызывает FMemory::Memset(Words, bValue ? 0xff : 0, NumWords * sizeof(uint32))
534 Иначе
536   Объявляет — uint32 Word = bValue ? ~0u : 0u;
537   Цикл — for (int32 Idx = 0; Idx < NumWords; ++Idx)
539     Записывает в Words[Idx] значение Word
```

<a id="sym-1208027"></a>

## TBitArray::Move

Source/Runtime/Core/Public/Containers/BitArray.h, строка 545 · function

```
UE_FORCEINLINE_HINT void TBitArray::Move(BitArrayType & ToArray,BitArrayType & FromArray)
```

AST · строки 545–555

```
547 Вызывает ToArray.AllocatorInstance.MoveToEmpty(FromArray.AllocatorInstance)
549 Записывает в ToArray .NumBits значение FromArray.NumBits
550 Записывает в ToArray .MaxBits значение FromArray.MaxBits
551 Записывает в FromArray.NumBits значение 0
552 Записывает в FromArray.MaxBits значение 0
```

<a id="sym-1208028"></a>

## TBitArray::Assign

Source/Runtime/Core/Public/Containers/BitArray.h, строка 558 · function

```
void TBitArray::Assign(const TBitArray<OtherAllocator> & Other)
```

AST · строки 558–568

```
560 Вызывает Empty(Other.Num())
561 Записывает в NumBits значение Other.Num()
562 Если (NumBits)
564   Вызывает FMemory::Memcpy(GetData(), Other.GetData(), GetNumWords() * sizeof(uint32))
```

<a id="sym-1208029"></a>

## TBitArray::CheckInvariants

Source/Runtime/Core/Public/Containers/BitArray.h, строка 576 · function

```
void TBitArray::CheckInvariants() const
```

AST · строки 576–593

```
578 Ветка препроцессора — #if DO_CHECK
579   Вызывает checkf(NumBits <= MaxBits, TEXT("TBitArray::NumBits (%d) should never be greater than MaxBits (%d)"), NumBits, MaxBits)
580   Вызывает checkf(NumBits >= 0 && MaxBits >= 0, TEXT("NumBits (%d) and MaxBits (%d) should always be >= 0"), NumBits, MaxBits)
583   Объявляет — const int32 UsedBits = (NumBits % NumBitsPerDWORD);
584   Если (UsedBits != 0)
586     Объявляет — const int32 LastWordIndex = NumBits / NumBitsPerDWORD;
587     Объявляет — const uint32 SlackMask = FullWordMask << UsedBits;
589     Объявляет — const uint32 LastWord = *(GetData() + LastWordIndex);
590     Вызывает checkf((LastWord & SlackMask) == 0, TEXT("TBitArray slack bits are non-zero, this will result in undefined behavior."))
```

<a id="sym-1208030"></a>

## TBitArray::Serialize

Source/Runtime/Core/Public/Containers/BitArray.h, строка 598 · function

```
void TBitArray::Serialize(FArchive & Ar)
```

AST · строки 598–620

```
601 Операция — Ar << NumBits
603 Если (Ar.IsLoading())
606   Записывает в MaxBits значение NumBitsPerDWORD * FMath::Max(FBitSet::CalculateNumWords(NumBits), (uint32)AllocatorInstance.GetInitialCapacity())
609   Вызывает Realloc(0)
613 Вызывает Ar.Serialize(GetData(), GetNumWords() * sizeof(uint32))
615 Если (Ar.IsLoading() && !Ar.IsObjectReferenceCollector() && !Ar.IsCountingMemory())
618   Вызывает ClearPartialSlackBits()
```

<a id="sym-1208031"></a>

## TBitArray::Add

Source/Runtime/Core/Public/Containers/BitArray.h, строка 626 · function

```
int32 TBitArray::Add(const bool Value)
```

AST · строки 626–631

```
628 Объявляет — const int32 Index = AddUninitialized(1);
629 Вызывает SetBitNoCheck(Index, Value)
630 Возвращает Index
```

<a id="sym-1208032"></a>

## TBitArray::Add

Source/Runtime/Core/Public/Containers/BitArray.h, строка 637 · function

```
int32 TBitArray::Add(const bool Value,int32 NumBitsToAdd)
```

AST · строки 637–647

```
640 Если (NumBitsToAdd < 0)
642   Возвращает NumBits
644 Объявляет — const int32 Index = AddUninitialized(NumBitsToAdd);
645 Вызывает SetRange(Index, NumBitsToAdd, Value)
646 Возвращает Index
```

<a id="sym-1208033"></a>

## TBitArray::AddRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 658 · function

```
int32 TBitArray::AddRange(const InWordType * ReadBits,int32 NumBitsToAdd,int32 ReadOffsetBits=0)
```

AST · строки 658–663

```
660 Объявляет — const int32 Index = AddUninitialized(NumBitsToAdd);
661 Вызывает SetRangeFromRange(Index, NumBitsToAdd, ReadBits, ReadOffsetBits)
662 Возвращает Index
```

<a id="sym-1208034"></a>

## TBitArray::AddRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 673 · function

```
int32 TBitArray::AddRange(const TBitArray<OtherAllocator> & ReadBits,int32 NumBitsToAdd,int32 ReadOffsetBits=0)
```

AST · строки 673–679

```
675 Вызывает check(0 <= ReadOffsetBits && ReadOffsetBits + NumBitsToAdd <= ReadBits.NumBits)
676 Объявляет — const int32 Index = AddUninitialized(NumBitsToAdd);
677 Вызывает SetRangeFromRange(Index, NumBitsToAdd, ReadBits, ReadOffsetBits)
678 Возвращает Index
```

<a id="sym-1208035"></a>

## TBitArray::AddUninitialized

Source/Runtime/Core/Public/Containers/BitArray.h, строка 686 · function

```
int32 TBitArray::AddUninitialized(int32 NumBitsToAdd)
```

AST · строки 686–707

```
688 Вызывает check(NumBitsToAdd >= 0)
689 Объявляет — int32 AddedIndex = NumBits;
690 Если (NumBitsToAdd > 0)
692   Объявляет — int32 OldLastWordIndex = NumBits == 0 ? -1 : (NumBits - 1) / NumBitsPerDWORD;
693   Объявляет — int32 NewLastWordIndex = (NumBits + NumBitsToAdd - 1) / NumBitsPerDWORD;
694   Если (NewLastWordIndex == OldLastWordIndex)
697     Обновляет NumBits операцией += с NumBitsToAdd
699   Иначе
701     Вызывает Reserve(NumBits + NumBitsToAdd)
702     Обновляет NumBits операцией += с NumBitsToAdd
703     Вызывает ClearPartialSlackBits()
706 Возвращает AddedIndex
```

<a id="sym-1208036"></a>

## TBitArray::Insert

Source/Runtime/Core/Public/Containers/BitArray.h, строка 714 · function

```
void TBitArray::Insert(bool Value,int32 Index)
```

AST · строки 714–718

```
716 Вызывает InsertUninitialized(Index, 1)
717 Вызывает SetBitNoCheck(Index, Value)
```

<a id="sym-1208037"></a>

## TBitArray::Insert

Source/Runtime/Core/Public/Containers/BitArray.h, строка 726 · function

```
void TBitArray::Insert(bool Value,int32 Index,int32 NumBitsToAdd)
```

AST · строки 726–730

```
728 Вызывает InsertUninitialized(Index, NumBitsToAdd)
729 Вызывает SetRange(Index, NumBitsToAdd, Value)
```

<a id="sym-1208038"></a>

## TBitArray::InsertRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 741 · function

```
void TBitArray::InsertRange(const InWordType * ReadBits,int32 Index,int32 NumBitsToAdd,int32 ReadOffsetBits=0)
```

AST · строки 741–745

```
743 Вызывает InsertUninitialized(Index, NumBitsToAdd)
744 Вызывает SetRangeFromRange(Index, NumBitsToAdd, ReadBits, ReadOffsetBits)
```

<a id="sym-1208039"></a>

## TBitArray::InsertRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 755 · function

```
void TBitArray::InsertRange(const TBitArray<OtherAllocator> & ReadBits,int32 Index,int32 NumBitsToAdd,int32 ReadOffsetBits=0)
```

AST · строки 755–760

```
757 Вызывает check(0 <= ReadOffsetBits && ReadOffsetBits + NumBitsToAdd <= ReadBits.NumBits)
758 Вызывает InsertUninitialized(Index, NumBitsToAdd)
759 Вызывает SetRangeFromRange(Index, NumBitsToAdd, ReadBits, ReadOffsetBits)
```

<a id="sym-1208040"></a>

## TBitArray::InsertUninitialized

Source/Runtime/Core/Public/Containers/BitArray.h, строка 768 · function

```
void TBitArray::InsertUninitialized(int32 Index,int32 NumBitsToAdd)
```

AST · строки 768–784

```
770 Вызывает check(0 <= Index && Index <= NumBits)
771 Вызывает check(NumBitsToAdd >= 0)
773 Если (NumBitsToAdd > 0)
775   Объявляет — uint32 OldNumBits = NumBits;
776   Вызывает AddUninitialized(NumBitsToAdd)
777   Объявляет — uint32 NumToShift = OldNumBits - Index;
778   Если (NumToShift > 0)
781     Вызывает FBitArrayMemory::MemmoveBitsWordOrder(GetData(), Index + NumBitsToAdd, GetData(), Index, NumToShift)
```

<a id="sym-1208041"></a>

## TBitArray::Empty

Source/Runtime/Core/Public/Containers/BitArray.h, строка 790 · function

```
void TBitArray::Empty(int32 ExpectedNumBits=0)
```

AST · строки 790–804

```
792 Записывает в ExpectedNumBits значение static_cast<int32>(FBitSet::CalculateNumWords(ExpectedNumBits)) * NumBitsPerDWORD
793 Объявляет — const int32 InitialMaxBits = AllocatorInstance.GetInitialCapacity() * NumBitsPerDWORD;
795 Записывает в NumBits значение 0
799 Если (ExpectedNumBits > MaxBits || MaxBits > InitialMaxBits)
801   Записывает в MaxBits значение FMath::Max(ExpectedNumBits, InitialMaxBits)
802   Вызывает Realloc(0)
```

<a id="sym-1208042"></a>

## TBitArray::Reserve

Source/Runtime/Core/Public/Containers/BitArray.h, строка 811 · function

```
void TBitArray::Reserve(int32 Number)
```

AST · строки 811–823

```
813 Если (Number > MaxBits)
815   Объявляет — const uint32 MaxWords = AllocatorInstance.CalculateSlackGrow( FBitSet::CalculateNumWords(Number), GetMaxWords(), sizeof(uint32) );
820   Записывает в MaxBits значение MaxWords * NumBitsPerDWORD
821   Вызывает Realloc(NumBits)
```

<a id="sym-1208043"></a>

## TBitArray::Reset

Source/Runtime/Core/Public/Containers/BitArray.h, строка 828 · function

```
void TBitArray::Reset()
```

Выполняет присваивание NumBits из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 828–831

```
830 Записывает в NumBits значение 0
```

<a id="sym-1208044"></a>

## TBitArray::Init

Source/Runtime/Core/Public/Containers/BitArray.h, строка 839 · function

```
UE_FORCEINLINE_HINT void TBitArray::Init(bool bValue,int32 InNumBits)
```

AST · строки 839–857

```
841 Записывает в NumBits значение InNumBits
843 Объявляет — const uint32 NumWords = GetNumWords();
844 Объявляет — const uint32 MaxWords = GetMaxWords();
846 Если (NumWords > 0)
848   Если (NumWords > MaxWords)
850     Вызывает AllocatorInstance.ResizeAllocation(0, NumWords, sizeof(uint32))
851     Записывает в MaxBits значение NumWords * NumBitsPerDWORD
854   Вызывает SetWords(GetData(), NumWords, bValue)
855   Вызывает ClearPartialSlackBits()
```

<a id="sym-1208045"></a>

## TBitArray::SetNumUninitialized

Source/Runtime/Core/Public/Containers/BitArray.h, строка 860 · function

```
void TBitArray::SetNumUninitialized(int32 InNumBits)
```

AST · строки 860–877

```
862 Объявляет — int32 PreviousNumBits = NumBits;
863 Записывает в NumBits значение InNumBits
865 Если (InNumBits > MaxBits)
867   Объявляет — const int32 PreviousNumWords = FBitSet::CalculateNumWords(PreviousNumBits);
868   Объявляет — const uint32 MaxWords = AllocatorInstance.CalculateSlackReserve( FBitSet::CalculateNumWords(InNumBits), sizeof(uint32));
871   Вызывает AllocatorInstance.ResizeAllocation(PreviousNumWords, MaxWords, sizeof(uint32))
873   Записывает в MaxBits значение MaxWords * NumBitsPerDWORD
876 Вызывает ClearPartialSlackBits()
```

<a id="sym-1208046"></a>

## TBitArray::SetNum

Source/Runtime/Core/Public/Containers/BitArray.h, строка 881 · function

```
FORCENOINLINE void TBitArray::SetNum(int32 InNumBits,ValueType bValue)
```

AST · строки 881–890

```
883 Операция — static_assert(std::is_same_v<ValueType, bool>, "TBitArray::SetNum: unexpected type passed as the bValue argument (expected bool)");
884 Объявляет — int32 PreviousNumBits = NumBits;
885 Вызывает SetNumUninitialized(InNumBits)
886 Если (InNumBits > PreviousNumBits)
888   Вызывает SetRange(PreviousNumBits, InNumBits - PreviousNumBits, bValue)
```

<a id="sym-1208047"></a>

## TBitArray::SetRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 898 · function

```
FORCENOINLINE void TBitArray::SetRange(int32 Index,int32 NumBitsToSet,bool Value)
```

AST · строки 898–954

```
900 Вызывает check(Index >= 0 && NumBitsToSet >= 0 && Index + NumBitsToSet <= NumBits)
902 Если (NumBitsToSet == 0)
904   Завершает вызов без значения
908 Объявляет — uint32 StartIndex = Index / NumBitsPerDWORD;
909 Объявляет — uint32 Count = (Index + NumBitsToSet + (NumBitsPerDWORD - 1)) / NumBitsPerDWORD - StartIndex;
912 Объявляет — uint32 StartMask = FullWordMask << (Index % NumBitsPerDWORD);
913 Объявляет — uint32 EndMask = FullWordMask >> (NumBitsPerDWORD - (Index + NumBitsToSet) % NumBitsPerDWORD) % NumBitsPerDWORD;
915 Объявляет — uint32* Data = GetData() + StartIndex;
916 Если (Value)
918   Если (Count == 1)
920     Обновляет *Data операцией |= с StartMask & EndMask
922   Иначе
924     Обновляет *Data++ операцией |= с StartMask
925     Обновляет Count операцией -= с 2
926     Цикл с условием — while (Count != 0)
928       Записывает в *Data++ значение ~0u
929       Операция — --Count
931     Обновляет *Data операцией |= с EndMask
934 Иначе
936   Если (Count == 1)
938     Обновляет *Data операцией &= с ~(StartMask & EndMask)
940   Иначе
942     Обновляет *Data++ операцией &= с ~StartMask
943     Обновляет Count операцией -= с 2
944     Цикл с условием — while (Count != 0)
946       Записывает в *Data++ значение 0
947       Операция — --Count
949     Обновляет *Data операцией &= с ~EndMask
953 Вызывает CheckInvariants()
```

<a id="sym-1208048"></a>

## TBitArray::SetRangeFromRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 965 · function

```
void TBitArray::SetRangeFromRange(int32 Index,int32 NumBitsToSet,const InWordType * ReadBits,int32 ReadOffsetBits=0)
```

AST · строки 965–974

```
967 Вызывает check(Index >= 0 && NumBitsToSet >= 0 && Index + NumBitsToSet <= NumBits)
968 Вызывает check(NumBitsToSet == 0 || ReadBits != nullptr)
972 Операция — static_assert(PLATFORM_LITTLE_ENDIAN, "SetRangeFromRange does not yet support big endian platforms");
973 Вызывает FBitArrayMemory::MemmoveBitsWordOrder(GetData(), Index, ReadBits, ReadOffsetBits, NumBitsToSet)
```

<a id="sym-1208049"></a>

## TBitArray::SetRangeFromRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 984 · function

```
UE_FORCEINLINE_HINT void TBitArray::SetRangeFromRange(int32 Index,int32 NumBitsToSet,const TBitArray<OtherAllocator> & ReadBits,int32 ReadOffsetBits=0)
```

AST · строки 984–989

```
986 Вызывает check(Index >= 0 && NumBitsToSet >= 0 && Index + NumBitsToSet <= NumBits)
987 Вызывает check(0 <= ReadOffsetBits && ReadOffsetBits + NumBitsToSet <= ReadBits.NumBits)
988 Вызывает FBitArrayMemory::MemmoveBitsWordOrder(GetData(), Index, ReadBits.GetData(), ReadOffsetBits, NumBitsToSet)
```

<a id="sym-1208050"></a>

## TBitArray::GetRange

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1000 · function

```
UE_FORCEINLINE_HINT void TBitArray::GetRange(int32 Index,int32 NumBitsToGet,InWordType * WriteBits,int32 WriteOffsetBits=0) const
```

AST · строки 1000–1008

```
1002 Вызывает check(Index >= 0 && NumBitsToGet >= 0 && Index + NumBitsToGet <= NumBits)
1003 Вызывает check(NumBitsToGet == 0 || WriteBits != nullptr)
1006 Операция — static_assert(PLATFORM_LITTLE_ENDIAN, "SetRangeFromRange does not yet support big endian platforms");
1007 Вызывает FBitArrayMemory::MemmoveBitsWordOrder(WriteBits, WriteOffsetBits, GetData(), Index, NumBitsToGet)
```

<a id="sym-1208051"></a>

## TBitArray::RemoveAt

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1015 · function

```
void TBitArray::RemoveAt(int32 BaseIndex,int32 NumBitsToRemove=1)
```

AST · строки 1015–1030

```
1017 Вызывает check(BaseIndex >= 0 && NumBitsToRemove >= 0 && BaseIndex + NumBitsToRemove <= NumBits)
1019 Если (BaseIndex + NumBitsToRemove != NumBits)
1022   Объявляет — uint32 NumToShift = NumBits - (BaseIndex + NumBitsToRemove);
1023   Вызывает FBitArrayMemory::MemmoveBitsWordOrder(GetData(), BaseIndex, GetData(), BaseIndex + NumBitsToRemove, NumToShift)
1026 Обновляет NumBits операцией -= с NumBitsToRemove
1028 Вызывает ClearPartialSlackBits()
1029 Вызывает CheckInvariants()
```

<a id="sym-1208052"></a>

## TBitArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1038 · function

```
void TBitArray::RemoveAtSwap(int32 BaseIndex,int32 NumBitsToRemove=1)
```

AST · строки 1038–1066

```
1040 Вызывает check(BaseIndex >= 0 && NumBitsToRemove >= 0 && BaseIndex + NumBitsToRemove <= NumBits)
1041 Если ( BaseIndex < NumBits - NumBitsToRemove )
1044   Цикл — for( int32 Index=0;Index<NumBitsToRemove;Index++ )
1046     Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
1048       Объявляет — int32 FromIndex = NumBits - NumBitsToRemove + Index;
1049       Объявляет — FConstBitReference From(GetData()[FromIndex / NumBitsPerDWORD],1 << (FromIndex & (NumBitsPerDWORD - 1)));
1051       Объявляет — int32 ToIndex = BaseIndex + Index;
1052       Объявляет — FBitReference To(GetData()[ToIndex / NumBitsPerDWORD],1 << (ToIndex & (NumBitsPerDWORD - 1)));
1054       Записывает в To значение (bool)From
1055       Ветка препроцессора — #else
1056         Записывает в (*this)[BaseIndex + Index] значение (bool)(*this)[NumBits - NumBitsToRemove + Index]
1062 Обновляет NumBits операцией -= с NumBitsToRemove
1064 Вызывает ClearPartialSlackBits()
1065 Вызывает CheckInvariants()
```

<a id="sym-1208053"></a>

## TBitArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1073 · function

```
uint32 TBitArray::GetAllocatedSize(void) const
```

AST · строки 1073–1076

```
1075 Возвращает FBitSet::CalculateNumWords(MaxBits) * sizeof(uint32)
```

<a id="sym-1208054"></a>

## TBitArray::CountBytes

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1079 · function

```
void TBitArray::CountBytes(FArchive & Ar) const
```

AST · строки 1079–1085

```
1081 Вызывает Ar.CountBytes( GetNumWords() * sizeof(uint32), GetMaxWords() * sizeof(uint32) )
```

<a id="sym-1208055"></a>

## TBitArray::Find

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1095 · function

```
int32 TBitArray::Find(bool bValue) const
```

Возвращает результат FindFromImpl с аргументами bValue, 0, NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1098

```
1097 Возвращает FindFromImpl(bValue, 0, NumBits)
```

<a id="sym-1208056"></a>

## TBitArray::FindFromImpl

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1102 · function

```
int32 TBitArray::FindFromImpl(bool bValue,int32 StartIndex,int32 EndIndexExclusive) const
```

AST с фрагментами · строки 1102–1132

```
1105 Объявляет — uint32 Mask = ~0u << (StartIndex % FBitSet::BitsPerWord);
1108 Объявляет — const uint32 Test = bValue ? 0u : ~0u;
1110 Объявляет — const uint32* RESTRICT DwordArray = GetData();
1111 Объявляет — const int32 DwordCount = FBitSet::CalculateNumWords(EndIndexExclusive);
1112 Объявляет — int32 DwordIndex = FMath::DivideAndRoundDown(StartIndex, NumBitsPerDWORD);
1113 Цикл с условием — while (DwordIndex < DwordCount && (DwordArray[DwordIndex] & Mask) == (Test & Mask))
1115   Операция — ++DwordIndex
1116   Записывает в Mask значение ~0u
1119 Если (DwordIndex < DwordCount)
1122   Объявляет — const uint32 Bits = (bValue ? DwordArray[DwordIndex] : ~DwordArray[DwordIndex]) & Mask;
1123   Вызывает UE_ASSUME(Bits != 0)
1124   Объявляет — const int32 LowestBitIndex = FMath::CountTrailingZeros(Bits) + (DwordIndex << NumBitsPerDWORDLogTwo);
1125   Если (LowestBitIndex < EndIndexExclusive)
1127     Возвращает LowestBitIndex
1131 Возвращает INDEX_NONE
```

<a id="sym-1208057"></a>

## TBitArray::FindLastFromImpl

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1134 · function

```
int32 TBitArray::FindLastFromImpl(bool bValue,int32 EndIndexExclusive) const
```

AST с фрагментами · строки 1134–1171

```
1137 Если (NumBits == 0)
1139   Возвращает INDEX_NONE
1143 Объявляет — uint32 Mask = GetLastWordMask(EndIndexExclusive);
1146 Объявляет — const uint32* RESTRICT DwordArray = GetData();
1147 Объявляет — uint32 DwordIndex = FBitSet::CalculateNumWords(EndIndexExclusive);
1148 Объявляет — const uint32 Test = bValue ? 0u : ~0u;
1149 Цикл — for (;;)
1151   Если (DwordIndex == 0)
1153     Возвращает INDEX_NONE
1155   Операция — --DwordIndex
1156   Если ((DwordArray[DwordIndex] & Mask) != (Test & Mask))
1158     Выходит из ближайшего цикла или switch — break;
1160   Записывает в Mask значение ~0u
1164 Объявляет — const uint32 Bits = (bValue ? DwordArray[DwordIndex] : ~DwordArray[DwordIndex]) & Mask;
1165 Вызывает UE_ASSUME(Bits != 0)
1167 Объявляет — uint32 BitIndex = (NumBitsPerDWORD - 1) - FMath::CountLeadingZeros(Bits);
1169 Объявляет — int32 Result = BitIndex + (DwordIndex << NumBitsPerDWORDLogTwo);
1170 Возвращает Result
```

<a id="sym-1208058"></a>

## TBitArray::FindFrom

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1187 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FindFrom(bool bValue,IndexType StartIndex) const
```

AST · строки 1187–1192

```
1189 Операция — static_assert(!std::is_same_v<IndexType, bool>, "TBitArray::FindFrom: unexpected bool passed as the StartIndex argument");
1190 Вызывает checkSlow((StartIndex >= 0) && (StartIndex <= NumBits))
1191 Возвращает FindFromImpl(bValue, StartIndex, NumBits)
```

<a id="sym-1208059"></a>

## TBitArray::FindFrom

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1208 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FindFrom(bool bValue,IndexType StartIndex,IndexType EndIndexExclusive) const
```

AST · строки 1208–1214

```
1210 Операция — static_assert(!std::is_same_v<IndexType, bool>, "TBitArray::FindFrom: unexpected bool passed as the StartIndex argument");
1211 Вызывает checkSlow((StartIndex >= 0) && (StartIndex <= NumBits))
1212 Вызывает checkSlow((EndIndexExclusive >= 0) && (EndIndexExclusive <= NumBits))
1213 Возвращает FindFromImpl(bValue, StartIndex, EndIndexExclusive)
```

<a id="sym-1208060"></a>

## TBitArray::FindLast

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1224 · function

```
int32 TBitArray::FindLast(bool bValue) const
```

Возвращает результат FindLastFromImpl с аргументами bValue, /*EndIndexExclusive = */NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает FindLastFromImpl(bValue, /*EndIndexExclusive = */NumBits)
```

<a id="sym-1208061"></a>

## TBitArray::FindLastFrom

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1239 · function

```
int32 TBitArray::FindLastFrom(bool bValue,IndexType EndIndexInclusive) const
```

AST · строки 1239–1247

```
1241 Операция — static_assert(!std::is_same_v<IndexType, bool>, "TBitArray::FindLastFrom: unexpected bool passed as the EndIndexInclusive argument");
1245 Вызывает checkSlow((EndIndexInclusive >= -1) && (EndIndexInclusive < NumBits))
1246 Возвращает FindLastFromImpl(bValue, /*EndIndexExclusive = */EndIndexInclusive + 1)
```

<a id="sym-1208062"></a>

## TBitArray::Contains

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1256 · function

```
UE_FORCEINLINE_HINT bool TBitArray::Contains(bool bValue) const
```

AST · строки 1256–1259

```
1258 Возвращает Find(bValue) != INDEX_NONE
```

<a id="sym-1208063"></a>

## TBitArray::FindAndSetFirstZeroBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1269 · function

```
int32 TBitArray::FindAndSetFirstZeroBit(int32 StartIndex=0)
```

AST · строки 1269–1278

```
1271 Объявляет — const int32 FirstZeroBitIndex = FindFromImpl(false, StartIndex, NumBits);
1272 Если (FirstZeroBitIndex != INDEX_NONE)
1274   Записывает в (*this)[FirstZeroBitIndex] значение true
1275   Вызывает CheckInvariants()
1277 Возвращает FirstZeroBitIndex
```

<a id="sym-1208064"></a>

## TBitArray::FindAndSetLastZeroBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1286 · function

```
int32 TBitArray::FindAndSetLastZeroBit()
```

AST · строки 1286–1295

```
1288 Объявляет — const int32 LastZeroBitIndex = FindLast(false);
1289 Если (LastZeroBitIndex != INDEX_NONE)
1291   Записывает в (*this)[LastZeroBitIndex] значение true
1292   Вызывает CheckInvariants()
1294 Возвращает LastZeroBitIndex
```

<a id="sym-1208065"></a>

## TBitArray::BitwiseAND

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1301 · function

```
TBitArray TBitArray::BitwiseAND(const TBitArray<AllocatorA> & A,const TBitArray<AllocatorB> & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 1301–1306

```
1303 Объявляет — TBitArray Result;
1304 Вызывает UE::Core::Private::BitwiseBinaryOperatorImpl(A, B, Result, InFlags, [](uint32 InA, uint32 InB) { return InA & InB; })
1305 Возвращает Result
```

<a id="sym-1208066"></a>

## TBitArray::BitwiseAND::__anone4d853f70102

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1304 · function

```
TBitArray::BitwiseAND::__anone4d853f70102(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1304–1304

```
1304 Захват лямбды — []
1304 Возвращает InA & InB
```

<a id="sym-1208067"></a>

## TBitArray::CombineWithBinaryOp

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1312 · function

```
TBitArray & TBitArray::CombineWithBinaryOp(const TBitArray<OtherAllocator> & InOther,EBitwiseOperatorFlags InFlags,BinaryOpType && InBinaryOp)
```

Границы Ctags · строки 1312–1316

```
1314 Вызывает UE::Core::Private::BitwiseOperatorImpl(InOther, *this, InFlags, Forward<BinaryOpType>(InBinaryOp))
1315 Возвращает *this
```

<a id="sym-1208068"></a>

## TBitArray::CombineWithBitwiseAND

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1322 · function

```
TBitArray & TBitArray::CombineWithBitwiseAND(const TBitArray<OtherAllocator> & InOther,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 1322–1326

```
1324 Вызывает UE::Core::Private::BitwiseOperatorImpl(InOther, *this, InFlags, [](uint32 InA, uint32 InB) { return InA & InB; })
1325 Возвращает *this
```

<a id="sym-1208069"></a>

## TBitArray::CombineWithBitwiseAND::__anone4d853f70202

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1324 · function

```
TBitArray::CombineWithBitwiseAND::__anone4d853f70202(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1324–1324

```
1324 Захват лямбды — []
1324 Возвращает InA & InB
```

<a id="sym-1208070"></a>

## TBitArray::BitwiseOR

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1332 · function

```
TBitArray TBitArray::BitwiseOR(const TBitArray<AllocatorA> & A,const TBitArray<AllocatorB> & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 1332–1342

```
1334 Если (std::is_same_v<AllocatorA, AllocatorB>)
1336   Вызывает check(&A != &B)
1339 Объявляет — TBitArray Result;
1340 Вызывает UE::Core::Private::BitwiseBinaryOperatorImpl(A, B, Result, InFlags, [](uint32 InA, uint32 InB) { return InA | InB; })
1341 Возвращает Result
```

<a id="sym-1208071"></a>

## TBitArray::BitwiseOR::__anone4d853f70302

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1340 · function

```
TBitArray::BitwiseOR::__anone4d853f70302(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1340–1340

```
1340 Захват лямбды — []
1340 Возвращает InA | InB
```

<a id="sym-1208072"></a>

## TBitArray::CombineWithBitwiseOR

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1348 · function

```
TBitArray & TBitArray::CombineWithBitwiseOR(const TBitArray<OtherAllocator> & InOther,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 1348–1352

```
1350 Вызывает UE::Core::Private::BitwiseOperatorImpl(InOther, *this, InFlags, [](uint32 InA, uint32 InB) { return InA | InB; })
1351 Возвращает *this
```

<a id="sym-1208073"></a>

## TBitArray::CombineWithBitwiseOR::__anone4d853f70402

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1350 · function

```
TBitArray::CombineWithBitwiseOR::__anone4d853f70402(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1350–1350

```
1350 Захват лямбды — []
1350 Возвращает InA | InB
```

<a id="sym-1208074"></a>

## TBitArray::BitwiseXOR

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1358 · function

```
TBitArray TBitArray::BitwiseXOR(const TBitArray<AllocatorA> & A,const TBitArray<AllocatorB> & B,EBitwiseOperatorFlags InFlags)
```

AST · строки 1358–1363

```
1360 Объявляет — TBitArray Result;
1361 Вызывает UE::Core::Private::BitwiseBinaryOperatorImpl(A, B, Result, InFlags, [](uint32 InA, uint32 InB) { return InA ^ InB; })
1362 Возвращает Result
```

<a id="sym-1208075"></a>

## TBitArray::BitwiseXOR::__anone4d853f70502

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1361 · function

```
TBitArray::BitwiseXOR::__anone4d853f70502(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1361–1361

```
1361 Захват лямбды — []
1361 Возвращает InA ^ InB
```

<a id="sym-1208076"></a>

## TBitArray::CombineWithBitwiseXOR

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1369 · function

```
TBitArray & TBitArray::CombineWithBitwiseXOR(const TBitArray<OtherAllocator> & InOther,EBitwiseOperatorFlags InFlags)
```

Границы Ctags · строки 1369–1373

```
1371 Вызывает UE::Core::Private::BitwiseOperatorImpl(InOther, *this, InFlags, [](uint32 InA, uint32 InB) { return InA ^ InB; })
1372 Возвращает *this
```

<a id="sym-1208077"></a>

## TBitArray::CombineWithBitwiseXOR::__anone4d853f70602

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1371 · function

```
TBitArray::CombineWithBitwiseXOR::__anone4d853f70602(uint32 InA, uint32 InB)
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — []
1371 Возвращает InA ^ InB
```

<a id="sym-1208078"></a>

## TBitArray::BitwiseNOT

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1378 · function

```
void TBitArray::BitwiseNOT()
```

AST · строки 1378–1384

```
1380 Цикл — for (FWordIterator It(*this); It; ++It)
1382   Вызывает It.SetWord(~It.GetWord())
```

<a id="sym-1208079"></a>

## TBitArray::CountSetBits

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1389 · function

```
int32 TBitArray::CountSetBits(int32 FromIndex=0,int32 ToIndex=INDEX_NONE) const
```

AST · строки 1389–1405

```
1391 Если (ToIndex == INDEX_NONE)
1393   Записывает в ToIndex значение NumBits
1396 Вызывает checkSlow(FromIndex >= 0)
1397 Вызывает checkSlow(ToIndex >= FromIndex && ToIndex <= NumBits)
1399 Объявляет — int32 NumSetBits = 0;
1400 Цикл — for (FConstWordIterator It(*this, FromIndex, ToIndex); It; ++It)
1402   Обновляет NumSetBits операцией += с FMath::CountBits(It.GetWord())
1404 Возвращает NumSetBits
```

<a id="sym-1208080"></a>

## TBitArray::CompareSetBits

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1416 · function

```
bool TBitArray::CompareSetBits(const TBitArray<OtherAllocator> & Other,const bool bMissingBitValue) const
```

AST · строки 1416–1440

```
1418 Объявляет — const uint32 MissingBitsFill = bMissingBitValue ? ~0u : 0;
1420 Объявляет — FConstWordIterator ThisIterator(*this);
1421 Объявляет — typename TBitArray<OtherAllocator>::FConstWordIterator OtherIterator(Other);
1423 Вызывает ThisIterator.FillMissingBits(MissingBitsFill)
1424 Вызывает OtherIterator.FillMissingBits(MissingBitsFill)
1426 Цикл с условием — while (ThisIterator || OtherIterator)
1428   Объявляет — const uint32 A = ThisIterator ? ThisIterator.GetWord() : MissingBitsFill;
1429   Объявляет — const uint32 B = OtherIterator ? OtherIterator.GetWord() : MissingBitsFill;
1430   Если (A != B)
1432     Возвращает false
1435   Операция — ++ThisIterator
1436   Операция — ++OtherIterator
1439 Возвращает true
```

<a id="sym-1208081"></a>

## TBitArray::PadToNum

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1449 · function

```
int32 TBitArray::PadToNum(int32 DesiredNum,bool bPadValue)
```

AST · строки 1449–1458

```
1451 Объявляет — const int32 NumToAdd = DesiredNum - Num();
1452 Если (NumToAdd > 0)
1454   Вызывает Add(bPadValue, NumToAdd)
1455   Возвращает NumToAdd
1457 Возвращает 0
```

<a id="sym-1208082"></a>

## TBitArray::IsValidIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1461 · function

```
UE_FORCEINLINE_HINT bool TBitArray::IsValidIndex(int32 InIndex) const
```

AST · строки 1461–1464

```
1463 Возвращает InIndex >= 0 && InIndex < NumBits
```

<a id="sym-1208083"></a>

## TBitArray::IsEmpty

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1472 · function

```
bool TBitArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumBits и правого операнда 0.

AST · строки 1472–1475

```
1474 Возвращает NumBits == 0
```

<a id="sym-1208084"></a>

## TBitArray::Num

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1477 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::Num() const
```

AST · строки 1477–1477

```
1477 Возвращает NumBits
```

<a id="sym-1208085"></a>

## TBitArray::Max

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1478 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::Max() const
```

AST · строки 1478–1478

```
1478 Возвращает MaxBits
```

<a id="sym-1208086"></a>

## TBitArray::operator []

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1479 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::operator [](int32 Index)
```

AST · строки 1479–1486

```
1481 Вызывает check(Index>=0 && Index<NumBits)
1482 Возвращает FBitReference( GetData()[Index / NumBitsPerDWORD], 1 << (Index & (NumBitsPerDWORD - 1)) )
```

<a id="sym-1208087"></a>

## TBitArray::operator []

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1487 · function

```
UE_FORCEINLINE_HINT const FConstBitReference TBitArray::operator [](int32 Index) const
```

AST · строки 1487–1494

```
1489 Вызывает check(Index>=0 && Index<NumBits)
1490 Возвращает FConstBitReference( GetData()[Index / NumBitsPerDWORD], 1 << (Index & (NumBitsPerDWORD - 1)) )
```

<a id="sym-1208088"></a>

## TBitArray::AccessCorrespondingBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1495 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::AccessCorrespondingBit(const FRelativeBitReference & RelativeReference)
```

AST · строки 1495–1504

```
1497 Вызывает checkSlow(RelativeReference.Mask)
1498 Вызывает checkSlow(RelativeReference.WordIndex >= 0)
1499 Вызывает checkSlow(((uint32)RelativeReference.WordIndex + 1) * NumBitsPerDWORD - 1 - FMath::CountLeadingZeros(RelativeReference.Mask) < (uint32)NumBits)
1500 Возвращает FBitReference( GetData()[RelativeReference.WordIndex], RelativeReference.Mask )
```

<a id="sym-1208089"></a>

## TBitArray::AccessCorrespondingBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1505 · function

```
UE_FORCEINLINE_HINT const FConstBitReference TBitArray::AccessCorrespondingBit(const FRelativeBitReference & RelativeReference) const
```

AST · строки 1505–1514

```
1507 Вызывает checkSlow(RelativeReference.Mask)
1508 Вызывает checkSlow(RelativeReference.WordIndex >= 0)
1509 Вызывает checkSlow(((uint32)RelativeReference.WordIndex + 1) * NumBitsPerDWORD - 1 - FMath::CountLeadingZeros(RelativeReference.Mask) < (uint32)NumBits)
1510 Возвращает FConstBitReference( GetData()[RelativeReference.WordIndex], RelativeReference.Mask )
```

<a id="sym-1208090"></a>

## TBitArray::FIterator::FIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1520 · function

```
UE_FORCEINLINE_HINT TBitArray::FIterator::FIterator(TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 StartIndex=0)
```

Границы Ctags · строки 1520–1525

```
1524 Пустое тело функции.
```

<a id="sym-1208091"></a>

## TBitArray::FIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1526 · function

```
UE_FORCEINLINE_HINT FIterator & TBitArray::FIterator::operator ++()
```

Границы Ctags · строки 1526–1537

```
1528 Операция — ++Index
1529 Обновляет this->Mask операцией <<= с 1
1530 Если (!this->Mask)
1533   Записывает в this->Mask значение 1
1534   Операция — ++this->WordIndex
1536 Возвращает *this
```

<a id="sym-1208092"></a>

## TBitArray::FIterator::operator *

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1539 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::FIterator::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1542

```
1541 Возвращает GetValue()
```

<a id="sym-1208093"></a>

## TBitArray::FIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1545 · function

```
UE_FORCEINLINE_HINT TBitArray::FIterator::operator bool() const
```

Границы Ctags · строки 1545–1548

```
1547 Возвращает Index < Array.Num()
```

<a id="sym-1208094"></a>

## TBitArray::FIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1551 · function

```
UE_FORCEINLINE_HINT bool TBitArray::FIterator::operator !() const
```

AST · строки 1551–1554

```
1553 Возвращает !(bool)*this
```

<a id="sym-1208095"></a>

## TBitArray::FIterator::GetValue

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1556 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::FIterator::GetValue() const
```

AST · строки 1556–1556

```
1556 Возвращает FBitReference(Array.GetData()[this->WordIndex],this->Mask)
```

<a id="sym-1208096"></a>

## TBitArray::FIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1557 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FIterator::GetIndex() const
```

AST · строки 1557–1557

```
1557 Возвращает Index
```

<a id="sym-1208097"></a>

## TBitArray::FReverseIterator::FReverseIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1567 · function

```
UE_FORCEINLINE_HINT TBitArray::FReverseIterator::FReverseIterator(TBitArray<Allocator> & InArray UE_LIFETIMEBOUND)
```

Границы Ctags · строки 1567–1572

```
1571 Пустое тело функции.
```

<a id="sym-1208098"></a>

## TBitArray::FReverseIterator::FReverseIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1574 · function

```
UE_FORCEINLINE_HINT TBitArray::FReverseIterator::FReverseIterator(TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 StartIndex)
```

Границы Ctags · строки 1574–1579

```
1578 Пустое тело функции.
```

<a id="sym-1208099"></a>

## TBitArray::FReverseIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1581 · function

```
UE_FORCEINLINE_HINT FReverseIterator & TBitArray::FReverseIterator::operator ++()
```

Границы Ctags · строки 1581–1592

```
1583 Операция — --Index
1584 Обновляет this->Mask операцией >>= с 1
1585 Если (!this->Mask)
1588   Записывает в this->Mask значение (1u << (NumBitsPerDWORD - 1u))
1589   Операция — --this->WordIndex
1591 Возвращает *this
```

<a id="sym-1208100"></a>

## TBitArray::FReverseIterator::operator *

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1594 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::FReverseIterator::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1594–1597

```
1596 Возвращает GetValue()
```

<a id="sym-1208101"></a>

## TBitArray::FReverseIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1600 · function

```
UE_FORCEINLINE_HINT TBitArray::FReverseIterator::operator bool() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 0.

Границы Ctags · строки 1600–1603

```
1602 Возвращает Index >= 0
```

<a id="sym-1208102"></a>

## TBitArray::FReverseIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1606 · function

```
UE_FORCEINLINE_HINT bool TBitArray::FReverseIterator::operator !() const
```

AST · строки 1606–1609

```
1608 Возвращает !(bool)*this
```

<a id="sym-1208103"></a>

## TBitArray::FReverseIterator::GetValue

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1611 · function

```
UE_FORCEINLINE_HINT FBitReference TBitArray::FReverseIterator::GetValue() const
```

AST · строки 1611–1611

```
1611 Возвращает FBitReference(Array.GetData()[this->WordIndex], this->Mask)
```

<a id="sym-1208104"></a>

## TBitArray::FReverseIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1612 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FReverseIterator::GetIndex() const
```

AST · строки 1612–1612

```
1612 Возвращает Index
```

<a id="sym-1208105"></a>

## TBitArray::FConstIterator::FConstIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1622 · function

```
UE_FORCEINLINE_HINT TBitArray::FConstIterator::FConstIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 StartIndex=0)
```

Границы Ctags · строки 1622–1627

```
1626 Пустое тело функции.
```

<a id="sym-1208106"></a>

## TBitArray::FConstIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1628 · function

```
UE_FORCEINLINE_HINT FConstIterator & TBitArray::FConstIterator::operator ++()
```

Границы Ctags · строки 1628–1639

```
1630 Операция — ++Index
1631 Обновляет this->Mask операцией <<= с 1
1632 Если (!this->Mask)
1635   Записывает в this->Mask значение 1
1636   Операция — ++this->WordIndex
1638 Возвращает *this
```

<a id="sym-1208107"></a>

## TBitArray::FConstIterator::operator *

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1641 · function

```
UE_FORCEINLINE_HINT FConstBitReference TBitArray::FConstIterator::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1641–1644

```
1643 Возвращает GetValue()
```

<a id="sym-1208108"></a>

## TBitArray::FConstIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1647 · function

```
UE_FORCEINLINE_HINT TBitArray::FConstIterator::operator bool() const
```

Границы Ctags · строки 1647–1650

```
1649 Возвращает Index < Array.Num()
```

<a id="sym-1208109"></a>

## TBitArray::FConstIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1652 · function

```
UE_FORCEINLINE_HINT bool TBitArray::FConstIterator::operator !() const
```

AST · строки 1652–1655

```
1654 Возвращает !(bool)*this
```

<a id="sym-1208110"></a>

## TBitArray::FConstIterator::GetValue

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1657 · function

```
UE_FORCEINLINE_HINT FConstBitReference TBitArray::FConstIterator::GetValue() const
```

AST · строки 1657–1657

```
1657 Возвращает FConstBitReference(Array.GetData()[this->WordIndex],this->Mask)
```

<a id="sym-1208111"></a>

## TBitArray::FConstIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1658 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FConstIterator::GetIndex() const
```

AST · строки 1658–1658

```
1658 Возвращает Index
```

<a id="sym-1208112"></a>

## TBitArray::FConstReverseIterator::FConstReverseIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1668 · function

```
UE_FORCEINLINE_HINT TBitArray::FConstReverseIterator::FConstReverseIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND)
```

Границы Ctags · строки 1668–1673

```
1672 Пустое тело функции.
```

<a id="sym-1208113"></a>

## TBitArray::FConstReverseIterator::FConstReverseIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1674 · function

```
UE_FORCEINLINE_HINT TBitArray::FConstReverseIterator::FConstReverseIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 StartIndex)
```

Границы Ctags · строки 1674–1679

```
1678 Пустое тело функции.
```

<a id="sym-1208114"></a>

## TBitArray::FConstReverseIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1680 · function

```
UE_FORCEINLINE_HINT FConstReverseIterator & TBitArray::FConstReverseIterator::operator ++()
```

Границы Ctags · строки 1680–1691

```
1682 Операция — --Index
1683 Обновляет this->Mask операцией >>= с 1u
1684 Если (!this->Mask)
1687   Записывает в this->Mask значение (1u << (NumBitsPerDWORD-1u))
1688   Операция — --this->WordIndex
1690 Возвращает *this
```

<a id="sym-1208115"></a>

## TBitArray::FConstReverseIterator::operator *

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1693 · function

```
UE_FORCEINLINE_HINT FConstBitReference TBitArray::FConstReverseIterator::operator *() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1696

```
1695 Возвращает GetValue()
```

<a id="sym-1208116"></a>

## TBitArray::FConstReverseIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1699 · function

```
UE_FORCEINLINE_HINT TBitArray::FConstReverseIterator::operator bool() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 0.

Границы Ctags · строки 1699–1702

```
1701 Возвращает Index >= 0
```

<a id="sym-1208117"></a>

## TBitArray::FConstReverseIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1704 · function

```
UE_FORCEINLINE_HINT bool TBitArray::FConstReverseIterator::operator !() const
```

AST · строки 1704–1707

```
1706 Возвращает !(bool)*this
```

<a id="sym-1208118"></a>

## TBitArray::FConstReverseIterator::GetValue

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1709 · function

```
UE_FORCEINLINE_HINT FConstBitReference TBitArray::FConstReverseIterator::GetValue() const
```

AST · строки 1709–1709

```
1709 Возвращает FConstBitReference(Array.GetData()[this->WordIndex],this->Mask)
```

<a id="sym-1208119"></a>

## TBitArray::FConstReverseIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1710 · function

```
UE_FORCEINLINE_HINT int32 TBitArray::FConstReverseIterator::GetIndex() const
```

AST · строки 1710–1710

```
1710 Возвращает Index
```

<a id="sym-1208120"></a>

## TBitArray::GetData

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1716 · function

```
UE_FORCEINLINE_HINT const uint32 * TBitArray::GetData() const
```

AST · строки 1716–1719

```
1718 Возвращает (uint32*)AllocatorInstance.GetAllocation()
```

<a id="sym-1208121"></a>

## TBitArray::GetData

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1721 · function

```
UE_FORCEINLINE_HINT uint32 * TBitArray::GetData()
```

AST · строки 1721–1724

```
1723 Возвращает (uint32*)AllocatorInstance.GetAllocation()
```

<a id="sym-1208122"></a>

## TBitArray::TWordIteratorBase::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1730 · function

```
TBitArray::TWordIteratorBase::operator bool() const
```

Результат определяет оператор < для левого операнда CurrentIndex и правого операнда NumWords.

Границы Ctags · строки 1730–1733

```
1732 Возвращает CurrentIndex < NumWords
```

<a id="sym-1208123"></a>

## TBitArray::TWordIteratorBase::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1735 · function

```
int32 TBitArray::TWordIteratorBase::GetIndex() const
```

AST · строки 1735–1738

```
1737 Возвращает CurrentIndex
```

<a id="sym-1208124"></a>

## TBitArray::TWordIteratorBase::GetWord

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1740 · function

```
uint32 TBitArray::TWordIteratorBase::GetWord() const
```

AST · строки 1740–1756

```
1742 Вызывает checkSlow(CurrentIndex < NumWords)
1744 Если (CurrentMask == ~0u)
1746   Возвращает Data[CurrentIndex]
1748 Иначе
1748   Если (MissingBitsFill == 0)
1750     Возвращает Data[CurrentIndex] & CurrentMask
1752   Иначе
1754     Возвращает (Data[CurrentIndex] & CurrentMask) | (MissingBitsFill & ~CurrentMask)
```

<a id="sym-1208125"></a>

## TBitArray::TWordIteratorBase::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1758 · function

```
void TBitArray::TWordIteratorBase::operator ++()
```

AST · строки 1758–1769

```
1760 Операция — ++this->CurrentIndex
1761 Если (this->CurrentIndex == NumWords-1)
1763   Записывает в CurrentMask значение FinalMask
1765 Иначе
1767   Записывает в CurrentMask значение ~0u
```

<a id="sym-1208126"></a>

## TBitArray::TWordIteratorBase::FillMissingBits

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1771 · function

```
void TBitArray::TWordIteratorBase::FillMissingBits(uint32 InMissingBitsFill)
```

Выполняет присваивание MissingBitsFill из InMissingBitsFill. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1771–1774

```
1773 Записывает в MissingBitsFill значение InMissingBitsFill
```

<a id="sym-1208127"></a>

## TBitArray::TWordIteratorBase::TWordIteratorBase

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1778 · function

```
TBitArray::TWordIteratorBase::TWordIteratorBase(WordType * InData,int32 InStartBitIndex,int32 InEndBitIndex)
```

AST · строки 1778–1797

```
1779 Инициализирует — : Data(InData) , CurrentIndex(InStartBitIndex / NumBitsPerDWORD) , NumWords(FMath::DivideAndRoundUp(InEndBitIndex, NumBitsPerDWORD)) , CurrentMask(~0u << (InStartBitIndex % NumBitsPerDWORD)) , FinalMask(~0u) , MissingBitsFill(0)
1786 Объявляет — const int32 Shift = NumBitsPerDWORD - (InEndBitIndex % NumBitsPerDWORD);
1787 Если (Shift < NumBitsPerDWORD)
1789   Записывает в FinalMask значение ~0u >> Shift
1792 Если (CurrentIndex == NumWords - 1)
1794   Обновляет CurrentMask операцией &= с FinalMask
1795   Записывает в FinalMask значение CurrentMask
```

<a id="sym-1208128"></a>

## TBitArray::FConstWordIterator::FConstWordIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1812 · function

```
TBitArray::FConstWordIterator::FConstWordIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND)
```

AST · строки 1812–1815

```
1813 Инициализирует — : TWordIteratorBase<const uint32>(InArray.GetData(), 0, InArray.Num())
1814 Пустое тело функции.
```

<a id="sym-1208129"></a>

## TBitArray::FConstWordIterator::FConstWordIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1817 · function

```
TBitArray::FConstWordIterator::FConstWordIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 InStartBitIndex,int32 InEndBitIndex)
```

AST · строки 1817–1822

```
1818 Инициализирует — : TWordIteratorBase<const uint32>(InArray.GetData(), InStartBitIndex, InEndBitIndex)
1820 Вызывает checkSlow(InStartBitIndex <= InEndBitIndex && InStartBitIndex <= InArray.Num() && InEndBitIndex <= InArray.Num())
1821 Вызывает checkSlow(InStartBitIndex >= 0 && InEndBitIndex >= 0)
```

<a id="sym-1208130"></a>

## TBitArray::FWordIterator::FWordIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1828 · function

```
TBitArray::FWordIterator::FWordIterator(TBitArray<Allocator> & InArray UE_LIFETIMEBOUND)
```

AST · строки 1828–1831

```
1829 Инициализирует — : TWordIteratorBase<uint32>(InArray.GetData(), 0, InArray.Num())
1830 Пустое тело функции.
```

<a id="sym-1208131"></a>

## TBitArray::FWordIterator::SetWord

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1833 · function

```
void TBitArray::FWordIterator::SetWord(uint32 InWord)
```

AST · строки 1833–1845

```
1835 Вызывает checkSlow(this->CurrentIndex < this->NumWords)
1837 Если (this->CurrentIndex == this->NumWords-1)
1839   Записывает в this->Data[this->CurrentIndex] значение InWord & this->FinalMask
1841 Иначе
1843   Записывает в this->Data[this->CurrentIndex] значение InWord
```

<a id="sym-1208132"></a>

## TBitArray::begin

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1850 · function

```
UE_FORCEINLINE_HINT FIterator TBitArray::begin()
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1850–1850

```
1850 Возвращает FIterator(*this)
```

<a id="sym-1208133"></a>

## TBitArray::begin

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1851 · function

```
UE_FORCEINLINE_HINT FConstIterator TBitArray::begin() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1851–1851

```
1851 Возвращает FConstIterator(*this)
```

<a id="sym-1208134"></a>

## TBitArray::end

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1852 · function

```
UE_FORCEINLINE_HINT FIterator TBitArray::end()
```

Возвращает результат FIterator с аргументами *this, NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1852–1852

```
1852 Возвращает FIterator(*this, NumBits)
```

<a id="sym-1208135"></a>

## TBitArray::end

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1853 · function

```
UE_FORCEINLINE_HINT FConstIterator TBitArray::end() const
```

Возвращает результат FConstIterator с аргументами *this, NumBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1853–1853

```
1853 Возвращает FConstIterator(*this, NumBits)
```

<a id="sym-1208136"></a>

## TBitArray::rbegin

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1855 · function

```
UE_FORCEINLINE_HINT FReverseIterator TBitArray::rbegin()
```

Возвращает результат FReverseIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1855–1855

```
1855 Возвращает FReverseIterator(*this)
```

<a id="sym-1208137"></a>

## TBitArray::rbegin

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1856 · function

```
UE_FORCEINLINE_HINT FConstReverseIterator TBitArray::rbegin() const
```

Возвращает результат FConstReverseIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1856–1856

```
1856 Возвращает FConstReverseIterator(*this)
```

<a id="sym-1208138"></a>

## TBitArray::rend

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1857 · function

```
UE_FORCEINLINE_HINT FReverseIterator TBitArray::rend()
```

Возвращает результат FReverseIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1857–1857

```
1857 Возвращает FReverseIterator(*this, 0)
```

<a id="sym-1208139"></a>

## TBitArray::rend

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1858 · function

```
UE_FORCEINLINE_HINT FConstReverseIterator TBitArray::rend() const
```

Возвращает результат FConstReverseIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1858–1858

```
1858 Возвращает FConstReverseIterator(*this, 0)
```

<a id="sym-1208140"></a>

## TBitArray::Realloc

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1865 · function

```
FORCENOINLINE void TBitArray::Realloc(int32 PreviousNumBits)
```

AST · строки 1865–1872

```
1867 Объявляет — const uint32 PreviousNumWords = FBitSet::CalculateNumWords(PreviousNumBits);
1868 Объявляет — const uint32 MaxWords = FBitSet::CalculateNumWords(MaxBits);
1870 Вызывает AllocatorInstance.ResizeAllocation(PreviousNumWords,MaxWords,sizeof(uint32))
1871 Вызывает ClearPartialSlackBits()
```

<a id="sym-1208141"></a>

## TBitArray::SetBitNoCheck

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1874 · function

```
void TBitArray::SetBitNoCheck(int32 Index,bool Value)
```

AST · строки 1874–1879

```
1876 Объявляет — uint32& Word = GetData()[Index/NumBitsPerDWORD];
1877 Объявляет — uint32 BitOffset = (Index % NumBitsPerDWORD);
1878 Записывает в Word значение (Word & ~(1 << BitOffset)) | (((uint32)Value) << BitOffset)
```

<a id="sym-1208142"></a>

## TBitArray::ClearPartialSlackBits

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1884 · function

```
void TBitArray::ClearPartialSlackBits()
```

AST · строки 1884–1898

```
1889 Объявляет — const int32 UsedBits = NumBits % NumBitsPerDWORD;
1890 Если (UsedBits != 0)
1892   Объявляет — const int32 LastWordIndex = NumBits / NumBitsPerDWORD;
1893   Объявляет — const uint32 SlackMask = FullWordMask >> (NumBitsPerDWORD - UsedBits);
1895   Объявляет — uint32* LastWord = (GetData() + LastWordIndex);
1896   Записывает в *LastWord значение *LastWord & SlackMask
```

<a id="sym-1208143"></a>

## TBitArray::TSupportsFreezeMemoryImageHelper::WriteMemoryImage

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1903 · function

```
void TBitArray::TSupportsFreezeMemoryImageHelper::WriteMemoryImage(FMemoryImageWriter & Writer,const TBitArray &)
```

AST · строки 1903–1903

```
1903 Вызывает Writer.WriteBytes(TBitArray())
```

<a id="sym-1208144"></a>

## TBitArray::TSupportsFreezeMemoryImageHelper::WriteMemoryImage

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1909 · function

```
void TBitArray::TSupportsFreezeMemoryImageHelper::WriteMemoryImage(FMemoryImageWriter & Writer,const TBitArray & Object)
```

AST · строки 1909–1915

```
1911 Объявляет — const int32 NumWords = FMath::DivideAndRoundUp(Object.NumBits, NumBitsPerDWORD);
1912 Вызывает Object.AllocatorInstance.WriteMemoryImage(Writer, StaticGetTypeLayoutDesc<uint32>(), NumWords)
1913 Вызывает Writer.WriteBytes(Object.NumBits)
1914 Вызывает Writer.WriteBytes(Object.NumBits)
```

<a id="sym-1208145"></a>

## TBitArray::WriteMemoryImage

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1919 · function

```
void TBitArray::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 1919–1924

```
1921 Объявляет — static constexpr bool bSupportsFreezeMemoryImage = TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage;
1922 Вызывает checkf(!Writer.Is32BitTarget(), TEXT("TBitArray does not currently support freezing for 32bits"))
1923 Вызывает TSupportsFreezeMemoryImageHelper<bSupportsFreezeMemoryImage>::WriteMemoryImage(Writer, *this)
```

<a id="sym-1208146"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1930 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TBitArray<Allocator> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1930–1933

```
1932 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1208147"></a>

## DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1936 · prototype

```
DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT(template<typename Allocator>,TBitArray<Allocator>)
```

[Одноимённые определения макроса](macros.md#macro-370)

<a id="sym-1208148"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1939 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TBitArray<Allocator> & BitArray)
```

AST · строки 1939–1949

```
1941 Объявляет — uint32 NumWords = FBitSet::CalculateNumWords(BitArray.Num());
1942 Объявляет — uint32 Hash = NumWords;
1943 Объявляет — const uint32* Data = BitArray.GetData();
1944 Цикл — for (uint32 i = 0; i < NumWords; i++)
1946   Обновляет Hash операцией ^= с Data[i]
1948 Возвращает Hash
```

<a id="sym-1208149"></a>

## TConstSetBitIterator::TConstSetBitIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1958 · function

```
TConstSetBitIterator::TConstSetBitIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND)
```

AST · строки 1958–1969

```
1959 Инициализирует — : FRelativeBitReference(0) , Array (InArray) , UnvisitedBitMask (~0U) , CurrentBitIndex (0) , BaseBitIndex (0)
1965 Если (Array.Num())
1967   Вызывает FindFirstSetBit()
```

<a id="sym-1208150"></a>

## TConstSetBitIterator::TConstSetBitIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1971 · function

```
TConstSetBitIterator::TConstSetBitIterator(const TBitArray<Allocator> & InArray UE_LIFETIMEBOUND,int32 StartIndex)
```

AST · строки 1971–1983

```
1972 Инициализирует — : FRelativeBitReference(StartIndex) , Array (InArray) , UnvisitedBitMask ((~0U) << (StartIndex & (NumBitsPerDWORD - 1))) , CurrentBitIndex (StartIndex) , BaseBitIndex (StartIndex & ~(NumBitsPerDWORD - 1))
1978 Вызывает check(StartIndex >= 0 && StartIndex <= Array.Num())
1979 Если (StartIndex != Array.Num())
1981   Вызывает FindFirstSetBit()
```

<a id="sym-1208151"></a>

## TConstSetBitIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1986 · function

```
UE_FORCEINLINE_HINT TConstSetBitIterator & TConstSetBitIterator::operator ++()
```

Границы Ctags · строки 1986–1995

```
1989 Обновляет UnvisitedBitMask операцией &= с ~this->Mask
1992 Вызывает FindFirstSetBit()
1994 Возвращает *this
```

<a id="sym-1208152"></a>

## TConstSetBitIterator::operator ==

Source/Runtime/Core/Public/Containers/BitArray.h, строка 1997 · function

```
UE_FORCEINLINE_HINT bool TConstSetBitIterator::operator ==(const TConstSetBitIterator & Rhs) const
```

AST · строки 1997–2001

```
2000 Возвращает CurrentBitIndex == Rhs.CurrentBitIndex && &Array == &Rhs.Array
```

<a id="sym-1208153"></a>

## TConstSetBitIterator::operator !=

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2004 · function

```
UE_FORCEINLINE_HINT bool TConstSetBitIterator::operator !=(const TConstSetBitIterator & Rhs) const
```

AST · строки 2004–2007

```
2006 Возвращает !(*this == Rhs)
```

<a id="sym-1208154"></a>

## TConstSetBitIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2011 · function

```
UE_FORCEINLINE_HINT TConstSetBitIterator::operator bool() const
```

Границы Ctags · строки 2011–2014

```
2013 Возвращает CurrentBitIndex < Array.Num()
```

<a id="sym-1208155"></a>

## TConstSetBitIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2016 · function

```
UE_FORCEINLINE_HINT bool TConstSetBitIterator::operator !() const
```

AST · строки 2016–2019

```
2018 Возвращает !(bool)*this
```

<a id="sym-1208156"></a>

## TConstSetBitIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2022 · function

```
UE_FORCEINLINE_HINT int32 TConstSetBitIterator::GetIndex() const
```

AST · строки 2022–2025

```
2024 Возвращает CurrentBitIndex
```

<a id="sym-1208157"></a>

## TConstSetBitIterator::FindFirstSetBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2036 · function

```
void TConstSetBitIterator::FindFirstSetBit()
```

AST · строки 2036–2075

```
2038 Объявляет — const uint32* ArrayData = Array.GetData();
2039 Объявляет — const int32 ArrayNum = Array.Num();
2040 Объявляет — const int32 LastWordIndex = (ArrayNum - 1) / NumBitsPerDWORD;
2043 Объявляет — uint32 RemainingBitMask = ArrayData[this->WordIndex] & UnvisitedBitMask;
2044 Цикл с условием — while (!RemainingBitMask)
2046   Операция — ++this->WordIndex
2047   Обновляет BaseBitIndex операцией += с NumBitsPerDWORD
2048   Если (this->WordIndex > LastWordIndex)
2051     Записывает в CurrentBitIndex значение ArrayNum
2052     Завершает вызов без значения
2055   Записывает в RemainingBitMask значение ArrayData[this->WordIndex]
2056   Записывает в UnvisitedBitMask значение ~0u
2060 Объявляет — const uint32 NewRemainingBitMask = RemainingBitMask & (RemainingBitMask - 1);
2064 Записывает в this->Mask значение NewRemainingBitMask ^ RemainingBitMask
2067 Записывает в CurrentBitIndex значение BaseBitIndex + NumBitsPerDWORD - 1 - FMath::CountLeadingZeros(this->Mask)
2071 Если (CurrentBitIndex > ArrayNum)
2073   Записывает в CurrentBitIndex значение ArrayNum
```

<a id="sym-1208158"></a>

## TConstDualSetBitIterator::TConstDualSetBitIterator

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2087 · function

```
UE_FORCEINLINE_HINT TConstDualSetBitIterator::TConstDualSetBitIterator(const TBitArray<Allocator> & InArrayA,const TBitArray<OtherAllocator> & InArrayB,int32 StartIndex=0)
```

Границы Ctags · строки 2087–2102

```
2099 Вызывает check(ArrayA.Num() == ArrayB.Num())
2101 Вызывает FindFirstSetBit()
```

<a id="sym-1208159"></a>

## TConstDualSetBitIterator::operator ++

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2105 · function

```
UE_FORCEINLINE_HINT TConstDualSetBitIterator & TConstDualSetBitIterator::operator ++()
```

Границы Ctags · строки 2105–2117

```
2107 Вызывает checkSlow(ArrayA.Num() == ArrayB.Num())
2110 Обновляет UnvisitedBitMask операцией &= с ~this->Mask
2113 Вызывает FindFirstSetBit()
2115 Возвращает *this
```

<a id="sym-1208160"></a>

## TConstDualSetBitIterator::operator bool

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2120 · function

```
UE_FORCEINLINE_HINT TConstDualSetBitIterator::operator bool() const
```

Границы Ctags · строки 2120–2123

```
2122 Возвращает CurrentBitIndex < ArrayA.Num()
```

<a id="sym-1208161"></a>

## TConstDualSetBitIterator::operator !

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2125 · function

```
UE_FORCEINLINE_HINT bool TConstDualSetBitIterator::operator !() const
```

AST · строки 2125–2128

```
2127 Возвращает !(bool)*this
```

<a id="sym-1208162"></a>

## TConstDualSetBitIterator::GetIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2131 · function

```
UE_FORCEINLINE_HINT int32 TConstDualSetBitIterator::GetIndex() const
```

AST · строки 2131–2134

```
2133 Возвращает CurrentBitIndex
```

<a id="sym-1208163"></a>

## TConstDualSetBitIterator::FindFirstSetBit

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2146 · function

```
void TConstDualSetBitIterator::FindFirstSetBit()
```

AST · строки 2146–2210

```
2148 Объявляет — const uint32 EmptyArrayData = 0;
2149 Объявляет — const uint32* ArrayDataA = ArrayA.GetData();
2150 Если (!ArrayDataA)
2152   Записывает в ArrayDataA значение &EmptyArrayData
2154 Объявляет — const uint32* ArrayDataB = ArrayB.GetData();
2155 Если (!ArrayDataB)
2157   Записывает в ArrayDataB значение &EmptyArrayData
2161 Объявляет — uint32 RemainingBitMask;
2163 Если (Both)
2165   Записывает в RemainingBitMask значение ArrayDataA[this->WordIndex] & ArrayDataB[this->WordIndex] & UnvisitedBitMask
2167 Иначе
2169   Записывает в RemainingBitMask значение (ArrayDataA[this->WordIndex] | ArrayDataB[this->WordIndex]) & UnvisitedBitMask
2172 Цикл с условием — while(!RemainingBitMask)
2174   Операция — this->WordIndex++
2175   Обновляет BaseBitIndex операцией += с NumBitsPerDWORD
2176   Объявляет — const int32 LastWordIndex = (ArrayA.Num() - 1) / NumBitsPerDWORD;
2177   Если (this->WordIndex <= LastWordIndex)
2179     Если (Both)
2181       Записывает в RemainingBitMask значение ArrayDataA[this->WordIndex] & ArrayDataB[this->WordIndex]
2183     Иначе
2185       Записывает в RemainingBitMask значение ArrayDataA[this->WordIndex] | ArrayDataB[this->WordIndex]
2188     Записывает в UnvisitedBitMask значение ~0
2190   Иначе
2193     Записывает в CurrentBitIndex значение ArrayA.Num()
2194     Завершает вызов без значения
2196 Операция — ;
2199 Вызывает checkSlow(RemainingBitMask)
2202 Объявляет — const uint32 NewRemainingBitMask = RemainingBitMask & (RemainingBitMask - 1);
2206 Записывает в this->Mask значение NewRemainingBitMask ^ RemainingBitMask
2209 Записывает в CurrentBitIndex значение BaseBitIndex + NumBitsPerDWORD - 1 - FMath::CountLeadingZeros(this->Mask)
```

<a id="sym-1208164"></a>

## TScriptBitArray::TScriptBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2236 · function

```
TScriptBitArray::TScriptBitArray()
```

AST · строки 2236–2240

```
2237 Инициализирует — : NumBits(0) , MaxBits(0)
2239 Пустое тело функции.
```

<a id="sym-1208165"></a>

## TScriptBitArray::IsValidIndex

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2242 · function

```
bool TScriptBitArray::IsValidIndex(int32 Index) const
```

AST · строки 2242–2245

```
2244 Возвращает Index >= 0 && Index < NumBits
```

<a id="sym-1208166"></a>

## TScriptBitArray::operator []

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2247 · function

```
FBitReference TScriptBitArray::operator [](int32 Index)
```

AST · строки 2247–2251

```
2249 Вызывает check(IsValidIndex(Index))
2250 Возвращает FBitReference(GetData()[Index / NumBitsPerDWORD], 1 << (Index & (NumBitsPerDWORD - 1)))
```

<a id="sym-1208167"></a>

## TScriptBitArray::operator []

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2253 · function

```
FConstBitReference TScriptBitArray::operator [](int32 Index) const
```

AST · строки 2253–2257

```
2255 Вызывает check(IsValidIndex(Index))
2256 Возвращает FConstBitReference(GetData()[Index / NumBitsPerDWORD], 1 << (Index & (NumBitsPerDWORD - 1)))
```

<a id="sym-1208168"></a>

## TScriptBitArray::MoveAssign

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2259 · function

```
void TScriptBitArray::MoveAssign(DerivedType & Other)
```

AST · строки 2259–2266

```
2261 Вызывает checkSlow(this != &Other)
2262 Вызывает Empty(0)
2263 Вызывает AllocatorInstance.MoveToEmpty(Other.AllocatorInstance)
2264 Записывает в NumBits значение Other.NumBits
2264 Записывает в Other.NumBits значение 0
2265 Записывает в MaxBits значение Other.MaxBits
2265 Записывает в Other.MaxBits значение 0
```

<a id="sym-1208169"></a>

## TScriptBitArray::Empty

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2268 · function

```
void TScriptBitArray::Empty(int32 Slack=0)
```

AST · строки 2268–2279

```
2270 Записывает в NumBits значение 0
2272 Записывает в Slack значение FBitSet::CalculateNumWords(Slack) * NumBitsPerDWORD
2274 Если (MaxBits != Slack)
2276   Записывает в MaxBits значение Slack
2277   Вызывает Realloc(0)
```

<a id="sym-1208170"></a>

## TScriptBitArray::Add

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2281 · function

```
int32 TScriptBitArray::Add(const bool Value)
```

AST · строки 2281–2296

```
2283 Объявляет — const int32 Index = NumBits;
2284 Операция — NumBits++
2285 Если (NumBits > MaxBits)
2287   Вызывает ReallocGrow(NumBits - 1)
2289 Иначе
2289   Если ((Index % NumBitsPerDWORD) == 0)
2292     Записывает в GetData()[Index / NumBitsPerDWORD] значение 0
2294 Записывает в (*this)[Index] значение Value
2295 Возвращает Index
```

<a id="sym-1208171"></a>

## TScriptBitArray::CheckConstraints

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2306 · function

```
void TScriptBitArray::CheckConstraints()
```

AST · строки 2306–2324

```
2308 Операция — typedef TScriptBitArray ScriptType;
2309 Операция — typedef TBitArray<> RealType;
2312 Операция — static_assert(sizeof (ScriptType) == sizeof (RealType), "TScriptBitArray's size doesn't match TBitArray");
2313 Операция — static_assert(alignof(ScriptType) == alignof(RealType), "TScriptBitArray's alignment doesn't match TBitArray");
2316 Операция — static_assert(sizeof(DeclVal<ScriptType>().AllocatorInstance) == sizeof(DeclVal<RealType>().AllocatorInstance), "TScriptBitArray's AllocatorInstance member size does not match TBitArray's");
2317 Операция — static_assert(sizeof(DeclVal<ScriptType>().NumBits) == sizeof(DeclVal<RealType>().NumBits), "TScriptBitArray's NumBits member size does not match TBitArray's");
2318 Операция — static_assert(sizeof(DeclVal<ScriptType>().MaxBits) == sizeof(DeclVal<RealType>().MaxBits), "TScriptBitArray's MaxBits member size does not match TBitArray's");
2321 Операция — static_assert(STRUCT_OFFSET(ScriptType, AllocatorInstance) == STRUCT_OFFSET(RealType, AllocatorInstance), "TScriptBitArray's AllocatorInstance member offset does not match TBitArray's");
2322 Операция — static_assert(STRUCT_OFFSET(ScriptType, NumBits) == STRUCT_OFFSET(RealType, NumBits), "TScriptBitArray's NumBits member offset does not match TBitArray's");
2323 Операция — static_assert(STRUCT_OFFSET(ScriptType, MaxBits) == STRUCT_OFFSET(RealType, MaxBits), "TScriptBitArray's MaxBits member offset does not match TBitArray's");
```

<a id="sym-1208172"></a>

## TScriptBitArray::GetData

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2326 · function

```
UE_FORCEINLINE_HINT uint32 * TScriptBitArray::GetData()
```

AST · строки 2326–2329

```
2328 Возвращает (uint32*)AllocatorInstance.GetAllocation()
```

<a id="sym-1208173"></a>

## TScriptBitArray::GetData

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2331 · function

```
UE_FORCEINLINE_HINT const uint32 * TScriptBitArray::GetData() const
```

AST · строки 2331–2334

```
2333 Возвращает (const uint32*)AllocatorInstance.GetAllocation()
```

<a id="sym-1208174"></a>

## TScriptBitArray::Realloc

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2336 · function

```
FORCENOINLINE void TScriptBitArray::Realloc(int32 PreviousNumBits)
```

AST · строки 2336–2352

```
2338 Объявляет — const uint32 MaxWords = AllocatorInstance.CalculateSlackReserve( FBitSet::CalculateNumWords(MaxBits), sizeof(uint32) );
2342 Записывает в MaxBits значение MaxWords * NumBitsPerDWORD
2343 Объявляет — const uint32 PreviousNumWords = FBitSet::CalculateNumWords(PreviousNumBits);
2345 Вызывает AllocatorInstance.ResizeAllocation(PreviousNumWords, MaxWords, sizeof(uint32))
2347 Если (MaxWords && MaxWords > PreviousNumWords)
2350   Вызывает FMemory::Memzero((uint32*)AllocatorInstance.GetAllocation() + PreviousNumWords, (MaxWords - PreviousNumWords) * sizeof(uint32))
```

<a id="sym-1208175"></a>

## TScriptBitArray::ReallocGrow

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2353 · function

```
FORCENOINLINE void TScriptBitArray::ReallocGrow(int32 PreviousNumBits)
```

AST · строки 2353–2369

```
2356 Объявляет — const uint32 MaxWords = AllocatorInstance.CalculateSlackGrow( FBitSet::CalculateNumWords(NumBits), FBitSet::CalculateNumWords(MaxBits), sizeof(uint32) );
2361 Записывает в MaxBits значение MaxWords * NumBitsPerDWORD
2362 Объявляет — const uint32 PreviousNumWords = FBitSet::CalculateNumWords(PreviousNumBits);
2363 Вызывает AllocatorInstance.ResizeAllocation(PreviousNumWords, MaxWords, sizeof(uint32))
2364 Если (MaxWords && MaxWords > PreviousNumWords)
2367   Вызывает FMemory::Memzero((uint32*)AllocatorInstance.GetAllocation() + PreviousNumWords, (MaxWords - PreviousNumWords) * sizeof(uint32))
```

<a id="sym-1208176"></a>

## TScriptBitArray::TScriptBitArray

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2374 · function

```
TScriptBitArray::TScriptBitArray(const TScriptBitArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2374–2374

```
2374 Вызывает check(false)
```

<a id="sym-1208177"></a>

## TScriptBitArray::operator =

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2375 · function

```
void TScriptBitArray::operator =(const TScriptBitArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2375–2375

```
2375 Вызывает check(false)
```

<a id="sym-1208178"></a>

## operator <<

Source/Runtime/Core/Public/Containers/BitArray.h, строка 2393 · function

```
FArchive & operator <<(FArchive & Ar,TBitArray<Allocator> & BitArray)
```

Границы Ctags · строки 2393–2397

```
2395 Вызывает BitArray.Serialize(Ar)
2396 Возвращает Ar
```

<a id="sym-1208179"></a>

## UE4ChunkedArray_Private::TChunkedArrayIterator::operator *

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 21 · function

```
ElementType & UE4ChunkedArray_Private::TChunkedArrayIterator::operator *() const
```

Границы Ctags · строки 21–24

```
23 Возвращает (*Chunk)->Elements[ElementIndex]
```

<a id="sym-1208180"></a>

## UE4ChunkedArray_Private::TChunkedArrayIterator::operator ++

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 26 · function

```
void UE4ChunkedArray_Private::TChunkedArrayIterator::operator ++()
```

AST · строки 26–36

```
28 Операция — ++ElementIndex
29 Если (ElementIndex >= NumElementsPerChunk)
31   Записывает в ElementIndex значение 0
32   Операция — ++Chunk
35 Операция — ++Count
```

<a id="sym-1208181"></a>

## UE4ChunkedArray_Private::TChunkedArrayIterator::operator !=

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 38 · function

```
bool UE4ChunkedArray_Private::TChunkedArrayIterator::operator !=(const TChunkedArrayIterator & Rhs) const
```

Результат определяет оператор < для левого операнда Count и правого операнда Rhs.Count.

AST · строки 38–41

```
40 Возвращает Count < Rhs.Count
```

<a id="sym-1208182"></a>

## operator new

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 51 · prototype

```
void * operator new(size_t Size,TChunkedArray<T,TargetBytesPerChunk,AllocatorType> & ChunkedArray)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208215)

<a id="sym-1208183"></a>

## TChunkedArray::TChunkedArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 62 · function

```
TChunkedArray::TChunkedArray(int32 InNumElements=0)
```

AST · строки 62–74

```
62 Инициализирует — : NumElements(InNumElements)
66 Объявляет — const int32 NumChunks = (NumElements + NumElementsPerChunk - 1) / NumElementsPerChunk;
69 Вызывает Chunks.Empty(NumChunks)
70 Цикл — for(int32 ChunkIndex = 0;ChunkIndex < NumChunks;ChunkIndex++)
72   Вызывает Chunks.Add(new FChunk)
```

<a id="sym-1208184"></a>

## TChunkedArray::Move

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 78 · function

```
void TChunkedArray::Move(ArrayType & ToArray,ArrayType & FromArray)
```

AST · строки 78–83

```
80 Записывает в ToArray.Chunks значение (ChunksType&&)FromArray.Chunks
81 Записывает в ToArray.NumElements значение FromArray.NumElements
82 Записывает в FromArray.NumElements значение 0
```

<a id="sym-1208185"></a>

## TChunkedArray::TChunkedArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 86 · function

```
TChunkedArray::TChunkedArray(TChunkedArray && Other)
```

Передаёт управление this->Move с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает this->Move(*this, Other)
```

<a id="sym-1208186"></a>

## TChunkedArray::operator =

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 91 · function

```
TChunkedArray & TChunkedArray::operator =(TChunkedArray && Other)
```

Границы Ctags · строки 91–99

```
93 Если (this != &Other)
95   Вызывает this->Move(*this, Other)
98 Возвращает *this
```

<a id="sym-1208187"></a>

## TChunkedArray::~TChunkedArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 101 · function

```
TChunkedArray::~TChunkedArray()
```

Передаёт управление UE_STATIC_ASSERT_WARN с аргументами TIsTriviallyRelocatable_V<InElementType>, "TChunkedArray can only be used with trivially relocatable types". Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TChunkedArray can only be used with trivially relocatable types")
```

<a id="sym-1208188"></a>

## TChunkedArray::TChunkedArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 106 · prototype

```
TChunkedArray::TChunkedArray(const TChunkedArray &)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208189"></a>

## TChunkedArray::operator =

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 107 · prototype

```
TChunkedArray & TChunkedArray::operator =(const TChunkedArray &)
```

Явное объявление · строки 107–107

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208190"></a>

## TChunkedArray::TChunkedArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 115 · function

```
TChunkedArray::TChunkedArray(FIntrusiveUnsetOptionalState)
```

AST · строки 115–118

```
116 Инициализирует — : NumElements(-1)
117 Пустое тело функции.
```

<a id="sym-1208191"></a>

## TChunkedArray::operator ==

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 119 · function

```
bool TChunkedArray::operator ==(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда -1.

AST · строки 119–122

```
121 Возвращает NumElements == -1
```

<a id="sym-1208192"></a>

## TChunkedArray::operator ()

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 128 · function

```
ElementType & TChunkedArray::operator ()(int32 ElementIndex)
```

Границы Ctags · строки 128–133

```
130 Объявляет — const uint32 ChunkIndex = ElementIndex / NumElementsPerChunk;
131 Объявляет — const uint32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
132 Возвращает Chunks[ChunkIndex].Elements[ChunkElementIndex]
```

<a id="sym-1208193"></a>

## TChunkedArray::operator ()

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 134 · function

```
const ElementType & TChunkedArray::operator ()(int32 ElementIndex) const
```

Границы Ctags · строки 134–139

```
136 Объявляет — const int32 ChunkIndex = ElementIndex / NumElementsPerChunk;
137 Объявляет — const int32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
138 Возвращает Chunks[ChunkIndex].Elements[ChunkElementIndex]
```

<a id="sym-1208194"></a>

## TChunkedArray::operator []

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 140 · function

```
ElementType & TChunkedArray::operator [](int32 ElementIndex)
```

Границы Ctags · строки 140–145

```
142 Объявляет — const uint32 ChunkIndex = ElementIndex / NumElementsPerChunk;
143 Объявляет — const uint32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
144 Возвращает Chunks[ChunkIndex].Elements[ChunkElementIndex]
```

<a id="sym-1208195"></a>

## TChunkedArray::operator []

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 146 · function

```
const ElementType & TChunkedArray::operator [](int32 ElementIndex) const
```

Границы Ctags · строки 146–151

```
148 Объявляет — const int32 ChunkIndex = ElementIndex / NumElementsPerChunk;
149 Объявляет — const int32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
150 Возвращает Chunks[ChunkIndex].Elements[ChunkElementIndex]
```

<a id="sym-1208196"></a>

## TChunkedArray::IsEmpty

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 159 · function

```
bool TChunkedArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 159–162

```
161 Возвращает NumElements == 0
```

<a id="sym-1208197"></a>

## TChunkedArray::Num

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 164 · function

```
int32 TChunkedArray::Num() const
```

AST · строки 164–167

```
166 Возвращает NumElements
```

<a id="sym-1208198"></a>

## TChunkedArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 169 · function

```
SIZE_T TChunkedArray::GetAllocatedSize(void) const
```

Возвращает результат Chunks.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Chunks.GetAllocatedSize()
```

<a id="sym-1208199"></a>

## TChunkedArray::IsValidIndex

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 182 · function

```
UE_FORCEINLINE_HINT bool TChunkedArray::IsValidIndex(int32 Index) const
```

AST · строки 182–185

```
184 Возвращает Index >= 0 && Index < NumElements
```

<a id="sym-1208200"></a>

## TChunkedArray::AddElement

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 193 · function

```
int32 TChunkedArray::AddElement(ElementType && Item)
```

AST · строки 193–197

```
195 Операция — new(*this) ElementType(MoveTempIfPossible(Item))
196 Возвращает this->NumElements - 1
```

<a id="sym-1208201"></a>

## TChunkedArray::AddElement

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 205 · function

```
int32 TChunkedArray::AddElement(const ElementType & Item)
```

AST · строки 205–209

```
207 Операция — new(*this) ElementType(Item)
208 Возвращает this->NumElements - 1
```

<a id="sym-1208202"></a>

## TChunkedArray::Emplace

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 218 · function

```
int32 TChunkedArray::Emplace(ArgsType &&...Args)
```

AST · строки 218–222

```
220 Операция — new(*this) ElementType(Forward<ArgsType>(Args)...)
221 Возвращает this->NumElements - 1
```

<a id="sym-1208203"></a>

## TChunkedArray::operator +=

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 230 · function

```
TChunkedArray & TChunkedArray::operator +=(const TArray<ElementType> & Other)
```

Границы Ctags · строки 230–240

```
232 Если ( (UPTRINT*)this != (UPTRINT*)&Other )
234   Перебор — for( const auto& It : Other )
236     Вызывает AddElement(It)
239 Возвращает *this
```

<a id="sym-1208204"></a>

## TChunkedArray::operator +=

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 242 · function

```
TChunkedArray & TChunkedArray::operator +=(const TChunkedArray & Other)
```

Границы Ctags · строки 242–252

```
244 Если ( (UPTRINT*)this != (UPTRINT*)&Other )
246   Цикл — for( int32 Index = 0; Index < Other.Num(); ++Index )
248     Вызывает AddElement(Other[Index])
251 Возвращает *this
```

<a id="sym-1208205"></a>

## TChunkedArray::Add

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 254 · function

```
int32 TChunkedArray::Add(int32 Count=1)
```

AST · строки 254–269

```
256 Вызывает check(Count>=0)
257 Вызывает checkSlow(NumElements>=0)
259 Объявляет — const int32 OldNum = NumElements;
260 Объявляет — const int32 NewNumElements = OldNum + Count;
261 Объявляет — const int32 NewNumChunks = (NewNumElements + NumElementsPerChunk - 1)/NumElementsPerChunk;
262 Записывает в NumElements значение NewNumElements
263 Цикл — for (int32 NumChunks = Chunks.Num(); NumChunks < NewNumChunks; ++NumChunks)
265   Вызывает Chunks.Add(new FChunk)
268 Возвращает OldNum
```

<a id="sym-1208206"></a>

## TChunkedArray::CopyToLinearArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 272 · function

```
void TChunkedArray::CopyToLinearArray(TArray<ElementType,OtherAllocator> & DestinationArray)
```

AST · строки 272–288

```
274 Если (NumElements > 0)
276   Объявляет — int32 OriginalNumElements = DestinationArray.Num();
277   Вызывает DestinationArray.AddUninitialized(NumElements)
278   Объявляет — InElementType* CopyDestPtr = &DestinationArray[OriginalNumElements];
280   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ChunkIndex++)
282     Объявляет — const int32 NumElementsInCurrentChunk = FMath::Min<int32>(NumElements - ChunkIndex * NumElementsPerChunk, NumElementsPerChunk);
283     Вызывает check(NumElementsInCurrentChunk > 0)
284     Вызывает ConstructItems<ElementType>(CopyDestPtr, &Chunks[ChunkIndex].Elements[0], NumElementsInCurrentChunk)
285     Обновляет CopyDestPtr операцией += с NumElementsInCurrentChunk
```

<a id="sym-1208207"></a>

## TChunkedArray::MoveToLinearArray

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 291 · function

```
void TChunkedArray::MoveToLinearArray(TArray<ElementType,OtherAllocator> & DestinationArray)
```

AST · строки 291–309

```
293 Если (NumElements > 0)
295   Объявляет — int32 OriginalNumElements = DestinationArray.Num();
296   Вызывает DestinationArray.AddUninitialized(NumElements)
297   Объявляет — InElementType* CopyDestPtr = &DestinationArray[OriginalNumElements];
299   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ChunkIndex++)
301     Объявляет — const int32 NumElementsInCurrentChunk = FMath::Min<int32>(NumElements - ChunkIndex * NumElementsPerChunk, NumElementsPerChunk);
302     Вызывает check(NumElementsInCurrentChunk > 0)
303     Вызывает MoveConstructItems<ElementType>(CopyDestPtr, &Chunks[ChunkIndex].Elements[0], NumElementsInCurrentChunk)
304     Обновляет CopyDestPtr операцией += с NumElementsInCurrentChunk
307   Вызывает Empty()
```

<a id="sym-1208208"></a>

## TChunkedArray::Empty

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 311 · function

```
void TChunkedArray::Empty(int32 Slack=0)
```

AST · строки 311–317

```
314 Объявляет — const int32 NumChunks = (Slack + NumElementsPerChunk - 1) / NumElementsPerChunk;
315 Вызывает Chunks.Empty(NumChunks)
316 Записывает в NumElements значение 0
```

<a id="sym-1208209"></a>

## TChunkedArray::Reserve

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 325 · function

```
void TChunkedArray::Reserve(int32 Number)
```

AST · строки 325–330

```
328 Объявляет — const int32 NumChunks = (Number + NumElementsPerChunk - 1) / NumElementsPerChunk;
329 Вызывает Chunks.Reserve(NumChunks)
```

<a id="sym-1208210"></a>

## TChunkedArray::Shrink

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 332 · function

```
void TChunkedArray::Shrink()
```

Передаёт управление Chunks.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Chunks.Shrink()
```

<a id="sym-1208211"></a>

## TChunkedArray::begin

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 360 · function

```
FIterType TChunkedArray::begin()
```

AST · строки 360–363

```
362 Возвращает FIterType{Chunks.GetData()}
```

<a id="sym-1208212"></a>

## TChunkedArray::begin

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 365 · function

```
FConstIterType TChunkedArray::begin() const
```

AST · строки 365–368

```
367 Возвращает FConstIterType{Chunks.GetData()}
```

<a id="sym-1208213"></a>

## TChunkedArray::end

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 370 · function

```
FIterType TChunkedArray::end()
```

AST · строки 370–373

```
372 Возвращает FIterType{nullptr, uint32(NumElements)}
```

<a id="sym-1208214"></a>

## TChunkedArray::end

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 375 · function

```
FConstIterType TChunkedArray::end() const
```

AST · строки 375–378

```
377 Возвращает FConstIterType{nullptr, uint32(NumElements)}
```

<a id="sym-1208215"></a>

## operator new

Source/Runtime/Core/Public/Containers/ChunkedArray.h, строка 384 · function

```
void * operator new(size_t Size,TChunkedArray<T,TargetBytesPerChunk,AllocatorType> & ChunkedArray)
```

AST · строки 384–389

```
386 Вызывает check(Size == sizeof(T))
387 Объявляет — const int32 Index = ChunkedArray.Add(1);
388 Возвращает &ChunkedArray(Index)
```

<a id="sym-1208216"></a>

## TCircularBuffer::TCircularBuffer

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 27 · function

```
TCircularBuffer::TCircularBuffer(uint32 Capacity)
```

AST · строки 27–33

```
29 Вызывает checkSlow(Capacity <= 0x40000000U)
31 Вызывает Elements.AddZeroed(FMath::RoundUpToPowerOfTwo(Capacity))
32 Записывает в IndexMask значение Elements.Num() - 1
```

<a id="sym-1208217"></a>

## TCircularBuffer::TCircularBuffer

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 41 · function

```
TCircularBuffer::TCircularBuffer(uint32 Capacity,const ElementType & InitialValue)
```

AST · строки 41–47

```
43 Вызывает checkSlow(Capacity <= 0x40000000U)
45 Вызывает Elements.Init(InitialValue, FMath::RoundUpToPowerOfTwo(Capacity))
46 Записывает в IndexMask значение Elements.Num() - 1
```

<a id="sym-1208218"></a>

## TCircularBuffer::operator []

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 56 · function

```
UE_FORCEINLINE_HINT ElementType & TCircularBuffer::operator [](uint32 Index)
```

Границы Ctags · строки 56–59

```
58 Возвращает Elements[Index & IndexMask]
```

<a id="sym-1208219"></a>

## TCircularBuffer::operator []

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 66 · function

```
UE_FORCEINLINE_HINT const ElementType & TCircularBuffer::operator [](uint32 Index) const
```

Границы Ctags · строки 66–69

```
68 Возвращает Elements[Index & IndexMask]
```

<a id="sym-1208220"></a>

## TCircularBuffer::Capacity

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 78 · function

```
UE_FORCEINLINE_HINT uint32 TCircularBuffer::Capacity() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Elements.Num()
```

<a id="sym-1208221"></a>

## TCircularBuffer::GetNextIndex

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 89 · function

```
UE_FORCEINLINE_HINT uint32 TCircularBuffer::GetNextIndex(uint32 CurrentIndex) const
```

AST · строки 89–92

```
91 Возвращает ((CurrentIndex + 1) & IndexMask)
```

<a id="sym-1208222"></a>

## TCircularBuffer::GetPreviousIndex

Source/Runtime/Core/Public/Containers/CircularBuffer.h, строка 100 · function

```
UE_FORCEINLINE_HINT uint32 TCircularBuffer::GetPreviousIndex(uint32 CurrentIndex) const
```

AST · строки 100–103

```
102 Возвращает ((CurrentIndex - 1) & IndexMask)
```

<a id="sym-1208223"></a>

## TCircularQueue::TCircularQueue

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 35 · function

```
TCircularQueue::TCircularQueue(uint32 CapacityPlusOne)
```

AST · строки 35–39

```
36 Инициализирует — : Buffer(CapacityPlusOne) , Head(0) , Tail(0)
39 Пустое тело функции.
```

<a id="sym-1208224"></a>

## TCircularQueue::Count

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 51 · function

```
uint32 TCircularQueue::Count() const
```

AST · строки 51–61

```
53 Объявляет — int32 Count = Tail.Load() - Head.Load();
55 Если (Count < 0)
57   Обновляет Count операцией += с Buffer.Capacity()
60 Возвращает (uint32)Count
```

<a id="sym-1208225"></a>

## TCircularQueue::Dequeue

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 70 · function

```
bool TCircularQueue::Dequeue(FElementType & OutElement)
```

AST · строки 70–83

```
72 Объявляет — const uint32 CurrentHead = Head.Load();
74 Если (CurrentHead != Tail.Load())
76   Записывает в OutElement значение MoveTemp(Buffer[CurrentHead])
77   Вызывает Head.Store(Buffer.GetNextIndex(CurrentHead))
79   Возвращает true
82 Возвращает false
```

<a id="sym-1208226"></a>

## TCircularQueue::Dequeue

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 91 · function

```
bool TCircularQueue::Dequeue()
```

AST · строки 91–103

```
93 Объявляет — const uint32 CurrentHead = Head.Load();
95 Если (CurrentHead != Tail.Load())
97   Вызывает Head.Store(Buffer.GetNextIndex(CurrentHead))
99   Возвращает true
102 Возвращает false
```

<a id="sym-1208227"></a>

## TCircularQueue::Empty

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 111 · function

```
void TCircularQueue::Empty()
```

AST · строки 111–114

```
113 Вызывает Head.Store(Tail.Load())
```

<a id="sym-1208228"></a>

## TCircularQueue::Enqueue

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 123 · function

```
bool TCircularQueue::Enqueue(const FElementType & Element)
```

AST · строки 123–137

```
125 Объявляет — const uint32 CurrentTail = Tail.Load();
126 Объявляет — uint32 NewTail = Buffer.GetNextIndex(CurrentTail);
128 Если (NewTail != Head.Load())
130   Записывает в Buffer[CurrentTail] значение Element
131   Вызывает Tail.Store(NewTail)
133   Возвращает true
136 Возвращает false
```

<a id="sym-1208229"></a>

## TCircularQueue::Enqueue

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 146 · function

```
bool TCircularQueue::Enqueue(FElementType && Element)
```

AST · строки 146–160

```
148 Объявляет — const uint32 CurrentTail = Tail.Load();
149 Объявляет — uint32 NewTail = Buffer.GetNextIndex(CurrentTail);
151 Если (NewTail != Head.Load())
153   Записывает в Buffer[CurrentTail] значение MoveTemp(Element)
154   Вызывает Tail.Store(NewTail)
156   Возвращает true
159 Возвращает false
```

<a id="sym-1208230"></a>

## TCircularQueue::IsEmpty

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 171 · function

```
UE_FORCEINLINE_HINT bool TCircularQueue::IsEmpty() const
```

AST · строки 171–174

```
173 Возвращает (Head.Load() == Tail.Load())
```

<a id="sym-1208231"></a>

## TCircularQueue::IsFull

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 185 · function

```
bool TCircularQueue::IsFull() const
```

AST · строки 185–188

```
187 Возвращает (Buffer.GetNextIndex(Tail.Load()) == Head.Load())
```

<a id="sym-1208232"></a>

## TCircularQueue::Peek

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 197 · function

```
bool TCircularQueue::Peek(FElementType & OutItem) const
```

AST · строки 197–209

```
199 Объявляет — const uint32 CurrentHead = Head.Load();
201 Если (CurrentHead != Tail.Load())
203   Записывает в OutItem значение Buffer[CurrentHead]
205   Возвращает true
208 Возвращает false
```

<a id="sym-1208233"></a>

## TCircularQueue::Peek

Source/Runtime/Core/Public/Containers/CircularQueue.h, строка 218 · function

```
const FElementType * TCircularQueue::Peek() const
```

AST · строки 218–228

```
220 Объявляет — const uint32 CurrentHead = Head.Load();
222 Если (CurrentHead != Tail.Load())
224   Возвращает &Buffer[CurrentHead]
227 Возвращает nullptr
```

<a id="sym-1208234"></a>

## TClosableMpscQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 19 · prototype

```
TClosableMpscQueue::UE_NONCOPYABLE(TClosableMpscQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1208235"></a>

## TClosableMpscQueue::TClosableMpscQueue

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 21 · prototype

```
TClosableMpscQueue::TClosableMpscQueue()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208236"></a>

## TClosableMpscQueue::~TClosableMpscQueue

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 23 · function

```
TClosableMpscQueue::~TClosableMpscQueue()
```

AST · строки 23–38

```
25 Если (Head.load(std::memory_order_relaxed) == nullptr)
27   Завершает вызов без значения
30 Объявляет — FNode* Tail = Sentinel.Next.load(std::memory_order_relaxed);
31 Цикл с условием — while (Tail != nullptr)
33   Объявляет — FNode* Next = Tail->Next.load(std::memory_order_relaxed);
34   Вызывает DestructItem((T*)&Tail->Value)
35   Операция — delete Tail
36   Записывает в Tail значение Next
```

<a id="sym-1208237"></a>

## TClosableMpscQueue::Enqueue

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 44 · function

```
bool TClosableMpscQueue::Enqueue(ArgTypes &&...Args)
```

AST · строки 44–69

```
46 Объявляет — FNode* Prev = Head.load(std::memory_order_acquire);
47 Если (Prev == nullptr)
49   Возвращает false
52 Объявляет — FNode* New = new FNode;
53 Операция — ::new ((void*)&New->Value) T(Forward<ArgTypes>(Args)...)
55 Цикл с условием — while (!Head.compare_exchange_weak(Prev, New, std::memory_order_release) && Prev != nullptr) // linearisation point
59 Если (Prev == nullptr)
61   Вызывает DestructItem((T*)&New->Value)
62   Операция — delete New
63   Возвращает false
66 Вызывает Prev->Next.store(New, std::memory_order_release)
68 Возвращает true
```

<a id="sym-1208238"></a>

## TClosableMpscQueue::Close

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 77 · function

```
bool TClosableMpscQueue::Close(const F & Consumer)
```

AST · строки 77–89

```
79 Объявляет — FNode* Tail = &Sentinel;
82 Объявляет — FNode* const Head_Local = Head.exchange(nullptr, std::memory_order_acq_rel);
86 Вызывает Close_NonMember(Head_Local, Tail, Consumer)
88 Возвращает Head_Local != nullptr
```

<a id="sym-1208239"></a>

## TClosableMpscQueue::IsClosed

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 91 · function

```
bool TClosableMpscQueue::IsClosed() const
```

AST · строки 91–94

```
93 Возвращает Head.load(std::memory_order_relaxed) == nullptr
```

<a id="sym-1208240"></a>

## TClosableMpscQueue::Close_NonMember

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 108 · function

```
void TClosableMpscQueue::Close_NonMember(FNode * Head,FNode * Tail,const F & Consumer)
```

AST · строки 108–146

```
110 Если (Head == Tail /* empty */ || Head == nullptr /* already closed */)
112   Завершает вызов без значения
115 Объявляет — auto GetNext = [](FNode* Node) { FNode* Next; // producers can be still updating `Next`, we need to loop until we detect that the list is fully linked do { Next = Node->Next.load(std::memory_order_relaxed); } while (Next == nullptr); // <- This loop has the potential for live locking if enqueue was not completed (e.g was running at lower priority) return Next; };
128 Записывает в Tail значение GetNext(Tail)
130 Объявляет — auto Consume = [&Consumer](FNode* Node) { T* ValuePtr = (T*)&Node->Value; Consumer(MoveTemp(*ValuePtr)); DestructItem(ValuePtr); delete Node; };
138 Цикл с условием — while (Tail != Head)
140   Объявляет — FNode* Next = GetNext(Tail);
141   Вызывает Consume(Tail)
142   Записывает в Tail значение Next
145 Вызывает Consume(Head)
```

<a id="sym-1208241"></a>

## TClosableMpscQueue::Close_NonMember::__anona00d9fb60102

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 116 · function

```
TClosableMpscQueue::Close_NonMember::__anona00d9fb60102(FNode* Node)
```

Лямбда AST · строки 116–125

```
115 Захват лямбды — []
117 Объявляет — FNode* Next;
119 Тело цикла — do
121   Записывает в Next значение Node->Next.load(std::memory_order_relaxed)
119 Условие продолжения — (Next == nullptr)
124 Возвращает Next
```

<a id="sym-1208242"></a>

## TClosableMpscQueue::Close_NonMember::__anona00d9fb60202

Source/Runtime/Core/Public/Containers/ClosableMpscQueue.h, строка 131 · function

```
TClosableMpscQueue::Close_NonMember::__anona00d9fb60202(FNode* Node)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [&Consumer]
132 Объявляет — T* ValuePtr = (T*)&Node->Value;
133 Вызывает Consumer(MoveTemp(*ValuePtr))
134 Вызывает DestructItem(ValuePtr)
135 Операция — delete Node
```

<a id="sym-1208243"></a>

## UE::Core::CompactHashTable::Private::FindLookupEntry

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 35 · function

```
IndexType * UE::Core::CompactHashTable::Private::FindLookupEntry(const uint32 Index,const uint32 Key,IndexType * HashData,const uint32 HashCount,IndexType * NextIndexData,const uint32 NextIndexCount,const TCHAR * Context)
```

AST · строки 35–49

```
37 Объявляет — const uint32 HashIndex = Key & (HashCount - 1);
39 Цикл — for (IndexType* Lookup = &HashData[HashIndex]; *Lookup < NextIndexCount; Lookup = &NextIndexData[*Lookup])
41   Если (*Lookup == Index)
43     Возвращает Lookup
47 Вызывает checkf(false, TEXT("Failed to find lookup entry from set from: %s."), Context)
48 Возвращает nullptr
```

<a id="sym-1208244"></a>

## UE::Core::CompactHashTable::GetTypeSize

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 55 · function

```
UE_FORCEINLINE_HINT uint32 UE::Core::CompactHashTable::GetTypeSize(uint32 IndexCount)
```

AST · строки 55–58

```
57 Возвращает 1 + int(IndexCount > 0xff) + int(IndexCount > 0xffff) * 2
```

<a id="sym-1208245"></a>

## UE::Core::CompactHashTable::GetTypeShift

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 60 · function

```
UE_FORCEINLINE_HINT uint32 UE::Core::CompactHashTable::GetTypeShift(uint32 IndexCount)
```

AST · строки 60–63

```
62 Возвращает 0 + int(IndexCount > 0xff) + int(IndexCount > 0xffff)
```

<a id="sym-1208246"></a>

## UE::Core::CompactHashTable::GetMemoryRequiredInBytes

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 65 · function

```
UE_FORCEINLINE_HINT size_t UE::Core::CompactHashTable::GetMemoryRequiredInBytes(uint32 IndexCount,uint32 HashCount)
```

AST · строки 65–68

```
67 Возвращает (((size_t)IndexCount * UE::Core::Private::CompactSetAllocatorHelpers::KeyStorageMultiplier) + HashCount) << GetTypeShift(IndexCount)
```

<a id="sym-1208247"></a>

## UE::Core::CompactHashTable::GetMemoryAlignment

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 70 · function

```
UE_FORCEINLINE_HINT size_t UE::Core::CompactHashTable::GetMemoryAlignment()
```

AST · строки 70–73

```
72 Возвращает 4
```

<a id="sym-1208248"></a>

## UE::Core::CompactHashTable::IndexTypeToSizeType

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 76 · function

```
UE_FORCEINLINE_HINT uint32 UE::Core::CompactHashTable::IndexTypeToSizeType(const IndexType Index)
```

AST · строки 76–88

```
78 Если (sizeof(IndexType) == 4)
80   Возвращает Index
82 Иначе
85   Объявляет — constexpr IndexType InvalidIndex = (IndexType)INDEX_NONE;
86   Возвращает Index == InvalidIndex ? (uint32)INDEX_NONE : (uint32)Index
```

<a id="sym-1208249"></a>

## UE::Core::CompactHashTable::GetHashCount

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 91 · function

```
uint32 UE::Core::CompactHashTable::GetHashCount(uint32 NumElements)
```

AST · строки 91–104

```
93 Если (!NumElements)
95   Возвращает 0
97 Если (NumElements < 8)
99   Возвращает 4
103 Возвращает FGenericPlatformMath::RoundUpToPowerOfTwo(NumElements / 2 + 1)
```

<a id="sym-1208250"></a>

## UE::Core::CompactHashTable::GetFirst

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 108 · function

```
uint32 UE::Core::CompactHashTable::GetFirst(uint32 Key,const IndexType * HashData,const uint32 HashCount)
```

AST · строки 108–112

```
110 Объявляет — const uint32 HashIndex = Key & (HashCount - 1);
111 Возвращает IndexTypeToSizeType(HashData[HashIndex])
```

<a id="sym-1208251"></a>

## UE::Core::CompactHashTable::GetFirstByIndex

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 116 · function

```
uint32 UE::Core::CompactHashTable::GetFirstByIndex(uint32 HashIndex,const IndexType * HashData,const uint32 HashCount)
```

AST · строки 116–120

```
118 Вызывает checkSlow(HashIndex < HashCount)
119 Возвращает IndexTypeToSizeType(HashData[HashIndex])
```

<a id="sym-1208252"></a>

## UE::Core::CompactHashTable::GetNext

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 124 · function

```
uint32 UE::Core::CompactHashTable::GetNext(uint32 Index,const IndexType * NextIndexData,const uint32 NextIndexCount)
```

AST · строки 124–128

```
126 Вызывает checkSlow(Index < NextIndexCount)
127 Возвращает IndexTypeToSizeType(NextIndexData[Index])
```

<a id="sym-1208253"></a>

## UE::Core::CompactHashTable::Find

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 132 · function

```
uint32 UE::Core::CompactHashTable::Find(uint32 Key,const IndexType * HashData,const uint32 HashCount,const IndexType * NextIndexData,const uint32 NextIndexCount,const PredicateType & Predicate)
```

AST · строки 132–144

```
134 Цикл — for (IndexType ElementIndex = HashData[Key & (HashCount - 1)]; ElementIndex != (IndexType)INDEX_NONE; ElementIndex = NextIndexData[ElementIndex])
136   Если (Predicate(ElementIndex))
139     Возвращает ElementIndex
141   Вызывает checkSlow(ElementIndex < NextIndexCount)
143 Возвращает INDEX_NONE
```

<a id="sym-1208254"></a>

## UE::Core::CompactHashTable::Add

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 148 · function

```
void UE::Core::CompactHashTable::Add(uint32 Index,uint32 Key,IndexType * HashData,const uint32 HashCount,IndexType * NextIndexData,const uint32 NextIndexCount)
```

AST · строки 148–155

```
150 Вызывает checkSlow(Index < NextIndexCount)
152 Объявляет — const uint32 HashIndex = Key & (HashCount - 1);
153 Записывает в NextIndexData[Index] значение HashData[HashIndex]
154 Записывает в HashData[HashIndex] значение (IndexType)Index
```

<a id="sym-1208255"></a>

## UE::Core::CompactHashTable::Remove

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 161 · function

```
uint32 UE::Core::CompactHashTable::Remove(const uint32 Index,const uint32 Key,const uint32 LastIndex,uint32 OptLastKey,IndexType * HashData,const uint32 HashCount,IndexType * NextIndexData,const uint32 NextIndexCount)
```

AST · строки 161–181

```
163 Вызывает checkSlow(LastIndex < NextIndexCount && Index <= LastIndex)
166 Объявляет — IndexType* LookupEntry = UE::Core::CompactHashTable::Private::FindLookupEntry<IndexType>(Index, Key, HashData, HashCount, NextIndexData, NextIndexCount, TEXT("Remove initial lookup"));
167 Записывает в *LookupEntry значение NextIndexData[Index]
169 Если (Index != LastIndex)
172   Объявляет — IndexType* LastLookupEntry = UE::Core::CompactHashTable::Private::FindLookupEntry<IndexType>(LastIndex, OptLastKey, HashData, HashCount, NextIndexData, NextIndexCount, TEXT("Remove last element lookup"));
173   Записывает в *LastLookupEntry значение (IndexType)Index
176   Записывает в NextIndexData[Index] значение NextIndexData[LastIndex]
180 Возвращает IndexTypeToSizeType(*LookupEntry)
```

<a id="sym-1208256"></a>

## UE::Core::CompactHashTable::RemoveStable

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 187 · function

```
uint32 UE::Core::CompactHashTable::RemoveStable(const uint32 Index,const uint32 Key,IndexType * HashData,const uint32 HashCount,IndexType * NextIndexData,const uint32 NextIndexCount)
```

AST · строки 187–236

```
189 Вызывает checkSlow(Index < NextIndexCount)
191 Объявляет — constexpr IndexType InvalidIndex = (IndexType)INDEX_NONE;
194 Объявляет — auto FixIndex = [Index](IndexType& TestIndex) { if (TestIndex != InvalidIndex && TestIndex > Index) { --TestIndex; } };
202 Объявляет — IndexType* LookupEntry = UE::Core::CompactHashTable::Private::FindLookupEntry<IndexType>(Index, Key, HashData, HashCount, NextIndexData, NextIndexCount, TEXT("Remove stable"));
203 Записывает в *LookupEntry значение NextIndexData[Index]
204 Вызывает FixIndex(*LookupEntry)
207 Объявляет — const uint32 NextIndex = IndexTypeToSizeType(*LookupEntry);
210 Цикл — for (uint32 HashIndex = 0; HashIndex < HashCount; ++HashIndex)
212   Вызывает FixIndex(HashData[HashIndex])
216 Цикл — for (uint32 NextIndexIndex = 0; NextIndexIndex < Index; ++NextIndexIndex)
218   Вызывает FixIndex(NextIndexData[NextIndexIndex])
222 Цикл — for (uint32 NextIndexIndex = Index + 1; NextIndexIndex < NextIndexCount; ++NextIndexIndex)
225   Если (NextIndexData[NextIndexIndex] != InvalidIndex && NextIndexData[NextIndexIndex] > Index)
227     Записывает в NextIndexData[NextIndexIndex - 1] значение NextIndexData[NextIndexIndex] - 1
229   Иначе
231     Записывает в NextIndexData[NextIndexIndex - 1] значение NextIndexData[NextIndexIndex]
235 Возвращает NextIndex
```

<a id="sym-1208257"></a>

## UE::Core::CompactHashTable::RemoveStable::__anon789fa38c0102

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 195 · function

```
UE::Core::CompactHashTable::RemoveStable::__anon789fa38c0102(IndexType& TestIndex)
```

Лямбда AST · строки 195–200

```
194 Захват лямбды — [Index]
196 Если (TestIndex != InvalidIndex && TestIndex > Index)
198   Операция — --TestIndex
```

<a id="sym-1208258"></a>

## UE::Core::CompactHashTable::RemoveHashElement

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 242 · function

```
void UE::Core::CompactHashTable::RemoveHashElement(const uint32 Key,IndexType * HashData,const uint32 HashCount)
```

AST · строки 242–246

```
244 Объявляет — const uint32 HashIndex = Key & (HashCount - 1);
245 Записывает в HashData[HashIndex] значение (IndexType)INDEX_NONE
```

<a id="sym-1208259"></a>

## TStaticCompactHashTable::TStaticCompactHashTable

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 262 · function

```
TStaticCompactHashTable::TStaticCompactHashTable()
```

AST · строки 262–266

```
264 Операция — static_assert(FMath::IsPowerOfTwo(HashCount));
265 Вызывает Reset()
```

<a id="sym-1208260"></a>

## TStaticCompactHashTable::TStaticCompactHashTable

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 267 · function

```
TStaticCompactHashTable::TStaticCompactHashTable(ENoInit)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1208261"></a>

## TStaticCompactHashTable::Reset

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 269 · function

```
UE_FORCEINLINE_HINT void TStaticCompactHashTable::Reset()
```

AST · строки 269–272

```
271 Вызывает FMemory::Memset(HashData, 0xff, sizeof(HashData))
```

<a id="sym-1208262"></a>

## TStaticCompactHashTable::GetFirst

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 274 · function

```
UE_FORCEINLINE_HINT uint32 TStaticCompactHashTable::GetFirst(uint32 Key) const
```

Возвращает результат UE::Core::CompactHashTable::GetFirst с аргументами Key, HashData, HashCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает UE::Core::CompactHashTable::GetFirst(Key, HashData, HashCount)
```

<a id="sym-1208263"></a>

## TStaticCompactHashTable::GetFirstByIndex

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 279 · function

```
UE_FORCEINLINE_HINT uint32 TStaticCompactHashTable::GetFirstByIndex(uint32 HashIndex) const
```

Возвращает результат UE::Core::CompactHashTable::GetFirstByIndex с аргументами HashIndex, HashData, HashCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает UE::Core::CompactHashTable::GetFirstByIndex(HashIndex, HashData, HashCount)
```

<a id="sym-1208264"></a>

## TStaticCompactHashTable::GetNext

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 284 · function

```
uint32 TStaticCompactHashTable::GetNext(uint32 Index,uint32 CurrentCount) const
```

AST · строки 284–288

```
286 Вызывает checkSlow(CurrentCount <= ElementCount)
287 Возвращает UE::Core::CompactHashTable::GetNext(Index, NextIndexData, CurrentCount)
```

<a id="sym-1208265"></a>

## TStaticCompactHashTable::Find

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 291 · function

```
uint32 TStaticCompactHashTable::Find(uint32 Key,uint32 CurrentCount,const PredicateType & Predicate) const
```

AST · строки 291–295

```
293 Вызывает checkSlow(CurrentCount <= ElementCount)
294 Возвращает UE::Core::CompactHashTable::Find(Key, HashData, HashCount, NextIndexData, CurrentCount, Predicate)
```

<a id="sym-1208266"></a>

## TStaticCompactHashTable::Add

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 297 · function

```
void TStaticCompactHashTable::Add(uint32 CurrentCount,uint32 Key)
```

AST · строки 297–301

```
299 Вызывает checkSlow(CurrentCount < ElementCount)
300 Вызывает UE::Core::CompactHashTable::Add(CurrentCount, Key, HashData, HashCount, NextIndexData, CurrentCount + 1)
```

<a id="sym-1208267"></a>

## TStaticCompactHashTable::Remove

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 303 · function

```
UE_FORCEINLINE_HINT void TStaticCompactHashTable::Remove(uint32 Index,uint32 Key,uint32 LastIndex,uint32 OptLastKey)
```

Передаёт управление UE::Core::CompactHashTable::Remove с аргументами Index, Key, LastIndex, OptLastKey, HashData, HashCount, NextIndexData, ElementCount. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает UE::Core::CompactHashTable::Remove(Index, Key, LastIndex, OptLastKey, HashData, HashCount, NextIndexData, ElementCount)
```

<a id="sym-1208268"></a>

## FConstCompactHashTableView::FConstCompactHashTableView

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 319 · prototype

```
FConstCompactHashTableView::FConstCompactHashTableView()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208269"></a>

## FConstCompactHashTableView::FConstCompactHashTableView

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 321 · function

```
FConstCompactHashTableView::FConstCompactHashTableView(const uint8 * Memory,uint32 InNextIndexCount,uint32 InHashCount,size_t MemorySize)
```

AST · строки 321–333

```
322 Инициализирует — : NextIndexData(Memory) #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE , KeyStorage(Memory + (size_t(InNextIndexCount) << UE::Core::CompactHashTable::GetTypeShift(InNextIndexCount))) #endif , HashData(Memory + (size_t(InNextIndexCount) << UE::Core::CompactHashTable::GetTypeShift(InNextIndexCount)) * KeyStorageMultiplier) , NextIndexCount(InNextIndexCount) , HashCount(InHashCount)
330 Вызывает checkSlow(Memory != nullptr && InNextIndexCount > 0 && InHashCount > 0 && MemorySize > 0)
331 Вызывает checkfSlow(MemorySize == UE::Core::CompactHashTable::GetMemoryRequiredInBytes(NextIndexCount, HashCount), TEXT("Got %zu bytes, expected %zu bytes"), MemorySize, UE::Core::CompactHashTable::GetMemoryRequiredInBytes(NextIndexCount, HashCount))
332 Вызывает checkSlow(FMath::IsPowerOfTwo(HashCount))
```

<a id="sym-1208270"></a>

## FConstCompactHashTableView::GetHashCount

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 335 · function

```
uint32 FConstCompactHashTableView::GetHashCount() const
```

AST · строки 335–338

```
337 Возвращает HashCount
```

<a id="sym-1208271"></a>

## FConstCompactHashTableView::GetFirst

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 341 · function

```
uint32 FConstCompactHashTableView::GetFirst(uint32 Key) const
```

AST · строки 341–347

```
343 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::GetFirst(Key, (const Type*)HashData, HashCount)
344 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
345 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
346 Возвращает INDEX_NONE
```

<a id="sym-1208272"></a>

## FConstCompactHashTableView::GetFirstByIndex

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 350 · function

```
uint32 FConstCompactHashTableView::GetFirstByIndex(uint32 HashIndex) const
```

AST · строки 350–356

```
352 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::GetFirstByIndex(HashIndex, (const Type*)HashData, HashCount)
353 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
354 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
355 Возвращает INDEX_NONE
```

<a id="sym-1208273"></a>

## FConstCompactHashTableView::GetNext

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 358 · function

```
uint32 FConstCompactHashTableView::GetNext(uint32 Index,uint32 CurrentCount) const
```

AST · строки 358–366

```
360 Вызывает checkSlow(CurrentCount <= NextIndexCount)
362 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::GetNext(Index, (const Type*)NextIndexData, CurrentCount)
363 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
364 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
365 Возвращает INDEX_NONE
```

<a id="sym-1208274"></a>

## FConstCompactHashTableView::Find

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 369 · function

```
uint32 FConstCompactHashTableView::Find(uint32 Key,uint32 CurrentCount,const PredicateType & Predicate) const
```

AST · строки 369–376

```
371 Вызывает checkSlow(CurrentCount <= NextIndexCount)
372 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::Find(Key, (const Type*)HashData, HashCount, (const Type*)NextIndexData, CurrentCount, Predicate)
373 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
374 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
375 Возвращает INDEX_NONE
```

<a id="sym-1208275"></a>

## FConstCompactHashTableView::GetStoredKey

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 380 · function

```
uint32 FConstCompactHashTableView::GetStoredKey(uint32 Index,uint32 CurrentCount) const
```

AST · строки 380–388

```
382 Вызывает checkSlow(CurrentCount <= NextIndexCount)
384 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return ((const Type*)KeyStorage)[Index];
385 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
386 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
387 Возвращает INDEX_NONE
```

<a id="sym-1208276"></a>

## FCompactHashTableView::FCompactHashTableView

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 407 · function

```
UE_FORCEINLINE_HINT FCompactHashTableView::FCompactHashTableView(uint8 * Memory,uint32 InNextIndexCount,uint32 InHashCount,size_t MemorySize)
```

Границы Ctags · строки 407–410

```
409 Пустое тело функции.
```

<a id="sym-1208277"></a>

## FCompactHashTableView::Reset

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 412 · function

```
void FCompactHashTableView::Reset() const
```

AST · строки 412–418

```
414 Объявляет — const uint32 TypeShift = UE::Core::CompactHashTable::GetTypeShift(NextIndexCount);
417 Вызывает FMemory::Memset(const_cast<uint8*>(HashData), 0xff, size_t(HashCount) << TypeShift)
```

<a id="sym-1208278"></a>

## FCompactHashTableView::Add

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 420 · function

```
void FCompactHashTableView::Add(uint32 Index,uint32 Key) const
```

AST · строки 420–431

```
422 Вызывает checkSlow(Index < NextIndexCount)
423 Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
424   Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) UE::Core::CompactHashTable::Add(Index, Key, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount); \ ((Type*)KeyStorage)[Index] = (Type)(Key & (HashCount - 1))
426   Ветка препроцессора — #else
427     Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) UE::Core::CompactHashTable::Add(Index, Key, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount)
429 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
430 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
```

<a id="sym-1208279"></a>

## FCompactHashTableView::Remove

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 433 · function

```
UE_FORCEINLINE_HINT uint32 FCompactHashTableView::Remove(uint32 Index,uint32 Key,uint32 LastIndex,uint32 OptLastKey) const
```

AST · строки 433–444

```
435 Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
436   Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) ((Type*)KeyStorage)[Index] = ((Type*)KeyStorage)[LastIndex]; \ return UE::Core::CompactHashTable::Remove(Index, Key, LastIndex, OptLastKey, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount)
438   Ветка препроцессора — #else
439     Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::Remove(Index, Key, LastIndex, OptLastKey, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount)
441 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
442 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
443 Возвращает INDEX_NONE
```

<a id="sym-1208280"></a>

## FCompactHashTableView::RemoveStable

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 446 · function

```
UE_FORCEINLINE_HINT uint32 FCompactHashTableView::RemoveStable(uint32 Index,uint32 Key) const
```

AST · строки 446–457

```
448 Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
449   Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) FMemory::Memmove(((Type*)KeyStorage) + Index, ((Type*)KeyStorage) + Index + 1, (NextIndexCount - Index - 1) * sizeof(Type)); \ return UE::Core::CompactHashTable::RemoveStable(Index, Key, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount)
451   Ветка препроцессора — #else
452     Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) return UE::Core::CompactHashTable::RemoveStable(Index, Key, (Type*)(HashData), HashCount, (Type*)(NextIndexData), NextIndexCount)
454 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
455 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
456 Возвращает INDEX_NONE
```

<a id="sym-1208281"></a>

## FCompactHashTableView::RemoveHashElement

Source/Runtime/Core/Public/Containers/CompactHashTable.h, строка 459 · function

```
UE_FORCEINLINE_HINT void FCompactHashTableView::RemoveHashElement(uint32 Key) const
```

AST · строки 459–464

```
461 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) UE::Core::CompactHashTable::RemoveHashElement(Key, (Type*)(HashData), HashCount)
462 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(NextIndexCount)
463 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
```

<a id="sym-1208282"></a>

## UE::Core::Private::OnInvalidSetNum

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 25 · prototype

```
void UE::Core::Private::OnInvalidSetNum(unsigned long long NewNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189193)

<a id="sym-1208283"></a>

## UE_TCOMPACT_SET::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 102 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::TBaseIterator::TBaseIterator(SetType & InSet)
```

AST · строки 102–105

```
103 Инициализирует — : TBaseIterator(InSet, 0)
104 Пустое тело функции.
```

<a id="sym-1208284"></a>

## UE_TCOMPACT_SET::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 107 · function

```
UE_TCOMPACT_SET::TBaseIterator::TBaseIterator(SetType & InSet,SizeType StartIndex)
```

AST · строки 107–117

```
108 Инициализирует — : Set(InSet) , Index(StartIndex) #if DO_CHECK , InitialNum(InSet.Num())
114 Ветка препроцессора — #if DO_CHECK
115   Вызывает check(StartIndex >= 0 && StartIndex <= InitialNum)
```

<a id="sym-1208285"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 119 · function

```
UE_FORCEINLINE_HINT ElementItType & UE_TCOMPACT_SET::TBaseIterator::operator *() const
```

Границы Ctags · строки 119–125

```
121 Ветка препроцессора — #if DO_CHECK
122   Вызывает checkf(LastRemoved == INDEX_NONE, TEXT("Accessing iterator after it was removed from the set and before it was incremented to the next valid elements."))
124 Возвращает Set[FSetElementId::FromInteger(Index)]
```

<a id="sym-1208286"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 127 · function

```
UE_FORCEINLINE_HINT ElementItType * UE_TCOMPACT_SET::TBaseIterator::operator ->() const
```

AST · строки 127–133

```
129 Ветка препроцессора — #if DO_CHECK
130   Вызывает checkf(LastRemoved == INDEX_NONE, TEXT("Accessing iterator after it was removed from the set and before it was incremented to the next valid elements."))
132 Возвращает &Set[FSetElementId::FromInteger(Index)]
```

<a id="sym-1208287"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 135 · function

```
UE_FORCEINLINE_HINT TBaseIterator & UE_TCOMPACT_SET::TBaseIterator::operator ++()
```

Границы Ctags · строки 135–144

```
137 Ветка препроцессора — #if DO_CHECK
138   Объявляет — const int32 SetNum = Set.Num();
139   Вызывает checkf(SetNum >= InitialNum, TEXT("Sets/Maps should never have elements removed during iteration outside of Iterator.RemoveCurrent(). InitialNum %d CurrentNum %d"), InitialNum, SetNum)
140   Записывает в LastRemoved значение INDEX_NONE
142 Операция — ++Index
143 Возвращает *this
```

<a id="sym-1208288"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 147 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::TBaseIterator::operator bool() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Set.IsValidId(this->GetId())
```

<a id="sym-1208289"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 152 · function

```
bool UE_TCOMPACT_SET::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

AST · строки 152–156

```
154 Вызывает checkSlow(&Set == &Rhs.Set)
155 Возвращает Index == Rhs.Index
```

<a id="sym-1208290"></a>

## UE_TCOMPACT_SET::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 158 · function

```
UE_FORCEINLINE_HINT bool UE_TCOMPACT_SET::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

AST · строки 158–161

```
160 Возвращает !(*this == Rhs)
```

<a id="sym-1208291"></a>

## UE_TCOMPACT_SET::TBaseIterator::GetId

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 164 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::TBaseIterator::GetId() const
```

Возвращает результат FSetElementId::FromInteger с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FSetElementId::FromInteger(Index)
```

<a id="sym-1208292"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::TBaseKeyIterator

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 195 · function

```
UE_TCOMPACT_SET::TBaseKeyIterator::TBaseKeyIterator(SetType & InSet,KeyArgumentType InKey)
```

AST · строки 195–205

```
196 Инициализирует — : Set (InSet) , Key (InKey) , HashTable(InSet.Num() ? Set.GetConstHashTableView() : FConstCompactHashTableView()) , NextIndex(InSet.Num() ? HashTable.GetFirst(KeyFuncs::GetKeyHash(Key)) : INDEX_NONE) #if DO_CHECK , InitialNum(InSet.Num())
204 Операция — ++(*this)
```

<a id="sym-1208293"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::operator ++

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 208 · function

```
TBaseKeyIterator & UE_TCOMPACT_SET::TBaseKeyIterator::operator ++()
```

Границы Ctags · строки 208–234

```
210 Объявляет — const int32 SetNum = Set.Num();
213 Ветка препроцессора — #if DO_CHECK
214   Вызывает checkf(SetNum >= InitialNum, TEXT("Sets/Maps should never have elements removed during iteration outside of Iterator.RemoveCurrent(). InitialNum %d CurrentNum %d"), InitialNum, SetNum)
215   Записывает в LastRemoved значение INDEX_NONE
218 Записывает в Index значение NextIndex
220 Цикл с условием — while (Index != INDEX_NONE)
222   Записывает в NextIndex значение HashTable.GetNext(Index, SetNum)
223   Вызывает checkSlow(Index != NextIndex)
225   Если (KeyFuncs::Matches(KeyFuncs::GetSetKey(Set[GetId()]), Key))
227     Выходит из ближайшего цикла или switch — break;
230   Записывает в Index значение NextIndex
233 Возвращает *this
```

<a id="sym-1208294"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::operator bool

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 237 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::TBaseKeyIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

Границы Ctags · строки 237–240

```
239 Возвращает Index != INDEX_NONE
```

<a id="sym-1208295"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::GetId

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 243 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::TBaseKeyIterator::GetId() const
```

Возвращает результат FSetElementId::FromInteger с аргументами this->Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FSetElementId::FromInteger(this->Index)
```

<a id="sym-1208296"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::operator ->

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 248 · function

```
UE_FORCEINLINE_HINT ItElementType * UE_TCOMPACT_SET::TBaseKeyIterator::operator ->() const
```

AST · строки 248–251

```
250 Возвращает &Set[GetId()]
```

<a id="sym-1208297"></a>

## UE_TCOMPACT_SET::TBaseKeyIterator::operator *

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 253 · function

```
UE_FORCEINLINE_HINT ItElementType & UE_TCOMPACT_SET::TBaseKeyIterator::operator *() const
```

Границы Ctags · строки 253–256

```
255 Возвращает Set[GetId()]
```

<a id="sym-1208298"></a>

## UE_TCOMPACT_SET::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 286 · function

```
void UE_TCOMPACT_SET::TIterator::RemoveCurrent()
```

AST · строки 286–296

```
288 Ветка препроцессора — #if DO_CHECK
289   Вызывает checkf(this->LastRemoved == INDEX_NONE, TEXT("RemoveCurrent was already called for the current iteration index of %d"), this->LastRemoved)
290   Записывает в this->LastRemoved значение this->Index
291   Операция — --this->InitialNum
294 Вызывает this->Set.Remove(this->GetId())
295 Операция — --this->Index
```

<a id="sym-1208299"></a>

## UE_TCOMPACT_SET::TKeyIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 313 · function

```
void UE_TCOMPACT_SET::TKeyIterator::RemoveCurrent()
```

AST · строки 313–330

```
315 Ветка препроцессора — #if DO_CHECK
316   Вызывает checkf(this->LastRemoved == INDEX_NONE, TEXT("RemoveCurrent was already called for the current iteration index of %d"), this->LastRemoved)
317   Записывает в this->LastRemoved значение this->Index
318   Операция — --this->InitialNum
321 Вызывает this->Set.Remove(this->GetId())
324 Если (this->NextIndex == this->Set.Num())
326   Записывает в this->NextIndex значение this->Index
329 Записывает в this->Index значение INDEX_NONE
```

<a id="sym-1208300"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 335 · prototype

```
UE_FORCEINLINE_HINT  UE_TCOMPACT_SET::UE_TCOMPACT_SET()
```

Явное объявление · строки 335–335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208301"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 337 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(EConstEval)
```

AST · строки 337–340

```
338 Инициализирует — : Super(ConstEval)
339 Пустое тело функции.
```

<a id="sym-1208302"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 342 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::UE_TCOMPACT_SET(const UE_TCOMPACT_SET & Copy)
```

AST · строки 342–345

```
344 Записывает в *this значение Copy
```

<a id="sym-1208303"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 347 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::UE_TCOMPACT_SET(TArrayView<const ElementType> InArrayView)
```

Передаёт управление Append с аргументами InArrayView. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает Append(InArrayView)
```

<a id="sym-1208304"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 352 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::UE_TCOMPACT_SET(TArray<ElementType> && InArray)
```

AST · строки 352–355

```
354 Вызывает Append(MoveTemp(InArray))
```

<a id="sym-1208305"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 357 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(std::initializer_list<ElementType> InitList)
```

Передаёт управление Append с аргументами InitList. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает Append(InitList)
```

<a id="sym-1208306"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 362 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(UE_TCOMPACT_SET && Other)
```

AST · строки 362–365

```
364 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1208307"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 369 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> && Other)
```

AST · строки 369–372

```
371 Вызывает Append(MoveTemp(Other))
```

<a id="sym-1208308"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 376 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(const UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> & Other)
```

Передаёт управление Append с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает Append(Other)
```

<a id="sym-1208309"></a>

## UE_TCOMPACT_SET::~UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 381 · function

```
UE_FORCEINLINE_HINT UE_TCOMPACT_SET::~UE_TCOMPACT_SET()
```

AST · строки 381–386

```
383 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TMapBase can only be used with trivially relocatable types")
385 Вызывает Empty(0)
```

<a id="sym-1208310"></a>

## UE_TCOMPACT_SET::UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 394 · function

```
UE_TCOMPACT_SET::UE_TCOMPACT_SET(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 394–396

```
394 Инициализирует — : Super(Tag)
395 Пустое тело функции.
```

<a id="sym-1208311"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 403 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(const UE_TCOMPACT_SET & Copy)
```

Границы Ctags · строки 403–425

```
405 Если (this != &Copy)
414   Вызывает DestructItems(GetData(), this->NumElements)
415   Записывает в this->NumElements значение 0
417   Вызывает ResizeAllocation(Copy.NumElements)
419   Записывает в this->NumElements значение Copy.NumElements
420   Вызывает ConstructItems<ElementType>(GetData(), Copy.GetData(), this->NumElements)
422   Вызывает Rehash()
424 Возвращает *this
```

<a id="sym-1208312"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 427 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(UE_TCOMPACT_SET && Other)
```

Границы Ctags · строки 427–441

```
429 Если (this != &Other)
431   Вызывает DestructItems(GetData(), this->NumElements)
432   Вызывает this->Elements.MoveToEmpty(Other.Elements)
433   Записывает в this->NumElements значение Other.NumElements
434   Записывает в this->MaxElements значение Other.MaxElements
436   Записывает в Other.NumElements значение 0
437   Записывает в Other.MaxElements значение 0
440 Возвращает *this
```

<a id="sym-1208313"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 445 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> && Other)
```

Границы Ctags · строки 445–450

```
447 Вызывает Reset()
448 Вызывает Append(MoveTemp(Other))
449 Возвращает *this
```

<a id="sym-1208314"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 454 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(const UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> & Other)
```

Границы Ctags · строки 454–459

```
456 Вызывает Reset()
457 Вызывает Append(Other)
458 Возвращает *this
```

<a id="sym-1208315"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 461 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(std::initializer_list<ElementType> InitList)
```

Границы Ctags · строки 461–466

```
463 Вызывает Reset()
464 Вызывает Append(InitList)
465 Возвращает *this
```

<a id="sym-1208316"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 479 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(UE_TCOMPACT_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,Allocator> && Other)
```

Границы Ctags · строки 479–485

```
481 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
482 Вызывает Reset()
483 Вызывает Append(MoveTemp(Other))
484 Возвращает *this
```

<a id="sym-1208317"></a>

## UE_TCOMPACT_SET::operator =

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 500 · function

```
UE_TCOMPACT_SET & UE_TCOMPACT_SET::operator =(const UE_TCOMPACT_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,OtherAllocator> & Other)
```

Границы Ctags · строки 500–506

```
502 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
503 Вызывает Reset()
504 Вызывает Append(Other)
505 Возвращает *this
```

<a id="sym-1208318"></a>

## UE_TCOMPACT_SET::Empty

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 512 · function

```
void UE_TCOMPACT_SET::Empty(int32 ExpectedNumElements=0)
```

AST · строки 512–523

```
514 Вызывает DestructItems(GetData(), this->NumElements)
515 Записывает в this->NumElements значение 0
517 Вызывает ResizeAllocation(ExpectedNumElements)
519 Если (this->MaxElements > 0)
521   Вызывает GetHashTableView().Reset()
```

<a id="sym-1208319"></a>

## UE_TCOMPACT_SET::Reset

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 526 · function

```
void UE_TCOMPACT_SET::Reset()
```

AST с фрагментами · строки 526–564

```
528 Если (this->NumElements > 0)
530   Объявляет — FCompactHashTableView HashTable = GetHashTableView();
532   Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
533     Если (this->NumElements < (SizeType)(HashTable.GetHashCount() / UE_SET_UNHASH_THRESHOLD_STORED_KEY))
535       Цикл — for (int32 Index = 0; Index < this->NumElements; ++Index)
537         Вызывает HashTable.RemoveHashElement(HashTable.GetStoredKey(Index, this->NumElements))
540     Ветка препроцессора — #else
541       Если (this->NumElements < (SizeType)(HashTable.GetHashCount() / UE_SET_UNHASH_THRESHOLD_CALCULATE_KEY))
547         Перебор — for (const ElementType& Element : *this)
549           Объявляет — const KeyInitType Key = KeyFuncs::GetSetKey(Element);
550           Объявляет — const uint32 KeyHash = KeyFuncs::GetKeyHash(Key);
552           Вызывает HashTable.RemoveHashElement(KeyHash)
556   Операция — else { HashTable.Reset()
561 Вызывает DestructItems(GetData(), this->NumElements)
562 Записывает в this->NumElements значение 0
```

<a id="sym-1208320"></a>

## UE_TCOMPACT_SET::Shrink

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 567 · function

```
void UE_TCOMPACT_SET::Shrink()
```

AST · строки 567–576

```
569 Если (this->NumElements != this->MaxElements)
571   Если (ResizeAllocationPreserveData(this->NumElements))
573     Вызывает Rehash()
```

<a id="sym-1208321"></a>

## UE_TCOMPACT_SET::Reserve

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 579 · function

```
void UE_TCOMPACT_SET::Reserve(int32 Number)
```

AST · строки 579–596

```
583 Если ((USizeType)Number > (USizeType)this->MaxElements)
586   Если (Number < 0)
588     Вызывает UE::Core::Private::OnInvalidSetNum((unsigned long long)Number)
591   Если (ResizeAllocationPreserveData(Number))
593     Вызывает Rehash()
```

<a id="sym-1208322"></a>

## UE_TCOMPACT_SET::Compact

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 599 · function

```
void UE_TCOMPACT_SET::Compact()
```

Передаёт управление Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 599–604

```
603 Вызывает Shrink()
```

<a id="sym-1208323"></a>

## UE_TCOMPACT_SET::GetAllocatedSize

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 611 · function

```
UE_FORCEINLINE_HINT SIZE_T UE_TCOMPACT_SET::GetAllocatedSize() const
```

AST · строки 611–614

```
613 Возвращает Super::GetAllocatedSize(GetSetLayout())
```

<a id="sym-1208324"></a>

## UE_TCOMPACT_SET::CountBytes

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 617 · function

```
void UE_TCOMPACT_SET::CountBytes(FArchive & Ar) const
```

AST · строки 617–621

```
619 Объявляет — const FCompactSetLayout Layout = GetSetLayout();
620 Вызывает Ar.CountBytes(Super::GetTotalMemoryRequiredInBytes(this->NumElements, Layout), Super::GetTotalMemoryRequiredInBytes(this->MaxElements, Layout))
```

<a id="sym-1208325"></a>

## UE_TCOMPACT_SET::GetTotalMemoryRequiredInBytes

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 624 · function

```
UE_FORCEINLINE_HINT size_t UE_TCOMPACT_SET::GetTotalMemoryRequiredInBytes(uint32 NumElements)
```

AST · строки 624–627

```
626 Возвращает Super::GetTotalMemoryRequiredInBytes(NumElements, GetSetLayout())
```

<a id="sym-1208326"></a>

## UE_TCOMPACT_SET::IsValidId

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 634 · function

```
UE_FORCEINLINE_HINT bool UE_TCOMPACT_SET::IsValidId(FSetElementId Id) const
```

AST · строки 634–637

```
636 Возвращает Id.AsInteger() >= 0 && Id.AsInteger() < this->NumElements
```

<a id="sym-1208327"></a>

## UE_TCOMPACT_SET::CheckInvariants

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 643 · function

```
UE_FORCEINLINE_HINT void UE_TCOMPACT_SET::CheckInvariants() const
```

AST · строки 643–646

```
645 Вызывает checkSlow((this->NumElements >= 0) & (this->MaxElements >= this->NumElements))
```

<a id="sym-1208328"></a>

## UE_TCOMPACT_SET::RangeCheck

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 653 · function

```
void UE_TCOMPACT_SET::RangeCheck(FSetElementId Id) const
```

AST · строки 653–662

```
655 Вызывает CheckInvariants()
658 Если (AllocatorType::RequireRangeCheck)
660   Вызывает checkf(IsValidId(Id), TEXT("Array index out of bounds: %d into an array of size %d"), Id.AsInteger(), this->NumElements)
```

<a id="sym-1208329"></a>

## UE_TCOMPACT_SET::operator []

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 665 · function

```
ElementType & UE_TCOMPACT_SET::operator [](FSetElementId Id)
```

Границы Ctags · строки 665–669

```
667 Вызывает RangeCheck(Id)
668 Возвращает GetData()[Id.AsInteger()]
```

<a id="sym-1208330"></a>

## UE_TCOMPACT_SET::operator []

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 672 · function

```
const ElementType & UE_TCOMPACT_SET::operator [](FSetElementId Id) const
```

Границы Ctags · строки 672–676

```
674 Вызывает RangeCheck(Id)
675 Возвращает GetData()[Id.AsInteger()]
```

<a id="sym-1208331"></a>

## UE_TCOMPACT_SET::Get

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 679 · function

```
ElementType & UE_TCOMPACT_SET::Get(FSetElementId Id)
```

Границы Ctags · строки 679–683

```
681 Вызывает RangeCheck(Id)
682 Возвращает GetData()[Id.AsInteger()]
```

<a id="sym-1208332"></a>

## UE_TCOMPACT_SET::Get

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 686 · function

```
const ElementType & UE_TCOMPACT_SET::Get(FSetElementId Id) const
```

Границы Ctags · строки 686–690

```
688 Вызывает RangeCheck(Id)
689 Возвращает GetData()[Id.AsInteger()]
```

<a id="sym-1208333"></a>

## UE_TCOMPACT_SET::Add

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 699 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::Add(const ElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат Emplace с аргументами InElement, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает Emplace(InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1208334"></a>

## UE_TCOMPACT_SET::Add

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 703 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::Add(ElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 703–706

```
705 Возвращает Emplace(MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1208335"></a>

## UE_TCOMPACT_SET::AddByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 717 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::AddByHash(uint32 KeyHash,const ElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат EmplaceByHash с аргументами KeyHash, InElement, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает EmplaceByHash(KeyHash, InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1208336"></a>

## UE_TCOMPACT_SET::AddByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 721 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::AddByHash(uint32 KeyHash,ElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 721–724

```
723 Возвращает EmplaceByHash(KeyHash, MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1208337"></a>

## UE_TCOMPACT_SET::Emplace

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 734 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::Emplace(ArgType && Arg,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 734–744

```
736 Объявляет — TPair<FSetElementId, bool> Result = Emplace(InPlace, Forward<ArgType>(Arg));
738 Если (bIsAlreadyInSetPtr)
740   Записывает в *bIsAlreadyInSetPtr значение Result.Value
743 Возвращает Result.Key
```

<a id="sym-1208338"></a>

## UE_TCOMPACT_SET::Emplace

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 754 · function

```
TPair<FSetElementId,bool> UE_TCOMPACT_SET::Emplace(EInPlace,ArgTypes &&...InArgs)
```

AST · строки 754–783

```
756 Объявляет — alignas(alignof(ElementType))char StackElement[sizeof(ElementType)];
757 Объявляет — ElementType& TempElement = *new (StackElement) ElementType(Forward<ArgTypes>(InArgs)...);
758 Объявляет — SizeType ExistingIndex(INDEX_NONE);
760 Объявляет — const KeyInitType Key = KeyFuncs::GetSetKey(TempElement);
761 Объявляет — const uint32 KeyHash = KeyFuncs::GetKeyHash(Key);
763 Если (!KeyFuncs::bAllowDuplicateKeys)
765   Записывает в ExistingIndex значение FindIndexByHash(KeyHash, Key)
768 Объявляет — const bool bAlreadyInSet = ExistingIndex != INDEX_NONE;
770 Если (!bAlreadyInSet)
772   Записывает в ExistingIndex значение this->NumElements
773   Объявляет — ElementType& NewElement = AddUninitialized(KeyHash);
774   Вызывает RelocateConstructItem<ElementType, ElementType, SizeType>(&NewElement, &TempElement)
776 Иначе
778   Объявляет — ElementType& ExistingElement = GetData()[ExistingIndex];
779   Вызывает MoveByRelocate(ExistingElement, TempElement)
782 Возвращает { FSetElementId::FromInteger(ExistingIndex), bAlreadyInSet }
```

<a id="sym-1208339"></a>

## UE_TCOMPACT_SET::EmplaceByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 795 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TCOMPACT_SET::EmplaceByHash(uint32 KeyHash,ArgType && Arg,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 795–805

```
797 Объявляет — TPair<FSetElementId, bool> Result = EmplaceByHash(InPlace, KeyHash, Forward<ArgType>(Arg));
799 Если (bIsAlreadyInSetPtr)
801   Записывает в *bIsAlreadyInSetPtr значение Result.Value
804 Возвращает Result.Key
```

<a id="sym-1208340"></a>

## UE_TCOMPACT_SET::EmplaceByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 817 · function

```
TPair<FSetElementId,bool> UE_TCOMPACT_SET::EmplaceByHash(EInPlace,uint32 KeyHash,ArgTypes &&...InArgs)
```

AST · строки 817–843

```
819 Объявляет — alignas(alignof(ElementType))char StackElement[sizeof(ElementType)];
820 Объявляет — ElementType& TempElement = *new (StackElement) ElementType(Forward<ArgTypes>(InArgs)...);
821 Объявляет — SizeType ExistingIndex(INDEX_NONE);
823 Если (!KeyFuncs::bAllowDuplicateKeys)
825   Записывает в ExistingIndex значение FindIndexByHash(KeyHash, KeyFuncs::GetSetKey(TempElement))
828 Объявляет — const bool bAlreadyInSet = ExistingIndex != INDEX_NONE;
830 Если (!bAlreadyInSet)
832   Записывает в ExistingIndex значение this->NumElements
833   Объявляет — ElementType& NewElement = AddUninitialized(KeyHash);
834   Вызывает RelocateConstructItem<ElementType, ElementType, SizeType>(&NewElement, &TempElement)
836 Иначе
838   Объявляет — ElementType& ExistingElement = GetData()[ExistingIndex];
839   Вызывает MoveByRelocate(ExistingElement, TempElement)
842 Возвращает { FSetElementId::FromInteger(ExistingIndex), bAlreadyInSet }
```

<a id="sym-1208341"></a>

## UE_TCOMPACT_SET::FindOrAdd

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 852 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TCOMPACT_SET::FindOrAdd(const InElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 852–855

```
854 Возвращает FindOrAddByHash(KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(InElement)), InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1208342"></a>

## UE_TCOMPACT_SET::FindOrAdd

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 856 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TCOMPACT_SET::FindOrAdd(InElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 856–860

```
858 Объявляет — const uint32 KeyHash = KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(InElement));
859 Возвращает FindOrAddByHash(KeyHash, MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1208343"></a>

## UE_TCOMPACT_SET::FindOrAddByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 872 · function

```
ElementType & UE_TCOMPACT_SET::FindOrAddByHash(uint32 KeyHash,ElementReferenceType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 872–887

```
874 Объявляет — const SizeType ExistingIndex = FindIndexByHash(KeyHash, KeyFuncs::GetSetKey(InElement));
875 Объявляет — const bool bIsAlreadyInSet = ExistingIndex != INDEX_NONE;
876 Если (bIsAlreadyInSetPtr)
878   Записывает в *bIsAlreadyInSetPtr значение bIsAlreadyInSet
880 Если (bIsAlreadyInSet)
882   Возвращает GetData()[ExistingIndex]
885 Объявляет — ElementType& NewElement = AddUninitialized(KeyHash);
886 Возвращает *(new ((void*)&NewElement) ElementType(Forward<ElementReferenceType>(InElement)))
```

<a id="sym-1208344"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 889 · function

```
void UE_TCOMPACT_SET::Append(TArrayView<const ElementType> InElements)
```

AST · строки 889–896

```
891 Вызывает Reserve(this->NumElements + InElements.Num())
892 Перебор — for (const ElementType& Element : InElements)
894   Вызывает Add(Element)
```

<a id="sym-1208345"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 899 · function

```
void UE_TCOMPACT_SET::Append(TArray<ElementType,ArrayAllocator> && InElements)
```

AST · строки 899–907

```
901 Вызывает Reserve(this->NumElements + InElements.Num())
902 Перебор — for (ElementType& Element : InElements)
904   Вызывает Add(MoveTempIfPossible(Element))
906 Вызывает InElements.Reset()
```

<a id="sym-1208346"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 914 · function

```
void UE_TCOMPACT_SET::Append(const UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> & OtherSet)
```

AST · строки 914–921

```
916 Вызывает Reserve(this->NumElements + OtherSet.Num())
917 Перебор — for (const ElementType& Element : OtherSet)
919   Вызывает Add(Element)
```

<a id="sym-1208347"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 924 · function

```
void UE_TCOMPACT_SET::Append(UE_TCOMPACT_SET<ElementType,KeyFuncs,OtherAllocator> && OtherSet)
```

AST · строки 924–932

```
926 Вызывает Reserve(this->NumElements + OtherSet.Num())
927 Перебор — for (ElementType& Element : OtherSet)
929   Вызывает Add(MoveTempIfPossible(Element))
931 Вызывает OtherSet.Reset()
```

<a id="sym-1208348"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 934 · function

```
void UE_TCOMPACT_SET::Append(std::initializer_list<ElementType> InitList)
```

AST · строки 934–941

```
936 Вызывает Reserve(this->NumElements + (int32)InitList.size())
937 Перебор — for (const ElementType& Element : InitList)
939   Вызывает Add(Element)
```

<a id="sym-1208349"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 954 · function

```
void UE_TCOMPACT_SET::Append(const UE_TCOMPACT_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,OtherAllocator> & OtherSet)
```

AST · строки 954–962

```
956 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
957 Вызывает Reserve(this->NumElements + OtherSet.Num())
958 Перебор — for (const ElementType& Element : OtherSet)
960   Вызывает Add(Element)
```

<a id="sym-1208350"></a>

## UE_TCOMPACT_SET::Append

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 974 · function

```
void UE_TCOMPACT_SET::Append(UE_TCOMPACT_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,Allocator> && OtherSet)
```

AST · строки 974–983

```
976 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
977 Вызывает Reserve(this->NumElements + OtherSet.Num())
978 Перебор — for (ElementType& Element : OtherSet)
980   Вызывает Add(MoveTempIfPossible(Element))
982 Вызывает OtherSet.Reset()
```

<a id="sym-1208351"></a>

## UE_TCOMPACT_SET::FindArbitraryElement

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 990 · function

```
ElementType * UE_TCOMPACT_SET::FindArbitraryElement()
```

AST · строки 990–993

```
992 Возвращает (this->NumElements > 0) ? GetData() : nullptr
```

<a id="sym-1208352"></a>

## UE_TCOMPACT_SET::FindArbitraryElement

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 994 · function

```
const ElementType * UE_TCOMPACT_SET::FindArbitraryElement() const
```

AST · строки 994–997

```
996 Возвращает const_cast<UE_TCOMPACT_SET*>(this)->FindArbitraryElement()
```

<a id="sym-1208353"></a>

## UE_TCOMPACT_SET::FindId

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1005 · function

```
FSetElementId UE_TCOMPACT_SET::FindId(KeyInitType Key) const
```

AST · строки 1005–1008

```
1007 Возвращает FSetElementId::FromInteger(FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key))
```

<a id="sym-1208354"></a>

## UE_TCOMPACT_SET::FindIdByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1016 · function

```
FSetElementId UE_TCOMPACT_SET::FindIdByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 1016–1020

```
1018 Вызывает checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key))
1019 Возвращает FSetElementId::FromInteger(FindIndexByHash(KeyHash, Key))
```

<a id="sym-1208355"></a>

## UE_TCOMPACT_SET::Find

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1027 · function

```
ElementType * UE_TCOMPACT_SET::Find(KeyInitType Key)
```

AST · строки 1027–1038

```
1029 Объявляет — SizeType ElementIndex = FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key);
1030 Если (ElementIndex != INDEX_NONE)
1032   Возвращает GetData() + ElementIndex
1034 Иначе
1036   Возвращает nullptr
```

<a id="sym-1208356"></a>

## UE_TCOMPACT_SET::Find

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1045 · function

```
UE_FORCEINLINE_HINT const ElementType * UE_TCOMPACT_SET::Find(KeyInitType Key) const
```

AST · строки 1045–1048

```
1047 Возвращает const_cast<UE_TCOMPACT_SET*>(this)->Find(Key)
```

<a id="sym-1208357"></a>

## UE_TCOMPACT_SET::FindByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1056 · function

```
ElementType * UE_TCOMPACT_SET::FindByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 1056–1067

```
1058 Объявляет — SizeType ElementIndex = FindIndexByHash(KeyHash, Key);
1059 Если (ElementIndex != INDEX_NONE)
1061   Возвращает GetData() + ElementIndex
1063 Иначе
1065   Возвращает nullptr
```

<a id="sym-1208358"></a>

## UE_TCOMPACT_SET::FindByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1070 · function

```
const ElementType * UE_TCOMPACT_SET::FindByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 1070–1073

```
1072 Возвращает const_cast<UE_TCOMPACT_SET*>(this)->FindByHash(KeyHash, Key)
```

<a id="sym-1208359"></a>

## UE_TCOMPACT_SET::Remove

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1079 · function

```
void UE_TCOMPACT_SET::Remove(FSetElementId ElementId)
```

AST · строки 1079–1082

```
1081 Вызывает RemoveByIndex(ElementId.AsInteger())
```

<a id="sym-1208360"></a>

## UE_TCOMPACT_SET::Remove

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1089 · function

```
int32 UE_TCOMPACT_SET::Remove(KeyInitType Key)
```

AST · строки 1089–1097

```
1091 Если (this->NumElements)
1093   Возвращает RemoveImpl(KeyFuncs::GetKeyHash(Key), Key)
1096 Возвращает 0
```

<a id="sym-1208361"></a>

## UE_TCOMPACT_SET::RemoveStable

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1103 · function

```
void UE_TCOMPACT_SET::RemoveStable(FSetElementId ElementId)
```

AST · строки 1103–1106

```
1105 Вызывает RemoveByIndex<true>(ElementId.AsInteger())
```

<a id="sym-1208362"></a>

## UE_TCOMPACT_SET::RemoveStable

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1113 · function

```
int32 UE_TCOMPACT_SET::RemoveStable(KeyInitType Key)
```

AST · строки 1113–1121

```
1115 Если (this->NumElements)
1117   Возвращает RemoveImplStable(KeyFuncs::GetKeyHash(Key), Key)
1120 Возвращает 0
```

<a id="sym-1208363"></a>

## UE_TCOMPACT_SET::RemoveByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1131 · function

```
int32 UE_TCOMPACT_SET::RemoveByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 1131–1141

```
1133 Вызывает checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key))
1135 Если (this->NumElements)
1137   Возвращает RemoveImpl(KeyHash, Key)
1140 Возвращает 0
```

<a id="sym-1208364"></a>

## UE_TCOMPACT_SET::Contains

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1148 · function

```
UE_FORCEINLINE_HINT bool UE_TCOMPACT_SET::Contains(KeyInitType Key) const
```

AST · строки 1148–1151

```
1150 Возвращает FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key) != INDEX_NONE
```

<a id="sym-1208365"></a>

## UE_TCOMPACT_SET::ContainsByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1159 · function

```
bool UE_TCOMPACT_SET::ContainsByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 1159–1163

```
1161 Вызывает checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key))
1162 Возвращает FindIndexByHash(KeyHash, Key) != INDEX_NONE
```

<a id="sym-1208366"></a>

## UE_TCOMPACT_SET::Sort

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1169 · function

```
void UE_TCOMPACT_SET::Sort(const PredicateType & Predicate)
```

AST · строки 1169–1173

```
1171 Вызывает TArrayView<ElementType>(GetData(), this->NumElements).Sort(Predicate)
1172 Вызывает Rehash()
```

<a id="sym-1208367"></a>

## UE_TCOMPACT_SET::StableSort

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1179 · function

```
void UE_TCOMPACT_SET::StableSort(const PredicateType & Predicate)
```

AST · строки 1179–1183

```
1181 Вызывает TArrayView<ElementType>(GetData(), this->NumElements).StableSort(Predicate)
1182 Вызывает Rehash()
```

<a id="sym-1208368"></a>

## UE_TCOMPACT_SET::Dump

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1189 · function

```
void UE_TCOMPACT_SET::Dump(FOutputDevice & Ar) const
```

AST · строки 1189–1218

```
1191 Если (this->MaxElements == 0)
1193   Вызывает Ar.Log(TEXT("UE_TCOMPACT_SET: empty"))
1195 Иначе
1195   Если (this->MaxElements > 0)
1197     Объявляет — FConstCompactHashTableView HashTable = this->GetConstHashTableView();
1199     Вызывает Ar.Logf(TEXT("UE_TCOMPACT_SET: %d elements, %d max elements, %d hash slots"), this->NumElements, this->MaxElements, HashTable.GetHashCount())
1201     Цикл — for (uint32 HashIndex = 0; HashIndex < HashTable.GetHashCount(); ++HashIndex)
1204       Объявляет — int32 NumElementsInBucket = 0;
1205       Цикл — for (uint32 ElementIndex = HashTable.GetFirstByIndex(HashIndex); ElementIndex != INDEX_NONE; ElementIndex = HashTable.GetNext(ElementIndex, this->NumElements))
1207         Операция — NumElementsInBucket++
1210       Вызывает Ar.Logf(TEXT("   Hash[%i] = %i"), HashIndex, NumElementsInBucket)
1213   Иначе
1216     Вызывает checkNoEntry()
```

<a id="sym-1208369"></a>

## UE_TCOMPACT_SET::Intersect

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1221 · function

```
UE_TCOMPACT_SET UE_TCOMPACT_SET::Intersect(const UE_TCOMPACT_SET & OtherSet) const
```

AST · строки 1221–1238

```
1223 Объявляет — const bool bOtherSmaller = (this->NumElements > OtherSet.NumElements);
1224 Объявляет — const UE_TCOMPACT_SET& A = (bOtherSmaller ? OtherSet : *this);
1225 Объявляет — const UE_TCOMPACT_SET& B = (bOtherSmaller ? *this : OtherSet);
1227 Объявляет — UE_TCOMPACT_SET Result;
1228 Вызывает Result.Reserve(A.NumElements)
1230 Перебор — for (const ElementType& Element : A)
1232   Если (B.Contains(KeyFuncs::GetSetKey(Element)))
1234     Вызывает Result.Add(Element)
1237 Возвращает Result
```

<a id="sym-1208370"></a>

## UE_TCOMPACT_SET::Union

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1241 · function

```
UE_TCOMPACT_SET UE_TCOMPACT_SET::Union(const UE_TCOMPACT_SET & OtherSet) const
```

AST · строки 1241–1255

```
1243 Объявляет — UE_TCOMPACT_SET Result;
1244 Вызывает Result.Reserve(this->NumElements + OtherSet.NumElements)
1246 Перебор — for (const ElementType& Element : *this)
1248   Вызывает Result.Add(Element)
1250 Перебор — for (const ElementType& Element : OtherSet)
1252   Вызывает Result.Add(Element)
1254 Возвращает Result
```

<a id="sym-1208371"></a>

## UE_TCOMPACT_SET::Difference

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1258 · function

```
UE_TCOMPACT_SET UE_TCOMPACT_SET::Difference(const UE_TCOMPACT_SET & OtherSet) const
```

AST · строки 1258–1271

```
1260 Объявляет — UE_TCOMPACT_SET Result;
1261 Вызывает Result.Reserve(this->NumElements)
1263 Перебор — for (const ElementType& Element : *this)
1265   Если (!OtherSet.Contains(KeyFuncs::GetSetKey(Element)))
1267     Вызывает Result.Add(Element)
1270 Возвращает Result
```

<a id="sym-1208372"></a>

## UE_TCOMPACT_SET::SymmetricDifference

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1274 · function

```
UE_TCOMPACT_SET UE_TCOMPACT_SET::SymmetricDifference(const UE_TCOMPACT_SET & OtherSet) const
```

AST · строки 1274–1298

```
1276 Объявляет — UE_TCOMPACT_SET Result;
1277 Вызывает Result.Reserve(this->NumElements + OtherSet.NumElements)
1280 Перебор — for (const ElementType& Element : *this)
1282   Если (!OtherSet.Contains(KeyFuncs::GetSetKey(Element)))
1284     Вызывает Result.Add(Element)
1289 Перебор — for (const ElementType& Element : OtherSet)
1291   Если (!this->Contains(KeyFuncs::GetSetKey(Element)))
1293     Вызывает Result.Add(Element)
1297 Возвращает Result
```

<a id="sym-1208373"></a>

## UE_TCOMPACT_SET::Includes

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1307 · function

```
bool UE_TCOMPACT_SET::Includes(const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & OtherSet) const
```

AST · строки 1307–1327

```
1309 Объявляет — bool bIncludesSet = true;
1310 Если (OtherSet.NumElements <= this->NumElements)
1312   Перебор — for (const ElementType& Element : OtherSet)
1314     Если (!Contains(KeyFuncs::GetSetKey(Element)))
1316       Записывает в bIncludesSet значение false
1317       Выходит из ближайшего цикла или switch — break;
1321 Иначе
1324   Записывает в bIncludesSet значение false
1326 Возвращает bIncludesSet
```

<a id="sym-1208374"></a>

## UE_TCOMPACT_SET::Array

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1330 · function

```
TArray<ElementType> UE_TCOMPACT_SET::Array() const
```

AST · строки 1330–1333

```
1332 Возвращает TArray<ElementType>(GetData(), this->NumElements)
```

<a id="sym-1208375"></a>

## UE_TCOMPACT_SET::ArrayView

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1337 · function

```
TArrayView<const ElementType> UE_TCOMPACT_SET::ArrayView() const
```

AST · строки 1337–1340

```
1339 Возвращает TArrayView<const ElementType>(GetData(), this->NumElements)
```

<a id="sym-1208376"></a>

## UE_TCOMPACT_SET::CreateIterator

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1344 · function

```
UE_FORCEINLINE_HINT TIterator UE_TCOMPACT_SET::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1347

```
1346 Возвращает TIterator(*this)
```

<a id="sym-1208377"></a>

## UE_TCOMPACT_SET::CreateConstIterator

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1350 · function

```
UE_FORCEINLINE_HINT TConstIterator UE_TCOMPACT_SET::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1350–1353

```
1352 Возвращает TConstIterator(*this)
```

<a id="sym-1208378"></a>

## UE_TCOMPACT_SET::begin

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1363 · function

```
UE_FORCEINLINE_HINT TRangedForIterator UE_TCOMPACT_SET::begin()
```

AST · строки 1363–1363

```
1363 Возвращает TRangedForIterator(this->NumElements, GetData())
```

<a id="sym-1208379"></a>

## UE_TCOMPACT_SET::begin

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1364 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator UE_TCOMPACT_SET::begin() const
```

AST · строки 1364–1364

```
1364 Возвращает TRangedForConstIterator(this->NumElements, GetData())
```

<a id="sym-1208380"></a>

## UE_TCOMPACT_SET::end

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1365 · function

```
UE_FORCEINLINE_HINT TRangedForIterator UE_TCOMPACT_SET::end()
```

AST · строки 1365–1365

```
1365 Возвращает TRangedForIterator(this->NumElements, GetData() + this->NumElements)
```

<a id="sym-1208381"></a>

## UE_TCOMPACT_SET::end

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1366 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator UE_TCOMPACT_SET::end() const
```

AST · строки 1366–1366

```
1366 Возвращает TRangedForConstIterator(this->NumElements, GetData() + this->NumElements)
```

<a id="sym-1208382"></a>

## UE_TCOMPACT_SET::begin

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1371 · function

```
UE_FORCEINLINE_HINT ElementType * UE_TCOMPACT_SET::begin()
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1371–1371

```
1371 Возвращает GetData()
```

<a id="sym-1208383"></a>

## UE_TCOMPACT_SET::begin

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1372 · function

```
UE_FORCEINLINE_HINT const ElementType * UE_TCOMPACT_SET::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1372

```
1372 Возвращает GetData()
```

<a id="sym-1208384"></a>

## UE_TCOMPACT_SET::end

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1373 · function

```
UE_FORCEINLINE_HINT ElementType * UE_TCOMPACT_SET::end()
```

Границы Ctags · строки 1373–1373

```
1373 Возвращает GetData() + this->NumElements
```

<a id="sym-1208385"></a>

## UE_TCOMPACT_SET::end

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1374 · function

```
UE_FORCEINLINE_HINT const ElementType * UE_TCOMPACT_SET::end() const
```

AST · строки 1374–1374

```
1374 Возвращает GetData() + this->NumElements
```

<a id="sym-1208386"></a>

## UE_TCOMPACT_SET::WriteMemoryImage

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1382 · function

```
void UE_TCOMPACT_SET::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 1382–1416

```
1384 Вызывает checkf(!Writer.Is32BitTarget(), TEXT("UE_TCOMPACT_SET does not currently support freezing for 32bits"))
1385 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<InElementType>::Value)
1387   Если (this->NumElements > 0)
1389     Объявляет — const ElementType* Data = GetData();
1390     Вызывает check(Data)
1391     Объявляет — FMemoryImageWriter ArrayWriter = Writer.WritePointer(StaticGetTypeLayoutDesc<ElementType>());
1392     Вызывает ArrayWriter.WriteAlignment(GetAlignment())
1395     Вызывает ArrayWriter.WriteObjectArray(Data, StaticGetTypeLayoutDesc<ElementType>(), this->NumElements)
1396     Вызывает ArrayWriter.WritePaddingToSize(this->MaxElements * sizeof(ElementType))
1399     Объявляет — const FCompactSetLayout Layout = GetSetLayout();
1400     Объявляет — const HashCountType* HashTable = this->GetHashTableMemory(Layout);
1401     Объявляет — const uint8* HashTableDataEnd = (const uint8*)Data + Super::GetTotalMemoryRequiredInBytes(this->MaxElements, *HashTable, Layout);
1402     Вызывает ArrayWriter.WriteBytes(HashTable, HashTableDataEnd - (const uint8*)HashTable)
1404     Вызывает Writer.WriteBytes(this->NumElements)
1405     Вызывает Writer.WriteBytes(this->MaxElements)
1407   Иначе
1409     Вызывает Writer.WriteBytes(UE_TCOMPACT_SET())
1412 Иначе
1414   Вызывает Writer.WriteBytes(UE_TCOMPACT_SET())
```

<a id="sym-1208387"></a>

## UE_TCOMPACT_SET::CopyUnfrozen

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1418 · function

```
void UE_TCOMPACT_SET::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

AST · строки 1418–1448

```
1420 Операция — ::new(Dst) UE_TCOMPACT_SET()
1422 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<InElementType>::Value)
1424   Объявляет — const FTypeLayoutDesc& ElementTypeDesc = StaticGetTypeLayoutDesc<ElementType>();
1426   Объявляет — UE_TCOMPACT_SET* DstObject = static_cast<UE_TCOMPACT_SET*>(Dst);
1429   Вызывает DstObject->ResizeAllocation(this->MaxElements)
1430   Записывает в DstObject->NumElements значение this->NumElements
1432   Объявляет — const ElementType* SrcData = GetData();
1433   Объявляет — ElementType* DstData = DstObject->GetData();
1435   Цикл — for (int32 Index = 0; Index < this->NumElements; ++Index)
1437     Вызывает Context.UnfreezeObject(SrcData + Index, ElementTypeDesc, DstData + Index)
1440   Объявляет — const FCompactSetLayout Layout = GetSetLayout();
1441   Объявляет — const HashCountType* SrcHashTable = this->GetHashTableMemory(Layout);
1442   Объявляет — const uint8* SrcHashTableEnd = (const uint8 *)SrcData + Super::GetTotalMemoryRequiredInBytes(this->MaxElements, *SrcHashTable, Layout);
1444   Объявляет — HashCountType* DstHashTable = (HashCountType*)DstObject->GetHashTableMemory(Layout);
1445   Вызывает FMemory::Memcpy(DstHashTable, SrcHashTable, SrcHashTableEnd - (const uint8*)SrcHashTable)
```

<a id="sym-1208388"></a>

## UE_TCOMPACT_SET::AppendHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1450 · function

```
void UE_TCOMPACT_SET::AppendHash(const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1450–1456

```
1452 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
1454   Вызывает Freeze::AppendHash(StaticGetTypeLayoutDesc<ElementType>(), LayoutParams, Hasher)
```

<a id="sym-1208389"></a>

## UE_TCOMPACT_SET::GetAlignment

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1460 · function

```
UE_FORCEINLINE_HINT size_t UE_TCOMPACT_SET::GetAlignment()
```

AST · строки 1460–1463

```
1462 Возвращает FGenericPlatformMath::Max<size_t>(alignof(ElementType), UE::Core::CompactHashTable::GetMemoryAlignment())
```

<a id="sym-1208390"></a>

## UE_TCOMPACT_SET::GetData

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1465 · function

```
UE_FORCEINLINE_HINT ElementType * UE_TCOMPACT_SET::GetData()
```

Границы Ctags · строки 1465–1468

```
1467 Возвращает (ElementType*)this->Elements.GetAllocation()
```

<a id="sym-1208391"></a>

## UE_TCOMPACT_SET::GetData

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1470 · function

```
UE_FORCEINLINE_HINT const ElementType * UE_TCOMPACT_SET::GetData() const
```

AST · строки 1470–1473

```
1472 Возвращает (const ElementType*)this->Elements.GetAllocation()
```

<a id="sym-1208392"></a>

## UE_TCOMPACT_SET::GetSetLayout

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1475 · function

```
UE_FORCEINLINE_HINT FCompactSetLayout UE_TCOMPACT_SET::GetSetLayout()
```

AST · строки 1475–1478

```
1477 Возвращает { sizeof(ElementType), GetAlignment() }
```

<a id="sym-1208393"></a>

## UE_TCOMPACT_SET::GetHashTableView

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1480 · function

```
UE_FORCEINLINE_HINT FCompactHashTableView UE_TCOMPACT_SET::GetHashTableView()
```

AST · строки 1480–1483

```
1482 Возвращает Super::GetHashTableView(GetSetLayout())
```

<a id="sym-1208394"></a>

## UE_TCOMPACT_SET::GetConstHashTableView

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1485 · function

```
UE_FORCEINLINE_HINT FConstCompactHashTableView UE_TCOMPACT_SET::GetConstHashTableView() const
```

AST · строки 1485–1488

```
1487 Возвращает Super::GetConstHashTableView(GetSetLayout())
```

<a id="sym-1208395"></a>

## UE_TCOMPACT_SET::ResizeAllocation

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1491 · function

```
UE_FORCEINLINE_HINT void UE_TCOMPACT_SET::ResizeAllocation(SizeType NewMaxElements)
```

AST · строки 1491–1494

```
1493 Операция — (void)Super::ResizeAllocationPreserveData(NewMaxElements, GetSetLayout(), false)
```

<a id="sym-1208396"></a>

## UE_TCOMPACT_SET::ResizeAllocationPreserveData

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1497 · function

```
bool UE_TCOMPACT_SET::ResizeAllocationPreserveData(SizeType NewMaxElements,bool bPreserveHashData=true)
```

AST · строки 1497–1500

```
1499 Возвращает Super::ResizeAllocationPreserveData(NewMaxElements, GetSetLayout(), bPreserveHashData)
```

<a id="sym-1208397"></a>

## UE_TCOMPACT_SET::Rehash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1503 · function

```
void UE_TCOMPACT_SET::Rehash()
```

AST · строки 1503–1517

```
1505 Если (this->MaxElements > 0)
1507   Объявляет — const ElementType* ElementData = GetData();
1508   Объявляет — FCompactHashTableView HashTable = GetHashTableView();
1510   Вызывает HashTable.Reset()
1512   Цикл — for (int32 Index = 0; Index < this->NumElements; ++Index)
1514     Вызывает HashTable.Add(Index, KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(ElementData[Index])))
```

<a id="sym-1208398"></a>

## UE_TCOMPACT_SET::AddUninitialized

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1519 · function

```
ElementType & UE_TCOMPACT_SET::AddUninitialized(uint32 KeyHash)
```

Границы Ctags · строки 1519–1528

```
1521 Вызывает checkSlow(this->MaxElements >= 0)
1522 Если (this->NumElements == this->MaxElements)
1524   Вызывает Reserve(this->AllocatorCalculateSlackGrow(this->NumElements + 1, GetSetLayout()))
1526 Вызывает GetHashTableView().Add(this->NumElements, KeyHash)
1527 Возвращает GetData()[this->NumElements++]
```

<a id="sym-1208399"></a>

## UE_TCOMPACT_SET::FindIndexByHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1536 · function

```
SizeType UE_TCOMPACT_SET::FindIndexByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST с фрагментами · строки 1536–1565

```
1538 Если (this->NumElements == 0)
1540   Возвращает INDEX_NONE
1543 Объявляет — const ElementType* ElementData = GetData();
1544 Объявляет — const HashCountType* HashTable = this->GetHashTableMemory(GetSetLayout());
1545 Объявляет — const uint8* NextIndicesData = (const uint8*)(HashTable + 1);
1546 Объявляет — const uint32 HashCount = *HashTable;
1549 Операция — #define UE_COMPACTHASHTABLE_EXECUTEBYTYPE(Type) \ const Type* NextIndices = (const Type *)NextIndicesData; \ const Type* HashIndices = NextIndices + this->MaxElements * this->KeyStorageMultiplier; \ for (Type Index = HashIndices[KeyHash & (HashCount-1)]; Index != (Type)INDEX_NONE; Index = NextIndices[Index]) \ { \ checkSlow((SizeType)Index < this->NumElements); \ if (KeyFuncs::Matches(KeyFuncs::GetSetKey(ElementData[Index]), Key)) \ { \ return Index; \ } \ }
1561 Вызывает UE_COMPACTHASHTABLE_CALLBYTYPE(this->MaxElements)
1562 Операция — #undef UE_COMPACTHASHTABLE_EXECUTEBYTYPE
1564 Возвращает INDEX_NONE
```

<a id="sym-1208400"></a>

## UE_TCOMPACT_SET::RemoveByIndex

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1568 · function

```
void UE_TCOMPACT_SET::RemoveByIndex(const SizeType ElementIndex)
```

AST · строки 1568–1580

```
1570 Вызывает checkf(ElementIndex >= 0 && ElementIndex < this->NumElements, TEXT("Invalid ElementIndex (%d) passed to UE_TCOMPACT_SET::RemoveByIndex. NumElements=%d"), ElementIndex, this->NumElements)
1572 Объявляет — ElementType* ElementsData = GetData();
1573 Объявляет — FCompactHashTableView HashTable = GetHashTableView();
1575 Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
1576   Вызывает RemoveByIndexAndHash<IsStable>(ElementIndex, HashTable.GetStoredKey(ElementIndex, this->NumElements), ElementsData, HashTable)
1577   Ветка препроцессора — #else
1578     Вызывает RemoveByIndexAndHash<IsStable>(ElementIndex, KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(ElementsData[ElementIndex])), ElementsData, HashTable)
```

<a id="sym-1208401"></a>

## UE_TCOMPACT_SET::RemoveByIndexAndHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1583 · function

```
SizeType UE_TCOMPACT_SET::RemoveByIndexAndHash(const SizeType ElementIndex,const uint32 KeyHash,ElementType * ElementsData,FCompactHashTableView & HashTable)
```

AST · строки 1583–1617

```
1585 Объявляет — const SizeType LastElementIndex = this->NumElements - 1;
1586 Объявляет — SizeType NextIndex;
1589 Если (ElementIndex == LastElementIndex)
1591   Записывает в NextIndex значение HashTable.Remove(ElementIndex, KeyHash, ElementIndex, KeyHash)
1593   Вызывает ElementsData[LastElementIndex].~ElementType()
1595 Иначе
1595   Если (IsStable)
1597     Записывает в NextIndex значение HashTable.RemoveStable(ElementIndex, KeyHash)
1599     Вызывает ElementsData[ElementIndex].~ElementType()
1600     Вызывает RelocateConstructItems<ElementType>(ElementsData + ElementIndex, ElementsData + ElementIndex + 1, LastElementIndex - ElementIndex)
1602   Иначе
1604     Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
1605       Объявляет — const uint32 LastElementHash = HashTable.GetStoredKey(LastElementIndex, this->NumElements);
1606       Ветка препроцессора — #else
1607         Объявляет — const uint32 LastElementHash = KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(ElementsData[LastElementIndex]));
1609     Записывает в NextIndex значение HashTable.Remove(ElementIndex, KeyHash, LastElementIndex, LastElementHash)
1611     Вызывает MoveByRelocate(ElementsData[ElementIndex], ElementsData[LastElementIndex])
1614 Операция — --this->NumElements
1616 Возвращает NextIndex
```

<a id="sym-1208402"></a>

## UE_TCOMPACT_SET::RemoveImpl

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1620 · function

```
int32 UE_TCOMPACT_SET::RemoveImpl(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 1620–1654

```
1622 Вызывает checkSlow(this->NumElements > 0)
1623 Объявляет — int32 NumRemovedElements = 0;
1625 Объявляет — ElementType* ElementsData = GetData();
1626 Объявляет — FCompactHashTableView HashTable = GetHashTableView();
1628 Объявляет — SizeType ElementIndex = HashTable.GetFirst(KeyHash);
1630 Цикл с условием — while (ElementIndex != INDEX_NONE)
1632   Вызывает checkf(ElementIndex >= 0 && ElementIndex < this->NumElements, TEXT("Invalid ElementIndex (%d) passed to UE_TCOMPACT_SET::RemoveByIndexAndHash. NumElements=%d"), ElementIndex, this->NumElements)
1633   Если (KeyFuncs::Matches(KeyFuncs::GetSetKey(ElementsData[ElementIndex]), Key))
1635     Если (!KeyFuncs::bAllowDuplicateKeys)
1637       Вызывает RemoveByIndexAndHash<IsStable>(ElementIndex, KeyHash, ElementsData, HashTable)
1639       Возвращает 1
1641     Иначе
1643       Записывает в ElementIndex значение RemoveByIndexAndHash<IsStable>(ElementIndex, KeyHash, ElementsData, HashTable)
1644       Операция — NumRemovedElements++
1647   Иначе
1649     Записывает в ElementIndex значение HashTable.GetNext(ElementIndex, this->NumElements)
1653 Возвращает NumRemovedElements
```

<a id="sym-1208403"></a>

## UE_TCOMPACT_SET::RemoveImplStable

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1657 · function

```
UE_FORCEINLINE_HINT int32 UE_TCOMPACT_SET::RemoveImplStable(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 1657–1660

```
1659 Возвращает RemoveImpl<ComparableKey, true>(KeyHash, Key)
```

<a id="sym-1208404"></a>

## UE_TCOMPACT_SET

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1664 · prototype

```
UE_TCOMPACT_SET(RangeType &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208405"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1669 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1669–1672

```
1671 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1208406"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1675 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Object,void * OutDst)
```

AST · строки 1675–1679

```
1677 Вызывает Object.CopyUnfrozen(Context, OutDst)
1678 Возвращает sizeof(Object)
```

<a id="sym-1208407"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1682 · function

```
uint32 Freeze::IntrinsicAppendHash(const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1682–1686

```
1684 Вызывает UE_TCOMPACT_SET<ElementType, KeyFuncs, Allocator>::AppendHash(LayoutParams, Hasher)
1685 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1208408"></a>

## TSETPRIVATEFRIEND::Serialize

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1695 · function

```
FArchive & TSETPRIVATEFRIEND::Serialize(FArchive & Ar,UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Границы Ctags · строки 1695–1735

```
1697 Вызывает Set.CountBytes(Ar)
1699 Объявляет — int32 NumElements = Set.Num();
1700 Операция — Ar << NumElements
1702 Если (Ar.IsLoading())
1705   Вызывает DestructItems(Set.GetData(), Set.Num())
1706   Записывает в Set.NumElements значение 0
1707   Вызывает Set.ResizeAllocation(NumElements)
1709   Объявляет — ElementType* Data = Set.GetData();
1710   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
1712     Операция — Ar << *::new((void*)(Data + ElementIndex)) ElementType
1715   Записывает в Set.NumElements значение NumElements
1716   Вызывает Set.Rehash()
1718 Иначе
1720   Перебор — for (ElementType& Element : Set)
1722     Операция — Ar << Element
1729   Если (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving())
1731     Вызывает Set.Rehash()
1734 Возвращает Ar
```

<a id="sym-1208409"></a>

## TSETPRIVATEFRIEND::SerializeStructured

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1739 · function

```
void TSETPRIVATEFRIEND::SerializeStructured(FStructuredArchive::FSlot Slot,UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Set)
```

AST · строки 1739–1779

```
1741 Объявляет — int32 NumElements = Set.Num();
1742 Объявляет — FStructuredArchive::FArray Array = Slot.EnterArray(NumElements);
1744 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
1745 Если (Ar.IsLoading())
1748   Вызывает DestructItems(Set.GetData(), Set.Num())
1749   Записывает в Set.NumElements значение 0
1750   Вызывает Set.ResizeAllocation(NumElements)
1752   Объявляет — ElementType* Data = Set.GetData();
1753   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
1755     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
1756     Операция — ElementSlot << *::new((void*)(Data + ElementIndex)) ElementType
1759   Записывает в Set.NumElements значение NumElements
1760   Вызывает Set.Rehash()
1762 Иначе
1764   Перебор — for (ElementType& Element : Set)
1766     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
1767     Операция — ElementSlot << Element
1774   Если (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving())
1776     Вызывает Set.Rehash()
```

<a id="sym-1208410"></a>

## TSETPRIVATEFRIEND::LegacyCompareEqual

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1783 · function

```
bool TSETPRIVATEFRIEND::LegacyCompareEqual(const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & B)
```

AST · строки 1783–1786

```
1785 Возвращает A.Num() == B.Num() && CompareItems(A.GetData(), B.GetData(), A.Num())
```

<a id="sym-1208411"></a>

## operator <<

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1791 · function

```
FArchive & operator <<(FArchive & Ar,UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Возвращает результат TSETPRIVATEFRIEND::Serialize с аргументами Ar, Set. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1791–1794

```
1793 Возвращает TSETPRIVATEFRIEND::Serialize(Ar, Set)
```

<a id="sym-1208412"></a>

## operator <<

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1798 · function

```
void operator <<(FStructuredArchive::FSlot & Ar,UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Передаёт управление TSETPRIVATEFRIEND::SerializeStructured с аргументами Ar, Set. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1801

```
1800 Вызывает TSETPRIVATEFRIEND::SerializeStructured(Ar, Set)
```

<a id="sym-1208413"></a>

## LegacyCompareEqual

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1805 · function

```
bool LegacyCompareEqual(const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & B)
```

Возвращает результат TSETPRIVATEFRIEND::LegacyCompareEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1805–1808

```
1807 Возвращает TSETPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1208414"></a>

## LegacyCompareNotEqual

Source/Runtime/Core/Public/Containers/CompactSet.h.inl, строка 1810 · function

```
bool LegacyCompareNotEqual(const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TCOMPACT_SET<ElementType,KeyFuncs,Allocator> & B)
```

AST · строки 1810–1813

```
1812 Возвращает !TSETPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1208415"></a>

## TCompactSetBase::operator ==

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 24 · function

```
bool TCompactSetBase::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда MaxElements и правого операнда INDEX_NONE.

AST · строки 24–27

```
26 Возвращает MaxElements == INDEX_NONE
```

<a id="sym-1208416"></a>

## TCompactSetBase::IsEmpty

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 35 · function

```
UE_FORCEINLINE_HINT bool TCompactSetBase::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 35–38

```
37 Возвращает NumElements == 0
```

<a id="sym-1208417"></a>

## TCompactSetBase::Num

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 41 · function

```
UE_FORCEINLINE_HINT SizeType TCompactSetBase::Num() const
```

AST · строки 41–44

```
43 Возвращает NumElements
```

<a id="sym-1208418"></a>

## TCompactSetBase::Max

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 47 · function

```
UE_FORCEINLINE_HINT SizeType TCompactSetBase::Max() const
```

AST · строки 47–50

```
49 Возвращает MaxElements
```

<a id="sym-1208419"></a>

## TCompactSetBase::GetMaxIndex

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 53 · function

```
UE_FORCEINLINE_HINT SizeType TCompactSetBase::GetMaxIndex() const
```

AST · строки 53–56

```
55 Возвращает NumElements
```

<a id="sym-1208420"></a>

## TCompactSetBase::GetAllocatedSize

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 63 · function

```
UE_FORCEINLINE_HINT SIZE_T TCompactSetBase::GetAllocatedSize(const FCompactSetLayout Layout) const
```

AST · строки 63–71

```
65 Если (MaxElements == 0)
67   Возвращает 0
70 Возвращает GetTotalMemoryRequiredInBytes(MaxElements, *GetHashTableMemory(Layout), Layout)
```

<a id="sym-1208421"></a>

## TCompactSetBase::TCompactSetBase

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 83 · prototype

```
UE_FORCEINLINE_HINT  TCompactSetBase::TCompactSetBase()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208422"></a>

## TCompactSetBase::TCompactSetBase

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 85 · function

```
TCompactSetBase::TCompactSetBase(EConstEval)
```

AST · строки 85–90

```
86 Инициализирует — : Elements(ConstEval) , NumElements(0) , MaxElements(0)
89 Пустое тело функции.
```

<a id="sym-1208423"></a>

## TCompactSetBase::TCompactSetBase

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 92 · function

```
TCompactSetBase::TCompactSetBase(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 92–96

```
93 Инициализирует — : NumElements(0) , MaxElements(INDEX_NONE)
95 Пустое тело функции.
```

<a id="sym-1208424"></a>

## TCompactSetBase::GetHashTableMemory

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 99 · function

```
UE_FORCEINLINE_HINT const HashCountType * TCompactSetBase::GetHashTableMemory(const FCompactSetLayout Layout) const
```

AST · строки 99–102

```
101 Возвращает (const HashCountType*)(Elements.GetAllocation() + GetElementsSizeInBytes(MaxElements, Layout))
```

<a id="sym-1208425"></a>

## TCompactSetBase::GetHashTableView

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 104 · function

```
FCompactHashTableView TCompactSetBase::GetHashTableView(const FCompactSetLayout Layout)
```

AST · строки 104–109

```
106 Вызывает checkSlow(MaxElements > 0)
107 Объявляет — const HashCountType* HashTable = GetHashTableMemory(Layout);
108 Возвращает FCompactHashTableView((uint8*)(HashTable + 1), MaxElements, *HashTable, UE::Core::CompactHashTable::GetMemoryRequiredInBytes(MaxElements, *HashTable))
```

<a id="sym-1208426"></a>

## TCompactSetBase::GetConstHashTableView

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 111 · function

```
FConstCompactHashTableView TCompactSetBase::GetConstHashTableView(const FCompactSetLayout Layout) const
```

AST · строки 111–116

```
113 Вызывает checkSlow(MaxElements > 0)
114 Объявляет — const HashCountType* HashTable = GetHashTableMemory(Layout);
115 Возвращает FConstCompactHashTableView((const uint8*)(HashTable + 1), MaxElements, *HashTable, UE::Core::CompactHashTable::GetMemoryRequiredInBytes(MaxElements, *HashTable))
```

<a id="sym-1208427"></a>

## TCompactSetBase::GetHashCount

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 119 · function

```
UE_FORCEINLINE_HINT HashCountType TCompactSetBase::GetHashCount(uint32 NumElements)
```

Возвращает результат UE::Core::CompactHashTable::GetHashCount с аргументами NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает UE::Core::CompactHashTable::GetHashCount(NumElements)
```

<a id="sym-1208428"></a>

## TCompactSetBase::GetElementsSizeInBytes

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 125 · function

```
UE_FORCEINLINE_HINT size_t TCompactSetBase::GetElementsSizeInBytes(uint32 NumElements,const FCompactSetLayout Layout)
```

AST · строки 125–128

```
127 Возвращает Align(Layout.Size * NumElements, UE::Core::CompactHashTable::GetMemoryAlignment())
```

<a id="sym-1208429"></a>

## TCompactSetBase::GetTotalMemoryRequiredInBytes

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 131 · function

```
UE_FORCEINLINE_HINT size_t TCompactSetBase::GetTotalMemoryRequiredInBytes(uint32 NumElements,HashCountType HashCount,const FCompactSetLayout Layout)
```

AST · строки 131–134

```
133 Возвращает NumElements ? GetElementsSizeInBytes(NumElements, Layout) + UE::Core::CompactHashTable::GetMemoryRequiredInBytes(NumElements, HashCount) + HashCountSize : 0
```

<a id="sym-1208430"></a>

## TCompactSetBase::GetTotalMemoryRequiredInBytes

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 137 · function

```
UE_FORCEINLINE_HINT size_t TCompactSetBase::GetTotalMemoryRequiredInBytes(uint32 NumElements,const FCompactSetLayout Layout)
```

AST · строки 137–140

```
139 Возвращает NumElements ? GetElementsSizeInBytes(NumElements, Layout) + UE::Core::CompactHashTable::GetMemoryRequiredInBytes(NumElements, GetHashCount(NumElements)) + HashCountSize : 0
```

<a id="sym-1208431"></a>

## TCompactSetBase::GetMaxElementsForAvailableSpace

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 143 · function

```
SizeType TCompactSetBase::GetMaxElementsForAvailableSpace(size_t TotalBytes,HashCountType HashCount,uint32 MinElementCount,const FCompactSetLayout Layout)
```

AST · строки 143–152

```
146 Объявляет — const uint32 TypeSize = UE::Core::CompactHashTable::GetTypeSize(MinElementCount);
147 Объявляет — const uint32 TypeShift = UE::Core::CompactHashTable::GetTypeShift(MinElementCount);
148 Объявляет — const size_t AvailableBytes = TotalBytes - sizeof(HashCountType) - ((size_t)HashCount << TypeShift);
149 Объявляет — const size_t MaxElements = AvailableBytes / (Layout.Size + TypeSize * KeyStorageMultiplier);
150 Объявляет — const size_t RealAvailableBytes = AlignDown(AvailableBytes - (MaxElements << TypeShift) * KeyStorageMultiplier, UE::Core::CompactHashTable::GetMemoryAlignment());
151 Возвращает (SizeType)FMath::Min<size_t>(MaxElements, RealAvailableBytes / Layout.Size)
```

<a id="sym-1208432"></a>

## TCompactSetBase::AllocatorCalculateSlackGrow

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 154 · function

```
SizeType TCompactSetBase::AllocatorCalculateSlackGrow(SizeType NewMaxElements,const FCompactSetLayout & Layout) const
```

AST · строки 154–201

```
156 Объявляет — const HashCountType OldHashCount = MaxElements > 0 ? *(HashCountType*)(Elements.GetAllocation() + GetElementsSizeInBytes(MaxElements, Layout)) : 0;
157 Объявляет — const size_t OldSize = GetTotalMemoryRequiredInBytes(MaxElements, OldHashCount, Layout);
159 Объявляет — const HashCountType NewHashCount = GetHashCount(NewMaxElements);
160 Объявляет — const size_t NewSize = GetTotalMemoryRequiredInBytes(NewMaxElements, NewHashCount, Layout);
161 Объявляет — size_t NewSlackSize = 0;
163 Вызывает checkf(NewSize > 0 && NewSize <= MAX_int32, TEXT("Invalid size for TSet[%zd]: NewMaxElements[%d] ElementSize[%d] HashCount[%d]"), NewSize, NewMaxElements, Layout.Size, NewHashCount)
165 Если (TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
167   Записывает в NewSlackSize значение Elements.CalculateSlackGrow((SizeType)NewSize, (SizeType)OldSize, 1, Layout.Alignment)
169 Иначе
171   Записывает в NewSlackSize значение Elements.CalculateSlackGrow((SizeType)NewSize, (SizeType)OldSize, 1)
174 Если (NewSlackSize == NewSize)
177   Возвращает NewMaxElements
181 Объявляет — SizeType SlackNumElements = GetMaxElementsForAvailableSpace(NewSlackSize, NewHashCount, NewMaxElements, Layout);
182 Если (SlackNumElements <= NewMaxElements)
186   Возвращает NewMaxElements
189 Объявляет — HashCountType SlackHashCount = GetHashCount(SlackNumElements);
190 Если (SlackHashCount > NewHashCount)
193   Записывает в SlackNumElements значение SlackHashCount - 1
194   Обновляет SlackHashCount операцией /= с 2
197 Вызывает checkSlow(SlackNumElements >= NewMaxElements)
198 Вызывает checkSlow(GetTotalMemoryRequiredInBytes(SlackNumElements, SlackHashCount, Layout) <= NewSlackSize)
200 Возвращает SlackNumElements
```

<a id="sym-1208433"></a>

## TCompactSetBase::ResizeAllocation

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 203 · function

```
void TCompactSetBase::ResizeAllocation(const SizeType NewMaxElements,const FCompactSetLayout & Layout)
```

AST · строки 203–206

```
205 Операция — (void)ResizeAllocationPreserveData(NewMaxElements, Layout, false)
```

<a id="sym-1208434"></a>

## TCompactSetBase::ResizeAllocationPreserveData

Source/Runtime/Core/Public/Containers/CompactSetBase.h, строка 209 · function

```
bool TCompactSetBase::ResizeAllocationPreserveData(const SizeType NewMaxElements,const FCompactSetLayout & Layout,bool bPreserve=true)
```

AST · строки 209–288

```
211 Объявляет — bool bRequiresRehash = false;
213 Если (NewMaxElements != MaxElements)
215   Объявляет — const HashCountType OldHashCount = MaxElements > 0 ? *(HashCountType*)(Elements.GetAllocation() + GetElementsSizeInBytes(MaxElements, Layout)) : 0;
216   Объявляет — const size_t OldSize = MaxElements > 0 ? GetTotalMemoryRequiredInBytes(MaxElements, OldHashCount, Layout) : 0;
218   Объявляет — const HashCountType NewHashCount = NewMaxElements > 0 ? UE::Core::CompactHashTable::GetHashCount(NewMaxElements) : 0;
219   Объявляет — const size_t NewSize = NewMaxElements > 0 ? GetTotalMemoryRequiredInBytes(NewMaxElements, NewHashCount, Layout) : 0;
221   Вызывает checkf(NewSize >= 0 && NewSize <= MAX_int32, TEXT("Invalid size for TSet[%lld]: NewMaxElements[%d] ElementSize[%d] HashCount[%d]"), NewSize, NewMaxElements, Layout.Size, NewHashCount)
223   Если (bPreserve && NewMaxElements > MaxElements && OldHashCount == NewHashCount)
226     Если (TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
228       Вызывает Elements.ResizeAllocation((SizeType)OldSize, (SizeType)NewSize, 1, Layout.Alignment)
230     Иначе
232       Вызывает Elements.ResizeAllocation((SizeType)OldSize, (SizeType)NewSize, 1)
235     Объявляет — const uint32 NewTypeShift = UE::Core::CompactHashTable::GetTypeShift(NewMaxElements);
238     Вызывает check(NewTypeShift == UE::Core::CompactHashTable::GetTypeShift(MaxElements))
240     Объявляет — const uint8* OldHashTable = Elements.GetAllocation() + GetElementsSizeInBytes(MaxElements, Layout);
241     Объявляет — uint8* NewHashTable = Elements.GetAllocation() + GetElementsSizeInBytes(NewMaxElements, Layout);
243     Объявляет — const uint8* OldHashLocation = OldHashTable + ((size_t)MaxElements << NewTypeShift) * KeyStorageMultiplier + HashCountSize;
244     Объявляет — uint8* NewHashLocation = NewHashTable + ((size_t)NewMaxElements << NewTypeShift) * KeyStorageMultiplier + HashCountSize;
250     Вызывает FMemory::Memmove(NewHashLocation, OldHashLocation, ((size_t)NewHashCount << NewTypeShift))
252     Ветка препроцессора — #if UE_ENABLE_COMPACTHASHTABLE_KEYSTORAGE
254       Объявляет — const uint8* OldKeyStorage = OldHashTable + ((size_t)MaxElements << NewTypeShift) + HashCountSize;
255       Объявляет — uint8* NewKeyStorage = NewHashTable + ((size_t)NewMaxElements << NewTypeShift) + HashCountSize;
256       Вызывает FMemory::Memmove(NewKeyStorage, OldKeyStorage, ((size_t)NumElements << NewTypeShift))
260     Вызывает FMemory::Memmove(NewHashTable, OldHashTable, ((size_t)NumElements << NewTypeShift) + HashCountSize)
262   Иначе
265     Если (TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
267       Вызывает Elements.ResizeAllocation(NumElements * Layout.Size, (SizeType)NewSize, 1, Layout.Alignment)
269     Иначе
271       Вызывает Elements.ResizeAllocation(NumElements * Layout.Size, (SizeType)NewSize, 1)
275     Если (NewMaxElements > 0)
277       Объявляет — HashCountType* NewHashTable = (HashCountType*)(Elements.GetAllocation() + GetElementsSizeInBytes(NewMaxElements, Layout));
279       Записывает в *NewHashTable значение NewHashCount
280       Записывает в bRequiresRehash значение true
284   Записывает в MaxElements значение NewMaxElements
287 Возвращает bRequiresRehash
```

<a id="sym-1208435"></a>

## UE::TConsumeAllMpmcQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 37 · prototype

```
UE::TConsumeAllMpmcQueue::UE_NONCOPYABLE(TConsumeAllMpmcQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1208436"></a>

## UE::TConsumeAllMpmcQueue::TConsumeAllMpmcQueue

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 39 · prototype

```
UE::TConsumeAllMpmcQueue::TConsumeAllMpmcQueue()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208437"></a>

## UE::TConsumeAllMpmcQueue::~TConsumeAllMpmcQueue

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 41 · function

```
UE::TConsumeAllMpmcQueue::~TConsumeAllMpmcQueue()
```

AST · строки 41–48

```
43 Операция — static_assert(std::is_trivially_destructible_v<FNode>);
44 Если (Head.load(std::memory_order_acquire) != nullptr)
46   Вызывает ConsumeAllLifo([](T&&) {})
```

<a id="sym-1208438"></a>

## UE::TConsumeAllMpmcQueue::~TConsumeAllMpmcQueue::__anon1ff26dbe0102

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 46 · function

```
UE::TConsumeAllMpmcQueue::~TConsumeAllMpmcQueue::__anon1ff26dbe0102(T&&)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Пустое тело функции.
```

<a id="sym-1208439"></a>

## UE::TConsumeAllMpmcQueue::ProduceItem

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 54 · function

```
EConsumeAllMpmcQueueResult UE::TConsumeAllMpmcQueue::ProduceItem(ArgTypes &&...Args)
```

AST · строки 54–67

```
56 Объявляет — FNode* New = ::new(AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode;
57 Операция — ::new ((void*)&New->Item) T(Forward<ArgTypes>(Args)...)
60 Объявляет — FNode* Prev = Head.load(std::memory_order_relaxed);
61 Тело цикла — do
63   Вызывает New->Next.store(Prev, std::memory_order_relaxed)
61 Условие продолжения — (!Head.compare_exchange_weak(Prev, New, std::memory_order_acq_rel, std::memory_order_relaxed))
66 Возвращает Prev == nullptr ? EConsumeAllMpmcQueueResult::WasEmpty : EConsumeAllMpmcQueueResult::HadItems
```

<a id="sym-1208440"></a>

## UE::TConsumeAllMpmcQueue::ConsumeAllLifo

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 73 · function

```
EConsumeAllMpmcQueueResult UE::TConsumeAllMpmcQueue::ConsumeAllLifo(const F & Consumer)
```

AST · строки 73–76

```
75 Возвращает ConsumeAll<false>(Consumer)
```

<a id="sym-1208441"></a>

## UE::TConsumeAllMpmcQueue::ConsumeAllFifo

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 83 · function

```
EConsumeAllMpmcQueueResult UE::TConsumeAllMpmcQueue::ConsumeAllFifo(const F & Consumer)
```

AST · строки 83–86

```
85 Возвращает ConsumeAll<true>(Consumer)
```

<a id="sym-1208442"></a>

## UE::TConsumeAllMpmcQueue::IsEmpty

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 89 · function

```
bool UE::TConsumeAllMpmcQueue::IsEmpty() const
```

AST · строки 89–92

```
91 Возвращает Head.load(std::memory_order_relaxed) == nullptr
```

<a id="sym-1208443"></a>

## UE::TConsumeAllMpmcQueue::ConsumeAll

Source/Runtime/Core/Public/Containers/ConsumeAllMpmcQueue.h, строка 96 · function

```
EConsumeAllMpmcQueueResult UE::TConsumeAllMpmcQueue::ConsumeAll(const F & Consumer)
```

AST · строки 96–129

```
99 Объявляет — FNode* Node = Head.exchange(nullptr, std::memory_order_acq_rel);
101 Если (Node == nullptr)
103   Возвращает EConsumeAllMpmcQueueResult::WasEmpty
106 Если (bReverse)
108   Объявляет — FNode* Prev = nullptr;
109   Цикл с условием — while (Node)
111     Объявляет — FNode* Tmp = Node;
112     Записывает в Node значение Node->Next.exchange(Prev, std::memory_order_relaxed)
113     Записывает в Prev значение Tmp
115   Записывает в Node значение Prev
118 Цикл с условием — while (Node) //consume the nodes of the Queue
120   Объявляет — FNode* Next = Node->Next.load(std::memory_order_relaxed);
121   Объявляет — T* ValuePtr = Node->Item.GetTypedPtr();
122   Вызывает Consumer(MoveTemp(*ValuePtr))
123   Вызывает DestructItem(ValuePtr)
124   Вызывает AllocatorType::Free(Node)
125   Записывает в Node значение Next
128 Возвращает EConsumeAllMpmcQueueResult::HadItems
```

<a id="sym-1208444"></a>

## LlmGetActiveTag

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 31 · prototype

```
uint8 LlmGetActiveTag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1208445"></a>

## ArraySlackTrackInit

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 32 · prototype

```
void ArraySlackTrackInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1208446"></a>

## ArraySlackTrackGenerateReport

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 33 · prototype

```
void ArraySlackTrackGenerateReport(const TCHAR * Cmd,FOutputDevice & Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208447"></a>

## FArraySlackTrackingHeader::AddAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 56 · prototype

```
void FArraySlackTrackingHeader::AddAllocation()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192396) · [вариант 2](symbols-1193.md#sym-1192810)

<a id="sym-1208448"></a>

## FArraySlackTrackingHeader::RemoveAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 57 · prototype

```
void FArraySlackTrackingHeader::RemoveAllocation()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192397) · [вариант 2](symbols-1193.md#sym-1192811)

<a id="sym-1208449"></a>

## FArraySlackTrackingHeader::UpdateNumUsed

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 58 · prototype

```
void FArraySlackTrackingHeader::UpdateNumUsed(int64 NewNumUsed)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192398) · [вариант 2](symbols-1193.md#sym-1192812)

Употребления имени в той же области · [строка 559](symbols-1209.md#sym-1208486) · [строка 871](symbols-1209.md#sym-1208520)

<a id="sym-1208450"></a>

## FArraySlackTrackingHeader::Realloc

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 59 · prototype

```
FORCENOINLINE void * FArraySlackTrackingHeader::Realloc(void * Ptr,int64 Count,uint64 ElemSize,int32 Alignment)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1193.md#sym-1192399) · [вариант 2](symbols-1193.md#sym-1192813)

<a id="sym-1208451"></a>

## FArraySlackTrackingHeader::Free

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 61 · function

```
void FArraySlackTrackingHeader::Free(void * Ptr)
```

AST · строки 61–72

```
63 Если (Ptr)
65   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)((uint8*)Ptr - sizeof(FArraySlackTrackingHeader));
66   Вызывает TrackingHeader->RemoveAllocation()
68   Записывает в Ptr значение (uint8*)TrackingHeader - TrackingHeader->AllocOffset
70   Вызывает FMemory::Free(Ptr)
```

<a id="sym-1208452"></a>

## FArraySlackTrackingHeader::UpdateNumUsed

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 74 · function

```
UE_FORCEINLINE_HINT void FArraySlackTrackingHeader::UpdateNumUsed(void * Ptr,int64 NewNumUsed)
```

AST · строки 74–82

```
76 Если (Ptr)
78   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)((uint8*)Ptr - sizeof(FArraySlackTrackingHeader));
80   Вызывает TrackingHeader->UpdateNumUsed(NewNumUsed)
```

<a id="sym-1208453"></a>

## FArraySlackTrackingHeader::DisableTracking

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 84 · function

```
UE_FORCEINLINE_HINT void FArraySlackTrackingHeader::DisableTracking(void * Ptr)
```

AST · строки 84–97

```
86 Если (Ptr)
88   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)((uint8*)Ptr - sizeof(FArraySlackTrackingHeader));
90   Вызывает TrackingHeader->RemoveAllocation()
95   Записывает в TrackingHeader->ArrayNum значение INDEX_NONE
```

<a id="sym-1208454"></a>

## FArraySlackTrackingHeader::SlackSizeInBytes

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 99 · function

```
UE_FORCEINLINE_HINT int64 FArraySlackTrackingHeader::SlackSizeInBytes() const
```

AST · строки 99–102

```
101 Возвращает (ArrayMax - ArrayNum) * ElemSize
```

<a id="sym-1208455"></a>

## DefaultCalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 140 · function

```
UE_FORCEINLINE_HINT SizeType DefaultCalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T BytesPerElement,bool bAllowQuantize,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 140–167

```
142 Объявляет — SizeType Retval;
143 Вызывает checkSlow(NewMax < CurrentMax)
146 Объявляет — const SizeType CurrentSlackElements = CurrentMax - NewMax;
147 Объявляет — const SIZE_T CurrentSlackBytes = (CurrentMax - NewMax)*BytesPerElement;
148 Объявляет — const bool bTooManySlackBytes = CurrentSlackBytes >= 16384;
149 Объявляет — const bool bTooManySlackElements = 3 * NewMax < 2 * CurrentMax;
150 Если ((bTooManySlackBytes || bTooManySlackElements) && (CurrentSlackElements > 64 || !NewMax))
152   Записывает в Retval значение NewMax
153   Если (Retval > 0)
155     Если (bAllowQuantize)
157       Записывает в Retval значение (SizeType)(FMemory::QuantizeSize(Retval * BytesPerElement, Alignment) / BytesPerElement)
161 Иначе
163   Записывает в Retval значение CurrentMax
166 Возвращает Retval
```

<a id="sym-1208456"></a>

## DefaultCalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 170 · function

```
UE_FORCEINLINE_HINT SizeType DefaultCalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T BytesPerElement,bool bAllowQuantize,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 170–221

```
172 Ветка препроцессора — #if !defined(AGGRESSIVE_MEMORY_SAVING)
173   Операция — #error "AGGRESSIVE_MEMORY_SAVING must be defined"
175 Ветка препроцессора — #if AGGRESSIVE_MEMORY_SAVING
176   Объявляет — const SIZE_T FirstGrow = 1;
177   Объявляет — const SIZE_T ConstantGrow = 0;
178   Ветка препроцессора — #else
179     Объявляет — const SIZE_T FirstGrow = 4;
180     Объявляет — const SIZE_T ConstantGrow = 16;
183 Объявляет — SizeType Retval;
184 Вызывает checkSlow(NewMax > CurrentMax && NewMax > 0)
186 Объявляет — SIZE_T Grow = FirstGrow;
188 Ветка препроцессора — #if CONTAINER_INITIAL_ALLOC_ZERO_SLACK
189   Если (CurrentMax)
192     Записывает в Grow значение SIZE_T(NewMax) + UE_CONTAINER_SLACK_GROWTH_FACTOR_NUMERATOR * SIZE_T(NewMax) / UE_CONTAINER_SLACK_GROWTH_FACTOR_DENOMINATOR + ConstantGrow
194   Иначе
194     Если (SIZE_T(NewMax) > Grow)
196       Записывает в Grow значение SIZE_T(NewMax)
198   Ветка препроцессора — #else
199     Если (CurrentMax || SIZE_T(NewMax) > Grow)
202       Записывает в Grow значение SIZE_T(NewMax) + UE_CONTAINER_SLACK_GROWTH_FACTOR_NUMERATOR * SIZE_T(NewMax) / UE_CONTAINER_SLACK_GROWTH_FACTOR_DENOMINATOR + ConstantGrow
206 Если (bAllowQuantize)
208   Записывает в Retval значение (SizeType)(FMemory::QuantizeSize(Grow * BytesPerElement, Alignment) / BytesPerElement)
210 Иначе
212   Записывает в Retval значение (SizeType)Grow
215 Если (NewMax > Retval)
217   Записывает в Retval значение TNumericLimits<SizeType>::Max()
220 Возвращает Retval
```

<a id="sym-1208457"></a>

## DefaultCalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 224 · function

```
UE_FORCEINLINE_HINT SizeType DefaultCalculateSlackReserve(SizeType NewMax,SIZE_T BytesPerElement,bool bAllowQuantize,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 224–239

```
226 Объявляет — SizeType Retval = NewMax;
227 Вызывает checkSlow(NewMax > 0)
228 Если (bAllowQuantize)
230   Записывает в Retval значение (SizeType)(FMemory::QuantizeSize(SIZE_T(Retval) * SIZE_T(BytesPerElement), Alignment) / BytesPerElement)
232   Если (NewMax > Retval)
234     Записывает в Retval значение TNumericLimits<SizeType>::Max()
238 Возвращает Retval
```

<a id="sym-1208458"></a>

## FContainerAllocatorInterface::ForElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 292 · prototype

```
void FContainerAllocatorInterface::ForElementType::MoveToEmpty(ForElementType & Other)
```

Комментарий исходника

```
Moves the state of another allocator into this one.

Assumes that the allocator is currently empty, i.e. memory may be allocated but any existing elements have already been destructed (if necessary).
@param Other - The allocator to move the state from.  This allocator should be left in a valid empty state.
```

<a id="sym-1208459"></a>

## FContainerAllocatorInterface::ForElementType::MoveToEmptyFromOtherAllocator

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 302 · prototype

```
void FContainerAllocatorInterface::ForElementType::MoveToEmptyFromOtherAllocator(typename OtherAllocatorType::template ForElementType<ElementType> & Other)
```

Комментарий исходника

```
Moves the state of another allocator into this one.  The allocator can be different, and the type must be specified.
This function should only be called if TAllocatorTraits<AllocatorType>::SupportsMoveFromOtherAllocator is true.

Assumes that the allocator is currently empty, i.e. memory may be allocated but any existing elements have already been destructed (if necessary).
@param Other - The allocator to move the state from.  This allocator should be left in a valid empty state.
```

<a id="sym-1208460"></a>

## FContainerAllocatorInterface::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 305 · prototype

```
ElementType * FContainerAllocatorInterface::ForElementType::GetAllocation() const
```

Комментарий исходника

```
Accesses the container's current data.
```

<a id="sym-1208461"></a>

## FContainerAllocatorInterface::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 313 · prototype

```
void FContainerAllocatorInterface::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Комментарий исходника

```
Resizes the container's allocation.
@param CurrentNum - The number of elements that are currently constructed at the front of the allocation.
@param NewMax - The number of elements to allocate space for.
@param NumBytesPerElement - The number of bytes/element.
```

<a id="sym-1208462"></a>

## FContainerAllocatorInterface::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 328 · prototype

```
void FContainerAllocatorInterface::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Комментарий исходника

```
Resizes the container's allocation.
@param CurrentNum - The number of elements that are currently constructed at the front of the allocation.
@param NewMax - The number of elements to allocate space for.
@param NumBytesPerElement - The number of bytes/element.
@param AlignmentOfElement - The alignment of the element type.

@note  This overload only exists if TAllocatorTraits<Allocator>::SupportsElementAlignment == true.
```

<a id="sym-1208463"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 340 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just grown or shrunk to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param NumBytesPerElement - The number of bytes/element.
```

<a id="sym-1208464"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 353 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just grown or shrunk to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param NumBytesPerElement - The number of bytes/element.
@param AlignmentOfElement - The alignment of the element type.

@note  This overload only exists if TAllocatorTraits<Allocator>::SupportsElementAlignment == true.
```

<a id="sym-1208465"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 365 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just shrunk to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param CurrentMax - The number of elements for which space is currently allocated.
@param NumBytesPerElement - The number of bytes/element.
```

<a id="sym-1208466"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 380 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just shrunk to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param CurrentMax - The number of elements for which space is currently allocated.
@param NumBytesPerElement - The number of bytes/element.
@param AlignmentOfElement - The alignment of the element type.

@note  This overload only exists if TAllocatorTraits<Allocator>::SupportsElementAlignment == true.
```

<a id="sym-1208467"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 393 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just grown to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param CurrentMax - The number of elements for which space is currently allocated.
@param NumBytesPerElement - The number of bytes/element.
```

<a id="sym-1208468"></a>

## FContainerAllocatorInterface::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 408 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Комментарий исходника

```
Calculates the amount of slack to allocate for an array that has just grown to a given number of elements.
@param NewMax - The number of elements to allocate space for.
@param CurrentMax - The number of elements for which space is currently allocated.
@param NumBytesPerElement - The number of bytes/element.
@param AlignmentOfElement - The alignment of the element type.

@note  This overload only exists if TAllocatorTraits<Allocator>::SupportsElementAlignment == true.
```

<a id="sym-1208469"></a>

## FContainerAllocatorInterface::ForElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 420 · prototype

```
SIZE_T FContainerAllocatorInterface::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Комментарий исходника

```
Returns the size of any requested heap allocation currently owned by the allocator.
@param CurrentMax - The number of elements for which space is currently allocated.
@param NumBytesPerElement - The number of bytes/element.
```

<a id="sym-1208470"></a>

## FContainerAllocatorInterface::ForElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 423 · prototype

```
bool FContainerAllocatorInterface::ForElementType::HasAllocation() const
```

Комментарий исходника

```
Returns true if the allocator has made any heap allocations
```

<a id="sym-1208471"></a>

## FContainerAllocatorInterface::ForElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 426 · prototype

```
SizeType FContainerAllocatorInterface::ForElementType::GetInitialCapacity() const
```

Комментарий исходника

```
Returns number of pre-allocated elements the container can use before allocating more space
```

<a id="sym-1208472"></a>

## FContainerAllocatorInterface::ForElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 429 · prototype

```
void FContainerAllocatorInterface::ForElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

Комментарий исходника

```
Function called when ArrayNum changes for a TArray or TScriptArray, if TAllocatorTraits<Allocator>::SupportsSlackTracking == true
```

<a id="sym-1208473"></a>

## UE::Core::Private::OnInvalidAlignedHeapAllocatorNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 441 · prototype

```
void UE::Core::Private::OnInvalidAlignedHeapAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 518](symbols-1209.md#sym-1208479)

<a id="sym-1208474"></a>

## UE::Core::Private::OnInvalidSizedHeapAllocatorNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 442 · prototype

```
void UE::Core::Private::OnInvalidSizedHeapAllocatorNum(int32 IndexSize,int64 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 134](symbols-1188.md#sym-1187127) · [строка 714](symbols-1209.md#sym-1208498) · [строка 736](symbols-1209.md#sym-1208499)

<a id="sym-1208475"></a>

## TAlignedHeapAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 460 · function

```
TAlignedHeapAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 460–462

```
461 Инициализирует — : Data(nullptr)
462 Пустое тело функции.
```

<a id="sym-1208476"></a>

## TAlignedHeapAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 469 · function

```
UE_FORCEINLINE_HINT void TAlignedHeapAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 469–484

```
471 Вызывает checkSlow(this != &Other)
473 Если (Data)
475   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
476     Вызывает FArraySlackTrackingHeader::Free(Data)
477     Ветка препроцессора — #else
478       Вызывает FMemory::Free(Data)
482 Записывает в Data значение Other.Data
483 Записывает в Other.Data значение nullptr
```

<a id="sym-1208477"></a>

## TAlignedHeapAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 487 · function

```
UE_FORCEINLINE_HINT TAlignedHeapAllocator::ForAnyElementType::~ForAnyElementType()
```

AST · строки 487–497

```
489 Если (Data)
491   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
492     Вызывает FArraySlackTrackingHeader::Free(Data)
493     Ветка препроцессора — #else
494       Вызывает FMemory::Free(Data)
```

<a id="sym-1208478"></a>

## TAlignedHeapAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 500 · function

```
UE_FORCEINLINE_HINT FScriptContainerElement * TAlignedHeapAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 500–503

```
502 Возвращает Data
```

<a id="sym-1208479"></a>

## TAlignedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 504 · function

```
void TAlignedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 504–527

```
511 Если (Data || NewMax)
513   Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
516   Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
518     Вызывает UE::Core::Private::OnInvalidAlignedHeapAllocatorNum(NewMax, NumBytesPerElement)
521   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
522     Записывает в Data значение (FScriptContainerElement*)FArraySlackTrackingHeader::Realloc(Data, NewMax, NumBytesPerElement, Alignment > alignof(FArraySlackTrackingHeader) ? Alignment : alignof(FArraySlackTrackingHeader))
523     Ветка препроцессора — #else
524       Записывает в Data значение (FScriptContainerElement*)FMemory::Realloc( Data, NewMax*NumBytesPerElement, Alignment )
```

<a id="sym-1208480"></a>

## TAlignedHeapAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 528 · function

```
UE_FORCEINLINE_HINT SizeType TAlignedHeapAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1208481"></a>

## TAlignedHeapAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 532 · function

```
UE_FORCEINLINE_HINT SizeType TAlignedHeapAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1208482"></a>

## TAlignedHeapAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 536 · function

```
UE_FORCEINLINE_HINT SizeType TAlignedHeapAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, true, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1208483"></a>

## TAlignedHeapAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 541 · function

```
SIZE_T TAlignedHeapAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 541–544

```
543 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1208484"></a>

## TAlignedHeapAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 546 · function

```
bool TAlignedHeapAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 546–549

```
548 Возвращает !!Data
```

<a id="sym-1208485"></a>

## TAlignedHeapAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 551 · function

```
SizeType TAlignedHeapAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 551–554

```
553 Возвращает 0
```

<a id="sym-1208486"></a>

## TAlignedHeapAllocator::ForAnyElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 557 · function

```
UE_FORCEINLINE_HINT void TAlignedHeapAllocator::ForAnyElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

AST · строки 557–560

```
559 Вызывает FArraySlackTrackingHeader::UpdateNumUsed(Data, (int64)NewNumUsed)
```

<a id="sym-1208487"></a>

## TAlignedHeapAllocator::ForAnyElementType::DisableSlackTracking

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 564 · function

```
UE_FORCEINLINE_HINT void TAlignedHeapAllocator::ForAnyElementType::DisableSlackTracking()
```

Передаёт управление FArraySlackTrackingHeader::DisableTracking с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает FArraySlackTrackingHeader::DisableTracking(Data)
```

<a id="sym-1208488"></a>

## TAlignedHeapAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 571 · prototype

```
TAlignedHeapAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208489"></a>

## TAlignedHeapAllocator::ForAnyElementType::operator =

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 572 · prototype

```
ForAnyElementType & TAlignedHeapAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208490"></a>

## TAlignedHeapAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 585 · function

```
TAlignedHeapAllocator::ForElementType::ForElementType()
```

AST · строки 585–588

```
587 Операция — static_assert(alignof(ElementType) <= MinimumAlignment, "Using TAlignedHeapAllocator with an alignment lower than the element type's alignment - please update the alignment parameter");
```

<a id="sym-1208491"></a>

## TAlignedHeapAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 590 · function

```
UE_FORCEINLINE_HINT ElementType * TAlignedHeapAllocator::ForElementType::GetAllocation() const
```

AST · строки 590–593

```
592 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1208492"></a>

## TSizedAllocatorBase::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 642 · function

```
UE_NODEBUG  TSizedAllocatorBase::ForAnyElementType::ForAnyElementType()
```

Границы Ctags · строки 642–645

```
644 Пустое тело функции.
```

<a id="sym-1208493"></a>

## TSizedAllocatorBase::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 648 · function

```
UE_NODEBUG  TSizedAllocatorBase::ForAnyElementType::ForAnyElementType(EConstEval)
```

Границы Ctags · строки 648–650

```
650 Пустое тело функции.
```

<a id="sym-1208494"></a>

## TSizedAllocatorBase::ForAnyElementType::MoveToEmptyFromOtherAllocator

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 659 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedAllocatorBase::ForAnyElementType::MoveToEmptyFromOtherAllocator(typename OtherAllocator::ForAnyElementType & Other)
```

AST · строки 659–671

```
661 Вызывает checkSlow((void*)this != (void*)&Other)
663 Если (Data)
666   Вызывает static_cast<SubClass::ForAnyElementType*>(this)->CallFree(Data)
669 Записывает в Data значение Other.Data
670 Записывает в Other.Data значение nullptr
```

<a id="sym-1208495"></a>

## TSizedAllocatorBase::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 679 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedAllocatorBase::ForAnyElementType::MoveToEmpty(SubClass::ForAnyElementType & Other)
```

AST · строки 679–682

```
681 Вызывает this->MoveToEmptyFromOtherAllocator<SubClass>(Other)
```

<a id="sym-1208496"></a>

## TSizedAllocatorBase::ForAnyElementType::~ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 685 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT TSizedAllocatorBase::ForAnyElementType::~ForAnyElementType()
```

AST · строки 685–692

```
687 Если (Data)
690   Вызывает static_cast<SubClass::ForAnyElementType*>(this)->CallFree(Data)
```

<a id="sym-1208497"></a>

## TSizedAllocatorBase::ForAnyElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 695 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT FScriptContainerElement * TSizedAllocatorBase::ForAnyElementType::GetAllocation() const
```

AST · строки 695–698

```
697 Возвращает Data
```

<a id="sym-1208498"></a>

## TSizedAllocatorBase::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 699 · function

```
UE_NODEBUG void TSizedAllocatorBase::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 699–720

```
702 Если (Data || NewMax)
704   Операция — static_assert(sizeof(SizeType) <= sizeof(SIZE_T), "SIZE_T is expected to handle all possible sizes");
707   Объявляет — bool bInvalidResize = NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32;
708   Если (sizeof(SizeType) == sizeof(SIZE_T))
710     Записывает в bInvalidResize значение bInvalidResize || (SIZE_T)(USizeType)NewMax > (SIZE_T)TNumericLimits<SizeType>::Max() / NumBytesPerElement
712   Если (UNLIKELY(bInvalidResize))
714     Вызывает UE::Core::Private::OnInvalidSizedHeapAllocatorNum(IndexSize, NewMax, NumBytesPerElement)
718   Записывает в Data значение (FScriptContainerElement*)static_cast<SubClass::ForAnyElementType*>(this)->CallRealloc(Data, NewMax, NumBytesPerElement)
```

<a id="sym-1208499"></a>

## TSizedAllocatorBase::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 721 · function

```
UE_NODEBUG void TSizedAllocatorBase::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 721–742

```
724 Если (Data || NewMax)
726   Операция — static_assert(sizeof(SizeType) <= sizeof(SIZE_T), "SIZE_T is expected to handle all possible sizes");
729   Объявляет — bool bInvalidResize = NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32;
730   Если (sizeof(SizeType) == sizeof(SIZE_T))
732     Записывает в bInvalidResize значение bInvalidResize || ((SIZE_T)(USizeType)NewMax > (SIZE_T)TNumericLimits<SizeType>::Max() / NumBytesPerElement)
734   Если (UNLIKELY(bInvalidResize))
736     Вызывает UE::Core::Private::OnInvalidSizedHeapAllocatorNum(IndexSize, NewMax, NumBytesPerElement)
740   Записывает в Data значение (FScriptContainerElement*)static_cast<SubClass::ForAnyElementType*>(this)->CallRealloc(Data, NewMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208500"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 743 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true)
```

<a id="sym-1208501"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 747 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 747–750

```
749 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1208502"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 751 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1208503"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 755 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 755–758

```
757 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1208504"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 759 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1208505"></a>

## TSizedAllocatorBase::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 763 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedAllocatorBase::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

AST · строки 763–766

```
765 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true, (uint32)AlignmentOfElement)
```

<a id="sym-1208506"></a>

## TSizedAllocatorBase::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 768 · function

```
UE_NODEBUG SIZE_T TSizedAllocatorBase::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 768–771

```
770 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1208507"></a>

## TSizedAllocatorBase::ForAnyElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 773 · function

```
UE_NODEBUG bool TSizedAllocatorBase::ForAnyElementType::HasAllocation() const
```

AST · строки 773–776

```
775 Возвращает !!Data
```

<a id="sym-1208508"></a>

## TSizedAllocatorBase::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 778 · function

```
UE_NODEBUG SizeType TSizedAllocatorBase::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 778–781

```
780 Возвращает 0
```

<a id="sym-1208509"></a>

## TSizedAllocatorBase::ForAnyElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 786 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedAllocatorBase::ForAnyElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

AST · строки 786–790

```
787 Пустое тело функции.
```

<a id="sym-1208510"></a>

## TSizedAllocatorBase::ForAnyElementType::DisableSlackTracking

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 794 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedAllocatorBase::ForAnyElementType::DisableSlackTracking()
```

AST · строки 794–798

```
795 Пустое тело функции.
```

<a id="sym-1208511"></a>

## TSizedAllocatorBase::ForAnyElementType::CallRealloc

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 802 · prototype

```
void * TSizedAllocatorBase::ForAnyElementType::CallRealloc(void * InData,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT)
```

Явное объявление · строки 802–802

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208512"></a>

## TSizedAllocatorBase::ForAnyElementType::CallFree

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 803 · prototype

```
void TSizedAllocatorBase::ForAnyElementType::CallFree(void * InData)
```

Явное объявление · строки 803–803

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208513"></a>

## TSizedAllocatorBase::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 806 · prototype

```
TSizedAllocatorBase::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208514"></a>

## TSizedAllocatorBase::ForAnyElementType::operator =

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 807 · prototype

```
ForAnyElementType & TSizedAllocatorBase::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208515"></a>

## TSizedAllocatorBase::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 817 · prototype

```
TSizedAllocatorBase::ForElementType::ForElementType()
```

Явное объявление · строки 817–817

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208516"></a>

## TSizedAllocatorBase::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 818 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TSizedAllocatorBase::ForElementType::GetAllocation() const
```

AST · строки 818–821

```
820 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1208517"></a>

## TSizedHeapAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 850 · function

```
UE_NODEBUG  TSizedHeapAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 850–853

```
852 Вызывает UE_STATIC_DEPRECATE(5.8, (!std::is_same_v<BaseMallocType, FMemory>), "Overriding the MallocType in TSizedHeapAllocator is deprecated. Use TSizedExternalAllocator<int IndexSize, typename ExternalMallocType> instead")
```

<a id="sym-1208518"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 857 · function

```
UE_NODEBUG void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Передаёт управление SuperClass::ForAnyElementType::ResizeAllocation с аргументами CurrentNum, NewMax, NumBytesPerElement. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает SuperClass::ForAnyElementType::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement)
```

<a id="sym-1208519"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 861 · function

```
UE_NODEBUG void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Передаёт управление SuperClass::ForAnyElementType::ResizeAllocation с аргументами CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement. Сам вызов записан как отдельная инструкция.

AST · строки 861–864

```
863 Вызывает SuperClass::ForAnyElementType::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208520"></a>

## TSizedHeapAllocator::ForAnyElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 869 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedHeapAllocator::ForAnyElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

AST · строки 869–872

```
871 Вызывает FArraySlackTrackingHeader::UpdateNumUsed(Data, (int64)NewNumUsed)
```

<a id="sym-1208521"></a>

## TSizedHeapAllocator::ForAnyElementType::DisableSlackTracking

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 874 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedHeapAllocator::ForAnyElementType::DisableSlackTracking()
```

Передаёт управление FArraySlackTrackingHeader::DisableTracking с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает FArraySlackTrackingHeader::DisableTracking(Data)
```

<a id="sym-1208522"></a>

## TSizedHeapAllocator::ForAnyElementType::CallRealloc

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 880 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void * TSizedHeapAllocator::ForAnyElementType::CallRealloc(void * InData,SuperClass::SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT)
```

AST · строки 880–892

```
883 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
884   Записывает в AlignmentOfElement значение AlignmentOfElement == 0 ? 0 : (AlignmentOfElement > alignof(FArraySlackTrackingHeader) ? AlignmentOfElement : alignof(FArraySlackTrackingHeader))
888   Возвращает (FScriptContainerElement*)FArraySlackTrackingHeader::Realloc(InData, NewMax, NumBytesPerElement, AlignmentOfElement)
889   Ветка препроцессора — #else
890     Возвращает (FScriptContainerElement*)BaseMalloc::Realloc(InData, NewMax * NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208523"></a>

## TSizedHeapAllocator::ForAnyElementType::CallFree

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 893 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT void TSizedHeapAllocator::ForAnyElementType::CallFree(void * InData)
```

AST · строки 893–900

```
895 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
896   Вызывает FArraySlackTrackingHeader::Free(InData)
897   Ветка препроцессора — #else
898     Вызывает BaseMalloc::Free(InData)
```

<a id="sym-1208524"></a>

## TSizedHeapAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 908 · prototype

```
UE_NODEBUG TSizedHeapAllocator::ForElementType::ForElementType()
```

Явное объявление · строки 908–908

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208525"></a>

## TSizedHeapAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 909 · function

```
UE_NODEBUG  TSizedHeapAllocator::ForElementType::ForElementType(EConstEval)
```

Границы Ctags · строки 909–912

```
911 Пустое тело функции.
```

<a id="sym-1208526"></a>

## TSizedHeapAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 913 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TSizedHeapAllocator::ForElementType::GetAllocation() const
```

AST · строки 913–916

```
915 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1208527"></a>

## TSizedExternalAllocator::ForAnyElementType::CallRealloc

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 936 · function

```
UE_FORCEINLINE_HINT void * TSizedExternalAllocator::ForAnyElementType::CallRealloc(void * InData,SuperClass::SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT)
```

AST · строки 936–940

```
939 Возвращает (FScriptContainerElement*)ExternalMalloc::Realloc(InData, NewMax * NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208528"></a>

## TSizedExternalAllocator::ForAnyElementType::CallFree

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 941 · function

```
UE_FORCEINLINE_HINT void TSizedExternalAllocator::ForAnyElementType::CallFree(void * InData)
```

Передаёт управление ExternalMalloc::Free с аргументами InData. Сам вызов записан как отдельная инструкция.

AST · строки 941–944

```
943 Вызывает ExternalMalloc::Free(InData)
```

<a id="sym-1208529"></a>

## TSizedMallocAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 968 · function

```
TSizedMallocAllocator::ForAnyElementType::ForAnyElementType(FMalloc * InMalloc)
```

AST · строки 968–971

```
969 Инициализирует — : Malloc(InMalloc)
970 Пустое тело функции.
```

<a id="sym-1208530"></a>

## TSizedMallocAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 972 · function

```
TSizedMallocAllocator::ForAnyElementType::ForAnyElementType(ForAnyElementType && Other)
```

AST · строки 972–977

```
973 Инициализирует — : Malloc(Other.Malloc)
975 Записывает в Data значение Other.Data
976 Записывает в Other.Data значение nullptr
```

<a id="sym-1208531"></a>

## TSizedMallocAllocator::ForAnyElementType::CallRealloc

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 980 · function

```
UE_FORCEINLINE_HINT void * TSizedMallocAllocator::ForAnyElementType::CallRealloc(void * InData,SuperClass::SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT)
```

Возвращает результат Malloc->Realloc с аргументами InData, NewMax * NumBytesPerElement, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–984

```
983 Возвращает Malloc->Realloc(InData, NewMax * NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208532"></a>

## TSizedMallocAllocator::ForAnyElementType::CallFree

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 985 · function

```
UE_FORCEINLINE_HINT void TSizedMallocAllocator::ForAnyElementType::CallFree(void * InData)
```

Передаёт управление Malloc->Free с аргументами InData. Сам вызов записан как отдельная инструкция.

AST · строки 985–988

```
987 Вызывает Malloc->Free(InData)
```

<a id="sym-1208533"></a>

## TSizedMallocAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 999 · function

```
TSizedMallocAllocator::ForElementType::ForElementType(FMalloc * InMalloc)
```

AST · строки 999–1002

```
1000 Инициализирует — : ForAnyElementType(InMalloc)
1001 Пустое тело функции.
```

<a id="sym-1208534"></a>

## TSizedMallocAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1003 · function

```
TSizedMallocAllocator::ForElementType::ForElementType(ForElementType && Other)
```

AST · строки 1003–1006

```
1004 Инициализирует — : ForAnyElementType(MoveTemp(Other))
1005 Пустое тело функции.
```

<a id="sym-1208535"></a>

## TSizedMallocAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1008 · function

```
UE_FORCEINLINE_HINT ElementType * TSizedMallocAllocator::ForElementType::GetAllocation() const
```

AST · строки 1008–1011

```
1010 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1208536"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1030 · prototype

```
FORCENOINLINE void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208537"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1031 · prototype

```
FORCENOINLINE void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208538"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1032 · prototype

```
FORCENOINLINE void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208539"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1033 · prototype

```
FORCENOINLINE void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208540"></a>

## UE::Core::Private::ShrinkByDefaultOr

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1066 · function

```
bool UE::Core::Private::ShrinkByDefaultOr()
```

AST · строки 1066–1076

```
1068 Если (UE::Core::Private::CHasShrinkByDefault<AllocatorType>)
1070   Возвращает AllocatorType::ShrinkByDefault
1072 Иначе
1074   Возвращает bFallback
```

<a id="sym-1208541"></a>

## TSizedInlineAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1097 · function

```
TSizedInlineAllocator::ForElementType::ForElementType()
```

AST с фрагментами · строки 1097–1106

```
1099 Операция — UE_IF_CONSTEVAL { for (uint8& Byte : InlineData) { Byte = 0; } }
```

<a id="sym-1208542"></a>

## TSizedInlineAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1108 · function

```
TSizedInlineAllocator::ForElementType::ForElementType(EConstEval)
```

AST · строки 1108–1112

```
1109 Инициализирует — : InlineData() // Force value initialization , SecondaryData(ConstEval)
1111 Пустое тело функции.
```

<a id="sym-1208543"></a>

## TSizedInlineAllocator::ForElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1119 · function

```
UE_FORCEINLINE_HINT void TSizedInlineAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 1119–1132

```
1121 Вызывает checkSlow(this != &Other)
1123 Если (!Other.SecondaryData.GetAllocation())
1126   Вызывает RelocateConstructItems<ElementType>((void*)InlineData, Other.GetInlineElements(), NumInlineElements)
1131 Вызывает SecondaryData.MoveToEmpty(Other.SecondaryData)
```

<a id="sym-1208544"></a>

## TSizedInlineAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1135 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ElementType * TSizedInlineAllocator::ForElementType::GetAllocation() const
```

AST · строки 1135–1142

```
1137 Если (ElementType* Result = SecondaryData.GetAllocation())
1139   Возвращает Result
1141 Возвращает GetInlineElements()
```

<a id="sym-1208545"></a>

## TSizedInlineAllocator::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1144 · function

```
void TSizedInlineAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 1144–1178

```
1148 Вызывает checkSlow(CurrentNum <= NewMax)
1151 Если (NewMax <= NumInlineElements)
1154   Если (SecondaryData.GetAllocation())
1156     Вызывает RelocateConstructItems<ElementType>((void*)InlineData, (ElementType*)SecondaryData.GetAllocation(), CurrentNum)
1159     Вызывает SecondaryData.ResizeAllocation(0, 0, NumBytesPerElement)
1162 Иначе
1164   Если (!SecondaryData.GetAllocation())
1167     Вызывает SecondaryData.ResizeAllocation(0, NewMax, NumBytesPerElement)
1170     Вызывает RelocateConstructItems<ElementType>((void*)SecondaryData.GetAllocation(), GetInlineElements(), CurrentNum)
1172   Иначе
1175     Вызывает SecondaryData.ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement)
```

<a id="sym-1208546"></a>

## TSizedInlineAllocator::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1180 · function

```
void TSizedInlineAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT)
```

AST · строки 1180–1214

```
1184 Вызывает checkSlow(CurrentNum <= NewMax)
1187 Если (NewMax <= NumInlineElements)
1190   Если (SecondaryData.GetAllocation())
1192     Вызывает RelocateConstructItems<ElementType>((void*)InlineData, (ElementType*)SecondaryData.GetAllocation(), CurrentNum)
1195     Вызывает SecondaryData.ResizeAllocation(0, 0, NumBytesPerElement, AlignmentOfElement)
1198 Иначе
1200   Если (!SecondaryData.GetAllocation())
1203     Вызывает SecondaryData.ResizeAllocation(0, NewMax, NumBytesPerElement, AlignmentOfElement)
1206     Вызывает RelocateConstructItems<ElementType>((void*)SecondaryData.GetAllocation(), GetInlineElements(), CurrentNum)
1208   Иначе
1211     Вызывает SecondaryData.ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208547"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1216 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1216–1223

```
1220 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackReserve(NewMax, NumBytesPerElement)
```

<a id="sym-1208548"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1224 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT) const
```

AST · строки 1224–1231

```
1228 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackReserve(NewMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208549"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1232 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1232–1239

```
1236 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement)
```

<a id="sym-1208550"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1240 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT) const
```

AST · строки 1240–1247

```
1244 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208551"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1248 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1248–1258

```
1255 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackGrow(NewMax, CurrentMax <= NumInlineElements ? 0 : CurrentMax, NumBytesPerElement)
```

<a id="sym-1208552"></a>

## TSizedInlineAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1259 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SizeType TSizedInlineAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement=DEFAULT_ALIGNMENT) const
```

AST · строки 1259–1269

```
1266 Возвращает NewMax <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateSlackGrow(NewMax, CurrentMax <= NumInlineElements ? 0 : CurrentMax, NumBytesPerElement, AlignmentOfElement)
```

<a id="sym-1208553"></a>

## TSizedInlineAllocator::ForElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1271 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT SIZE_T TSizedInlineAllocator::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1271–1278

```
1273 Если (CurrentMax > NumInlineElements)
1275   Возвращает SecondaryData.GetAllocatedSize(CurrentMax, NumBytesPerElement)
1277 Возвращает 0
```

<a id="sym-1208554"></a>

## TSizedInlineAllocator::ForElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1280 · function

```
UE_REWRITE bool TSizedInlineAllocator::ForElementType::HasAllocation() const
```

Возвращает результат SecondaryData.HasAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1280–1283

```
1282 Возвращает SecondaryData.HasAllocation()
```

<a id="sym-1208555"></a>

## TSizedInlineAllocator::ForElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1285 · function

```
SizeType TSizedInlineAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 1285–1288

```
1287 Возвращает NumInlineElements
```

<a id="sym-1208556"></a>

## TSizedInlineAllocator::ForElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1291 · function

```
UE_FORCEINLINE_HINT void TSizedInlineAllocator::ForElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

AST · строки 1291–1297

```
1293 Если (TAllocatorTraits<SecondaryAllocator>::SupportsSlackTracking)
1295   Вызывает SecondaryData.SlackTrackerLogNum(NewNumUsed)
```

<a id="sym-1208557"></a>

## TSizedInlineAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1301 · prototype

```
TSizedInlineAllocator::ForElementType::ForElementType(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208558"></a>

## TSizedInlineAllocator::ForElementType::operator =

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1302 · prototype

```
ForElementType & TSizedInlineAllocator::ForElementType::operator =(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208559"></a>

## TSizedInlineAllocator::ForElementType::GetInlineElements

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1311 · function

```
UE_REWRITE ElementType * TSizedInlineAllocator::ForElementType::GetInlineElements() const
```

AST · строки 1311–1314

```
1313 Возвращает (ElementType*)InlineData
```

<a id="sym-1208560"></a>

## TNonRelocatableInlineAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1354 · function

```
TNonRelocatableInlineAllocator::ForElementType::ForElementType()
```

AST · строки 1354–1358

```
1355 Инициализирует — : Data(GetInlineElements())
1357 Операция — static_assert(alignof(ElementType) <= __STDCPP_DEFAULT_NEW_ALIGNMENT__, "TNonRelocatableInlineAllocator uses GMalloc's default alignment, which is lower than the element type's alignment - please consider a different approach");
```

<a id="sym-1208561"></a>

## TNonRelocatableInlineAllocator::ForElementType::~ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1360 · function

```
TNonRelocatableInlineAllocator::ForElementType::~ForElementType()
```

AST · строки 1360–1370

```
1362 Если (HasAllocation())
1364   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1365     Вызывает FArraySlackTrackingHeader::Free(Data)
1366     Ветка препроцессора — #else
1367       Вызывает FMemory::Free(Data)
```

<a id="sym-1208562"></a>

## TNonRelocatableInlineAllocator::ForElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1377 · function

```
UE_FORCEINLINE_HINT void TNonRelocatableInlineAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 1377–1400

```
1379 Вызывает checkSlow(this != &Other)
1381 Если (HasAllocation())
1383   Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1384     Вызывает FArraySlackTrackingHeader::Free(Data)
1385     Ветка препроцессора — #else
1386       Вызывает FMemory::Free(Data)
1390 Если (Other.HasAllocation())
1392   Записывает в Data значение Other.Data
1393   Записывает в Other.Data значение Other.GetInlineElements()
1395 Иначе
1397   Записывает в Data значение GetInlineElements()
1398   Вызывает RelocateConstructItems<ElementType>(GetInlineElements(), Other.GetInlineElements(), NumInlineElements)
```

<a id="sym-1208563"></a>

## TNonRelocatableInlineAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1403 · function

```
UE_FORCEINLINE_HINT ElementType * TNonRelocatableInlineAllocator::ForElementType::GetAllocation() const
```

AST · строки 1403–1406

```
1405 Возвращает Data
```

<a id="sym-1208564"></a>

## TNonRelocatableInlineAllocator::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1408 · function

```
void TNonRelocatableInlineAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 1408–1452

```
1411 Вызывает checkSlow(CurrentNum <= NewMax)
1414 Если (NewMax <= NumInlineElements)
1417   Если (HasAllocation())
1419     Вызывает RelocateConstructItems<ElementType>(GetInlineElements(), Data, CurrentNum)
1420     Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1421       Вызывает FArraySlackTrackingHeader::Free(Data)
1422       Ветка препроцессора — #else
1423         Вызывает FMemory::Free(Data)
1425     Записывает в Data значение GetInlineElements()
1428 Иначе
1430   Если (HasAllocation())
1433     Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1434       Записывает в Data значение (ElementType*)FArraySlackTrackingHeader::Realloc(Data, (int32)NewMax, (int32)NumBytesPerElement, 0)
1435       Ветка препроцессора — #else
1436         Записывает в Data значение (ElementType*)FMemory::Realloc(Data, NewMax*NumBytesPerElement)
1439   Иначе
1442     Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
1443       Записывает в Data значение (ElementType*)FArraySlackTrackingHeader::Realloc(nullptr, (int32)NewMax, (int32)NumBytesPerElement, 0)
1444       Ветка препроцессора — #else
1445         Записывает в Data значение (ElementType*)FMemory::Realloc(nullptr, NewMax*NumBytesPerElement)
1449     Вызывает RelocateConstructItems<ElementType>(Data, GetInlineElements(), CurrentNum)
```

<a id="sym-1208565"></a>

## TNonRelocatableInlineAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1454 · function

```
UE_FORCEINLINE_HINT SizeType TNonRelocatableInlineAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1454–1458

```
1457 Возвращает (NewMax <= NumInlineElements) ? NumInlineElements : DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true)
```

<a id="sym-1208566"></a>

## TNonRelocatableInlineAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1460 · function

```
UE_FORCEINLINE_HINT SizeType TNonRelocatableInlineAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1460–1464

```
1463 Возвращает (NewMax <= NumInlineElements) ? NumInlineElements : DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1208567"></a>

## TNonRelocatableInlineAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1466 · function

```
UE_FORCEINLINE_HINT SizeType TNonRelocatableInlineAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1466–1470

```
1469 Возвращает (NewMax <= NumInlineElements) ? NumInlineElements : DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true)
```

<a id="sym-1208568"></a>

## TNonRelocatableInlineAllocator::ForElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1472 · function

```
SIZE_T TNonRelocatableInlineAllocator::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1472–1475

```
1474 Возвращает HasAllocation() ? (CurrentMax * NumBytesPerElement) : 0
```

<a id="sym-1208569"></a>

## TNonRelocatableInlineAllocator::ForElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1477 · function

```
UE_FORCEINLINE_HINT bool TNonRelocatableInlineAllocator::ForElementType::HasAllocation() const
```

AST · строки 1477–1480

```
1479 Возвращает Data != GetInlineElements()
```

<a id="sym-1208570"></a>

## TNonRelocatableInlineAllocator::ForElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1482 · function

```
SizeType TNonRelocatableInlineAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 1482–1485

```
1484 Возвращает NumInlineElements
```

<a id="sym-1208571"></a>

## TNonRelocatableInlineAllocator::ForElementType::SlackTrackerLogNum

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1488 · function

```
UE_FORCEINLINE_HINT void TNonRelocatableInlineAllocator::ForElementType::SlackTrackerLogNum(SizeType NewNumUsed)
```

AST · строки 1488–1496

```
1490 Если (HasAllocation())
1492   Объявляет — FArraySlackTrackingHeader* TrackingHeader = (FArraySlackTrackingHeader*)((uint8*)Data - sizeof(FArraySlackTrackingHeader));
1494   Вызывает TrackingHeader->UpdateNumUsed((int64)NewNumUsed)
```

<a id="sym-1208572"></a>

## TNonRelocatableInlineAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1500 · prototype

```
TNonRelocatableInlineAllocator::ForElementType::ForElementType(const ForElementType &)
```

Явное объявление · строки 1500–1500

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208573"></a>

## TNonRelocatableInlineAllocator::ForElementType::operator =

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1501 · prototype

```
ForElementType & TNonRelocatableInlineAllocator::ForElementType::operator =(const ForElementType &)
```

Явное объявление · строки 1501–1501

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1208574"></a>

## TNonRelocatableInlineAllocator::ForElementType::GetInlineElements

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1510 · function

```
UE_FORCEINLINE_HINT ElementType * TNonRelocatableInlineAllocator::ForElementType::GetInlineElements() const
```

AST · строки 1510–1513

```
1512 Возвращает (ElementType*)InlineData
```

<a id="sym-1208575"></a>

## TFixedAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1545 · function

```
TFixedAllocator::ForElementType::ForElementType()
```

AST · строки 1545–1547

```
1546 Пустое тело функции.
```

<a id="sym-1208576"></a>

## TFixedAllocator::ForElementType::MoveToEmpty

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1554 · function

```
UE_FORCEINLINE_HINT void TFixedAllocator::ForElementType::MoveToEmpty(ForElementType & Other)
```

AST · строки 1554–1560

```
1556 Вызывает checkSlow(this != &Other)
1559 Вызывает RelocateConstructItems<ElementType>((void*)InlineData, Other.GetInlineElements(), NumInlineElements)
```

<a id="sym-1208577"></a>

## TFixedAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1563 · function

```
UE_FORCEINLINE_HINT ElementType * TFixedAllocator::ForElementType::GetAllocation() const
```

Возвращает результат GetInlineElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1566

```
1565 Возвращает GetInlineElements()
```

<a id="sym-1208578"></a>

## TFixedAllocator::ForElementType::ResizeAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1568 · function

```
void TFixedAllocator::ForElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Передаёт управление check с аргументами NewMax >= 0 && NewMax <= NumInlineElements. Сам вызов записан как отдельная инструкция.

AST · строки 1568–1572

```
1571 Вызывает check(NewMax >= 0 && NewMax <= NumInlineElements)
```

<a id="sym-1208579"></a>

## TFixedAllocator::ForElementType::CalculateSlackReserve

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1574 · function

```
UE_FORCEINLINE_HINT SizeType TFixedAllocator::ForElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1574–1579

```
1577 Вызывает check(NewMax <= NumInlineElements)
1578 Возвращает NumInlineElements
```

<a id="sym-1208580"></a>

## TFixedAllocator::ForElementType::CalculateSlackShrink

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1580 · function

```
UE_FORCEINLINE_HINT SizeType TFixedAllocator::ForElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1580–1585

```
1583 Вызывает check(CurrentMax <= NumInlineElements)
1584 Возвращает NumInlineElements
```

<a id="sym-1208581"></a>

## TFixedAllocator::ForElementType::CalculateSlackGrow

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1586 · function

```
UE_FORCEINLINE_HINT SizeType TFixedAllocator::ForElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1586–1591

```
1589 Вызывает check(NewMax <= NumInlineElements)
1590 Возвращает NumInlineElements
```

<a id="sym-1208582"></a>

## TFixedAllocator::ForElementType::GetAllocatedSize

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1593 · function

```
SIZE_T TFixedAllocator::ForElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 1593–1596

```
1595 Возвращает 0
```

<a id="sym-1208583"></a>

## TFixedAllocator::ForElementType::HasAllocation

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1598 · function

```
bool TFixedAllocator::ForElementType::HasAllocation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1598–1601

```
1600 Возвращает false
```

<a id="sym-1208584"></a>

## TFixedAllocator::ForElementType::GetInitialCapacity

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1603 · function

```
SizeType TFixedAllocator::ForElementType::GetInitialCapacity() const
```

AST · строки 1603–1606

```
1605 Возвращает NumInlineElements
```

<a id="sym-1208585"></a>

## TFixedAllocator::ForElementType::ForElementType

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1609 · prototype

```
TFixedAllocator::ForElementType::ForElementType(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208586"></a>

## TFixedAllocator::ForElementType::operator =

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1610 · prototype

```
ForElementType & TFixedAllocator::ForElementType::operator =(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1208587"></a>

## TFixedAllocator::ForElementType::GetInlineElements

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1616 · function

```
ElementType * TFixedAllocator::ForElementType::GetInlineElements() const
```

AST · строки 1616–1619

```
1618 Возвращает (ElementType*)InlineData
```

<a id="sym-1208588"></a>

## UE::Core::Private::CompactSetAllocatorHelpers::CalculateRequiredBytes

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1701 · function

```
int32 UE::Core::Private::CompactSetAllocatorHelpers::CalculateRequiredBytes()
```

AST · строки 1701–1707

```
1703 Объявляет — constexpr uint32 TypeSize = 1 + (NumInlineElements > 0xff) + (NumInlineElements > 0xffff) * 2;
1704 Объявляет — constexpr uint32 HashSize = NumInlineElements < 8 ? 4 : FGenericPlatformMath::RoundUpToPowerOfTwo((NumInlineElements / 2) + 1);
1705 Объявляет — constexpr uint32 IndexStorageSize = NumInlineElements * KeyStorageMultiplier;
1706 Возвращает Align(NumInlineElements*ElementSize, 4) + 4 + (IndexStorageSize + HashSize) * TypeSize
```

<a id="sym-1208589"></a>

## TSparseSetAllocator::GetNumberOfHashBuckets

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1793 · function

```
UE_FORCEINLINE_HINT uint32 TSparseSetAllocator::GetNumberOfHashBuckets(uint32 NumHashedElements)
```

AST · строки 1793–1801

```
1795 Если (NumHashedElements >= MinNumberOfHashedElements)
1797   Возвращает FPlatformMath::RoundUpToPowerOfTwo(NumHashedElements / AverageNumberOfElementsPerHashBucket + BaseNumberOfHashBuckets)
1800 Возвращает 1
```

<a id="sym-1208590"></a>

## TInlineSparseSetAllocator::GetNumberOfHashBuckets

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1841 · function

```
UE_FORCEINLINE_HINT uint32 TInlineSparseSetAllocator::GetNumberOfHashBuckets(uint32 NumHashedElements)
```

AST · строки 1841–1855

```
1843 Объявляет — const uint32 NumDesiredHashBuckets = FPlatformMath::RoundUpToPowerOfTwo(NumHashedElements / AverageNumberOfElementsPerHashBucket);
1844 Если (NumDesiredHashBuckets < NumInlineHashBuckets)
1846   Возвращает NumInlineHashBuckets
1849 Если (NumHashedElements < MinNumberOfHashedElements)
1851   Возвращает NumInlineHashBuckets
1854 Возвращает NumDesiredHashBuckets
```

<a id="sym-1208591"></a>

## TFixedSparseSetAllocator::GetNumberOfHashBuckets

Source/Runtime/Core/Public/Containers/ContainerAllocationPolicies.h, строка 1878 · function

```
UE_FORCEINLINE_HINT uint32 TFixedSparseSetAllocator::GetNumberOfHashBuckets(uint32 NumHashedElements)
```

AST · строки 1878–1892

```
1880 Объявляет — const uint32 NumDesiredHashBuckets = FPlatformMath::RoundUpToPowerOfTwo(NumHashedElements / AverageNumberOfElementsPerHashBucket);
1881 Если (NumDesiredHashBuckets < NumInlineHashBuckets)
1883   Возвращает NumInlineHashBuckets
1886 Если (NumHashedElements < MinNumberOfHashedElements)
1888   Возвращает NumInlineHashBuckets
1891 Возвращает NumDesiredHashBuckets
```

<a id="sym-1208592"></a>

## TContainerElementTypeCompatibility::__anon7f5193220102

Source/Runtime/Core/Public/Containers/ContainerElementTypeCompatibility.h, строка 20 · function

```
InElementType & TContainerElementTypeCompatibility::__anon7f5193220102(IterBeginType& InIt)
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — []
20 Возвращает *InIt
```

<a id="sym-1208593"></a>

## TContainerElementTypeCompatibility::ReinterpretRange

Source/Runtime/Core/Public/Containers/ContainerElementTypeCompatibility.h, строка 20 · function

```
void TContainerElementTypeCompatibility::ReinterpretRange(IterBeginType Iter,IterEndType IterEnd,OperatorType Operator=[](IterBeginType & InIt)->InElementType &{})
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1208594"></a>

## TContainerElementTypeCompatibility::__anon7f5193220202

Source/Runtime/Core/Public/Containers/ContainerElementTypeCompatibility.h, строка 25 · function

```
InElementType & TContainerElementTypeCompatibility::__anon7f5193220202(IterBeginType& InIt)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает *InIt
```

<a id="sym-1208595"></a>

## TContainerElementTypeCompatibility::ReinterpretRangeContiguous

Source/Runtime/Core/Public/Containers/ContainerElementTypeCompatibility.h, строка 25 · function

```
void TContainerElementTypeCompatibility::ReinterpretRangeContiguous(IterBeginType Iter,IterEndType IterEnd,SizeType Size,OperatorType Operator=[](IterBeginType & InIt)->InElementType &{})
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1208596"></a>

## TContainerElementTypeCompatibility::CopyingFromOtherType

Source/Runtime/Core/Public/Containers/ContainerElementTypeCompatibility.h, строка 29 · function

```
void TContainerElementTypeCompatibility::CopyingFromOtherType()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1208597"></a>

## UE::Core::Private::OnInvalidArrayNum

Source/Runtime/Core/Public/Containers/ContainerHelpers.h, строка 9 · prototype

```
void UE::Core::Private::OnInvalidArrayNum(unsigned long long NewNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189192)

<a id="sym-1208598"></a>

## UE::Core::Private::OnInvalidSetNum

Source/Runtime/Core/Public/Containers/ContainerHelpers.h, строка 10 · prototype

```
void UE::Core::Private::OnInvalidSetNum(unsigned long long NewNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189193)

<a id="sym-1208599"></a>

## UE::Deque::Private::WrapAround

Source/Runtime/Core/Public/Containers/Deque.h, строка 29 · function

```
UE_FORCEINLINE_HINT InSizeType UE::Deque::Private::WrapAround(InSizeType Index,InSizeType Range)
```

AST · строки 29–32

```
31 Возвращает (Index < Range) ? Index : Index - Range
```

<a id="sym-1208600"></a>

## UE::Deque::Private::TIteratorBase::TIteratorBase

Source/Runtime/Core/Public/Containers/Deque.h, строка 44 · prototype

```
UE::Deque::Private::TIteratorBase::TIteratorBase()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208601"></a>

## UE::Deque::Private::TIteratorBase::TIteratorBase

Source/Runtime/Core/Public/Containers/Deque.h, строка 50 · function

```
UE::Deque::Private::TIteratorBase::TIteratorBase(ElementType * Data,SizeType Range,SizeType Offset)
```

AST · строки 50–53

```
51 Инициализирует — : Data(Data), Range(Range), Offset(Offset)
52 Пустое тело функции.
```

<a id="sym-1208602"></a>

## UE::Deque::Private::TIteratorBase::Dereference

Source/Runtime/Core/Public/Containers/Deque.h, строка 55 · function

```
UE_FORCEINLINE_HINT ElementType & UE::Deque::Private::TIteratorBase::Dereference() const
```

Границы Ctags · строки 55–58

```
57 Возвращает *(Data + WrapAround(Offset, Range))
```

<a id="sym-1208603"></a>

## UE::Deque::Private::TIteratorBase::Increment

Source/Runtime/Core/Public/Containers/Deque.h, строка 60 · function

```
void UE::Deque::Private::TIteratorBase::Increment()
```

AST · строки 60–64

```
62 Вызывает checkSlow(Offset + 1 < Range * 2)
63 Операция — Offset++
```

<a id="sym-1208604"></a>

## UE::Deque::Private::TIteratorBase::Equals

Source/Runtime/Core/Public/Containers/Deque.h, строка 66 · function

```
UE_FORCEINLINE_HINT bool UE::Deque::Private::TIteratorBase::Equals(const TIteratorBase & Other) const
```

AST · строки 66–69

```
68 Возвращает Data + Offset == Other.Data + Other.Offset
```

<a id="sym-1208605"></a>

## TDeque::TDeque

Source/Runtime/Core/Public/Containers/Deque.h, строка 107 · function

```
TDeque::TDeque()
```

AST · строки 107–109

```
107 Инициализирует — : Capacity(Storage.GetInitialCapacity())
108 Пустое тело функции.
```

<a id="sym-1208606"></a>

## TDeque::TDeque

Source/Runtime/Core/Public/Containers/Deque.h, строка 111 · function

```
TDeque::TDeque(TDeque && Other)
```

AST · строки 111–114

```
113 Вызывает MoveUnchecked(MoveTemp(Other))
```

<a id="sym-1208607"></a>

## TDeque::TDeque

Source/Runtime/Core/Public/Containers/Deque.h, строка 116 · function

```
TDeque::TDeque(const TDeque & Other)
```

AST · строки 116–120

```
117 Инициализирует — : Capacity(Storage.GetInitialCapacity())
119 Вызывает CopyUnchecked(Other)
```

<a id="sym-1208608"></a>

## TDeque::TDeque

Source/Runtime/Core/Public/Containers/Deque.h, строка 122 · function

```
TDeque::TDeque(std::initializer_list<ElementType> InList)
```

AST · строки 122–126

```
123 Инициализирует — : Capacity(Storage.GetInitialCapacity())
125 Вызывает CopyUnchecked(InList)
```

<a id="sym-1208609"></a>

## TDeque::~TDeque

Source/Runtime/Core/Public/Containers/Deque.h, строка 128 · function

```
TDeque::~TDeque()
```

AST · строки 128–133

```
130 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TArray can only be used with trivially relocatable types")
132 Вызывает Empty()
```

<a id="sym-1208610"></a>

## TDeque::operator =

Source/Runtime/Core/Public/Containers/Deque.h, строка 135 · function

```
TDeque & TDeque::operator =(TDeque && Other)
```

Границы Ctags · строки 135–143

```
137 Если (this != &Other)
139   Вызывает Reset()
140   Вызывает MoveUnchecked(MoveTemp(Other))
142 Возвращает *this
```

<a id="sym-1208611"></a>

## TDeque::operator =

Source/Runtime/Core/Public/Containers/Deque.h, строка 145 · function

```
TDeque & TDeque::operator =(const TDeque & Other)
```

Границы Ctags · строки 145–153

```
147 Если (this != &Other)
149   Вызывает Reset()
150   Вызывает CopyUnchecked(Other)
152 Возвращает *this
```

<a id="sym-1208612"></a>

## TDeque::operator =

Source/Runtime/Core/Public/Containers/Deque.h, строка 155 · function

```
TDeque & TDeque::operator =(std::initializer_list<ElementType> InList)
```

Границы Ctags · строки 155–160

```
157 Вызывает Reset()
158 Вызывает CopyUnchecked(InList)
159 Возвращает *this
```

<a id="sym-1208613"></a>

## TDeque::operator []

Source/Runtime/Core/Public/Containers/Deque.h, строка 162 · function

```
const ElementType & TDeque::operator [](SizeType Index) const
```

Границы Ctags · строки 162–166

```
164 Вызывает CheckValidIndex(Index)
165 Возвращает GetData()[UE::Deque::Private::WrapAround(Head + Index, Capacity)]
```

<a id="sym-1208614"></a>

## TDeque::operator []

Source/Runtime/Core/Public/Containers/Deque.h, строка 168 · function

```
ElementType & TDeque::operator [](SizeType Index)
```

Границы Ctags · строки 168–172

```
170 Вызывает CheckValidIndex(Index)
171 Возвращает GetData()[UE::Deque::Private::WrapAround(Head + Index, Capacity)]
```

<a id="sym-1208615"></a>

## TDeque::Last

Source/Runtime/Core/Public/Containers/Deque.h, строка 174 · function

```
const ElementType & TDeque::Last() const
```

Границы Ctags · строки 174–178

```
176 Вызывает CheckValidIndex(0)
177 Возвращает GetData()[UE::Deque::Private::WrapAround(Tail + Capacity - 1, Capacity)]
```

<a id="sym-1208616"></a>

## TDeque::Last

Source/Runtime/Core/Public/Containers/Deque.h, строка 180 · function

```
ElementType & TDeque::Last()
```

Границы Ctags · строки 180–184

```
182 Вызывает CheckValidIndex(0)
183 Возвращает GetData()[UE::Deque::Private::WrapAround(Tail + Capacity - 1, Capacity)]
```

<a id="sym-1208617"></a>

## TDeque::First

Source/Runtime/Core/Public/Containers/Deque.h, строка 186 · function

```
const ElementType & TDeque::First() const
```

Границы Ctags · строки 186–190

```
188 Вызывает CheckValidIndex(0)
189 Возвращает GetData()[Head]
```

<a id="sym-1208618"></a>

## TDeque::First

Source/Runtime/Core/Public/Containers/Deque.h, строка 192 · function

```
ElementType & TDeque::First()
```

Границы Ctags · строки 192–196

```
194 Вызывает CheckValidIndex(0)
195 Возвращает GetData()[Head]
```

<a id="sym-1208619"></a>

## TDeque::IsEmpty

Source/Runtime/Core/Public/Containers/Deque.h, строка 198 · function

```
UE_FORCEINLINE_HINT bool TDeque::IsEmpty() const
```

Возвращает результат применения оператора ! к Count.

AST · строки 198–201

```
200 Возвращает !Count
```

<a id="sym-1208620"></a>

## TDeque::Max

Source/Runtime/Core/Public/Containers/Deque.h, строка 203 · function

```
UE_FORCEINLINE_HINT SizeType TDeque::Max() const
```

AST · строки 203–206

```
205 Возвращает Capacity
```

<a id="sym-1208621"></a>

## TDeque::Num

Source/Runtime/Core/Public/Containers/Deque.h, строка 208 · function

```
UE_FORCEINLINE_HINT SizeType TDeque::Num() const
```

AST · строки 208–211

```
210 Возвращает Count
```

<a id="sym-1208622"></a>

## TDeque::GetAllocatedSize

Source/Runtime/Core/Public/Containers/Deque.h, строка 219 · function

```
UE_FORCEINLINE_HINT SIZE_T TDeque::GetAllocatedSize() const
```

AST · строки 219–222

```
221 Возвращает Storage.GetAllocatedSize(Capacity, sizeof(ElementType))
```

<a id="sym-1208623"></a>

## TDeque::EmplaceLast

Source/Runtime/Core/Public/Containers/Deque.h, строка 229 · function

```
ElementType & TDeque::EmplaceLast(ArgsType &&...Args)
```

Границы Ctags · строки 229–237

```
231 Вызывает GrowIfRequired()
232 Объявляет — ElementType* Target = GetData() + Tail;
233 Операция — ::new ((void*)Target) ElementType(Forward<ArgsType>(Args)...)
234 Записывает в Tail значение UE::Deque::Private::WrapAround(Tail + 1, Capacity)
235 Операция — Count++
236 Возвращает *Target
```

<a id="sym-1208624"></a>

## TDeque::EmplaceFirst

Source/Runtime/Core/Public/Containers/Deque.h, строка 244 · function

```
ElementType & TDeque::EmplaceFirst(ArgsType &&...Args)
```

Границы Ctags · строки 244–252

```
246 Вызывает GrowIfRequired()
247 Записывает в Head значение UE::Deque::Private::WrapAround(Head + Capacity - 1, Capacity)
248 Объявляет — ElementType* Target = GetData() + Head;
249 Операция — ::new ((void*)Target) ElementType(Forward<ArgsType>(Args)...)
250 Операция — Count++
251 Возвращает *Target
```

<a id="sym-1208625"></a>

## TDeque::PushLast

Source/Runtime/Core/Public/Containers/Deque.h, строка 257 · function

```
UE_FORCEINLINE_HINT void TDeque::PushLast(const ElementType & Element)
```

Передаёт управление EmplaceLast с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает EmplaceLast(Element)
```

<a id="sym-1208626"></a>

## TDeque::PushLast

Source/Runtime/Core/Public/Containers/Deque.h, строка 262 · function

```
UE_FORCEINLINE_HINT void TDeque::PushLast(ElementType && Element)
```

AST · строки 262–265

```
264 Вызывает EmplaceLast(MoveTempIfPossible(Element))
```

<a id="sym-1208627"></a>

## TDeque::PushFirst

Source/Runtime/Core/Public/Containers/Deque.h, строка 270 · function

```
UE_FORCEINLINE_HINT void TDeque::PushFirst(const ElementType & Element)
```

Передаёт управление EmplaceFirst с аргументами Element. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает EmplaceFirst(Element)
```

<a id="sym-1208628"></a>

## TDeque::PushFirst

Source/Runtime/Core/Public/Containers/Deque.h, строка 275 · function

```
UE_FORCEINLINE_HINT void TDeque::PushFirst(ElementType && Element)
```

AST · строки 275–278

```
277 Вызывает EmplaceFirst(MoveTempIfPossible(Element))
```

<a id="sym-1208629"></a>

## TDeque::PopLast

Source/Runtime/Core/Public/Containers/Deque.h, строка 284 · function

```
void TDeque::PopLast()
```

AST · строки 284–291

```
286 Вызывает CheckValidIndex(0)
287 Объявляет — const SizeType NextTail = UE::Deque::Private::WrapAround(Tail + Capacity - 1, Capacity);
288 Вызывает DestructItem(GetData() + NextTail)
289 Записывает в Tail значение NextTail
290 Операция — Count--
```

<a id="sym-1208630"></a>

## TDeque::PopFirst

Source/Runtime/Core/Public/Containers/Deque.h, строка 297 · function

```
void TDeque::PopFirst()
```

AST · строки 297–303

```
299 Вызывает CheckValidIndex(0)
300 Вызывает DestructItem(GetData() + Head)
301 Записывает в Head значение UE::Deque::Private::WrapAround(Head + 1, Capacity)
302 Операция — Count--
```

<a id="sym-1208631"></a>

## TDeque::TryPopLast

Source/Runtime/Core/Public/Containers/Deque.h, строка 309 · function

```
bool TDeque::TryPopLast(ElementType & OutValue)
```

AST · строки 309–321

```
311 Если (IsEmpty())
313   Возвращает false
315 Объявляет — const SizeType NextTail = UE::Deque::Private::WrapAround(Tail + Capacity - 1, Capacity);
316 Записывает в OutValue значение MoveTempIfPossible(GetData()[NextTail])
317 Вызывает DestructItem(GetData() + NextTail)
318 Записывает в Tail значение NextTail
319 Операция — Count--
320 Возвращает true
```

<a id="sym-1208632"></a>

## TDeque::TryPopFirst

Source/Runtime/Core/Public/Containers/Deque.h, строка 327 · function

```
bool TDeque::TryPopFirst(ElementType & OutValue)
```

AST · строки 327–338

```
329 Если (IsEmpty())
331   Возвращает false
333 Записывает в OutValue значение MoveTempIfPossible(GetData()[Head])
334 Вызывает DestructItem(GetData() + Head)
335 Записывает в Head значение UE::Deque::Private::WrapAround(Head + 1, Capacity)
336 Операция — Count--
337 Возвращает true
```

<a id="sym-1208633"></a>

## TDeque::Reset

Source/Runtime/Core/Public/Containers/Deque.h, строка 343 · function

```
void TDeque::Reset()
```

AST · строки 343–358

```
345 Если (Count)
347   Если (Head < Tail)
349     Вызывает DestructItems(GetData() + Head, Count)
351   Иначе
353     Вызывает DestructItems(GetData(), Tail)
354     Вызывает DestructItems(GetData() + Head, Capacity - Head)
357 Записывает в Head значение Tail = Count = 0
```

<a id="sym-1208634"></a>

## TDeque::Empty

Source/Runtime/Core/Public/Containers/Deque.h, строка 363 · function

```
void TDeque::Empty()
```

AST · строки 363–371

```
365 Вызывает Reset()
366 Если (Capacity)
368   Вызывает Storage.ResizeAllocation(0, 0, sizeof(ElementType))
369   Записывает в Capacity значение Storage.GetInitialCapacity()
```

<a id="sym-1208635"></a>

## TDeque::Reserve

Source/Runtime/Core/Public/Containers/Deque.h, строка 376 · function

```
void TDeque::Reserve(SizeType InCount)
```

AST · строки 376–382

```
378 Если (Capacity < InCount)
380   Вызывает Grow(Storage.CalculateSlackReserve(InCount, sizeof(ElementType)))
```

<a id="sym-1208636"></a>

## TDeque::begin

Source/Runtime/Core/Public/Containers/Deque.h, строка 387 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TDeque::begin() const
```

Возвращает результат GetIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает GetIterator(Head)
```

<a id="sym-1208637"></a>

## TDeque::begin

Source/Runtime/Core/Public/Containers/Deque.h, строка 391 · function

```
UE_FORCEINLINE_HINT IteratorType TDeque::begin()
```

Возвращает результат GetIterator с аргументами Head. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает GetIterator(Head)
```

<a id="sym-1208638"></a>

## TDeque::end

Source/Runtime/Core/Public/Containers/Deque.h, строка 395 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TDeque::end() const
```

Возвращает результат GetIterator с аргументами Head + Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает GetIterator(Head + Count)
```

<a id="sym-1208639"></a>

## TDeque::end

Source/Runtime/Core/Public/Containers/Deque.h, строка 399 · function

```
UE_FORCEINLINE_HINT IteratorType TDeque::end()
```

Возвращает результат GetIterator с аргументами Head + Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает GetIterator(Head + Count)
```

<a id="sym-1208640"></a>

## TDeque::GetData

Source/Runtime/Core/Public/Containers/Deque.h, строка 411 · function

```
UE_FORCEINLINE_HINT const ElementType * TDeque::GetData() const
```

AST · строки 411–414

```
413 Возвращает (const ElementType*)Storage.GetAllocation()
```

<a id="sym-1208641"></a>

## TDeque::GetData

Source/Runtime/Core/Public/Containers/Deque.h, строка 416 · function

```
UE_FORCEINLINE_HINT ElementType * TDeque::GetData()
```

Границы Ctags · строки 416–419

```
418 Возвращает (ElementType*)Storage.GetAllocation()
```

<a id="sym-1208642"></a>

## TDeque::GetIterator

Source/Runtime/Core/Public/Containers/Deque.h, строка 421 · function

```
UE_FORCEINLINE_HINT ConstIteratorType TDeque::GetIterator(SizeType HeadOffset) const
```

AST · строки 421–424

```
423 Возвращает ConstIteratorType(InPlace, GetData(), Max(), HeadOffset)
```

<a id="sym-1208643"></a>

## TDeque::GetIterator

Source/Runtime/Core/Public/Containers/Deque.h, строка 426 · function

```
UE_FORCEINLINE_HINT IteratorType TDeque::GetIterator(SizeType HeadOffset)
```

AST · строки 426–429

```
428 Возвращает IteratorType(InPlace, GetData(), Max(), HeadOffset)
```

<a id="sym-1208644"></a>

## TDeque::Grow

Source/Runtime/Core/Public/Containers/Deque.h, строка 435 · function

```
void TDeque::Grow(SizeType InCapacity)
```

AST · строки 435–446

```
437 Вызывает checkSlow(Capacity < InCapacity)
438 Если (Count)
440   Вызывает Linearize()
442 Вызывает Storage.ResizeAllocation(Count, InCapacity, sizeof(ElementType))
443 Записывает в Capacity значение InCapacity
444 Записывает в Head значение 0
445 Записывает в Tail значение Count
```

<a id="sym-1208645"></a>

## TDeque::GrowIfRequired

Source/Runtime/Core/Public/Containers/Deque.h, строка 452 · function

```
void TDeque::GrowIfRequired()
```

AST · строки 452–458

```
454 Если (Count == Capacity)
456   Вызывает Grow(Storage.CalculateSlackGrow(Count + 1, Capacity, sizeof(ElementType)))
```

<a id="sym-1208646"></a>

## TDeque::CopyUnchecked

Source/Runtime/Core/Public/Containers/Deque.h, строка 464 · function

```
void TDeque::CopyUnchecked(const TDeque & Other)
```

AST · строки 464–477

```
466 Вызывает checkSlow(!Count)
467 Если (Other.Count)
469   Вызывает Reserve(Other.Count)
470   Вызывает CopyElements(Other)
472 Иначе
475   Записывает в Capacity значение Other.Storage.GetInitialCapacity()
```

<a id="sym-1208647"></a>

## TDeque::CopyUnchecked

Source/Runtime/Core/Public/Containers/Deque.h, строка 479 · function

```
void TDeque::CopyUnchecked(std::initializer_list<ElementType> InList)
```

AST · строки 479–493

```
481 Объявляет — const SizeType InCount = static_cast<SizeType>(InList.size());
482 Вызывает checkSlow(!Count)
483 Если (InCount)
485   Вызывает Reserve(InCount)
486   Вызывает ConstructItems<ElementType>(GetData(), &*InList.begin(), InCount)
487   Записывает в Tail значение Count = InCount
489 Иначе
491   Записывает в Capacity значение Storage.GetInitialCapacity()
```

<a id="sym-1208648"></a>

## TDeque::MoveUnchecked

Source/Runtime/Core/Public/Containers/Deque.h, строка 499 · function

```
void TDeque::MoveUnchecked(TDeque && Other)
```

AST · строки 499–516

```
501 Вызывает checkSlow(!Count)
502 Если (Other.Count)
504   Вызывает Storage.MoveToEmpty(Other.Storage)
505   Записывает в Capacity значение Other.Capacity
506   Записывает в Count значение Other.Count
507   Записывает в Head значение Other.Head
508   Записывает в Tail значение Other.Tail
509   Записывает в Other.Capacity значение Other.Storage.GetInitialCapacity()
510   Записывает в Other.Count значение Other.Head = Other.Tail = 0
512 Иначе
514   Записывает в Capacity значение Other.Storage.GetInitialCapacity()
```

<a id="sym-1208649"></a>

## TDeque::CopyElements

Source/Runtime/Core/Public/Containers/Deque.h, строка 522 · function

```
void TDeque::CopyElements(const TDeque & Other)
```

AST · строки 522–537

```
524 Если (Other.Head < Other.Tail)
526   Вызывает ConstructItems<ElementType>(GetData(), Other.GetData() + Other.Head, Other.Count)
528 Иначе
530   Объявляет — const SizeType HeadToEndOffset = Other.Capacity - Other.Head;
531   Вызывает ConstructItems<ElementType>(GetData(), Other.GetData() + Other.Head, HeadToEndOffset)
532   Вызывает ConstructItems<ElementType>(GetData() + HeadToEndOffset, Other.GetData(), Other.Tail)
534 Записывает в Count значение Other.Count
535 Записывает в Head значение 0
536 Записывает в Tail значение UE::Deque::Private::WrapAround(Count, Capacity)
```

<a id="sym-1208650"></a>

## TDeque::Linearize

Source/Runtime/Core/Public/Containers/Deque.h, строка 544 · function

```
void TDeque::Linearize()
```

AST · строки 544–559

```
546 Если (Head < Tail)
548   Вызывает ShiftElementsLeft(Count)
550 Иначе
552   Объявляет — ElementAllocatorType TempStorage;
553   Вызывает TempStorage.ResizeAllocation(0, Tail, sizeof(ElementType))
554   Вызывает RelocateConstructItems<ElementType>(TempStorage.GetAllocation(), GetData(), Tail)
555   Объявляет — const SizeType HeadToEndOffset = Capacity - Head;
556   Вызывает ShiftElementsLeft(HeadToEndOffset)
557   Вызывает RelocateConstructItems<ElementType>(GetData() + HeadToEndOffset, (ElementType*)TempStorage.GetAllocation(), Tail)
```

<a id="sym-1208651"></a>

## TDeque::ShiftElementsLeft

Source/Runtime/Core/Public/Containers/Deque.h, строка 564 · function

```
void TDeque::ShiftElementsLeft(SizeType InCount)
```

AST · строки 564–577

```
566 Если (Head == 0)
568   Завершает вызов без значения
570 Объявляет — SizeType Offset = 0;
571 Цикл с условием — while (Offset < InCount)
573   Объявляет — const SizeType Step = FMath::Min(Head, InCount - Offset);
574   Вызывает RelocateConstructItems<ElementType>(GetData() + Offset, GetData() + Head + Offset, Step)
575   Обновляет Offset операцией += с Step
```

<a id="sym-1208652"></a>

## TDeque::CheckValidIndex

Source/Runtime/Core/Public/Containers/Deque.h, строка 579 · function

```
void TDeque::CheckValidIndex(SizeType Index) const
```

AST · строки 579–586

```
581 Вызывает checkSlow((Count >= 0) & (Capacity >= Count))
582 Если (AllocatorType::RequireRangeCheck)
584   Вызывает checkf((Index >= 0) & (Index < Count), TEXT("Parameter index %d exceeds container size %d"), Index, Count)
```

<a id="sym-1208653"></a>

## TDeque::operator ==

Source/Runtime/Core/Public/Containers/Deque.h, строка 592 · function

```
bool TDeque::operator ==(const TDeque & Right) const
```

AST · строки 592–609

```
594 Если (Num() == Right.Num())
596   Объявляет — auto EndIt = end();
597   Объявляет — auto LeftIt = begin();
598   Объявляет — auto RightIt = Right.begin();
599   Цикл с условием — while (LeftIt != EndIt)
601     Если (*LeftIt++ != *RightIt++)
603       Возвращает false
606   Возвращает true
608 Возвращает false
```

<a id="sym-1208654"></a>

## TDeque::operator !=

Source/Runtime/Core/Public/Containers/Deque.h, строка 612 · function

```
bool TDeque::operator !=(const TDeque & Right) const
```

AST · строки 612–615

```
614 Возвращает !(*this == Right)
```

<a id="sym-1208655"></a>

## UE::DirectoryTree::FixupPathSeparator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 21 · prototype

```
void UE::DirectoryTree::FixupPathSeparator(FStringBuilderBase & InOutPath,int32 StartIndex,TCHAR InSeparatorChar)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189260)

<a id="sym-1208656"></a>

## UE::DirectoryTree::FindInsertionIndex

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 22 · prototype

```
int32 UE::DirectoryTree::FindInsertionIndex(int32 NumChildNodes,const TUniquePtr<FString[]> & RelPaths,FStringView FirstPathComponent,bool & bOutExists)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189261)

<a id="sym-1208657"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 55 · prototype

```
ENUM_CLASS_FLAGS(EDirectoryTreeGetFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1208658"></a>

## TDirectoryTree::TDirectoryTree

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 99 · prototype

```
TDirectoryTree::TDirectoryTree()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208746)

<a id="sym-1208659"></a>

## TDirectoryTree::TDirectoryTree

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 101 · prototype

```
TDirectoryTree::TDirectoryTree(const TDirectoryTree & Other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208660"></a>

## TDirectoryTree::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 102 · prototype

```
TDirectoryTree & TDirectoryTree::operator =(const TDirectoryTree & Other)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208661"></a>

## TDirectoryTree::TDirectoryTree

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 104 · prototype

```
TDirectoryTree::TDirectoryTree(TDirectoryTree && Other)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208662"></a>

## TDirectoryTree::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 105 · prototype

```
TDirectoryTree & TDirectoryTree::operator =(TDirectoryTree && Other)
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208663"></a>

## TDirectoryTree::FindOrAdd

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 112 · prototype

```
ValueType & TDirectoryTree::FindOrAdd(FStringView Path,bool * bOutExisted=nullptr)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208747)

Комментарий исходника

```
Add a path to the tree if it does not already exist. Construct default Value for it if it did not already exist.
Return a reference to the added or existing Value. Optionally report whether the path already existed.
This reference can be invalidated by any operations that modify the tree.
```

<a id="sym-1208664"></a>

## TDirectoryTree::Empty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 114 · prototype

```
void TDirectoryTree::Empty()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208748)

Комментарий исходника

```
Remove all paths and all memory usage from the tree.
```

<a id="sym-1208665"></a>

## TDirectoryTree::Remove

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 116 · prototype

```
void TDirectoryTree::Remove(FStringView Path,bool * bOutExisted=nullptr)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208749)

Комментарий исходника

```
Remove a path from the tree and optionally report whether it existed.
```

<a id="sym-1208666"></a>

## TDirectoryTree::Shrink

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 118 · prototype

```
void TDirectoryTree::Shrink()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208750)

Комментарий исходника

```
Free unused slack memory throughout the tree by reallocating containers tightly to their current size.
```

<a id="sym-1208667"></a>

## TDirectoryTree::IsEmpty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 121 · prototype

```
bool TDirectoryTree::IsEmpty() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208751)

Комментарий исходника

```
Return true if no paths are in the tree.
```

<a id="sym-1208668"></a>

## TDirectoryTree::Num

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 123 · prototype

```
int32 TDirectoryTree::Num() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208752)

Комментарий исходника

```
Return the number of paths in the tree.
```

<a id="sym-1208669"></a>

## TDirectoryTree::GetAllocatedSize

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 125 · prototype

```
SIZE_T TDirectoryTree::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208753)

Комментарий исходника

```
How much memory is used by *this, not counting sizeof(*this).
```

<a id="sym-1208670"></a>

## TDirectoryTree::Contains

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 128 · prototype

```
bool TDirectoryTree::Contains(FStringView Path) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208754)

Комментарий исходника

```
Return whether the given path has been added to the tree.
```

<a id="sym-1208671"></a>

## TDirectoryTree::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 130 · prototype

```
const ValueType * TDirectoryTree::Find(FStringView Path) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208755)

Комментарий исходника

```
Return a const pointer to the Value set for the given path, or null if it does not exist.
```

<a id="sym-1208672"></a>

## TDirectoryTree::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 132 · prototype

```
ValueType * TDirectoryTree::Find(FStringView Path)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208756)

Комментарий исходника

```
Return a pointer to the Value set for the given path, or null if it does not exist.
```

<a id="sym-1208673"></a>

## TDirectoryTree::ContainsPathOrParent

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 134 · prototype

```
bool TDirectoryTree::ContainsPathOrParent(FStringView Path) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208757)

Комментарий исходника

```
Return whether the given path or any of its parent paths exist in the tree.
```

<a id="sym-1208674"></a>

## TDirectoryTree::FindClosestValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 139 · prototype

```
const ValueType * TDirectoryTree::FindClosestValue(FStringView Path) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208758)

Комментарий исходника

```
Return a const pointer to the path's value if it exists, or to its closest parent path's value,
if any of them exist. Otherwise return nullptr.
```

<a id="sym-1208675"></a>

## TDirectoryTree::FindClosestValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 144 · prototype

```
ValueType * TDirectoryTree::FindClosestValue(FStringView Path)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208759)

Комментарий исходника

```
Return a pointer to the path's value if it exists, or to its closest parent path's value,
if any of them exist. Otherwise return nullptr.
```

<a id="sym-1208676"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 149 · prototype

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FStringBuilderBase & OutPath,const ValueType ** OutValue=nullptr) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208762)

Комментарий исходника

```
Return whether the given path or any of its parent paths exist in the tree. If it exists,
return the discovered path, and optionally return a const pointer to the value of that path.
```

<a id="sym-1208677"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 154 · prototype

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FStringBuilderBase & OutPath,ValueType ** OutValue)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208763)

Комментарий исходника

```
Return whether the given path or any of its parent paths exist in the tree. If it exists,
return the discovered path, and optionally return a pointer to the value of that path.
```

<a id="sym-1208678"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 159 · prototype

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FString & OutPath,const ValueType ** OutValue=nullptr) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208760)

Комментарий исходника

```
Return whether the given path or any of its parent paths exist in the tree. If it exists,
return the discovered path, and optionally return a const pointer to the value of that path.
```

<a id="sym-1208679"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 164 · prototype

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FString & OutPath,ValueType ** OutValue)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208761)

Комментарий исходника

```
Return whether the given path or any of its parent paths exist in the tree. If it exists,
return the discovered path, and optionally return a pointer to the value of that path.
```

<a id="sym-1208680"></a>

## TDirectoryTree::ContainsChildPaths

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 169 · prototype

```
bool TDirectoryTree::ContainsChildPaths(FStringView Path) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208768)

Комментарий исходника

```
Return whether any children of the given path have been added to the tree.
```

<a id="sym-1208681"></a>

## TDirectoryTree::TryGetChildren

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 178 · prototype

```
bool TDirectoryTree::TryGetChildren(FStringView Path,TArray<FString> & OutRelativeChildNames,EDirectoryTreeGetFlags Flags=EDirectoryTreeGetFlags::None) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208769)

Комментарий исходника

```
Report the children (optionally recursive or not, optionally implied or not) in the tree of a given Path
(optionally skipped if implied). @see EDirectoryTreeGetFlags.
Relative paths of discovered children will be appended to OutRelativeChildNames.

@return true iff (the path is found in the tree and either it is an added path or ImpliedParent was requested).
```

<a id="sym-1208682"></a>

## TDirectoryTree::begin

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 182 · prototype

```
FIterator TDirectoryTree::begin()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208822)

Комментарий исходника

```
Ranged-for accessor for elements in the tree. Same behavior as @see CreateIterator.
```

<a id="sym-1208683"></a>

## TDirectoryTree::begin

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 183 · prototype

```
FConstIterator TDirectoryTree::begin() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208823)

<a id="sym-1208684"></a>

## TDirectoryTree::end

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 184 · prototype

```
FIterationSentinel TDirectoryTree::end() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208824)

<a id="sym-1208685"></a>

## TDirectoryTree::CreateIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 187 · prototype

```
FIterator TDirectoryTree::CreateIterator()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208818)

Комментарий исходника

```
Iterator accessor for path,value pairs that were added to the tree. @see FIterator.
```

<a id="sym-1208686"></a>

## TDirectoryTree::CreateConstIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 188 · prototype

```
FConstIterator TDirectoryTree::CreateConstIterator() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208819)

<a id="sym-1208687"></a>

## TDirectoryTree::CreateIteratorForImplied

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 197 · prototype

```
FPointerIterator TDirectoryTree::CreateIteratorForImplied()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208820)

Комментарий исходника

```
Iterator accessor for all paths, added or implied, in the tree. For paths that were added to the tree, the
ValueType* on the iterator is non-null and points to the added Value.
For implied paths that are parent directories of child paths in the tree the Value pointer of the iterator is
the value of their closest parent in the tree, or nullptr if none of their parents were added to the tree.
@see FPointerIterator.
```

<a id="sym-1208688"></a>

## TDirectoryTree::CreateConstIteratorForImplied

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 198 · prototype

```
FConstPointerIterator TDirectoryTree::CreateConstIteratorForImplied() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208821)

<a id="sym-1208689"></a>

## TDirectoryTree::TIterator::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 218 · prototype

```
TPair<FStringView,ViewedValueType &> TDirectoryTree::TIterator::operator *() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208807)

<a id="sym-1208690"></a>

## TDirectoryTree::TIterator::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 219 · prototype

```
bool TDirectoryTree::TIterator::operator !=(const FIterationSentinel &) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208809)

<a id="sym-1208691"></a>

## TDirectoryTree::TIterator::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 220 · prototype

```
TIterator & TDirectoryTree::TIterator::operator ++()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208810)

<a id="sym-1208692"></a>

## TDirectoryTree::TIterator::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 222 · prototype

```
TDirectoryTree::TIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208811)

<a id="sym-1208693"></a>

## TDirectoryTree::TIterator::operator ->

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 225 · prototype

```
TArrowWrapper<TPair<FStringView,ViewedValueType &>> TDirectoryTree::TIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208808)

Комментарий исходника

```
Support Iter->Key and Iter->Value.
```

<a id="sym-1208694"></a>

## TDirectoryTree::TIterator::TIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 228 · prototype

```
TDirectoryTree::TIterator::TIterator(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208806)

<a id="sym-1208695"></a>

## TDirectoryTree::TPointerIterator::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 241 · prototype

```
TPair<FStringView,ViewedValueType * > TDirectoryTree::TPointerIterator::operator *() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208813)

<a id="sym-1208696"></a>

## TDirectoryTree::TPointerIterator::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 242 · prototype

```
bool TDirectoryTree::TPointerIterator::operator !=(const FIterationSentinel &) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208815)

<a id="sym-1208697"></a>

## TDirectoryTree::TPointerIterator::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 243 · prototype

```
TPointerIterator & TDirectoryTree::TPointerIterator::operator ++()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208816)

<a id="sym-1208698"></a>

## TDirectoryTree::TPointerIterator::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 245 · prototype

```
TDirectoryTree::TPointerIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208817)

<a id="sym-1208699"></a>

## TDirectoryTree::TPointerIterator::operator ->

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 248 · prototype

```
TArrowWrapper<TPair<FStringView,ViewedValueType * >> TDirectoryTree::TPointerIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208814)

Комментарий исходника

```
Support Iter->Key and Iter->Value.
```

<a id="sym-1208700"></a>

## TDirectoryTree::TPointerIterator::TPointerIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 251 · prototype

```
TDirectoryTree::TPointerIterator::TPointerIterator(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208812)

<a id="sym-1208701"></a>

## TDirectoryTree::FTreeNode::FTreeNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 277 · prototype

```
TDirectoryTree::FTreeNode::FTreeNode()
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208702"></a>

## TDirectoryTree::FTreeNode::FTreeNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 278 · prototype

```
TDirectoryTree::FTreeNode::FTreeNode(FTreeNode && Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208772)

<a id="sym-1208703"></a>

## TDirectoryTree::FTreeNode::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 279 · prototype

```
FTreeNode & TDirectoryTree::FTreeNode::operator =(FTreeNode && Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208773)

<a id="sym-1208704"></a>

## TDirectoryTree::FTreeNode::FTreeNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 280 · prototype

```
TDirectoryTree::FTreeNode::FTreeNode(const FTreeNode & Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208770)

<a id="sym-1208705"></a>

## TDirectoryTree::FTreeNode::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 281 · prototype

```
FTreeNode & TDirectoryTree::FTreeNode::operator =(const FTreeNode & Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208771)

<a id="sym-1208706"></a>

## TDirectoryTree::FTreeNode::Reset

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 284 · prototype

```
void TDirectoryTree::FTreeNode::Reset()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208774)

Комментарий исходника

```
Remove Value and ChildNodes, return state to default-constructed state.
```

<a id="sym-1208707"></a>

## TDirectoryTree::FTreeNode::GetNumChildNodes

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 286 · prototype

```
int32 TDirectoryTree::FTreeNode::GetNumChildNodes() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208775)

<a id="sym-1208708"></a>

## TDirectoryTree::FTreeNode::FindOrAdd

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 292 · prototype

```
ValueType & TDirectoryTree::FTreeNode::FindOrAdd(FStringView InRelPath,bool & bOutExisted)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208783)

Комментарий исходника

```
Recursively search the node's subtree to find the given relative directory name, adding nodes for the path
and its parents if required. Return reference to the added or existing node's value.
```

<a id="sym-1208709"></a>

## TDirectoryTree::FTreeNode::Remove

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 294 · prototype

```
void TDirectoryTree::FTreeNode::Remove(FStringView InRelPath,bool & bOutExisted)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208784)

Комментарий исходника

```
Remove the Value if it exists in the tree.
```

<a id="sym-1208710"></a>

## TDirectoryTree::FTreeNode::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 296 · prototype

```
ValueType * TDirectoryTree::FTreeNode::Find(FStringView InRelPath)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208785)

Комментарий исходника

```
Return pointer to the Value stored in RelPath, if RelPath exists in the tree.
```

<a id="sym-1208711"></a>

## TDirectoryTree::FTreeNode::ContainsChildPaths

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 304 · prototype

```
bool TDirectoryTree::FTreeNode::ContainsChildPaths(FStringView InRelPath) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208786)

Комментарий исходника

```
Recursively search this node's subtree for the given relative path, then return whether that path has any
children. Returns false if the given relative path doesn't exist in the tree or if it is an explicit path
with no children. Returns true if the given path is implicit (there is a node representing a sub-path of it)
or if it is an explicit path with direct or indirect children.
```

<a id="sym-1208712"></a>

## TDirectoryTree::FTreeNode::TryGetChildren

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 306 · prototype

```
bool TDirectoryTree::FTreeNode::TryGetChildren(FStringBuilderBase & ReportedPathPrefix,TCHAR InPathSeparator,FStringView InRelPath,TArray<FString> & OutRelativeChildNames,EDirectoryTreeGetFlags Flags) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208787)

<a id="sym-1208713"></a>

## TDirectoryTree::FTreeNode::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 313 · prototype

```
ValueType * TDirectoryTree::FTreeNode::TryFindClosestPath(FStringView RelPath,FStringBuilderBase * OutPath,TCHAR SeparatorChar)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208788)

Комментарий исходника

```
Recursively search the node's subtree to find the given RelPath. Return whether the path or any parent is
found, and if any is found and Outpath is present, append relative path of the discovered path into OutPath.
```

<a id="sym-1208714"></a>

## TDirectoryTree::FTreeNode::IsEmpty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 316 · prototype

```
bool TDirectoryTree::FTreeNode::IsEmpty() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208789)

Комментарий исходника

```
Are no paths contained within the node.
```

<a id="sym-1208715"></a>

## TDirectoryTree::FTreeNode::GetAllocatedSize

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 318 · prototype

```
SIZE_T TDirectoryTree::FTreeNode::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208790)

Комментарий исходника

```
How much memory is used by *this, not counting sizeof(*this).
```

<a id="sym-1208716"></a>

## TDirectoryTree::FTreeNode::Shrink

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 321 · prototype

```
void TDirectoryTree::FTreeNode::Shrink()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208791)

Комментарий исходника

```
Reduce memory used in buffers.
```

<a id="sym-1208717"></a>

## TDirectoryTree::FTreeNode::HasValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 328 · prototype

```
bool TDirectoryTree::FTreeNode::HasValue() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208777)

Комментарий исходника

```
Report whether the node has a value, which is equivalent to the node's path existing in the DirectoryTree.
Nodes might exist in the tree without their path existing, if they are parent paths that have not been
added.
```

<a id="sym-1208718"></a>

## TDirectoryTree::FTreeNode::GetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 330 · prototype

```
ValueType & TDirectoryTree::FTreeNode::GetValue()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208778)

Комментарий исходника

```
Get a reference to the node's Value. Invalid to call if !HasValue.
```

<a id="sym-1208719"></a>

## TDirectoryTree::FTreeNode::GetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 332 · prototype

```
const ValueType & TDirectoryTree::FTreeNode::GetValue() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208779)

Комментарий исходника

```
Get a reference to the node's Value. Invalid to call if !HasValue.
```

<a id="sym-1208720"></a>

## TDirectoryTree::FTreeNode::SetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 334 · prototype

```
void TDirectoryTree::FTreeNode::SetValue(ValueType && InValue)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208780)

Комментарий исходника

```
Set HasValue=true, and move InValue into the node's value, after destructing any existing old value.
```

<a id="sym-1208721"></a>

## TDirectoryTree::FTreeNode::SetDefaultValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 336 · prototype

```
void TDirectoryTree::FTreeNode::SetDefaultValue()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208781)

Комментарий исходника

```
Set HasValue=true, and default-construct the node's value, after destructing any existing old value.
```

<a id="sym-1208722"></a>

## TDirectoryTree::FTreeNode::RemoveValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 338 · prototype

```
void TDirectoryTree::FTreeNode::RemoveValue()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208782)

Комментарий исходника

```
Set HasValue=false, and destruct any existing old value.
```

<a id="sym-1208723"></a>

## TDirectoryTree::FTreeNode::FixupDirectChildrenPathSeparator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 340 · prototype

```
void TDirectoryTree::FTreeNode::FixupDirectChildrenPathSeparator(TCHAR OldSeparator,TCHAR NewSeparator)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208797)

<a id="sym-1208724"></a>

## TDirectoryTree::FTreeNode::SetNumChildNodes

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 346 · prototype

```
void TDirectoryTree::FTreeNode::SetNumChildNodes(int32 InNumChildNodes)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208776)

<a id="sym-1208725"></a>

## TDirectoryTree::FTreeNode::FindInsertionIndex

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 353 · prototype

```
int32 TDirectoryTree::FTreeNode::FindInsertionIndex(FStringView FirstPathComponent,bool & bOutExists) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208792)

Комментарий исходника

```
Search the sorted ChildNode RelPaths for the given FirstPathComponent, which must be only a single
path component, and return the index either of the existing path or where the path should be inserted
if new. Also report whether it exists.
```

<a id="sym-1208726"></a>

## TDirectoryTree::FTreeNode::InsertChildNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 355 · prototype

```
FTreeNode & TDirectoryTree::FTreeNode::InsertChildNode(int32 InsertionIndex,FString && RelPath,FTreeNode && ChildNode)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208793)

Комментарий исходника

```
Insert the given RelPath and ChildNode at the given index; must be the index from FindInsertionIndex.
```

<a id="sym-1208727"></a>

## TDirectoryTree::FTreeNode::RemoveChildNodeAt

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 357 · prototype

```
void TDirectoryTree::FTreeNode::RemoveChildNodeAt(int32 RemoveIndex)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208794)

Комментарий исходника

```
Remove the RelPath and ChildNode from the given index.
```

<a id="sym-1208728"></a>

## TDirectoryTree::FTreeNode::ConditionalCompactNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 360 · prototype

```
void TDirectoryTree::FTreeNode::ConditionalCompactNode(FString & RelPath,FTreeNode & ChildNode)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208795)

Комментарий исходника

```
Merge the node with its direct child if possible, and if so adjust the input RelPath to match.
```

<a id="sym-1208729"></a>

## TDirectoryTree::FTreeNode::Realloc

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 362 · prototype

```
void TDirectoryTree::FTreeNode::Realloc(int32 NewCapacity)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208796)

Комментарий исходника

```
Reallocate the NumChildNodes arrays to match the given new capacity.
```

<a id="sym-1208730"></a>

## TDirectoryTree::FIteratorInternal::FIteratorInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 377 · prototype

```
TDirectoryTree::FIteratorInternal::FIteratorInternal(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208798)

<a id="sym-1208731"></a>

## TDirectoryTree::FIteratorInternal::FIteratorInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 382 · prototype

```
TDirectoryTree::FIteratorInternal::FIteratorInternal(FIteratorInternal && Other)
```

Явное объявление · строки 382–382

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208732"></a>

## TDirectoryTree::FIteratorInternal::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 383 · prototype

```
FIteratorInternal & TDirectoryTree::FIteratorInternal::operator =(FIteratorInternal && Other)
```

Явное объявление · строки 383–383

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1208733"></a>

## TDirectoryTree::FIteratorInternal::FIteratorInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 384 · prototype

```
TDirectoryTree::FIteratorInternal::FIteratorInternal(const FIteratorInternal & Other)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208734"></a>

## TDirectoryTree::FIteratorInternal::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 385 · prototype

```
FIteratorInternal & TDirectoryTree::FIteratorInternal::operator =(const FIteratorInternal & Other)
```

Явное объявление · строки 385–385

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1208735"></a>

## TDirectoryTree::FIteratorInternal::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 387 · prototype

```
TPair<FStringView,ValueType * > TDirectoryTree::FIteratorInternal::operator *() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208799)

<a id="sym-1208736"></a>

## TDirectoryTree::FIteratorInternal::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 388 · prototype

```
bool TDirectoryTree::FIteratorInternal::operator !=(const FIterationSentinel &) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208801)

<a id="sym-1208737"></a>

## TDirectoryTree::FIteratorInternal::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 389 · prototype

```
FIteratorInternal & TDirectoryTree::FIteratorInternal::operator ++()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208802)

<a id="sym-1208738"></a>

## TDirectoryTree::FIteratorInternal::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 391 · prototype

```
TDirectoryTree::FIteratorInternal::operator bool() const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208800)

<a id="sym-1208739"></a>

## TDirectoryTree::FIteratorInternal::FStackData::FStackData

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 396 · prototype

```
TDirectoryTree::FIteratorInternal::FStackData::FStackData(FTreeNode & InNode,ValueType * ParentClosestValue)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208805)

<a id="sym-1208740"></a>

## TDirectoryTree::FIteratorInternal::TraverseToValid

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 408 · prototype

```
void TDirectoryTree::FIteratorInternal::TraverseToValid()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208803)

<a id="sym-1208741"></a>

## TDirectoryTree::FIteratorInternal::IncrementRemainingChildRelPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 409 · prototype

```
void TDirectoryTree::FIteratorInternal::IncrementRemainingChildRelPath(FStackData * Data)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208804)

<a id="sym-1208742"></a>

## TDirectoryTree::NormalizePathForReading

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 419 · prototype

```
bool TDirectoryTree::NormalizePathForReading(FStringView & Path,FStringBuilderBase & NormalizeBuffer) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208765)

<a id="sym-1208743"></a>

## TDirectoryTree::NormalizePathForWriting

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 420 · prototype

```
bool TDirectoryTree::NormalizePathForWriting(FStringView & Path,FStringBuilderBase & NormalizeBuffer)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208766)

<a id="sym-1208744"></a>

## TDirectoryTree::TryFindClosestPathInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 421 · prototype

```
ValueType * TDirectoryTree::TryFindClosestPathInternal(FStringView Path,FStringBuilderBase * OutPath)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208764)

<a id="sym-1208745"></a>

## TDirectoryTree::InitializePathSeparator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 422 · prototype

```
void TDirectoryTree::InitializePathSeparator(TCHAR InPathSeparator)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208767)

<a id="sym-1208746"></a>

## TDirectoryTree::TDirectoryTree

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 434 · function

```
TDirectoryTree::TDirectoryTree()
```

AST · строки 434–437

```
436 Вызывает check(Root.IsEmpty())
```

<a id="sym-1208747"></a>

## TDirectoryTree::FindOrAdd

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 440 · function

```
ValueType & TDirectoryTree::FindOrAdd(FStringView Path,bool * bOutExisted)
```

Границы Ctags · строки 440–485

```
442 Если (Path.IsEmpty())
444   Если (bOutExisted)
446     Записывает в *bOutExisted значение Root.HasValue()
448   Если (!Root.HasValue())
450     Вызывает Root.SetDefaultValue()
451     Операция — ++NumPaths
453   Возвращает Root.GetValue()
456 Если (!bPathSeparatorInitialized)
458   Объявляет — int32 UnusedIndex;
459   Если (Path.FindChar('/', UnusedIndex))
461     Вызывает InitializePathSeparator('/')
463   Иначе
463     Если (Path.FindChar('\\', UnusedIndex))
465       Вызывает InitializePathSeparator('\\')
469 Объявляет — TStringBuilder<16> NormalizeBuffer;
470 Вызывает NormalizePathForWriting(Path, NormalizeBuffer)
472 Объявляет — bool bExisted;
473 Объявляет — ValueType& Result = Root.FindOrAdd(Path, bExisted);
474 Если (!bExisted)
476   Операция — ++NumPaths
479 Если (bOutExisted)
481   Записывает в *bOutExisted значение bExisted
484 Возвращает Result
```

<a id="sym-1208748"></a>

## TDirectoryTree::Empty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 488 · function

```
void TDirectoryTree::Empty()
```

AST · строки 488–494

```
490 Вызывает Root.Reset()
491 Записывает в NumPaths значение 0
492 Записывает в PathSeparator значение '/'
493 Записывает в bPathSeparatorInitialized значение false
```

<a id="sym-1208749"></a>

## TDirectoryTree::Remove

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 497 · function

```
void TDirectoryTree::Remove(FStringView Path,bool * bOutExisted)
```

AST · строки 497–524

```
499 Объявляет — bool bExisted;
500 Если (Path.IsEmpty())
502   Записывает в bExisted значение Root.HasValue()
503   Если (bExisted)
505     Вызывает Root.RemoveValue()
508 Иначе
510   Объявляет — TStringBuilder<16> NormalizeBuffer;
511   Вызывает NormalizePathForReading(Path, NormalizeBuffer)
513   Вызывает Root.Remove(Path, bExisted)
515 Если (bExisted)
517   Вызывает check(NumPaths > 0)
518   Операция — --NumPaths
520 Если (bOutExisted)
522   Записывает в *bOutExisted значение bExisted
```

<a id="sym-1208750"></a>

## TDirectoryTree::Shrink

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 527 · function

```
void TDirectoryTree::Shrink()
```

Передаёт управление Root.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–530

```
529 Вызывает Root.Shrink()
```

<a id="sym-1208751"></a>

## TDirectoryTree::IsEmpty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 533 · function

```
bool TDirectoryTree::IsEmpty() const
```

Возвращает результат Root.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает Root.IsEmpty()
```

<a id="sym-1208752"></a>

## TDirectoryTree::Num

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 539 · function

```
int32 TDirectoryTree::Num() const
```

AST · строки 539–542

```
541 Возвращает NumPaths
```

<a id="sym-1208753"></a>

## TDirectoryTree::GetAllocatedSize

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 545 · function

```
SIZE_T TDirectoryTree::GetAllocatedSize() const
```

Возвращает результат Root.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает Root.GetAllocatedSize()
```

<a id="sym-1208754"></a>

## TDirectoryTree::Contains

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 551 · function

```
bool TDirectoryTree::Contains(FStringView Path) const
```

AST · строки 551–554

```
553 Возвращает Find(Path) != nullptr
```

<a id="sym-1208755"></a>

## TDirectoryTree::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 557 · function

```
const ValueType * TDirectoryTree::Find(FStringView Path) const
```

AST · строки 557–560

```
559 Возвращает const_cast<TDirectoryTree*>(this)->Find(Path)
```

<a id="sym-1208756"></a>

## TDirectoryTree::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 563 · function

```
ValueType * TDirectoryTree::Find(FStringView Path)
```

AST · строки 563–574

```
565 Если (Path.IsEmpty())
567   Возвращает Root.HasValue() ? &Root.GetValue() : nullptr
570 Объявляет — TStringBuilder<16> NormalizeBuffer;
571 Вызывает NormalizePathForReading(Path, NormalizeBuffer)
573 Возвращает Root.Find(Path)
```

<a id="sym-1208757"></a>

## TDirectoryTree::ContainsPathOrParent

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 577 · function

```
bool TDirectoryTree::ContainsPathOrParent(FStringView Path) const
```

AST · строки 577–580

```
579 Возвращает FindClosestValue(Path) != nullptr
```

<a id="sym-1208758"></a>

## TDirectoryTree::FindClosestValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 583 · function

```
const ValueType * TDirectoryTree::FindClosestValue(FStringView Path) const
```

AST · строки 583–586

```
585 Возвращает const_cast<TDirectoryTree*>(this)->TryFindClosestPathInternal(Path, nullptr)
```

<a id="sym-1208759"></a>

## TDirectoryTree::FindClosestValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 589 · function

```
ValueType * TDirectoryTree::FindClosestValue(FStringView Path)
```

Возвращает результат TryFindClosestPathInternal с аргументами Path, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает TryFindClosestPathInternal(Path, nullptr)
```

<a id="sym-1208760"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 595 · function

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FString & OutPath,const ValueType ** OutValue) const
```

AST · строки 595–607

```
597 Объявляет — ValueType* ResultValue;
598 Объявляет — bool bResult = const_cast<TDirectoryTree*>(this)->TryFindClosestPath(Path, OutPath, &ResultValue);
599 Если (bResult)
601   Если (OutValue)
603     Записывает в *OutValue значение ResultValue
606 Возвращает bResult
```

<a id="sym-1208761"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 610 · function

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FString & OutPath,ValueType ** OutValue)
```

AST · строки 610–628

```
612 Объявляет — TStringBuilder<1024> Builder;
613 Вызывает OutPath.Reset()
614 Объявляет — ValueType* Result = TryFindClosestPathInternal(Path, &Builder);
615 Если (Result)
617   Вызывает OutPath.Append(Builder)
618   Если (OutValue)
620     Записывает в *OutValue значение Result
622   Возвращает true
624 Иначе
626   Возвращает false
```

<a id="sym-1208762"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 631 · function

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FStringBuilderBase & OutPath,const ValueType ** OutValue) const
```

AST · строки 631–643

```
633 Объявляет — ValueType* ResultValue;
634 Объявляет — bool bResult = const_cast<TDirectoryTree*>(this)->TryFindClosestPath(Path, OutPath, &ResultValue);
635 Если (bResult)
637   Если (OutValue)
639     Записывает в *OutValue значение ResultValue
642 Возвращает bResult
```

<a id="sym-1208763"></a>

## TDirectoryTree::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 646 · function

```
bool TDirectoryTree::TryFindClosestPath(FStringView Path,FStringBuilderBase & OutPath,ValueType ** OutValue)
```

AST · строки 646–661

```
648 Объявляет — ValueType* Result = TryFindClosestPathInternal(Path, &OutPath);
649 Если (Result)
651   Если (OutValue)
653     Записывает в *OutValue значение Result
655   Возвращает true
657 Иначе
659   Возвращает false
```

<a id="sym-1208764"></a>

## TDirectoryTree::TryFindClosestPathInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 664 · function

```
ValueType * TDirectoryTree::TryFindClosestPathInternal(FStringView Path,FStringBuilderBase * OutPath)
```

AST · строки 664–686

```
667 Если (OutPath)
671   Вызывает OutPath->Reset()
673 Если (!Path.IsEmpty())
675   Объявляет — TStringBuilder<16> NormalizeBuffer;
676   Вызывает NormalizePathForReading(Path, NormalizeBuffer)
678   Объявляет — ValueType* Result = Root.TryFindClosestPath(Path, OutPath, PathSeparator);
679   Если (Result)
681     Возвращает Result
685 Возвращает Root.HasValue() ? &Root.GetValue() : nullptr
```

<a id="sym-1208765"></a>

## TDirectoryTree::NormalizePathForReading

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 689 · function

```
bool TDirectoryTree::NormalizePathForReading(FStringView & Path,FStringBuilderBase & NormalizeBuffer) const
```

AST · строки 689–712

```
702 Если (FPathViews::IsDriveSpecifierWithoutRoot(Path))
704   Объявляет — FStringView Volume;
705   Объявляет — FStringView Remainder;
706   Вызывает FPathViews::SplitVolumeSpecifier(Path, Volume, Remainder)
707   Операция — NormalizeBuffer << Volume << PathSeparator << Remainder
708   Записывает в Path значение NormalizeBuffer.ToView()
709   Возвращает true
711 Возвращает false
```

<a id="sym-1208766"></a>

## TDirectoryTree::NormalizePathForWriting

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 715 · function

```
bool TDirectoryTree::NormalizePathForWriting(FStringView & Path,FStringBuilderBase & NormalizeBuffer)
```

AST · строки 715–726

```
717 Если (NormalizePathForReading(Path, NormalizeBuffer))
722   Записывает в bNeedDriveWithoutPathFixup значение !bPathSeparatorInitialized
723   Возвращает true
725 Возвращает false
```

<a id="sym-1208767"></a>

## TDirectoryTree::InitializePathSeparator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 729 · function

```
void TDirectoryTree::InitializePathSeparator(TCHAR InPathSeparator)
```

AST · строки 729–747

```
731 Вызывает check(!bPathSeparatorInitialized)
736 Обновляет bNeedDriveWithoutPathFixup операцией &= с (InPathSeparator != PathSeparator)
737 Если (bNeedDriveWithoutPathFixup)
741   Вызывает Root.FixupDirectChildrenPathSeparator(PathSeparator, InPathSeparator)
742   Записывает в bNeedDriveWithoutPathFixup значение false
745 Записывает в PathSeparator значение InPathSeparator
746 Записывает в bPathSeparatorInitialized значение true
```

<a id="sym-1208768"></a>

## TDirectoryTree::ContainsChildPaths

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 750 · function

```
bool TDirectoryTree::ContainsChildPaths(FStringView Path) const
```

AST · строки 750–756

```
752 Объявляет — TStringBuilder<16> NormalizeBuffer;
753 Вызывает NormalizePathForReading(Path, NormalizeBuffer)
755 Возвращает Root.ContainsChildPaths(Path)
```

<a id="sym-1208769"></a>

## TDirectoryTree::TryGetChildren

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 759 · function

```
bool TDirectoryTree::TryGetChildren(FStringView Path,TArray<FString> & OutRelativeChildNames,EDirectoryTreeGetFlags Flags) const
```

AST · строки 759–771

```
762 Если (Path.IsEmpty() && !EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedParent) && !Root.HasValue())
764   Возвращает false
766 Объявляет — TStringBuilder<16> NormalizeBuffer;
767 Вызывает NormalizePathForReading(Path, NormalizeBuffer)
769 Объявляет — TStringBuilder<1024> ReportedPathPrefix;
770 Возвращает Root.TryGetChildren(ReportedPathPrefix, PathSeparator, Path, OutRelativeChildNames, Flags)
```

<a id="sym-1208770"></a>

## TDirectoryTree::FTreeNode::FTreeNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 774 · function

```
TDirectoryTree::FTreeNode::FTreeNode(const FTreeNode & Other)
```

Границы Ctags · строки 774–777

```
776 Записывает в *this значение Other
```

<a id="sym-1208771"></a>

## TDirectoryTree::FTreeNode::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 780 · function

```
TDirectoryTree<ValueType>::FTreeNode & TDirectoryTree::FTreeNode::operator =(const FTreeNode & Other)
```

Границы Ctags · строки 780–802

```
782 Вызывает Reset()
784 Если (Other.HasValue())
786   Вызывает SetValue(CopyTemp(Other.GetValue()))
789 Вызывает Realloc(Other.CapacityChildNodes)
790 Объявляет — int32 NumChildren = Other.GetNumChildNodes();
791 Цикл — for (int32 i = 0; i < NumChildren; ++i)
793   Записывает в RelPaths[i] значение Other.RelPaths[i]
795 Цикл — for (int32 i = 0; i < NumChildren; ++i)
797   Записывает в ChildNodes[i] значение Other.ChildNodes[i]
800 Вызывает SetNumChildNodes(Other.GetNumChildNodes())
801 Возвращает *this
```

<a id="sym-1208772"></a>

## TDirectoryTree::FTreeNode::FTreeNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 805 · function

```
TDirectoryTree::FTreeNode::FTreeNode(FTreeNode && Other)
```

Границы Ctags · строки 805–808

```
807 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1208773"></a>

## TDirectoryTree::FTreeNode::operator =

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 811 · function

```
TDirectoryTree<ValueType>::FTreeNode & TDirectoryTree::FTreeNode::operator =(FTreeNode && Other)
```

Границы Ctags · строки 811–830

```
813 Если (Other.HasValue())
815   Вызывает SetValue(MoveTemp(Other.GetValue()))
816   Вызывает Other.RemoveValue()
818 Иначе
820   Вызывает RemoveValue()
822 Записывает в RelPaths значение MoveTemp(Other.RelPaths)
823 Записывает в ChildNodes значение MoveTemp(Other.ChildNodes)
824 Вызывает SetNumChildNodes(Other.GetNumChildNodes())
825 Записывает в CapacityChildNodes значение MoveTemp(Other.CapacityChildNodes)
827 Вызывает Other.SetNumChildNodes(0)
828 Записывает в Other.CapacityChildNodes значение 0
829 Возвращает *this
```

<a id="sym-1208774"></a>

## TDirectoryTree::FTreeNode::Reset

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 833 · function

```
void TDirectoryTree::FTreeNode::Reset()
```

Границы Ctags · строки 833–840

```
835 Вызывает RemoveValue()
836 Вызывает RelPaths.Reset()
837 Вызывает ChildNodes.Reset()
838 Записывает в NumChildNodesAndFlags значение 0
839 Записывает в CapacityChildNodes значение 0
```

<a id="sym-1208775"></a>

## TDirectoryTree::FTreeNode::GetNumChildNodes

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 843 · function

```
int32 TDirectoryTree::FTreeNode::GetNumChildNodes() const
```

Границы Ctags · строки 843–846

```
845 Возвращает (int32)(NumChildNodesAndFlags & ~FlagsMask)
```

<a id="sym-1208776"></a>

## TDirectoryTree::FTreeNode::SetNumChildNodes

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 849 · function

```
void TDirectoryTree::FTreeNode::SetNumChildNodes(int32 InNumChildNodes)
```

Границы Ctags · строки 849–855

```
851 Вызывает check(0 <= InNumChildNodes && (InNumChildNodes & FlagsMask) == 0)
852 Записывает в NumChildNodesAndFlags значение InNumChildNodes | (NumChildNodesAndFlags & FlagsMask)
```

<a id="sym-1208777"></a>

## TDirectoryTree::FTreeNode::HasValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 858 · function

```
bool TDirectoryTree::FTreeNode::HasValue() const
```

Границы Ctags · строки 858–861

```
860 Возвращает (NumChildNodesAndFlags & FlagsMask) != 0
```

<a id="sym-1208778"></a>

## TDirectoryTree::FTreeNode::GetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 864 · function

```
ValueType & TDirectoryTree::FTreeNode::GetValue()
```

Границы Ctags · строки 864–867

```
866 Возвращает *reinterpret_cast<ValueType*>(&Value)
```

<a id="sym-1208779"></a>

## TDirectoryTree::FTreeNode::GetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 870 · function

```
const ValueType & TDirectoryTree::FTreeNode::GetValue() const
```

Границы Ctags · строки 870–873

```
872 Возвращает *reinterpret_cast<const ValueType*>(&Value)
```

<a id="sym-1208780"></a>

## TDirectoryTree::FTreeNode::SetValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 876 · function

```
void TDirectoryTree::FTreeNode::SetValue(ValueType && InValue)
```

Границы Ctags · строки 876–885

```
878 Вызывает RemoveValue()
880 Объявляет — uint32 FlagsValue = 0x1;
881 Записывает в NumChildNodesAndFlags значение (NumChildNodesAndFlags & ~FlagsMask) | (FlagsValue << FlagsShift)
884 Операция — new (&Value) ValueType(MoveTemp(InValue))
```

<a id="sym-1208781"></a>

## TDirectoryTree::FTreeNode::SetDefaultValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 888 · function

```
void TDirectoryTree::FTreeNode::SetDefaultValue()
```

Границы Ctags · строки 888–897

```
890 Вызывает RemoveValue()
892 Объявляет — uint32 FlagsValue = 0x1;
893 Записывает в NumChildNodesAndFlags значение (NumChildNodesAndFlags & ~FlagsMask) | (FlagsValue << FlagsShift)
896 Операция — new (&Value) ValueType()
```

<a id="sym-1208782"></a>

## TDirectoryTree::FTreeNode::RemoveValue

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 900 · function

```
void TDirectoryTree::FTreeNode::RemoveValue()
```

Границы Ctags с фрагментами · строки 900–913

```
902 Если (HasValue())
904   Объявляет — uint32 FlagsValue = 0x0;
905   Записывает в NumChildNodesAndFlags значение (NumChildNodesAndFlags & ~FlagsMask) | (FlagsValue << FlagsShift)
910   Операция — typedef ValueType FDirectoryTreeDestructValueType;
911   Вызывает ((ValueType*)&Value)->FDirectoryTreeDestructValueType::~FDirectoryTreeDestructValueType()
```

<a id="sym-1208783"></a>

## TDirectoryTree::FTreeNode::FindOrAdd

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 916 · function

```
ValueType & TDirectoryTree::FTreeNode::FindOrAdd(FStringView InRelPath,bool & bOutExisted)
```

Границы Ctags · строки 916–1030

```
918 Объявляет — FStringView FirstComponent;
919 Объявляет — FStringView RemainingPath;
920 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
921 Вызывает check(!FirstComponent.IsEmpty())
922 Объявляет — bool bExists;
923 Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
924 Если (!bExists)
926   Записывает в bOutExisted значение false
927   Объявляет — FTreeNode& ChildNode = InsertChildNode(InsertionIndex, FString(InRelPath), FTreeNode());
928   Вызывает ChildNode.SetDefaultValue()
929   Возвращает ChildNode.GetValue()
933 Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
934 Объявляет — FString& ChildRelPath = RelPaths[InsertionIndex];
936 Объявляет — FStringView ExistingFirstComponent;
937 Объявляет — FStringView ExistingRemainingPath;
938 Вызывает FPathViews::SplitFirstComponent(ChildRelPath, ExistingFirstComponent, ExistingRemainingPath)
939 Вызывает check(!ExistingFirstComponent.IsEmpty())
940 Объявляет — int32 NumFirstComponents = 1;
941 Цикл — for (int32 RunawayLoop = 0; RunawayLoop <= InRelPath.Len(); ++RunawayLoop)
943   Если (ExistingRemainingPath.IsEmpty())
946     Если (!RemainingPath.IsEmpty())
949       Возвращает ChildNode.FindOrAdd(RemainingPath, bOutExisted)
951     Иначе
954       Записывает в bOutExisted значение ChildNode.HasValue()
955       Если (!ChildNode.HasValue())
957         Вызывает ChildNode.SetDefaultValue()
959       Возвращает ChildNode.GetValue()
962   Иначе
962     Если (RemainingPath.IsEmpty())
965       Записывает в bOutExisted значение false
970       Объявляет — FTreeNode OldTreeNode = MoveTemp(ChildNode);
971       Объявляет — FString OldRelPath(ExistingRemainingPath);
972       Вызывает ChildNode.Reset()
973       Вызывает ChildNode.SetDefaultValue()
974       Записывает в ChildRelPath значение InRelPath
975       Вызывает ChildNode.InsertChildNode(0, MoveTemp(OldRelPath), MoveTemp(OldTreeNode))
976       Возвращает ChildNode.GetValue()
978     Иначе
981       Объявляет — FStringView NextFirstComponent;
982       Объявляет — FStringView NextRemainingPath;
983       Вызывает FPathViews::SplitFirstComponent(RemainingPath, NextFirstComponent, NextRemainingPath)
984       Вызывает check(!NextFirstComponent.IsEmpty())
985       Объявляет — FStringView NextExistingFirstComponent;
986       Объявляет — FStringView NextExistingRemainingPath;
987       Вызывает FPathViews::SplitFirstComponent(ExistingRemainingPath, NextExistingFirstComponent, NextExistingRemainingPath)
988       Вызывает check(!NextExistingFirstComponent.IsEmpty())
989       Если (NextFirstComponent.Equals(NextExistingFirstComponent, ESearchCase::IgnoreCase))
992         Записывает в RemainingPath значение NextRemainingPath
993         Записывает в ExistingRemainingPath значение NextExistingRemainingPath
994         Операция — ++NumFirstComponents
995         Переходит к следующей итерации — continue;
997       Иначе
1001         Объявляет — TStringBuilder<1024> CommonParentPath;
1002         Объявляет — FStringView ParentRemaining = ChildRelPath;
1003         Цикл — for (int32 FirstComponentIndex = 0; FirstComponentIndex < NumFirstComponents; ++FirstComponentIndex)
1005           Объявляет — FStringView ParentFirstComponent;
1006           Объявляет — FStringView NextParentRemaining;
1007           Вызывает FPathViews::SplitFirstComponent(ParentRemaining, ParentFirstComponent, NextParentRemaining)
1008           Вызывает FPathViews::Append(CommonParentPath, ParentFirstComponent)
1009           Записывает в ParentRemaining значение NextParentRemaining
1015         Объявляет — FTreeNode OldTreeNode = MoveTemp(ChildNode);
1016         Объявляет — FString OldRelPath(ExistingRemainingPath);
1017         Вызывает ChildNode.Reset()
1018         Записывает в ChildRelPath значение CommonParentPath
1019         Вызывает ChildNode.InsertChildNode(0, MoveTemp(OldRelPath), MoveTemp(OldTreeNode))
1024         Возвращает ChildNode.FindOrAdd(RemainingPath, bOutExisted)
1028 Вызывает checkf(false, TEXT("Infinite loop trying to split path %.*s into components."), InRelPath.Len(), InRelPath.GetData())
1029 Возвращает GetValue()
```

<a id="sym-1208784"></a>

## TDirectoryTree::FTreeNode::Remove

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1033 · function

```
void TDirectoryTree::FTreeNode::Remove(FStringView InRelPath,bool & bOutExisted)
```

Границы Ctags · строки 1033–1086

```
1035 Вызывает check(!InRelPath.IsEmpty())
1037 Объявляет — FStringView FirstComponent;
1038 Объявляет — FStringView RemainingPath;
1039 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1040 Объявляет — bool bExists;
1041 Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
1042 Если (!bExists)
1044   Записывает в bOutExisted значение false
1045   Завершает вызов без значения
1048 Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
1049 Объявляет — FString& ChildRelPath = RelPaths[InsertionIndex];
1051 Если (!FPathViews::TryMakeChildPathRelativeTo(InRelPath, ChildRelPath, RemainingPath))
1053   Записывает в bOutExisted значение false
1054   Завершает вызов без значения
1057 Если (!RemainingPath.IsEmpty())
1060   Вызывает ChildNode.Remove(RemainingPath, bOutExisted)
1061   Если (bOutExisted)
1066     Вызывает ConditionalCompactNode(ChildRelPath, ChildNode)
1069 Иначе
1072   Записывает в bOutExisted значение ChildNode.HasValue()
1073   Если (ChildNode.GetNumChildNodes() != 0)
1075     Если (ChildNode.HasValue())
1077       Вызывает ChildNode.RemoveValue()
1078       Вызывает ConditionalCompactNode(ChildRelPath, ChildNode)
1081   Иначе
1083     Вызывает RemoveChildNodeAt(InsertionIndex)
```

<a id="sym-1208785"></a>

## TDirectoryTree::FTreeNode::Find

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1089 · function

```
ValueType * TDirectoryTree::FTreeNode::Find(FStringView InRelPath)
```

Границы Ctags · строки 1089–1121

```
1091 Вызывает check(!InRelPath.IsEmpty())
1093 Объявляет — FStringView FirstComponent;
1094 Объявляет — FStringView RemainingPath;
1095 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1096 Объявляет — bool bExists;
1097 Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
1098 Если (!bExists)
1100   Возвращает nullptr
1103 Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
1104 Объявляет — FString& ChildRelPath = RelPaths[InsertionIndex];
1106 Если (!FPathViews::TryMakeChildPathRelativeTo(InRelPath, ChildRelPath, RemainingPath))
1108   Возвращает nullptr
1111 Если (!RemainingPath.IsEmpty())
1114   Возвращает ChildNode.Find(RemainingPath)
1116 Иначе
1119   Возвращает ChildNode.HasValue() ? &ChildNode.GetValue() : nullptr
```

<a id="sym-1208786"></a>

## TDirectoryTree::FTreeNode::ContainsChildPaths

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1124 · function

```
bool TDirectoryTree::FTreeNode::ContainsChildPaths(FStringView InRelPath) const
```

Границы Ctags · строки 1124–1200

```
1126 Если (InRelPath.IsEmpty())
1129   Возвращает GetNumChildNodes() > 0
1134 Объявляет — FStringView FirstComponent;
1135 Объявляет — FStringView RemainingPath;
1136 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1137 Объявляет — bool bExists;
1138 Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
1139 Если (!bExists)
1143   Возвращает false
1146 Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
1147 Объявляет — FString& ChildRelPath = RelPaths[InsertionIndex];
1149 Объявляет — FStringView ExistingFirstComponent;
1150 Объявляет — FStringView ExistingRemainingPath;
1151 Вызывает FPathViews::SplitFirstComponent(ChildRelPath, ExistingFirstComponent, ExistingRemainingPath)
1152 Вызывает check(FPathViews::Equals( FirstComponent, ExistingFirstComponent))
1157 Цикл — for (int32 RunawayLoop = 0; RunawayLoop <= InRelPath.Len(); ++RunawayLoop)
1159   Если (ExistingRemainingPath.IsEmpty())
1163     Возвращает ChildNode.ContainsChildPaths(RemainingPath)
1165   Иначе
1165     Если (RemainingPath.IsEmpty())
1169       Возвращает true
1171     Иначе
1174       Объявляет — FStringView NextFirstComponent;
1175       Объявляет — FStringView NextRemainingPath;
1176       Вызывает FPathViews::SplitFirstComponent(RemainingPath, NextFirstComponent, NextRemainingPath)
1177       Вызывает check(!NextFirstComponent.IsEmpty())
1178       Объявляет — FStringView NextExistingFirstComponent;
1179       Объявляет — FStringView NextExistingRemainingPath;
1180       Вызывает FPathViews::SplitFirstComponent(ExistingRemainingPath, NextExistingFirstComponent, NextExistingRemainingPath)
1181       Вызывает check(!NextExistingFirstComponent.IsEmpty())
1182       Если (NextFirstComponent == NextExistingFirstComponent)
1185         Записывает в RemainingPath значение NextRemainingPath
1186         Записывает в ExistingRemainingPath значение NextExistingRemainingPath
1188         Переходит к следующей итерации — continue;
1190       Иначе
1194         Возвращает false
1198 Вызывает checkf(false, TEXT("Infinite loop trying to split path %.*s into components."), InRelPath.Len(), InRelPath.GetData())
1199 Возвращает false
```

<a id="sym-1208787"></a>

## TDirectoryTree::FTreeNode::TryGetChildren

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1203 · function

```
bool TDirectoryTree::FTreeNode::TryGetChildren(FStringBuilderBase & ReportPathPrefix,TCHAR InPathSeparator,FStringView InRelPath,TArray<FString> & OutRelativeChildNames,EDirectoryTreeGetFlags Flags) const
```

Границы Ctags · строки 1203–1414

```
1207 Если (InRelPath.IsEmpty())
1213   Объявляет — int32 NumChildNodes = GetNumChildNodes();
1214   Цикл — for (int32 Index = 0; Index < NumChildNodes; ++Index)
1216     Объявляет — const FTreeNode& ChildNode = ChildNodes[Index];
1217     Объявляет — const FString& ChildRelPath = RelPaths[Index];
1219     Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedChildren))
1225       Объявляет — FStringView FirstComponent;
1226       Объявляет — FStringView RemainingPath;
1227       Вызывает FPathViews::SplitFirstComponent(ChildRelPath, FirstComponent, RemainingPath)
1229       Объявляет — int32 SavedLen = ReportPathPrefix.Len();
1230       Вызывает FPathViews::Append(ReportPathPrefix, FirstComponent)
1231       Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLen, InPathSeparator)
1232       Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1234       Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive))
1236         Цикл с условием — while (!RemainingPath.IsEmpty())
1238           Вызывает FPathViews::SplitFirstComponent(RemainingPath, FirstComponent, RemainingPath)
1240           Объявляет — int32 SavedLenForSubPath = ReportPathPrefix.Len();
1241           Вызывает FPathViews::Append(ReportPathPrefix, FirstComponent)
1242           Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLenForSubPath, InPathSeparator)
1243           Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1246         Операция — (void)ChildNode.TryGetChildren(ReportPathPrefix, InPathSeparator, FStringView(), OutRelativeChildNames, Flags)
1249       Вызывает ReportPathPrefix.RemoveSuffix(ReportPathPrefix.Len() - SavedLen)
1251     Иначе
1257       Объявляет — int32 SavedLen = ReportPathPrefix.Len();
1258       Вызывает FPathViews::Append(ReportPathPrefix, ChildRelPath)
1259       Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLen, InPathSeparator)
1261       Если (ChildNode.HasValue())
1263         Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1265       Если (!ChildNode.HasValue() || EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive))
1267         Операция — (void)ChildNode.TryGetChildren(ReportPathPrefix, InPathSeparator, FStringView(), OutRelativeChildNames, Flags)
1270       Вызывает ReportPathPrefix.RemoveSuffix(ReportPathPrefix.Len() - SavedLen)
1274   Возвращает true
1276 Иначе
1280   Объявляет — FStringView FirstComponent;
1281   Объявляет — FStringView RemainingPath;
1282   Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1283   Объявляет — bool bExists;
1284   Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
1285   Если (!bExists)
1289     Возвращает false
1292   Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
1293   Объявляет — FString& ChildRelPath = RelPaths[InsertionIndex];
1295   Объявляет — FStringView ExistingFirstComponent;
1296   Объявляет — FStringView ExistingRemainingPath;
1297   Вызывает FPathViews::SplitFirstComponent(ChildRelPath, ExistingFirstComponent, ExistingRemainingPath)
1298   Вызывает check(FPathViews::Equals(FirstComponent, ExistingFirstComponent))
1300   Цикл — for (int32 RunawayLoop = 0; RunawayLoop <= InRelPath.Len(); ++RunawayLoop)
1302     Если (ExistingRemainingPath.IsEmpty())
1307       Если (RemainingPath.IsEmpty() && !EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedParent) && !ChildNode.HasValue())
1310         Возвращает false
1313       Возвращает ChildNode.TryGetChildren(ReportPathPrefix, InPathSeparator, RemainingPath, OutRelativeChildNames, Flags)
1316     Иначе
1316       Если (RemainingPath.IsEmpty())
1320         Если (!EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedParent))
1322           Возвращает false
1325         Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedChildren))
1330           Вызывает FPathViews::SplitFirstComponent(ExistingRemainingPath, ExistingFirstComponent, ExistingRemainingPath)
1332           Объявляет — int32 SavedLen = ReportPathPrefix.Len();
1333           Вызывает FPathViews::Append(ReportPathPrefix, ExistingFirstComponent)
1334           Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLen, InPathSeparator)
1335           Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1337           Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive))
1339             Цикл с условием — while (!ExistingRemainingPath.IsEmpty())
1341               Вызывает FPathViews::SplitFirstComponent(ExistingRemainingPath, ExistingFirstComponent, ExistingRemainingPath)
1344               Объявляет — int32 SavedLenForSubPath = ReportPathPrefix.Len();
1345               Вызывает FPathViews::Append(ReportPathPrefix, ExistingFirstComponent)
1346               Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLenForSubPath , InPathSeparator)
1348               Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1351             Операция — (void) ChildNode.TryGetChildren(ReportPathPrefix, InPathSeparator, FStringView(), OutRelativeChildNames, Flags)
1355           Вызывает ReportPathPrefix.RemoveSuffix(ReportPathPrefix.Len() - SavedLen)
1357         Иначе
1362           Если (ChildNode.HasValue() || EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive))
1364             Объявляет — int32 SavedLenForSubPath = ReportPathPrefix.Len();
1365             Вызывает FPathViews::Append(ReportPathPrefix, ExistingRemainingPath)
1366             Вызывает UE::DirectoryTree::FixupPathSeparator(ReportPathPrefix, SavedLenForSubPath, InPathSeparator)
1368             Если (ChildNode.HasValue())
1370               Вызывает OutRelativeChildNames.Add(*ReportPathPrefix)
1372             Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive))
1374               Операция — (void)ChildNode.TryGetChildren(ReportPathPrefix, InPathSeparator, FStringView(), OutRelativeChildNames, Flags)
1380         Возвращает true
1382       Иначе
1385         Объявляет — FStringView NextFirstComponent;
1386         Объявляет — FStringView NextRemainingPath;
1387         Вызывает FPathViews::SplitFirstComponent(RemainingPath, NextFirstComponent, NextRemainingPath)
1388         Вызывает check(!NextFirstComponent.IsEmpty())
1389         Объявляет — FStringView NextExistingFirstComponent;
1390         Объявляет — FStringView NextExistingRemainingPath;
1391         Вызывает FPathViews::SplitFirstComponent(ExistingRemainingPath, NextExistingFirstComponent, NextExistingRemainingPath)
1392         Вызывает check(!NextExistingFirstComponent.IsEmpty())
1393         Если (NextFirstComponent == NextExistingFirstComponent)
1396           Записывает в RemainingPath значение NextRemainingPath
1397           Записывает в ExistingRemainingPath значение NextExistingRemainingPath
1399           Переходит к следующей итерации — continue;
1401         Иначе
1405           Возвращает false
1409   Вызывает checkf(false, TEXT("Infinite loop trying to split path %.*s into components."), InRelPath.Len(), InRelPath.GetData())
1412 Вызывает check(false)
1413 Возвращает false
```

<a id="sym-1208788"></a>

## TDirectoryTree::FTreeNode::TryFindClosestPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1417 · function

```
ValueType * TDirectoryTree::FTreeNode::TryFindClosestPath(FStringView InRelPath,FStringBuilderBase * OutPath,TCHAR InPathSeparator)
```

Границы Ctags · строки 1417–1481

```
1420 Вызывает check(!InRelPath.IsEmpty())
1422 Объявляет — FStringView FirstComponent;
1423 Объявляет — FStringView RemainingPath;
1424 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1425 Объявляет — bool bExists;
1426 Объявляет — int32 InsertionIndex = FindInsertionIndex(FirstComponent, bExists);
1427 Если (!bExists)
1429   Возвращает nullptr
1432 Объявляет — FTreeNode& ChildNode = ChildNodes[InsertionIndex];
1433 Объявляет — const FString& ChildRelPath = RelPaths[InsertionIndex];
1435 Если (!FPathViews::TryMakeChildPathRelativeTo(InRelPath, ChildRelPath, RemainingPath))
1437   Возвращает nullptr
1440 Если (!RemainingPath.IsEmpty())
1443   Объявляет — int32 SavedOutPathLen = INDEX_NONE;
1444   Если (OutPath)
1446     Записывает в SavedOutPathLen значение OutPath->Len()
1447     Вызывает FPathViews::Append(*OutPath, ChildRelPath)
1448     Вызывает UE::DirectoryTree::FixupPathSeparator(*OutPath, SavedOutPathLen, InPathSeparator)
1450   Объявляет — ValueType* Result = ChildNode.TryFindClosestPath(RemainingPath, OutPath, InPathSeparator);
1451   Если (Result)
1453     Возвращает Result
1456   Если (ChildNode.HasValue())
1458     Возвращает &ChildNode.GetValue()
1460   Если (OutPath)
1462     Вызывает OutPath->RemoveSuffix(OutPath->Len() - SavedOutPathLen)
1464   Возвращает nullptr
1466 Иначе
1469   Если (!ChildNode.HasValue())
1471     Возвращает nullptr
1473   Если (OutPath)
1475     Объявляет — int32 SavedOutPathLen = OutPath->Len();
1476     Вызывает FPathViews::Append(*OutPath, ChildRelPath)
1477     Вызывает UE::DirectoryTree::FixupPathSeparator(*OutPath, SavedOutPathLen, InPathSeparator)
1479   Возвращает &ChildNode.GetValue()
```

<a id="sym-1208789"></a>

## TDirectoryTree::FTreeNode::IsEmpty

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1484 · function

```
bool TDirectoryTree::FTreeNode::IsEmpty() const
```

Границы Ctags · строки 1484–1487

```
1486 Возвращает !HasValue() && GetNumChildNodes() == 0
```

<a id="sym-1208790"></a>

## TDirectoryTree::FTreeNode::GetAllocatedSize

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1490 · function

```
SIZE_T TDirectoryTree::FTreeNode::GetAllocatedSize() const
```

Границы Ctags · строки 1490–1504

```
1492 Объявляет — SIZE_T Size = 0;
1493 Записывает в Size значение CapacityChildNodes * (sizeof(FTreeNode) + sizeof(FString))
1494 Объявляет — int32 NumChildNodes = GetNumChildNodes();
1495 Перебор — for (const FString& RelPath : TConstArrayView<FString>(RelPaths.Get(), NumChildNodes))
1497   Обновляет Size операцией += с RelPath.GetAllocatedSize()
1499 Перебор — for (const FTreeNode& ChildNode : TConstArrayView<FTreeNode>(ChildNodes.Get(), NumChildNodes))
1501   Обновляет Size операцией += с ChildNode.GetAllocatedSize()
1503 Возвращает Size
```

<a id="sym-1208791"></a>

## TDirectoryTree::FTreeNode::Shrink

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1507 · function

```
void TDirectoryTree::FTreeNode::Shrink()
```

Границы Ctags · строки 1507–1520

```
1509 Объявляет — int32 NumChildNodes = GetNumChildNodes();
1510 Вызывает Realloc(NumChildNodes)
1512 Перебор — for (FString& RelPath : TArrayView<FString>(RelPaths.Get(), NumChildNodes))
1514   Вызывает RelPath.Shrink()
1516 Перебор — for (FTreeNode& ChildNode : TArrayView<FTreeNode>(ChildNodes.Get(), NumChildNodes))
1518   Вызывает ChildNode.Shrink()
```

<a id="sym-1208792"></a>

## TDirectoryTree::FTreeNode::FindInsertionIndex

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1523 · function

```
int32 TDirectoryTree::FTreeNode::FindInsertionIndex(FStringView FirstPathComponent,bool & bOutExists) const
```

Границы Ctags · строки 1523–1526

```
1525 Возвращает UE::DirectoryTree::FindInsertionIndex(GetNumChildNodes(), RelPaths, FirstPathComponent, bOutExists)
```

<a id="sym-1208793"></a>

## TDirectoryTree::FTreeNode::InsertChildNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1529 · function

```
TDirectoryTree<ValueType>::FTreeNode & TDirectoryTree::FTreeNode::InsertChildNode(int32 InsertionIndex,FString && RelPath,FTreeNode && ChildNode)
```

Границы Ctags · строки 1529–1565

```
1532 Объявляет — int32 NumChildNodes = GetNumChildNodes();
1533 Вызывает check(0 <= InsertionIndex && InsertionIndex <= NumChildNodes)
1534 Вызывает checkf((((uint32)(NumChildNodes + 1)) & FlagsMask) == 0, TEXT("Overflow"))
1536 Если (NumChildNodes == CapacityChildNodes)
1538   Объявляет — int32 NewCapacity;
1539   Если (CapacityChildNodes == 0)
1541     Записывает в NewCapacity значение 1
1543   Иначе
1543     Если (CapacityChildNodes < 8)
1545       Записывает в NewCapacity значение CapacityChildNodes * 2
1547     Иначе
1549       Записывает в NewCapacity значение (CapacityChildNodes * 3) / 2
1550       Вызывает checkf(NewCapacity > CapacityChildNodes, TEXT("Overflow"))
1552   Вызывает Realloc(NewCapacity)
1553   Вызывает check(NumChildNodes < CapacityChildNodes)
1556 Цикл — for (int32 ShiftIndex = NumChildNodes; ShiftIndex > InsertionIndex; --ShiftIndex)
1558   Записывает в RelPaths[ShiftIndex] значение MoveTemp(RelPaths[ShiftIndex - 1])
1559   Записывает в ChildNodes[ShiftIndex] значение MoveTemp(ChildNodes[ShiftIndex - 1])
1561 Записывает в RelPaths[InsertionIndex] значение MoveTemp(RelPath)
1562 Записывает в ChildNodes[InsertionIndex] значение MoveTemp(ChildNode)
1563 Вызывает SetNumChildNodes(NumChildNodes + 1)
1564 Возвращает ChildNodes[InsertionIndex]
```

<a id="sym-1208794"></a>

## TDirectoryTree::FTreeNode::RemoveChildNodeAt

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1568 · function

```
void TDirectoryTree::FTreeNode::RemoveChildNodeAt(int32 RemoveIndex)
```

Границы Ctags · строки 1568–1580

```
1570 Объявляет — int32 NumChildNodes = GetNumChildNodes();
1571 Вызывает check(0 <= RemoveIndex && RemoveIndex < NumChildNodes)
1572 Цикл — for (int32 ShiftIndex = RemoveIndex; ShiftIndex < NumChildNodes - 1; ++ShiftIndex)
1574   Записывает в RelPaths[ShiftIndex] значение MoveTemp(RelPaths[ShiftIndex + 1])
1575   Записывает в ChildNodes[ShiftIndex] значение MoveTemp(ChildNodes[ShiftIndex + 1])
1577 Вызывает RelPaths[NumChildNodes - 1].Empty()
1578 Вызывает ChildNodes[NumChildNodes - 1].Reset()
1579 Вызывает SetNumChildNodes(NumChildNodes - 1)
```

<a id="sym-1208795"></a>

## TDirectoryTree::FTreeNode::ConditionalCompactNode

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1583 · function

```
void TDirectoryTree::FTreeNode::ConditionalCompactNode(FString & RelPath,FTreeNode & ChildNode)
```

Границы Ctags · строки 1583–1602

```
1585 Если (ChildNode.HasValue())
1587   Завершает вызов без значения
1590 Объявляет — int32 NumChildNodes = ChildNode.GetNumChildNodes();
1591 Вызывает checkf(NumChildNodes > 0, TEXT("Invalid to call ConditionalCompactNode with an empty ChildNode."))
1592 Если (NumChildNodes > 1)
1594   Завершает вызов без значения
1596 Объявляет — TStringBuilder<1024> NewRelPath;
1597 Вызывает FPathViews::AppendPath(NewRelPath, RelPath)
1598 Вызывает FPathViews::AppendPath(NewRelPath, ChildNode.RelPaths[0])
1599 Записывает в RelPath значение NewRelPath
1600 Объявляет — FTreeNode OldGrandChild = MoveTemp(ChildNode.ChildNodes[0]);
1601 Записывает в ChildNode значение MoveTemp(OldGrandChild)
```

<a id="sym-1208796"></a>

## TDirectoryTree::FTreeNode::Realloc

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1605 · function

```
void TDirectoryTree::FTreeNode::Realloc(int32 NewCapacity)
```

Границы Ctags · строки 1605–1633

```
1607 Если (CapacityChildNodes == NewCapacity)
1609   Завершает вызов без значения
1611 Объявляет — int32 NumChildNodes = GetNumChildNodes();
1612 Вызывает check(NumChildNodes <= NewCapacity)
1613 Если (NewCapacity > 0)
1615   Объявляет — FString* NewRelPaths = new FString[NewCapacity];
1616   Объявляет — FTreeNode* NewChildNodes = new FTreeNode[NewCapacity];
1617   Цикл — for (int32 Index = 0; Index < NumChildNodes; ++Index)
1620     Вызывает CA_ASSUME(Index < NewCapacity)
1621     Записывает в NewRelPaths[Index] значение MoveTemp(RelPaths[Index])
1622     Записывает в NewChildNodes[Index] значение MoveTemp(ChildNodes[Index])
1624   Вызывает ChildNodes.Reset(NewChildNodes)
1625   Вызывает RelPaths.Reset(NewRelPaths)
1627 Иначе
1629   Вызывает ChildNodes.Reset()
1630   Вызывает RelPaths.Reset()
1632 Записывает в CapacityChildNodes значение NewCapacity
```

<a id="sym-1208797"></a>

## TDirectoryTree::FTreeNode::FixupDirectChildrenPathSeparator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1636 · function

```
void TDirectoryTree::FTreeNode::FixupDirectChildrenPathSeparator(TCHAR OldSeparator,TCHAR NewSeparator)
```

Границы Ctags · строки 1636–1644

```
1639 Объявляет — int32 Num = GetNumChildNodes();
1640 Цикл — for (int32 Index = 0; Index < Num; ++Index)
1642   Вызывает RelPaths[Index].ReplaceCharInline(OldSeparator, NewSeparator)
```

<a id="sym-1208798"></a>

## TDirectoryTree::FIteratorInternal::FIteratorInternal

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1647 · function

```
TDirectoryTree::FIteratorInternal::FIteratorInternal(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

Границы Ctags · строки 1647–1662

```
1651 Объявляет — FStackData& RootData = Stack.Emplace_GetRef(Root, nullptr /* ParentClosestValue */);
1655 Если (!RootData.Node->HasValue())
1659   Записывает в RootData.ChildIndex значение 0
1661 Вызывает TraverseToValid()
```

<a id="sym-1208799"></a>

## TDirectoryTree::FIteratorInternal::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1665 · function

```
TPair<FStringView,ValueType * > TDirectoryTree::FIteratorInternal::operator *() const
```

Границы Ctags · строки 1665–1671

```
1667 Вызывает check(!Stack.IsEmpty())
1668 Объявляет — const FStackData& Data = Stack.Last();
1669 Объявляет — FTreeNode* Node = Data.Node;
1670 Возвращает TPair<FStringView, ValueType*>(Path, Data.ClosestValue)
```

<a id="sym-1208800"></a>

## TDirectoryTree::FIteratorInternal::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1674 · function

```
TDirectoryTree::FIteratorInternal::operator bool() const
```

Границы Ctags · строки 1674–1677

```
1676 Возвращает !Stack.IsEmpty()
```

<a id="sym-1208801"></a>

## TDirectoryTree::FIteratorInternal::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1680 · function

```
bool TDirectoryTree::FIteratorInternal::operator !=(const FIterationSentinel &) const
```

Границы Ctags · строки 1680–1683

```
1682 Возвращает (bool)*this
```

<a id="sym-1208802"></a>

## TDirectoryTree::FIteratorInternal::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1686 · function

```
TDirectoryTree<ValueType>::FIteratorInternal & TDirectoryTree::FIteratorInternal::operator ++()
```

Границы Ctags · строки 1686–1713

```
1688 Вызывает check((bool)*this)
1691 Объявляет — FStackData* Data = &Stack.Last();
1692 Если (Data->ChildIndex == -1)
1695   Записывает в Data->ChildIndex значение 0
1697 Иначе
1701   Вызывает check(Data->ChildIndex < Data->Node->GetNumChildNodes())
1702   Вызывает check(Data->bChildRelPathInitialized)
1705   Вызывает check(!Data->RemainingChildRelPath.IsEmpty())
1708   Вызывает IncrementRemainingChildRelPath(Data)
1711 Вызывает TraverseToValid()
1712 Возвращает *this
```

<a id="sym-1208803"></a>

## TDirectoryTree::FIteratorInternal::TraverseToValid

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1716 · function

```
void TDirectoryTree::FIteratorInternal::TraverseToValid()
```

Границы Ctags · строки 1716–1800

```
1718 Цикл с условием — while (!Stack.IsEmpty())
1720   Объявляет — FStackData* Data = &Stack.Last();
1721   Цикл — for (;;)
1723     Если (Data->ChildIndex == -1)
1726       Если (EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedChildren) || Data->Node->HasValue())
1729         Завершает вызов без значения
1732       Если (!EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::Recursive) && Stack.Num() > 1)
1737         Записывает в Data->ChildIndex значение Data->Node->GetNumChildNodes()
1739       Иначе
1741         Записывает в Data->ChildIndex значение 0
1744     Иначе
1744       Если (Data->ChildIndex < Data->Node->GetNumChildNodes())
1746         Если (!Data->bChildRelPathInitialized)
1748           Записывает в Data->bChildRelPathInitialized значение true
1749           Записывает в Data->PathLenBeforeChildNode значение Path.Len()
1752           Если (!EnumHasAnyFlags(Flags, EDirectoryTreeGetFlags::ImpliedChildren))
1754             Записывает в Data->RemainingChildRelPath значение FStringView()
1755             Объявляет — int32 FixupStart = Path.Len();
1756             Вызывает FPathViews::Append(Path, Data->Node->RelPaths[Data->ChildIndex])
1757             Вызывает UE::DirectoryTree::FixupPathSeparator(Path, FixupStart, PathSeparator)
1759           Иначе
1761             Записывает в Data->RemainingChildRelPath значение Data->Node->RelPaths[Data->ChildIndex]
1765             Вызывает IncrementRemainingChildRelPath(Data)
1768         Иначе
1768           Если (!Data->RemainingChildRelPath.IsEmpty())
1772             Завершает вызов без значения
1774           Иначе
1774             Если (!Data->bChildNodeInitialized)
1776               Записывает в Data->bChildNodeInitialized значение true
1777               Вызывает Stack.Add(FStackData(Data->Node->ChildNodes[Data->ChildIndex], Data->ClosestValue))
1778               Выходит из ближайшего цикла или switch — break;
1780             Иначе
1783               Операция — ++Data->ChildIndex
1785               Записывает в Data->bChildRelPathInitialized значение false
1786               Записывает в Data->bChildNodeInitialized значение false
1787               Записывает в Data->RemainingChildRelPath значение FStringView()
1788               Вызывает Path.RemoveSuffix(Path.Len() - Data->PathLenBeforeChildNode)
1789               Записывает в Data->PathLenBeforeChildNode значение 0
1793       Иначе
1795         Вызывает Stack.Pop(EAllowShrinking::No)
1796         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1208804"></a>

## TDirectoryTree::FIteratorInternal::IncrementRemainingChildRelPath

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1803 · function

```
void TDirectoryTree::FIteratorInternal::IncrementRemainingChildRelPath(FStackData * Data)
```

Границы Ctags · строки 1803–1813

```
1805 Объявляет — FStringView FirstComponent;
1806 Объявляет — FStringView RemainingPath;
1807 Вызывает FPathViews::SplitFirstComponent(Data->RemainingChildRelPath, FirstComponent, RemainingPath)
1808 Записывает в Data->RemainingChildRelPath значение RemainingPath
1810 Объявляет — int32 FixupStart = Path.Len();
1811 Вызывает FPathViews::Append(Path, FirstComponent)
1812 Вызывает UE::DirectoryTree::FixupPathSeparator(Path, FixupStart, PathSeparator)
```

<a id="sym-1208805"></a>

## TDirectoryTree::FIteratorInternal::FStackData::FStackData

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1816 · function

```
TDirectoryTree::FIteratorInternal::FStackData::FStackData(FTreeNode & InNode,ValueType * ParentClosestValue)
```

Границы Ctags · строки 1816–1825

```
1824 Пустое тело функции.
```

<a id="sym-1208806"></a>

## TDirectoryTree::TIterator::TIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1829 · function

```
TDirectoryTree::TIterator::TIterator(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

Границы Ctags · строки 1829–1833

```
1832 Пустое тело функции.
```

<a id="sym-1208807"></a>

## TDirectoryTree::TIterator::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1837 · function

```
TPair<FStringView,ViewedValueType &> TDirectoryTree::TIterator::operator *() const
```

Границы Ctags · строки 1837–1843

```
1839 Вызывает check((bool)Internal)
1840 Объявляет — TPair<FStringView, ValueType*> InternalPair = *Internal;
1841 Вызывает check(InternalPair.Value != nullptr)
1842 Возвращает TPair<FStringView, ViewedValueType&>(InternalPair.Key, *InternalPair.Value)
```

<a id="sym-1208808"></a>

## TDirectoryTree::TIterator::operator ->

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1848 · function

```
TArrowWrapper<TPair<FStringView,ViewedValueType &>> TDirectoryTree::TIterator::operator ->() const
```

Границы Ctags · строки 1848–1851

```
1850 Возвращает TArrowWrapper<TPair<FStringView, ViewedValueType&>>(**this)
```

<a id="sym-1208809"></a>

## TDirectoryTree::TIterator::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1855 · function

```
bool TDirectoryTree::TIterator::operator !=(const FIterationSentinel &) const
```

Границы Ctags · строки 1855–1858

```
1857 Возвращает (bool)*this
```

<a id="sym-1208810"></a>

## TDirectoryTree::TIterator::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1863 · function

```
TDirectoryTree<ValueType>::TIterator & TDirectoryTree::TIterator::operator ++()
```

Границы Ctags · строки 1863–1867

```
1865 Операция — ++Internal
1866 Возвращает *this
```

<a id="sym-1208811"></a>

## TDirectoryTree::TIterator::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1871 · function

```
TDirectoryTree::TIterator::operator bool() const
```

Границы Ctags · строки 1871–1874

```
1873 Возвращает (bool)Internal
```

<a id="sym-1208812"></a>

## TDirectoryTree::TPointerIterator::TPointerIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1878 · function

```
TDirectoryTree::TPointerIterator::TPointerIterator(FTreeNode & Root,EDirectoryTreeGetFlags InFlags,TCHAR InPathSeparator)
```

Границы Ctags · строки 1878–1882

```
1881 Пустое тело функции.
```

<a id="sym-1208813"></a>

## TDirectoryTree::TPointerIterator::operator *

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1887 · function

```
TPair<FStringView,ViewedValueType * > TDirectoryTree::TPointerIterator::operator *() const
```

Границы Ctags · строки 1887–1892

```
1889 Вызывает check((bool)Internal)
1890 Объявляет — TPair<FStringView, ValueType*> InternalPair = *Internal;
1891 Возвращает TPair<FStringView, ViewedValueType*>(InternalPair.Key, InternalPair.Value)
```

<a id="sym-1208814"></a>

## TDirectoryTree::TPointerIterator::operator ->

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1897 · function

```
TArrowWrapper<TPair<FStringView,ViewedValueType * >> TDirectoryTree::TPointerIterator::operator ->() const
```

Границы Ctags · строки 1897–1900

```
1899 Возвращает TArrowWrapper<TPair<FStringView, ViewedValueType*>>(**this)
```

<a id="sym-1208815"></a>

## TDirectoryTree::TPointerIterator::operator !=

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1904 · function

```
bool TDirectoryTree::TPointerIterator::operator !=(const FIterationSentinel &) const
```

Границы Ctags · строки 1904–1907

```
1906 Возвращает (bool)Internal
```

<a id="sym-1208816"></a>

## TDirectoryTree::TPointerIterator::operator ++

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1912 · function

```
TDirectoryTree<ValueType>::TPointerIterator & TDirectoryTree::TPointerIterator::operator ++()
```

Границы Ctags · строки 1912–1916

```
1914 Операция — ++Internal
1915 Возвращает *this
```

<a id="sym-1208817"></a>

## TDirectoryTree::TPointerIterator::operator bool

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1920 · function

```
TDirectoryTree::TPointerIterator::operator bool() const
```

Границы Ctags · строки 1920–1923

```
1922 Возвращает (bool)Internal
```

<a id="sym-1208818"></a>

## TDirectoryTree::CreateIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1926 · function

```
TDirectoryTree<ValueType>::FIterator TDirectoryTree::CreateIterator()
```

Возвращает результат FIterator с аргументами Root, EDirectoryTreeGetFlags::Recursive, PathSeparator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1926–1931

```
1928 Возвращает FIterator(Root, EDirectoryTreeGetFlags::Recursive, PathSeparator)
```

<a id="sym-1208819"></a>

## TDirectoryTree::CreateConstIterator

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1934 · function

```
TDirectoryTree<ValueType>::FConstIterator TDirectoryTree::CreateConstIterator() const
```

AST · строки 1934–1939

```
1936 Возвращает FConstIterator(const_cast<FTreeNode&>(Root), EDirectoryTreeGetFlags::Recursive, PathSeparator)
```

<a id="sym-1208820"></a>

## TDirectoryTree::CreateIteratorForImplied

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1942 · function

```
TDirectoryTree<ValueType>::FPointerIterator TDirectoryTree::CreateIteratorForImplied()
```

Возвращает результат FPointerIterator с аргументами Root, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedChildren, PathSeparator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1942–1947

```
1944 Возвращает FPointerIterator(Root, EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedChildren, PathSeparator)
```

<a id="sym-1208821"></a>

## TDirectoryTree::CreateConstIteratorForImplied

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1950 · function

```
TDirectoryTree<ValueType>::FConstPointerIterator TDirectoryTree::CreateConstIteratorForImplied() const
```

AST · строки 1950–1955

```
1952 Возвращает FConstPointerIterator(const_cast<FTreeNode&>(Root), EDirectoryTreeGetFlags::Recursive | EDirectoryTreeGetFlags::ImpliedChildren, PathSeparator)
```

<a id="sym-1208822"></a>

## TDirectoryTree::begin

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1958 · function

```
TDirectoryTree<ValueType>::FIterator TDirectoryTree::begin()
```

Возвращает результат CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1958–1961

```
1960 Возвращает CreateIterator()
```

<a id="sym-1208823"></a>

## TDirectoryTree::begin

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1964 · function

```
TDirectoryTree<ValueType>::FConstIterator TDirectoryTree::begin() const
```

Возвращает результат CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1964–1967

```
1966 Возвращает CreateConstIterator()
```

<a id="sym-1208824"></a>

## TDirectoryTree::end

Source/Runtime/Core/Public/Containers/DirectoryTree.h, строка 1970 · function

```
TDirectoryTree<ValueType>::FIterationSentinel TDirectoryTree::end() const
```

Возвращает результат FIterationSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1970–1973

```
1972 Возвращает FIterationSentinel()
```

<a id="sym-1208825"></a>

## TDiscardableKeyValueCache::TDiscardableKeyValueCache

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 37 · function

```
TDiscardableKeyValueCache::TDiscardableKeyValueCache()
```

AST · строки 37–41

```
37 Инициализирует — : CurrentMap(&Map1) , BackfillMap(&Map2)
40 Пустое тело функции.
```

<a id="sym-1208826"></a>

## TDiscardableKeyValueCache::RWLock

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 44 · function

```
FRWLock & TDiscardableKeyValueCache::RWLock()
```

Границы Ctags · строки 44–47

```
46 Возвращает LockObject
```

<a id="sym-1208827"></a>

## TDiscardableKeyValueCache::Current

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 50 · function

```
TypedMap & TDiscardableKeyValueCache::Current()
```

Границы Ctags · строки 50–53

```
52 Возвращает *CurrentMap
```

<a id="sym-1208828"></a>

## TDiscardableKeyValueCache::Backfill

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 56 · function

```
TypedMap & TDiscardableKeyValueCache::Backfill()
```

Границы Ctags · строки 56–59

```
58 Возвращает *BackfillMap
```

<a id="sym-1208829"></a>

## TDiscardableKeyValueCache::Num

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 62 · function

```
int32 TDiscardableKeyValueCache::Num()
```

AST · строки 62–71

```
64 Объявляет — uint32 LockFlags = ApplyLock(0, LockFlags::ReadLock);
66 Объявляет — int32 Count = Map1.Num() + Map2.Num();
68 Вызывает Unlock(LockFlags)
70 Возвращает Count
```

<a id="sym-1208830"></a>

## TDiscardableKeyValueCache::Find

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 76 · function

```
bool TDiscardableKeyValueCache::Find(const KeyType & Key,ValueType & OutType)
```

AST · строки 76–84

```
78 Объявляет — uint32 LockFlags = ApplyLock(0, LockFlags::ReadLock);
80 Объявляет — bool Found = InternalFindWhileLocked(Key, OutType, LockFlags, LockFlags);
82 Вызывает Unlock(LockFlags)
83 Возвращает Found
```

<a id="sym-1208831"></a>

## TDiscardableKeyValueCache::Find

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 92 · function

```
bool TDiscardableKeyValueCache::Find(const KeyType & Key,ValueType & OutType,uint32 InCurrentLockFlags,uint32 & OutLockFlags)
```

Возвращает результат InternalFindWhileLocked с аргументами Key, OutType, InCurrentLockFlags, OutLockFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает InternalFindWhileLocked(Key, OutType, InCurrentLockFlags, OutLockFlags)
```

<a id="sym-1208832"></a>

## TDiscardableKeyValueCache::Add

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 101 · function

```
bool TDiscardableKeyValueCache::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 101–107

```
103 Объявляет — uint32 LockFlags = ApplyLock(0, LockFlags::WriteLock);
104 Объявляет — bool Success = Add(Key, Value, LockFlags);
105 Вызывает Unlock(LockFlags)
106 Возвращает Success
```

<a id="sym-1208833"></a>

## TDiscardableKeyValueCache::Add

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 113 · function

```
bool TDiscardableKeyValueCache::Add(const KeyType & Key,const ValueType & Value,const uint32 LockFlags)
```

AST · строки 113–131

```
115 Объявляет — bool Success = true;
117 Вызывает checkf((LockFlags & LockFlags::WriteLock) != 0, TEXT("Cache is not locked for write during Add!"))
121 Если (CurrentMap->Contains(Key) == false)
123   Вызывает CurrentMap->Add(Key, Value)
125 Иначе
127   Записывает в Success значение false
130 Возвращает Success
```

<a id="sym-1208834"></a>

## TDiscardableKeyValueCache::Discard

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 136 · function

```
int32 TDiscardableKeyValueCache::Discard()
```

AST · строки 136–145

```
138 Объявляет — uint32 LockFlags = ApplyLock(0, LockFlags::WriteLock);
140 Объявляет — int32 Discarded = Discard(LockFlags, LockFlags, [](ValueType& Type) {});
142 Вызывает Unlock(LockFlags)
144 Возвращает Discarded
```

<a id="sym-1208835"></a>

## TDiscardableKeyValueCache::Discard::__anona5979b010102

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 140 · function

```
TDiscardableKeyValueCache::Discard::__anona5979b010102(ValueType& Type)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Пустое тело функции.
```

<a id="sym-1208836"></a>

## TDiscardableKeyValueCache::Discard

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 148 · function

```
int32 TDiscardableKeyValueCache::Discard(DeleteFunc Func)
```

AST · строки 148–157

```
150 Объявляет — uint32 LockFlags = ApplyLock(0, LockFlags::WriteLock);
152 Объявляет — int32 Discarded = Discard(LockFlags, LockFlags, Func);
154 Вызывает Unlock(LockFlags)
156 Возвращает Discarded
```

<a id="sym-1208837"></a>

## TDiscardableKeyValueCache::Discard

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 163 · function

```
int32 TDiscardableKeyValueCache::Discard(uint32 InCurrentLockFlags,uint32 & OutNewLockFlags,DeleteFunc Func)
```

AST · строки 163–193

```
165 Если ((InCurrentLockFlags & LockFlags::WriteLock) == 0)
167   Записывает в InCurrentLockFlags значение ApplyLock(InCurrentLockFlags, LockFlags::WriteLock)
170 Перебор — for (auto& KV : *BackfillMap)
172   Вызывает Func(KV.Value)
175 Объявляет — int32 Discarded = BackfillMap->Num();
178 Вызывает BackfillMap->Empty()
180 Если (CurrentMap == &Map1)
182   Записывает в CurrentMap значение &Map2
183   Записывает в BackfillMap значение &Map1
185 Иначе
187   Записывает в CurrentMap значение &Map1
188   Записывает в BackfillMap значение &Map2
191 Записывает в OutNewLockFlags значение InCurrentLockFlags
192 Возвращает Discarded
```

<a id="sym-1208838"></a>

## TDiscardableKeyValueCache::ApplyLock

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 196 · function

```
uint32 TDiscardableKeyValueCache::ApplyLock(uint32 CurrentFlags,uint32 NewFlags)
```

AST · строки 196–230

```
198 Объявляет — bool IsLockedForRead = (CurrentFlags & LockFlags::ReadLock) != 0;
199 Объявляет — bool IsLockedForWrite = (CurrentFlags & LockFlags::WriteLock) != 0;
201 Объявляет — bool WantLockForRead = (NewFlags & LockFlags::ReadLock) != 0;
202 Объявляет — bool WantLockForWrite = (NewFlags & LockFlags::WriteLock) != 0;
206 Если (IsLockedForWrite && (WantLockForWrite || WantLockForRead))
208   Возвращает LockFlags::WriteLock
212 Если (IsLockedForRead && WantLockForRead && !WantLockForWrite)
214   Возвращает LockFlags::ReadLock
217 Вызывает Unlock(CurrentFlags)
220 Если (WantLockForWrite)
222   Вызывает LockObject.WriteLock()
224 Иначе
224   Если (WantLockForRead)
226     Вызывает LockObject.ReadLock()
229 Возвращает NewFlags
```

<a id="sym-1208839"></a>

## TDiscardableKeyValueCache::Unlock

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 232 · function

```
void TDiscardableKeyValueCache::Unlock(uint32 Flags)
```

AST · строки 232–245

```
234 Объявляет — bool LockedForRead = (Flags & LockFlags::ReadLock) != 0;
235 Объявляет — bool LockedForWrite = (Flags & LockFlags::WriteLock) != 0;
237 Если (LockedForWrite)
239   Вызывает LockObject.WriteUnlock()
241 Иначе
241   Если (LockedForRead)
243     Вызывает LockObject.ReadUnlock()
```

<a id="sym-1208840"></a>

## TDiscardableKeyValueCache::InternalFindWhileLocked

Source/Runtime/Core/Public/Containers/DiscardableKeyValueCache.h, строка 253 · function

```
bool TDiscardableKeyValueCache::InternalFindWhileLocked(const KeyType & Key,ValueType & OutType,uint32 InCurrentLockFlags,uint32 & OutFlags)
```

AST · строки 253–307

```
257 Объявляет — bool LockedForWrite = (InCurrentLockFlags & LockFlags::WriteLock) != 0;
258 Объявляет — bool LeaveWriteLockOnFailure = (InCurrentLockFlags & LockFlags::WriteLockOnAddFail) != 0;
260 Объявляет — uint32 CurrentFlags = InCurrentLockFlags;
262 Вызывает checkf((CurrentFlags & LockFlags::ReadLock) != 0 || (CurrentFlags & LockFlags::WriteLock) != 0, TEXT("Cache is not locked for read or write during Find!"))
267 Объявляет — ValueType* Found = CurrentMap->Find(Key);
270 Если (!Found)
272   Объявляет — ValueType* BackfillFound = BackfillMap->Find(Key);
275   Объявляет — bool NeedWriteLock = (BackfillFound || LeaveWriteLockOnFailure);
277   Если (NeedWriteLock)
280     Записывает в CurrentFlags значение ApplyLock(CurrentFlags, CurrentFlags | LockFlags::WriteLock)
284     Записывает в Found значение CurrentMap->Find(Key)
285     Если (!Found)
287       Записывает в BackfillFound значение BackfillMap->Find(Key)
292   Если (!Found && BackfillFound)
295     Записывает в Found значение &CurrentMap->Add(Key, *BackfillFound)
296     Вызывает BackfillMap->Remove(Key)
300 Если (Found)
302   Записывает в OutType значение *Found
305 Записывает в OutFlags значение CurrentFlags
306 Возвращает Found != nullptr
```

<a id="sym-1208841"></a>

## TResourceArray::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 33 · prototype

```
TResourceArray::DECLARE_INLINE_TYPE_LAYOUT_EXPLICIT_BASES(TResourceArray,Virtual,FResourceArrayInterface,ParentArrayType)
```

[Одноимённые определения макроса](macros.md#macro-323)

<a id="sym-1208842"></a>

## TResourceArray::TResourceArray

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 40 · function

```
TResourceArray::TResourceArray(bool InNeedsCPUAccess=false)
```

AST · строки 40–44

```
41 Инициализирует — : Super() , bNeedsCPUAccess(InNeedsCPUAccess)
43 Пустое тело функции.
```

<a id="sym-1208843"></a>

## TResourceArray::TResourceArray

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 46 · prototype

```
TResourceArray::TResourceArray(TResourceArray &&)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208844"></a>

## TResourceArray::TResourceArray

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 47 · prototype

```
TResourceArray::TResourceArray(const TResourceArray &)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208845"></a>

## TResourceArray::operator =

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 48 · prototype

```
TResourceArray & TResourceArray::operator =(TResourceArray &&)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208846"></a>

## TResourceArray::operator =

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 49 · prototype

```
TResourceArray & TResourceArray::operator =(const TResourceArray &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208847"></a>

## TResourceArray::~TResourceArray

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 51 · prototype

```
TResourceArray::~TResourceArray()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208848"></a>

## TResourceArray::GetResourceData

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 59 · function

```
const void * TResourceArray::GetResourceData() const
```

AST · строки 59–62

```
61 Возвращает &(*this)[0]
```

<a id="sym-1208849"></a>

## TResourceArray::GetResourceDataSize

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 67 · function

```
uint32 TResourceArray::GetResourceDataSize() const
```

AST с фрагментами · строки 67–75

```
69 Если (this->Num() > UINT32_MAX / sizeof(ElementType))
71   Вызывает UE_LOG(LogCore, Fatal, TEXT("Resource data size too large for uint32, will overflow. Calculate with larger data type or use fewer elements. sizeof(ElementType): %" SIZE_T_FMT), sizeof(ElementType))
72   Возвращает 0
74 Возвращает this->Num() * sizeof(ElementType)
```

<a id="sym-1208850"></a>

## TResourceArray::Discard

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 82 · function

```
void TResourceArray::Discard()
```

AST · строки 82–88

```
84 Если (!bNeedsCPUAccess && FPlatformProperties::RequiresCookedData() && !IsRunningCommandlet())
86   Вызывает this->Empty()
```

<a id="sym-1208851"></a>

## TResourceArray::IsStatic

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 93 · function

```
bool TResourceArray::IsStatic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-1208852"></a>

## TResourceArray::GetAllowCPUAccess

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 101 · function

```
bool TResourceArray::GetAllowCPUAccess() const
```

AST · строки 101–104

```
103 Возвращает bNeedsCPUAccess
```

<a id="sym-1208853"></a>

## TResourceArray::SetAllowCPUAccess

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 109 · function

```
void TResourceArray::SetAllowCPUAccess(bool bInNeedsCPUAccess)
```

Выполняет присваивание bNeedsCPUAccess из bInNeedsCPUAccess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bNeedsCPUAccess значение bInNeedsCPUAccess
```

<a id="sym-1208854"></a>

## TResourceArray::operator =

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 115 · function

```
TResourceArray & TResourceArray::operator =(const Super & Other)
```

Границы Ctags · строки 115–119

```
117 Вызывает Super::operator=(Other)
118 Возвращает *this
```

<a id="sym-1208855"></a>

## TResourceArray::BulkSerialize

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 129 · function

```
void TResourceArray::BulkSerialize(FArchive & Ar,bool bForcePerElementSerialization=false)
```

Передаёт управление Super::BulkSerialize с аргументами Ar, bForcePerElementSerialization. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Super::BulkSerialize(Ar, bForcePerElementSerialization)
```

<a id="sym-1208856"></a>

## TResourceArray::LAYOUT_FIELD

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 139 · prototype

```
TResourceArray::LAYOUT_FIELD(bool,bNeedsCPUAccess)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
true if this array needs to be accessed by the CPU.  
If no CPU access is needed then the resource is freed once its RHI resource has been created
```

<a id="sym-1208857"></a>

## operator <<

Source/Runtime/Core/Public/Containers/DynamicRHIResourceArray.h, строка 148 · function

```
FArchive & operator <<(FArchive & Ar,TResourceArray<ElementType,Alignment> & ResourceArray)
```

Границы Ctags · строки 148–151

```
150 Возвращает Ar << *(typename TResourceArray<ElementType,Alignment>::Super*)&ResourceArray
```

<a id="sym-1208858"></a>

## TEnumAsByte::TEnumAsByte

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 28 · prototype

```
TEnumAsByte::TEnumAsByte()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208859"></a>

## TEnumAsByte::TEnumAsByte

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 29 · prototype

```
TEnumAsByte::TEnumAsByte(const TEnumAsByte &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208860"></a>

## TEnumAsByte::operator =

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 30 · prototype

```
TEnumAsByte & TEnumAsByte::operator =(const TEnumAsByte &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1208861"></a>

## TEnumAsByte::TEnumAsByte

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 37 · function

```
UE_FORCEINLINE_HINT  TEnumAsByte::TEnumAsByte(EnumType InValue)
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-1208862"></a>

## TEnumAsByte::TEnumAsByte

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 47 · function

```
UE_FORCEINLINE_HINT  TEnumAsByte::TEnumAsByte(int32 InValue)
```

AST · строки 47–50

```
48 Инициализирует — : Value(static_cast<uint8>(InValue))
49 Пустое тело функции.
```

<a id="sym-1208863"></a>

## TEnumAsByte::TEnumAsByte

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 57 · function

```
UE_FORCEINLINE_HINT  TEnumAsByte::TEnumAsByte(uint8 InValue)
```

AST · строки 57–60

```
58 Инициализирует — : Value(InValue)
59 Пустое тело функции.
```

<a id="sym-1208864"></a>

## TEnumAsByte::operator ==

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 69 · function

```
bool TEnumAsByte::operator ==(EnumType InValue) const
```

AST · строки 69–72

```
71 Возвращает static_cast<EnumType>(Value) == InValue
```

<a id="sym-1208865"></a>

## TEnumAsByte::operator ==

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 80 · function

```
bool TEnumAsByte::operator ==(TEnumAsByte InValue) const
```

Результат определяет оператор == для левого операнда Value и правого операнда InValue.Value.

AST · строки 80–83

```
82 Возвращает Value == InValue.Value
```

<a id="sym-1208866"></a>

## TEnumAsByte::operator EnumType

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 86 · function

```
TEnumAsByte::operator EnumType() const
```

Границы Ctags · строки 86–89

```
88 Возвращает (EnumType)Value
```

<a id="sym-1208867"></a>

## TEnumAsByte::GetValue

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 98 · function

```
EnumType TEnumAsByte::GetValue() const
```

AST · строки 98–101

```
100 Возвращает (EnumType)Value
```

<a id="sym-1208868"></a>

## TEnumAsByte::GetIntValue

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 108 · function

```
uint8 TEnumAsByte::GetIntValue() const
```

AST · строки 108–111

```
110 Возвращает Value
```

<a id="sym-1208869"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/EnumAsByte.h, строка 120 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TEnumAsByte<T> & Enum)
```

AST · строки 120–123

```
122 Возвращает GetTypeHash((uint8)Enum.GetValue())
```

<a id="sym-1208870"></a>

## MurmurFinalize32

Source/Runtime/Core/Public/Containers/HashTable.h, строка 23 · function

```
uint32 MurmurFinalize32(uint32 Hash)
```

AST · строки 23–31

```
25 Обновляет Hash операцией ^= с Hash >> 16
26 Обновляет Hash операцией *= с 0x85ebca6b
27 Обновляет Hash операцией ^= с Hash >> 13
28 Обновляет Hash операцией *= с 0xc2b2ae35
29 Обновляет Hash операцией ^= с Hash >> 16
30 Возвращает Hash
```

<a id="sym-1208871"></a>

## MurmurFinalize64

Source/Runtime/Core/Public/Containers/HashTable.h, строка 33 · function

```
uint64 MurmurFinalize64(uint64 Hash)
```

AST · строки 33–41

```
35 Обновляет Hash операцией ^= с Hash >> 33
36 Обновляет Hash операцией *= с 0xff51afd7ed558ccdull
37 Обновляет Hash операцией ^= с Hash >> 33
38 Обновляет Hash операцией *= с 0xc4ceb9fe1a85ec53ull
39 Обновляет Hash операцией ^= с Hash >> 33
40 Возвращает Hash
```

<a id="sym-1208872"></a>

## Murmur32

Source/Runtime/Core/Public/Containers/HashTable.h, строка 43 · function

```
uint32 Murmur32(std::initializer_list<uint32> InitList)
```

AST · строки 43–58

```
45 Объявляет — uint32 Hash = 0;
46 Перебор — for( auto Element : InitList )
48   Обновляет Element операцией *= с 0xcc9e2d51
49   Записывает в Element значение ( Element << 15 ) | ( Element >> (32 - 15) )
50   Обновляет Element операцией *= с 0x1b873593
52   Обновляет Hash операцией ^= с Element
53   Записывает в Hash значение ( Hash << 13 ) | ( Hash >> (32 - 13) )
54   Записывает в Hash значение Hash * 5 + 0xe6546b64
57 Возвращает MurmurFinalize32( Hash )
```

<a id="sym-1208873"></a>

## Murmur64

Source/Runtime/Core/Public/Containers/HashTable.h, строка 60 · function

```
uint64 Murmur64(std::initializer_list<uint64> InitList)
```

AST · строки 60–75

```
62 Объявляет — uint64 Hash = 0;
63 Перебор — for( auto Element : InitList )
65   Обновляет Element операцией *= с 0x87c37b91114253d5ull
66   Записывает в Element значение ( Element << 31 ) | ( Element >> (64 - 31) )
67   Обновляет Element операцией *= с 0x4cf5ad432745937full
69   Обновляет Hash операцией ^= с Element
70   Записывает в Hash значение ( Hash << 27 ) | ( Hash >> (64 - 27) )
71   Записывает в Hash значение Hash * 5 + 0x52dce729
74 Возвращает MurmurFinalize64( Hash )
```

<a id="sym-1208874"></a>

## TStaticHashTable::TStaticHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 96 · prototype

```
TStaticHashTable::TStaticHashTable()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208882)

<a id="sym-1208875"></a>

## TStaticHashTable::TStaticHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 97 · prototype

```
TStaticHashTable::TStaticHashTable(ENoInit)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208883)

<a id="sym-1208876"></a>

## TStaticHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 100 · prototype

```
void TStaticHashTable::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 120](symbols-1209.md#sym-1208882)

<a id="sym-1208877"></a>

## TStaticHashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 103 · prototype

```
uint16 TStaticHashTable::First(uint16 Key) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208885)

Комментарий исходника

```
Functions used to search
```

<a id="sym-1208878"></a>

## TStaticHashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 104 · prototype

```
uint16 TStaticHashTable::Next(uint16 Index) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208886)

<a id="sym-1208879"></a>

## TStaticHashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 105 · prototype

```
bool TStaticHashTable::IsValid(uint16 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1208880"></a>

## TStaticHashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 107 · prototype

```
void TStaticHashTable::Add(uint16 Key,uint16 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208888)

<a id="sym-1208881"></a>

## TStaticHashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 108 · prototype

```
void TStaticHashTable::Remove(uint16 Key,uint16 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208889)

<a id="sym-1208882"></a>

## TStaticHashTable::TStaticHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 116 · function

```
TStaticHashTable::TStaticHashTable()
```

AST · строки 116–121

```
118 Операция — static_assert( ( HashSize & (HashSize - 1) ) == 0, "Hash size must be power of 2" );
119 Операция — static_assert( IndexSize - 1 < 0xffff, "Index 0xffff is reserved" );
120 Вызывает Clear()
```

<a id="sym-1208883"></a>

## TStaticHashTable::TStaticHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 124 · function

```
TStaticHashTable::TStaticHashTable(ENoInit)
```

AST · строки 124–128

```
126 Операция — static_assert((HashSize & (HashSize - 1)) == 0, "Hash size must be power of 2");
127 Операция — static_assert(IndexSize - 1 < 0xffff, "Index 0xffff is reserved");
```

<a id="sym-1208884"></a>

## TStaticHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 131 · function

```
UE_FORCEINLINE_HINT void TStaticHashTable::Clear()
```

Передаёт управление FMemory::Memset с аргументами  Hash, 0xff, HashSize * 2 . Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает FMemory::Memset( Hash, 0xff, HashSize * 2 )
```

<a id="sym-1208885"></a>

## TStaticHashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 138 · function

```
uint16 TStaticHashTable::First(uint16 Key) const
```

AST · строки 138–142

```
140 Обновляет Key операцией &= с HashSize - 1
141 Возвращает Hash[ Key ]
```

<a id="sym-1208886"></a>

## TStaticHashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 146 · function

```
uint16 TStaticHashTable::Next(uint16 Index) const
```

AST · строки 146–150

```
148 Вызывает checkSlow( Index < IndexSize )
149 Возвращает NextIndex[ Index ]
```

<a id="sym-1208887"></a>

## TStaticHashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 153 · function

```
UE_FORCEINLINE_HINT bool TStaticHashTable::IsValid(uint16 Index) const
```

AST · строки 153–156

```
155 Возвращает Index != 0xffff
```

<a id="sym-1208888"></a>

## TStaticHashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 159 · function

```
void TStaticHashTable::Add(uint16 Key,uint16 Index)
```

AST · строки 159–166

```
161 Вызывает checkSlow( Index < IndexSize )
163 Обновляет Key операцией &= с HashSize - 1
164 Записывает в NextIndex[ Index ] значение Hash[ Key ]
165 Записывает в Hash[ Key ] значение Index
```

<a id="sym-1208889"></a>

## TStaticHashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 169 · function

```
void TStaticHashTable::Remove(uint16 Key,uint16 Index)
```

AST · строки 169–192

```
171 Вызывает checkSlow( Index < IndexSize )
173 Обновляет Key операцией &= с HashSize - 1
175 Если ( Hash[Key] == Index )
178   Записывает в Hash[Key] значение NextIndex[ Index ]
180 Иначе
182   Цикл — for( uint16 i = Hash[Key]; IsValid(i); i = NextIndex[i] )
184     Если ( NextIndex[i] == Index )
187       Записывает в NextIndex[i] значение NextIndex[ Index ]
188       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1208890"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 212 · prototype

```
FHashTable::FHashTable(uint32 InHashSize=1024,uint32 InIndexSize=0)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208910)

<a id="sym-1208891"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 213 · prototype

```
FHashTable::FHashTable(const FHashTable & Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208911)

<a id="sym-1208892"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 214 · prototype

```
FHashTable::FHashTable(FHashTable && Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208912)

<a id="sym-1208893"></a>

## FHashTable::~FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 215 · prototype

```
FHashTable::~FHashTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1208894"></a>

## FHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 217 · prototype

```
void FHashTable::Clear()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208916)

<a id="sym-1208895"></a>

## FHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 218 · prototype

```
void FHashTable::Clear(uint32 InHashSize,uint32 InIndexSize=0)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208917)

<a id="sym-1208896"></a>

## FHashTable::Free

Source/Runtime/Core/Public/Containers/HashTable.h, строка 219 · prototype

```
void FHashTable::Free()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208918)

<a id="sym-1208897"></a>

## FHashTable::Resize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 224 · prototype

```
void FHashTable::Resize(uint32 NewIndexSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189263)

Комментарий исходника

```
Increases or decreases the size of the index but not the hash lookup.
If the previous size was empty, allocates the hash at its desired size.
```

<a id="sym-1208898"></a>

## FHashTable::GetIndexSize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 225 · function

```
uint32 FHashTable::GetIndexSize() const
```

AST · строки 225–225

```
225 Возвращает IndexSize
```

<a id="sym-1208899"></a>

## FHashTable::GetHashSize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 226 · function

```
uint32 FHashTable::GetHashSize() const
```

AST · строки 226–226

```
226 Возвращает HashSize
```

<a id="sym-1208900"></a>

## FHashTable::GetAllocatedSize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 227 · prototype

```
SIZE_T FHashTable::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189264)

<a id="sym-1208901"></a>

## FHashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 230 · prototype

```
uint32 FHashTable::First(uint32 Key) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208919)

Комментарий исходника

```
Functions used to search
```

<a id="sym-1208902"></a>

## FHashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 231 · prototype

```
uint32 FHashTable::Next(uint32 Index) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208920)

<a id="sym-1208903"></a>

## FHashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 232 · prototype

```
bool FHashTable::IsValid(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1208904"></a>

## FHashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 234 · prototype

```
void FHashTable::Add(uint32 Key,uint32 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208922)

<a id="sym-1208905"></a>

## FHashTable::Add_Concurrent

Source/Runtime/Core/Public/Containers/HashTable.h, строка 236 · prototype

```
void FHashTable::Add_Concurrent(uint32 Key,uint32 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208923)

Комментарий исходника

```
Safe to call concurrently with other threads calling Add_Concurrent with different values for Index.
```

<a id="sym-1208906"></a>

## FHashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 237 · prototype

```
void FHashTable::Remove(uint32 Key,uint32 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208924)

<a id="sym-1208907"></a>

## FHashTable::AverageSearch

Source/Runtime/Core/Public/Containers/HashTable.h, строка 240 · prototype

```
float FHashTable::AverageSearch() const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189265)

Комментарий исходника

```
Average # of compares per search
```

<a id="sym-1208908"></a>

## FHashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 242 · prototype

```
FHashTable & FHashTable::operator =(const FHashTable & Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208913)

<a id="sym-1208909"></a>

## FHashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 243 · prototype

```
FHashTable & FHashTable::operator =(FHashTable && Other)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208914)

<a id="sym-1208910"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 258 · function

```
FHashTable::FHashTable(uint32 InHashSize,uint32 InIndexSize)
```

AST · строки 258–277

```
259 Инициализирует — : HashSize( InHashSize ) , HashMask( 0 ) , IndexSize( InIndexSize ) , Hash( EmptyHash ) , NextIndex( nullptr )
265 Вызывает check( HashSize > 0 )
266 Вызывает check( FMath::IsPowerOfTwo( HashSize ) )
268 Если ( IndexSize )
270   Записывает в HashMask значение HashSize - 1
272   Записывает в Hash значение new uint32[ HashSize ]
273   Записывает в NextIndex значение new uint32[ IndexSize ]
275   Вызывает FMemory::Memset( Hash, 0xff, HashSize * 4 )
```

<a id="sym-1208911"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 279 · function

```
FHashTable::FHashTable(const FHashTable & Other)
```

AST · строки 279–293

```
280 Инициализирует — : HashSize( Other.HashSize ) , HashMask( Other.HashMask ) , IndexSize( Other.IndexSize ) , Hash( EmptyHash )
285 Если ( IndexSize )
287   Записывает в Hash значение new uint32[ HashSize ]
288   Записывает в NextIndex значение new uint32[ IndexSize ]
290   Вызывает FMemory::Memcpy( Hash, Other.Hash, HashSize * 4 )
291   Вызывает FMemory::Memcpy( NextIndex, Other.NextIndex, IndexSize * 4 )
```

<a id="sym-1208912"></a>

## FHashTable::FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 295 · function

```
FHashTable::FHashTable(FHashTable && Other)
```

AST · строки 295–307

```
296 Инициализирует — : HashSize( Other.HashSize ) , HashMask( Other.HashMask ) , IndexSize( Other.IndexSize ) , Hash(Other.Hash) , NextIndex(Other.NextIndex)
302 Записывает в Other.HashSize значение 0
303 Записывает в Other.HashMask значение 0
304 Записывает в Other.IndexSize значение 0
305 Записывает в Other.Hash значение EmptyHash
306 Записывает в Other.NextIndex значение nullptr
```

<a id="sym-1208913"></a>

## FHashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 309 · function

```
FHashTable & FHashTable::operator =(const FHashTable & Other)
```

Границы Ctags · строки 309–325

```
311 Вызывает Free()
312 Записывает в HashSize значение Other.HashSize
313 Записывает в HashMask значение Other.HashMask
314 Записывает в IndexSize значение Other.IndexSize
316 Если (IndexSize)
318   Записывает в Hash значение new uint32[HashSize]
319   Записывает в NextIndex значение new uint32[IndexSize]
321   Вызывает FMemory::Memcpy(Hash, Other.Hash, HashSize * 4)
322   Вызывает FMemory::Memcpy(NextIndex, Other.NextIndex, IndexSize * 4)
324 Возвращает *this
```

<a id="sym-1208914"></a>

## FHashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 327 · function

```
FHashTable & FHashTable::operator =(FHashTable && Other)
```

Границы Ctags · строки 327–343

```
329 Вызывает Free()
331 Записывает в HashSize значение Other.HashSize
332 Записывает в HashMask значение Other.HashMask
333 Записывает в IndexSize значение Other.IndexSize
334 Записывает в Hash значение Other.Hash
335 Записывает в NextIndex значение Other.NextIndex
337 Записывает в Other.HashSize значение 0
338 Записывает в Other.HashMask значение 0
339 Записывает в Other.IndexSize значение 0
340 Записывает в Other.Hash значение EmptyHash
341 Записывает в Other.NextIndex значение nullptr
342 Возвращает *this
```

<a id="sym-1208915"></a>

## FHashTable::~FHashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 345 · function

```
UE_FORCEINLINE_HINT FHashTable::~FHashTable()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает Free()
```

<a id="sym-1208916"></a>

## FHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 350 · function

```
void FHashTable::Clear()
```

AST · строки 350–356

```
352 Если ( IndexSize )
354   Вызывает FMemory::Memset( Hash, 0xff, HashSize * 4 )
```

<a id="sym-1208917"></a>

## FHashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 358 · function

```
void FHashTable::Clear(uint32 InHashSize,uint32 InIndexSize)
```

AST · строки 358–377

```
360 Вызывает Free()
362 Записывает в HashSize значение InHashSize
363 Записывает в IndexSize значение InIndexSize
365 Вызывает check( HashSize > 0 )
366 Вызывает check( FMath::IsPowerOfTwo( HashSize ) )
368 Если ( IndexSize )
370   Записывает в HashMask значение HashSize - 1
372   Записывает в Hash значение new uint32[ HashSize ]
373   Записывает в NextIndex значение new uint32[ IndexSize ]
375   Вызывает FMemory::Memset( Hash, 0xff, HashSize * 4 )
```

<a id="sym-1208918"></a>

## FHashTable::Free

Source/Runtime/Core/Public/Containers/HashTable.h, строка 379 · function

```
void FHashTable::Free()
```

AST · строки 379–392

```
381 Если ( IndexSize )
383   Записывает в HashMask значение 0
384   Записывает в IndexSize значение 0
386   Операция — delete[] Hash
387   Записывает в Hash значение EmptyHash
389   Операция — delete[] NextIndex
390   Записывает в NextIndex значение nullptr
```

<a id="sym-1208919"></a>

## FHashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 395 · function

```
uint32 FHashTable::First(uint32 Key) const
```

AST · строки 395–399

```
397 Обновляет Key операцией &= с HashMask
398 Возвращает Hash[ Key ]
```

<a id="sym-1208920"></a>

## FHashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 402 · function

```
uint32 FHashTable::Next(uint32 Index) const
```

AST · строки 402–407

```
404 Вызывает checkSlow( Index < IndexSize )
405 Вызывает checkSlow( NextIndex[Index] != Index )
406 Возвращает NextIndex[ Index ]
```

<a id="sym-1208921"></a>

## FHashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 409 · function

```
UE_FORCEINLINE_HINT bool FHashTable::IsValid(uint32 Index) const
```

AST · строки 409–412

```
411 Возвращает Index != ~0u
```

<a id="sym-1208922"></a>

## FHashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 414 · function

```
void FHashTable::Add(uint32 Key,uint32 Index)
```

AST · строки 414–424

```
416 Если ( Index >= IndexSize )
418   Вызывает Resize( FMath::Max< uint32 >( 32u, FMath::RoundUpToPowerOfTwo( Index + 1 ) ) )
421 Обновляет Key операцией &= с HashMask
422 Записывает в NextIndex[ Index ] значение Hash[ Key ]
423 Записывает в Hash[ Key ] значение Index
```

<a id="sym-1208923"></a>

## FHashTable::Add_Concurrent

Source/Runtime/Core/Public/Containers/HashTable.h, строка 429 · function

```
void FHashTable::Add_Concurrent(uint32 Key,uint32 Index)
```

AST · строки 429–435

```
431 Вызывает check( Index < IndexSize )
433 Обновляет Key операцией &= с HashMask
434 Записывает в NextIndex[ Index ] значение FPlatformAtomics::InterlockedExchange( (int32*)&Hash[ Key ], Index )
```

<a id="sym-1208924"></a>

## FHashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 437 · function

```
void FHashTable::Remove(uint32 Key,uint32 Index)
```

AST · строки 437–463

```
439 Если ( Index >= IndexSize )
441   Завершает вызов без значения
444 Обновляет Key операцией &= с HashMask
446 Если ( Hash[Key] == Index )
449   Записывает в Hash[Key] значение NextIndex[ Index ]
451 Иначе
453   Цикл — for( uint32 i = Hash[Key]; IsValid(i); i = NextIndex[i] )
455     Если ( NextIndex[i] == Index )
458       Записывает в NextIndex[i] значение NextIndex[ Index ]
459       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1208925"></a>

## THashTable::THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 477 · prototype

```
THashTable::THashTable(uint32 InHashSize=1024,uint32 InIndexSize=0)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208946)

<a id="sym-1208926"></a>

## THashTable::THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 478 · prototype

```
THashTable::THashTable(const THashTable & Other)
```

Явное объявление · строки 478–478

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1208927"></a>

## THashTable::THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 479 · function

```
THashTable::THashTable(THashTable && Other)
```

AST · строки 479–479

```
479 Вызывает MoveAssign(MoveTemp(Other))
```

<a id="sym-1208928"></a>

## THashTable::~THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 480 · prototype

```
THashTable::~THashTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1208929"></a>

## THashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 482 · prototype

```
THashTable & THashTable::operator =(const THashTable & Other)
```

Явное объявление · строки 482–482

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1208930"></a>

## THashTable::operator =

Source/Runtime/Core/Public/Containers/HashTable.h, строка 483 · function

```
THashTable & THashTable::operator =(THashTable && Other)
```

Границы Ctags · строки 483–483

```
483 Возвращает MoveAssign(MoveTemp(Other))
```

<a id="sym-1208931"></a>

## THashTable::MoveAssign

Source/Runtime/Core/Public/Containers/HashTable.h, строка 485 · prototype

```
THashTable & THashTable::MoveAssign(THashTable && Other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 479](symbols-1209.md#sym-1208927) · [строка 483](symbols-1209.md#sym-1208930)

<a id="sym-1208932"></a>

## THashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 486 · prototype

```
void THashTable::Clear()
```

[Разбор связанной реализации](symbols-1209.md#sym-1208949)

<a id="sym-1208933"></a>

## THashTable::Resize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 487 · prototype

```
void THashTable::Resize(uint32 NewIndexSize)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208955)

<a id="sym-1208934"></a>

## THashTable::GetNextIndices

Source/Runtime/Core/Public/Containers/HashTable.h, строка 489 · function

```
const uint32 * THashTable::GetNextIndices() const
```

AST · строки 489–489

```
489 Возвращает (uint32*)NextIndex.GetAllocation()
```

<a id="sym-1208935"></a>

## THashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 492 · prototype

```
uint32 THashTable::First(uint16 Key) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208950)

Комментарий исходника

```
Functions used to search
```

<a id="sym-1208936"></a>

## THashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 493 · prototype

```
uint32 THashTable::Next(uint32 Index) const
```

[Разбор связанной реализации](symbols-1209.md#sym-1208951)

<a id="sym-1208937"></a>

## THashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 494 · prototype

```
bool THashTable::IsValid(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1208938"></a>

## THashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 496 · prototype

```
void THashTable::Add(uint16 Key,uint32 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208953)

<a id="sym-1208939"></a>

## THashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 497 · prototype

```
void THashTable::Remove(uint16 Key,uint32 Index)
```

[Разбор связанной реализации](symbols-1209.md#sym-1208954)

<a id="sym-1208940"></a>

## THashTable::HashAt

Source/Runtime/Core/Public/Containers/HashTable.h, строка 500 · function

```
UE_FORCEINLINE_HINT uint32 THashTable::HashAt(uint32 Index) const
```

AST · строки 500–500

```
500 Возвращает ((uint32*)Hash.GetAllocation())[Index]
```

<a id="sym-1208941"></a>

## THashTable::NextIndexAt

Source/Runtime/Core/Public/Containers/HashTable.h, строка 501 · function

```
UE_FORCEINLINE_HINT uint32 THashTable::NextIndexAt(uint32 Index) const
```

AST · строки 501–501

```
501 Возвращает ((uint32*)NextIndex.GetAllocation())[Index]
```

<a id="sym-1208942"></a>

## THashTable::HashAt

Source/Runtime/Core/Public/Containers/HashTable.h, строка 502 · function

```
UE_FORCEINLINE_HINT uint32 & THashTable::HashAt(uint32 Index)
```

Границы Ctags · строки 502–502

```
502 Возвращает ((uint32*)Hash.GetAllocation())[Index]
```

<a id="sym-1208943"></a>

## THashTable::NextIndexAt

Source/Runtime/Core/Public/Containers/HashTable.h, строка 503 · function

```
UE_FORCEINLINE_HINT uint32 & THashTable::NextIndexAt(uint32 Index)
```

Границы Ctags · строки 503–503

```
503 Возвращает ((uint32*)NextIndex.GetAllocation())[Index]
```

<a id="sym-1208944"></a>

## THashTable::WriteMemoryImage

Source/Runtime/Core/Public/Containers/HashTable.h, строка 511 · function

```
void THashTable::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 511–524

```
513 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage)
515   Вызывает this->Hash.WriteMemoryImage(Writer, StaticGetTypeLayoutDesc<uint32>(), this->HashMask + 1u)
516   Вызывает this->NextIndex.WriteMemoryImage(Writer, StaticGetTypeLayoutDesc<uint32>(), this->IndexSize)
517   Вызывает Writer.WriteBytes(this->HashMask)
518   Вызывает Writer.WriteBytes(this->IndexSize)
520 Иначе
522   Вызывает check(false)
```

<a id="sym-1208945"></a>

## THashTable::CopyUnfrozen

Source/Runtime/Core/Public/Containers/HashTable.h, строка 526 · function

```
void THashTable::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

AST · строки 526–538

```
528 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage)
530   Объявляет — THashTable* DstTable = ::new(Dst) THashTable(this->HashMask + 1u, this->IndexSize);
531   Вызывает FMemory::Memcpy(DstTable->Hash.GetAllocation(), this->Hash.GetAllocation(), (this->HashMask + 1u) * 4)
532   Вызывает FMemory::Memcpy(DstTable->NextIndex.GetAllocation(), this->NextIndex.GetAllocation(), this->IndexSize * 4)
534 Иначе
536   Операция — ::new(Dst) THashTable()
```

<a id="sym-1208946"></a>

## THashTable::THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 542 · function

```
THashTable::THashTable(uint32 InHashSize,uint32 InIndexSize)
```

AST · строки 542–556

```
543 Инициализирует — : HashMask(InHashSize - 1u) , IndexSize(InIndexSize)
546 Вызывает checkf(InHashSize > 0u && InHashSize <= 0x10000, TEXT("InHashSize out of range: %u, InIndexSize %u"), InHashSize, InIndexSize)
547 Вызывает checkf(FMath::IsPowerOfTwo(InHashSize), TEXT("InHashSize (%u) is not a power of two, InIndexSize %u"), InHashSize, InIndexSize)
549 Вызывает Hash.ResizeAllocation(0, InHashSize, sizeof(uint32))
550 Вызывает FMemory::Memset(Hash.GetAllocation(), 0xff, InHashSize * 4)
552 Если (IndexSize)
554   Вызывает NextIndex.ResizeAllocation(0, IndexSize, sizeof(uint32))
```

<a id="sym-1208947"></a>

## THashTable::~THashTable

Source/Runtime/Core/Public/Containers/HashTable.h, строка 559 · function

```
UE_FORCEINLINE_HINT THashTable::~THashTable()
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-1208948"></a>

## THashTable::MoveAssign

Source/Runtime/Core/Public/Containers/HashTable.h, строка 564 · function

```
THashTable<InAllocator> & THashTable::MoveAssign(THashTable && Other)
```

Границы Ctags · строки 564–573

```
566 Вызывает Hash.MoveToEmpty(Other.Hash)
567 Вызывает NextIndex.MoveToEmpty(Other.NextIndex)
568 Записывает в HashMask значение Other.HashMask
569 Записывает в IndexSize значение Other.IndexSize
570 Записывает в Other.HashMask значение 0u
571 Записывает в Other.IndexSize значение 0u
572 Возвращает *this
```

<a id="sym-1208949"></a>

## THashTable::Clear

Source/Runtime/Core/Public/Containers/HashTable.h, строка 576 · function

```
void THashTable::Clear()
```

AST · строки 576–582

```
578 Если (IndexSize)
580   Вызывает FMemory::Memset(Hash.GetAllocation(), 0xff, (HashMask + 1u) * 4)
```

<a id="sym-1208950"></a>

## THashTable::First

Source/Runtime/Core/Public/Containers/HashTable.h, строка 586 · function

```
uint32 THashTable::First(uint16 Key) const
```

AST · строки 586–590

```
588 Обновляет Key операцией &= с HashMask
589 Возвращает HashAt(Key)
```

<a id="sym-1208951"></a>

## THashTable::Next

Source/Runtime/Core/Public/Containers/HashTable.h, строка 594 · function

```
uint32 THashTable::Next(uint32 Index) const
```

AST · строки 594–600

```
596 Вызывает checkSlow(Index < IndexSize)
597 Объявляет — const uint32 Next = NextIndexAt(Index);
598 Вызывает checkSlow(Next != Index)
599 Возвращает Next
```

<a id="sym-1208952"></a>

## THashTable::IsValid

Source/Runtime/Core/Public/Containers/HashTable.h, строка 603 · function

```
UE_FORCEINLINE_HINT bool THashTable::IsValid(uint32 Index) const
```

AST · строки 603–606

```
605 Возвращает Index != ~0u
```

<a id="sym-1208953"></a>

## THashTable::Add

Source/Runtime/Core/Public/Containers/HashTable.h, строка 609 · function

```
void THashTable::Add(uint16 Key,uint32 Index)
```

AST · строки 609–619

```
611 Если (Index >= IndexSize)
613   Вызывает Resize(FMath::Max<uint32>(32u, FMath::RoundUpToPowerOfTwo(Index + 1)))
616 Обновляет Key операцией &= с HashMask
617 Записывает в NextIndexAt(Index) значение HashAt(Key)
618 Записывает в HashAt(Key) значение Index
```

<a id="sym-1208954"></a>

## THashTable::Remove

Source/Runtime/Core/Public/Containers/HashTable.h, строка 622 · function

```
void THashTable::Remove(uint16 Key,uint32 Index)
```

AST · строки 622–647

```
624 Если (Index >= IndexSize)
626   Завершает вызов без значения
629 Обновляет Key операцией &= с HashMask
630 Если (HashAt(Key) == Index)
633   Записывает в HashAt(Key) значение NextIndexAt(Index)
635 Иначе
637   Цикл — for (uint32 i = HashAt(Key); IsValid(i); i = NextIndexAt(i))
639     Если (NextIndexAt(i) == Index)
642       Записывает в NextIndexAt(i) значение NextIndexAt(Index)
643       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1208955"></a>

## THashTable::Resize

Source/Runtime/Core/Public/Containers/HashTable.h, строка 650 · function

```
void THashTable::Resize(uint32 NewIndexSize)
```

AST · строки 650–657

```
652 Если (NewIndexSize != IndexSize)
654   Вызывает NextIndex.ResizeAllocation(IndexSize, NewIndexSize, sizeof(uint32))
655   Записывает в IndexSize значение NewIndexSize
```

<a id="sym-1208956"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/HashTable.h, строка 662 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const THashTable<InAllocator> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 662–665

```
664 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1208957"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/HashTable.h, строка 668 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const THashTable<InAllocator> & Object,void * OutDst)
```

AST · строки 668–672

```
670 Вызывает Object.CopyUnfrozen(Context, OutDst)
671 Возвращает sizeof(Object)
```

<a id="sym-1208958"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/HashTable.h, строка 675 · function

```
uint32 Freeze::IntrinsicAppendHash(const THashTable<InAllocator> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 675–678

```
677 Возвращает AppendHashForNameAndSize(TypeDesc.Name, sizeof(THashTable<InAllocator>), Hasher)
```

<a id="sym-1208959"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Containers/HashTable.h, строка 681 · function

```
uint32 Freeze::IntrinsicGetTargetAlignment(const THashTable<InAllocator> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат FMath::Min с аргументами 8u, LayoutParams.MaxFieldAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–685

```
684 Возвращает FMath::Min(8u, LayoutParams.MaxFieldAlignment)
```

<a id="sym-1208960"></a>

## DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Containers/HashTable.h, строка 688 · prototype

```
DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT(template<typename InAllocator>,THashTable<InAllocator>)
```

[Одноимённые определения макроса](macros.md#macro-370)

<a id="sym-1208961"></a>

## TIndirectArray::TIndirectArray

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 27 · prototype

```
TIndirectArray::TIndirectArray()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208962"></a>

## TIndirectArray::TIndirectArray

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 28 · prototype

```
TIndirectArray::TIndirectArray(TIndirectArray &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1208963"></a>

## TIndirectArray::TIndirectArray

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 35 · function

```
TIndirectArray::TIndirectArray(const TIndirectArray & Other)
```

AST · строки 35–41

```
37 Перебор — for (auto& Item : Other)
39   Вызывает Add(new T(Item))
```

<a id="sym-1208964"></a>

## TIndirectArray::operator =

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 48 · function

```
TIndirectArray & TIndirectArray::operator =(const TIndirectArray & Other)
```

Границы Ctags · строки 48–60

```
50 Если (&Other != this)
52   Вызывает Empty(Other.Num())
53   Перебор — for (auto& Item : Other)
55     Вызывает Add(new T(Item))
59 Возвращает *this
```

<a id="sym-1208965"></a>

## TIndirectArray::operator =

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 61 · function

```
TIndirectArray & TIndirectArray::operator =(TIndirectArray && Other)
```

Границы Ctags · строки 61–70

```
63 Если (&Other != this)
65   Вызывает Empty()
66   Записывает в Array значение MoveTemp(Other.Array)
69 Возвращает *this
```

<a id="sym-1208966"></a>

## TIndirectArray::~TIndirectArray

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 74 · function

```
TIndirectArray::~TIndirectArray()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Empty()
```

<a id="sym-1208967"></a>

## TIndirectArray::IsEmpty

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 85 · function

```
bool TIndirectArray::IsEmpty() const
```

Возвращает результат Array.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Array.IsEmpty()
```

<a id="sym-1208968"></a>

## TIndirectArray::Num

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 95 · function

```
UE_FORCEINLINE_HINT int32 TIndirectArray::Num() const
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Array.Num()
```

<a id="sym-1208969"></a>

## TIndirectArray::GetData

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 105 · function

```
UE_FORCEINLINE_HINT T ** TIndirectArray::GetData()
```

AST · строки 105–108

```
107 Возвращает (T**)Array.GetData()
```

<a id="sym-1208970"></a>

## TIndirectArray::GetData

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 115 · function

```
UE_FORCEINLINE_HINT const T ** TIndirectArray::GetData() const
```

AST · строки 115–118

```
117 Возвращает (const T**)Array.GetData()
```

<a id="sym-1208971"></a>

## TIndirectArray::GetTypeSize

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 125 · function

```
uint32 TIndirectArray::GetTypeSize()
```

Возвращает результат sizeof с аргументами T*. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает sizeof(T*)
```

<a id="sym-1208972"></a>

## TIndirectArray::operator []

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 136 · function

```
UE_FORCEINLINE_HINT T & TIndirectArray::operator [](int32 Index)
```

Границы Ctags · строки 136–139

```
138 Возвращает *(T*)Array[Index]
```

<a id="sym-1208973"></a>

## TIndirectArray::operator []

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 149 · function

```
UE_FORCEINLINE_HINT const T & TIndirectArray::operator [](int32 Index) const
```

Границы Ctags · строки 149–152

```
151 Возвращает *(T*)Array[Index]
```

<a id="sym-1208974"></a>

## TIndirectArray::Last

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 160 · function

```
UE_FORCEINLINE_HINT ElementType & TIndirectArray::Last(int32 IndexFromTheEnd=0)
```

Границы Ctags · строки 160–163

```
162 Возвращает *(T*)Array.Last(IndexFromTheEnd)
```

<a id="sym-1208975"></a>

## TIndirectArray::Last

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 173 · function

```
UE_FORCEINLINE_HINT const ElementType & TIndirectArray::Last(int32 IndexFromTheEnd=0) const
```

Границы Ctags · строки 173–176

```
175 Возвращает *(T*)Array.Last(IndexFromTheEnd)
```

<a id="sym-1208976"></a>

## TIndirectArray::Shrink

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 182 · function

```
void TIndirectArray::Shrink()
```

Передаёт управление Array.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Array.Shrink()
```

<a id="sym-1208977"></a>

## TIndirectArray::Reset

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 194 · function

```
void TIndirectArray::Reset(int32 NewSize=0)
```

AST · строки 194–198

```
196 Вызывает DestructAndFreeItems()
197 Вызывает Array.Reset(NewSize)
```

<a id="sym-1208978"></a>

## TIndirectArray::Serialize

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 207 · function

```
void TIndirectArray::Serialize(FArchive & Ar,UObject * Owner)
```

AST · строки 207–235

```
209 Вызывает CountBytes(Ar)
210 Если (Ar.IsLoading())
213   Объявляет — int32 NewNum = 0;
214   Операция — Ar << NewNum
215   Вызывает Empty(NewNum)
216   Цикл — for (int32 Index = 0; Index < NewNum; Index++)
218     Вызывает Add(new T)
220   Цикл — for (int32 Index = 0; Index < NewNum; Index++)
222     Вызывает (*this)[Index].Serialize(Ar, Owner, Index)
225 Иначе
228   Объявляет — int32 Num = Array.Num();
229   Операция — Ar << Num
230   Цикл — for (int32 Index = 0; Index < Num; Index++)
232     Вызывает (*this)[Index].Serialize(Ar, Owner, Index)
```

<a id="sym-1208979"></a>

## TIndirectArray::CountBytes

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 242 · function

```
void TIndirectArray::CountBytes(FArchive & Ar) const
```

Передаёт управление Array.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Array.CountBytes(Ar)
```

<a id="sym-1208980"></a>

## TIndirectArray::RemoveAt

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 255 · function

```
void TIndirectArray::RemoveAt(int32 Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<Allocator> ())
```

AST · строки 255–262

```
257 Вызывает check(Index >= 0)
258 Вызывает check(Index < Array.Num())
259 Объявляет — T** Element = GetData() + Index;
260 Операция — delete *Element
261 Вызывает Array.RemoveAt(Index, AllowShrinking)
```

<a id="sym-1208981"></a>

## TIndirectArray::RemoveAt

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 273 · function

```
void TIndirectArray::RemoveAt(int32 Index,int32 Count,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<Allocator> ())
```

AST · строки 273–285

```
275 Вызывает check(Index >= 0)
276 Вызывает check(Index <= Array.Num())
277 Вызывает check(Index + Count <= Array.Num())
278 Объявляет — T** Element = GetData() + Index;
279 Цикл — for (int32 ElementId = Count; ElementId; --ElementId)
281   Операция — delete *Element
282   Операция — ++Element
284 Вызывает Array.RemoveAt(Index, Count, AllowShrinking)
```

<a id="sym-1208982"></a>

## TIndirectArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 298 · function

```
void TIndirectArray::RemoveAtSwap(int32 Index,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<Allocator> ())
```

AST · строки 298–305

```
300 Вызывает check(Index >= 0)
301 Вызывает check(Index < Array.Num())
302 Объявляет — T** Element = GetData() + Index;
303 Операция — delete *Element
304 Вызывает Array.RemoveAtSwap(Index, AllowShrinking)
```

<a id="sym-1208983"></a>

## TIndirectArray::RemoveAtSwap

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 319 · function

```
void TIndirectArray::RemoveAtSwap(int32 Index,int32 Count,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<Allocator> ())
```

AST · строки 319–331

```
321 Вызывает check(Index >= 0)
322 Вызывает check(Index <= Array.Num())
323 Вызывает check(Index + Count <= Array.Num())
324 Объявляет — T** Element = GetData() + Index;
325 Цикл — for (int32 ElementId = Count; ElementId; --ElementId)
327   Операция — delete *Element
328   Операция — ++Element
330 Вызывает Array.RemoveAtSwap(Index, Count, AllowShrinking)
```

<a id="sym-1208984"></a>

## TIndirectArray::Swap

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 341 · function

```
void TIndirectArray::Swap(int32 FirstIndexToSwap,int32 SecondIndexToSwap)
```

Передаёт управление Array.Swap с аргументами FirstIndexToSwap, SecondIndexToSwap. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает Array.Swap(FirstIndexToSwap, SecondIndexToSwap)
```

<a id="sym-1208985"></a>

## TIndirectArray::Empty

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 352 · function

```
void TIndirectArray::Empty(int32 Slack=0)
```

AST · строки 352–356

```
354 Вызывает DestructAndFreeItems()
355 Вызывает Array.Empty(Slack)
```

<a id="sym-1208986"></a>

## TIndirectArray::Add

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 365 · function

```
UE_FORCEINLINE_HINT int32 TIndirectArray::Add(T * Item)
```

Возвращает результат Array.Add с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает Array.Add(Item)
```

<a id="sym-1208987"></a>

## TIndirectArray::Insert

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 376 · function

```
UE_FORCEINLINE_HINT void TIndirectArray::Insert(T * Item,int32 Index)
```

Передаёт управление Array.Insert с аргументами Item, Index. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает Array.Insert(Item, Index)
```

<a id="sym-1208988"></a>

## TIndirectArray::Reserve

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 387 · function

```
UE_FORCEINLINE_HINT void TIndirectArray::Reserve(int32 Number)
```

Передаёт управление Array.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает Array.Reserve(Number)
```

<a id="sym-1208989"></a>

## TIndirectArray::IsValidIndex

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 399 · function

```
UE_FORCEINLINE_HINT bool TIndirectArray::IsValidIndex(int32 Index) const
```

Возвращает результат Array.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает Array.IsValidIndex(Index)
```

<a id="sym-1208990"></a>

## TIndirectArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 409 · function

```
SIZE_T TIndirectArray::GetAllocatedSize() const
```

AST · строки 409–412

```
411 Возвращает Array.Max() * sizeof(T*) + Array.Num() * sizeof(T)
```

<a id="sym-1208991"></a>

## TIndirectArray::CreateIterator

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 423 · function

```
TIterator TIndirectArray::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает TIterator(*this)
```

<a id="sym-1208992"></a>

## TIndirectArray::CreateConstIterator

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 433 · function

```
TConstIterator TIndirectArray::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает TConstIterator(*this)
```

<a id="sym-1208993"></a>

## TIndirectArray::DestructAndFreeItems

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 443 · function

```
void TIndirectArray::DestructAndFreeItems()
```

AST · строки 443–451

```
445 Объявляет — T** Element = GetData();
446 Цикл — for (int32 Index = Array.Num(); Index; --Index)
448   Операция — delete *Element
449   Операция — ++Element
```

<a id="sym-1208994"></a>

## TIndirectArray::begin

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 458 · function

```
UE_FORCEINLINE_HINT TDereferencingIterator<ElementType,typename InternalArrayType::RangedForIteratorType> TIndirectArray::begin()
```

AST · строки 458–458

```
458 Возвращает TDereferencingIterator< ElementType, typename InternalArrayType::RangedForIteratorType >(Array.begin())
```

<a id="sym-1208995"></a>

## TIndirectArray::begin

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 459 · function

```
UE_FORCEINLINE_HINT TDereferencingIterator<const ElementType,typename InternalArrayType::RangedForConstIteratorType> TIndirectArray::begin() const
```

AST · строки 459–459

```
459 Возвращает TDereferencingIterator<const ElementType, typename InternalArrayType::RangedForConstIteratorType>(Array.begin())
```

<a id="sym-1208996"></a>

## TIndirectArray::end

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 460 · function

```
UE_FORCEINLINE_HINT TDereferencingIterator<ElementType,typename InternalArrayType::RangedForIteratorType> TIndirectArray::end()
```

Границы Ctags · строки 460–460

```
460 Возвращает TDereferencingIterator< ElementType, typename InternalArrayType::RangedForIteratorType >(Array.end())
```

<a id="sym-1208997"></a>

## TIndirectArray::end

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 461 · function

```
UE_FORCEINLINE_HINT TDereferencingIterator<const ElementType,typename InternalArrayType::RangedForConstIteratorType> TIndirectArray::end() const
```

Границы Ctags · строки 461–461

```
461 Возвращает TDereferencingIterator<const ElementType, typename InternalArrayType::RangedForConstIteratorType>(Array.end())
```

<a id="sym-1208998"></a>

## operator <<

Source/Runtime/Core/Public/Containers/IndirectArray.h, строка 477 · function

```
FArchive & operator <<(FArchive & Ar,TIndirectArray<T,Allocator> & A)
```

Границы Ctags · строки 477–504

```
479 Вызывает A.CountBytes(Ar)
480 Если (Ar.IsLoading())
483   Объявляет — int32 NewNum;
484   Операция — Ar << NewNum
485   Вызывает A.Empty(NewNum)
486   Цикл — for (int32 Index = 0; Index < NewNum; Index++)
488     Объявляет — T* NewElement = new T;
489     Операция — Ar << *NewElement
490     Вызывает A.Add(NewElement)
493 Иначе
496   Объявляет — int32 Num = A.Num();
497   Операция — Ar << Num
498   Цикл — for (int32 Index = 0; Index < Num; Index++)
500     Операция — Ar << A[Index]
503 Возвращает Ar
```

<a id="sym-1208999"></a>

## TIntrusiveDoubleLinkedListNode::TIntrusiveDoubleLinkedListNode

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 30 · function

```
TIntrusiveDoubleLinkedListNode::TIntrusiveDoubleLinkedListNode()
```

AST · строки 30–33

```
31 Инициализирует — : Next(GetThisElement()) , Prev(GetThisElement())
33 Пустое тело функции.
```

<a id="sym-1209000"></a>

## TIntrusiveDoubleLinkedListNode::Reset

Source/Runtime/Core/Public/Containers/IntrusiveDoubleLinkedList.h, строка 35 · function

```
UE_FORCEINLINE_HINT void TIntrusiveDoubleLinkedListNode::Reset()
```

AST · строки 35–38

```
37 Записывает в Next значение Prev = GetThisElement()
```

