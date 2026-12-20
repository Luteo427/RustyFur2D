# Записи 1210001–1211000

[По модулям](README.md) · [Предыдущий том](symbols-1210.md) · [Следующий том](symbols-1212.md)

<a id="sym-1210001"></a>

## TSortedMap::FindOrAdd

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 311 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::FindOrAdd(KeyType && Key)
```

Границы Ctags · строки 311–311

```
311 Возвращает FindOrAddImpl(MoveTemp(Key))
```

<a id="sym-1210002"></a>

## TSortedMap::FindChecked

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 319 · function

```
ValueType & TSortedMap::FindChecked(KeyInitType Key)
```

Границы Ctags · строки 319–324

```
321 Объявляет — ValueType* Value = Find(Key);
322 Вызывает check(Value != nullptr)
323 Возвращает *Value
```

<a id="sym-1210003"></a>

## TSortedMap::FindChecked

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 326 · function

```
const ValueType & TSortedMap::FindChecked(KeyInitType Key) const
```

Границы Ctags · строки 326–331

```
328 Объявляет — const ValueType* Value = Find(Key);
329 Вызывает check(Value != nullptr)
330 Возвращает *Value
```

<a id="sym-1210004"></a>

## TSortedMap::FindRef

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 339 · function

```
ValueType TSortedMap::FindRef(KeyInitType Key) const
```

AST · строки 339–347

```
341 Если (const ValueType* Value = Find(Key))
343   Возвращает *Value
346 Возвращает ValueType()
```

<a id="sym-1210005"></a>

## TSortedMap::FindRef

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 356 · function

```
ValueType TSortedMap::FindRef(KeyInitType Key,ValueType DefaultValue) const
```

AST · строки 356–364

```
358 Если (const ValueType* Value = Find(Key))
360   Возвращает *Value
363 Возвращает DefaultValue
```

<a id="sym-1210006"></a>

## TSortedMap::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 371 · function

```
ElementType * TSortedMap::FindArbitraryElement()
```

AST · строки 371–376

```
375 Возвращает Pairs.IsEmpty() ? nullptr : &Pairs.Last()
```

<a id="sym-1210007"></a>

## TSortedMap::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 377 · function

```
const ElementType * TSortedMap::FindArbitraryElement() const
```

AST · строки 377–380

```
379 Возвращает const_cast<TSortedMap*>(this)->FindArbitraryElement()
```

<a id="sym-1210008"></a>

## TSortedMap::Contains

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 388 · function

```
bool TSortedMap::Contains(KeyInitType Key) const
```

AST · строки 388–395

```
390 Если (Find(Key))
392   Возвращает true
394 Возвращает false
```

<a id="sym-1210009"></a>

## TSortedMap::GetKeys

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 403 · function

```
int32 TSortedMap::GetKeys(TArray<KeyType,Allocator> & OutKeys) const
```

AST · строки 403–411

```
405 Цикл — for (typename ElementArrayType::TConstIterator PairIt(Pairs); PairIt; ++PairIt)
407   Вызывает OutKeys.Add(PairIt->Key)
410 Возвращает OutKeys.Num()
```

<a id="sym-1210010"></a>

## TSortedMap::GenerateKeyArray

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 416 · function

```
void TSortedMap::GenerateKeyArray(TArray<KeyType,Allocator> & OutArray) const
```

AST · строки 416–423

```
418 Вызывает OutArray.Empty(Pairs.Num())
419 Цикл — for(typename ElementArrayType::TConstIterator PairIt(Pairs);PairIt;++PairIt)
421   Вызывает OutArray.Add(PairIt->Key)
```

<a id="sym-1210011"></a>

## TSortedMap::GenerateValueArray

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 428 · function

```
void TSortedMap::GenerateValueArray(TArray<ValueType,Allocator> & OutArray) const
```

AST · строки 428–435

```
430 Вызывает OutArray.Empty(Pairs.Num())
431 Цикл — for(typename ElementArrayType::TConstIterator PairIt(Pairs);PairIt;++PairIt)
433   Вызывает OutArray.Add(PairIt->Value)
```

<a id="sym-1210012"></a>

## TSortedMap::Dump

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 442 · function

```
void TSortedMap::Dump(FOutputDevice & Ar)
```

Передаёт управление Pairs.Dump с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает Pairs.Dump(Ar)
```

<a id="sym-1210013"></a>

## TSortedMap::RemoveAndCopyValue

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 454 · function

```
bool TSortedMap::RemoveAndCopyValue(KeyInitType Key,ValueType & OutRemovedValue,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ArrayAllocator> ())
```

AST · строки 454–465

```
456 Объявляет — int32 FoundIndex = FindIndex(Key);
457 Если (FoundIndex == INDEX_NONE)
459   Возвращает false
462 Записывает в OutRemovedValue значение MoveTemp(Pairs[FoundIndex].Value)
463 Вызывает Pairs.RemoveAt(FoundIndex, AllowShrinking)
464 Возвращает true
```

<a id="sym-1210014"></a>

## TSortedMap::FindAndRemoveChecked

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 474 · function

```
ValueType TSortedMap::FindAndRemoveChecked(KeyInitType Key,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ArrayAllocator> ())
```

AST · строки 474–482

```
476 Объявляет — int32 FoundIndex = FindIndex(Key);
477 Вызывает check(FoundIndex != INDEX_NONE)
479 Объявляет — ValueType OutRemovedValue = MoveTemp(Pairs[FoundIndex].Value);
480 Вызывает Pairs.RemoveAt(FoundIndex, AllowShrinking)
481 Возвращает OutRemovedValue
```

<a id="sym-1210015"></a>

## TSortedMap::Append

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 490 · function

```
void TSortedMap::Append(TSortedMap<KeyType,ValueType,OtherArrayAllocator,OtherSortPredicate> && OtherMap)
```

AST · строки 490–499

```
492 Вызывает this->Reserve(this->Num() + OtherMap.Num())
493 Перебор — for (auto& Pair : OtherMap)
495   Вызывает this->Add(MoveTemp(Pair.Key), MoveTemp(Pair.Value))
498 Вызывает OtherMap.Reset()
```

<a id="sym-1210016"></a>

## TSortedMap::Append

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 507 · function

```
void TSortedMap::Append(const TSortedMap<KeyType,ValueType,OtherArrayAllocator,OtherSortPredicate> & OtherMap)
```

AST · строки 507–514

```
509 Вызывает this->Reserve(this->Num() + OtherMap.Num())
510 Перебор — for (auto& Pair : OtherMap)
512   Вызывает this->Add(Pair.Key, Pair.Value)
```

<a id="sym-1210017"></a>

## TSortedMap::operator []

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 516 · function

```
UE_FORCEINLINE_HINT ValueType & TSortedMap::operator [](KeyInitType Key)
```

Возвращает результат this->FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 516–519

```
518 Возвращает this->FindChecked(Key)
```

<a id="sym-1210018"></a>

## TSortedMap::operator []

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 520 · function

```
UE_FORCEINLINE_HINT const ValueType & TSortedMap::operator [](KeyInitType Key) const
```

Возвращает результат this->FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 520–523

```
522 Возвращает this->FindChecked(Key)
```

<a id="sym-1210019"></a>

## TSortedMap::GetMaxIndex

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 529 · function

```
UE_FORCEINLINE_HINT int32 TSortedMap::GetMaxIndex() const
```

AST · строки 529–536

```
535 Возвращает Pairs.Num() - 1
```

<a id="sym-1210020"></a>

## TSortedMap::IsValidId

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 543 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::IsValidId(FSetElementId Id) const
```

AST · строки 543–546

```
545 Возвращает Pairs.IsValidIndex(Id.AsInteger())
```

<a id="sym-1210021"></a>

## TSortedMap::Get

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 549 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedMap::Get(FSetElementId Id)
```

Границы Ctags · строки 549–552

```
551 Возвращает Pairs[Id.AsInteger()]
```

<a id="sym-1210022"></a>

## TSortedMap::Get

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 555 · function

```
UE_FORCEINLINE_HINT const ElementType & TSortedMap::Get(FSetElementId Id) const
```

Границы Ctags · строки 555–558

```
557 Возвращает Pairs[Id.AsInteger()]
```

<a id="sym-1210023"></a>

## TSortedMap::FindOrAddImpl

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 565 · function

```
ValueType & TSortedMap::FindOrAddImpl(ArgType && Key)
```

Границы Ctags · строки 565–573

```
567 Если (ValueType* Value = Find(Key))
569   Возвращает *Value
572 Возвращает Add(Forward<ArgType>(Key))
```

<a id="sym-1210024"></a>

## TSortedMap::FindIndex

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 576 · function

```
UE_FORCEINLINE_HINT int32 TSortedMap::FindIndex(KeyInitType Key) const
```

AST · строки 576–579

```
578 Возвращает Algo::BinarySearchBy(Pairs, Key, FKeyForward(), SortPredicate())
```

<a id="sym-1210025"></a>

## TSortedMap::AllocateMemoryForEmplace

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 583 · function

```
ElementType * TSortedMap::AllocateMemoryForEmplace(InitKeyType && InKey)
```

AST · строки 583–604

```
585 Объявляет — int32 InsertIndex = Algo::LowerBoundBy(Pairs, InKey, FKeyForward(), SortPredicate());
586 Вызывает check(InsertIndex >= 0 && InsertIndex <= Pairs.Num())
588 Объявляет — ElementType* DataPtr = nullptr;
590 Если (Pairs.IsValidIndex(InsertIndex) && !SortPredicate()(InKey, Pairs[InsertIndex].Key))
593   Записывает в DataPtr значение Pairs.GetData() + InsertIndex
594   Вызывает DestructItems(DataPtr, 1)
596 Иначе
599   Вызывает Pairs.InsertUninitialized(InsertIndex, 1)
600   Записывает в DataPtr значение Pairs.GetData() + InsertIndex
603 Возвращает DataPtr
```

<a id="sym-1210026"></a>

## TSortedMap::FKeyForward::operator ()

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 609 · function

```
UE_FORCEINLINE_HINT const KeyType & TSortedMap::FKeyForward::operator ()(const ElementType & Pair) const
```

Границы Ctags · строки 609–612

```
611 Возвращает Pair.Key
```

<a id="sym-1210027"></a>

## TSortedMap::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 628 · function

```
UE_FORCEINLINE_HINT TSortedMap::TBaseIterator::TBaseIterator(const PairItType & InElementIt)
```

Границы Ctags · строки 628–631

```
630 Пустое тело функции.
```

<a id="sym-1210028"></a>

## TSortedMap::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 634 · function

```
UE_FORCEINLINE_HINT TBaseIterator & TSortedMap::TBaseIterator::operator ++()
```

Границы Ctags · строки 634–638

```
636 Операция — ++PairIt
637 Возвращает *this
```

<a id="sym-1210029"></a>

## TSortedMap::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 641 · function

```
UE_FORCEINLINE_HINT TSortedMap::TBaseIterator::operator bool() const
```

Границы Ctags · строки 641–644

```
643 Возвращает !!PairIt
```

<a id="sym-1210030"></a>

## TSortedMap::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 646 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда PairIt и правого операнда Rhs.PairIt.

AST · строки 646–649

```
648 Возвращает PairIt == Rhs.PairIt
```

<a id="sym-1210031"></a>

## TSortedMap::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 650 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

Результат определяет оператор != для левого операнда PairIt и правого операнда Rhs.PairIt.

AST · строки 650–653

```
652 Возвращает PairIt != Rhs.PairIt
```

<a id="sym-1210032"></a>

## TSortedMap::TBaseIterator::Key

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 655 · function

```
UE_FORCEINLINE_HINT ItKeyType & TSortedMap::TBaseIterator::Key() const
```

Границы Ctags · строки 655–658

```
657 Возвращает PairIt->Key
```

<a id="sym-1210033"></a>

## TSortedMap::TBaseIterator::Value

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 659 · function

```
UE_FORCEINLINE_HINT ItValueType & TSortedMap::TBaseIterator::Value() const
```

Границы Ctags · строки 659–662

```
661 Возвращает PairIt->Value
```

<a id="sym-1210034"></a>

## TSortedMap::TBaseIterator::GetId

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 664 · function

```
UE_FORCEINLINE_HINT FSetElementId TSortedMap::TBaseIterator::GetId() const
```

AST · строки 664–667

```
666 Возвращает FSetElementId::FromInteger(PairIt.GetIndex())
```

<a id="sym-1210035"></a>

## TSortedMap::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 669 · function

```
UE_FORCEINLINE_HINT PairType & TSortedMap::TBaseIterator::operator *() const
```

Границы Ctags · строки 669–672

```
671 Возвращает *PairIt
```

<a id="sym-1210036"></a>

## TSortedMap::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 673 · function

```
UE_FORCEINLINE_HINT PairType * TSortedMap::TBaseIterator::operator ->() const
```

AST · строки 673–676

```
675 Возвращает &*PairIt
```

<a id="sym-1210037"></a>

## TSortedMap::TBaseReverseIterator::TBaseReverseIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 697 · function

```
UE_FORCEINLINE_HINT TSortedMap::TBaseReverseIterator::TBaseReverseIterator(PairType * InData,SizeType InNum)
```

Границы Ctags · строки 697–700

```
699 Пустое тело функции.
```

<a id="sym-1210038"></a>

## TSortedMap::TBaseReverseIterator::operator ++

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 703 · function

```
TBaseReverseIterator & TSortedMap::TBaseReverseIterator::operator ++()
```

Границы Ctags · строки 703–708

```
705 Вызывает checkf(Index != static_cast<SizeType>(-1), TEXT("Incrementing an invalid iterator is illegal"))
706 Операция — --Index
707 Возвращает *this
```

<a id="sym-1210039"></a>

## TSortedMap::TBaseReverseIterator::operator bool

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 711 · function

```
UE_FORCEINLINE_HINT TSortedMap::TBaseReverseIterator::operator bool() const
```

Границы Ctags · строки 711–714

```
713 Возвращает Index != static_cast<SizeType>(-1)
```

<a id="sym-1210040"></a>

## TSortedMap::TBaseReverseIterator::operator ==

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 716 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::TBaseReverseIterator::operator ==(const TBaseReverseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Rhs.Index.

AST · строки 716–719

```
718 Возвращает Index == Rhs.Index
```

<a id="sym-1210041"></a>

## TSortedMap::TBaseReverseIterator::operator !=

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 720 · function

```
UE_FORCEINLINE_HINT bool TSortedMap::TBaseReverseIterator::operator !=(const TBaseReverseIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 720–723

```
722 Возвращает Index != Rhs.Index
```

<a id="sym-1210042"></a>

## TSortedMap::TBaseReverseIterator::Key

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 725 · function

```
UE_FORCEINLINE_HINT ItKeyType & TSortedMap::TBaseReverseIterator::Key() const
```

Границы Ctags · строки 725–728

```
727 Возвращает Data[Index].Key
```

<a id="sym-1210043"></a>

## TSortedMap::TBaseReverseIterator::Value

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 729 · function

```
UE_FORCEINLINE_HINT ItValueType & TSortedMap::TBaseReverseIterator::Value() const
```

Границы Ctags · строки 729–732

```
731 Возвращает Data[Index].Value
```

<a id="sym-1210044"></a>

## TSortedMap::TBaseReverseIterator::GetId

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 734 · function

```
UE_FORCEINLINE_HINT FSetElementId TSortedMap::TBaseReverseIterator::GetId() const
```

Возвращает результат FSetElementId::FromInteger с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает FSetElementId::FromInteger(Index)
```

<a id="sym-1210045"></a>

## TSortedMap::TBaseReverseIterator::operator *

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 739 · function

```
UE_FORCEINLINE_HINT PairType & TSortedMap::TBaseReverseIterator::operator *() const
```

Возвращает результат индексирования Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 739–742

```
741 Возвращает Data[Index]
```

<a id="sym-1210046"></a>

## TSortedMap::TBaseReverseIterator::operator ->

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 743 · function

```
UE_FORCEINLINE_HINT PairType * TSortedMap::TBaseReverseIterator::operator ->() const
```

AST · строки 743–746

```
745 Возвращает &Data[Index]
```

<a id="sym-1210047"></a>

## TSortedMap::TIterator::TIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 763 · function

```
UE_FORCEINLINE_HINT TSortedMap::TIterator::TIterator(TSortedMap & InMap)
```

Границы Ctags · строки 763–766

```
765 Пустое тело функции.
```

<a id="sym-1210048"></a>

## TSortedMap::TIterator::TIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 768 · function

```
UE_FORCEINLINE_HINT TSortedMap::TIterator::TIterator(const typename TBaseIterator<false>::PairItType & InPairIt)
```

Границы Ctags · строки 768–771

```
770 Пустое тело функции.
```

<a id="sym-1210049"></a>

## TSortedMap::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 774 · function

```
UE_FORCEINLINE_HINT void TSortedMap::TIterator::RemoveCurrent()
```

AST · строки 774–777

```
776 Вызывает TBaseIterator<false>::PairIt.RemoveCurrent()
```

<a id="sym-1210050"></a>

## TSortedMap::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 784 · function

```
UE_FORCEINLINE_HINT TSortedMap::TConstIterator::TConstIterator(const TSortedMap & InMap)
```

Границы Ctags · строки 784–787

```
786 Пустое тело функции.
```

<a id="sym-1210051"></a>

## TSortedMap::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 789 · function

```
UE_FORCEINLINE_HINT TSortedMap::TConstIterator::TConstIterator(const typename TBaseIterator<true>::PairItType & InPairIt)
```

Границы Ctags · строки 789–792

```
791 Пустое тело функции.
```

<a id="sym-1210052"></a>

## TSortedMap::TReverseIterator::TReverseIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 799 · function

```
UE_FORCEINLINE_HINT TSortedMap::TReverseIterator::TReverseIterator(TSortedMap & InMap)
```

Границы Ctags · строки 799–802

```
801 Пустое тело функции.
```

<a id="sym-1210053"></a>

## TSortedMap::TConstReverseIterator::TConstReverseIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 811 · function

```
UE_FORCEINLINE_HINT TSortedMap::TConstReverseIterator::TConstReverseIterator(const TSortedMap & InMap)
```

Границы Ctags · строки 811–814

```
813 Пустое тело функции.
```

<a id="sym-1210054"></a>

## TSortedMap::TConstKeyIterator::TConstKeyIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 825 · function

```
TSortedMap::TConstKeyIterator::TConstKeyIterator(const TSortedMap & InMap,KeyInitType InKey)
```

AST · строки 825–838

```
826 Инициализирует — : Super(InMap.Pairs.CreateConstIterator())
828 Объявляет — int32 NewIndex = InMap.FindIndex(InKey);
830 Если (NewIndex != INDEX_NONE)
832   Обновляет Super::PairIt операцией += с NewIndex
834 Иначе
836   Вызывает Super::PairIt.SetToEnd()
```

<a id="sym-1210055"></a>

## TSortedMap::TConstKeyIterator::operator ++

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 840 · function

```
TConstKeyIterator & TSortedMap::TConstKeyIterator::operator ++()
```

Границы Ctags · строки 840–844

```
842 Вызывает Super::PairIt.SetToEnd()
843 Возвращает *this
```

<a id="sym-1210056"></a>

## TSortedMap::TKeyIterator::TKeyIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 853 · function

```
TSortedMap::TKeyIterator::TKeyIterator(TSortedMap & InMap,KeyInitType InKey)
```

AST · строки 853–866

```
854 Инициализирует — : Super(InMap.Pairs.CreateIterator())
856 Объявляет — int32 NewIndex = InMap.FindIndex(InKey);
858 Если (NewIndex != INDEX_NONE)
860   Обновляет Super::PairIt операцией += с NewIndex
862 Иначе
864   Вызывает Super::PairIt.SetToEnd()
```

<a id="sym-1210057"></a>

## TSortedMap::TKeyIterator::operator ++

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 868 · function

```
TKeyIterator & TSortedMap::TKeyIterator::operator ++()
```

Границы Ctags · строки 868–872

```
870 Вызывает Super::PairIt.SetToEnd()
871 Возвращает *this
```

<a id="sym-1210058"></a>

## TSortedMap::TKeyIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 875 · function

```
void TSortedMap::TKeyIterator::RemoveCurrent()
```

AST · строки 875–879

```
877 Вызывает Super::PairIt.RemoveCurrent()
878 Вызывает Super::PairIt.SetToEnd()
```

<a id="sym-1210059"></a>

## TSortedMap::CreateIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 883 · function

```
UE_FORCEINLINE_HINT TIterator TSortedMap::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает TIterator(*this)
```

<a id="sym-1210060"></a>

## TSortedMap::CreateConstIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 889 · function

```
UE_FORCEINLINE_HINT TConstIterator TSortedMap::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает TConstIterator(*this)
```

<a id="sym-1210061"></a>

## TSortedMap::CreateKeyIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 895 · function

```
UE_FORCEINLINE_HINT TKeyIterator TSortedMap::CreateKeyIterator(KeyInitType InKey)
```

Возвращает результат TKeyIterator с аргументами *this, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–898

```
897 Возвращает TKeyIterator(*this, InKey)
```

<a id="sym-1210062"></a>

## TSortedMap::CreateConstKeyIterator

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 901 · function

```
UE_FORCEINLINE_HINT TConstKeyIterator TSortedMap::CreateConstKeyIterator(KeyInitType InKey) const
```

Возвращает результат TConstKeyIterator с аргументами *this, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает TConstKeyIterator(*this, InKey)
```

<a id="sym-1210063"></a>

## TSortedMap::begin

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 915 · function

```
UE_FORCEINLINE_HINT RangedForIteratorType TSortedMap::begin()
```

Возвращает результат Pairs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–915

```
915 Возвращает Pairs.begin()
```

<a id="sym-1210064"></a>

## TSortedMap::begin

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 916 · function

```
UE_FORCEINLINE_HINT RangedForConstIteratorType TSortedMap::begin() const
```

Возвращает результат Pairs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–916

```
916 Возвращает Pairs.begin()
```

<a id="sym-1210065"></a>

## TSortedMap::end

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 917 · function

```
UE_FORCEINLINE_HINT RangedForIteratorType TSortedMap::end()
```

Возвращает результат Pairs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–917

```
917 Возвращает Pairs.end()
```

<a id="sym-1210066"></a>

## TSortedMap::end

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 918 · function

```
UE_FORCEINLINE_HINT RangedForConstIteratorType TSortedMap::end() const
```

Возвращает результат Pairs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–918

```
918 Возвращает Pairs.end()
```

<a id="sym-1210067"></a>

## TSortedMapPrivateFriend::Serialize

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 928 · function

```
void TSortedMapPrivateFriend::Serialize(FArchive & Ar,TSortedMap<KeyType,ValueType,ArrayAllocator,SortPredicate> & Map)
```

AST с фрагментами · строки 928–937

```
930 Операция — Ar << Map.Pairs
932 Если (Ar.IsLoading())
935   Вызывает Algo::SortBy(Map.Pairs, typename TSortedMap<KeyType, ValueType, ArrayAllocator, SortPredicate>::FKeyForward(), SortPredicate())
```

<a id="sym-1210068"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SortedMap.h, строка 942 · function

```
FArchive & operator <<(FArchive & Ar,TSortedMap<KeyType,ValueType,ArrayAllocator,SortPredicate> & Map)
```

Границы Ctags · строки 942–946

```
944 Вызывает TSortedMapPrivateFriend::Serialize(Ar, Map)
945 Возвращает Ar
```

<a id="sym-1210069"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 13 · prototype

```
FArchive & operator <<(FArchive & Ar,TSortedSet<ElementType,ArrayAllocator,SortPredicate> & Set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1210070"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 35 · prototype

```
TSortedSet::TSortedSet()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210071"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 36 · prototype

```
TSortedSet::TSortedSet(TSortedSet &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210072"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 37 · prototype

```
TSortedSet::TSortedSet(const TSortedSet &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210073"></a>

## TSortedSet::operator =

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 38 · prototype

```
TSortedSet & TSortedSet::operator =(TSortedSet &&)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210074"></a>

## TSortedSet::operator =

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 39 · prototype

```
TSortedSet & TSortedSet::operator =(const TSortedSet &)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210075"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 43 · function

```
TSortedSet::TSortedSet(TSortedSet<InElementType,OtherArrayAllocator,SortPredicate> && Other)
```

AST · строки 43–46

```
44 Инициализирует — : Elements(MoveTemp(Other.Elements))
45 Пустое тело функции.
```

<a id="sym-1210076"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 50 · function

```
TSortedSet::TSortedSet(const TSortedSet<InElementType,OtherArrayAllocator,SortPredicate> & Other)
```

AST · строки 50–53

```
51 Инициализирует — : Elements(Other.Elements)
52 Пустое тело функции.
```

<a id="sym-1210077"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 56 · function

```
TSortedSet::TSortedSet(std::initializer_list<ElementType> InitList)
```

AST · строки 56–60

```
58 Вызывает this->Reserve((int32)InitList.size())
59 Вызывает this->Append(InitList)
```

<a id="sym-1210078"></a>

## TSortedSet::TSortedSet

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 68 · function

```
TSortedSet::TSortedSet(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 68–71

```
69 Инициализирует — : Elements(Tag)
70 Пустое тело функции.
```

<a id="sym-1210079"></a>

## TSortedSet::operator ==

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 72 · function

```
bool TSortedSet::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Elements и правого операнда Tag.

AST · строки 72–75

```
74 Возвращает Elements == Tag
```

<a id="sym-1210080"></a>

## TSortedSet::operator =

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 82 · function

```
TSortedSet & TSortedSet::operator =(TSortedSet<ElementType,OtherArrayAllocator,SortPredicate> && Other)
```

Границы Ctags · строки 82–86

```
84 Записывает в Elements значение MoveTemp(Other.Elements)
85 Возвращает *this
```

<a id="sym-1210081"></a>

## TSortedSet::operator =

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 90 · function

```
TSortedSet & TSortedSet::operator =(const TSortedSet<ElementType,OtherArrayAllocator,SortPredicate> & Other)
```

Границы Ctags · строки 90–94

```
92 Записывает в Elements значение Other.Elements
93 Возвращает *this
```

<a id="sym-1210082"></a>

## TSortedSet::operator =

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 97 · function

```
TSortedSet & TSortedSet::operator =(std::initializer_list<ElementType> InitList)
```

Границы Ctags · строки 97–102

```
99 Вызывает this->Empty((int32)InitList.size())
100 Вызывает this->Append(InitList)
101 Возвращает *this
```

<a id="sym-1210083"></a>

## TSortedSet::operator ==

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 105 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::operator ==(const TSortedSet & Other) const
```

Результат определяет оператор == для левого операнда Elements и правого операнда Other.Elements.

AST · строки 105–108

```
107 Возвращает Elements == Other.Elements
```

<a id="sym-1210084"></a>

## TSortedSet::operator !=

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 111 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::operator !=(const TSortedSet & Other) const
```

Результат определяет оператор != для левого операнда Elements и правого операнда Other.Elements.

AST · строки 111–114

```
113 Возвращает Elements != Other.Elements
```

<a id="sym-1210085"></a>

## TSortedSet::Empty

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 121 · function

```
UE_FORCEINLINE_HINT void TSortedSet::Empty(int32 ExpectedNumElements=0)
```

Передаёт управление Elements.Empty с аргументами ExpectedNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Elements.Empty(ExpectedNumElements)
```

<a id="sym-1210086"></a>

## TSortedSet::Reset

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 127 · function

```
UE_FORCEINLINE_HINT void TSortedSet::Reset()
```

Передаёт управление Elements.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Elements.Reset()
```

<a id="sym-1210087"></a>

## TSortedSet::Shrink

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 133 · function

```
UE_FORCEINLINE_HINT void TSortedSet::Shrink()
```

Передаёт управление Elements.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Elements.Shrink()
```

<a id="sym-1210088"></a>

## TSortedSet::Reserve

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 139 · function

```
UE_FORCEINLINE_HINT void TSortedSet::Reserve(int32 Number)
```

Передаёт управление Elements.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Elements.Reserve(Number)
```

<a id="sym-1210089"></a>

## TSortedSet::IsEmpty

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 150 · function

```
bool TSortedSet::IsEmpty() const
```

Возвращает результат Elements.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Elements.IsEmpty()
```

<a id="sym-1210090"></a>

## TSortedSet::Num

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 156 · function

```
UE_FORCEINLINE_HINT int32 TSortedSet::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает Elements.Num()
```

<a id="sym-1210091"></a>

## TSortedSet::Max

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 162 · function

```
UE_FORCEINLINE_HINT int32 TSortedSet::Max() const
```

Возвращает результат Elements.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Elements.Max()
```

<a id="sym-1210092"></a>

## TSortedSet::GetMaxIndex

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 168 · function

```
UE_FORCEINLINE_HINT int32 TSortedSet::GetMaxIndex() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Elements.Num()
```

<a id="sym-1210093"></a>

## TSortedSet::GetAllocatedSize

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 179 · function

```
UE_FORCEINLINE_HINT SIZE_T TSortedSet::GetAllocatedSize() const
```

Возвращает результат Elements.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Elements.GetAllocatedSize()
```

<a id="sym-1210094"></a>

## TSortedSet::CountBytes

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 185 · function

```
UE_FORCEINLINE_HINT void TSortedSet::CountBytes(FArchive & Ar) const
```

Передаёт управление Elements.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Elements.CountBytes(Ar)
```

<a id="sym-1210095"></a>

## TSortedSet::Add

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 197 · function

```
UE_FORCEINLINE_HINT FSetElementId TSortedSet::Add(const ElementType & InValue,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат Emplace с аргументами InValue, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Emplace(InValue, bIsAlreadyInSetPtr)
```

<a id="sym-1210096"></a>

## TSortedSet::Add

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 201 · function

```
UE_FORCEINLINE_HINT FSetElementId TSortedSet::Add(ElementType && InValue,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 201–204

```
203 Возвращает Emplace(MoveTemp(InValue), bIsAlreadyInSetPtr)
```

<a id="sym-1210097"></a>

## TSortedSet::Emplace

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 214 · function

```
FSetElementId TSortedSet::Emplace(InitArgType && InInitArg,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 214–221

```
216 Объявляет — ElementType* DataPtr = AllocateMemoryForEmplace(InInitArg, bIsAlreadyInSetPtr);
218 Операция — ::new((void*)DataPtr) ElementType(Forward<InitArgType>(InInitArg))
220 Возвращает FSetElementId::FromInteger((int32)(DataPtr - Elements.GetData()))
```

<a id="sym-1210098"></a>

## TSortedSet::Remove

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 229 · function

```
UE_FORCEINLINE_HINT int32 TSortedSet::Remove(KeyInitType InKey,EAllowShrinking AllowShrinking=UE::Core::Private::AllowShrinkingByDefault<ArrayAllocator> ())
```

AST · строки 229–239

```
231 Объявляет — int32 RemoveIndex = FindIndex(InKey);
232 Если (RemoveIndex == INDEX_NONE)
234   Возвращает 0
237 Вызывает Elements.RemoveAt(RemoveIndex, AllowShrinking)
238 Возвращает 1
```

<a id="sym-1210099"></a>

## TSortedSet::Find

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 247 · function

```
UE_FORCEINLINE_HINT ElementType * TSortedSet::Find(KeyInitType Key)
```

Границы Ctags · строки 247–256

```
249 Объявляет — int32 FoundIndex = FindIndex(Key);
250 Если (FoundIndex != INDEX_NONE)
252   Возвращает &Elements[FoundIndex]
255 Возвращает nullptr
```

<a id="sym-1210100"></a>

## TSortedSet::Find

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 257 · function

```
UE_FORCEINLINE_HINT const ElementType * TSortedSet::Find(KeyInitType Key) const
```

AST · строки 257–260

```
259 Возвращает const_cast<TSortedSet*>(this)->Find(Key)
```

<a id="sym-1210101"></a>

## TSortedSet::FindOrAdd

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 269 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedSet::FindOrAdd(const ElementType & InValue,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат FindOrAddImpl с аргументами InValue, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает FindOrAddImpl(InValue, bIsAlreadyInSetPtr)
```

<a id="sym-1210102"></a>

## TSortedSet::FindOrAdd

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 273 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedSet::FindOrAdd(ElementType && InValue,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 273–276

```
275 Возвращает FindOrAddImpl(MoveTemp(InValue), bIsAlreadyInSetPtr)
```

<a id="sym-1210103"></a>

## TSortedSet::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 283 · function

```
ElementType * TSortedSet::FindArbitraryElement()
```

AST · строки 283–288

```
287 Возвращает Elements.IsEmpty() ? nullptr : &Elements.Last()
```

<a id="sym-1210104"></a>

## TSortedSet::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 289 · function

```
const ElementType * TSortedSet::FindArbitraryElement() const
```

AST · строки 289–292

```
291 Возвращает const_cast<TSortedSet*>(this)->FindArbitraryElement()
```

<a id="sym-1210105"></a>

## TSortedSet::Contains

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 300 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::Contains(KeyInitType Key) const
```

AST · строки 300–303

```
302 Возвращает FindIndex(Key) != INDEX_NONE
```

<a id="sym-1210106"></a>

## TSortedSet::Array

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 308 · function

```
TArray<ElementType> TSortedSet::Array() const
```

AST · строки 308–311

```
310 Возвращает TArray<ElementType>(Elements)
```

<a id="sym-1210107"></a>

## TSortedSet::Array

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 312 · function

```
TArray<ElementType> TSortedSet::Array()
```

AST · строки 312–315

```
314 Возвращает TArray<ElementType>(MoveTemp(Elements))
```

<a id="sym-1210108"></a>

## TSortedSet::Dump

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 322 · function

```
void TSortedSet::Dump(FOutputDevice & Ar)
```

AST · строки 322–325

```
324 Вызывает Ar.Logf(TEXT("TSortedSet: %i elements"), Elements.Num())
```

<a id="sym-1210109"></a>

## TSortedSet::AppendImpl

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 329 · function

```
void TSortedSet::AppendImpl(std::conditional_t<bMove,ElementType,const ElementType> * Ptr,int32 Count)
```

AST · строки 329–435

```
335 Если (Count == 0)
337   Завершает вызов без значения
341 Вызывает Elements.Reserve(Elements.Num() + Count)
344 Объявляет — TArrayView<ElementType> SortedView = Elements;
346 Цикл — for (;;)
349   Объявляет — int32 InsertIndex = 0;
350   Если (!SortedView.IsEmpty())
353     Если (SortPredicate()(SortedView.Last(), *Ptr))
355       Записывает в InsertIndex значение SortedView.Num()
357     Иначе
359       Записывает в InsertIndex значение Algo::LowerBound(SortedView, *Ptr, SortPredicate())
364   Если (InsertIndex < SortedView.Num() && !SortPredicate()(*Ptr, Elements[InsertIndex]))
367     Объявляет — ElementType* OldElement = Elements.GetData() + InsertIndex;
368     Вызывает DestructItem(OldElement)
369     Если (bMove)
371       Операция — ::new ((void*)OldElement) ElementType(MoveTemp(*Ptr))
373     Иначе
375       Операция — ::new ((void*)OldElement) ElementType(*Ptr)
378   Иначе
381     Объявляет — ElementType* ExistingElement = nullptr;
382     Объявляет — int32 NumUnsortedElements = Elements.Num() - SortedView.Num();
383     Если (NumUnsortedElements > 0)
385       Записывает в ExistingElement значение MakeArrayView(Elements.GetData() + SortedView.Num(), NumUnsortedElements).FindByPredicate([Ptr](const ElementType& Val) { return !SortPredicate()(*Ptr, Val) && !SortPredicate()(Val, *Ptr); })
388     Если (ExistingElement)
391       Вызывает DestructItem(ExistingElement)
392       Если (bMove)
394         Операция — ::new ((void*)ExistingElement) ElementType(MoveTemp(*Ptr))
396       Иначе
398         Операция — ::new ((void*)ExistingElement) ElementType(*Ptr)
401     Иначе
404       Если (bMove)
406         Вызывает Elements.Add(MoveTemp(*Ptr))
408       Иначе
410         Вызывает Elements.Add(*Ptr)
415       Если (InsertIndex == SortedView.Num() && Elements.Num() == SortedView.Num() + 1)
417         Записывает в SortedView значение Elements
422   Операция — --Count
423   Если (Count == 0)
426     Если (SortedView.Num() != Elements.Num())
428       Вызывает Algo::Sort(Elements, SortPredicate())
430     Завершает вызов без значения
433   Операция — ++Ptr
```

<a id="sym-1210110"></a>

## TSortedSet::AppendImpl::__anon910a4f360102

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 385 · function

```
TSortedSet::AppendImpl::__anon910a4f360102(const ElementType& Val)
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [Ptr]
385 Возвращает !SortPredicate()(*Ptr, Val) && !SortPredicate()(Val, *Ptr)
```

<a id="sym-1210111"></a>

## TSortedSet::Append

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 445 · function

```
void TSortedSet::Append(TSortedSet<ElementType,OtherArrayAllocator,OtherSortPredicate> && Other)
```

AST · строки 445–449

```
447 Операция — this->AppendImpl<true>(Other.Elements.GetData(), Other.Elements.Num())
448 Вызывает Other.Reset()
```

<a id="sym-1210112"></a>

## TSortedSet::Append

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 451 · function

```
void TSortedSet::Append(const TSortedSet<ElementType,OtherArrayAllocator,OtherSortPredicate> & Other)
```

AST · строки 451–454

```
453 Операция — this->AppendImpl<false>(Other.Elements.GetData(), Other.Elements.Num())
```

<a id="sym-1210113"></a>

## TSortedSet::Append

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 456 · function

```
void TSortedSet::Append(TArray<ElementType,OtherArrayAllocator> && Other)
```

AST · строки 456–460

```
458 Операция — this->AppendImpl<true>(Other.GetData(), Other.Num())
459 Вызывает Other.Reset()
```

<a id="sym-1210114"></a>

## TSortedSet::Append

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 461 · function

```
void TSortedSet::Append(TArrayView<const ElementType> Other)
```

AST · строки 461–464

```
463 Операция — this->AppendImpl<false>(Other.GetData(), Other.Num())
```

<a id="sym-1210115"></a>

## TSortedSet::Append

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 466 · function

```
void TSortedSet::Append(std::initializer_list<ElementType> Other)
```

AST · строки 466–469

```
468 Операция — this->AppendImpl<false>(Other.GetData(), (int32)Other.Num())
```

<a id="sym-1210116"></a>

## TSortedSet::IsValidId

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 476 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::IsValidId(FSetElementId Id) const
```

AST · строки 476–479

```
478 Возвращает Elements.IsValidIndex(Id.AsInteger())
```

<a id="sym-1210117"></a>

## TSortedSet::operator []

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 481 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedSet::operator [](FSetElementId Id)
```

Границы Ctags · строки 481–484

```
483 Возвращает Elements[Id.AsInteger()]
```

<a id="sym-1210118"></a>

## TSortedSet::operator []

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 485 · function

```
UE_FORCEINLINE_HINT const ElementType & TSortedSet::operator [](FSetElementId Id) const
```

Границы Ctags · строки 485–488

```
487 Возвращает (*const_cast<TSortedSet*>(this))[Id]
```

<a id="sym-1210119"></a>

## TSortedSet::Get

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 489 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedSet::Get(FSetElementId Id)
```

Границы Ctags · строки 489–492

```
491 Возвращает (*this)[Id]
```

<a id="sym-1210120"></a>

## TSortedSet::Get

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 493 · function

```
UE_FORCEINLINE_HINT const ElementType & TSortedSet::Get(FSetElementId Id) const
```

Границы Ctags · строки 493–496

```
495 Возвращает (*this)[Id]
```

<a id="sym-1210121"></a>

## TSortedSet::FindOrAddImpl

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 503 · function

```
UE_FORCEINLINE_HINT ElementType & TSortedSet::FindOrAddImpl(InitArgType && InInitArg,bool * bIsAlreadyInSetPtr)
```

Границы Ctags · строки 503–522

```
505 Объявляет — int32 InsertIndex = Algo::LowerBound(Elements, InInitArg, SortPredicate());
508 Объявляет — bool bAlreadyExists = InsertIndex < Elements.Num() && !SortPredicate()(InInitArg, Elements[InsertIndex]);
510 Объявляет — ElementType* DataPtr = nullptr;
511 Если (!bAlreadyExists)
513   Вызывает Elements.EmplaceAt(InsertIndex, Forward<InitArgType>(InInitArg))
516 Если (bIsAlreadyInSetPtr)
518   Записывает в *bIsAlreadyInSetPtr значение bAlreadyExists
521 Возвращает *(Elements.GetData() + InsertIndex)
```

<a id="sym-1210122"></a>

## TSortedSet::FindIndex

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 525 · function

```
UE_FORCEINLINE_HINT int32 TSortedSet::FindIndex(KeyInitType Key) const
```

AST · строки 525–528

```
527 Возвращает Algo::BinarySearch(Elements, Key, SortPredicate())
```

<a id="sym-1210123"></a>

## TSortedSet::AllocateMemoryForEmplace

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 532 · function

```
UE_FORCEINLINE_HINT ElementType * TSortedSet::AllocateMemoryForEmplace(InitArgType && InInitArg,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 532–559

```
534 Объявляет — int32 InsertIndex = Algo::LowerBound(Elements, InInitArg, SortPredicate());
537 Объявляет — bool bAlreadyExists = InsertIndex < Elements.Num() && !SortPredicate()(InInitArg, Elements[InsertIndex]);
539 Объявляет — ElementType* DataPtr = nullptr;
540 Если (bAlreadyExists)
543   Записывает в DataPtr значение Elements.GetData() + InsertIndex
544   Вызывает DestructItem(DataPtr)
546 Иначе
549   Вызывает Elements.InsertUninitialized(InsertIndex)
550   Записывает в DataPtr значение Elements.GetData() + InsertIndex
553 Если (bIsAlreadyInSetPtr)
555   Записывает в *bIsAlreadyInSetPtr значение bAlreadyExists
558 Возвращает DataPtr
```

<a id="sym-1210124"></a>

## TSortedSet::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 570 · function

```
UE_FORCEINLINE_HINT TSortedSet::TBaseIterator::TBaseIterator(const ArrayIteratorType & InArrayIt)
```

Границы Ctags · строки 570–573

```
572 Пустое тело функции.
```

<a id="sym-1210125"></a>

## TSortedSet::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 576 · function

```
UE_FORCEINLINE_HINT TBaseIterator & TSortedSet::TBaseIterator::operator ++()
```

Границы Ctags · строки 576–580

```
578 Операция — ++ArrayIt
579 Возвращает *this
```

<a id="sym-1210126"></a>

## TSortedSet::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 583 · function

```
UE_FORCEINLINE_HINT TSortedSet::TBaseIterator::operator bool() const
```

Границы Ctags · строки 583–586

```
585 Возвращает !!ArrayIt
```

<a id="sym-1210127"></a>

## TSortedSet::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 588 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда ArrayIt и правого операнда Rhs.ArrayIt.

AST · строки 588–591

```
590 Возвращает ArrayIt == Rhs.ArrayIt
```

<a id="sym-1210128"></a>

## TSortedSet::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 592 · function

```
UE_FORCEINLINE_HINT bool TSortedSet::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

AST · строки 592–595

```
594 Возвращает !(*this == Rhs)
```

<a id="sym-1210129"></a>

## TSortedSet::TBaseIterator::GetId

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 597 · function

```
UE_FORCEINLINE_HINT FSetElementId TSortedSet::TBaseIterator::GetId() const
```

AST · строки 597–600

```
599 Возвращает FSetElementId::FromInteger(ArrayIt.GetIndex())
```

<a id="sym-1210130"></a>

## TSortedSet::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 602 · function

```
UE_FORCEINLINE_HINT ItElementType & TSortedSet::TBaseIterator::operator *() const
```

Границы Ctags · строки 602–605

```
604 Возвращает *ArrayIt
```

<a id="sym-1210131"></a>

## TSortedSet::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 606 · function

```
UE_FORCEINLINE_HINT ItElementType * TSortedSet::TBaseIterator::operator ->() const
```

AST · строки 606–609

```
608 Возвращает &*ArrayIt
```

<a id="sym-1210132"></a>

## TSortedSet::TIterator::TIterator

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 623 · function

```
UE_FORCEINLINE_HINT TSortedSet::TIterator::TIterator(TSortedSet & InSet)
```

Границы Ctags · строки 623–626

```
625 Пустое тело функции.
```

<a id="sym-1210133"></a>

## TSortedSet::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 629 · function

```
UE_FORCEINLINE_HINT void TSortedSet::TIterator::RemoveCurrent()
```

AST · строки 629–632

```
631 Вызывает TBaseIterator<false>::ArrayIt.RemoveCurrent()
```

<a id="sym-1210134"></a>

## TSortedSet::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 639 · function

```
UE_FORCEINLINE_HINT TSortedSet::TConstIterator::TConstIterator(const TSortedSet & InSet)
```

Границы Ctags · строки 639–642

```
641 Пустое тело функции.
```

<a id="sym-1210135"></a>

## TSortedSet::CreateIterator

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 646 · function

```
UE_FORCEINLINE_HINT TIterator TSortedSet::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает TIterator(*this)
```

<a id="sym-1210136"></a>

## TSortedSet::CreateConstIterator

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 652 · function

```
UE_FORCEINLINE_HINT TConstIterator TSortedSet::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает TConstIterator(*this)
```

<a id="sym-1210137"></a>

## TSortedSet::begin

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 662 · function

```
UE_FORCEINLINE_HINT auto TSortedSet::begin()
```

Возвращает результат Elements.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает Elements.begin()
```

<a id="sym-1210138"></a>

## TSortedSet::begin

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 666 · function

```
UE_FORCEINLINE_HINT auto TSortedSet::begin() const
```

Возвращает результат Elements.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает Elements.begin()
```

<a id="sym-1210139"></a>

## TSortedSet::end

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 670 · function

```
UE_FORCEINLINE_HINT auto TSortedSet::end()
```

Возвращает результат Elements.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает Elements.end()
```

<a id="sym-1210140"></a>

## TSortedSet::end

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 674 · function

```
UE_FORCEINLINE_HINT auto TSortedSet::end() const
```

Возвращает результат Elements.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает Elements.end()
```

<a id="sym-1210141"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SortedSet.h, строка 683 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,TSortedSet<ElementType,ArrayAllocator,SortPredicate> & Set)
```

Границы Ctags · строки 683–694

```
685 Операция — Ar << Set.Elements
687 Если (Ar.IsLoading())
690   Вызывает Algo::Sort(Set.Elements, SortPredicate())
693 Возвращает Ar
```

<a id="sym-1210142"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 40 · prototype

```
void * operator new(size_t Size,TSparseArray<T,Allocator> & Array)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210247)

<a id="sym-1210143"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 41 · prototype

```
void * operator new(size_t Size,TSparseArray<T,Allocator> & Array,int32 Index)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210248)

<a id="sym-1210144"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 42 · prototype

```
void * operator new(size_t Size,const FSparseArrayAllocationInfo & Allocation)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210271)

<a id="sym-1210145"></a>

## DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 61 · prototype

```
DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT(template<typename ElementType>,TSparseArrayElementOrFreeListLink<ElementType>)
```

[Одноимённые определения макроса](macros.md#macro-370)

<a id="sym-1210146"></a>

## TSparseArrayBase::TSparseArrayBase

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 67 · function

```
TSparseArrayBase::TSparseArrayBase(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 67–70

```
68 Инициализирует — : Data(Tag)
69 Пустое тело функции.
```

<a id="sym-1210147"></a>

## TSparseArrayBase::TSparseArrayBase

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 73 · function

```
TSparseArrayBase::TSparseArrayBase()
```

AST · строки 73–77

```
74 Инициализирует — : FirstFreeIndex(-1) , NumFreeIndices(0)
76 Пустое тело функции.
```

<a id="sym-1210148"></a>

## TSparseArrayBase::TSparseArrayBase

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 80 · function

```
TSparseArrayBase::TSparseArrayBase(EConstEval)
```

AST · строки 80–86

```
81 Инициализирует — : Data(ConstEval) , AllocationFlags(ConstEval) , FirstFreeIndex(-1) , NumFreeIndices(0)
85 Пустое тело функции.
```

<a id="sym-1210149"></a>

## TSparseArrayBase::TSparseArrayBase

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 89 · function

```
TSparseArrayBase::TSparseArrayBase(const TSparseArrayBase & InCopy)
```

AST · строки 89–93

```
90 Инициализирует — : FirstFreeIndex(-1) , NumFreeIndices(0)
92 Пустое тело функции.
```

<a id="sym-1210150"></a>

## TSparseArrayBase::AllocateIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 96 · function

```
FSparseArrayAllocationInfo TSparseArrayBase::AllocateIndex(int32 Index)
```

AST · строки 96–111

```
98 Вызывает check(Index >= 0)
99 Вызывает check(Index < GetMaxIndex())
100 Вызывает check(!AllocationFlags[Index])
103 Записывает в AllocationFlags[Index] значение true
106 Объявляет — FSparseArrayAllocationInfo Result;
107 Записывает в Result.Index значение Index
108 Записывает в Result.Pointer значение &((FElementOrFreeListLink*)Data.GetData())[Result.Index].ElementData
110 Возвращает Result
```

<a id="sym-1210151"></a>

## TSparseArrayBase::AddUninitialized

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 117 · function

```
FSparseArrayAllocationInfo TSparseArrayBase::AddUninitialized()
```

AST · строки 117–141

```
119 Объявляет — int32 Index;
120 Если (NumFreeIndices)
122   Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
125   Записывает в Index значение FirstFreeIndex
126   Записывает в FirstFreeIndex значение DataPtr[FirstFreeIndex].NextFreeIndex
127   Операция — --NumFreeIndices
128   Если (NumFreeIndices)
130     Записывает в DataPtr[FirstFreeIndex].PrevFreeIndex значение -1
133 Иначе
136   Записывает в Index значение Data.AddUninitialized(1)
137   Вызывает AllocationFlags.Add(false)
140 Возвращает AllocateIndex(Index)
```

<a id="sym-1210152"></a>

## TSparseArrayBase::AddUninitializedAtLowestFreeIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 143 · function

```
FSparseArrayAllocationInfo TSparseArrayBase::AddUninitializedAtLowestFreeIndex(int32 & LowestFreeIndexSearchStart)
```

AST · строки 143–188

```
145 Объявляет — FElementOrFreeListLink* DataPtr;
147 Объявляет — int32 Index;
148 Если (NumFreeIndices)
150   Записывает в Index значение AllocationFlags.FindAndSetFirstZeroBit(LowestFreeIndexSearchStart)
151   Записывает в LowestFreeIndexSearchStart значение Index + 1
153   Записывает в DataPtr значение (FElementOrFreeListLink*)Data.GetData()
156   Если (FirstFreeIndex == Index)
158     Записывает в FirstFreeIndex значение DataPtr[Index].NextFreeIndex
162   Если (DataPtr[Index].NextFreeIndex >= 0)
164     Записывает в DataPtr[DataPtr[Index].NextFreeIndex].PrevFreeIndex значение DataPtr[Index].PrevFreeIndex
167   Если (DataPtr[Index].PrevFreeIndex >= 0)
169     Записывает в DataPtr[DataPtr[Index].PrevFreeIndex].NextFreeIndex значение DataPtr[Index].NextFreeIndex
172   Операция — --NumFreeIndices
174 Иначе
177   Записывает в Index значение Data.AddUninitialized(1)
178   Вызывает AllocationFlags.Add(true)
181   Записывает в DataPtr значение (FElementOrFreeListLink*)Data.GetData()
184 Объявляет — FSparseArrayAllocationInfo Result;
185 Записывает в Result.Index значение Index
186 Записывает в Result.Pointer значение &DataPtr[Result.Index].ElementData
187 Возвращает Result
```

<a id="sym-1210153"></a>

## TSparseArrayBase::RemoveAtUninitialized

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 191 · function

```
void TSparseArrayBase::RemoveAtUninitialized(int32 Index,int32 Count=1)
```

AST · строки 191–212

```
193 Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
195 Цикл — for (; Count; --Count)
197   Вызывает check(AllocationFlags[Index])
200   Если (NumFreeIndices)
202     Записывает в DataPtr[FirstFreeIndex].PrevFreeIndex значение Index
204   Записывает в DataPtr[Index].PrevFreeIndex значение -1
205   Записывает в DataPtr[Index].NextFreeIndex значение NumFreeIndices > 0 ? FirstFreeIndex : INDEX_NONE
206   Записывает в FirstFreeIndex значение Index
207   Операция — ++NumFreeIndices
208   Записывает в AllocationFlags[Index] значение false
210   Операция — ++Index
```

<a id="sym-1210154"></a>

## TSparseArrayBase::Reserve

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 219 · function

```
void TSparseArrayBase::Reserve(int32 ExpectedNumElements)
```

AST · строки 219–253

```
221 Если (ExpectedNumElements > Data.Num())
223   Объявляет — const int32 ElementsToAdd = ExpectedNumElements - Data.Num();
226   Вызывает Data.Reserve(ExpectedNumElements)
227   Объявляет — int32 ElementIndex = Data.AddUninitialized(ElementsToAdd);
229   Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
232   Цикл — for (int32 FreeIndex = ExpectedNumElements - 1; FreeIndex >= ElementIndex; --FreeIndex)
234     Если (NumFreeIndices)
236       Записывает в DataPtr[FirstFreeIndex].PrevFreeIndex значение FreeIndex
238     Записывает в DataPtr[FreeIndex].PrevFreeIndex значение -1
239     Записывает в DataPtr[FreeIndex].NextFreeIndex значение NumFreeIndices > 0 ? FirstFreeIndex : INDEX_NONE
240     Записывает в FirstFreeIndex значение FreeIndex
241     Операция — ++NumFreeIndices
244   Если (ElementsToAdd == ExpectedNumElements)
246     Вызывает AllocationFlags.Init(false, ElementsToAdd)
248   Иначе
250     Вызывает AllocationFlags.Add(false, ElementsToAdd)
```

<a id="sym-1210155"></a>

## TSparseArrayBase::Shrink

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 256 · function

```
void TSparseArrayBase::Shrink()
```

AST · строки 256–306

```
259 Объявляет — int32 MaxAllocatedIndex = AllocationFlags.FindLast(true);
261 Объявляет — const int32 FirstIndexToRemove = MaxAllocatedIndex + 1;
262 Если (FirstIndexToRemove < Data.Num())
264   Если (NumFreeIndices > 0)
266     Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
269     Объявляет — int32 FreeIndex = FirstFreeIndex;
270     Цикл с условием — while (FreeIndex != INDEX_NONE)
272       Если (FreeIndex >= FirstIndexToRemove)
274         Объявляет — const int32 PrevFreeIndex = DataPtr[FreeIndex].PrevFreeIndex;
275         Объявляет — const int32 NextFreeIndex = DataPtr[FreeIndex].NextFreeIndex;
276         Если (NextFreeIndex != -1)
278           Записывает в DataPtr[NextFreeIndex].PrevFreeIndex значение PrevFreeIndex
280         Если (PrevFreeIndex != -1)
282           Записывает в DataPtr[PrevFreeIndex].NextFreeIndex значение NextFreeIndex
284         Иначе
286           Записывает в FirstFreeIndex значение NextFreeIndex
288         Операция — --NumFreeIndices
290         Записывает в FreeIndex значение NextFreeIndex
292       Иначе
294         Записывает в FreeIndex значение DataPtr[FreeIndex].NextFreeIndex
300   Вызывает Data.RemoveAt(FirstIndexToRemove, Data.Num() - FirstIndexToRemove, EAllowShrinking::No)
301   Вызывает AllocationFlags.RemoveAt(FirstIndexToRemove, AllocationFlags.Num() - FirstIndexToRemove)
305 Вызывает Data.Shrink()
```

<a id="sym-1210156"></a>

## TSparseArrayBase::SortFreeList

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 322 · function

```
void TSparseArrayBase::SortFreeList()
```

AST · строки 322–350

```
324 Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
325 Объявляет — int32 CurrentHeadIndex = INDEX_NONE;
326 Объявляет — int32 NumFreeIndicesProcessed = 0;
329 Цикл — for (int32 Index = Data.Num() - 1; NumFreeIndicesProcessed < NumFreeIndices; --Index)
332   Если (!IsValidIndex(Index))
334     Записывает в DataPtr[Index].PrevFreeIndex значение INDEX_NONE
335     Записывает в DataPtr[Index].NextFreeIndex значение INDEX_NONE
337     Если (CurrentHeadIndex != INDEX_NONE)
339       Записывает в DataPtr[CurrentHeadIndex].PrevFreeIndex значение Index
340       Записывает в DataPtr[Index].NextFreeIndex значение CurrentHeadIndex
343     Записывает в CurrentHeadIndex значение Index
344     Операция — ++NumFreeIndicesProcessed
349 Записывает в FirstFreeIndex значение CurrentHeadIndex
```

<a id="sym-1210157"></a>

## TSparseArrayBase::InsertUninitialized

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 356 · function

```
FSparseArrayAllocationInfo TSparseArrayBase::InsertUninitialized(int32 Index)
```

AST · строки 356–408

```
358 Объявляет — FElementOrFreeListLink* DataPtr;
361 Если (Index >= Data.Num())
363   Вызывает Data.AddUninitialized(Index + 1 - Data.Num())
366   Записывает в DataPtr значение (FElementOrFreeListLink*)Data.GetData()
368   Цикл с условием — while (AllocationFlags.Num() < Data.Num())
370     Объявляет — const int32 FreeIndex = AllocationFlags.Num();
371     Записывает в DataPtr[FreeIndex].PrevFreeIndex значение -1
372     Записывает в DataPtr[FreeIndex].NextFreeIndex значение FirstFreeIndex
373     Если (NumFreeIndices)
375       Записывает в DataPtr[FirstFreeIndex].PrevFreeIndex значение FreeIndex
377     Записывает в FirstFreeIndex значение FreeIndex
378     Вызывает verify(AllocationFlags.Add(false) == FreeIndex)
379     Операция — ++NumFreeIndices
380   Операция — ;
382 Иначе
384   Записывает в DataPtr значение (FElementOrFreeListLink*)Data.GetData()
388 Вызывает check(!AllocationFlags[Index])
391 Операция — --NumFreeIndices
392 Объявляет — const int32 PrevFreeIndex = DataPtr[Index].PrevFreeIndex;
393 Объявляет — const int32 NextFreeIndex = DataPtr[Index].NextFreeIndex;
394 Если (PrevFreeIndex != -1)
396   Записывает в DataPtr[PrevFreeIndex].NextFreeIndex значение NextFreeIndex
398 Иначе
400   Записывает в FirstFreeIndex значение NextFreeIndex
402 Если (NextFreeIndex != -1)
404   Записывает в DataPtr[NextFreeIndex].PrevFreeIndex значение PrevFreeIndex
407 Возвращает AllocateIndex(Index)
```

<a id="sym-1210158"></a>

## TSparseArrayBase::Compact

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 412 · function

```
bool TSparseArrayBase::Compact()
```

AST · строки 412–458

```
414 Объявляет — int32 NumFree = NumFreeIndices;
415 Если (NumFree == 0)
417   Возвращает false
420 Объявляет — bool bResult = false;
422 Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
424 Объявляет — int32 EndIndex = Data.Num();
425 Объявляет — int32 TargetIndex = EndIndex - NumFree;
426 Объявляет — int32 FreeIndex = FirstFreeIndex;
427 Цикл с условием — while (FreeIndex != -1)
429   Объявляет — int32 NextFreeIndex = DataPtr[FreeIndex].NextFreeIndex;
430   Если (FreeIndex < TargetIndex)
433     Тело цикла — do
435       Операция — --EndIndex
433     Условие продолжения — (!AllocationFlags[EndIndex])
439     Вызывает RelocateConstructItems<FElementOrFreeListLink>(DataPtr + FreeIndex, DataPtr + EndIndex, 1)
440     Записывает в AllocationFlags[FreeIndex] значение true
442     Записывает в bResult значение true
445   Записывает в FreeIndex значение NextFreeIndex
448 Вызывает Data.RemoveAt(TargetIndex, NumFree, EAllowShrinking::No)
449 Вызывает AllocationFlags.RemoveAt(TargetIndex, NumFree)
451 Записывает в NumFreeIndices значение 0
452 Записывает в FirstFreeIndex значение -1
455 Вызывает Data.Shrink()
457 Возвращает bResult
```

<a id="sym-1210159"></a>

## TSparseArrayBase::GetMaxIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 460 · function

```
int32 TSparseArrayBase::GetMaxIndex() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает Data.Num()
```

<a id="sym-1210160"></a>

## TSparseArrayBase::IsEmpty

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 465 · function

```
bool TSparseArrayBase::IsEmpty() const
```

AST · строки 465–468

```
467 Возвращает Data.Num() == NumFreeIndices
```

<a id="sym-1210161"></a>

## TSparseArrayBase::Num

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 470 · function

```
int32 TSparseArrayBase::Num() const
```

AST · строки 470–473

```
472 Возвращает Data.Num() - NumFreeIndices
```

<a id="sym-1210162"></a>

## TSparseArrayBase::Max

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 476 · function

```
int32 TSparseArrayBase::Max() const
```

Возвращает результат Data.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает Data.Max()
```

<a id="sym-1210163"></a>

## TSparseArrayBase::IsValidIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 481 · function

```
bool TSparseArrayBase::IsValidIndex(int32 Index) const
```

AST · строки 481–484

```
483 Возвращает AllocationFlags.IsValidIndex(Index) && AllocationFlags[Index]
```

<a id="sym-1210164"></a>

## TSparseArrayBase::IsAllocated

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 486 · function

```
bool TSparseArrayBase::IsAllocated(int32 Index) const
```

Возвращает результат индексирования AllocationFlags значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа AllocationFlags.

AST · строки 486–489

```
488 Возвращает AllocationFlags[Index]
```

<a id="sym-1210165"></a>

## TSparseArray::~TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 533 · function

```
TSparseArray::~TSparseArray()
```

AST · строки 533–539

```
535 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TArray can only be used with trivially relocatable types")
538 Вызывает Empty()
```

<a id="sym-1210166"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 547 · function

```
TSparseArray::TSparseArray(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 547–550

```
548 Инициализирует — : SuperType(Tag)
549 Пустое тело функции.
```

<a id="sym-1210167"></a>

## TSparseArray::operator ==

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 552 · function

```
bool TSparseArray::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Tag.

AST · строки 552–555

```
554 Возвращает Data == Tag
```

<a id="sym-1210168"></a>

## TSparseArray::Add

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 564 · function

```
int32 TSparseArray::Add(const ElementType & Element)
```

AST · строки 564–569

```
566 Объявляет — FSparseArrayAllocationInfo Allocation = AddUninitialized();
567 Операция — new(Allocation) ElementType(Element)
568 Возвращает Allocation.Index
```

<a id="sym-1210169"></a>

## TSparseArray::Add

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 572 · function

```
int32 TSparseArray::Add(ElementType && Element)
```

AST · строки 572–577

```
574 Объявляет — FSparseArrayAllocationInfo Allocation = AddUninitialized();
575 Операция — new(Allocation) ElementType(MoveTemp(Element))
576 Возвращает Allocation.Index
```

<a id="sym-1210170"></a>

## TSparseArray::Emplace

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 588 · function

```
int32 TSparseArray::Emplace(ArgsType &&...Args)
```

AST · строки 588–593

```
590 Объявляет — FSparseArrayAllocationInfo Allocation = AddUninitialized();
591 Операция — new(Allocation) ElementType(Forward<ArgsType>(Args)...)
592 Возвращает Allocation.Index
```

<a id="sym-1210171"></a>

## TSparseArray::EmplaceAtLowestFreeIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 604 · function

```
int32 TSparseArray::EmplaceAtLowestFreeIndex(int32 & LowestFreeIndexSearchStart,ArgsType &&...Args)
```

AST · строки 604–609

```
606 Объявляет — FSparseArrayAllocationInfo Allocation = AddUninitializedAtLowestFreeIndex(LowestFreeIndexSearchStart);
607 Операция — new(Allocation) ElementType(Forward<ArgsType>(Args)...)
608 Возвращает Allocation.Index
```

<a id="sym-1210172"></a>

## TSparseArray::EmplaceAt

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 619 · function

```
int32 TSparseArray::EmplaceAt(int32 Index,ArgsType &&...Args)
```

AST · строки 619–637

```
621 Объявляет — FSparseArrayAllocationInfo Allocation;
622 Если (!AllocationFlags.IsValidIndex(Index) || !AllocationFlags[Index])
624   Записывает в Allocation значение InsertUninitialized(Index)
626 Иначе
628   Объявляет — FElementOrFreeListLink* Elem = (FElementOrFreeListLink*)Data.GetData() + Index;
629   Вызывает ((ElementType&)Elem->ElementData).~ElementType()
631   Записывает в Allocation.Index значение Index
632   Записывает в Allocation.Pointer значение &Elem->ElementData
635 Операция — new(Allocation) ElementType(Forward<ArgsType>(Args)...)
636 Возвращает Allocation.Index
```

<a id="sym-1210173"></a>

## TSparseArray::Insert

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 644 · function

```
void TSparseArray::Insert(int32 Index,typename TTypeTraits<ElementType>::ConstInitType Element)
```

AST · строки 644–647

```
646 Операция — new(InsertUninitialized(Index)) ElementType(Element)
```

<a id="sym-1210174"></a>

## TSparseArray::RemoveAt

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 650 · function

```
void TSparseArray::RemoveAt(int32 Index,int32 Count=1)
```

AST · строки 650–658

```
652 Если (!std::is_trivially_destructible_v<ElementType>)
654   Вызывает DestroyElements(Index, Count)
657 Вызывает RemoveAtUninitialized(Index, Count)
```

<a id="sym-1210175"></a>

## TSparseArray::Empty

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 666 · function

```
void TSparseArray::Empty(int32 ExpectedNumElements=0)
```

AST · строки 666–679

```
669 Если (!std::is_trivially_destructible_v<ElementType>)
671   Вызывает DestroyElements()
675 Вызывает Data.Empty(ExpectedNumElements)
676 Записывает в FirstFreeIndex значение -1
677 Записывает в NumFreeIndices значение 0
678 Вызывает AllocationFlags.Empty(ExpectedNumElements)
```

<a id="sym-1210176"></a>

## TSparseArray::Reset

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 682 · function

```
void TSparseArray::Reset()
```

AST · строки 682–695

```
685 Если (!std::is_trivially_destructible_v<ElementType>)
687   Вызывает DestroyElements()
691 Вызывает Data.Reset()
692 Записывает в FirstFreeIndex значение -1
693 Записывает в NumFreeIndices значение 0
694 Вызывает AllocationFlags.Reset()
```

<a id="sym-1210177"></a>

## TSparseArray::CompactStable

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 703 · function

```
bool TSparseArray::CompactStable()
```

AST · строки 703–722

```
705 Если (NumFreeIndices == 0)
707   Возвращает false
711 Объявляет — TSparseArray<ElementType,Allocator> CompactedArray;
712 Вызывает CompactedArray.Empty(Num())
713 Цикл — for(TIterator It(*this);It;++It)
715   Операция — new(CompactedArray.AddUninitialized()) ElementType(MoveTempIfPossible(*It))
719 Вызывает Exchange(*this,CompactedArray)
721 Возвращает true
```

<a id="sym-1210178"></a>

## TSparseArray::Sort

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 726 · function

```
void TSparseArray::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 726–736

```
728 Если (Num() > 0)
731   Вызывает Compact()
734   Вызывает Algo::Sort(TArrayView<FElementOrFreeListLink>(Data.GetData(), Num()), FElementCompareClass< PREDICATE_CLASS >( Predicate ) )
```

<a id="sym-1210179"></a>

## TSparseArray::Sort

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 739 · function

```
void TSparseArray::Sort()
```

AST · строки 739–742

```
741 Вызывает Sort( TLess< ElementType >() )
```

<a id="sym-1210180"></a>

## TSparseArray::StableSort

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 746 · function

```
void TSparseArray::StableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 746–756

```
748 Если (Num() > 0)
751   Вызывает CompactStable()
754   Вызывает Algo::StableSort(TArrayView<FElementOrFreeListLink>(Data.GetData(), Num()), FElementCompareClass< PREDICATE_CLASS >(Predicate))
```

<a id="sym-1210181"></a>

## TSparseArray::StableSort

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 759 · function

```
void TSparseArray::StableSort()
```

AST · строки 759–762

```
761 Вызывает StableSort(TLess< ElementType >())
```

<a id="sym-1210182"></a>

## TSparseArray::IndexOfByPredicate

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 773 · function

```
int32 TSparseArray::IndexOfByPredicate(Predicate Pred) const
```

AST · строки 773–784

```
775 Цикл — for (TConstIterator It = CreateConstIterator(); It; ++It)
777   Если (::Invoke(Pred, *It))
779     Возвращает It.GetIndex()
783 Возвращает INDEX_NONE
```

<a id="sym-1210183"></a>

## TSparseArray::FindArbitraryElementIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 791 · function

```
int32 TSparseArray::FindArbitraryElementIndex() const
```

AST · строки 791–801

```
795 Если (NumFreeIndices == 0)
797   Возвращает Data.Num() - 1
800 Возвращает AllocationFlags.Find(true)
```

<a id="sym-1210184"></a>

## TSparseArray::GetAllocatedSize

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 808 · function

```
SIZE_T TSparseArray::GetAllocatedSize(void) const
```

AST · строки 808–811

```
810 Возвращает Data.GetAllocatedSize() + AllocationFlags.GetAllocatedSize()
```

<a id="sym-1210185"></a>

## TSparseArray::CountBytes

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 814 · function

```
void TSparseArray::CountBytes(FArchive & Ar) const
```

AST · строки 814–818

```
816 Вызывает Data.CountBytes(Ar)
817 Вызывает AllocationFlags.CountBytes(Ar)
```

<a id="sym-1210186"></a>

## TSparseArray::IsCompact

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 820 · function

```
bool TSparseArray::IsCompact() const
```

Результат определяет оператор == для левого операнда NumFreeIndices и правого операнда 0.

AST · строки 820–823

```
822 Возвращает NumFreeIndices == 0
```

<a id="sym-1210187"></a>

## TSparseArray::operator ==

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 829 · function

```
bool TSparseArray::operator ==(const TSparseArray & B) const
```

AST · строки 829–854

```
831 Если (GetMaxIndex() != B.GetMaxIndex())
833   Возвращает false
836 Цикл — for (int32 ElementIndex = 0; ElementIndex < GetMaxIndex(); ElementIndex++)
838   Объявляет — const bool bIsAllocatedA = IsAllocated(ElementIndex);
839   Объявляет — const bool bIsAllocatedB = B.IsAllocated(ElementIndex);
840   Если (bIsAllocatedA != bIsAllocatedB)
842     Возвращает false
844   Иначе
844     Если (bIsAllocatedA)
846       Если ((*this)[ElementIndex] != B[ElementIndex])
848         Возвращает false
853 Возвращает true
```

<a id="sym-1210188"></a>

## TSparseArray::operator !=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 860 · function

```
bool TSparseArray::operator !=(const TSparseArray & B) const
```

AST · строки 860–863

```
862 Возвращает !(*this == B)
```

<a id="sym-1210189"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 866 · prototype

```
TSparseArray::TSparseArray()
```

Явное объявление · строки 866–866

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210190"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 868 · function

```
TSparseArray::TSparseArray(EConstEval)
```

AST · строки 868–871

```
869 Инициализирует — : SuperType(ConstEval)
870 Пустое тело функции.
```

<a id="sym-1210191"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 874 · function

```
TSparseArray::TSparseArray(TSparseArray && InCopy)
```

Передаёт управление this->Move с аргументами *this, InCopy. Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает this->Move(*this, InCopy)
```

<a id="sym-1210192"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 880 · function

```
TSparseArray::TSparseArray(const TSparseArray & InCopy)
```

AST · строки 880–884

```
881 Инициализирует — : SuperType(InCopy)
883 Записывает в *this значение InCopy
```

<a id="sym-1210193"></a>

## TSparseArray::TSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 887 · function

```
TSparseArray::TSparseArray(std::initializer_list<ElementType> InList)
```

AST · строки 887–891

```
888 Инициализирует — : SuperType()
890 Записывает в *this значение InList
```

<a id="sym-1210194"></a>

## TSparseArray::operator =

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 894 · function

```
TSparseArray & TSparseArray::operator =(TSparseArray && InCopy)
```

Границы Ctags · строки 894–901

```
896 Если (this != &InCopy)
898   Вызывает this->Move(*this, InCopy)
900 Возвращает *this
```

<a id="sym-1210195"></a>

## TSparseArray::operator =

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 904 · function

```
TSparseArray & TSparseArray::operator =(const TSparseArray & InCopy)
```

Границы Ctags · строки 904–951

```
906 Если (this != &InCopy)
908   Объявляет — int32 SrcMax = InCopy.GetMaxIndex();
911   Вызывает Empty(SrcMax)
912   Вызывает Data.AddUninitialized(SrcMax)
915   Записывает в FirstFreeIndex значение InCopy.FirstFreeIndex
916   Записывает в NumFreeIndices значение InCopy.NumFreeIndices
917   Записывает в AllocationFlags значение InCopy.AllocationFlags
919   Объявляет — FElementOrFreeListLink* DestData = ( FElementOrFreeListLink*)Data.GetData();
920   Объявляет — const FElementOrFreeListLink* SrcData = (const FElementOrFreeListLink*)InCopy.Data.GetData();
923   Если (!std::is_trivially_copy_constructible_v<ElementType>)
926     Цикл — for (int32 Index = 0; Index < SrcMax; ++Index)
928       Объявляет — FElementOrFreeListLink& DestElement = DestData[Index];
929       Объявляет — const FElementOrFreeListLink& SrcElement = SrcData [Index];
930       Если (InCopy.IsAllocated(Index))
932         Операция — ::new((uint8*)&DestElement.ElementData) ElementType(*(const ElementType*)&SrcElement.ElementData)
934       Иначе
936         Записывает в DestElement.PrevFreeIndex значение SrcElement.PrevFreeIndex
937         Записывает в DestElement.NextFreeIndex значение SrcElement.NextFreeIndex
941   Иначе
943     Если (SrcMax)
946       Вызывает FMemory::Memcpy(DestData, SrcData, sizeof(FElementOrFreeListLink) * SrcMax)
950 Возвращает *this
```

<a id="sym-1210196"></a>

## TSparseArray::operator =

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 954 · function

```
TSparseArray & TSparseArray::operator =(std::initializer_list<ElementType> InList)
```

Границы Ctags · строки 954–963

```
956 Вызывает this->Reset()
957 Вызывает this->Reserve((uint32)InList.size())
958 Перебор — for (const ElementType& Element : InList)
960   Вызывает Add(Element)
962 Возвращает *this
```

<a id="sym-1210197"></a>

## TSparseArray::Move

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 967 · function

```
void TSparseArray::Move(SparseArrayType & ToArray,SparseArrayType & FromArray)
```

AST · строки 967–982

```
970 Если (!std::is_trivially_destructible_v<ElementType>)
972   Вызывает ToArray.DestroyElements()
975 Записывает в ToArray.Data значение (DataType&&)FromArray.Data
976 Записывает в ToArray.AllocationFlags значение (AllocationBitArrayType&&)FromArray.AllocationFlags
978 Записывает в ToArray.FirstFreeIndex значение FromArray.FirstFreeIndex
979 Записывает в ToArray.NumFreeIndices значение FromArray.NumFreeIndices
980 Записывает в FromArray.FirstFreeIndex значение -1
981 Записывает в FromArray.NumFreeIndices значение 0
```

<a id="sym-1210198"></a>

## TSparseArray::DestroyElements

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 984 · function

```
void TSparseArray::DestroyElements()
```

AST · строки 984–987

```
986 Вызывает DestroyElements(0, Data.Num())
```

<a id="sym-1210199"></a>

## TSparseArray::DestroyElements

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 989 · function

```
FORCENOINLINE void TSparseArray::DestroyElements(int32 Index,int32 Count)
```

AST · строки 989–1000

```
991 Объявляет — const int32 EndIndex = Index + Count;
992 Объявляет — FElementOrFreeListLink* DataPtr = (FElementOrFreeListLink*)Data.GetData();
993 Цикл — for (int32 i = Index; i < EndIndex; ++i)
995   Если (IsValidIndex(i))
997     Вызывает ((ElementType&)DataPtr[i].ElementData).~ElementType()
```

<a id="sym-1210200"></a>

## TSparseArray::operator []

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1004 · function

```
ElementType & TSparseArray::operator [](int32 Index)
```

Границы Ctags · строки 1004–1009

```
1006 Вызывает checkSlow(Index >= 0 && Index < Data.Num() && Index < AllocationFlags.Num())
1008 Возвращает *(ElementType*)&((FElementOrFreeListLink*)Data.GetData())[Index].ElementData
```

<a id="sym-1210201"></a>

## TSparseArray::operator []

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1010 · function

```
const ElementType & TSparseArray::operator [](int32 Index) const
```

Границы Ctags · строки 1010–1015

```
1012 Вызывает checkSlow(Index >= 0 && Index < Data.Num() && Index < AllocationFlags.Num())
1014 Возвращает *(ElementType*)&((FElementOrFreeListLink*)Data.GetData())[Index].ElementData
```

<a id="sym-1210202"></a>

## TSparseArray::PointerToIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1016 · function

```
int32 TSparseArray::PointerToIndex(const ElementType * Ptr) const
```

AST · строки 1016–1022

```
1018 Вызывает checkSlow(Data.Num())
1019 Объявляет — int32 Index = (int32)((FElementOrFreeListLink*)Ptr - (FElementOrFreeListLink*)Data.GetData());
1020 Вызывает checkSlow(Index >= 0 && Index < Data.Num() && Index < AllocationFlags.Num() && AllocationFlags[Index])
1021 Возвращает Index
```

<a id="sym-1210203"></a>

## TSparseArray::CheckAddress

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1036 · function

```
UE_FORCEINLINE_HINT void TSparseArray::CheckAddress(const ElementType * Addr) const
```

Передаёт управление Data.CheckAddress с аргументами Addr. Сам вызов записан как отдельная инструкция.

AST · строки 1036–1039

```
1038 Вызывает Data.CheckAddress(Addr)
```

<a id="sym-1210204"></a>

## TSparseArray::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1055 · function

```
TSparseArray::TBaseIterator::TBaseIterator(ArrayType & InArray,const BitArrayItType & InBitArrayIt)
```

AST · строки 1055–1059

```
1056 Инициализирует — : Array (InArray) , BitArrayIt(InBitArrayIt)
1058 Пустое тело функции.
```

<a id="sym-1210205"></a>

## TSparseArray::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1061 · function

```
TBaseIterator & TSparseArray::TBaseIterator::operator ++()
```

Границы Ctags · строки 1061–1066

```
1064 Операция — ++BitArrayIt
1065 Возвращает *this
```

<a id="sym-1210206"></a>

## TSparseArray::TBaseIterator::GetIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1068 · function

```
UE_FORCEINLINE_HINT int32 TSparseArray::TBaseIterator::GetIndex() const
```

Возвращает результат BitArrayIt.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1071

```
1070 Возвращает BitArrayIt.GetIndex()
```

<a id="sym-1210207"></a>

## TSparseArray::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1073 · function

```
UE_FORCEINLINE_HINT bool TSparseArray::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

AST · строки 1073–1076

```
1075 Возвращает BitArrayIt == Rhs.BitArrayIt && &Array == &Rhs.Array
```

<a id="sym-1210208"></a>

## TSparseArray::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1077 · function

```
UE_FORCEINLINE_HINT bool TSparseArray::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

AST · строки 1077–1080

```
1079 Возвращает BitArrayIt != Rhs.BitArrayIt || &Array != &Rhs.Array
```

<a id="sym-1210209"></a>

## TSparseArray::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1083 · function

```
UE_FORCEINLINE_HINT TSparseArray::TBaseIterator::operator bool() const
```

Границы Ctags · строки 1083–1086

```
1085 Возвращает !!BitArrayIt
```

<a id="sym-1210210"></a>

## TSparseArray::TBaseIterator::operator !

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1089 · function

```
UE_FORCEINLINE_HINT bool TSparseArray::TBaseIterator::operator !() const
```

AST · строки 1089–1092

```
1091 Возвращает !(bool)*this
```

<a id="sym-1210211"></a>

## TSparseArray::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1094 · function

```
UE_FORCEINLINE_HINT ItElementType & TSparseArray::TBaseIterator::operator *() const
```

Границы Ctags · строки 1094–1097

```
1096 Возвращает Array[GetIndex()]
```

<a id="sym-1210212"></a>

## TSparseArray::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1098 · function

```
UE_FORCEINLINE_HINT ItElementType * TSparseArray::TBaseIterator::operator ->() const
```

AST · строки 1098–1101

```
1100 Возвращает &Array[GetIndex()]
```

<a id="sym-1210213"></a>

## TSparseArray::TBaseIterator::GetRelativeBitReference

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1102 · function

```
UE_FORCEINLINE_HINT const FRelativeBitReference & TSparseArray::TBaseIterator::GetRelativeBitReference() const
```

Границы Ctags · строки 1102–1105

```
1104 Возвращает BitArrayIt
```

<a id="sym-1210214"></a>

## TSparseArray::TIterator::TIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1118 · function

```
TSparseArray::TIterator::TIterator(TSparseArray & InArray)
```

AST · строки 1118–1121

```
1119 Инициализирует — : TBaseIterator<false>(InArray, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(InArray.AllocationFlags))
1120 Пустое тело функции.
```

<a id="sym-1210215"></a>

## TSparseArray::TIterator::TIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1123 · function

```
TSparseArray::TIterator::TIterator(TSparseArray & InArray,const typename TBaseIterator<false>::BitArrayItType & InBitArrayIt)
```

AST · строки 1123–1126

```
1124 Инициализирует — : TBaseIterator<false>(InArray, InBitArrayIt)
1125 Пустое тело функции.
```

<a id="sym-1210216"></a>

## TSparseArray::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1129 · function

```
void TSparseArray::TIterator::RemoveCurrent()
```

AST · строки 1129–1132

```
1131 Вызывает this->Array.RemoveAt(this->GetIndex())
```

<a id="sym-1210217"></a>

## TSparseArray::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1139 · function

```
TSparseArray::TConstIterator::TConstIterator(const TSparseArray & InArray)
```

AST · строки 1139–1142

```
1140 Инициализирует — : TBaseIterator<true>(InArray, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(InArray.AllocationFlags))
1141 Пустое тело функции.
```

<a id="sym-1210218"></a>

## TSparseArray::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1144 · function

```
TSparseArray::TConstIterator::TConstIterator(const TSparseArray & InArray,const typename TBaseIterator<true>::BitArrayItType & InBitArrayIt)
```

AST · строки 1144–1147

```
1145 Инициализирует — : TBaseIterator<true>(InArray, InBitArrayIt)
1146 Пустое тело функции.
```

<a id="sym-1210219"></a>

## TSparseArray::TRangedForIterator::TRangedForIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1154 · function

```
TSparseArray::TRangedForIterator::TRangedForIterator(TSparseArray & InArray,const typename TBaseIterator<false>::BitArrayItType & InBitArrayIt)
```

AST · строки 1154–1158

```
1155 Инициализирует — : TIterator (InArray, InBitArrayIt) , InitialNum(InArray.Num())
1157 Пустое тело функции.
```

<a id="sym-1210220"></a>

## TSparseArray::TRangedForIterator::operator !=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1160 · function

```
bool TSparseArray::TRangedForIterator::operator !=(const TRangedForIterator & Rhs) const
```

AST · строки 1160–1169

```
1167 Вызывает ensureMsgf(this->Array.Num() == InitialNum, TEXT("Container has changed during ranged-for iteration!"))
1168 Возвращает *(TIterator*)this != *(TIterator*)&Rhs
```

<a id="sym-1210221"></a>

## TSparseArray::TRangedForConstIterator::TRangedForConstIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1177 · function

```
TSparseArray::TRangedForConstIterator::TRangedForConstIterator(const TSparseArray & InArray,const typename TBaseIterator<true>::BitArrayItType & InBitArrayIt)
```

AST · строки 1177–1181

```
1178 Инициализирует — : TConstIterator(InArray, InBitArrayIt) , InitialNum (InArray.Num())
1180 Пустое тело функции.
```

<a id="sym-1210222"></a>

## TSparseArray::TRangedForConstIterator::operator !=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1183 · function

```
bool TSparseArray::TRangedForConstIterator::operator !=(const TRangedForConstIterator & Rhs) const
```

AST · строки 1183–1192

```
1190 Вызывает ensureMsgf(this->Array.Num() == InitialNum, TEXT("Container has changed during ranged-for iteration!"))
1191 Возвращает *(TIterator*)this != *(TIterator*)&Rhs
```

<a id="sym-1210223"></a>

## TSparseArray::CreateIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1202 · function

```
TIterator TSparseArray::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1205

```
1204 Возвращает TIterator(*this)
```

<a id="sym-1210224"></a>

## TSparseArray::CreateConstIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1208 · function

```
TConstIterator TSparseArray::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает TConstIterator(*this)
```

<a id="sym-1210225"></a>

## TSparseArray::begin

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1218 · function

```
UE_FORCEINLINE_HINT TRangedForIterator TSparseArray::begin()
```

AST · строки 1218–1218

```
1218 Возвращает TRangedForIterator (*this, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(AllocationFlags))
```

<a id="sym-1210226"></a>

## TSparseArray::begin

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1219 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator TSparseArray::begin() const
```

AST · строки 1219–1219

```
1219 Возвращает TRangedForConstIterator(*this, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(AllocationFlags))
```

<a id="sym-1210227"></a>

## TSparseArray::end

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1220 · function

```
UE_FORCEINLINE_HINT TRangedForIterator TSparseArray::end()
```

Границы Ctags · строки 1220–1220

```
1220 Возвращает TRangedForIterator (*this, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(AllocationFlags, AllocationFlags.Num()))
```

<a id="sym-1210228"></a>

## TSparseArray::end

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1221 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator TSparseArray::end() const
```

Границы Ctags · строки 1221–1221

```
1221 Возвращает TRangedForConstIterator(*this, TConstSetBitIterator<typename Allocator::BitArrayAllocator>(AllocationFlags, AllocationFlags.Num()))
```

<a id="sym-1210229"></a>

## TSparseArray::TConstSubsetIterator::TConstSubsetIterator

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1229 · function

```
TSparseArray::TConstSubsetIterator::TConstSubsetIterator(const TSparseArray & InArray,const TBitArray<SubsetAllocator> & InBitArray)
```

AST · строки 1229–1233

```
1229 Инициализирует — : Array(InArray), BitArrayIt(InArray.AllocationFlags,InBitArray)
1232 Пустое тело функции.
```

<a id="sym-1210230"></a>

## TSparseArray::TConstSubsetIterator::operator ++

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1234 · function

```
TConstSubsetIterator & TSparseArray::TConstSubsetIterator::operator ++()
```

Границы Ctags · строки 1234–1239

```
1237 Операция — ++BitArrayIt
1238 Возвращает *this
```

<a id="sym-1210231"></a>

## TSparseArray::TConstSubsetIterator::GetIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1240 · function

```
UE_FORCEINLINE_HINT int32 TSparseArray::TConstSubsetIterator::GetIndex() const
```

Возвращает результат BitArrayIt.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1243

```
1242 Возвращает BitArrayIt.GetIndex()
```

<a id="sym-1210232"></a>

## TSparseArray::TConstSubsetIterator::operator bool

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1246 · function

```
UE_FORCEINLINE_HINT TSparseArray::TConstSubsetIterator::operator bool() const
```

Границы Ctags · строки 1246–1249

```
1248 Возвращает !!BitArrayIt
```

<a id="sym-1210233"></a>

## TSparseArray::TConstSubsetIterator::operator !

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1251 · function

```
UE_FORCEINLINE_HINT bool TSparseArray::TConstSubsetIterator::operator !() const
```

AST · строки 1251–1254

```
1253 Возвращает !(bool)*this
```

<a id="sym-1210234"></a>

## TSparseArray::TConstSubsetIterator::operator *

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1256 · function

```
UE_FORCEINLINE_HINT const ElementType & TSparseArray::TConstSubsetIterator::operator *() const
```

Границы Ctags · строки 1256–1259

```
1258 Возвращает Array[GetIndex()]
```

<a id="sym-1210235"></a>

## TSparseArray::TConstSubsetIterator::operator ->

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1260 · function

```
UE_FORCEINLINE_HINT const ElementType * TSparseArray::TConstSubsetIterator::operator ->() const
```

AST · строки 1260–1263

```
1262 Возвращает &Array[GetIndex()]
```

<a id="sym-1210236"></a>

## TSparseArray::TConstSubsetIterator::GetRelativeBitReference

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1264 · function

```
UE_FORCEINLINE_HINT const FRelativeBitReference & TSparseArray::TConstSubsetIterator::GetRelativeBitReference() const
```

Границы Ctags · строки 1264–1267

```
1266 Возвращает BitArrayIt
```

<a id="sym-1210237"></a>

## TSparseArray::operator +=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1274 · function

```
TSparseArray & TSparseArray::operator +=(const TSparseArray & OtherArray)
```

Границы Ctags · строки 1274–1282

```
1276 Вызывает this->Reserve(this->Num() + OtherArray.Num())
1277 Цикл — for ( typename TSparseArray::TConstIterator It(OtherArray); It; ++It )
1279   Вызывает this->Add(*It)
1281 Возвращает *this
```

<a id="sym-1210238"></a>

## TSparseArray::operator +=

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1283 · function

```
TSparseArray & TSparseArray::operator +=(const TArray<ElementType> & OtherArray)
```

Границы Ctags · строки 1283–1291

```
1285 Вызывает this->Reserve(this->Num() + OtherArray.Num())
1286 Цикл — for ( int32 Idx = 0; Idx < OtherArray.Num(); Idx++ )
1288   Вызывает this->Add(OtherArray[Idx])
1290 Возвращает *this
```

<a id="sym-1210239"></a>

## TSparseArray::FElementCompareClass::FElementCompareClass

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1304 · function

```
TSparseArray::FElementCompareClass::FElementCompareClass(const PREDICATE_CLASS & InPredicate)
```

AST · строки 1304–1307

```
1305 Инициализирует — : Predicate( InPredicate )
1306 Пустое тело функции.
```

<a id="sym-1210240"></a>

## TSparseArray::FElementCompareClass::operator ()

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1309 · function

```
bool TSparseArray::FElementCompareClass::operator ()(const FElementOrFreeListLink & A,const FElementOrFreeListLink & B) const
```

AST · строки 1309–1312

```
1311 Возвращает Predicate(*(ElementType*)&A.ElementData,*(ElementType*)&B.ElementData)
```

<a id="sym-1210241"></a>

## TSparseArray::WriteMemoryImage

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1324 · function

```
void TSparseArray::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 1324–1367

```
1326 Вызывает checkf(!Writer.Is32BitTarget(), TEXT("TSparseArray does not currently support freezing for 32bits"))
1327 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
1330   Объявляет — const int32 NumElements = this->Data.Num();
1331   Если (NumElements > 0)
1333     Объявляет — const FTypeLayoutDesc& ElementTypeDesc = StaticGetTypeLayoutDesc<ElementType>();
1334     Объявляет — FMemoryImageWriter ArrayWriter = Writer.WritePointer(ElementTypeDesc);
1335     Цикл — for (int32 i = 0; i < NumElements; ++i)
1337       Объявляет — const FElementOrFreeListLink& Elem = ((const FElementOrFreeListLink*)this->Data.GetData())[i];
1338       Объявляет — const uint32 StartOffset = ArrayWriter.WriteAlignment<FElementOrFreeListLink>();
1339       Если (this->AllocationFlags[i])
1341         Вызывает ArrayWriter.WriteObject(&Elem.ElementData, ElementTypeDesc)
1343       Иначе
1345         Вызывает ArrayWriter.WriteBytes(Elem.PrevFreeIndex)
1346         Вызывает ArrayWriter.WriteBytes(Elem.NextFreeIndex)
1348       Вызывает ArrayWriter.WritePaddingToSize(StartOffset + sizeof(FElementOrFreeListLink))
1351   Иначе
1353     Вызывает Writer.WriteNullPointer()
1355   Вызывает Writer.WriteBytes(NumElements)
1356   Вызывает Writer.WriteBytes(NumElements)
1359   Вызывает this->AllocationFlags.WriteMemoryImage(Writer)
1360   Вызывает Writer.WriteBytes(this->FirstFreeIndex)
1361   Вызывает Writer.WriteBytes(this->NumFreeIndices)
1363 Иначе
1365   Вызывает Writer.WriteBytes(TSparseArray())
```

<a id="sym-1210242"></a>

## TSparseArray::CopyUnfrozen

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1369 · function

```
void TSparseArray::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

AST · строки 1369–1402

```
1371 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
1373   Объявляет — const FTypeLayoutDesc& ElementTypeDesc = StaticGetTypeLayoutDesc<ElementType>();
1374   Объявляет — TSparseArray* DstObject = (TSparseArray*)Dst;
1376   Операция — ::new((void*)&DstObject->Data) DataType()
1377   Вызывает DstObject->Data.SetNumUninitialized(this->Data.Num())
1378   Цикл — for (int32 i = 0; i < this->Data.Num(); ++i)
1380     Объявляет — const FElementOrFreeListLink& Elem = ((const FElementOrFreeListLink*)this ->Data.GetData())[i];
1381     Объявляет — FElementOrFreeListLink& DstElem = (( FElementOrFreeListLink*)DstObject->Data.GetData())[i];
1382     Если (this->AllocationFlags[i])
1384       Вызывает Context.UnfreezeObject(&Elem.ElementData, ElementTypeDesc, &DstElem.ElementData)
1386     Иначе
1388       Записывает в DstElem.PrevFreeIndex значение Elem.PrevFreeIndex
1389       Записывает в DstElem.NextFreeIndex значение Elem.NextFreeIndex
1394   Операция — ::new((void*)&DstObject->AllocationFlags) AllocationBitArrayType(this->AllocationFlags)
1395   Записывает в DstObject->FirstFreeIndex значение this->FirstFreeIndex
1396   Записывает в DstObject->NumFreeIndices значение this->NumFreeIndices
1398 Иначе
1400   Операция — ::new((void*)Dst) TSparseArray()
```

<a id="sym-1210243"></a>

## TSparseArray::AppendHash

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1404 · function

```
void TSparseArray::AppendHash(const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1404–1410

```
1406 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<ElementType>::Value)
1408   Вызывает Freeze::AppendHash(StaticGetTypeLayoutDesc<ElementType>(), LayoutParams, Hasher)
```

<a id="sym-1210244"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1416 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TSparseArray<ElementType,Allocator> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1419

```
1418 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1210245"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1422 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TSparseArray<ElementType,Allocator> & Object,void * OutDst)
```

AST · строки 1422–1426

```
1424 Вызывает Object.CopyUnfrozen(Context, OutDst)
1425 Возвращает sizeof(Object)
```

<a id="sym-1210246"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1429 · function

```
uint32 Freeze::IntrinsicAppendHash(const TSparseArray<ElementType,Allocator> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1429–1433

```
1431 Вызывает TSparseArray<ElementType, Allocator>::AppendHash(LayoutParams, Hasher)
1432 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1210247"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1441 · function

```
void * operator new(size_t Size,TSparseArray<T,Allocator> & Array)
```

AST · строки 1441–1446

```
1443 Вызывает check( Size == sizeof( T ) )
1444 Объявляет — const int32 Index = Array.AddUninitialized().Index;
1445 Возвращает &Array[ Index ]
```

<a id="sym-1210248"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1447 · function

```
void * operator new(size_t Size,TSparseArray<T,Allocator> & Array,int32 Index)
```

AST · строки 1447–1452

```
1449 Вызывает check( Size == sizeof( T ) )
1450 Вызывает Array.InsertUninitialized( Index )
1451 Возвращает &Array[ Index ]
```

<a id="sym-1210249"></a>

## TScriptSparseArray::GetScriptLayout

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1469 · function

```
FScriptSparseArrayLayout TScriptSparseArray::GetScriptLayout(int32 ElementSize,int32 ElementAlignment)
```

AST · строки 1469–1476

```
1471 Объявляет — FScriptSparseArrayLayout Result;
1472 Записывает в Result.Alignment значение FMath::Max(ElementAlignment, (int32)alignof(FFreeListLink))
1473 Записывает в Result.Size значение FMath::Max(ElementSize, (int32)sizeof (FFreeListLink))
1475 Возвращает Result
```

<a id="sym-1210250"></a>

## TScriptSparseArray::TScriptSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1478 · function

```
TScriptSparseArray::TScriptSparseArray()
```

AST · строки 1478–1482

```
1479 Инициализирует — : FirstFreeIndex(-1) , NumFreeIndices(0)
1481 Пустое тело функции.
```

<a id="sym-1210251"></a>

## TScriptSparseArray::TScriptSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1490 · function

```
TScriptSparseArray::TScriptSparseArray(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 1490–1493

```
1491 Инициализирует — : Data(Tag)
1492 Пустое тело функции.
```

<a id="sym-1210252"></a>

## TScriptSparseArray::operator ==

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1494 · function

```
bool TScriptSparseArray::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Data и правого операнда Tag.

AST · строки 1494–1497

```
1496 Возвращает Data == Tag
```

<a id="sym-1210253"></a>

## TScriptSparseArray::IsValidIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1502 · function

```
bool TScriptSparseArray::IsValidIndex(int32 Index) const
```

AST · строки 1502–1505

```
1504 Возвращает AllocationFlags.IsValidIndex(Index) && AllocationFlags[Index]
```

<a id="sym-1210254"></a>

## TScriptSparseArray::IsAllocated

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1507 · function

```
bool TScriptSparseArray::IsAllocated(int32 Index) const
```

Возвращает результат индексирования AllocationFlags значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа AllocationFlags.

AST · строки 1507–1510

```
1509 Возвращает AllocationFlags[Index]
```

<a id="sym-1210255"></a>

## TScriptSparseArray::IsEmpty

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1512 · function

```
bool TScriptSparseArray::IsEmpty() const
```

AST · строки 1512–1515

```
1514 Возвращает Data.Num() == NumFreeIndices
```

<a id="sym-1210256"></a>

## TScriptSparseArray::Num

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1517 · function

```
int32 TScriptSparseArray::Num() const
```

AST · строки 1517–1520

```
1519 Возвращает Data.Num() - NumFreeIndices
```

<a id="sym-1210257"></a>

## TScriptSparseArray::Max

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1523 · function

```
int32 TScriptSparseArray::Max() const
```

Возвращает результат Data.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1526

```
1525 Возвращает Data.Max()
```

<a id="sym-1210258"></a>

## TScriptSparseArray::NumUnchecked

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1528 · function

```
int32 TScriptSparseArray::NumUnchecked() const
```

AST · строки 1528–1531

```
1530 Возвращает Data.NumUnchecked() - NumFreeIndices
```

<a id="sym-1210259"></a>

## TScriptSparseArray::GetMaxIndex

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1534 · function

```
int32 TScriptSparseArray::GetMaxIndex() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1534–1537

```
1536 Возвращает Data.Num()
```

<a id="sym-1210260"></a>

## TScriptSparseArray::IsCompact

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1539 · function

```
bool TScriptSparseArray::IsCompact() const
```

Результат определяет оператор == для левого операнда NumFreeIndices и правого операнда 0.

AST · строки 1539–1542

```
1541 Возвращает NumFreeIndices == 0
```

<a id="sym-1210261"></a>

## TScriptSparseArray::GetData

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1544 · function

```
void * TScriptSparseArray::GetData(int32 Index,const FScriptSparseArrayLayout & Layout)
```

AST · строки 1544–1547

```
1546 Возвращает (uint8*)Data.GetData() + Layout.Size * Index
```

<a id="sym-1210262"></a>

## TScriptSparseArray::GetData

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1549 · function

```
const void * TScriptSparseArray::GetData(int32 Index,const FScriptSparseArrayLayout & Layout) const
```

AST · строки 1549–1552

```
1551 Возвращает (const uint8*)Data.GetData() + Layout.Size * Index
```

<a id="sym-1210263"></a>

## TScriptSparseArray::MoveAssign

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1554 · function

```
void TScriptSparseArray::MoveAssign(DerivedType & Other,const FScriptSparseArrayLayout & Layout)
```

AST · строки 1554–1562

```
1556 Вызывает checkSlow(this != &Other)
1557 Вызывает Empty(0, Layout)
1558 Вызывает Data.MoveAssign(Other.Data, Layout.Size, Layout.Alignment)
1559 Вызывает AllocationFlags.MoveAssign(Other.AllocationFlags)
1560 Записывает в FirstFreeIndex значение Other.FirstFreeIndex
1560 Записывает в Other.FirstFreeIndex значение 0
1561 Записывает в NumFreeIndices значение Other.NumFreeIndices
1561 Записывает в Other.NumFreeIndices значение 0
```

<a id="sym-1210264"></a>

## TScriptSparseArray::Empty

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1564 · function

```
void TScriptSparseArray::Empty(int32 Slack,const FScriptSparseArrayLayout & Layout)
```

AST · строки 1564–1571

```
1567 Вызывает Data.Empty(Slack, Layout.Size, Layout.Alignment)
1568 Записывает в FirstFreeIndex значение -1
1569 Записывает в NumFreeIndices значение 0
1570 Вызывает AllocationFlags.Empty(Slack)
```

<a id="sym-1210265"></a>

## TScriptSparseArray::AddUninitialized

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1578 · function

```
int32 TScriptSparseArray::AddUninitialized(const FScriptSparseArrayLayout & Layout)
```

AST · строки 1578–1602

```
1580 Объявляет — int32 Index;
1581 Если (NumFreeIndices)
1584   Записывает в Index значение FirstFreeIndex
1585   Записывает в FirstFreeIndex значение GetFreeListLink(FirstFreeIndex, Layout)->NextFreeIndex
1586   Операция — --NumFreeIndices
1587   Если (NumFreeIndices)
1589     Записывает в GetFreeListLink(FirstFreeIndex, Layout)->PrevFreeIndex значение -1
1592 Иначе
1595   Записывает в Index значение Data.Add(1, Layout.Size, Layout.Alignment)
1596   Вызывает AllocationFlags.Add(false)
1599 Записывает в AllocationFlags[Index] значение true
1601 Возвращает Index
```

<a id="sym-1210266"></a>

## TScriptSparseArray::RemoveAtUninitialized

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1605 · function

```
void TScriptSparseArray::RemoveAtUninitialized(const FScriptSparseArrayLayout & Layout,int32 Index,int32 Count=1)
```

AST · строки 1605–1626

```
1607 Цикл — for (; Count; --Count)
1609   Вызывает check(AllocationFlags[Index])
1612   Если (NumFreeIndices)
1614     Записывает в GetFreeListLink(FirstFreeIndex, Layout)->PrevFreeIndex значение Index
1617   Объявляет — auto* IndexData = GetFreeListLink(Index, Layout);
1618   Записывает в IndexData->PrevFreeIndex значение -1
1619   Записывает в IndexData->NextFreeIndex значение NumFreeIndices > 0 ? FirstFreeIndex : INDEX_NONE
1620   Записывает в FirstFreeIndex значение Index
1621   Операция — ++NumFreeIndices
1622   Записывает в AllocationFlags[Index] значение false
1624   Операция — ++Index
```

<a id="sym-1210267"></a>

## TScriptSparseArray::CheckConstraints

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1635 · function

```
void TScriptSparseArray::CheckConstraints()
```

AST · строки 1635–1659

```
1637 Операция — typedef TScriptSparseArray ScriptType;
1638 Операция — typedef TSparseArray<int32> RealType;
1641 Операция — static_assert(sizeof (ScriptType) == sizeof (RealType), "TScriptSparseArray's size doesn't match TSparseArray");
1642 Операция — static_assert(alignof(ScriptType) == alignof(RealType), "TScriptSparseArray's alignment doesn't match TSparseArray");
1645 Операция — static_assert(sizeof(DeclVal<ScriptType>().Data) == sizeof(DeclVal<RealType>().Data), "TScriptSparseArray's Data member size does not match TSparseArray's");
1646 Операция — static_assert(sizeof(DeclVal<ScriptType>().AllocationFlags) == sizeof(DeclVal<RealType>().AllocationFlags), "TScriptSparseArray's AllocationFlags member size does not match TSparseArray's");
1647 Операция — static_assert(sizeof(DeclVal<ScriptType>().FirstFreeIndex) == sizeof(DeclVal<RealType>().FirstFreeIndex), "TScriptSparseArray's FirstFreeIndex member size does not match TSparseArray's");
1648 Операция — static_assert(sizeof(DeclVal<ScriptType>().NumFreeIndices) == sizeof(DeclVal<RealType>().NumFreeIndices), "TScriptSparseArray's NumFreeIndices member size does not match TSparseArray's");
1651 Операция — static_assert(STRUCT_OFFSET(ScriptType, Data) == STRUCT_OFFSET(RealType, Data), "TScriptSparseArray's Data member offset does not match TSparseArray's");
1652 Операция — static_assert(STRUCT_OFFSET(ScriptType, AllocationFlags) == STRUCT_OFFSET(RealType, AllocationFlags), "TScriptSparseArray's AllocationFlags member offset does not match TSparseArray's");
1653 Операция — static_assert(STRUCT_OFFSET(ScriptType, FirstFreeIndex) == STRUCT_OFFSET(RealType, FirstFreeIndex), "TScriptSparseArray's FirstFreeIndex member offset does not match TSparseArray's");
1654 Операция — static_assert(STRUCT_OFFSET(ScriptType, NumFreeIndices) == STRUCT_OFFSET(RealType, NumFreeIndices), "TScriptSparseArray's NumFreeIndices member offset does not match TSparseArray's");
1657 Операция — static_assert(STRUCT_OFFSET(ScriptType::FFreeListLink, PrevFreeIndex) == STRUCT_OFFSET(RealType::FElementOrFreeListLink, PrevFreeIndex), "TScriptSparseArray's FFreeListLink's PrevFreeIndex member offset does not match TSparseArray's");
1658 Операция — static_assert(STRUCT_OFFSET(ScriptType::FFreeListLink, NextFreeIndex) == STRUCT_OFFSET(RealType::FElementOrFreeListLink, NextFreeIndex), "TScriptSparseArray's FFreeListLink's NextFreeIndex member offset does not match TSparseArray's");
```

<a id="sym-1210268"></a>

## TScriptSparseArray::GetFreeListLink

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1671 · function

```
UE_FORCEINLINE_HINT FFreeListLink * TScriptSparseArray::GetFreeListLink(int32 Index,const FScriptSparseArrayLayout & Layout)
```

Границы Ctags · строки 1671–1674

```
1673 Возвращает (FFreeListLink*)GetData(Index, Layout)
```

<a id="sym-1210269"></a>

## TScriptSparseArray::TScriptSparseArray

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1679 · function

```
TScriptSparseArray::TScriptSparseArray(const TScriptSparseArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1679–1679

```
1679 Вызывает check(false)
```

<a id="sym-1210270"></a>

## TScriptSparseArray::operator =

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1680 · function

```
void TScriptSparseArray::operator =(const TScriptSparseArray &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1680–1680

```
1680 Вызывает check(false)
```

<a id="sym-1210271"></a>

## operator new

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1708 · function

```
void * operator new(size_t Size,const FSparseArrayAllocationInfo & Allocation)
```

AST · строки 1708–1712

```
1710 Вызывает UE_ASSUME(Allocation.Pointer)
1711 Возвращает Allocation.Pointer
```

<a id="sym-1210272"></a>

## operator delete

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1713 · function

```
void operator delete(void *,const FSparseArrayAllocationInfo & Allocation)
```

AST · строки 1713–1715

```
1714 Пустое тело функции.
```

<a id="sym-1210273"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1719 · function

```
FArchive & operator <<(FArchive & Ar,TSparseArray<ElementType,Allocator> & Array)
```

Границы Ctags · строки 1719–1744

```
1721 Вызывает Array.CountBytes(Ar)
1722 Если ( Ar.IsLoading() )
1725   Объявляет — int32 NewNumElements = 0;
1726   Операция — Ar << NewNumElements
1727   Вызывает Array.Empty( NewNumElements )
1728   Цикл — for(int32 ElementIndex = 0;ElementIndex < NewNumElements;ElementIndex++)
1730     Операция — Ar << *::new(Array.AddUninitialized())ElementType
1733 Иначе
1736   Объявляет — int32 NewNumElements = Array.Num();
1737   Операция — Ar << NewNumElements
1738   Цикл — for(typename TSparseArray<ElementType, Allocator>::TIterator It(Array);It;++It)
1740     Операция — Ar << *It
1743 Возвращает Ar
```

<a id="sym-1210274"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseArray.h, строка 1748 · function

```
void operator <<(FStructuredArchive::FSlot Slot,TSparseArray<ElementType,Allocator> & InArray)
```

AST · строки 1748–1775

```
1750 Объявляет — int32 NumElements = InArray.Num();
1751 Объявляет — FStructuredArchive::FArray Array = Slot.EnterArray(NumElements);
1752 Если (Slot.GetUnderlyingArchive().IsLoading())
1754   Вызывает InArray.Empty(NumElements)
1756   Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
1758     Если (Slot.GetUnderlyingArchive().IsCriticalError())
1760       Завершает вызов без значения
1763     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
1764     Операция — ElementSlot << *::new(InArray.AddUninitialized())ElementType
1767 Иначе
1769   Цикл — for (typename TSparseArray<ElementType, Allocator>::TIterator It(InArray); It; ++It)
1771     Объявляет — FStructuredArchive::FSlot ElementSlot = Array.EnterElement();
1772     Операция — ElementSlot << *It
```

<a id="sym-1210275"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 82 · prototype

```
UE_FORCEINLINE_HINT  UE_TSPARSE_SET::UE_TSPARSE_SET()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210276"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 84 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(EConstEval)
```

AST · строки 84–88

```
85 Инициализирует — : Elements(ConstEval) , Hash(ConstEval)
87 Пустое тело функции.
```

<a id="sym-1210277"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 91 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::UE_TSPARSE_SET(const UE_TSPARSE_SET & Copy)
```

AST · строки 91–94

```
93 Записывает в *this значение Copy
```

<a id="sym-1210278"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 96 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::UE_TSPARSE_SET(TArrayView<const ElementType> InArrayView)
```

Передаёт управление Append с аргументами InArrayView. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Append(InArrayView)
```

<a id="sym-1210279"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 101 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::UE_TSPARSE_SET(TArray<ElementType> && InArray)
```

AST · строки 101–104

```
103 Вызывает Append(MoveTemp(InArray))
```

<a id="sym-1210280"></a>

## UE_TSPARSE_SET::~UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 107 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::~UE_TSPARSE_SET()
```

AST · строки 107–111

```
109 Вызывает UE_STATIC_ASSERT_WARN(TIsTriviallyRelocatable_V<InElementType>, "TSet can only be used with trivially relocatable types")
110 Записывает в HashSize значение 0
```

<a id="sym-1210281"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 119 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 119–122

```
120 Инициализирует — : Elements(Tag)
121 Пустое тело функции.
```

<a id="sym-1210282"></a>

## UE_TSPARSE_SET::operator ==

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 123 · function

```
bool UE_TSPARSE_SET::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Elements и правого операнда Tag.

AST · строки 123–126

```
125 Возвращает Elements == Tag
```

<a id="sym-1210283"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 132 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(const UE_TSPARSE_SET & Copy)
```

Границы Ctags · строки 132–141

```
134 Если (this != &Copy)
136   Вызывает UE::Core::Private::CopyHash(Hash, HashSize, Copy.Hash, Copy.HashSize)
138   Записывает в Elements значение Copy.Elements
140 Возвращает *this
```

<a id="sym-1210284"></a>

## UE_TSPARSE_SET::Move

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 145 · function

```
void UE_TSPARSE_SET::Move(SetType & ToSet,SetType & FromSet)
```

AST · строки 145–153

```
147 Записывает в ToSet.Elements значение (ElementArrayType&&)FromSet.Elements
149 Вызывает ToSet.Hash.MoveToEmpty(FromSet.Hash)
151 Записывает в ToSet .HashSize значение FromSet.HashSize
152 Записывает в FromSet.HashSize значение 0
```

<a id="sym-1210285"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 157 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(std::initializer_list<ElementType> InitList)
```

AST · строки 157–161

```
158 Инициализирует — : HashSize(0)
160 Вызывает Append(InitList)
```

<a id="sym-1210286"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 164 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(UE_TSPARSE_SET && Other)
```

AST · строки 164–168

```
165 Инициализирует — : HashSize(0)
167 Вызывает this->Move(*this, Other)
```

<a id="sym-1210287"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 171 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(UE_TSPARSE_SET && Other)
```

Границы Ctags · строки 171–179

```
173 Если (this != &Other)
175   Вызывает this->Move(*this, Other)
178 Возвращает *this
```

<a id="sym-1210288"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 183 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> && Other)
```

AST · строки 183–187

```
184 Инициализирует — : HashSize(0)
186 Вызывает Append(MoveTemp(Other))
```

<a id="sym-1210289"></a>

## UE_TSPARSE_SET::UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 191 · function

```
UE_TSPARSE_SET::UE_TSPARSE_SET(const UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> & Other)
```

AST · строки 191–195

```
192 Инициализирует — : HashSize(0)
194 Вызывает Append(Other)
```

<a id="sym-1210290"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 199 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> && Other)
```

Границы Ctags · строки 199–204

```
201 Вызывает Reset()
202 Вызывает Append(MoveTemp(Other))
203 Возвращает *this
```

<a id="sym-1210291"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 208 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(const UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> & Other)
```

Границы Ctags · строки 208–213

```
210 Вызывает Reset()
211 Вызывает Append(Other)
212 Возвращает *this
```

<a id="sym-1210292"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 216 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(std::initializer_list<ElementType> InitList)
```

Границы Ctags · строки 216–221

```
218 Вызывает Reset()
219 Вызывает Append(InitList)
220 Возвращает *this
```

<a id="sym-1210293"></a>

## UE_TSPARSE_SET::Empty

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 227 · function

```
void UE_TSPARSE_SET::Empty(int32 ExpectedNumElements=0)
```

AST · строки 227–247

```
230 Объявляет — const int32 DesiredHashSize = Allocator::GetNumberOfHashBuckets(ExpectedNumElements);
231 Объявляет — const bool ShouldDoRehash = ShouldRehash(ExpectedNumElements, DesiredHashSize, EAllowShrinking::Yes);
233 Если (!ShouldDoRehash)
236   Вызывает UnhashElements()
239 Вызывает Elements.Empty(ExpectedNumElements)
242 Если (ShouldDoRehash)
244   Записывает в HashSize значение DesiredHashSize
245   Вызывает Rehash()
```

<a id="sym-1210294"></a>

## UE_TSPARSE_SET::Reset

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 250 · function

```
void UE_TSPARSE_SET::Reset()
```

AST · строки 250–260

```
252 Если (Num() == 0)
254   Завершает вызов без значения
258 Вызывает UnhashElements()
259 Вызывает Elements.Reset()
```

<a id="sym-1210295"></a>

## UE_TSPARSE_SET::Shrink

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 263 · function

```
void UE_TSPARSE_SET::Shrink()
```

AST · строки 263–267

```
265 Вызывает Elements.Shrink()
266 Вызывает Relax()
```

<a id="sym-1210296"></a>

## UE_TSPARSE_SET::Compact

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 270 · function

```
void UE_TSPARSE_SET::Compact()
```

AST · строки 270–277

```
272 Если (Elements.Compact())
274   Записывает в HashSize значение Allocator::GetNumberOfHashBuckets(Elements.Num())
275   Вызывает Rehash()
```

<a id="sym-1210297"></a>

## UE_TSPARSE_SET::CompactStable

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 280 · function

```
void UE_TSPARSE_SET::CompactStable()
```

AST · строки 280–287

```
282 Если (Elements.CompactStable())
284   Записывает в HashSize значение Allocator::GetNumberOfHashBuckets(Elements.Num())
285   Вызывает Rehash()
```

<a id="sym-1210298"></a>

## UE_TSPARSE_SET::Reserve

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 290 · function

```
void UE_TSPARSE_SET::Reserve(int32 Number)
```

AST · строки 290–316

```
294 Если ((USizeType)Number > (USizeType)Elements.Num())
297   Если (Number < 0)
299     Вызывает UE::Core::Private::OnInvalidSetNum((unsigned long long)Number)
303   Вызывает Elements.Reserve(Number)
306   Объявляет — const int32 NewHashSize = Allocator::GetNumberOfHashBuckets(Number);
310   Если (!HashSize || HashSize < NewHashSize)
312     Записывает в HashSize значение NewHashSize
313     Вызывает Rehash()
```

<a id="sym-1210299"></a>

## UE_TSPARSE_SET::Relax

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 319 · function

```
UE_FORCEINLINE_HINT void UE_TSPARSE_SET::Relax()
```

AST · строки 319–322

```
321 Вызывает ConditionalRehash(Elements.Num(), EAllowShrinking::Yes)
```

<a id="sym-1210300"></a>

## UE_TSPARSE_SET::GetAllocatedSize

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 329 · function

```
UE_FORCEINLINE_HINT SIZE_T UE_TSPARSE_SET::GetAllocatedSize(void) const
```

AST · строки 329–332

```
331 Возвращает Elements.GetAllocatedSize() + Hash.GetAllocatedSize(HashSize, sizeof(FSetElementId))
```

<a id="sym-1210301"></a>

## UE_TSPARSE_SET::CountBytes

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 335 · function

```
void UE_TSPARSE_SET::CountBytes(FArchive & Ar) const
```

AST · строки 335–339

```
337 Вызывает Elements.CountBytes(Ar)
338 Вызывает Ar.CountBytes(HashSize * sizeof(int32),HashSize * sizeof(FSetElementId))
```

<a id="sym-1210302"></a>

## UE_TSPARSE_SET::IsEmpty

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 347 · function

```
bool UE_TSPARSE_SET::IsEmpty() const
```

Возвращает результат Elements.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает Elements.IsEmpty()
```

<a id="sym-1210303"></a>

## UE_TSPARSE_SET::Num

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 353 · function

```
UE_FORCEINLINE_HINT int32 UE_TSPARSE_SET::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает Elements.Num()
```

<a id="sym-1210304"></a>

## UE_TSPARSE_SET::Max

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 359 · function

```
UE_FORCEINLINE_HINT int32 UE_TSPARSE_SET::Max() const
```

Возвращает результат Elements.Max без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает Elements.Max()
```

<a id="sym-1210305"></a>

## UE_TSPARSE_SET::GetMaxIndex

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 365 · function

```
UE_FORCEINLINE_HINT int32 UE_TSPARSE_SET::GetMaxIndex() const
```

Возвращает результат Elements.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает Elements.GetMaxIndex()
```

<a id="sym-1210306"></a>

## UE_TSPARSE_SET::IsValidId

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 375 · function

```
bool UE_TSPARSE_SET::IsValidId(FSetElementId Id) const
```

AST · строки 375–382

```
377 Объявляет — SizeType Index = Id.AsInteger();
378 Возвращает Index != INDEX_NONE && Index >= 0 && Index < Elements.GetMaxIndex() && Elements.IsAllocated(Index)
```

<a id="sym-1210307"></a>

## UE_TSPARSE_SET::operator []

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 385 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TSPARSE_SET::operator [](FSetElementId Id)
```

Границы Ctags · строки 385–388

```
387 Возвращает Elements[Id.AsInteger()].Value
```

<a id="sym-1210308"></a>

## UE_TSPARSE_SET::operator []

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 391 · function

```
UE_FORCEINLINE_HINT const ElementType & UE_TSPARSE_SET::operator [](FSetElementId Id) const
```

Границы Ctags · строки 391–394

```
393 Возвращает Elements[Id.AsInteger()].Value
```

<a id="sym-1210309"></a>

## UE_TSPARSE_SET::Get

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 397 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TSPARSE_SET::Get(FSetElementId Id)
```

Границы Ctags · строки 397–400

```
399 Возвращает Elements[Id.AsInteger()].Value
```

<a id="sym-1210310"></a>

## UE_TSPARSE_SET::Get

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 403 · function

```
UE_FORCEINLINE_HINT const ElementType & UE_TSPARSE_SET::Get(FSetElementId Id) const
```

Границы Ctags · строки 403–406

```
405 Возвращает Elements[Id.AsInteger()].Value
```

<a id="sym-1210311"></a>

## UE_TSPARSE_SET::Add

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 415 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::Add(const InElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат Emplace с аргументами InElement, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает Emplace(InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1210312"></a>

## UE_TSPARSE_SET::Add

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 419 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::Add(InElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 419–422

```
421 Возвращает Emplace(MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1210313"></a>

## UE_TSPARSE_SET::FindOrAdd

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 431 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TSPARSE_SET::FindOrAdd(const InElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 431–434

```
433 Возвращает FindOrAddByHash(KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(InElement)), InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1210314"></a>

## UE_TSPARSE_SET::FindOrAdd

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 435 · function

```
UE_FORCEINLINE_HINT ElementType & UE_TSPARSE_SET::FindOrAdd(InElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 435–439

```
437 Объявляет — const uint32 KeyHash = KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(InElement));
438 Возвращает FindOrAddByHash(KeyHash, MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1210315"></a>

## UE_TSPARSE_SET::AddByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 450 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::AddByHash(uint32 KeyHash,const InElementType & InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Возвращает результат EmplaceByHash с аргументами KeyHash, InElement, bIsAlreadyInSetPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает EmplaceByHash(KeyHash, InElement, bIsAlreadyInSetPtr)
```

<a id="sym-1210316"></a>

## UE_TSPARSE_SET::AddByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 454 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::AddByHash(uint32 KeyHash,InElementType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 454–457

```
456 Возвращает EmplaceByHash(KeyHash, MoveTempIfPossible(InElement), bIsAlreadyInSetPtr)
```

<a id="sym-1210317"></a>

## UE_TSPARSE_SET::FindOrAddByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 469 · function

```
ElementType & UE_TSPARSE_SET::FindOrAddByHash(uint32 KeyHash,ElementReferenceType && InElement,bool * bIsAlreadyInSetPtr=nullptr)
```

Границы Ctags · строки 469–487

```
471 Объявляет — SizeType ExistingIndex = FindIndexByHash(KeyHash, KeyFuncs::GetSetKey(InElement));
472 Объявляет — bool bIsAlreadyInSet = ExistingIndex != INDEX_NONE;
473 Если (bIsAlreadyInSetPtr)
475   Записывает в *bIsAlreadyInSetPtr значение bIsAlreadyInSet
477 Если (bIsAlreadyInSet)
479   Возвращает Elements[ExistingIndex].Value
483 Объявляет — FSparseArrayAllocationInfo ElementAllocation = Elements.AddUninitialized();
484 Объявляет — SetElementType& Element = *new (ElementAllocation) SetElementType(Forward<ElementReferenceType>(InElement));
485 Вызывает RehashOrLink(KeyHash, Element, ElementAllocation.Index)
486 Возвращает Element.Value
```

<a id="sym-1210318"></a>

## UE_TSPARSE_SET::TryReplaceExisting

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 490 · function

```
bool UE_TSPARSE_SET::TryReplaceExisting(uint32 KeyHash,SetElementType & Element,SizeType & InOutElementIndex,bool * bIsAlreadyInSetPtr)
```

AST · строки 490–520

```
492 Объявляет — bool bIsAlreadyInSet = false;
493 Если (!KeyFuncs::bAllowDuplicateKeys)
498   Если (Elements.Num() != 1)
500     Объявляет — SizeType ExistingIndex = FindIndexByHash(KeyHash, KeyFuncs::GetSetKey(Element.Value));
501     Записывает в bIsAlreadyInSet значение ExistingIndex != INDEX_NONE
502     Если (bIsAlreadyInSet)
505       Вызывает MoveByRelocate(Elements[ExistingIndex].Value, Element.Value)
508       Вызывает Elements.RemoveAtUninitialized(InOutElementIndex)
511       Записывает в InOutElementIndex значение ExistingIndex
515 Если (bIsAlreadyInSetPtr)
517   Записывает в *bIsAlreadyInSetPtr значение bIsAlreadyInSet
519 Возвращает bIsAlreadyInSet
```

<a id="sym-1210319"></a>

## UE_TSPARSE_SET::RehashOrLink

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 522 · function

```
void UE_TSPARSE_SET::RehashOrLink(uint32 KeyHash,SetElementType & Element,SizeType ElementIndex)
```

AST · строки 522–530

```
525 Если (!ConditionalRehash(Elements.Num(), EAllowShrinking::No))
528   Вызывает LinkElement(ElementIndex, Element, KeyHash)
```

<a id="sym-1210320"></a>

## UE_TSPARSE_SET::Emplace

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 541 · function

```
FSetElementId UE_TSPARSE_SET::Emplace(ArgType && Arg,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 541–555

```
544 Объявляет — FSparseArrayAllocationInfo ElementAllocation = Elements.AddUninitialized();
545 Объявляет — SetElementType& Element = *new (ElementAllocation) SetElementType(Forward<ArgType>(Arg));
547 Объявляет — SizeType NewHashIndex = ElementAllocation.Index;
549 Объявляет — uint32 KeyHash = KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(Element.Value));
550 Если (!TryReplaceExisting(KeyHash, Element, NewHashIndex, bIsAlreadyInSetPtr))
552   Вызывает RehashOrLink(KeyHash, Element, NewHashIndex)
554 Возвращает FSetElementId::FromInteger(NewHashIndex)
```

<a id="sym-1210321"></a>

## UE_TSPARSE_SET::Emplace

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 565 · function

```
TPair<FSetElementId,bool> UE_TSPARSE_SET::Emplace(EInPlace,ArgTypes &&...InArgs)
```

AST · строки 565–581

```
568 Объявляет — FSparseArrayAllocationInfo ElementAllocation = Elements.AddUninitialized();
569 Объявляет — SetElementType& Element = *new (ElementAllocation) SetElementType(Forward<ArgTypes>(InArgs)...);
571 Объявляет — SizeType NewHashIndex = ElementAllocation.Index;
572 Объявляет — const uint32 KeyHash = KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(Element.Value));
574 Объявляет — bool bAlreadyInSet = false;
575 Если (!TryReplaceExisting(KeyHash, Element, NewHashIndex, &bAlreadyInSet))
577   Вызывает RehashOrLink(KeyHash, Element, NewHashIndex)
580 Возвращает TPair<FSetElementId, bool>(FSetElementId::FromInteger(NewHashIndex), bAlreadyInSet)
```

<a id="sym-1210322"></a>

## UE_TSPARSE_SET::EmplaceByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 593 · function

```
FSetElementId UE_TSPARSE_SET::EmplaceByHash(uint32 KeyHash,ArgType && Args,bool * bIsAlreadyInSetPtr=nullptr)
```

AST · строки 593–606

```
596 Объявляет — FSparseArrayAllocationInfo ElementAllocation = Elements.AddUninitialized();
597 Объявляет — SetElementType& Element = *new (ElementAllocation) SetElementType(Forward<ArgType>(Args));
599 Объявляет — SizeType NewHashIndex = ElementAllocation.Index;
601 Если (!TryReplaceExisting(KeyHash, Element, NewHashIndex, bIsAlreadyInSetPtr))
603   Вызывает RehashOrLink(KeyHash, Element, NewHashIndex)
605 Возвращает FSetElementId::FromInteger(NewHashIndex)
```

<a id="sym-1210323"></a>

## UE_TSPARSE_SET::EmplaceByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 618 · function

```
TPair<FSetElementId,bool> UE_TSPARSE_SET::EmplaceByHash(EInPlace,uint32 KeyHash,ArgTypes &&...InArgs)
```

AST · строки 618–631

```
621 Объявляет — FSparseArrayAllocationInfo ElementAllocation = Elements.AddUninitialized();
622 Объявляет — SetElementType& Element = *new (ElementAllocation) SetElementType(Forward<ArgTypes>(InArgs)...);
624 Объявляет — SizeType NewHashIndex = ElementAllocation.Index;
625 Объявляет — bool bAlreadyInSet = false;
626 Если (!TryReplaceExisting(KeyHash, Element, NewHashIndex, &bAlreadyInSet))
628   Вызывает RehashOrLink(KeyHash, Element, NewHashIndex)
630 Возвращает TPair<FSetElementId, bool>(FSetElementId::FromInteger(NewHashIndex), bAlreadyInSet)
```

<a id="sym-1210324"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 633 · function

```
void UE_TSPARSE_SET::Append(TArrayView<const ElementType> InElements)
```

AST · строки 633–640

```
635 Вызывает Reserve(Elements.Num() + InElements.Num())
636 Перебор — for (const ElementType& Element : InElements)
638   Вызывает Add(Element)
```

<a id="sym-1210325"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 643 · function

```
void UE_TSPARSE_SET::Append(TArray<ElementType,ArrayAllocator> && InElements)
```

AST · строки 643–651

```
645 Вызывает Reserve(Elements.Num() + InElements.Num())
646 Перебор — for (ElementType& Element : InElements)
648   Вызывает Add(MoveTempIfPossible(Element))
650 Вызывает InElements.Reset()
```

<a id="sym-1210326"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 658 · function

```
void UE_TSPARSE_SET::Append(const UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> & OtherSet)
```

AST · строки 658–665

```
660 Вызывает Reserve(Elements.Num() + OtherSet.Num())
661 Перебор — for (const ElementType& Element : OtherSet)
663   Вызывает Add(Element)
```

<a id="sym-1210327"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 668 · function

```
void UE_TSPARSE_SET::Append(UE_TSPARSE_SET<ElementType,KeyFuncs,OtherAllocator> && OtherSet)
```

AST · строки 668–676

```
670 Вызывает Reserve(Elements.Num() + OtherSet.Num())
671 Перебор — for (ElementType& Element : OtherSet)
673   Вызывает Add(MoveTempIfPossible(Element))
675 Вызывает OtherSet.Reset()
```

<a id="sym-1210328"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 678 · function

```
void UE_TSPARSE_SET::Append(std::initializer_list<ElementType> InitList)
```

AST · строки 678–685

```
680 Вызывает Reserve(Elements.Num() + (int32)InitList.size())
681 Перебор — for (const ElementType& Element : InitList)
683   Вызывает Add(Element)
```

<a id="sym-1210329"></a>

## UE_TSPARSE_SET::RemoveByIndex

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 688 · function

```
void UE_TSPARSE_SET::RemoveByIndex(SizeType ElementIndex)
```

AST · строки 688–713

```
690 Вызывает checkf(Elements.IsValidIndex(ElementIndex), TEXT("Invalid ElementIndex passed to UE_TSPARSE_SET::RemoveByIndex"))
692 Объявляет — const SetElementType& ElementBeingRemoved = Elements[ElementIndex];
695 Объявляет — FSetElementId* HashPtr = Hash.GetAllocation();
696 Объявляет — FSetElementId* NextElementIndexIter = &HashPtr[ElementBeingRemoved.HashIndex];
697 Цикл — for (;;)
699   Объявляет — SizeType NextElementIndex = NextElementIndexIter->AsInteger();
700   Вызывает checkf(NextElementIndex != INDEX_NONE, TEXT("Corrupt hash"))
702   Если (NextElementIndex == ElementIndex)
704     Записывает в *NextElementIndexIter значение ElementBeingRemoved.HashNextId
705     Выходит из ближайшего цикла или switch — break;
708   Записывает в NextElementIndexIter значение &Elements[NextElementIndex].HashNextId
712 Вызывает Elements.RemoveAt(ElementIndex)
```

<a id="sym-1210330"></a>

## UE_TSPARSE_SET::Remove

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 720 · function

```
void UE_TSPARSE_SET::Remove(FSetElementId ElementId)
```

AST · строки 720–723

```
722 Вызывает RemoveByIndex(ElementId.AsInteger())
```

<a id="sym-1210331"></a>

## UE_TSPARSE_SET::RemoveStable

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 729 · function

```
void UE_TSPARSE_SET::RemoveStable(FSetElementId ElementId)
```

AST · строки 729–733

```
731 Вызывает Remove(ElementId)
732 Вызывает CompactStable()
```

<a id="sym-1210332"></a>

## UE_TSPARSE_SET::FindIndexByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 742 · function

```
SizeType UE_TSPARSE_SET::FindIndexByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 742–766

```
744 Если (Elements.Num() == 0)
746   Возвращает INDEX_NONE
749 Объявляет — FSetElementId* HashPtr = Hash.GetAllocation();
750 Объявляет — SizeType ElementIndex = HashPtr[KeyHash & (HashSize - 1)].AsInteger();
751 Цикл — for (;;)
753   Если (ElementIndex == INDEX_NONE)
755     Возвращает INDEX_NONE
758   Если (KeyFuncs::Matches(KeyFuncs::GetSetKey(Elements[ElementIndex].Value), Key))
761     Возвращает ElementIndex
764   Записывает в ElementIndex значение Elements[ElementIndex].HashNextId.AsInteger()
```

<a id="sym-1210333"></a>

## UE_TSPARSE_SET::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 774 · function

```
ElementType * UE_TSPARSE_SET::FindArbitraryElement()
```

AST · строки 774–780

```
778 Объявляет — int32 Result = Elements.FindArbitraryElementIndex();
779 Возвращает (Result != INDEX_NONE) ? &Elements[Result].Value : nullptr
```

<a id="sym-1210334"></a>

## UE_TSPARSE_SET::FindArbitraryElement

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 781 · function

```
const ElementType * UE_TSPARSE_SET::FindArbitraryElement() const
```

AST · строки 781–784

```
783 Возвращает const_cast<UE_TSPARSE_SET*>(this)->FindArbitraryElement()
```

<a id="sym-1210335"></a>

## UE_TSPARSE_SET::FindId

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 791 · function

```
FSetElementId UE_TSPARSE_SET::FindId(KeyInitType Key) const
```

AST · строки 791–794

```
793 Возвращает FSetElementId::FromInteger(FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key))
```

<a id="sym-1210336"></a>

## UE_TSPARSE_SET::FindIdByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 802 · function

```
FSetElementId UE_TSPARSE_SET::FindIdByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST с фрагментами · строки 802–810

```
804 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations warnings to stop warnings being thrown by our check macro. checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key));
807 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FSetElementId::FromInteger(FindIndexByHash(KeyHash, Key));
```

<a id="sym-1210337"></a>

## UE_TSPARSE_SET::Find

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 817 · function

```
ElementType * UE_TSPARSE_SET::Find(KeyInitType Key)
```

AST · строки 817–828

```
819 Объявляет — SizeType ElementIndex = FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key);
820 Если (ElementIndex != INDEX_NONE)
822   Возвращает &Elements[ElementIndex].Value
824 Иначе
826   Возвращает nullptr
```

<a id="sym-1210338"></a>

## UE_TSPARSE_SET::Find

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 835 · function

```
UE_FORCEINLINE_HINT const ElementType * UE_TSPARSE_SET::Find(KeyInitType Key) const
```

AST · строки 835–838

```
837 Возвращает const_cast<UE_TSPARSE_SET*>(this)->Find(Key)
```

<a id="sym-1210339"></a>

## UE_TSPARSE_SET::FindByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 846 · function

```
ElementType * UE_TSPARSE_SET::FindByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 846–857

```
848 Объявляет — SizeType ElementIndex = FindIndexByHash(KeyHash, Key);
849 Если (ElementIndex != INDEX_NONE)
851   Возвращает &Elements[ElementIndex].Value
853 Иначе
855   Возвращает nullptr
```

<a id="sym-1210340"></a>

## UE_TSPARSE_SET::FindByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 860 · function

```
const ElementType * UE_TSPARSE_SET::FindByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST · строки 860–863

```
862 Возвращает const_cast<UE_TSPARSE_SET*>(this)->FindByHash(KeyHash, Key)
```

<a id="sym-1210341"></a>

## UE_TSPARSE_SET::RemoveImpl

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 867 · function

```
int32 UE_TSPARSE_SET::RemoveImpl(uint32 KeyHash,const ComparableKey & Key)
```

AST · строки 867–897

```
869 Объявляет — int32 NumRemovedElements = 0;
871 Объявляет — FSetElementId* NextElementId = &GetTypedHash(KeyHash);
872 Цикл с условием — while (NextElementId->IsValidId())
874   Объявляет — const int32 ElementIndex = NextElementId->AsInteger();
875   Объявляет — SetElementType& Element = Elements[ElementIndex];
877   Если (KeyFuncs::Matches(KeyFuncs::GetSetKey(Element.Value), Key))
881     Вызывает RemoveByIndex(ElementIndex)
882     Операция — NumRemovedElements++
884     Если (!KeyFuncs::bAllowDuplicateKeys)
887       Выходит из ближайшего цикла или switch — break;
890   Иначе
892     Записывает в NextElementId значение &Element.HashNextId
896 Возвращает NumRemovedElements
```

<a id="sym-1210342"></a>

## UE_TSPARSE_SET::Remove

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 905 · function

```
int32 UE_TSPARSE_SET::Remove(KeyInitType Key)
```

AST · строки 905–913

```
907 Если (Elements.Num())
909   Возвращает RemoveImpl(KeyFuncs::GetKeyHash(Key), Key)
912 Возвращает 0
```

<a id="sym-1210343"></a>

## UE_TSPARSE_SET::RemoveStable

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 919 · function

```
int32 UE_TSPARSE_SET::RemoveStable(KeyInitType Key)
```

AST · строки 919–930

```
921 Объявляет — int32 Result = 0;
923 Если (Elements.Num())
925   Записывает в Result значение RemoveImpl(KeyFuncs::GetKeyHash(Key), Key)
926   Вызывает CompactStable()
929 Возвращает Result
```

<a id="sym-1210344"></a>

## UE_TSPARSE_SET::RemoveByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 940 · function

```
int32 UE_TSPARSE_SET::RemoveByHash(uint32 KeyHash,const ComparableKey & Key)
```

AST с фрагментами · строки 940–953

```
942 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations warnings to stop warnings being thrown by our check macro. checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key));
945 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Elements.Num())
949 Возвращает RemoveImpl(KeyHash, Key)
952 Возвращает 0
```

<a id="sym-1210345"></a>

## UE_TSPARSE_SET::Contains

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 960 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::Contains(KeyInitType Key) const
```

AST · строки 960–963

```
962 Возвращает FindIndexByHash(KeyFuncs::GetKeyHash(Key), Key) != INDEX_NONE
```

<a id="sym-1210346"></a>

## UE_TSPARSE_SET::ContainsByHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 971 · function

```
bool UE_TSPARSE_SET::ContainsByHash(uint32 KeyHash,const ComparableKey & Key) const
```

AST с фрагментами · строки 971–979

```
973 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Disable deprecations warnings to stop warnings being thrown by our check macro. checkSlow(KeyHash == KeyFuncs::GetKeyHash(Key));
976 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return FindIndexByHash(KeyHash, Key) != INDEX_NONE;
```

<a id="sym-1210347"></a>

## UE_TSPARSE_SET::Sort

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 985 · function

```
void UE_TSPARSE_SET::Sort(const PREDICATE_CLASS & Predicate)
```

AST · строки 985–992

```
988 Вызывает Elements.Sort( FElementCompareClass< PREDICATE_CLASS >( Predicate ) )
991 Вызывает Rehash()
```

<a id="sym-1210348"></a>

## UE_TSPARSE_SET::StableSort

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 998 · function

```
void UE_TSPARSE_SET::StableSort(const PREDICATE_CLASS & Predicate)
```

AST · строки 998–1005

```
1001 Вызывает Elements.StableSort(FElementCompareClass< PREDICATE_CLASS >(Predicate))
1004 Вызывает Rehash()
```

<a id="sym-1210349"></a>

## UE_TSPARSE_SET::SortFreeList

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1012 · function

```
void UE_TSPARSE_SET::SortFreeList()
```

Передаёт управление Elements.SortFreeList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1012–1015

```
1014 Вызывает Elements.SortFreeList()
```

<a id="sym-1210350"></a>

## UE_TSPARSE_SET::Dump

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1021 · function

```
void UE_TSPARSE_SET::Dump(FOutputDevice & Ar)
```

AST · строки 1021–1037

```
1023 Вызывает Ar.Logf( TEXT("UE_TSPARSE_SET: %i elements, %i hash slots"), Elements.Num(), HashSize )
1024 Цикл — for (int32 HashIndex = 0, LocalHashSize = HashSize; HashIndex < LocalHashSize; ++HashIndex)
1027   Объявляет — int32 NumElementsInBucket = 0;
1028   Цикл — for(FSetElementId ElementId = GetTypedHash(HashIndex); ElementId.IsValidId(); ElementId = Elements[ElementId.AsInteger()].HashNextId)
1032     Операция — NumElementsInBucket++
1035   Вызывает Ar.Logf(TEXT("   Hash[%i] = %i"),HashIndex,NumElementsInBucket)
```

<a id="sym-1210351"></a>

## UE_TSPARSE_SET::VerifyHashElementsKey

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1039 · function

```
bool UE_TSPARSE_SET::VerifyHashElementsKey(KeyInitType Key) const
```

AST · строки 1039–1058

```
1041 Объявляет — bool bResult=true;
1042 Если (Elements.Num())
1046   Объявляет — FSetElementId ElementId = GetTypedHash(KeyFuncs::GetKeyHash(Key));
1047   Цикл с условием — while( ElementId.IsValidId() )
1049     Если ( !IsValidId(ElementId) )
1051       Записывает в bResult значение false
1052       Выходит из ближайшего цикла или switch — break;
1054     Записывает в ElementId значение Elements[ElementId.AsInteger()].HashNextId
1057 Возвращает bResult
```

<a id="sym-1210352"></a>

## UE_TSPARSE_SET::DumpHashElements

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1060 · function

```
void UE_TSPARSE_SET::DumpHashElements(FOutputDevice & Ar)
```

AST · строки 1060–1082

```
1062 Цикл — for (int32 HashIndex = 0, LocalHashSize = HashSize; HashIndex < LocalHashSize; ++HashIndex)
1064   Вызывает Ar.Logf(TEXT("   Hash[%i]"),HashIndex)
1068   Объявляет — FSetElementId ElementId = GetTypedHash(HashIndex);
1069   Цикл с условием — while( ElementId.IsValidId() )
1071     Если ( !IsValidId(ElementId) )
1073       Вызывает Ar.Logf(TEXT("		!!INVALID!! ElementId = %d"),ElementId.AsInteger())
1075     Иначе
1077       Вызывает Ar.Logf(TEXT("		VALID ElementId = %d"),ElementId.AsInteger())
1079     Записывает в ElementId значение Elements[ElementId].HashNextId
```

<a id="sym-1210353"></a>

## UE_TSPARSE_SET::Intersect

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1085 · function

```
UE_TSPARSE_SET UE_TSPARSE_SET::Intersect(const UE_TSPARSE_SET & OtherSet) const
```

AST · строки 1085–1102

```
1087 Объявляет — const bool bOtherSmaller = (Num() > OtherSet.Num());
1088 Объявляет — const UE_TSPARSE_SET& A = (bOtherSmaller ? OtherSet : *this);
1089 Объявляет — const UE_TSPARSE_SET& B = (bOtherSmaller ? *this : OtherSet);
1091 Объявляет — UE_TSPARSE_SET Result;
1092 Вызывает Result.Reserve(A.Num())
1094 Цикл — for(TConstIterator SetIt(A);SetIt;++SetIt)
1096   Если (B.Contains(KeyFuncs::GetSetKey(*SetIt)))
1098     Вызывает Result.Add(*SetIt)
1101 Возвращает Result
```

<a id="sym-1210354"></a>

## UE_TSPARSE_SET::Union

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1105 · function

```
UE_TSPARSE_SET UE_TSPARSE_SET::Union(const UE_TSPARSE_SET & OtherSet) const
```

AST · строки 1105–1119

```
1107 Объявляет — UE_TSPARSE_SET Result;
1108 Вызывает Result.Reserve(Num() + OtherSet.Num())
1110 Цикл — for(TConstIterator SetIt(*this);SetIt;++SetIt)
1112   Вызывает Result.Add(*SetIt)
1114 Цикл — for(TConstIterator SetIt(OtherSet);SetIt;++SetIt)
1116   Вызывает Result.Add(*SetIt)
1118 Возвращает Result
```

<a id="sym-1210355"></a>

## UE_TSPARSE_SET::Difference

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1122 · function

```
UE_TSPARSE_SET UE_TSPARSE_SET::Difference(const UE_TSPARSE_SET & OtherSet) const
```

AST · строки 1122–1135

```
1124 Объявляет — UE_TSPARSE_SET Result;
1125 Вызывает Result.Reserve(Num())
1127 Цикл — for(TConstIterator SetIt(*this);SetIt;++SetIt)
1129   Если (!OtherSet.Contains(KeyFuncs::GetSetKey(*SetIt)))
1131     Вызывает Result.Add(*SetIt)
1134 Возвращает Result
```

<a id="sym-1210356"></a>

## UE_TSPARSE_SET::SymmetricDifference

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1138 · function

```
UE_TSPARSE_SET UE_TSPARSE_SET::SymmetricDifference(const UE_TSPARSE_SET & OtherSet) const
```

AST · строки 1138–1162

```
1140 Объявляет — UE_TSPARSE_SET Result;
1141 Вызывает Result.Reserve(Num() + OtherSet.Num())
1144 Цикл — for(TConstIterator SetIt(*this);SetIt;++SetIt)
1146   Если (!OtherSet.Contains(KeyFuncs::GetSetKey(*SetIt)))
1148     Вызывает Result.Add(*SetIt)
1153 Цикл — for(TConstIterator SetIt(OtherSet);SetIt;++SetIt)
1155   Если (!this->Contains(KeyFuncs::GetSetKey(*SetIt)))
1157     Вызывает Result.Add(*SetIt)
1161 Возвращает Result
```

<a id="sym-1210357"></a>

## UE_TSPARSE_SET::Includes

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1171 · function

```
bool UE_TSPARSE_SET::Includes(const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & OtherSet) const
```

AST · строки 1171–1191

```
1173 Объявляет — bool bIncludesSet = true;
1174 Если (OtherSet.Num() <= Num())
1176   Цикл — for(TConstIterator OtherSetIt(OtherSet); OtherSetIt; ++OtherSetIt)
1178     Если (!Contains(KeyFuncs::GetSetKey(*OtherSetIt)))
1180       Записывает в bIncludesSet значение false
1181       Выходит из ближайшего цикла или switch — break;
1185 Иначе
1188   Записывает в bIncludesSet значение false
1190 Возвращает bIncludesSet
```

<a id="sym-1210358"></a>

## UE_TSPARSE_SET::Array

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1194 · function

```
TArray<ElementType> UE_TSPARSE_SET::Array() const
```

AST · строки 1194–1203

```
1196 Объявляет — TArray<ElementType> Result;
1197 Вызывает Result.Reserve(Num())
1198 Цикл — for(TConstIterator SetIt(*this);SetIt;++SetIt)
1200   Вызывает Result.Add(*SetIt)
1202 Возвращает Result
```

<a id="sym-1210359"></a>

## UE_TSPARSE_SET::CheckAddress

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1211 · function

```
UE_FORCEINLINE_HINT void UE_TSPARSE_SET::CheckAddress(const ElementType * Addr) const
```

Передаёт управление Elements.CheckAddress с аргументами Addr. Сам вызов записан как отдельная инструкция.

AST · строки 1211–1214

```
1213 Вызывает Elements.CheckAddress(Addr)
```

<a id="sym-1210360"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1227 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(UE_TSPARSE_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,Allocator> && Other)
```

Границы Ctags · строки 1227–1233

```
1229 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
1230 Вызывает Reset()
1231 Вызывает Append(MoveTemp(Other))
1232 Возвращает *this
```

<a id="sym-1210361"></a>

## UE_TSPARSE_SET::operator =

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1248 · function

```
UE_TSPARSE_SET & UE_TSPARSE_SET::operator =(const UE_TSPARSE_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,OtherAllocator> & Other)
```

Границы Ctags · строки 1248–1254

```
1250 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
1251 Вызывает Reset()
1252 Вызывает Append(Other)
1253 Возвращает *this
```

<a id="sym-1210362"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1267 · function

```
void UE_TSPARSE_SET::Append(const UE_TSPARSE_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,OtherAllocator> & OtherSet)
```

AST · строки 1267–1275

```
1269 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
1270 Вызывает Reserve(Elements.Num() + OtherSet.Num())
1271 Перебор — for (const ElementType& Element : OtherSet)
1273   Вызывает Add(Element)
```

<a id="sym-1210363"></a>

## UE_TSPARSE_SET::Append

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1287 · function

```
void UE_TSPARSE_SET::Append(UE_TSPARSE_SET<typename TContainerElementTypeCompatibility<ElementType>::CopyFromOtherType,OtherKeyFuncs,Allocator> && OtherSet)
```

AST · строки 1287–1296

```
1289 Вызывает TContainerElementTypeCompatibility<ElementType>::CopyingFromOtherType()
1290 Вызывает Reserve(Elements.Num() + OtherSet.Num())
1291 Перебор — for (ElementType& Element : OtherSet)
1293   Вызывает Add(MoveTempIfPossible(Element))
1295 Вызывает OtherSet.Reset()
```

<a id="sym-1210364"></a>

## UE_TSPARSE_SET::FElementCompareClass::FElementCompareClass

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1306 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::FElementCompareClass::FElementCompareClass(const PREDICATE_CLASS & InPredicate)
```

Границы Ctags · строки 1306–1309

```
1308 Пустое тело функции.
```

<a id="sym-1210365"></a>

## UE_TSPARSE_SET::FElementCompareClass::operator ()

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1311 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::FElementCompareClass::operator ()(const SetElementType & A,const SetElementType & B) const
```

Возвращает результат Predicate с аргументами  A.Value, B.Value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1311–1314

```
1313 Возвращает Predicate( A.Value, B.Value )
```

<a id="sym-1210366"></a>

## UE_TSPARSE_SET::WriteMemoryImage

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1326 · function

```
void UE_TSPARSE_SET::WriteMemoryImage(FMemoryImageWriter & Writer) const
```

AST · строки 1326–1339

```
1328 Вызывает checkf(!Writer.Is32BitTarget(), TEXT("UE_TSPARSE_SET does not currently support freezing for 32bits"))
1329 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<InElementType>::Value)
1331   Вызывает this->Elements.WriteMemoryImage(Writer)
1332   Вызывает this->Hash.WriteMemoryImage(Writer, StaticGetTypeLayoutDesc<FSetElementId>(), this->HashSize)
1333   Вызывает Writer.WriteBytes(this->HashSize)
1335 Иначе
1337   Вызывает Writer.WriteBytes(UE_TSPARSE_SET())
```

<a id="sym-1210367"></a>

## UE_TSPARSE_SET::CopyUnfrozen

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1341 · function

```
void UE_TSPARSE_SET::CopyUnfrozen(const FMemoryUnfreezeContent & Context,void * Dst) const
```

AST · строки 1341–1357

```
1343 Если (TAllocatorTraits<Allocator>::SupportsFreezeMemoryImage && THasTypeLayout<InElementType>::Value)
1345   Объявляет — UE_TSPARSE_SET* DstObject = static_cast<UE_TSPARSE_SET*>(Dst);
1346   Вызывает this->Elements.CopyUnfrozen(Context, &DstObject->Elements)
1348   Операция — ::new((void*)&DstObject->Hash) HashType()
1349   Вызывает DstObject->Hash.ResizeAllocation(0, this->HashSize, sizeof(FSetElementId))
1350   Вызывает FMemory::Memcpy(DstObject->Hash.GetAllocation(), this->Hash.GetAllocation(), sizeof(FSetElementId) * this->HashSize)
1351   Записывает в DstObject->HashSize значение this->HashSize
1353 Иначе
1355   Операция — ::new(Dst) UE_TSPARSE_SET()
```

<a id="sym-1210368"></a>

## UE_TSPARSE_SET::AppendHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1359 · function

```
void UE_TSPARSE_SET::AppendHash(const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

Передаёт управление ElementArrayType::AppendHash с аргументами LayoutParams, Hasher. Сам вызов записан как отдельная инструкция.

AST · строки 1359–1362

```
1361 Вызывает ElementArrayType::AppendHash(LayoutParams, Hasher)
```

<a id="sym-1210369"></a>

## UE_TSPARSE_SET::GetTypedHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1366 · function

```
UE_FORCEINLINE_HINT FSetElementId & UE_TSPARSE_SET::GetTypedHash(int32 HashIndex) const
```

Границы Ctags · строки 1366–1369

```
1368 Возвращает ((FSetElementId*)Hash.GetAllocation())[HashIndex & (HashSize - 1)]
```

<a id="sym-1210370"></a>

## UE_TSPARSE_SET::LinkElement

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1372 · function

```
void UE_TSPARSE_SET::LinkElement(SizeType ElementIndex,const SetElementType & Element,uint32 KeyHash) const
```

AST · строки 1372–1381

```
1375 Записывает в Element.HashIndex значение KeyHash & (HashSize - 1)
1378 Объявляет — FSetElementId& TypedHash = GetTypedHash(Element.HashIndex);
1379 Записывает в Element.HashNextId значение TypedHash
1380 Записывает в TypedHash значение FSetElementId::FromInteger(ElementIndex)
```

<a id="sym-1210371"></a>

## UE_TSPARSE_SET::HashElement

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1384 · function

```
UE_FORCEINLINE_HINT void UE_TSPARSE_SET::HashElement(SizeType ElementIndex,const SetElementType & Element) const
```

AST · строки 1384–1387

```
1386 Вызывает LinkElement(ElementIndex, Element, KeyFuncs::GetKeyHash(KeyFuncs::GetSetKey(Element.Value)))
```

<a id="sym-1210372"></a>

## UE_TSPARSE_SET::UnhashElements

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1390 · function

```
void UE_TSPARSE_SET::UnhashElements()
```

AST · строки 1390–1408

```
1392 Объявляет — FSetElementId* HashPtr = Hash.GetAllocation();
1395 Если (Num() < (HashSize / UE_SET_UNHASH_THRESHOLD_STORED_KEY))
1398   Перебор — for (const SetElementType& Element: Elements)
1400     Записывает в HashPtr[Element.HashIndex] значение FSetElementId()
1403 Иначе
1405   Операция — static_assert(FSetElementId().AsInteger() == -1);
1406   Вызывает FMemory::Memset(HashPtr, 0xFF, HashSize * sizeof(FSetElementId))
```

<a id="sym-1210373"></a>

## UE_TSPARSE_SET::ShouldRehash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1417 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::ShouldRehash(int32 NumHashedElements,int32 DesiredHashSize,EAllowShrinking AllowShrinking) const
```

AST · строки 1417–1422

```
1421 Возвращает ((NumHashedElements > 0 && HashSize < DesiredHashSize) || (AllowShrinking == EAllowShrinking::Yes && HashSize > DesiredHashSize))
```

<a id="sym-1210374"></a>

## UE_TSPARSE_SET::ConditionalRehash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1430 · function

```
bool UE_TSPARSE_SET::ConditionalRehash(int32 NumHashedElements,EAllowShrinking AllowShrinking)
```

AST · строки 1430–1443

```
1433 Объявляет — const int32 DesiredHashSize = Allocator::GetNumberOfHashBuckets(NumHashedElements);
1435 Если (ShouldRehash(NumHashedElements, DesiredHashSize, AllowShrinking))
1437   Записывает в HashSize значение DesiredHashSize
1438   Вызывает Rehash()
1439   Возвращает true
1442 Возвращает false
```

<a id="sym-1210375"></a>

## UE_TSPARSE_SET::Rehash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1446 · function

```
void UE_TSPARSE_SET::Rehash()
```

AST · строки 1446–1458

```
1448 Вызывает UE::Core::Private::Rehash(Hash, HashSize)
1450 Если (HashSize)
1453   Цикл — for(typename ElementArrayType::TConstIterator ElementIt(Elements);ElementIt;++ElementIt)
1455     Вызывает HashElement(ElementIt.GetIndex(), *ElementIt)
```

<a id="sym-1210376"></a>

## UE_TSPARSE_SET::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1475 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::TBaseIterator::TBaseIterator(SetType & InSet)
```

Границы Ctags · строки 1475–1482

```
1481 Пустое тело функции.
```

<a id="sym-1210377"></a>

## UE_TSPARSE_SET::TBaseIterator::TBaseIterator

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1484 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::TBaseIterator::TBaseIterator(SetType & InSet,const ElementItType & InElementIt)
```

Границы Ctags · строки 1484–1491

```
1490 Пустое тело функции.
```

<a id="sym-1210378"></a>

## UE_TSPARSE_SET::TBaseIterator::operator ++

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1494 · function

```
UE_FORCEINLINE_HINT TBaseIterator & UE_TSPARSE_SET::TBaseIterator::operator ++()
```

Границы Ctags · строки 1494–1504

```
1496 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1497   Объявляет — const int32 SetNum = Set.Num();
1498   Вызывает ensureMsgf(SetNum >= InitialNum, TEXT("Sets/Maps should never have elements removed during iteration outside of Iterator.RemoveCurrent(). InitialNum %d CurrentNum %d"), InitialNum, SetNum)
1499   Записывает в LastRemoved значение INDEX_NONE
1502 Операция — ++ElementIt
1503 Возвращает *this
```

<a id="sym-1210379"></a>

## UE_TSPARSE_SET::TBaseIterator::operator bool

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1507 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::TBaseIterator::operator bool() const
```

Границы Ctags · строки 1507–1510

```
1509 Возвращает !!ElementIt
```

<a id="sym-1210380"></a>

## UE_TSPARSE_SET::TBaseIterator::operator !

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1512 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::TBaseIterator::operator !() const
```

AST · строки 1512–1515

```
1514 Возвращает !(bool)*this
```

<a id="sym-1210381"></a>

## UE_TSPARSE_SET::TBaseIterator::GetId

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1518 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::TBaseIterator::GetId() const
```

AST · строки 1518–1521

```
1520 Возвращает FSetElementId::FromInteger(ElementIt.GetIndex())
```

<a id="sym-1210382"></a>

## UE_TSPARSE_SET::TBaseIterator::operator ->

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1522 · function

```
UE_FORCEINLINE_HINT ItElementType * UE_TSPARSE_SET::TBaseIterator::operator ->() const
```

AST · строки 1522–1528

```
1524 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1525   Вызывает checkf(LastRemoved == INDEX_NONE, TEXT("Accessing iterator after it was removed from the set and before it was incremented to the next valid elements."))
1527 Возвращает &ElementIt->Value
```

<a id="sym-1210383"></a>

## UE_TSPARSE_SET::TBaseIterator::operator *

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1529 · function

```
UE_FORCEINLINE_HINT ItElementType & UE_TSPARSE_SET::TBaseIterator::operator *() const
```

Границы Ctags · строки 1529–1535

```
1531 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1532   Вызывает checkf(LastRemoved == INDEX_NONE, TEXT("Accessing iterator after it was removed from the set and before it was incremented to the next valid elements."))
1534 Возвращает ElementIt->Value
```

<a id="sym-1210384"></a>

## UE_TSPARSE_SET::TBaseIterator::operator !=

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1537 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::TBaseIterator::operator !=(const TBaseIterator & Rhs) const
```

Результат определяет оператор != для левого операнда ElementIt и правого операнда Rhs.ElementIt.

AST · строки 1537–1537

```
1537 Возвращает ElementIt != Rhs.ElementIt
```

<a id="sym-1210385"></a>

## UE_TSPARSE_SET::TBaseIterator::operator ==

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1538 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::TBaseIterator::operator ==(const TBaseIterator & Rhs) const
```

Результат определяет оператор == для левого операнда ElementIt и правого операнда Rhs.ElementIt.

AST · строки 1538–1538

```
1538 Возвращает ElementIt == Rhs.ElementIt
```

<a id="sym-1210386"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::TBaseKeyIterator

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1568 · function

```
UE_TSPARSE_SET::TBaseKeyIterator::TBaseKeyIterator(SetType & InSet,KeyArgumentType InKey)
```

AST · строки 1568–1585

```
1569 Инициализирует — : Set (InSet) , Key (InKey) //-V1041 , Index(INDEX_NONE) #if DO_SPARSE_SET_ITERATOR_CHECKS , InitialNum(InSet.Num())
1576 Если (Set.HashSize)
1578   Записывает в NextIndex значение Set.GetTypedHash(KeyFuncs::GetKeyHash(Key)).AsInteger()
1579   Операция — ++(*this)
1581 Иначе
1583   Записывает в NextIndex значение INDEX_NONE
```

<a id="sym-1210387"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::operator ++

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1588 · function

```
TBaseKeyIterator & UE_TSPARSE_SET::TBaseKeyIterator::operator ++()
```

Границы Ctags · строки 1588–1612

```
1591 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1592   Объявляет — const int32 SetNum = Set.Num();
1593   Вызывает ensureMsgf(SetNum >= InitialNum, TEXT("Sets/Maps should never have elements removed during iteration outside of Iterator.RemoveCurrent(). InitialNum %d CurrentNum %d"), InitialNum, SetNum)
1594   Записывает в LastRemoved значение INDEX_NONE
1597 Записывает в Index значение NextIndex
1599 Цикл с условием — while (Index != INDEX_NONE)
1601   Записывает в NextIndex значение Set.Elements[Index].HashNextId.AsInteger()
1602   Вызывает checkSlow(Index != NextIndex)
1604   Если (KeyFuncs::Matches(KeyFuncs::GetSetKey(Set.Elements[Index].Value),Key))
1606     Выходит из ближайшего цикла или switch — break;
1609   Записывает в Index значение NextIndex
1611 Возвращает *this
```

<a id="sym-1210388"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::operator bool

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1615 · function

```
UE_FORCEINLINE_HINT UE_TSPARSE_SET::TBaseKeyIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

Границы Ctags · строки 1615–1618

```
1617 Возвращает Index != INDEX_NONE
```

<a id="sym-1210389"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::operator !

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1620 · function

```
UE_FORCEINLINE_HINT bool UE_TSPARSE_SET::TBaseKeyIterator::operator !() const
```

AST · строки 1620–1623

```
1622 Возвращает !(bool)*this
```

<a id="sym-1210390"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::GetId

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1626 · function

```
UE_FORCEINLINE_HINT FSetElementId UE_TSPARSE_SET::TBaseKeyIterator::GetId() const
```

Возвращает результат FSetElementId::FromInteger с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1626–1629

```
1628 Возвращает FSetElementId::FromInteger(Index)
```

<a id="sym-1210391"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::operator ->

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1630 · function

```
UE_FORCEINLINE_HINT ItElementType * UE_TSPARSE_SET::TBaseKeyIterator::operator ->() const
```

AST · строки 1630–1633

```
1632 Возвращает &Set.Elements[Index].Value
```

<a id="sym-1210392"></a>

## UE_TSPARSE_SET::TBaseKeyIterator::operator *

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1634 · function

```
UE_FORCEINLINE_HINT ItElementType & UE_TSPARSE_SET::TBaseKeyIterator::operator *() const
```

Границы Ctags · строки 1634–1637

```
1636 Возвращает Set.Elements[Index].Value
```

<a id="sym-1210393"></a>

## UE_TSPARSE_SET::TIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1666 · function

```
UE_FORCEINLINE_HINT void UE_TSPARSE_SET::TIterator::RemoveCurrent()
```

AST · строки 1666–1675

```
1668 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1669   Вызывает ensureMsgf(this->LastRemoved == INDEX_NONE, TEXT("RemoveCurrent was already called for the current iteration index of %d"), this->LastRemoved)
1670   Записывает в this->LastRemoved значение this->ElementIt.GetIndex()
1671   Операция — --this->InitialNum
1674 Вызывает this->Set.RemoveByIndex(this->ElementIt.GetIndex())
```

<a id="sym-1210394"></a>

## UE_TSPARSE_SET::TKeyIterator::RemoveCurrent

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1696 · function

```
void UE_TSPARSE_SET::TKeyIterator::RemoveCurrent()
```

AST · строки 1696–1706

```
1698 Ветка препроцессора — #if DO_SPARSE_SET_ITERATOR_CHECKS
1699   Вызывает ensureMsgf(this->LastRemoved == INDEX_NONE, TEXT("RemoveCurrent was already called for the current iteration index of %d"), this->LastRemoved)
1700   Записывает в this->LastRemoved значение this->Index
1701   Операция — --this->InitialNum
1704 Вызывает this->Set.RemoveByIndex(this->Index)
1705 Записывает в this->Index значение INDEX_NONE
```

<a id="sym-1210395"></a>

## UE_TSPARSE_SET::CreateIterator

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1710 · function

```
UE_FORCEINLINE_HINT TIterator UE_TSPARSE_SET::CreateIterator()
```

Возвращает результат TIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1710–1713

```
1712 Возвращает TIterator(*this)
```

<a id="sym-1210396"></a>

## UE_TSPARSE_SET::CreateConstIterator

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1716 · function

```
UE_FORCEINLINE_HINT TConstIterator UE_TSPARSE_SET::CreateConstIterator() const
```

Возвращает результат TConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1719

```
1718 Возвращает TConstIterator(*this)
```

<a id="sym-1210397"></a>

## UE_TSPARSE_SET::begin

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1728 · function

```
UE_FORCEINLINE_HINT TRangedForIterator UE_TSPARSE_SET::begin()
```

Возвращает результат TRangedForIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1728–1731

```
1730 Возвращает TRangedForIterator(*this)
```

<a id="sym-1210398"></a>

## UE_TSPARSE_SET::begin

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1732 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator UE_TSPARSE_SET::begin() const
```

Возвращает результат TRangedForConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1732–1735

```
1734 Возвращает TRangedForConstIterator(*this)
```

<a id="sym-1210399"></a>

## UE_TSPARSE_SET::end

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1736 · function

```
UE_FORCEINLINE_HINT TRangedForIterator UE_TSPARSE_SET::end()
```

AST · строки 1736–1739

```
1738 Возвращает TRangedForIterator(*this, Elements.end())
```

<a id="sym-1210400"></a>

## UE_TSPARSE_SET::end

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1740 · function

```
UE_FORCEINLINE_HINT TRangedForConstIterator UE_TSPARSE_SET::end() const
```

AST · строки 1740–1743

```
1742 Возвращает TRangedForConstIterator(*this, Elements.end())
```

<a id="sym-1210401"></a>

## UE_TSPARSE_SET

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1752 · prototype

```
UE_TSPARSE_SET(RangeType &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1210402"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1757 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Object,const FTypeLayoutDesc &)
```

Передаёт управление Object.WriteMemoryImage с аргументами Writer. Сам вызов записан как отдельная инструкция.

AST · строки 1757–1760

```
1759 Вызывает Object.WriteMemoryImage(Writer)
```

<a id="sym-1210403"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1763 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Object,void * OutDst)
```

AST · строки 1763–1767

```
1765 Вызывает Object.CopyUnfrozen(Context, OutDst)
1766 Возвращает sizeof(Object)
```

<a id="sym-1210404"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1770 · function

```
uint32 Freeze::IntrinsicAppendHash(const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1770–1774

```
1772 Вызывает UE_TSPARSE_SET<ElementType, KeyFuncs, Allocator>::AppendHash(LayoutParams, Hasher)
1773 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1210405"></a>

## TSETPRIVATEFRIEND::Serialize

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1783 · function

```
FArchive & TSETPRIVATEFRIEND::Serialize(FArchive & Ar,UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Границы Ctags · строки 1783–1799

```
1786 Операция — Ar << Set.Elements
1788 Если (Ar.IsLoading() || (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving()))
1791   Вызывает Set.Hash.ResizeAllocation(0,0,sizeof(FSetElementId))
1792   Записывает в Set.HashSize значение 0
1795   Вызывает Set.ConditionalRehash(Set.Elements.Num(), EAllowShrinking::No)
1798 Возвращает Ar
```

<a id="sym-1210406"></a>

## TSETPRIVATEFRIEND::SerializeStructured

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1803 · function

```
void TSETPRIVATEFRIEND::SerializeStructured(FStructuredArchive::FSlot Slot,UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Set)
```

AST · строки 1803–1816

```
1805 Операция — Slot << Set.Elements
1807 Если (Slot.GetUnderlyingArchive().IsLoading() || (Slot.GetUnderlyingArchive().IsModifyingWeakAndStrongReferences() && !Slot.GetUnderlyingArchive().IsSaving()))
1810   Вызывает Set.Hash.ResizeAllocation(0, 0, sizeof(FSetElementId))
1811   Записывает в Set.HashSize значение 0
1814   Вызывает Set.ConditionalRehash(Set.Elements.Num(), EAllowShrinking::No)
```

<a id="sym-1210407"></a>

## TSETPRIVATEFRIEND::LegacyCompareEqual

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1820 · function

```
bool TSETPRIVATEFRIEND::LegacyCompareEqual(const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & B)
```

Результат определяет оператор == для левого операнда A.Elements и правого операнда B.Elements.

AST · строки 1820–1823

```
1822 Возвращает A.Elements == B.Elements
```

<a id="sym-1210408"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1828 · function

```
FArchive & operator <<(FArchive & Ar,UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Возвращает результат TSETPRIVATEFRIEND::Serialize с аргументами Ar, Set. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1828–1831

```
1830 Возвращает TSETPRIVATEFRIEND::Serialize(Ar, Set)
```

<a id="sym-1210409"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1835 · function

```
void operator <<(FStructuredArchive::FSlot & Ar,UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & Set)
```

Передаёт управление TSETPRIVATEFRIEND::SerializeStructured с аргументами Ar, Set. Сам вызов записан как отдельная инструкция.

AST · строки 1835–1838

```
1837 Вызывает TSETPRIVATEFRIEND::SerializeStructured(Ar, Set)
```

<a id="sym-1210410"></a>

## LegacyCompareEqual

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1842 · function

```
bool LegacyCompareEqual(const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & B)
```

Возвращает результат TSETPRIVATEFRIEND::LegacyCompareEqual с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1842–1845

```
1844 Возвращает TSETPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1210411"></a>

## LegacyCompareNotEqual

Source/Runtime/Core/Public/Containers/SparseSet.h.inl, строка 1847 · function

```
bool LegacyCompareNotEqual(const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & A,const UE_TSPARSE_SET<ElementType,KeyFuncs,Allocator> & B)
```

AST · строки 1847–1850

```
1849 Возвращает !TSETPRIVATEFRIEND::LegacyCompareEqual(A, B)
```

<a id="sym-1210412"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 16 · prototype

```
TSparseSetElementBase::TSparseSetElementBase()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210413"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 23 · function

```
UE_FORCEINLINE_HINT TSparseSetElementBase::TSparseSetElementBase(InitType &&...InValue)
```

AST · строки 23–26

```
24 Инициализирует — : Value(Forward<InitType>(InValue)...)
25 Пустое тело функции.
```

<a id="sym-1210414"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 28 · prototype

```
TSparseSetElementBase::TSparseSetElementBase(TSparseSetElementBase &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210415"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 29 · prototype

```
TSparseSetElementBase::TSparseSetElementBase(const TSparseSetElementBase &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210416"></a>

## TSparseSetElementBase::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 30 · prototype

```
TSparseSetElementBase & TSparseSetElementBase::operator =(TSparseSetElementBase &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210417"></a>

## TSparseSetElementBase::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 31 · prototype

```
TSparseSetElementBase & TSparseSetElementBase::operator =(const TSparseSetElementBase &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210418"></a>

## TSparseSetElementBase::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 46 · prototype

```
TSparseSetElementBase::DECLARE_INLINE_TYPE_LAYOUT(TSparseSetElementBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1210419"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 50 · prototype

```
TSparseSetElementBase::TSparseSetElementBase()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210420"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 57 · function

```
UE_FORCEINLINE_HINT TSparseSetElementBase::TSparseSetElementBase(InitType &&...InValue)
```

AST · строки 57–60

```
58 Инициализирует — : Value(Forward<InitType>(InValue)...)
59 Пустое тело функции.
```

<a id="sym-1210421"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 62 · prototype

```
TSparseSetElementBase::TSparseSetElementBase(TSparseSetElementBase &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210422"></a>

## TSparseSetElementBase::TSparseSetElementBase

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 63 · prototype

```
TSparseSetElementBase::TSparseSetElementBase(const TSparseSetElementBase &)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210423"></a>

## TSparseSetElementBase::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 64 · prototype

```
TSparseSetElementBase & TSparseSetElementBase::operator =(TSparseSetElementBase &&)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210424"></a>

## TSparseSetElementBase::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 65 · prototype

```
TSparseSetElementBase & TSparseSetElementBase::operator =(const TSparseSetElementBase &)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210425"></a>

## TSparseSetElementBase::LAYOUT_FIELD

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 68 · prototype

```
TSparseSetElementBase::LAYOUT_FIELD(ElementType,Value)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The element's value.
```

<a id="sym-1210426"></a>

## TSparseSetElementBase::LAYOUT_MUTABLE_FIELD

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 71 · prototype

```
TSparseSetElementBase::LAYOUT_MUTABLE_FIELD(FSetElementId,HashNextId)
```

[Одноимённые определения макроса](macros.md#macro-1512)

Комментарий исходника

```
The id of the next element in the same hash bucket.
```

<a id="sym-1210427"></a>

## TSparseSetElementBase::LAYOUT_MUTABLE_FIELD

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 74 · prototype

```
TSparseSetElementBase::LAYOUT_MUTABLE_FIELD(int32,HashIndex)
```

[Одноимённые определения макроса](macros.md#macro-1512)

Комментарий исходника

```
The hash bucket that the element is currently linked to.
```

<a id="sym-1210428"></a>

## TSparseSetElement::TSparseSetElement

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 84 · prototype

```
TSparseSetElement::TSparseSetElement()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210429"></a>

## TSparseSetElement::TSparseSetElement

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 91 · function

```
UE_FORCEINLINE_HINT TSparseSetElement::TSparseSetElement(InitType &&...InValue)
```

AST · строки 91–94

```
92 Инициализирует — : Super(Forward<InitType>(InValue)...)
93 Пустое тело функции.
```

<a id="sym-1210430"></a>

## TSparseSetElement::TSparseSetElement

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 96 · prototype

```
TSparseSetElement::TSparseSetElement(TSparseSetElement &&)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210431"></a>

## TSparseSetElement::TSparseSetElement

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 97 · prototype

```
TSparseSetElement::TSparseSetElement(const TSparseSetElement &)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210432"></a>

## TSparseSetElement::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 98 · prototype

```
TSparseSetElement & TSparseSetElement::operator =(TSparseSetElement &&)
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210433"></a>

## TSparseSetElement::operator =

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 99 · prototype

```
TSparseSetElement & TSparseSetElement::operator =(const TSparseSetElement &)
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210434"></a>

## TSparseSetElement::operator ==

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 102 · function

```
UE_FORCEINLINE_HINT bool TSparseSetElement::operator ==(const TSparseSetElement & Other) const
```

Результат определяет оператор == для левого операнда this->Value и правого операнда Other.Value.

AST · строки 102–105

```
104 Возвращает this->Value == Other.Value
```

<a id="sym-1210435"></a>

## TSparseSetElement::operator !=

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 106 · function

```
UE_FORCEINLINE_HINT bool TSparseSetElement::operator !=(const TSparseSetElement & Other) const
```

Результат определяет оператор != для левого операнда this->Value и правого операнда Other.Value.

AST · строки 106–109

```
108 Возвращает this->Value != Other.Value
```

<a id="sym-1210436"></a>

## UE::Core::Private::OnInvalidSetNum

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 114 · prototype

```
void UE::Core::Private::OnInvalidSetNum(unsigned long long NewNum)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189193)

<a id="sym-1210437"></a>

## UE::Core::Private::CopyHash

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 117 · function

```
void UE::Core::Private::CopyHash(HashType & Hash,int32 & HashSize,const HashType & Copy,int32 HashSizeCopy)
```

AST · строки 117–123

```
119 Вызывает DestructItems((FSetElementId*)Hash.GetAllocation(), HashSize)
120 Вызывает Hash.ResizeAllocation(0, HashSizeCopy, sizeof(FSetElementId))
121 Вызывает ConstructItems<FSetElementId>(Hash.GetAllocation(), (FSetElementId*)Copy.GetAllocation(), HashSizeCopy)
122 Записывает в HashSize значение HashSizeCopy
```

<a id="sym-1210438"></a>

## UE::Core::Private::GetTypedHash

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 126 · function

```
UE_FORCEINLINE_HINT FSetElementId & UE::Core::Private::GetTypedHash(HashType & Hash,int32 HashIndex,int32 HashSize)
```

Границы Ctags · строки 126–129

```
128 Возвращает ((FSetElementId*)Hash.GetAllocation())[HashIndex & (HashSize - 1)]
```

<a id="sym-1210439"></a>

## UE::Core::Private::Rehash

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 132 · function

```
void UE::Core::Private::Rehash(HashType & Hash,int32 HashSize)
```

AST · строки 132–147

```
135 Вызывает Hash.ResizeAllocation(0, 0, sizeof(FSetElementId))
137 Если (HashSize)
140   Вызывает checkSlow(FMath::IsPowerOfTwo(HashSize))
141   Вызывает Hash.ResizeAllocation(0, HashSize, sizeof(FSetElementId))
142   Цикл — for (int32 HashIndex = 0; HashIndex < HashSize; ++HashIndex)
144     Записывает в GetTypedHash(Hash, HashIndex, HashSize) значение FSetElementId()
```

<a id="sym-1210440"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 152 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,TSparseSetElement<ElementType> & Element)
```

Границы Ctags · строки 152–155

```
154 Возвращает Ar << Element.Value
```

<a id="sym-1210441"></a>

## operator <<

Source/Runtime/Core/Public/Containers/SparseSetElement.h, строка 159 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchive::FSlot & Ar,TSparseSetElement<ElementType> & Element)
```

AST · строки 159–162

```
161 Операция — Ar << Element.Value
```

<a id="sym-1210442"></a>

## TSpscQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 23 · prototype

```
TSpscQueue::UE_NONCOPYABLE(TSpscQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1210443"></a>

## TSpscQueue::TSpscQueue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 25 · function

```
TSpscQueue::TSpscQueue()
```

AST · строки 25–27

```
25 Инициализирует — : TSpscQueue(::new(AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode)
26 Пустое тело функции.
```

<a id="sym-1210444"></a>

## TSpscQueue::~TSpscQueue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 29 · function

```
TSpscQueue::~TSpscQueue()
```

AST · строки 29–52

```
31 Объявляет — FNode* Node = First;
32 Объявляет — FNode* LocalTail = Tail.load(std::memory_order_relaxed);
35 Объявляет — bool bContinue = false;
36 Тело цикла — do
38   Объявляет — FNode* Next = Node->Next.load(std::memory_order_relaxed);
39   Записывает в bContinue значение Node != LocalTail
40   Вызывает AllocatorType::Free(Node)
41   Записывает в Node значение Next
36 Условие продолжения — (bContinue)
45 Цикл с условием — while (Node != nullptr)
47   Объявляет — FNode* Next = Node->Next.load(std::memory_order_relaxed);
48   Вызывает DestructItem((ElementType*)&Node->Value)
49   Вызывает AllocatorType::Free(Node)
50   Записывает в Node значение Next
```

<a id="sym-1210445"></a>

## TSpscQueue::Enqueue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 55 · function

```
void TSpscQueue::Enqueue(ArgTypes &&...Args)
```

AST · строки 55–66

```
57 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SpscQueue)
59 Объявляет — FNode* Node = AllocNode();
60 Операция — ::new((void*)&Node->Value) ElementType(Forward<ArgTypes>(Args)...)
62 Вызывает Head->Next.store(Node, std::memory_order_release)
63 Записывает в Head значение Node
65 Операция — NumElems++
```

<a id="sym-1210446"></a>

## TSpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 69 · function

```
TOptional<ElementType> TSpscQueue::Dequeue()
```

AST · строки 69–91

```
71 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SpscQueue)
73 Объявляет — FNode* LocalTail = Tail.load(std::memory_order_relaxed);
74 Объявляет — FNode* LocalTailNext = LocalTail->Next.load(std::memory_order_acquire);
75 Если (LocalTailNext == nullptr)
77   Возвращает {}
80 Объявляет — ElementType* TailNextValue = (ElementType*)&LocalTailNext->Value;
81 Объявляет — TOptional<ElementType> Value{ MoveTemp(*TailNextValue) };
82 Вызывает DestructItem(TailNextValue)
84 Вызывает Tail.store(LocalTailNext, std::memory_order_release)
86 Если (Value.IsSet())
88   Операция — NumElems--
90 Возвращает Value
```

<a id="sym-1210447"></a>

## TSpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 93 · function

```
bool TSpscQueue::Dequeue(ElementType & OutElem)
```

AST · строки 93–105

```
95 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SpscQueue)
97 Объявляет — TOptional<ElementType> LocalElement = Dequeue();
98 Если (LocalElement.IsSet())
100   Записывает в OutElem значение MoveTempIfPossible(LocalElement.GetValue())
101   Возвращает true
104 Возвращает false
```

<a id="sym-1210448"></a>

## TSpscQueue::IsEmpty

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 107 · function

```
bool TSpscQueue::IsEmpty() const
```

Возвращает результат применения оператора ! к NumElems.

AST · строки 107–110

```
109 Возвращает !NumElems
```

<a id="sym-1210449"></a>

## TSpscQueue::Num

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 112 · function

```
int32 TSpscQueue::Num() const
```

AST · строки 112–115

```
114 Возвращает NumElems
```

<a id="sym-1210450"></a>

## TSpscQueue::Peek

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 120 · function

```
ElementType * TSpscQueue::Peek() const
```

AST · строки 120–133

```
122 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SpscQueue)
124 Объявляет — FNode* LocalTail = Tail.load(std::memory_order_relaxed);
125 Объявляет — FNode* LocalTailNext = LocalTail->Next.load(std::memory_order_acquire);
127 Если (LocalTailNext == nullptr)
129   Возвращает nullptr
132 Возвращает (ElementType*)&LocalTailNext->Value
```

<a id="sym-1210451"></a>

## TSpscQueue::TSpscQueue

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 142 · function

```
TSpscQueue::TSpscQueue(FNode * Node)
```

AST · строки 142–144

```
142 Инициализирует — : Tail(Node), Head(Node), First(Node), TailCopy(Node)
143 Пустое тело функции.
```

<a id="sym-1210452"></a>

## TSpscQueue::FIterator::FIterator

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 158 · function

```
TSpscQueue::FIterator::FIterator(const TSpscQueue & Queue)
```

AST · строки 158–162

```
159 Инициализирует — : Current(Queue.Tail.load(std::memory_order_relaxed))
161 Операция — ++(*this)
```

<a id="sym-1210453"></a>

## TSpscQueue::FIterator::operator ++

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 164 · function

```
FIterator & TSpscQueue::FIterator::operator ++()
```

Границы Ctags · строки 164–168

```
166 Записывает в Current значение Current->Next.load(std::memory_order_acquire)
167 Возвращает *this
```

<a id="sym-1210454"></a>

## TSpscQueue::FIterator::operator ==

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 170 · function

```
bool TSpscQueue::FIterator::operator ==(std::nullptr_t) const
```

Результат определяет оператор == для левого операнда Current и правого операнда nullptr.

AST · строки 170–173

```
172 Возвращает Current == nullptr
```

<a id="sym-1210455"></a>

## TSpscQueue::FIterator::operator *

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 175 · function

```
const ElementType & TSpscQueue::FIterator::operator *() const
```

Возвращает результат Current->Value.GetUnchecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–178

```
177 Возвращает Current->Value.GetUnchecked()
```

<a id="sym-1210456"></a>

## TSpscQueue::begin

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 181 · function

```
FIterator TSpscQueue::begin() const
```

AST · строки 181–186

```
183 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(SpscQueue)
185 Возвращает FIterator(*this)
```

<a id="sym-1210457"></a>

## TSpscQueue::end

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 188 · function

```
std::nullptr_t TSpscQueue::end() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 188–191

```
190 Возвращает nullptr
```

<a id="sym-1210458"></a>

## TSpscQueue::AllocNode

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 194 · function

```
FNode * TSpscQueue::AllocNode()
```

AST · строки 194–219

```
199 Объявляет — auto AllocFromCache = [this]() { FNode* Node = First; First = First->Next; Node->Next.store(nullptr, std::memory_order_relaxed); return Node; };
207 Если (First != TailCopy)
209   Возвращает AllocFromCache()
212 Записывает в TailCopy значение Tail.load(std::memory_order_acquire)
213 Если (First != TailCopy)
215   Возвращает AllocFromCache()
218 Возвращает ::new(AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode()
```

<a id="sym-1210459"></a>

## TSpscQueue::AllocNode::__anon7e9b61570102

Source/Runtime/Core/Public/Containers/SpscQueue.h, строка 200 · function

```
TSpscQueue::AllocNode::__anon7e9b61570102()
```

Лямбда AST · строки 200–205

```
199 Захват лямбды — [this]
201 Объявляет — FNode* Node = First;
202 Записывает в First значение First->Next
203 Вызывает Node->Next.store(nullptr, std::memory_order_relaxed)
204 Возвращает Node
```

<a id="sym-1210460"></a>

## FStackTracker::DefaultDeleteUserDataFn

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 41 · prototype

```
void FStackTracker::DefaultDeleteUserDataFn(void * UserData)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189295)

<a id="sym-1210461"></a>

## FStackTracker::FStackTracker

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 44 · prototype

```
FStackTracker::FStackTracker(StackTrackerUpdateFn InUpdateFn=nullptr,StackTrackerReportFn InReportFn=nullptr,StackTrackerDeleteUserDataFn InDeleteUserDataFn=nullptr,bool bInIsEnabled=false)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189294)

Комментарий исходника

```
Constructor, initializing all member variables
```

<a id="sym-1210462"></a>

## FStackTracker::CaptureStackTrace

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 52 · prototype

```
void FStackTracker::CaptureStackTrace(int32 EntriesToIgnore=2,void * UserData=nullptr,int32 StackLen=MAX_int32,bool bLookupStringsForAliasRemoval=false)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189296)

Комментарий исходника

```
Captures the current stack and updates stack tracking information.
optionally stores a user data pointer that the tracker will take ownership of and delete upon reset
you must allocate the memory with FMemory::Malloc() or provide a custom delete function
EntriesToIgnore are removed from the top of then stack, then we keep at most StackLen of the remaining entries.
```

<a id="sym-1210463"></a>

## FStackTracker::DumpStackTraces

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 57 · prototype

```
void FStackTracker::DumpStackTraces(int32 StackThreshold,FOutputDevice & Ar,float SampleCountCorrectionFactor=1.0)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189297)

Комментарий исходника

```
Dumps capture stack trace summary to the passed in log.
```

<a id="sym-1210464"></a>

## FStackTracker::ResetTracking

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 60 · prototype

```
void FStackTracker::ResetTracking()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189299)

Комментарий исходника

```
Resets stack tracking. Deletes all user pointers passed in via CaptureStackTrace()
```

<a id="sym-1210465"></a>

## FStackTracker::ToggleTracking

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 63 · prototype

```
void FStackTracker::ToggleTracking()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189300)

Комментарий исходника

```
Toggles tracking.
```

<a id="sym-1210466"></a>

## FStackTracker::ToggleTracking

Source/Runtime/Core/Public/Containers/StackTracker.h, строка 64 · prototype

```
void FStackTracker::ToggleTracking(bool bEnable,bool bSilent)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189301)

<a id="sym-1210467"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 35 · prototype

```
TStaticArray::TStaticArray()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210468"></a>

## TStaticArray::__anonb0d68d000102

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 40 · function

```
TStaticArray::__anonb0d68d000102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [&Args...]
40 Возвращает InElementType(Args...)
```

<a id="sym-1210469"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 39 · function

```
TStaticArray::TStaticArray(EInPlace,ArgTypes &&...Args)
```

AST · строки 39–42

```
40 Инициализирует — : TStaticArray{InPlace, TMakeIntegerSequence<uint32, NumElements>(), [&Args...](uint32) { return InElementType(Args...); }}
41 Пустое тело функции.
```

<a id="sym-1210470"></a>

## TStaticArray::__anonb0d68d000202

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 47 · function

```
TStaticArray::__anonb0d68d000202
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [&Args]
47 Возвращает InElementType(Forward<ArgTypes>(Args))
```

<a id="sym-1210471"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 46 · function

```
requires ((sizeof...(ArgTypes)>0&& sizeof...(ArgTypes)<=NumElements)&& UE::Core::Private::TCanBeConvertedToFromAll_V<InElementType,ArgTypes...>) TStaticArray::TStaticArray(ArgTypes &&...Args)
```

AST · строки 46–49

```
47 Инициализирует — : TStaticArray{PerElement, [&Args] { return InElementType(Forward<ArgTypes>(Args)); }...}
48 Пустое тело функции.
```

<a id="sym-1210472"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 51 · prototype

```
TStaticArray::TStaticArray(TStaticArray && Other)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210473"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 52 · prototype

```
TStaticArray::TStaticArray(const TStaticArray & Other)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210474"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 53 · prototype

```
TStaticArray & TStaticArray::operator =(TStaticArray && Other)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210475"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 54 · prototype

```
TStaticArray & TStaticArray::operator =(const TStaticArray & Other)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210476"></a>

## TStaticArray::operator []

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 57 · function

```
InElementType & TStaticArray::operator [](uint32 Index)
```

Границы Ctags · строки 57–61

```
59 Вызывает checkSlow(Index < NumElements)
60 Возвращает Elements[Index]
```

<a id="sym-1210477"></a>

## TStaticArray::operator []

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 63 · function

```
const InElementType & TStaticArray::operator [](uint32 Index) const
```

Границы Ctags · строки 63–67

```
65 Вызывает checkSlow(Index < NumElements)
66 Возвращает Elements[Index]
```

<a id="sym-1210478"></a>

## TStaticArray::operator ==

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 69 · prototype

```
bool TStaticArray::operator ==(const TStaticArray &) const
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210479"></a>

## TStaticArray::IsEmpty

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 77 · function

```
bool TStaticArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 77–80

```
79 Возвращает NumElements == 0
```

<a id="sym-1210480"></a>

## TStaticArray::Num

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 83 · function

```
UE_REWRITE int32 TStaticArray::Num() const
```

AST · строки 83–86

```
85 Возвращает NumElements
```

<a id="sym-1210481"></a>

## TStaticArray::GetData

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 89 · function

```
UE_REWRITE InElementType * TStaticArray::GetData()
```

Границы Ctags · строки 89–92

```
91 Возвращает Elements
```

<a id="sym-1210482"></a>

## TStaticArray::GetData

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 94 · function

```
UE_REWRITE const InElementType * TStaticArray::GetData() const
```

AST · строки 94–97

```
96 Возвращает Elements
```

<a id="sym-1210483"></a>

## TStaticArray::begin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 99 · function

```
UE_REWRITE InElementType * TStaticArray::begin()
```

Границы Ctags · строки 99–99

```
99 Возвращает Elements
```

<a id="sym-1210484"></a>

## TStaticArray::begin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 100 · function

```
UE_REWRITE const InElementType * TStaticArray::begin() const
```

AST · строки 100–100

```
100 Возвращает Elements
```

<a id="sym-1210485"></a>

## TStaticArray::end

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 101 · function

```
UE_REWRITE InElementType * TStaticArray::end()
```

Границы Ctags · строки 101–101

```
101 Возвращает Elements + NumElements
```

<a id="sym-1210486"></a>

## TStaticArray::end

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 102 · function

```
UE_REWRITE const InElementType * TStaticArray::end() const
```

AST · строки 102–102

```
102 Возвращает Elements + NumElements
```

<a id="sym-1210487"></a>

## TStaticArray::rbegin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 103 · function

```
UE_REWRITE TReversePointerIterator<InElementType> TStaticArray::rbegin()
```

AST · строки 103–103

```
103 Возвращает TReversePointerIterator<InElementType>(Elements + NumElements)
```

<a id="sym-1210488"></a>

## TStaticArray::rbegin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 104 · function

```
UE_REWRITE TReversePointerIterator<const InElementType> TStaticArray::rbegin() const
```

AST · строки 104–104

```
104 Возвращает TReversePointerIterator<const InElementType>(Elements + NumElements)
```

<a id="sym-1210489"></a>

## TStaticArray::rend

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 105 · function

```
UE_REWRITE TReversePointerIterator<InElementType> TStaticArray::rend()
```

Границы Ctags · строки 105–105

```
105 Возвращает TReversePointerIterator<InElementType>(Elements)
```

<a id="sym-1210490"></a>

## TStaticArray::rend

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 106 · function

```
UE_REWRITE TReversePointerIterator<const InElementType> TStaticArray::rend() const
```

Границы Ctags · строки 106–106

```
106 Возвращает TReversePointerIterator<const InElementType>(Elements)
```

<a id="sym-1210491"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 110 · function

```
TStaticArray::TStaticArray(EInPlace,TIntegerSequence<uint32,Indices...>,ArgGeneratorType Generator)
```

AST · строки 110–113

```
111 Инициализирует — : Elements{Generator(Indices)...}
112 Пустое тело функции.
```

<a id="sym-1210492"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 116 · function

```
TStaticArray::TStaticArray(EPerElement,ArgGeneratorTypes...Generator)
```

AST · строки 116–119

```
117 Инициализирует — : Elements{Generator()...}
118 Пустое тело функции.
```

<a id="sym-1210493"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 132 · prototype

```
TStaticArray::TStaticArray()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210494"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 136 · function

```
TStaticArray::TStaticArray(EInPlace,ArgTypes &&...Args)
```

AST файла · строки 136–139

```
137 Инициализирует — : TStaticArray<UE::Core::TAlignedElement<InElementType, Alignment>, NumElements>{InPlace, TMakeIntegerSequence<uint32, NumElements>(), [&Args...](uint32) { return InElementType(Args...); }}
138 Пустое тело функции.
```

<a id="sym-1210495"></a>

## TStaticArray::TStaticArray::__anonb0d68d000302

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 137 · function

```
TStaticArray::TStaticArray::__anonb0d68d000302(uint32)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&Args...]
137 Возвращает InElementType(Args...)
```

<a id="sym-1210496"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 143 · function

```
requires ((sizeof...(ArgTypes)>0&& sizeof...(ArgTypes)<=NumElements)&& UE::Core::Private::TCanBeConvertedToFromAll_V<InElementType,ArgTypes...>) TStaticArray::TStaticArray(ArgTypes &&...Args)
```

AST файла · строки 143–146

```
144 Инициализирует — : TStaticArray<UE::Core::TAlignedElement<InElementType, Alignment>, NumElements>{PerElement, [&Args] { return InElementType(Forward<ArgTypes>(Args)); }...}
145 Пустое тело функции.
```

<a id="sym-1210497"></a>

## TStaticArray::TStaticArray::__anonb0d68d000402

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 144 · function

```
TStaticArray::TStaticArray::__anonb0d68d000402
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&Args]
144 Возвращает InElementType(Forward<ArgTypes>(Args))
```

<a id="sym-1210498"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 148 · prototype

```
TStaticArray::TStaticArray(TStaticArray && Other)
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210499"></a>

## TStaticArray::TStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 149 · prototype

```
TStaticArray::TStaticArray(const TStaticArray & Other)
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210500"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 150 · prototype

```
TStaticArray & TStaticArray::operator =(TStaticArray && Other)
```

Явное объявление · строки 150–150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210501"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 151 · prototype

```
TStaticArray & TStaticArray::operator =(const TStaticArray & Other)
```

Явное объявление · строки 151–151

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210502"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 153 · function

```
TStaticArray & TStaticArray::operator =(TStaticArray<UE::Core::TAlignedElement<InElementType,Alignment>,NumElements> && Other)
```

Границы Ctags · строки 153–157

```
155 Вызывает TStaticArray<UE::Core::TAlignedElement<InElementType, Alignment>, NumElements>::operator=(MoveTemp(Other))
156 Возвращает *this
```

<a id="sym-1210503"></a>

## TStaticArray::operator =

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 159 · function

```
TStaticArray & TStaticArray::operator =(const TStaticArray<UE::Core::TAlignedElement<InElementType,Alignment>,NumElements> & Other)
```

Границы Ctags · строки 159–163

```
161 Вызывает TStaticArray<UE::Core::TAlignedElement<InElementType, Alignment>, NumElements>::operator=(Other)
162 Возвращает *this
```

<a id="sym-1210504"></a>

## TStaticArray::operator []

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 166 · function

```
InElementType & TStaticArray::operator [](uint32 Index)
```

Границы Ctags · строки 166–170

```
168 Вызывает checkSlow(Index < NumElements)
169 Возвращает Elements[Index]
```

<a id="sym-1210505"></a>

## TStaticArray::operator []

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 172 · function

```
const InElementType & TStaticArray::operator [](uint32 Index) const
```

Границы Ctags · строки 172–176

```
174 Вызывает checkSlow(Index < NumElements)
175 Возвращает Elements[Index]
```

<a id="sym-1210506"></a>

## TStaticArray::FRangedForIterator::FRangedForIterator

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 181 · function

```
TStaticArray::FRangedForIterator::FRangedForIterator(StorageElementType * InPtr)
```

AST · строки 181–184

```
182 Инициализирует — : Ptr(InPtr)
183 Пустое тело функции.
```

<a id="sym-1210507"></a>

## TStaticArray::FRangedForIterator::operator *

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 186 · function

```
std::conditional_t<std::is_const_v<StorageElementType>,const InElementType,InElementType> & TStaticArray::FRangedForIterator::operator *() const
```

Границы Ctags · строки 186–196

```
188 Если (bReverse)
190   Возвращает *(Ptr - 1)
192 Иначе
194   Возвращает *Ptr
```

<a id="sym-1210508"></a>

## TStaticArray::FRangedForIterator::operator ++

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 198 · function

```
FRangedForIterator & TStaticArray::FRangedForIterator::operator ++()
```

Границы Ctags · строки 198–209

```
200 Если (bReverse)
202   Операция — --Ptr
204 Иначе
206   Операция — ++Ptr
208 Возвращает *this
```

<a id="sym-1210509"></a>

## TStaticArray::FRangedForIterator::operator !=

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 211 · function

```
bool TStaticArray::FRangedForIterator::operator !=(const FRangedForIterator & B) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда B.Ptr.

AST · строки 211–214

```
213 Возвращает Ptr != B.Ptr
```

<a id="sym-1210510"></a>

## TStaticArray::begin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 226 · function

```
UE_FORCEINLINE_HINT RangedForIteratorType  TStaticArray::begin()
```

Возвращает результат RangedForIteratorType с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает RangedForIteratorType(Elements)
```

<a id="sym-1210511"></a>

## TStaticArray::begin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 227 · function

```
UE_FORCEINLINE_HINT RangedForConstIteratorType  TStaticArray::begin() const
```

Возвращает результат RangedForConstIteratorType с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает RangedForConstIteratorType(Elements)
```

<a id="sym-1210512"></a>

## TStaticArray::end

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 228 · function

```
UE_FORCEINLINE_HINT RangedForIteratorType  TStaticArray::end()
```

Возвращает результат RangedForIteratorType с аргументами Elements + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает RangedForIteratorType(Elements + NumElements)
```

<a id="sym-1210513"></a>

## TStaticArray::end

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 229 · function

```
UE_FORCEINLINE_HINT RangedForConstIteratorType  TStaticArray::end() const
```

Возвращает результат RangedForConstIteratorType с аргументами Elements + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает RangedForConstIteratorType(Elements + NumElements)
```

<a id="sym-1210514"></a>

## TStaticArray::rbegin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 230 · function

```
UE_FORCEINLINE_HINT RangedForReverseIteratorType  TStaticArray::rbegin()
```

Возвращает результат RangedForReverseIteratorType с аргументами Elements + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает RangedForReverseIteratorType(Elements + NumElements)
```

<a id="sym-1210515"></a>

## TStaticArray::rbegin

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 231 · function

```
UE_FORCEINLINE_HINT RangedForConstReverseIteratorType  TStaticArray::rbegin() const
```

Возвращает результат RangedForConstReverseIteratorType с аргументами Elements + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает RangedForConstReverseIteratorType(Elements + NumElements)
```

<a id="sym-1210516"></a>

## TStaticArray::rend

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 232 · function

```
UE_FORCEINLINE_HINT RangedForReverseIteratorType  TStaticArray::rend()
```

Возвращает результат RangedForReverseIteratorType с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает RangedForReverseIteratorType(Elements)
```

<a id="sym-1210517"></a>

## TStaticArray::rend

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 233 · function

```
UE_FORCEINLINE_HINT RangedForConstReverseIteratorType  TStaticArray::rend() const
```

Возвращает результат RangedForConstReverseIteratorType с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает RangedForConstReverseIteratorType(Elements)
```

<a id="sym-1210518"></a>

## MakeUniformStaticArray

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 238 · function

```
TStaticArray<InElementType,NumElements> MakeUniformStaticArray(typename TCallTraits<InElementType>::ParamType InValue)
```

AST · строки 238–246

```
240 Объявляет — TStaticArray<InElementType,NumElements> Result;
241 Цикл — for(uint32 ElementIndex = 0;ElementIndex < NumElements;++ElementIndex)
243   Записывает в Result[ElementIndex] значение InValue
245 Возвращает Result
```

<a id="sym-1210519"></a>

## operator <<

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 256 · function

```
FArchive & operator <<(FArchive & Ar,TStaticArray<ElementType,NumElements,Alignment> & StaticArray)
```

Границы Ctags · строки 256–263

```
258 Цикл — for(uint32 Index = 0;Index < NumElements;++Index)
260   Операция — Ar << StaticArray[Index]
262 Возвращает Ar
```

<a id="sym-1210520"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/StaticArray.h, строка 267 · function

```
uint32 GetTypeHash(const TStaticArray<ElementType,NumElements,Alignment> & Array)
```

AST · строки 267–275

```
269 Объявляет — uint32 Hash = 0;
270 Перебор — for (const ElementType& Element : Array)
272   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Element))
274 Возвращает Hash
```

<a id="sym-1210521"></a>

## TStaticBitReference::TStaticBitReference

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 17 · function

```
TStaticBitReference::TStaticBitReference(T & InData,T InMask)
```

AST · строки 17–21

```
18 Инициализирует — : Data(InData) , Mask(InMask)
20 Пустое тело функции.
```

<a id="sym-1210522"></a>

## TStaticBitReference::operator bool

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 23 · function

```
UE_FORCEINLINE_HINT TStaticBitReference::operator bool() const
```

Границы Ctags · строки 23–26

```
25 Возвращает (Data & Mask) != 0
```

<a id="sym-1210523"></a>

## TStaticBitReference::operator =

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 27 · function

```
void TStaticBitReference::operator =(const bool NewValue)
```

AST · строки 27–37

```
29 Если (NewValue)
31   Обновляет Data операцией |= с Mask
33 Иначе
35   Обновляет Data операцией &= с ~Mask
```

<a id="sym-1210524"></a>

## TConstStaticBitReference::TConstStaticBitReference

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 52 · function

```
TConstStaticBitReference::TConstStaticBitReference(const T & InData,T InMask)
```

AST · строки 52–56

```
53 Инициализирует — : Data(InData) , Mask(InMask)
55 Пустое тело функции.
```

<a id="sym-1210525"></a>

## TConstStaticBitReference::operator bool

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 58 · function

```
UE_FORCEINLINE_HINT TConstStaticBitReference::operator bool() const
```

Границы Ctags · строки 58–61

```
60 Возвращает (Data & Mask) != 0
```

<a id="sym-1210526"></a>

## TStaticBitArray::TStaticBitArray

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 85 · function

```
UE_FORCEINLINE_HINT TStaticBitArray::TStaticBitArray()
```

Передаёт управление Clear_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Clear_()
```

<a id="sym-1210527"></a>

## TStaticBitArray::TStaticBitArray

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 93 · function

```
TStaticBitArray::TStaticBitArray(bool,uint32 InBitIndex)
```

AST · строки 93–113

```
104 Вызывает check((NumBits > 0) ? (InBitIndex<NumBits):1)
106 Объявляет — uint32 DestWordIndex = InBitIndex / NumBitsPerWord;
107 Объявляет — WordType Word = (WordType)1 << (InBitIndex & (NumBitsPerWord - 1));
109 Цикл — for(int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
111   Записывает в Words[WordIndex] значение WordIndex == DestWordIndex ? Word : (WordType)0
```

<a id="sym-1210528"></a>

## TStaticBitArray::TStaticBitArray

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 118 · function

```
TStaticBitArray::TStaticBitArray(const FString & Str)
```

AST с фрагментами · строки 118–142

```
120 Объявляет — int32 Length = Str.Len();
123 Если (NumBits < Length)
125   Записывает в Length значение NumBits
127 Вызывает Clear_()
129 Объявляет — int32 Pos = Length;
130 Цикл — for(int32 Index = 0; Index < Length; ++Index)
132   Объявляет — const TCHAR ch = Str[--Pos];
133   Если (ch == TEXT('1'))
135     Фрагмент с неоднозначным синтаксисом — operator[](Index) =
135     Операция — true
137   Иначе
137     Если (ch != TEXT('0'))
139       Вызывает ErrorInvalid_()
```

<a id="sym-1210529"></a>

## TStaticBitArray::HasAnyBitsSet

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 144 · function

```
bool TStaticBitArray::HasAnyBitsSet() const
```

AST · строки 144–153

```
146 Объявляет — WordType And = 0;
147 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
149   Обновляет And операцией |= с Words[Index]
152 Возвращает And != 0
```

<a id="sym-1210530"></a>

## TStaticBitArray::operator bool

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 156 · function

```
UE_FORCEINLINE_HINT TStaticBitArray::operator bool() const
```

Возвращает результат this->HasAnyBitsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–159

```
158 Возвращает this->HasAnyBitsSet()
```

<a id="sym-1210531"></a>

## TStaticBitArray::Num

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 162 · function

```
UE_FORCEINLINE_HINT int32 TStaticBitArray::Num()
```

AST · строки 162–165

```
164 Возвращает NumBits
```

<a id="sym-1210532"></a>

## TStaticBitArray::operator []

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 166 · function

```
TStaticBitReference<WordType> TStaticBitArray::operator [](int32 Index)
```

AST · строки 166–173

```
168 Вызывает check(Index>=0 && Index<NumBits)
169 Возвращает TStaticBitReference<WordType>( Words[Index / NumBitsPerWord], (WordType)1 << (Index & (NumBitsPerWord - 1)) )
```

<a id="sym-1210533"></a>

## TStaticBitArray::operator []

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 174 · function

```
const TConstStaticBitReference<WordType> TStaticBitArray::operator [](int32 Index) const
```

AST · строки 174–181

```
176 Вызывает check(Index>=0 && Index<NumBits)
177 Возвращает TConstStaticBitReference<WordType>( Words[Index / NumBitsPerWord], (WordType)1 << (Index & (NumBitsPerWord - 1)) )
```

<a id="sym-1210534"></a>

## TStaticBitArray::operator |=

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 184 · function

```
TStaticBitArray & TStaticBitArray::operator |=(const TStaticBitArray & Other)
```

Границы Ctags · строки 184–191

```
186 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
188   Обновляет Words[Index] операцией |= с Other.Words[Index]
190 Возвращает *this
```

<a id="sym-1210535"></a>

## TStaticBitArray::operator &=

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 192 · function

```
TStaticBitArray & TStaticBitArray::operator &=(const TStaticBitArray & Other)
```

Границы Ctags · строки 192–199

```
194 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
196   Обновляет Words[Index] операцией &= с Other.Words[Index]
198 Возвращает *this
```

<a id="sym-1210536"></a>

## TStaticBitArray::operator ^=

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 200 · function

```
TStaticBitArray & TStaticBitArray::operator ^=(const TStaticBitArray & Other)
```

Границы Ctags · строки 200–207

```
202 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
204   Обновляет Words[Index] операцией ^= с Other.Words[Index]
206 Возвращает *this
```

<a id="sym-1210537"></a>

## operator ~

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 208 · function

```
TStaticBitArray<NumBits> operator ~(const TStaticBitArray<NumBits> & A)
```

AST · строки 208–217

```
210 Объявляет — TStaticBitArray Result;
211 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
213   Записывает в Result.Words[Index] значение ~A.Words[Index]
215 Вызывает Result.Trim_()
216 Возвращает Result
```

<a id="sym-1210538"></a>

## operator |

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 218 · function

```
TStaticBitArray<NumBits> operator |(const TStaticBitArray<NumBits> & A,const TStaticBitArray<NumBits> & B)
```

AST с фрагментами · строки 218–232

```
221 Объявляет — TStaticBitArray Results(0);
223 Объявляет — const WordType* RESTRICT APtr = (const WordType* RESTRICT)A.Words;
224 Объявляет — const WordType* RESTRICT BPtr = (const WordType* RESTRICT)B.Words;
225 Операция — WordType* RESTRICT ResultsPtr = (WordType* RESTRICT)Results.Words
226 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
228   Записывает в ResultsPtr[Index] значение APtr[Index] | BPtr[Index]
231 Возвращает Results
```

<a id="sym-1210539"></a>

## operator &

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 233 · function

```
TStaticBitArray<NumBits> operator &(const TStaticBitArray<NumBits> & A,const TStaticBitArray<NumBits> & B)
```

AST с фрагментами · строки 233–247

```
236 Объявляет — TStaticBitArray Results(0);
238 Объявляет — const WordType* RESTRICT APtr = (const WordType* RESTRICT)A.Words;
239 Объявляет — const WordType* RESTRICT BPtr = (const WordType* RESTRICT)B.Words;
240 Операция — WordType* RESTRICT ResultsPtr = (WordType* RESTRICT)Results.Words
241 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
243   Записывает в ResultsPtr[Index] значение APtr[Index] & BPtr[Index]
246 Возвращает Results
```

<a id="sym-1210540"></a>

## operator ^

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 248 · function

```
TStaticBitArray<NumBits> operator ^(const TStaticBitArray<NumBits> & A,const TStaticBitArray<NumBits> & B)
```

AST · строки 248–253

```
250 Объявляет — TStaticBitArray Results(A);
251 Обновляет Results операцией ^= с B
252 Возвращает Results
```

<a id="sym-1210541"></a>

## TStaticBitArray::operator ==

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 254 · function

```
bool TStaticBitArray::operator ==(const TStaticBitArray<NumBits> & B) const
```

AST · строки 254–264

```
256 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
258   Если (Words[Index] != B.Words[Index])
260     Возвращает false
263 Возвращает true
```

<a id="sym-1210542"></a>

## TStaticBitArray::operator !=

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 265 · function

```
UE_FORCEINLINE_HINT bool TStaticBitArray::operator !=(const TStaticBitArray<NumBits> & B) const
```

AST · строки 265–268

```
267 Возвращает !(*this == B)
```

<a id="sym-1210543"></a>

## TStaticBitArray::FindFirstClearBit

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 274 · function

```
int32 TStaticBitArray::FindFirstClearBit() const
```

AST · строки 274–299

```
276 Объявляет — const int32 LocalNumBits = NumBits;
278 Объявляет — int32 WordIndex = 0;
280 Цикл с условием — while (WordIndex < NumWords && Words[WordIndex] == WordType(-1))
282   Операция — ++WordIndex
285 Если (WordIndex < NumWords)
288   Объявляет — const WordType Bits = ~(Words[WordIndex]);
289   Вызывает UE_ASSUME(Bits != 0)
291   Объявляет — const int32 LowestBitIndex = (int32)FMath::CountTrailingZeros64(Bits) + (WordIndex << NumBitsPerWordLog2);
292   Если (LowestBitIndex < LocalNumBits)
294     Возвращает LowestBitIndex
298 Возвращает INDEX_NONE
```

<a id="sym-1210544"></a>

## TStaticBitArray::FindFirstSetBit

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 305 · function

```
int32 TStaticBitArray::FindFirstSetBit() const
```

AST · строки 305–329

```
307 Объявляет — const int32 LocalNumBits = NumBits;
309 Объявляет — int32 WordIndex = 0;
311 Цикл с условием — while (WordIndex < NumWords && Words[WordIndex] == WordType(0))
313   Операция — ++WordIndex
316 Если (WordIndex < NumWords)
318   Объявляет — const WordType Bits = Words[WordIndex];
319   Вызывает UE_ASSUME(Bits != 0)
321   Объявляет — const int32 LowestBitIndex = (int32)FMath::CountTrailingZeros64(Bits) + (WordIndex << NumBitsPerWordLog2);
322   Если (LowestBitIndex < LocalNumBits)
324     Возвращает LowestBitIndex
328 Возвращает INDEX_NONE
```

<a id="sym-1210545"></a>

## TStaticBitArray::ToString

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 334 · function

```
FString TStaticBitArray::ToString() const
```

AST · строки 334–345

```
336 Объявляет — FString Str;
337 Вызывает Str.Empty(NumBits)
339 Цикл — for(int32 Index = NumBits - 1; Index >= 0; --Index)
341   Обновляет Str операцией += с operator[](Index) ? TEXT('1') : TEXT('0')
344 Возвращает Str
```

<a id="sym-1210546"></a>

## TStaticBitArray::Serialize

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 347 · function

```
void TStaticBitArray::Serialize(FArchive & Ar)
```

AST · строки 347–359

```
349 Объявляет — uint32 ArchivedNumWords = NumWords;
350 Операция — Ar << ArchivedNumWords
352 Если (Ar.IsLoading())
354   Вызывает FMemory::Memset(Words, 0, sizeof(Words))
355   Записывает в ArchivedNumWords значение FMath::Min(NumWords, ArchivedNumWords)
358 Вызывает Ar.Serialize(Words, ArchivedNumWords * sizeof(Words[0]))
```

<a id="sym-1210547"></a>

## TStaticBitArray::Fill

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 364 · function

```
void TStaticBitArray::Fill(bool Value)
```

AST · строки 364–367

```
366 Вызывает FMemory::Memset(Words, Value ? 0xFF : 0x00, sizeof(Words))
```

<a id="sym-1210548"></a>

## TStaticBitArray::Clear_

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 387 · function

```
void TStaticBitArray::Clear_()
```

AST · строки 387–393

```
389 Цикл — for(int32 Index = 0; Index < NumWords; ++Index)
391   Записывает в Words[Index] значение 0
```

<a id="sym-1210549"></a>

## TStaticBitArray::Trim_

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 398 · function

```
void TStaticBitArray::Trim_()
```

AST · строки 398–405

```
400 Объявляет — constexpr uint32 NumOverflowBits = NumBits % NumBitsPerWord;
401 Если (NumOverflowBits != 0)
403   Обновляет Words[NumWords-1] операцией &= с (WordType(1) << NumOverflowBits) - 1
```

<a id="sym-1210550"></a>

## TStaticBitArray::ErrorInvalid_

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 410 · function

```
void TStaticBitArray::ErrorInvalid_() const
```

AST · строки 410–413

```
412 Вызывает LowLevelFatalError(TEXT("invalid TStaticBitArray<NumBits> character"))
```

<a id="sym-1210551"></a>

## operator <<

Source/Runtime/Core/Public/Containers/StaticBitArray.h, строка 420 · function

```
FArchive & operator <<(FArchive & Ar,TStaticBitArray<NumBits> & BitArray)
```

Границы Ctags · строки 420–424

```
422 Вызывает BitArray.Serialize(Ar)
423 Возвращает Ar
```

<a id="sym-1210552"></a>

## TStridedView::TStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 52 · prototype

```
TStridedView::TStridedView()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210553"></a>

## TStridedView::TStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 58 · function

```
TStridedView::TStridedView(SizeType InBytesBetweenElements,OtherElementType * InFirstElementPtr,SizeType InNumElements)
```

AST · строки 58–66

```
59 Инициализирует — : FirstElementPtr(InFirstElementPtr) , BytesBetweenElements(InBytesBetweenElements) , NumElements(InNumElements)
63 Вызывает check(NumElements >= 0)
64 Вызывает check(BytesBetweenElements >= 0)
65 Вызывает check(BytesBetweenElements % alignof(ElementType) == 0)
```

<a id="sym-1210554"></a>

## TStridedView::TStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 72 · function

```
TStridedView::TStridedView(const TStridedView<OtherElementType,SizeType> & Other)
```

AST · строки 72–81

```
73 Инициализирует — : FirstElementPtr(nullptr) , BytesBetweenElements(Other.GetStride()) , NumElements(Other.Num())
77 Если (Other.Num())
79   Записывает в FirstElementPtr значение &Other[0]
```

<a id="sym-1210555"></a>

## TStridedView::IsValidIndex

Source/Runtime/Core/Public/Containers/StridedView.h, строка 83 · function

```
UE_FORCEINLINE_HINT bool TStridedView::IsValidIndex(SizeType Index) const
```

AST · строки 83–86

```
85 Возвращает (Index >= 0) && (Index < NumElements)
```

<a id="sym-1210556"></a>

## TStridedView::IsEmpty

Source/Runtime/Core/Public/Containers/StridedView.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool TStridedView::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumElements и правого операнда 0.

AST · строки 88–91

```
90 Возвращает NumElements == 0
```

<a id="sym-1210557"></a>

## TStridedView::Num

Source/Runtime/Core/Public/Containers/StridedView.h, строка 93 · function

```
UE_FORCEINLINE_HINT SizeType TStridedView::Num() const
```

AST · строки 93–96

```
95 Возвращает NumElements
```

<a id="sym-1210558"></a>

## TStridedView::GetStride

Source/Runtime/Core/Public/Containers/StridedView.h, строка 98 · function

```
UE_FORCEINLINE_HINT SizeType TStridedView::GetStride() const
```

AST · строки 98–101

```
100 Возвращает BytesBetweenElements
```

<a id="sym-1210559"></a>

## TStridedView::GetUnsafe

Source/Runtime/Core/Public/Containers/StridedView.h, строка 103 · function

```
UE_FORCEINLINE_HINT ElementType & TStridedView::GetUnsafe(SizeType Index) const
```

Границы Ctags · строки 103–106

```
105 Возвращает *GetElementPtrUnsafe(Index)
```

<a id="sym-1210560"></a>

## TStridedView::operator []

Source/Runtime/Core/Public/Containers/StridedView.h, строка 108 · function

```
UE_FORCEINLINE_HINT ElementType & TStridedView::operator [](SizeType Index) const
```

Границы Ctags · строки 108–111

```
110 Возвращает *GetElementPtr(Index)
```

<a id="sym-1210561"></a>

## TStridedView::FIterator::operator ++

Source/Runtime/Core/Public/Containers/StridedView.h, строка 118 · function

```
UE_FORCEINLINE_HINT FIterator & TStridedView::FIterator::operator ++()
```

Границы Ctags · строки 118–122

```
120 Операция — ++Index
121 Возвращает *this
```

<a id="sym-1210562"></a>

## TStridedView::FIterator::operator *

Source/Runtime/Core/Public/Containers/StridedView.h, строка 124 · function

```
UE_FORCEINLINE_HINT ElementType & TStridedView::FIterator::operator *()
```

Границы Ctags · строки 124–127

```
126 Возвращает *Owner->GetElementPtrUnsafe(Index)
```

<a id="sym-1210563"></a>

## TStridedView::FIterator::operator ==

Source/Runtime/Core/Public/Containers/StridedView.h, строка 129 · function

```
bool TStridedView::FIterator::operator ==(const FIterator & Other) const
```

AST · строки 129–133

```
131 Возвращает Owner == Other.Owner && Index == Other.Index
```

<a id="sym-1210564"></a>

## TStridedView::FIterator::operator !=

Source/Runtime/Core/Public/Containers/StridedView.h, строка 135 · function

```
UE_FORCEINLINE_HINT bool TStridedView::FIterator::operator !=(const FIterator & Other) const
```

AST · строки 135–138

```
137 Возвращает !(*this == Other)
```

<a id="sym-1210565"></a>

## TStridedView::begin

Source/Runtime/Core/Public/Containers/StridedView.h, строка 143 · function

```
UE_FORCEINLINE_HINT FIterator TStridedView::begin() const
```

AST · строки 143–143

```
143 Возвращает FIterator{ this, 0 }
```

<a id="sym-1210566"></a>

## TStridedView::end

Source/Runtime/Core/Public/Containers/StridedView.h, строка 144 · function

```
UE_FORCEINLINE_HINT FIterator TStridedView::end() const
```

AST · строки 144–144

```
144 Возвращает FIterator{ this, Num() }
```

<a id="sym-1210567"></a>

## TStridedView::RangeCheck

Source/Runtime/Core/Public/Containers/StridedView.h, строка 148 · function

```
UE_FORCEINLINE_HINT void TStridedView::RangeCheck(SizeType Index) const
```

Текст тела в диапазоне Ctags · строки 148–151

```
150 Строка реализации — checkf((Index >= 0) & (Index < NumElements), TEXT("Array index out of bounds: %" INT64_FMT " from an array of size %" INT64_FMT), int64(Index), int64(NumElements))
```

<a id="sym-1210568"></a>

## TStridedView::GetElementPtrUnsafe

Source/Runtime/Core/Public/Containers/StridedView.h, строка 153 · function

```
ElementType * TStridedView::GetElementPtrUnsafe(SizeType Index) const
```

AST · строки 153–161

```
155 Операция — using ByteType = typename std::conditional_t<std::is_const_v<ElementType>, const uint8, uint8>;
157 Объявляет — ByteType* AsBytes = reinterpret_cast<ByteType*>(FirstElementPtr);
158 Объявляет — ElementType* AsElement = reinterpret_cast<ElementType*>(AsBytes + uint64(Index) * uint64(BytesBetweenElements));
160 Возвращает AsElement
```

<a id="sym-1210569"></a>

## TStridedView::GetElementPtr

Source/Runtime/Core/Public/Containers/StridedView.h, строка 163 · function

```
ElementType * TStridedView::GetElementPtr(SizeType Index) const
```

AST · строки 163–167

```
165 Вызывает RangeCheck(Index)
166 Возвращает GetElementPtrUnsafe(Index)
```

<a id="sym-1210570"></a>

## MakeStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 177 · function

```
TStridedView<ElementType> MakeStridedView(int32 BytesBetweenElements,ElementType * FirstElement,int32 Count)
```

AST · строки 177–180

```
179 Возвращает TStridedView<ElementType>(BytesBetweenElements, FirstElement, Count)
```

<a id="sym-1210571"></a>

## MakeConstStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 183 · function

```
TConstStridedView<ElementType> MakeConstStridedView(int32 BytesBetweenElements,const ElementType * FirstElement,int32 Count)
```

AST · строки 183–186

```
185 Возвращает TConstStridedView<ElementType>(BytesBetweenElements, FirstElement, Count)
```

<a id="sym-1210572"></a>

## MakeStridedViewOfBase

Source/Runtime/Core/Public/Containers/StridedView.h, строка 189 · function

```
TStridedView<BaseStructureType> MakeStridedViewOfBase(TArrayView<DerivedStructureType> StructuredView)
```

AST · строки 189–193

```
191 Операция — static_assert(std::is_base_of_v<BaseStructureType, DerivedStructureType>, "Expecting derived structure type");
192 Возвращает MakeStridedView<BaseStructureType>((int32)sizeof(DerivedStructureType), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210573"></a>

## MakeConstStridedViewOfBase

Source/Runtime/Core/Public/Containers/StridedView.h, строка 196 · function

```
TConstStridedView<BaseStructureType> MakeConstStridedViewOfBase(TConstArrayView<DerivedStructureType> StructuredView)
```

AST · строки 196–200

```
198 Операция — static_assert(std::is_base_of_v<BaseStructureType, DerivedStructureType>, "Expecting derived structure type");
199 Возвращает MakeConstStridedView<BaseStructureType>((int32)sizeof(DerivedStructureType), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210574"></a>

## MakeStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 203 · function

```
TStridedView<StructureType> MakeStridedView(TArrayView<StructureType> StructuredView)
```

AST · строки 203–206

```
205 Возвращает MakeStridedView((int32)sizeof(StructureType), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210575"></a>

## MakeConstStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 209 · function

```
TConstStridedView<StructureType> MakeConstStridedView(TConstArrayView<StructureType> StructuredView)
```

AST · строки 209–212

```
211 Возвращает MakeConstStridedView((int32)sizeof(StructureType), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210576"></a>

## MakeStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 221 · function

```
TStridedView<ElementType> MakeStridedView(StructuredRangeType && StructuredRange,ElementType StructureType::* Member)
```

AST с фрагментами · строки 221–224

```
223 Возвращает TStridedView<ElementType>((int32)sizeof(*GetData(StructuredRange)), &(GetData(StructuredRange)->*Member), (int32)GetNum(StructuredRange))
```

<a id="sym-1210577"></a>

## MakeConstStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 233 · function

```
TConstStridedView<ElementType> MakeConstStridedView(StructuredRangeType && StructuredRange,const ElementType StructureType::* Member)
```

AST с фрагментами · строки 233–236

```
235 Возвращает TConstStridedView<ElementType>((int32)sizeof(*GetData(StructuredRange)), &(GetData(StructuredRange)->*Member), (int32)GetNum(StructuredRange))
```

<a id="sym-1210578"></a>

## MakeStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 239 · function

```
TStridedView<std::remove_reference_t<decltype(* GetData (StructuredRange)) >> MakeStridedView(StructuredRangeType && StructuredRange)
```

AST · строки 239–243

```
241 Объявляет — auto StructuredView = MakeArrayView(Forward<StructuredRangeType>(StructuredRange));
242 Возвращает MakeStridedView((int32)sizeof(*GetData(StructuredRange)), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210579"></a>

## MakeConstStridedView

Source/Runtime/Core/Public/Containers/StridedView.h, строка 246 · function

```
TConstStridedView<std::remove_reference_t<decltype(* GetData (StructuredRange)) >> MakeConstStridedView(StructuredRangeType && StructuredRange)
```

AST · строки 246–250

```
248 Объявляет — auto StructuredView = MakeArrayView(Forward<StructuredRangeType>(StructuredRange));
249 Возвращает MakeConstStridedView((int32)sizeof(*GetData(StructuredRange)), GetData(StructuredView), (int32)GetNum(StructuredView))
```

<a id="sym-1210580"></a>

## TStringConvert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 34 · function

```
void TStringConvert::Convert(To * Dest,int32 DestLen,const CharType * Source,int32 SourceLen)
```

AST · строки 34–38

```
36 Объявляет — To* Result = FPlatformString::Convert(Dest, DestLen, (const FromType*)Source, SourceLen);
37 Вызывает check(Result)
```

<a id="sym-1210581"></a>

## TStringConvert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 44 · function

```
int32 TStringConvert::ConvertedLength(const CharType * Source,int32 SourceLen)
```

AST · строки 44–47

```
46 Возвращает FPlatformString::ConvertedLength<To>((const FromType*)Source, SourceLen)
```

<a id="sym-1210582"></a>

## StringConv::IsValidCodepoint

Source/Runtime/Core/Public/Containers/StringConv.h, строка 53 · function

```
bool StringConv::IsValidCodepoint(const uint32 Codepoint)
```

AST · строки 53–61

```
55 Если ((Codepoint > 0x10FFFF) || // No Unicode codepoints above 10FFFFh, (for now!) (Codepoint == 0xFFFE) || (Codepoint == 0xFFFF))
58   Возвращает false
60 Возвращает true
```

<a id="sym-1210583"></a>

## StringConv::IsHighSurrogate

Source/Runtime/Core/Public/Containers/StringConv.h, строка 64 · function

```
UE_FORCEINLINE_HINT bool StringConv::IsHighSurrogate(const uint32 Codepoint)
```

AST · строки 64–67

```
66 Возвращает Codepoint >= HIGH_SURROGATE_START_CODEPOINT && Codepoint <= HIGH_SURROGATE_END_CODEPOINT
```

<a id="sym-1210584"></a>

## StringConv::IsLowSurrogate

Source/Runtime/Core/Public/Containers/StringConv.h, строка 70 · function

```
UE_FORCEINLINE_HINT bool StringConv::IsLowSurrogate(const uint32 Codepoint)
```

AST · строки 70–73

```
72 Возвращает Codepoint >= LOW_SURROGATE_START_CODEPOINT && Codepoint <= LOW_SURROGATE_END_CODEPOINT
```

<a id="sym-1210585"></a>

## StringConv::EncodeSurrogate

Source/Runtime/Core/Public/Containers/StringConv.h, строка 75 · function

```
UE_FORCEINLINE_HINT uint32 StringConv::EncodeSurrogate(const uint16 HighSurrogate,const uint16 LowSurrogate)
```

AST · строки 75–78

```
77 Возвращает ((HighSurrogate - HIGH_SURROGATE_START_CODEPOINT) << 10) + (LowSurrogate - LOW_SURROGATE_START_CODEPOINT) + 0x10000
```

<a id="sym-1210586"></a>

## StringConv::DecodeSurrogate

Source/Runtime/Core/Public/Containers/StringConv.h, строка 80 · function

```
void StringConv::DecodeSurrogate(const uint32 Codepoint,uint16 & OutHighSurrogate,uint16 & OutLowSurrogate)
```

AST · строки 80–85

```
82 Объявляет — const uint32 TmpCodepoint = Codepoint - 0x10000;
83 Записывает в OutHighSurrogate значение (uint16)((TmpCodepoint >> 10) + HIGH_SURROGATE_START_CODEPOINT)
84 Записывает в OutLowSurrogate значение (TmpCodepoint & 0x3FF) + LOW_SURROGATE_START_CODEPOINT
```

<a id="sym-1210587"></a>

## StringConv::IsEncodedSurrogate

Source/Runtime/Core/Public/Containers/StringConv.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool StringConv::IsEncodedSurrogate(const uint32 Codepoint)
```

AST · строки 88–91

```
90 Возвращает Codepoint >= ENCODED_SURROGATE_START_CODEPOINT && Codepoint <= ENCODED_SURROGATE_END_CODEPOINT
```

<a id="sym-1210588"></a>

## StringConv::InlineCombineSurrogates_Buffer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 95 · function

```
int32 StringConv::InlineCombineSurrogates_Buffer(CharType * StrBuffer,int32 StrLen)
```

AST · строки 95–150

```
97 Операция — static_assert(sizeof(CharType) == 4, "CharType must be 4-bytes!");
99 Цикл — for (int32 Index = 0; Index < StrLen; ++Index)
101   Объявляет — CharType Codepoint = StrBuffer[Index];
104   Если (StringConv::IsHighSurrogate(Codepoint))
107     Если ((Index + 1) >= StrLen)
110       Записывает в StrBuffer[Index] значение UNICODE_BOGUS_CHAR_CODEPOINT
111       Выходит из ближайшего цикла или switch — break;
114     Объявляет — const uint32 HighCodepoint = Codepoint;
115     Записывает в Codepoint значение StrBuffer[Index + 1]
118     Если (StringConv::IsLowSurrogate(Codepoint))
120       Объявляет — const uint32 LowCodepoint = Codepoint;
123       Записывает в Codepoint значение StringConv::EncodeSurrogate(static_cast<uint16>(HighCodepoint), static_cast<uint16>(LowCodepoint))
125       Записывает в StrBuffer[Index] значение Codepoint
127       Объявляет — const int32 ArrayNum = StrLen + 1;
128       Объявляет — const int32 IndexToRemove = Index + 1;
129       Объявляет — const int32 NumToMove = ArrayNum - IndexToRemove - 1;
130       Если (NumToMove > 0)
132         Вызывает FMemory::Memmove(StrBuffer + IndexToRemove, StrBuffer + IndexToRemove + 1, NumToMove * sizeof(CharType))
135       Операция — --StrLen
136       Переходит к следующей итерации — continue;
140     Записывает в StrBuffer[Index] значение UNICODE_BOGUS_CHAR_CODEPOINT
142   Иначе
142     Если (StringConv::IsLowSurrogate(Codepoint))
145       Записывает в StrBuffer[Index] значение UNICODE_BOGUS_CHAR_CODEPOINT
149 Возвращает StrLen
```

<a id="sym-1210589"></a>

## StringConv::InlineCombineSurrogates_Array

Source/Runtime/Core/Public/Containers/StringConv.h, строка 155 · function

```
void StringConv::InlineCombineSurrogates_Array(TArray<TCHAR,AllocatorType> & StrBuffer)
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1210590"></a>

## StringConv::GetLegacyFromType

Source/Runtime/Core/Public/Containers/StringConv.h, строка 163 · prototype

```
ConverterType::LegacyFromType StringConv::GetLegacyFromType(typename ConverterType::LegacyFromType *)
```

Комментарий исходника

```
Helper functions for getting the conversion type from a converter
```

<a id="sym-1210591"></a>

## StringConv::GetLegacyFromType

Source/Runtime/Core/Public/Containers/StringConv.h, строка 166 · prototype

```
FUnused StringConv::GetLegacyFromType(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1210592"></a>

## UE::Core::Private::FCountingOutputIterator::FCountingOutputIterator

Source/Runtime/Core/Public/Containers/StringConv.h, строка 176 · function

```
UE::Core::Private::FCountingOutputIterator::FCountingOutputIterator()
```

AST · строки 176–179

```
177 Инициализирует — : Counter(0)
178 Пустое тело функции.
```

<a id="sym-1210593"></a>

## UE::Core::Private::FCountingOutputIterator::operator *

Source/Runtime/Core/Public/Containers/StringConv.h, строка 181 · function

```
const FCountingOutputIterator & UE::Core::Private::FCountingOutputIterator::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 181–184

```
183 Возвращает *this
```

<a id="sym-1210594"></a>

## UE::Core::Private::FCountingOutputIterator::operator ++

Source/Runtime/Core/Public/Containers/StringConv.h, строка 186 · function

```
const FCountingOutputIterator & UE::Core::Private::FCountingOutputIterator::operator ++()
```

Границы Ctags · строки 186–190

```
188 Операция — ++Counter
189 Возвращает *this
```

<a id="sym-1210595"></a>

## UE::Core::Private::FCountingOutputIterator::operator ++

Source/Runtime/Core/Public/Containers/StringConv.h, строка 191 · function

```
const FCountingOutputIterator & UE::Core::Private::FCountingOutputIterator::operator ++(int)
```

Границы Ctags · строки 191–195

```
193 Операция — ++Counter
194 Возвращает *this
```

<a id="sym-1210596"></a>

## UE::Core::Private::FCountingOutputIterator::operator +=

Source/Runtime/Core/Public/Containers/StringConv.h, строка 196 · function

```
const FCountingOutputIterator & UE::Core::Private::FCountingOutputIterator::operator +=(const int32 Amount)
```

Границы Ctags · строки 196–200

```
198 Обновляет Counter операцией += с Amount
199 Возвращает *this
```

<a id="sym-1210597"></a>

## UE::Core::Private::FCountingOutputIterator::operator =

Source/Runtime/Core/Public/Containers/StringConv.h, строка 203 · function

```
T UE::Core::Private::FCountingOutputIterator::operator =(T Val) const
```

AST · строки 203–206

```
205 Возвращает Val
```

<a id="sym-1210598"></a>

## UE::Core::Private::operator -

Source/Runtime/Core/Public/Containers/StringConv.h, строка 208 · function

```
int32 UE::Core::Private::operator -(FCountingOutputIterator Lhs,FCountingOutputIterator Rhs)
```

AST · строки 208–211

```
210 Возвращает Lhs.Counter - Rhs.Counter
```

<a id="sym-1210599"></a>

## UE::Core::Private::FCountingOutputIterator::GetCount

Source/Runtime/Core/Public/Containers/StringConv.h, строка 213 · function

```
int32 UE::Core::Private::FCountingOutputIterator::GetCount() const
```

AST · строки 213–216

```
215 Возвращает Counter
```

<a id="sym-1210600"></a>

## UE::Core::Private::FTCHARToUTF8_Convert::Utf8FromCodepoint

Source/Runtime/Core/Public/Containers/StringConv.h, строка 241 · function

```
int32 UE::Core::Private::FTCHARToUTF8_Convert::Utf8FromCodepoint(uint32 Codepoint,BufferType OutputIterator,uint32 OutputIteratorByteSizeRemaining)
```

AST · строки 241–294

```
244 Если (OutputIteratorByteSizeRemaining < sizeof(ToType))
246   Возвращает 0
249 Объявляет — const BufferType OutputIteratorStartPosition = OutputIterator;
251 Если (!StringConv::IsValidCodepoint(Codepoint))
253   Записывает в Codepoint значение UNICODE_BOGUS_CHAR_CODEPOINT
255 Иначе
255   Если (StringConv::IsHighSurrogate(Codepoint) || StringConv::IsLowSurrogate(Codepoint))
257     Записывает в Codepoint значение UNICODE_BOGUS_CHAR_CODEPOINT
261 Если (Codepoint < 0x80)
263   Записывает в *(OutputIterator++) значение (ToType)Codepoint
265 Иначе
265   Если (Codepoint < 0x800)
267     Если (OutputIteratorByteSizeRemaining >= 2)
269       Записывает в *(OutputIterator++) значение (ToType)((Codepoint >> 6) | 128 | 64)
270       Записывает в *(OutputIterator++) значение (ToType)((Codepoint & 0x3F) | 128)
273   Иначе
273     Если (Codepoint < 0x10000)
275       Если (OutputIteratorByteSizeRemaining >= 3)
277         Записывает в *(OutputIterator++) значение (ToType) ((Codepoint >> 12) | 128 | 64 | 32)
278         Записывает в *(OutputIterator++) значение (ToType)(((Codepoint >> 6) & 0x3F) | 128)
279         Записывает в *(OutputIterator++) значение (ToType) ((Codepoint & 0x3F) | 128)
282     Иначе
284       Если (OutputIteratorByteSizeRemaining >= 4)
286         Записывает в *(OutputIterator++) значение (ToType) ((Codepoint >> 18) | 128 | 64 | 32 | 16)
287         Записывает в *(OutputIterator++) значение (ToType)(((Codepoint >> 12) & 0x3F) | 128)
288         Записывает в *(OutputIterator++) значение (ToType)(((Codepoint >> 6 ) & 0x3F) | 128)
289         Записывает в *(OutputIterator++) значение (ToType) ((Codepoint & 0x3F) | 128)
293 Возвращает UE_PTRDIFF_TO_INT32(OutputIterator - OutputIteratorStartPosition)
```

<a id="sym-1210601"></a>

## UE::Core::Private::FTCHARToUTF8_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 310 · function

```
int32 UE::Core::Private::FTCHARToUTF8_Convert::Convert(IntendedToType * Dest,int32 DestLen,const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 310–319

```
312 Объявляет — IntendedToType* Result = FPlatformString::Convert(Dest, DestLen, (const FromType*)Source, SourceLen);
313 Если (!Result)
315   Возвращает -1
318 Возвращает (int32)(Result - Dest)
```

<a id="sym-1210602"></a>

## UE::Core::Private::FTCHARToUTF8_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 324 · function

```
UE_FORCEINLINE_HINT int32 UE::Core::Private::FTCHARToUTF8_Convert::Convert(ToType * Dest,int32 DestLen,const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 324–328

```
327 Возвращает FTCHARToUTF8_Convert::Convert((IntendedToType*)Dest, DestLen, Source, SourceLen)
```

<a id="sym-1210603"></a>

## UE::Core::Private::FTCHARToUTF8_Convert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 339 · function

```
UE_FORCEINLINE_HINT int32 UE::Core::Private::FTCHARToUTF8_Convert::ConvertedLength(const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 339–342

```
341 Возвращает FPlatformString::ConvertedLength<IntendedToType>((const FromType*)Source, SourceLen)
```

<a id="sym-1210604"></a>

## UE::Core::Private::FFromStrCast::FFromStrCast

Source/Runtime/Core/Public/Containers/StringConv.h, строка 355 · prototype

```
UE::Core::Private::FFromStrCast::FFromStrCast()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210605"></a>

## FUTF8ToTCHAR_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 380 · function

```
UE_FORCEINLINE_HINT void FUTF8ToTCHAR_Convert::Convert(ToType * Dest,const int32 DestLen,const SrcBufferType * Source,const int32 SourceLen)
```

AST · строки 380–383

```
382 Вызывает FPlatformString::Convert(Dest, DestLen, (const FromType*)Source, SourceLen)
```

<a id="sym-1210606"></a>

## FUTF8ToTCHAR_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 384 · function

```
UE_FORCEINLINE_HINT void FUTF8ToTCHAR_Convert::Convert(ToType * Dest,const int32 DestLen,const LegacyFromType * Source,const int32 SourceLen)
```

AST · строки 384–387

```
386 Вызывает FPlatformString::Convert(Dest, DestLen, (const FromType*)Source, SourceLen)
```

<a id="sym-1210607"></a>

## FUTF8ToTCHAR_Convert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 400 · function

```
int32 FUTF8ToTCHAR_Convert::ConvertedLength(const SrcBufferType * Source,const int32 SourceLen)
```

AST · строки 400–403

```
402 Возвращает FPlatformString::ConvertedLength<ToType>((const FromType*)Source, SourceLen)
```

<a id="sym-1210608"></a>

## FUTF8ToTCHAR_Convert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 404 · function

```
int32 FUTF8ToTCHAR_Convert::ConvertedLength(const LegacyFromType * Source,const int32 SourceLen)
```

AST · строки 404–407

```
406 Возвращает FPlatformString::ConvertedLength<ToType>((const FromType*)Source, SourceLen)
```

<a id="sym-1210609"></a>

## TUTF32ToUTF16_Convert::Utf16FromCodepoint

Source/Runtime/Core/Public/Containers/StringConv.h, строка 429 · function

```
int32 TUTF32ToUTF16_Convert::Utf16FromCodepoint(uint32 Codepoint,BufferType OutputIterator,uint32 OutputIteratorNumRemaining)
```

AST · строки 429–474

```
432 Если (OutputIteratorNumRemaining < 1)
434   Возвращает 0
437 Объявляет — const BufferType OutputIteratorStartPosition = OutputIterator;
439 Если (!StringConv::IsValidCodepoint(Codepoint))
441   Записывает в Codepoint значение UNICODE_BOGUS_CHAR_CODEPOINT
443 Иначе
443   Если (StringConv::IsHighSurrogate(Codepoint) || StringConv::IsLowSurrogate(Codepoint))
445     Записывает в Codepoint значение UNICODE_BOGUS_CHAR_CODEPOINT
449 Если (StringConv::IsEncodedSurrogate(Codepoint))
452   Если (OutputIteratorNumRemaining >= 2)
454     Объявляет — uint16 HighSurrogate = 0;
455     Объявляет — uint16 LowSurrogate = 0;
456     Вызывает StringConv::DecodeSurrogate(Codepoint, HighSurrogate, LowSurrogate)
458     Записывает в *(OutputIterator++) значение (ToType)HighSurrogate
459     Записывает в *(OutputIterator++) значение (ToType)LowSurrogate
462 Иначе
462   Если (Codepoint > ENCODED_SURROGATE_END_CODEPOINT)
465     Записывает в *(OutputIterator++) значение UNICODE_BOGUS_CHAR_CODEPOINT
467   Иначе
470     Записывает в *(OutputIterator++) значение (ToType)Codepoint
473 Возвращает UE_PTRDIFF_TO_INT32(OutputIterator - OutputIteratorStartPosition)
```

<a id="sym-1210610"></a>

## TUTF32ToUTF16_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 488 · function

```
UE_FORCEINLINE_HINT void TUTF32ToUTF16_Convert::Convert(ToType * Dest,int32 DestLen,const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 488–491

```
490 Вызывает Convert_Impl(Dest, DestLen, (const FromType*)Source, SourceLen)
```

<a id="sym-1210611"></a>

## TUTF32ToUTF16_Convert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 502 · function

```
int32 TUTF32ToUTF16_Convert::ConvertedLength(const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 502–509

```
504 Объявляет — UE::Core::Private::FCountingOutputIterator Dest;
505 Объявляет — const int32 DestLen = SourceLen * 2;
506 Вызывает Convert_Impl(Dest, DestLen, (const FromType*)Source, SourceLen)
508 Возвращает Dest.GetCount()
```

<a id="sym-1210612"></a>

## TUTF32ToUTF16_Convert::Convert_Impl

Source/Runtime/Core/Public/Containers/StringConv.h, строка 513 · function

```
void TUTF32ToUTF16_Convert::Convert_Impl(DestBufferType & Dest,int32 DestLen,const FromType * Source,const int32 SourceLen)
```

AST · строки 513–525

```
515 Цикл — for (int32 i = 0; i < SourceLen; ++i)
517   Объявляет — uint32 Codepoint = static_cast<uint32>(Source[i]);
519   Если (!WriteCodepointToBuffer(Codepoint, Dest, DestLen))
522     Завершает вызов без значения
```

<a id="sym-1210613"></a>

## TUTF32ToUTF16_Convert::WriteCodepointToBuffer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 528 · function

```
bool TUTF32ToUTF16_Convert::WriteCodepointToBuffer(const uint32 Codepoint,DestBufferType & Dest,int32 & DestLen)
```

AST · строки 528–539

```
530 Объявляет — int32 WrittenChars = Utf16FromCodepoint(Codepoint, Dest, DestLen);
531 Если (WrittenChars < 1)
533   Возвращает false
536 Обновляет Dest операцией += с WrittenChars
537 Обновляет DestLen операцией -= с WrittenChars
538 Возвращает true
```

<a id="sym-1210614"></a>

## TUTF16ToUTF32_Convert::Convert

Source/Runtime/Core/Public/Containers/StringConv.h, строка 564 · function

```
UE_FORCEINLINE_HINT void TUTF16ToUTF32_Convert::Convert(ToType * Dest,const int32 DestLen,const SrcBufferType * Source,const int32 SourceLen)
```

AST · строки 564–567

```
566 Вызывает Convert_Impl(Dest, DestLen, (const FromType*)Source, SourceLen)
```

<a id="sym-1210615"></a>

## TUTF16ToUTF32_Convert::ConvertedLength

Source/Runtime/Core/Public/Containers/StringConv.h, строка 580 · function

```
int32 TUTF16ToUTF32_Convert::ConvertedLength(const SrcBufferType * Source,const int32 SourceLen)
```

AST · строки 580–586

```
582 Объявляет — UE::Core::Private::FCountingOutputIterator Dest;
583 Вызывает Convert_Impl(Dest, MAX_int32, (const FromType*)Source, SourceLen)
585 Возвращает Dest.GetCount()
```

<a id="sym-1210616"></a>

## TUTF16ToUTF32_Convert::CodepointFromUtf16

Source/Runtime/Core/Public/Containers/StringConv.h, строка 589 · function

```
uint32 TUTF16ToUTF32_Convert::CodepointFromUtf16(const FromType * & SourceString,const uint32 SourceLengthRemaining)
```

AST · строки 589–640

```
591 Вызывает checkSlow(SourceLengthRemaining > 0)
593 Объявляет — const FromType* CodeUnitPtr = SourceString;
595 Объявляет — uint32 Codepoint = *CodeUnitPtr;
598 Если (StringConv::IsHighSurrogate(Codepoint))
601   Если (SourceLengthRemaining < 2)
604     Обновляет SourceString операцией += с SourceLengthRemaining
605     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
608   Объявляет — const uint16 HighSurrogate = (uint16)Codepoint;
609   Записывает в Codepoint значение *(++CodeUnitPtr)
612   Если (StringConv::IsLowSurrogate(Codepoint))
614     Объявляет — const uint16 LowSurrogate = (uint16)Codepoint;
617     Записывает в Codepoint значение StringConv::EncodeSurrogate(HighSurrogate, LowSurrogate)
619     Обновляет SourceString операцией += с 2
620     Возвращает Codepoint
622   Иначе
624     Операция — ++SourceString
625     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
628 Иначе
628   Если (StringConv::IsLowSurrogate(Codepoint))
631     Операция — ++SourceString
632     Возвращает UNICODE_BOGUS_CHAR_CODEPOINT
634   Иначе
637     Операция — ++SourceString
638     Возвращает Codepoint
```

<a id="sym-1210617"></a>

## TUTF16ToUTF32_Convert::Convert_Impl

Source/Runtime/Core/Public/Containers/StringConv.h, строка 646 · function

```
void TUTF16ToUTF32_Convert::Convert_Impl(DestBufferType & ConvertedBuffer,int32 DestLen,const FromType * Source,const int32 SourceLen)
```

AST · строки 646–657

```
648 Объявляет — const FromType* SourceEnd = Source + SourceLen;
649 Цикл с условием — while (Source < SourceEnd && DestLen > 0)
652   Объявляет — uint32 Codepoint = CodepointFromUtf16(Source, SourceEnd - Source);
654   Записывает в *(ConvertedBuffer++) значение Codepoint
655   Операция — --DestLen
```

<a id="sym-1210618"></a>

## TStringConversion::Init

Source/Runtime/Core/Public/Containers/StringConv.h, строка 679 · function

```
void TStringConversion::Init(const FromType * Source,int32 SourceLen,UE::Core::Private::ENullTerminatedString NullTerminated)
```

AST · строки 679–691

```
681 Объявляет — int32 NullOffset = (NullTerminated == UE::Core::Private::ENullTerminatedString::Yes) ? 1 : 0;
683 Записывает в StringLength значение Converter::ConvertedLength(Source, SourceLen)
685 Объявляет — int32 BufferSize = StringLength + NullOffset;
687 Вызывает AllocatorType::ResizeAllocation(0, BufferSize, sizeof(ToType))
689 Записывает в Ptr значение (ToType*)AllocatorType::GetAllocation()
690 Вызывает Converter::Convert(Ptr, BufferSize, Source, SourceLen + NullOffset)
```

<a id="sym-1210619"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 695 · prototype

```
TStringConversion::TStringConversion(TStringConversion &&)
```

Явное объявление · строки 695–695

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1210620"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 696 · prototype

```
TStringConversion::TStringConversion(const TStringConversion &)
```

Явное объявление · строки 696–696

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1210621"></a>

## TStringConversion::operator =

Source/Runtime/Core/Public/Containers/StringConv.h, строка 697 · prototype

```
TStringConversion & TStringConversion::operator =(TStringConversion &&)
```

Явное объявление · строки 697–697

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1210622"></a>

## TStringConversion::operator =

Source/Runtime/Core/Public/Containers/StringConv.h, строка 698 · prototype

```
TStringConversion & TStringConversion::operator =(const TStringConversion &)
```

Явное объявление · строки 698–698

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1210623"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 704 · function

```
TStringConversion::TStringConversion(const SrcBufferType * Source)
```

AST · строки 704–715

```
706 Если (Source)
708   Вызывает Init((const FromType*)Source, TCString<FromType>::Strlen((const FromType*)Source), UE::Core::Private::ENullTerminatedString::Yes)
710 Иначе
712   Записывает в Ptr значение nullptr
713   Записывает в StringLength значение 0
```

<a id="sym-1210624"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 716 · function

```
TStringConversion::TStringConversion(const LegacyFromType * Source)
```

AST · строки 716–719

```
717 Инициализирует — : TStringConversion((const FromType*)Source)
718 Пустое тело функции.
```

<a id="sym-1210625"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 725 · function

```
TStringConversion::TStringConversion(const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 725–744

```
727 Если (Source)
729   Объявляет — UE::Core::Private::ENullTerminatedString NullTerminated = UE::Core::Private::ENullTerminatedString::No;
730   Если (SourceLen > 0 && ((const FromType*)Source)[SourceLen-1] == 0)
733     Записывает в NullTerminated значение UE::Core::Private::ENullTerminatedString::Yes
734     Обновляет SourceLen операцией -= с 1
737   Вызывает Init((const FromType*)Source, SourceLen, NullTerminated)
739 Иначе
741   Записывает в Ptr значение nullptr
742   Записывает в StringLength значение 0
```

<a id="sym-1210626"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 745 · function

```
TStringConversion::TStringConversion(const LegacyFromType * Source,int32 SourceLen)
```

AST · строки 745–748

```
746 Инициализирует — : TStringConversion((const FromType*)Source, SourceLen)
747 Пустое тело функции.
```

<a id="sym-1210627"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 750 · function

```
TStringConversion::TStringConversion(UE::Core::Private::FFromStrCast,const FromType * Source,int32 SourceLen)
```

Передаёт управление Init с аргументами Source, SourceLen, UE::Core::Private::ENullTerminatedString::No. Сам вызов записан как отдельная инструкция.

AST · строки 750–753

```
752 Вызывает Init(Source, SourceLen, UE::Core::Private::ENullTerminatedString::No)
```

<a id="sym-1210628"></a>

## TStringConversion::TStringConversion

Source/Runtime/Core/Public/Containers/StringConv.h, строка 767 · function

```
TStringConversion::TStringConversion(FromRangeType && Source)
```

AST · строки 767–770

```
768 Инициализирует — : TStringConversion((const FromType*)GetData(Source), GetNum(Source))
769 Пустое тело функции.
```

<a id="sym-1210629"></a>

## TStringConversion::Get

Source/Runtime/Core/Public/Containers/StringConv.h, строка 778 · function

```
UE_FORCEINLINE_HINT const ToType * TStringConversion::Get() const
```

Границы Ctags · строки 778–781

```
780 Возвращает Ptr
```

<a id="sym-1210630"></a>

## TStringConversion::Length

Source/Runtime/Core/Public/Containers/StringConv.h, строка 788 · function

```
UE_FORCEINLINE_HINT int32 TStringConversion::Length() const
```

AST · строки 788–791

```
790 Возвращает StringLength
```

<a id="sym-1210631"></a>

## GetData

Source/Runtime/Core/Public/Containers/StringConv.h, строка 799 · function

```
decltype(Conversion.Get ()) GetData(const TStringConversion<Converter,DefaultConversionSize> & Conversion)
```

Возвращает результат Conversion.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–802

```
801 Возвращает Conversion.Get()
```

<a id="sym-1210632"></a>

## GetNum

Source/Runtime/Core/Public/Containers/StringConv.h, строка 805 · function

```
decltype(Conversion.Length ()) GetNum(const TStringConversion<Converter,DefaultConversionSize> & Conversion)
```

Возвращает результат Conversion.Length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает Conversion.Length()
```

<a id="sym-1210633"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 841 · function

```
TStringPointer::TStringPointer(const SrcBufferType * Source)
```

AST · строки 841–853

```
843 Если (Source)
845   Записывает в Ptr значение (const ToType*)Source
846   Записывает в StringLength значение -1
848 Иначе
850   Записывает в Ptr значение nullptr
851   Записывает в StringLength значение 0
```

<a id="sym-1210634"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 859 · function

```
TStringPointer::TStringPointer(const SrcBufferType * Source,int32 SourceLen)
```

AST · строки 859–877

```
861 Если (Source)
863   Если (SourceLen > 0 && ((const FromType*)Source)[SourceLen-1] == 0)
866     Обновляет SourceLen операцией -= с 1
869   Записывает в Ptr значение (const ToType*)Source
870   Записывает в StringLength значение SourceLen
872 Иначе
874   Записывает в Ptr значение nullptr
875   Записывает в StringLength значение 0
```

<a id="sym-1210635"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 880 · function

```
TStringPointer::TStringPointer(UE::Core::Private::FFromStrCast,const FromType * Source,int32 SourceLen)
```

AST · строки 880–884

```
881 Инициализирует — : Ptr((const ToType*)Source) , StringLength(SourceLen)
883 Пустое тело функции.
```

<a id="sym-1210636"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 898 · function

```
TStringPointer::TStringPointer(FromRangeType && Source)
```

AST · строки 898–901

```
899 Инициализирует — : TStringPointer((const FromType*)GetData(Source), GetNum(Source))
900 Пустое тело функции.
```

<a id="sym-1210637"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 906 · prototype

```
TStringPointer::TStringPointer(TStringPointer && Other)
```

Явное объявление · строки 906–906

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210638"></a>

## TStringPointer::Get

Source/Runtime/Core/Public/Containers/StringConv.h, строка 915 · function

```
UE_FORCEINLINE_HINT const ToType * TStringPointer::Get() const
```

Границы Ctags · строки 915–918

```
917 Возвращает Ptr
```

<a id="sym-1210639"></a>

## TStringPointer::Length

Source/Runtime/Core/Public/Containers/StringConv.h, строка 925 · function

```
UE_FORCEINLINE_HINT int32 TStringPointer::Length() const
```

AST · строки 925–928

```
927 Возвращает StringLength == -1 ? TCString<ToType>::Strlen(Ptr) : StringLength
```

<a id="sym-1210640"></a>

## TStringPointer::TStringPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 932 · prototype

```
TStringPointer::TStringPointer(const TStringPointer &)
```

Явное объявление · строки 932–932

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1210641"></a>

## TStringPointer::operator =

Source/Runtime/Core/Public/Containers/StringConv.h, строка 933 · prototype

```
TStringPointer & TStringPointer::operator =(const TStringPointer &)
```

Явное объявление · строки 933–933

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1210642"></a>

## GetData

Source/Runtime/Core/Public/Containers/StringConv.h, строка 940 · function

```
decltype(Pointer.Get ()) GetData(const TStringPointer<FromType,ToType> & Pointer)
```

Возвращает результат Pointer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает Pointer.Get()
```

<a id="sym-1210643"></a>

## GetNum

Source/Runtime/Core/Public/Containers/StringConv.h, строка 946 · function

```
decltype(Pointer.Length ()) GetNum(const TStringPointer<FromType,ToType> & Pointer)
```

Возвращает результат Pointer.Length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает Pointer.Length()
```

<a id="sym-1210644"></a>

## StringCast

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1119 · function

```
auto StringCast(const From * Str)
```

AST · строки 1119–1129

```
1121 Если (TIsCharEncodingCompatibleWith_V<From, To>)
1123   Возвращает TStringPointer<To>((const To*)Str)
1125 Иначе
1127   Возвращает TStringConversion<TStringConvert<From, To>, DefaultConversionSize>(Str)
```

<a id="sym-1210645"></a>

## StringCast

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1153 · function

```
auto StringCast(const From * Str,int32 Len)
```

AST · строки 1153–1163

```
1155 Если (TIsCharEncodingCompatibleWith_V<From, To>)
1157   Возвращает TStringPointer<To>((const To*)Str, Len)
1159 Иначе
1161   Возвращает TStringConversion<TStringConvert<From, To>, DefaultConversionSize>(Str, Len)
```

<a id="sym-1210646"></a>

## StrCast

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1190 · function

```
auto StrCast(const From * Str,int32 Len)
```

AST · строки 1190–1200

```
1192 Если (TIsCharEncodingCompatibleWith_V<From, To>)
1194   Возвращает TStringPointer<To>(UE::Core::Private::FFromStrCast{}, (const To*)Str, Len)
1196 Иначе
1198   Возвращает TStringConversion<TStringConvert<From, To>, DefaultConversionSize>(UE::Core::Private::FFromStrCast{}, Str, Len)
```

<a id="sym-1210647"></a>

## CharCast

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1210 · function

```
To CharCast(From Ch)
```

AST · строки 1210–1215

```
1212 Объявляет — To Result;
1213 Вызывает FPlatformString::Convert(&Result, 1, &Ch, 1)
1214 Возвращает Result
```

<a id="sym-1210648"></a>

## TStringPassthru::TStringPassthru

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1226 · function

```
TStringPassthru::TStringPassthru(ToType * InDest,int32 InDestLen,int32 InSrcLen)
```

AST · строки 1226–1232

```
1227 Инициализирует — : Dest (InDest) , DestLen(InDestLen) , SrcLen (InSrcLen)
1231 Вызывает AllocatorType::ResizeAllocation(0, SrcLen, sizeof(FromType))
```

<a id="sym-1210649"></a>

## TStringPassthru::TStringPassthru

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1234 · function

```
UE_FORCEINLINE_HINT TStringPassthru::TStringPassthru(TStringPassthru && Other)
```

Передаёт управление AllocatorType::MoveToEmpty с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 1234–1237

```
1236 Вызывает AllocatorType::MoveToEmpty(Other)
```

<a id="sym-1210650"></a>

## TStringPassthru::Apply

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1239 · function

```
void TStringPassthru::Apply() const
```

AST · строки 1239–1244

```
1241 Объявляет — const FromType* Source = (const FromType*)AllocatorType::GetAllocation();
1242 Вызывает check(FPlatformString::ConvertedLength<ToType>(Source, SrcLen) <= DestLen)
1243 Вызывает FPlatformString::Convert(Dest, DestLen, Source, SrcLen)
```

<a id="sym-1210651"></a>

## TStringPassthru::Get

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1246 · function

```
UE_FORCEINLINE_HINT FromType * TStringPassthru::Get()
```

Границы Ctags · строки 1246–1249

```
1248 Возвращает (FromType*)AllocatorType::GetAllocation()
```

<a id="sym-1210652"></a>

## TStringPassthru::TStringPassthru

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1253 · prototype

```
TStringPassthru::TStringPassthru(const TStringPassthru &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1210653"></a>

## TStringPassthru::operator =

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1254 · prototype

```
TStringPassthru & TStringPassthru::operator =(const TStringPassthru &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1210654"></a>

## TPassthruPointer::TPassthruPointer

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1267 · function

```
UE_FORCEINLINE_HINT TPassthruPointer::TPassthruPointer(T * InPtr)
```

Границы Ctags · строки 1267–1270

```
1269 Пустое тело функции.
```

<a id="sym-1210655"></a>

## TPassthruPointer::Get

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1273 · function

```
UE_FORCEINLINE_HINT T * TPassthruPointer::Get() const
```

Границы Ctags · строки 1273–1276

```
1275 Возвращает Ptr
```

<a id="sym-1210656"></a>

## TPassthruPointer::Apply

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1278 · function

```
UE_FORCEINLINE_HINT void TPassthruPointer::Apply() const
```

AST · строки 1278–1280

```
1279 Пустое тело функции.
```

<a id="sym-1210657"></a>

## StringMemoryPassthru

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1319 · function

```
auto StringMemoryPassthru(To * Buffer,int32 BufferSize,int32 SourceLength)
```

AST · строки 1319–1330

```
1321 Если (TIsCharEncodingCompatibleWith_V<From, To>)
1323   Вызывает check(SourceLength <= BufferSize)
1324   Возвращает TPassthruPointer<From>((From*)Buffer)
1326 Иначе
1328   Возвращает TStringPassthru<To, From, DefaultConversionSize>(Buffer, BufferSize, SourceLength)
```

<a id="sym-1210658"></a>

## StringToArray

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1333 · function

```
TArray<ToType> StringToArray(const FromType * Src,int32 SrcLen)
```

AST · строки 1333–1342

```
1335 Объявляет — int32 DestLen = FPlatformString::ConvertedLength<ToType>(Src, SrcLen);
1337 Объявляет — TArray<ToType> Result;
1338 Вызывает Result.AddUninitialized(DestLen)
1339 Вызывает FPlatformString::Convert(Result.GetData(), DestLen, Src, SrcLen)
1341 Возвращает Result
```

<a id="sym-1210659"></a>

## StringToArray

Source/Runtime/Core/Public/Containers/StringConv.h, строка 1345 · function

```
UE_FORCEINLINE_HINT TArray<ToType> StringToArray(const FromType * Str)
```

AST · строки 1345–1348

```
1347 Возвращает StringToArray<ToType>(Str, TCString<FromType>::Strlen(Str) + 1)
```

<a id="sym-1210660"></a>

## TStringOverload::IsValidArgType

Source/Runtime/Core/Public/Containers/StringOverload.h, строка 38 · function

```
bool TStringOverload::IsValidArgType()
```

AST · строки 38–59

```
40 Операция — using DecayedArgType = std::decay_t<ArgType>;
42 Если (!TIsImplicitlyConstructible_V<StringType, DecayedArgType>)
44   Возвращает false
46 Иначе
46   Если (TIsContiguousContainer<DecayedArgType>::Value)
48     Возвращает TIsCharEncodingCompatibleWith_V<TElementType_T<DecayedArgType>, CharType>
50   Иначе
50     Если (std::is_pointer_v<DecayedArgType>)
52       Возвращает TIsCharEncodingCompatibleWith_V<std::remove_const_t<std::remove_pointer_t<DecayedArgType>>, CharType>
54     Иначе
56       Операция — static_assert(sizeof(ArgType) == 0, "Unsupported argument type passed to TStringOverload");
57       Возвращает false
```

<a id="sym-1210661"></a>

## TStringOverload::TStringOverload

Source/Runtime/Core/Public/Containers/StringOverload.h, строка 69 · function

```
TStringOverload::TStringOverload()
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1210662"></a>

## TStringOverload::TStringOverload

Source/Runtime/Core/Public/Containers/StringOverload.h, строка 77 · function

```
TStringOverload::TStringOverload(ArgType && Arg)
```

AST · строки 77–80

```
78 Инициализирует — : String((ArgType&&)Arg)
79 Пустое тело функции.
```

<a id="sym-1210663"></a>

## TStringOverload::MoveTemp

Source/Runtime/Core/Public/Containers/StringOverload.h, строка 82 · function

```
StringType && TStringOverload::MoveTemp()
```

Границы Ctags · строки 82–87

```
86 Возвращает (StringType&&)String
```

<a id="sym-1210664"></a>

## UE::Core::Private::CheckCharType

Source/Runtime/Core/Public/Containers/StringOverload.h, строка 95 · function

```
ArgType && UE::Core::Private::CheckCharType(ArgType && Arg)
```

Границы Ctags · строки 95–112

```
97 Операция — using DecayedArgType = std::decay_t<ArgType>;
99 Если (TIsContiguousContainer<DecayedArgType>::Value)
101   Операция — static_assert(std::is_same_v<const TElementType_T<DecayedArgType>, const CharType>, "Incorrect string type passed to UE_PRIVATE_TO_STRING macro");
103 Иначе
103   Если (std::is_pointer_v<DecayedArgType>)
105     Операция — static_assert(std::is_same_v<const std::remove_pointer_t<DecayedArgType>, const CharType>, "Incorrect string type passed to UE_PRIVATE_TO_STRING macro");
107   Иначе
109     Операция — static_assert(sizeof(ArgType) == 0, "Unsupported argument type passed to TStringOverload");
111 Возвращает (ArgType&&)Arg
```

<a id="sym-1210665"></a>

## UE::Core::Private::StringLength

Source/Runtime/Core/Public/Containers/StringView.h, строка 31 · function

```
int32 UE::Core::Private::StringLength(const CharType * InString)
```

AST с фрагментами · строки 31–49

```
33 Объявляет — int32 Count = 0;
34 Если (InString)
36   Операция — UE_IF_CONSTEVAL { while (*InString++) { ++Count; } }
43   Операция — else { Count = TCString<CharType>::Strlen(InString)
```

<a id="sym-1210666"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 122 · prototype

```
TStringView::TStringView()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210667"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 125 · function

```
TStringView::TStringView(const CharType * InData UE_LIFETIMEBOUND)
```

AST · строки 125–129

```
126 Инициализирует — : DataPtr(InData) , Size(UE::Core::Private::StringLength(InData))
128 Пустое тело функции.
```

<a id="sym-1210668"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 132 · function

```
TStringView::TStringView(const CharType * InData UE_LIFETIMEBOUND,int32 InSize)
```

AST · строки 132–136

```
133 Инициализирует — : DataPtr(InData) , Size(InSize)
135 Пустое тело функции.
```

<a id="sym-1210669"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 140 · function

```
TStringView::TStringView(const OtherCharType * InData UE_LIFETIMEBOUND)
```

AST · строки 140–144

```
141 Инициализирует — : DataPtr((const CharType*)InData) , Size(UE::Core::Private::StringLength((const CharType*)InData))
143 Пустое тело функции.
```

<a id="sym-1210670"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 148 · function

```
TStringView::TStringView(const OtherCharType * InData UE_LIFETIMEBOUND,int32 InSize)
```

AST · строки 148–152

```
149 Инициализирует — : DataPtr((const CharType*)InData) , Size(InSize)
151 Пустое тело функции.
```

<a id="sym-1210671"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 158 · function

```
requires (!std::is_pointer_v<std::decay_t<CharRangeType>> && UE::CCompatibleStringViewable<CharRangeType,CharType> &&!TIsTStringView_V<std::decay_t<CharRangeType>>) TStringView::TStringView(const CharRangeType & InRange UE_LIFETIMEBOUND)
```

AST · строки 158–162

```
159 Инициализирует — : DataPtr((const CharType*)GetDataHelper(InRange)) , Size(IntCastChecked<int32>(GetNum(InRange)))
161 Пустое тело функции.
```

<a id="sym-1210672"></a>

## TStringView::TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 168 · function

```
requires (!std::is_pointer_v<std::decay_t<CharRangeType>> && UE::CCompatibleStringViewable<CharRangeType,CharType> && TIsTStringView_V<std::decay_t<CharRangeType>>) TStringView::TStringView(const CharRangeType & InRange)
```

AST · строки 168–172

```
169 Инициализирует — : DataPtr((const CharType*)GetDataHelper(InRange)) , Size(IntCastChecked<int32>(GetNum(InRange)))
171 Пустое тело функции.
```

<a id="sym-1210673"></a>

## TStringView::operator =

Source/Runtime/Core/Public/Containers/StringView.h, строка 184 · function

```
UE_REWRITE TStringView & TStringView::operator =(const CharType * InData UE_LIFETIMEBOUND)
```

Границы Ctags · строки 184–187

```
186 Возвращает *this = TStringView(InData)
```

<a id="sym-1210674"></a>

## TStringView::operator =

Source/Runtime/Core/Public/Containers/StringView.h, строка 191 · function

```
UE_REWRITE TStringView & TStringView::operator =(const OtherCharType * InData UE_LIFETIMEBOUND)
```

Границы Ctags · строки 191–194

```
193 Возвращает *this = TStringView(InData)
```

<a id="sym-1210675"></a>

## TStringView::operator =

Source/Runtime/Core/Public/Containers/StringView.h, строка 200 · function

```
requires (!std::is_pointer_v<std::decay_t<CharRangeType>> && UE::CCompatibleStringViewable<CharRangeType,CharType> &&!TIsTStringView_V<std::decay_t<CharRangeType>>)UE_REWRITE TStringView & TStringView::operator =(const CharRangeType & InRange UE_LIFETIMEBOUND)
```

Границы Ctags · строки 200–203

```
202 Возвращает *this = TStringView(InRange)
```

<a id="sym-1210676"></a>

## TStringView::operator =

Source/Runtime/Core/Public/Containers/StringView.h, строка 209 · function

```
requires (!std::is_pointer_v<std::decay_t<CharRangeType>> && UE::CCompatibleStringViewable<CharRangeType,CharType> && TIsTStringView_V<std::decay_t<CharRangeType>>)UE_REWRITE TStringView & TStringView::operator =(const CharRangeType & InRange)
```

Границы Ctags · строки 209–212

```
211 Возвращает *this = TStringView(InRange)
```

<a id="sym-1210677"></a>

## TStringView::operator []

Source/Runtime/Core/Public/Containers/StringView.h, строка 219 · prototype

```
const CharType & TStringView::operator [](int32 Index) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210745)

Комментарий исходника

```
Access the character at the given index in the view.
```

<a id="sym-1210678"></a>

## TStringView::GetData

Source/Runtime/Core/Public/Containers/StringView.h, строка 222 · function

```
const CharType * TStringView::GetData() const
```

AST · строки 222–225

```
224 Возвращает DataPtr
```

<a id="sym-1210679"></a>

## TStringView::NumBytes

Source/Runtime/Core/Public/Containers/StringView.h, строка 230 · function

```
SIZE_T TStringView::NumBytes() const
```

AST · строки 230–233

```
232 Возвращает static_cast<SIZE_T>(Size) * sizeof(CharType)
```

<a id="sym-1210680"></a>

## TStringView::Len

Source/Runtime/Core/Public/Containers/StringView.h, строка 236 · function

```
int32 TStringView::Len() const
```

AST · строки 236–239

```
238 Возвращает Size
```

<a id="sym-1210681"></a>

## TStringView::IsEmpty

Source/Runtime/Core/Public/Containers/StringView.h, строка 242 · function

```
bool TStringView::IsEmpty() const
```

Результат определяет оператор == для левого операнда Size и правого операнда 0.

AST · строки 242–245

```
244 Возвращает Size == 0
```

<a id="sym-1210682"></a>

## TStringView::RemovePrefix

Source/Runtime/Core/Public/Containers/StringView.h, строка 250 · function

```
void TStringView::RemovePrefix(int32 CharCount)
```

AST · строки 250–254

```
252 Обновляет DataPtr операцией += с CharCount
253 Обновляет Size операцией -= с CharCount
```

<a id="sym-1210683"></a>

## TStringView::RemoveSuffix

Source/Runtime/Core/Public/Containers/StringView.h, строка 256 · function

```
void TStringView::RemoveSuffix(int32 CharCount)
```

AST · строки 256–259

```
258 Обновляет Size операцией -= с CharCount
```

<a id="sym-1210684"></a>

## TStringView::Reset

Source/Runtime/Core/Public/Containers/StringView.h, строка 261 · function

```
void TStringView::Reset()
```

AST · строки 261–265

```
263 Записывает в DataPtr значение nullptr
264 Записывает в Size значение 0
```

<a id="sym-1210685"></a>

## TStringView::CopyString

Source/Runtime/Core/Public/Containers/StringView.h, строка 278 · prototype

```
int32 TStringView::CopyString(CharType * Dest,int32 CharCount,int32 Position=0) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210746)

Комментарий исходника

```
Copy characters from the view into a destination buffer without null termination.

@param Dest Buffer to write into. Must have space for at least CharCount characters.
@param CharCount The maximum number of characters to copy.
@param Position The offset into the view from which to start copying.

@return The number of characters written to the destination buffer.
```

<a id="sym-1210686"></a>

## TStringView::SubStr

Source/Runtime/Core/Public/Containers/StringView.h, строка 281 · function

```
ViewType TStringView::SubStr(int32 Position,int32 CharCount) const
```

Возвращает результат Mid с аргументами Position, CharCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает Mid(Position, CharCount)
```

<a id="sym-1210687"></a>

## TStringView::Left

Source/Runtime/Core/Public/Containers/StringView.h, строка 287 · prototype

```
ViewType TStringView::Left(int32 CharCount) const
```

Комментарий исходника

```
Returns the left-most part of the view by taking the given number of characters from the left.
```

<a id="sym-1210688"></a>

## TStringView::LeftChop

Source/Runtime/Core/Public/Containers/StringView.h, строка 290 · prototype

```
ViewType TStringView::LeftChop(int32 CharCount) const
```

Комментарий исходника

```
Returns the left-most part of the view by chopping the given number of characters from the right.
```

<a id="sym-1210689"></a>

## TStringView::Right

Source/Runtime/Core/Public/Containers/StringView.h, строка 293 · prototype

```
ViewType TStringView::Right(int32 CharCount) const
```

Комментарий исходника

```
Returns the right-most part of the view by taking the given number of characters from the right.
```

<a id="sym-1210690"></a>

## TStringView::RightChop

Source/Runtime/Core/Public/Containers/StringView.h, строка 296 · prototype

```
ViewType TStringView::RightChop(int32 CharCount) const
```

Комментарий исходника

```
Returns the right-most part of the view by chopping the given number of characters from the left.
```

<a id="sym-1210691"></a>

## TStringView::Mid

Source/Runtime/Core/Public/Containers/StringView.h, строка 299 · prototype

```
ViewType TStringView::Mid(int32 Position,int32 CharCount=MAX_int32) const
```

Комментарий исходника

```
Returns the middle part of the view by taking up to the given number of characters from the given position.
```

<a id="sym-1210692"></a>

## TStringView::TrimStartAndEnd

Source/Runtime/Core/Public/Containers/StringView.h, строка 302 · prototype

```
ViewType TStringView::TrimStartAndEnd() const
```

Комментарий исходника

```
Returns the middle part of the view between any whitespace at the start and end.
```

<a id="sym-1210693"></a>

## TStringView::TrimStart

Source/Runtime/Core/Public/Containers/StringView.h, строка 305 · prototype

```
ViewType TStringView::TrimStart() const
```

Комментарий исходника

```
Returns the right part of the view after any whitespace at the start.
```

<a id="sym-1210694"></a>

## TStringView::TrimEnd

Source/Runtime/Core/Public/Containers/StringView.h, строка 308 · prototype

```
ViewType TStringView::TrimEnd() const
```

Комментарий исходника

```
Returns the left part of the view before any whitespace at the end.
```

<a id="sym-1210695"></a>

## TStringView::LeftInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 311 · function

```
void TStringView::LeftInline(int32 CharCount)
```

AST · строки 311–314

```
313 Записывает в *this значение Left(CharCount)
```

<a id="sym-1210696"></a>

## TStringView::LeftChopInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 317 · function

```
void TStringView::LeftChopInline(int32 CharCount)
```

AST · строки 317–320

```
319 Записывает в *this значение LeftChop(CharCount)
```

<a id="sym-1210697"></a>

## TStringView::RightInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 323 · function

```
void TStringView::RightInline(int32 CharCount)
```

AST · строки 323–326

```
325 Записывает в *this значение Right(CharCount)
```

<a id="sym-1210698"></a>

## TStringView::RightChopInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 329 · function

```
void TStringView::RightChopInline(int32 CharCount)
```

AST · строки 329–332

```
331 Записывает в *this значение RightChop(CharCount)
```

<a id="sym-1210699"></a>

## TStringView::MidInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 335 · function

```
void TStringView::MidInline(int32 Position,int32 CharCount=MAX_int32)
```

AST · строки 335–338

```
337 Записывает в *this значение Mid(Position, CharCount)
```

<a id="sym-1210700"></a>

## TStringView::TrimStartAndEndInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 341 · function

```
void TStringView::TrimStartAndEndInline()
```

AST · строки 341–344

```
343 Записывает в *this значение TrimStartAndEnd()
```

<a id="sym-1210701"></a>

## TStringView::TrimStartInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 347 · function

```
void TStringView::TrimStartInline()
```

AST · строки 347–350

```
349 Записывает в *this значение TrimStart()
```

<a id="sym-1210702"></a>

## TStringView::TrimEndInline

Source/Runtime/Core/Public/Containers/StringView.h, строка 353 · function

```
void TStringView::TrimEndInline()
```

AST · строки 353–356

```
355 Записывает в *this значение TrimEnd()
```

<a id="sym-1210703"></a>

## TStringView::Equals

Source/Runtime/Core/Public/Containers/StringView.h, строка 368 · function

```
bool TStringView::Equals(TStringView<OtherCharType> OtherView,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

AST · строки 368–371

```
370 Возвращает Len() == OtherView.Len() && Compare(OtherView, SearchCase) == 0
```

<a id="sym-1210704"></a>

## TStringView::Equals

Source/Runtime/Core/Public/Containers/StringView.h, строка 380 · prototype

```
bool TStringView::Equals(const OtherRangeType & Other,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210767)

Комментарий исходника

```
Check whether this view is equivalent to a character range.

@param Other        A character range that is comparable with the character type of this view.
@param SearchCase Whether the comparison should ignore case.
```

<a id="sym-1210705"></a>

## TStringView::Equals

Source/Runtime/Core/Public/Containers/StringView.h, строка 389 · function

```
bool TStringView::Equals(const OtherCharType * Other,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

Возвращает результат PrivateEquals с аргументами Other, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает PrivateEquals(Other, SearchCase)
```

<a id="sym-1210706"></a>

## TStringView::Compare

Source/Runtime/Core/Public/Containers/StringView.h, строка 402 · prototype

```
int32 TStringView::Compare(const OtherRangeType & Other,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210768)

Комментарий исходника

```
Compare this view with a character range.

@param Other        A character range that is comparable with the character type of this view.
@param SearchCase Whether the comparison should ignore case.
@return 0 is equal, negative if this view is less, positive if this view is greater.
```

<a id="sym-1210707"></a>

## TStringView::Compare

Source/Runtime/Core/Public/Containers/StringView.h, строка 412 · function

```
int32 TStringView::Compare(TStringView<OtherCharType> Other,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

Возвращает результат PrivateCompare с аргументами Other, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает PrivateCompare(Other, SearchCase)
```

<a id="sym-1210708"></a>

## TStringView::Compare

Source/Runtime/Core/Public/Containers/StringView.h, строка 425 · prototype

```
int32 TStringView::Compare(const OtherCharType * Other,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

Комментарий исходника

```
Compare this view with a null-terminated string.

@param Other        A null-terminated string that is comparable with the character type of this view.
@param SearchCase Whether the comparison should ignore case.
@return 0 is equal, negative if this view is less, positive if this view is greater.
```

<a id="sym-1210709"></a>

## TStringView::StartsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 428 · function

```
bool TStringView::StartsWith(CharType Prefix) const
```

AST · строки 428–428

```
428 Возвращает Size >= 1 && DataPtr[0] == Prefix
```

<a id="sym-1210710"></a>

## TStringView::StartsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 430 · prototype

```
bool TStringView::StartsWith(ViewType Prefix,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210758)

Комментарий исходника

```
Returns whether this view starts with the prefix with optional case sensitivity.
```

<a id="sym-1210711"></a>

## TStringView::EndsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 433 · function

```
bool TStringView::EndsWith(CharType Suffix) const
```

AST · строки 433–433

```
433 Возвращает Size >= 1 && DataPtr[Size-1] == Suffix
```

<a id="sym-1210712"></a>

## TStringView::EndsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 435 · prototype

```
bool TStringView::EndsWith(ViewType Suffix,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210759)

Комментарий исходника

```
Returns whether this view ends with the suffix with optional case sensitivity.
```

<a id="sym-1210713"></a>

## TStringView::Find

Source/Runtime/Core/Public/Containers/StringView.h, строка 447 · prototype

```
int32 TStringView::Find(ViewType Search,int32 StartPosition=0,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210760)

Комментарий исходника

```
Search the view for the first occurrence of a search string.

@param Search          The string to search for. Comparison is lexicographic.
@param StartPosition   The character position to start searching from.
@param SearchCase      Indicates whether the search is case sensitive or not
@return The index of the first occurrence of the search string if found, otherwise INDEX_NONE.
```

<a id="sym-1210714"></a>

## TStringView::Contains

Source/Runtime/Core/Public/Containers/StringView.h, строка 456 · function

```
bool TStringView::Contains(ViewType Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive) const
```

AST · строки 456–459

```
458 Возвращает Find(Search, 0, SearchCase) != INDEX_NONE
```

<a id="sym-1210715"></a>

## TStringView::FindChar

Source/Runtime/Core/Public/Containers/StringView.h, строка 468 · prototype

```
bool TStringView::FindChar(CharType Search,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210761)

Комментарий исходника

```
Search the view for the first occurrence of a character.

@param Search           The character to search for. Comparison is lexicographic.
@param OutIndex [out] The position at which the character was found, or INDEX_NONE if not found.
@return True if the character was found in the view, otherwise false.
```

<a id="sym-1210716"></a>

## TStringView::FindLastChar

Source/Runtime/Core/Public/Containers/StringView.h, строка 477 · prototype

```
bool TStringView::FindLastChar(CharType Search,int32 & OutIndex) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210762)

Комментарий исходника

```
Search the view for the last occurrence of a character.

@param Search           The character to search for. Comparison is lexicographic.
@param OutIndex [out] The position at which the character was found, or INDEX_NONE if not found.
@return True if the character was found in the view, otherwise false.
```

<a id="sym-1210717"></a>

## TStringView::IsValidIndex

Source/Runtime/Core/Public/Containers/StringView.h, строка 486 · function

```
UE_FORCEINLINE_HINT bool TStringView::IsValidIndex(int32 Index) const
```

AST · строки 486–489

```
488 Возвращает Index >= 0 && Index < Len()
```

<a id="sym-1210718"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 492 · prototype

```
bool TStringView::PrivateEquals(TStringView Lhs,const CharType * Rhs)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210763)

<a id="sym-1210719"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 493 · prototype

```
bool TStringView::PrivateEquals(TStringView Lhs,TStringView Rhs)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210764)

<a id="sym-1210720"></a>

## TStringView::PrivateLess

Source/Runtime/Core/Public/Containers/StringView.h, строка 494 · prototype

```
bool TStringView::PrivateLess(TStringView Lhs,TStringView Rhs)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210765)

<a id="sym-1210721"></a>

## TStringView::PrivateGreater

Source/Runtime/Core/Public/Containers/StringView.h, строка 495 · prototype

```
bool TStringView::PrivateGreater(TStringView Lhs,TStringView Rhs)
```

[Разбор связанной реализации](symbols-1211.md#sym-1210766)

<a id="sym-1210722"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 498 · prototype

```
bool TStringView::PrivateEquals(const OtherCharType * Other,ESearchCase::Type SearchCase) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1211.md#sym-1210705) · [строка 529](symbols-1211.md#sym-1210728) · [строка 546](symbols-1211.md#sym-1210731)

<a id="sym-1210723"></a>

## TStringView::PrivateCompare

Source/Runtime/Core/Public/Containers/StringView.h, строка 501 · prototype

```
int32 TStringView::PrivateCompare(TStringView<OtherCharType> Other,ESearchCase::Type SearchCase) const
```

[Разбор связанной реализации](symbols-1211.md#sym-1210756)

<a id="sym-1210724"></a>

## GetNum

Source/Runtime/Core/Public/Containers/StringView.h, строка 504 · function

```
auto GetNum(TStringView String)
```

Возвращает результат String.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает String.Len()
```

<a id="sym-1210725"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/StringView.h, строка 510 · function

```
uint32 GetTypeHash(TStringView View)
```

AST · строки 510–514

```
513 Возвращает FCrc::Strihash_DEPRECATED(View.Len(), View.GetData())
```

<a id="sym-1210726"></a>

## TStringView::UEOpEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 516 · function

```
bool TStringView::UEOpEquals(TStringView Rhs) const
```

Возвращает результат this->Equals с аргументами Rhs, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает this->Equals(Rhs, ESearchCase::IgnoreCase)
```

<a id="sym-1210727"></a>

## TStringView::UEOpLessThan

Source/Runtime/Core/Public/Containers/StringView.h, строка 521 · function

```
bool TStringView::UEOpLessThan(TStringView Rhs) const
```

AST · строки 521–524

```
523 Возвращает this->Compare(Rhs, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1210728"></a>

## TStringView::UEOpEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 527 · function

```
UE_REWRITE auto TStringView::UEOpEquals(CharRangeType && Rhs) const
```

AST · строки 527–530

```
529 Возвращает TStringView::PrivateEquals(*this, ImplicitConv<TStringView>(Forward<CharRangeType>(Rhs)))
```

<a id="sym-1210729"></a>

## TStringView::UEOpLessThan

Source/Runtime/Core/Public/Containers/StringView.h, строка 533 · function

```
UE_REWRITE auto TStringView::UEOpLessThan(CharRangeType && Rhs) const
```

AST · строки 533–536

```
535 Возвращает TStringView::PrivateLess(*this, ImplicitConv<TStringView>(Forward<CharRangeType>(Rhs)))
```

<a id="sym-1210730"></a>

## TStringView::UEOpGreaterThan

Source/Runtime/Core/Public/Containers/StringView.h, строка 539 · function

```
UE_REWRITE auto TStringView::UEOpGreaterThan(CharRangeType && Rhs) const
```

AST · строки 539–542

```
541 Возвращает TStringView::PrivateGreater(*this, ImplicitConv<TStringView>(Forward<CharRangeType>(Rhs)))
```

<a id="sym-1210731"></a>

## TStringView::UEOpEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 544 · function

```
UE_REWRITE bool TStringView::UEOpEquals(const CharType * Rhs) const
```

Возвращает результат TStringView::PrivateEquals с аргументами *this, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает TStringView::PrivateEquals(*this, Rhs)
```

<a id="sym-1210732"></a>

## TStringView::begin

Source/Runtime/Core/Public/Containers/StringView.h, строка 554 · function

```
const CharType * TStringView::begin() const
```

AST · строки 554–554

```
554 Возвращает DataPtr
```

<a id="sym-1210733"></a>

## TStringView::end

Source/Runtime/Core/Public/Containers/StringView.h, строка 555 · function

```
const CharType * TStringView::end() const
```

AST · строки 555–555

```
555 Возвращает DataPtr + Size
```

<a id="sym-1210734"></a>

## TStringView::rbegin

Source/Runtime/Core/Public/Containers/StringView.h, строка 556 · function

```
TReversePointerIterator<const CharType> TStringView::rbegin() const
```

AST · строки 556–556

```
556 Возвращает TReversePointerIterator<const CharType>(DataPtr + Size)
```

<a id="sym-1210735"></a>

## TStringView::rend

Source/Runtime/Core/Public/Containers/StringView.h, строка 557 · function

```
TReversePointerIterator<const CharType> TStringView::rend() const
```

AST · строки 557–557

```
557 Возвращает TReversePointerIterator<const CharType>(DataPtr)
```

<a id="sym-1210736"></a>

## TStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 565 · prototype

```
TStringView(CharRangeType && Range)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 572](symbols-1211.md#sym-1210737) · [строка 578](symbols-1211.md#sym-1210738)

<a id="sym-1210737"></a>

## MakeStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 570 · function

```
decltype(TStringView (CharPtrOrRange)) MakeStringView(const CharPtrOrRangeType & CharPtrOrRange UE_LIFETIMEBOUND)
```

Возвращает результат TStringView с аргументами CharPtrOrRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает TStringView(CharPtrOrRange)
```

<a id="sym-1210738"></a>

## MakeStringView

Source/Runtime/Core/Public/Containers/StringView.h, строка 576 · function

```
decltype(TStringView (CharPtr,Size)) MakeStringView(const CharType * CharPtr UE_LIFETIMEBOUND,int32 Size)
```

Возвращает результат TStringView с аргументами CharPtr, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает TStringView(CharPtr, Size)
```

<a id="sym-1210739"></a>

## operator ""_PrivateSV

Source/Runtime/Core/Public/Containers/StringView.h, строка 584 · function

```
FStringView operator ""_PrivateSV(const ANSICHAR * String,size_t Size)
```

AST · строки 584–587

```
586 Возвращает FStringView((const UTF8CHAR*)String, Size)
```

<a id="sym-1210740"></a>

## operator ""_PrivateSV

Source/Runtime/Core/Public/Containers/StringView.h, строка 589 · function

```
FStringView operator ""_PrivateSV(const TCHAR * String,size_t Size)
```

AST · строки 589–592

```
591 Возвращает FStringView(String, (int32)Size)
```

<a id="sym-1210741"></a>

## operator ""_PrivateASV

Source/Runtime/Core/Public/Containers/StringView.h, строка 595 · function

```
FAnsiStringView operator ""_PrivateASV(const ANSICHAR * String,size_t Size)
```

AST · строки 595–598

```
597 Возвращает FAnsiStringView(String, (int32)Size)
```

<a id="sym-1210742"></a>

## operator ""_PrivateWSV

Source/Runtime/Core/Public/Containers/StringView.h, строка 600 · function

```
FWideStringView operator ""_PrivateWSV(const WIDECHAR * String,size_t Size)
```

AST · строки 600–603

```
602 Возвращает FWideStringView(String, (int32)Size)
```

<a id="sym-1210743"></a>

## operator ""_PrivateU8SV

Source/Runtime/Core/Public/Containers/StringView.h, строка 605 · function

```
FUtf8StringView operator ""_PrivateU8SV(const UTF8CHAR * String,size_t Size)
```

AST · строки 605–608

```
607 Возвращает FUtf8StringView(String, (int32)Size)
```

<a id="sym-1210744"></a>

## UE::Core::Private::CharTextViewStaticAssert

Source/Runtime/Core/Public/Containers/StringView.h, строка 622 · function

```
void UE::Core::Private::CharTextViewStaticAssert()
```

AST · строки 622–625

```
624 Операция — static_assert(sizeof(CharType) == 0, "Unsupported char type passed to CHARTEXTVIEW");
```

<a id="sym-1210745"></a>

## TStringView::operator []

Source/Runtime/Core/Public/Containers/StringView.h, строка 663 · function

```
const CharType & TStringView::operator [](int32 Index) const
```

Границы Ctags · строки 663–667

```
665 Вызывает checkf(Index >= 0 && Index < Size, TEXT("Index out of bounds on StringView: index %i on a view with a length of %i"), Index, Size)
666 Возвращает DataPtr[Index]
```

<a id="sym-1210746"></a>

## TStringView::CopyString

Source/Runtime/Core/Public/Containers/StringView.h, строка 670 · function

```
int32 TStringView::CopyString(CharType * Dest,int32 CharCount,int32 Position) const
```

AST · строки 670–678

```
672 Объявляет — const int32 CopyCount = FMath::Min(Size - Position, CharCount);
673 Если (CopyCount > 0)
675   Вызывает FMemory::Memcpy(Dest, DataPtr + Position, CopyCount * sizeof(CharType))
677 Возвращает CopyCount
```

<a id="sym-1210747"></a>

## TStringView::Left

Source/Runtime/Core/Public/Containers/StringView.h, строка 681 · function

```
TStringView<CharType> TStringView::Left(int32 CharCount) const
```

AST · строки 681–684

```
683 Возвращает ViewType(DataPtr, FMath::Clamp(CharCount, 0, Size))
```

<a id="sym-1210748"></a>

## TStringView::LeftChop

Source/Runtime/Core/Public/Containers/StringView.h, строка 687 · function

```
TStringView<CharType> TStringView::LeftChop(int32 CharCount) const
```

AST · строки 687–690

```
689 Возвращает ViewType(DataPtr, FMath::Clamp(Size - CharCount, 0, Size))
```

<a id="sym-1210749"></a>

## TStringView::Right

Source/Runtime/Core/Public/Containers/StringView.h, строка 693 · function

```
TStringView<CharType> TStringView::Right(int32 CharCount) const
```

AST · строки 693–697

```
695 Объявляет — const int32 OutLen = FMath::Clamp(CharCount, 0, Size);
696 Возвращает ViewType(DataPtr + Size - OutLen, OutLen)
```

<a id="sym-1210750"></a>

## TStringView::RightChop

Source/Runtime/Core/Public/Containers/StringView.h, строка 700 · function

```
TStringView<CharType> TStringView::RightChop(int32 CharCount) const
```

AST · строки 700–704

```
702 Объявляет — const int32 OutLen = FMath::Clamp(Size - CharCount, 0, Size);
703 Возвращает ViewType(DataPtr + Size - OutLen, OutLen)
```

<a id="sym-1210751"></a>

## TStringView::Mid

Source/Runtime/Core/Public/Containers/StringView.h, строка 707 · function

```
TStringView<CharType> TStringView::Mid(int32 Position,int32 CharCount) const
```

AST · строки 707–725

```
709 Объявляет — const CharType* CurrentStart = GetData();
710 Объявляет — const int32 CurrentLength = Len();
713 Объявляет — const int32 NegativePositionOffset = (Position < 0) ? Position : 0;
714 Обновляет CharCount операцией += с NegativePositionOffset
715 Обновляет Position операцией -= с NegativePositionOffset
718 Записывает в Position значение (Position > CurrentLength) ? CurrentLength : Position
721 Записывает в CharCount значение FMath::Clamp(CharCount, 0, (CurrentLength - Position))
723 Объявляет — ViewType Result = ViewType(CurrentStart + Position, CharCount);
724 Возвращает Result
```

<a id="sym-1210752"></a>

## TStringView::TrimStartAndEnd

Source/Runtime/Core/Public/Containers/StringView.h, строка 728 · function

```
TStringView<CharType> TStringView::TrimStartAndEnd() const
```

AST · строки 728–731

```
730 Возвращает TrimStart().TrimEnd()
```

<a id="sym-1210753"></a>

## TStringView::TrimStart

Source/Runtime/Core/Public/Containers/StringView.h, строка 734 · function

```
TStringView<CharType> TStringView::TrimStart() const
```

AST · строки 734–746

```
736 Объявляет — int32 SpaceCount = 0;
737 Перебор — for (CharType Char : *this)
739   Если (!TChar<CharType>::IsWhitespace(Char))
741     Выходит из ближайшего цикла или switch — break;
743   Операция — ++SpaceCount
745 Возвращает ViewType(DataPtr + SpaceCount, Size - SpaceCount)
```

<a id="sym-1210754"></a>

## TStringView::TrimEnd

Source/Runtime/Core/Public/Containers/StringView.h, строка 749 · function

```
TStringView<CharType> TStringView::TrimEnd() const
```

AST · строки 749–757

```
751 Объявляет — int32 NewSize = Size;
752 Цикл с условием — while (NewSize && TChar<CharType>::IsWhitespace(DataPtr[NewSize - 1]))
754   Операция — --NewSize
756 Возвращает ViewType(DataPtr, NewSize)
```

<a id="sym-1210755"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 761 · function

```
bool TStringView::PrivateEquals(const OtherCharType * const Other,ESearchCase::Type SearchCase) const
```

AST · строки 761–776

```
763 Если (IsEmpty())
765   Возвращает !*Other
768 Если (SearchCase == ESearchCase::CaseSensitive)
770   Возвращает FPlatformString::Strncmp(GetData(), Other, Len()) == 0 && !Other[Len()]
772 Иначе
774   Возвращает FPlatformString::Strnicmp(GetData(), Other, Len()) == 0 && !Other[Len()]
```

<a id="sym-1210756"></a>

## TStringView::PrivateCompare

Source/Runtime/Core/Public/Containers/StringView.h, строка 780 · function

```
int32 TStringView::PrivateCompare(TStringView<OtherCharType> OtherView,ESearchCase::Type SearchCase) const
```

AST · строки 780–807

```
782 Объявляет — const int32 SelfLen = Len();
783 Объявляет — const int32 OtherLen = OtherView.Len();
784 Объявляет — const int32 MinLen = FMath::Min(SelfLen, OtherLen);
786 Если (!SelfLen || !OtherLen)
788   Возвращает SelfLen - OtherLen
791 Объявляет — int Result;
792 Если (SearchCase == ESearchCase::CaseSensitive)
794   Записывает в Result значение FPlatformString::Strncmp(GetData(), OtherView.GetData(), MinLen)
796 Иначе
798   Записывает в Result значение FPlatformString::Strnicmp(GetData(), OtherView.GetData(), MinLen)
801 Если (Result != 0)
803   Возвращает Result
806 Возвращает SelfLen - OtherLen
```

<a id="sym-1210757"></a>

## TStringView::Compare

Source/Runtime/Core/Public/Containers/StringView.h, строка 811 · function

```
int32 TStringView::Compare(const OtherCharType * const Other,ESearchCase::Type SearchCase) const
```

AST · строки 811–835

```
813 Если (IsEmpty())
815   Возвращает -!!*Other
818 Объявляет — int Result;
819 Если (SearchCase == ESearchCase::CaseSensitive)
821   Записывает в Result значение FPlatformString::Strncmp(GetData(), Other, Len())
823 Иначе
825   Записывает в Result значение FPlatformString::Strnicmp(GetData(), Other, Len())
828 Если (Result != 0)
830   Возвращает Result
834 Возвращает -!!Other[Len()]
```

<a id="sym-1210758"></a>

## TStringView::StartsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 838 · function

```
bool TStringView::StartsWith(ViewType Prefix,ESearchCase::Type SearchCase) const
```

AST · строки 838–841

```
840 Возвращает Prefix.Equals(Left(Prefix.Len()), SearchCase)
```

<a id="sym-1210759"></a>

## TStringView::EndsWith

Source/Runtime/Core/Public/Containers/StringView.h, строка 844 · function

```
bool TStringView::EndsWith(ViewType Suffix,ESearchCase::Type SearchCase) const
```

AST · строки 844–847

```
846 Возвращает Suffix.Equals(Right(Suffix.Len()), SearchCase)
```

<a id="sym-1210760"></a>

## TStringView::Find

Source/Runtime/Core/Public/Containers/StringView.h, строка 850 · function

```
int32 TStringView::Find(const ViewType Search,const int32 StartPosition,ESearchCase::Type SearchCase) const
```

AST · строки 850–854

```
852 Объявляет — const int32 Index = UE::String::FindFirst(RightChop(StartPosition), Search, SearchCase);
853 Возвращает Index == INDEX_NONE ? INDEX_NONE : Index + StartPosition
```

<a id="sym-1210761"></a>

## TStringView::FindChar

Source/Runtime/Core/Public/Containers/StringView.h, строка 857 · function

```
bool TStringView::FindChar(const CharType Search,int32 & OutIndex) const
```

AST · строки 857–861

```
859 Записывает в OutIndex значение UE::String::FindFirstChar(*this, Search)
860 Возвращает OutIndex != INDEX_NONE
```

<a id="sym-1210762"></a>

## TStringView::FindLastChar

Source/Runtime/Core/Public/Containers/StringView.h, строка 864 · function

```
bool TStringView::FindLastChar(const CharType Search,int32 & OutIndex) const
```

AST · строки 864–868

```
866 Записывает в OutIndex значение UE::String::FindLastChar(*this, Search)
867 Возвращает OutIndex != INDEX_NONE
```

<a id="sym-1210763"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 871 · function

```
bool TStringView::PrivateEquals(TStringView Lhs,const CharType * Rhs)
```

Возвращает результат Lhs.Equals с аргументами Rhs, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает Lhs.Equals(Rhs, ESearchCase::IgnoreCase)
```

<a id="sym-1210764"></a>

## TStringView::PrivateEquals

Source/Runtime/Core/Public/Containers/StringView.h, строка 877 · function

```
bool TStringView::PrivateEquals(TStringView Lhs,TStringView Rhs)
```

Возвращает результат Lhs.Equals с аргументами Rhs, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает Lhs.Equals(Rhs, ESearchCase::IgnoreCase)
```

<a id="sym-1210765"></a>

## TStringView::PrivateLess

Source/Runtime/Core/Public/Containers/StringView.h, строка 883 · function

```
bool TStringView::PrivateLess(TStringView Lhs,TStringView Rhs)
```

AST · строки 883–886

```
885 Возвращает Lhs.Compare(Rhs, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1210766"></a>

## TStringView::PrivateGreater

Source/Runtime/Core/Public/Containers/StringView.h, строка 889 · function

```
bool TStringView::PrivateGreater(TStringView Lhs,TStringView Rhs)
```

AST · строки 889–892

```
891 Возвращает Lhs.Compare(Rhs, ESearchCase::IgnoreCase) > 0
```

<a id="sym-1210767"></a>

## TStringView::Equals

Source/Runtime/Core/Public/Containers/StringView.h, строка 896 · function

```
bool TStringView::Equals(const OtherRangeType & Other,ESearchCase::Type SearchCase) const
```

AST · строки 896–899

```
898 Возвращает Equals(MakeStringView(Other), SearchCase)
```

<a id="sym-1210768"></a>

## TStringView::Compare

Source/Runtime/Core/Public/Containers/StringView.h, строка 903 · function

```
int32 TStringView::Compare(const OtherRangeType & Other,ESearchCase::Type SearchCase) const
```

AST · строки 903–906

```
905 Возвращает Compare(MakeStringView(Other), SearchCase)
```

<a id="sym-1210769"></a>

## TStripedMapBase::FDebuggableSharedLock::FDebuggableSharedLock

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 79 · function

```
TStripedMapBase::FDebuggableSharedLock::FDebuggableSharedLock(FDebuggableMutex & InDebuggableMutex)
```

AST · строки 79–85

```
80 Инициализирует — : DebuggableMutex(InDebuggableMutex) , InnerLock(InDebuggableMutex.Mutex)
83 Вызывает check(DebuggableMutex.ExclusiveLockOwnerThreadId == 0)
84 Операция — DebuggableMutex.SharedLockCount++
```

<a id="sym-1210770"></a>

## TStripedMapBase::FDebuggableSharedLock::~FDebuggableSharedLock

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 87 · function

```
TStripedMapBase::FDebuggableSharedLock::~FDebuggableSharedLock()
```

AST · строки 87–90

```
89 Операция — DebuggableMutex.SharedLockCount--
```

<a id="sym-1210771"></a>

## TStripedMapBase::FDebuggableExclusiveLock::FDebuggableExclusiveLock

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 97 · function

```
TStripedMapBase::FDebuggableExclusiveLock::FDebuggableExclusiveLock(FDebuggableMutex & InDebuggableMutex)
```

AST · строки 97–103

```
98 Инициализирует — : DebuggableMutex(InDebuggableMutex) , InnerLock(InDebuggableMutex.Mutex)
101 Вызывает check(DebuggableMutex.ExclusiveLockOwnerThreadId == 0)
102 Записывает в DebuggableMutex.ExclusiveLockOwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1210772"></a>

## TStripedMapBase::FDebuggableExclusiveLock::~FDebuggableExclusiveLock

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 105 · function

```
TStripedMapBase::FDebuggableExclusiveLock::~FDebuggableExclusiveLock()
```

Выполняет присваивание DebuggableMutex.ExclusiveLockOwnerThreadId из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в DebuggableMutex.ExclusiveLockOwnerThreadId значение 0
```

<a id="sym-1210773"></a>

## TStripedMapBase::GetBucketIndex

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 129 · function

```
uint32 TStripedMapBase::GetBucketIndex(uint32 Hash) const
```

AST · строки 129–139

```
131 Если (BucketCount == 1)
133   Возвращает 0
135 Иначе
137   Возвращает Hash % BucketCount
```

<a id="sym-1210774"></a>

## TStripedMapBase::ApplyUnlockedByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 142 · function

```
decltype(auto) TStripedMapBase::ApplyUnlockedByHash(uint32 InHash,FunctionType && InFunction)
```

AST · строки 142–145

```
144 Возвращает InFunction(InHash, Buckets[GetBucketIndex(InHash)])
```

<a id="sym-1210775"></a>

## TStripedMapBase::ApplyUnlocked

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 148 · function

```
decltype(auto) TStripedMapBase::ApplyUnlocked(KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 148–151

```
150 Возвращает ApplyUnlockedByHash(KeyFuncsType::GetKeyHash(InKey), Forward<FunctionType>(InFunction))
```

<a id="sym-1210776"></a>

## TStripedMapBase::ApplyByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 154 · function

```
decltype(auto) TStripedMapBase::ApplyByHash(uint32 InHash,FunctionType && InFunction) const
```

AST · строки 154–160

```
156 Объявляет — const FBucket& Bucket = Buckets[GetBucketIndex(InHash)];
158 Объявляет — LockType ScopeLock(Bucket.Lock);
159 Возвращает InFunction(InHash, Bucket.Map)
```

<a id="sym-1210777"></a>

## TStripedMapBase::Apply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 163 · function

```
decltype(auto) TStripedMapBase::Apply(KeyInitType InKey,FunctionType && InFunction) const
```

AST · строки 163–166

```
165 Возвращает ApplyByHash<LockType>(KeyFuncsType::GetKeyHash(InKey), Forward<FunctionType>(InFunction))
```

<a id="sym-1210778"></a>

## TStripedMapBase::ApplyByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 169 · function

```
decltype(auto) TStripedMapBase::ApplyByHash(uint32 InHash,FunctionType && InFunction)
```

AST · строки 169–175

```
171 Объявляет — FBucket& Bucket = Buckets[GetBucketIndex(InHash)];
173 Объявляет — LockType ScopeLock(Bucket.Lock);
174 Возвращает InFunction(InHash, Bucket.Map)
```

<a id="sym-1210779"></a>

## TStripedMapBase::Apply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 178 · function

```
decltype(auto) TStripedMapBase::Apply(KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 178–181

```
180 Возвращает ApplyByHash<LockType>(KeyFuncsType::GetKeyHash(InKey), Forward<FunctionType>(InFunction))
```

<a id="sym-1210780"></a>

## TStripedMapBase::Write

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 184 · function

```
decltype(auto) TStripedMapBase::Write(KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 184–187

```
186 Возвращает Apply<ExclusiveLockType>(InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210781"></a>

## TStripedMapBase::WriteByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 190 · function

```
decltype(auto) TStripedMapBase::WriteByHash(uint32 InHash,KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 190–193

```
192 Возвращает ApplyByHash<ExclusiveLockType>(InHash, InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210782"></a>

## TStripedMapBase::Read

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 196 · function

```
decltype(auto) TStripedMapBase::Read(KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 196–199

```
198 Возвращает Apply<SharedLockType>(InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210783"></a>

## TStripedMapBase::ReadByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 202 · function

```
decltype(auto) TStripedMapBase::ReadByHash(uint32 InHash,KeyInitType InKey,FunctionType && InFunction)
```

AST · строки 202–205

```
204 Возвращает ApplyByHash<SharedLockType>(InHash, InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210784"></a>

## TStripedMapBase::Read

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 208 · function

```
decltype(auto) TStripedMapBase::Read(KeyInitType InKey,FunctionType && InFunction) const
```

AST · строки 208–211

```
210 Возвращает Apply<SharedLockType>(InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210785"></a>

## TStripedMapBase::ReadByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 214 · function

```
decltype(auto) TStripedMapBase::ReadByHash(uint32 InHash,KeyInitType InKey,FunctionType && InFunction) const
```

AST · строки 214–217

```
216 Возвращает ApplyByHash<SharedLockType>(InHash, InKey, Forward<FunctionType>(InFunction))
```

<a id="sym-1210786"></a>

## TStripedMapBase::ForEachMap

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 220 · function

```
void TStripedMapBase::ForEachMap(FunctionType && InFunction)
```

AST · строки 220–227

```
222 Перебор — for (FBucket& Bucket : Buckets)
224   Объявляет — ExclusiveLockType ScopeLock(Bucket.Lock);
225   Вызывает InFunction(Bucket.Map)
```

<a id="sym-1210787"></a>

## TStripedMapBase::ParallelForEachMap

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 230 · function

```
void TStripedMapBase::ParallelForEachMap(FunctionType && InFunction)
```

AST · строки 230–241

```
232 Вызывает ParallelFor( BucketCount, [this, &InFunction](int32 BucketIndex) { FBucket& Bucket = Buckets[BucketIndex]; ExclusiveLockType ScopeLock(Bucket.Lock); InFunction(Bucket.Map); } )
```

<a id="sym-1210788"></a>

## TStripedMapBase::ParallelForEachMap::__anone58554b20102

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 235 · function

```
TStripedMapBase::ParallelForEachMap::__anone58554b20102(int32 BucketIndex)
```

Лямбда AST · строки 235–239

```
234 Захват лямбды — [this, &InFunction]
236 Объявляет — FBucket& Bucket = Buckets[BucketIndex];
237 Объявляет — ExclusiveLockType ScopeLock(Bucket.Lock);
238 Вызывает InFunction(Bucket.Map)
```

<a id="sym-1210789"></a>

## TStripedMapBase::ForEachMap

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 244 · function

```
void TStripedMapBase::ForEachMap(FunctionType && InFunction) const
```

AST · строки 244–251

```
246 Перебор — for (const FBucket& Bucket : Buckets)
248   Объявляет — SharedLockType ScopeLock(Bucket.Lock);
249   Вызывает InFunction(Bucket.Map)
```

<a id="sym-1210790"></a>

## TStripedMapBase::ParallelForEachMap

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 254 · function

```
void TStripedMapBase::ParallelForEachMap(FunctionType && InFunction) const
```

AST · строки 254–265

```
256 Вызывает ParallelFor( BucketCount, [this, &InFunction](int32 BucketIndex) { const FBucket& Bucket = Buckets[BucketIndex]; SharedLockType ScopeLock(Bucket.Lock); InFunction(Bucket.Map); } )
```

<a id="sym-1210791"></a>

## TStripedMapBase::ParallelForEachMap::__anone58554b20202

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 259 · function

```
TStripedMapBase::ParallelForEachMap::__anone58554b20202(int32 BucketIndex)
```

Лямбда AST · строки 259–263

```
258 Захват лямбды — [this, &InFunction]
260 Объявляет — const FBucket& Bucket = Buckets[BucketIndex];
261 Объявляет — SharedLockType ScopeLock(Bucket.Lock);
262 Вызывает InFunction(Bucket.Map)
```

<a id="sym-1210792"></a>

## TStripedMapBase::FindRef

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 276 · function

```
ValueType TStripedMapBase::FindRef(KeyInitType InKey) const
```

AST · строки 276–289

```
278 Возвращает Read(InKey, [&InKey](uint32 Hash, const MapType& Map) { const ValueType* Result = Map.FindByHash(Hash, InKey); if (Result) { return *Result; } return ValueType(); } )
```

<a id="sym-1210793"></a>

## TStripedMapBase::FindRef::__anone58554b20302

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 279 · function

```
TStripedMapBase::FindRef::__anone58554b20302(uint32 Hash, const MapType& Map)
```

Лямбда AST · строки 279–287

```
278 Захват лямбды — [&InKey]
280 Объявляет — const ValueType* Result = Map.FindByHash(Hash, InKey);
281 Если (Result)
283   Возвращает *Result
286 Возвращает ValueType()
```

<a id="sym-1210794"></a>

## TStripedMapBase::FindAndApply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 302 · function

```
bool TStripedMapBase::FindAndApply(KeyInitType InKey,FunctionType && InFunction) const
```

AST · строки 302–316

```
304 Возвращает Read(InKey, [&InKey, &InFunction](uint32 Hash, const MapType& Map) { const ValueType* Result = Map.FindByHash(Hash, InKey); if (Result) { InFunction(*Result); return true; } return false; } )
```

<a id="sym-1210795"></a>

## TStripedMapBase::FindAndApply::__anone58554b20402

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 305 · function

```
TStripedMapBase::FindAndApply::__anone58554b20402(uint32 Hash, const MapType& Map)
```

Лямбда AST · строки 305–314

```
304 Захват лямбды — [&InKey, &InFunction]
306 Объявляет — const ValueType* Result = Map.FindByHash(Hash, InKey);
307 Если (Result)
309   Вызывает InFunction(*Result)
310   Возвращает true
313 Возвращает false
```

<a id="sym-1210796"></a>

## TStripedMapBase::FindAndApply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 326 · function

```
bool TStripedMapBase::FindAndApply(KeyInitType InKey,UpdateFunctionType && InUpdateFunction)
```

AST · строки 326–340

```
328 Возвращает Write(InKey, [&InKey, &InUpdateFunction](uint32 Hash, MapType& Map) { ValueType* Result = Map.FindByHash(Hash, InKey); if (Result) { InUpdateFunction(*Result); return true; } return false; } )
```

<a id="sym-1210797"></a>

## TStripedMapBase::FindAndApply::__anone58554b20502

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 329 · function

```
TStripedMapBase::FindAndApply::__anone58554b20502(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 329–338

```
328 Захват лямбды — [&InKey, &InUpdateFunction]
330 Объявляет — ValueType* Result = Map.FindByHash(Hash, InKey);
331 Если (Result)
333   Вызывает InUpdateFunction(*Result)
334   Возвращает true
337 Возвращает false
```

<a id="sym-1210798"></a>

## TStripedMapBase::Contains

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 348 · function

```
bool TStripedMapBase::Contains(KeyInitType InKey) const
```

AST · строки 348–351

```
350 Возвращает Read(InKey, [&InKey](uint32 Hash, const MapType& Map) { return Map.ContainsByHash(Hash, InKey); })
```

<a id="sym-1210799"></a>

## TStripedMapBase::Contains::__anone58554b20602

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 350 · function

```
TStripedMapBase::Contains::__anone58554b20602(uint32 Hash, const MapType& Map)
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [&InKey]
350 Возвращает Map.ContainsByHash(Hash, InKey)
```

<a id="sym-1210800"></a>

## TStripedMapBase::Emplace

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 360 · function

```
void TStripedMapBase::Emplace(InitKeyType && InKey,InitValueType && InValue)
```

AST · строки 360–367

```
362 Возвращает Write(InKey, [&InKey, &InValue](uint32 Hash, MapType& Map) { Map.EmplaceByHash(Hash, Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue)); } )
```

<a id="sym-1210801"></a>

## TStripedMapBase::Emplace::__anone58554b20702

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 363 · function

```
TStripedMapBase::Emplace::__anone58554b20702(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&InKey, &InValue]
364 Вызывает Map.EmplaceByHash(Hash, Forward<InitKeyType>(InKey), Forward<InitValueType>(InValue))
```

<a id="sym-1210802"></a>

## TStripedMapBase::Add

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 375 · function

```
void TStripedMapBase::Add(const KeyType & InKey,const ValueType & InValue)
```

Возвращает результат Emplace с аргументами InKey, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает Emplace(InKey, InValue)
```

<a id="sym-1210803"></a>

## TStripedMapBase::Add

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 386 · function

```
void TStripedMapBase::Add(const KeyType & InKey,ValueType && InValue)
```

AST · строки 386–389

```
388 Возвращает Emplace(InKey, MoveTempIfPossible(InValue))
```

<a id="sym-1210804"></a>

## TStripedMapBase::Add

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 397 · function

```
void TStripedMapBase::Add(KeyType && InKey,const ValueType & InValue)
```

AST · строки 397–400

```
399 Возвращает Emplace(MoveTempIfPossible(InKey), InValue)
```

<a id="sym-1210805"></a>

## TStripedMapBase::Add

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 408 · function

```
void TStripedMapBase::Add(KeyType && InKey,ValueType && InValue)
```

AST · строки 408–411

```
410 Возвращает Emplace(MoveTempIfPossible(InKey), MoveTempIfPossible(InValue))
```

<a id="sym-1210806"></a>

## TStripedMapBase::FindOrProduce

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 421 · function

```
ValueType TStripedMapBase::FindOrProduce(const KeyType & InKey,ProduceFunctionType && InProduceFunction)
```

AST · строки 421–444

```
423 Возвращает ApplyUnlocked(InKey, [this, &InKey, &InProduceFunction](uint32 Hash, FBucket& Bucket) { { SharedLockType ScopeLock(Bucket.Lock); const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { return *Result; } } ExclusiveLockType ScopeLock(Bucket.Lock); ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { return *Result; } return Bucket.Map.AddByHash(Hash, InKey, InProduceFunction()); })
```

<a id="sym-1210807"></a>

## TStripedMapBase::FindOrProduce::__anone58554b20802

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 425 · function

```
TStripedMapBase::FindOrProduce::__anone58554b20802(uint32 Hash, FBucket& Bucket)
```

Лямбда AST · строки 425–443

```
424 Захват лямбды — [this, &InKey, &InProduceFunction]
427 Объявляет — SharedLockType ScopeLock(Bucket.Lock);
428 Объявляет — const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
429 Если (Result)
431   Возвращает *Result
435 Объявляет — ExclusiveLockType ScopeLock(Bucket.Lock);
436 Объявляет — ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
437 Если (Result)
439   Возвращает *Result
442 Возвращает Bucket.Map.AddByHash(Hash, InKey, InProduceFunction())
```

<a id="sym-1210808"></a>

## TStripedMapBase::FindOrProduceAndApply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 454 · function

```
void TStripedMapBase::FindOrProduceAndApply(const KeyType & InKey,ProduceFunctionType && InProduceFunction,ApplyFunctionType && InApplyFunction)
```

AST · строки 454–479

```
456 Вызывает ApplyUnlocked(InKey, [this, &InKey, &InApplyFunction, &InProduceFunction](uint32 Hash, FBucket& Bucket) { { SharedLockType ScopeLock(Bucket.Lock); const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); return; } } ExclusiveLockType ScopeLock(Bucket.Lock); ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); return; } InApplyFunction(Bucket.Map.AddByHash(Hash, InKey, InProduceFunction())); })
```

<a id="sym-1210809"></a>

## TStripedMapBase::FindOrProduceAndApply::__anone58554b20902

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 458 · function

```
TStripedMapBase::FindOrProduceAndApply::__anone58554b20902(uint32 Hash, FBucket& Bucket)
```

Лямбда AST · строки 458–478

```
457 Захват лямбды — [this, &InKey, &InApplyFunction, &InProduceFunction]
460 Объявляет — SharedLockType ScopeLock(Bucket.Lock);
461 Объявляет — const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
462 Если (Result)
464   Вызывает InApplyFunction(*Result)
465   Завершает вызов без значения
469 Объявляет — ExclusiveLockType ScopeLock(Bucket.Lock);
470 Объявляет — ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
471 Если (Result)
473   Вызывает InApplyFunction(*Result)
474   Завершает вызов без значения
477 Вызывает InApplyFunction(Bucket.Map.AddByHash(Hash, InKey, InProduceFunction()))
```

<a id="sym-1210810"></a>

## TStripedMapBase::FindOrTryProduceAndApply

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 490 · function

```
bool TStripedMapBase::FindOrTryProduceAndApply(const KeyType & InKey,TryProduceFunctionType && InTryProduceFunction,ApplyFunctionType && InApplyFunction)
```

AST · строки 490–522

```
492 Возвращает ApplyUnlocked(InKey, [this, &InKey, &InApplyFunction, &InTryProduceFunction](uint32 Hash, FBucket& Bucket) { { SharedLockType ScopeLock(Bucket.Lock); const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); return true; } } ExclusiveLockType ScopeLock(Bucket.Lock); const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); return true; } ValueType Value; if (InTryProduceFunction(Value)) { InApplyFunction(Bucket.Map.AddByHash(Hash, InKey, MoveTemp(Value))); return true; } return false; })
```

<a id="sym-1210811"></a>

## TStripedMapBase::FindOrTryProduceAndApply::__anone58554b20a02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 494 · function

```
TStripedMapBase::FindOrTryProduceAndApply::__anone58554b20a02(uint32 Hash, FBucket& Bucket)
```

Лямбда AST · строки 494–521

```
493 Захват лямбды — [this, &InKey, &InApplyFunction, &InTryProduceFunction]
496 Объявляет — SharedLockType ScopeLock(Bucket.Lock);
497 Объявляет — const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
498 Если (Result)
500   Вызывает InApplyFunction(*Result)
501   Возвращает true
505 Объявляет — ExclusiveLockType ScopeLock(Bucket.Lock);
506 Объявляет — const ValueType* Result = Bucket.Map.FindByHash(Hash, InKey);
507 Если (Result)
509   Вызывает InApplyFunction(*Result)
510   Возвращает true
513 Объявляет — ValueType Value;
514 Если (InTryProduceFunction(Value))
516   Вызывает InApplyFunction(Bucket.Map.AddByHash(Hash, InKey, MoveTemp(Value)))
517   Возвращает true
520 Возвращает false
```

<a id="sym-1210812"></a>

## TStripedMapBase::FindOrProduceAndApplyForWrite

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 532 · function

```
void TStripedMapBase::FindOrProduceAndApplyForWrite(const KeyType & InKey,ProduceFunctionType && InProduceFunction,ApplyFunctionType && InApplyFunction)
```

AST · строки 532–546

```
534 Возвращает Write(InKey, [&InKey, &InProduceFunction, &InApplyFunction](uint32 Hash, MapType& Map) { ValueType* Result = Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); } else { InApplyFunction(Map.EmplaceByHash(Hash, InKey, InProduceFunction())); } })
```

<a id="sym-1210813"></a>

## TStripedMapBase::FindOrProduceAndApplyForWrite::__anone58554b20b02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 535 · function

```
TStripedMapBase::FindOrProduceAndApplyForWrite::__anone58554b20b02(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 535–545

```
534 Захват лямбды — [&InKey, &InProduceFunction, &InApplyFunction]
536 Объявляет — ValueType* Result = Map.FindByHash(Hash, InKey);
537 Если (Result)
539   Вызывает InApplyFunction(*Result)
541 Иначе
543   Вызывает InApplyFunction(Map.EmplaceByHash(Hash, InKey, InProduceFunction()))
```

<a id="sym-1210814"></a>

## TStripedMapBase::FindOrTryProduceAndApplyForWrite

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 557 · function

```
bool TStripedMapBase::FindOrTryProduceAndApplyForWrite(const KeyType & InKey,TryProduceFunctionType && InTryProduceFunction,ApplyFunctionType && InApplyFunction)
```

AST · строки 557–577

```
559 Возвращает Write(InKey, [&InKey, &InTryProduceFunction, &InApplyFunction](uint32 Hash, MapType& Map) { ValueType* Result = Map.FindByHash(Hash, InKey); if (Result) { InApplyFunction(*Result); return true; } ValueType Value; if (InTryProduceFunction(Value)) { InApplyFunction(Map.AddByHash(Hash, InKey, MoveTemp(Value))); return true; } return false; })
```

<a id="sym-1210815"></a>

## TStripedMapBase::FindOrTryProduceAndApplyForWrite::__anone58554b20c02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 560 · function

```
TStripedMapBase::FindOrTryProduceAndApplyForWrite::__anone58554b20c02(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 560–576

```
559 Захват лямбды — [&InKey, &InTryProduceFunction, &InApplyFunction]
561 Объявляет — ValueType* Result = Map.FindByHash(Hash, InKey);
562 Если (Result)
564   Вызывает InApplyFunction(*Result)
565   Возвращает true
568 Объявляет — ValueType Value;
569 Если (InTryProduceFunction(Value))
571   Вызывает InApplyFunction(Map.AddByHash(Hash, InKey, MoveTemp(Value)))
572   Возвращает true
575 Возвращает false
```

<a id="sym-1210816"></a>

## TStripedMapBase::Remove

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 585 · function

```
int32 TStripedMapBase::Remove(KeyInitType InKey)
```

AST · строки 585–588

```
587 Возвращает Write(InKey, [&InKey](uint32 Hash, MapType& Map) { return Map.RemoveByHash(Hash, InKey); })
```

<a id="sym-1210817"></a>

## TStripedMapBase::Remove::__anone58554b20d02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 587 · function

```
TStripedMapBase::Remove::__anone58554b20d02(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 587–587

```
587 Захват лямбды — [&InKey]
587 Возвращает Map.RemoveByHash(Hash, InKey)
```

<a id="sym-1210818"></a>

## TStripedMapBase::RemoveByHash

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 591 · function

```
int32 TStripedMapBase::RemoveByHash(uint32 InKeyHash,KeyInitType InKey)
```

AST · строки 591–594

```
593 Возвращает WriteByHash(InKeyHash, InKey, [&InKey](uint32 Hash, MapType& Map) { return Map.RemoveByHash(Hash, InKey); })
```

<a id="sym-1210819"></a>

## TStripedMapBase::RemoveByHash::__anone58554b20e02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 593 · function

```
TStripedMapBase::RemoveByHash::__anone58554b20e02(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 593–593

```
593 Захват лямбды — [&InKey]
593 Возвращает Map.RemoveByHash(Hash, InKey)
```

<a id="sym-1210820"></a>

## TStripedMapBase::RemoveIf

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 604 · function

```
int32 TStripedMapBase::RemoveIf(KeyInitType InKey,PredicateType && InPredicate)
```

AST · строки 604–618

```
606 Возвращает Write(InKey, [&InKey, &InPredicate](uint32 Hash, MapType& Map) { FSetElementId ElementId = Map.FindIdByHash(Hash, InKey); if (ElementId.IsValidId() && InPredicate(Map.Get(ElementId).Value)) { Map.Remove(ElementId); return 1; } return 0; })
```

<a id="sym-1210821"></a>

## TStripedMapBase::RemoveIf::__anone58554b20f02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 608 · function

```
TStripedMapBase::RemoveIf::__anone58554b20f02(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 608–617

```
607 Захват лямбды — [&InKey, &InPredicate]
609 Объявляет — FSetElementId ElementId = Map.FindIdByHash(Hash, InKey);
610 Если (ElementId.IsValidId() && InPredicate(Map.Get(ElementId).Value))
612   Вызывает Map.Remove(ElementId)
613   Возвращает 1
616 Возвращает 0
```

<a id="sym-1210822"></a>

## TStripedMapBase::RemoveIf

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 627 · function

```
int32 TStripedMapBase::RemoveIf(PredicateType && InPredicate)
```

AST · строки 627–644

```
629 Объявляет — int32 RemovedCount = 0;
630 Вызывает ForEachMap( [&RemovedCount, &InPredicate](MapType& Map) { for (auto It = Map.CreateIterator(); It; ++It) { if (InPredicate(*It)) { It.RemoveCurrent(); RemovedCount++; } } } )
643 Возвращает RemovedCount
```

<a id="sym-1210823"></a>

## TStripedMapBase::RemoveIf::__anone58554b21002

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 632 · function

```
TStripedMapBase::RemoveIf::__anone58554b21002(MapType& Map)
```

Лямбда AST · строки 632–641

```
631 Захват лямбды — [&RemovedCount, &InPredicate]
633 Цикл — for (auto It = Map.CreateIterator(); It; ++It)
635   Если (InPredicate(*It))
637     Вызывает It.RemoveCurrent()
638     Операция — RemovedCount++
```

<a id="sym-1210824"></a>

## TStripedMapBase::ParallelRemoveIf

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 653 · function

```
int32 TStripedMapBase::ParallelRemoveIf(PredicateType && InPredicate)
```

AST · строки 653–672

```
655 Объявляет — std::atomic<int32> RemovedCount = 0;
656 Вызывает ParallelForEachMap( [&RemovedCount, &InPredicate](MapType& Map) { int32 LocalRemoveCount = 0; for (auto It = Map.CreateIterator(); It; ++It) { if (InPredicate(*It)) { It.RemoveCurrent(); LocalRemoveCount++; } } RemovedCount += LocalRemoveCount; } )
671 Возвращает RemovedCount.load()
```

<a id="sym-1210825"></a>

## TStripedMapBase::ParallelRemoveIf::__anone58554b21102

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 658 · function

```
TStripedMapBase::ParallelRemoveIf::__anone58554b21102(MapType& Map)
```

Лямбда AST · строки 658–669

```
657 Захват лямбды — [&RemovedCount, &InPredicate]
659 Объявляет — int32 LocalRemoveCount = 0;
660 Цикл — for (auto It = Map.CreateIterator(); It; ++It)
662   Если (InPredicate(*It))
664     Вызывает It.RemoveCurrent()
665     Операция — LocalRemoveCount++
668 Обновляет RemovedCount операцией += с LocalRemoveCount
```

<a id="sym-1210826"></a>

## TStripedMapBase::RemoveAndCopyValue

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 682 · function

```
bool TStripedMapBase::RemoveAndCopyValue(KeyInitType InKey,ValueType & OutRemovedValue)
```

AST · строки 682–688

```
684 Возвращает Write(InKey, [&InKey, &OutRemovedValue](uint32 Hash, MapType& Map) { return Map.RemoveAndCopyValueByHash(Hash, InKey, OutRemovedValue); })
```

<a id="sym-1210827"></a>

## TStripedMapBase::RemoveAndCopyValue::__anone58554b21202

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 685 · function

```
TStripedMapBase::RemoveAndCopyValue::__anone58554b21202(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [&InKey, &OutRemovedValue]
686 Возвращает Map.RemoveAndCopyValueByHash(Hash, InKey, OutRemovedValue)
```

<a id="sym-1210828"></a>

## TStripedMapBase::FindAndRemoveChecked

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 698 · function

```
ValueType TStripedMapBase::FindAndRemoveChecked(KeyInitType InKey)
```

AST · строки 698–705

```
700 Возвращает Write(InKey, [&InKey](uint32 Hash, MapType& Map) { return Map.FindAndRemoveChecked(InKey); } )
```

<a id="sym-1210829"></a>

## TStripedMapBase::FindAndRemoveChecked::__anone58554b21302

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 701 · function

```
TStripedMapBase::FindAndRemoveChecked::__anone58554b21302(uint32 Hash, MapType& Map)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [&InKey]
702 Возвращает Map.FindAndRemoveChecked(InKey)
```

<a id="sym-1210830"></a>

## TStripedMapBase::Empty

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 708 · function

```
void TStripedMapBase::Empty()
```

AST · строки 708–716

```
710 Вызывает ForEachMap( [](MapType& Map) { Map.Empty(); } )
```

<a id="sym-1210831"></a>

## TStripedMapBase::Empty::__anone58554b21402

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 712 · function

```
TStripedMapBase::Empty::__anone58554b21402(MapType& Map)
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — []
713 Вызывает Map.Empty()
```

<a id="sym-1210832"></a>

## TStripedMapBase::Reset

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 719 · function

```
void TStripedMapBase::Reset()
```

AST · строки 719–727

```
721 Вызывает ForEachMap( [](MapType& Map) { Map.Reset(); } )
```

<a id="sym-1210833"></a>

## TStripedMapBase::Reset::__anone58554b21502

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 723 · function

```
TStripedMapBase::Reset::__anone58554b21502(MapType& Map)
```

Лямбда AST · строки 723–725

```
722 Захват лямбды — []
724 Вызывает Map.Reset()
```

<a id="sym-1210834"></a>

## TStripedMapBase::Shrink

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 730 · function

```
void TStripedMapBase::Shrink()
```

AST · строки 730–738

```
732 Вызывает ForEachMap( [](MapType& Map) { Map.Shrink(); } )
```

<a id="sym-1210835"></a>

## TStripedMapBase::Shrink::__anone58554b21602

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 734 · function

```
TStripedMapBase::Shrink::__anone58554b21602(MapType& Map)
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — []
735 Вызывает Map.Shrink()
```

<a id="sym-1210836"></a>

## TStripedMapBase::Compact

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 741 · function

```
void TStripedMapBase::Compact()
```

AST · строки 741–749

```
743 Вызывает ForEachMap( [](MapType& Map) { Map.Compact(); } )
```

<a id="sym-1210837"></a>

## TStripedMapBase::Compact::__anone58554b21702

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 745 · function

```
TStripedMapBase::Compact::__anone58554b21702(MapType& Map)
```

Лямбда AST · строки 745–747

```
744 Захват лямбды — []
746 Вызывает Map.Compact()
```

<a id="sym-1210838"></a>

## TStripedMapBase::Num

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 752 · function

```
int32 TStripedMapBase::Num() const
```

AST · строки 752–763

```
754 Объявляет — int32 Count = 0;
755 Вызывает ForEachMap( [&Count](const MapType& Map) { Count += Map.Num(); } )
762 Возвращает Count
```

<a id="sym-1210839"></a>

## TStripedMapBase::Num::__anone58554b21802

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 757 · function

```
TStripedMapBase::Num::__anone58554b21802(const MapType& Map)
```

Лямбда AST · строки 757–759

```
756 Захват лямбды — [&Count]
758 Обновляет Count операцией += с Map.Num()
```

<a id="sym-1210840"></a>

## TStripedMapBase::GetAllocatedSize

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 772 · function

```
SIZE_T TStripedMapBase::GetAllocatedSize() const
```

AST · строки 772–783

```
774 Объявляет — SIZE_T Total = 0;
775 Вызывает ForEachMap( [&Total](const MapType& Map) { Total += Map.GetAllocatedSize(); } )
782 Возвращает Total
```

<a id="sym-1210841"></a>

## TStripedMapBase::GetAllocatedSize::__anone58554b21902

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 777 · function

```
TStripedMapBase::GetAllocatedSize::__anone58554b21902(const MapType& Map)
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [&Total]
778 Обновляет Total операцией += с Map.GetAllocatedSize()
```

<a id="sym-1210842"></a>

## TStripedMapBase::Reserve

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 791 · function

```
void TStripedMapBase::Reserve(int32 Number)
```

AST · строки 791–800

```
793 Объявляет — int32 NumberPerMap = Number / BucketCount;
794 Вызывает ForEachMap( [NumberPerMap](MapType& Map) { Map.Reserve(NumberPerMap); } )
```

<a id="sym-1210843"></a>

## TStripedMapBase::Reserve::__anone58554b21a02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 796 · function

```
TStripedMapBase::Reserve::__anone58554b21a02(MapType& Map)
```

Лямбда AST · строки 796–798

```
795 Захват лямбды — [NumberPerMap]
797 Вызывает Map.Reserve(NumberPerMap)
```

<a id="sym-1210844"></a>

## TStripedMapBase::ForEach

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 808 · function

```
void TStripedMapBase::ForEach(FunctionType && InFunction)
```

AST · строки 808–819

```
810 Вызывает ForEachMap( [&InFunction](MapType& Map) { for (auto& Item : Map) { InFunction(Item); } } )
```

<a id="sym-1210845"></a>

## TStripedMapBase::ForEach::__anone58554b21b02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 812 · function

```
TStripedMapBase::ForEach::__anone58554b21b02(MapType& Map)
```

Лямбда AST · строки 812–817

```
811 Захват лямбды — [&InFunction]
813 Перебор — for (auto& Item : Map)
815   Вызывает InFunction(Item)
```

<a id="sym-1210846"></a>

## TStripedMapBase::ParallelForEach

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 827 · function

```
void TStripedMapBase::ParallelForEach(FunctionType && InFunction)
```

AST · строки 827–838

```
829 Вызывает ParallelForEachMap( [&InFunction](MapType& Map) { for (auto& Item : Map) { InFunction(Item); } } )
```

<a id="sym-1210847"></a>

## TStripedMapBase::ParallelForEach::__anone58554b21c02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 831 · function

```
TStripedMapBase::ParallelForEach::__anone58554b21c02(MapType& Map)
```

Лямбда AST · строки 831–836

```
830 Захват лямбды — [&InFunction]
832 Перебор — for (auto& Item : Map)
834   Вызывает InFunction(Item)
```

<a id="sym-1210848"></a>

## TStripedMapBase::ForEach

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 846 · function

```
void TStripedMapBase::ForEach(FunctionType && InFunction) const
```

AST · строки 846–857

```
848 Вызывает ForEachMap( [&InFunction](const MapType& Map) { for (const auto& Item : Map) { InFunction(Item); } } )
```

<a id="sym-1210849"></a>

## TStripedMapBase::ForEach::__anone58554b21d02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 850 · function

```
TStripedMapBase::ForEach::__anone58554b21d02(const MapType& Map)
```

Лямбда AST · строки 850–855

```
849 Захват лямбды — [&InFunction]
851 Перебор — for (const auto& Item : Map)
853   Вызывает InFunction(Item)
```

<a id="sym-1210850"></a>

## TStripedMapBase::ParallelForEach

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 865 · function

```
void TStripedMapBase::ParallelForEach(FunctionType && InFunction) const
```

AST · строки 865–876

```
867 Вызывает ParallelForEachMap( [&InFunction](const MapType& Map) { for (const auto& Item : Map) { InFunction(Item); } } )
```

<a id="sym-1210851"></a>

## TStripedMapBase::ParallelForEach::__anone58554b21e02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 869 · function

```
TStripedMapBase::ParallelForEach::__anone58554b21e02(const MapType& Map)
```

Лямбда AST · строки 869–874

```
868 Захват лямбды — [&InFunction]
870 Перебор — for (const auto& Item : Map)
872   Вызывает InFunction(Item)
```

<a id="sym-1210852"></a>

## TStripedMapBase::GetKeys

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 885 · function

```
int32 TStripedMapBase::GetKeys(TArray<KeyType,Allocator> & OutKeys) const
```

AST · строки 885–900

```
887 Вызывает OutKeys.Reset()
888 Объявляет — TSet<KeyType> VisitedKeys;
889 Вызывает ForEach( [&OutKeys, &VisitedKeys](const auto& Pair) { if (!VisitedKeys.Contains(Pair.Key)) { OutKeys.Add(Pair.Key); VisitedKeys.Add(Pair.Key); } } )
899 Возвращает OutKeys.Num()
```

<a id="sym-1210853"></a>

## TStripedMapBase::GetKeys::__anone58554b21f02

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 891 · function

```
TStripedMapBase::GetKeys::__anone58554b21f02(const auto& Pair)
```

Лямбда AST · строки 891–897

```
890 Захват лямбды — [&OutKeys, &VisitedKeys]
892 Если (!VisitedKeys.Contains(Pair.Key))
894   Вызывает OutKeys.Add(Pair.Key)
895   Вызывает VisitedKeys.Add(Pair.Key)
```

<a id="sym-1210854"></a>

## TStripedMultiMap::MultiFind

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 944 · function

```
void TStripedMultiMap::MultiFind(typename Super::KeyInitType InKey,TArray<ValueType,Allocator> & OutValues,bool bMaintainOrder=false) const
```

AST · строки 944–947

```
946 Вызывает Super::Read(InKey, [&InKey, &OutValues, bMaintainOrder](uint32 Hash, const typename Super::MapType& Map) { Map.MultiFind(InKey, OutValues, bMaintainOrder); })
```

<a id="sym-1210855"></a>

## TStripedMultiMap::MultiFind::__anone58554b22002

Source/Runtime/Core/Public/Containers/StripedMap.h, строка 946 · function

```
TStripedMultiMap::MultiFind::__anone58554b22002(uint32 Hash, const typename Super::MapType& Map)
```

Лямбда AST · строки 946–946

```
946 Захват лямбды — [&InKey, &OutValues, bMaintainOrder]
946 Вызывает Map.MultiFind(InKey, OutValues, bMaintainOrder)
```

<a id="sym-1210856"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Containers/Ticker.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FTickerDelegate,float)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTickerDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1210857"></a>

## FTSTicker::GetCoreTicker

Source/Runtime/Core/Public/Containers/Ticker.h, строка 35 · prototype

```
FTSTicker & FTSTicker::GetCoreTicker()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189477)

Комментарий исходника

```
Singleton used for the ticker in Core / Launch. If you add a new ticker for a different subsystem, do not put that singleton here! *
```

<a id="sym-1210858"></a>

## FTSTicker::AddTicker

Source/Runtime/Core/Public/Containers/Ticker.h, строка 45 · prototype

```
FDelegateHandle FTSTicker::AddTicker(const FTickerDelegate & InDelegate,float InDelay=0.0f)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189478)

Комментарий исходника

```
Add a new ticker with a given delay / interval

Can be called concurrently. Resources used by the delegate must be released on the ticking thread.

@param InDelegate Delegate to fire after the delay
@param InDelay Delay until next fire; 0 means "next frame"
```

<a id="sym-1210859"></a>

## FTSTicker::AddTicker

Source/Runtime/Core/Public/Containers/Ticker.h, строка 56 · prototype

```
FDelegateHandle FTSTicker::AddTicker(const TCHAR * InName,float InDelay,TUniqueFunction<bool (float)> && InFunction)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189480)

Комментарий исходника

```
Add a new ticker with a given delay / interval.

Can be called concurrently.

@param InName Name of this ticker for profiling
@param InDelay Delay until next fire; 0 means "next frame"
@param Function Function to execute. Should return true to fire after another InDelay time
```

<a id="sym-1210860"></a>

## FTSTicker::RemoveTicker

Source/Runtime/Core/Public/Containers/Ticker.h, строка 66 · prototype

```
void FTSTicker::RemoveTicker(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189483)

Комментарий исходника

```
Removes a previously added ticker delegate.

Can be called concurrently. If is called in the middle of the delegate execution, it blocks until the execution finishes, and thus guarantees
that the delegate won't be executed after the call.

@param Handle The handle of the ticker to remove.
```

<a id="sym-1210861"></a>

## FTSTicker::Tick

Source/Runtime/Core/Public/Containers/Ticker.h, строка 81 · prototype

```
void FTSTicker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189485)

Комментарий исходника

```
Fire all tickers who have passed their delay and reschedule the ones that return true

Note: This reschedule has timer skew, meaning we always wait a full Delay period after
each invocation even if we missed the last interval by a bit. For instance, setting a
delay of 0.1 seconds will not necessarily fire the delegate 10 times per second, depending
on the Tick() rate. What this DOES guarantee is that a delegate will never be called MORE
FREQUENTLY than the Delay interval, regardless of how far we miss the scheduled interval.

Must not be called concurrently.

@param DeltaTime	time that has passed since the last tick call
```

<a id="sym-1210862"></a>

## FTSTicker::Reset

Source/Runtime/Core/Public/Containers/Ticker.h, строка 86 · prototype

```
void FTSTicker::Reset()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189488)

Комментарий исходника

```
Resets the instance to its default state. Must be called from the ticking thread.
```

<a id="sym-1210863"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Public/Containers/Ticker.h, строка 111 · prototype

```
FTSTicker::FElement::FElement()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189489)

Комментарий исходника

```
Default ctor is only required to implement CurrentElement handling without making it a pointer.
```

<a id="sym-1210864"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Public/Containers/Ticker.h, строка 113 · prototype

```
FTSTicker::FElement::FElement(double InFireTime,float InDelayTime,const FTickerDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189491)

Комментарий исходника

```
This is the ctor that the code will generally use.
```

<a id="sym-1210865"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Public/Containers/Ticker.h, строка 115 · prototype

```
FTSTicker::FElement::FElement(double InFireTime,float InDelayTime,TUniqueFunction<bool (float)> && InFunction)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189492)

Комментарий исходника

```
This is the ctor that the code will generally use.
```

<a id="sym-1210866"></a>

## FTSTicker::FElement::Fire

Source/Runtime/Core/Public/Containers/Ticker.h, строка 118 · prototype

```
bool FTSTicker::FElement::Fire(float DeltaTime)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189493)

Комментарий исходника

```
Fire the delegate if it is fireable *
```

<a id="sym-1210867"></a>

## FTSTickerObjectBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/Ticker.h, строка 139 · prototype

```
FTSTickerObjectBase::UE_NONCOPYABLE(FTSTickerObjectBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1210868"></a>

## FTSTickerObjectBase::FTSTickerObjectBase

Source/Runtime/Core/Public/Containers/Ticker.h, строка 147 · prototype

```
FTSTickerObjectBase::FTSTickerObjectBase(float InDelay=0.0f,FTSTicker & Ticker=FTSTicker::GetCoreTicker ())
```

[Разбор связанной реализации](symbols-1190.md#sym-1189494)

Комментарий исходника

```
Constructor

@param InDelay Delay until next fire; 0 means "next frame"
@param Ticker the ticker to register with. Defaults to FTSTicker::GetCoreTicker().
```

<a id="sym-1210869"></a>

## FTSTickerObjectBase::~FTSTickerObjectBase

Source/Runtime/Core/Public/Containers/Ticker.h, строка 150 · prototype

```
FTSTickerObjectBase::~FTSTickerObjectBase()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189495)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1210870"></a>

## FTSTickerObjectBase::Tick

Source/Runtime/Core/Public/Containers/Ticker.h, строка 158 · prototype

```
bool FTSTickerObjectBase::Tick(float DeltaTime)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1210871"></a>

## ExecuteOnGameThread

Source/Runtime/Core/Public/Containers/Ticker.h, строка 168 · function

```
void ExecuteOnGameThread(const TCHAR * DebugName,FunctorType && Functor)
```

AST · строки 168–177

```
170 Вызывает FTSTicker::GetCoreTicker().AddTicker(DebugName, 0.0f, [Functor = MoveTemp(Functor)] (float) mutable { Functor(); return false; } )
```

<a id="sym-1210872"></a>

## ExecuteOnGameThread::__anon2560941b0102

Source/Runtime/Core/Public/Containers/Ticker.h, строка 172 · function

```
ExecuteOnGameThread::__anon2560941b0102(float)
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [Functor = MoveTemp(Functor)]
173 Вызывает Functor()
174 Возвращает false
```

<a id="sym-1210873"></a>

## TTransArray::TTransArray

Source/Runtime/Core/Public/Containers/TransArray.h, строка 30 · function

```
TTransArray::TTransArray(UObject * InOwner)
```

AST · строки 30–34

```
31 Инициализирует — : Owner( InOwner )
33 Вызывает checkSlow(Owner)
```

<a id="sym-1210874"></a>

## TTransArray::TTransArray

Source/Runtime/Core/Public/Containers/TransArray.h, строка 36 · function

```
TTransArray::TTransArray(UObject * InOwner,const Super & Other)
```

AST · строки 36–41

```
37 Инициализирует — : Super( Other ) , Owner( InOwner )
40 Вызывает checkSlow(Owner)
```

<a id="sym-1210875"></a>

## TTransArray::TTransArray

Source/Runtime/Core/Public/Containers/TransArray.h, строка 43 · prototype

```
TTransArray::TTransArray(TTransArray &&)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210876"></a>

## TTransArray::TTransArray

Source/Runtime/Core/Public/Containers/TransArray.h, строка 44 · prototype

```
TTransArray::TTransArray(const TTransArray &)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210877"></a>

## TTransArray::operator =

Source/Runtime/Core/Public/Containers/TransArray.h, строка 45 · prototype

```
TTransArray & TTransArray::operator =(TTransArray &&)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210878"></a>

## TTransArray::operator =

Source/Runtime/Core/Public/Containers/TransArray.h, строка 46 · prototype

```
TTransArray & TTransArray::operator =(const TTransArray &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210879"></a>

## TTransArray::AddUninitialized

Source/Runtime/Core/Public/Containers/TransArray.h, строка 49 · function

```
int32 TTransArray::AddUninitialized(int32 Count=1)
```

AST · строки 49–57

```
51 Объявляет — const int32 Index = Super::AddUninitialized( Count );
52 Если ( GUndo )
54   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, Index, Count, 1, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
56 Возвращает Index
```

<a id="sym-1210880"></a>

## TTransArray::InsertUninitialized

Source/Runtime/Core/Public/Containers/TransArray.h, строка 59 · function

```
void TTransArray::InsertUninitialized(int32 Index,int32 Count=1)
```

AST · строки 59–66

```
61 Вызывает Super::InsertUninitialized( Index, Count )
62 Если ( GUndo )
64   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, Index, Count, 1, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
```

<a id="sym-1210881"></a>

## TTransArray::RemoveAt

Source/Runtime/Core/Public/Containers/TransArray.h, строка 68 · function

```
void TTransArray::RemoveAt(int32 Index,int32 Count=1)
```

AST · строки 68–75

```
70 Если ( GUndo )
72   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, Index, Count, -1, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
74 Вызывает Super::RemoveAt( Index, Count )
```

<a id="sym-1210882"></a>

## TTransArray::Empty

Source/Runtime/Core/Public/Containers/TransArray.h, строка 77 · function

```
void TTransArray::Empty(int32 Slack=0)
```

AST · строки 77–84

```
79 Если ( GUndo )
81   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, 0, this->ArrayNum, -1, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
83 Вызывает Super::Empty( Slack )
```

<a id="sym-1210883"></a>

## TTransArray::AssignButKeepOwner

Source/Runtime/Core/Public/Containers/TransArray.h, строка 87 · function

```
void TTransArray::AssignButKeepOwner(const Super & Other)
```

AST · строки 87–90

```
89 Операция — (Super&)*this = Other
```

<a id="sym-1210884"></a>

## TTransArray::AssignButKeepOwner

Source/Runtime/Core/Public/Containers/TransArray.h, строка 93 · function

```
void TTransArray::AssignButKeepOwner(Super && Other)
```

AST · строки 93–96

```
95 Операция — (Super&)*this = MoveTemp(Other)
```

<a id="sym-1210885"></a>

## TTransArray::Add

Source/Runtime/Core/Public/Containers/TransArray.h, строка 98 · function

```
int32 TTransArray::Add(const T & Item)
```

AST · строки 98–102

```
100 Операция — new(*this) T(Item)
101 Возвращает this->Num() - 1
```

<a id="sym-1210886"></a>

## TTransArray::AddZeroed

Source/Runtime/Core/Public/Containers/TransArray.h, строка 104 · function

```
int32 TTransArray::AddZeroed(int32 n=1)
```

AST · строки 104–109

```
106 Объявляет — const int32 Index = AddUninitialized(n);
107 Вызывает FMemory::Memzero(this->GetData() + Index, n*sizeof(T))
108 Возвращает Index
```

<a id="sym-1210887"></a>

## TTransArray::AddUnique

Source/Runtime/Core/Public/Containers/TransArray.h, строка 111 · function

```
int32 TTransArray::AddUnique(const T & Item)
```

AST · строки 111–121

```
113 Цикл — for( int32 Index=0; Index<this->ArrayNum; Index++ )
115   Если ( (*this)[Index]==Item )
117     Возвращает Index
120 Возвращает Add( Item )
```

<a id="sym-1210888"></a>

## TTransArray::Remove

Source/Runtime/Core/Public/Containers/TransArray.h, строка 123 · function

```
int32 TTransArray::Remove(const T & Item)
```

AST · строки 123–136

```
125 Вызывает this->CheckAddress(&Item)
127 Объявляет — const int32 OriginalNum=this->ArrayNum;
128 Цикл — for( int32 Index=0; Index<this->ArrayNum; Index++ )
130   Если ( (*this)[Index]==Item )
132     Вызывает RemoveAt( Index-- )
135 Возвращает OriginalNum - this->ArrayNum
```

<a id="sym-1210889"></a>

## TTransArray::GetOwner

Source/Runtime/Core/Public/Containers/TransArray.h, строка 139 · function

```
UObject * TTransArray::GetOwner() const
```

AST · строки 139–142

```
141 Возвращает Owner
```

<a id="sym-1210890"></a>

## TTransArray::SetOwner

Source/Runtime/Core/Public/Containers/TransArray.h, строка 144 · function

```
void TTransArray::SetOwner(UObject * NewOwner)
```

Выполняет присваивание Owner из NewOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в Owner значение NewOwner
```

<a id="sym-1210891"></a>

## TTransArray::ModifyItem

Source/Runtime/Core/Public/Containers/TransArray.h, строка 149 · function

```
void TTransArray::ModifyItem(int32 Index)
```

AST · строки 149–155

```
151 Если ( GUndo )
153   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, Index, 1, 0, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
```

<a id="sym-1210892"></a>

## TTransArray::ModifyAllItems

Source/Runtime/Core/Public/Containers/TransArray.h, строка 157 · function

```
void TTransArray::ModifyAllItems()
```

AST · строки 157–163

```
159 Если ( GUndo )
161   Вызывает GUndo->SaveArray( Owner, (FScriptArray*)this, 0, this->Num(), 0, sizeof(T), alignof(T), DefaultConstructItem, SerializeItem, DestructItem )
```

<a id="sym-1210893"></a>

## operator <<

Source/Runtime/Core/Public/Containers/TransArray.h, строка 165 · function

```
FArchive & operator <<(FArchive & Ar,TTransArray & A)
```

Границы Ctags · строки 165–170

```
167 Операция — Ar << A.Owner
168 Операция — Ar << (Super&)A
169 Возвращает Ar
```

<a id="sym-1210894"></a>

## TTransArray::DefaultConstructItem

Source/Runtime/Core/Public/Containers/TransArray.h, строка 174 · function

```
void TTransArray::DefaultConstructItem(void * TPtr)
```

AST · строки 174–177

```
176 Операция — ::new (TPtr) T
```

<a id="sym-1210895"></a>

## TTransArray::SerializeItem

Source/Runtime/Core/Public/Containers/TransArray.h, строка 178 · function

```
void TTransArray::SerializeItem(FArchive & Ar,void * TPtr)
```

AST · строки 178–181

```
180 Операция — Ar << *(T*)TPtr
```

<a id="sym-1210896"></a>

## TTransArray::DestructItem

Source/Runtime/Core/Public/Containers/TransArray.h, строка 182 · function

```
void TTransArray::DestructItem(void * TPtr)
```

AST · строки 182–185

```
184 Вызывает ((T*)TPtr)->~T()
```

<a id="sym-1210897"></a>

## operator new

Source/Runtime/Core/Public/Containers/TransArray.h, строка 194 · function

```
void * operator new(size_t Size,TTransArray<T> & Array)
```

AST · строки 194–199

```
196 Вызывает check(Size == sizeof(T))
197 Объявляет — const int32 Index = Array.AddUninitialized();
198 Возвращает &Array[Index]
```

<a id="sym-1210898"></a>

## operator new

Source/Runtime/Core/Public/Containers/TransArray.h, строка 202 · function

```
void * operator new(size_t Size,TTransArray<T> & Array,int32 Index)
```

AST · строки 202–207

```
204 Вызывает check(Size == sizeof(T))
205 Вызывает Array.Insert(Index)
206 Возвращает &Array[Index]
```

<a id="sym-1210899"></a>

## TTransactionallySafeMpscQueue::UE_NONCOPYABLE

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 31 · prototype

```
TTransactionallySafeMpscQueue::UE_NONCOPYABLE(TTransactionallySafeMpscQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1210900"></a>

## TTransactionallySafeMpscQueue::TTransactionallySafeMpscQueue

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 33 · function

```
TTransactionallySafeMpscQueue::TTransactionallySafeMpscQueue()
```

AST · строки 33–37

```
35 Объявляет — FNode* Node = ::new (AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode;
36 Записывает в Head значение First = Tail = Node
```

<a id="sym-1210901"></a>

## TTransactionallySafeMpscQueue::~TTransactionallySafeMpscQueue

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 39 · function

```
TTransactionallySafeMpscQueue::~TTransactionallySafeMpscQueue()
```

AST · строки 39–65

```
43 Объявляет — UE::TScopeLock Lock(Mutex);
45 Объявляет — FNode* Node = First;
46 Цикл с условием — while (Node != Tail)
48   Объявляет — FNode* Next = Node->Next;
49   Вызывает AllocatorType::Free(Node)
50   Записывает в Node значение Next
54 Записывает в Node значение Tail->Next
55 Вызывает AllocatorType::Free(Tail)
58 Цикл с условием — while (Node != nullptr)
60   Объявляет — FNode* Next = Node->Next;
61   Вызывает DestructItem((ElementType*)&Node->Value)
62   Вызывает AllocatorType::Free(Node)
63   Записывает в Node значение Next
```

<a id="sym-1210902"></a>

## TTransactionallySafeMpscQueue::Enqueue

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 68 · function

```
void TTransactionallySafeMpscQueue::Enqueue(ArgTypes &&...Args)
```

AST · строки 68–76

```
70 Объявляет — FNode* Node = AllocNode();
71 Операция — ::new ((void*)&Node->Value) ElementType(Forward<ArgTypes>(Args)...)
73 Объявляет — UE::TScopeLock Lock(Mutex);
74 Записывает в Head->Next значение Node
75 Записывает в Head значение Node
```

<a id="sym-1210903"></a>

## TTransactionallySafeMpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 81 · function

```
TOptional<ElementType> TTransactionallySafeMpscQueue::Dequeue()
```

AST · строки 81–102

```
83 Вызывает Mutex.Lock()
84 Объявляет — FNode* LocalTail = Tail;
85 Объявляет — FNode* LocalTailNext = LocalTail->Next;
86 Вызывает Mutex.Unlock()
88 Если (LocalTailNext == nullptr)
90   Возвращает NullOpt
93 Объявляет — ElementType* TailNextValue = (ElementType*)&LocalTailNext->Value;
94 Объявляет — TOptional<ElementType> Value{ MoveTemp(*TailNextValue) };
95 Вызывает DestructItem(TailNextValue)
97 Вызывает Mutex.Lock()
98 Записывает в Tail значение LocalTailNext
99 Вызывает Mutex.Unlock()
101 Возвращает Value
```

<a id="sym-1210904"></a>

## TTransactionallySafeMpscQueue::Dequeue

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 104 · function

```
bool TTransactionallySafeMpscQueue::Dequeue(ElementType & OutElem)
```

AST · строки 104–114

```
106 Объявляет — TOptional<ElementType> LocalElement = Dequeue();
107 Если (LocalElement.IsSet())
109   Записывает в OutElem значение MoveTempIfPossible(LocalElement.GetValue())
110   Возвращает true
113 Возвращает false
```

<a id="sym-1210905"></a>

## TTransactionallySafeMpscQueue::IsEmpty

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 116 · function

```
bool TTransactionallySafeMpscQueue::IsEmpty() const
```

AST · строки 116–123

```
118 Объявляет — UE::TScopeLock Lock(Mutex);
119 Объявляет — FNode* LocalTail = Tail;
120 Объявляет — FNode* LocalTailNext = LocalTail->Next;
122 Возвращает LocalTailNext == nullptr
```

<a id="sym-1210906"></a>

## TTransactionallySafeMpscQueue::Peek

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 128 · function

```
ElementType * TTransactionallySafeMpscQueue::Peek() const
```

AST · строки 128–137

```
130 Объявляет — UE::TScopeLock Lock(Mutex);
131 Объявляет — FNode* LocalTail = Tail;
132 Объявляет — FNode* LocalTailNext = LocalTail->Next;
134 Возвращает LocalTailNext ? (ElementType*)&LocalTailNext->Value : nullptr
```

<a id="sym-1210907"></a>

## TTransactionallySafeMpscQueue::AllocNode

Source/Runtime/Core/Public/Containers/TransactionallySafeMpscQueue.h, строка 146 · function

```
FNode * TTransactionallySafeMpscQueue::AllocNode()
```

AST · строки 146–162

```
150 Объявляет — UE::TScopeLock Lock(Mutex);
151 Если (First != Tail)
153   Объявляет — FNode* Node = First;
154   Записывает в First значение First->Next
155   Записывает в Node->Next значение nullptr
156   Возвращает Node
161 Возвращает ::new (AllocatorType::Malloc(sizeof(FNode), alignof(FNode))) FNode()
```

<a id="sym-1210908"></a>

## TTripleBuffer::TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 69 · function

```
TTripleBuffer::TTripleBuffer()
```

AST · строки 69–73

```
71 Вызывает Initialize()
72 Записывает в Buffers[0] значение Buffers[1] = Buffers[2] = BufferType()
```

<a id="sym-1210909"></a>

## TTripleBuffer::TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 76 · function

```
TTripleBuffer::TTripleBuffer(ENoInit)
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Initialize()
```

<a id="sym-1210910"></a>

## TTripleBuffer::TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 86 · function

```
TTripleBuffer::TTripleBuffer(const BufferType & InValue)
```

AST · строки 86–90

```
88 Вызывает Initialize()
89 Записывает в Buffers[0] значение Buffers[1] = Buffers[2] = InValue
```

<a id="sym-1210911"></a>

## TTripleBuffer::TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 103 · function

```
TTripleBuffer::TTripleBuffer(BufferType (& InBuffers)[3])
```

AST · строки 103–108

```
105 Записывает в Buffers значение &InBuffers[0]
106 Записывает в Flags значение EBufferFlag::Initial | EBufferFlag::Dirty
107 Записывает в OwnsMemory значение false
```

<a id="sym-1210912"></a>

## TTripleBuffer::~TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 111 · function

```
TTripleBuffer::~TTripleBuffer()
```

AST · строки 111–117

```
113 Если (OwnsMemory)
115   Операция — delete[] Buffers
```

<a id="sym-1210913"></a>

## TTripleBuffer::IsDirty

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 126 · function

```
bool TTripleBuffer::IsDirty() const
```

AST · строки 126–129

```
128 Возвращает ((Flags & EBufferFlag::Dirty) != 0)
```

<a id="sym-1210914"></a>

## TTripleBuffer::Read

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 137 · function

```
BufferType & TTripleBuffer::Read()
```

Границы Ctags · строки 137–140

```
139 Возвращает Buffers[Flags & EBufferFlag::ReaderMask]
```

<a id="sym-1210915"></a>

## TTripleBuffer::SwapReadBuffers

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 149 · function

```
void TTripleBuffer::SwapReadBuffers()
```

AST · строки 149–163

```
151 Если (!IsDirty())
153   Завершает вызов без значения
156 Объявляет — int32 CurrentFlags = 0;
158 Тело цикла — do
160   Записывает в CurrentFlags значение Flags
158 Условие продолжения — (FPlatformAtomics::InterlockedCompareExchange(&Flags, SwapReadWithTempFlags(CurrentFlags), CurrentFlags) != CurrentFlags)
```

<a id="sym-1210916"></a>

## TTripleBuffer::GetWriteBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 172 · function

```
BufferType & TTripleBuffer::GetWriteBuffer()
```

Границы Ctags · строки 172–175

```
174 Возвращает Buffers[(Flags & EBufferFlag::WriterMask) >> EBufferFlag::WriterShift]
```

<a id="sym-1210917"></a>

## TTripleBuffer::SwapWriteBuffers

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 182 · function

```
void TTripleBuffer::SwapWriteBuffers()
```

AST · строки 182–191

```
184 Объявляет — int32 CurrentFlags = 0;
186 Тело цикла — do
188   Записывает в CurrentFlags значение Flags
186 Условие продолжения — (FPlatformAtomics::InterlockedCompareExchange(&Flags, SwapWriteWithTempFlags(CurrentFlags), CurrentFlags) != CurrentFlags)
```

<a id="sym-1210918"></a>

## TTripleBuffer::Write

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 199 · function

```
void TTripleBuffer::Write(const BufferType Value)
```

AST · строки 199–202

```
201 Записывает в Buffers[(Flags & EBufferFlag::WriterMask) >> EBufferFlag::WriterShift] значение Value
```

<a id="sym-1210919"></a>

## TTripleBuffer::Reset

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 207 · function

```
void TTripleBuffer::Reset()
```

AST · строки 207–211

```
209 Записывает в Flags значение EBufferFlag::Initial
210 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1210920"></a>

## TTripleBuffer::SwapAndRead

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 219 · function

```
const BufferType & TTripleBuffer::SwapAndRead()
```

Границы Ctags · строки 219–223

```
221 Вызывает SwapReadBuffers()
222 Возвращает Read()
```

<a id="sym-1210921"></a>

## TTripleBuffer::WriteAndSwap

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 231 · function

```
void TTripleBuffer::WriteAndSwap(const BufferType Value)
```

AST · строки 231–235

```
233 Вызывает Write(Value)
234 Вызывает SwapWriteBuffers()
```

<a id="sym-1210922"></a>

## TTripleBuffer::Initialize

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 240 · function

```
void TTripleBuffer::Initialize()
```

AST · строки 240–245

```
242 Записывает в Buffers значение new BufferType[3]
243 Записывает в Flags значение EBufferFlag::Initial
244 Записывает в OwnsMemory значение true
```

<a id="sym-1210923"></a>

## TTripleBuffer::SwapReadWithTempFlags

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 250 · function

```
UE_FORCEINLINE_HINT int32 TTripleBuffer::SwapReadWithTempFlags(int32 Flags)
```

AST · строки 250–253

```
252 Возвращает ((Flags & EBufferFlag::ReaderMask) << 4) | ((Flags & EBufferFlag::TempMask) >> 4) | (Flags & EBufferFlag::WriterMask)
```

<a id="sym-1210924"></a>

## TTripleBuffer::SwapWriteWithTempFlags

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 256 · function

```
UE_FORCEINLINE_HINT int32 TTripleBuffer::SwapWriteWithTempFlags(int32 Flags)
```

AST · строки 256–259

```
258 Возвращает ((Flags & EBufferFlag::TempMask) >> 2) | ((Flags & EBufferFlag::WriterMask) << 2) | (Flags & EBufferFlag::ReaderMask) | EBufferFlag::Dirty
```

<a id="sym-1210925"></a>

## TTripleBuffer::TTripleBuffer

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 264 · prototype

```
TTripleBuffer::TTripleBuffer(const TTripleBuffer &)
```

Комментарий исходника

```
Hidden copy constructor (triple buffers cannot be copied).
```

<a id="sym-1210926"></a>

## TTripleBuffer::operator =

Source/Runtime/Core/Public/Containers/TripleBuffer.h, строка 267 · prototype

```
TTripleBuffer & TTripleBuffer::operator =(const TTripleBuffer &)
```

Комментарий исходника

```
Hidden copy assignment (triple buffers cannot be copied).
```

<a id="sym-1210927"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Containers/Union.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUnion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1210928"></a>

## TDisambiguater::TDisambiguater

Source/Runtime/Core/Public/Containers/Union.h, строка 24 · function

```
TDisambiguater::TDisambiguater()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1210929"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/Union.h, строка 32 · function

```
uint32 GetTypeHash(FNull)
```

AST · строки 32–35

```
34 Возвращает 0
```

<a id="sym-1210930"></a>

## FNull::operator ==

Source/Runtime/Core/Public/Containers/Union.h, строка 37 · function

```
bool FNull::operator ==(const FNull &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1210931"></a>

## FNull::operator !=

Source/Runtime/Core/Public/Containers/Union.h, строка 42 · function

```
bool FNull::operator !=(const FNull &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1210932"></a>

## operator <<

Source/Runtime/Core/Public/Containers/Union.h, строка 47 · function

```
FArchive & operator <<(FArchive & Ar,FNull & Value)
```

Границы Ctags · строки 47–51

```
50 Возвращает Ar
```

<a id="sym-1210933"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 68 · function

```
TUnion::TUnion()
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1210934"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 72 · function

```
TUnion::TUnion(typename TCallTraits<TypeA>::ParamType InValue,TDisambiguater<0> Disambiguater=TDisambiguater<0> ())
```

AST · строки 72–75

```
74 Вызывает SetSubtype<TypeA>(InValue)
```

<a id="sym-1210935"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 78 · function

```
TUnion::TUnion(typename TCallTraits<TypeB>::ParamType InValue,TDisambiguater<1> Disambiguater=TDisambiguater<1> ())
```

AST · строки 78–81

```
80 Вызывает SetSubtype<TypeB>(InValue)
```

<a id="sym-1210936"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 84 · function

```
TUnion::TUnion(typename TCallTraits<TypeC>::ParamType InValue,TDisambiguater<2> Disambiguater=TDisambiguater<2> ())
```

AST · строки 84–87

```
86 Вызывает SetSubtype<TypeC>(InValue)
```

<a id="sym-1210937"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 90 · function

```
TUnion::TUnion(typename TCallTraits<TypeD>::ParamType InValue,TDisambiguater<3> Disambiguater=TDisambiguater<3> ())
```

AST · строки 90–93

```
92 Вызывает SetSubtype<TypeD>(InValue)
```

<a id="sym-1210938"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 96 · function

```
TUnion::TUnion(typename TCallTraits<TypeE>::ParamType InValue,TDisambiguater<4> Disambiguater=TDisambiguater<4> ())
```

AST · строки 96–99

```
98 Вызывает SetSubtype<TypeE>(InValue)
```

<a id="sym-1210939"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 102 · function

```
TUnion::TUnion(typename TCallTraits<TypeF>::ParamType InValue,TDisambiguater<5> Disambiguater=TDisambiguater<5> ())
```

AST · строки 102–105

```
104 Вызывает SetSubtype<TypeF>(InValue)
```

<a id="sym-1210940"></a>

## TUnion::TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 108 · function

```
TUnion::TUnion(const TUnion & Other)
```

AST · строки 108–111

```
110 Записывает в *this значение Other
```

<a id="sym-1210941"></a>

## TUnion::~TUnion

Source/Runtime/Core/Public/Containers/Union.h, строка 114 · function

```
TUnion::~TUnion()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–118

```
117 Вызывает Reset()
```

<a id="sym-1210942"></a>

## TUnion::HasSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 122 · function

```
bool TUnion::HasSubtype() const
```

AST · строки 122–130

```
125 Объявляет — uint8 SubtypeIndex;
126 Объявляет — const Subtype* SubtypeValuePointer;
127 Вызывает GetSubtypeIndexAndReference<Subtype,const Subtype*>(*this,SubtypeIndex,SubtypeValuePointer)
129 Возвращает CurrentSubtypeIndex == SubtypeIndex
```

<a id="sym-1210943"></a>

## TUnion::ResetSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 134 · function

```
void TUnion::ResetSubtype()
```

AST · строки 134–149

```
137 Объявляет — uint8 SubtypeIndex;
138 Объявляет — Subtype* SubtypeValuePointer;
139 Вызывает GetSubtypeIndexAndReference<Subtype,Subtype*>(*this,SubtypeIndex,SubtypeValuePointer)
142 Если (CurrentSubtypeIndex == SubtypeIndex)
144   Записывает в CurrentSubtypeIndex значение -1
147   Вызывает SubtypeValuePointer->~Subtype()
```

<a id="sym-1210944"></a>

## TUnion::GetSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 153 · function

```
const Subtype & TUnion::GetSubtype() const
```

Границы Ctags · строки 153–164

```
156 Объявляет — uint8 SubtypeIndex;
157 Объявляет — const Subtype* SubtypeValuePointer;
158 Вызывает GetSubtypeIndexAndReference<Subtype,const Subtype*>(*this,SubtypeIndex,SubtypeValuePointer)
161 Вызывает check(CurrentSubtypeIndex == SubtypeIndex)
163 Возвращает *SubtypeValuePointer
```

<a id="sym-1210945"></a>

## TUnion::GetSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 168 · function

```
Subtype & TUnion::GetSubtype()
```

Границы Ctags · строки 168–179

```
171 Объявляет — uint8 SubtypeIndex;
172 Объявляет — Subtype* SubtypeValuePointer;
173 Вызывает GetSubtypeIndexAndReference<Subtype,Subtype*>(*this,SubtypeIndex,SubtypeValuePointer)
176 Вызывает check(CurrentSubtypeIndex == SubtypeIndex)
178 Возвращает *SubtypeValuePointer
```

<a id="sym-1210946"></a>

## TUnion::SetSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 183 · function

```
Subtype * TUnion::SetSubtype()
```

AST · строки 183–195

```
185 Объявляет — uint8 SubtypeIndex;
186 Объявляет — Subtype* SubtypeValuePointer;
187 Вызывает GetSubtypeIndexAndReference<Subtype, Subtype*>(*this, SubtypeIndex, SubtypeValuePointer)
189 Вызывает Reset()
191 Операция — ::new((void*)SubtypeValuePointer) Subtype()
193 Записывает в CurrentSubtypeIndex значение SubtypeIndex
194 Возвращает SubtypeValuePointer
```

<a id="sym-1210947"></a>

## TUnion::SetSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 199 · function

```
Subtype * TUnion::SetSubtype(typename TCallTraits<Subtype>::ParamType NewValue)
```

AST · строки 199–211

```
201 Объявляет — uint8 SubtypeIndex;
202 Объявляет — Subtype* SubtypeValuePointer;
203 Вызывает GetSubtypeIndexAndReference<Subtype,Subtype*>(*this,SubtypeIndex,SubtypeValuePointer)
205 Вызывает Reset()
207 Операция — ::new((void*)SubtypeValuePointer) Subtype(NewValue)
209 Записывает в CurrentSubtypeIndex значение SubtypeIndex
210 Возвращает SubtypeValuePointer
```

<a id="sym-1210948"></a>

## TUnion::GetCurrentSubtypeIndex

Source/Runtime/Core/Public/Containers/Union.h, строка 214 · function

```
uint8 TUnion::GetCurrentSubtypeIndex() const
```

AST · строки 214–217

```
216 Возвращает CurrentSubtypeIndex
```

<a id="sym-1210949"></a>

## TUnion::Reset

Source/Runtime/Core/Public/Containers/Union.h, строка 220 · function

```
void TUnion::Reset()
```

AST · строки 220–231

```
222 Выбор ветви — switch(CurrentSubtypeIndex)
224   Ветка 0
224     Вызывает ResetSubtype<TypeA>()
224     Выходит из ближайшего цикла или switch — break;
225   Ветка 1
225     Вызывает ResetSubtype<TypeB>()
225     Выходит из ближайшего цикла или switch — break;
226   Ветка 2
226     Вызывает ResetSubtype<TypeC>()
226     Выходит из ближайшего цикла или switch — break;
227   Ветка 3
227     Вызывает ResetSubtype<TypeD>()
227     Выходит из ближайшего цикла или switch — break;
228   Ветка 4
228     Вызывает ResetSubtype<TypeE>()
228     Выходит из ближайшего цикла или switch — break;
229   Ветка 5
229     Вызывает ResetSubtype<TypeF>()
229     Выходит из ближайшего цикла или switch — break;
230 Операция — ;
```

<a id="sym-1210950"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/Union.h, строка 234 · function

```
uint32 GetTypeHash(const TUnion & Union)
```

AST · строки 234–250

```
236 Объявляет — uint32 Result = GetTypeHash(Union.CurrentSubtypeIndex);
238 Выбор ветви — switch(Union.CurrentSubtypeIndex)
240   Ветка 0
240     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeA>())
240     Выходит из ближайшего цикла или switch — break;
241   Ветка 1
241     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeB>())
241     Выходит из ближайшего цикла или switch — break;
242   Ветка 2
242     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeC>())
242     Выходит из ближайшего цикла или switch — break;
243   Ветка 3
243     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeD>())
243     Выходит из ближайшего цикла или switch — break;
244   Ветка 4
244     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeE>())
244     Выходит из ближайшего цикла или switch — break;
245   Ветка 5
245     Обновляет Result операцией ^= с GetTypeHash(Union.GetSubtype<TypeF>())
245     Выходит из ближайшего цикла или switch — break;
246   Ветка default
246     Вызывает FatalErrorUndefinedSubtype()
246     Выходит из ближайшего цикла или switch — break;
247 Операция — ;
249 Возвращает Result
```

<a id="sym-1210951"></a>

## TUnion::operator =

Source/Runtime/Core/Public/Containers/Union.h, строка 252 · function

```
TUnion & TUnion::operator =(const TUnion & Other)
```

Границы Ctags · строки 252–268

```
255 Выбор ветви — switch (Other.CurrentSubtypeIndex)
257   Ветка (uint8)-1
257     Выходит из ближайшего цикла или switch — break;
258   Ветка 0
258     Вызывает SetSubtype<TypeA>(Other.GetSubtype<TypeA>())
258     Выходит из ближайшего цикла или switch — break;
259   Ветка 1
259     Вызывает SetSubtype<TypeB>(Other.GetSubtype<TypeB>())
259     Выходит из ближайшего цикла или switch — break;
260   Ветка 2
260     Вызывает SetSubtype<TypeC>(Other.GetSubtype<TypeC>())
260     Выходит из ближайшего цикла или switch — break;
261   Ветка 3
261     Вызывает SetSubtype<TypeD>(Other.GetSubtype<TypeD>())
261     Выходит из ближайшего цикла или switch — break;
262   Ветка 4
262     Вызывает SetSubtype<TypeE>(Other.GetSubtype<TypeE>())
262     Выходит из ближайшего цикла или switch — break;
263   Ветка 5
263     Вызывает SetSubtype<TypeF>(Other.GetSubtype<TypeF>())
263     Выходит из ближайшего цикла или switch — break;
264   Ветка default
264     Вызывает FatalErrorUndefinedSubtype()
264     Выходит из ближайшего цикла или switch — break;
265 Операция — ;
267 Возвращает *this
```

<a id="sym-1210952"></a>

## TUnion::operator ==

Source/Runtime/Core/Public/Containers/Union.h, строка 271 · function

```
bool TUnion::operator ==(const TUnion & Other) const
```

AST · строки 271–288

```
273 Если (CurrentSubtypeIndex == Other.CurrentSubtypeIndex)
275   Выбор ветви — switch(CurrentSubtypeIndex)
277     Ветка 0
277       Возвращает GetSubtype<TypeA>() == Other.GetSubtype<TypeA>()
277       Выходит из ближайшего цикла или switch — break;
278     Ветка 1
278       Возвращает GetSubtype<TypeB>() == Other.GetSubtype<TypeB>()
278       Выходит из ближайшего цикла или switch — break;
279     Ветка 2
279       Возвращает GetSubtype<TypeC>() == Other.GetSubtype<TypeC>()
279       Выходит из ближайшего цикла или switch — break;
280     Ветка 3
280       Возвращает GetSubtype<TypeD>() == Other.GetSubtype<TypeD>()
280       Выходит из ближайшего цикла или switch — break;
281     Ветка 4
281       Возвращает GetSubtype<TypeE>() == Other.GetSubtype<TypeE>()
281       Выходит из ближайшего цикла или switch — break;
282     Ветка 5
282       Возвращает GetSubtype<TypeF>() == Other.GetSubtype<TypeF>()
282       Выходит из ближайшего цикла или switch — break;
283     Ветка default
283       Вызывает FatalErrorUndefinedSubtype()
283       Выходит из ближайшего цикла или switch — break;
284   Операция — ;
287 Возвращает false
```

<a id="sym-1210953"></a>

## TUnion::Serialize

Source/Runtime/Core/Public/Containers/Union.h, строка 290 · function

```
void TUnion::Serialize(FArchive & Ar)
```

AST · строки 290–324

```
292 Если (Ar.IsLoading())
294   Вызывает Reset()
296   Операция — Ar << CurrentSubtypeIndex
298   Выбор ветви — switch(CurrentSubtypeIndex)
300     Ветка 0
300       Операция — Ar << InitSubtype<TypeA>()
300       Выходит из ближайшего цикла или switch — break;
301     Ветка 1
301       Операция — Ar << InitSubtype<TypeB>()
301       Выходит из ближайшего цикла или switch — break;
302     Ветка 2
302       Операция — Ar << InitSubtype<TypeC>()
302       Выходит из ближайшего цикла или switch — break;
303     Ветка 3
303       Операция — Ar << InitSubtype<TypeD>()
303       Выходит из ближайшего цикла или switch — break;
304     Ветка 4
304       Операция — Ar << InitSubtype<TypeE>()
304       Выходит из ближайшего цикла или switch — break;
305     Ветка 5
305       Операция — Ar << InitSubtype<TypeF>()
305       Выходит из ближайшего цикла или switch — break;
306     Ветка default
306       Вызывает FatalErrorUndefinedSubtype()
306       Выходит из ближайшего цикла или switch — break;
307   Операция — ;
309 Иначе
311   Операция — Ar << CurrentSubtypeIndex
313   Выбор ветви — switch(CurrentSubtypeIndex)
315     Ветка 0
315       Операция — Ar << GetSubtype<TypeA>()
315       Выходит из ближайшего цикла или switch — break;
316     Ветка 1
316       Операция — Ar << GetSubtype<TypeB>()
316       Выходит из ближайшего цикла или switch — break;
317     Ветка 2
317       Операция — Ar << GetSubtype<TypeC>()
317       Выходит из ближайшего цикла или switch — break;
318     Ветка 3
318       Операция — Ar << GetSubtype<TypeD>()
318       Выходит из ближайшего цикла или switch — break;
319     Ветка 4
319       Операция — Ar << GetSubtype<TypeE>()
319       Выходит из ближайшего цикла или switch — break;
320     Ветка 5
320       Операция — Ar << GetSubtype<TypeF>()
320       Выходит из ближайшего цикла или switch — break;
321     Ветка default
321       Вызывает FatalErrorUndefinedSubtype()
321       Выходит из ближайшего цикла или switch — break;
322   Операция — ;
```

<a id="sym-1210954"></a>

## TUnion::InitSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 344 · function

```
Subtype & TUnion::InitSubtype()
```

Границы Ctags · строки 344–348

```
346 Объявляет — Subtype* NewSubtype = &GetSubtype<Subtype>();
347 Возвращает *::new((void*)NewSubtype) Subtype
```

<a id="sym-1210955"></a>

## TUnion::GetSubtypeIndexAndReference

Source/Runtime/Core/Public/Containers/Union.h, строка 352 · function

```
void TUnion::GetSubtypeIndexAndReference(const TUnion & Union,uint8 & OutIndex,PointerType & OutValuePointer)
```

AST · строки 352–394

```
358 Если (std::is_same_v<TypeA,Subtype>)
360   Записывает в OutIndex значение 0
361   Записывает в OutValuePointer значение (PointerType)&Union.Values.A
363 Иначе
363   Если (std::is_same_v<TypeB,Subtype>)
365     Записывает в OutIndex значение 1
366     Записывает в OutValuePointer значение (PointerType)&Union.Values.B
368   Иначе
368     Если (std::is_same_v<TypeC,Subtype>)
370       Записывает в OutIndex значение 2
371       Записывает в OutValuePointer значение (PointerType)&Union.Values.C
373     Иначе
373       Если (std::is_same_v<TypeD,Subtype>)
375         Записывает в OutIndex значение 3
376         Записывает в OutValuePointer значение (PointerType)&Union.Values.D
378       Иначе
378         Если (std::is_same_v<TypeE,Subtype>)
380           Записывает в OutIndex значение 4
381           Записывает в OutValuePointer значение (PointerType)&Union.Values.E
383         Иначе
383           Если (std::is_same_v<TypeF,Subtype>)
385             Записывает в OutIndex значение 5
386             Записывает в OutValuePointer значение (PointerType)&Union.Values.F
388           Иначе
390             Операция — static_assert(sizeof(TypeA) == 0, "Type is not subtype of union.");
391             Записывает в OutIndex значение (uint8)-1
392             Записывает в OutValuePointer значение NULL
```

<a id="sym-1210956"></a>

## TUnion::FatalErrorUndefinedSubtype

Source/Runtime/Core/Public/Containers/Union.h, строка 396 · function

```
void TUnion::FatalErrorUndefinedSubtype()
```

Передаёт управление UE_LOGF с аргументами LogUnion, Fatal, "Unrecognized TUnion subtype". Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает UE_LOGF(LogUnion, Fatal, "Unrecognized TUnion subtype")
```

<a id="sym-1210957"></a>

## operator <<

Source/Runtime/Core/Public/Containers/Union.h, строка 403 · function

```
FArchive & operator <<(FArchive & Ar,TUnion<TypeA,TypeB,TypeC,TypeD,TypeE,TypeF> & Union)
```

Границы Ctags · строки 403–407

```
405 Вызывает Union.Serialize(Ar)
406 Возвращает Ar
```

<a id="sym-1210958"></a>

## BytesToString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 31 · function

```
FString BytesToString(const uint8 * In,int32 Count)
```

AST · строки 31–48

```
33 Объявляет — FString Result;
34 Вызывает Result.Empty(Count)
36 Цикл с условием — while (Count)
39   Объявляет — int16 Value = *In;
40   Обновляет Value операцией += с 1
42   Обновляет Result операцией += с FString::ElementType(Value)
44   Операция — ++In
45   Операция — Count--
47 Возвращает Result
```

<a id="sym-1210959"></a>

## StringToBytes

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 57 · function

```
int32 StringToBytes(const FString & String,uint8 * OutBytes,int32 MaxBufferSize)
```

AST · строки 57–69

```
59 Объявляет — int32 NumBytes = 0;
60 Объявляет — const FString::ElementType* CharPos = *String;
62 Цикл с условием — while( *CharPos && NumBytes < MaxBufferSize)
64   Записывает в OutBytes[ NumBytes ] значение (int8)(*CharPos - 1)
65   Операция — CharPos++
66   Операция — ++NumBytes
68 Возвращает NumBytes
```

<a id="sym-1210960"></a>

## NibbleToTChar

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 72 · function

```
TCHAR NibbleToTChar(uint8 Num)
```

AST · строки 72–79

```
74 Если (Num > 9)
76   Возвращает (TCHAR)('A' + (Num - 10))
78 Возвращает (TCHAR)('0' + Num)
```

<a id="sym-1210961"></a>

## NibbleToTCharLower

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 82 · function

```
TCHAR NibbleToTCharLower(uint8 Num)
```

AST · строки 82–89

```
84 Если (Num > 9)
86   Возвращает (TCHAR)('a' + (Num - 10))
88 Возвращает (TCHAR)('0' + Num)
```

<a id="sym-1210962"></a>

## ByteToHex

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 96 · function

```
void ByteToHex(uint8 In,FString & Result)
```

AST · строки 96–100

```
98 Обновляет Result операцией += с NibbleToTChar(In >> 4)
99 Обновляет Result операцией += с NibbleToTChar(In & 15)
```

<a id="sym-1210963"></a>

## BytesToHex

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 103 · function

```
FString BytesToHex(const uint8 * Bytes,int32 NumBytes)
```

AST · строки 103–108

```
105 Объявляет — FString Out;
106 Вызывает BytesToHex(Bytes, NumBytes, Out)
107 Возвращает Out
```

<a id="sym-1210964"></a>

## BytesToHexLower

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 111 · function

```
FString BytesToHexLower(const uint8 * Bytes,int32 NumBytes)
```

AST · строки 111–116

```
113 Объявляет — FString Out;
114 Вызывает BytesToHexLower(Bytes, NumBytes, Out)
115 Возвращает Out
```

<a id="sym-1210965"></a>

## CheckTCharIsHex

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 123 · function

```
const bool CheckTCharIsHex(const TCHAR Char)
```

AST · строки 123–126

```
125 Возвращает (Char >= TEXT('0') && Char <= TEXT('9')) || (Char >= TEXT('A') && Char <= TEXT('F')) || (Char >= TEXT('a') && Char <= TEXT('f'))
```

<a id="sym-1210966"></a>

## TCharToNibble

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 133 · function

```
const uint8 TCharToNibble(const TCHAR Hex)
```

AST · строки 133–149

```
135 Если (Hex >= '0' && Hex <= '9')
137   Возвращает uint8(Hex - '0')
139 Если (Hex >= 'A' && Hex <= 'F')
141   Возвращает uint8(Hex - 'A' + 10)
143 Если (Hex >= 'a' && Hex <= 'f')
145   Возвращает uint8(Hex - 'a' + 10)
147 Вызывает checkf(false, TEXT("'%c' (0x%02X) is not a valid hexadecimal digit"), Hex, Hex)
148 Возвращает 0
```

<a id="sym-1210967"></a>

## LexToString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 157 · function

```
StringType LexToString(const T & Value)
```

AST · строки 157–161

```
160 Возвращает StringType::Printf(TFormatSpecifier<std::remove_cv_t<T>>::template GetFormatSpecifier<typename StringType::FmtCharType>(), Value)
```

<a id="sym-1210968"></a>

## LexToString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 168 · function

```
StringType LexToString(const CharType * Ptr)
```

Возвращает результат StringType с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает StringType(Ptr)
```

<a id="sym-1210969"></a>

## LexToString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 175 · function

```
StringType LexToString(BoolT Value)
```

AST · строки 175–179

```
177 Операция — using ElementType = typename StringType::ElementType;
178 Возвращает Value ? CHARTEXT(ElementType, "true") : CHARTEXT(ElementType, "false")
```

<a id="sym-1210970"></a>

## LexToSanitizedString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 183 · function

```
StringType LexToSanitizedString(const T & Value)
```

AST · строки 183–186

```
185 Возвращает LexToString<StringType>(Value)
```

<a id="sym-1210971"></a>

## LexToSanitizedString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 190 · function

```
StringType LexToSanitizedString(float Value)
```

Возвращает результат StringType::SanitizeFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает StringType::SanitizeFloat(Value)
```

<a id="sym-1210972"></a>

## LexToSanitizedString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 197 · function

```
StringType LexToSanitizedString(double Value)
```

Возвращает результат StringType::SanitizeFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает StringType::SanitizeFloat(Value)
```

<a id="sym-1210973"></a>

## TTypeToString::ToString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 207 · function

```
StringType TTypeToString::ToString(const T & Value)
```

AST · строки 207–210

```
209 Возвращает LexToString<StringType>(Value)
```

<a id="sym-1210974"></a>

## TTypeToString::ToSanitizedString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 213 · function

```
StringType TTypeToString::ToSanitizedString(const T & Value)
```

AST · строки 213–216

```
215 Возвращает LexToSanitizedString<StringType>(Value)
```

<a id="sym-1210975"></a>

## TTypeFromString::FromString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 224 · function

```
void TTypeFromString::FromString(T & Value,const CharType * Buffer)
```

Возвращает результат LexFromString с аргументами Value, Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает LexFromString(Value, Buffer)
```

<a id="sym-1210976"></a>

## StringConv::InlineCombineSurrogates

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 234 · function

```
void StringConv::InlineCombineSurrogates(FString & Str)
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-1210977"></a>

## FTextRange::FTextRange

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 241 · function

```
FTextRange::FTextRange()
```

AST · строки 241–246

```
242 Инициализирует — : BeginIndex(INDEX_NONE) , EndIndex(INDEX_NONE)
244 Пустое тело функции.
```

<a id="sym-1210978"></a>

## FTextRange::FTextRange

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 248 · function

```
FTextRange::FTextRange(int32 InBeginIndex,int32 InEndIndex)
```

AST · строки 248–253

```
249 Инициализирует — : BeginIndex(InBeginIndex) , EndIndex(InEndIndex)
251 Пустое тело функции.
```

<a id="sym-1210979"></a>

## FTextRange::UEOpEquals

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 255 · function

```
bool FTextRange::UEOpEquals(const FTextRange & Other) const
```

AST · строки 255–259

```
257 Возвращает BeginIndex == Other.BeginIndex && EndIndex == Other.EndIndex
```

<a id="sym-1210980"></a>

## GetTypeHash

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 261 · function

```
uint32 GetTypeHash(const FTextRange & Key)
```

AST · строки 261–267

```
263 Объявляет — uint32 KeyHash = 0;
264 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.BeginIndex))
265 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(Key.EndIndex))
266 Возвращает KeyHash
```

<a id="sym-1210981"></a>

## FTextRange::Len

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 269 · function

```
int32 FTextRange::Len() const
```

AST · строки 269–269

```
269 Возвращает EndIndex - BeginIndex
```

<a id="sym-1210982"></a>

## FTextRange::IsEmpty

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 270 · function

```
bool FTextRange::IsEmpty() const
```

AST · строки 270–270

```
270 Возвращает (EndIndex - BeginIndex) <= 0
```

<a id="sym-1210983"></a>

## FTextRange::Offset

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 271 · function

```
void FTextRange::Offset(int32 Amount)
```

AST · строки 271–271

```
271 Обновляет BeginIndex операцией += с Amount
271 Записывает в BeginIndex значение FMath::Max(0, BeginIndex)
271 Обновляет EndIndex операцией += с Amount
271 Записывает в EndIndex значение FMath::Max(0, EndIndex)
```

<a id="sym-1210984"></a>

## FTextRange::Contains

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 272 · function

```
bool FTextRange::Contains(int32 Index) const
```

AST · строки 272–272

```
272 Возвращает Index >= BeginIndex && Index < EndIndex
```

<a id="sym-1210985"></a>

## FTextRange::InclusiveContains

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 273 · function

```
bool FTextRange::InclusiveContains(int32 Index) const
```

AST · строки 273–273

```
273 Возвращает Index >= BeginIndex && Index <= EndIndex
```

<a id="sym-1210986"></a>

## FTextRange::Intersect

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 275 · function

```
FTextRange FTextRange::Intersect(const FTextRange & Other) const
```

AST · строки 275–284

```
277 Объявляет — FTextRange Intersected(FMath::Max(BeginIndex, Other.BeginIndex), FMath::Min(EndIndex, Other.EndIndex));
278 Если (Intersected.EndIndex <= Intersected.BeginIndex)
280   Возвращает FTextRange(0, 0)
283 Возвращает Intersected
```

<a id="sym-1210987"></a>

## FTextRange::CalculateLineRangesFromString

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 289 · prototype

```
void FTextRange::CalculateLineRangesFromString(const FString & Input,TArray<FTextRange> & LineRanges)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189305)

Комментарий исходника

```
Produce an array of line ranges from the given text, breaking at any new-line characters
```

<a id="sym-1210988"></a>

## UE::Core::Private::StripNegativeZero

Source/Runtime/Core/Public/Containers/UnrealString.h, строка 297 · prototype

```
void UE::Core::Private::StripNegativeZero(double & InFloat)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1244](symbols-1190.md#sym-1189425)

<a id="sym-1210989"></a>

## GetData

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 39 · prototype

```
UE_STRING_CHARTYPE * GetData(UE_STRING_CLASS &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 102](symbols-1233.md#sym-1232392)

<a id="sym-1210990"></a>

## GetData

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 40 · prototype

```
const UE_STRING_CHARTYPE * GetData(const UE_STRING_CLASS &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 102](symbols-1233.md#sym-1232392)

<a id="sym-1210991"></a>

## GetNum

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 41 · prototype

```
int32 GetNum(const UE_STRING_CLASS & String)
```

[Разбор связанной реализации](symbols-1212.md#sym-1211256)

<a id="sym-1210992"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 80 · prototype

```
UE_STRING_CLASS::UE_STRING_CLASS()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210993"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 81 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(EConstEval)
```

AST · строки 81–84

```
82 Инициализирует — : Data(ConstEval)
83 Пустое тело функции.
```

<a id="sym-1210994"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 85 · prototype

```
UE_STRING_CLASS::UE_STRING_CLASS(UE_STRING_CLASS &&)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210995"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 86 · prototype

```
UE_STRING_CLASS::UE_STRING_CLASS(const UE_STRING_CLASS &)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1210996"></a>

## UE_STRING_CLASS::operator =

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 87 · prototype

```
UE_STRING_CLASS & UE_STRING_CLASS::operator =(UE_STRING_CLASS &&)
```

Явное объявление · строки 87–87

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210997"></a>

## UE_STRING_CLASS::operator =

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 88 · prototype

```
UE_STRING_CLASS & UE_STRING_CLASS::operator =(const UE_STRING_CLASS &)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1210998"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 96 · function

```
UE_FORCEINLINE_HINT UE_STRING_CLASS::UE_STRING_CLASS(const UE_STRING_CLASS & Other,int32 ExtraSlack)
```

Границы Ctags · строки 96–99

```
98 Пустое тело функции.
```

<a id="sym-1210999"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 107 · function

```
UE_FORCEINLINE_HINT UE_STRING_CLASS::UE_STRING_CLASS(UE_STRING_CLASS && Other,int32 ExtraSlack)
```

Границы Ctags · строки 107–110

```
109 Пустое тело функции.
```

<a id="sym-1211000"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Public/Containers/UnrealString.h.inl, строка 113 · prototype

```
UE_STRING_CLASS::UE_STRING_CLASS(const ANSICHAR * Str)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189312)

Комментарий исходника

```
Construct from null-terminated C string or nullptr
```

